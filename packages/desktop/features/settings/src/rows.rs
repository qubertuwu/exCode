//! Shared Settings page row, section, card, switch, link, and lift builders.

use opencode_i18n::t;
use opencode_ui::focus::FocusExt;
use opencode_ui::palette::Pal;
use opencode_ui::popup::{MenuButton as _, PopupHost};
use opencode_ui::virtual_key::{with_prefixed_key, with_stack_key_parts};
use opencode_ui::widgets;
use rune::{Color, Direction, El, Shadow, Spring, TextStyle, Tx, col, el, icon, row, rule, text};
use rune_theme_opencode::icons as ic;

use crate::host::SettingsHost;
use crate::shell;
/// `.settings-section-title`: 13 on 16 at 530.
const SECTION: TextStyle = opencode_ui::style::UI_MED;
/// `settings-row-description`: 13 on 18 at 440 so multi-line descriptions wrap cleanly without negative margin pull.
const BODY: TextStyle = TextStyle::new(13.0, 440.0).lh(18.0).tracking(-0.04);
/// `settings-row-title`: 13 on 16 at 530, -0.04 tracking.
const ROW_TITLE: TextStyle = opencode_ui::style::UI_MED;

/// The Settings screen in a panel `size` points large (0 when not measured yet).
pub fn page<H: SettingsHost + PopupHost + 'static>(s: &H, p: &Pal, size: (f32, f32)) -> El {
    shell::view(s, p, size)
}

/// `.settings-section`: its title, 16 above its list.
pub fn section(p: &Pal, title: &str, list: El) -> El {
    col().w_full().gap(16.0).child(text(title.to_owned()).font(SECTION).color(p.text)).child(list)
}

pub fn settings_card<'a, K: AsRef<str>, D: AsRef<str>>(p: &Pal, key: &str, items: impl IntoIterator<Item = (K, &'a str, D, El)>) -> El {
    list(p, key, items.into_iter().map(|(k, title, description, control)| setting(p, k.as_ref(), title, description.as_ref(), control)).collect())
}

/// `[data-component="settings-list"]`: a `layer-01` card with 8 pt corners, 20 pt in from each
/// side and a 0.5 pt `border-muted` ring inside; its rows split by `settings-row`'s 0.5 px
/// `border-base` bottom border, which takes a device pixel.
#[inline(never)]
pub fn list(p: &Pal, key: &str, rows: Vec<El>) -> El {
    let n = rows.len();
    let glass = opencode_ui::excode_style::is_liquid_glass();
    let m3 = opencode_ui::excode_style::is_material_you();
    let panel_r = opencode_ui::excode_style::panel_radius(20.0);
    let mut card = if glass {
        col().key(key).w_full().px(8.0).py(6.0)
    } else {
        col().key(key).w_full().px(20.0)
    };
    card = if glass {
        opencode_ui::excode_fx::glass_surface(
            card.radius(panel_r).clip_rounded(panel_r),
            panel_r,
            p.dark,
            opencode_ui::excode_style::glass_tinted(),
            p.accent,
        )
    } else if m3 {
        card.radius(panel_r).fill(p.layer2)
    } else {
        card.radius(panel_r).fill(p.layer1).box_shadow(Pal::ring_in(p.border_muted))
    };
    let lane = format!("settings-card-{key}");
    let card = rows.into_iter().enumerate().fold(card, |l, (i, r)| {
        let r = if glass {
            opencode_ui::excode_fx::glass_glide_item(&lane, r.px(12.0))
        } else {
            r
        };
        let sep = (i + 1 < n).then(|| {
            let line = rule(0.5, p.border);
            if glass { line.mx(12.0) } else { line }
        });
        l.child(r).children(sep)
    });
    if glass {
        opencode_ui::excode_fx::glass_glide_container_radius(&lane, card, p.dark, 14.0)
    } else {
        card
    }
}

/// `SettingsRow`: its title and description beside its control, the control centred on them.
pub fn setting(p: &Pal, key: &str, title: &str, description: &str, control: El) -> El {
    setting_at(p, key, title, description, control, true)
}

/// Like [`setting`], enabling tabular numerals (`tnum`) on the description for live counters.
pub fn setting_tabular(p: &Pal, key: &str, title: &str, description: &str, control: El) -> El {
    let about = (!description.is_empty()).then(|| {
        with_stack_key_parts(&["setting-", key, "-about"], |k| text(description.to_owned()).key(k))
            .font(BODY.features("\"tnum\""))
            .color(p.muted)
            .wrap()
    });
    setting_row(p, key, title, about, control, true)
}

/// A row; its control centred on the text, or at its top (`SettingsRow align="start"`). A row
/// settings search can reveal carries its `data-action` as `setting-<key>`.
pub fn setting_at(p: &Pal, key: &str, title: &str, description: &str, control: El, centred: bool) -> El {
    let about = (!description.is_empty()).then(|| {
        with_stack_key_parts(&["setting-", key, "-about"], |k| text(description.to_owned()).key(k))
            .font(BODY)
            .color(p.muted)
            .wrap()
    });
    setting_row(p, key, title, about, control, centred)
}

thread_local! {
    /// The page is 520 pt or narrower (`@container settings-panel (max-width: 520px)`): each
    /// row's control wraps under its words, at the row's end.
    static ROWS_WRAP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The screen is under 800 pt (`@container settings-screen (max-width: 799px)`).
    static COMPACT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Notes the page's width (`.settings-panel`'s, 0 at full size) for the rows this frame builds,
/// and whether the window is at least 640 wide.
pub fn note_panel_width(width: f32, sm: bool) {
    ROWS_WRAP.set((width > 0.0 && width <= 520.0) || !sm);
    COMPACT.set(width > 0.0);
}

/// The rows wrap their controls under their words (a page 520 wide or less, or a window under 640).
pub fn rows_wrap() -> bool {
    ROWS_WRAP.get()
}

/// The screen has the narrow layout: Back and the page menu over the page.
pub fn compact() -> bool {
    COMPACT.get()
}

/// A row whose description is built apart (a link after its words).
pub fn setting_with(p: &Pal, key: &str, title: &str, about: El, control: El, centred: bool) -> El {
    setting_row(p, key, title, Some(about), control, centred)
}

#[inline(never)]
fn setting_row(p: &Pal, key: &str, title: &str, about: Option<El>, control: El, centred: bool) -> El {
    let control = opencode_ui::excode_fx::wire_glass_switch_drag(control);
    let heading = text(title.to_owned()).key("title").font(ROW_TITLE).color(p.text).wrap();
    let copy = col().grow(1.0).shrink().min_w(0.0).gap(4.0).child(heading).children(about.map(|a| a.key("about")));
    if ROWS_WRAP.get() {
        let control = row().key("control").w_full().justify_end().child(control);
        return with_prefixed_key("setting-", key, |k| col().key(k)).w_full().gap(16.0).py(20.0).child(copy.w_full()).child(control);
    }
    let r = with_prefixed_key("setting-", key, |k| row().key(k)).w_full().gap(16.0).py(20.0);
    // `data-align="start"` is `align-items: flex-start` (`settings.css:819`): the control keeps
    // its own height beside a taller description rather than stretching to it.
    let r = if centred { r.center_y() } else { r.items_start() };
    r.child(copy).child(row().key("control").justify_end().child(control))
}

/// `settings-row-description` text, for a description built apart.
pub fn about(p: &Pal, words: &str) -> El {
    text(words.to_owned()).font(BODY).color(p.muted)
}

#[inline(never)]
fn link_face(p: &Pal, key: &str, words: &str, url: &'static str) -> El {
    text(words.to_owned())
        .key(key)
        .font(BODY)
        .color(p.accent)
        .link(rune::Link::new(0..words.len(), url).role("link").label(words.to_owned()).hover(rune::LinkPaint::new().color(p.accent_hover)))
}

/// `a.settings-link`: accent, its hover ink under the pointer, opening `url`.
pub fn link<H: SettingsHost + 'static>(p: &Pal, key: &str, words: &str, url: &'static str) -> El {
    link_face(p, key, words, url).on_link(|s: &mut H, href: &str, tx: &mut Tx| open_external(s, href, tx))
}

pub(crate) fn open_external(host: &mut dyn SettingsHost, url: &str, tx: &mut Tx) {
    host.open_external(url, tx);
}

/// Desktop's switch in a settings row, drawn as a full capsule with a round thumb that slides
/// on a smooth spring (reduced motion snaps). In Material You, uses authentic M3 Expressive
/// sizing (48×28 track, expanding thumb 16→22 pt with check icon when ON, 2 pt outline when OFF).
pub fn switch(p: &Pal, key: &str, on: bool) -> El {
    let m3 = opencode_ui::excode_style::is_material_you();
    let glass = opencode_ui::excode_style::is_liquid_glass();
    if glass {
        let track = opencode_ui::excode_fx::glass_switch_track(p, key, on);
        let host = el()
            .key(key)
            .role("switch")
            .checked(on)
            .focusable(true)
            .radius(opencode_ui::excode_style::radius::PILL)
            .focus_default(p)
            .padding(4.0)
            .labelled_by("title")
            .described_by("about")
            .child(track);
        return opencode_ui::excode_fx::interactive_pill(host);
    }
    // M3 spec: 52×32 track, 16px OFF thumb (outline) -> 24px ON thumb (onPrimary) with check icon,
    // 2px outline border when OFF, circular state layer on thumb instead of rectangular outer box.
    let (track_w, track_h, knob, inset) = if m3 {
        (52.0, 32.0, if on { 24.0 } else { 16.0 }, if on { 4.0 } else { 8.0 })
    } else {
        (36.0, 20.0, 16.0, 2.0)
    };
    let spring = if opencode_ui::odometer::reduced_motion() {
        Spring::NONE
    } else if m3 {
        Spring::new(0.34, 0.32)
    } else {
        Spring::new(0.26, 0.22)
    };
    let x = if on { track_w - inset - knob } else { inset };
    let thumb_fill = if m3 {
        if on { p.on_fill } else { p.faint }
    } else {
        p.switch_thumb
    };
    let mut thumb = el()
        .key("thumb")
        .size(knob, knob)
        .absolute(x, (track_h - knob) * 0.5)
        .center()
        .radius(opencode_ui::excode_style::radius::PILL)
        .fill(thumb_fill)
        .motion(spring);
    if m3 && on {
        thumb = thumb.child(icon(opencode_ui::m3_icons::map_icon(&ic::CHECK), 14.0).color(p.accent));
    }
    if m3 {
        // Circular 40px M3 state-layer halo around the thumb on hover/press.
        thumb = thumb.hover(p.hover).press(p.pressed);
    }
    let mut track = el()
        .key("track")
        .size(track_w, track_h)
        .radius(opencode_ui::excode_style::radius::PILL)
        .fill(if on { p.accent } else if m3 { p.layer3 } else { p.layer2 })
        .motion(spring)
        .child(thumb);
    if m3 && !on {
        track = track.border(2.0, p.faint);
    }
    let mut host = el()
        .key(key)
        .role("switch")
        .checked(on)
        .focusable(true)
        .radius(opencode_ui::excode_style::radius::PILL)
        .focus_default(p)
        .padding(4.0)
        .labelled_by("title")
        .described_by("about")
        .child(track);
    if !m3 {
        host = host.hover(p.hover).press(p.pressed);
    }
    opencode_ui::excode_fx::interactive_pill(host)
}

/// `--v2-elevation-button-neutral`: a drop and the 0.5px ring outside the button, and in dark the
/// 0.5px lit top edge (`theme.css`).
pub(crate) fn neutral_lift(p: &Pal) -> [Shadow; 4] {
    let (y, blur) = if p.dark { (1.0, 2.0) } else { (1.0, 1.5) };
    let top = if p.dark { Shadow { y: -0.5, color: Color::WHITE.alpha(0.1), ..Shadow::default() } } else { Shadow::default() };
    [Shadow { y, blur, color: p.q.neutral_shadow, ..Shadow::default() }, Pal::ring_out(p.q.neutral_ring), top, Shadow::default()]
}

/// `--v2-elevation-input` (`packages/ui/src/styles/tokens/theme.css:115-117, 235-238`): identical
/// to `neutral_lift` in light; in dark, zero drop shadow, a 16% light 0.5px ring, and a 6% light top edge.
pub(crate) fn input_lift(p: &Pal) -> [Shadow; 4] {
    if !p.dark {
        return neutral_lift(p);
    }
    [
        Shadow::default(),
        Pal::ring_out(Color::WHITE.alpha(0x29 as f32 / 255.0)),
        Shadow { y: -0.5, color: Color::WHITE.alpha(0x0f as f32 / 255.0), ..Shadow::default() },
        Shadow::default(),
    ]
}

pub(crate) fn ui_direction() -> Direction {
    match opencode_i18n::direction() {
        opencode_i18n::Direction::Ltr => Direction::Ltr,
        opencode_i18n::Direction::Rtl => Direction::Rtl,
    }
}

#[inline(never)]
fn dialog_close_button_face(p: &Pal, key: &'static str) -> El {
    opencode_ui::excode_fx::interactive_pill(el().key(key)
        .role("button")
        .label_static(t!("common.close"))
        .size(20.0, 20.0)
        .mt(-2.0)
        .mr(-2.0)
        .radius(opencode_ui::excode_style::radius::PILL)
        .center()
        .focus_default(p)
        .hover(p.hover)
        .press(p.pressed)
        .child(icon(&widgets::DIALOG_CLOSE, 16.0).color(p.icon_muted)))
}

/// Top-end 20×20 dialog close button shared by Settings modal dialogs.
pub(crate) fn dialog_close_button<H: SettingsHost + 'static>(p: &Pal, key: &'static str, press: impl Fn(&mut H, &mut Tx) + 'static) -> El {
    dialog_close_button_face(p, key).on_press(press)
}

#[inline(never)]
fn count_fold_trigger_face(p: &Pal, key: &'static str, title: &'static str, count: usize, open: bool) -> El {
    const COUNT: TextStyle = TextStyle::new(11.0, 530.0).lh(16.0);
    let turn = if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 };
    let tri = icon(opencode_ui::m3_icons::map_icon(&ic::FILL_TRIANGLE_DOWN), 16.0).color(p.icon_muted);
    let tri = if opencode_ui::odometer::reduced_motion() {
        opencode_ui::style::turn_icon(tri, turn)
    } else {
        opencode_ui::style::turn_icon_spring(tri, turn, Spring::new(0.24, 0.75))
    };
    let triangle = el().size(20.0, 20.0).center().child(tri.mirror_in_rtl());
    let pill = row().h(16.0).min_w(16.0).px(4.0).center().radius(3.0).fill(p.layer2).child(text(count.to_string()).font(COUNT).color(p.muted));
    let name = row().gap(6.0).center_y().child(text(title).font(crate::pages::NAME).color(p.text)).child(pill);
    opencode_ui::excode_fx::interactive_pill(row()
        .key(key)
        .role("button")
        .label_static(title)
        .expanded(open)
        .h(28.0)
        .px(12.0)
        .py(6.0)
        .gap(4.0)
        .center_y()
        .radius(opencode_ui::excode_style::radius::CARD)
        .self_start()
        .focus_default(p)
        .hover(p.layer2)
        .child(triangle)
        .child(name))
}

/// Collapsible section trigger with leading filled triangle, title, and count pill
/// (used by Projects' "Other projects" and Project Extensions' "Shared with all projects").
pub(crate) fn count_fold_trigger<H: SettingsHost + 'static>(
    p: &Pal, key: &'static str, title: &'static str, count: usize, open: bool, press: fn(&mut dyn SettingsHost, &mut Tx),
) -> El {
    count_fold_trigger_face(p, key, title, count, open).on_press(move |s: &mut H, tx: &mut Tx| press(s, tx))
}

#[inline(never)]
fn dots_menu_button_face(p: &Pal, anchor: &str, size: f32, open: bool) -> El {
    opencode_ui::excode_fx::interactive_pill(row()
        .key(anchor)
        .role("button")
        .label_static(t!("common.moreOptions"))
        .expanded(open)
        .size(size, size)
        .center()
        .radius(opencode_ui::excode_style::radius::PILL)
        .focus_default(p)
        .fill(if open { p.pressed } else { Color::TRANSPARENT })
        .hover(if open { p.pressed } else { p.hover })
        .press(p.pressed)
        .child(icon(opencode_ui::m3_icons::map_icon(&ic::OUTLINE_DOTS), 16.0).color(p.icon_muted)))
}

/// Square `⋯` ("More options") popup menu trigger button (`size × size`).
pub(crate) fn dots_menu_button<H: SettingsHost + PopupHost + 'static>(
    p: &Pal, anchor: String, size: f32, open: bool, on_open: impl Fn(&mut H, &mut Tx) + 'static,
) -> El {
    dots_menu_button_face(p, &anchor, size, open).menu_button(anchor, on_open)
}

#[inline(never)]
fn dismiss_scrim_face(key: &'static str) -> El {
    el().key(key).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).focusable(false).a11y_hidden()
}

/// Full-viewport invisible dismiss scrim portaled behind Settings floating popovers.
pub(crate) fn dismiss_scrim<H: SettingsHost + 'static>(key: &'static str, on_press: impl Fn(&mut H, &mut Tx) + 'static) -> El {
    dismiss_scrim_face(key).on_press(on_press)
}
