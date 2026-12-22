//! eXCode v0.6 live per-element effects: cursor-following Liquid Glass rims and
//! Material You ink ripples, with skin-aware tactile press motion.

#![forbid(unsafe_code)]

use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use rune::{Color, El, ElementShader, Live, ShaderPending, ShaderSpec, ShaderUniforms, Spring};

use crate::palette::Pal;

use crate::excode_style::{ExcodeSkin, glass_tinted, is_liquid_glass, nav_row_radius, skin};

const GLASS_PANEL_WGSL: &str = r#"
fn sd_rounded_box(q: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    return length(max(abs(q) - half + vec2<f32>(r), vec2<f32>(0.0))) - r;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let r = min(rune_param(8u), min(size.x, size.y) * 0.5);
    let d = sd_rounded_box(p, size * vec2<f32>(0.5), r);
    let base = rune_sample_srgb(in.uv);
    if (d > 0.5) {
        return rune_from_srgb(base);
    }
    let edge_px = max(-d, 0.0);
    let rim = exp(-edge_px / 2.2);
    let bevel = exp(-edge_px / 9.0) * (1.0 - smoothstep(0.0, 12.0, edge_px));
    let win_px = u_rune.layer_offset + in.uv * size;
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mdist = length(win_px - mouse_px);
    let cursor_reach = exp(-pow(mdist / 220.0, 2.0)) * rune_param(3u);
    let cursor_sheen = exp(-pow(mdist / 150.0, 2.0)) * (0.07 + 0.05 * clamp(rune_param(2u), 0.0, 1.0)) * rune_param(3u);
    let angle = atan2(p.y, p.x);
    let shimmer = 0.5 + 0.5 * sin(angle * 2.0 + u_rune.time * 0.9 - mdist * 0.015);
    let irid = mix(vec3<f32>(0.55, 0.85, 1.0), vec3<f32>(0.85, 0.74, 1.0), shimmer);
    let rim_col = mix(vec3<f32>(1.0), irid, 0.55);
    let top_light = 1.0 - smoothstep(-0.5, 0.35, in.uv.y - 0.5);
    let rim_intensity = rim * (0.20 + 0.25 * top_light + 0.45 * cursor_reach);
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let age = max(0.0, rune_param(7u) - rune_param(6u));
    let cdist = length(win_px - click_px);
    let wave = (cdist - age * 420.0) / 28.0;
    let pulse = exp(-wave * wave) * exp(-age * 2.6) * step(age, 1.2) * step(0.001, rune_param(6u));
    var rgb = base.rgb;
    rgb = mix(rgb, rim_col, clamp(rim_intensity, 0.0, 0.72));
    rgb = rgb + mix(vec3<f32>(1.0), irid, 0.4) * (cursor_sheen + bevel * 0.06 * cursor_reach + pulse * 0.14);
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
"#;

const M3_RIPPLE_WGSL: &str = r#"
fn sd_rounded_box(q: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    return length(max(abs(q) - half + vec2<f32>(r), vec2<f32>(0.0))) - r;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let r = min(rune_param(8u), min(size.x, size.y) * 0.5);
    let d = sd_rounded_box(p, size * vec2<f32>(0.5), r);
    let base = rune_sample_srgb(in.uv);
    if (d > 0.5) {
        return rune_from_srgb(base);
    }
    let win_px = u_rune.layer_offset + in.uv * size;
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mdist = length(win_px - mouse_px);
    let hover = 0.055 * exp(-pow(mdist / 190.0, 2.0)) * rune_param(3u);
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let click_time = rune_param(6u);
    let age = max(0.0, rune_param(7u) - click_time);
    let cdist = length(win_px - click_px);
    let radius_wave = age * 420.0;
    let ripple = 0.18 * exp(-age * 2.2) * (1.0 - smoothstep(radius_wave - 12.0, radius_wave + 18.0, cdist))
        * step(0.001, click_time) * step(age, 2.0);
    let primary = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    var rgb = base.rgb;
    rgb = mix(rgb, primary, clamp(hover + ripple, 0.0, 0.35));
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
"#;

static GLASS_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static M3_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static PTR_MOVE: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static PTR_CLICK: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static POINTER_CLOCK: OnceLock<Mutex<PointerClock>> = OnceLock::new();
static POINTER_EPOCH: OnceLock<SystemTime> = OnceLock::new();

struct PointerClock {
    x: f32,
    y: f32,
    t: f32,
    speed: f32,
}

fn glass_spec() -> &'static ShaderSpec {
    GLASS_SPEC.get_or_init(|| ShaderSpec::with_entry_point(GLASS_PANEL_WGSL, "fs_main"))
}

fn m3_spec() -> &'static ShaderSpec {
    M3_SPEC.get_or_init(|| ShaderSpec::with_entry_point(M3_RIPPLE_WGSL, "fs_main"))
}

fn ptr_move() -> &'static Live<[f32; 4]> {
    PTR_MOVE.get_or_init(|| Live::new([720.0, 420.0, 0.35, 1.0]))
}

fn ptr_click() -> &'static Live<[f32; 4]> {
    PTR_CLICK.get_or_init(|| Live::new([720.0, 420.0, 0.0, 1.5]))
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

/// Updates the live per-element pointer position and click pulse (logical window pixels).
pub fn update_pointer(x: f32, y: f32, click: bool) {
    let start = POINTER_EPOCH.get_or_init(SystemTime::now);
    let now = 1.5 + SystemTime::now().duration_since(*start).map(|d| d.as_secs_f32()).unwrap_or(0.0);
    let mut clock = pointer_clock().lock().unwrap_or_else(|e| e.into_inner());
    let dt = (now - clock.t).max(0.001);
    let dist = ((x - clock.x).powi(2) + (y - clock.y).powi(2)).sqrt();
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
}

/// Wraps a Liquid Glass surface in its live cursor-following glass shader.
pub fn glass_surface(el: El, radius: f32, dark: bool, tinted: bool, accent: Color) -> El {
    if !is_liquid_glass() {
        return el;
    }
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([radius, if dark { 1.0 } else { 0.0 }, if tinted { 1.0 } else { 0.0 }, 1.0])
        .vec4([accent.r, accent.g, accent.b, 1.0]);
    let shader = ElementShader::new(glass_spec())
        .clock(true)
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    el.shader(shader)
}

/// Wraps a Material You surface in its live ink ripple and hover glow shader.
pub fn m3_surface(el: El, radius: f32, primary: Color, dark: bool) -> El {
    if !skin().eq(&ExcodeSkin::MaterialYou) {
        return el;
    }
    let uniforms = ShaderUniforms::new()
        .live_vec4(ptr_move())
        .live_vec4(ptr_click())
        .vec4([radius, if dark { 1.0 } else { 0.0 }, 1.0, 1.0])
        .vec4([primary.r, primary.g, primary.b, 1.0]);
    let shader = ElementShader::new(m3_spec())
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    el.shader(shader)
}

/// Tactile press scale and spring for interactive pills.
pub fn interactive_pill(el: El) -> El {
    match skin() {
        ExcodeSkin::LiquidGlass => el.press_scale(0.95).motion(Spring::new(0.24, 0.78)),
        ExcodeSkin::MaterialYou => el.press_scale(0.92).motion(Spring::new(0.32, 0.65)),
        ExcodeSkin::Original => el,
    }
}

/// Composer submit button and slot diameter for the active skin.
pub fn submit_size() -> f32 {
    match skin() {
        ExcodeSkin::MaterialYou => 36.0,
        ExcodeSkin::LiquidGlass => 32.0,
        ExcodeSkin::Original => 28.0,
    }
}

/// Spring used by tactile pill controls for the active skin.
pub fn pill_motion() -> Spring {
    match skin() {
        ExcodeSkin::LiquidGlass => Spring::new(0.24, 0.78),
        ExcodeSkin::MaterialYou => Spring::new(0.32, 0.65),
        ExcodeSkin::Original => Spring::NONE,
    }
}

/// Pill radius for sidebar session rows.
pub fn row_pill_radius() -> f32 {
    match skin() {
        ExcodeSkin::MaterialYou => 999.0,
        ExcodeSkin::LiquidGlass => 12.0,
        ExcodeSkin::Original => nav_row_radius(6.0),
    }
}

/// Sidebar session row surface: M3 tonal active pill / Glass frost with specular edge.
pub fn row_pill(el: El, p: &Pal, active: bool) -> El {
    match skin() {
        ExcodeSkin::MaterialYou => {
            let el = el.radius(999.0).fill(if active { p.row_active } else { Color::TRANSPARENT });
            m3_surface(interactive_pill(el), 999.0, p.accent, p.dark)
        }
        ExcodeSkin::LiquidGlass => {
            let edge = if active { p.q.border_strong } else { Color::TRANSPARENT };
            let el = el
                .radius(12.0)
                .fill(if active { p.row_active } else { Color::TRANSPARENT })
                .border(if active { 1.0 } else { 0.0 }, edge);
            let el = interactive_pill(el);
            if active {
                glass_surface(el, 12.0, p.dark, glass_tinted(), p.accent)
            } else {
                el
            }
        }
        ExcodeSkin::Original => el.radius(nav_row_radius(6.0)).fill(p.bg_deep),
    }
}

/// Applies the active skin's live card/panel surface shader when one is selected.
pub fn card_surface(el: El, p: &Pal, radius: f32) -> El {
    if is_liquid_glass() {
        glass_surface(el, radius, p.dark, glass_tinted(), p.accent)
    } else if skin() == ExcodeSkin::MaterialYou {
        m3_surface(el, 20.0, p.accent, p.dark)
    } else {
        el
    }
}
