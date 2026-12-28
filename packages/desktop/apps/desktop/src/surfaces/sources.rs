//! Native Rust panel provider and link handler for `"sources"`, replacing
//! `plugins/sources/{init.js, turn.js, panel.js}`.
//!
//! Reads websearch / webfetch tool parts directly from `App::transcripts` with zero JS-bridge
//! or redundant HTTP JSON fetches, renders expandable search/fetch steps with letter-tile site
//! badges, and handles `opencode-sources:<message_id>` links natively.

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use opencode_feature_panels::{
    CloseButtonMode, ClosedTabInfo, PanelRegistration, PanelSessionCtx, PanelTabDesc, PanelViewCtx,
    SessionPane,
};
use opencode_kit::model::{Message, Part, ToolStatus};
use rune::{Color, Cursor, El, TextStyle, Tx, col, el, icon, row, spacer, text};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use crate::App;

pub const PLUGIN: &str = "sources";
pub const LINK_PREFIX: &str = "opencode-sources:";

const TITLE_STYLE: TextStyle = TextStyle::new(13.0, 500.0).lh(16.0).tracking(-0.04);
const SUB_STYLE: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);
const LETTER_STYLE: TextStyle = TextStyle::new(10.0, 600.0).lh(12.0);
const COUNT_STYLE: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);

const TILE_COLORS: &[&str] = &[
    "#4d6bfe", "#059669", "#d97757", "#7c3aed", "#0284c7", "#db2777", "#d97706", "#0d9488",
];

static UI_GEN: AtomicU64 = AtomicU64::new(1);

struct ExpandState {
    open: HashSet<String>,
    order: VecDeque<String>,
}

fn expand_state() -> &'static Mutex<ExpandState> {
    static STATE: OnceLock<Mutex<ExpandState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(ExpandState {
            open: HashSet::new(),
            order: VecDeque::new(),
        })
    })
}

fn toggle_expand(id: &str) {
    let mut st = expand_state().lock().unwrap_or_else(|e| e.into_inner());
    if st.open.contains(id) {
        st.open.remove(id);
    } else {
        st.open.insert(id.to_owned());
        st.order.push_back(id.to_owned());
        while st.order.len() > 256 {
            if let Some(old) = st.order.pop_front() {
                st.open.remove(&old);
            }
        }
    }
    UI_GEN.fetch_add(1, Ordering::Relaxed);
}

fn is_expanded(id: &str) -> bool {
    expand_state()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .open
        .contains(id)
}

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn title_word() -> &'static str {
    if is_ru() { "Источники" } else { "Sources" }
}

#[derive(Clone, Debug)]
struct SourceItem {
    url: String,
    site: String,
    title: String,
}

#[derive(Clone, Debug)]
enum SourceStep {
    Search {
        id: String,
        query: String,
        results: Vec<SourceItem>,
        error: Option<String>,
    },
    Fetch {
        id: String,
        source: SourceItem,
        path_query: String,
        error: Option<String>,
    },
}

fn parse_source(raw: &str) -> Option<SourceItem> {
    let url = raw.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = if host_port.starts_with('[') {
        host_port.split(']').next().unwrap_or(host_port)
    } else {
        host_port.split(':').next().unwrap_or(host_port)
    }
    .to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    let site = host.strip_prefix("www.").unwrap_or(&host).to_owned();
    Some(SourceItem {
        url: url.to_owned(),
        site,
        title: String::new(),
    })
}

fn path_and_query(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let Some(idx) = rest.find(['/', '?', '#']) else {
        return String::new();
    };
    let after = &rest[idx..];
    let before_hash = after.split('#').next().unwrap_or(after);
    if before_hash == "/" {
        String::new()
    } else {
        before_hash.to_owned()
    }
}

fn parse_search_results(output: &str) -> Vec<SourceItem> {
    let mut out = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        let Some(after_head) = trimmed.strip_prefix("### [") else {
            continue;
        };
        let Some(inner) = after_head.strip_suffix(')') else {
            continue;
        };
        let Some((title, url)) = inner.rsplit_once("](") else {
            continue;
        };
        if let Some(mut item) = parse_source(url) {
            item.title = title.trim().to_owned();
            out.push(item);
        }
    }
    out
}

fn collect_turn_sources(app: &App, sid: &str, from_msg: &str) -> (Vec<SourceStep>, usize) {
    let Some(tr) = app.transcripts.get(sid) else {
        return (Vec::new(), 0);
    };
    let msgs = &tr.messages;
    let start = if from_msg.is_empty() {
        0
    } else {
        msgs.iter()
            .position(|m| matches!(m, Message::User { id, .. } if id == from_msg))
            .unwrap_or(0)
    };
    let mut steps = Vec::new();
    let mut unique = HashSet::new();

    for (idx, msg) in msgs.iter().enumerate().skip(start) {
        if idx > start && matches!(msg, Message::User { .. }) {
            break;
        }
        let Message::Assistant(asst) = msg else {
            continue;
        };
        for part in &asst.parts {
            let Part::Tool(tool) = part else {
                continue;
            };
            let name = tool.name.as_str();
            let err = matches!(tool.status, ToolStatus::Error).then(|| {
                tool.payload
                    .output(&tool.status)
                    .map(|c| c.into_owned())
                    .unwrap_or_else(|| "Error".to_owned())
            });
            let input = tool.payload.input();
            if name == "websearch" {
                let query = input
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_owned();
                let results = tool
                    .payload
                    .output(&tool.status)
                    .map(|out| parse_search_results(&out))
                    .unwrap_or_default();
                for r in &results {
                    unique.insert(r.url.clone());
                }
                steps.push(SourceStep::Search {
                    id: tool.id.to_string(),
                    query,
                    results,
                    error: err,
                });
            } else if name == "webfetch" {
                if let Some(url) = input.get("url").and_then(|v| v.as_str())
                    && let Some(src) = parse_source(url)
                {
                    let pq = path_and_query(&src.url);
                    unique.insert(src.url.clone());
                    steps.push(SourceStep::Fetch {
                        id: tool.id.to_string(),
                        source: src,
                        path_query: pq,
                        error: err,
                    });
                }
            }
        }
    }
    (steps, unique.len())
}

fn letter_tile(site: &str) -> El {
    let mut h: usize = 5381;
    for b in site.bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as usize);
    }
    let bg = rune::color::hex(TILE_COLORS[h % TILE_COLORS.len()]).unwrap_or(Color::TRANSPARENT);
    let ch = site
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "?".to_owned());
    el().size(18.0, 18.0)
        .radius(5.0)
        .fill(bg)
        .center()
        .child(text(ch).font(LETTER_STYLE).color(rune::color::hex("#ffffff").unwrap_or(Color::TRANSPARENT)))
}

pub fn enabled(app: &App) -> bool {
    app.settings.sources()
}

pub fn open_link(app: &mut App, href: &str, tx: &mut Tx) -> bool {
    if !enabled(app) {
        return false;
    }
    let Some(msg_id) = href.strip_prefix(LINK_PREFIX) else {
        return false;
    };
    let key = format!("{PLUGIN}:{msg_id}");
    app.open_side_tab(&key, Some(SessionPane::Side), false, false, tx);
    true
}

pub fn panel_registration() -> PanelRegistration {
    PanelRegistration::new(PLUGIN, 40, SessionPane::Side, true)
}

pub fn panel_list(app: &App, ctx: &PanelSessionCtx<'_>) -> Vec<PanelTabDesc> {
    if !enabled(app) {
        return Vec::new();
    }
    ctx.open_ids
        .iter()
        .map(|id| {
            let (_, count) = collect_turn_sources(app, ctx.session_id, id);
            let title = if count > 0 {
                format!("{} · {count}", title_word())
            } else {
                title_word().to_owned()
            };
            let mut desc = PanelTabDesc::new(id.clone(), title).icon(&ic::GLOBE);
            desc.closable = CloseButtonMode::Standard;
            desc
        })
        .collect()
}

pub fn panel_render(app: &App, p: &Pal, ctx: &PanelViewCtx<'_>) -> El {
    if !enabled(app) {
        return col();
    }
    let (steps, count) = collect_turn_sources(app, ctx.session_id, &ctx.tab.id);
    let ru = is_ru();

    let header_title = if count > 0 {
        format!("{} · {count}", title_word())
    } else {
        title_word().to_owned()
    };

    let mut list = col().key("sources-list").w_full().px(14.0).py(12.0).gap(6.0);
    if steps.is_empty() {
        list = list.child(
            text(if ru {
                "В этом ответе нет веб-источников"
            } else {
                "No web sources in this turn"
            })
            .font(SUB_STYLE)
            .color(p.muted),
        );
    }

    for step in steps {
        match step {
            SourceStep::Search { id, query, results, error } => {
                let open = is_expanded(&id);
                let expandable = !results.is_empty();
                let count_label = if expandable {
                    results.len().to_string()
                } else if ru {
                    "0".to_owned()
                } else {
                    "0".to_owned()
                };
                let step_id = id.clone();
                let mut hdr = row()
                    .key(format!("sources-step-{id}"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(8.0)
                    .center_y()
                    .radius(8.0)
                    .fill(p.layer1)
                    .border(1.0, p.border)
                    .child(icon(&ic::MAGNIFYING_GLASS, 14.0).color(p.muted))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(if query.is_empty() { title_word().to_owned() } else { query }).font(TITLE_STYLE).color(p.text).truncate())
                            .children(error.map(|e| text(e).font(SUB_STYLE).color(p.danger).truncate())),
                    )
                    .child(text(count_label).font(COUNT_STYLE).color(p.muted));
                if expandable {
                    hdr = hdr
                        .hover(p.layer2)
                        .cursor(Cursor::Pointer)
                        .on_press(move |_s: &mut App, tx: &mut Tx| {
                            toggle_expand(&step_id);
                            tx.instant();
                        });
                }
                list = list.child(hdr);

                if open && expandable {
                    let mut group = col().w_full().pl(16.0).gap(4.0);
                    for (ri, item) in results.into_iter().enumerate() {
                        let url = item.url.clone();
                        let label = if item.title.is_empty() {
                            item.url.clone()
                        } else {
                            item.title.clone()
                        };
                        let r = row()
                            .key(format!("sources-res-{id}-{ri}"))
                            .w_full()
                            .px(8.0)
                            .py(6.0)
                            .gap(8.0)
                            .center_y()
                            .radius(7.0)
                            .hover(p.layer1)
                            .cursor(Cursor::Pointer)
                            .child(letter_tile(&item.site))
                            .child(
                                col()
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .gap(1.0)
                                    .child(text(label).font(TITLE_STYLE).color(p.text).truncate())
                                    .child(text(item.site).font(SUB_STYLE).color(p.muted).truncate()),
                            )
                            .on_press(move |_s: &mut App, tx: &mut Tx| {
                                crate::open_in::open_external(tx, &url);
                            });
                        group = group.child(r);
                    }
                    list = list.child(group);
                }
            }
            SourceStep::Fetch { id, source, path_query, error } => {
                let url = source.url.clone();
                let r = row()
                    .key(format!("sources-step-{id}"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(8.0)
                    .center_y()
                    .radius(8.0)
                    .fill(p.layer1)
                    .border(1.0, p.border)
                    .hover(p.layer2)
                    .cursor(Cursor::Pointer)
                    .child(letter_tile(&source.site))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(source.site).font(TITLE_STYLE).color(p.text).truncate())
                            .children((!path_query.is_empty()).then(|| text(path_query).font(SUB_STYLE).color(p.muted).truncate()))
                            .children(error.map(|e| text(e).font(SUB_STYLE).color(p.danger).truncate())),
                    )
                    .on_press(move |_s: &mut App, tx: &mut Tx| {
                        crate::open_in::open_external(tx, &url);
                    });
                list = list.child(r);
            }
        }
    }

    let scroll = session_view::scroller::scroller("sources-panel-scroll")
        .build::<App>(p, col().w_full().grow(1.0).min_h(0.0), list);

    col()
        .key("sources-panel-root")
        .w_full()
        .h_full()
        .child(
            row()
                .w_full()
                .h(44.0)
                .px(16.0)
                .gap(8.0)
                .center_y()
                .child(icon(&ic::GLOBE, 15.0).color(p.muted))
                .child(text(header_title).font(TITLE_STYLE).color(p.text))
                .child(spacer()),
        )
        .child(el().w_full().h(1.0).fill(p.border))
        .child(scroll)
}

pub fn closed_info() -> ClosedTabInfo {
    ClosedTabInfo::Deny
}

pub fn panel_version(_app: &App) -> u64 {
    UI_GEN.load(Ordering::Relaxed)
}
