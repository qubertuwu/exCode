//! Native Rust panel provider for `"review"`, replacing `plugins/review/{init.js, panel.js, kinds.js}`.
//!
//! Renders the Review tab (`review:changes`), change mode switcher (Uncommitted / Branch / Turn),
//! unified/split diff toggle, expand/collapse toggle, resizable change file tree, diff viewer,
//! narrow mobile Changes view, `+` menu launcher, and `review.open` command directly in Rust.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx,
    PanelTabDesc, PanelViewCtx, SessionPane,
};
use rune::{Cursor, El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_kit::diff::DiffMode;
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;
use crate::code_view::ExpandMode;
use crate::plugin_host::native::sidebar::{self, Side, Tree};
use crate::review::ChangeMode;

pub const PLUGIN: &str = "review";
pub const TAB: &str = "changes";

static SPLIT_MODE: AtomicBool = AtomicBool::new(true);
static EXPAND_ALL: AtomicBool = AtomicBool::new(false);
static UI_GEN: AtomicU64 = AtomicU64::new(1);

const TITLE_STYLE: TextStyle = TextStyle::new(13.0, 520.0).lh(16.0).tracking(-0.04);
const CHIP_STYLE: TextStyle = TextStyle::new(11.5, 520.0).lh(15.0);
const EMPTY_STYLE: TextStyle = TextStyle::new(13.0, 440.0).lh(20.0);

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn review_title() -> &'static str {
    if is_ru() { "Изменения" } else { "Review" }
}

fn diff_mode() -> DiffMode {
    if SPLIT_MODE.load(Ordering::Relaxed) {
        DiffMode::Split
    } else {
        DiffMode::Unified
    }
}

fn expand_mode() -> ExpandMode {
    if EXPAND_ALL.load(Ordering::Relaxed) {
        ExpandMode::Expand
    } else {
        ExpandMode::Collapse
    }
}

fn mode_label(mode: ChangeMode, ru: bool) -> &'static str {
    match (mode, ru) {
        (ChangeMode::Git, true) => "Рабочие",
        (ChangeMode::Git, false) => "Uncommitted",
        (ChangeMode::Branch, true) => "Ветка",
        (ChangeMode::Branch, false) => "Branch",
        (ChangeMode::Turn, true) => "Шаг",
        (ChangeMode::Turn, false) => "Turn",
    }
}

fn diff_kinds(files: &[opencode_plugin_spec::DiffFile]) -> Rc<HashMap<String, String>> {
    let mut out = HashMap::new();
    for d in files {
        let kind = match d.status.as_str() {
            "added" => "add",
            "deleted" => "del",
            _ => "mix",
        };
        out.insert(d.path.clone(), kind.to_owned());
        let parts: Vec<&str> = d.path.split('/').collect();
        let mut dir = String::new();
        for part in &parts[..parts.len().saturating_sub(1)] {
            if !dir.is_empty() {
                dir.push('/');
            }
            dir.push_str(part);
            out.entry(dir.clone())
                .and_modify(|prev| {
                    if prev != kind {
                        *prev = "mix".to_owned();
                    }
                })
                .or_insert_with(|| kind.to_owned());
        }
    }
    Rc::new(out)
}

fn small_pill(
    p: &Pal,
    key: &'static str,
    label: &str,
    active: bool,
    on_click: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    el().key(key)
        .px(8.0)
        .py(4.0)
        .radius(6.0)
        .fill(if active { p.layer2 } else { rune::Color::TRANSPARENT })
        .border(1.0, if active { p.border } else { rune::Color::TRANSPARENT })
        .hover(p.layer2)
        .cursor(Cursor::Pointer)
        .child(text(label.to_owned()).font(CHIP_STYLE).color(if active { p.text } else { p.muted }))
        .on_press(on_click)
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 10, SessionPane::Side, false)
}

pub fn is_wide() -> bool {
    SPLIT_MODE.load(Ordering::Relaxed)
}

pub fn panel_list(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    if !ctx.open_ids.iter().any(|id| id == TAB) {
        return Vec::new();
    }
    let count = crate::files::split::ready_module(app)
        .map_or(0, |m| (m.diff_totals)(app, ctx.session_id).0);
    let title = if count > 0 {
        format!("{} · {count}", review_title())
    } else {
        review_title().to_owned()
    };
    let mut desc = PanelTabDesc::new(TAB.to_owned(), title).icon(&ic::REVIEW);
    desc.closable = CloseButtonMode::Standard;
    vec![desc]
}

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    crate::files::split::request_load_from_render(app, false);
    let sid = ctx.session_id;
    let ru = is_ru();
    let mode = diff_mode();
    let expand = expand_mode();

    if ctx.mobile {
        let title_el = row()
            .gap(6.0)
            .center_y()
            .child(text(review_title()).font(TITLE_STYLE).color(p.text));
        let args = crate::files::split::DiffViewArgs {
            sid: sid.to_owned(),
            mode: DiffMode::Unified,
            expand,
            file: None,
            list: true,
            title: title_el,
            is_bundled_review: true,
        };
        let key = format!("review-narrow-split-{sid}");
        return crate::files::split::render_lazy(app, p, &key, "Review", false, |m| {
            (m.diff_view)(app, p, args)
        });
    }

    let (files, active_file, current_source, available_sources, status) =
        if let Some(m) = crate::files::split::ready_module(app) {
            (
                (m.diff_files)(app, sid),
                (m.diff_active)(app, sid),
                (m.diff_source)(app, sid),
                (m.diff_sources)(app, sid),
                (m.diff_status)(app, sid),
            )
        } else {
            (Vec::new(), None, ChangeMode::Git, &[ChangeMode::Git][..], "loading")
        };

    let kinds = diff_kinds(&files);
    let pane_w = sidebar::current_panel_width(app);
    let ps = &app.workspace_panes.panel_sidebar;
    let opened = ps.is_opened(Tree::Review, pane_w);
    let at_end = ps.side == Side::End;

    let mut mode_chips = row().key("review-mode-chips").gap(4.0).center_y();
    for &src in available_sources {
        let sid_owned = sid.to_owned();
        let key = match src {
            ChangeMode::Git => "review-src-git",
            ChangeMode::Branch => "review-src-branch",
            ChangeMode::Turn => "review-src-turn",
        };
        mode_chips = mode_chips.child(small_pill(
            p,
            key,
            mode_label(src, ru),
            src == current_source,
            move |s, tx| {
                s.set_session_change_mode(&sid_owned, src);
                UI_GEN.fetch_add(1, Ordering::Relaxed);
                tx.instant();
            },
        ));
    }

    let split_on = SPLIT_MODE.load(Ordering::Relaxed);
    let exp_on = EXPAND_ALL.load(Ordering::Relaxed);
    let controls = row()
        .key("review-diff-controls")
        .gap(4.0)
        .center_y()
        .child(small_pill(
            p,
            "review-split-toggle",
            if split_on { if ru { "Сплит" } else { "Split" } } else { if ru { "Единый" } else { "Unified" } },
            split_on,
            |s, tx| {
                let next = !SPLIT_MODE.load(Ordering::Relaxed);
                SPLIT_MODE.store(next, Ordering::Relaxed);
                s.set_review_diff_mode(if next { DiffMode::Split } else { DiffMode::Unified });
                UI_GEN.fetch_add(1, Ordering::Relaxed);
                tx.instant();
            },
        ))
        .child(small_pill(
            p,
            "review-expand-toggle",
            if exp_on { if ru { "Свернуть" } else { "Collapse" } } else { if ru { "Развернуть" } else { "Expand" } },
            exp_on,
            |s, tx| {
                let next = !EXPAND_ALL.load(Ordering::Relaxed);
                EXPAND_ALL.store(next, Ordering::Relaxed);
                s.set_review_expand_mode(if next { ExpandMode::Expand } else { ExpandMode::Collapse });
                UI_GEN.fetch_add(1, Ordering::Relaxed);
                tx.instant();
            },
        ));

    let side_el = if opened {
        let header_row = row()
            .key("review-sidebar-header")
            .w_full()
            .h(48.0)
            .pl(if at_end { 12.0 } else { 54.0 })
            .pr(if at_end { 54.0 } else { 12.0 })
            .gap(6.0)
            .center_y()
            .child(mode_chips.clone())
            .child(spacer());

        let tree_args = crate::files::split::FileTreeArgs {
            sid: sid.to_owned(),
            workspace: false,
            narrow: false,
            width: ctx.pane_size.0,
            kinds,
            selected: active_file.clone(),
            highlighted: None,
            filter: String::new(),
            pick: None,
        };
        let tree_key = format!("review-tree-split-{sid}");
        let tree_el = crate::files::split::render_lazy(app, p, &tree_key, "Review", true, |m| {
            (m.tree_view)(app, p, tree_args)
        });
        col()
            .w_full()
            .h_full()
            .child(header_row)
            .child(col().w_full().grow(1.0).min_h(0.0).pt(4.0).child(tree_el))
    } else {
        col()
    };

    let toolbar = row()
        .key("review-toolbar")
        .w_full()
        .h(47.0)
        .pl(if opened { 12.0 } else if at_end { 12.0 } else { 54.0 })
        .pr(if !opened && at_end { 54.0 } else { 12.0 })
        .gap(8.0)
        .center_y()
        .children((!opened).then_some(mode_chips))
        .child(spacer())
        .child(controls);

    let main_body = if files.is_empty() && status == "ready" {
        col()
            .key("review-empty")
            .w_full()
            .grow(1.0)
            .center()
            .px(24.0)
            .py(24.0)
            .gap(8.0)
            .child(icon(&ic::REVIEW, 20.0).color(p.muted))
            .child(
                text(if ru {
                    "Нет изменений в выбранном режиме"
                } else {
                    "No changes in this view"
                })
                .font(EMPTY_STYLE)
                .color(p.muted),
            )
    } else {
        let diff_args = crate::files::split::DiffViewArgs {
            sid: sid.to_owned(),
            mode,
            expand,
            file: active_file,
            list: false,
            title: el(),
            is_bundled_review: true,
        };
        let key = format!("review-diff-pane-{sid}");
        crate::files::split::render_lazy(app, p, &key, "Review", false, |m| {
            (m.diff_view)(app, p, diff_args)
        })
    };

    let main_col = col()
        .key("review-main")
        .w_full()
        .h_full()
        .child(toolbar)
        .child(el().w_full().h(1.0).fill(p.border))
        .child(main_body);

    let max_w = (ctx.pane_size.0 * 0.55).clamp(200.0, 440.0);
    sidebar::render_layout(app, p, "review", 200.0, max_w, 240.0, false, side_el, main_col)
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty() || app.narrow() {
        return Vec::new();
    }
    let has_project = app
        .session_untracked(ctx.session_id)
        .is_some_and(|s| !s.project.is_empty() && s.project != "global");
    if !has_project {
        return Vec::new();
    }
    let count = crate::files::split::ready_module(app)
        .map_or(0, |m| (m.diff_totals)(app, ctx.session_id).0);
    let mut desc = PanelLauncherDesc::new("open", review_title(), &ic::REVIEW, 10);
    desc.command = Some("review.open");
    desc.opened = ctx.open_ids.iter().any(|id| id == TAB);
    if count > 0 {
        desc.description = Some(if is_ru() {
            format!("{count} измен.")
        } else {
            format!("{count} changed")
        });
    }
    vec![desc]
}

pub fn open_review_cmd(app: &mut App, tx: &mut Tx) {
    let Some(sid) = app.active_session_id().map(str::to_owned) else {
        return;
    };
    if app.narrow() {
        return;
    }
    let has_project = app
        .session_untracked(&sid)
        .is_some_and(|s| !s.project.is_empty() && s.project != "global");
    if !has_project {
        return;
    }
    app.show_review(&sid, tx);
}

pub fn open_entry(app: &mut App, _id: &str, pane: SessionPane, tx: &mut Tx) {
    if app.active_session_id().is_none() || app.narrow() {
        return;
    }
    let key = format!("{PLUGIN}:{TAB}");
    app.open_side_tab(&key, Some(pane), false, false, tx);
}

pub fn closed_info() -> ClosedTabInfo {
    ClosedTabInfo::Deny
}

pub fn panel_version(app: &App) -> u64 {
    let sid = app.active_session_id().unwrap_or("");
    let stamp = crate::files::split::ready_module(app)
        .map_or(0, |m| (m.diff_stamp)(app, sid));
    stamp ^ UI_GEN.load(Ordering::Relaxed).rotate_left(11)
}
