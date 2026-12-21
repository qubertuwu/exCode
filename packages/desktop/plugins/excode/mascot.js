// eXCode mascot: Clawd — a compact animated pixel crab in Claude Studio's palette.
// Four states (idle / thinking / coding / done) are derived from the routed session;
// pressing the crab plays a short jump + quip (micro-interaction, 150ms-class press
// scale 0.96, loop animations disabled under reduced motion).
"use strict";

const POKE_MS = 720;
const DONE_WINDOW_MS = 12000;
const DEFAULT_CELL = 4;

const STATE_FALLBACK = {
    idle: { ru: "Отдыхает", en: "Idle", hintRu: "Кликни · eXCode", hintEn: "Click · eXCode" },
    thinking: { ru: "Думает", en: "Thinking", hintRu: "Модель размышляет", hintEn: "Model is thinking" },
    coding: { ru: "Пишет код", en: "Coding", hintRu: "Идёт генерация", hintEn: "Generating" },
    done: { ru: "Готово", en: "Done", hintRu: "Ответ завершён", hintEn: "Reply finished" },
};

const STATE_ACCENT = {
    idle: { dark: "#88929f", light: "#646871" },
    thinking: { dark: "#8fa4ff", light: "#4d6bfe" },
    coding: { dark: "#6b84ff", light: "#4d6bfe" },
    done: { dark: "#63c59a", light: "#1f8b4c" },
};

const SPRITES = {
    idle: [
        "..S.....S..",
        ".SSS...SSS.",
        "SSSSSSSSSSS",
        ".SEWSSSWES.",
        "..SSSMSSS..",
        "S..SSSSS..S",
        "SS..DDD..SS",
    ],
    thinking: [
        "..A.....A..",
        ".SSA...ASS.",
        "SSSSSSSSSSS",
        ".SEESSSEES.",
        "..SSSMSSS..",
        "S..SSSSS..S",
        "SS..DDD..SS",
    ],
    coding: [
        "..S.....S..",
        ".SSS...SSS.",
        "SSSSSSSSSSS",
        ".SEWSSSWES.",
        "..SSSMSSS..",
        "S..SSSSS..S",
        "SS.AADAA.SS",
    ],
    done: [
        "A.S.....S.A",
        ".SSS...SSS.",
        "SSSSSSSSSSS",
        ".SLSSSSSLS.",
        "..SSSMSSS..",
        "S..SSSSS..S",
        "SS..DDD..SS",
    ],
};

// Row animations (UiBox `loop` format): blink for eyes, small slides for claws/keys.
const LOOPS = {
    idle: { 3: "blink:2.8:0.22" },
    thinking: { 0: "slide:1.6:1:0", 3: "blink:1.1:0.35" },
    coding: { 0: "slide:0.45:1:0", 3: "blink:0.7:0.2", 6: "slide:0.6:1:0" },
    done: { 0: "slide:2.2:1:0", 3: "blink:3:0.18" },
};

const QUIPS_RU = ["Привет!", "Кусь!", "eXCode!", "Пиксель!", "Щёлк!"];
const QUIPS_EN = ["Hi!", "Clack!", "eXCode!", "Pixel!", "Snap!"];

const runtime = { pokeCount: 0, pokedAt: 0, quip: "", timer: null };
const SIGNALS = typeof WeakMap === "function" ? new WeakMap() : null;

function service(ctx, name) {
    try {
        return ctx && typeof ctx.GetService === "function" ? ctx.GetService(name) : null;
    } catch (_e) {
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
    } catch (_e) {
        return true;
    }
}

function t(ctx, key, ru, en) {
    const I18n = service(ctx, "I18n");
    if (I18n && typeof I18n.Has === "function" && typeof I18n.T === "function") {
        try {
            if (I18n.Has(key)) {
                const v = I18n.T(key);
                if (typeof v === "string" && v) return v;
            }
        } catch (_e) { /* fall through to inline fallback */ }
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
    } catch (_e) {
        return null;
    }
}

function fire(ctx) {
    const sig = signalFor(ctx);
    if (sig && typeof sig.Fire === "function") {
        try { sig.Fire(); } catch (_e) { /* ignore */ }
    }
}

// Reads the routed session and maps it onto the four mascot states:
// busy -> coding/thinking, waiting statuses -> thinking, fresh completion -> done.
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
    } catch (_e) {
        return "idle";
    }
}

function onPoke(ctx, stateVal, opts, state, ru) {
    runtime.pokeCount += 1;
    runtime.pokedAt = Date.now();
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
        }, POKE_MS);
        if (timer && typeof timer.unref === "function") timer.unref();
        runtime.timer = timer;
    }
}

function buildRows(ui, sprite, pal, accent, cell, animate, loops, rowKey) {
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
                    key: "p" + r + "_" + c,
                    w: w,
                    h: cell,
                    radius: 0,
                    shrink: false,
                    fill: ui.hex(ch === "A" ? accent : (pal[ch] || pal.S)),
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

    const state = normalizeState((opts && (opts.state || opts.forceState)) || detectMascotState(ctx));
    const def = STATE_FALLBACK[state];
    const now = nowMs(ctx, opts);
    const poked = runtime.pokedAt > 0 && now - runtime.pokedAt < POKE_MS;
    const reduced = opts.reducedMotion === true || (opts.view && opts.view.reducedMotion === true);
    const animate = !reduced;
    const compact = opts.compact === true || Boolean(stateVal && stateVal.mascotCompact === true);
    const dark = isDark(ctx);
    const ru = isRu(ctx);
    const cell = Number.isFinite(opts.pixel) ? Math.max(2, Math.min(6, Math.round(opts.pixel))) : DEFAULT_CELL;

    const caption = t(ctx, "excode.mascot." + state, def.ru, def.en);
    const hint = t(ctx, "excode.mascot.hint." + state, def.hintRu, def.hintEn);
    const quip = runtime.quip || (ru ? QUIPS_RU[0] : QUIPS_EN[0]);
    const accent = dark ? STATE_ACCENT[state].dark : STATE_ACCENT[state].light;
    const muted = dark ? "#88929f" : "#646871";
    const pal = {
        S: "#d97757",
        D: dark ? "#9c4a32" : "#b85c3e",
        L: dark ? "#f2a585" : "#eb9a7b",
        E: dark ? "#1b1e26" : "#2b201d",
        W: "#fff7f2",
        M: dark ? "#6e3524" : "#8a4330",
    };
    const tooltip = t(
        ctx,
        "excode.mascot.help",
        caption + " · нажми на краба",
        caption + " · press the crab"
    );
    const loops = animate ? LOOPS[state] : null;
    const rows = buildRows(ui, SPRITES[state], pal, accent, cell, animate, loops, "sprite");

    const sub = poked ? quip : (compact ? "Clawd" : hint);
    const info = ui.col({ key: "info", gap: 1, shrink: true, align: "start" }, [
        ui.row({ key: "title", align: "center", gap: 4, shrink: true }, [
            ui.box({ key: "dot", w: 6, h: 6, radius: 3, shrink: false, fill: ui.hex(accent) }),
            ui.text(caption, {
                key: "label",
                size: compact ? 11 : 12,
                weight: "medium",
                color: ui.hex(accent),
                noWrap: true,
                lineHeight: 15,
            }),
        ]),
        ui.text(sub, {
            key: "sub",
            size: compact ? 10 : 11,
            color: ui.hex(poked ? accent : muted),
            noWrap: true,
            truncate: true,
            lineHeight: 14,
        }),
    ]);

    const boxProps = {
        key: opts.key || "excode-mascot",
        role: "button",
        label: caption + (poked ? ": " + quip : ""),
        help: tooltip,
        helpSide: "top",
        focusable: true,
        pad: compact ? 4 : 5,
        px: compact ? 6 : 8,
        gap: 8,
        align: "center",
        radius: 10,
        shrink: true,
        fill: ui.hex(dark ? "#1b1e26" : "#fff7f2"),
        border: ui.hex(dark ? "#3a2e2a" : "#f0d7cc"),
        borderWidth: 1,
        hover: ui.hex(dark ? "#232734" : "#fff0e8"),
        hoverTransition: 0.12,
        pressScale: 0.96,
        onPress: function () { onPoke(ctx, stateVal, opts, state, ru); },
    };
    if (animate && poked) {
        boxProps.offset = { x: 0, y: -2 };
        boxProps.scale = 1.03;
        boxProps.bounce = 0;
    }

    return ui.box(boxProps, [
        ui.col({ key: "pixel", gap: 0, shrink: false }, rows),
        info,
    ]);
}

module.exports = { renderMascot: renderMascot, detectMascotState: detectMascotState };
