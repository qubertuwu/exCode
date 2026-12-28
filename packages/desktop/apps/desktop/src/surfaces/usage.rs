//! Native Rust Usage panel provider (`"usage"`), replacing `plugins/usage/`.
//!
//! Displays aggregate token usage and cost across all loaded sessions in memory plus active
//! session breakdown with zero JS-bridge overhead.

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx,
    PanelTabDesc, PanelViewCtx, SessionPane,
};
use opencode_kit::model::Message;
use rune::{El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;

pub const PLUGIN: &str = "usage";
pub const TAB: &str = "main";

const HEADER_STYLE: TextStyle = TextStyle::new(13.0, 600.0).lh(17.0);
const LABEL_STYLE: TextStyle = TextStyle::new(12.5, 500.0).lh(17.0);
const VALUE_STYLE: TextStyle = TextStyle::new(12.5, 600.0).lh(17.0);

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn title_word() -> &'static str {
    if is_ru() { "Использование" } else { "Usage" }
}

fn fmt_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.2}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn stat_row(p: &Pal, label: &str, value: String) -> El {
    row()
        .w_full()
        .px(12.0)
        .py(8.0)
        .radius(8.0)
        .fill(p.layer1)
        .border(1.0, p.border)
        .center_y()
        .child(text(label.to_owned()).font(LABEL_STYLE).color(p.muted))
        .child(spacer())
        .child(text(value).font(VALUE_STYLE).color(p.text))
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 46, SessionPane::Side, false)
}

pub fn panel_list(_app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    if !ctx.open_ids.iter().any(|id| id == TAB) {
        return Vec::new();
    }
    let mut desc = PanelTabDesc::new(TAB.to_owned(), title_word()).icon(&ic::SLIDERS);
    desc.closable = CloseButtonMode::Standard;
    vec![desc]
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty() || app.session_untracked(ctx.session_id).is_none() {
        return Vec::new();
    }
    let mut desc = PanelLauncherDesc::new(TAB, title_word(), &ic::SLIDERS, 46);
    desc.command = Some("usage.view");
    desc.opened = ctx.open_ids.iter().any(|id| id == TAB);
    vec![desc]
}

pub fn open_panel(app: &mut App, pane: SessionPane, tx: &mut Tx) {
    if app.active_session_id().is_none() {
        return;
    }
    let key = format!("{PLUGIN}:{TAB}");
    app.open_side_tab(&key, Some(pane), false, false, tx);
}

pub fn panel_render(app: &App, p: &Pal, _ctx: &PanelViewCtx<'_>) -> El {
    let ru = is_ru();
    let mut sessions_count = 0usize;
    let mut total_in = 0u64;
    let mut total_out = 0u64;
    let mut total_cache = 0u64;
    let mut total_cost = 0.0f64;

    for tr in app.transcripts.values() {
        sessions_count += 1;
        for msg in &tr.messages {
            if let Message::Assistant(asst) = msg {
                total_cost += asst.cost;
                if let Some(t) = asst.tokens() {
                    total_in += t.input;
                    total_out += t.output + t.reasoning;
                    total_cache += t.cache_read + t.cache_write;
                }
            }
        }
    }

    let body = col()
        .key("usage-panel-body")
        .w_full()
        .px(14.0)
        .py(12.0)
        .gap(8.0)
        .child(stat_row(p, if ru { "Загружено сессий" } else { "Loaded sessions" }, sessions_count.to_string()))
        .child(stat_row(p, if ru { "Всего ввод (Input)" } else { "Total input tokens" }, fmt_tokens(total_in)))
        .child(stat_row(p, if ru { "Всего вывод (Output)" } else { "Total output tokens" }, fmt_tokens(total_out)))
        .child(stat_row(p, if ru { "Кэш (Read + Write)" } else { "Cache (Read + Write)" }, fmt_tokens(total_cache)))
        .child(stat_row(p, if ru { "Суммарная стоимость" } else { "Total cost" }, format!("${total_cost:.4}")));

    let scroll = session_view::scroller::scroller("usage-panel-scroll")
        .build::<App>(p, col().w_full().grow(1.0).min_h(0.0), body);

    col()
        .key("usage-panel-root")
        .w_full()
        .h_full()
        .child(
            row()
                .w_full()
                .h(44.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .child(icon(&ic::SLIDERS, 15.0).color(p.muted))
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
    app.transcripts.len() as u64
}
