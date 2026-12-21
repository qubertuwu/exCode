//! Global eXCode appearance hooks: skin, radii, brand wordmark and UI font.
//!
//! The `excode` plugin's persistent `state` store is the single source. Desktop syncs it into
//! this process-wide store while the UI reads plain values from here, so plugin skips, window
//! restores and secondary windows all agree without adding fields to `App`.

#![forbid(unsafe_code)]

use std::sync::{OnceLock, RwLock, RwLockReadGuard, RwLockWriteGuard};

use serde_json::Value;

const BRAND_FALLBACK: &str = "eXCode";
const RADIUS_MIN: f32 = 0.4;
const RADIUS_MAX: f32 = 2.4;

/// The interface skin preset chosen by the eXCode plugin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExcodeSkin {
    #[default]
    Original,
    MaterialYou,
    LiquidGlass,
}

impl ExcodeSkin {
    fn preset_radius(self) -> f32 {
        match self {
            Self::Original => 1.0,
            Self::MaterialYou => 1.45,
            Self::LiquidGlass => 1.65,
        }
    }

    fn frost(self) -> f32 {
        match self {
            Self::Original => 0.92,
            Self::MaterialYou => 0.97,
            Self::LiquidGlass => 0.74,
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        let key = raw.trim().to_ascii_lowercase().replace('_', "-");
        let key = key.strip_prefix("excode-").unwrap_or(&key);
        match key {
            "original" => Some(Self::Original),
            "material-you" | "materialyou" | "m3" => Some(Self::MaterialYou),
            "liquid-glass" | "liquidglass" | "glass" => Some(Self::LiquidGlass),
            _ => None,
        }
    }
}

/// Resolved eXCode appearance. `radius_scale` is clamped to `0.4..=2.4` by [`apply_from_json`];
/// `radius_composer` is an optional explicit composer radius in points.
#[derive(Clone, Debug, PartialEq)]
pub struct ExcodeAppearance {
    pub skin: ExcodeSkin,
    pub radius_scale: f32,
    pub radius_composer: Option<f32>,
    pub brand_name: String,
    pub ui_font: Option<String>,
}

impl Default for ExcodeAppearance {
    fn default() -> Self {
        Self {
            skin: ExcodeSkin::Original,
            radius_scale: 1.0,
            radius_composer: None,
            brand_name: BRAND_FALLBACK.to_owned(),
            ui_font: None,
        }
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
    match obj.get("radiusComposer") {
        Some(Value::Null) => next.radius_composer = None,
        Some(v) => {
            if let Some(radius) = v.as_f64().filter(|v| v.is_finite()) {
                next.radius_composer = Some((radius as f32).clamp(0.0, 96.0));
            }
        }
        None => {}
    }
    if let Some(name) = obj.get("brandName").and_then(Value::as_str) {
        next.brand_name = name.trim().chars().take(64).collect();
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
    *guard = next;
    true
}

/// The active skin preset.
pub fn skin() -> ExcodeSkin {
    read().skin
}

/// Corner radius for the composer box (`base` is the built-in 10 pt radius).
pub fn composer_radius(base: f32) -> f32 {
    let current = read();
    current
        .radius_composer
        .unwrap_or(base * current.radius_scale)
}

/// Scaled radius for popup/panel surfaces.
pub fn panel_radius(base: f32) -> f32 {
    base * read().radius_scale
}

/// Scaled radius for list/menu rows.
pub fn row_radius(base: f32) -> f32 {
    base * read().radius_scale
}

/// Background tint opacity over frosted surfaces.
pub fn frost_alpha() -> f32 {
    read().skin.frost()
}

/// Brand wordmark text; empty names fall back to `eXCode`.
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
