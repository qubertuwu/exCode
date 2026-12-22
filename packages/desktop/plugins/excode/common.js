// Shared helpers for the eXCode v0.4.0 plugin modules.
"use strict";
const m3 = require("./m3.js");

function service(ctx, name) {
    try { return ctx && typeof ctx.GetService === "function" ? ctx.GetService(name) : null; } catch (err) {
        try {
            const Console = ctx && typeof ctx.GetService === "function" ? ctx.GetService("Console") : null;
            if (Console && typeof Console.Warn === "function") Console.Warn("[excode] service " + name + " failed: " + String((err && err.message) || err));
        } catch (_e2) { /* ignore */ }
        return null;
    }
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

function envGlassOverride(ctx) {
    const System = service(ctx, "System");
    if (System && typeof System.GlassOverride === "function") {
        try {
            const raw = String(System.GlassOverride() || "").trim().toLowerCase();
            if (raw === "tinted" || raw === "tint" || raw === "3") return "tinted";
            if (raw === "clear" || raw === "2") return "clear";
        } catch (_e) { /* ignore */ }
    }
    return null;
}

function glassMode(snapshot, ctx) {
    const env = envGlassOverride(ctx);
    if (env) return env;
    return snapshot && snapshot.glassMode === "tinted" ? "tinted" : "clear";
}

function skinMode(snapshot, ctx) {
    const id = skinId(snapshot, ctx);
    if (id === "material-you") return 1;
    if (id === "liquid-glass") return glassMode(snapshot, ctx) === "tinted" ? 3 : 2;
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

function rgbOf(hex) {
    const h = String(hex || "").replace("#", "");
    if (h.length < 6) return [0, 0, 0];
    return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
}
function mixHex(a, b, t) {
    const ca = rgbOf(a), cb = rgbOf(b);
    const ch = function (i) { return Math.round(ca[i] + (cb[i] - ca[i]) * t); };
    return "#" + [ch(0), ch(1), ch(2)].map(function (v) { return Math.max(0, Math.min(255, v)).toString(16).padStart(2, "0"); }).join("");
}
function withAlpha(hex, a) {
    const c = rgbOf(hex);
    return "#" + c.map(function (v) { return v.toString(16).padStart(2, "0"); }).join("") + Math.round(Math.max(0, Math.min(1, a)) * 255).toString(16).padStart(2, "0");
}
function mixHexA(a, b, t) { return mixHex(rgbOf(a).length ? a : "#76C893", b, t); }

function surfaceTokens(snapshot, dark, ctx) {
    const skin = skinId(snapshot, ctx);
    if (skin === "material-you") {
        const seed = snapshot && snapshot.m3Seed ? snapshot.m3Seed : "#76C893";
        let scheme;
        let surf;
        try { scheme = m3.scheme(seed, dark); } catch (_e) { scheme = null; }
        try { surf = m3.surfaces(seed, dark); } catch (_e) { surf = null; }
        const fallbackScheme = dark ? {
            primary: "#B8E6C1", onPrimary: "#15331D", primaryContainer: "#B8E6C1", onPrimaryContainer: "#15331D",
            secondaryContainer: "#5C6D63", onSecondaryContainer: "#FFFFFF", onSurface: "#FFFFFF",
            onSurfaceVariant: "#C7C8CA", outline: "#909295",
        } : {
            primary: "#167041", onPrimary: "#FFFFFF", primaryContainer: "#A6F9C1", onPrimaryContainer: "#00230E",
            secondaryContainer: "#CEEBD6", onSecondaryContainer: "#092112", onSurface: "#161E18",
            onSurfaceVariant: "#3E4A42", outline: "#6E7B72",
        };
        const sc = Object.assign({}, fallbackScheme, scheme || {});
        const st = surf || (dark ? {
            bgBase: "#303234", bgDeep: "#3A3D3F", layer1: "#3D4043", layer2: "#4D5053", layer3: "#5E6165",
        } : {
            bgBase: "#F4FCF6", bgDeep: "#EAF2EC", layer1: "#E2EBE5", layer2: "#DBE4DE", layer3: "#D4DCD7",
        });
        const cardBg = st.layer1;
        const tileBg = st.layer2;
        return {
            layer1: st.layer1, layer2: st.layer2, layer3: st.layer3,
            bgBase: st.bgBase, bgDeep: st.bgDeep,
            cardBg: cardBg, cardBorder: "#00000000", cardBorderWidth: 0,
            tileBg: tileBg, tileBorder: "#00000000",
            headerPill: sc.secondaryContainer, activeText: sc.onSecondaryContainer,
            text: sc.onSurface, muted: sc.onSurfaceVariant, subtle: sc.outline,
            well: st.bgBase, canvas: st.bgBase, divider: "#00000000",
            chipBg: st.layer3, chipBorder: "#00000000",
            popoverBg: st.layer3, popoverBorder: "#00000000",
            accent: sc.primary, accentContainer: sc.primaryContainer, onAccentContainer: sc.onPrimaryContainer,
            hover: mixHex(cardBg, sc.onSurface, 0.08), pressed: mixHex(cardBg, sc.onSurface, 0.12),
            stateHover: withAlpha(sc.onSurface, 0.08), statePressed: withAlpha(sc.onSurface, 0.12),
            stateFocus: withAlpha(sc.onSurface, 0.10), stateDragged: withAlpha(sc.onSurface, 0.16),
        };
    }
    if (skin === "liquid-glass") {
        const tinted = glassMode(snapshot, ctx) === "tinted";
        const accent = dark ? "#38bdf8" : "#0ea5e9";
        if (dark) {
            if (tinted) {
                const cardBg = withAlpha("#101e3a", 0.62);
                const cardBorder = withAlpha("#aae1ff", 0.36);
                return {
                    cardBg: cardBg, cardBorder: cardBorder, cardBorderWidth: 1.25,
                    tileBg: withAlpha("#12223c", 0.68), tileBorder: withAlpha("#aae1ff", 0.24),
                    layer3: withAlpha("#162944", 0.74),
                    headerPill: withAlpha("#aae1ff", 0.18), activeText: "#ffffff",
                    text: "#ffffff", muted: "#d5e5ff", subtle: "#b4c9e6",
                    well: "#00000000", canvas: "#00000000", divider: withAlpha("#aae1ff", 0.18),
                    chipBg: withAlpha("#162944", 0.74), chipBorder: withAlpha("#aae1ff", 0.24),
                    popoverBg: cardBg, popoverBorder: cardBorder,
                    accent: accent, accentContainer: withAlpha(accent, 0.22), onAccentContainer: "#ffffff",
                    hover: withAlpha("#ffffff", 0.10), pressed: withAlpha("#ffffff", 0.16),
                    stateHover: withAlpha("#ffffff", 0.08), statePressed: withAlpha("#ffffff", 0.12),
                    stateFocus: withAlpha("#ffffff", 0.10), stateDragged: withAlpha("#ffffff", 0.16),
                };
            }
            return {
                cardBg: withAlpha("#121c38", 0.56), cardBorder: withAlpha("#ffffff", 0.42), cardBorderWidth: 1.25,
                tileBg: withAlpha("#ffffff", 0.13), tileBorder: withAlpha("#ffffff", 0.42),
                layer3: withAlpha("#ffffff", 0.13),
                headerPill: withAlpha("#ffffff", 0.24), activeText: "#ffffff",
                text: "#ffffff", muted: "#e2ecff", subtle: "#b9cbe8",
                well: "#00000000", canvas: "#00000000", divider: withAlpha("#ffffff", 0.22),
                chipBg: withAlpha("#ffffff", 0.18), chipBorder: withAlpha("#ffffff", 0.35),
                popoverBg: withAlpha("#121c38", 0.56), popoverBorder: withAlpha("#ffffff", 0.42),
                accent: accent, accentContainer: withAlpha(accent, 0.22), onAccentContainer: "#ffffff",
                hover: withAlpha("#ffffff", 0.10), pressed: withAlpha("#ffffff", 0.16),
                stateHover: withAlpha("#ffffff", 0.08), statePressed: withAlpha("#ffffff", 0.12),
                stateFocus: withAlpha("#ffffff", 0.10), stateDragged: withAlpha("#ffffff", 0.16),
            };
        }
        const cardBg = tinted ? withAlpha("#ebf5ff", 0.72) : withAlpha("#ffffff", 0.58);
        const cardBorder = tinted ? withAlpha("#a5d7ff", 0.55) : withAlpha("#ffffff", 0.72);
        const tileBg = tinted ? withAlpha("#ebf5ff", 0.78) : withAlpha("#ffffff", 0.64);
        return {
            cardBg: cardBg, cardBorder: cardBorder, cardBorderWidth: 1.25,
            tileBg: tileBg, tileBorder: cardBorder,
            layer3: tinted ? withAlpha("#ebf5ff", 0.84) : withAlpha("#ffffff", 0.70),
            headerPill: tinted ? withAlpha("#a5d7ff", 0.24) : withAlpha("#ffffff", 0.55), activeText: "#0f172a",
            text: "#0f172a", muted: "#475569", subtle: "#64748b",
            well: "#00000000", canvas: "#00000000", divider: withAlpha("#ffffff", 0.45),
            chipBg: tinted ? withAlpha(accent, 0.16) : withAlpha("#ffffff", 0.62), chipBorder: cardBorder,
            popoverBg: tinted ? withAlpha("#ebf5ff", 0.72) : withAlpha("#ffffff", 0.58), popoverBorder: cardBorder,
            accent: accent, accentContainer: withAlpha(accent, 0.16), onAccentContainer: "#1e293b",
            hover: withAlpha(accent, 0.10), pressed: withAlpha(accent, 0.16),
            stateHover: withAlpha(accent, 0.08), statePressed: withAlpha(accent, 0.12),
            stateFocus: withAlpha(accent, 0.10), stateDragged: withAlpha(accent, 0.16),
        };
    }
    return dark ? {
        cardBg: "#1f2128", cardBorder: "#30343e", cardBorderWidth: 1,
        tileBg: "#2a2d36", tileBorder: "#383c48", headerPill: "#353842",
        text: "#f4f9ff", muted: "#949aa6", subtle: "#88929f", activeText: "#f4f9ff",
        well: "#181a20", divider: "#252832", chipBg: "#242731", chipBorder: "#3a3f4d",
        popoverBg: "#1b1b24", popoverBorder: "#3a384c",
        accent: "#d97757", accentContainer: "#d9775726", onAccentContainer: "#f4f9ff",
        hover: "#2a2e38", pressed: "#333846",
        stateHover: "#ffffff14", statePressed: "#ffffff1f", stateFocus: "#ffffff1a", stateDragged: "#ffffff29",
    } : {
        cardBg: "#ffffff", cardBorder: "#d4d8e3", cardBorderWidth: 1,
        tileBg: "#f3f5fa", tileBorder: "#dfe3ec", headerPill: "#e7ebf3",
        text: "#131416", muted: "#646871", subtle: "#6c727c", activeText: "#131416",
        well: "#f7f9ff", divider: "#e3e6ef", chipBg: "#ffffff", chipBorder: "#d4d8e3",
        popoverBg: "#ffffff", popoverBorder: "#d4d8e3",
        accent: "#c85e3c", accentContainer: "#d9775720", onAccentContainer: "#1f130e",
        hover: "#eef1f7", pressed: "#e4e8f1",
        stateHover: "#0000000a", statePressed: "#00000012", stateFocus: "#00000010", stateDragged: "#0000001c",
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
    const running = service(ctx, "Commands");
    let ran = false;
    if (running && typeof running.Run === "function") {
        try { ran = running.Run("session.compact") === true; } catch (err) {
            const Console = service(ctx, "Console");
            if (Console && typeof Console.Warn === "function") Console.Warn("[excode] session.compact failed: " + String((err && err.message) || err));
        }
    }
    const toast = service(ctx, "Toast");
    if (ran) {
        if (toast && typeof toast.Success === "function") {
            try { toast.Success(isRu(ctx) ? "Контекст сжимается" : "Compacting context", "/compact"); } catch (_e) { /* ignore */ }
        }
        return true;
    }
    const Composer = service(ctx, "Composer");
    let inserted = false;
    if (Composer) {
        try {
            if (typeof Composer.SetText === "function") { Composer.SetText("/compact"); inserted = true; }
            else if (typeof Composer.InsertText === "function") { Composer.InsertText("/compact"); inserted = true; }
            if (inserted && typeof Composer.Focus === "function") Composer.Focus();
        } catch (err) {
            const Console = service(ctx, "Console");
            if (Console && typeof Console.Warn === "function") Console.Warn("[excode] composer fallback failed: " + String((err && err.message) || err));
        }
    }
    if (toast && typeof toast.Info === "function") {
        try {
            toast.Info(
                isRu(ctx) ? "Введите /compact" : "Run /compact",
                inserted ? (isRu(ctx) ? "Команда вставлена в поле ввода" : "Command inserted into the composer") : (isRu(ctx) ? "Сжать контекст сеанса" : "Compact the session context")
            );
        } catch (_e) { /* ignore */ }
    }
    return inserted;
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
    glassMode: glassMode,
    envGlassOverride: envGlassOverride,
    mixHex: mixHex,
    withAlpha: withAlpha,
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
