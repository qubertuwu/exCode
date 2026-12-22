// Shared helpers for the eXCode v0.3.0 plugin modules.
"use strict";

function service(ctx, name) {
    try { return ctx && typeof ctx.GetService === "function" ? ctx.GetService(name) : null; } catch (_e) { return null; }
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

function isDarkState(ctx, view) {
    if (view && typeof view.dark === "boolean") return view.dark;
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.IsDark === "function") {
        try { return Boolean(Theme.IsDark()); } catch (_e) { /* ignore */ }
    }
    return true;
}

function clamp(v, lo, hi) {
    const n = Number(v);
    if (!isFinite(n)) return lo;
    return n < lo ? lo : (n > hi ? hi : n);
}

function num(v, fallback) {
    const n = Number(v);
    return isFinite(n) ? n : (fallback || 0);
}

function parseSkin(raw) {
    let key = String(raw == null ? "" : raw).trim().toLowerCase().replace(/_/g, "-");
    if (!key) return null;
    const colon = key.lastIndexOf(":");
    if (colon >= 0) key = key.slice(colon + 1);
    if (key.indexOf("excode-") === 0) key = key.slice(7);
    if (key === "material-you" || key === "materialyou" || key === "m3" || key === "material") return "material-you";
    if (key === "liquid-glass" || key === "liquidglass" || key === "glass") return "liquid-glass";
    if (key === "original" || key === "antigravity") return "original";
    return null;
}

function envSkinOverride(ctx) {
    const System = service(ctx, "System");
    if (System && typeof System.SkinOverride === "function") {
        try {
            const parsed = parseSkin(System.SkinOverride());
            if (parsed) return parsed;
        } catch (_e) { /* ignore */ }
    }
    return null;
}

function currentThemeId(ctx) {
    const Theme = service(ctx, "Theme");
    if (!Theme || typeof Theme.Current !== "function") return "";
    try {
        const cur = Theme.Current();
        if (typeof cur === "string") return cur;
        if (cur && typeof cur === "object") return String(cur.id || cur.name || "");
    } catch (_e) { /* ignore */ }
    return "";
}

function skinId(snapshot, ctx) {
    const env = envSkinOverride(ctx);
    if (env) return env;
    const themed = parseSkin(currentThemeId(ctx));
    if (themed === "material-you" || themed === "liquid-glass") return themed;
    const active = parseSkin(snapshot && snapshot.activeTheme);
    if (active === "material-you" || active === "liquid-glass") return active;
    return parseSkin(snapshot && snapshot.skin) || "original";
}

function skinMode(snapshot, ctx) {
    const id = skinId(snapshot, ctx);
    if (id === "material-you") return 1;
    if (id === "liquid-glass") return 2;
    return 0;
}

function skinMeta(snapshot, ctx) {
    const id = skinId(snapshot, ctx);
    return {
        id: id,
        mode: skinMode(snapshot, ctx),
        isOriginal: id === "original",
        isM3: id === "material-you",
        isGlass: id === "liquid-glass",
        nameRu: id === "original" ? "Original / Claude Studio" : (id === "material-you" ? "Material You (M3)" : "Apple Liquid Glass"),
        nameEn: id === "original" ? "Original / Claude Studio" : (id === "material-you" ? "Material You (M3)" : "Apple Liquid Glass"),
        short: id === "original" ? "Original" : (id === "material-you" ? "M3" : "Glass"),
    };
}

function surfaceTokens(snapshot, dark, ctx) {
    const skin = skinId(snapshot, ctx);
    if (skin === "material-you") {
        return dark ? {
            cardBg: "#211f26", cardBorder: "#00000000", cardBorderWidth: 0,
            tileBg: "#2b2930", tileBorder: "#3a3740", headerPill: "#4a4458", activeText: "#e8def8",
            text: "#e6e0e9", muted: "#cac4d0", subtle: "#938f99",
            well: "#141218", divider: "#332f38", chipBg: "#2b2930", chipBorder: "#3c3844",
            popoverBg: "#211f26", popoverBorder: "#3c3844",
        } : {
            cardBg: "#f7f2fa", cardBorder: "#00000000", cardBorderWidth: 0,
            tileBg: "#ece6f0", tileBorder: "#ddd6e2", headerPill: "#e8def8", activeText: "#1d192b",
            text: "#1d1b20", muted: "#49454f", subtle: "#625b71",
            well: "#fef7ff", divider: "#e7e0ec", chipBg: "#ece6f0", chipBorder: "#d8d0dc",
            popoverBg: "#f7f2fa", popoverBorder: "#d8d0dc",
        };
    }
    if (skin === "liquid-glass") {
        return dark ? {
            cardBg: "#12233dd9", cardBorder: "#c8e8ff4d", cardBorderWidth: 1,
            tileBg: "#1b2c48cc", tileBorder: "#c8e8ff2e", headerPill: "#38bdf838", activeText: "#f4f9ff",
            text: "#f4f9ff", muted: "#a9bdd6", subtle: "#8fa3bd",
            well: "#081224", divider: "#c8e8ff1f", chipBg: "#1b2c48cc", chipBorder: "#c8e8ff33",
            popoverBg: "#12233dd9", popoverBorder: "#c8e8ff4d",
        } : {
            cardBg: "#ffffffcc", cardBorder: "#ffffffff", cardBorderWidth: 1,
            tileBg: "#eaf3ffcc", tileBorder: "#ffffff", headerPill: "#38bdf829", activeText: "#061322",
            text: "#0b1b2b", muted: "#4f6275", subtle: "#5f7183",
            well: "#f8fbff", divider: "#ffffffb3", chipBg: "#ffffffcc", chipBorder: "#ffffff",
            popoverBg: "#ffffffcc", popoverBorder: "#ffffffff",
        };
    }
    return dark ? {
        cardBg: "#1f2128", cardBorder: "#30343e", cardBorderWidth: 1,
        tileBg: "#2a2d36", tileBorder: "#383c48", headerPill: "#353842",
        text: "#f4f9ff", muted: "#949aa6", subtle: "#88929f",
        well: "#181a20", divider: "#252832", chipBg: "#242731", chipBorder: "#3a3f4d",
        popoverBg: "#1b1b24", popoverBorder: "#3a384c",
    } : {
        cardBg: "#ffffff", cardBorder: "#d4d8e3", cardBorderWidth: 1,
        tileBg: "#f3f5fa", tileBorder: "#dfe3ec", headerPill: "#e7ebf3",
        text: "#131416", muted: "#646871", subtle: "#6c727c",
        well: "#f7f9ff", divider: "#e3e6ef", chipBg: "#ffffff", chipBorder: "#d4d8e3",
        popoverBg: "#ffffff", popoverBorder: "#d4d8e3",
    };
}

function cardRadius(snapshot, ctx) {
    const id = skinId(snapshot, ctx);
    if (id === "material-you") return 20;
    if (id === "liquid-glass") return 18;
    return 12;
}

function tokensOf(usage) {
    if (!usage || typeof usage !== "object") return 0;
    return Math.max(0, num(usage.input)) + Math.max(0, num(usage.output)) +
        Math.max(0, num(usage.reasoning)) + Math.max(0, num(usage.cacheRead)) + Math.max(0, num(usage.cacheWrite));
}

function fmtTokens(n) {
    const v = Math.max(0, num(n));
    if (v >= 1000000) return (v / 1000000).toFixed(1) + "M";
    if (v >= 10000) return Math.round(v / 1000) + "K";
    if (v >= 1000) return (v / 1000).toFixed(1) + "K";
    return String(Math.round(v));
}

function fmtK(n) {
    return (Math.max(0, num(n)) / 1000).toFixed(1) + "K";
}

function fmtInt(n) {
    return String(Math.round(Math.max(0, num(n))));
}

function dayKeyFromMs(ms) {
    const n = Number(ms);
    if (!isFinite(n) || n <= 0) return "";
    const d = new Date(n);
    return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");
}

function localDayKey(d) {
    return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");
}

function sessionMs(session) {
    const direct = num(session && (session.updated || session.created || session.usageCreated || session.windowStart), 0);
    if (direct > 0) return direct;
    const ms = Date.parse(session && session.updated || session && session.created || "");
    return isFinite(ms) ? ms : 0;
}

const HOME_BOOKS = [
    { title: "Tao Te Ching", tokens: 7607 },
    { title: "The Yellow Wallpaper", tokens: 7778 },
    { title: "The Metamorphosis", tokens: 27557 },
    { title: "Dr. Jekyll and Mr. Hyde", tokens: 34713 },
    { title: "Alice in Wonderland", tokens: 37248 },
    { title: "Animal Farm", tokens: 39000 },
    { title: "A Christmas Carol", tokens: 40306 },
    { title: "The Call of the Wild", tokens: 42383 },
    { title: "The Time Machine", tokens: 42817 },
    { title: "The Wizard of Oz", tokens: 51004 },
    { title: "Heart of Darkness", tokens: 52163 },
    { title: "Faust", tokens: 53930 },
    { title: "The Turn of the Screw", tokens: 57484 },
    { title: "Aesop's Fables", tokens: 60707 },
    { title: "Peter Pan", tokens: 63821 },
    { title: "The Great Gatsby", tokens: 65763 },
    { title: "The Prince", tokens: 66670 },
    { title: "The Invisible Man", tokens: 68163 },
    { title: "Andersen's Fairy Tales", tokens: 73931 },
    { title: "The War of the Worlds", tokens: 80168 },
    { title: "Beyond Good and Evil", tokens: 89836 },
    { title: "White Fang", tokens: 96418 },
    { title: "Meditations", tokens: 96973 },
    { title: "Frankenstein", tokens: 97886 },
    { title: "Harry Potter 1", tokens: 100000 },
    { title: "The Picture of Dorian Gray", tokens: 106339 },
    { title: "To Live", tokens: 115000 },
    { title: "The Hobbit", tokens: 123000 },
    { title: "Grimms' Fairy Tales", tokens: 132467 },
    { title: "1984", tokens: 136278 },
    { title: "Sherlock Holmes", tokens: 138725 },
    { title: "Gulliver's Travels", tokens: 138958 },
    { title: "Walden", tokens: 152659 },
    { title: "Robinson Crusoe", tokens: 153596 },
    { title: "Huckleberry Finn", tokens: 154263 },
    { title: "The Divine Comedy", tokens: 157765 },
    { title: "Madame Bovary", tokens: 159575 },
    { title: "Thus Spoke Zarathustra", tokens: 161488 },
    { title: "Pride and Prejudice", tokens: 171701 },
    { title: "The Odyssey", tokens: 173150 },
    { title: "A Tale of Two Cities", tokens: 187333 },
    { title: "The Three-Body Problem", tokens: 202000 },
    { title: "Dracula", tokens: 213648 },
    { title: "Great Expectations", tokens: 252176 },
    { title: "Jane Eyre", tokens: 256179 },
];

function bookComparison(totalTokens) {
    const total = Math.max(0, num(totalTokens));
    let chosen = HOME_BOOKS[0];
    for (let i = 0; i < HOME_BOOKS.length; i++) {
        if (total >= HOME_BOOKS[i].tokens) chosen = HOME_BOOKS[i];
    }
    const count = Math.max(1, Math.round(total / chosen.tokens));
    return { title: chosen.title, count: count, tokens: chosen.tokens };
}

const CONTEXT_CATS = [
    { id: "messages", color: "#3b82f6", ru: "Сообщения", en: "Messages", shortRu: "Сообщения" },
    { id: "mcp", color: "#f97316", ru: "Инструменты MCP", en: "MCP tools", shortRu: "MCP" },
    { id: "systemTools", color: "#14b8a6", ru: "Системные инстр.", en: "System tools", shortRu: "Системные инстр." },
    { id: "systemPrompt", color: "#eab308", ru: "Системный промпт", en: "System prompt", shortRu: "Системный промпт" },
    { id: "skills", color: "#a855f7", ru: "Навыки", en: "Skills", shortRu: "Навыки" },
    { id: "rules", color: "#ec4899", ru: "Правила", en: "Rules", shortRu: "Правила" },
    { id: "subagents", color: "#6366f1", ru: "Субагенты", en: "Subagents", shortRu: "Субагенты" },
    { id: "plugins", color: "#f43f5e", ru: "Плагины", en: "Plugins", shortRu: "Плагины" },
];

const BUCKET_MAP = {
    chat: "messages", reasoning: "messages", media: "messages", compaction: "messages", notices: "messages",
    mcp: "mcp",
    cm_catalog: "systemTools", codemode: "systemTools", files: "systemTools", shell: "systemTools",
    baseline: "systemPrompt",
    skills: "skills",
    agents_local: "rules", agents_global: "rules",
    agents: "subagents",
};

function contextUsage(ctx, session) {
    const Server = service(ctx, "Server");
    if (!Server || typeof Server.Resource !== "function" || !session || !session.id) return null;
    try {
        const path = "/api/experimental/session/" + encodeURIComponent(session.id) + "/context/usage";
        const version = "ctx:" + num(session.version, 0) + ":" + num(session.messagesVersion, 0) + ":" + num(session.updated, 0);
        const options = session.serverId ? { server: session.serverId } : undefined;
        const res = options ? Server.Resource(path, version, options) : Server.Resource(path, version);
        if (!res || res.status !== "ready") return null;
        return res.json && typeof res.json === "object" ? res.json : null;
    } catch (_e) { return null; }
}

function analyzeContext(raw, session) {
    const values = {};
    for (let i = 0; i < CONTEXT_CATS.length; i++) values[CONTEXT_CATS[i].id] = 0;
    let sum = 0;
    let cacheRead = 0, cacheInput = 0, cacheWrite = 0;
    let stepCount = 0;
    if (raw && typeof raw === "object") {
        const buckets = Array.isArray(raw.buckets) ? raw.buckets : [];
        for (let bi = 0; bi < buckets.length; bi++) {
            const b = buckets[bi];
            if (!b || typeof b !== "object") continue;
            const tokens = Math.max(0, num(b.tokens, 0));
            const cat = BUCKET_MAP[b.id] || "messages";
            values[cat] += tokens;
            sum += tokens;
            const items = Array.isArray(b.items) ? b.items : [];
            for (let ii = 0; ii < items.length; ii++) {
                const it = items[ii];
                const src = String((it && (it.source || it.kind)) || "");
                if (/^plugin/i.test(src)) {
                    const pts = Math.max(0, num(it.tokens, 0));
                    values.plugins += pts;
                    values[cat] = Math.max(0, values[cat] - pts);
                }
            }
        }
        const w = raw.window || {};
        if (num(w.measured, 0) > 0) sum = Math.max(sum, num(w.measured, 0));
        if (num(raw.estimatedTotal, 0) > 0) sum = Math.max(sum, num(raw.estimatedTotal, 0));
        const cache = raw.cache || {};
        const last = cache.last || {};
        const sess = cache.session || {};
        cacheRead = num(last.cacheRead, num(sess.cacheRead, 0));
        cacheInput = num(last.input, num(sess.input, 0));
        cacheWrite = num(last.cacheWrite, num(sess.cacheWrite, 0));
        if (Array.isArray(raw.steps)) stepCount = raw.steps.length;
        const limit = num(w.limit, 0);
        if (limit > 0) return {
            values: values, used: sum, total: limit, cachePct: cachePctOf(cacheRead, cacheInput, cacheWrite),
            steps: stepCount, hasData: true, lastOutput: num(w.lastOutput, 0), lastReasoning: num(w.lastReasoning, 0),
        };
    }
    const usage = session && session.usage ? session.usage : null;
    const input = num(usage && usage.input, 0);
    const out = num(usage && usage.output, 0);
    const reason = num(usage && usage.reasoning, 0);
    const cr = num(usage && usage.cacheRead, 0);
    const cw = num(usage && usage.cacheWrite, 0);
    const used = input + out + reason + cr + cw;
    const Models = null;
    const total = 256000;
    values.messages = used;
    return {
        values: values, used: sum > 0 ? sum : used, total: total,
        cachePct: cachePctOf(cr, input, cw), steps: 0, hasData: false, lastOutput: out, lastReasoning: reason,
    };
}

function cachePctOf(cacheRead, input, cacheWrite) {
    const denom = Math.max(0, num(cacheRead)) + Math.max(0, num(input)) + Math.max(0, num(cacheWrite));
    if (denom <= 0) return 0;
    return Math.round((Math.max(0, num(cacheRead)) / denom) * 100);
}

function routedSession(ctx, props) {
    const Sessions = service(ctx, "Sessions");
    if (!Sessions) return null;
    try {
        const sid = props && (props.sessionId || (props.context && props.context.sessionId));
        if (sid && typeof Sessions.Get === "function") {
            const srv = props && (props.server || (props.context && props.context.server));
            const got = srv ? Sessions.Get(sid, srv) : Sessions.Get(sid);
            if (got) return got;
        }
        if (typeof Sessions.Routed === "function") return Sessions.Routed() || null;
    } catch (_e) { /* ignore */ }
    return null;
}

function contextForSlot(ctx, props) {
    const session = routedSession(ctx, props);
    const raw = contextUsage(ctx, session);
    const info = analyzeContext(raw, session);
    if (session && session.usage) {
        const u = session.usage;
        const totalUsed = tokensOf(u);
        if (totalUsed > info.used) {
            info.used = totalUsed;
            if (!info.hasData) info.values.messages = totalUsed;
        }
    }
    if (!info.total) info.total = 256000;
    return { session: session, info: info, raw: raw };
}

function compactComposer(ctx) {
    const Commands = service(ctx, "Commands");
    if (Commands && typeof Commands.Run === "function") {
        try {
            if (Commands.Run("session.compact") === true) return;
        } catch (_e) { /* fall through */ }
    }
    const Composer = service(ctx, "Composer");
    if (Composer) {
        try {
            if (typeof Composer.SetText === "function") Composer.SetText("/compact");
            else if (typeof Composer.InsertText === "function") Composer.InsertText("/compact");
            if (typeof Composer.Focus === "function") Composer.Focus();
            if (typeof Composer.Submit === "function") Composer.Submit();
        } catch (_e) { /* ignore */ }
    }
}

module.exports = {
    service: service,
    isRu: isRu,
    t: t,
    isDarkState: isDarkState,
    clamp: clamp,
    num: num,
    parseSkin: parseSkin,
    skinId: skinId,
    skinMode: skinMode,
    skinMeta: skinMeta,
    surfaceTokens: surfaceTokens,
    cardRadius: cardRadius,
    tokensOf: tokensOf,
    fmtTokens: fmtTokens,
    fmtK: fmtK,
    fmtInt: fmtInt,
    dayKeyFromMs: dayKeyFromMs,
    localDayKey: localDayKey,
    sessionMs: sessionMs,
    HOME_BOOKS: HOME_BOOKS,
    bookComparison: bookComparison,
    CONTEXT_CATS: CONTEXT_CATS,
    contextUsage: contextUsage,
    analyzeContext: analyzeContext,
    cachePctOf: cachePctOf,
    routedSession: routedSession,
    contextForSlot: contextForSlot,
    compactComposer: compactComposer,
};
