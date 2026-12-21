// eXCode usage heatmap: compact 7-row activity grid (12 weeks, or 8 in compact
// sidebar mode) built from live Sessions data merged with persisted daily
// totals in `stateVal.heatmapDays`. Five intensity levels (0..4) use a
// theme-aware blue ramp adapted from Claude Studio's heat grid.
"use strict";

const DEFAULT_WEEKS = 12, COMPACT_WEEKS = 8, MAX_WEEKS = 26, DAY_RE = /^\d{4}-\d{2}-\d{2}$/;
const RAMP = {
    dark: ["#242935", "#253a63", "#2f559f", "#4478dc", "#7fa6ff"],
    light: ["#eef2f8", "#d6e0fb", "#aec2f8", "#7f9df3", "#4d6bfe"],
};

function service(ctx, name) {
    try { return ctx && typeof ctx.GetService === "function" ? ctx.GetService(name) : null; } catch (_e) { return null; }
}

function isDark(ctx) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.IsDark === "function") {
        try { return Boolean(Theme.IsDark()); } catch (_e) { /* default */ }
    }
    return true;
}

function isRu(ctx) {
    const I18n = service(ctx, "I18n");
    if (!I18n || typeof I18n.Locale !== "function") return true;
    try {
        const loc = I18n.Locale();
        const id = String((loc && (loc.id || loc.locale || loc.code)) || "").toLowerCase();
        return id.indexOf("ru") === 0;
    } catch (_e) { return true; }
}

function t(ctx, key, ru, en) {
    const I18n = service(ctx, "I18n");
    if (I18n && typeof I18n.Has === "function" && typeof I18n.T === "function") {
        try {
            if (I18n.Has(key)) { const v = I18n.T(key); if (typeof v === "string" && v) return v; }
        } catch (_e) { /* fall through */ }
    }
    return isRu(ctx) ? ru : en;
}

function asState(stateVal) {
    if (!stateVal) return {};
    try {
        if (typeof stateVal.Get === "function") { const v = stateVal.Get(); return v && typeof v === "object" ? v : {}; }
        if (typeof stateVal === "string") { const v = JSON.parse(stateVal); return v && typeof v === "object" ? v : {}; }
    } catch (_e) { return {}; }
    return typeof stateVal === "object" ? stateVal : {};
}

function num(v) { const n = Number(v); return Number.isFinite(n) && n > 0 ? n : 0; }

function toMs(raw) {
    let n = Number(raw);
    if (!Number.isFinite(n) || n <= 0) return 0;
    if (n < 1e11) n *= 1000; // tolerate epoch seconds from older records
    return n;
}

function pad2(n) { return n < 10 ? "0" + n : String(n); }
function dayKeyFromDate(d) { return d.getFullYear() + "-" + pad2(d.getMonth() + 1) + "-" + pad2(d.getDate()); }

function dayKey(ms) {
    const tms = toMs(ms);
    if (!tms) return null;
    const d = new Date(tms);
    return Number.isNaN(d.getTime()) ? null : dayKeyFromDate(d);
}

function blankDay() { return { tokens: 0, sessions: 0, messages: 0, cost: 0 }; }

function bump(map, key, field, amount) {
    if (!key || !(amount > 0)) return;
    if (!map[key]) map[key] = blankDay();
    map[key][field] += amount;
}

function tokensOf(session) {
    const u = session && session.usage;
    if (!u || typeof u !== "object") return 0;
    return num(u.input) + num(u.output) + num(u.reasoning) + num(u.cacheRead) + num(u.cacheWrite);
}

function parsePersistedDay(raw) {
    if (raw === null || raw === undefined) return null;
    if (typeof raw === "number" || typeof raw === "string") {
        if (typeof raw === "string" && raw.trim() === "") return null;
        return { tokens: num(raw), sessions: 0, messages: 0, cost: 0 };
    }
    if (typeof raw !== "object") return null;
    const tokensRaw = raw.tokens !== undefined ? raw.tokens : (raw.totalTokens !== undefined ? raw.totalTokens : raw.count);
    return {
        tokens: num(tokensRaw),
        sessions: num(raw.sessions !== undefined ? raw.sessions : raw.sessionCount),
        messages: num(raw.messages !== undefined ? raw.messages : raw.messageCount),
        cost: num(raw.cost),
    };
}

function mergePersisted(days, persisted) {
    if (!persisted) return;
    if (typeof persisted === "string") {
        try { persisted = JSON.parse(persisted); } catch (_e) { return; }
    }
    if (!persisted || typeof persisted !== "object") return;
    const keys = Object.keys(persisted);
    for (let i = 0; i < keys.length; i++) {
        const key = keys[i];
        if (!DAY_RE.test(key)) continue;
        const p = parsePersistedDay(persisted[key]);
        if (!p) continue;
        const live = days[key] || blankDay();
        // Max-merge keeps repeated collect/store cycles idempotent (no double counting).
        days[key] = {
            tokens: Math.max(live.tokens, p.tokens),
            sessions: Math.max(live.sessions, p.sessions),
            messages: Math.max(live.messages, p.messages),
            cost: Math.max(live.cost, p.cost),
        };
    }
}

function sessionsList(ctx) {
    const Sessions = service(ctx, "Sessions");
    if (!Sessions || typeof Sessions.List !== "function") return [];
    try { const all = Sessions.List({ server: "*" }); if (Array.isArray(all)) return all; } catch (_e) { /* fall back */ }
    try { const active = Sessions.List(); return Array.isArray(active) ? active : []; } catch (_e) { return []; }
}

function addSession(days, session) {
    if (!session || typeof session !== "object") return;
    const createdMs = toMs(session.created), updatedMs = toMs(session.updated), usageMs = toMs(session.usageCreated);
    const createdKey = dayKey(createdMs || updatedMs), updatedKey = dayKey(updatedMs || createdMs);
    const tokenKey = dayKey(usageMs || updatedMs || createdMs);
    bump(days, createdKey, "sessions", 1);
    bump(days, updatedKey || createdKey, "messages", num(session.messages));
    bump(days, tokenKey, "tokens", tokensOf(session));
    bump(days, updatedKey || tokenKey, "cost", num(session.cost));
}

function clamp(n, lo, hi) { return n < lo ? lo : n > hi ? hi : n; }

function levelOf(day, peakTokens, peakActivity) {
    if (!day) return 0;
    const tokens = day.tokens || 0;
    const activity = (day.sessions || 0) + (day.messages || 0);
    if (peakTokens > 0 && tokens > 0) return clamp(Math.ceil((tokens / peakTokens) * 4), 1, 4);
    if (peakTokens === 0 && peakActivity > 0 && activity > 0) return clamp(Math.ceil((activity / peakActivity) * 4), 1, 4);
    if (tokens <= 0 && activity > 0) return 1;
    return day.cost > 0 ? 1 : 0;
}

function buildGrid(days, weeks, nowMs) {
    const today = new Date(Number.isFinite(nowMs) ? nowMs : Date.now());
    today.setHours(0, 0, 0, 0);
    const end = new Date(today.getTime());
    end.setDate(end.getDate() + (6 - end.getDay()));
    const start = new Date(end.getTime());
    start.setDate(start.getDate() - (weeks * 7 - 1));

    const meta = [];
    let peakTokens = 0, peakActivity = 0;
    for (let c = 0; c < weeks; c++) {
        for (let r = 0; r < 7; r++) {
            const d = new Date(start.getTime());
            d.setDate(start.getDate() + c * 7 + r);
            const key = dayKeyFromDate(d);
            const day = days[key] || blankDay();
            if (day.tokens > peakTokens) peakTokens = day.tokens;
            const activity = day.sessions + day.messages;
            if (activity > peakActivity) peakActivity = activity;
            meta.push({ key: key, day: day, future: d.getTime() > today.getTime() });
        }
    }

    const cells = [];
    const summary = { sessions: 0, messages: 0, tokens: 0, cost: 0, activeDays: 0, peakDate: null, peakTokens: 0 };
    for (let i = 0; i < meta.length; i++) {
        const m = meta[i], day = m.day || blankDay();
        const level = m.future ? 0 : levelOf(day, peakTokens, peakActivity);
        cells.push({ date: m.key, tokens: day.tokens, messages: day.messages, sessions: day.sessions, cost: day.cost, level: level, future: m.future });
        if (!m.future) {
            summary.sessions += day.sessions;
            summary.messages += day.messages;
            summary.tokens += day.tokens;
            summary.cost += day.cost;
            if (level > 0) summary.activeDays += 1;
            if (day.tokens > summary.peakTokens) { summary.peakTokens = day.tokens; summary.peakDate = m.key; }
        }
    }
    summary.cost = Math.round(summary.cost * 10000) / 10000;
    return {
        cells: cells, summary: summary, peakTokens: peakTokens,
        startDate: dayKeyFromDate(start), endDate: dayKeyFromDate(end),
    };
}

function collectHeatmapData(ctx, stateVal, opts) {
    opts = opts || {};
    const state = asState(stateVal);
    const weeks = clamp(Math.round(Number(opts.weeks) || DEFAULT_WEEKS), 4, MAX_WEEKS);
    const days = {}, sessions = sessionsList(ctx);
    for (let i = 0; i < sessions.length; i++) addSession(days, sessions[i]);
    mergePersisted(days, state.heatmapDays);
    const grid = buildGrid(days, weeks, Number.isFinite(opts.now) ? opts.now : Date.now());
    return {
        rows: 7, weeks: weeks, cells: grid.cells, days: days, summary: grid.summary,
        peak: grid.peakTokens, peakTokens: grid.peakTokens, startDate: grid.startDate, endDate: grid.endDate,
    };
}

function formatCount(n) {
    const v = Number(n) || 0;
    if (v >= 1e9) return (v / 1e9).toFixed(1).replace(/\.0$/, "") + "B";
    if (v >= 1e6) return (v / 1e6).toFixed(1).replace(/\.0$/, "") + "M";
    if (v >= 1e3) return (v / 1e3).toFixed(1).replace(/\.0$/, "") + "k";
    return String(Math.round(v));
}

function cellTooltip(cell, ru) {
    return cell.date + ": " + formatCount(cell.tokens) + (ru ? " токенов" : " tokens");
}

function renderGrid(ui, data, opts, pal, ru) {
    const compact = opts.compact === true;
    const size = compact ? 9 : 11, gap = compact ? 2 : 3, radius = compact ? 2 : 3;
    const cols = [];
    for (let w = 0; w < data.weeks; w++) {
        const cells = [];
        for (let r = 0; r < 7; r++) {
            const cell = data.cells[w * 7 + r];
            if (!cell) continue;
            const tip = cellTooltip(cell, ru);
            cells.push(ui.box({
                key: "c-" + cell.date, w: size, h: size, radius: radius, shrink: false,
                fill: ui.hex(pal.ramp[clamp(cell.level, 0, 4)]), opacity: cell.future ? 0.4 : 1,
                help: tip, helpSide: "top", role: "img", label: tip,
            }));
        }
        cols.push(ui.col({ key: "w-" + w, gap: gap, shrink: false }, cells));
    }
    return ui.row({ key: "grid", gap: gap, align: "start", shrink: true }, cols);
}

function renderLegend(ui, pal, ru) {
    const swatches = [];
    for (let i = 0; i < 5; i++) {
        swatches.push(ui.box({ key: "l-" + i, w: 8, h: 8, radius: 2, shrink: false, fill: ui.hex(pal.ramp[i]) }));
    }
    return ui.row({ key: "legend", gap: 5, align: "center", shrink: true }, [
        ui.text(ru ? "Меньше" : "Less", { key: "l0", size: 10, color: ui.hex(pal.muted), noWrap: true, lineHeight: 14 }),
        ui.row({ key: "swatches", gap: 2, align: "center", shrink: true }, swatches),
        ui.text(ru ? "Больше" : "More", { key: "l1", size: 10, color: ui.hex(pal.muted), noWrap: true, lineHeight: 14 }),
    ]);
}

function renderHeatmap(ui, ctx, stateVal, opts) {
    if (!ui) return null;
    opts = opts || {};
    if (opts.enabled === false) return null;
    const state = asState(stateVal);
    if (state.heatmapEnabled === false || state.heatmap === false || state.heatmapHidden === true) return null;

    const compact = opts.compact === true || state.heatmapCompact === true;
    const weeks = opts.weeks !== undefined
        ? clamp(Math.round(Number(opts.weeks) || DEFAULT_WEEKS), 4, MAX_WEEKS)
        : (compact ? COMPACT_WEEKS : DEFAULT_WEEKS);
    const data = collectHeatmapData(ctx, state, { weeks: weeks, now: opts.now });
    const dark = isDark(ctx), ru = isRu(ctx);
    const pal = {
        ramp: dark ? RAMP.dark : RAMP.light, bg: dark ? "#1b1e26" : "#ffffff",
        border: dark ? "#2c3038" : "#e3e6ef", title: dark ? "#f4f9ff" : "#131416", muted: dark ? "#88929f" : "#646871",
    };
    const title = opts.title !== undefined ? String(opts.title) : t(ctx, "excode.heatmap.title", "Активность", "Activity");
    const period = ru ? data.weeks + " нед." : data.weeks + (data.weeks === 1 ? " wk" : " wks");
    const summaryText = ru
        ? data.summary.sessions + " сессий · " + formatCount(data.summary.tokens) + " токенов"
        : data.summary.sessions + " sessions · " + formatCount(data.summary.tokens) + " tokens";

    const header = ui.row({ key: "head", align: "center", justify: "between", gap: 8, shrink: true }, [
        ui.row({ key: "title", align: "center", gap: 5, shrink: true }, [
            ui.text(title, { key: "t", size: compact ? 11 : 12, weight: "medium", color: ui.hex(pal.title), noWrap: true, lineHeight: 16 }),
            ui.text(period, { key: "p", size: 10, color: ui.hex(pal.muted), noWrap: true, lineHeight: 14 }),
        ]),
        compact ? null : ui.text(summaryText, { key: "sum", size: 10, color: ui.hex(pal.muted), noWrap: true, tabular: true, lineHeight: 14 }),
    ].filter(Boolean));

    const children = [header, renderGrid(ui, data, { compact: compact }, pal, ru)];
    if (compact) {
        children.push(ui.text(summaryText, { key: "sum-compact", size: 10, color: ui.hex(pal.muted), noWrap: true, tabular: true, lineHeight: 14 }));
    } else {
        children.push(renderLegend(ui, pal, ru));
    }

    return ui.col({
        key: opts.key || "excode-heatmap", gap: 6, pad: compact ? 6 : 8, px: compact ? 7 : 10,
        radius: 10, shrink: true, fill: ui.hex(pal.bg), border: ui.hex(pal.border), borderWidth: 1,
        role: "group", label: title + " · " + summaryText,
    }, children);
}

module.exports = { collectHeatmapData: collectHeatmapData, renderHeatmap: renderHeatmap };
