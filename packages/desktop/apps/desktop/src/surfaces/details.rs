//! Native Rust Session Details panel provider (`"details"`), replacing `plugins/details/`.
//!
//! Shows workspace directory, changed files summary (with one-click jump to native Review),
//! session metadata, and quick jump to MCP / Automations settings directly in Rust.

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx,
    PanelTabDesc, PanelViewCtx, SessionPane,
};
use rune::{Cursor, El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;

pub const PLUGIN: &str = "details";
pub const TAB: &str = "main";

const HEADER_STYLE: TextStyle = TextStyle::new(13.0, 600.0).lh(17.0);
const LABEL_STYLE: TextStyle = TextStyle::new(12.5, 500.0).lh(17.0);
const SUB_STYLE: TextStyle = TextStyle::new(11.5, 440.0).lh(16.0);

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn title_word() -> &'static str {
    if is_ru() { "Детали сессии" } else { "Session Details" }
}

fn info_card(p: &Pal, title: &str, value: String) -> El {
    col()
        .w_full()
        .px(12.0)
        .py(9.0)
        .gap(3.0)
        .radius(8.0)
        .fill(p.layer1)
        .border(1.0, p.border)
        .child(text(title.to_owned()).font(SUB_STYLE).color(p.muted))
        .child(text(value).font(LABEL_STYLE).color(p.text).wrap())
}

fn action_row(
    p: &Pal,
    key: &'static str,
    label: &str,
    badge: Option<String>,
    on_click: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .w_full()
        .px(12.0)
        .py(9.0)
        .gap(8.0)
        .center_y()
        .radius(8.0)
        .fill(p.layer1)
        .border(1.0, p.border)
        .hover(p.layer2)
        .cursor(Cursor::Pointer)
        .child(text(label.to_owned()).font(LABEL_STYLE).color(p.text))
        .child(spacer())
        .children(badge.map(|b| text(b).font(SUB_STYLE).color(p.muted)))
        .on_press(on_click)
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 44, SessionPane::Side, false)
}

pub fn panel_list(_app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    if !ctx.open_ids.iter().any(|id| id == TAB) {
        return Vec::new();
    }
    let mut desc = PanelTabDesc::new(TAB.to_owned(), title_word()).icon(&ic::LAYOUT_RIGHT);
    desc.closable = CloseButtonMode::Standard;
    vec![desc]
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty() || app.session_untracked(ctx.session_id).is_none() {
        return Vec::new();
    }
    let mut desc = PanelLauncherDesc::new(TAB, title_word(), &ic::LAYOUT_RIGHT, 44);
    desc.command = Some("details.toggle");
    desc.opened = ctx.open_ids.iter().any(|id| id == TAB);
    vec![desc]
}

pub fn toggle_panel(app: &mut App, tx: &mut Tx) {
    if app.active_session_id().is_none() {
        return;
    }
    let key = format!("{PLUGIN}:{TAB}");
    app.open_side_tab(&key, Some(SessionPane::Side), false, false, tx);
}

pub fn open_entry(app: &mut App, pane: SessionPane, tx: &mut Tx) {
    if app.active_session_id().is_none() {
        return;
    }
    let key = format!("{PLUGIN}:{TAB}");
    app.open_side_tab(&key, Some(pane), false, false, tx);
}

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    let ru = is_ru();
    let info = app.session_untracked(ctx.session_id);
    let title = info.map(|s| s.title.to_string()).unwrap_or_default();
    let dir = if ctx.directory.is_empty() {
        info.map(|s| s.directory.clone()).unwrap_or_default()
    } else {
        ctx.directory.to_owned()
    };
    let (changed_files, added, deleted) = crate::files::split::ready_module(app)
        .map_or((0, 0, 0), |m| (m.diff_totals)(app, ctx.session_id));

    let review_badge = if changed_files > 0 {
        Some(format!("{changed_files} (+{added} / -{deleted})"))
    } else {
        Some(if ru { "0 файлов".to_owned() } else { "0 files".to_owned() })
    };

    let body = col()
        .key("details-panel-body")
        .w_full()
        .px(14.0)
        .py(12.0)
        .gap(8.0)
        .children((!title.is_empty()).then(|| info_card(p, if ru { "Сессия" } else { "Session" }, title)))
        .children((!dir.is_empty()).then(|| info_card(p, if ru { "Рабочая папка" } else { "Workspace directory" }, dir)))
        .child(action_row(
            p,
            "details-open-review",
            if ru { "Открыть изменения (Review)" } else { "Open Changes (Review)" },
            review_badge,
            |s, tx| crate::review::panel::open_review_cmd(s, tx),
        ))
        .child(action_row(
            p,
            "details-open-files",
            if ru { "Открыть файлы проекта" } else { "Browse workspace files" },
            None,
            |s, tx| crate::files::panel::browse(s, tx),
        ))
        .child(action_row(
            p,
            "details-open-context",
            if ru { "Контекст и токены" } else { "Context & tokens" },
            None,
            |s, tx| crate::surfaces::context::open_panel(s, SessionPane::Side, tx),
        ))
        .child(action_row(
            p,
            "details-open-mcp",
            if ru { "MCP и расширения" } else { "MCP & Extensions" },
            None,
            |s, tx| s.open_settings_page(crate::settings::pages::Page::Extensions, tx),
        ));

    let scroll = session_view::scroller::scroller("details-panel-scroll")
        .build::<App>(p, col().w_full().grow(1.0).min_h(0.0), body);

    col()
        .key("details-panel-root")
        .w_full()
        .h_full()
        .child(
            row()
                .w_full()
                .h(44.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .child(icon(&ic::LAYOUT_RIGHT, 15.0).color(p.muted))
                .child(text(title_word()).font(HEADER_STYLE).color(p.text))
                .child(spacer()),
        )
        .child(el().w_full().h(1.0).fill(p.border))
        .child(scroll)
}

pub fn closed_info() -> ClosedTabInfo {
    ClosedTabInfo::Deny
}

pub fn panel_version(app: &App) -> u64 {
    let sid = app.active_session_id().unwrap_or("");
    crate::files::split::ready_module(app).map_or(0, |m| (m.diff_stamp)(app, sid))
}
