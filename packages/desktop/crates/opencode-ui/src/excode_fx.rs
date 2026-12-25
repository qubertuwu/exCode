//! eXCode v0.8 Liquid Glass optics: native `El::backdrop_blur` over live content
//! with Snell refraction and Cauchy RGB dispersion in `rune-render-fx`, plus
//! Material 3 expressive ripple and shape-morph shaders. Shaders run on an inert
//! underlay below content so native text rasterization is never distorted.

#![forbid(unsafe_code)]

use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use rune::{BackdropBlur, Color, El, ElementShader, Live, ShaderPending, ShaderSpec, ShaderUniforms, Spring};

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
    let rest_amp = 0.060 + 0.008 * sin(t * 1.2);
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
        // Material You (M3 Expressive): iconic Android 16 / M3 Expressive organic shapes
        // (10-lobe Cookie, 4-lobe Clover, 12-lobe Burst, 6-lobe Soft Flower) with delicate tonal rim
        // and soft HCT radial aura in primary + tertiary hues.
        let aa = 1.5 / max(size.y, 1.0);
        let p_asp = vec2<f32>((uv.x - 0.5) * aspect, uv.y - 0.5);

        // Soft ambient HCT tonal aura so the canvas never feels flat grey.
        let aura1 = orb(uv, vec2<f32>(0.84, 0.16), 0.58);
        let aura2 = orb(uv, vec2<f32>(0.16, 0.86), 0.54);
        let aura3 = orb(uv, vec2<f32>(0.82, 0.80), 0.42);

        // Top-right 10-lobe M3 Cookie (Primary)
        let c1_pos = vec2<f32>(0.42 * aspect, -0.34);
        let d_cookie = sd_m3_cookie(p_asp - c1_pos, 0.36 + 0.014 * sin(t * 0.45), 10.0, 0.095, t * 0.075);
        let fill_cookie = 1.0 - smoothstep(-aa, aa, d_cookie);
        let rim_cookie = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_cookie))) * 0.24;

        // Bottom-left 4-lobe M3 Clover (Secondary)
        let c2_pos = vec2<f32>(-0.40 * aspect, 0.36);
        let d_clover = sd_m3_clover(p_asp - c2_pos, 0.34 + 0.014 * cos(t * 0.38), -t * 0.060);
        let fill_clover = 1.0 - smoothstep(-aa, aa, d_clover);
        let rim_clover = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_clover))) * 0.20;

        // Mid-right 12-lobe M3 Burst (Tertiary expressive accent)
        let c3_pos = vec2<f32>(0.38 * aspect, 0.32);
        let d_burst = sd_m3_cookie(p_asp - c3_pos, 0.22 + 0.010 * sin(t * 0.52 + 1.2), 12.0, 0.09, t * 0.095);
        let fill_burst = 1.0 - smoothstep(-aa, aa, d_burst);
        let rim_burst = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_burst))) * 0.22;

        // Top-left 6-lobe M3 Soft Flower (Subtle tertiary/secondary balance)
        let c4_pos = vec2<f32>(-0.36 * aspect, -0.38);
        let d_flower = sd_m3_cookie(p_asp - c4_pos, 0.19 + 0.008 * cos(t * 0.42 + 0.7), 6.0, 0.11, -t * 0.055);
        let fill_flower = 1.0 - smoothstep(-aa, aa, d_flower);
        let rim_flower = (1.0 - smoothstep(0.0, aa * 2.4, abs(d_flower))) * 0.16;

        let a1 = select(0.14, 0.16, is_dark);
        let a2 = select(0.16, 0.18, is_dark);
        let a3 = select(0.12, 0.14, is_dark);
        var col = bg;
        col = mix(col, accent, aura1 * select(0.06, 0.08, is_dark));
        col = mix(col, secondary, aura2 * select(0.06, 0.08, is_dark));
        col = mix(col, tertiary, aura3 * select(0.05, 0.07, is_dark));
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

    // Apple Liquid Glass (iOS 26 / macOS Tahoe): vibrant flowing atmospheric wallpaper
    // rendered UNDERNEATH all UI so backdrop_blur refracts real luminous bands & color depth!
    let tinted = mode > 2.5;
    let s = select(1.0, 0.80, tinted);
    let p1 = vec2<f32>(0.18 + 0.06 * sin(t * 0.19), 0.18 + 0.05 * cos(t * 0.15));
    let p2 = vec2<f32>(0.84 + 0.06 * cos(t * 0.17), 0.24 + 0.05 * sin(t * 0.21));
    let p3 = vec2<f32>(0.50 + 0.08 * sin(t * 0.13 + 1.2), 0.84 + 0.05 * cos(t * 0.16));
    let p4 = vec2<f32>(0.22 + 0.05 * cos(t * 0.22), 0.78 + 0.06 * sin(t * 0.14));

    let o1 = orb(uv, p1, 0.42);
    let o2 = orb(uv, p2, 0.44);
    let o3 = orb(uv, p3, 0.46);
    let o4 = orb(uv, p4, 0.36);

    // Subtle flowing diagonal glass wave ribbon (gives clear refractive distortion at glass edges!)
    let wave_y = 0.52 + 0.14 * sin(uv.x * 4.2 + t * 0.28) + 0.06 * cos(uv.x * 7.5 - t * 0.22);
    let ribbon = exp(-pow((uv.y - wave_y) * 5.2, 2.0));
    let wave_y2 = 0.28 + 0.10 * cos(uv.x * 3.6 - t * 0.24);
    let ribbon2 = exp(-pow((uv.y - wave_y2) * 6.0, 2.0));

    var col = bg;
    if (is_dark) {
        // Deep macOS/iOS 26 nocturnal aurora: obsidian + sapphire + orchid + aqua ribbon
        col = mix(vec3<f32>(0.035, 0.045, 0.082), vec3<f32>(0.075, 0.055, 0.125), uv.y);
        col += vec3<f32>(0.12, 0.34, 0.72) * o1 * 0.55 * s;
        col += vec3<f32>(0.42, 0.18, 0.68) * o2 * 0.48 * s;
        col += vec3<f32>(0.08, 0.44, 0.56) * o3 * 0.45 * s;
        col += mix(vec3<f32>(0.16, 0.28, 0.58), accent, 0.35) * o4 * 0.35 * s;
        col += vec3<f32>(0.22, 0.46, 0.78) * ribbon * 0.22 * s;
        col += vec3<f32>(0.45, 0.28, 0.72) * ribbon2 * 0.16 * s;
    } else {
        // Luminous iOS 26 Light Mode wallpaper: sky-blue, soft orchid, warm ivory & crisp aqua wave
        // Rich enough (luma ~0.78..0.90) that white glass specular glints & dark meniscus rims POP!
        col = mix(vec3<f32>(0.78, 0.86, 0.96), vec3<f32>(0.93, 0.89, 0.87), uv.y);
        col = mix(col, vec3<f32>(0.54, 0.78, 0.99), o1 * 0.52 * s);
        col = mix(col, vec3<f32>(0.84, 0.70, 0.96), o2 * 0.46 * s);
        col = mix(col, vec3<f32>(0.62, 0.88, 0.92), o3 * 0.44 * s);
        col = mix(col, mix(vec3<f32>(0.96, 0.82, 0.76), accent, 0.22), o4 * 0.36 * s);
        col = mix(col, vec3<f32>(0.98, 0.99, 1.00), ribbon * 0.34 * s);
        col = mix(col, vec3<f32>(0.66, 0.84, 0.99), ribbon2 * 0.26 * s);
    }
    return rune_from_srgb(vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
"#;

static M3_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static M3_COOKIE_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static AMBIENT_BG_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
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

fn color_wheel_spec() -> &'static ShaderSpec {
    COLOR_WHEEL_SPEC.get_or_init(|| ShaderSpec::with_entry_point(COLOR_WHEEL_WGSL, "fs_main"))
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
    let mode = match skin() {
        ExcodeSkin::LiquidGlass => return None,
        ExcodeSkin::MaterialYou => 1.0,
        ExcodeSkin::Original => crate::excode_style::ollie_animated_mode()?,
    };
    let bg = straight_srgb(p.bg_base);
    let accent = straight_srgb(p.accent);
    let secondary = straight_srgb(p.row_active);
    let tertiary = straight_srgb(p.info);
    let uniforms = ShaderUniforms::new()
        .vec4([mode, if p.dark { 1.0 } else { 0.0 }, 0.0, 0.0])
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

/// Forwards pointer position (logical px, scaled to physical px), press pressure and skin tone
/// to the optical backdrop shader.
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

/// Directional 7px ambient contact shadow cast strictly bottom-right (`-light_dir`),
/// matching `ziuus/liquid-glass` (max 7% Light / 3.5% Dark, zero halo on lit top-left edge).
fn glass_shadow(dark: bool) -> rune::Shadow {
    if dark {
        rune::Shadow {
            x: 2.0,
            y: 5.0,
            blur: 12.0,
            color: Color::BLACK.alpha(0.18),
            ..rune::Shadow::default()
        }
    } else {
        rune::Shadow {
            x: 2.0,
            y: 4.0,
            blur: 9.0,
            color: Color::srgb(0x0F172A).alpha(0.08),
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
    let surface = if let Some(accent) = accent_tint {
        // Translucent refractive tinted glass for CTA buttons (never opaque solid plastic).
        accent.alpha(if dark { 0.34 } else { 0.24 })
    } else {
        match (dark, tinted) {
            (true, false) => Color::WHITE.alpha(0.06),
            (true, true) => Color::srgb_u8(20, 24, 34).alpha(0.44),
            (false, false) => Color::WHITE.alpha(0.14),
            (false, true) => Color::WHITE.alpha(0.40),
        }
    };
    el.vis.fill = surface;
    if !keep_border {
        el.vis.set_border(0.0, Color::TRANSPARENT);
    }
    if !crate::excode_style::optical_shader() {
        return el.box_shadow(glass_shadow(dark));
    }
    // Clear mode uses crisp 0.5 sigma by default, or user-configured frost when adjusted.
    let cfg_blur = crate::excode_style::glass_blur();
    let blur = if tinted {
        BackdropBlur::new(cfg_blur.max(1.0))
    } else if (cfg_blur - 14.0).abs() > 0.5 {
        BackdropBlur::new((cfg_blur * 0.45).max(0.5))
    } else {
        BackdropBlur::new(0.5)
    };
    el.backdrop_blur(blur).box_shadow(glass_shadow(dark))
}

/// Frosted overlay surface for popovers, dialogs, settings windows, toasts and sheets above content:
/// respects Clear (airy crystal glass) vs Tinted (deeper frosted glass) in both Dark and Light modes.
pub fn glass_popover_surface(mut el: El, radius: f32, dark: bool) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let tinted = glass_tinted();
    let fill = match (dark, tinted) {
        (true, false) => Color::srgb_u8(14, 17, 24).alpha(0.76),
        (true, true) => Color::srgb_u8(16, 20, 30).alpha(0.86),
        (false, false) => Color::srgb_u8(248, 250, 255).alpha(0.80),
        (false, true) => Color::srgb_u8(244, 247, 254).alpha(0.88),
    };
    let blur = if tinted { 22.0 } else { 14.0 };
    el.vis.fill = fill;
    el.vis.set_border(0.0, Color::TRANSPARENT);
    el.radius(radius)
        .clip_rounded(radius)
        .backdrop_blur(BackdropBlur::new(blur))
        .box_shadow(glass_shadow(dark))
}

/// Wraps a Material You surface in its live ink ripple shader (uniform corner radius).
pub fn m3_surface(el: El, radius: f32, primary: Color, dark: bool) -> El {
    m3_surface_corners(el, [radius; 4], primary, dark)
}

/// Wraps a Material You surface in its live ink ripple shader with per-corner radii
/// (used for M3 Expressive Connected Button Groups where outer corners are full-pill
/// and inner seam corners are tight 4 pt).
pub fn m3_surface_corners(el: El, corners: [f32; 4], primary: Color, dark: bool) -> El {
    if !skin().eq(&ExcodeSkin::MaterialYou) || !crate::excode_style::animations_enabled() {
        return el;
    }
    let avg_r = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([avg_r, if dark { 1.0 } else { 0.0 }, 1.0, 1.0])
        .vec4(straight_srgb(primary))
        .live_vec4(spring_live());
    let shader = ElementShader::new(m3_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, corners, shader)
}

/// Wraps a Material You circular/FAB button in an animated, continuously rotating M3 Expressive
/// shape matching the user's selected `M3ButtonStyle` (Cookie, Clover, Squircle, or Pill).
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
    let effective_lobes = if style == crate::excode_style::M3ButtonStyle::Clover { 4.0 } else { lobes.max(style_lobes) };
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

/// Standalone rotating M3 Expressive Cookie/Clover badge disk (for icons inside pills, FABs,
/// context rings, and project avatars). Always renders as a scalloped rotating shape in M3 mode.
pub fn m3_rotating_badge(size: f32, fill: Color, accent: Color, lobes: f32, child: El) -> El {
    let anim = if crate::excode_style::animations_enabled() { 1.0 } else { 0.0 };
    let effective_lobes = match crate::excode_style::m3_button_style() {
        crate::excode_style::M3ButtonStyle::Clover => 4.0,
        _ => lobes.max(6.0),
    };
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

/// Tactile press scale and spring for interactive pills, tailored per skin:
/// - Liquid Glass: fluid low-damping cushion bounce (`Spring(0.28, 0.52)`)
/// - Material You: M3 Expressive spatial overshoot spring (`Spring(0.32, 0.58)`)
/// - Original: crisp subtle response (`Spring(0.22, 0.76)`)
pub fn interactive_pill(el: El) -> El {
    if !crate::excode_style::animations_enabled() {
        return el.press_scale(0.97).motion(Spring::NONE);
    }
    match skin() {
        ExcodeSkin::LiquidGlass => el.press_scale(0.93).motion(Spring::new(0.28, 0.52)),
        ExcodeSkin::MaterialYou => el.press_scale(0.92).motion(Spring::new(0.32, 0.58)),
        ExcodeSkin::Original => el.press_scale(0.96).motion(Spring::new(0.22, 0.76)),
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
    if !crate::excode_style::animations_enabled() {
        return Spring::NONE;
    }
    match skin() {
        ExcodeSkin::LiquidGlass => Spring::new(0.28, 0.52),
        ExcodeSkin::MaterialYou => Spring::new(0.32, 0.58),
        ExcodeSkin::Original => Spring::NONE,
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

/// Sidebar session row surface: M3 tonal active pill / Glass refractive pill.
pub fn row_pill(el: El, p: &Pal, active: bool) -> El {
    match skin() {
        ExcodeSkin::MaterialYou => {
            let r = crate::excode_style::m3_button_radius();
            let el = el.radius(r).fill(if active { p.row_active } else { Color::TRANSPARENT });
            let el = m3_surface(interactive_pill(el), r, p.accent, p.dark);
            if active {
                el.matched("excode-active-session-pill")
            } else {
                el
            }
        }
        ExcodeSkin::LiquidGlass => {
            let el = el.radius(999.0).fill(if active { p.row_active } else { Color::TRANSPARENT });
            let el = interactive_pill(el);
            if active {
                glass_surface(el, 999.0, p.dark, glass_tinted(), p.accent)
                    .matched("excode-active-session-pill")
            } else {
                el
            }
        }
        ExcodeSkin::Original => el.radius(nav_row_radius(6.0)).fill(p.bg_deep),
    }
}

/// Applies the active skin's live card/panel surface shader when Liquid Glass is selected.
pub fn card_surface(el: El, p: &Pal, radius: f32) -> El {
    if is_liquid_glass() {
        glass_surface(el, radius, p.dark, glass_tinted(), p.accent)
    } else {
        el
    }
}
