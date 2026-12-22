//! Skin-specific palette pass for eXCode: Liquid Glass frost/specular rims and the
//! tonal Material You hierarchy. Runs once after `palette::build`.

#![forbid(unsafe_code)]

use rune::Color;

use crate::excode_style::{ExcodeSkin, glass_tinted, m3_seed, skin};
use crate::palette::Pal;

fn hex(h: &str) -> Color {
    rune::color::hex(h).unwrap_or(Color::WHITE)
}

/// Applies the active skin's surface, border and state-layer transformations to `pal`.
pub fn apply(pal: &mut Pal) {
    match skin() {
        ExcodeSkin::Original => {}
        ExcodeSkin::LiquidGlass => liquid_glass(pal),
        ExcodeSkin::MaterialYou => material_you(pal),
    }
}

fn liquid_glass(pal: &mut Pal) {
    let white = Color::WHITE;
    let dark = pal.dark;
    let tinted = glass_tinted();
    if dark {
        let accent = hex("#38bdf8");
        pal.bg_base = hex("#253775");
        pal.bg_deep = pal.bg_base;
        if tinted {
            pal.layer1 = hex("#101e3a").alpha(0.62);
            pal.layer2 = hex("#12223c").alpha(0.68);
            pal.layer3 = hex("#162944").alpha(0.74);
            pal.border = hex("#aae1ff").alpha(0.36);
            pal.border_muted = hex("#aae1ff").alpha(0.24);
            pal.q.border_strong = hex("#aae1ff").alpha(0.36);
            pal.row_active = accent.alpha(0.22);
        } else {
            pal.layer1 = hex("#121c38").alpha(0.56);
            pal.layer2 = white.alpha(0.16);
            pal.layer3 = white.alpha(0.13);
            pal.border = white.alpha(0.42);
            pal.border_muted = white.alpha(0.35);
            pal.q.border_strong = white.alpha(0.48);
            pal.row_active = white.alpha(0.24);
        }
        pal.text = hex("#ffffff");
        pal.muted = hex("#e2ecff");
        pal.faint = hex("#b9cbe8");
        pal.accent = accent;
        pal.accent_hover = hex("#7dd3fc");
        pal.icon = hex("#ffffff");
        pal.icon_muted = pal.muted;
        pal.icon_faint = pal.faint;
        pal.hover = white.alpha(0.08);
        pal.pressed = white.alpha(0.12);
        pal.frost = pal.layer2;
        pal.search_bg = pal.layer2;
        pal.inline_code_bg = pal.layer3;
        pal.code_bg = pal.layer1;
        pal.bg_accent = accent;
        pal.interactive = accent;
        pal.selection = accent.alpha(0.35);
        pal.timeline_selection = accent.alpha(0.25);
        pal.on_fill = hex("#1e293b");
        pal.switch_thumb = accent;
        pal.q.focus = accent;
        pal.q.selected = if tinted { accent.alpha(0.22) } else { white.alpha(0.24) };
        pal.q.submit = white.alpha(0.88);
        pal.q.submit_text = hex("#1e293b");
        pal.ring = white.alpha(0.20);
        pal.standard.surface = pal.layer2;
        pal.standard.text = pal.text;
        pal.standard.weak = pal.muted;
        pal.standard.hover = white.alpha(0.08);
        pal.standard.icon = pal.icon_muted;
    } else {
        let accent = hex("#0ea5e9");
        let tint_fill = hex("#ebf5ff");
        pal.bg_base = hex("#dce8fc");
        pal.bg_deep = pal.bg_base;
        if tinted {
            pal.layer1 = tint_fill.alpha(0.72);
            pal.layer2 = tint_fill.alpha(0.78);
            pal.layer3 = tint_fill.alpha(0.84);
            pal.border = hex("#a5d7ff").alpha(0.55);
            pal.border_muted = hex("#a5d7ff").alpha(0.42);
            pal.q.border_strong = hex("#a5d7ff").alpha(0.65);
            pal.row_active = accent.alpha(0.18);
        } else {
            pal.layer1 = white.alpha(0.58);
            pal.layer2 = white.alpha(0.64);
            pal.layer3 = white.alpha(0.70);
            pal.border = white.alpha(0.72);
            pal.border_muted = white.alpha(0.52);
            pal.q.border_strong = white.alpha(0.78);
            pal.row_active = white.alpha(0.55);
        }
        pal.text = hex("#0f172a");
        pal.muted = hex("#475569");
        pal.faint = hex("#64748b");
        pal.accent = accent;
        pal.accent_hover = hex("#0284c7");
        pal.icon = accent;
        pal.icon_muted = pal.muted;
        pal.icon_faint = pal.faint;
        pal.hover = accent.alpha(0.08);
        pal.pressed = accent.alpha(0.12);
        pal.frost = pal.layer2;
        pal.search_bg = pal.layer2;
        pal.inline_code_bg = pal.layer3;
        pal.code_bg = pal.layer1;
        pal.bg_accent = accent;
        pal.interactive = accent;
        pal.selection = accent.alpha(0.25);
        pal.timeline_selection = accent.alpha(0.18);
        pal.on_fill = hex("#1e293b");
        pal.switch_thumb = accent;
        pal.q.focus = accent;
        pal.q.selected = accent.alpha(0.18);
        pal.q.submit = white.alpha(0.92);
        pal.q.submit_text = hex("#1e293b");
        pal.ring = accent.alpha(0.35);
        pal.standard.surface = pal.layer2;
        pal.standard.text = pal.text;
        pal.standard.weak = pal.muted;
        pal.standard.hover = accent.alpha(0.08);
        pal.standard.icon = pal.icon_muted;
    }
}

/* ---------------- Material You: OKLab TonalSpot ---------------- */

const DEFAULT_SEED: &str = "#76C893";
const HCT2OKLCH: f32 = 1.0 / 380.0;

fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

fn to_lin(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(l: f32) -> f32 {
    if l <= 0.0031308 { 12.92 * l } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 }
}

fn parse_hex(raw: &str) -> Option<[u8; 3]> {
    let s = raw.trim().trim_start_matches('#');
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    Some([
        u8::from_str_radix(&s[0..2], 16).ok()?,
        u8::from_str_radix(&s[2..4], 16).ok()?,
        u8::from_str_radix(&s[4..6], 16).ok()?,
    ])
}

fn hex_str(r: f32, g: f32, b: f32) -> String {
    let p = |v: f32| format!("{:02X}", clamp(v, 0.0, 255.0).round() as u8);
    format!("#{}{}{}", p(r), p(g), p(b))
}

fn rgb_to_oklab(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (to_lin(r as f32 / 255.0), to_lin(g as f32 / 255.0), to_lin(b as f32 / 255.0));
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    (
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    )
}

fn oklab_to_lin(l: f32, a: f32, b: f32) -> [f32; 3] {
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s_ = (l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
    ]
}

fn in_gamut(rgb: [f32; 3]) -> bool {
    rgb.iter().all(|&v| (-0.0006..=1.0006).contains(&v))
}

fn tone(hue: f32, chroma_hct: f32, tone_level: f32) -> String {
    let t = clamp(tone_level, 0.0, 100.0);
    let l = if t <= 8.0 { (t / 903.2963).cbrt() } else { (t + 16.0) / 116.0 };
    let c = chroma_hct.max(0.0) * HCT2OKLCH;
    let rad = hue.to_radians();
    let (ca, sa) = (rad.cos(), rad.sin());
    let mut c_use = c;
    if c > 0.0 && !in_gamut(oklab_to_lin(l, ca * c, sa * c)) {
        let (mut lo, mut hi) = (0.0_f32, c);
        for _ in 0..18 {
            let mid = (lo + hi) * 0.5;
            if in_gamut(oklab_to_lin(l, ca * mid, sa * mid)) { lo = mid; } else { hi = mid; }
        }
        c_use = lo;
    }
    let rgb = oklab_to_lin(l, ca * c_use, sa * c_use);
    hex_str(
        to_srgb(clamp(rgb[0], 0.0, 1.0)) * 255.0,
        to_srgb(clamp(rgb[1], 0.0, 1.0)) * 255.0,
        to_srgb(clamp(rgb[2], 0.0, 1.0)) * 255.0,
    )
}

fn seed_hue_chroma(seed: &str) -> (f32, f32) {
    let Some(rgb) = parse_hex(seed) else { return (293.7, 36.0) };
    let (_, a, b) = rgb_to_oklab(rgb[0], rgb[1], rgb[2]);
    let chroma = a.hypot(b);
    let mut hue = b.atan2(a).to_degrees();
    if hue < 0.0 { hue += 360.0; }
    if chroma < 0.008 { hue = 293.7; }
    (hue, chroma * 380.0)
}

struct Scheme {
    primary: String, on_primary: String, primary_container: String, on_primary_container: String,
    secondary: String, secondary_container: String,
    tertiary: String, tertiary_container: String,
    error: String, on_surface: String, on_surface_variant: String, outline: String, outline_variant: String,
}

fn is_sage_seed(seed: &str) -> bool {
    seed.eq_ignore_ascii_case(DEFAULT_SEED)
}

fn scheme(seed: &str, dark: bool) -> Scheme {
    if dark && is_sage_seed(seed) {
        return Scheme {
            primary: "#B8E6C1".to_owned(),
            on_primary: "#15331D".to_owned(),
            primary_container: "#B8E6C1".to_owned(),
            on_primary_container: "#15331D".to_owned(),
            secondary: "#B7CCBC".to_owned(),
            secondary_container: "#5C6D63".to_owned(),
            tertiary: "#9FD0D9".to_owned(),
            tertiary_container: "#9FD0D9".to_owned(),
            error: "#FFB4AB".to_owned(),
            on_surface: "#FFFFFF".to_owned(),
            on_surface_variant: "#C7C8CA".to_owned(),
            outline: "#909295".to_owned(),
            outline_variant: "#44474A".to_owned(),
        };
    }
    let (h, c) = seed_hue_chroma(if parse_hex(seed).is_some() { seed } else { DEFAULT_SEED });
    let (ph, pc) = (h, c.max(36.0));
    let (sh, sc) = (h, 16.0);
    let (th, tc) = ((h + 60.0) % 360.0, 24.0);
    let (eh, ec) = (27.0, 84.0);
    let (nh, nc) = (h, 3.0);
    let (nvh, nvc) = (h, 5.0);
    let (p, op, pcl, opcl) = if dark { (82.0, 20.0, 34.0, 90.0) } else { (40.0, 100.0, 90.0, 10.0) };
    let scl = if dark { 32.0 } else { 90.0 };
    Scheme {
        primary: tone(ph, pc, p),
        on_primary: tone(ph, pc, op),
        primary_container: tone(ph, pc, pcl),
        on_primary_container: tone(ph, pc, opcl),
        secondary: tone(sh, sc, p),
        secondary_container: tone(sh, sc, scl),
        tertiary: tone(th, tc, p),
        tertiary_container: tone(th, tc, pcl),
        error: tone(eh, ec, p),
        on_surface: tone(nh, nc, if dark { 92.0 } else { 10.0 }),
        on_surface_variant: tone(nvh, nvc, if dark { 78.0 } else { 30.0 }),
        outline: tone(nvh, nvc, if dark { 58.0 } else { 50.0 }),
        outline_variant: tone(nvh, nvc, if dark { 28.0 } else { 80.0 }),
    }
}

fn m3_surfaces(seed: &str, hue: f32, dark: bool) -> [Color; 5] {
    if dark && is_sage_seed(seed) {
        return [
            hex("#303234"),
            hex("#3A3D3F"),
            hex("#3D4043"),
            hex("#4D5053"),
            hex("#5E6165"),
        ];
    }
    let chroma = if dark { 2.2 } else { 4.5 };
    let levels = if dark {
        [20.5, 25.5, 27.0, 34.0, 41.0]
    } else {
        [98.0, 94.5, 92.0, 89.5, 87.0]
    };
    [
        hex(&tone(hue, chroma, levels[0])),
        hex(&tone(hue, chroma, levels[1])),
        hex(&tone(hue, chroma, levels[2])),
        hex(&tone(hue, chroma, levels[3])),
        hex(&tone(hue, chroma, levels[4])),
    ]
}

fn material_you(pal: &mut Pal) {
    let seed = m3_seed();
    let s = scheme(&seed, pal.dark);
    let transparent = Color::TRANSPARENT;
    let primary = hex(&s.primary);
    let on_primary = hex(&s.on_primary);
    let p_container = hex(&s.primary_container);
    let on_p_container = hex(&s.on_primary_container);
    let s_container = hex(&s.secondary_container);
    let on_surface = hex(&s.on_surface);
    let on_surface_variant = hex(&s.on_surface_variant);
    let outline = hex(&s.outline);
    let [bg_base, bg_deep, layer1, layer2, layer3] = m3_surfaces(&seed, seed_hue_chroma(&seed).0, pal.dark);
    let hue = seed_hue_chroma(&seed).0;
    let pc = seed_hue_chroma(&seed).1.max(36.0);
    let accent_hover = hex(&tone(hue, pc, if pal.dark { 90.0 } else { 30.0 }));
    let success = hex(&tone((hue + 210.0) % 360.0, 46.0, if pal.dark { 80.0 } else { 38.0 }));
    pal.bg_base = bg_base;
    pal.bg_deep = bg_deep;
    pal.layer1 = layer1;
    pal.layer2 = layer2;
    pal.layer3 = layer3;
    pal.contrast = layer3;
    pal.text = on_surface;
    pal.muted = on_surface_variant;
    pal.faint = outline;
    pal.accent = primary;
    pal.accent_hover = accent_hover;
    pal.icon = primary;
    pal.icon_muted = on_surface_variant;
    pal.icon_faint = outline;
    pal.icon_contrast = on_p_container;
    pal.border = transparent;
    pal.border_muted = transparent;
    pal.q.border_strong = transparent;
    pal.hover = on_surface.alpha(0.08);
    pal.pressed = on_surface.alpha(0.12);
    pal.row_active = s_container;
    pal.frost = layer1.alpha(0.97);
    pal.search_bg = layer2;
    pal.inline_code_bg = layer3;
    pal.code_bg = layer1;
    pal.bg_accent = p_container;
    pal.interactive = primary;
    pal.on_fill = on_primary;
    pal.switch_thumb = primary;
    pal.selection = primary.alpha(0.28);
    pal.timeline_selection = primary.alpha(0.20);
    pal.q.focus = primary;
    pal.q.selected = s_container;
    pal.q.neutral = layer2;
    pal.q.neutral_ring = transparent;
    pal.q.layer4 = layer3;
    pal.q.submit = primary;
    pal.q.submit_text = on_primary;
    pal.q.contrast_text = on_primary;
    pal.q.dot = primary;
    pal.ring = primary.alpha(0.40);
    pal.success = success;
    pal.standard.surface = layer2;
    pal.standard.text = on_surface;
    pal.standard.weak = on_surface_variant;
    pal.standard.hover = on_surface.alpha(0.08);
    pal.standard.icon = on_surface_variant;
    pal.v2.border_focus = primary;
    pal.v2.icon_accent = primary;
    pal.v2.icon_accent_hover = accent_hover;
    pal.v2.text_code_accent = primary;
    pal.v2.text_code_path = primary;
}
