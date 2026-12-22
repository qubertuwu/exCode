// eXCode Home overview card: KPI, heatmap, book comparison and models tab.
"use strict";
const common = require("./common.js");

const RUNTIMES = new WeakMap();
const MODEL_COLORS = ["#3b82f6", "#a855f7", "#14b8a6", "#f97316", "#ec4899", "#6366f1", "#eab308", "#f43f5e"];
const HEAT_RAMP = ["#31343e", "#2d426e", "#3b5d9e", "#4d79cf", "#6d98f2", "#8eb4ff"];

function runtimeFor(ctx) {
    let rt = RUNTIMES.get(ctx);
    if (!rt) {
        const signal = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
        rt = { tab: "overview", period: "all", signal: signal, redraw: function () { if (signal && typeof signal.Fire === "function") { try { signal.Fire(); } catch (_e) { /* ignore */ } } } };
        RUNTIMES.set(ctx, rt);
    }
    return rt;
}

function loadSessions(ctx, props) {
    const sessions = common.service(ctx, "Sessions");
    if (!sessions || typeof sessions.List !== "function") return [];
    try {
        const opts = {};
        opts.server = props && props.server ? props.server : "*";
        if (props && props.directory) opts.directory = props.directory;
        const list = sessions.List(opts);
        return Array.isArray(list) ? list : [];
    } catch (_e) {
        try {
            const list = sessions.List();
            return Array.isArray(list) ? list : [];
        } catch (_e2) { return []; }
    }
}

function filterPeriod(list, period) {
    if (period === "all") return list;
    const days = period === "7" ? 7 : 30;
    const cutoff = Date.now() - days * 86400000;
    return list.filter(function (s) { return common.sessionMs(s) >= cutoff; });
}

function shortModel(raw) {
    const s = String(raw || "").trim();
    if (!s) return "—";
    const tail = s.split("/").pop() || s;
    const clean = tail.replace(/^claude-/, "").replace(/-\d{8}$/, "");
    return clean.length > 14 ? clean.slice(0, 13) + "…" : clean;
}

function computeStats(sessions) {
    let messages = 0;
    let tokens = 0;
    const days = {};
    const hours = new Array(24).fill(0);
    const models = {};
    for (let i = 0; i < sessions.length; i++) {
        const s = sessions[i] || {};
        messages += Math.max(0, common.num(s.messages));
        const t = common.tokensOf(s.usage);
        tokens += t;
        const ms = common.sessionMs(s);
        if (ms > 0) {
            const d = new Date(ms);
            const key = common.localDayKey(d);
            days[key] = (days[key] || 0) + t;
            hours[d.getHours()] += 1;
        }
        const model = s.modelId || s.providerId || "";
        if (model) {
            if (!models[model]) models[model] = { name: model, tokens: 0, sessions: 0 };
            models[model].tokens += t;
            models[model].sessions += 1;
        }
    }
    let peakHour = -1;
    let peakCount = 0;
    for (let h = 0; h < 24; h++) {
        if (hours[h] > peakCount) { peakCount = hours[h]; peakHour = h; }
    }
    let fav = "—";
    let favCount = -1;
    Object.keys(models).forEach(function (k) {
        if (models[k].sessions > favCount) { favCount = models[k].sessions; fav = shortModel(k); }
    });
    return {
        sessions: sessions.length,
        messages: messages,
        tokens: tokens,
        days: Object.keys(days).length,
        dayTokens: days,
        peakHour: peakHour >= 0 ? String(peakHour).padStart(2, "0") + ":00" : "—",
        favModel: fav,
        models: Object.keys(models).map(function (k) { return models[k]; }).sort(function (a, b) { return b.tokens - a.tokens; }),
    };
}

function buildHeatmap(ui, stats, dark, ctx) {
    const now = new Date();
    const cols = 26;
    const rows = 7;
    const ramp = HEAT_RAMP;
    const peak = Object.keys(stats.dayTokens).reduce(function (m, k) { return Math.max(m, stats.dayTokens[k]); }, 0);
    const columns = [];
    for (let c = 0; c < cols; c++) {
        const cells = [];
        for (let r = 0; r < rows; r++) {
            const offset = (cols - 1 - c) * 7 + (rows - 1 - r);
            const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - offset);
            const key = common.localDayKey(d);
            const tokens = stats.dayTokens[key] || 0;
            const level = tokens <= 0 || peak <= 0 ? 0 : common.clamp(Math.ceil((tokens / peak) * 5), 1, 5);
            const tip = common.isRu(ctx) ? (key + " · " + common.fmtInt(tokens) + " токенов") : (key + " · " + common.fmtInt(tokens) + " tokens");
            cells.push(ui.box({
                key: "excode.home.heat." + key,
                w: 12, h: 12, radius: 3,
                fill: ui.hex(ramp[level]),
                help: tip,
                helpSide: "top",
                shrink: false,
            }));
        }
        columns.push(ui.col({ key: "excode.home.heatcol." + c, gap: 3, shrink: false }, cells));
    }
    return ui.col({
        key: "excode.home.heatmap",
        gap: 6,
        w: "full",
        align: "start",
    }, [
        ui.row({ key: "excode.home.heatgrid", gap: 3, align: "start" }, columns),
    ]);
}

function kpiTile(ui, key, label, value, tok) {
    return ui.col({
        key: "excode.home.kpi." + key,
        grow: 1,
        minW: 0,
        gap: 4,
        px: 10, py: 8,
        radius: 8,
        fill: ui.hex(tok.tileBg),
        border: ui.hex(tok.tileBorder),
        borderWidth: 1,
    }, [
        ui.text(label, { key: "excode.home.kpi." + key + ".l", size: 11, color: ui.hex(tok.muted), noWrap: true }),
        ui.text(String(value), { key: "excode.home.kpi." + key + ".v", size: 14, weight: "semibold", color: ui.hex(tok.text), tabular: true, noWrap: true, truncate: true }),
    ]);
}

function renderOverview(ui, ctx, snapshot, stats, tok, dark) {
    const ru = common.isRu(ctx);
    const row1 = ui.row({ key: "excode.home.kpi.row1", gap: 6, w: "full" }, [
        kpiTile(ui, "sessions", ru ? "Сеансы" : "Sessions", common.fmtInt(stats.sessions), tok),
        kpiTile(ui, "messages", ru ? "Сообщения" : "Messages", common.fmtTokens(stats.messages), tok),
        kpiTile(ui, "tokens", ru ? "Всего токенов" : "Total tokens", common.fmtTokens(stats.tokens), tok),
    ]);
    const row2 = ui.row({ key: "excode.home.kpi.row2", gap: 6, w: "full" }, [
        kpiTile(ui, "days", ru ? "Активные дни" : "Active days", common.fmtInt(stats.days), tok),
        kpiTile(ui, "peak", ru ? "Пиковый час" : "Peak hour", stats.peakHour, tok),
        kpiTile(ui, "model", ru ? "Любимая модель" : "Favorite model", stats.favModel, tok),
    ]);
    const book = common.bookComparison(stats.tokens);
    const bookText = ru
        ? ("Ваш объём токенов — это примерно " + common.fmtInt(book.count) + " экз. «" + book.title + "».")
        : ("Your token volume is roughly " + common.fmtInt(book.count) + " copies of \"" + book.title + "\".");
    return ui.col({ key: "excode.home.overview", gap: 12, w: "full" }, [
        ui.col({ key: "excode.home.kpi", gap: 6, w: "full" }, [row1, row2]),
        buildHeatmap(ui, stats, dark, ctx),
        ui.text(bookText, { key: "excode.home.book", size: 12, color: ui.hex(tok.muted), wrap: true }),
    ]);
}

function renderModels(ui, ctx, stats, tok) {
    const ru = common.isRu(ctx);
    if (!stats.models.length) {
        return ui.col({ key: "excode.home.models", w: "full", py: 12, align: "center" }, [
            ui.text(ru ? "Пока нет данных о моделях" : "No model usage yet", { size: 12, color: ui.hex(tok.muted) }),
        ]);
    }
    const total = Math.max(1, stats.models.reduce(function (s, m) { return s + m.tokens; }, 0));
    const rows = [];
    for (let i = 0; i < stats.models.length; i++) {
        const m = stats.models[i];
        const share = Math.max(0, Math.round((m.tokens / total) * 1000) / 10);
        const color = MODEL_COLORS[i % MODEL_COLORS.length];
        rows.push(ui.col({ key: "excode.home.model." + i, gap: 4, w: "full" }, [
            ui.row({ key: "excode.home.model." + i + ".head", w: "full", justify: "between", align: "center", gap: 8 }, [
                ui.text(shortModel(m.name), { key: "excode.home.model." + i + ".name", size: 12, weight: "medium", color: ui.hex(tok.text), truncate: true, noWrap: true, grow: 1 }),
                ui.text(share + "% · " + common.fmtTokens(m.tokens), { key: "excode.home.model." + i + ".meta", size: 11, color: ui.hex(tok.muted), tabular: true, noWrap: true, shrink: true }),
            ]),
            ui.row({ key: "excode.home.model." + i + ".track", w: "full", h: 6, radius: 999, fill: ui.hex(tok.well), clip: true, gap: 0 }, [
                ui.box({ key: "excode.home.model." + i + ".fill", h: 6, grow: Math.max(0.001, share), fill: ui.hex(color), shrink: true }),
                ui.box({ key: "excode.home.model." + i + ".rest", h: 6, grow: Math.max(0.001, 100 - share), fill: ui.hex("#00000000"), shrink: true }),
            ]),
        ]));
    }
    return ui.col({ key: "excode.home.models", gap: 10, w: "full" }, rows);
}

function tabPill(ui, key, label, active, onPress, tok) {
    return ui.box({
        key: key,
        role: "button",
        focusable: true,
        cursor: "pointer",
        px: 10, py: 3,
        radius: 999,
        fill: ui.hex(active ? tok.headerPill : "#00000000"),
        onPress: onPress,
        hover: ui.hex(active ? tok.headerPill : tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
    }, [ui.text(label, { key: key + ".t", size: 12, weight: active ? "semibold" : "medium", color: ui.hex(active ? (tok.activeText || tok.text) : tok.muted), noWrap: true })]);
}

function studioPill(ui, ctx, tok, ru) {
    return ui.box({
        key: "excode.home.studio",
        role: "button",
        label: ru ? "Открыть Claude Studio" : "Open Claude Studio",
        focusable: true,
        cursor: "pointer",
        shrink: true,
        align: "center",
        justify: "center",
        px: 10, py: 4,
        radius: 999,
        fill: ui.hex(tok.headerPill),
        border: ui.hex(tok.chipBorder),
        borderWidth: tok.cardBorderWidth ? 1 : 0,
        hover: ui.hex(tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () {
            const Layout = common.service(ctx, "Layout");
            if (Layout && typeof Layout.OpenPanel === "function") {
                try { Layout.OpenPanel("excode-hub"); } catch (err) {
                    const Console = common.service(ctx, "Console");
                    if (Console && typeof Console.Warn === "function") Console.Warn("[excode] open studio failed: " + String((err && err.message) || err));
                }
            }
        },
    }, [ui.text("✦ Studio", { key: "excode.home.studio.t", size: 12, weight: "semibold", color: ui.hex(tok.activeText || tok.text), noWrap: true })]);
}

function renderHomeCard(ui, ctx, snapshot, props) {
    if (!ui) return null;
    if (snapshot && snapshot.homeCardEnabled === false) return null;
    const rt = runtimeFor(ctx);
    const sigVersion = rt.signal && typeof rt.signal.Version === "function" ? rt.signal.Version() : 0;
    const dark = common.isDarkState(ctx, props && props.view);
    const tok = common.surfaceTokens(snapshot, dark, ctx);
    const ru = common.isRu(ctx);
    const all = filterPeriod(loadSessions(ctx, props), rt.period);
    const stats = computeStats(all);
    const brand = (snapshot && snapshot.brandName) || "eXCode";
    const greeting = ru ? "Чем займёмся?" : ("What's up next, " + brand + "?");

    const tabs = ui.row({ key: "excode.home.tabs", gap: 6, align: "center" }, [
        tabPill(ui, "excode.home.tab.overview", ru ? "Обзор" : "Overview", rt.tab === "overview", function () { rt.tab = "overview"; rt.redraw(); }, tok),
        tabPill(ui, "excode.home.tab.models", ru ? "Модели" : "Models", rt.tab === "models", function () { rt.tab = "models"; rt.redraw(); }, tok),
    ]);
    const periods = [
        { id: "all", label: ru ? "Всё" : "All" },
        { id: "30", label: ru ? "30 дн." : "30d" },
        { id: "7", label: ru ? "7 дн." : "7d" },
    ];
    const filters = ui.row({ key: "excode.home.filters", gap: 6, align: "center" }, periods.map(function (p) {
        return tabPill(ui, "excode.home.period." + p.id, p.label, rt.period === p.id, function () { rt.period = p.id; rt.redraw(); }, tok);
    }));

    const body = rt.tab === "models"
        ? renderModels(ui, ctx, stats, tok)
        : renderOverview(ui, ctx, snapshot, stats, tok, dark);

    const cardProps = {
        key: "excode.home.card",
        w: "full",
        maxW: 500,
        gap: 12,
        pad: 14,
        radius: common.cardRadius(snapshot, ctx),
        fill: ui.hex(tok.cardBg),
        border: ui.hex(tok.cardBorder),
        borderWidth: tok.cardBorderWidth,
    };
    const card = ui.col(cardProps, [
        ui.row({ key: "excode.home.header", w: "full", justify: "between", align: "center", gap: 8 }, [tabs, filters]),
        body,
    ]);

    return ui.col({
        key: "excode.home-card",
        w: "full",
        align: "center",
        py: 8,
        gap: 12,
    }, [
        ui.col({ key: "excode.home.inner", w: "full", maxW: 500, gap: 12 }, [
            ui.row({ key: "excode.home.greeting", gap: 10, align: "center", justify: "between", w: "full" }, [
                ui.row({ key: "excode.home.greeting.left", gap: 10, align: "center", shrink: true, minW: 0 }, [
                    ui.box({ key: "excode.home.marker", w: 8, h: 8, radius: 999, fill: ui.hex(tok.accent), shrink: false }),
                    ui.text(greeting, { key: "excode.home.greeting.t", size: 22, weight: "bold", color: ui.hex(tok.text), noWrap: true, truncate: true }),
                ]),
                studioPill(ui, ctx, tok, ru),
            ]),
            card,
        ]),
    ]);
}

function homeCardVersion(ctx) {
    const rt = runtimeFor(ctx);
    return rt.signal && typeof rt.signal.Version === "function" ? rt.signal.Version() : 0;
}

module.exports = { renderHomeCard: renderHomeCard, homeCardVersion: homeCardVersion };
