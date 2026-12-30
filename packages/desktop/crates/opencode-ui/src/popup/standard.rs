//! `menu-v2`'s standard look (`appearance="standard"`, `menu.css`), as Desktop's app menu takes
//! it (`windows-menu.tsx`, `.desktop-app-menu`): a 4 pt padding inside a one-pixel ring, the v1
//! raised surface and `shadow-md`, 6 pt corners, rows 4 pt by 8 pt around a 13 pt label on 19.5 in
//! `text-strong`, lit in `surface-raised-base-hover`, a shortcut or a submenu's chevron at the
//! end, and one-pixel rules 4 pt above and below.

use rune::{El, Icon, Shadow, TextStyle, Tx, col, el, icon, row, text};
use crate::palette::{Elevate as _, Pal};
use crate::virtual_key::format_index_key;

use super::keys::key;
use super::menu::{Entry, Menu, row_key};
use super::state::{choose, choose_sub, hover_row, moved, open_sub};
use super::view::takes_focus;
use super::{PopupHost, SubOpen};

const PAD: f32 = 4.0;
const ROW_X: f32 = 8.0;
const GLASS_PAD: f32 = 6.0;
const GLASS_RADIUS: f32 = 18.0;
const GLASS_ROW_X: f32 = 10.0;
const ROW_H: f32 = 4.0 + 19.5 + 4.0;
const GAP: f32 = 8.0;
/// A submenu's narrowest (`min-width: 8rem`).
const SUB_MIN_W: f32 = 128.0;
const LABEL: TextStyle = TextStyle::new(13.0, 530.0).lh(19.5);

/// `menu-v2-item-chevron`.
static CHEVRON: Icon = Icon {
    name: "menu-v2-chevron",
    view: 16.0,
    body: r#"<path d="M6 4L10 8L6 12V4Z" fill="currentColor"/>"#,
};

/// The menu, row `active` lit, and the row whose submenu `sub` is open.
pub(super) fn root<S: PopupHost + 'static>(p: &Pal, menu: &Menu, active: Option<usize>, sub: Option<SubOpen>, hair: f32) -> El {
    let glass = is_glass();
    let pad = surface_pad(hair);
    let mut y = pad;
    let mut lit_y: Option<f32> = None;
    let mut rows = Vec::with_capacity(menu.entries.len() + 1);
    for (n, entry) in menu.entries.iter().enumerate() {
        // `packages/ui/src/navigation/menu/menu.css`: an expanded trigger stays lit only when no
        // other item in the menu is highlighted.
        let lit = active == Some(n) || (active.is_none() && sub.is_some_and(|o| o.at == n));
        let row_el = match entry {
            Entry::Item(i) => {
                if lit && i.enabled {
                    lit_y = Some(y);
                }
                y += ROW_H;
                item(p, &row_key(&i.id), &i.title, &i.keycaps, i.enabled, lit)
                    .on_hover_change(move |s: &mut S, inside, tx: &mut Tx| hover_row(s, 0, n, inside, tx))
                    .on_press(move |s: &mut S, tx: &mut Tx| choose(s, n, tx))
            }
            Entry::Sub(sub) if sub.enabled => {
                if lit {
                    lit_y = Some(y);
                }
                y += ROW_H;
                item(p, &row_key(&sub.id), &sub.title, &[], true, lit)
                    .child(icon(&CHEVRON, 16.0).key("chevron").color(p.standard.icon).mirror_in_rtl())
                    .on_hover_change(move |s: &mut S, inside, tx: &mut Tx| hover_row(s, 0, n, inside, tx))
                    .on_press(move |s: &mut S, tx: &mut Tx| open_sub(s, n, false, tx))
            }
            Entry::Sub(sub) => {
                y += ROW_H;
                item(p, &row_key(&sub.id), &sub.title, &[], false, false)
                    .child(icon(&CHEVRON, 16.0).key("chevron").color(p.standard.icon).mirror_in_rtl())
            }
            Entry::Separator => {
                y += 1.0 + 2.0 * if glass { GLASS_PAD } else { PAD };
                rule(p, n, hair)
            }
            Entry::Group(title) => {
                y += ROW_H;
                heading(p, n, title)
            }
        };
        rows.push(row_el);
    }
    if glass {
        if let Some(ly) = lit_y {
            rows.insert(0, crate::excode_fx::glass_glide_slot("popup-root", ly, ROW_H, GLASS_PAD, p.dark));
        } else {
            crate::excode_fx::glass_glide_slot_reset("popup-root");
        }
    }
    // It holds focus and takes the keys from there, as Kobalte's menus do (`menu-v2-content`).
    surface::<S>(p, "popup-menu", menu, hair)
        .w(menu.min_w)
        .on_pointer_move_local(|s: &mut S, e: rune::PointerEvent, tx: &mut Tx| moved(s, [e.window_x, e.window_y], tx))
        .focusable(true)
        .tab_index(-1)
        .no_focus_ring()
        .on_key(|s: &mut S, ev, tx: &mut Tx| key(s, ev, tx))
        .children(rows)
}

/// A submenu, row `active` lit.
pub(super) fn sub<S: PopupHost + 'static>(p: &Pal, menu: &Menu, active: Option<usize>, hair: f32) -> El {
    let glass = is_glass();
    let pad = surface_pad(hair);
    let mut y = pad;
    let mut lit_y: Option<f32> = None;
    let mut rows = Vec::with_capacity(menu.entries.len() + 1);
    for (m, entry) in menu.entries.iter().enumerate() {
        let row_el = match entry {
            Entry::Item(i) => {
                let lit = active == Some(m);
                if lit && i.enabled {
                    lit_y = Some(y);
                }
                y += ROW_H;
                item(p, &row_key(&i.id), &i.title, &i.keycaps, i.enabled, lit)
                    .on_hover_change(move |s: &mut S, inside, tx: &mut Tx| hover_row(s, 1, m, inside, tx))
                    .on_press(move |s: &mut S, tx: &mut Tx| choose_sub(s, m, tx))
            }
            Entry::Separator => {
                y += 1.0 + 2.0 * if glass { GLASS_PAD } else { PAD };
                rule(p, m, hair)
            }
            Entry::Group(title) => {
                y += ROW_H;
                heading(p, m, title)
            }
            // One level deep, as Desktop's app menu is.
            Entry::Sub(_) => el(),
        };
        rows.push(row_el);
    }
    if glass {
        if let Some(ly) = lit_y {
            rows.insert(0, crate::excode_fx::glass_glide_slot("popup-sub", ly, ROW_H, GLASS_PAD, p.dark));
        } else {
            crate::excode_fx::glass_glide_slot_reset("popup-sub");
        }
    }
    let w = (2.0 * surface_pad(hair) + menu.entries.iter().map(row_w).fold(0.0, f32::max)).max(SUB_MIN_W);
    surface::<S>(p, "popup-submenu", menu, hair).w(w).on_pointer_move_local(|s: &mut S, e: rune::PointerEvent, tx: &mut Tx| moved(s, [e.window_x, e.window_y], tx)).children(rows)
}

/// A row's width with nothing to squeeze it: its label, its shortcut 8 pt after, and its padding.
/// A submenu takes its widest (`width: max-content`).
fn row_w(entry: &Entry) -> f32 {
    let w = |s: &str, style| rune::text::measure(s, &[], style, None).0;
    2.0 * item_pad()
        + match entry {
            Entry::Item(i) => w(&i.title, LABEL) + if i.keycaps.is_empty() { 0.0 } else { GAP + crate::keycap::chord_width(&i.keycaps, crate::keycap::Size::Md) },
            Entry::Group(title) => w(title, LABEL),
            Entry::Sub(sub) => w(&sub.title, LABEL) + GAP + 16.0,
            Entry::Separator => 0.0,
        }
}

#[inline]
fn surface<S: 'static>(p: &Pal, key: &str, menu: &Menu, hair: f32) -> El {
    surface_shell(p, key, menu, hair).on_press(|_: &mut S| {})
}

fn is_glass() -> bool {
    crate::excode_style::is_liquid_glass()
}

fn surface_pad(hair: f32) -> f32 {
    if is_glass() { GLASS_PAD } else { PAD + hair }
}

fn item_pad() -> f32 {
    if is_glass() { GLASS_ROW_X } else { ROW_X }
}

#[inline(never)]
fn surface_shell(p: &Pal, key: &str, menu: &Menu, hair: f32) -> El {
    let anim = crate::excode_style::animations_enabled();
    if is_glass() {
        let tr = if anim {
            let anchor = rune::Vec2::new(0.5, 0.0);
            let open = rune::Transition::scale_anchor(0.24, anchor)
                .combined(rune::Transition::offset(0.0, -8.0))
                .combined(rune::Transition::opacity());
            let close = rune::Transition::scale_anchor(0.24, anchor)
                .combined(rune::Transition::offset(0.0, -6.0))
                .combined(rune::Transition::opacity());
            rune::Transition::asymmetric(open, close).springs(rune::SpringPair::new(
                rune::Spring::new(0.42, 0.34),
                rune::Spring::new(0.24, 0.14),
            ))
        } else {
            rune::Transition::none()
        };
        let surface = col()
            .key(key.to_owned())
            .role("menu")
            .label(menu.label.clone())
            .padding(GLASS_PAD)
            .radius(GLASS_RADIUS)
            .transition(tr)
            .motion(rune::Spring::NONE)
            .instant_changes();
        return crate::excode_fx::glass_popover_surface(surface, GLASS_RADIUS, p.dark);
    }
    let radius = crate::style::popup_radius();
    if crate::excode_style::is_material_you() {
        let tr = if anim {
            let anchor = rune::Vec2::new(0.5, 0.0);
            let open = rune::Transition::scale_anchor(0.84, anchor)
                .combined(rune::Transition::offset(0.0, -8.0))
                .combined(rune::Transition::opacity());
            let close = rune::Transition::scale_anchor(0.88, anchor)
                .combined(rune::Transition::offset(0.0, -6.0))
                .combined(rune::Transition::opacity());
            rune::Transition::asymmetric(open, close).springs(rune::SpringPair::new(
                rune::Spring::new(0.26, 0.18),
                rune::Spring::new(0.18, 0.0),
            ))
        } else {
            rune::Transition::none()
        };
        return col()
            .key(key.to_owned())
            .role("menu")
            .label(menu.label.clone())
            .padding(PAD)
            .radius(radius)
            .fill(p.layer3)
            .elevate(p.floating)
            .transition(tr)
            .motion(rune::Spring::NONE)
            .instant_changes();
    }
    let shadow = |y, blur, spread, light, dark| Shadow {
        y,
        blur,
        spread,
        color: rune::Color::BLACK.alpha(if p.dark { dark } else { light }),
        ..Shadow::default()
    };
    col()
        .key(key.to_owned())
        .role("menu")
        .label(menu.label.clone())
        .padding(PAD + hair)
        .radius(radius)
        .border(hair, p.border_muted)
        // Desktop clips its background to the padding box. The translucent stroke sees
        // the surface under the menu, not another layer of the menu's own opaque fill.
        .child(el().pin(Some(hair), Some(hair), Some(hair), Some(hair)).radius((radius - hair).max(0.0)).fill(p.standard.surface))
        // `shadow-md`.
        .box_shadow(shadow(6.0, 12.0, -2.0, 0.075, 0.1))
        .box_shadow(shadow(4.0, 8.0, -2.0, 0.075, 0.15))
        .box_shadow(shadow(1.0, 2.0, 0.0, 0.1, 0.15))
        .transition(rune::Transition::none())
        .motion(rune::Spring::NONE)
        .instant_changes()
}

/// A row: its label, and a shortcut at its end. A disabled one is faint and neither lights nor
/// picks.
fn item(p: &Pal, key: &str, title: &str, keycaps: &[String], enabled: bool, lit: bool) -> El {
    let tone = if !enabled {
        crate::keycap::Tone::Quiet
    } else if lit {
        crate::keycap::Tone::Selected
    } else {
        crate::keycap::Tone::Row
    };
    let r = row()
        .key(key.to_owned())
        .role("menuitem")
        .label(title.to_owned())
        .h(ROW_H)
        .px(item_pad())
        .gap(GAP)
        .center_y()
        .radius(if is_glass() { crate::excode_style::radius::PILL } else { crate::style::row_radius() })
        .fill(if lit && enabled && !is_glass() { p.standard.hover } else { rune::Color::TRANSPARENT })
        .child(text(title.to_owned()).key("label").font(LABEL).color(if enabled { p.standard.text } else { p.standard.weak }).grow(1.0))
        .children((!keycaps.is_empty()).then(|| crate::keycap::chord(p, keycaps, crate::keycap::Size::Md, tone).key("shortcut")));
    if enabled { takes_focus(r) } else { r.disabled(true) }
}

/// A group's title.
fn heading(p: &Pal, n: usize, title: &str) -> El {
    let mut key_buf = [0u8; 32];
    let key = format_index_key(b"popup-heading-", n, &mut key_buf);
    row()
        .key(key)
        .h(ROW_H)
        .px(item_pad())
        .center_y()
        .child(text(title.to_owned()).font(LABEL).color(p.standard.weak))
}

/// A one-pixel rule across the whole surface, 4 pt above and below.
fn rule(p: &Pal, n: usize, hair: f32) -> El {
    let mut key_buf = [0u8; 32];
    let key = format_index_key(b"popup-sep-", n, &mut key_buf);
    let pad = if is_glass() { GLASS_PAD } else { PAD };
    col().key(key).h(1.0).my(pad).mx(-pad).child(el().w_full().h(hair).fill(p.border_muted))
}
