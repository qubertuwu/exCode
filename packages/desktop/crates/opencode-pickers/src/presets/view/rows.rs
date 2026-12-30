//! Rendering and memoization of individual preset options.

use std::any::TypeId;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use opencode_kit::model::effort_label;
use opencode_search::case_fold::{contains_fold, lower_query};
use opencode_ui::palette::Pal;
use opencode_ui::virtual_key::{with_prefixed_key, with_u64_key};
use rune::{Color, El, PointerEvent, Span, TextStyle, Tx, col, el, icon, rich, row, text};
use rustc_hash::FxHasher;

use super::{ROW_TEXT, keys_label, maker_icon, mod_label, offer_name, offer_tag, speed_mark};
use crate::presets::actions::{choose_row, toggle_favorite_row};
use crate::presets::details;
use crate::presets::reorder::{self, Placement, ROW_H};
use crate::presets::state::{Row, RowKind};
use crate::presets::{
    Offer, STAR, STAR_FILLED, Speed, bolts_of, dated_offer_label, short_offer_label,
};
use crate::{PickerHost, Pickers};

const KEY_SLOT: TextStyle = TextStyle::new(11.0, 530.0).lh(14.0).features("\"tnum\"");

struct PresetRowData<'a> {
    r: &'a Row<'a>,
    number: Option<usize>,
    host: Option<&'a str>,
    is_active: bool,
    is_cur: bool,
    drag: Option<(usize, Placement)>,
    offered: &'a [Speed],
    offer: Option<&'a Offer>,
}

#[inline(never)]
fn preset_row_hash(
    type_id: TypeId,
    p: &Pal,
    pk: &Pickers,
    d: &PresetRowData<'_>,
    query: &str,
) -> (Option<Range<usize>>, u64) {
    let mark = name_match_range(offer_name(&d.r.model.name, d.offer), query);
    let kind_tag = match d.r.kind {
        RowKind::Preset(i) => (1u8, i),
        RowKind::Model => (0u8, 0),
    };
    let mut h = FxHasher::default();
    (type_id, p.theme, p.generation, p.dark, p.forced, p.readable).hash(&mut h);
    (
        opencode_i18n::locale().id(),
        opencode_i18n::direction() as u8,
    )
        .hash(&mut h);
    (
        d.r.id.as_str(),
        kind_tag,
        d.r.model.key.as_ref(),
        d.r.model.name.as_ref(),
        pk.catalog.models.family(&d.r.model.key),
    )
        .hash(&mut h);
    (
        &d.r.preset,
        d.number,
        d.host,
        opencode_ui::style::hover_none(),
        d.is_active,
        d.is_cur,
    )
        .hash(&mut h);
    d.drag
        .map(|(index, placement)| {
            (
                index,
                std::mem::discriminant(&placement),
                placement.offset().to_bits(),
            )
        })
        .hash(&mut h);
    (
        mark.as_ref().map(|m| (m.start, m.end)),
        d.offer
            .map(|o| (o.free, o.off.to_bits(), o.until.as_deref())),
        d.offered.len(),
    )
        .hash(&mut h);
    d.r.preset
        .speed
        .as_deref()
        .map(|sp| bolts_of(sp, d.offered))
        .hash(&mut h);
    for sp in d.offered {
        (sp.id.as_str(), sp.faster, sp.factor.map(f64::to_bits)).hash(&mut h);
    }
    (mark, h.finish())
}

struct PresetRowHooks<'a> {
    wire_star: &'a dyn Fn(El, String) -> El,
    wire_grip: &'a dyn Fn(El, usize) -> El,
    wire_row: &'a dyn Fn(El, String) -> El,
}

#[inline(never)]
fn preset_row_inner(
    p: &Pal,
    pk: &Pickers,
    d: &PresetRowData<'_>,
    mark: Option<Range<usize>>,
    hooks: &PresetRowHooks<'_>,
) -> El {
    let is_preset = matches!(d.r.kind, RowKind::Preset(_));
    let name_el = matched_name(p, offer_name(&d.r.model.name, d.offer), mark);
    // Keep the effort and speed beside the name, as in the composer. The provider gets
    // only the space left after these and the fixed-width action slot (preset-menu.css).
    let name_group = row()
        .key("preset-name")
        .gap(6.0)
        .center_y()
        .grow(1.0)
        .min_w(0.0)
        .shrink()
        .child(name_el);
    let m3 = opencode_ui::excode_style::is_material_you();
    let mut meta = row().key("preset-meta").gap(6.0).center_y().shrink();
    if let Some(variant) = d.r.preset.variant.as_deref() {
        let eff = effort_label(variant);
        meta = meta.child(
            row().key("effort-badge").h(if m3 { 20.0 } else { 18.0 }).px(if m3 { 8.0 } else { 6.0 }).py(2.0).radius(opencode_ui::excode_style::radius::PILL)
                .fill(if m3 { p.layer3 } else { p.layer2 })
                .border(if m3 { 0.0 } else { 0.5 }, if m3 { Color::TRANSPARENT } else { p.border })
                .center()
                .child(text(eff).font(TextStyle::new(10.5, 530.0).lh(14.0)).color(if m3 { p.text } else { p.muted })),
        );
    }
    if let Some(sp) = d.r.preset.speed.as_deref() {
        meta = meta.child(
            row().key("speed-badge").h(if m3 { 20.0 } else { 18.0 }).px(if m3 { 8.0 } else { 6.0 }).py(2.0).radius(opencode_ui::excode_style::radius::PILL)
                .fill(if m3 { p.layer3 } else { p.layer2 })
                .border(if m3 { 0.0 } else { 0.5 }, if m3 { Color::TRANSPARENT } else { p.border })
                .center().child(speed_mark(p, sp, d.offered)),
        );
    }
    if let Some(host) = d.host {
        // Keep short providers at their natural width so the discount follows immediately.
        // When space runs out, ellipsize the provider before the name.
        meta = meta.child(
            row().key("preset-host-badge").h(18.0).px(6.0).py(2.0)
                .radius(opencode_ui::excode_style::radius::PILL)
                .fill(p.layer2).border(0.5, p.border).shrink().max_w(140.0).center()
                .help(host.to_owned())
                .child(
                    text(format!("·  {host}"))
                        .key("preset-host")
                        .font(TextStyle::new(10.5, 530.0).lh(14.0))
                        .color(p.muted)
                        .truncate()
                        .shrink()
                        .min_w(0.0)
                        .help_when_truncated(host)
                        .help_above(),
                ),
        );
    }
    if let Some(offer) = d.offer {
        let mut tag = offer_tag(p, short_offer_label(offer));
        if let Some(date) = dated_offer_label(offer) {
            tag = tag.help(date).help_above();
        }
        meta = meta.child(tag);
    }

    let fav_label = if is_preset {
        opencode_i18n::t!("model.presets.unfavorite")
    } else {
        opencode_i18n::t!("model.presets.favorite")
    };
    let star_glyph = if is_preset { &STAR_FILLED } else { &STAR };
    let star_color = if is_preset {
        p.icon_muted
    } else {
        p.icon_faint
    };
    let star_btn = (hooks.wire_star)(
        el().key("preset-star")
            .role("button")
            .label_static(fav_label)
            .help(fav_label)
            .help_above()
            .checked(is_preset)
            .tab_index(-1)
            .preserve_focus_on_press(true)
            .size(22.0, 22.0)
            .radius(opencode_ui::excode_style::radius::PILL)
            .center()
            .hover(p.hover)
            .child(icon(star_glyph, 14.0).color(star_color)),
        d.r.id.clone(),
    );
    // Numbers replace the hover actions in a fixed end slot. Never trade the maker
    // icon for a shortcut or grip: it identifies every model, even during a drag.
    let mut actions = row().key("preset-actions").size(44.0, ROW_H).center_y().justify_end();
    if let Some(number) = d.number {
        actions = actions.child(
            text(keys_label(&[mod_label(), &number.to_string()])).font(KEY_SLOT).color(p.text),
        );
    } else {
        if d.drag.is_some() {
            let dot = || el().size(2.0, 2.0).radius(1.0).fill(p.icon_muted);
            let column = || col().gap(2.0).child(dot()).child(dot()).child(dot());
            actions = actions.child(
                row().size(22.0, ROW_H).center().gap(2.0).child(column()).child(column()),
            );
        }
        actions = actions.child(star_btn);
        if !opencode_ui::style::hover_none() && !matches!(d.drag, Some((_, Placement::Lifted(_)))) {
            actions = actions.group_opacity(0.0, 1.0);
        }
    }

    let glass = opencode_ui::excode_style::is_liquid_glass();
    let mut line = row()
        .w_full()
        .h(ROW_H)
        .pl(8.0)
        .pr(12.0)
        .gap(8.0)
        .center_y()
        .radius(if glass { opencode_ui::excode_style::radius::PILL } else { opencode_ui::excode_style::radius::ROW })
        .fill(if d.is_active && !glass {
            p.pressed
        } else {
            Color::TRANSPARENT
        })
        .child(maker_icon(p, pk, d.r.model))
        .child(name_group)
        .child(meta)
        .child(actions);
    if !glass && !d.is_active && !matches!(d.drag, Some((_, Placement::Lifted(_)))) {
        line = if d.drag.is_some() {
            line.group_fill(p.hover)
        } else {
            line.hover(p.hover)
        };
    }
    if let Some((index, placement)) = d.drag {
        // Only the grip captures a drag. The rest of the row still pans on touch and clicks
        // normally. Keep its hit area in the stationary slot so local travel includes scrolling.
        let handle = (hooks.wire_grip)(
            with_u64_key("preset-grip-", index as u64, |k| el().key(k))
                .size(22.0, ROW_H)
                .pin(None, Some(0.0), Some(27.0), None)
                .preserve_focus_on_press(true),
            index,
        );
        let mut slot = row().w_full().h(ROW_H);
        if matches!(placement, Placement::Lifted(_)) {
            slot = slot.raise();
            // The normal pressed fill is translucent; keep passing labels behind the row.
            line = line.fill(p.layer3).box_shadow(Pal::ring_in(p.border));
        }
        line = slot
            .child(
                line.absolute(0.0, 0.0)
                    .offset(0.0, placement.offset())
                    .offset_motion(rune::Anim::INSTANT),
            )
            .children(d.number.is_none().then_some(handle));
    }
    let wired = (hooks.wire_row)(
        line.role("option")
            .hover_group()
            .checked(d.is_cur)
            .preserve_focus_on_press(true),
        d.r.id.clone(),
    );
    if glass {
        opencode_ui::excode_fx::glass_glide_item("model-presets-hover", wired)
    } else {
        wired
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn memo_preset_row<S: PickerHost>(
    p: &Pal,
    pk: &Pickers,
    r: &Row<'_>,
    number: Option<usize>,
    host: Option<&str>,
    is_active: bool,
    is_cur: bool,
    query: &str,
    drag: Option<(usize, Placement)>,
    offered: &[Speed],
    offer: Option<&Offer>,
) -> El {
    let data = PresetRowData {
        r,
        number,
        host,
        is_active,
        is_cur,
        drag,
        offered,
        offer,
    };
    let (mark, hash) = preset_row_hash(TypeId::of::<S>(), p, pk, &data, query);
    // `rune::memo` assigns its ID as the root element's key, preserving `model-presets-row-*` lookups.
    with_prefixed_key("model-presets-row-", r.id.as_str(), |key| {
        rune::memo(key, hash, || {
            let wire_star = |btn: El, star_id: String| {
                btn.on_press(move |s: &mut S, tx: &mut Tx| {
                    tx.instant();
                    toggle_favorite_row(s, &star_id, tx);
                })
            };
            let wire_grip = |handle: El, index: usize| {
                handle.on_drag(move |s: &mut S, d, tx| reorder::pointer(s, index, d, tx))
            };
            let wire_row = |line: El, row_id: String| {
                let pointed = Rc::<str>::from(row_id.as_str());
                let left = Rc::clone(&pointed);
                line.on_press(move |s: &mut S, tx: &mut Tx| {
                    tx.instant();
                    choose_row(s, &row_id, tx);
                })
                .on_pointer_move_local(move |s: &mut S, at: PointerEvent, tx: &mut Tx| {
                    details::row_pointed(s, &pointed, [at.window_x, at.window_y], tx);
                })
                .on_hover_change(move |s: &mut S, inside, tx: &mut Tx| {
                    if inside {
                        tx.live_only();
                    } else {
                        details::row_left(s, &left, tx);
                    }
                })
            };
            preset_row_inner(
                p,
                pk,
                &data,
                mark,
                &PresetRowHooks {
                    wire_star: &wire_star,
                    wire_grip: &wire_grip,
                    wire_row: &wire_row,
                },
            )
        })
    })
}

/// First case-insensitive match of `query` in `name`, using a zero-alloc ASCII byte scan
/// (matching `dialog::search_match`) before falling back to Unicode lowercasing.
fn name_match_range(name: &str, query: &str) -> Option<Range<usize>> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    if name.is_ascii() && q.is_ascii() {
        let (hay, needle) = (name.as_bytes(), q.as_bytes());
        return hay
            .windows(needle.len())
            .position(|w| w.eq_ignore_ascii_case(needle))
            .map(|at| at..at + needle.len());
    }
    let lower_q = lower_query(q);
    let lower_q: &str = &lower_q;
    // Skip `name.to_lowercase()` allocation on unmatched rows while preserving exact byte
    // offsets and `is_char_boundary` checks (including `İ`, `K`, and contextual `Σ`) on hits.
    if !contains_fold(name, lower_q) {
        return None;
    }
    let lower_name = name.to_lowercase();
    if lower_name.len() != name.len() {
        return None;
    }
    let at = lower_name.find(lower_q)?;
    let end = at + lower_q.len();
    (end <= name.len() && name.is_char_boundary(at) && name.is_char_boundary(end))
        .then_some(at..end)
}

fn matched_name(p: &Pal, name: &str, mark: Option<Range<usize>>) -> El {
    let label = if let Some(r) = mark {
        rich(name.to_owned(), vec![Span::new(r.start, r.end).weight(530.0)])
    } else {
        text(name.to_owned())
    };
    label
        .font(ROW_TEXT)
        .color(p.text)
        .shrink()
        .min_w(0.0)
        .truncate()
        .help_when_truncated(name)
        .help_above()
}
