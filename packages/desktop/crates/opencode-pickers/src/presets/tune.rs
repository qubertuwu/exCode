//! Effort & speed tuning bar and speed submenu for the preset menu
//! (`packages/app/src/providers/models/preset-menu.tsx`, `opencode#69456`).

use std::cell::Cell;
use std::rc::Rc;

use opencode_kit::model::effort_label;
use opencode_ui::palette::{Elevate as _, Pal};
use rune::{
    Align, Color, Drag, El, Live, Phase, Side, Spring, TextStyle, Transition, Tx, col, el, icon,
    row, spacer, text,
};
use rune_theme_opencode::icons as ic;

use super::actions::{flip_speed, open_speeds, set_effort, set_speed};
use super::state::{Row, row_offer};
use super::view::{
    HEADING, ROW_TEXT, SMALL, SMALL_MED, alt_label, offer_tag, speed_icon,
};
use super::{
    Speed, bolts_of, effort_scale, format_factor, ordered_speeds, short_effort_label,
    speed_description, speed_name,
};
use crate::{PickerHost, Pickers};

const SPEED_MENU_W: f32 = 320.0;
const COMPACT_W: f32 = 194.0;
const SPEED_GAP: f32 = 7.0;
const MARGIN: f32 = 8.0;
/// A level's side padding, in letters of its name, when the levels share their track by length.
const LEVEL_PAD_CHARS: f32 = 3.0;
const FOOTNOTE: TextStyle = TextStyle::new(11.0, 440.0).lh(14.0);

/// Persistent live animation state for the OriginOS / iOS 26 draggable Liquid Glass effort pill.
struct EffortDragState {
    track_rect: Live<[f32; 4]>,
    rest_rect: Live<[f32; 4]>,
    rest_opacity: Live<f32>,
    drag_rect: Live<[f32; 4]>,
    drag_opacity: Live<f32>,
    dragging: Cell<bool>,
    drag_moved: Cell<bool>,
    primed: Cell<bool>,
    last_idx: Cell<usize>,
    last_len: Cell<usize>,
}

impl EffortDragState {
    fn new() -> Self {
        Self {
            track_rect: Live::new([0.0; 4]),
            rest_rect: Live::new([3.0, 3.0, 64.0, 28.0]),
            rest_opacity: Live::new(1.0),
            drag_rect: Live::new([3.0, 3.0, 64.0, 28.0]),
            drag_opacity: Live::new(0.0),
            dragging: Cell::new(false),
            drag_moved: Cell::new(false),
            primed: Cell::new(false),
            last_idx: Cell::new(0),
            last_len: Cell::new(0),
        }
    }
}

fn effort_drag_state() -> Rc<EffortDragState> {
    thread_local! {
        static STATE: Rc<EffortDragState> = Rc::new(EffortDragState::new());
    }
    STATE.with(Rc::clone)
}

/// Computes exact `(x, width)` of each segment inside the `model-presets-levels` pill track.
fn segment_metrics(weights: &[f32], track_w: f32) -> Vec<(f32, f32)> {
    const PAD: f32 = 3.0;
    const GAP: f32 = 2.0;
    let n = weights.len();
    if n == 0 {
        return Vec::new();
    }
    let total_w: f32 = weights.iter().sum::<f32>().max(1.0);
    let inner_w = (track_w - PAD * 2.0 - GAP * (n.saturating_sub(1) as f32)).max(1.0);
    let mut out = Vec::with_capacity(n);
    let mut x = PAD;
    for &wt in weights {
        let w = inner_w * (wt / total_w);
        out.push((x, w));
        x += w + GAP;
    }
    out
}

fn segment_index_at(segs: &[(f32, f32)], x: f32) -> usize {
    if segs.is_empty() {
        return 0;
    }
    for (i, &(sx, sw)) in segs.iter().enumerate() {
        if x < sx + sw + 1.0 {
            return i;
        }
    }
    segs.len() - 1
}

#[inline(never)]
fn level_button_face(p: &Pal, level: &str, on: bool, crowded: bool) -> El {
    let m3 = opencode_ui::excode_style::is_material_you();
    let glass = opencode_ui::excode_style::is_liquid_glass();
    let label = short_effort_label(level, crowded);
    let tip = effort_label(level);
    let key_name = format!("preset-level-{level}");
    let active_fill = if m3 { p.row_active } else { p.layer2 };
    let active_ink = if m3 { p.on_secondary_container } else { p.text };
    let btn = row()
        .key(key_name)
        .role("button")
        .label(tip.clone())
        .help(tip)
        .help_above()
        .checked(on)
        .tab_index(-1)
        .preserve_focus_on_press(true)
        // Desktop's levels are `flex: 1 1 auto`: "a longer name takes the room a shorter one
        // doesn't need" (`preset-menu.css`). Rune's grow has no content basis, so each level
        // takes a share by the length of its name; equal shares cut "Medium" short beside a
        // speed chip while "Low" and "Max" had room to spare.
        .grow(label.chars().count() as f32 + LEVEL_PAD_CHARS)
        .min_w(0.0)
        .h(if m3 || glass { 28.0 } else { 24.0 })
        .px(8.0)
        .radius(opencode_ui::excode_style::radius::PILL)
        .center()
        .fill(if on && !glass { active_fill } else { Color::TRANSPARENT })
        .child(
            text(label)
                .font(if on { SMALL_MED } else { SMALL })
                .color(if on { active_ink } else { p.muted })
                .truncate()
                .shrink()
                .min_w(0.0),
        );
    if glass {
        // In Liquid Glass mode, the parent pill track owns both click and press-and-drag gestures
        // so the magnifying glass droplet slides seamlessly across all segments without interruption.
        return btn.inert();
    }
    let btn = if !on { btn.hover(p.hover) } else { btn };
    opencode_ui::excode_fx::interactive_pill(btn)
}

#[inline(never)]
fn tune_bar_frame(p: &Pal, level_track: Option<El>, speed: Option<El>) -> El {
    let m3 = opencode_ui::excode_style::is_material_you();
    let glass = opencode_ui::excode_style::is_liquid_glass();
    col()
        .key("model-presets-tune-wrap")
        .w_full()
        .child(rune::hairline(p.border_muted).w_full())
        .child(
            row()
                .key("model-presets-tune")
                .w_full()
                .px(if m3 || glass { 12.0 } else { 8.0 })
                .py(if m3 || glass { 10.0 } else { 8.0 })
                .gap(6.0)
                .center_y()
                .child(level_track.unwrap_or_else(spacer))
                .children(speed),
        )
}

pub(super) fn tune_bar<S: PickerHost>(s: &S, p: &Pal, row_item: &Row<'_>, offered: &[Speed], menu_w: f32) -> El {
    let m3 = opencode_ui::excode_style::is_material_you();
    let glass = opencode_ui::excode_style::is_liquid_glass();
    let levels = effort_scale(row_item.model.effort_levels());
    let crowded = levels.len() > 6 || (menu_w < 350.0 && levels.len() > 4);
    let speed = speed_button::<S>(s, p, row_item.preset.speed.as_deref(), offered);

    let level_track = if levels.is_empty() {
        None
    } else if glass {
        let state = effort_drag_state();
        let weights: Vec<f32> = levels
            .iter()
            .map(|lvl| short_effort_label(lvl, crowded).chars().count() as f32 + LEVEL_PAD_CHARS)
            .collect();
        let active_idx = levels
            .iter()
            .position(|lvl| row_item.preset.variant.as_deref() == Some(lvl.as_str()))
            .unwrap_or(0);
        let est_w = (menu_w - 24.0 - if speed.is_some() { 64.0 } else { 0.0 }).max(120.0);
        let drawn_w = state.track_rect.get()[2];
        let track_w = rune::memo::layout_size("model-presets-levels")
            .map(|sz| sz[0])
            .filter(|&w| w > 1.0)
            .or_else(|| (drawn_w > 1.0).then_some(drawn_w))
            .unwrap_or(est_w);
        let segs = segment_metrics(&weights, track_w);
        let (ax, aw) = segs.get(active_idx).copied().unwrap_or((3.0, 64.0));

        if !state.dragging.get() {
            let target = [ax, 3.0, aw, 28.0];
            if !state.primed.get() || state.last_len.get() != levels.len() {
                state.rest_rect.snap(target);
                state.drag_rect.snap(target);
                state.rest_opacity.snap(1.0);
                state.drag_opacity.snap(0.0);
                state.primed.set(true);
                state.last_len.set(levels.len());
            } else {
                state.rest_rect.set(target);
                state.rest_opacity.set(1.0);
                state.drag_opacity.set(0.0);
            }
            state.last_idx.set(active_idx);
        }

        let anim = opencode_ui::excode_style::animations_enabled() && !opencode_ui::style::settled_software();
        let rest_spring = if anim { Spring::new(0.36, 0.34) } else { Spring::NONE };
        let drag_spring = if anim { Spring::new(0.16, 0.28) } else { Spring::NONE };
        let fade_spring = if anim { Spring::new(0.14, 0.0) } else { Spring::NONE };

        let rest_lens = opencode_ui::excode_fx::glass_lens_capsule(
            el().key("effort-rest-lens")
                .absolute(0.0, 0.0)
                .size(1.0, 1.0)
                .radius(999.0)
                .inert()
                .a11y_hidden()
                .transition(Transition::none())
                .live_rect(state.rest_rect.smooth(rest_spring))
                .live_opacity(state.rest_opacity.smooth(fade_spring)),
            p.dark,
        );

        let drag_lens = opencode_ui::excode_fx::glass_magnifier_droplet(
            el().key("effort-drag-droplet")
                .absolute(0.0, 0.0)
                .size(1.0, 1.0)
                .radius(999.0)
                .inert()
                .a11y_hidden()
                .transition(Transition::none())
                .live_rect(state.drag_rect.smooth(drag_spring))
                .live_opacity(state.drag_opacity.smooth(fade_spring)),
            p.dark,
        );

        let track_rim = if p.dark {
            Color::WHITE.alpha(0.18)
        } else {
            Color::WHITE.alpha(0.65)
        };
        let mut track = row()
            .key("model-presets-levels")
            .role("group")
            .label_static(opencode_i18n::t!("model.presets.effort"))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h(34.0)
            .gap(2.0)
            .padding(3.0)
            .center_y()
            .cursor(rune::Cursor::Pointer)
            .preserve_focus_on_press(true)
            .drawn_rect_into(&state.track_rect)
            .child(rest_lens);

        for level in &levels {
            let on = row_item.preset.variant.as_deref() == Some(level.as_str());
            track = track.child(level_button_face(p, level, on, crowded));
        }
        // Magnifying water droplet sits ABOVE the labels so pressing & dragging magnifies and
        // refracts the level text with real Snell's law + RGB chromatic dispersion.
        track = track
            .child(drag_lens)
            .children(opencode_ui::excode_fx::bubble_pop_overlay("model-presets-levels", p.dark));

        let drag_state = state.clone();
        let drag_weights = weights;
        let drag_levels = levels;
        track = track.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
            let tw = if d.w > 1.0 { d.w } else { drag_state.track_rect.get()[2].max(120.0) };
            let segs = segment_metrics(&drag_weights, tw);
            if segs.is_empty() {
                tx.live_only();
                return;
            }
            match d.phase {
                Phase::Down => {
                    opencode_ui::excode_fx::set_active_drag(true);
                    drag_state.dragging.set(true);
                    drag_state.drag_moved.set(false);
                    d.data = d.x;
                    let cur = drag_state.last_idx.get().min(segs.len() - 1);
                    let (cx, cw) = segs[cur];
                    let cur_center = cx + cw * 0.5;
                    // Swell over the active segment first so simple clicks glide cleanly without jumping.
                    drag_state.drag_rect.snap([cx, 3.0, cw, 28.0]);
                    drag_state.drag_rect.set(opencode_ui::excode_fx::droplet_drag_rect(cur_center, 0.0, cw, tw, 34.0));
                    drag_state.drag_opacity.set(1.0);
                    drag_state.rest_opacity.set(0.0);
                    tx.live_only();
                }
                Phase::Move => {
                    let vx = (d.x - d.data).clamp(-36.0, 36.0);
                    d.data = d.x;
                    if d.dx.abs() >= 3.0 || d.dy.abs() >= 3.0 {
                        drag_state.drag_moved.set(true);
                    }
                    if drag_state.drag_moved.get() {
                        let sw = opencode_ui::excode_fx::interpolated_seg_w(&segs, d.x);
                        // OriginOS / iOS 26 volume-preserving stretch in travel & horizontal squish +
                        // vertical bulge when pressed past the left/right edges (100% live-only).
                        drag_state.drag_rect.set(opencode_ui::excode_fx::droplet_drag_rect(d.x, vx, sw, tw, 34.0));
                        drag_state.drag_opacity.set(1.0);
                    }
                    tx.live_only();
                }
                Phase::Up => {
                    opencode_ui::excode_fx::set_active_drag(false);
                    drag_state.dragging.set(false);
                    let was_drag = drag_state.drag_moved.replace(false);
                    let idx = if d.cancelled || d.escaped {
                        drag_state.last_idx.get().min(segs.len() - 1)
                    } else {
                        segment_index_at(&segs, d.x)
                    };
                    let (sx, sw) = segs[idx];
                    let target = [sx, 3.0, sw, 28.0];
                    let base_w = (sw + 14.0).min(tw + 12.0);
                    let (over, dir_x) = opencode_ui::excode_fx::droplet_overscroll(d.x, base_w, tw);
                    if was_drag && over >= opencode_ui::excode_fx::BUBBLE_POP_THRESHOLD {
                        let cur = drag_state.drag_rect.get();
                        let pop_cx = cur[0] + cur[2] * 0.5;
                        let pop_cy = cur[1] + cur[3] * 0.5;
                        let burst_w = cur[2] * 1.45;
                        let burst_h = cur[3] * 1.55;
                        drag_state.drag_rect.set([pop_cx - burst_w * 0.5, pop_cy - burst_h * 0.5, burst_w, burst_h]);
                        drag_state.drag_opacity.set(0.0);
                        opencode_ui::excode_fx::trigger_bubble_pop("model-presets-levels", pop_cx, pop_cy, dir_x);
                        drag_state.rest_rect.snap([sx + sw * 0.5 - 6.0, 14.0, 12.0, 6.0]);
                        drag_state.rest_rect.set(target);
                        drag_state.rest_opacity.set(1.0);
                    } else if !was_drag {
                        // Simple click: glide `rest_lens` smoothly from old segment to `target`!
                        drag_state.rest_rect.set(target);
                        drag_state.drag_rect.set(target);
                        drag_state.rest_opacity.set(1.0);
                        drag_state.drag_opacity.set(0.0);
                    } else {
                        drag_state.rest_rect.snap(target);
                        drag_state.drag_rect.set(target);
                        drag_state.rest_opacity.set(1.0);
                        drag_state.drag_opacity.set(0.0);
                    }
                    drag_state.drag_opacity.set(0.0);
                    drag_state.rest_opacity.set(1.0);
                    drag_state.last_idx.set(idx);
                    if opencode_ui::odometer::reduced_motion() {
                        tx.instant();
                    } else {
                        tx.motion(Spring::new(0.36, 0.34));
                    }
                    set_effort(s, drag_levels[idx].clone(), true);
                }
            }
        });

        Some(opencode_ui::excode_fx::glass_input_surface(
            track.radius(opencode_ui::excode_style::radius::PILL).border(1.0, track_rim),
            999.0,
            p.dark,
            opencode_ui::excode_style::glass_tinted(),
        ))
    } else {
        let mut level_track = row()
            .key("model-presets-levels")
            .role("group")
            .label_static(opencode_i18n::t!("model.presets.effort"))
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(2.0)
            .padding(3.0);
        if m3 {
            level_track = level_track
                .radius(opencode_ui::excode_style::radius::PILL)
                .fill(p.layer1)
                .border(1.0, p.border);
        }
        for level in levels {
            let on = row_item.preset.variant.as_deref() == Some(level.as_str());
            let face = level_button_face(p, &level, on, crowded);
            level_track = level_track.child(face.on_press(move |s: &mut S, tx: &mut Tx| {
                if opencode_ui::odometer::reduced_motion() { tx.instant(); } else { tx.motion(Spring::new(0.28, 0.62)); }
                set_effort(s, level.clone(), true);
            }));
        }
        Some(level_track)
    };

    tune_bar_frame(p, level_track, speed)
}

// Inline: a direct toggle and a price menu, including for one alternative.
// Both hit targets use the same actions as Option+F and Option+Shift+F.
fn speed_button<S: PickerHost>(
    s: &S,
    p: &Pal,
    current: Option<&str>,
    offered: &[Speed],
) -> Option<El> {
    if offered.is_empty() {
        return None;
    }
    let target = current.map(str::to_owned).or_else(|| super::toggle_speed(offered))?;
    let mut tip = speed_name(Some(&target));
    if let Some(factor) = speed_factor(Some(&target), offered) {
        tip.push_str(" · ");
        tip.push_str(&format_factor(factor));
    }
    let open = s.pickers().preset_menu.speed_menu.is_open();
    let button = || row().role("button").tab_index(-1).preserve_focus_on_press(true)
        .h(28.0).radius(opencode_ui::excode_style::radius::PILL).center().hover(p.hover).help_above();
    let mark = speed_icon(p, bolts_of(&target, offered));
    let toggle = button()
        .key("model-presets-toggle-speed")
        .checked(current.is_some())
        .label(tip.clone())
        .help(if current.is_some() { speed_name(None) } else { tip })
        .help_keys(vec![alt_label().to_owned(), "F".to_owned()])
        .hover_group()
        // Reserve the same space for the clock, one bolt and two bolts.
        .w(32.0)
        .child(if current.is_some() { mark } else { mark.group_opacity(0.65, 1.0) })
        .on_press(|s: &mut S, tx: &mut Tx| {
            if opencode_ui::odometer::reduced_motion() { tx.instant(); } else { tx.motion(Spring::new(0.28, 0.62)); }
            flip_speed(s, true);
        });
    let title = opencode_i18n::t!("model.presets.speeds");
    let options = button()
        .key("model-presets-speed")
        .expanded(open)
        .label_static(title)
        .help(title)
        .help_keys(vec![alt_label().to_owned(), if cfg!(target_os = "macos") { "⇧" } else { "Shift" }.to_owned(), "F".to_owned()])
        .w(24.0)
        .child(opencode_ui::style::turn_icon_spring(
            icon(opencode_ui::m3_icons::map_icon(&ic::CHEVRON_DOWN), 14.0).color(p.icon_muted),
            if open { std::f32::consts::PI } else { 0.0 },
            if opencode_ui::odometer::reduced_motion() { Spring::NONE } else { Spring::new(0.24, 0.75) },
        ))
        .on_press(|s: &mut S, tx: &mut Tx| {
            if opencode_ui::odometer::reduced_motion() { tx.instant(); } else { tx.motion(Spring::new(0.26, 0.78)); }
            open_speeds(s, !s.pickers().preset_menu.speed_menu.is_open());
        });
    let pill = row()
        .center_y()
        .radius(opencode_ui::excode_style::radius::PILL)
        .fill(if current.is_some() { p.layer2 } else { Color::TRANSPARENT })
        .box_shadow(Pal::ring_in(p.border))
        .child(toggle)
        .child(rune::el().size(1.0, 16.0).fill(p.border))
        .child(options);
    Some(if opencode_ui::excode_style::is_liquid_glass() {
        let rim = if p.dark { Color::WHITE.alpha(0.22) } else { Color::WHITE.alpha(0.70) };
        opencode_ui::excode_fx::glass_input_surface(
            pill.border(1.0, rim),
            999.0,
            p.dark,
            opencode_ui::excode_style::glass_tinted(),
        )
    } else {
        pill
    })
}

fn speed_factor(speed: Option<&str>, offered: &[Speed]) -> Option<f64> {
    match speed {
        None => Some(1.0),
        Some(id) => offered
            .iter()
            .find(|sp| sp.id == id)
            .and_then(|sp| sp.factor),
    }
}

pub(super) fn option_key(speed: Option<&str>) -> String {
    format!("speed-option-{}", speed.unwrap_or("standard"))
}

// The official overlay (packages/app/src/providers/models/preset-menu.css) covers the
// selected row. Keep it beside the whole picker whenever at least the compact list fits.
// Rune flips Right to Left and tracks the bottom edge as the picker moves.
fn speed_placement(menu_w: f32, win_w: f32, preferred: f32) -> (&'static str, Side, f32) {
    if let Some([x, _, w, _]) = rune::memo::window_layout("picker-presets-dismiss") {
        let [_, right, _, left] = opencode_ui::style::safe_area();
        // Match anchored_in: intersect the scrim with the safe viewport, then mirror
        // the preferred side just as Rune mirrors Side::Right in RTL.
        let min_x = x.max(left);
        let max_x = (x + w).min(win_w - right);
        let rtl = opencode_i18n::direction() == opencode_i18n::Direction::Rtl;
        let width = rune::memo::window_layout_with("model-presets", move |[px, _, pw, _]| {
            let right = max_x - px - pw - MARGIN - SPEED_GAP;
            let left = px - min_x - MARGIN - SPEED_GAP;
            let primary = if rtl { left } else { right };
            let room = if primary >= SPEED_MENU_W {
                primary
            } else {
                left.max(right)
            };
            if room >= SPEED_MENU_W {
                Some(preferred.min(room.floor()))
            } else {
                (room >= COMPACT_W).then_some(COMPACT_W)
            }
        });
        if let Some(width) = width.flatten() {
            return ("model-presets", Side::Right, width);
        }
    }
    (
        "model-presets-speed",
        Side::Top,
        preferred.min(menu_w - 2.0 * MARGIN),
    )
}

struct SpeedMenuLayout {
    anchor: &'static str,
    side: Side,
    width: f32,
    preferred: f32,
    compact: bool,
    pad: f32,
}

#[inline(never)]
fn speed_submenu_layout(offered: &[Speed], menu_w: f32, win_w: f32) -> SpeedMenuLayout {
    // Leave space for “Fastest” beside a dated promotion, within the parent menu.
    let preferred = if offered.iter().any(|sp| sp.promotion.is_some()) {
        SPEED_MENU_W + 32.0
    } else {
        SPEED_MENU_W
    };
    let (anchor, side, width) = speed_placement(menu_w, win_w, preferred);
    let compact = width < SPEED_MENU_W;
    let pad = if compact { 7.0 } else { 10.0 };
    SpeedMenuLayout {
        anchor,
        side,
        width,
        preferred,
        compact,
        pad,
    }
}

#[inline(never)]
fn speed_submenu_surface_face(p: &Pal, width: f32) -> El {
    let surface = col()
        .key("model-presets-speeds")
        .role("menu")
        .label_static(opencode_i18n::t!("model.presets.speeds"))
        .w(width)
        .padding(4.0)
        .radius(opencode_ui::excode_style::radius::CARD)
        .fill(p.layer2)
        .elevate(p.floating)
        .transition(if opencode_ui::odometer::reduced_motion() {
            Transition::none()
        } else {
            let sp = Spring::new(0.26, 0.78);
            Transition::opacity().combined(Transition::scale(0.98)).springs(rune::SpringPair::new(sp, sp))
        })
        .motion(if opencode_ui::odometer::reduced_motion() { Spring::NONE } else { Spring::new(0.28, 0.62) })
        .preserve_focus_on_press(true);
    if opencode_ui::excode_style::is_liquid_glass() {
        opencode_ui::excode_fx::glass_popover_surface(surface, opencode_ui::excode_style::radius::CARD, p.dark)
    } else {
        surface
    }
}

#[inline(never)]
fn speed_option_face(
    p: &Pal,
    pk: &Pickers,
    row_item: &Row<'_>,
    offered: &[Speed],
    sp: Option<&str>,
    is_active: bool,
    layout: &SpeedMenuLayout,
) -> El {
    let checked = row_item.preset.speed.as_deref() == sp;
    let offer = sp.and_then(|id| row_offer(pk, row_item.model, Some(id)));
    let factor = speed_factor(sp, offered);
    let mut opt = row()
        .key(option_key(sp))
        .role("menuitemradio")
        .checked(checked)
        .w_full()
        .h(30.0)
        .px(layout.pad)
        .gap(if layout.compact { 6.0 } else { 8.0 })
        .center_y()
        .radius(opencode_ui::excode_style::radius::ROW)
        .preserve_focus_on_press(true)
        .fill(if is_active {
            p.pressed
        } else {
            Color::TRANSPARENT
        })
        .child(
            row()
                .w(20.0)
                .center()
                .children(sp.map(|id| speed_icon(p, bolts_of(id, offered)))),
        )
        .child(
            text(speed_name(sp))
                .font(ROW_TEXT)
                .color(p.text)
                .truncate()
                .shrink()
                .min_w(0.0),
        )
        .child(
            if layout.compact || (offer.is_some() && layout.width < layout.preferred) {
                spacer()
            } else {
                text(speed_description(sp, offered))
                    .font(ROW_TEXT)
                    .color(p.faint)
                    .truncate()
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
            },
        )
        .children(
            offer
                .as_ref()
                .filter(|_| !layout.compact)
                .map(|o| offer_tag(p, super::offer_label(o))),
        )
        .child(
            row()
                .min_w(28.0)
                .justify_end()
                .children(factor.map(|f| text(format_factor(f)).font(SMALL).color(p.muted))),
        )
        .child(
            row()
                .w(14.0)
                .center()
                .children(checked.then(|| icon(opencode_ui::m3_icons::map_icon(&ic::CHECK), 16.0).color(p.icon))),
        );
    if layout.compact
        && let Some(offer) = offer
    {
        opt = opt.help(super::offer_label(&offer));
    }
    if !is_active {
        opt = opt.hover(p.hover);
    }
    opt
}

#[inline(never)]
fn finish_speed_submenu(
    p: &Pal,
    model_name: &str,
    surface: El,
    options: Vec<El>,
    layout: &SpeedMenuLayout,
) -> El {
    let title = opencode_i18n::t!("model.presets.speeds.title", model = model_name);
    let mut list = col().w_full().child(
        row()
            .key("speed-menu-heading")
            .w_full()
            .h(24.0)
            .px(layout.pad)
            .pb(4.0)
            .items_end()
            .child(
                text(title)
                    .font(HEADING)
                    .color(p.faint)
                    .truncate()
                    .shrink()
                    .min_w(0.0),
            ),
    );
    for opt in options {
        list = list.child(opt);
    }
    list = list
        .child(rune::hairline(p.border_muted).w_full().mt(4.0))
        .child(
            row().w_full().px(layout.pad).pt(6.0).pb(4.0).child(
                text(opencode_i18n::t!("model.presets.speeds.footnote"))
                    .font(if layout.compact {
                        TextStyle::new(10.0, 440.0).lh(14.0)
                    } else {
                        FOOTNOTE
                    })
                    .color(p.faint)
                    .shrink()
                    .wrap(),
            ),
        );
    let viewport = col().w_full().min_h(0.0).shrink();
    surface
        .child(opencode_ui::scroller::scroller("speed-options").hidden(viewport, list))
        .anchored_fit(layout.anchor, layout.side, Align::End, SPEED_GAP)
        .anchored_in("picker-presets-dismiss")
        .anchored_round()
}

pub(super) fn speed_submenu<S: PickerHost>(
    s: &S,
    p: &Pal,
    row_item: &Row<'_>,
    offered: &[Speed],
    active_idx: usize,
    menu_w: f32,
    win_w: f32,
) -> El {
    let pk = s.pickers();
    let layout = speed_submenu_layout(offered, menu_w, win_w);
    let surface = speed_submenu_surface_face(p, layout.width)
        .on_press(|_: &mut S| {})
        // Observe instead of adding another scrim: the same press can still choose a
        // different model, change effort or dismiss the picker. The bolt handles its own tap.
        .on_any_press(|_: &mut S, _, point, tx| {
            tx.live_only();
            if (0.0..point.w).contains(&point.x) && (0.0..point.h).contains(&point.y) {
                return;
            }
            tx.read_presented("model-presets-speed", move |s: &mut S, rect, tx| {
                if rect.is_some_and(|([x, y, w, h], _)| {
                    (x..x + w).contains(&point.window_x) && (y..y + h).contains(&point.window_y)
                }) {
                    tx.live_only();
                } else {
                    open_speeds(s, false);
                }
            });
        });

    let ordered = ordered_speeds(offered);
    let mut options = Vec::with_capacity(ordered.len());
    for (place, sp) in ordered.into_iter().enumerate() {
        let face = speed_option_face(
            p,
            pk,
            row_item,
            offered,
            sp.as_deref(),
            place == active_idx,
            &layout,
        );
        options.push(face.on_press(move |s: &mut S, tx: &mut Tx| {
            if opencode_ui::odometer::reduced_motion() { tx.instant(); } else { tx.motion(Spring::new(0.28, 0.62)); }
            set_speed(s, sp.clone(), true);
        }));
    }
    finish_speed_submenu(p, &row_item.model.name, surface, options, &layout)
}
