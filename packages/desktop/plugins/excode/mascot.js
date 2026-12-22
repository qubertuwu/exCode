// eXCode mascot: Clawd — a compact pixel crab that perches over the composer.
// Four states (idle / thinking / coding / done) follow the routed session;
// clicking the crab jumps it 3px and shows a short quip.
"use strict";

const POKE_MS = 720;
const DONE_WINDOW_MS = 12000;
const DEFAULT_CELL = 4;

const STATE_FALLBACK = {
    idle: { ru: "Idle", en: "Idle" },
    thinking: { ru: "Думает…", en: "Thinking…" },
    coding: { ru: "Кодит…", en: "Coding…" },
    done: { ru: "Готово", en: "Done" },
};

const STATE_ACCENT = {
    idle: "#88929f",
    thinking: "#8fa4ff",
    coding: "#4d6bfe",
    done: "#63c59a",
};

const SPRITES = {
    idle: [
        "..S.....S..",
        ".SSL...LSS.",
        "SSSSSSSSSSS",
        ".SEESSSEES.",
        "..SSSSSSS..",
        "S..SSSSS..S",
        "SS..EEE..SS",
    ],
    thinking: [
        "..A.....A..",
        ".SSA...ASS.",
        "SSSSSSSSSSS",
        ".SEESSSEES.",
        "..SSSSSSS..",
        "S..SSSSS..S",
        "SS..EEE..SS",
    ],
    coding: [
        "..S.....S..",
        ".SSS...SSS.",
        "SSSSSSSSSSS",
        ".SEESSSEES.",
        "..SSSSSSS..",
        "S..SSSSS..S",
        "SS.AAAAA.SS",
    ],
    done: [
        "A.S.....S.A",
        ".SSS...SSS.",
        "SSSSSSSSSSS",
        ".SLLSSSLLS.",
        "..SSSSSSS..",
        "S..SSSSS..S",
        "SS..EEE..SS",
    ],
};

const QUIPS_RU = ["Привет!", "Кусь!", "eXCode!", "Пиксель!", "Щёлк!"];
const QUIPS_EN = ["Hi!", "Clack!", "eXCode!", "Pixel!", "Snap!"];
const LOOPS = {
    idle: { 3: "blink:2.8:0.22" },
    thinking: { 0: "slide:1.6:1:0", 3: "blink:1.8:0.3" },
    coding: { 0: "slide:0.45:1:0", 3: "blink:0.9:0.2", 6: "slide:0.6:1:0" },
    done: { 0: "slide:2.2:1:0", 3: "blink:3:0.18" },
};

const runtime = { pokeCount: 0, pokedAt: 0, quip: "", timer: null, redraw: null };
const SIGNALS = typeof WeakMap === "function" ? new WeakMap() : null;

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
            if (I18n.Has(key)) {
                const val = I18n.T(key);
                if (typeof val === "string" && val) return val;
            }
        } catch (_e) { /* fall through */ }
    }
    return isRu(ctx) ? ru : en;
}

function isDark(ctx) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.IsDark === "function") {
        try { return Boolean(Theme.IsDark()); } catch (_e) { /* default */ }
    }
    return true;
}

function normalizeState(value) {
    const s = String(value || "").toLowerCase();
    return SPRITES[s] ? s : "idle";
}

function nowMs(ctx, opts) {
    if (opts && Number.isFinite(opts.now)) return opts.now;
    const System = service(ctx, "System");
    if (System && typeof System.Now === "function") {
        try { const n = Number(System.Now()); if (Number.isFinite(n)) return n; } catch (_e) { /* fall through */ }
    }
    return Date.now();
}

function signalFor(ctx) {
    if (!SIGNALS || !ctx || (typeof ctx !== "object" && typeof ctx !== "function")) return null;
    try {
        if (SIGNALS.has(ctx)) return SIGNALS.get(ctx);
        if (typeof ctx.CreateSignal !== "function") return null;
        const sig = ctx.CreateSignal();
        if (sig) SIGNALS.set(ctx, sig);
        return sig;
    } catch (_e) { return null; }
}

function fire(ctx) {
    const sig = signalFor(ctx);
    if (sig && typeof sig.Fire === "function") {
        try { sig.Fire(); } catch (_e) { /* ignore */ }
    }
}

// Maps the routed session onto the four mascot states.
function detectMascotState(ctx) {
    try {
        const Sessions = service(ctx, "Sessions");
        if (!Sessions) return "idle";
        const s = typeof Sessions.Routed === "function" ? Sessions.Routed() : null;
        if (!s) return "idle";
        const now = Date.now();
        const busy = s.busy === true || s.status === "busy";
        if (busy) {
            const Timeline = service(ctx, "Timeline");
            if (Timeline && typeof Timeline.Turns === "function" && s.id) {
                let turns = [];
                try { turns = Timeline.Turns(s.id) || []; } catch (_e) { turns = []; }
                const last = turns.length ? turns[turns.length - 1] : null;
                if (last) {
                    const hasWork = (Number(last.steps) || 0) > 0 || String(last.text || "").trim().length > 0;
                    if (last.role === "assistant") return hasWork ? "coding" : "thinking";
                    if (last.role === "user") return "thinking";
                }
            }
            const updated = Number(s.updated || s.usageCreated || 0);
            if (updated && now - updated < 2500 && Number(s.messages || 0) > 0) return "coding";
            return Number(s.messages || 0) > 0 ? "coding" : "thinking";
        }
        if (s.status === "waiting-permission" || s.status === "waiting-question") return "thinking";
        if (s.status === "error" || s.lastErrorStatus) return "idle";
        const doneAt = Number(s.updated || s.usageCreated || 0);
        if (doneAt && now - doneAt >= 0 && now - doneAt <= DONE_WINDOW_MS && Number(s.messages || 0) > 0) return "done";
        return "idle";
    } catch (_e) { return "idle"; }
}

function onPoke(ctx, stateVal, opts, state, ru) {
    runtime.pokeCount += 1;
    runtime.pokedAt = Date.now();
    runtime.redraw = opts && typeof opts.onRedraw === "function" ? opts.onRedraw : null;
    const base = Number(stateVal && stateVal.mascotPokes) || 0;
    const quips = ru ? QUIPS_RU : QUIPS_EN;
    runtime.quip = quips[(base + runtime.pokeCount) % quips.length];
    fire(ctx);
    if (opts && typeof opts.onPoke === "function") {
        try { opts.onPoke(state, runtime.pokeCount); } catch (_e) { /* ignore */ }
    }
    if (typeof setTimeout === "function") {
        if (runtime.timer && typeof clearTimeout === "function") {
            try { clearTimeout(runtime.timer); } catch (_e) { /* ignore */ }
        }
        const timer = setTimeout(function () {
            runtime.timer = null;
            runtime.pokedAt = 0;
            fire(ctx);
            if (runtime.redraw) { try { runtime.redraw(); } catch (_e) { /* ignore */ } }
        }, POKE_MS);
        if (timer && typeof timer.unref === "function") timer.unref();
        runtime.timer = timer;
    }
}

function buildRows(ui, sprite, pal, cell, animate, loops, rowKey) {
    const out = [];
    for (let r = 0; r < sprite.length; r++) {
        const line = sprite[r];
        const cells = [];
        let c = 0;
        while (c < line.length) {
            const ch = line.charAt(c);
            let end = c + 1;
            if (ch === "." || ch === " ") {
                while (end < line.length && (line.charAt(end) === "." || line.charAt(end) === " ")) end++;
            } else {
                while (end < line.length && line.charAt(end) === ch) end++;
            }
            const w = (end - c) * cell;
            if (ch === "." || ch === " ") {
                cells.push(ui.box({ key: "g" + r + "_" + c, w: w, h: cell, shrink: false }));
            } else {
                cells.push(ui.box({
                    key: "p" + r + "_" + c, w: w, h: cell, radius: 0, shrink: false,
                    fill: ui.hex(pal[ch] || pal.S),
                }));
            }
            c = end;
        }
        const rowProps = { key: rowKey + "-r" + r, h: cell, gap: 0, align: "center", shrink: false };
        if (animate && loops && loops[r]) rowProps.loop = loops[r];
        out.push(ui.row(rowProps, cells));
    }
    return out;
}

function renderMascot(ui, ctx, stateVal, opts) {
    if (!ui) return null;
    opts = opts || {};
    if (opts.enabled === false) return null;
    if (stateVal && (stateVal.mascotEnabled === false || stateVal.mascot === false || stateVal.mascotHidden === true)) return null;

    const placement = opts.placement || "composer";
    const state = normalizeState(opts.state || opts.forceState || detectMascotState(ctx));
    const def = STATE_FALLBACK[state];
    const now = nowMs(ctx, opts);
    const poked = runtime.pokedAt > 0 && now - runtime.pokedAt < POKE_MS;
    const reduced = opts.reducedMotion === true || (opts.view && opts.view.reducedMotion === true);
    const animate = !reduced;
    const dark = opts.dark === false ? false : (opts.dark === true ? true : isDark(ctx));
    const ru = isRu(ctx);
    const cell = Number.isFinite(opts.pixel) ? Math.max(2, Math.min(6, Math.round(opts.pixel))) : DEFAULT_CELL;
    const accent = STATE_ACCENT[state] || STATE_ACCENT.idle;
    const caption = t(ctx, "excode.mascot." + state, def.ru, def.en);
    const quip = runtime.quip || (ru ? QUIPS_RU[0] : QUIPS_EN[0]);
    const label = poked ? quip : caption;
    const pal = {
        S: dark ? "#d97757" : "#c85e3c",
        L: "#f09a7e",
        E: "#13161d",
        A: accent,
    };
    const tooltip = t(ctx, "excode.mascot.help", caption + " · нажми на краба", caption + " · press the crab");
    const rows = buildRows(ui, SPRITES[state], pal, cell, animate, animate ? LOOPS[state] : null, "sprite");

    const crabProps = {
        key: opts.key || "excode.mascot.crab",
        role: "button",
        label: caption + (poked ? ": " + quip : ""),
        help: tooltip,
        helpSide: "top",
        focusable: true,
        shrink: true,
        pressScale: 0.94,
        hoverTransition: 0.12,
        onPress: function () { onPoke(ctx, stateVal, opts, state, ru); },
    };
    if (animate && poked) crabProps.offset = { x: 0, y: -3 };
    const crab = ui.box(crabProps, [
        ui.col({ key: "excode.mascot.pixels", gap: 0, shrink: false }, rows),
    ]);

    if (placement === "inline") return crab;

    const statusPill = ui.row({
        key: "excode.mascot.status",
        radius: 999,
        px: 8,
        py: 3,
        gap: 6,
        align: "center",
        shrink: true,
        fill: ui.hex(dark ? "#1b1e26" : "#ffffff"),
        border: ui.hex(dark ? "#2c3038" : "#d4d8e3"),
        borderWidth: 1,
    }, [
        ui.box({ key: "excode.mascot.dot", w: 6, h: 6, radius: 999, shrink: false, fill: ui.hex(accent) }),
        ui.text(label, {
            key: "excode.mascot.label",
            size: 11,
            weight: "medium",
            color: ui.hex(dark ? "#acb5c0" : "#4a4f5a"),
            noWrap: true,
            lineHeight: 15,
        }),
    ]);

    return ui.row({
        key: opts.key || "excode.mascot.perch",
        w: "full",
        justify: "end",
        align: "end",
        pr: 14,
        pb: 2,
        gap: 8,
    }, [statusPill, crab]);
}

module.exports = { renderMascot: renderMascot, detectMascotState: detectMascotState };
