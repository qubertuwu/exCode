//! eXCode v0.7 live per-element effects: Apple Liquid Glass optics ported from
//! iyinchao/liquid-glass-studio and Material 3 ink ripples. Shaders run on an inert
//! underlay below content so native text rasterization is never distorted.

#![forbid(unsafe_code)]

use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use rune::{Color, El, ElementShader, Live, ShaderPending, ShaderSpec, ShaderUniforms, Spring};

use crate::palette::Pal;

use crate::excode_style::{ExcodeSkin, glass_tinted, is_liquid_glass, nav_row_radius, skin};

const GLASS_PANEL_WGSL: &str = r#"
const N_R: f32 = 0.98;
const N_G: f32 = 1.0;
const N_B: f32 = 1.02;

fn sd_rounded_box(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn sdf_normal(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> vec2<f32> {
    let h = 1.0;
    let dx = sd_rounded_box(p + vec2<f32>(h, 0.0), half_size, r)
        - sd_rounded_box(p - vec2<f32>(h, 0.0), half_size, r);
    let dy = sd_rounded_box(p + vec2<f32>(0.0, h), half_size, r)
        - sd_rounded_box(p - vec2<f32>(0.0, h), half_size, r);
    let n = vec2<f32>(dx, dy);
    let len = length(n);
    return select(vec2<f32>(0.0), n / len, len > 1e-5);
}

fn safe_asin(x: f32) -> f32 {
    return asin(clamp(x, -1.0, 1.0));
}

// Shared procedural wallpaper (macOS 26 Tahoe palette). Identical to
// plugins/excode/shaders/liquid_glass.wgsl so refraction matches the window canvas.
fn sample_bg(uv: vec2<f32>, time: f32, dark: f32) -> vec3<f32> {
    let p = uv * vec2<f32>(1.7777778, 1.0);
    let t = time * 0.04;
    let sx = sin(p.y * 2.1 + t * 1.1) * 0.14;
    let sy = cos(p.x * 1.8 - t * 0.9) * 0.11;
    let q = p + vec2<f32>(sx, sy);
    let w1 = 0.5 + 0.5 * sin(q.x * 2.2 + q.y * 3.0 + t * 0.8);
    let w2 = 0.5 + 0.5 * sin(q.x * 3.7 - q.y * 2.4 - t * 0.6 + 1.9);
    let w3 = 0.5 + 0.5 * cos(q.x * 1.5 + q.y * 4.1 + t * 0.5 + 0.7);
    let diag = clamp(uv.x * 0.58 + uv.y * 0.42, 0.0, 1.0);
    let dark_top = vec3<f32>(0.020, 0.055, 0.165);
    let dark_mid = vec3<f32>(0.045, 0.155, 0.430);
    let dark_bot = vec3<f32>(0.095, 0.070, 0.360);
    let light_top = vec3<f32>(0.835, 0.905, 0.990);
    let light_mid = vec3<f32>(0.760, 0.865, 0.985);
    let light_bot = vec3<f32>(0.905, 0.880, 0.985);
    let top = mix(light_top, dark_top, dark);
    let mid = mix(light_mid, dark_mid, dark);
    let bot = mix(light_bot, dark_bot, dark);
    var col = mix(top, mid, smoothstep(0.0, 0.55, diag));
    col = mix(col, bot, smoothstep(0.48, 1.0, diag));
    let cyan = mix(vec3<f32>(0.86, 0.95, 1.0), vec3<f32>(0.13, 0.62, 0.99), dark);
    let violet = mix(vec3<f32>(0.96, 0.87, 1.0), vec3<f32>(0.38, 0.32, 0.96), dark);
    col = col + cyan * pow(clamp(w1 * 0.65 + w2 * 0.35, 0.0, 1.0), 2.2) * mix(0.08, 0.20, dark);
    col = col + violet * pow(clamp(w2 * 0.55 + w3 * 0.45, 0.0, 1.0), 2.6) * mix(0.07, 0.17, dark);
    let ribbon_y = 0.50 + 0.16 * sin(q.x * 2.0 + t * 0.9) + 0.05 * sin(q.x * 4.6 - t * 0.5);
    let ribbon = exp(-abs(q.y - ribbon_y) * 7.5);
    let ribbon_col = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.38, 0.78, 1.0), dark);
    col = col + ribbon_col * ribbon * mix(0.10, 0.11, dark);
    let hl = exp(-length((uv - vec2<f32>(0.18, 0.12)) * vec2<f32>(1.2, 1.6)) * 3.2);
    let hl_col = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.50, 0.78, 1.0), dark);
    col = col + hl_col * hl * mix(0.12, 0.13, dark);
    return clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
}

// 9-point gaussian blur: center 0.25, 4 orthogonal 0.125, 4 diagonal 0.0625.
fn sample_blurred_bg(uv: vec2<f32>, time: f32, dark: f32, blur_uv: vec2<f32>) -> vec3<f32> {
    let bx = vec2<f32>(blur_uv.x, 0.0);
    let by = vec2<f32>(0.0, blur_uv.y);
    var acc = sample_bg(uv, time, dark) * 0.25;
    acc = acc + sample_bg(uv + bx, time, dark) * 0.125;
    acc = acc + sample_bg(uv - bx, time, dark) * 0.125;
    acc = acc + sample_bg(uv + by, time, dark) * 0.125;
    acc = acc + sample_bg(uv - by, time, dark) * 0.125;
    acc = acc + sample_bg(uv + bx + by, time, dark) * 0.0625;
    acc = acc + sample_bg(uv + bx - by, time, dark) * 0.0625;
    acc = acc + sample_bg(uv - bx + by, time, dark) * 0.0625;
    acc = acc + sample_bg(uv - bx - by, time, dark) * 0.0625;
    return acc;
}

// Chromatic dispersion along the bevel: R/G/B sampled at wavelength-scaled offsets.
fn get_texture_dispersion(
    uv: vec2<f32>,
    blur_mix: f32,
    ref_offset_uv: vec2<f32>,
    dispersion: f32,
    time: f32,
    dark: f32,
    blur_uv: vec2<f32>,
) -> vec3<f32> {
    let ur = uv + ref_offset_uv * (1.0 - (N_R - 1.0) * dispersion);
    let ug = uv + ref_offset_uv * (1.0 - (N_G - 1.0) * dispersion);
    let ub = uv + ref_offset_uv * (1.0 - (N_B - 1.0) * dispersion);
    let r = mix(sample_bg(ur, time, dark).r, sample_blurred_bg(ur, time, dark, blur_uv).r, blur_mix);
    let g = mix(sample_bg(ug, time, dark).g, sample_blurred_bg(ug, time, dark, blur_uv).g, blur_mix);
    let b = mix(sample_bg(ub, time, dark).b, sample_blurred_bg(ub, time, dark, blur_uv).b, blur_mix);
    return vec3<f32>(r, g, b);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.layer_size, vec2<f32>(1.0));
    let p = (in.uv - vec2<f32>(0.5)) * size;
    let r = min(rune_param(8u), min(size.x, size.y) * 0.5);
    let half_size = size * vec2<f32>(0.5);
    let d = sd_rounded_box(p, half_size, r);
    let base = rune_sample_srgb(in.uv);
    if (d > 0.5) {
        return rune_from_srgb(base);
    }
    let dark = clamp(rune_param(9u), 0.0, 1.0);
    let tinted = clamp(rune_param(10u), 0.0, 1.0);
    let win_size = max(vec2<f32>(rune_param(16u), rune_param(17u)), vec2<f32>(1.0));
    // Fragment position in logical window pixels gives exact subpixel alignment with the wallpaper.
    let win_px = in.pos.xy / max(u_rune.scale, 1.0);
    let win_uv = win_px / win_size;

    // Snell refraction through the rounded bevel (iyinchao/liquid-glass-studio).
    let n_in = max(-d, 0.0);
    let ref_thickness = select(22.0, 14.0, tinted > 0.5);
    let ref_factor = select(1.50, 1.35, tinted > 0.5);
    let x_ratio = clamp(1.0 - n_in / ref_thickness, 0.0, 1.0);
    let theta_i = safe_asin(x_ratio * x_ratio);
    let theta_t = safe_asin(sin(theta_i) / ref_factor);
    let edge_factor = select(0.0, -tan(theta_t - theta_i), n_in < ref_thickness);
    let normal = sdf_normal(p, half_size, r);
    let ref_distance = select(24.0, 12.0, tinted > 0.5);
    let ref_offset_uv = -normal * edge_factor * ref_distance / win_size;
    let blur_px = select(14.0, 26.0, tinted > 0.5);
    let blur_uv = vec2<f32>(blur_px) / win_size;
    let time = u_rune.time;

    let bg = get_texture_dispersion(win_uv, 1.0, ref_offset_uv, 1.0, time, dark, blur_uv);

    // Tints from iyinchao: mix(blurred, tint.rgb, tint.a * 0.8).
    let clear_tint = mix(vec4<f32>(1.0, 1.0, 1.0, 0.42), vec4<f32>(0.92, 0.96, 1.0, 0.08), dark);
    let tinted_tint = mix(vec4<f32>(0.90, 0.95, 1.0, 0.62), vec4<f32>(0.08, 0.16, 0.30, 0.36), dark);
    let tint = select(clear_tint, tinted_tint, tinted > 0.5);
    var out_rgb = mix(bg, tint.rgb, tint.a * 0.8);

    // Fresnel rim and cursor glare (iyinchao lines 253-310).
    let fresnel = clamp(pow(max(1.0 + d / 24.0 + 0.08, 0.0), 5.0), 0.0, 1.0);
    out_rgb = mix(out_rgb, vec3<f32>(1.0), fresnel * 0.48 * length(normal));
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let element_center = win_px - p;
    let mouse_local = mouse_px - element_center;
    let theta_l = atan2(mouse_local.y, mouse_local.x);
    let glare_angle = (atan2(normal.y, normal.x) - theta_l) * 2.0;
    let glare = pow(clamp(0.5 + 0.5 * sin(glare_angle), 0.0, 1.0), 3.0) * fresnel;
    out_rgb = mix(out_rgb, vec3<f32>(1.0), glare * 0.55);

    // Barely visible light-mode contour only; no heavy dark inner frame.
    let light = 1.0 - dark;
    let rim_shade = (1.0 - smoothstep(0.0, 1.2, n_in)) * light * 0.06;
    out_rgb = out_rgb * (1.0 - rim_shade);

    let cov = 1.0 - smoothstep(-0.75, 0.75, d);
    return rune_from_srgb(vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), cov));
}
"#;

const M3_RIPPLE_WGSL: &str = r#"
fn sd_rounded_box(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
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
    let win_px = in.pos.xy / max(u_rune.scale, 1.0);
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mdist = length(win_px - mouse_px);
    let hover = 0.08 * exp(-(mdist / 190.0) * (mdist / 190.0)) * rune_param(3u);
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let click_time = rune_param(6u);
    let age = max(0.0, rune_param(7u) - click_time);
    let cdist = length(win_px - click_px);
    let radius_wave = age * 420.0;
    let ripple = 0.16 * exp(-age * 2.2)
        * (1.0 - smoothstep(radius_wave - 12.0, radius_wave + 18.0, cdist))
        * step(0.001, click_time) * step(age, 2.0);
    let primary = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let amount = clamp(hover + ripple, 0.0, 0.35);
    let rgb = select(mix(base.rgb, primary, amount), primary, base.a < 0.01);
    let alpha = clamp(base.a + amount, 0.0, 1.0);
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), alpha));
}
"#;

static GLASS_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static M3_SPEC: OnceLock<ShaderSpec> = OnceLock::new();
static PTR_MOVE: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static PTR_CLICK: OnceLock<Live<[f32; 4]>> = OnceLock::new();
static PTR_WIN: OnceLock<Live<[f32; 4]>> = OnceLock::new();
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

fn ptr_win() -> &'static Live<[f32; 4]> {
    PTR_WIN.get_or_init(|| Live::new([1440.0, 900.0, 0.0, 0.0]))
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

/// Updates the live per-element pointer position, click pulse and window size (logical pixels).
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

/// Prepend an inert shader underlay below all content so native text stays crisp.
fn attach_underlay(mut el: El, radius: f32, fallback_fill: Color, shader: ElementShader) -> El {
    let fill = if el.vis.fill.a > 0.0 { el.vis.fill } else { fallback_fill };
    el.vis.fill = Color::TRANSPARENT;
    el.vis.set_border(0.0, Color::TRANSPARENT);
    let underlay = rune::el()
        .key("excode-fx-bg")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .fill(fill)
        .inert()
        .shader(shader);
    el.children.insert(0, underlay);
    el
}

fn glass_fill(dark: bool, tinted: bool) -> Color {
    if tinted {
        if dark {
            Color::srgb_u8(18, 34, 62).alpha(0.64)
        } else {
            Color::srgb_u8(235, 244, 255).alpha(0.78)
        }
    } else if dark {
        Color::WHITE.alpha(0.15)
    } else {
        Color::WHITE.alpha(0.56)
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
        .vec4([accent.r, accent.g, accent.b, 1.0])
        .live_vec4(ptr_win());
    let shader = ElementShader::new(glass_spec())
        .clock(true)
        .pending(ShaderPending::Unshaded)
        .uniforms(uniforms);
    attach_underlay(el, radius, glass_fill(dark, tinted), shader)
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
    attach_underlay(el, radius, Color::TRANSPARENT, shader)
}

/// Tactile press scale and spring for interactive pills.
pub fn interactive_pill(el: El) -> El {
    match skin() {
        ExcodeSkin::LiquidGlass => el.press_scale(0.95).motion(Spring::new(0.26, 0.72)),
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
        ExcodeSkin::LiquidGlass => Spring::new(0.26, 0.72),
        ExcodeSkin::MaterialYou => Spring::new(0.32, 0.65),
        ExcodeSkin::Original => Spring::NONE,
    }
}

/// Pill radius for sidebar session rows.
pub fn row_pill_radius() -> f32 {
    match skin() {
        ExcodeSkin::MaterialYou => 999.0,
        ExcodeSkin::LiquidGlass => 999.0,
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
            let el = el
                .radius(999.0)
                .fill(if active { p.row_active } else { Color::TRANSPARENT });
            let el = interactive_pill(el);
            if active {
                glass_surface(el, 999.0, p.dark, glass_tinted(), p.accent)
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
