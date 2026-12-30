//! Shared toolbar button and separator helpers for composer pickers.

use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::style::INSTANT;
use rune::{Color, El, TextStyle, icon, row, text};
use rune_theme_opencode::icons as ic;

/// Ghost toolbar button around any label: `button-v2` ghost-muted at size normal
/// (`button.css:41-44, 247-283`), 28 tall with 6 pt corners and 11 in from its start. The chevron
/// (`editor.tsx:1108`, `-ms-0.5 -me-1` on the 6 pt gap) sits 4 after the label and 7 in from the
/// end, in `icon-icon-muted` (`icon-icon-base` while `open`). Its keyboard ring sits 2 inside it
/// (`editor.css:70-73`).
pub(crate) fn ghost_with(p: &Pal, key: &str, label: El, chevron: bool, open: bool) -> El {
    let glass = opencode_ui::excode_style::is_liquid_glass();
    let m3 = opencode_ui::excode_style::is_material_you();
    let skinned = glass || m3;
    let room = chevron;
    let m3_r = opencode_ui::excode_style::m3_button_radius();
    let is_agent = key == "agent";
    let is_model = key == "model";
    let is_effort = key == "effort";
    let m3_corners: [f32; 4] = if is_agent {
        // M3 Expressive Connected Button Group — leading segment (pill outer left, 4pt inner seam).
        [17.0, 4.0, 4.0, 17.0]
    } else if is_model {
        // M3 Expressive Connected Button Group — trailing segment (4pt inner seam, pill outer right).
        [4.0, 17.0, 17.0, 4.0]
    } else {
        [m3_r; 4]
    };
    let m3_fill = if is_agent { p.bg_accent } else { p.row_active };
    let m3_ink = if is_agent { p.icon_contrast } else { p.on_secondary_container };
    let m3_cookie_icon = if m3 && (is_agent || is_model || is_effort) {
        let (glyph, badge_fill, glyph_col) = if is_agent {
            (
                &ic::SLIDERS,
                opencode_ui::palette::over(m3_fill, m3_ink, 0.16),
                p.icon_contrast,
            )
        } else if is_model {
            (
                &ic::BRAIN,
                opencode_ui::palette::over(m3_fill, p.accent, if p.dark { 0.24 } else { 0.16 }),
                p.on_secondary_container,
            )
        } else {
            (
                &ic::OUTLINE_SLIDERS,
                opencode_ui::palette::over(m3_fill, p.accent, if p.dark { 0.20 } else { 0.14 }),
                p.on_secondary_container,
            )
        };
        Some(opencode_ui::excode_fx::m3_rotating_badge(
            20.0,
            badge_fill,
            p.accent,
            10.0,
            icon(opencode_ui::m3_icons::map_icon(glyph), 11.5).color(glyph_col),
        ))
    } else {
        None
    };
    let mut el = row()
        .key(key)
        .role("button")
        .h(if m3 { 34.0 } else if skinned { 30.0 } else { 28.0 })
        .pl(if m3 { if m3_cookie_icon.is_some() { 7.0 } else if is_model { 10.0 } else { 13.0 } } else if skinned { 12.0 } else { 11.0 })
        .pr(if m3 { if room { if is_agent { 8.0 } else { 10.0 } } else { 12.0 } } else if skinned { 12.0 } else if room { 7.0 } else { 11.0 })
        .py(if m3 { 4.0 } else if skinned { 5.0 } else { 0.0 })
        .gap(5.0)
        .center_y()
        .fill(if m3 { m3_fill } else if glass { p.bg_accent } else { Color::TRANSPARENT })
        .border(0.0, Color::TRANSPARENT)
        .hover(if m3 { opencode_ui::palette::over(m3_fill, m3_ink, 0.08) } else { p.hover })
        .press(if m3 { opencode_ui::palette::over(m3_fill, m3_ink, 0.14) } else { p.pressed })
        .focus_inset(p)
        .children(m3_cookie_icon)
        .child(label)
        .children(room.then(|| {
            icon(opencode_ui::m3_icons::map_icon(&ic::CHEVRON_DOWN), 16.0)
                .key("chevron")
                .color(if m3 { m3_ink } else if open { p.icon } else { p.icon_muted })
                .opacity_motion(INSTANT)
        }));
    el = if m3 {
        el.corners(m3_corners)
    } else {
        el.radius(opencode_ui::excode_style::radius::PILL)
    };
    let el = opencode_ui::excode_fx::interactive_pill(el);
    if m3 {
        opencode_ui::excode_fx::m3_surface_corners(el, m3_corners, p.accent, p.dark)
    } else if glass {
        opencode_ui::excode_fx::glass_surface(
            el,
            999.0,
            p.dark,
            opencode_ui::excode_style::glass_tinted(),
            p.accent,
        )
    } else {
        el
    }
}

/// The `/` between a provider and its model (`slash.css`): the neighbouring text's size and
/// the page's 440 (`var(--font-weight-normal)` is never set), `icon-icon-faint`, 6 pt of space
/// to its ink on each side.
pub(crate) fn slash(p: &Pal, gap: f32) -> El {
    // The margins less the glyph's side bearings (`margin-inline: -0.25px -0.34px`).
    text("/")
        .font(SLASH)
        .color(p.icon_faint)
        .ml((gap - 0.5).max(0.0) - 0.25)
        .mr((gap - 0.5).max(0.0) - 0.34)
}

const SLASH: TextStyle = TextStyle::new(13.0, 440.0).lh(20.0).tracking(-0.04);
