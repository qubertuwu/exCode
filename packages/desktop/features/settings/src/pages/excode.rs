//! Settings › exCode: native Rust settings page replacing `plugins/excode/panel.js`.
//!
//! Provides:
//! - Visual skin selector cards (Original / Material You M3 Expressive / Apple Liquid Glass)
//! - Device color scheme switcher (System / Dark / Light)
//! - Material You controls (Wallpaper color sync, 10 M3 seed presets, button shape selector)
//! - Liquid Glass optical controls (Clear / Tinted, optical shader, blur, IOR, dispersion)
//! - Full exCode theme catalog (AI IDEs, Vibrant, Skins, OllieCode animated palettes, Custom)
//! - Tuning (corner radius scale, UI font, animations, quick actions, reset)
//! - Interactive Clawd mascot controls

use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};

use opencode_ui::excode_style::{
    self, ExcodeAppearance, ExcodeSkin, M3AmbientMode, M3ButtonStyle, M3Contrast, M3SchemeVariant,
};
use opencode_ui::excode_themes::{self, EXCODE_FONTS, M3_PRESET_SEEDS, ThemeCardInfo, ThemeGroup};
use opencode_ui::palette::Pal;
use opencode_ui::popup::PopupHost;
use rune::{Color, Cursor, Drag, El, Phase, Spring, SpringPair, TextStyle, Transition, Tx, col, el, row, spacer, text};
use rune_kit::TextInput;

use super::{header, kit, page};
use crate::host::SettingsHost;
use crate::types::Scheme;
use crate::{list, setting, switch};

static ACTIVE_TAB: AtomicU8 = AtomicU8::new(0); // 0 = Themes, 1 = Tuning, 2 = Mascot
static UI_GEN: AtomicU64 = AtomicU64::new(1);

const TITLE_STYLE: TextStyle = TextStyle::new(13.0, 600.0).lh(17.0);
const SUB_STYLE: TextStyle = TextStyle::new(11.0, 440.0).lh(15.0);
const CHIP_STYLE: TextStyle = TextStyle::new(12.0, 520.0).lh(16.0);
const CHIP_ACTIVE_STYLE: TextStyle = TextStyle::new(12.0, 600.0).lh(16.0);
const SECTION_STYLE: TextStyle = TextStyle::new(14.0, 600.0).lh(18.0);

pub fn ui_generation() -> u64 {
    UI_GEN.load(Ordering::Relaxed)
}

fn hex_to_hsv(s: &str) -> (f32, f32, f32) {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() < 6 {
        return (265.0, 0.51, 0.64);
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(103) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(80) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(164) as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta < 1e-5 {
        0.0
    } else if (max - r).abs() < 1e-5 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-5 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let sat = if max < 1e-5 { 0.0 } else { delta / max };
    (h.rem_euclid(360.0), sat.clamp(0.0, 1.0), max.clamp(0.05, 1.0))
}

fn hsv_to_hex(h_deg: f32, s: f32, v: f32) -> String {
    let h = h_deg.rem_euclid(360.0) / 60.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.05, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let r = ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn bump_ui() {
    UI_GEN.fetch_add(1, Ordering::Relaxed);
}

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn hex(s: &str) -> Color {
    rune::color::hex(s).unwrap_or(Color::TRANSPARENT)
}

fn apply<H: SettingsHost>(host: &mut H, tx: &mut Tx, f: impl FnOnce(&mut ExcodeAppearance)) {
    let (_, snap) = excode_style::update(f);
    host.sync_excode_appearance(&snap, tx);
    bump_ui();
}

fn segmented_chip<H: SettingsHost + 'static>(
    p: &Pal,
    group: &'static str,
    key: &'static str,
    label: impl Into<String>,
    active: bool,
    on_click: impl Fn(&mut H, &mut Tx) + 'static,
) -> El {
    let glass = excode_style::is_liquid_glass();
    let m3 = excode_style::is_material_you();
    let anim = excode_style::animations_enabled();
    let r = excode_style::control_radius(999.0);
    let fg = if active && glass {
        p.text
    } else if active {
        p.on_fill
    } else {
        p.text
    };
    let base = el()
        .key(key)
        .px(12.0)
        .py(6.0)
        .radius(if glass { 999.0 } else { r })
        .cursor(Cursor::Pointer)
        .child(text(label.into()).font(if active { CHIP_ACTIVE_STYLE } else { CHIP_STYLE }).color(fg))
        .on_press(on_click);
    let styled = if glass {
        if active {
            opencode_ui::excode_fx::origin_glass_capsule(
                base.fill(p.row_active),
                group,
                p,
            )
        } else {
            base.fill(Color::TRANSPARENT).hover(p.hover)
        }
    } else if m3 && active {
        let m = opencode_ui::excode_fx::m3_surface(base.fill(p.accent), r, p.accent, p.dark)
            .matched(group);
        if anim { m.matched_motion(Spring::new(0.28, 0.16)) } else { m }
    } else if active {
        base.fill(p.accent)
    } else {
        base.fill(p.layer2).border(1.0, p.border).hover(p.layer3)
    };
    opencode_ui::excode_fx::interactive_pill(styled)
}

fn pill_chip<H: SettingsHost + 'static>(
    p: &Pal,
    key: &'static str,
    label: impl Into<String>,
    active: bool,
    on_click: impl Fn(&mut H, &mut Tx) + 'static,
) -> El {
    let glass = excode_style::is_liquid_glass();
    let r = excode_style::control_radius(999.0);
    let fg = if active { p.on_fill } else { p.text };
    let base = el()
        .key(key)
        .px(12.0)
        .py(6.0)
        .radius(r)
        .cursor(Cursor::Pointer)
        .child(text(label.into()).font(if active { CHIP_ACTIVE_STYLE } else { CHIP_STYLE }).color(fg))
        .on_press(on_click);
    let styled = if glass {
        if active {
            opencode_ui::excode_fx::glass_accent_surface(base, 14.0, p.dark, excode_style::glass_tinted(), p.accent)
        } else {
            opencode_ui::excode_fx::glass_surface(base, 14.0, p.dark, excode_style::glass_tinted(), p.accent)
        }
    } else {
        let bg = if active { p.accent } else { p.layer1 };
        let border = if active { p.accent } else { p.border };
        base.fill(bg)
            .border(1.0, border)
            .hover(if active { p.accent_hover } else { p.hover })
    };
    opencode_ui::excode_fx::interactive_pill(styled)
}

fn glass_slider<H: SettingsHost + 'static>(
    p: &Pal,
    key: &'static str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    on_change: impl Fn(&mut H, f32, &mut Tx) + 'static,
) -> El {
    if excode_style::is_liquid_glass() {
        return opencode_ui::excode_fx::glass_slider_control(p, key, value, min, max, step, on_change);
    }
    let track_w = 200.0_f32;
    let thumb_w = 16.0_f32;
    let thumb_h = 16.0_f32;
    let usable = track_w - thumb_w;
    let frac = ((value - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let fill_w = (frac * usable + thumb_w * 0.5).clamp(6.0, track_w);
    let thumb_x = frac * usable;
    let thumb = el()
        .size(thumb_w, thumb_h)
        .radius(999.0)
        .fill(Color::WHITE)
        .border(2.0, p.accent)
        .pin(Some(thumb_x), Some(6.0), None, None);
    el()
        .key(key)
        .w(track_w)
        .h(28.0)
        .cursor(Cursor::Pointer)
        .child(
            el()
                .w(track_w)
                .h(6.0)
                .radius(999.0)
                .fill(p.layer3)
                .pin(Some(0.0), Some(11.0), None, None),
        )
        .child(
            el()
                .w(fill_w)
                .h(6.0)
                .radius(999.0)
                .fill(p.accent)
                .pin(Some(0.0), Some(11.0), None, None),
        )
        .child(thumb)
        .on_drag(move |h: &mut H, g: &mut Drag, tx: &mut Tx| {
            if !matches!(g.phase, Phase::Down | Phase::Move) {
                return;
            }
            let x = ((g.x - thumb_w * 0.5) / (g.w - thumb_w).max(1.0)).clamp(0.0, 1.0);
            let raw = min + x * (max - min);
            let snapped = ((raw / step).round() * step).clamp(min, max);
            on_change(h, snapped, tx);
            tx.instant();
        })
}

fn mini_window_preview(skin: ExcodeSkin, dark: bool) -> El {
    let (outer_bg, sidebar_bg, card_bg, accent, border) = match (skin, dark) {
        (ExcodeSkin::Original, true) => (
            hex("#0e1117"),
            hex("#141821"),
            hex("#1a1f2a"),
            hex("#6c8eff"),
            hex("#252b38"),
        ),
        (ExcodeSkin::Original, false) => (
            hex("#fbfcff"),
            hex("#f0f2f7"),
            hex("#ffffff"),
            hex("#4d6bfe"),
            hex("#e3e6ef"),
        ),
        (ExcodeSkin::MaterialYou, true) => (
            hex("#141218"),
            hex("#211f26"),
            hex("#2b2930"),
            hex("#d0bcff"),
            hex("#49454f"),
        ),
        (ExcodeSkin::MaterialYou, false) => (
            hex("#fef7ff"),
            hex("#f3edf7"),
            hex("#ffffff"),
            hex("#6750a4"),
            hex("#cac4d0"),
        ),
        (ExcodeSkin::LiquidGlass, true) => (
            hex("#12161edb"),
            hex("#ffffff17"),
            hex("#ffffff24"),
            hex("#7dd3fc"),
            hex("#ffffff3d"),
        ),
        (ExcodeSkin::LiquidGlass, false) => (
            hex("#f0f4faeb"),
            hex("#ffffffc2"),
            hex("#ffffffeb"),
            hex("#2563eb"),
            hex("#14161a1f"),
        ),
    };
    let r = match skin {
        ExcodeSkin::MaterialYou => 10.0,
        ExcodeSkin::LiquidGlass => 12.0,
        ExcodeSkin::Original => 7.0,
    };
    row()
        .w_full()
        .h(64.0)
        .px(6.0)
        .py(6.0)
        .gap(6.0)
        .radius(r)
        .fill(outer_bg)
        .border(1.0, border)
        .child(
            col()
                .w(34.0)
                .h_full()
                .px(5.0)
                .py(5.0)
                .gap(4.0)
                .radius(r * 0.65)
                .fill(sidebar_bg)
                .child(el().w_full().h(5.0).radius(3.0).fill(accent))
                .child(el().w(18.0).h(4.0).radius(2.0).fill(border))
                .child(el().w(22.0).h(4.0).radius(2.0).fill(border)),
        )
        .child(
            col()
                .grow(1.0)
                .h_full()
                .gap(5.0)
                .child(
                    el().w_full()
                        .grow(1.0)
                        .radius(r * 0.65)
                        .fill(card_bg)
                        .border(1.0, border),
                )
                .child(
                    row()
                        .w_full()
                        .h(14.0)
                        .px(5.0)
                        .center_y()
                        .radius(999.0)
                        .fill(card_bg)
                        .border(1.0, border)
                        .child(spacer())
                        .child(el().size(14.0, 7.0).radius(999.0).fill(accent)),
                ),
        )
}

fn skin_card<H: SettingsHost + 'static>(
    p: &Pal,
    skin: ExcodeSkin,
    title: &'static str,
    subtitle: &'static str,
    active: bool,
) -> El {
    let key = match skin {
        ExcodeSkin::Original => "excode-skin-original",
        ExcodeSkin::MaterialYou => "excode-skin-m3",
        ExcodeSkin::LiquidGlass => "excode-skin-glass",
    };
    let r = excode_style::card_radius(14.0);
    let card = col()
        .key(key)
        .grow(1.0)
        .min_w(150.0)
        .px(10.0)
        .py(10.0)
        .gap(8.0)
        .radius(r)
        .cursor(Cursor::Pointer)
        .child(mini_window_preview(skin, p.dark))
        .child(
            col()
                .gap(2.0)
                .child(text(title).font(TITLE_STYLE).color(p.text))
                .child(text(subtitle).font(SUB_STYLE).color(p.muted)),
        )
        .on_press(move |host: &mut H, tx: &mut Tx| {
            apply(host, tx, |a| {
                a.skin = skin;
                a.radius_scale = skin.preset_radius();
                a.radius_composer = Some(skin.preset_composer());
                a.active_theme = Some(excode_themes::skin_theme_id(skin).to_owned());
            });
        });
    let styled = if excode_style::is_liquid_glass() {
        let g = opencode_ui::excode_fx::glass_surface(card, r, p.dark, excode_style::glass_tinted(), p.accent);
        if active { g.border(2.0, p.accent) } else { g }
    } else {
        card.fill(if active { p.layer2 } else { p.layer1 })
            .border(if active { 2.0 } else { 1.0 }, if active { p.accent } else { p.border })
            .hover(p.layer2)
    };
    opencode_ui::excode_fx::interactive_card(styled)
}

fn theme_card<H: SettingsHost + 'static>(p: &Pal, card: &ThemeCardInfo, active: bool) -> El {
    let id = card.id.clone();
    let short = card.short_id.clone();
    let bg = hex(&card.bg);
    let surface = hex(&card.surface);
    let accent = hex(&card.accent);
    let txt = hex(&card.text);
    let bd = if card.border.len() == 9 && card.border.ends_with("00") {
        p.border
    } else {
        hex(&card.border)
    };
    let title = if card.animated {
        format!("✦ {}", card.name)
    } else {
        card.name.clone()
    };
    let r = excode_style::card_radius(12.0);
    let card_el = col()
        .key(card.id.as_str())
        .grow(1.0)
        .min_w(120.0)
        .px(9.0)
        .py(9.0)
        .gap(6.0)
        .radius(r)
        .cursor(Cursor::Pointer)
        .child(
            row()
                .w_full()
                .h(30.0)
                .px(5.0)
                .py(5.0)
                .gap(5.0)
                .center_y()
                .radius(7.0)
                .fill(bg)
                .border(1.0, bd)
                .child(el().size(16.0, 16.0).radius(999.0).fill(accent))
                .child(el().grow(1.0).h(12.0).radius(4.0).fill(surface))
                .child(el().size(8.0, 8.0).radius(999.0).fill(txt)),
        )
        .child(text(title).font(if active { CHIP_ACTIVE_STYLE } else { CHIP_STYLE }).color(p.text))
        .on_press(move |host: &mut H, tx: &mut Tx| {
            let target_id = id.clone();
            let target_short = short.clone();
            apply(host, tx, |a| {
                a.active_theme = Some(target_id);
                if target_short == "excode-material-you" {
                    a.skin = ExcodeSkin::MaterialYou;
                } else if target_short == "excode-liquid-glass" {
                    a.skin = ExcodeSkin::LiquidGlass;
                } else {
                    a.skin = ExcodeSkin::Original;
                }
            });
        });
    let styled = if excode_style::is_liquid_glass() {
        let g = opencode_ui::excode_fx::glass_surface(card_el, r, p.dark, excode_style::glass_tinted(), p.accent);
        if active { g.border(2.0, p.accent) } else { g }
    } else {
        card_el
            .fill(if active { p.layer2 } else { p.layer1 })
            .border(if active { 2.0 } else { 1.0 }, if active { p.accent } else { p.border })
            .hover(p.layer2)
    };
    opencode_ui::excode_fx::interactive_card(styled)
}

fn themes_tab<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal, snap: &ExcodeAppearance, ru: bool) -> El {
    let active_skin = excode_style::skin();
    let scheme = s.settings().scheme;

    // 1. Skins grid
    let skins_row = row()
        .key("excode-skins-row")
        .w_full()
        .gap(10.0)
        .wrap()
        .child(skin_card::<H>(
            p,
            ExcodeSkin::Original,
            "Original",
            if ru { "Классический скин и палитры" } else { "Classic skin & palettes" },
            active_skin == ExcodeSkin::Original,
        ))
        .child(skin_card::<H>(
            p,
            ExcodeSkin::MaterialYou,
            "Material You",
            if ru { "M3 Expressive + HCT + обои" } else { "M3 Expressive + HCT + wallpaper" },
            active_skin == ExcodeSkin::MaterialYou,
        ))
        .child(skin_card::<H>(
            p,
            ExcodeSkin::LiquidGlass,
            "Liquid Glass",
            if ru { "Оптическое стекло и преломление" } else { "Optical glass & refraction" },
            active_skin == ExcodeSkin::LiquidGlass,
        ));

    // 2. Color scheme row (OriginOS Liquid Glass draggable droplet segmented control!)
    let scheme_controls = if excode_style::is_liquid_glass() {
        let labels = if ru {
            ["Система", "Тёмная", "Светлая"]
        } else {
            ["System", "Dark", "Light"]
        };
        let active_idx = match scheme {
            Scheme::System => 0,
            Scheme::Dark => 1,
            Scheme::Light => 2,
        };
        opencode_ui::excode_fx::glass_segmented_control::<H>(p, "excode-scheme-seg", &labels, active_idx, |h, idx, tx| {
            let next = match idx {
                1 => Scheme::Dark,
                2 => Scheme::Light,
                _ => Scheme::System,
            };
            h.set_scheme(next, tx);
        })
    } else {
        row()
            .key("excode-scheme-row")
            .gap(6.0)
            .child(segmented_chip::<H>(p, "excode-scheme-pill", "scheme-system", if ru { "Система" } else { "System" }, scheme == Scheme::System, |h, tx| h.set_scheme(Scheme::System, tx)))
            .child(segmented_chip::<H>(p, "excode-scheme-pill", "scheme-dark", if ru { "Тёмная" } else { "Dark" }, scheme == Scheme::Dark, |h, tx| h.set_scheme(Scheme::Dark, tx)))
            .child(segmented_chip::<H>(p, "excode-scheme-pill", "scheme-light", if ru { "Светлая" } else { "Light" }, scheme == Scheme::Light, |h, tx| h.set_scheme(Scheme::Light, tx)))
    };

    // 3. Skin-specific section (Material You or Liquid Glass)
    let skin_specific: Option<El> = match active_skin {
        ExcodeSkin::MaterialYou => {
            let effective_seed = excode_style::m3_seed();
            let (cur_h, cur_s, _) = hex_to_hsv(&effective_seed);
            let cur_v = snap.m3_brightness;
            let is_fav = snap.is_favorite_color(&effective_seed);

            // Live-drag full-spectrum HSV Color Wheel: updates the entire Material You theme in real
            // time while dragging, and remembers the final color in Recent Colors on mouse release.
            let wheel_box = el()
                .key("excode-m3-color-wheel")
                .size(168.0, 168.0)
                .shrink()
                .radius(999.0)
                .cursor(Cursor::Pointer)
                .on_drag(move |h: &mut H, g: &mut Drag, tx: &mut Tx| {
                    if g.phase == Phase::Up {
                        let committed = excode_style::m3_seed();
                        apply(h, tx, |a| a.push_recent_color(&committed));
                        return;
                    }
                    if !matches!(g.phase, Phase::Down | Phase::Move) {
                        return;
                    }
                    let dx = g.x - g.w * 0.5;
                    let dy = g.y - g.h * 0.5;
                    let rad = (g.w.min(g.h) * 0.5 - 2.0).max(1.0);
                    let hue = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                    let sat = ((dx * dx + dy * dy).sqrt() / rad).clamp(0.0, 1.0);
                    let live_v = excode_style::m3_brightness().max(0.22);
                    let next_hex = hsv_to_hex(hue, sat, live_v);
                    apply(h, tx, |a| {
                        a.wallpaper_color = false;
                        a.m3_seed = next_hex.clone();
                        if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                            a.m3_scheme_variant = M3SchemeVariant::Expressive;
                        }
                        a.active_theme = Some("excode:excode-material-you".to_owned());
                    });
                    tx.instant();
                });
            let wheel = opencode_ui::excode_fx::color_wheel_surface(wheel_box, cur_h, cur_s, cur_v);

            let val_slider = glass_slider::<H>(
                p,
                "excode-m3-val-slider",
                cur_v,
                0.15,
                1.0,
                0.01,
                move |h, v, tx| {
                    let (lh, ls, _) = hex_to_hsv(&excode_style::m3_seed());
                    let next_hex = hsv_to_hex(lh, ls, v);
                    apply(h, tx, |a| {
                        a.m3_brightness = v;
                        if !a.wallpaper_color {
                            a.m3_seed = next_hex.clone();
                        }
                        a.active_theme = Some("excode:excode-material-you".to_owned());
                    });
                },
            );

            // HEX code input + Apply button + Star/Favorite toggle
            let hex_edit = &s.settings_pages().excode_hex;
            let hex_input = TextInput::new(hex_edit)
                .placeholder(effective_seed.clone())
                .label(if ru { "HEX-код цвета" } else { "HEX color code" }.to_owned())
                .width(Some(104.0))
                .text_style(TextStyle::new(12.5, 550.0).mono().lh(16.0))
                .height(28.0)
                .selection_style(p.field_selection)
                .plain()
                .on_edit(|h: &mut H| &mut h.settings_pages_mut().excode_hex)
                .on_change(|h: &mut H, tx: &mut Tx| {
                    let raw = h.settings_pages().excode_hex.text.to_owned();
                    if let Some(parsed) = excode_style::parse_user_hex(&raw) {
                        apply(h, tx, |a| {
                            a.wallpaper_color = false;
                            a.m3_seed = parsed.clone();
                            if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                a.m3_scheme_variant = M3SchemeVariant::Expressive;
                            }
                            a.active_theme = Some("excode:excode-material-you".to_owned());
                        });
                    }
                    tx.instant();
                })
                .on_submit(|h: &mut H, tx: &mut Tx| {
                    let raw = h.settings_pages().excode_hex.text.to_owned();
                    if let Some(parsed) = excode_style::parse_user_hex(&raw) {
                        apply(h, tx, |a| {
                            a.wallpaper_color = false;
                            a.m3_seed = parsed.clone();
                            a.push_recent_color(&parsed);
                            if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                a.m3_scheme_variant = M3SchemeVariant::Expressive;
                            }
                            a.active_theme = Some("excode:excode-material-you".to_owned());
                        });
                    }
                })
                .build(&kit(p));
            let hex_field_box = row()
                .key("excode-m3-hex-box")
                .h(30.0)
                .px(8.0)
                .center_y()
                .radius(10.0)
                .fill(p.layer1)
                .border(1.0, p.border)
                .child(hex_input);

            let hex_add_btn = pill_chip::<H>(
                p,
                "excode-m3-hex-apply",
                if ru { "+ Код" } else { "+ Add" },
                false,
                |h, tx| {
                    let raw = h.settings_pages().excode_hex.text.to_owned();
                    if let Some(parsed) = excode_style::parse_user_hex(&raw) {
                        apply(h, tx, |a| {
                            a.wallpaper_color = false;
                            a.m3_seed = parsed.clone();
                            a.push_recent_color(&parsed);
                            if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                a.m3_scheme_variant = M3SchemeVariant::Expressive;
                            }
                            a.active_theme = Some("excode:excode-material-you".to_owned());
                        });
                    }
                },
            );

            let fav_seed = effective_seed.clone();
            let fav_btn = pill_chip::<H>(
                p,
                "excode-m3-fav-toggle",
                if is_fav {
                    if ru { "★ В избранном" } else { "★ Favorited" }
                } else if ru {
                    "☆ В избранное"
                } else {
                    "☆ Favorite"
                },
                is_fav,
                move |h, tx| {
                    let c = fav_seed.clone();
                    apply(h, tx, |a| a.toggle_favorite_color(&c));
                },
            );

            // Vibrant presets + Neutral/Achromatic (Black, Graphite, Greys, Silver, White)
            let mut seed_swatches = row().key("excode-m3-seeds").gap(6.0).wrap();
            for &(id, name, seed_hex) in M3_PRESET_SEEDS {
                let selected = !snap.wallpaper_color && snap.m3_seed.eq_ignore_ascii_case(seed_hex);
                let swatch = el()
                    .key(id)
                    .size(22.0, 22.0)
                    .radius(999.0)
                    .fill(hex(seed_hex))
                    .border(if selected { 2.5 } else { 1.0 }, if selected { p.text } else { p.border })
                    .cursor(Cursor::Pointer)
                    .label(name)
                    .on_press(move |h: &mut H, tx: &mut Tx| {
                        apply(h, tx, |a| {
                            a.wallpaper_color = false;
                            a.m3_seed = seed_hex.to_owned();
                            a.push_recent_color(seed_hex);
                            if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                a.m3_scheme_variant = M3SchemeVariant::Expressive;
                            }
                            a.active_theme = Some("excode:excode-material-you".to_owned());
                        });
                    });
                seed_swatches = seed_swatches.child(swatch);
            }

            const NEUTRAL_SEEDS: &[(&str, &str, &str)] = &[
                ("m3-n-black", "Чёрный #000000", "#000000"),
                ("m3-n-graphite", "Графит #1C1C1E", "#1C1C1E"),
                ("m3-n-charcoal", "Тёмно-серый #48484A", "#48484A"),
                ("m3-n-grey", "Серый #808080", "#808080"),
                ("m3-n-silver", "Серебро #C7C7CC", "#C7C7CC"),
                ("m3-n-white", "Белый #FFFFFF", "#FFFFFF"),
            ];
            let mut neutral_swatches = row().key("excode-m3-neutrals").gap(6.0).center_y().wrap().child(
                text(if ru { "Ч/Б:" } else { "B/W:" })
                    .font(TextStyle::new(10.5, 550.0).lh(14.0))
                    .color(p.faint),
            );
            for &(id, name, seed_hex) in NEUTRAL_SEEDS {
                let selected = !snap.wallpaper_color && snap.m3_seed.eq_ignore_ascii_case(seed_hex);
                let swatch = el()
                    .key(id)
                    .size(22.0, 22.0)
                    .radius(7.0)
                    .fill(hex(seed_hex))
                    .border(if selected { 2.5 } else { 1.0 }, if selected { p.accent } else { p.border })
                    .cursor(Cursor::Pointer)
                    .label(name)
                    .on_press(move |h: &mut H, tx: &mut Tx| {
                        apply(h, tx, |a| {
                            a.wallpaper_color = false;
                            a.m3_seed = seed_hex.to_owned();
                            a.push_recent_color(seed_hex);
                            a.active_theme = Some("excode:excode-material-you".to_owned());
                        });
                    });
                neutral_swatches = neutral_swatches.child(swatch);
            }

            // Favorites row (if any)
            let favorites_row: Option<El> = (!snap.m3_favorite_colors.is_empty()).then(|| {
                let mut r = row().key("excode-m3-favorites").gap(6.0).center_y().wrap().child(
                    text(if ru { "★ Избранные:" } else { "★ Favorites:" })
                        .font(TextStyle::new(10.5, 550.0).lh(14.0))
                        .color(p.accent),
                );
                for (i, fav_hex) in snap.m3_favorite_colors.iter().enumerate() {
                    let c = fav_hex.clone();
                    let selected = !snap.wallpaper_color && snap.m3_seed.eq_ignore_ascii_case(&c);
                    r = r.child(
                        el()
                            .key(format!("m3-fav-{i}-{c}"))
                            .size(22.0, 22.0)
                            .radius(999.0)
                            .fill(hex(&c))
                            .border(if selected { 2.5 } else { 1.5 }, if selected { p.text } else { p.accent })
                            .cursor(Cursor::Pointer)
                            .label(c.clone())
                            .on_press(move |h: &mut H, tx: &mut Tx| {
                                let chosen = c.clone();
                                apply(h, tx, |a| {
                                    a.wallpaper_color = false;
                                    a.m3_seed = chosen.clone();
                                    a.push_recent_color(&chosen);
                                    if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                        a.m3_scheme_variant = M3SchemeVariant::Expressive;
                                    }
                                    a.active_theme = Some("excode:excode-material-you".to_owned());
                                });
                            }),
                    );
                }
                r
            });

            // Recent / remembered colors row (if any)
            let recent_row: Option<El> = (!snap.m3_recent_colors.is_empty()).then(|| {
                let mut r = row().key("excode-m3-recent").gap(6.0).center_y().wrap().child(
                    text(if ru { "Недавние:" } else { "Recent:" })
                        .font(TextStyle::new(10.5, 550.0).lh(14.0))
                        .color(p.faint),
                );
                for (i, rec_hex) in snap.m3_recent_colors.iter().enumerate() {
                    let c = rec_hex.clone();
                    let selected = !snap.wallpaper_color && snap.m3_seed.eq_ignore_ascii_case(&c);
                    r = r.child(
                        el()
                            .key(format!("m3-rec-{i}-{c}"))
                            .size(20.0, 20.0)
                            .radius(999.0)
                            .fill(hex(&c))
                            .border(if selected { 2.0 } else { 1.0 }, if selected { p.text } else { p.border })
                            .cursor(Cursor::Pointer)
                            .label(c.clone())
                            .on_press(move |h: &mut H, tx: &mut Tx| {
                                let chosen = c.clone();
                                apply(h, tx, |a| {
                                    a.wallpaper_color = false;
                                    a.m3_seed = chosen.clone();
                                    if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                        a.m3_scheme_variant = M3SchemeVariant::Expressive;
                                    }
                                    a.active_theme = Some("excode:excode-material-you".to_owned());
                                });
                            }),
                    );
                }
                r
            });

            // Live M3 Role Palette Preview (updates in real time as you drag the color wheel!)
            let mut role_preview = row().key("excode-m3-role-preview").gap(6.0).wrap();
            for (lbl, role_hex) in excode_themes::m3_preview_swatches(&effective_seed, p.dark) {
                role_preview = role_preview.child(
                    col()
                        .key(format!("m3-role-{lbl}"))
                        .center()
                        .gap(3.0)
                        .child(
                            el()
                                .size(30.0, 22.0)
                                .radius(8.0)
                                .fill(hex(&role_hex))
                                .border(1.0, p.border),
                        )
                        .child(text(lbl).font(TextStyle::new(9.5, 520.0).lh(11.0)).color(p.faint)),
                );
            }

            let picker_panel = row()
                .key("excode-m3-picker-panel")
                .w_full()
                .py(12.0)
                .px(14.0)
                .gap(18.0)
                .center_y()
                .child(wheel)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(9.0)
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .wrap()
                                .child(
                                    opencode_ui::excode_fx::m3_rotating_badge(
                                        34.0,
                                        hex(&effective_seed),
                                        p.accent,
                                        10.0,
                                        el().size(1.0, 1.0),
                                    ),
                                )
                                .child(hex_field_box)
                                .child(hex_add_btn)
                                .child(fav_btn),
                        )
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .child(
                                    text(format!(
                                        "{} {}%",
                                        if ru { "Яркость" } else { "Brightness" },
                                        (cur_v * 100.0).round() as i32
                                    ))
                                    .font(SUB_STYLE)
                                    .color(p.muted),
                                )
                                .child(val_slider),
                        )
                        .child(seed_swatches)
                        .child(neutral_swatches)
                        .children(favorites_row)
                        .children(recent_row)
                        .child(role_preview),
                );

            // Visual M3 Button Shape Picker (actual rendered shape icons instead of plain text!)
            let shape_options: &[(M3ButtonStyle, &str)] = &[
                (M3ButtonStyle::Cookie, "Cookie"),
                (M3ButtonStyle::Clover, "Clover"),
                (M3ButtonStyle::Flower, "Flower"),
                (M3ButtonStyle::Sunny, "Sunny"),
                (M3ButtonStyle::Burst, "Burst"),
                (M3ButtonStyle::Gem, "Gem"),
                (M3ButtonStyle::Squircle, "Squircle"),
                (M3ButtonStyle::Pill, "Pill"),
            ];
            let mut btn_styles = row().key("excode-m3-btn-styles").gap(8.0).wrap();
            for &(style, label) in shape_options {
                let active = snap.m3_button_style == style;
                let tile = opencode_ui::excode_fx::interactive_pill(
                    col()
                        .key(format!("m3-btn-{}", style.as_str()))
                        .size(44.0, 44.0)
                        .center()
                        .radius(14.0)
                        .fill(if active { p.row_active } else { p.layer1 })
                        .border(if active { 2.0 } else { 1.0 }, if active { p.accent } else { p.border })
                        .hover(p.layer2)
                        .cursor(Cursor::Pointer)
                        .label(label)
                        .child(opencode_ui::excode_fx::m3_shape_preview_tile(
                            26.0,
                            style,
                            if active { p.accent } else { p.layer3 },
                            p.accent,
                        ))
                        .on_press(move |h: &mut H, tx: &mut Tx| {
                            apply(h, tx, |a| a.m3_button_style = style);
                        }),
                );
                btn_styles = btn_styles.child(tile);
            }

            // Visual M3 Contrast Level Picker (each option shows a live `Aa` contrast preview badge!)
            let contrast_options: &[(M3Contrast, &str)] = &[
                (M3Contrast::Standard, if ru { "Стандарт" } else { "Standard" }),
                (M3Contrast::Medium, if ru { "Средний" } else { "Medium" }),
                (M3Contrast::High, if ru { "Высокий" } else { "High" }),
            ];
            let mut contrast_chips = row().key("excode-m3-contrast").gap(6.0).wrap();
            for &(con, name) in contrast_options {
                let active = snap.m3_contrast == con;
                let (bg_c, fg_c) = excode_themes::m3_contrast_preview(&effective_seed, p.dark, con);
                let chip = opencode_ui::excode_fx::interactive_pill(
                    row()
                        .key(format!("m3-con-{}", con.as_str()))
                        .px(10.0)
                        .py(6.0)
                        .gap(6.0)
                        .center_y()
                        .radius(12.0)
                        .fill(if active { p.row_active } else { p.layer1 })
                        .border(if active { 2.0 } else { 1.0 }, if active { p.accent } else { p.border })
                        .hover(p.layer2)
                        .cursor(Cursor::Pointer)
                        .child(
                            el()
                                .size(22.0, 18.0)
                                .radius(6.0)
                                .center()
                                .fill(hex(&bg_c))
                                .border(1.0, hex(&fg_c).alpha(0.5))
                                .child(
                                    text("Aa")
                                        .font(TextStyle::new(10.0, 700.0).lh(12.0))
                                        .color(hex(&fg_c)),
                                ),
                        )
                        .child(
                            text(name)
                                .font(if active { CHIP_ACTIVE_STYLE } else { CHIP_STYLE })
                                .color(if active { p.on_secondary_container } else { p.text }),
                        )
                        .on_press(move |h: &mut H, tx: &mut Tx| {
                            apply(h, tx, |a| a.m3_contrast = con);
                        }),
                );
                contrast_chips = contrast_chips.child(chip);
            }

            // Visual M3 Animated Wallpaper Mode Picker (mini canvas preview tiles!)
            let ambient_options: &[(M3AmbientMode, &str, f32)] = &[
                (M3AmbientMode::Off, if ru { "Выкл" } else { "Off" }, 0.0),
                (M3AmbientMode::Subtle, if ru { "Мягко" } else { "Subtle" }, 0.38),
                (M3AmbientMode::Expressive, "Expressive", 0.92),
            ];
            let mut ambient_chips = row().key("excode-m3-ambient").gap(6.0).wrap();
            for &(amb, name, alpha) in ambient_options {
                let active = snap.m3_ambient_mode == amb;
                let mini_preview = el()
                    .size(20.0, 16.0)
                    .radius(5.0)
                    .center()
                    .fill(p.bg_base)
                    .border(1.0, p.border)
                    .children((alpha > 0.05).then(|| {
                        el()
                            .size(10.0, 10.0)
                            .radius(999.0)
                            .fill(p.accent.alpha(alpha))
                    }));
                let chip = opencode_ui::excode_fx::interactive_pill(
                    row()
                        .key(format!("m3-amb-{}", amb.as_str()))
                        .px(10.0)
                        .py(6.0)
                        .gap(6.0)
                        .center_y()
                        .radius(12.0)
                        .fill(if active { p.row_active } else { p.layer1 })
                        .border(if active { 2.0 } else { 1.0 }, if active { p.accent } else { p.border })
                        .hover(p.layer2)
                        .cursor(Cursor::Pointer)
                        .child(mini_preview)
                        .child(
                            text(name)
                                .font(if active { CHIP_ACTIVE_STYLE } else { CHIP_STYLE })
                                .color(if active { p.on_secondary_container } else { p.text }),
                        )
                        .on_press(move |h: &mut H, tx: &mut Tx| {
                            apply(h, tx, |a| a.m3_ambient_mode = amb);
                        }),
                );
                ambient_chips = ambient_chips.child(chip);
            }

            let chroma_lbl = format!("{}%", (snap.m3_chroma_scale * 100.0).round() as i32);
            let morph_on = snap.m3_shape_morph;

            let wp_on = snap.wallpaper_color;
            let wp_detected = opencode_ui::wallpaper_color::detect_wallpaper_seed();
            let wp_desc = match (wp_on, wp_detected.as_deref()) {
                (true, Some(c)) if ru => format!("Динамический HCT-акцент из обоев (активен: {c})"),
                (true, Some(c)) => format!("Dynamic HCT accent from wallpaper (active: {c})"),
                (true, None) if ru => "Файл цвета обоев не найден — используется выбранный Seed".to_owned(),
                (true, None) => "Wallpaper color file not found — using selected Seed".to_owned(),
                (false, Some(c)) if ru => format!("Динамически извлекать HCT-акцент из обоев (найден: {c})"),
                (false, Some(c)) => format!("Dynamically extract HCT seed from desktop wallpaper (found: {c})"),
                (false, None) if ru => "Динамически извлекать HCT-акцент из обоев".to_owned(),
                (false, None) => "Dynamically extract HCT seed from desktop wallpaper".to_owned(),
            };
            Some(list(
                p,
                "excode-m3-section",
                vec![
                    picker_panel,
                    setting(
                        p,
                        "excode-wp-row",
                        if ru { "Цвет обоев рабочего стола" } else { "Desktop wallpaper color" },
                        &wp_desc,
                        row()
                            .gap(8.0)
                            .center_y()
                            .children(wp_detected.as_deref().map(|c| {
                                el().size(18.0, 18.0).radius(999.0).fill(hex(c)).border(1.5, p.border)
                            }))
                            .child(pill_chip::<H>(
                                p,
                                "excode-wp-refresh",
                                if ru { "Обновить" } else { "Refresh" },
                                false,
                                |h, tx| {
                                    opencode_ui::wallpaper_color::invalidate_cache();
                                    apply(h, tx, |a| {
                                        a.wallpaper_color = true;
                                        if a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                            a.m3_scheme_variant = M3SchemeVariant::Expressive;
                                        }
                                        a.active_theme = Some("excode:excode-material-you".to_owned());
                                    });
                                },
                            ))
                            .child(switch(p, "excode-wp-toggle", wp_on).on_press(move |h: &mut H, tx: &mut Tx| {
                                opencode_ui::wallpaper_color::invalidate_cache();
                                apply(h, tx, |a| {
                                    a.wallpaper_color = !wp_on;
                                    if a.wallpaper_color && a.m3_scheme_variant == M3SchemeVariant::Monochrome {
                                        a.m3_scheme_variant = M3SchemeVariant::Expressive;
                                    }
                                    a.active_theme = Some("excode:excode-material-you".to_owned());
                                });
                            })),
                    ),
                    setting(
                        p,
                        "excode-m3-btn-row",
                        if ru { "Форма кнопок M3 Expressive" } else { "M3 Expressive button shape" },
                        if ru { "8 форм M3 для кнопок, бейджей, режима и модели" } else { "8 M3 Expressive shapes for buttons, badges, mode & model" },
                        btn_styles,
                    ),
                    setting(
                        p,
                        "excode-m3-contrast-row",
                        if ru { "Контрастность M3" } else { "M3 Contrast Level" },
                        if ru { "Стандартный, повышенный или высокий контраст текста и границ" } else { "Standard, medium, or high tonal contrast for text & outlines" },
                        contrast_chips,
                    ),
                    setting(
                        p,
                        "excode-m3-chroma-row",
                        if ru { "Насыщенность (Chroma)" } else { "Chroma Intensity" },
                        &chroma_lbl,
                        glass_slider::<H>(p, "m3-chroma-slider", snap.m3_chroma_scale, 0.5, 1.6, 0.05, |h, v, tx| {
                            apply(h, tx, |a| a.m3_chroma_scale = v);
                        }),
                    ),
                    setting(
                        p,
                        "excode-m3-ambient-row",
                        if ru { "Анимированные обои M3" } else { "M3 Animated Wallpaper" },
                        if ru { "Интенсивность анимированных органических фигур M3 на фоне" } else { "Intensity of animated M3 Expressive organic shapes on canvas" },
                        ambient_chips,
                    ),
                    setting(
                        p,
                        "excode-m3-morph-row",
                        if ru { "Морфинг формы при нажатии" } else { "Shape morph on press" },
                        if ru { "Чёткий отклик M3 Expressive без пружин Liquid Glass" } else { "Crisp M3 Expressive tactile press morph (no Liquid Glass jelly)" },
                        switch(p, "excode-m3-morph-toggle", morph_on).on_press(move |h: &mut H, tx: &mut Tx| {
                            apply(h, tx, |a| a.m3_shape_morph = !morph_on);
                        }),
                    ),
                    setting(
                        p,
                        "excode-m3-reset-row",
                        if ru { "Сбросить настройки по умолчанию" } else { "Reset settings to defaults" },
                        if ru { "Вернуть стандартный цвет, яркость, форму кнопок и параметры M3" } else { "Restore default Material You color, brightness, shapes and options" },
                        row()
                            .gap(8.0)
                            .center_y()
                            .child(pill_chip::<H>(
                                p,
                                "excode-m3-reset-btn",
                                if ru { "↺ Сбросить M3" } else { "↺ Reset M3" },
                                false,
                                |h, tx| {
                                    apply(h, tx, |a| {
                                        let def = ExcodeAppearance::default();
                                        a.m3_seed = def.m3_seed;
                                        a.m3_button_style = def.m3_button_style;
                                        a.m3_scheme_variant = M3SchemeVariant::Expressive;
                                        a.m3_contrast = def.m3_contrast;
                                        a.m3_ambient_mode = def.m3_ambient_mode;
                                        a.m3_chroma_scale = def.m3_chroma_scale;
                                        a.m3_brightness = def.m3_brightness;
                                        a.m3_shape_morph = def.m3_shape_morph;
                                        a.wallpaper_color = false;
                                        a.radius_scale = def.radius_scale;
                                        a.active_theme = Some("excode:excode-material-you".to_owned());
                                    });
                                },
                            ))
                            .child(pill_chip::<H>(
                                p,
                                "excode-m3-reset-all-btn",
                                if ru { "Сбросить всё" } else { "Reset all" },
                                false,
                                |h, tx| {
                                    let snap = excode_style::reset_defaults();
                                    h.sync_excode_appearance(&snap, tx);
                                    bump_ui();
                                },
                            )),
                    ),
                ],
            ))
        }
        ExcodeSkin::LiquidGlass => {
            let tinted = snap.glass_tinted;
            let optical = snap.optical_shader;
            let blur_lbl = format!("{} px", snap.glass_blur.round() as i32);
            let ior_lbl = if optical {
                format!("{:.2}", snap.glass_ior)
            } else if ru {
                format!("{:.2} (шейдер выкл.)", snap.glass_ior)
            } else {
                format!("{:.2} (shader off)", snap.glass_ior)
            };
            let disp_lbl = if optical {
                format!("{}%", (snap.glass_dispersion * 100.0).round() as i32)
            } else if ru {
                format!("{}% (шейдер выкл.)", (snap.glass_dispersion * 100.0).round() as i32)
            } else {
                format!("{}% (shader off)", (snap.glass_dispersion * 100.0).round() as i32)
            };

            // Live Liquid Glass preview: high-contrast vertical bars & shapes spanning top-to-bottom
            // behind a floating refractive glass pill so Blur (0..36px), IOR (1.0..2.2), and
            // Cauchy RGB dispersion (0..100%) produce immediately visible optical changes.
            let preview_bg = row()
                .key("excode-glass-preview-bg")
                .w_full()
                .h(88.0)
                .radius(14.0)
                .clip_rounded(14.0)
                .gradient(
                    if p.dark { hex("#0f172a") } else { hex("#dbeafe") },
                    if p.dark { hex("#3b0764") } else { hex("#fce7f3") },
                )
                .center_y()
                .px(18.0)
                .gap(16.0)
                .child(el().size(10.0, 88.0).fill(hex("#38bdf8")))
                .child(el().size(44.0, 44.0).radius(999.0).fill(hex("#0ea5e9")))
                .child(el().size(12.0, 88.0).fill(hex("#facc15")))
                .child(el().size(10.0, 88.0).fill(hex("#f97316")))
                .child(el().size(38.0, 38.0).radius(10.0).fill(hex("#a855f7")))
                .child(el().size(12.0, 88.0).fill(hex("#34d399")))
                .child(el().size(42.0, 42.0).radius(999.0).fill(hex("#fb7185")))
                .child(el().size(10.0, 88.0).fill(hex("#ffffff")))
                .child(
                    text("exCode • IOR • RGB")
                        .font(TextStyle::new(15.0, 700.0).lh(18.0))
                        .color(if p.dark { Color::WHITE } else { hex("#0f172a") }),
                );
            let lens_inner = row()
                .key("excode-glass-preview-lens")
                .h(54.0)
                .px(18.0)
                .center_y()
                .gap(8.0)
                .child(
                    text(if optical {
                        format!(
                            "{} · {} · IOR {:.2} · RGB {}%",
                            if tinted { "Tinted" } else { "Clear" },
                            blur_lbl,
                            snap.glass_ior,
                            (snap.glass_dispersion * 100.0).round() as i32,
                        )
                    } else {
                        format!(
                            "{} · {} · {}",
                            if tinted { "Tinted" } else { "Clear" },
                            blur_lbl,
                            if ru { "Без преломления" } else { "No refraction" },
                        )
                    })
                    .font(CHIP_ACTIVE_STYLE)
                    .color(p.text),
                );
            let preview_lens = opencode_ui::excode_fx::glass_surface(lens_inner, 999.0, p.dark, tinted, p.accent)
                .pin(Some(16.0), Some(17.0), Some(16.0), None);
            let preview_row = el()
                .key("setting-excode-glass-preview")
                .w_full()
                .py(12.0)
                .child(preview_bg)
                .child(preview_lens);

            Some(list(
                p,
                "excode-glass-section",
                vec![
                    preview_row,
                    setting(
                        p,
                        "excode-glass-mode-row",
                        if ru { "Вариант стекла" } else { "Glass variant" },
                        if ru { "Clear — прозрачное, Tinted — с мягкой тонировкой" } else { "Clear transparent glass or softly tinted frost" },
                        opencode_ui::excode_fx::glass_segmented_control::<H>(
                            p,
                            "excode-glass-var-seg",
                            &["Clear", "Tinted"],
                            usize::from(tinted),
                            |h, idx, tx| apply(h, tx, |a| a.glass_tinted = idx == 1),
                        ),
                    ),
                    setting(
                        p,
                        "excode-optical-row",
                        if ru { "Оптический шейдер преломления" } else { "Optical refraction shader" },
                        if ru { "Реалистичный 9-tap blur, закон Снелла и RGB-дисперсия" } else { "9-tap backdrop blur, Snell refraction & RGB dispersion" },
                        switch(p, "excode-optical-toggle", optical).on_press(move |h: &mut H, tx: &mut Tx| {
                            apply(h, tx, |a| a.optical_shader = !optical);
                        }),
                    ),
                    setting(
                        p,
                        "excode-blur-row",
                        if ru { "Размытие стекла (Blur)" } else { "Glass blur" },
                        &blur_lbl,
                        glass_slider::<H>(p, "glass-blur-slider", snap.glass_blur, 0.0, 36.0, 1.0, |h, v, tx| {
                            apply(h, tx, |a| a.glass_blur = v);
                        }),
                    ),
                    setting(
                        p,
                        "excode-ior-row",
                        if ru { "Показатель преломления (IOR)" } else { "Index of refraction (IOR)" },
                        &ior_lbl,
                        glass_slider::<H>(p, "glass-ior-slider", snap.glass_ior, 1.0, 2.2, 0.02, |h, v, tx| {
                            apply(h, tx, |a| a.glass_ior = v);
                        }),
                    ),
                    setting(
                        p,
                        "excode-disp-row",
                        if ru { "RGB-дисперсия" } else { "RGB dispersion" },
                        &disp_lbl,
                        glass_slider::<H>(p, "glass-disp-slider", snap.glass_dispersion, 0.0, 1.0, 0.02, |h, v, tx| {
                            apply(h, tx, |a| a.glass_dispersion = v);
                        }),
                    ),
                    setting(
                        p,
                        "excode-glass-reset-row",
                        if ru { "Сбросить настройки стекла" } else { "Reset Liquid Glass" },
                        if ru { "Вернуть Clear, 14 px, IOR 1.52 и RGB 22%" } else { "Restore Clear, 14 px, IOR 1.52, and RGB 22%" },
                        pill_chip::<H>(
                            p,
                            "excode-glass-reset-btn",
                            if ru { "Сбросить по умолчанию" } else { "Reset to defaults" },
                            false,
                            |h, tx| {
                                apply(h, tx, |a| {
                                    a.glass_tinted = false;
                                    a.optical_shader = true;
                                    a.glass_blur = 14.0;
                                    a.glass_ior = 1.52;
                                    a.glass_dispersion = 0.22;
                                });
                            },
                        ),
                    ),
                ],
            ))
        }
        ExcodeSkin::Original => None,
    };

    // 4. AI IDE themes ("Темы нейронок") right next to Original / Material You / Liquid Glass
    let cards = excode_themes::catalog_cards(snap, p.dark);
    let active_id = snap.active_theme.as_deref().unwrap_or("excode:excode-antigravity");
    let ai_cards: Vec<&ThemeCardInfo> = cards
        .iter()
        .filter(|c| c.group == ThemeGroup::AiIdes)
        .collect();
    let mut ai_row = row().key("excode-ai-themes-row").w_full().gap(8.0).wrap();
    for card in ai_cards {
        ai_row = ai_row.child(theme_card::<H>(p, card, card.id == active_id));
    }

    let section_anim = if excode_style::animations_enabled() {
        Transition::offset(0.0, 10.0)
            .combined(Transition::scale(0.97))
            .combined(Transition::opacity())
            .springs(SpringPair::new(Spring::new(0.36, 0.28), Spring::new(0.20, 0.0)))
    } else {
        Transition::none()
    };

    col()
        .key("excode-tab-themes")
        .w_full()
        .gap(16.0)
        .child(skins_row)
        .child(
            col()
                .key("excode-ai-themes-section")
                .w_full()
                .gap(8.0)
                .child(text(if ru { "Темы нейронок" } else { "AI IDE Themes" }).font(SECTION_STYLE).color(p.text))
                .child(ai_row),
        )
        .child(list(
            p,
            "excode-scheme-card",
            vec![setting(
                p,
                "excode-scheme-setting",
                if ru { "Цветовая схема" } else { "Color scheme" },
                if ru { "Переключение светлого и тёмного режима" } else { "Switch between light, dark, and system appearance" },
                scheme_controls,
            )],
        ))
        .children(skin_specific.map(|el| el.transition(section_anim)))
}

fn tuning_tab<H: SettingsHost + 'static>(p: &Pal, snap: &ExcodeAppearance, ru: bool) -> El {
    let scales: &[(&str, f32)] = &[
        ("0.5×", 0.5),
        ("0.75×", 0.75),
        ("1.0×", 1.0),
        ("1.25×", 1.25),
        ("1.5×", 1.5),
        ("2.0×", 2.0),
    ];
    let scale_row = if excode_style::is_liquid_glass() {
        let labels = ["0.5×", "0.75×", "1.0×", "1.25×", "1.5×", "2.0×"];
        let active_idx = scales
            .iter()
            .position(|&(_, val)| (snap.radius_scale - val).abs() < 0.05)
            .unwrap_or(2);
        opencode_ui::excode_fx::glass_segmented_control::<H>(p, "excode-radius-seg", &labels, active_idx, move |h, idx, tx| {
            if let Some(&(_, val)) = scales.get(idx) {
                apply(h, tx, |a| a.radius_scale = val);
            }
        })
    } else {
        let mut r = row().key("excode-radius-scales").gap(6.0).wrap();
        for &(label, val) in scales {
            let active = (snap.radius_scale - val).abs() < 0.05;
            r = r.child(segmented_chip::<H>(p, "excode-radius-pill", label, label, active, move |h, tx| {
                apply(h, tx, |a| a.radius_scale = val);
            }));
        }
        r
    };

    let current_font = snap.ui_font.as_deref().unwrap_or("");
    let mut font_rows = col().key("excode-fonts-grid").w_full().gap(6.0);
    for (row_idx, chunk) in EXCODE_FONTS.chunks(4).enumerate() {
        let mut r = row().key(format!("excode-fonts-row-{row_idx}")).w_full().gap(6.0);
        for &(id, label) in chunk {
            let active = current_font.eq_ignore_ascii_case(id);
            let font_id = id.to_owned();
            r = r.child(pill_chip::<H>(p, label, label, active, move |h, tx| {
                let f = font_id.clone();
                apply(h, tx, |a| a.ui_font = (!f.is_empty()).then_some(f));
            }));
        }
        font_rows = font_rows.child(r);
    }

    let anim_on = snap.animations_enabled;
    let qa_on = snap.quick_actions_enabled;

    col()
        .key("excode-tab-tuning")
        .w_full()
        .gap(16.0)
        .child(list(
            p,
            "excode-tuning-list",
            vec![
                setting(
                    p,
                    "excode-radius-row",
                    if ru { "Скругление углов" } else { "Corner radius scale" },
                    if ru { "Множитель скругления карточек, панелей и полей" } else { "Multiplier for cards, panels, and inputs" },
                    scale_row,
                ),
                col()
                    .key("setting-excode-font-row")
                    .w_full()
                    .gap(12.0)
                    .py(20.0)
                    .child(
                        col()
                            .w_full()
                            .gap(4.0)
                            .child(
                                text(if ru { "Шрифт интерфейса exCode" } else { "exCode UI font" })
                                    .key("title")
                                    .font(TextStyle::new(14.0, 500.0).lh(20.0))
                                    .color(p.text),
                            )
                            .child(
                                text(if ru { "Приоритетный шрифт поверх системного" } else { "Preferred UI typeface over system default" })
                                    .key("about")
                                    .font(TextStyle::new(12.0, 400.0).lh(18.0))
                                    .color(p.muted),
                            ),
                    )
                    .child(font_rows),
                setting(
                    p,
                    "excode-anim-row",
                    if ru { "Анимации и живой фон" } else { "Animations & ambient backdrop" },
                    if ru { "Пружинная физика и шейдерные градиенты" } else { "Spring physics and animated ambient shaders" },
                    switch(p, "excode-anim-toggle", anim_on).on_press(move |h: &mut H, tx: &mut Tx| {
                        apply(h, tx, |a| a.animations_enabled = !anim_on);
                    }),
                ),
                setting(
                    p,
                    "excode-qa-row",
                    if ru { "Быстрые действия на новом чате" } else { "New-session quick actions" },
                    if ru { "Подсказки-чипсы под полем ввода новой сессии" } else { "Prompt starter chips below the draft composer" },
                    switch(p, "excode-qa-toggle", qa_on).on_press(move |h: &mut H, tx: &mut Tx| {
                        apply(h, tx, |a| a.quick_actions_enabled = !qa_on);
                    }),
                ),
                setting(
                    p,
                    "excode-reset-row",
                    if ru { "Сбросить настройки exCode" } else { "Reset exCode settings" },
                    if ru { "Вернуть стандартный скин, палитру и параметры" } else { "Restore default skin, palette, and options" },
                    pill_chip::<H>(p, "excode-reset-btn", if ru { "Сбросить" } else { "Reset" }, false, |h, tx| {
                        let snap = excode_style::reset_defaults();
                        h.sync_excode_appearance(&snap, tx);
                        bump_ui();
                    }),
                ),
            ],
        ))
}

fn mascot_tab<H: SettingsHost + 'static>(p: &Pal, snap: &ExcodeAppearance, ru: bool) -> El {
    let enabled = snap.mascot_enabled;
    let actions = row()
        .key("excode-mascot-actions")
        .gap(8.0)
        .wrap()
        .child(pill_chip::<H>(p, "mascot-pet", if ru { "♥ Погладить" } else { "♥ Pet" }, false, |h, tx| h.excode_mascot_action("pet", tx)))
        .child(pill_chip::<H>(p, "mascot-treat", if ru { "🍪 Печенька" } else { "🍪 Treat" }, false, |h, tx| h.excode_mascot_action("treat", tx)))
        .child(pill_chip::<H>(p, "mascot-toss", if ru { "✦ Подбросить" } else { "✦ Toss up" }, false, |h, tx| h.excode_mascot_action("toss", tx)))
        .child(pill_chip::<H>(p, "mascot-sleep", if ru { "☾ Сон / Подъём" } else { "☾ Sleep / Wake" }, false, |h, tx| h.excode_mascot_action("sleep", tx)))
        .child(pill_chip::<H>(p, "mascot-reset", if ru { "↺ Сбросить позицию" } else { "↺ Reset position" }, false, |h, tx| h.excode_mascot_action("reset", tx)));

    col()
        .key("excode-tab-mascot")
        .w_full()
        .gap(16.0)
        .child(list(
            p,
            "excode-mascot-list",
            vec![
                setting(
                    p,
                    "excode-mascot-enabled-row",
                    if ru { "Маскот Clawd над полем ввода" } else { "Clawd mascot above composer" },
                    if ru { "Интерактивный пиксельный краб с перетаскиванием, гравитацией и реакциями" } else { "Interactive pixel crab with drag, gravity drop, and reactions" },
                    switch(p, "excode-mascot-toggle", enabled).on_press(move |h: &mut H, tx: &mut Tx| {
                        apply(h, tx, |a| a.mascot_enabled = !enabled);
                    }),
                ),
                setting(
                    p,
                    "excode-mascot-actions-row",
                    if ru { "Взаимодействие с Clawd" } else { "Interact with Clawd" },
                    if ru { "Перетаскивай краба мышкой, кликай для щекотки или нажми действие" } else { "Drag Clawd freely, click to tickle, or trigger an action" },
                    actions,
                ),
            ],
        ))
}

/// Settings › exCode native page.
pub(crate) fn view<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal) -> El {
    let ru = is_ru();
    let snap = excode_style::current();
    let tab = ACTIVE_TAB.load(Ordering::Relaxed);

    let tabs = if excode_style::is_liquid_glass() {
        let labels = if ru {
            ["Темы и скины", "Настройка", "Маскот Clawd"]
        } else {
            ["Themes & Skins", "Tuning", "Clawd Mascot"]
        };
        opencode_ui::excode_fx::glass_segmented_control::<H>(p, "excode-subtabs-seg", &labels, tab as usize, |_, idx, _| {
            ACTIVE_TAB.store(idx as u8, Ordering::Relaxed);
            bump_ui();
        })
    } else {
        row()
            .key("excode-subtabs")
            .gap(6.0)
            .child(segmented_chip::<H>(p, "excode-subtab-pill", "excode-tab-btn-themes", if ru { "Темы и скины" } else { "Themes & Skins" }, tab == 0, |_, _| {
                ACTIVE_TAB.store(0, Ordering::Relaxed);
                bump_ui();
            }))
            .child(segmented_chip::<H>(p, "excode-subtab-pill", "excode-tab-btn-tuning", if ru { "Настройка" } else { "Tuning" }, tab == 1, |_, _| {
                ACTIVE_TAB.store(1, Ordering::Relaxed);
                bump_ui();
            }))
            .child(segmented_chip::<H>(p, "excode-subtab-pill", "excode-tab-btn-mascot", if ru { "Маскот Clawd" } else { "Clawd Mascot" }, tab == 2, |_, _| {
                ACTIVE_TAB.store(2, Ordering::Relaxed);
                bump_ui();
            }))
    };

    let tab_anim = if excode_style::animations_enabled() {
        Transition::offset(0.0, 12.0)
            .combined(Transition::scale(0.97))
            .combined(Transition::opacity())
            .springs(SpringPair::new(Spring::new(0.36, 0.28), Spring::new(0.20, 0.0)))
    } else {
        Transition::none()
    };

    let body_tab = match tab {
        1 => tuning_tab::<H>(p, &snap, ru),
        2 => mascot_tab::<H>(p, &snap, ru),
        _ => themes_tab(s, p, &snap, ru),
    }
    .transition(tab_anim);

    let body = col()
        .key("excode-settings-body")
        .w_full()
        .gap(16.0)
        .child(tabs)
        .child(body_tab);

    page(
        p,
        "settings-excode-page",
        header(
            p,
            "exCode",
            if ru {
                "Скины, Material You, Liquid Glass, палитры и маскот Clawd"
            } else {
                "Skins, Material You, Liquid Glass, palettes and Clawd mascot"
            },
        ),
        body,
    )
}
