//! Native Rust panel provider for `"file"`, replacing `plugins/file/{init.js, panel.js}`.
//!
//! Renders file tabs (`file:open` launcher and `file://<path>` documents), the resizable workspace
//! file tree sidebar with git change badges, Open-in button, code view, narrow mobile tree,
//! `+` menu launcher, and `file.browse` command with zero JS-bridge overhead.

use std::collections::HashMap;
use std::rc::Rc;

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx,
    PanelTabDesc, PanelViewCtx, SessionPane,
};
use rune::{El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;
use crate::plugin_host::native::sidebar::{self, Side, Tree};

pub const PLUGIN: &str = "file";
pub const OPEN: &str = "open";

const TITLE_STYLE: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0).tracking(-0.04);
const EMPTY_TITLE: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0);
const EMPTY_SUB: TextStyle = TextStyle::new(13.0, 440.0).lh(20.0).tracking(-0.04);

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn open_file_label() -> &'static str {
    if is_ru() { "Открыть файл" } else { "Open file" }
}

fn is_launcher(id: &str) -> bool {
    id == OPEN || id.starts_with("open:")
}

fn tab_path(id: &str) -> Option<&str> {
    id.strip_prefix("//").filter(|p| !p.is_empty())
}

fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['/', '\\']);
    trimmed
        .rsplit_once(['/', '\\'])
        .map_or(trimmed, |(_, name)| name)
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 30, SessionPane::Side, false)
}

pub fn panel_list(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    let mut out = Vec::with_capacity(ctx.open_ids.len());
    for id in ctx.open_ids {
        let id = id.as_str();
        if is_launcher(id) {
            let mut desc = PanelTabDesc::new(id.to_owned(), open_file_label()).icon(&ic::FILE_TREE);
            desc.transient = true;
            desc.draggable = false;
            desc.closable = CloseButtonMode::Standard;
            out.push(desc);
        } else if let Some(path) = tab_path(id) {
            let name = basename(path);
            let missing = crate::plugin_host::native::files::missing_version(app, ctx.session_id, path)
                .is_some_and(|(m, _)| m);
            let title = if missing {
                if is_ru() {
                    format!("Не найден: {name}")
                } else {
                    format!("Not found: {name}")
                }
            } else {
                name.to_owned()
            };
            let icon_src = crate::plugin_host::icons::resolve(PLUGIN, &format!("file:{name}"));
            let mut desc = PanelTabDesc::new(id.to_owned(), title);
            desc.icon = Some(icon_src);
            desc.file = Some(path.to_owned());
            desc.missing = missing;
            desc.fallback = true;
            desc.closable = CloseButtonMode::Standard;
            out.push(desc);
        }
    }
    out
}

fn diff_kinds(app: &App, sid: &str) -> Rc<HashMap<String, String>> {
    let mut out = HashMap::new();
    let files = super::split::ready_module(app).map_or_else(Vec::new, |m| (m.diff_files)(app, sid));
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

fn folder_title(p: &Pal, directory: &str) -> El {
    let name = basename(directory);
    let label = if name.is_empty() {
        if is_ru() { "Рабочая область" } else { "Workspace" }
    } else {
        name
    };
    text(label.to_owned())
        .font(TITLE_STYLE)
        .color(p.text)
        .truncate()
        .shrink()
        .min_w(0.0)
}

fn empty_placeholder(p: &Pal) -> El {
    col()
        .key("files-placeholder")
        .w_full()
        .grow(1.0)
        .center()
        .px(24.0)
        .py(24.0)
        .child(icon(&ic::FILE_TREE, 20.0).color(p.muted))
        .child(el().h(16.0))
        .child(text(open_file_label()).font(EMPTY_TITLE).color(p.text).wrap())
        .child(el().h(8.0))
        .child(
            text(if is_ru() {
                "Выберите файл в дереве слева, чтобы открыть его"
            } else {
                "Select a file from the tree to view it here"
            })
            .font(EMPTY_SUB)
            .color(p.muted)
            .wrap(),
        )
}

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    super::split::request_load_from_render(app, false);
    let sid = ctx.session_id;
    let kinds = diff_kinds(app, sid);

    if ctx.mobile {
        let args = super::split::FileTreeArgs {
            sid: sid.to_owned(),
            workspace: true,
            narrow: true,
            width: ctx.pane_size.0,
            kinds,
            selected: None,
            highlighted: None,
            filter: String::new(),
            pick: None,
        };
        let key = format!("files-tree-split-{sid}");
        return super::split::render_lazy(app, p, &key, "Files", true, |m| (m.tree_view)(app, p, args));
    }

    let path = tab_path(&ctx.tab.id);
    let launcher = path.is_none();
    let pane_w = sidebar::current_panel_width(app);
    let ps = &app.workspace_panes.panel_sidebar;
    let opened = ps.is_opened(Tree::Files, pane_w) || launcher;
    let at_end = ps.side == Side::End;

    let side_el = if opened {
        let mut header_row = row()
            .key("files-sidebar-header")
            .w_full()
            .h(48.0)
            .pl(if at_end { 16.0 } else { 54.0 })
            .pr(if at_end { 54.0 } else { 16.0 })
            .gap(8.0)
            .center_y()
            .child(folder_title(p, ctx.directory))
            .child(spacer());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(fp) = path
            && let Some(btn) = crate::open_in::button(app, p, "files-open-in", fp)
        {
            header_row = header_row.child(btn);
        }

        let tree_args = super::split::FileTreeArgs {
            sid: sid.to_owned(),
            workspace: true,
            narrow: false,
            width: ctx.pane_size.0,
            kinds,
            selected: path.map(str::to_owned),
            highlighted: None,
            filter: String::new(),
            pick: None,
        };
        let tree_key = format!("files-tree-split-{sid}");
        let tree_el = super::split::render_lazy(app, p, &tree_key, "Files", true, |m| {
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

    let mut main_col = col().key("files-main").w_full().h_full();
    if !opened {
        let mut bar = row()
            .key("files-toolbar")
            .w_full()
            .h(47.0)
            .pl(if at_end { 8.0 } else { 54.0 })
            .pr(if at_end { 54.0 } else { 12.0 })
            .gap(8.0)
            .center_y()
            .child(folder_title(p, ctx.directory))
            .child(spacer());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(fp) = path
            && let Some(btn) = crate::open_in::button(app, p, "files-open-in", fp)
        {
            bar = bar.child(btn);
        }
        main_col = main_col
            .child(bar)
            .child(el().w_full().h(1.0).fill(p.border));
    }
    if let Some(fp) = path {
        let doc_key = format!("file-doc-{sid}-{fp}");
        let doc_el = super::split::render_lazy(app, p, &doc_key, "Files", false, |m| {
            (m.files_view)(app, p, sid, fp, true)
        });
        main_col = main_col.child(doc_el);
    } else {
        main_col = main_col.child(empty_placeholder(p));
    }

    let max_w = (ctx.pane_size.0 * 0.6).clamp(200.0, 480.0);
    sidebar::render_layout(app, p, "files", 200.0, max_w, 240.0, launcher, side_el, main_col)
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty() || app.session_untracked(ctx.session_id).is_none() {
        return Vec::new();
    }
    let mut desc = PanelLauncherDesc::new(OPEN, open_file_label(), &ic::FILE_TREE, 30);
    desc.command = Some("file.browse");
    vec![desc]
}

pub fn browse(app: &mut App, tx: &mut Tx) {
    if app.active_session_id().is_none() {
        return;
    }
    let key = format!("{PLUGIN}:{OPEN}");
    app.open_side_tab(&key, Some(SessionPane::Side), false, false, tx);
}

pub fn open_entry(app: &mut App, _id: &str, pane: SessionPane, tx: &mut Tx) {
    if app.active_session_id().is_none() {
        return;
    }
    let key = format!("{PLUGIN}:{OPEN}");
    app.open_side_tab(&key, Some(pane), false, false, tx);
}

pub fn closed_info() -> ClosedTabInfo {
    ClosedTabInfo::Deny
}

pub fn panel_version(app: &App) -> u64 {
    let sid = app.active_session_id().unwrap_or("");
    crate::plugin_host::native::files::version(app, sid)
        ^ crate::plugin_host::native::files::tree_version(app, sid).rotate_left(13)
}
