//! Native Rust Context & Tokens panel provider (`"context"`), replacing `plugins/context/`.
//!
//! Computes live input, output, reasoning, cache read/write tokens, and total cost directly
//! from `App::transcripts` with zero JS-bridge overhead.

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelLauncherDesc, PanelRegistration, PanelSessionCtx,
    PanelTabDesc, PanelViewCtx, SessionPane,
};
use opencode_kit::model::{Message, Tokens};
use rune::{El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;

pub const PLUGIN: &str = "context";
pub const TAB: &str = "main";

const HEADER_STYLE: TextStyle = TextStyle::new(13.0, 600.0).lh(17.0);
const LABEL_STYLE: TextStyle = TextStyle::new(12.5, 500.0).lh(17.0);
const VALUE_STYLE: TextStyle = TextStyle::new(12.5, 600.0).lh(17.0);
const SUB_STYLE: TextStyle = TextStyle::new(11.5, 440.0).lh(16.0);

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn title_word() -> &'static str {
    if is_ru() { "Контекст" } else { "Context" }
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

#[derive(Default)]
struct ContextStats {
    turns: usize,
    steps: usize,
    total_input: u64,
    total_output: u64,
    total_reasoning: u64,
    total_cache_read: u64,
    total_cache_write: u64,
    last_context: u64,
    total_cost: f64,
    last_model: Option<String>,
}

fn collect_stats(app: &App, sid: &str) -> ContextStats {
    let mut st = ContextStats::default();
    let Some(tr) = app.transcripts.get(sid) else {
        return st;
    };
    for msg in &tr.messages {
        match msg {
            Message::User { .. } => st.turns += 1,
            Message::Assistant(asst) => {
                st.steps += 1;
                st.total_cost += asst.cost;
                if let Some(m) = asst.model.as_deref() {
                    st.last_model = Some(format!("{}/{}", m.provider, m.id));
                }
                if let Some(Tokens { input, output, cache_read, cache_write, reasoning }) = asst.tokens() {
                    st.total_input += input;
                    st.total_output += output;
                    st.total_reasoning += reasoning;
                    st.total_cache_read += cache_read;
                    st.total_cache_write += cache_write;
                    let step_ctx = input + cache_read + cache_write;
                    if step_ctx > 0 {
                        st.last_context = step_ctx;
                    }
                }
            }
            _ => {}
        }
    }
    st
}

fn metric_row(p: &Pal, label: &str, value: String) -> El {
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
    PanelRegistration::new(PLUGIN, 42, SessionPane::Side, false)
}

pub fn panel_list(_app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    if !ctx.open_ids.iter().any(|id| id == TAB) {
        return Vec::new();
    }
    let mut desc = PanelTabDesc::new(TAB.to_owned(), title_word()).icon(&ic::INFO);
    desc.closable = CloseButtonMode::Standard;
    vec![desc]
}

pub fn panel_launchers(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelLauncherDesc> {
    if ctx.session_id.is_empty() || app.session_untracked(ctx.session_id).is_none() {
        return Vec::new();
    }
    let mut desc = PanelLauncherDesc::new(TAB, title_word(), &ic::INFO, 42);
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

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    let ru = is_ru();
    let st = collect_stats(app, ctx.session_id);
    let total_all = st.total_input + st.total_output + st.total_reasoning + st.total_cache_read + st.total_cache_write;

    let mut body = col()
        .key("context-metrics")
        .w_full()
        .px(14.0)
        .py(12.0)
        .gap(8.0)
        .child(metric_row(p, if ru { "Текущий контекст" } else { "Active context" }, fmt_tokens(st.last_context)))
        .child(metric_row(p, if ru { "Всего токенов" } else { "Total tokens" }, fmt_tokens(total_all)))
        .child(metric_row(p, if ru { "Ввод (Input)" } else { "Input tokens" }, fmt_tokens(st.total_input)))
        .child(metric_row(p, if ru { "Вывод (Output)" } else { "Output tokens" }, fmt_tokens(st.total_output)))
        .child(metric_row(p, if ru { "Кэш чтение" } else { "Cache read" }, fmt_tokens(st.total_cache_read)))
        .child(metric_row(p, if ru { "Кэш запись" } else { "Cache write" }, fmt_tokens(st.total_cache_write)))
        .child(metric_row(p, if ru { "Рассуждение" } else { "Reasoning" }, fmt_tokens(st.total_reasoning)))
        .child(metric_row(p, if ru { "Стоимость сессии" } else { "Session cost" }, format!("${:.4}", st.total_cost)))
        .child(metric_row(p, if ru { "Ходы / Шаги" } else { "Turns / Steps" }, format!("{} / {}", st.turns, st.steps)));

    if let Some(model) = st.last_model {
        body = body.child(
            text(format!("{}: {model}", if ru { "Последняя модель" } else { "Last model" }))
                .font(SUB_STYLE)
                .color(p.muted),
        );
    }

    let scroll = session_view::scroller::scroller("context-panel-scroll")
        .build::<App>(p, col().w_full().grow(1.0).min_h(0.0), body);

    col()
        .key("context-panel-root")
        .w_full()
        .h_full()
        .child(
            row()
                .w_full()
                .h(44.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .child(icon(&ic::INFO, 15.0).color(p.muted))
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
    app.transcripts.get(sid).map_or(0, |t| t.messages.len() as u64)
}
