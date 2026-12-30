//! exCode v0.8 Liquid Glass optics: native `El::backdrop_blur` over live content
//! with Snell refraction and Cauchy RGB dispersion in `rune-render-fx`, plus
//! Material 3 expressive ripple and shape-morph shaders. Shaders run on an inert
//! underlay below content so native text rasterization is never distorted.

#![forbid(unsafe_code)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use rune::{BackdropBlur, Color, El, ElementShader, Live, ShaderPending, ShaderSpec, ShaderUniforms, Spring, el};

use crate::excode_physics::LiquidPhysicsState;
use crate::excode_style::{ExcodeSkin, glass_tinted, is_liquid_glass, nav_row_radius, skin};
use crate::palette::Pal;

const M3_RIPPLE_WGSL: &str = r#"
fn sd_rounded_box_4(p: vec2<f32>, b: vec2<f32>, r: vec4<f32>) -> f32 {
    let rx = select(r.zw, r.xy, p.x > 0.0);
    let rad = select(rx.x, rx.y, p.y > 0.0);
    let q = abs(p) - b + vec2<f32>(rad);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - rad;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let half_size = size * vec2<f32>(0.5);
    let min_half = min(half_size.x, half_size.y);
    let base_radius = min(rune_param(8u), min_half);
    let press = clamp(rune_param(16u), 0.0, 1.0);
    var r4 = vec4<f32>(base_radius);
    r4 = mix(r4, min(r4, vec4<f32>(12.0)), press);
    let d = sd_rounded_box_4(p, half_size, r4);
    if (d > 0.5) {
        return vec4<f32>(0.0);
    }
    let win_px = in.pos.xy / max(u_rune.scale, 1.0);
    // Compute this element's window-space center so ink ripples ONLY fire on the clicked button
    // (never bleeding a global spotlight/ripple onto neighbouring buttons).
    let el_center = win_px - p;
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let local_click = abs(click_px - el_center);
    let hit_this = step(local_click.x, half_size.x + 2.0) * step(local_click.y, half_size.y + 2.0);
    let click_time = rune_param(6u);
    let age = max(0.0, rune_param(7u) - click_time);
    let cdist = length(win_px - click_px);
    let radius_wave = age * 380.0;
    let ripple = 0.22 * exp(-age * 2.8)
        * (1.0 - smoothstep(radius_wave - 14.0, radius_wave + 18.0, cdist))
        * step(0.001, click_time) * step(age, 1.4) * hit_this;
    if (ripple <= 0.001) {
        return vec4<f32>(0.0);
    }
    let primary = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let cov = 1.0 - smoothstep(-0.75, 0.75, d);
    return rune_from_srgb(vec4<f32>(primary, clamp(ripple * cov, 0.0, 0.35)));
}
"#;

const M3_COOKIE_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let min_half = min(size.x, size.y) * 0.5;
    let lobes = max(rune_param(8u), 4.0);
    let anim_on = rune_param(9u) > 0.5;
    let press = clamp(rune_param(16u), 0.0, 1.0);
    let t = select(0.0, max(u_rune.time, rune_param(20u)), anim_on);

    // Live M3 Expressive rotating scalloped cookie + responsive hover/press spin boost.
    let win_px = in.pos.xy / max(u_rune.scale, 1.0);
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mdist = length(win_px - mouse_px);
    let hover = exp(-(mdist / 56.0) * (mdist / 56.0)) * rune_param(3u);

    let rot = t * 0.18 + hover * 0.42 + press * 0.72;
    let rest_amp = select(0.068, 0.110, lobes < 5.5) + 0.008 * sin(t * 1.2);
    let amp = mix(rest_amp, 0.020, clamp(press * 0.85 + hover * 0.20, 0.0, 1.0));
    let base_r = min_half * 0.90;
    let theta = atan2(p.y, p.x) - rot;
    let r = length(p);
    let target_r = base_r * (1.0 + amp * cos(lobes * theta));
    let d = r - target_r;

    if (d > 1.5) {
        return vec4<f32>(0.0);
    }

    let cov = 1.0 - smoothstep(-0.75, 0.75, d);
    let fill_rgb = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let accent_rgb = vec3<f32>(rune_param(10u), rune_param(11u), rune_param(15u));

    // Clean M3 state layer: subtle hover tint + click ink ripple + soft rotating petal rim.
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let click_time = rune_param(6u);
    let age = max(0.0, rune_param(7u) - click_time);
    let cdist = length(win_px - click_px);
    let wave_r = age * 260.0;
    let ripple = 0.22 * exp(-age * 2.4)
        * (1.0 - smoothstep(wave_r - 10.0, wave_r + 14.0, cdist))
        * step(0.001, click_time) * step(age, 1.5);
    let rim = (1.0 - smoothstep(0.0, 1.4, abs(d))) * 0.16;

    let rgb = mix(fill_rgb, accent_rgb, clamp(hover * 0.14 + ripple + rim, 0.0, 0.36));
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), cov));
}
"#;

const AMBIENT_BG_WGSL: &str = r#"
fn sd_m3_cookie(p: vec2<f32>, radius: f32, lobes: f32, amp: f32, rot: f32) -> f32 {
    let r = length(p);
    let theta = atan2(p.y, p.x) - rot;
    let scallop = radius * (1.0 + amp * cos(lobes * theta));
    return r - scallop;
}

fn sd_m3_clover(p: vec2<f32>, radius: f32, rot: f32) -> f32 {
    let c = cos(rot);
    let s = sin(rot);
    let q = vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
    let r = length(q);
    let theta = atan2(q.y, q.x);
    let wave = radius * (0.86 + 0.16 * cos(4.0 * theta) + 0.04 * cos(8.0 * theta));
    return r - wave;
}

fn orb(uv: vec2<f32>, center: vec2<f32>, radius: f32) -> f32 {
    let d = uv - center;
    return exp(-dot(d, d) / max(radius * radius, 0.0001));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let aspect = size.x / size.y;
    let t = max(u_rune.time, rune_param(16u));
    let mode = rune_param(0u);     // 1.0 = Material You, 2.0 = Liquid Glass Clear, 3.0 = Liquid Glass Tinted
    let is_dark = rune_param(1u) > 0.5;
    let bg = vec3<f32>(rune_param(4u), rune_param(5u), rune_param(6u));
    let accent = vec3<f32>(rune_param(8u), rune_param(9u), rune_param(10u));
    let secondary = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let tertiary = vec3<f32>(rune_param(20u), rune_param(21u), rune_param(22u));

    if (mode < 1.5) {
        // Material You (M3 Expressive): iconic Android 16 / M3 Expressive animated organic shapes
        // (10-lobe Cookie, 4-lobe Clover, 12-lobe Burst, 6-lobe Soft Flower) scaled by intensity.
        let intensity = clamp(rune_param(2u), 0.0, 1.2);
        let aa = 1.5 / max(size.y, 1.0);
        let p_asp = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);

        let aura1 = orb(uv, vec2<f32>(0.84, 0.16), 0.58);
        let aura2 = orb(uv, vec2<f32>(0.16, 0.86), 0.54);
        let aura3 = orb(uv, vec2<f32>(0.82, 0.80), 0.42);

        let c1_pos = vec2<f32>(0.42 * aspect, -0.34);
        let d_cookie = sd_m3_cookie(p_asp - c1_pos, 0.36 + 0.014 * sin(t * 0.45), 10.0, 0.095, t * 0.075);
        let fill_cookie = 1.0 - smoothstep(-aa, aa, d_cookie);
        let rim_cookie = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_cookie))) * 0.24;

        let c2_pos = vec2<f32>(-0.40 * aspect, 0.36);
        let d_clover = sd_m3_clover(p_asp - c2_pos, 0.34 + 0.014 * cos(t * 0.38), -t * 0.060);
        let fill_clover = 1.0 - smoothstep(-aa, aa, d_clover);
        let rim_clover = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_clover))) * 0.20;

        let c3_pos = vec2<f32>(0.38 * aspect, 0.32);
        let d_burst = sd_m3_cookie(p_asp - c3_pos, 0.22 + 0.010 * sin(t * 0.52 + 1.2), 12.0, 0.09, t * 0.095);
        let fill_burst = 1.0 - smoothstep(-aa, aa, d_burst);
        let rim_burst = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_burst))) * 0.22;

        let c4_pos = vec2<f32>(-0.36 * aspect, -0.38);
        let d_flower = sd_m3_cookie(p_asp - c4_pos, 0.19 + 0.008 * cos(t * 0.42 + 0.7), 6.0, 0.11, -t * 0.055);
        let fill_flower = 1.0 - smoothstep(-aa, aa, d_flower);
        let rim_flower = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_flower))) * 0.16;

        let a1 = select(0.14, 0.16, is_dark) * intensity;
        let a2 = select(0.16, 0.18, is_dark) * intensity;
        let a3 = select(0.12, 0.14, is_dark) * intensity;
        var col = bg;
        col = mix(col, accent, aura1 * select(0.06, 0.08, is_dark) * intensity);
        col = mix(col, secondary, aura2 * select(0.06, 0.08, is_dark) * intensity);
        col = mix(col, tertiary, aura3 * select(0.05, 0.07, is_dark) * intensity);
        col = mix(col, accent, fill_cookie * a1 + rim_cookie * a1);
        col = mix(col, secondary, fill_clover * a2 + rim_clover * a2);
        col = mix(col, tertiary, fill_burst * a3 + rim_burst * a3);
        col = mix(col, tertiary, fill_flower * a3 * 0.75 + rim_flower * a3 * 0.75);
        return rune_from_srgb(vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
    }

    if (mode >= 3.5) {
        // OllieCode animated kit themes (frost, obsidian, phosphor, porcelain, prism, vapor, aurora)
        let o1 = orb(uv, vec2<f32>(0.22 + 0.10 * sin(t * 0.34), 0.24 + 0.08 * cos(t * 0.28)), 0.48);
        let o2 = orb(uv, vec2<f32>(0.78 + 0.10 * cos(t * 0.31), 0.72 + 0.09 * sin(t * 0.25)), 0.50);
        let o3 = orb(uv, vec2<f32>(0.52 + 0.12 * sin(t * 0.23 + 1.7), 0.45 + 0.10 * cos(t * 0.29)), 0.42);
        let w1 = exp(-pow((uv.y - (0.48 + 0.14 * sin(uv.x * 3.8 + t * 0.42))) * 4.2, 2.0));
        let w2 = exp(-pow((uv.y - (0.30 + 0.11 * cos(uv.x * 4.6 - t * 0.35))) * 5.0, 2.0));
        var col = bg;
        if (mode < 4.5) {
            // Frost: crisp arctic aurora ribbons
            col = mix(col, accent, o1 * 0.18 + w1 * 0.14);
            col = mix(col, vec3<f32>(0.38, 0.78, 0.98), o2 * 0.14 + w2 * 0.10);
        } else if (mode < 5.5) {
            // Obsidian: subtle volcanic warm silk glow
            col = mix(col, accent, o1 * 0.10 + w1 * 0.07);
            col = mix(col, vec3<f32>(0.68, 0.48, 0.36), o2 * 0.11 + o3 * 0.06);
        } else if (mode < 6.5) {
            // Phosphor: terminal emerald CRT phosphor wave
            let scan = 0.5 + 0.5 * sin(uv.y * 90.0 - t * 1.6);
            col = mix(col, accent, o1 * 0.16 + w1 * 0.12 + scan * 0.025);
            col = mix(col, vec3<f32>(0.22, 0.85, 0.52), o2 * 0.12);
        } else if (mode < 7.5) {
            // Porcelain: warm sunlit silk light
            col = mix(col, vec3<f32>(0.96, 0.88, 0.78), o1 * 0.24 + w1 * 0.14);
            col = mix(col, accent, o2 * 0.08 + o3 * 0.05);
        } else if (mode < 8.5) {
            // Prism: iridescent periwinkle + cyan + violet spectrum bands
            col = mix(col, accent, o1 * 0.18 + w1 * 0.14);
            col = mix(col, vec3<f32>(0.45, 0.85, 0.98), o2 * 0.14 + w2 * 0.11);
            col = mix(col, vec3<f32>(0.82, 0.55, 0.98), o3 * 0.12);
        } else if (mode < 9.5) {
            // Vapor: synthwave peach & twilight violet waves
            col = mix(col, accent, o1 * 0.20 + w1 * 0.15);
            col = mix(col, vec3<f32>(0.76, 0.34, 0.92), o2 * 0.18 + w2 * 0.12);
            col = mix(col, vec3<f32>(0.98, 0.58, 0.48), o3 * 0.10);
        } else {
            // Aurora: quiet violet + indigo northern lights
            col = mix(col, accent, o1 * 0.18 + w1 * 0.14);
            col = mix(col, vec3<f32>(0.36, 0.62, 0.96), o2 * 0.14 + w2 * 0.10);
        }
        return rune_from_srgb(vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
    }

    // Apple Liquid Glass (iOS 26 / macOS Tahoe): sleek deep obsidian translucent light-field
    // with thin, crisp luminous caustic filaments so desktop wallpaper stays rich & dark while
    // every glass card, sidebar, and button visibly refracts real light ribbons!
    let tinted = mode > 2.5;
    let s = select(1.0, 0.72, tinted);
    let p1 = vec2<f32>(0.16 + 0.05 * sin(t * 0.18), 0.16 + 0.04 * cos(t * 0.14));
    let p2 = vec2<f32>(0.84 + 0.05 * cos(t * 0.16), 0.20 + 0.04 * sin(t * 0.19));
    let p3 = vec2<f32>(0.52 + 0.07 * sin(t * 0.12 + 1.2), 0.84 + 0.04 * cos(t * 0.15));

    let o1 = orb(uv, p1, 0.32);
    let o2 = orb(uv, p2, 0.34);
    let o3 = orb(uv, p3, 0.36);

    // Thin, sharp luminous caustic ribbons that bend cleanly across glass bevels without washing out dark mode.
    let wave_y = 0.44 + 0.14 * sin(uv.x * 4.6 + t * 0.22) + 0.05 * cos(uv.x * 8.2 - t * 0.18);
    let ribbon = exp(-pow((uv.y - wave_y) * 18.0, 2.0));
    let wave_y2 = 0.22 + 0.10 * cos(uv.x * 3.8 - t * 0.19);
    let ribbon2 = exp(-pow((uv.y - wave_y2) * 20.0, 2.0));
    let wave_y3 = 0.74 + 0.11 * sin(uv.x * 5.0 - t * 0.16 + 2.1);
    let ribbon3 = exp(-pow((uv.y - wave_y3) * 18.0, 2.0));

    var col = bg;
    var out_a = 0.44;
    if (is_dark) {
        // Deep obsidian nocturnal glass base (never washed-out dusty blue) + crisp caustic strands
        col = mix(vec3<f32>(0.022, 0.026, 0.048), vec3<f32>(0.040, 0.030, 0.068), uv.y);
        col += vec3<f32>(0.10, 0.28, 0.62) * o1 * 0.24 * s;
        col += vec3<f32>(0.36, 0.14, 0.58) * o2 * 0.22 * s;
        col += vec3<f32>(0.08, 0.38, 0.48) * o3 * 0.20 * s;
        col += vec3<f32>(0.24, 0.58, 0.96) * ribbon * 0.22 * s;
        col += vec3<f32>(0.58, 0.28, 0.88) * ribbon2 * 0.18 * s;
        col += vec3<f32>(0.16, 0.68, 0.74) * ribbon3 * 0.16 * s;
        out_a = select(0.42, 0.74, tinted);
    } else {
        // Luminous iOS 26 Light Mode wallpaper: sky-blue, soft orchid, warm ivory & crisp aqua wave
        col = mix(vec3<f32>(0.80, 0.87, 0.96), vec3<f32>(0.94, 0.90, 0.88), uv.y);
        col = mix(col, vec3<f32>(0.54, 0.78, 0.99), o1 * 0.44 * s);
        col = mix(col, vec3<f32>(0.84, 0.70, 0.96), o2 * 0.38 * s);
        col = mix(col, vec3<f32>(0.62, 0.88, 0.92), o3 * 0.36 * s);
        col = mix(col, vec3<f32>(0.99, 0.99, 1.00), ribbon * 0.42 * s);
        col = mix(col, vec3<f32>(0.62, 0.84, 0.99), ribbon2 * 0.30 * s);
        col = mix(col, vec3<f32>(0.78, 0.68, 0.96), ribbon3 * 0.22 * s);
        out_a = select(0.74, 0.90, tinted);
    }
    return rune_from_srgb(vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), out_a));
}
"#;

static M3_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static M3_COOKIE_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static M3_WIDE_COOKIE_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static AMBIENT_BG_SPEC: OnceLock<ShaderSpec> = OnceLock::new();

const M3_WIDE_COOKIE_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let amp = clamp(rune_param(8u), 0.0, 4.0);
    let pitch = max(rune_param(9u), 8.0);

    let base_r = max(size.y * 0.5 - amp - 1.2, 2.0);
    let half_w = max(size.x * 0.5 - base_r - amp - 1.2, 0.0);
    let spine = vec2<f32>(clamp(p.x, -half_w, half_w), 0.0);
    let d_spine = length(p - spine);

    let pi = 3.14159265;
    let half_pi = 1.57079633;
    let perim = max(4.0 * half_w + 6.2831853 * base_r, 1.0);

    var s = 0.0;
    if (p.x > half_w) {
        let th = atan2(p.y, p.x - half_w);
        s = 2.0 * half_w + (th + half_pi) * base_r;
    } else if (p.x < -half_w) {
        let th = atan2(-p.y, -(p.x + half_w));
        s = 4.0 * half_w + pi * base_r + (th + half_pi) * base_r;
    } else if (p.y <= 0.0) {
        s = half_w + p.x;
    } else {
        s = 2.0 * half_w + pi * base_r + (half_w - p.x);
    }

    let n = max(round(perim / pitch), 8.0);
    let wave = amp * cos(6.2831853 * n * (s / perim));
    let d = d_spine - (base_r + wave);

    if (d > 1.5) {
        return vec4<f32>(0.0);
    }

    let cov = 1.0 - smoothstep(-0.75, 0.75, d);
    let fill_rgb = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let accent_rgb = vec3<f32>(rune_param(10u), rune_param(11u), rune_param(15u));

    let win_px = in.pos.xy / max(u_rune.scale, 1.0);
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mdist = length(win_px - mouse_px);
    let hover = exp(-(mdist / 72.0) * (mdist / 72.0)) * rune_param(3u);

    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let click_time = rune_param(6u);
    let age = max(0.0, rune_param(7u) - click_time);
    let cdist = length(win_px - click_px);
    let wave_r = age * 320.0;
    let ripple = 0.22 * exp(-age * 2.5)
        * (1.0 - smoothstep(wave_r - 12.0, wave_r + 16.0, cdist))
        * step(0.001, click_time) * step(age, 1.4);
    let rim = (1.0 - smoothstep(0.0, 1.35, abs(d))) * 0.16;

    let rgb = mix(fill_rgb, accent_rgb, clamp(hover * 0.12 + ripple + rim, 0.0, 0.34));
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), cov));
}
"#;
static PTR_MOVE: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static PTR_CLICK: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static PTR_WIN: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static SPRING_LIVE: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static AMBIENT_TIME: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static AMBIENT_EPOCH: OnceLock<SystemTime> = OnceLock::new();
static POINTER_CLOCK: OnceLock<Mutex<PointerClock>> = OnceLock::new();
static POINTER_EPOCH: OnceLock<SystemTime> = OnceLock::new();
static PHYSICS: OnceLock<Mutex<LiquidPhysicsState>> = OnceLock::new();
static BACKDROP_POINTER: OnceLock<Mutex<[f32; 4]>> = OnceLock::new();
static BACKDROP_TONE: OnceLock<Mutex<(bool, bool)>> = OnceLock::new();
static DEVICE_SCALE: OnceLock<Mutex<f32>> = OnceLock::new();

struct PointerClock {
    x: f32,
    y: f32,
    t: f32,
    speed: f32,
}

fn m3_spec() -> &'static ShaderSpec {
    M3_SPEC.get_or_init(|| ShaderSpec::with_entry_point(M3_RIPPLE_WGSL, "fs_main"))
}

fn m3_cookie_spec() -> &'static ShaderSpec {
    M3_COOKIE_SPEC.get_or_init(|| ShaderSpec::with_entry_point(M3_COOKIE_WGSL, "fs_main"))
}

fn m3_wide_cookie_spec() -> &'static ShaderSpec {
    M3_WIDE_COOKIE_SPEC.get_or_init(|| ShaderSpec::with_entry_point(M3_WIDE_COOKIE_WGSL, "fs_main"))
}

fn ambient_bg_spec() -> &'static ShaderSpec {
    AMBIENT_BG_SPEC.get_or_init(|| ShaderSpec::with_entry_point(AMBIENT_BG_WGSL, "fs_main"))
}

const COLOR_WHEEL_WGSL: &str = r#"
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> vec3<f32> {
    let k = vec3<f32>(5.0, 3.0, 1.0);
    let p = abs(fract(vec3<f32>(h) + k / 6.0) * 6.0 - vec3<f32>(3.0));
    return v * mix(vec3<f32>(1.0), clamp(p - vec3<f32>(1.0), vec3<f32>(0.0), vec3<f32>(1.0)), s);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let rad = min(size.x, size.y) * 0.5 - 2.0;
    let dist = length(p);
    let cov = 1.0 - smoothstep(rad - 1.0, rad + 0.75, dist);
    if (cov <= 0.001) {
        return vec4<f32>(0.0);
    }

    let sel_hue_deg = rune_param(0u);
    let sel_sat = clamp(rune_param(1u), 0.0, 1.0);
    let val = clamp(rune_param(2u), 0.05, 1.0);

    let angle = atan2(p.y, p.x); // -pi..pi, 0 = right (red)
    let hue = fract(angle / 6.2831853);
    let sat = clamp(dist / max(rad, 1.0), 0.0, 1.0);
    var rgb = hsv_to_rgb(hue, sat, val);

    // Subtle crisp outer rim
    let rim = smoothstep(rad - 1.6, rad - 0.3, dist) * 0.16;
    rgb = mix(rgb, vec3<f32>(1.0), rim);

    // Anti-aliased circular white selection thumb ring at (sel_hue_deg, sel_sat)
    let sel_rad = sel_hue_deg * 0.0174532925;
    let thumb_pos = vec2<f32>(cos(sel_rad), sin(sel_rad)) * (sel_sat * rad);
    let td = length(p - thumb_pos);
    let ring = (1.0 - smoothstep(6.2, 7.6, td)) * smoothstep(3.6, 4.9, td);
    let halo = (1.0 - smoothstep(7.4, 9.2, td)) * smoothstep(6.2, 7.4, td) * 0.35;
    rgb = mix(rgb, vec3<f32>(0.0), halo);
    rgb = mix(rgb, vec3<f32>(1.0), ring);

    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), cov));
}
"#;

static COLOR_WHEEL_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static GLASS_WORDMARK_SPEC: OnceLock<ShaderSpec> = OnceLock::new();

fn color_wheel_spec() -> &'static ShaderSpec {
    COLOR_WHEEL_SPEC.get_or_init(|| ShaderSpec::with_entry_point(COLOR_WHEEL_WGSL, "fs_main"))
}

const GLASS_WORDMARK_WGSL: &str = r#"
fn rot2(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}

fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
    return length(pa - ba * h);
}

fn sd_arc(p_in: vec2<f32>, sc: vec2<f32>, ra: f32, rb: f32) -> f32 {
    var p = p_in;
    p.x = abs(p.x);
    if (sc.y * p.x > sc.x * p.y) {
        return length(p - sc * ra) - rb;
    }
    return abs(length(p) - ra) - rb;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

// Bold modern geometric sans-serif glyphs for `exCode`, with calm subtle weightless levitation.
fn letter_xform(p: vec2<f32>, cx: f32, cy: f32, idx: f32, t: f32) -> vec2<f32> {
    let bob = sin(t * 1.25 - idx * 0.72) * 0.018;
    let tilt = sin(t * 0.85 - idx * 0.90) * 0.012;
    return rot2(p - vec2<f32>(cx, cy + bob), tilt);
}

fn sd_glyph_e(q: vec2<f32>, w: f32) -> f32 {
    let qs = vec2<f32>(q.x * 1.06, q.y);
    let ang = 0.54;
    let u = vec2<f32>(-cos(ang), -sin(ang));
    let v = vec2<f32>(-sin(ang), cos(ang));
    let pr = vec2<f32>(dot(qs, v), dot(qs, u));
    let sc = vec2<f32>(sin(2.68), cos(2.68));
    let arc = sd_arc(pr, sc, 0.255, w) / 1.04;
    let bar = sd_seg(q, vec2<f32>(-0.225, -0.015), vec2<f32>(0.225, -0.015)) - w * 0.86;
    return smin(arc, bar, 0.022);
}

fn sd_glyph_x(q: vec2<f32>, w: f32) -> f32 {
    let x1 = sd_seg(q, vec2<f32>(-0.21, -0.24), vec2<f32>(0.21, 0.26)) - w * 0.98;
    let x2 = sd_seg(q, vec2<f32>(0.21, -0.24), vec2<f32>(-0.21, 0.26)) - w * 0.98;
    return smin(x1, x2, 0.028);
}

fn sd_glyph_C(q: vec2<f32>, w: f32) -> f32 {
    let qs = vec2<f32>(q.x * 1.14, q.y);
    let pr = vec2<f32>(qs.y, -qs.x);
    let sc = vec2<f32>(sin(2.36), cos(2.36));
    return sd_arc(pr, sc, 0.375, w * 1.04) / 1.06;
}

fn sd_glyph_o(q: vec2<f32>, w: f32) -> f32 {
    let qs = vec2<f32>(q.x * 1.08, q.y);
    return (abs(length(qs) - 0.258) - w) / 1.04;
}

fn sd_glyph_d(q: vec2<f32>, w: f32) -> f32 {
    let qb = vec2<f32>((q.x + 0.04) * 1.08, q.y - 0.11);
    let bowl = (abs(length(qb) - 0.248) - w) / 1.04;
    let stem = sd_seg(q, vec2<f32>(0.20, -0.42), vec2<f32>(0.20, 0.36)) - w * 0.98;
    return smin(bowl, stem, 0.024);
}

fn sd_excode(p: vec2<f32>, t: f32) -> f32 {
    let w = 0.104;
    var d = sd_glyph_e(letter_xform(p, -1.80, 0.09, 0.0, t), w);
    d = min(d, sd_glyph_x(letter_xform(p, -1.10, 0.09, 1.0, t), w));
    d = min(d, sd_glyph_C(letter_xform(p, -0.32, -0.02, 2.0, t), w));
    d = min(d, sd_glyph_o(letter_xform(p, 0.46, 0.09, 3.0, t), w));
    d = min(d, sd_glyph_d(letter_xform(p, 1.18, -0.02, 4.0, t), w));
    d = min(d, sd_glyph_e(letter_xform(p, 1.88, 0.09, 5.0, t), w));
    return d;
}

fn env_sample(uv: vec2<f32>, t: f32, is_dark: bool) -> vec3<f32> {
    // Match the system Liquid Glass dark obsidian crystal + delicate refracted caustics.
    let w1 = exp(-pow((uv.y - (0.36 + 0.18 * sin(uv.x * 4.4 + t * 0.32))) * 10.0, 2.0));
    let w2 = exp(-pow((uv.y - (0.64 + 0.16 * cos(uv.x * 5.0 - t * 0.26))) * 11.0, 2.0));
    if (is_dark) {
        var c = mix(vec3<f32>(0.03, 0.04, 0.07), vec3<f32>(0.055, 0.045, 0.095), uv.x);
        c += vec3<f32>(0.22, 0.56, 0.94) * w1 * 0.24;
        c += vec3<f32>(0.54, 0.30, 0.88) * w2 * 0.20;
        return c;
    } else {
        var c = mix(vec3<f32>(0.78, 0.86, 0.96), vec3<f32>(0.92, 0.86, 0.94), uv.x);
        c += vec3<f32>(0.99, 0.99, 1.00) * w1 * 0.35;
        c += vec3<f32>(0.52, 0.78, 0.98) * w2 * 0.26;
        return c;
    }
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let is_dark = rune_param(0u) > 0.5;
    let tinted = rune_param(1u) > 0.5;
    let ior = clamp(rune_param(2u), 1.0, 2.2);
    let disp_param = clamp(rune_param(3u), 0.0, 1.0);
    let blur_01 = clamp(rune_param(4u), 0.0, 1.0);
    let t = max(u_rune.time, rune_param(8u));
    let ptr = vec2<f32>(rune_param(12u), rune_param(13u));
    let ptr_active = rune_param(15u);
    let press = clamp(rune_param(16u), 0.0, 1.0);

    // Map layer coordinates cleanly to SDF space [-2.40..+2.40] x [-0.70..+0.70].
    let scale = min(size.x / 4.80, size.y / 1.40);
    let p = (in.uv - vec2<f32>(0.5)) * size / max(scale, 1.0);
    let aa = 1.15 / max(scale, 1.0);

    let d = sd_excode(p, t);

    // Soft floating elevation shadow underneath each glass letter.
    let d_sh = sd_excode(p - vec2<f32>(0.015, 0.095), t);
    let sh_alpha = (1.0 - smoothstep(-0.02, 0.17, d_sh)) * select(0.14, 0.44, is_dark);

    if (d > aa) {
        if (sh_alpha <= 0.002) {
            return vec4<f32>(0.0);
        }
        return rune_from_srgb(vec4<f32>(vec3<f32>(0.01, 0.015, 0.03), sh_alpha));
    }

    let cov = 1.0 - smoothstep(-aa, aa, d);

    // Analytical finite-difference outward normal on each bold glass letter.
    let eps = max(0.006, aa * 0.75);
    let nx = sd_excode(p + vec2<f32>(eps, 0.0), t) - sd_excode(p - vec2<f32>(eps, 0.0), t);
    let ny = sd_excode(p + vec2<f32>(0.0, eps), t) - sd_excode(p - vec2<f32>(0.0, eps), t);
    let n_len = length(vec2<f32>(nx, ny));
    let n = select(vec2<f32>(0.0, -1.0), vec2<f32>(nx, ny) / n_len, n_len > 1e-5);

    // Thick 3D convex cylindrical glass stroke meniscus profile (matching system Liquid Glass).
    let stroke_r = 0.104;
    let depth = clamp(-d, 0.0, stroke_r);
    let u_prof = clamp(depth / stroke_r, 0.0, 1.0);
    let sin_i = (1.0 - u_prof) * (1.0 - u_prof * 0.28) * 0.92;
    let cos_i = sqrt(max(0.005, 1.0 - sin_i * sin_i));
    let ior_eff = 1.0 + (ior - 1.0) * 1.65;
    let sin_t = sin_i / ior_eff;
    let cos_t = sqrt(max(0.005, 1.0 - sin_t * sin_t));
    let deflect = clamp((sin_i / cos_i) - (sin_t / cos_t), 0.0, 2.2);

    // Refracted chromatic environment sampling (Cauchy R/G/B dispersion along curved edges).
    let shift = -n * deflect * 0.14 * (1.0 + 0.22 * press);
    let disp_s = (0.18 + 0.82 * disp_param) * 0.50;
    let r_col = env_sample(in.uv + shift * (1.0 - disp_s), t, is_dark).r;
    let g_col = env_sample(in.uv + shift, t, is_dark).g;
    let b_col = env_sample(in.uv + shift * (1.0 + disp_s), t, is_dark).b;
    var glass_rgb = vec3<f32>(r_col, g_col, b_col);

    // Frosted diffusion controlled by Blur slider (0..36 px) + Tinted variant.
    let frost_tint = select(vec3<f32>(0.97, 0.98, 1.0), vec3<f32>(0.80, 0.86, 0.96), is_dark);
    let frost_mix = blur_01 * 0.34 + select(0.0, 0.22, tinted);
    glass_rgb = mix(glass_rgb, frost_tint, frost_mix);

    // Physical Schlick Fresnel + system-style dark internal-refraction groove.
    let f0_r = (ior_eff - 1.0) / (ior_eff + 1.0);
    let f0 = f0_r * f0_r;
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - cos_i, 4.2);

    let light_dir = normalize(vec2<f32>(-0.58, -0.81));
    let shadow_dir = -light_dir;
    let l_face = max(dot(n, light_dir), 0.0);
    let s_face = max(dot(n, shadow_dir), 0.0);

    // Signature thick-glass dark refraction groove inside the outer bright rim.
    let groove = smoothstep(0.68, 0.18, u_prof) * smoothstep(0.05, 0.22, u_prof) * (0.24 + 0.26 * s_face);
    glass_rgb = glass_rgb * (1.0 - groove);

    // Living diagonal specular glint sweep + pearlescent edge shimmer gliding across `exCode`!
    let rim_angle = atan2(n.y, n.x);
    let diag_coord = in.uv.x * 1.4 + in.uv.y * 0.5;
    let glint_sweep = pow(0.5 + 0.5 * cos(diag_coord * 4.5 - t * 1.65), 10.0);
    let edge_flow = pow(0.5 + 0.5 * cos(rim_angle - t * 1.05 + in.uv.x * 3.0), 5.0);
    let rim_mask = smoothstep(0.32, 0.0, u_prof);
    let irid_tint = mix(
        vec3<f32>(0.74, 0.92, 1.00),
        vec3<f32>(0.94, 0.82, 1.00),
        0.5 + 0.5 * sin(in.uv.x * 5.0 - t * 1.15),
    );
    let shimmer = (edge_flow * 0.72 + glint_sweep * 0.65) * rim_mask * (0.45 + 0.50 * disp_param);

    // Crisp Apple Liquid Glass outer specular catchlights + inner bevel catchlight.
    let spec_top = smoothstep(0.24, 0.0, u_prof) * pow(l_face, 2.0) * 0.96;
    let bevel_top = smoothstep(0.52, 0.0, u_prof) * pow(l_face, 1.6) * 0.24;
    let spec_bot = smoothstep(0.22, 0.0, u_prof) * pow(s_face, 2.2) * 0.54;
    let rim_edge = smoothstep(0.11, 0.0, u_prof) * 0.16;
    let sweep_glint = glint_sweep * smoothstep(0.45, 0.0, u_prof) * 0.62;

    // Live cursor-reactive directional bevel specular glint (lights up edges facing the mouse!).
    var ptr_glint = 0.0;
    if (ptr_active > 0.5) {
        let win_px = in.pos.xy / max(u_rune.scale, 1.0);
        let ptr_d = win_px - ptr;
        let ptr_falloff = exp(-dot(ptr_d, ptr_d) / (150.0 * 150.0));
        let ptr_dir = normalize(ptr_d + vec2<f32>(0.0001));
        let edge_towards_ptr = pow(max(dot(n, -ptr_dir), 0.0), 1.8) * smoothstep(0.48, 0.0, u_prof);
        ptr_glint = ptr_falloff * (0.14 + 0.26 * press + edge_towards_ptr * (0.85 + 0.45 * press));
    }

    let white_hl = clamp(spec_top + bevel_top + spec_bot + rim_edge + sweep_glint + fresnel * 0.30 + ptr_glint, 0.0, 1.0);
    let col = clamp(glass_rgb + vec3<f32>(1.0) * white_hl + irid_tint * shimmer, vec3<f32>(0.0), vec3<f32>(1.0));

    // Crystal-transparent dark system glass interior with razor-bright luminous glints on the rims.
    let base_a = select(0.26, 0.16, is_dark) + blur_01 * 0.28 + select(0.0, 0.22, tinted);
    let out_a = clamp(base_a + white_hl * 0.82 + shimmer * 0.58, 0.0, 0.98) * cov;
    return rune_from_srgb(vec4<f32>(col, out_a));
}
"#;

fn glass_wordmark_spec() -> &'static ShaderSpec {
    GLASS_WORDMARK_SPEC.get_or_init(|| ShaderSpec::with_entry_point(GLASS_WORDMARK_WGSL, "fs_main"))
}

/// Renders the `exCode` brand wordmark itself as 3D transparent Liquid Glass SDF letters
/// with optical refraction, Cauchy RGB dispersion, shimmering rims, and floating drop shadow.
pub fn liquid_glass_wordmark(el: El, dark: bool, tinted: bool) -> El {
    let ior = if crate::excode_style::optical_shader() {
        crate::excode_style::glass_ior()
    } else {
        1.0
    };
    let disp = if crate::excode_style::optical_shader() {
        crate::excode_style::glass_dispersion()
    } else {
        0.0
    };
    let blur_01 = (crate::excode_style::glass_blur() / 36.0).clamp(0.0, 1.0);
    let uniforms = ShaderUniforms::new()
        .vec4([if dark { 1.0 } else { 0.0 }, if tinted { 1.0 } else { 0.0 }, ior, disp])
        .vec4([blur_01, 0.0, 0.0, 0.0])
        .live_vec4(ambient_time())
        .live_vec4(ptr_move())
        .live_vec4(spring_live());
    let shader = ElementShader::new(glass_wordmark_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, [0.0; 4], shader)
}

/// Attaches a GPU-rendered anti-aliased circular HSV Color Wheel shader with live selection ring.
pub fn color_wheel_surface(el: El, hue_deg: f32, sat: f32, val: f32) -> El {
    let uniforms = ShaderUniforms::new().vec4([hue_deg, sat.clamp(0.0, 1.0), val.clamp(0.05, 1.0), 0.0]);
    let shader = ElementShader::new(color_wheel_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, [999.0; 4], shader)
}

/// Full-window inert underlay shader for Material You (crisp zero-blur animated shapes) and
/// Apple Liquid Glass (luminous iOS 26 Light/Dark atmospheric wallpaper).
/// Because it runs on an inert underlay BELOW all UI, native subpixel fonts are never isolated
/// or degraded, and Liquid Glass `backdrop_blur` captures and refracts the live wallpaper.
pub fn ambient_backdrop_underlay(p: &Pal) -> Option<El> {
    let (mode, m3_intensity) = match skin() {
        ExcodeSkin::LiquidGlass => (if glass_tinted() { 3.0 } else { 2.0 }, 1.0),
        ExcodeSkin::MaterialYou => match crate::excode_style::m3_ambient_mode() {
            crate::excode_style::M3AmbientMode::Off => return None,
            crate::excode_style::M3AmbientMode::Subtle => (1.0, 0.55),
            crate::excode_style::M3AmbientMode::Expressive => (1.0, 1.0),
        },
        ExcodeSkin::Original => (crate::excode_style::ollie_animated_mode()?, 1.0),
    };
    let bg = straight_srgb(p.bg_base);
    let accent = straight_srgb(p.accent);
    let secondary = straight_srgb(p.row_active);
    let tertiary = straight_srgb(p.info);
    let uniforms = ShaderUniforms::new()
        .vec4([mode, if p.dark { 1.0 } else { 0.0 }, m3_intensity, 0.0])
        .vec4([bg[0], bg[1], bg[2], 1.0])
        .vec4([accent[0], accent[1], accent[2], 1.0])
        .vec4([secondary[0], secondary[1], secondary[2], 1.0])
        .live_vec4(ambient_time())
        .vec4([tertiary[0], tertiary[1], tertiary[2], 1.0]);
    let shader = ElementShader::new(ambient_bg_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    Some(
        rune::el()
            .key("excode-ambient-bg")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(Color::TRANSPARENT)
            .inert()
            .shader(shader),
    )
}

fn ptr_move() -> &'static Live<[f32; 4]> {
    PTR_MOVE.get_or_init(|| Live::new([720.0, 420.0, 0.35, 1.0]))
}

fn ptr_click() -> &'static Live<[f32; 4]> {
    PTR_CLICK.get_or_init(|| Live::new([720.0, 420.0, 0.0, 1.5]))
}

fn ptr_win() -> &'static Live<[f32; 4]> {
    PTR_WIN.get_or_init(|| Live::new([1440.0, 900.0, 0.0, 0.0]))
}

fn spring_live() -> &'static Live<[f32; 4]> {
    SPRING_LIVE.get_or_init(|| Live::new([0.0, 0.0, 1.0, 1.0]))
}

fn ambient_time() -> &'static Live<[f32; 4]> {
    AMBIENT_TIME.get_or_init(|| Live::new([0.0, 0.0, 0.0, 0.0]))
}

/// Advances the live clock uniform for the Material You animated wallpaper shader.
/// Returns `true` when Material You is active so the host keeps scheduling smooth animation frames.
pub fn tick_ambient() -> bool {
    if !crate::excode_style::has_animated_backdrop() {
        return false;
    }
    let start = AMBIENT_EPOCH.get_or_init(SystemTime::now);
    let secs = SystemTime::now()
        .duration_since(*start)
        .map(|d| d.as_secs_f32())
        .unwrap_or(0.0);
    ambient_time().set([secs, 0.0, 0.0, 0.0]);
    true
}

fn pointer_clock() -> &'static Mutex<PointerClock> {
    POINTER_CLOCK.get_or_init(|| {
        Mutex::new(PointerClock {
            x: 720.0,
            y: 420.0,
            t: 0.0,
            speed: 0.35,
        })
    })
}

fn physics() -> &'static Mutex<LiquidPhysicsState> {
    PHYSICS.get_or_init(|| Mutex::new(LiquidPhysicsState::new()))
}

fn backdrop_pointer() -> &'static Mutex<[f32; 4]> {
    BACKDROP_POINTER.get_or_init(|| Mutex::new([0.0, 0.0, 0.0, 0.0]))
}

fn backdrop_tone() -> &'static Mutex<(bool, bool)> {
    BACKDROP_TONE.get_or_init(|| Mutex::new((true, false)))
}

fn device_scale_cell() -> &'static Mutex<f32> {
    DEVICE_SCALE.get_or_init(|| Mutex::new(1.0))
}

/// Updates the active HiDPI scale factor so logical pointer coordinates map 1:1 to physical
/// framebuffer pixels in `backdrop_composite.wgsl`.
pub fn set_device_scale(scale: f32) {
    if scale.is_finite() && scale > 0.1 {
        *device_scale_cell().lock().unwrap_or_else(|e| e.into_inner()) = scale;
    }
}

fn current_device_scale() -> f32 {
    *device_scale_cell().lock().unwrap_or_else(|e| e.into_inner())
}

/// Forwards pointer position (logical px, scaled to physical px) and skin tone to the optical
/// backdrop shader while preserving the live spring-driven press impulse (prevents flicker).
pub fn sync_backdrop_fx_pointer(pointer_x: f32, pointer_y: f32, dark: bool, tinted: bool) {
    let scale = current_device_scale();
    let px = pointer_x * scale;
    let py = pointer_y * scale;
    let mut ptr = backdrop_pointer().lock().unwrap_or_else(|e| e.into_inner());
    ptr[0] = px;
    ptr[1] = py;
    let press = ptr[2];
    drop(ptr);
    *backdrop_tone().lock().unwrap_or_else(|e| e.into_inner()) = (dark, tinted);
    rune_render_fx::set_backdrop_fx(px, py, press, dark, tinted);
}

/// Forwards pointer position (logical px, scaled to physical px), explicit press pressure and skin
/// tone to the optical backdrop shader.
pub fn sync_backdrop_fx(pointer_x: f32, pointer_y: f32, press: f32, dark: bool, tinted: bool) {
    let scale = current_device_scale();
    let px = pointer_x * scale;
    let py = pointer_y * scale;
    *backdrop_pointer().lock().unwrap_or_else(|e| e.into_inner()) = [px, py, press, 0.0];
    *backdrop_tone().lock().unwrap_or_else(|e| e.into_inner()) = (dark, tinted);
    rune_render_fx::set_backdrop_fx(px, py, press, dark, tinted);
}

/// Refreshes dark/tinted backdrop parameters without waiting for the next pointer event.
pub fn sync_backdrop_fx_palette(dark: bool, tinted: bool) {
    *backdrop_tone().lock().unwrap_or_else(|e| e.into_inner()) = (dark, tinted);
    let p = *backdrop_pointer().lock().unwrap_or_else(|e| e.into_inner());
    rune_render_fx::set_backdrop_fx(p[0], p[1], p[2], dark, tinted);
}

/// Releases any active press impulse so springs return smoothly to rest.
pub fn release_pointer() {
    let mut state = physics().lock().unwrap_or_else(|e| e.into_inner());
    state.set_pressed(false);
    state.smin_k.set_target(6.0);
}

/// Advances `LiquidPhysicsState` springs while active; returns `true` only while still moving
/// so callers can stop scheduling ticks once settled (0% idle CPU).
pub fn tick_physics(dt: f32) -> bool {
    let mut state = physics().lock().unwrap_or_else(|e| e.into_inner());
    if state.is_settled() {
        return false;
    }
    state.update(dt.clamp(0.001, 0.05));
    if state.press.target > 0.5 && state.press.value >= 0.85 {
        state.set_pressed(false);
    }
    if state.smin_k.target >= 18.0 && state.smin_k.value >= 14.0 {
        state.smin_k.set_target(6.0);
    }
    let press_val = state.press.value;
    spring_live().set([
        press_val,
        state.smin_k.value,
        state.stretch.x.value,
        state.stretch.y.value,
    ]);
    let moving = !state.is_settled();
    drop(state);
    let mut ptr = backdrop_pointer().lock().unwrap_or_else(|e| e.into_inner());
    if (ptr[2] - press_val).abs() > 0.001 {
        ptr[2] = press_val;
        let (dark, tinted) = *backdrop_tone().lock().unwrap_or_else(|e| e.into_inner());
        rune_render_fx::set_backdrop_fx(ptr[0], ptr[1], press_val, dark, tinted);
    }
    moving
}

/// Updates the live per-element pointer position, click pulse, window size and the
/// spring physics state (logical pixels).
pub fn update_pointer(x: f32, y: f32, w: f32, h: f32, click: bool) {
    let ww = if w.is_finite() { w.max(1.0) } else { 1440.0 };
    let hh = if h.is_finite() { h.max(1.0) } else { 900.0 };
    let win = ptr_win();
    let next_win = [ww, hh, 0.0, 0.0];
    if win.get() != next_win {
        win.set(next_win);
    }
    let start = POINTER_EPOCH.get_or_init(SystemTime::now);
    let now = 1.5 + SystemTime::now().duration_since(*start).map(|d| d.as_secs_f32()).unwrap_or(0.0);
    let mut clock = pointer_clock().lock().unwrap_or_else(|e| e.into_inner());
    let dt = (now - clock.t).clamp(0.0001, 0.05);
    let dx = x - clock.x;
    let dy = y - clock.y;
    let dist = (dx * dx + dy * dy).sqrt();
    let vx = if clock.t > 0.0 { dx / dt } else { 0.0 };
    let vy = if clock.t > 0.0 { dy / dt } else { 0.0 };
    if clock.t > 0.0 {
        let raw = (dist / dt / 1200.0).clamp(0.0, 1.5);
        clock.speed = clock.speed * 0.7 + raw * 0.3;
    }
    clock.x = x;
    clock.y = y;
    clock.t = now;
    let active = if x.is_finite() && y.is_finite() { 1.0 } else { 0.0 };
    ptr_move().set([x, y, clock.speed.clamp(0.0, 1.5), active]);
    let live_click = ptr_click();
    if click {
        live_click.set([x, y, now, now]);
    } else {
        let current = live_click.get();
        live_click.set([current[0], current[1], current[2], now]);
    }

    let mut state = physics().lock().unwrap_or_else(|e| e.into_inner());
    state.pos.set_target([x, y]);
    state.set_velocity(if active > 0.5 { vx } else { 0.0 }, if active > 0.5 { vy } else { 0.0 });
    if click {
        state.set_pressed(true);
        state.smin_k.set_target(18.0);
    } else {
        state.smin_k.set_target(if active > 0.5 { 6.0 } else { 0.0 });
    }
    state.update(dt);
    if click && state.press.value >= 0.85 {
        state.set_pressed(false);
    }
    if state.smin_k.value >= 14.0 && state.smin_k.target >= 18.0 {
        state.smin_k.set_target(if active > 0.5 { 6.0 } else { 0.0 });
    }
    spring_live().set([
        state.press.value,
        state.smin_k.value,
        state.stretch.x.value,
        state.stretch.y.value,
    ]);
}

/// Prepend an inert shader underlay below all content so native text stays crisp.
/// `corners` are rune-ordered `[top_left, top_right, bottom_right, bottom_left]`.
fn attach_underlay(mut el: El, corners: [f32; 4], shader: ElementShader) -> El {
    let underlay = rune::el()
        .key("excode-fx-bg")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .corners(corners)
        .fill(Color::TRANSPARENT)
        .inert()
        .shader(shader);
    el.children.insert(0, underlay);
    el
}

/// Achromatic crystal glass tint: Clear is white 0.07 Dark / 0.24 Light;
/// Tinted is neutral graphite 0.42 Dark / neutral white 0.58 Light.
/// Straight sRGB-encoded RGBA for shader params consumed by `rune_from_srgb`.
fn straight_srgb(color: Color) -> [f32; 4] {
    if color.a <= 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let premul = color.premul_srgb(1.0);
    [premul[0] / color.a, premul[1] / color.a, premul[2] / color.a, color.a]
}

/// Floating elevation shadow cast beneath Liquid Glass surfaces so panels, pills and droplets
/// visibly float above the background (iOS 26 / OriginOS 7 depth hierarchy).
fn glass_shadow(dark: bool) -> rune::Shadow {
    if dark {
        rune::Shadow {
            x: 0.0,
            y: 8.0,
            blur: 22.0,
            color: Color::BLACK.alpha(0.38),
            ..rune::Shadow::default()
        }
    } else {
        rune::Shadow {
            x: 0.0,
            y: 6.0,
            blur: 16.0,
            color: Color::srgb(0x0F172A).alpha(0.14),
            ..rune::Shadow::default()
        }
    }
}

/// Wraps a Liquid Glass surface in native `El::backdrop_blur` over live content
/// (refracted by the local `rune-render-fx` backdrop composite) with directional contact shadow.
pub fn glass_surface(el: El, radius: f32, dark: bool, tinted: bool, _accent: Color) -> El {
    glass_layer(el, [radius; 4], dark, tinted, None, false)
}

/// Liquid Glass surface for CTA buttons (Submit, New Session) that preserves a translucent
/// accent fill while keeping optical refraction and directional contact shadow.
pub fn glass_accent_surface(el: El, radius: f32, dark: bool, tinted: bool, accent: Color) -> El {
    glass_layer(el, [radius; 4], dark, tinted, Some(accent), false)
}

/// Liquid Glass surface for focusable inputs/containers that preserves any existing border
/// (such as `border_focus` rings).
pub fn glass_input_surface(el: El, radius: f32, dark: bool, tinted: bool) -> El {
    glass_layer(el, [radius; 4], dark, tinted, None, true)
}

/// Floating overlay (session header, bottom sheet): native refractive glass with explicit
/// per-corner radii in rune order `[top_left, top_right, bottom_right, bottom_left]`.
pub fn glass_overlay(el: El, corners: [f32; 4], dark: bool, tinted: bool) -> El {
    glass_layer(el, corners, dark, tinted, None, false)
}

fn glass_layer(mut el: El, corners: [f32; 4], dark: bool, tinted: bool, accent_tint: Option<Color>, keep_border: bool) -> El {
    if !is_liquid_glass() {
        return el;
    }
    el = el.corners(corners);
    let cfg_blur = crate::excode_style::glass_blur();
    let blur_t = (cfg_blur / 36.0).clamp(0.0, 1.0);
    let is_pill = corners.iter().all(|&r| r >= 900.0);
    let surface = if let Some(accent) = accent_tint {
        // Translucent jewel-tinted crystal glass for CTA buttons (never opaque solid plastic).
        accent.alpha(if dark { 0.22 + blur_t * 0.12 } else { 0.16 + blur_t * 0.12 })
    } else if is_pill {
        // Crystal-clear dark-neutral lens capsule (matches popover gliding highlight pill:
        // deep transparent glass with crisp refracted backdrop & razor-sharp text contrast).
        match (dark, tinted) {
            (true, false) => Color::srgb_u8(14, 17, 24).alpha(0.22 + blur_t * 0.16),
            (true, true) => Color::srgb_u8(16, 20, 30).alpha(0.46 + blur_t * 0.18),
            (false, false) => Color::srgb_u8(248, 250, 255).alpha(0.30 + blur_t * 0.20),
            (false, true) => Color::srgb_u8(244, 247, 254).alpha(0.54 + blur_t * 0.18),
        }
    } else {
        // Unified deep obsidian crystal glass for panels, composer, cards, sidebar & overlays
        // (same optical material as `glass_popover_surface`, never milky white wash).
        match (dark, tinted) {
            (true, false) => Color::srgb_u8(14, 17, 24).alpha(0.52 + blur_t * 0.24),
            (true, true) => Color::srgb_u8(16, 20, 30).alpha(0.68 + blur_t * 0.22),
            (false, false) => Color::srgb_u8(248, 250, 255).alpha(0.58 + blur_t * 0.24),
            (false, true) => Color::srgb_u8(244, 247, 254).alpha(0.74 + blur_t * 0.18),
        }
    };
    el.vis.fill = surface;
    if !keep_border {
        el.vis.set_border(0.0, Color::TRANSPARENT);
    }
    let optical = crate::excode_style::optical_shader();
    if cfg_blur <= 0.5 && !optical {
        return el.box_shadow(glass_shadow(dark));
    }
    // At <= 0.5 px sigma, `rune-render-fx` samples the sharp unblurred backdrop directly so
    // IOR lens refraction & RGB chromatic dispersion are razor-sharp; > 0.5 px applies real blur.
    let sigma = if cfg_blur <= 0.5 {
        0.5
    } else if tinted {
        cfg_blur.max(2.0)
    } else {
        (cfg_blur * 0.85).max(1.2)
    };
    el.backdrop_blur(BackdropBlur::new(sigma)).box_shadow(glass_shadow(dark))
}

/// Frosted overlay surface for popovers, dialogs, settings windows, toasts and sheets above content:
/// respects Clear (airy crystal glass) vs Tinted (deeper frosted glass) in both Dark and Light modes.
pub fn glass_popover_surface(mut el: El, radius: f32, dark: bool) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let tinted = glass_tinted();
    let cfg_blur = crate::excode_style::glass_blur();
    let blur_t = (cfg_blur / 36.0).clamp(0.0, 1.0);
    let optical = crate::excode_style::optical_shader();
    let fill = match (dark, tinted) {
        (true, false) => Color::srgb_u8(14, 17, 24).alpha(0.58 + blur_t * 0.26),
        (true, true) => Color::srgb_u8(16, 20, 30).alpha(0.72 + blur_t * 0.20),
        (false, false) => Color::srgb_u8(248, 250, 255).alpha(0.64 + blur_t * 0.24),
        (false, true) => Color::srgb_u8(244, 247, 254).alpha(0.76 + blur_t * 0.18),
    };
    let blur = if cfg_blur <= 0.5 {
        0.5
    } else if tinted {
        cfg_blur.max(2.0)
    } else {
        (cfg_blur * 0.85).max(1.2)
    };
    el.vis.fill = fill;
    el.vis.set_border(0.0, Color::TRANSPARENT);
    let base = el.radius(radius).clip_rounded(radius).box_shadow(glass_shadow(dark));
    if cfg_blur <= 0.5 && !optical { base } else { base.backdrop_blur(BackdropBlur::new(blur)) }
}

/// Liquid Glass 3D convex lens capsule with thin luminous glass rim, Snell's law edge refraction,
/// Schlick Fresnel and 3D internal groove — identical to the signature popover gliding highlight pill,
/// using the real theme `dark` flag for maximum text contrast.
pub fn glass_lens_capsule(el: El, dark: bool) -> El {
    glass_lens_capsule_radius(el, dark, 999.0)
}

/// Same 3D convex glass lens as [`glass_lens_capsule`], with an explicit corner radius (e.g.
/// `14.0` for tall settings rows so pill end-caps do not cut into text).
pub fn glass_lens_capsule_radius(el: El, dark: bool, radius: f32) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let rim = if dark {
        Color::WHITE.alpha(0.28)
    } else {
        Color::WHITE.alpha(0.76)
    };
    glass_layer(el.border(1.0, rim), [radius; 4], dark, glass_tinted(), None, true)
}

/// Pure crystal magnifying water-droplet lens for interactive drag thumbs (OriginOS / iOS 26
/// draggable segmented controls): ultra-transparent interior with razor-sharp unblurred backdrop
/// refraction, convex magnification, Cauchy RGB chromatic rim dispersion and floating shadow.
pub fn glass_magnifier_droplet(mut el: El, dark: bool) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let rim = if dark {
        Color::WHITE.alpha(0.46)
    } else {
        Color::WHITE.alpha(0.88)
    };
    el = el.radius(999.0).border(1.25, rim);
    el.vis.fill = if dark {
        Color::WHITE.alpha(0.03)
    } else {
        Color::WHITE.alpha(0.08)
    };
    let optical = crate::excode_style::optical_shader();
    if !optical {
        return el.box_shadow(glass_shadow(dark));
    }
    // Always sample sharp unblurred backdrop (sigma = 0.5) so labels underneath magnify crisply
    // with vivid Snell refraction & RGB dispersion along the curved droplet edge.
    el.backdrop_blur(BackdropBlur::new(0.5)).box_shadow(glass_shadow(dark))
}

/// Liquid Glass pill search input surface: deep obsidian crystal glass with crisp glass rim
/// (or soft glowing accent rim when focused), replacing flat grey search boxes.
pub fn glass_search_pill(el: El, dark: bool, focused: bool, accent: Color) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let rim = if focused {
        accent.alpha(if dark { 0.62 } else { 0.56 })
    } else if dark {
        Color::WHITE.alpha(0.22)
    } else {
        Color::WHITE.alpha(0.72)
    };
    glass_input_surface(
        el.radius(999.0).border(1.0, rim),
        999.0,
        dark,
        glass_tinted(),
    )
}

/// Shared state for a single gliding Liquid Glass hover lens lane (`Spring::new(0.32, 0.32)`).
struct GlideLane {
    container_origin: Cell<[f32; 2]>,
    container_rect: Live<[f32; 4]>,
    last_rect: Cell<[f32; 4]>,
    rect: Live<[f32; 4]>,
    opacity: Live<f32>,
    primed: Cell<bool>,
}

impl GlideLane {
    fn new() -> Self {
        Self {
            container_origin: Cell::new([0.0, 0.0]),
            container_rect: Live::new([0.0; 4]),
            last_rect: Cell::new([0.0; 4]),
            rect: Live::new([0.0, 0.0, 0.0, 0.0]),
            opacity: Live::new(0.0),
            primed: Cell::new(false),
        }
    }

    fn move_to(&self, target: [f32; 4]) {
        if target[2] <= 1.0 || target[3] <= 1.0 {
            return;
        }
        if !self.primed.get() {
            self.rect.snap(target);
            self.last_rect.set(target);
            self.primed.set(true);
        } else {
            let prev = self.last_rect.get();
            if (target[0] - prev[0]).abs() > 0.5
                || (target[1] - prev[1]).abs() > 0.5
                || (target[2] - prev[2]).abs() > 0.5
                || (target[3] - prev[3]).abs() > 0.5
            {
                self.rect.set(target);
                self.last_rect.set(target);
            }
        }
        self.opacity.set(1.0);
    }
}

/// Shared state for a fixed-slot Y-axis gliding Liquid Glass lens (menus, popovers, lists with
/// keyboard navigation + hover).
struct SlotGlideLane {
    pos: Live<[f32; 2]>,
    primed: Cell<bool>,
}

impl SlotGlideLane {
    fn new() -> Self {
        Self {
            pos: Live::new([0.0, 0.0]),
            primed: Cell::new(false),
        }
    }
}

thread_local! {
    /// True while the user is actively dragging a Liquid Glass slider or segmented droplet so
    /// surrounding `glass_glide_container` hover lanes keep focus locked on the active row even
    /// if the pointer drifts vertically onto a neighbor.
    static ACTIVE_DRAG: Cell<bool> = const { Cell::new(false) };
}

pub fn set_active_drag(active: bool) {
    ACTIVE_DRAG.with(|f| f.set(active));
}

pub fn is_active_drag() -> bool {
    ACTIVE_DRAG.with(Cell::get)
}

fn glide_lane(lane_id: &str) -> Rc<GlideLane> {
    thread_local! {
        static LANES: RefCell<HashMap<String, Rc<GlideLane>>> = RefCell::new(HashMap::new());
    }
    LANES.with(|lanes| {
        if let Some(existing) = lanes.borrow().get(lane_id) {
            return existing.clone();
        }
        let lane = Rc::new(GlideLane::new());
        lanes.borrow_mut().insert(lane_id.to_owned(), lane.clone());
        lane
    })
}

fn slot_glide_lane(lane_id: &'static str) -> Rc<SlotGlideLane> {
    thread_local! {
        static SLOTS: RefCell<HashMap<&'static str, Rc<SlotGlideLane>>> = RefCell::new(HashMap::new());
    }
    SLOTS.with(|lanes| {
        lanes
            .borrow_mut()
            .entry(lane_id)
            .or_insert_with(|| Rc::new(SlotGlideLane::new()))
            .clone()
    })
}

fn chain_pointer_move(mut el: El, f: impl Fn(rune::PointerEvent) + 'static) -> El {
    let prev = el.handlers.on_pointer_move.take();
    if let Some(prev) = prev {
        el.handlers.on_pointer_move = Some(Rc::new(move |states, ev, tx| {
            prev(states, ev, tx);
            f(ev);
        }));
        el
    } else {
        el.on_pointer_move_any(move |ev, tx| {
            tx.live_only();
            f(ev);
        })
    }
}

fn chain_hover_change(mut el: El, f: impl Fn(bool) + 'static) -> El {
    let prev = el.handlers.on_hover_change.take();
    if let Some(prev) = prev {
        el.handlers.on_hover_change = Some(Rc::new(move |states, inside, tx| {
            prev(states, inside, tx);
            f(inside);
        }));
        el
    } else {
        el.on_hover_change_any(move |inside, tx| {
            tx.live_only();
            f(inside);
        })
    }
}

/// Turns any container (list, sidebar, nav group, tab strip, toolbar, settings card, popover)
/// into a gliding Liquid Glass lens host: a single inert 3D glass lens capsule sits underneath
/// its children and glides smoothly (`Spring::new(0.32, 0.32)`) to every [`glass_glide_item`]
/// under the pointer with zero view rebuilds (`tx.live_only()`).
pub fn glass_glide_container(lane_id: &str, container: El, dark: bool) -> El {
    glass_glide_container_radius(lane_id, container, dark, 999.0)
}

/// Same as [`glass_glide_container`], with an explicit corner radius for the gliding lens
/// (e.g. `14.0` for tall settings cards).
pub fn glass_glide_container_radius(lane_id: &str, mut container: El, dark: bool, radius: f32) -> El {
    if !is_liquid_glass() {
        return container;
    }
    let lane = glide_lane(lane_id);
    let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
    let spring = if anim { Spring::new(0.32, 0.32) } else { Spring::NONE };
    let fade = if anim { Spring::new(0.18, 0.0) } else { Spring::NONE };

    let lens = el()
        .key(format!("glass-glide-{lane_id}"))
        .absolute(0.0, 0.0)
        .size(1.0, 1.0)
        .radius(radius)
        .inert()
        .a11y_hidden()
        .transition(rune::Transition::none())
        .live_rect(lane.rect.smooth(spring))
        .live_opacity(lane.opacity.smooth(fade));
    let lens = glass_lens_capsule_radius(lens, dark, radius);
    container.children.insert(0, lens);

    if container.handlers.drawn_rect.is_none() {
        container = container.drawn_rect_into(&lane.container_rect);
    }

    let lane_move = lane.clone();
    container = chain_pointer_move(container, move |ev| {
        if is_active_drag() {
            return;
        }
        lane_move.container_origin.set([ev.window_x - ev.x, ev.window_y - ev.y]);
    });
    let lane_leave = lane;
    chain_hover_change(container, move |inside| {
        if is_active_drag() {
            return;
        }
        if !inside {
            lane_leave.opacity.set(0.0);
            lane_leave.primed.set(false);
        }
    })
}

/// Computes the OriginOS / iOS 26 volume-preserving liquid droplet `[x, y, w, h]` during a drag
/// along a segmented pill track:
/// - In free travel across the middle, velocity `vx` stretches width and slightly flattens height.
/// - When pushed against or past the left/right edges, the droplet **squishes horizontally**
///   (narrower width, pinned softly against the boundary) and **bulges vertically** (taller height)
///   like a real water drop compressing against a wall.
pub fn droplet_drag_rect(pointer_x: f32, vx: f32, seg_w: f32, track_w: f32, track_h: f32) -> [f32; 4] {
    let base_w = (seg_w + 14.0).min(track_w + 12.0);
    let base_h = track_h + 6.0;
    let edge_bleed = 3.0;
    let min_x = -edge_bleed;
    let max_x = (track_w - base_w + edge_bleed).max(min_x);
    let raw_x = pointer_x - base_w * 0.5;

    let over_left = (min_x - raw_x).max(0.0);
    let over_right = (raw_x - max_x).max(0.0);
    let over = over_left.max(over_right);

    // Smooth asymptotic saturation (0..1) so the droplet squishes elastically without collapsing.
    let squash_t = over / (over + 42.0);
    let free_t = 1.0 - squash_t;

    // Velocity stretch in the middle; horizontal compression + vertical bulge at the edges.
    let vel_stretch = vx.abs() * 0.48 * free_t;
    let vel_flatten = vx.abs() * 0.16 * free_t;
    let edge_shrink = base_w * 0.30 * squash_t;
    let edge_bulge = 15.0 * squash_t;

    let min_w = (base_w * 0.66).max(28.0);
    let drop_w = (base_w + vel_stretch - edge_shrink).clamp(min_w, track_w + 18.0);
    let drop_h = (base_h + edge_bulge - vel_flatten).clamp(track_h - 2.0, track_h + 22.0);
    let drop_y = track_h * 0.5 - drop_h * 0.5;

    let drop_x = if over_left > 0.0 {
        // Outer left edge yields slightly past the boundary; right side compresses inward.
        min_x - 7.0 * squash_t
    } else if over_right > 0.0 {
        // Outer right edge yields slightly past the boundary; left side compresses inward.
        (max_x + base_w + 7.0 * squash_t) - drop_w
    } else {
        (pointer_x - drop_w * 0.5).clamp(min_x, (track_w - drop_w + edge_bleed).max(min_x))
    };

    [drop_x, drop_y, drop_w, drop_h]
}

const POP_DROPS: usize = 12;
/// Horizontal overscroll distance (in points past the track edge) at which releasing pops the bubble.
pub const BUBBLE_POP_THRESHOLD: f32 = 58.0;

struct BubblePopState {
    ring_rect: Live<[f32; 4]>,
    ring_opacity: Live<f32>,
    rects: [Live<[f32; 4]>; POP_DROPS],
    opacities: [Live<f32>; POP_DROPS],
}

impl BubblePopState {
    fn new() -> Self {
        Self {
            ring_rect: Live::new([0.0, 0.0, 20.0, 20.0]),
            ring_opacity: Live::new(0.0),
            rects: std::array::from_fn(|_| Live::new([0.0, 0.0, 8.0, 8.0])),
            opacities: std::array::from_fn(|_| Live::new(0.0)),
        }
    }

    /// Fires a vivid bubble-pop burst: an expanding luminous shockwave ring plus 12 glass
    /// droplets of mixed sizes spraying outward in all directions (biased toward `dir_x`) and
    /// lingering long enough to clearly see each droplet fly and evaporate.
    fn trigger(&self, cx: f32, cy: f32, dir_x: f32) {
        // 1. Expanding burst ring right from the popping bubble's center.
        self.ring_rect.snap([cx - 16.0, cy - 16.0, 32.0, 32.0]);
        self.ring_rect.set([cx - 46.0, cy - 42.0, 92.0, 84.0]);
        self.ring_opacity.snap(0.95);
        self.ring_opacity.set(0.0);

        // 2. 12 droplets: (vx_bias, vy, start_size, distance) — larger drops stay closer,
        // fine mist sprays further outward with a slight upward/downward scatter.
        const SPECS: [(f32, f32, f32, f32); POP_DROPS] = [
            (0.95, -0.55, 11.5, 58.0),
            (1.15, -0.18, 8.0, 78.0),
            (1.20, 0.22, 13.0, 52.0),
            (0.90, 0.62, 7.5, 72.0),
            (0.45, -1.05, 9.5, 56.0),
            (0.35, 1.02, 10.5, 50.0),
            (0.75, -0.88, 6.0, 82.0),
            (0.70, 0.90, 6.5, 76.0),
            (-0.42, -0.92, 8.5, 48.0),
            (-0.50, 0.85, 7.0, 52.0),
            (-0.85, -0.25, 6.0, 44.0),
            (-0.78, 0.35, 9.0, 40.0),
        ];
        for (i, &(vx, vy, sz, dist)) in SPECS.iter().enumerate() {
            // Start slightly offset along the bubble's rim so droplets visibly burst from its shell.
            let sx = cx + dir_x * vx * 8.0;
            let sy = cy + vy * 7.0;
            let dx = dir_x * vx * dist;
            let dy = vy * dist + 6.0; // subtle gravity pull
            let end_sz = (sz * 0.22).max(2.0);
            self.rects[i].snap([sx - sz * 0.5, sy - sz * 0.5, sz, sz]);
            self.rects[i].set([sx + dx - end_sz * 0.5, sy + dy - end_sz * 0.5, end_sz, end_sz]);
            self.opacities[i].snap(1.0);
            self.opacities[i].set(0.0);
        }
    }

    fn build_els(&self, prefix: &str, dark: bool) -> Vec<El> {
        let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
        let ring_move = if anim { Spring::new(0.34, 0.08) } else { Spring::NONE };
        let ring_fade = if anim { Spring::new(0.28, 0.0) } else { Spring::NONE };
        let drop_move = if anim { Spring::new(0.50, 0.14) } else { Spring::NONE };
        let drop_fade = if anim { Spring::new(0.56, 0.0) } else { Spring::NONE };

        let ring_rim = if dark { Color::WHITE.alpha(0.88) } else { Color::WHITE.alpha(0.98) };
        let drop_rim = if dark { Color::WHITE.alpha(0.94) } else { Color::WHITE.alpha(1.0) };
        let drop_fill = if dark { Color::WHITE.alpha(0.52) } else { Color::WHITE.alpha(0.82) };
        let drop_glow = rune::Shadow {
            y: 1.0,
            blur: 6.0,
            color: if dark { Color::WHITE.alpha(0.35) } else { Color::BLACK.alpha(0.18) },
            ..rune::Shadow::default()
        };

        let mut out = Vec::with_capacity(POP_DROPS + 1);
        out.push(
            el().key(format!("{prefix}-pop-ring"))
                .absolute(0.0, 0.0)
                .size(1.0, 1.0)
                .radius(999.0)
                .fill(Color::TRANSPARENT)
                .border(2.0, ring_rim)
                .box_shadow(drop_glow)
                .inert()
                .a11y_hidden()
                .transition(rune::Transition::none())
                .live_rect(self.ring_rect.smooth(ring_move))
                .live_opacity(self.ring_opacity.smooth(ring_fade)),
        );
        for i in 0..POP_DROPS {
            out.push(
                el().key(format!("{prefix}-pop-{i}"))
                    .absolute(0.0, 0.0)
                    .size(1.0, 1.0)
                    .radius(999.0)
                    .fill(drop_fill)
                    .border(1.5, drop_rim)
                    .box_shadow(drop_glow)
                    .inert()
                    .a11y_hidden()
                    .transition(rune::Transition::none())
                    .live_rect(self.rects[i].smooth(drop_move))
                    .live_opacity(self.opacities[i].smooth(drop_fade)),
            );
        }
        out
    }
}

fn bubble_pop_state(id: &str) -> Rc<BubblePopState> {
    thread_local! {
        static POPS: RefCell<HashMap<String, Rc<BubblePopState>>> = RefCell::new(HashMap::new());
    }
    POPS.with(|map| {
        let mut m = map.borrow_mut();
        if let Some(s) = m.get(id) {
            return s.clone();
        }
        let s = Rc::new(BubblePopState::new());
        m.insert(id.to_owned(), s.clone());
        s
    })
}

/// Returns the splash-droplet overlay elements for a draggable control keyed by `id`.
pub fn bubble_pop_overlay(id: &str, dark: bool) -> Vec<El> {
    bubble_pop_state(id).build_els(id, dark)
}

/// Triggers the bubble-pop splash animation for `id` at local `(cx, cy)` toward `dir_x` (`-1.0`/`+1.0`).
pub fn trigger_bubble_pop(id: &str, cx: f32, cy: f32, dir_x: f32) {
    bubble_pop_state(id).trigger(cx, cy, dir_x);
}

/// Computes horizontal overscroll `(over_dist, dir_x)` past the left/right edges of a track.
pub fn droplet_overscroll(pointer_x: f32, base_w: f32, track_w: f32) -> (f32, f32) {
    let min_x = -3.0;
    let max_x = (track_w - base_w + 3.0).max(min_x);
    let raw_x = pointer_x - base_w * 0.5;
    let over_left = (min_x - raw_x).max(0.0);
    let over_right = (raw_x - max_x).max(0.0);
    if over_left >= over_right {
        (over_left, -1.0)
    } else {
        (over_right, 1.0)
    }
}

struct SegmentedDragState {
    track_rect: Live<[f32; 4]>,
    rest_rect: Live<[f32; 4]>,
    rest_opacity: Live<f32>,
    drag_rect: Live<[f32; 4]>,
    drag_opacity: Live<f32>,
    dragging: Cell<bool>,
    drag_moved: Cell<bool>,
    primed: Cell<bool>,
    last_idx: Cell<usize>,
    last_len: Cell<usize>,
}

impl SegmentedDragState {
    fn new() -> Self {
        Self {
            track_rect: Live::new([0.0; 4]),
            rest_rect: Live::new([3.0, 3.0, 64.0, 28.0]),
            rest_opacity: Live::new(1.0),
            drag_rect: Live::new([3.0, 3.0, 64.0, 28.0]),
            drag_opacity: Live::new(0.0),
            dragging: Cell::new(false),
            drag_moved: Cell::new(false),
            primed: Cell::new(false),
            last_idx: Cell::new(0),
            last_len: Cell::new(0),
        }
    }
}

fn segmented_drag_state(id: &str) -> Rc<SegmentedDragState> {
    thread_local! {
        static STATES: RefCell<HashMap<String, Rc<SegmentedDragState>>> = RefCell::new(HashMap::new());
    }
    STATES.with(|map| {
        let mut m = map.borrow_mut();
        if let Some(s) = m.get(id) {
            return s.clone();
        }
        let s = Rc::new(SegmentedDragState::new());
        m.insert(id.to_owned(), s.clone());
        s
    })
}

fn segmented_metrics(weights: &[f32], track_w: f32) -> Vec<(f32, f32)> {
    const PAD: f32 = 3.0;
    const GAP: f32 = 2.0;
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let total_w: f32 = weights.iter().sum::<f32>().max(1.0);
    let inner_w = (track_w - PAD * 2.0 - GAP * (n.saturating_sub(1) as f32)).max(1.0);
    let mut out = Vec::with_capacity(n);
    let mut x = PAD;
    for &wt in weights {
        let w = inner_w * (wt / total_w);
        out.push((x, w));
        x += w + GAP;
    }
    out
}

fn segmented_index_at(segs: &[(f32, f32)], x: f32) -> usize {
    if segs.is_empty() {
        return 0;
    }
    for (i, &(sx, sw)) in segs.iter().enumerate() {
        if x < sx + sw + 1.0 {
            return i;
        }
    }
    segs.len() - 1
}

/// Smoothly interpolates segment width at `x` across adjacent segment centers so the magnifying
/// droplet never jumps in width when gliding across differently sized labels.
pub fn interpolated_seg_w(segs: &[(f32, f32)], x: f32) -> f32 {
    if segs.is_empty() {
        return 64.0;
    }
    if segs.len() == 1 {
        return segs[0].1;
    }
    let first_c = segs[0].0 + segs[0].1 * 0.5;
    if x <= first_c {
        return segs[0].1;
    }
    for pair in segs.windows(2) {
        let c0 = pair[0].0 + pair[0].1 * 0.5;
        let c1 = pair[1].0 + pair[1].1 * 0.5;
        if x <= c1 {
            let t = ((x - c0) / (c1 - c0).max(1.0)).clamp(0.0, 1.0);
            return pair[0].1 + (pair[1].1 - pair[0].1) * t;
        }
    }
    segs[segs.len() - 1].1
}

/// Reusable OriginOS / iOS 26 draggable Liquid Glass segmented control:
/// a crystal 3D pill rests behind the active label and morphs into a magnifying water droplet
/// **above** the labels on press/drag with edge-squish physics (`droplet_drag_rect`).
pub fn glass_segmented_control<H: 'static>(
    p: &Pal,
    id: &'static str,
    labels: &[&str],
    active_idx: usize,
    on_select: impl Fn(&mut H, usize, &mut rune::Tx) + 'static,
) -> El {
    let n = labels.len();
    let active_idx = active_idx.min(n.saturating_sub(1));
    let state = segmented_drag_state(id);
    let weights: Vec<f32> = labels.iter().map(|l| l.chars().count() as f32 + 3.5).collect();
    let est_w: f32 = labels.iter().map(|l| l.chars().count() as f32 * 7.6 + 26.0).sum::<f32>().max(120.0);
    let drawn_w = state.track_rect.get()[2];
    let track_w = rune::memo::layout_size(id)
        .map(|sz| sz[0])
        .filter(|&w| w > 1.0)
        .or_else(|| (drawn_w > 1.0).then_some(drawn_w))
        .unwrap_or(est_w);
    let track_h = 34.0_f32;
    let segs = segmented_metrics(&weights, track_w);
    let (ax, aw) = segs.get(active_idx).copied().unwrap_or((3.0, 64.0));

    if !state.dragging.get() {
        let target = [ax, 3.0, aw, 28.0];
        if !state.primed.get() || state.last_len.get() != n {
            state.rest_rect.snap(target);
            state.drag_rect.snap(target);
            state.rest_opacity.snap(1.0);
            state.drag_opacity.snap(0.0);
            state.primed.set(true);
            state.last_len.set(n);
        } else {
            state.rest_rect.set(target);
            state.rest_opacity.set(1.0);
            state.drag_opacity.set(0.0);
        }
        state.last_idx.set(active_idx);
    }

    let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
    let rest_spring = if anim { Spring::new(0.36, 0.34) } else { Spring::NONE };
    let drag_spring = if anim { Spring::new(0.16, 0.28) } else { Spring::NONE };
    let fade_spring = if anim { Spring::new(0.14, 0.0) } else { Spring::NONE };

    let rest_lens = glass_lens_capsule(
        el().key(format!("{id}-rest-lens"))
            .absolute(0.0, 0.0)
            .size(1.0, 1.0)
            .radius(999.0)
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none())
            .live_rect(state.rest_rect.smooth(rest_spring))
            .live_opacity(state.rest_opacity.smooth(fade_spring)),
        p.dark,
    );

    let drag_lens = glass_magnifier_droplet(
        el().key(format!("{id}-drag-droplet"))
            .absolute(0.0, 0.0)
            .size(1.0, 1.0)
            .radius(999.0)
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none())
            .live_rect(state.drag_rect.smooth(drag_spring))
            .live_opacity(state.drag_opacity.smooth(fade_spring)),
        p.dark,
    );

    let track_rim = if p.dark { Color::WHITE.alpha(0.18) } else { Color::WHITE.alpha(0.65) };
    let chip_style = rune::TextStyle::new(12.0, 520.0).lh(16.0);
    let chip_active = rune::TextStyle::new(12.0, 600.0).lh(16.0);

    let mut track = rune::row()
        .key(id)
        .role("tablist")
        .w(est_w)
        .h(track_h)
        .gap(2.0)
        .padding(3.0)
        .center_y()
        .cursor(rune::Cursor::Pointer)
        .drawn_rect_into(&state.track_rect)
        .child(rest_lens);

    for (i, (&label, &wt)) in labels.iter().zip(weights.iter()).enumerate() {
        let on = i == active_idx;
        track = track.child(
            rune::row()
                .key(format!("{id}-seg-{i}"))
                .grow(wt)
                .min_w(0.0)
                .h(28.0)
                .px(8.0)
                .center()
                .inert()
                .child(
                    rune::text(label.to_owned())
                        .font(if on { chip_active } else { chip_style })
                        .color(if on { p.text } else { p.muted })
                        .truncate(),
                ),
        );
    }
    track = track.child(drag_lens).children(bubble_pop_overlay(id, p.dark));

    let drag_state = state.clone();
    track = track.on_drag(move |s: &mut H, d: &mut rune::Drag, tx: &mut rune::Tx| {
        let tw = if d.w > 1.0 { d.w } else { drag_state.track_rect.get()[2].max(est_w) };
        let segs = segmented_metrics(&weights, tw);
        if segs.is_empty() {
            tx.live_only();
            return;
        }
        match d.phase {
            rune::Phase::Down => {
                set_active_drag(true);
                drag_state.dragging.set(true);
                drag_state.drag_moved.set(false);
                d.data = d.x;
                let cur = drag_state.last_idx.get().min(segs.len() - 1);
                let (cx, cw) = segs[cur];
                let cur_center = cx + cw * 0.5;
                // Swell over the active segment first so simple clicks never teleport or glitch.
                drag_state.drag_rect.snap([cx, 3.0, cw, 28.0]);
                drag_state.drag_rect.set(droplet_drag_rect(cur_center, 0.0, cw, tw, track_h));
                drag_state.drag_opacity.set(1.0);
                drag_state.rest_opacity.set(0.0);
                tx.live_only();
            }
            rune::Phase::Move => {
                let vx = (d.x - d.data).clamp(-36.0, 36.0);
                d.data = d.x;
                if d.dx.abs() >= 3.0 || d.dy.abs() >= 3.0 {
                    drag_state.drag_moved.set(true);
                }
                if drag_state.drag_moved.get() {
                    let sw = interpolated_seg_w(&segs, d.x);
                    drag_state.drag_rect.set(droplet_drag_rect(d.x, vx, sw, tw, track_h));
                    drag_state.drag_opacity.set(1.0);
                }
                tx.live_only();
            }
            rune::Phase::Up => {
                set_active_drag(false);
                drag_state.dragging.set(false);
                let was_drag = drag_state.drag_moved.replace(false);
                let idx = if d.cancelled || d.escaped {
                    drag_state.last_idx.get().min(segs.len() - 1)
                } else {
                    segmented_index_at(&segs, d.x)
                };
                let (sx, sw) = segs[idx];
                let target = [sx, 3.0, sw, 28.0];
                let base_w = (sw + 14.0).min(tw + 12.0);
                let (over, dir_x) = droplet_overscroll(d.x, base_w, tw);
                if was_drag && over >= BUBBLE_POP_THRESHOLD {
                    // Over-pulled to the limit and released: POP the bubble with splash droplets!
                    let cur = drag_state.drag_rect.get();
                    let pop_cx = cur[0] + cur[2] * 0.5;
                    let pop_cy = cur[1] + cur[3] * 0.5;
                    let burst_w = cur[2] * 1.45;
                    let burst_h = cur[3] * 1.55;
                    drag_state.drag_rect.set([pop_cx - burst_w * 0.5, pop_cy - burst_h * 0.5, burst_w, burst_h]);
                    drag_state.drag_opacity.set(0.0);
                    trigger_bubble_pop(id, pop_cx, pop_cy, dir_x);
                    // Regrow the resting capsule smoothly inside the target segment.
                    drag_state.rest_rect.snap([sx + sw * 0.5 - 6.0, 14.0, 12.0, 6.0]);
                    drag_state.rest_rect.set(target);
                    drag_state.rest_opacity.set(1.0);
                } else if !was_drag {
                    // Clean click: glide `rest_lens` smoothly from the previous segment to `target`!
                    drag_state.rest_rect.set(target);
                    drag_state.drag_rect.set(target);
                    drag_state.rest_opacity.set(1.0);
                    drag_state.drag_opacity.set(0.0);
                } else {
                    // Normal drag release: settle smoothly into `target`.
                    drag_state.rest_rect.snap(target);
                    drag_state.drag_rect.set(target);
                    drag_state.rest_opacity.set(1.0);
                    drag_state.drag_opacity.set(0.0);
                }
                if idx != drag_state.last_idx.get() {
                    drag_state.last_idx.set(idx);
                    on_select(s, idx, tx);
                } else {
                    tx.live_only();
                }
            }
        }
    });

    // No `.clip_rounded` on the track so the magnifying droplet can bulge vertically and
    // squish past the left/right edges cleanly without clipping.
    glass_layer(
        track.radius(999.0).border(1.0, track_rim),
        [999.0; 4],
        p.dark,
        glass_tinted(),
        None,
        true,
    )
}

struct SwitchDragState {
    thumb_rect: Live<[f32; 4]>,
    thumb_opacity: Live<f32>,
    drag_rect: Live<[f32; 4]>,
    drag_opacity: Live<f32>,
    dragging: Cell<bool>,
    drag_moved: Cell<bool>,
    skip_next_press: Cell<bool>,
    primed: Cell<bool>,
    last_on: Cell<bool>,
}

impl SwitchDragState {
    fn new() -> Self {
        Self {
            thumb_rect: Live::new([3.0, 3.0, 24.0, 20.0]),
            thumb_opacity: Live::new(1.0),
            drag_rect: Live::new([3.0, 3.0, 24.0, 20.0]),
            drag_opacity: Live::new(0.0),
            dragging: Cell::new(false),
            drag_moved: Cell::new(false),
            skip_next_press: Cell::new(false),
            primed: Cell::new(false),
            last_on: Cell::new(false),
        }
    }
}

fn switch_drag_state(key: &str) -> Rc<SwitchDragState> {
    thread_local! {
        static STATES: RefCell<HashMap<String, Rc<SwitchDragState>>> = RefCell::new(HashMap::new());
    }
    STATES.with(|map| {
        let mut m = map.borrow_mut();
        if let Some(s) = m.get(key) {
            return s.clone();
        }
        let s = Rc::new(SwitchDragState::new());
        m.insert(key.to_owned(), s.clone());
        s
    })
}

/// Computes the OriginOS / iOS 26 liquid droplet `[x, y, w, h]` for a compact thumb (switch or
/// slider): stretches with velocity in the middle, and **squishes horizontally + bulges
/// vertically** when pressed past the left or right boundary.
fn compact_droplet_rect(
    pointer_x: f32,
    vx: f32,
    base_w: f32,
    base_h: f32,
    track_w: f32,
    center_y: f32,
) -> [f32; 4] {
    let min_x = -2.0;
    let max_x = (track_w - base_w + 2.0).max(min_x);
    let raw_x = pointer_x - base_w * 0.5;

    let over_left = (min_x - raw_x).max(0.0);
    let over_right = (raw_x - max_x).max(0.0);
    let over = over_left.max(over_right);

    let squash_t = over / (over + 32.0);
    let free_t = 1.0 - squash_t;

    let vel_stretch = vx.abs() * 0.42 * free_t;
    let vel_flatten = vx.abs() * 0.14 * free_t;
    let edge_shrink = base_w * 0.30 * squash_t;
    let edge_bulge = 11.0 * squash_t;

    let min_w = (base_w * 0.64).max(16.0);
    let drop_w = (base_w + vel_stretch - edge_shrink).clamp(min_w, track_w + 14.0);
    let drop_h = (base_h + edge_bulge - vel_flatten).clamp(base_h - 4.0, base_h + 14.0);
    let drop_y = center_y - drop_h * 0.5;

    let drop_x = if over_left > 0.0 {
        min_x - 5.5 * squash_t
    } else if over_right > 0.0 {
        (max_x + base_w + 5.5 * squash_t) - drop_w
    } else {
        (pointer_x - drop_w * 0.5).clamp(min_x, (track_w - drop_w + 2.0).max(min_x))
    };

    [drop_x, drop_y, drop_w, drop_h]
}

/// Builds the OriginOS / iOS 26 Liquid Glass toggle switch track with:
/// - Spring squash-and-stretch leap when toggled ON/OFF
/// - Magnifying crystal water-droplet morph on press/drag with edge-squish physics
pub fn glass_switch_track(p: &Pal, key: &str, on: bool) -> El {
    const TRACK_W: f32 = 48.0;
    const TRACK_H: f32 = 26.0;
    const THUMB_W: f32 = 24.0;
    const THUMB_H: f32 = 20.0;
    const INSET: f32 = 3.0;

    let state = switch_drag_state(key);
    let target_x = if on { TRACK_W - INSET - THUMB_W } else { INSET };
    let target_rect = [target_x, INSET, THUMB_W, THUMB_H];

    if !state.dragging.get() {
        if !state.primed.get() {
            state.thumb_rect.snap(target_rect);
            state.drag_rect.snap(target_rect);
            state.thumb_opacity.snap(1.0);
            state.drag_opacity.snap(0.0);
            state.primed.set(true);
            state.last_on.set(on);
        } else if state.last_on.get() != on {
            // Liquid squash-and-stretch impulse on toggle: stretch horizontally in the direction
            // of travel before the buoyant spring snaps it cleanly into the opposite side.
            let stretch_w = THUMB_W + 8.0;
            let stretch_h = THUMB_H - 2.0;
            let stretch_x = if on { INSET } else { TRACK_W - INSET - stretch_w };
            state.thumb_rect.snap([stretch_x, (TRACK_H - stretch_h) * 0.5, stretch_w, stretch_h]);
            state.thumb_rect.set(target_rect);
            state.thumb_opacity.set(1.0);
            state.drag_rect.set(target_rect);
            state.drag_opacity.set(0.0);
            state.last_on.set(on);
        } else {
            state.thumb_rect.set(target_rect);
            state.thumb_opacity.set(1.0);
            state.drag_opacity.set(0.0);
        }
    }

    let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
    let thumb_spring = if anim { Spring::new(0.36, 0.36) } else { Spring::NONE };
    let drag_spring = if anim { Spring::new(0.16, 0.28) } else { Spring::NONE };
    let fade_spring = if anim { Spring::new(0.14, 0.0) } else { Spring::NONE };

    let thumb = el()
        .key("thumb")
        .absolute(0.0, 0.0)
        .size(1.0, 1.0)
        .radius(999.0)
        .fill(Color::WHITE)
        .inert()
        .a11y_hidden()
        .transition(rune::Transition::none())
        .live_rect(state.thumb_rect.smooth(thumb_spring))
        .live_opacity(state.thumb_opacity.smooth(fade_spring));

    let droplet = glass_magnifier_droplet(
        el().key("switch-droplet")
            .absolute(0.0, 0.0)
            .size(1.0, 1.0)
            .radius(999.0)
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none())
            .live_rect(state.drag_rect.smooth(drag_spring))
            .live_opacity(state.drag_opacity.smooth(fade_spring)),
        p.dark,
    );

    let track_base = el()
        .key("track")
        .size(TRACK_W, TRACK_H)
        .radius(999.0)
        .fill(if on { p.accent } else { p.layer2 })
        .motion(thumb_spring)
        .inert()
        .child(thumb)
        .child(droplet)
        .children(bubble_pop_overlay(key, p.dark));

    // Keep inner track `.inert()` so the outer `role("switch")` host receives both click
    // (`on_press`) and liquid-glass drag (`wire_glass_switch_drag`).
    if on {
        glass_accent_surface(track_base, 999.0, p.dark, glass_tinted(), p.accent)
    } else {
        glass_surface(track_base, 999.0, p.dark, glass_tinted(), p.accent)
    }
}

/// Attaches Liquid Glass press-and-drag magnifying droplet physics onto a `role("switch")` host
/// **after** callers have attached `.on_press(...)`:
/// - Short clicks fire Rune's native `on_press` (with squash-and-stretch toggle leap).
/// - Dragging morphs the thumb into a crystal water droplet that stretches with velocity, squishes
///   against the left/right edges, locks row hover focus (`set_active_drag`), and invokes the
///   switch's `on_press` handler on release if dragged across the midpoint to the opposite side.
pub fn wire_glass_switch_drag(mut host: El) -> El {
    if !is_liquid_glass() || host.handlers.on_drag.is_some() {
        return host;
    }
    let Some(orig_press) = host.handlers.on_press.take() else {
        return host;
    };
    let Some(key) = host.key.as_deref() else {
        host.handlers.on_press = Some(orig_press);
        return host;
    };
    if host.children.first().and_then(|c| c.key.as_deref()) != Some("track") {
        host.handlers.on_press = Some(orig_press);
        return host;
    }

    const PAD: f32 = 4.0;
    const TRACK_W: f32 = 48.0;
    const TRACK_H: f32 = 26.0;
    const THUMB_W: f32 = 24.0;
    const THUMB_H: f32 = 20.0;
    const INSET: f32 = 3.0;

    let state = switch_drag_state(key);

    // Wrap `on_press` so keyboard activation (Space/Enter) still works, while pointer clicks
    // already handled by `on_drag(Phase::Up)` never double-toggle.
    let press_state = state.clone();
    let press_for_key = orig_press.clone();
    host.handlers.on_press = Some(Rc::new(move |states, tx| {
        if press_state.skip_next_press.replace(false) {
            tx.live_only();
            return;
        }
        press_for_key(states, tx);
    }));

    let pop_key = key.to_owned();
    host.handlers.on_drag = Some(Rc::new(move |states, d: &mut rune::Drag, tx: &mut rune::Tx| {
        let local_x = d.x - PAD;
        match d.phase {
            rune::Phase::Down => {
                set_active_drag(true);
                state.dragging.set(true);
                state.drag_moved.set(false);
                state.skip_next_press.set(false);
                d.data = local_x;
                let cur_x = if state.last_on.get() { TRACK_W - INSET - THUMB_W } else { INSET };
                let cur_cx = cur_x + THUMB_W * 0.5;
                // Swell into a magnifying liquid droplet right over the current thumb (no jump
                // toward the opposite side on simple click).
                state.drag_rect.snap([cur_x, INSET, THUMB_W, THUMB_H]);
                state.drag_rect.set(compact_droplet_rect(
                    cur_cx,
                    0.0,
                    32.0,
                    25.0,
                    TRACK_W,
                    TRACK_H * 0.5,
                ));
                state.drag_opacity.set(1.0);
                state.thumb_opacity.set(0.0);
                tx.live_only();
            }
            rune::Phase::Move => {
                let vx = (local_x - d.data).clamp(-32.0, 32.0);
                d.data = local_x;
                if d.dx.abs() >= 3.0 || d.dy.abs() >= 3.0 {
                    state.drag_moved.set(true);
                }
                if state.drag_moved.get() {
                    state.drag_rect.set(compact_droplet_rect(
                        local_x,
                        vx,
                        34.0,
                        26.0,
                        TRACK_W,
                        TRACK_H * 0.5,
                    ));
                    state.drag_opacity.set(1.0);
                }
                tx.live_only();
            }
            rune::Phase::Up => {
                set_active_drag(false);
                state.dragging.set(false);
                state.skip_next_press.set(true);
                let cur_on = state.last_on.get();
                let was_drag = state.drag_moved.replace(false);
                let (over, dir_x) = droplet_overscroll(local_x, 34.0, TRACK_W);
                let popped = was_drag && over >= BUBBLE_POP_THRESHOLD * 0.72;
                let should_toggle = if d.cancelled || d.escaped {
                    false
                } else if !was_drag {
                    true
                } else {
                    (local_x >= TRACK_W * 0.5) != cur_on
                };
                let next_on = if should_toggle { !cur_on } else { cur_on };
                let next_x = if next_on { TRACK_W - INSET - THUMB_W } else { INSET };
                let target = [next_x, INSET, THUMB_W, THUMB_H];
                if popped {
                    let cur = state.drag_rect.get();
                    let pop_cx = cur[0] + cur[2] * 0.5;
                    let pop_cy = cur[1] + cur[3] * 0.5;
                    let burst_w = cur[2] * 1.45;
                    let burst_h = cur[3] * 1.55;
                    state.drag_rect.set([pop_cx - burst_w * 0.5, pop_cy - burst_h * 0.5, burst_w, burst_h]);
                    state.drag_opacity.set(0.0);
                    trigger_bubble_pop(&pop_key, pop_cx, pop_cy, dir_x);
                    state.thumb_rect.snap([next_x + THUMB_W * 0.5 - 4.0, TRACK_H * 0.5 - 3.0, 8.0, 6.0]);
                    state.thumb_rect.set(target);
                    state.thumb_opacity.set(1.0);
                } else if should_toggle {
                    if !was_drag {
                        let stretch_w = THUMB_W + 8.0;
                        let stretch_h = THUMB_H - 2.0;
                        let stretch_x = if next_on { INSET } else { TRACK_W - INSET - stretch_w };
                        state.thumb_rect.snap([stretch_x, (TRACK_H - stretch_h) * 0.5, stretch_w, stretch_h]);
                        state.thumb_rect.set(target);
                    } else {
                        state.thumb_rect.snap(target);
                    }
                    state.drag_rect.set(target);
                    state.drag_opacity.set(0.0);
                    state.thumb_opacity.set(1.0);
                } else {
                    state.drag_rect.set(target);
                    state.drag_opacity.set(0.0);
                    state.thumb_opacity.set(1.0);
                }
                if should_toggle {
                    state.last_on.set(next_on);
                    orig_press(states, tx);
                } else {
                    tx.live_only();
                }
            }
        }
    }));
    host
}

struct SliderDragState {
    rest_rect: Live<[f32; 4]>,
    rest_opacity: Live<f32>,
    drag_rect: Live<[f32; 4]>,
    drag_opacity: Live<f32>,
    fill_rect: Live<[f32; 4]>,
    dragging: Cell<bool>,
    primed: Cell<bool>,
    last_val: Cell<f32>,
}

impl SliderDragState {
    fn new() -> Self {
        Self {
            rest_rect: Live::new([0.0, 5.0, 28.0, 18.0]),
            rest_opacity: Live::new(1.0),
            drag_rect: Live::new([0.0, 5.0, 28.0, 18.0]),
            drag_opacity: Live::new(0.0),
            fill_rect: Live::new([0.0, 11.0, 20.0, 6.0]),
            dragging: Cell::new(false),
            primed: Cell::new(false),
            last_val: Cell::new(f32::NAN),
        }
    }
}

fn slider_drag_state(key: &str) -> Rc<SliderDragState> {
    thread_local! {
        static STATES: RefCell<HashMap<String, Rc<SliderDragState>>> = RefCell::new(HashMap::new());
    }
    STATES.with(|map| {
        let mut m = map.borrow_mut();
        if let Some(s) = m.get(key) {
            return s.clone();
        }
        let s = Rc::new(SliderDragState::new());
        m.insert(key.to_owned(), s.clone());
        s
    })
}

/// Reusable OriginOS / iOS 26 Liquid Glass slider:
/// - Smooth spring-driven glass capsule thumb (`28×18`) at rest
/// - Morphs into a magnifying crystal water droplet (`38×26`) on press/drag
/// - Velocity stretch in travel + **horizontal squish & vertical bulge** when pushed past 0% / 100%
/// - Track fill bar thickens smoothly (`6px -> 8px`) during active drag
pub fn glass_slider_control<H: 'static>(
    p: &Pal,
    key: &'static str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    on_change: impl Fn(&mut H, f32, &mut rune::Tx) + 'static,
) -> El {
    const TRACK_W: f32 = 200.0;
    const HOST_H: f32 = 28.0;
    const THUMB_W: f32 = 28.0;
    const THUMB_H: f32 = 18.0;
    const USABLE: f32 = TRACK_W - THUMB_W;

    let state = slider_drag_state(key);
    let frac = ((value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let thumb_x = frac * USABLE;
    let fill_w = (thumb_x + THUMB_W * 0.5).clamp(6.0, TRACK_W);
    let rest_target = [thumb_x, (HOST_H - THUMB_H) * 0.5, THUMB_W, THUMB_H];
    let fill_target = [0.0, 11.0, fill_w, 6.0];

    if !state.dragging.get() {
        if !state.primed.get() {
            state.rest_rect.snap(rest_target);
            state.drag_rect.snap(rest_target);
            state.fill_rect.snap(fill_target);
            state.rest_opacity.snap(1.0);
            state.drag_opacity.snap(0.0);
            state.primed.set(true);
        } else {
            state.rest_rect.set(rest_target);
            state.fill_rect.set(fill_target);
            state.rest_opacity.set(1.0);
            state.drag_opacity.set(0.0);
        }
        state.last_val.set(value);
    }

    let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
    let rest_spring = if anim { Spring::new(0.36, 0.34) } else { Spring::NONE };
    let drag_spring = if anim { Spring::new(0.16, 0.28) } else { Spring::NONE };
    let fill_spring = if anim { Spring::new(0.18, 0.20) } else { Spring::NONE };
    let fade_spring = if anim { Spring::new(0.14, 0.0) } else { Spring::NONE };

    let track_bg = if p.dark { Color::WHITE.alpha(0.14) } else { Color::BLACK.alpha(0.12) };

    let rest_thumb = glass_lens_capsule(
        el().key(format!("{key}-rest-thumb"))
            .absolute(0.0, 0.0)
            .size(1.0, 1.0)
            .radius(999.0)
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none())
            .live_rect(state.rest_rect.smooth(rest_spring))
            .live_opacity(state.rest_opacity.smooth(fade_spring)),
        p.dark,
    );

    let drag_droplet = glass_magnifier_droplet(
        el().key(format!("{key}-drag-droplet"))
            .absolute(0.0, 0.0)
            .size(1.0, 1.0)
            .radius(999.0)
            .inert()
            .a11y_hidden()
            .transition(rune::Transition::none())
            .live_rect(state.drag_rect.smooth(drag_spring))
            .live_opacity(state.drag_opacity.smooth(fade_spring)),
        p.dark,
    );

    let fill_bar = el()
        .key(format!("{key}-fill"))
        .absolute(0.0, 0.0)
        .size(1.0, 1.0)
        .radius(999.0)
        .fill(p.accent)
        .inert()
        .a11y_hidden()
        .transition(rune::Transition::none())
        .live_rect(state.fill_rect.smooth(fill_spring));

    let drag_state = state.clone();
    el().key(key)
        .w(TRACK_W)
        .h(HOST_H)
        .cursor(rune::Cursor::Pointer)
        .child(
            el().w(TRACK_W)
                .h(6.0)
                .radius(999.0)
                .fill(track_bg)
                .inert()
                .pin(Some(0.0), Some(11.0), None, None),
        )
        .child(fill_bar)
        .child(rest_thumb)
        .child(drag_droplet)
        .children(bubble_pop_overlay(key, p.dark))
        .on_drag(move |h: &mut H, g: &mut rune::Drag, tx: &mut rune::Tx| {
            let tw = if g.w > 1.0 { g.w } else { TRACK_W };
            let usable = (tw - THUMB_W).max(1.0);
            let compute_val = |px: f32| -> (f32, f32) {
                let f = ((px - THUMB_W * 0.5) / usable).clamp(0.0, 1.0);
                let raw = min + f * (max - min);
                let snapped = ((raw / step).round() * step).clamp(min, max);
                let snapped_f = ((snapped - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
                (snapped, snapped_f)
            };
            match g.phase {
                rune::Phase::Down => {
                    set_active_drag(true);
                    drag_state.dragging.set(true);
                    g.data = g.x;
                    let (snapped, snapped_f) = compute_val(g.x);
                    let cur_x = drag_state.rest_rect.get()[0];
                    drag_state.drag_rect.snap([cur_x, (HOST_H - THUMB_H) * 0.5, THUMB_W, THUMB_H]);
                    drag_state.drag_rect.set(compact_droplet_rect(
                        g.x,
                        0.0,
                        38.0,
                        26.0,
                        tw,
                        HOST_H * 0.5,
                    ));
                    let fw = (snapped_f * usable + THUMB_W * 0.5).clamp(8.0, tw);
                    drag_state.fill_rect.set([0.0, 10.0, fw, 8.0]);
                    drag_state.drag_opacity.set(1.0);
                    drag_state.rest_opacity.set(0.0);
                    if (snapped - drag_state.last_val.get()).abs() > 1e-5 {
                        drag_state.last_val.set(snapped);
                        on_change(h, snapped, tx);
                    } else {
                        tx.live_only();
                    }
                }
                rune::Phase::Move => {
                    let vx = (g.x - g.data).clamp(-36.0, 36.0);
                    g.data = g.x;
                    let (snapped, snapped_f) = compute_val(g.x);
                    drag_state.drag_rect.set(compact_droplet_rect(
                        g.x,
                        vx,
                        38.0,
                        26.0,
                        tw,
                        HOST_H * 0.5,
                    ));
                    let fw = (snapped_f * usable + THUMB_W * 0.5).clamp(8.0, tw);
                    drag_state.fill_rect.set([0.0, 10.0, fw, 8.0]);
                    drag_state.drag_opacity.set(1.0);
                    if (snapped - drag_state.last_val.get()).abs() > 1e-5 {
                        drag_state.last_val.set(snapped);
                        on_change(h, snapped, tx);
                    } else {
                        tx.live_only();
                    }
                }
                rune::Phase::Up => {
                    set_active_drag(false);
                    drag_state.dragging.set(false);
                    let (snapped, snapped_f) = if g.cancelled || g.escaped {
                        let v = drag_state.last_val.get();
                        let sf = ((v - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
                        (v, sf)
                    } else {
                        compute_val(g.x)
                    };
                    let rx = snapped_f * usable;
                    let rest = [rx, (HOST_H - THUMB_H) * 0.5, THUMB_W, THUMB_H];
                    let fw = (rx + THUMB_W * 0.5).clamp(6.0, tw);
                    let (over, dir_x) = droplet_overscroll(g.x, 38.0, tw);
                    if over >= BUBBLE_POP_THRESHOLD {
                        let cur = drag_state.drag_rect.get();
                        let pop_cx = cur[0] + cur[2] * 0.5;
                        let pop_cy = cur[1] + cur[3] * 0.5;
                        let burst_w = cur[2] * 1.45;
                        let burst_h = cur[3] * 1.55;
                        drag_state.drag_rect.set([pop_cx - burst_w * 0.5, pop_cy - burst_h * 0.5, burst_w, burst_h]);
                        drag_state.drag_opacity.set(0.0);
                        trigger_bubble_pop(key, pop_cx, pop_cy, dir_x);
                        drag_state.rest_rect.snap([rx + THUMB_W * 0.5 - 5.0, HOST_H * 0.5 - 3.0, 10.0, 6.0]);
                        drag_state.rest_rect.set(rest);
                        drag_state.rest_opacity.set(1.0);
                    } else {
                        drag_state.rest_rect.snap(rest);
                        drag_state.drag_rect.set(rest);
                        drag_state.rest_opacity.set(1.0);
                        drag_state.drag_opacity.set(0.0);
                    }
                    drag_state.fill_rect.set([0.0, 11.0, fw, 6.0]);
                    if (snapped - drag_state.last_val.get()).abs() > 1e-5 {
                        drag_state.last_val.set(snapped);
                        on_change(h, snapped, tx);
                    } else {
                        tx.live_only();
                    }
                }
            }
        })
}

/// Registers an interactive row, button, tab or card inside a [`glass_glide_container`] lane.
/// Moving the pointer onto this element OR scrolling it under a stationary pointer smoothly glides
/// the container's 3D Liquid Glass capsule directly behind it with `Spring::new(0.32, 0.32)`.
pub fn glass_glide_item(lane_id: &str, mut item: El) -> El {
    if !is_liquid_glass() {
        return item;
    }
    let lane = glide_lane(lane_id);
    if item.handlers.drawn_rect.is_none() {
        let item_rect = Live::new([0.0; 4]);
        item = item.drawn_rect_into(&item_rect);
        let lane_hover = lane.clone();
        item = chain_hover_change(item, move |inside| {
            if !inside || is_active_drag() {
                return;
            }
            let ir = item_rect.get();
            let cr = lane_hover.container_rect.get();
            if ir[2] > 1.0 && ir[3] > 1.0 && (cr[2] > 1.0 || cr[3] > 1.0) {
                lane_hover.move_to([ir[0] - cr[0], ir[1] - cr[1], ir[2], ir[3]]);
            }
        });
    }
    chain_pointer_move(item, move |ev| {
        if is_active_drag() || ev.w <= 1.0 || ev.h <= 1.0 {
            return;
        }
        let cr = lane.container_rect.get();
        let [cx, cy] = if cr[2] > 1.0 || cr[3] > 1.0 {
            [cr[0], cr[1]]
        } else {
            lane.container_origin.get()
        };
        lane.move_to([ev.window_x - ev.x - cx, ev.window_y - ev.y - cy, ev.w, ev.h]);
    })
}

/// Programmatic Y-axis gliding Liquid Glass capsule (identical to `popover/slide.rs`) for menus
/// and lists with keyboard + pointer selection (`popup/standard.rs`, `add_menu.rs`, `presets`).
pub fn glass_glide_slot(lane_id: &'static str, y: f32, h: f32, inset_x: f32, dark: bool) -> El {
    let lane = slot_glide_lane(lane_id);
    if !lane.primed.get() {
        lane.pos.snap([0.0, y]);
        lane.primed.set(true);
    } else {
        lane.pos.set([0.0, y]);
    }
    let anim = crate::excode_style::animations_enabled() && !crate::style::settled_software();
    let spring = if anim { Spring::new(0.32, 0.32) } else { Spring::NONE };
    let inner = glass_lens_capsule(el().key("lit-fill").w_full().h_full().radius(999.0), dark);
    el().key(format!("glass-slot-{lane_id}"))
        .absolute(0.0, 0.0)
        .w_full()
        .h(h)
        .px(inset_x)
        .inert()
        .a11y_hidden()
        .transition(rune::Transition::none())
        .live_offset(lane.pos.smooth(spring))
        .child(inner)
}

/// Resets a programmatic [`glass_glide_slot`] lane when its menu closes so the next open snaps
/// cleanly onto the first highlighted item.
pub fn glass_glide_slot_reset(lane_id: &'static str) {
    slot_glide_lane(lane_id).primed.set(false);
}

/// Liquid Glass droplet morph entrance/exit for anchored popovers, menus and bars:
/// flows out of its anchor like a drop of glass with a buoyant spring (`0.42s / 0.34`),
/// and retracts cleanly back into the anchor on close (`0.24s / 0.14`).
pub fn glass_droplet_transition(anchor: rune::Vec2, dx: f32, dy: f32) -> rune::Transition {
    if !is_liquid_glass() || !crate::excode_style::animations_enabled() || crate::style::settled_software() {
        return rune::Transition::none();
    }
    let open = rune::Transition::scale_anchor(0.24, anchor)
        .combined(rune::Transition::offset(dx, dy))
        .combined(rune::Transition::opacity());
    let close = rune::Transition::scale_anchor(0.24, anchor)
        .combined(rune::Transition::offset(dx * 0.8, dy * 0.8))
        .combined(rune::Transition::opacity());
    rune::Transition::asymmetric(open, close)
        .springs(rune::SpringPair::new(Spring::new(0.42, 0.34), Spring::new(0.24, 0.14)))
}

/// Liquid Glass centered droplet morph entrance/exit for modal dialogs, model picker and command switcher.
pub fn glass_modal_transition() -> rune::Transition {
    if !is_liquid_glass() || !crate::excode_style::animations_enabled() || crate::style::settled_software() {
        return rune::Transition::none();
    }
    let anchor = rune::Vec2::new(0.5, 0.5);
    let open = rune::Transition::scale_anchor(0.84, anchor)
        .combined(rune::Transition::offset(0.0, 14.0))
        .combined(rune::Transition::opacity());
    let close = rune::Transition::scale_anchor(0.88, anchor)
        .combined(rune::Transition::offset(0.0, 10.0))
        .combined(rune::Transition::opacity());
    rune::Transition::asymmetric(open, close)
        .springs(rune::SpringPair::new(Spring::new(0.42, 0.34), Spring::new(0.24, 0.14)))
}

/// Wraps a Material You surface in its live ink ripple shader (uniform corner radius).
pub fn m3_surface(el: El, radius: f32, primary: Color, dark: bool) -> El {
    m3_surface_corners(el, [radius; 4], primary, dark)
}

/// Wraps a Material You surface in its live ink ripple shader with per-corner radii
/// (used for M3 Expressive Connected Button Groups where outer corners are full-pill
/// and inner seam corners are tight 4 pt).
pub fn m3_surface_corners(el: El, corners: [f32; 4], primary: Color, dark: bool) -> El {
    if !skin().eq(&ExcodeSkin::MaterialYou) {
        return el;
    }
    let avg_r = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([avg_r, if dark { 1.0 } else { 0.0 }, 1.0, 1.0])
        .vec4(straight_srgb(primary));
    let shader = ElementShader::new(m3_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, corners, shader)
}

/// Wraps a Material You circular/FAB button in an M3 Expressive shape matching the user's
/// selected `M3ButtonStyle` (Cookie, Clover, Flower, Sunny, Burst, Gem, Squircle, or Pill).
pub fn m3_cookie_button(mut el: El, fill: Color, accent: Color, dark: bool, lobes: f32) -> El {
    if !skin().eq(&ExcodeSkin::MaterialYou) {
        return el;
    }
    let style = crate::excode_style::m3_button_style();
    let Some(style_lobes) = style.lobes() else {
        let r = match style {
            crate::excode_style::M3ButtonStyle::Squircle => 12.0,
            _ => 999.0,
        };
        return m3_surface(el.radius(r).fill(fill), r, accent, dark);
    };
    let effective_lobes = if style_lobes > 0.0 { style_lobes } else { lobes.max(6.0) };
    let anim = if crate::excode_style::animations_enabled() { 1.0 } else { 0.0 };
    el.vis.fill = Color::TRANSPARENT;
    let f = straight_srgb(fill);
    let a = straight_srgb(accent);
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([effective_lobes, anim, a[0], a[1]])
        .vec4([f[0], f[1], f[2], a[2]])
        .live_vec4(spring_live())
        .live_vec4(ambient_time());
    let shader = ElementShader::new(m3_cookie_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, [0.0; 4], shader)
}

/// Wraps a wide/pill Material You button (such as `Build`, Model selector, or Effort picker) in
/// a seamless perimeter-scalloped M3 Expressive Cookie contour matching the active `M3ButtonStyle`.
pub fn m3_wide_cookie_button(mut el: El, fill: Color, accent: Color, dark: bool) -> El {
    if !skin().eq(&ExcodeSkin::MaterialYou) {
        return el;
    }
    let style = crate::excode_style::m3_button_style();
    let (amp, pitch) = match style {
        crate::excode_style::M3ButtonStyle::Cookie => (2.1, 14.5),
        crate::excode_style::M3ButtonStyle::Sunny => (2.2, 17.5),
        crate::excode_style::M3ButtonStyle::Burst => (2.0, 12.0),
        crate::excode_style::M3ButtonStyle::Flower => (2.4, 21.0),
        crate::excode_style::M3ButtonStyle::Clover => (2.6, 26.0),
        crate::excode_style::M3ButtonStyle::Gem => (2.2, 19.5),
        crate::excode_style::M3ButtonStyle::Squircle => {
            return m3_surface(el.radius(12.0).fill(fill), 12.0, accent, dark);
        }
        crate::excode_style::M3ButtonStyle::Pill => {
            return m3_surface(el.radius(999.0).fill(fill), 999.0, accent, dark);
        }
    };
    el.vis.fill = Color::TRANSPARENT;
    let f = straight_srgb(fill);
    let a = straight_srgb(accent);
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([amp, pitch, a[0], a[1]])
        .vec4([f[0], f[1], f[2], a[2]]);
    let shader = ElementShader::new(m3_wide_cookie_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, [0.0; 4], shader)
}

/// Standalone M3 Expressive Cookie/Clover/Flower/Burst badge disk (for icons inside pills,
/// mode/model selectors, FABs, context rings, and project avatars). Always renders as a crisp
/// M3 scalloped shape in Material You mode without Liquid Glass spin/wobble.
pub fn m3_rotating_badge(size: f32, fill: Color, accent: Color, lobes: f32, child: El) -> El {
    let anim = if crate::excode_style::animations_enabled() { 1.0 } else { 0.0 };
    let effective_lobes = crate::excode_style::m3_button_style()
        .lobes()
        .unwrap_or_else(|| lobes.max(8.0));
    let f = straight_srgb(fill);
    let a = straight_srgb(accent);
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([effective_lobes, anim, a[0], a[1]])
        .vec4([f[0], f[1], f[2], a[2]])
        .live_vec4(spring_live())
        .live_vec4(ambient_time());
    let shader = ElementShader::new(m3_cookie_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    let disk = rune::el()
        .key("excode-m3-rot-badge")
        .size(size, size)
        .shrink()
        .center()
        .child(child);
    attach_underlay(disk, [0.0; 4], shader)
}

/// Renders a visual miniature preview of a specific [`M3ButtonStyle`] (Cookie, Clover, Flower,
/// Sunny, Burst, Gem, Squircle, or Pill) for Settings shape picker tiles.
pub fn m3_shape_preview_tile(
    size: f32,
    style: crate::excode_style::M3ButtonStyle,
    fill: Color,
    accent: Color,
) -> El {
    if let Some(lobes) = style.lobes() {
        let anim = if crate::excode_style::animations_enabled() { 1.0 } else { 0.0 };
        let f = straight_srgb(fill);
        let a = straight_srgb(accent);
        let uniforms = ShaderUniforms::new()
            .live_vec4(ptr_move())
            .live_vec4(ptr_click())
            .vec4([lobes, anim, a[0], a[1]])
            .vec4([f[0], f[1], f[2], a[2]])
            .live_vec4(spring_live())
            .live_vec4(ambient_time());
        let shader = ElementShader::new(m3_cookie_spec())
            .pending(ShaderPending::Unshaded)
            .uniforms(uniforms);
        let disk = rune::el()
            .key(format!("m3-shape-prev-{}", style.as_str()))
            .size(size, size)
            .shrink();
        attach_underlay(disk, [0.0; 4], shader)
    } else if style == crate::excode_style::M3ButtonStyle::Squircle {
        rune::el()
            .key("m3-shape-prev-squircle")
            .size(size - 4.0, size - 4.0)
            .radius(8.0)
            .fill(fill)
            .border(1.0, accent.alpha(0.35))
            .shrink()
    } else {
        rune::el()
            .key("m3-shape-prev-pill")
            .size(size + 6.0, size - 8.0)
            .radius(999.0)
            .fill(fill)
            .border(1.0, accent.alpha(0.35))
            .shrink()
    }
}

/// Tactile hover lift + press bounce for interactive pills & buttons.
/// Liquid Glass keeps its full 60 FPS buoyant iOS/OriginOS spring on both hover & click;
/// Material You uses crisp, non-bouncy M3 Expressive feedback.
pub fn interactive_pill(el: El) -> El {
    match skin() {
        ExcodeSkin::LiquidGlass => {
            if !crate::excode_style::animations_enabled() {
                el.press_scale(0.97).motion(Spring::NONE)
            } else {
                el.hover_scale(1.028)
                    .hover_motion(Spring::new(0.32, 0.32), Spring::new(0.28, 0.24))
                    .press_scale(0.94)
                    .motion(Spring::new(0.32, 0.34))
            }
        }
        ExcodeSkin::MaterialYou => {
            if crate::excode_style::m3_shape_morph() {
                el.press_scale(0.96).motion(Spring::new(0.14, 0.0))
            } else {
                el.press_scale(0.98).motion(Spring::NONE)
            }
        }
        ExcodeSkin::Original => {
            if !crate::excode_style::animations_enabled() {
                el.press_scale(0.97).motion(Spring::NONE)
            } else {
                el.press_scale(0.97).motion(Spring::new(0.24, 0.16))
            }
        }
    }
}

/// Tactile hover lift + press bounce for larger interactive cards (skin/theme selectors).
pub fn interactive_card(el: El) -> El {
    match skin() {
        ExcodeSkin::LiquidGlass => {
            if !crate::excode_style::animations_enabled() {
                el.press_scale(0.985).motion(Spring::NONE)
            } else {
                el.hover_scale(1.016)
                    .hover_motion(Spring::new(0.32, 0.30), Spring::new(0.28, 0.22))
                    .press_scale(0.97)
                    .motion(Spring::new(0.34, 0.28))
            }
        }
        ExcodeSkin::MaterialYou => {
            if crate::excode_style::m3_shape_morph() {
                el.press_scale(0.98).motion(Spring::new(0.14, 0.0))
            } else {
                el.press_scale(0.99).motion(Spring::NONE)
            }
        }
        ExcodeSkin::Original => {
            if !crate::excode_style::animations_enabled() {
                el.press_scale(0.985).motion(Spring::NONE)
            } else {
                el.press_scale(0.985).motion(Spring::new(0.24, 0.12))
            }
        }
    }
}

/// Composer submit button and slot diameter for the active skin.
pub fn submit_size() -> f32 {
    match skin() {
        ExcodeSkin::MaterialYou => 42.0,
        ExcodeSkin::LiquidGlass => 34.0,
        ExcodeSkin::Original => 28.0,
    }
}

/// Spring used by tactile pill controls for the active skin.
pub fn pill_motion() -> Spring {
    match skin() {
        ExcodeSkin::LiquidGlass => {
            if crate::excode_style::animations_enabled() {
                Spring::new(0.32, 0.34)
            } else {
                Spring::NONE
            }
        }
        ExcodeSkin::MaterialYou => {
            if crate::excode_style::m3_shape_morph() {
                Spring::new(0.14, 0.0)
            } else {
                Spring::NONE
            }
        }
        ExcodeSkin::Original => {
            if crate::excode_style::animations_enabled() {
                Spring::new(0.24, 0.16)
            } else {
                Spring::NONE
            }
        }
    }
}

/// Pill radius for sidebar session rows.
pub fn row_pill_radius() -> f32 {
    match skin() {
        ExcodeSkin::MaterialYou => crate::excode_style::m3_button_radius(),
        ExcodeSkin::LiquidGlass => 999.0,
        ExcodeSkin::Original => nav_row_radius(6.0),
    }
}

/// Sidebar session row surface: M3 tonal active pill / OriginOS Liquid Glass gliding lens capsule.
pub fn row_pill(el: El, p: &Pal, active: bool) -> El {
    let anim = crate::excode_style::animations_enabled();
    match skin() {
        ExcodeSkin::MaterialYou => {
            let r = crate::excode_style::m3_button_radius();
            let el = el.radius(r).fill(if active { p.row_active } else { Color::TRANSPARENT });
            let el = m3_surface(interactive_pill(el), r, p.accent, p.dark);
            if active {
                let m = el.matched("excode-active-session-pill");
                if anim { m.matched_motion(Spring::new(0.28, 0.16)) } else { m }
            } else {
                el
            }
        }
        ExcodeSkin::LiquidGlass => {
            let el = el.radius(999.0).fill(if active { p.row_active } else { Color::TRANSPARENT });
            let el = interactive_pill(el);
            if active {
                let g = glass_lens_capsule(el, p.dark)
                    .matched("excode-active-session-pill");
                if anim { g.matched_motion(Spring::new(0.36, 0.34)) } else { g }
            } else {
                el
            }
        }
        ExcodeSkin::Original => el.radius(nav_row_radius(6.0)).fill(p.bg_deep),
    }
}

/// OriginOS-style gliding Liquid Glass lens capsule for active segmented buttons & tabs.
pub fn origin_glass_capsule(el: El, matched_id: &'static str, p: &Pal) -> El {
    let anim = crate::excode_style::animations_enabled();
    let g = glass_lens_capsule(el, p.dark)
        .matched(matched_id);
    if anim { g.matched_motion(Spring::new(0.36, 0.34)) } else { g }
}

/// Applies the active skin's live card/panel surface shader when Liquid Glass is selected.
pub fn card_surface(el: El, p: &Pal, radius: f32) -> El {
    if is_liquid_glass() {
        glass_surface(el, radius, p.dark, glass_tinted(), p.accent)
    } else {
        el
    }
}
