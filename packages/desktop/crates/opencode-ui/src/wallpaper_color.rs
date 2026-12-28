//! Detects the active desktop wallpaper accent/seed color on Linux (Hyprland / Quickshell /
//! illogical-impulse, Matugen, Pywal) so Material You can dynamically match the user's wallpaper.

#![forbid(unsafe_code)]

use std::sync::{Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

#[cfg(not(target_arch = "wasm32"))]
struct Cache {
    checked_at: Option<Instant>,
    seed: Option<String>,
    accent_checked_at: Option<Instant>,
    accent: Option<String>,
}

#[cfg(not(target_arch = "wasm32"))]
fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| {
        Mutex::new(Cache {
            checked_at: None,
            seed: None,
            accent_checked_at: None,
            accent: None,
        })
    })
}

fn normalize_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(format!("#{}", hex.to_ascii_uppercase()))
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_json_color(path: &PathBuf, keys: &[&str]) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&text).ok()?;
    for key in keys {
        if let Some(s) = val.get(*key).and_then(serde_json::Value::as_str)
            && let Some(hex) = normalize_hex(s)
        {
            return Some(hex);
        }
        if let Some(colors) = val.get("colors").and_then(serde_json::Value::as_object) {
            if let Some(s) = colors.get(*key).and_then(serde_json::Value::as_str)
                && let Some(hex) = normalize_hex(s)
            {
                return Some(hex);
            }
            if let Some(obj) = colors.get(*key).and_then(serde_json::Value::as_object) {
                for mode in ["default", "dark", "light"] {
                    if let Some(s) = obj.get(mode).and_then(serde_json::Value::as_str)
                        && let Some(hex) = normalize_hex(s)
                    {
                        return Some(hex);
                    }
                }
            }
        }
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
fn probe_wallpaper_seed() -> Option<String> {
    let home = home_dir()?;

    // 1. Quickshell / illogical-impulse Material You JSON (prefer generated primary/source_color
    // over raw `color.txt`, which can be a dark desaturated background sample).
    let qs_json = home.join(".local/state/quickshell/user/generated/colors.json");
    if let Some(hex) = read_json_color(&qs_json, &["source_color", "primary", "primaryContainer", "accent"]) {
        return Some(hex);
    }

    // 2. Matugen cache
    let matugen = home.join(".cache/matugen/colors.json");
    if let Some(hex) = read_json_color(&matugen, &["source_color", "primary"]) {
        return Some(hex);
    }

    // 3. Pywal / Wallust cache
    let wal = home.join(".cache/wal/colors.json");
    if let Some(hex) = read_json_color(&wal, &["color4", "color1", "color2", "color6"]) {
        return Some(hex);
    }

    // 4. Fallback: Quickshell direct seed file (`~/.local/state/quickshell/user/generated/color.txt`)
    let qs_color = home.join(".local/state/quickshell/user/generated/color.txt");
    if let Ok(text) = std::fs::read_to_string(&qs_color)
        && let Some(hex) = text.lines().find_map(normalize_hex)
    {
        return Some(hex);
    }

    None
}

/// Forces the next [`detect_wallpaper_seed`] call to re-read wallpaper color files from disk.
pub fn invalidate_cache() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
        guard.checked_at = None;
        guard.accent_checked_at = None;
    }
}

/// Returns the detected desktop wallpaper seed `#RRGGBB`, cached for 2 seconds so UI reads stay fast.
pub fn detect_wallpaper_seed() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
        let fresh = guard
            .checked_at
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
        if fresh {
            return guard.seed.clone();
        }
        let next = probe_wallpaper_seed();
        guard.checked_at = Some(Instant::now());
        guard.seed = next.clone();
        next
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn probe_wallpaper_accent() -> Option<String> {
    let home = home_dir()?;
    let qs_json = home.join(".local/state/quickshell/user/generated/colors.json");
    if let Some(hex) = read_json_color(&qs_json, &["primary", "secondary", "source_color"]) {
        return Some(hex);
    }
    let matugen = home.join(".cache/matugen/colors.json");
    if let Some(hex) = read_json_color(&matugen, &["primary", "source_color"]) {
        return Some(hex);
    }
    let wal = home.join(".cache/wal/colors.json");
    if let Some(hex) = read_json_color(&wal, &["color4", "color1", "color2", "color6"]) {
        return Some(hex);
    }
    probe_wallpaper_seed()
}

/// Returns a vivid accent hex color representing the desktop wallpaper or system accent
/// (preferring Quickshell/Matugen `primary` so the UI icon visibly matches the desktop accent),
/// cached for 2 seconds so UI renders never perform uncached disk I/O.
pub fn detect_wallpaper_accent() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
        let fresh = guard
            .accent_checked_at
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
        if fresh {
            return guard.accent.clone();
        }
        let next = probe_wallpaper_accent();
        guard.accent_checked_at = Some(Instant::now());
        guard.accent = next.clone();
        next
    }
}

/// Polls for desktop wallpaper color changes when wallpaper-color sync is enabled.
/// Returns `true` and bumps the theme generation when the detected seed changes.
pub fn poll_wallpaper_change() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if !crate::excode_style::wallpaper_color_enabled() {
            return false;
        }
        let mut guard = cache().lock().unwrap_or_else(|e| e.into_inner());
        let fresh = guard
            .checked_at
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2));
        if fresh {
            return false;
        }
        let next = probe_wallpaper_seed();
        guard.checked_at = Some(Instant::now());
        if guard.seed != next {
            guard.seed = next;
            drop(guard);
            crate::themes::bump_generation();
            return true;
        }
        false
    }
}
