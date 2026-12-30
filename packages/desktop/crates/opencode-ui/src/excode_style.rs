//! Global exCode appearance hooks: skin, radii, brand wordmark and UI font.
//!
//! The `excode` plugin's persistent `state` store is the single source. Desktop syncs it into
//! this process-wide store while the UI reads plain values from here, so plugin skips, window
//! restores and secondary windows all agree without adding fields to `App`.

#![forbid(unsafe_code)]

use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

use rune::Color;
use serde_json::Value;

use crate::palette::Pal;

/// Primitive corner radius tokens (unified across all skins).
pub mod radius {
    /// Large panels: sidebar, modals, dialogs, popovers, main frame.
    pub const PANEL: f32 = 20.0;
    /// Cards, composer box, message bubbles.
    pub const CARD: f32 = 14.0;
    /// Menu and list rows nested inside 20 pt panels with ~8 pt padding (`outer = inner + pad`).
    pub const ROW: f32 = 12.0;
    /// Small inline elements, badges, grouped bubble inner corners.
    pub const SMALL: f32 = 12.0;
    /// Full capsule for pills, tabs, buttons and chips.
    pub const PILL: f32 = 999.0;
}

/// Primitive spacing tokens on a 4 pt grid.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const S: f32 = 8.0;
    pub const M: f32 = 12.0;
    pub const L: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
}

const BRAND_FALLBACK: &str = "exCode";
const RADIUS_MIN: f32 = 0.5;
const RADIUS_MAX: f32 = 2.0;

/// The interface skin preset chosen by the exCode plugin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExcodeSkin {
    #[default]
    Original,
    MaterialYou,
    LiquidGlass,
}

impl ExcodeSkin {
    pub fn preset_radius(self) -> f32 {
        match self {
            Self::Original | Self::MaterialYou | Self::LiquidGlass => 1.0,
        }
    }

    pub fn preset_composer(self) -> f32 {
        match self {
            Self::MaterialYou => 24.0,
            _ => radius::CARD,
        }
    }

    fn frost(self) -> f32 {
        match self {
            Self::Original => 0.92,
            Self::MaterialYou => 0.97,
            Self::LiquidGlass => 0.72,
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        let lowered = raw.trim().to_ascii_lowercase().replace('_', "-");
        let key = lowered.rsplit(':').next().unwrap_or(&lowered);
        let key = key.strip_prefix("excode-").unwrap_or(key);
        match key {
            "original" | "antigravity" => Some(Self::Original),
            "material-you" | "materialyou" | "m3" | "material" => Some(Self::MaterialYou),
            "liquid-glass" | "liquidglass" | "glass" => Some(Self::LiquidGlass),
            _ => None,
        }
    }
}

/// Material You (M3 Expressive) button shape style selectable in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum M3ButtonStyle {
    Pill,
    #[default]
    Cookie,
    Clover,
    Flower,
    Sunny,
    Burst,
    Gem,
    Squircle,
}

impl M3ButtonStyle {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pill" | "capsule" | "default" => Some(Self::Pill),
            "cookie" | "scalloped" => Some(Self::Cookie),
            "clover" => Some(Self::Clover),
            "flower" | "blossom" => Some(Self::Flower),
            "sunny" | "sun" => Some(Self::Sunny),
            "burst" | "starburst" | "softburst" => Some(Self::Burst),
            "gem" | "pentagon" | "arch" => Some(Self::Gem),
            "squircle" | "rounded" | "square" => Some(Self::Squircle),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pill => "pill",
            Self::Cookie => "cookie",
            Self::Clover => "clover",
            Self::Flower => "flower",
            Self::Sunny => "sunny",
            Self::Burst => "burst",
            Self::Gem => "gem",
            Self::Squircle => "squircle",
        }
    }

    /// Corner radius for wide buttons/pills under this M3 style.
    pub fn radius(self) -> f32 {
        match self {
            Self::Pill => radius::PILL,
            Self::Cookie => 16.0,
            Self::Clover => 18.0,
            Self::Flower => 16.0,
            Self::Sunny => 14.0,
            Self::Burst => 14.0,
            Self::Gem => 12.0,
            Self::Squircle => 10.0,
        }
    }

    /// Scallop lobe count for circular/FAB/icon-badge M3 Expressive buttons (`None` = smooth pill/squircle).
    pub fn lobes(self) -> Option<f32> {
        match self {
            Self::Cookie => Some(10.0),
            Self::Clover => Some(4.0),
            Self::Flower => Some(6.0),
            Self::Sunny => Some(8.0),
            Self::Burst => Some(12.0),
            Self::Gem => Some(5.0),
            Self::Pill | Self::Squircle => None,
        }
    }
}

/// Material 3 Dynamic Color scheme algorithm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum M3SchemeVariant {
    TonalSpot,
    #[default]
    Expressive,
    Vibrant,
    Neutral,
    Monochrome,
    Fidelity,
}

impl M3SchemeVariant {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "tonal-spot" | "tonalspot" | "tonal_spot" => Some(Self::TonalSpot),
            "expressive" => Some(Self::Expressive),
            "vibrant" => Some(Self::Vibrant),
            "neutral" => Some(Self::Neutral),
            "monochrome" | "mono" => Some(Self::Monochrome),
            "fidelity" | "content" => Some(Self::Fidelity),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TonalSpot => "tonal-spot",
            Self::Expressive => "expressive",
            Self::Vibrant => "vibrant",
            Self::Neutral => "neutral",
            Self::Monochrome => "monochrome",
            Self::Fidelity => "fidelity",
        }
    }
}

/// Material 3 contrast level (Standard 0.0 / Medium 0.5 / High 1.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum M3Contrast {
    #[default]
    Standard,
    Medium,
    High,
}

impl M3Contrast {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "standard" | "normal" | "default" => Some(Self::Standard),
            "medium" | "med" => Some(Self::Medium),
            "high" => Some(Self::High),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    pub fn level(self) -> f64 {
        match self {
            Self::Standard => 0.0,
            Self::Medium => 0.5,
            Self::High => 1.0,
        }
    }
}

/// Material You background ambient shapes intensity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum M3AmbientMode {
    Off,
    Subtle,
    #[default]
    Expressive,
}

impl M3AmbientMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "none" => Some(Self::Off),
            "subtle" | "soft" | "calm" => Some(Self::Subtle),
            "expressive" | "full" | "bold" => Some(Self::Expressive),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Subtle => "subtle",
            Self::Expressive => "expressive",
        }
    }
}

/// Custom colour overrides for the `excode-custom` theme constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExcodeCustomColors {
    pub accent: String,
    pub bg: String,
    pub text: String,
    pub border: String,
    pub mode_dark: bool,
}

impl Default for ExcodeCustomColors {
    fn default() -> Self {
        Self {
            accent: "#4d6bfe".to_owned(),
            bg: "#0e1117".to_owned(),
            text: "#F3F4F6".to_owned(),
            border: "#252b38".to_owned(),
            mode_dark: true,
        }
    }
}

/// Resolved exCode appearance. `radius_scale` is clamped to `0.4..=2.4` by [`apply_from_json`];
/// `radius_composer` is an optional explicit composer radius in points.
#[derive(Clone, Debug, PartialEq)]
pub struct ExcodeAppearance {
    pub skin: ExcodeSkin,
    pub radius_scale: f32,
    pub radius_composer: Option<f32>,
    pub active_theme: Option<String>,
    pub brand_name: String,
    pub ui_font: Option<String>,
    pub glass_tinted: bool,
    pub glass_blur: f32,
    pub glass_ior: f32,
    pub glass_dispersion: f32,
    pub optical_shader: bool,
    pub animations_enabled: bool,
    pub quick_actions_enabled: bool,
    pub m3_seed: String,
    pub m3_button_style: M3ButtonStyle,
    pub m3_scheme_variant: M3SchemeVariant,
    pub m3_contrast: M3Contrast,
    pub m3_ambient_mode: M3AmbientMode,
    pub m3_chroma_scale: f32,
    pub m3_brightness: f32,
    pub m3_shape_morph: bool,
    pub m3_recent_colors: Vec<String>,
    pub m3_favorite_colors: Vec<String>,
    pub wallpaper_color: bool,
    pub custom_colors: ExcodeCustomColors,
    pub mascot_enabled: bool,
    pub mascot_offset: (f32, f32),
}

impl Default for ExcodeAppearance {
    fn default() -> Self {
        Self {
            skin: ExcodeSkin::Original,
            radius_scale: 1.0,
            radius_composer: Some(radius::CARD),
            active_theme: Some("excode:excode-antigravity".to_owned()),
            brand_name: BRAND_FALLBACK.to_owned(),
            ui_font: None,
            glass_tinted: false,
            glass_blur: 0.0,
            glass_ior: 1.62,
            glass_dispersion: 0.24,
            optical_shader: true,
            animations_enabled: true,
            quick_actions_enabled: true,
            m3_seed: "#6750A4".to_owned(),
            m3_button_style: M3ButtonStyle::Cookie,
            m3_scheme_variant: M3SchemeVariant::Expressive,
            m3_contrast: M3Contrast::Standard,
            m3_ambient_mode: M3AmbientMode::Expressive,
            m3_chroma_scale: 1.0,
            m3_brightness: 0.72,
            m3_shape_morph: true,
            m3_recent_colors: Vec::new(),
            m3_favorite_colors: Vec::new(),
            wallpaper_color: false,
            custom_colors: ExcodeCustomColors::default(),
            mascot_enabled: true,
            mascot_offset: (0.0, 0.0),
        }
    }
}

impl ExcodeAppearance {
    /// Serializes appearance state to the JSON format stored under plugin `excode` / key `state`.
    pub fn to_json(&self) -> Value {
        let skin = match self.skin {
            ExcodeSkin::Original => "original",
            ExcodeSkin::MaterialYou => "material-you",
            ExcodeSkin::LiquidGlass => "liquid-glass",
        };
        let m3_btn = self.m3_button_style.as_str();
        let active_theme = self
            .active_theme
            .as_deref()
            .map(|id| id.strip_prefix("excode:").unwrap_or(id))
            .unwrap_or("excode-antigravity");
        serde_json::json!({
            "enabled": true,
            "version": "0.9.0",
            "skin": skin,
            "glassMode": if self.glass_tinted { "tinted" } else { "clear" },
            "glassBlur": self.glass_blur.round() as i32,
            "glassIor": (self.glass_ior * 100.0).round() / 100.0,
            "glassDispersion": (self.glass_dispersion * 100.0).round() as i32,
            "opticalShader": self.optical_shader,
            "animationsEnabled": self.animations_enabled,
            "quickActionsEnabled": self.quick_actions_enabled,
            "radiusScale": self.radius_scale,
            "brandName": if self.brand_name.trim().is_empty() { BRAND_FALLBACK } else { self.brand_name.trim() },
            "uiFont": self.ui_font.as_deref().unwrap_or(""),
            "activeTheme": active_theme,
            "m3Seed": self.m3_seed,
            "m3ButtonStyle": m3_btn,
            "m3SchemeVariant": self.m3_scheme_variant.as_str(),
            "m3Contrast": self.m3_contrast.as_str(),
            "m3AmbientMode": self.m3_ambient_mode.as_str(),
            "m3ChromaScale": (self.m3_chroma_scale * 100.0).round() / 100.0,
            "m3Brightness": (self.m3_brightness * 100.0).round() / 100.0,
            "m3ShapeMorph": self.m3_shape_morph,
            "m3RecentColors": self.m3_recent_colors,
            "m3FavoriteColors": self.m3_favorite_colors,
            "wallpaperColor": self.wallpaper_color,
            "customColors": {
                "accent": self.custom_colors.accent,
                "bg": self.custom_colors.bg,
                "text": self.custom_colors.text,
                "border": self.custom_colors.border,
                "mode": if self.custom_colors.mode_dark { "dark" } else { "light" },
            },
            "mascotEnabled": self.mascot_enabled,
            "mascotOffset": {
                "x": self.mascot_offset.0.clamp(-600.0, 60.0),
                "y": self.mascot_offset.1.clamp(-320.0, 0.0),
            },
        })
    }
}

fn store() -> &'static RwLock<ExcodeAppearance> {
    static STORE: OnceLock<RwLock<ExcodeAppearance>> = OnceLock::new();
    STORE.get_or_init(|| RwLock::new(ExcodeAppearance::default()))
}

fn read() -> RwLockReadGuard<'static, ExcodeAppearance> {
    store().read().unwrap_or_else(|e| e.into_inner())
}

fn write() -> RwLockWriteGuard<'static, ExcodeAppearance> {
    store().write().unwrap_or_else(|e| e.into_inner())
}

/// Snapshot of the current appearance.
pub fn current() -> ExcodeAppearance {
    read().clone()
}

fn parse_radius_scale(value: &Value) -> Option<f32> {
    value
        .as_f64()
        .filter(|v| v.is_finite())
        .map(|v| (v as f32).clamp(RADIUS_MIN, RADIUS_MAX))
}

fn normalize_active_theme(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || matches!(trimmed, "original" | "oc-2" | "excode:original" | "excode:oc-2") {
        return None;
    }
    if trimmed.contains(':') {
        Some(trimmed.to_owned())
    } else {
        Some(format!("excode:{trimmed}"))
    }
}

/// Applies the fields present in plugin `state` JSON; absent or invalid fields are ignored.
/// Returns whether the stored appearance changed.
pub fn apply_from_json(value: &Value) -> bool {
    let Some(obj) = value.as_object() else { return false };
    let mut guard = write();
    let mut next = guard.clone();
    let mut skin_set = false;
    if let Some(raw) = obj.get("skin").and_then(Value::as_str)
        && let Some(skin) = ExcodeSkin::parse(raw)
    {
        next.skin = skin;
        skin_set = true;
    }
    let mut scale_set = false;
    if let Some(scale) = obj.get("radiusScale").and_then(parse_radius_scale) {
        next.radius_scale = scale;
        scale_set = true;
    }
    if skin_set && !scale_set {
        next.radius_scale = next.skin.preset_radius();
    }
    let mut composer_set = false;
    match obj.get("radiusComposer") {
        Some(Value::Null) => {
            next.radius_composer = None;
            composer_set = true;
        }
        Some(v) => {
            if let Some(radius) = v.as_f64().filter(|v| v.is_finite()) {
                next.radius_composer = Some((radius as f32).clamp(0.0, 96.0));
                composer_set = true;
            }
        }
        None => {}
    }
    if skin_set && !composer_set {
        next.radius_composer = Some(next.skin.preset_composer());
    }
    if let Some(raw) = obj.get("activeTheme").and_then(Value::as_str) {
        next.active_theme = normalize_active_theme(raw);
    }
    if let Some(name) = obj.get("brandName").and_then(Value::as_str) {
        let trimmed: String = name.trim().chars().take(64).collect();
        next.brand_name = if trimmed.eq_ignore_ascii_case("exCode") {
            BRAND_FALLBACK.to_owned()
        } else {
            trimmed
        };
    }
    if let Some(mode) = obj.get("glassMode").and_then(Value::as_str) {
        next.glass_tinted = parse_glass_mode(mode).unwrap_or(false);
    }
    if let Some(blur) = obj.get("glassBlur").and_then(Value::as_f64).filter(|v| v.is_finite()) {
        next.glass_blur = (blur as f32).clamp(0.0, 36.0);
    }
    if let Some(ior) = obj.get("glassIor").and_then(Value::as_f64).filter(|v| v.is_finite()) {
        next.glass_ior = (ior as f32).clamp(1.0, 2.2);
    }
    if let Some(disp_val) = obj.get("glassDispersion")
        && let Some(disp) = disp_val.as_f64().filter(|v| v.is_finite())
    {
        let d = if disp > 1.0 || (disp == 1.0 && (disp_val.is_i64() || disp_val.is_u64())) {
            disp / 100.0
        } else {
            disp
        };
        next.glass_dispersion = (d as f32).clamp(0.0, 1.0);
    }
    if let Some(opt) = obj.get("opticalShader").and_then(Value::as_bool) {
        next.optical_shader = opt;
    }
    if let Some(anim) = obj.get("animationsEnabled").and_then(Value::as_bool) {
        next.animations_enabled = anim;
    }
    if let Some(qa) = obj.get("quickActionsEnabled").and_then(Value::as_bool) {
        next.quick_actions_enabled = qa;
    }
    if let Some(seed) = obj.get("m3Seed").and_then(Value::as_str).filter(|s| is_hex_color(s)) {
        next.m3_seed = seed.to_ascii_uppercase();
    }
    if let Some(style) = obj.get("m3ButtonStyle").and_then(Value::as_str).and_then(M3ButtonStyle::parse) {
        next.m3_button_style = style;
    }
    if let Some(v) = obj.get("m3SchemeVariant").and_then(Value::as_str).and_then(M3SchemeVariant::parse) {
        next.m3_scheme_variant = v;
    }
    if let Some(c) = obj.get("m3Contrast").and_then(Value::as_str).and_then(M3Contrast::parse) {
        next.m3_contrast = c;
    }
    if let Some(a) = obj.get("m3AmbientMode").and_then(Value::as_str).and_then(M3AmbientMode::parse) {
        next.m3_ambient_mode = a;
    }
    if let Some(cs) = obj.get("m3ChromaScale").and_then(Value::as_f64).filter(|v| v.is_finite()) {
        next.m3_chroma_scale = (cs as f32).clamp(0.5, 1.6);
    }
    if let Some(br) = obj.get("m3Brightness").and_then(Value::as_f64).filter(|v| v.is_finite()) {
        next.m3_brightness = (br as f32).clamp(0.15, 1.0);
    }
    if let Some(sm) = obj.get("m3ShapeMorph").and_then(Value::as_bool) {
        next.m3_shape_morph = sm;
    }
    if let Some(arr) = obj.get("m3RecentColors").and_then(Value::as_array) {
        next.m3_recent_colors = arr
            .iter()
            .filter_map(Value::as_str)
            .filter_map(parse_user_hex)
            .take(10)
            .collect();
    }
    if let Some(arr) = obj.get("m3FavoriteColors").and_then(Value::as_array) {
        next.m3_favorite_colors = arr
            .iter()
            .filter_map(Value::as_str)
            .filter_map(parse_user_hex)
            .take(16)
            .collect();
    }
    if let Some(wp) = obj.get("wallpaperColor").and_then(Value::as_bool) {
        next.wallpaper_color = wp;
    }
    if let Some(custom) = obj.get("customColors").and_then(Value::as_object) {
        if let Some(v) = custom.get("accent").and_then(Value::as_str).filter(|s| is_hex_color(s)) {
            next.custom_colors.accent = v.to_owned();
        }
        if let Some(v) = custom.get("bg").and_then(Value::as_str).filter(|s| is_hex_color(s)) {
            next.custom_colors.bg = v.to_owned();
        }
        if let Some(v) = custom.get("text").and_then(Value::as_str).filter(|s| is_hex_color(s)) {
            next.custom_colors.text = v.to_owned();
        }
        if let Some(v) = custom.get("border").and_then(Value::as_str).filter(|s| is_hex_color(s)) {
            next.custom_colors.border = v.to_owned();
        }
        if let Some(m) = custom.get("mode").and_then(Value::as_str) {
            next.custom_colors.mode_dark = m != "light";
        }
    }
    if let Some(me) = obj.get("mascotEnabled").and_then(Value::as_bool) {
        next.mascot_enabled = me;
    }
    if let Some(off) = obj.get("mascotOffset").and_then(Value::as_object) {
        let x = off.get("x").and_then(Value::as_f64).filter(|v| v.is_finite()).map(|v| (v as f32).clamp(-600.0, 60.0));
        let y = off.get("y").and_then(Value::as_f64).filter(|v| v.is_finite()).map(|v| (v as f32).clamp(-320.0, 0.0));
        if let Some(x) = x {
            next.mascot_offset.0 = x;
        }
        if let Some(y) = y {
            next.mascot_offset.1 = y;
        }
    }
    match obj.get("uiFont") {
        Some(Value::Null) => next.ui_font = None,
        Some(Value::String(font)) => {
            let font = font.trim();
            next.ui_font = (!font.is_empty()).then(|| font.to_owned());
        }
        _ => {}
    }
    if next == *guard {
        return false;
    }
    let (ior, disp) = if next.optical_shader {
        (next.glass_ior, next.glass_dispersion)
    } else {
        (1.0, 0.0)
    };
    *guard = next;
    drop(guard);
    rune_render_fx::set_backdrop_optics(ior, disp);
    crate::themes::bump_generation();
    true
}

fn env_skin() -> Option<ExcodeSkin> {
    std::env::var("EXCODE_SKIN").ok().and_then(|raw| ExcodeSkin::parse(&raw))
}

fn parse_glass_mode(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "tinted" | "tint" | "3" => Some(true),
        "clear" | "2" => Some(false),
        _ => None,
    }
}

fn is_hex_color(raw: &str) -> bool {
    let s = raw.trim();
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether the Liquid Glass variant is Tinted (true) or Clear (false).
pub fn glass_tinted() -> bool {
    if let Ok(raw) = std::env::var("EXCODE_GLASS_MODE")
        && let Some(v) = parse_glass_mode(&raw)
    {
        return v;
    }
    read().glass_tinted
}

/// Configured Liquid Glass frost blur radius in pixels (default 14.0).
pub fn glass_blur() -> f32 {
    read().glass_blur
}

/// Configured Liquid Glass index of refraction (default 1.52).
pub fn glass_ior() -> f32 {
    read().glass_ior
}

/// Configured Liquid Glass Cauchy RGB dispersion factor 0.0..=1.0 (default 0.22).
pub fn glass_dispersion() -> f32 {
    read().glass_dispersion
}

/// Whether the Liquid Glass optical backdrop shader is enabled.
pub fn optical_shader() -> bool {
    read().optical_shader
}

/// Whether exCode animated wallpapers and spring physics are enabled.
pub fn animations_enabled() -> bool {
    read().animations_enabled
}

/// Curated accent / Material You seed presets exposed in Settings → Appearance.
pub const ACCENT_PRESETS: &[(&str, &str)] = &[
    ("Violet", "#6750A4"),
    ("Ocean", "#0061A4"),
    ("Mint", "#2E6B4E"),
    ("Coral", "#C85A32"),
    ("Rose", "#A83268"),
    ("Amber", "#9C6B00"),
    ("Cyan", "#006874"),
    ("Crimson", "#BA1A1A"),
];

/// Active Material You button shape style.
pub fn m3_button_style() -> M3ButtonStyle {
    read().m3_button_style
}

/// Active Material You button corner radius (or full pill for non-M3 skins).
pub fn m3_button_radius() -> f32 {
    if is_material_you() {
        read().m3_button_style.radius()
    } else {
        radius::PILL
    }
}

/// Google Material 3 FAB / Extended FAB corner radius (`16dp` rounded-square by default,
/// honoring custom M3 button shape overrides when selected).
pub fn m3_fab_radius() -> f32 {
    match read().m3_button_style {
        M3ButtonStyle::Pill => 20.0,
        M3ButtonStyle::Squircle => 12.0,
        M3ButtonStyle::Cookie | M3ButtonStyle::Flower => 16.0,
        M3ButtonStyle::Clover => 18.0,
        M3ButtonStyle::Sunny | M3ButtonStyle::Burst => 15.0,
        M3ButtonStyle::Gem => 13.0,
    }
}

pub fn m3_scheme_variant() -> M3SchemeVariant {
    read().m3_scheme_variant
}

pub fn m3_contrast() -> M3Contrast {
    read().m3_contrast
}

pub fn m3_ambient_mode() -> M3AmbientMode {
    read().m3_ambient_mode
}

pub fn m3_chroma_scale() -> f32 {
    read().m3_chroma_scale
}

pub fn m3_brightness() -> f32 {
    read().m3_brightness
}

pub fn m3_shape_morph() -> bool {
    read().m3_shape_morph
}

/// Parses a user-entered HEX color (`#RRGGBB`, `RRGGBB`, `#RGB`, or `RGB`) into `#RRGGBB`.
pub fn parse_user_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.len() == 6 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(format!("#{}", trimmed.to_ascii_uppercase()))
    } else if trimmed.len() == 3 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = String::with_capacity(7);
        out.push('#');
        for ch in trimmed.chars() {
            let up = ch.to_ascii_uppercase();
            out.push(up);
            out.push(up);
        }
        Some(out)
    } else {
        None
    }
}

impl ExcodeAppearance {
    /// Records `hex` at the front of `m3_recent_colors` (deduplicated, max 10).
    pub fn push_recent_color(&mut self, hex: &str) {
        let Some(norm) = parse_user_hex(hex) else { return };
        self.m3_recent_colors.retain(|c| !c.eq_ignore_ascii_case(&norm));
        self.m3_recent_colors.insert(0, norm);
        self.m3_recent_colors.truncate(10);
    }

    /// Toggles `hex` in `m3_favorite_colors` (max 16).
    pub fn toggle_favorite_color(&mut self, hex: &str) {
        let Some(norm) = parse_user_hex(hex) else { return };
        if let Some(idx) = self.m3_favorite_colors.iter().position(|c| c.eq_ignore_ascii_case(&norm)) {
            self.m3_favorite_colors.remove(idx);
        } else {
            self.m3_favorite_colors.insert(0, norm);
            self.m3_favorite_colors.truncate(16);
        }
    }

    pub fn is_favorite_color(&self, hex: &str) -> bool {
        let Some(norm) = parse_user_hex(hex) else { return false };
        self.m3_favorite_colors.iter().any(|c| c.eq_ignore_ascii_case(&norm))
    }
}

/// Whether Material You dynamically tracks the desktop wallpaper color.
pub fn wallpaper_color_enabled() -> bool {
    read().wallpaper_color
}

/// Material You seed colour chosen by the plugin, Settings → Appearance, or desktop wallpaper.
pub fn m3_seed() -> String {
    let guard = read();
    if guard.wallpaper_color
        && let Some(wp) = crate::wallpaper_color::detect_wallpaper_seed()
    {
        return wp;
    }
    let seed = guard.m3_seed.clone();
    if is_hex_color(&seed) { seed } else { "#6750A4".to_owned() }
}

/// Updates the active Material You / accent seed colour immediately.
pub fn set_m3_seed(hex: &str) -> bool {
    if !is_hex_color(hex) {
        return false;
    }
    let normalized = hex.trim().to_ascii_uppercase();
    let mut guard = write();
    if guard.m3_seed == normalized {
        return false;
    }
    guard.m3_seed = normalized;
    drop(guard);
    crate::themes::bump_generation();
    true
}

fn skin_from_theme(theme_id: &str) -> Option<ExcodeSkin> {
    match ExcodeSkin::parse(theme_id) {
        Some(ExcodeSkin::MaterialYou) => Some(ExcodeSkin::MaterialYou),
        Some(ExcodeSkin::LiquidGlass) => Some(ExcodeSkin::LiquidGlass),
        _ => None,
    }
}

/// The active skin preset: explicit `EXCODE_SKIN` override, then the active exCode theme,
/// then the plugin's stored skin.
pub fn skin() -> ExcodeSkin {
    if let Some(skin) = env_skin() {
        return skin;
    }
    let stored = read();
    if let Some(skin) = stored.active_theme.as_deref().and_then(skin_from_theme) {
        return skin;
    }
    let active = crate::themes::active();
    if let Some(info) = crate::themes::all().get(active)
        && let Some(skin) = skin_from_theme(&info.id)
    {
        return skin;
    }
    stored.skin
}

/// The registered theme id the exCode plugin wants painted, if any.
pub fn active_theme() -> Option<String> {
    read().active_theme.clone()
}

/// Resolves the theme to paint: the exCode theme when it is registered, else the host setting.
pub fn resolved_theme(host_theme: &str) -> String {
    active_theme()
        .filter(|id| crate::themes::index(id) != 0)
        .unwrap_or_else(|| host_theme.to_owned())
}

/// Readable matte backing for fenced code and diff bodies. Liquid Glass uses the ink/paper
/// code tint from its palette, Material You uses `surfaceContainerHighest`, and Original keeps
/// the theme's code background.
pub fn code_surface_fill(p: &Pal) -> Color {
    p.code_bg
}

/// Diff file container fill: `surfaceContainerHigh` in Material You, the matte code backing
/// elsewhere.
pub fn diff_surface_fill(p: &Pal) -> Color {
    if is_material_you() { p.layer2 } else { p.code_bg }
}

fn scaled_radius(base: f32) -> f32 {
    (base * read().radius_scale).clamp(0.0, 48.0)
}

/// Corner radius for the composer box (`24dp` M3 container in Material You, else `radius::CARD`).
pub fn composer_radius(_base: f32) -> f32 {
    if is_material_you() {
        scaled_radius(24.0)
    } else {
        read().radius_composer.unwrap_or_else(|| scaled_radius(radius::CARD))
    }
}

/// Whether the Liquid Glass skin is active.
pub fn is_liquid_glass() -> bool {
    skin() == ExcodeSkin::LiquidGlass
}

/// Whether the Material You (M3) skin is active.
pub fn is_material_you() -> bool {
    skin() == ExcodeSkin::MaterialYou
}

/// Whether the Original / Claude Studio skin is active.
pub fn is_original() -> bool {
    skin() == ExcodeSkin::Original
}

/// Returns the animated backdrop shader mode for OllieCode animated themes (`kitAnimatedThemes`:
/// frost, obsidian, phosphor, porcelain, prism, vapor, plus aurora), or `None` if inactive.
pub fn ollie_animated_mode() -> Option<f32> {
    if skin() != ExcodeSkin::Original {
        return None;
    }
    let id = active_theme()?;
    let short = id.rsplit(':').next().unwrap_or(&id);
    match short {
        "excode-ollie-frost" => Some(4.0),
        "excode-ollie-obsidian" => Some(5.0),
        "excode-ollie-phosphor" => Some(6.0),
        "excode-ollie-porcelain" => Some(7.0),
        "excode-ollie-prism" => Some(8.0),
        "excode-ollie-vapor" => Some(9.0),
        "excode-ollie-aurora" => Some(10.0),
        _ => None,
    }
}

/// Whether the active theme/skin renders a live animated ambient backdrop shader.
pub fn has_animated_backdrop() -> bool {
    animations_enabled()
        && ((is_material_you() && m3_ambient_mode() != M3AmbientMode::Off)
            || is_liquid_glass()
            || ollie_animated_mode().is_some())
}

/// Unified corner radius for cards and tiles across all skins (scaled by `radius_scale`).
pub fn card_radius(_base: f32) -> f32 {
    scaled_radius(if is_material_you() { 16.0 } else { radius::CARD })
}

/// Unified corner radius for small inline elements and badges (scaled by `radius_scale`).
pub fn small_radius(_base: f32) -> f32 {
    scaled_radius(if is_material_you() { 8.0 } else { radius::SMALL })
}

/// Unified radius for controls: buttons, pills, tabs and fields across all skins.
pub fn control_radius(_base: f32) -> f32 {
    m3_button_radius()
}

/// Full pill radius across all skins (honors Material You button style when M3 is active).
pub fn pill_or(_base: f32) -> f32 {
    m3_button_radius()
}

/// Unified radius for popup, dialog, modal and panel surfaces across all skins (scaled by `radius_scale`).
/// Google Material 3 Extra Large dialogs and sheets use `28dp`.
pub fn panel_radius(_base: f32) -> f32 {
    scaled_radius(if is_material_you() { 28.0 } else { radius::PANEL })
}

/// Unified radius for list and menu rows nested inside panels (scaled by `radius_scale`).
pub fn row_radius(_base: f32) -> f32 {
    scaled_radius(radius::ROW)
}

/// Radius for sidebar navigation rows: full pill across all skins.
pub fn nav_row_radius(_base: f32) -> f32 {
    radius::PILL
}

/// Background tint opacity over frosted surfaces.
pub fn frost_alpha() -> f32 {
    match skin() {
        ExcodeSkin::LiquidGlass => if glass_tinted() { 0.80 } else { 0.62 },
        other => other.frost(),
    }
}

/// Brand wordmark text; empty names fall back to `exCode`.
pub fn brand_name() -> String {
    let name = read().brand_name.trim().to_owned();
    if name.is_empty() {
        BRAND_FALLBACK.to_owned()
    } else {
        name
    }
}

/// Optional UI font family name chosen by the plugin.
pub fn ui_font() -> Option<String> {
    let font = read().ui_font.clone()?;
    let font = font.trim();
    (!font.is_empty()).then(|| font.to_owned())
}

/// Whether the interactive Clawd mascot is enabled above the composer.
pub fn mascot_enabled() -> bool {
    read().mascot_enabled
}

/// Persisted Clawd mascot resting offset `(x, y)` in logical points.
pub fn mascot_offset() -> (f32, f32) {
    read().mascot_offset
}

/// Whether quick-action prompt chips below the new-session composer are enabled.
pub fn quick_actions_enabled() -> bool {
    read().quick_actions_enabled
}

/// Mutates the process-wide exCode appearance, re-syncs backdrop optics and exCode themes,
/// and returns `(changed, snapshot)`.
pub fn update(f: impl FnOnce(&mut ExcodeAppearance)) -> (bool, ExcodeAppearance) {
    let mut guard = write();
    let mut next = guard.clone();
    f(&mut next);
    next.radius_scale = next.radius_scale.clamp(RADIUS_MIN, RADIUS_MAX);
    next.glass_blur = next.glass_blur.clamp(0.0, 36.0);
    next.glass_ior = next.glass_ior.clamp(1.0, 2.2);
    next.glass_dispersion = next.glass_dispersion.clamp(0.0, 1.0);
    next.m3_chroma_scale = next.m3_chroma_scale.clamp(0.5, 1.6);
    next.m3_brightness = next.m3_brightness.clamp(0.15, 1.0);
    next.mascot_offset.0 = next.mascot_offset.0.clamp(-600.0, 60.0);
    next.mascot_offset.1 = next.mascot_offset.1.clamp(-320.0, 0.0);
    if !is_hex_color(&next.m3_seed) {
        next.m3_seed = "#6750A4".to_owned();
    } else {
        next.m3_seed = next.m3_seed.trim().to_ascii_uppercase();
    }
    let changed = next != *guard;
    if changed {
        let (ior, disp) = if next.optical_shader {
            (next.glass_ior, next.glass_dispersion)
        } else {
            (1.0, 0.0)
        };
        *guard = next.clone();
        drop(guard);
        rune_render_fx::set_backdrop_optics(ior, disp);
        crate::excode_themes::sync_themes(&next);
        crate::themes::bump_generation();
    }
    (changed, next)
}

/// Resets exCode appearance back to defaults and re-syncs themes.
pub fn reset_defaults() -> ExcodeAppearance {
    let (_, snap) = update(|a| *a = ExcodeAppearance::default());
    snap
}
