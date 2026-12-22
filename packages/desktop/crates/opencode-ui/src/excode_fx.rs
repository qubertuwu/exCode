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
const PI: f32 = 3.141592653589793;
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
    let tinted = rune_param(10u);
    let accent = vec3<f32>(rune_param(12u), rune_param(13u), rune_param(14u));
    let win_px = u_rune.layer_offset + in.uv * size;
    let mouse_px = vec2<f32>(rune_param(0u), rune_param(1u));
    let mouse_local = mouse_px - (u_rune.layer_offset + half_size);
    let mdist = length(win_px - mouse_px);

    // Snell refraction through the rounded bevel (iyinchao/liquid-glass-studio).
    let n_in = max(-d, 0.0);
    let ref_thickness = mix(20.0, 14.0, tinted);
    let ref_factor = mix(1.5, 1.35, tinted);
    let x_ratio = clamp(1.0 - n_in / ref_thickness, 0.0, 1.0);
    let theta_i = safe_asin(x_ratio * x_ratio);
    let theta_t = safe_asin(sin(theta_i) / ref_factor);
    let edge_factor = select(0.0, -tan(theta_t - theta_i), n_in < ref_thickness);
    let normal = sdf_normal(p, half_size, r);
    let n_angle = atan2(normal.y, normal.x);

    // Fresnel rim and cursor glare.
    let fresnel_base = max(1.0 + d / 26.0 + 0.12, 0.0);
    let fresnel = clamp(pow(fresnel_base, 5.0), 0.0, 1.0);
    let theta_l = atan2(mouse_local.y, mouse_local.x);
    let glare_angle = (n_angle - theta_l) * 2.0;
    let glare = pow(clamp(0.5 + 0.5 * sin(glare_angle), 0.0, 1.0), 3.0) * fresnel;

    // Chromatic dispersion along the bevel edge.
    let uv_off = normal * edge_factor * 8.0 / size;
    let r_scale = 1.0 - (N_R - 1.0);
    let g_scale = 1.0 - (N_G - 1.0);
    let b_scale = 1.0 - (N_B - 1.0);
    let c_r = rune_sample_srgb(in.uv + uv_off * r_scale).r;
    let c_g = rune_sample_srgb(in.uv + uv_off * g_scale).g;
    let c_b = rune_sample_srgb(in.uv + uv_off * b_scale).b;
    let dispersed = vec3<f32>(c_r, c_g, c_b);
    let rainbow = mix(
        vec3<f32>(0.22, 0.95, 1.0),
        vec3<f32>(0.78, 0.36, 1.0),
        clamp(0.5 + 0.5 * sin(n_angle * 1.4 + n_in * 0.15), 0.0, 1.0),
    );
    let edge_strength = clamp(abs(edge_factor) * 1.4, 0.0, 1.0);
    let rim_tint = mix(vec3<f32>(1.0), rainbow, 0.7 * edge_strength);
    let clear_w = 1.0 - tinted;
    let rim_strength = clamp(
        fresnel * (0.35 + 0.25 * clear_w) + edge_strength * (0.35 + 0.20 * clear_w) + glare * 0.75,
        0.0,
        1.0,
    );

    // Inner dark edge (rimShade, 1.2px) for a crisp glass contour.
    let rim_shade = (1.0 - smoothstep(0.0, 1.2, n_in)) * select(0.0, 1.0, d <= 0.0);

    let cursor_reach = exp(-(mdist / 220.0) * (mdist / 220.0)) * rune_param(3u);
    let cursor_sheen = exp(-(mdist / 150.0) * (mdist / 150.0))
        * (0.07 + 0.05 * clamp(rune_param(2u), 0.0, 1.0))
        * rune_param(3u);
    let click_px = vec2<f32>(rune_param(4u), rune_param(5u));
    let age = max(0.0, rune_param(7u) - rune_param(6u));
    let cdist = length(win_px - click_px);
    let wave = (cdist - age * 420.0) / 28.0;
    let pulse = exp(-wave * wave) * exp(-age * 2.6) * step(age, 1.2) * step(0.001, rune_param(6u));

    var rgb = base.rgb;
    rgb = rgb * (1.0 - 0.32 * rim_shade);
    rgb = mix(dispersed, rim_tint, clamp(rim_strength * 0.75, 0.0, 0.75));
    rgb = mix(rgb, rim_tint, clamp(rim_strength * 0.55, 0.0, 0.65));
    let top_light = 1.0 - smoothstep(-0.5, 0.35, in.uv.y - 0.5);
    rgb = rgb + vec3<f32>(1.0) * (glare * 0.35 + top_light * fresnel * 0.10);
    rgb = rgb + rim_tint * (cursor_sheen + cursor_reach * 0.05 + pulse * 0.14);
    rgb = rgb + accent * pulse * 0.08;
    let alpha = clamp(
        base.a + rim_strength * 0.24 + rim_shade * 0.10 + glare * 0.12 + pulse * 0.08,
        0.0,
        1.0,
    );
    return rune_from_srgb(vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), alpha));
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
    let win_px = u_rune.layer_offset + in.uv * size;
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
        .vec4([accent.r, accent.g, accent.b, 1.0]);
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
