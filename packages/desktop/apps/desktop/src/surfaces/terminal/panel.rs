//! Native Rust panel provider for `"terminal"`, replacing `plugins/terminal/init.js`.
//!
//! Renders terminal tabs, tab labels, narrow view, `+` menu launcher, focus/close hooks,
//! and commands directly against `crate::terminal` with zero JS-bridge overhead.

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, DockPlacement, PanelLauncherDesc, PanelRegistration,
    PanelSessionCtx, PanelTabDesc, PanelViewCtx, SessionPane,
};
use rune::{El, Tx};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;
use crate::surfaces::split::ActionOrigin;

pub const PLUGIN: &str = "terminal";

/// Default numbered title prefixes recognized across supported locales (`title.ts`).
const NUMBERED_PREFIXES: &[&str] = &[
    "Terminal ",
    "محطة طرفية ",
    "Терминал ",
    "ターミナル ",
    "터미널 ",
    "เทอร์มินัล ",
    "终端 ",
    "終端機 ",
];

fn title_number(title: &str) -> Option<usize> {
    for prefix in NUMBERED_PREFIXES {
        if let Some(rest) = title.strip_prefix(prefix) {
            if !rest.is_empty()
                && !rest.starts_with('0')
                && rest.bytes().all(|b| b.is_ascii_digit())
            {
                return rest.parse().ok();
            }
        }
    }
    None
}

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn tab_title_word() -> &'static str {
    if is_ru() { "Терминал" } else { "Terminal" }
}

fn format_terminal_label(title: &str, number: usize) -> String {
    if let Some(n) = title_number(title) {
        return format!("{} {n}", tab_title_word());
    }
    if !title.is_empty() {
        return title.to_owned();
    }
    if number > 0 {
        return format!("{} {number}", tab_title_word());
    }
    tab_title_word().to_owned()
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 20, SessionPane::Bottom, true)
}

pub fn home_pane(app: &App) -> SessionPane {
    match app.dock_placement() {
        DockPlacement::Bottom => SessionPane::Bottom,
        _ => SessionPane::Side,
    }
}

pub fn panel_list(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    let open: Vec<String> = ctx.open_ids.iter().map(|s| (*s).to_owned()).collect();
    let Some(m) = super::split::ready_module(app) else {
        super::split::request_load_from_render(app);
        return Vec::new();
    };
    let rows = (m.list_terminals)(app, ctx.session_id, &open);
    rows.into_iter()
        .map(|info| {
            let label = format_terminal_label(&info.title, info.number as usize);
            let mut desc = PanelTabDesc::new(info.id, label).icon(&ic::TERMINAL);
            desc.hidden = info.hidden;
            desc.closable = CloseButtonMode::Standard;
            desc
        })
        .collect()
}

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    super::split::request_load_from_render(app);
    if ctx.mobile {
        return super::split::render_lazy(app, p, "terminal-narrow-split", |m| {
            (m.render_narrow)(app, p, ctx.session_id)
        });
    }
    let id = ctx.tab.id.as_str();
    let key = format!("terminal-split-{id}");
    super::split::render_lazy(app, p, &key, |m| {
        (m.render_surface)(
            app,
            p,
            ctx.session_id,
            id,
            ctx.pane_size,
            ctx.env_scale,
            ctx.focused,
        )
    })
}

pub fn panel_tab_lead(app: &App, p: &Pal, tab: &PanelTabDesc, selected: bool) -> Option<El> {
    if let Some(m) = super::split::ready_module(app) {
        return Some((m.render_tab_label)(app, p, &tab.id, &tab.title, selected));
    }
    None
}

pub fn panel_tab_lead_stamp(app: &App, _tab: &PanelTabDesc) -> Option<u64> {
    let sid = app.active_session_id().unwrap_or("");
    Some(crate::plugin_host::native::terminal::screen_version(app, sid))
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty()
        || app.live_terminals().is_none()
        || app.session_untracked(ctx.session_id).is_none()
    {
        return Vec::new();
    }
    let mut desc = PanelLauncherDesc::new("new", tab_title_word(), &ic::TERMINAL, 20);
    desc.command = Some("terminal.new");
    vec![desc]
}

pub fn open_entry(app: &mut App, _id: &str, pane: SessionPane, tx: &mut Tx) {
    if app.live_terminals().is_some() {
        super::split::create_tab(app, Some(pane), tx);
    }
}

pub fn panel_focused(app: &mut App, session: &str, tab: &str, restored: bool) {
    if !tab.is_empty() {
        let origin = ActionOrigin::capture_for_session(app, Some(session));
        super::split::select_session_with_origin(app, session, tab, !restored, origin);
    }
}

pub fn panel_closed(app: &mut App, session: &str, tab: &str, tx: &mut Tx) {
    if !tab.is_empty() {
        let origin = ActionOrigin::capture_for_session(app, Some(session));
        super::split::close_session_tab_with_origin(app, session, tab, origin, tx);
    }
}

pub fn closed_info() -> ClosedTabInfo {
    ClosedTabInfo::Deny
}

pub fn panel_version(app: &App) -> u64 {
    let sid = app.active_session_id().unwrap_or("");
    crate::plugin_host::native::terminal::screen_version(app, sid)
}
