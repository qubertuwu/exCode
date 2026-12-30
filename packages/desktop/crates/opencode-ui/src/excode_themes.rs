//! Native exCode theme catalog, Material 3 Expressive theme synthesis (built directly on
//! [`crate::m3_hct`]), custom theme constructor, and UI presets.
//!
//! Replaces `plugins/excode/{m3.js, hct.js, themes.js, tokens.js}` with zero JS duplication.

use serde_json::{Map, Value};

use crate::excode_style::{ExcodeAppearance, ExcodeCustomColors, ExcodeSkin};
use crate::m3_hct::{self, Hct, TonalPalette};

pub const DEFAULT_SEED: &str = "#6750A4";

/// Curated Material You Expressive seed presets.
pub const M3_PRESET_SEEDS: &[(&str, &str, &str)] = &[
    ("material", "Material Purple", "#6750A4"),
    ("sage", "Sage Mint", "#76C893"),
    ("teal", "Teal Expressive", "#006B5A"),
    ("blue", "Google Blue", "#0B57D0"),
    ("rose", "Rose", "#B3265A"),
    ("amber", "Amber", "#9C5700"),
    ("forest", "Forest", "#2E6B3E"),
    ("indigo", "Indigo", "#3F51B5"),
    ("crimson", "Crimson", "#BA1A1A"),
    ("cyan", "Cyan", "#006874"),
];

/// Curated UI font choices shown in exCode Settings.
pub const EXCODE_FONTS: &[(&str, &str)] = &[
    ("", "System Default"),
    ("Inter", "Inter"),
    ("JetBrains Mono", "JetBrains Mono"),
    ("IBM Plex Sans", "IBM Plex Sans"),
    ("Geist", "Geist"),
    ("SF Pro Display", "SF Pro Display"),
    ("Roboto", "Roboto"),
    ("Ubuntu", "Ubuntu"),
];

/// Quick-action prompt chips shown under the new-session composer.
pub struct QuickAction {
    pub id: &'static str,
    pub label_ru: &'static str,
    pub label_en: &'static str,
    pub prompt_ru: &'static str,
    pub prompt_en: &'static str,
}

pub const QUICK_ACTIONS: &[QuickAction] = &[
    QuickAction {
        id: "explain",
        label_ru: "Объясни проект",
        label_en: "Explain codebase",
        prompt_ru: "Изучи структуру этого проекта и кратко объясни его архитектуру и ключевые модули.",
        prompt_en: "Explore this repository and briefly explain its architecture and key modules.",
    },
    QuickAction {
        id: "review",
        label_ru: "Ревью изменений",
        label_en: "Review changes",
        prompt_ru: "Проверь текущие изменения в git diff на баги, риски и возможные улучшения.",
        prompt_en: "Review the current git diff for bugs, edge cases, and potential improvements.",
    },
    QuickAction {
        id: "fix",
        label_ru: "Найти и починить баг",
        label_en: "Fix a bug",
        prompt_ru: "Помоги найти причину ошибки и предложить минимальное надёжное исправление: ",
        prompt_en: "Help me diagnose the root cause of a bug and propose a minimal, safe fix: ",
    },
    QuickAction {
        id: "tests",
        label_ru: "Написать тесты",
        label_en: "Write tests",
        prompt_ru: "Напиши качественные unit-тесты для ключевой логики и проверь, что они проходят.",
        prompt_en: "Write focused unit tests for the core logic and verify they pass.",
    },
];

/// Display group for the exCode theme catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeGroup {
    AiIdes,
    Vibrant,
    Skins,
    OllieCode,
    Custom,
}

impl ThemeGroup {
    pub const ALL: &'static [ThemeGroup] = &[
        ThemeGroup::AiIdes,
        ThemeGroup::Vibrant,
        ThemeGroup::Skins,
        ThemeGroup::OllieCode,
        ThemeGroup::Custom,
    ];

    pub const fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (ThemeGroup::AiIdes, _) => "AI IDEs",
            (ThemeGroup::Vibrant, true) => "Яркие",
            (ThemeGroup::Vibrant, false) => "Vibrant",
            (ThemeGroup::Skins, true) => "Скины",
            (ThemeGroup::Skins, false) => "Skins",
            (ThemeGroup::OllieCode, _) => "OllieCode",
            (ThemeGroup::Custom, true) => "Своя",
            (ThemeGroup::Custom, false) => "Custom",
        }
    }
}

/// Preview swatch metadata for rendering a theme card in Settings.
#[derive(Clone, Debug)]
pub struct ThemeCardInfo {
    /// Full registered theme id (e.g. `"excode:excode-antigravity"`).
    pub id: String,
    /// Short id without `"excode:"` prefix (e.g. `"excode-antigravity"`).
    pub short_id: String,
    pub name: String,
    pub group: ThemeGroup,
    pub animated: bool,
    pub bg: String,
    pub surface: String,
    pub accent: String,
    pub text: String,
    pub border: String,
}

struct FlatPalette {
    bg: &'static str,
    subtle: &'static str,
    l1: &'static str,
    l2: &'static str,
    l3: &'static str,
    accent: &'static str,
    accent_fill: &'static str,
    accent_text: &'static str,
    accent_hover: &'static str,
    on_accent: &'static str,
    text: &'static str,
    muted: &'static str,
    faint: &'static str,
    border: &'static str,
    border_strong: &'static str,
    danger: &'static str,
    warn: &'static str,
    success: &'static str,
    info: &'static str,
}

fn hex_str(argb: u32) -> String {
    format!("#{:06x}", argb & 0x00ff_ffff)
}

fn rel_lum(argb: u32) -> f64 {
    let r = m3_hct::linearized(((argb >> 16) & 0xff) as f64) / 100.0;
    let g = m3_hct::linearized(((argb >> 8) & 0xff) as f64) / 100.0;
    let b = m3_hct::linearized((argb & 0xff) as f64) / 100.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast_ratio(a: u32, b: u32) -> f64 {
    let la = rel_lum(a);
    let lb = rel_lum(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn pick_aa(candidate: Option<&str>, bg: u32, fallback: u32) -> u32 {
    if let Some(hex) = candidate
        && let Some(argb) = m3_hct::parse_hex(hex)
        && contrast_ratio(argb, bg) >= 4.5
    {
        return argb;
    }
    fallback
}

fn away_from(hue: f64, accent_hue: f64, sep: f64) -> f64 {
    let d = (hue - accent_hue).abs() % 360.0;
    let dist = if d > 180.0 { 360.0 - d } else { d };
    if dist < sep { (hue + sep + 6.0) % 360.0 } else { hue }
}

fn put(m: &mut Map<String, Value>, k: &str, v: impl Into<String>) {
    m.insert(k.to_owned(), Value::String(v.into()));
}

fn flat_to_tokens(p: &FlatPalette) -> Map<String, Value> {
    let mut m = Map::with_capacity(64);
    put(&mut m, "background-base", p.bg);
    put(&mut m, "background-weak", p.subtle);
    put(&mut m, "background-strong", p.l1);
    put(&mut m, "background-stronger", p.l2);
    put(&mut m, "surface-base", p.bg);
    put(&mut m, "surface-weak", p.subtle);
    put(&mut m, "surface-raised-base", p.l1);
    put(&mut m, "surface-raised-stronger-non-alpha", p.l2);
    put(&mut m, "surface-raised-base-hover", p.l2);
    put(&mut m, "surface-base-hover", p.l1);
    put(&mut m, "surface-base-active", p.l2);
    put(&mut m, "surface-inset-base", p.l3);
    put(&mut m, "surface-inset-base-hover", p.l3);
    put(&mut m, "text-stronger", p.text);
    put(&mut m, "text-strong", p.text);
    put(&mut m, "text-base", p.text);
    put(&mut m, "text-weak", p.muted);
    put(&mut m, "text-weaker", p.faint);
    put(&mut m, "icon-base", p.muted);
    put(&mut m, "icon-strong-base", p.text);
    put(&mut m, "icon-weak-base", p.faint);
    put(&mut m, "icon-interactive-base", p.accent_text);
    put(&mut m, "icon-warning-base", p.warn);
    put(&mut m, "border-base", p.border);
    put(&mut m, "border-weak-base", p.border);
    put(&mut m, "border-strong", p.border_strong);
    put(&mut m, "input-text-base", p.text);
    put(&mut m, "input-placeholder", p.muted);
    put(&mut m, "syntax-comment", p.faint);
    put(&mut m, "syntax-string", p.success);
    put(&mut m, "syntax-keyword", p.accent_text);
    put(&mut m, "syntax-primitive", p.warn);
    put(&mut m, "syntax-property", p.text);
    put(&mut m, "syntax-type", p.accent_text);
    put(&mut m, "syntax-constant", p.warn);
    put(&mut m, "syntax-punctuation", p.muted);
    put(&mut m, "syntax-operator", p.muted);
    put(&mut m, "syntax-regexp", p.accent_text);
    put(&mut m, "syntax-info", p.info);
    put(&mut m, "syntax-variable", p.text);
    put(&mut m, "syntax-diff-add", p.success);
    put(&mut m, "syntax-diff-delete", p.danger);

    // v2 palette tokens (consumed by `palette.rs` via `k!(...)` without any `v2-` prefix)
    put(&mut m, "background-bg-base", p.bg);
    put(&mut m, "background-bg-deep", p.subtle);
    put(&mut m, "background-bg-layer-01", p.l1);
    put(&mut m, "background-bg-layer-02", p.l2);
    put(&mut m, "background-bg-layer-03", p.l3);
    put(&mut m, "background-bg-layer-04", p.l3);
    put(&mut m, "background-bg-accent", p.accent_fill);
    put(&mut m, "background-bg-contrast", p.accent_fill);
    put(&mut m, "background-bg-inverse", p.text);
    put(&mut m, "background-bg-icon-button-contrast", p.accent_fill);
    put(&mut m, "background-bg-button-neutral", p.l1);
    put(&mut m, "background-bg-code-path", p.l1);
    put(&mut m, "text-text-base", p.text);
    put(&mut m, "text-text-muted", p.muted);
    put(&mut m, "text-text-faint", p.faint);
    put(&mut m, "text-text-accent", p.accent_text);
    put(&mut m, "text-text-accent-hover", p.accent_hover);
    put(&mut m, "text-text-contrast", p.on_accent);
    put(&mut m, "text-text-inverse", p.bg);
    put(&mut m, "text-text-code-accent", p.accent_text);
    put(&mut m, "text-text-code-path", p.accent_text);
    put(&mut m, "icon-icon-base", p.text);
    put(&mut m, "icon-icon-muted", p.muted);
    put(&mut m, "icon-icon-faint", p.faint);
    put(&mut m, "icon-icon-accent", p.accent_text);
    put(&mut m, "icon-icon-accent-hover", p.accent_hover);
    put(&mut m, "icon-icon-contrast", p.on_accent);
    put(&mut m, "icon-icon-inverse", p.bg);
    put(&mut m, "border-border-base", p.border);
    put(&mut m, "border-border-muted", p.border);
    put(&mut m, "border-border-strong", p.border_strong);
    put(&mut m, "border-border-focus", p.accent_fill);
    put(&mut m, "border-border-inverse", p.text);
    put(&mut m, "state-fg-success", p.success);
    put(&mut m, "state-fg-warning", p.warn);
    put(&mut m, "state-fg-danger", p.danger);
    put(&mut m, "state-fg-info", p.info);
    m
}

struct M3VariantOpts<'a> {
    accent: Option<&'a str>,
    bg: Option<&'a str>,
    text: Option<&'a str>,
    border: Option<&'a str>,
}

fn build_m3_variant(seed_hex: &str, dark: bool, opts: M3VariantOpts<'_>) -> Map<String, Value> {
    let seed_str = opts
        .accent
        .filter(|s| m3_hct::parse_hex(s).is_some())
        .unwrap_or(seed_hex);
    let seed_argb = m3_hct::parse_hex(seed_str)
        .unwrap_or_else(|| m3_hct::parse_hex(DEFAULT_SEED).unwrap());
    let hct = Hct::from_int(seed_argb);
    let s = m3_hct::scheme_with(
        seed_str,
        dark,
        crate::excode_style::m3_scheme_variant(),
        crate::excode_style::m3_contrast(),
        crate::excode_style::m3_chroma_scale() as f64,
    );

    let bg_argb = opts
        .bg
        .and_then(m3_hct::parse_hex)
        .unwrap_or(s.surface_container_lowest);
    let text_argb = pick_aa(opts.text, bg_argb, s.on_surface);
    let muted_argb = if contrast_ratio(s.on_surface_variant, bg_argb) >= 4.5 {
        s.on_surface_variant
    } else {
        text_argb
    };
    let nv_faint = TonalPalette::from_hue_and_chroma(hct.hue, 8.0).tone(if dark { 66.0 } else { 44.0 });
    let faint_argb = if contrast_ratio(nv_faint, bg_argb) >= 4.5 {
        nv_faint
    } else {
        muted_argb
    };

    let bg = hex_str(bg_argb);
    let text = hex_str(text_argb);
    let muted = hex_str(muted_argb);
    let faint = hex_str(faint_argb);
    let outline_var_hex = hex_str(s.outline_variant);
    let border = opts
        .border
        .filter(|b| m3_hct::parse_hex(b).is_some())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("{}{}", outline_var_hex, if dark { "8C" } else { "B3" }));

    let primary_pal = TonalPalette::from_hue_and_chroma(hct.hue, 42.0 * crate::excode_style::m3_chroma_scale() as f64);
    let accent = hex_str(s.primary);
    let accent_hover = hex_str(primary_pal.tone(if dark { 90.0 } else { 30.0 }));
    let on_primary = hex_str(s.on_primary);
    let secondary_container = hex_str(s.secondary_container);
    let tertiary = hex_str(s.tertiary);
    let outline = hex_str(s.outline);
    let error = hex_str(s.error);

    let h_s = away_from(150.0, hct.hue, 18.0);
    let h_w = away_from(75.0, hct.hue, 18.0);
    let h_i = away_from(232.0, hct.hue, 18.0);
    let success = hex_str(TonalPalette::from_hue_and_chroma(h_s, 46.0).tone(if dark { 80.0 } else { 38.0 }));
    let warning = hex_str(TonalPalette::from_hue_and_chroma(h_w, 60.0).tone(if dark { 82.0 } else { 36.0 }));
    let info = hex_str(TonalPalette::from_hue_and_chroma(h_i, 44.0).tone(if dark { 80.0 } else { 40.0 }));

    let layer0 = hex_str(s.surface_container_low);
    let layer1 = hex_str(s.surface_container);
    let layer2 = hex_str(s.surface_container_high);
    let layer3 = hex_str(s.surface_container_highest);
    let inv_surface = hex_str(s.inverse_surface);
    let inv_on_surface = hex_str(s.inverse_on_surface);

    let mut m = Map::with_capacity(72);
    put(&mut m, "background-base", &bg);
    put(&mut m, "background-weak", &layer0);
    put(&mut m, "background-strong", &layer2);
    put(&mut m, "background-stronger", &layer3);
    put(&mut m, "surface-base", &bg);
    put(&mut m, "surface-weak", &layer0);
    put(&mut m, "surface-raised-base", &layer1);
    put(&mut m, "surface-raised-stronger-non-alpha", &layer3);
    put(&mut m, "surface-raised-base-hover", &layer2);
    put(&mut m, "surface-base-hover", &layer1);
    put(&mut m, "surface-base-active", &secondary_container);
    put(&mut m, "surface-inset-base", &layer2);
    put(&mut m, "surface-inset-base-hover", &layer3);
    put(&mut m, "text-stronger", &text);
    put(&mut m, "text-strong", &text);
    put(&mut m, "text-base", &text);
    put(&mut m, "text-weak", &muted);
    put(&mut m, "text-weaker", &faint);
    put(&mut m, "icon-base", &muted);
    put(&mut m, "icon-strong-base", &text);
    put(&mut m, "icon-weak-base", &faint);
    put(&mut m, "icon-interactive-base", &accent);
    put(&mut m, "icon-warning-base", &warning);
    put(&mut m, "border-base", &border);
    put(&mut m, "border-weak-base", &border);
    put(&mut m, "border-strong", &outline);
    put(&mut m, "input-text-base", &text);
    put(&mut m, "input-placeholder", &muted);
    put(&mut m, "syntax-comment", &faint);
    put(&mut m, "syntax-string", &success);
    put(&mut m, "syntax-keyword", &accent);
    put(&mut m, "syntax-primitive", &warning);
    put(&mut m, "syntax-property", &text);
    put(&mut m, "syntax-type", &tertiary);
    put(&mut m, "syntax-constant", &warning);
    put(&mut m, "syntax-punctuation", &muted);
    put(&mut m, "syntax-operator", &muted);
    put(&mut m, "syntax-regexp", &tertiary);
    put(&mut m, "syntax-info", &info);
    put(&mut m, "syntax-variable", &text);
    put(&mut m, "syntax-diff-add", &success);
    put(&mut m, "syntax-diff-delete", &error);

    put(&mut m, "v2-background-bg-base", &bg);
    put(&mut m, "v2-background-bg-deep", &layer0);
    put(&mut m, "v2-background-bg-layer-01", &layer1);
    put(&mut m, "v2-background-bg-layer-02", &layer2);
    put(&mut m, "v2-background-bg-layer-03", &layer3);
    put(&mut m, "v2-background-bg-layer-04", &layer3);
    put(&mut m, "v2-background-bg-accent", &accent);
    put(&mut m, "v2-background-bg-contrast", &accent);
    put(&mut m, "v2-background-bg-icon-button-contrast", &accent);
    put(&mut m, "v2-background-bg-button-neutral", &layer2);
    put(&mut m, "v2-background-bg-code-path", &layer1);
    put(&mut m, "v2-background-bg-inverse", &inv_surface);
    put(&mut m, "v2-text-text-base", &text);
    put(&mut m, "v2-text-text-muted", &muted);
    put(&mut m, "v2-text-text-faint", &faint);
    put(&mut m, "v2-text-text-accent", &accent);
    put(&mut m, "v2-text-text-accent-hover", &accent_hover);
    put(&mut m, "v2-text-text-inverse", &inv_on_surface);
    put(&mut m, "v2-text-text-contrast", &on_primary);
    put(&mut m, "v2-text-text-code-accent", &accent);
    put(&mut m, "v2-text-text-code-path", &accent);
    put(&mut m, "v2-icon-icon-base", &text);
    put(&mut m, "v2-icon-icon-muted", &muted);
    put(&mut m, "v2-icon-icon-faint", &faint);
    put(&mut m, "v2-icon-icon-accent", &accent);
    put(&mut m, "v2-icon-icon-accent-hover", &accent_hover);
    put(&mut m, "v2-icon-icon-contrast", &on_primary);
    put(&mut m, "v2-icon-icon-inverse", &inv_on_surface);
    put(&mut m, "v2-border-border-base", &border);
    put(&mut m, "v2-border-border-muted", &border);
    put(&mut m, "v2-border-border-strong", &outline);
    put(&mut m, "v2-border-border-focus", &accent);
    put(&mut m, "v2-border-border-inverse", &outline);
    m
}

fn build_custom_tokens(c: &ExcodeCustomColors) -> [Map<String, Value>; 2] {
    let accent = if m3_hct::parse_hex(&c.accent).is_some() { c.accent.as_str() } else { DEFAULT_SEED };
    let bg_valid = m3_hct::parse_hex(&c.bg).is_some();
    let light = build_m3_variant(
        accent,
        false,
        M3VariantOpts {
            accent: Some(accent),
            bg: if bg_valid && !c.mode_dark { Some(&c.bg) } else { None },
            text: Some(&c.text),
            border: Some(&c.border),
        },
    );
    let dark = build_m3_variant(
        accent,
        true,
        M3VariantOpts {
            accent: Some(accent),
            bg: if bg_valid && c.mode_dark { Some(&c.bg) } else { None },
            text: Some(&c.text),
            border: Some(&c.border),
        },
    );
    [light, dark]
}

struct StaticThemeDef {
    short_id: &'static str,
    name: &'static str,
    group: ThemeGroup,
    light: FlatPalette,
    dark: FlatPalette,
}

const STATIC_THEMES: &[StaticThemeDef] = &[
    StaticThemeDef {
        short_id: "excode-antigravity",
        name: "exCode · Antigravity",
        group: ThemeGroup::AiIdes,
        light: FlatPalette {
            bg: "#fbfcff", subtle: "#f7f9ff", l1: "#ffffff", l2: "#f0f2f7", l3: "#e6eaf2",
            accent: "#4d6bfe", accent_fill: "#3b56d9", accent_text: "#3b56d9", accent_hover: "#2f46b8",
            on_accent: "#ffffff", text: "#131416", muted: "#646871", faint: "#6c727c",
            border: "#e3e6ef", border_strong: "#c9cfdd",
            danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#3b56d9",
        },
        dark: FlatPalette {
            bg: "#0e1117", subtle: "#141821", l1: "#1a1f2a", l2: "#212633", l3: "#2a3040",
            accent: "#6c8eff", accent_fill: "#4a63ef", accent_text: "#8fa4ff", accent_hover: "#a7b8ff",
            on_accent: "#ffffff", text: "#F3F4F6", muted: "#A6B0BE", faint: "#8690A0",
            border: "#252b38", border_strong: "#32394a",
            danger: "#ef8585", warn: "#e2a45f", success: "#63c59a", info: "#8fa4ff",
        },
    },
    StaticThemeDef {
        short_id: "excode-claude-code",
        name: "exCode · Claude Code",
        group: ThemeGroup::AiIdes,
        light: FlatPalette {
            bg: "#ffffff", subtle: "#fafafa", l1: "#fafafa", l2: "#f2f2f2", l3: "#e9e9e9",
            accent: "#d97757", accent_fill: "#b4562f", accent_text: "#a34a26", accent_hover: "#8f3f21",
            on_accent: "#ffffff", text: "#161616", muted: "#70696b", faint: "#766e70",
            border: "#e9e9e9", border_strong: "#dedede",
            danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#184f95",
        },
        dark: FlatPalette {
            bg: "#191919", subtle: "#141414", l1: "#232323", l2: "#2a2a2a", l3: "#313131",
            accent: "#d97757", accent_fill: "#b4562f", accent_text: "#e08b6d", accent_hover: "#f0a184",
            on_accent: "#ffffff", text: "#fdfdfd", muted: "#9c9395", faint: "#8a8284",
            border: "#2b2b2b", border_strong: "#3a3a3a",
            danger: "#ef8585", warn: "#e2a45f", success: "#63c59a", info: "#8ab4f8",
        },
    },
    StaticThemeDef {
        short_id: "excode-codex",
        name: "exCode · Codex",
        group: ThemeGroup::AiIdes,
        light: FlatPalette {
            bg: "#ffffff", subtle: "#f7f8f9", l1: "#f7f8f9", l2: "#eef0f2", l3: "#e5e8eb",
            accent: "#059669", accent_fill: "#047857", accent_text: "#047857", accent_hover: "#036b4e",
            on_accent: "#ffffff", text: "#111417", muted: "#5b6167", faint: "#6b7178",
            border: "#dcdfe3", border_strong: "#c3c8ce",
            danger: "#c02643", warn: "#8a6a06", success: "#047857", info: "#1d4ed8",
        },
        dark: FlatPalette {
            bg: "#101214", subtle: "#0b0d0e", l1: "#16191c", l2: "#1c2023", l3: "#23272b",
            accent: "#10b981", accent_fill: "#0f9d70", accent_text: "#34d399", accent_hover: "#6ee7b7",
            on_accent: "#04120c", text: "#e8eaed", muted: "#9aa0a6", faint: "#8b9198",
            border: "#2b3034", border_strong: "#3a4147",
            danger: "#f87171", warn: "#fbbf24", success: "#34d399", info: "#60a5fa",
        },
    },
    StaticThemeDef {
        short_id: "excode-cursor",
        name: "exCode · Cursor",
        group: ThemeGroup::AiIdes,
        light: FlatPalette {
            bg: "#fcfcfc", subtle: "#f4f5f7", l1: "#ffffff", l2: "#eef0f4", l3: "#e4e7ee",
            accent: "#0284c7", accent_fill: "#0369a1", accent_text: "#0369a1", accent_hover: "#075985",
            on_accent: "#ffffff", text: "#111318", muted: "#5a6270", faint: "#737b8a",
            border: "#e2e6ed", border_strong: "#cbd2de",
            danger: "#dc2626", warn: "#b45309", success: "#15803d", info: "#0284c7",
        },
        dark: FlatPalette {
            bg: "#141416", subtle: "#101012", l1: "#1b1c1f", l2: "#222327", l3: "#2a2c32",
            accent: "#38bdf8", accent_fill: "#0284c7", accent_text: "#7dd3fc", accent_hover: "#bae6fd",
            on_accent: "#082f49", text: "#f2f4f8", muted: "#9ca3af", faint: "#7d8594",
            border: "#2a2d34", border_strong: "#3a3e48",
            danger: "#f87171", warn: "#fbbf24", success: "#34d399", info: "#38bdf8",
        },
    },
    StaticThemeDef {
        short_id: "excode-windsurf",
        name: "exCode · Windsurf",
        group: ThemeGroup::AiIdes,
        light: FlatPalette {
            bg: "#f7fbfb", subtle: "#eef6f6", l1: "#ffffff", l2: "#e4f0ef", l3: "#d7e8e6",
            accent: "#09b6a2", accent_fill: "#0d9488", accent_text: "#0f766e", accent_hover: "#115e59",
            on_accent: "#ffffff", text: "#0f1c1e", muted: "#516669", faint: "#6d8285",
            border: "#d8e6e5", border_strong: "#bfd4d2",
            danger: "#dc2626", warn: "#b45309", success: "#0d9488", info: "#0284c7",
        },
        dark: FlatPalette {
            bg: "#0b1215", subtle: "#080e10", l1: "#111b1f", l2: "#172429", l3: "#1f2f36",
            accent: "#2dd4bf", accent_fill: "#0d9488", accent_text: "#5eead4", accent_hover: "#99f6e4",
            on_accent: "#042f2e", text: "#edf7f6", muted: "#8ca6a8", faint: "#6e878a",
            border: "#1f3238", border_strong: "#2d454d",
            danger: "#f87171", warn: "#fbbf24", success: "#2dd4bf", info: "#38bdf8",
        },
    },
    StaticThemeDef {
        short_id: "excode-neon",
        name: "exCode · Neon",
        group: ThemeGroup::Vibrant,
        light: FlatPalette {
            bg: "#f6fbff", subtle: "#eef5fd", l1: "#ffffff", l2: "#e6effa", l3: "#dde8f6",
            accent: "#00f5d4", accent_fill: "#00796b", accent_text: "#00796b", accent_hover: "#006257",
            on_accent: "#ffffff", text: "#0b1020", muted: "#4d5a70", faint: "#5f6c82",
            border: "#d5e2f0", border_strong: "#b9cbe0",
            danger: "#be123c", warn: "#8a6a06", success: "#0f7a4f", info: "#6d28d9",
        },
        dark: FlatPalette {
            bg: "#090914", subtle: "#0d0d1c", l1: "#101024", l2: "#15152e", l3: "#1c1c3a",
            accent: "#00f5d4", accent_fill: "#00d9bc", accent_text: "#00f5d4", accent_hover: "#5cffe9",
            on_accent: "#04120f", text: "#e8f6ff", muted: "#a9b8cc", faint: "#8fa3bd",
            border: "#232345", border_strong: "#33335c",
            danger: "#ff5c8a", warn: "#ffd166", success: "#4ade80", info: "#7c5cff",
        },
    },
    StaticThemeDef {
        short_id: "excode-crimson",
        name: "exCode · Crimson Red",
        group: ThemeGroup::Vibrant,
        light: FlatPalette {
            bg: "#fff5f7", subtle: "#fdeaef", l1: "#ffffff", l2: "#f9dfe6", l3: "#f5d3dd",
            accent: "#e11d48", accent_fill: "#be123c", accent_text: "#be123c", accent_hover: "#9f1239",
            on_accent: "#ffffff", text: "#1a0a10", muted: "#6b4551", faint: "#7d5563",
            border: "#f0c9d4", border_strong: "#e0a9b9",
            danger: "#be123c", warn: "#8a6a06", success: "#0f7a4f", info: "#6d28d9",
        },
        dark: FlatPalette {
            bg: "#12090d", subtle: "#0c0609", l1: "#1a0f14", l2: "#21131a", l3: "#281820",
            accent: "#fb7185", accent_fill: "#e11d48", accent_text: "#fb7185", accent_hover: "#fda4af",
            on_accent: "#ffffff", text: "#ffeef2", muted: "#d3a9b3", faint: "#c39aa5",
            border: "#3a2029", border_strong: "#4d2b37",
            danger: "#fb7185", warn: "#fcd34d", success: "#6ee7b7", info: "#a78bfa",
        },
    },
    StaticThemeDef {
        short_id: "excode-liquid-glass",
        name: "exCode · Liquid Glass",
        group: ThemeGroup::Skins,
        light: FlatPalette {
            bg: "#F4F6F9", subtle: "#F8FAFC", l1: "#FFFFFF", l2: "#EDF0F4", l3: "#E4E8ED",
            accent: "#14161A", accent_fill: "#14161A", accent_text: "#14161A", accent_hover: "#000000",
            on_accent: "#FFFFFF", text: "#14161A", muted: "#565A63", faint: "#70757F",
            border: "#ffffff00", border_strong: "#ffffff00",
            danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#0284c7",
        },
        dark: FlatPalette {
            bg: "#0C0D10", subtle: "#111216", l1: "#17191D", l2: "#1C1E23", l3: "#22252A",
            accent: "#F5F7FA", accent_fill: "#F5F7FA", accent_text: "#F5F7FA", accent_hover: "#FFFFFF",
            on_accent: "#14161A", text: "#F5F7FA", muted: "#B8BCC6", faint: "#8E929C",
            border: "#ffffff00", border_strong: "#ffffff00",
            danger: "#ff6b81", warn: "#ffd166", success: "#4ade80", info: "#7dd3fc",
        },
    },
];

/// OllieCode animated & curated palettes (id, label, animated, bg, subtle, l1, l2, l3, accent,
/// accentHover, onAccent, text, muted, faint, border, borderStrong, danger, warn, success).
struct OllieRow {
    id: &'static str,
    label: &'static str,
    animated: bool,
    pal: FlatPalette,
}

macro_rules! ollie {
    ($id:expr, $label:expr, $anim:expr, $bg:expr, $sub:expr, $l1:expr, $l2:expr, $l3:expr, $acc:expr, $ah:expr, $oa:expr, $tx:expr, $mu:expr, $fa:expr, $bd:expr, $bs:expr, $dn:expr, $wn:expr, $ok:expr) => {
        OllieRow {
            id: $id,
            label: $label,
            animated: $anim,
            pal: FlatPalette {
                bg: $bg, subtle: $sub, l1: $l1, l2: $l2, l3: $l3,
                accent: $acc, accent_fill: $acc, accent_text: $acc, accent_hover: $ah,
                on_accent: $oa, text: $tx, muted: $mu, faint: $fa,
                border: $bd, border_strong: $bs, danger: $dn, warn: $wn, success: $ok, info: $acc,
            },
        }
    };
}

const OLLIE_THEMES: &[OllieRow] = &[
    ollie!("aurora", "Aurora", true, "#10101c", "#161622", "#1b1b26", "#22222d", "#2a2a35", "#b6a4ff", "#bfafff", "#111218", "#f1f2f6", "#bbbcc2", "#a9aab0", "#34343e", "#585860", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("frost", "Frost", true, "#101a28", "#16202d", "#1b2432", "#222b38", "#2a3340", "#91d8fa", "#9eddfb", "#111218", "#f1f2f6", "#bbbec5", "#a9adb4", "#343c48", "#585f69", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("obsidian", "Obsidian", true, "#101112", "#161718", "#1b1c1d", "#222324", "#2a2b2c", "#ece5db", "#eee8df", "#111218", "#f1f2f6", "#bbbcbf", "#a9aaad", "#343536", "#585859", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("phosphor", "Phosphor", true, "#0b160f", "#111c15", "#16201a", "#1d2721", "#263029", "#91e9a3", "#9eecae", "#111218", "#f1f2f6", "#babdbf", "#a7acac", "#303933", "#545c57", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("prism", "Prism", true, "#141522", "#1a1b28", "#1f202c", "#262733", "#2e2f3a", "#acbaff", "#b6c2ff", "#111218", "#f1f2f6", "#bcbdc3", "#aaabb2", "#373843", "#5b5b64", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("vapor", "Vapor", true, "#201329", "#26192e", "#2a1e33", "#312539", "#392d41", "#ffb8a0", "#ffc1ab", "#111218", "#f1f2f6", "#bfbcc5", "#aeabb4", "#413649", "#635a69", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("porcelain", "Porcelain", true, "#f9f7f2", "#f4f2ed", "#efeee9", "#e9e7e3", "#e2e0dd", "#645145", "#58473d", "#ffffff", "#242530", "#57575f", "#606066", "#d9d8d5", "#b9b8b8", "#ad2943", "#75520b", "#22683d"),
    ollie!("graphite", "Graphite", false, "#141517", "#1a1b1d", "#1f2021", "#262728", "#2e2f31", "#d4d6dc", "#d9dbe0", "#111218", "#f1f2f6", "#bcbdc0", "#aaabaf", "#37383a", "#5b5b5d", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("ink", "Ink", false, "#000000", "#060606", "#0b0b0b", "#131313", "#1c1c1c", "#ffffff", "#ffffff", "#111218", "#f1f2f6", "#b7b8bb", "#a4a5a7", "#262626", "#4d4d4d", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("lagoon", "Lagoon", false, "#08191c", "#0e1f22", "#132326", "#1b2a2d", "#233235", "#69dfcf", "#7be3d5", "#111218", "#f1f2f6", "#b9bec2", "#a6adb0", "#2d3c3e", "#525e60", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("ember", "Ember", false, "#1b1310", "#211916", "#251e1b", "#2c2522", "#342d2a", "#ffb182", "#ffba91", "#111218", "#f1f2f6", "#bebcbf", "#adabac", "#3d3634", "#5f5a58", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("midnight", "Midnight", false, "#0c1525", "#121b2a", "#17202f", "#1e2735", "#272f3d", "#8fb8ff", "#9cc1ff", "#111218", "#f1f2f6", "#babdc4", "#a8abb3", "#303846", "#555b66", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("forest", "Forest", false, "#111b16", "#17211c", "#1c2520", "#232c27", "#2b3430", "#b0d998", "#b9dea4", "#111218", "#f1f2f6", "#bbbec0", "#a9adae", "#353d39", "#585f5c", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("espresso", "Espresso", false, "#211914", "#271f1a", "#2b231f", "#322a26", "#39322e", "#dfbb8b", "#e3c399", "#111218", "#f1f2f6", "#bfbec0", "#aeadae", "#423c37", "#645e5b", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("oxblood", "Oxblood", false, "#221318", "#28191e", "#2c1e22", "#332529", "#3a2d31", "#f0a7b8", "#f2b2c1", "#111218", "#f1f2f6", "#bfbcc1", "#afabaf", "#43363b", "#645a5d", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("slate", "Slate", false, "#182026", "#1e262b", "#222a30", "#293136", "#31393e", "#a5d2dd", "#b0d7e1", "#111218", "#f1f2f6", "#bdc0c4", "#acafb3", "#3b4147", "#5d6367", "#ff9bac", "#f1cc83", "#9bddb1"),
    ollie!("paper", "Paper", false, "#fafafa", "#f5f5f5", "#f0f0f1", "#eaeaeb", "#e2e3e4", "#34343d", "#2e2e36", "#ffffff", "#242530", "#575860", "#606169", "#dadadc", "#bababd", "#ad2943", "#75520b", "#22683d"),
    ollie!("sakura", "Sakura", false, "#fff5f8", "#faf0f3", "#f5ecef", "#efe5e9", "#e7dee2", "#9c2955", "#89244b", "#ffffff", "#242530", "#595760", "#615f68", "#ded6da", "#bdb7bc", "#ad2943", "#75520b", "#22683d"),
    ollie!("linen", "Linen", false, "#f7f3e9", "#f2eee4", "#eeeae1", "#e7e4db", "#e0dcd5", "#70531c", "#634919", "#ffffff", "#242530", "#57565c", "#5f5f64", "#d7d4cd", "#b8b5b2", "#ad2943", "#75520b", "#22683d"),
    ollie!("cloud", "Cloud", false, "#f3f7fe", "#eef2f9", "#eaeef5", "#e3e7ef", "#dce0e7", "#285cad", "#235198", "#ffffff", "#242530", "#565761", "#5e606a", "#d4d8df", "#b5b8c0", "#ad2943", "#75520b", "#22683d"),
    ollie!("mint", "Mint", false, "#f0f9f4", "#ebf4ef", "#e7efeb", "#e1e9e5", "#dae2de", "#246345", "#20573d", "#ffffff", "#242530", "#55585f", "#5d6067", "#d1d9d7", "#b3b9b9", "#ad2943", "#75520b", "#22683d"),
    ollie!("lavender", "Lavender", false, "#f7f3ff", "#f2eefa", "#eeeaf6", "#e7e4ef", "#e0dce8", "#6644a0", "#5a3c8d", "#ffffff", "#242530", "#575662", "#5f5f6a", "#d7d4e0", "#b8b5c1", "#ad2943", "#75520b", "#22683d"),
    ollie!("sand", "Sand", false, "#fff5ec", "#faf0e7", "#f5ece4", "#efe5de", "#e7ded7", "#994321", "#873b1d", "#ffffff", "#242530", "#59575d", "#615f65", "#ded6d0", "#bdb7b4", "#ad2943", "#75520b", "#22683d"),
];

/// Maps a skin preset to its canonical registered theme id.
pub const fn skin_theme_id(skin: ExcodeSkin) -> &'static str {
    match skin {
        ExcodeSkin::Original => "excode:excode-antigravity",
        ExcodeSkin::MaterialYou => "excode:excode-material-you",
        ExcodeSkin::LiquidGlass => "excode:excode-liquid-glass",
    }
}

/// Registers (or updates in-place) all native exCode themes in [`crate::themes`].
/// Uses the live Material You seed (including wallpaper seed when enabled) and custom colors.
pub fn sync_themes(app: &ExcodeAppearance) {
    let effective_seed = if app.wallpaper_color {
        crate::wallpaper_color::detect_wallpaper_seed()
            .filter(|s| m3_hct::parse_hex(s).is_some())
            .unwrap_or_else(|| app.m3_seed.clone())
    } else {
        app.m3_seed.clone()
    };

    for def in STATIC_THEMES {
        let id = format!("excode:{}", def.short_id);
        let tokens = [flat_to_tokens(&def.light), flat_to_tokens(&def.dark)];
        crate::themes::register(&id, def.name, tokens);
    }

    for row in OLLIE_THEMES {
        let id = format!("excode:excode-ollie-{}", row.id);
        let name = format!("exCode · {}", row.label);
        let tok = flat_to_tokens(&row.pal);
        crate::themes::register(&id, &name, [tok.clone(), tok]);
    }

    let m3_light = build_m3_variant(
        &effective_seed,
        false,
        M3VariantOpts { accent: None, bg: None, text: None, border: None },
    );
    let m3_dark = build_m3_variant(
        &effective_seed,
        true,
        M3VariantOpts { accent: None, bg: None, text: None, border: None },
    );
    crate::themes::register(
        "excode:excode-material-you",
        "exCode · Material You",
        [m3_light, m3_dark],
    );

    let custom_tokens = build_custom_tokens(&app.custom_colors);
    crate::themes::register("excode:excode-custom", "exCode · Custom", custom_tokens);
}

/// Returns preview cards for all exCode themes in the active light/dark mode.
pub fn catalog_cards(app: &ExcodeAppearance, dark: bool) -> Vec<ThemeCardInfo> {
    let effective_seed = if app.wallpaper_color {
        crate::wallpaper_color::detect_wallpaper_seed()
            .filter(|s| m3_hct::parse_hex(s).is_some())
            .unwrap_or_else(|| app.m3_seed.clone())
    } else {
        app.m3_seed.clone()
    };
    let mut out = Vec::with_capacity(STATIC_THEMES.len() + OLLIE_THEMES.len() + 2);

    for def in STATIC_THEMES {
        let p = if dark { &def.dark } else { &def.light };
        out.push(ThemeCardInfo {
            id: format!("excode:{}", def.short_id),
            short_id: def.short_id.to_owned(),
            name: def.name.strip_prefix("exCode · ").unwrap_or(def.name).to_owned(),
            group: def.group,
            animated: false,
            bg: p.bg.to_owned(),
            surface: p.l1.to_owned(),
            accent: p.accent.to_owned(),
            text: p.text.to_owned(),
            border: p.border.to_owned(),
        });
    }

    let m3_s = m3_hct::scheme(&effective_seed, dark);
    out.push(ThemeCardInfo {
        id: "excode:excode-material-you".to_owned(),
        short_id: "excode-material-you".to_owned(),
        name: "Material You".to_owned(),
        group: ThemeGroup::Skins,
        animated: true,
        bg: hex_str(m3_s.surface_container_lowest),
        surface: hex_str(m3_s.surface_container),
        accent: hex_str(m3_s.primary),
        text: hex_str(m3_s.on_surface),
        border: hex_str(m3_s.outline_variant),
    });

    for row in OLLIE_THEMES {
        out.push(ThemeCardInfo {
            id: format!("excode:excode-ollie-{}", row.id),
            short_id: format!("excode-ollie-{}", row.id),
            name: row.label.to_owned(),
            group: ThemeGroup::OllieCode,
            animated: row.animated,
            bg: row.pal.bg.to_owned(),
            surface: row.pal.l1.to_owned(),
            accent: row.pal.accent.to_owned(),
            text: row.pal.text.to_owned(),
            border: row.pal.border.to_owned(),
        });
    }

    out.push(ThemeCardInfo {
        id: "excode:excode-custom".to_owned(),
        short_id: "excode-custom".to_owned(),
        name: "Custom".to_owned(),
        group: ThemeGroup::Custom,
        animated: false,
        bg: app.custom_colors.bg.clone(),
        surface: app.custom_colors.bg.clone(),
        accent: app.custom_colors.accent.clone(),
        text: app.custom_colors.text.clone(),
        border: app.custom_colors.border.clone(),
    });

    out
}

/// Live Material 3 role swatches for the exCode Settings palette preview.
pub fn m3_preview_swatches(seed_hex: &str, dark: bool) -> [(&'static str, String); 8] {
    let s = m3_hct::scheme_with(
        seed_hex,
        dark,
        crate::excode_style::m3_scheme_variant(),
        crate::excode_style::m3_contrast(),
        crate::excode_style::m3_chroma_scale() as f64,
    );
    [
        ("Pri", hex_str(s.primary)),
        ("PriC", hex_str(s.primary_container)),
        ("Sec", hex_str(s.secondary)),
        ("SecC", hex_str(s.secondary_container)),
        ("Ter", hex_str(s.tertiary)),
        ("Surf", hex_str(s.surface)),
        ("Low", hex_str(s.surface_container_low)),
        ("High", hex_str(s.surface_container_high)),
    ]
}

/// Returns `[primary, secondary, tertiary]` hex preview colors for a specific `M3SchemeVariant`.
pub fn m3_variant_preview(
    seed_hex: &str,
    dark: bool,
    variant: crate::excode_style::M3SchemeVariant,
) -> [String; 3] {
    let s = m3_hct::scheme_with(
        seed_hex,
        dark,
        variant,
        crate::excode_style::m3_contrast(),
        crate::excode_style::m3_chroma_scale() as f64,
    );
    [hex_str(s.primary), hex_str(s.secondary), hex_str(s.tertiary)]
}

/// Returns `(surface_container, primary)` hex preview colors for a specific `M3Contrast` level.
pub fn m3_contrast_preview(
    seed_hex: &str,
    dark: bool,
    contrast: crate::excode_style::M3Contrast,
) -> (String, String) {
    let s = m3_hct::scheme_with(
        seed_hex,
        dark,
        crate::excode_style::m3_scheme_variant(),
        contrast,
        crate::excode_style::m3_chroma_scale() as f64,
    );
    (hex_str(s.surface_container), hex_str(s.primary))
}
