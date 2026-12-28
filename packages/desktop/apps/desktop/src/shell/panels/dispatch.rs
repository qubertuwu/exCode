//! Panel provider dispatch combining Psychoscript plugin panels with native Rust panel providers
//! (currently `"mcp-app"` on desktop).

use opencode_feature_panels::{
    ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx, PanelTabDesc,
    PanelViewCtx, SessionPane,
};
use rune::{El, Tx};
use session_view::palette::Pal;

use crate::App;

pub(super) fn providers(app: &App) -> Vec<PanelRegistration> {
    #[allow(unused_mut)]
    let mut out = crate::plugin_host::panels::providers(app);
    #[cfg(not(target_arch = "wasm32"))]
    out.push(crate::surfaces::mcp_apps::panel_registration());
    out.push(crate::terminal::panel::panel_registration());
    out.push(crate::files::panel::panel_registration());
    out.push(crate::surfaces::sources::panel_registration());
    out.push(crate::review::panel::panel_registration());
    out.push(crate::surfaces::context::panel_registration());
    out.push(crate::surfaces::details::panel_registration());
    out.push(crate::surfaces::usage::panel_registration());
    out
}

pub(super) fn list(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    #[cfg(not(target_arch = "wasm32"))]
    if ctx.plugin == crate::surfaces::mcp_apps::PLUGIN {
        return crate::surfaces::mcp_apps::panel_list(app, ctx);
    }
    if ctx.plugin == crate::terminal::panel::PLUGIN {
        return crate::terminal::panel::panel_list(app, ctx);
    }
    if ctx.plugin == crate::files::panel::PLUGIN {
        return crate::files::panel::panel_list(app, ctx);
    }
    if ctx.plugin == crate::surfaces::sources::PLUGIN {
        return crate::surfaces::sources::panel_list(app, ctx);
    }
    if ctx.plugin == crate::review::panel::PLUGIN {
        return crate::review::panel::panel_list(app, ctx);
    }
    if ctx.plugin == crate::surfaces::context::PLUGIN {
        return crate::surfaces::context::panel_list(app, ctx);
    }
    if ctx.plugin == crate::surfaces::details::PLUGIN {
        return crate::surfaces::details::panel_list(app, ctx);
    }
    if ctx.plugin == crate::surfaces::usage::PLUGIN {
        return crate::surfaces::usage::panel_list(app, ctx);
    }
    crate::plugin_host::panels::list(app, ctx)
}

pub(super) fn render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    #[cfg(not(target_arch = "wasm32"))]
    if ctx.plugin == crate::surfaces::mcp_apps::PLUGIN {
        return crate::surfaces::mcp_apps::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::terminal::panel::PLUGIN {
        return crate::terminal::panel::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::files::panel::PLUGIN {
        return crate::files::panel::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::surfaces::sources::PLUGIN {
        return crate::surfaces::sources::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::review::panel::PLUGIN {
        return crate::review::panel::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::surfaces::context::PLUGIN {
        return crate::surfaces::context::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::surfaces::details::PLUGIN {
        return crate::surfaces::details::panel_render(app, p, ctx);
    }
    if ctx.plugin == crate::surfaces::usage::PLUGIN {
        return crate::surfaces::usage::panel_render(app, p, ctx);
    }
    crate::plugin_host::panels::render(app, p, ctx)
}

pub(super) fn wide(app: &App, plugin: &str) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if plugin == crate::surfaces::mcp_apps::PLUGIN {
        return true;
    }
    if plugin == crate::terminal::panel::PLUGIN {
        return false;
    }
    if plugin == crate::files::panel::PLUGIN {
        return true;
    }
    if plugin == crate::surfaces::sources::PLUGIN {
        return false;
    }
    if plugin == crate::review::panel::PLUGIN {
        return crate::review::panel::is_wide();
    }
    if matches!(plugin, crate::surfaces::context::PLUGIN | crate::surfaces::details::PLUGIN | crate::surfaces::usage::PLUGIN) {
        return false;
    }
    crate::plugin_host::panels::wide(app, plugin)
}

pub(super) fn launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    #[cfg(not(target_arch = "wasm32"))]
    if ctx.plugin == crate::surfaces::mcp_apps::PLUGIN {
        return Vec::new();
    }
    if ctx.plugin == crate::terminal::panel::PLUGIN {
        return crate::terminal::panel::panel_launchers(app, ctx);
    }
    if ctx.plugin == crate::files::panel::PLUGIN {
        return crate::files::panel::panel_launchers(app, ctx);
    }
    if ctx.plugin == crate::surfaces::sources::PLUGIN {
        return Vec::new();
    }
    if ctx.plugin == crate::review::panel::PLUGIN {
        return crate::review::panel::panel_launchers(app, ctx);
    }
    if ctx.plugin == crate::surfaces::context::PLUGIN {
        return crate::surfaces::context::panel_launchers(app, ctx);
    }
    if ctx.plugin == crate::surfaces::details::PLUGIN {
        return crate::surfaces::details::panel_launchers(app, ctx);
    }
    if ctx.plugin == crate::surfaces::usage::PLUGIN {
        return crate::surfaces::usage::panel_launchers(app, ctx);
    }
    crate::plugin_host::panels::launchers(app, ctx)
}

pub(super) fn closed(app: &mut App, plugin: &str, session: &str, tab: &str, tx: &mut Tx) {
    #[cfg(not(target_arch = "wasm32"))]
    if plugin == crate::surfaces::mcp_apps::PLUGIN {
        crate::surfaces::mcp_apps::panel_closed(app, session, tab, tx);
        return;
    }
    if plugin == crate::terminal::panel::PLUGIN {
        crate::terminal::panel::panel_closed(app, session, tab, tx);
        return;
    }
    if plugin == crate::files::panel::PLUGIN {
        return;
    }
    if plugin == crate::surfaces::sources::PLUGIN {
        return;
    }
    if plugin == crate::review::panel::PLUGIN
        || plugin == crate::surfaces::context::PLUGIN
        || plugin == crate::surfaces::details::PLUGIN
        || plugin == crate::surfaces::usage::PLUGIN
    {
        return;
    }
    crate::plugin_host::panels::closed(app, plugin, session, tab, tx);
}

pub(super) fn closed_info(app: &App, plugin: &str, session: &str, tab: &PanelTabDesc) -> ClosedTabInfo {
    #[cfg(not(target_arch = "wasm32"))]
    if plugin == crate::surfaces::mcp_apps::PLUGIN {
        return ClosedTabInfo::Deny;
    }
    if plugin == crate::terminal::panel::PLUGIN {
        return crate::terminal::panel::closed_info();
    }
    if plugin == crate::files::panel::PLUGIN {
        return crate::files::panel::closed_info();
    }
    if plugin == crate::surfaces::sources::PLUGIN {
        return crate::surfaces::sources::closed_info();
    }
    if plugin == crate::review::panel::PLUGIN {
        return crate::review::panel::closed_info();
    }
    if plugin == crate::surfaces::context::PLUGIN {
        return crate::surfaces::context::closed_info();
    }
    if plugin == crate::surfaces::details::PLUGIN {
        return crate::surfaces::details::closed_info();
    }
    if plugin == crate::surfaces::usage::PLUGIN {
        return crate::surfaces::usage::closed_info();
    }
    crate::plugin_host::panels::closed_info(app, plugin, session, tab)
}

pub(super) fn restore(
    app: &mut App,
    plugin: &str,
    session: &str,
    tab: &str,
    data: Option<&str>,
    tx: &mut Tx,
) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if plugin == crate::surfaces::mcp_apps::PLUGIN {
        return false;
    }
    if plugin == crate::terminal::panel::PLUGIN {
        return false;
    }
    if plugin == crate::files::panel::PLUGIN {
        return false;
    }
    if plugin == crate::surfaces::sources::PLUGIN {
        return false;
    }
    if plugin == crate::review::panel::PLUGIN
        || plugin == crate::surfaces::context::PLUGIN
        || plugin == crate::surfaces::details::PLUGIN
        || plugin == crate::surfaces::usage::PLUGIN
    {
        return false;
    }
    crate::plugin_host::panels::restore(app, plugin, session, tab, data, tx)
}

pub(super) fn home_pane(app: &App, plugin: &str) -> Option<SessionPane> {
    #[cfg(not(target_arch = "wasm32"))]
    if plugin == crate::surfaces::mcp_apps::PLUGIN {
        return Some(SessionPane::Side);
    }
    if plugin == crate::terminal::panel::PLUGIN {
        return Some(crate::terminal::panel::home_pane(app));
    }
    if plugin == crate::files::panel::PLUGIN {
        return Some(SessionPane::Side);
    }
    if plugin == crate::surfaces::sources::PLUGIN {
        return Some(SessionPane::Side);
    }
    if plugin == crate::review::panel::PLUGIN
        || plugin == crate::surfaces::context::PLUGIN
        || plugin == crate::surfaces::details::PLUGIN
        || plugin == crate::surfaces::usage::PLUGIN
    {
        return Some(SessionPane::Side);
    }
    crate::plugin_host::panels::home_pane(app, plugin)
}