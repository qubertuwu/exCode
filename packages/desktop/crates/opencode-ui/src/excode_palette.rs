//! Skin-specific palette pass for eXCode: Liquid Glass frost/specular rims and the
//! borderless Material You tonal hierarchy. Runs once after `palette::build`.

#![forbid(unsafe_code)]

use rune::Color;

use crate::excode_style::{ExcodeSkin, skin};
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
    if dark {
        let ice = hex("#c8e8ff");
        let accent = hex("#38bdf8");
        pal.bg_base = hex("#081224");
        pal.bg_deep = hex("#0e1e3a");
        pal.layer1 = hex("#12233d").alpha(0.72);
        pal.layer2 = hex("#16233a").alpha(0.78);
        pal.layer3 = hex("#1b2c48").alpha(0.86);
        pal.text = hex("#f4f9ff");
        pal.muted = hex("#a9bdd6");
        pal.faint = hex("#8fa3bd");
        pal.accent = accent;
        pal.accent_hover = hex("#7dd3fc");
        pal.icon = accent;
        pal.icon_muted = hex("#a9bdd6");
        pal.icon_faint = hex("#8fa3bd");
        pal.border = ice.alpha(0.30);
        pal.border_muted = ice.alpha(0.16);
        pal.q.border_strong = ice.alpha(0.45);
        pal.hover = white.alpha(0.10);
        pal.pressed = white.alpha(0.16);
        pal.row_active = accent.alpha(0.22);
        pal.frost = hex("#12233d").alpha(0.72);
        pal.search_bg = hex("#16233a").alpha(0.78);
        pal.inline_code_bg = hex("#1b2c48").alpha(0.86);
        pal.code_bg = hex("#1b2c48");
        pal.bg_accent = accent;
        pal.interactive = accent;
        pal.selection = accent.alpha(0.35);
        pal.timeline_selection = accent.alpha(0.25);
        pal.on_fill = hex("#061322");
        pal.switch_thumb = accent;
        pal.q.focus = accent;
        pal.q.selected = accent.alpha(0.22);
        pal.q.submit = accent;
        pal.q.submit_text = hex("#061322");
        pal.ring = ice.alpha(0.30);
    } else {
        let accent = hex("#0ea5e9");
        pal.bg_base = hex("#f8fbff");
        pal.bg_deep = hex("#e8f1fc");
        pal.layer1 = white.alpha(0.72);
        pal.layer2 = white.alpha(0.78);
        pal.layer3 = hex("#eaf3ff").alpha(0.86);
        pal.text = hex("#0b1b2b");
        pal.muted = hex("#4f6275");
        pal.faint = hex("#6b7f95");
        pal.accent = accent;
        pal.accent_hover = hex("#0284c7");
        pal.icon = accent;
        pal.icon_muted = hex("#4f6275");
        pal.icon_faint = hex("#6b7f95");
        pal.border = white.alpha(0.80);
        pal.border_muted = white.alpha(0.50);
        pal.q.border_strong = accent.alpha(0.45);
        pal.hover = accent.alpha(0.10);
        pal.pressed = accent.alpha(0.16);
        pal.row_active = accent.alpha(0.22);
        pal.frost = white.alpha(0.70);
        pal.search_bg = white.alpha(0.78);
        pal.inline_code_bg = hex("#eaf3ff").alpha(0.86);
        pal.code_bg = hex("#eaf3ff");
        pal.bg_accent = accent;
        pal.interactive = accent;
        pal.selection = accent.alpha(0.30);
        pal.timeline_selection = accent.alpha(0.20);
        pal.on_fill = white;
        pal.switch_thumb = accent;
        pal.q.focus = accent;
        pal.q.selected = accent.alpha(0.18);
        pal.q.submit = accent;
        pal.q.submit_text = white;
        pal.ring = accent.alpha(0.35);
    }
}

fn material_you(pal: &mut Pal) {
    let transparent = Color::TRANSPARENT;
    if pal.dark {
        let accent = hex("#d0bcff");
        let on = hex("#e8def8");
        pal.bg_base = hex("#141218");
        pal.bg_deep = hex("#1d1b20");
        pal.layer1 = hex("#211f26");
        pal.layer2 = hex("#211f26");
        pal.layer3 = hex("#2b2930");
        pal.text = on;
        pal.muted = hex("#cac4d0");
        pal.faint = hex("#938f99");
        pal.accent = accent;
        pal.accent_hover = hex("#eaddff");
        pal.icon = accent;
        pal.icon_muted = hex("#cac4d0");
        pal.icon_faint = hex("#938f99");
        pal.border = transparent;
        pal.border_muted = hex("#49454f").alpha(0.35);
        pal.q.border_strong = hex("#49454f");
        pal.hover = accent.alpha(0.12);
        pal.pressed = accent.alpha(0.20);
        pal.row_active = hex("#4a4458");
        pal.frost = hex("#1d1b20");
        pal.search_bg = hex("#211f26");
        pal.inline_code_bg = hex("#2b2930");
        pal.code_bg = hex("#2b2930");
        pal.bg_accent = hex("#4a4458");
        pal.interactive = accent;
        pal.on_fill = hex("#1d1b20");
        pal.switch_thumb = accent;
        pal.selection = accent.alpha(0.35);
        pal.timeline_selection = accent.alpha(0.25);
        pal.q.focus = accent;
        pal.q.selected = hex("#4a4458");
        pal.q.submit = accent;
        pal.q.submit_text = hex("#1d1b20");
        pal.ring = hex("#49454f");
    } else {
        let accent = hex("#6750a4");
        pal.bg_base = hex("#fef7ff");
        pal.bg_deep = hex("#f3edf7");
        pal.layer1 = hex("#f7f2fa");
        pal.layer2 = hex("#f7f2fa");
        pal.layer3 = hex("#ece6f0");
        pal.text = hex("#1d1b20");
        pal.muted = hex("#49454f");
        pal.faint = hex("#625b71");
        pal.accent = accent;
        pal.accent_hover = hex("#4f378b");
        pal.icon = accent;
        pal.icon_muted = hex("#49454f");
        pal.icon_faint = hex("#625b71");
        pal.border = transparent;
        pal.border_muted = hex("#79747e").alpha(0.35);
        pal.q.border_strong = hex("#79747e");
        pal.hover = accent.alpha(0.10);
        pal.pressed = accent.alpha(0.16);
        pal.row_active = hex("#e8def8");
        pal.frost = hex("#f3edf7");
        pal.search_bg = hex("#f7f2fa");
        pal.inline_code_bg = hex("#ece6f0");
        pal.code_bg = hex("#ece6f0");
        pal.bg_accent = hex("#e8def8");
        pal.interactive = accent;
        pal.on_fill = Color::WHITE;
        pal.switch_thumb = accent;
        pal.selection = accent.alpha(0.25);
        pal.timeline_selection = accent.alpha(0.18);
        pal.q.focus = accent;
        pal.q.selected = hex("#e8def8");
        pal.q.submit = accent;
        pal.q.submit_text = Color::WHITE;
        pal.ring = hex("#79747e");
    }
}
