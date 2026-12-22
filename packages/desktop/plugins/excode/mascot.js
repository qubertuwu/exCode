// eXCode Clawd pixel mascot — 12x8 cells, 3px each, interactive states.
"use strict";
const common = require("./common.js");

const CELL = 3;
const POKE_MS = 720;
const TICKLE_MS = 950;
const TICKLE_WINDOW_MS = 450;
const DONE_WINDOW_MS = 12000;

const IDLE = [
    "..SSSSSSSS..",
    "..SLLLLLLS..",
    "SSSEESSSEESS",
    "SSSEESSSEESS",
    "..SSSSSSSS..",
    "..SSSSSSSS..",
    "..S.S..S.S..",
    "..S.S..S.S..",
];

const SPRITES = {
    idle: IDLE,
    "idle-blink": [
        "..SSSSSSSS..",
        "..SLLLLLLS..",
        "SSSSSSSSSSSS",
        "SSSSSSSSSSSS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    thinking: [
        "...A........",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    coding: [
        "..SSSSSSSS..",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "A.SSSSSSSS.A",
        "..SSSSSSSS..",
        ".SS.S..S.SS.",
        "..S.S..S.S..",
    ],
    "coding-b": [
        "..SSSSSSSS..",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "A.SSSSSSSS.A",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        ".SS.S..S.SS.",
    ],
    done: [
        "...A....A...",
        "S.SSSSSSSS.S",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    error: [
        "A..SSSSSSSS.A",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    sleeping: [
        "...AAA......",
        "....A.......",
        "...AAA......",
        "..SSSSSSSS..",
        ".SSSSSSSSSS.",
        ".SSSSSSSSSS.",
        ".S.SSSSSS.S.",
        "..S.S..S.S..",
    ],
    "poke-left": [
        "...A........",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    "poke-right": [
        "........A...",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "..SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    petted: [
        "..SSSSSSSS..",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "A.SSSSSSSS..",
        "..SSSSSSSS..",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    happy: [
        "..SSSSSSSS..",
        "..SLLLLLLS..",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "A.SSSSSSSS.A",
        "A.SSSSSSSS.A",
        "..S.S..S.S..",
        "..S.S..S.S..",
    ],
    tickle: [
        "A..A....A..A",
        "S.SSSSSSSS.S",
        "SSSEESSSEESS",
        "SSSEESSSEESS",
        "A.SSSSSSSS.A",
        "..SSSSSSSS..",
        ".SS.S..S.SS.",
        ".SS.S..S.SS.",
    ],
};

const STATE_ACCENT = {
    idle: "#88929f",
    "idle-blink": "#88929f",
    thinking: "#8fa4ff",
    coding: "#63c59a",
    "coding-b": "#63c59a",
    done: "#e2a45f",
    error: "#dc3c3d",
    sleeping: "#7fa6ff",
    "poke-left": "#88929f",
    "poke-right": "#88929f",
    tickle: "#e2a45f",
    petted: "#e2a45f",
    happy: "#e2a45f",
};

const QUIPS_RU = ["Привет!", "Почесали!", "Я тут!", "Хороший клик!", "Продолжаем?", "Хи-хи!", "Clawd на месте!"];
const QUIPS_EN = ["Hi there!", "Nice poke!", "I'm here!", "Good click!", "Let's go?", "Ticklish!", "Clawd on duty!"];
const PET_QUIPS_RU = ["♥ Приятно!", "Мур-мур!", "✦ Искры радости!", "Ещё!", "♥ Как хорошо!", "✦ Я счастлив!"];
const PET_QUIPS_EN = ["♥ Nice!", "Purr!", "✦ Sparkles!", "Again!", "♥ Feels great!", "✦ So happy!"];
const PARTICLES = ["♥", "✦", "♥", "✧", "♡", "✦"];

const STATE_LABELS_RU = {
    idle: "Clawd", thinking: "Думает…", coding: "Пишет…", "coding-b": "Пишет…", done: "Готово",
    error: "Ошибка", sleeping: "Спит", "poke-left": "Привет!", "poke-right": "Привет!", tickle: "Хи-хи!",
    petted: "Мур-мур!", happy: "Счастлив!",
};
const STATE_LABELS_EN = {
    idle: "Clawd", thinking: "Thinking…", coding: "Coding…", "coding-b": "Coding…", done: "Done",
    error: "Error", sleeping: "Sleeping", "poke-left": "Hi!", "poke-right": "Hi!", tickle: "Hehe!",
    petted: "Purr!", happy: "So happy!",
};

const LOOPS = {
    thinking: { 0: "slide:1.4:1:0" },
    coding: { 4: "slide:0.5:1:0", 6: "slide:0.4:2:0", 7: "slide:0.4:-2:0" },
    "coding-b": { 4: "slide:0.5:-1:0", 6: "slide:0.4:-2:0", 7: "slide:0.4:2:0" },
    done: { 0: "slide:2.0:1:0", 1: "slide:2.0:-1:0" },
    error: { 0: "slide:0.14:2:0", 1: "slide:0.14:-2:0", 2: "slide:0.14:2:0", 3: "slide:0.14:-2:0" },
    sleeping: { 0: "slide:3.0:0:-1", 1: "slide:3.0:0:-1", 2: "slide:3.0:0:-1" },
    tickle: { 0: "slide:0.18:2:0", 1: "slide:0.18:-2:0", 2: "slide:0.18:2:0", 3: "slide:0.18:-2:0", 6: "slide:0.18:2:0", 7: "slide:0.18:-2:0" },
    happy: { 0: "slide:0.35:2:0", 1: "slide:0.35:-2:0", 4: "slide:0.35:2:0", 5: "slide:0.35:-2:0" },
};

const RUNTIMES = new WeakMap();

function runtimeFor(ctx) {
    let rt = RUNTIMES.get(ctx);
    if (!rt) {
        const signal = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
        rt = {
            pokeDir: 0, pokeCount: 0, pokedAt: 0, pokeState: "", quip: "", clicks: [], timer: null, signal: signal,
            petCount: 0, petsAt: 0, happyUntil: 0, particles: [], particleSeq: 0, petTimer: null, particleTimer: null,
            suppressPressUntil: 0, forceSleep: false, liveOffset: null,
            drag: { active: false, startX: 0, startY: 0, startFx: 0, startFy: 0, moved: 0 },
        };
        RUNTIMES.set(ctx, rt);
    }
    return rt;
}

function fireRuntime(rt, opts) {
    if (opts && typeof opts.onRedraw === "function") { try { opts.onRedraw(); } catch (_e) { /* ignore */ } }
    if (rt.signal && typeof rt.signal.Fire === "function") { try { rt.signal.Fire(); } catch (_e) { /* ignore */ } }
}

function nowMs() { return Date.now(); }

function detectMascotState(ctx) {
    const sessions = common.service(ctx, "Sessions");
    const timeline = common.service(ctx, "Timeline");
    let session = null;
    try { session = sessions && typeof sessions.Routed === "function" ? sessions.Routed() : null; } catch (_e) { /* ignore */ }
    if (!session) return "idle";
    const status = String(session.status || "");
    if (status === "error") return "error";
    if (status === "waiting-permission" || status === "waiting-question") return "thinking";
    if (status === "busy" || session.busy) {
        let hasTools = false;
        try {
            const turns = timeline && typeof timeline.Turns === "function" ? timeline.Turns(session.id) : null;
            if (turns && turns.length) {
                const last = turns[turns.length - 1];
                hasTools = Boolean(last && last.role === "assistant" && (common.num(last.steps) > 0 || String(last.text || "").length > 0));
            }
        } catch (_e) { /* ignore */ }
        return hasTools ? "coding" : "thinking";
    }
    const updated = common.sessionMs(session);
    if (updated > 0 && nowMs() - updated <= DONE_WINDOW_MS && common.num(session.messages) > 0) return "done";
    if (updated > 0 && nowMs() - updated > 180000) return "sleeping";
    return "idle";
}

function paletteFor(snapshot, dark, state) {
    let S = dark ? "#d97757" : "#c85e3c";
    let L = "#e89578";
    let E = "#141413";
    let A = STATE_ACCENT[state] || "#88929f";
    if (state === "coding" || state === "coding-b") A = dark ? "#63c59a" : "#4d6bfe";
    if (state === "tickle") A = "#e2a45f";
    return { S: S, L: L, E: E, A: A };
}

function buildRows(ui, rows, pal, state, reducedMotion) {
    const lines = [];
    const loops = reducedMotion ? null : (LOOPS[state] || null);
    for (let r = 0; r < rows.length; r++) {
        const line = rows[r] || "";
        const parts = [];
        let c = 0;
        while (c < line.length) {
            const ch = line[c];
            if (ch === ".") {
                parts.push(ui.box({ key: "m.g." + r + "." + c, w: CELL, h: CELL, shrink: false, fill: ui.hex("#00000000") }));
                c += 1;
                continue;
            }
            if (ch === "E") {
                parts.push(ui.box({
                    key: "m.e." + r + "." + c,
                    w: CELL, h: CELL, shrink: false, fill: ui.hex(pal.S), radius: 0,
                }, [ui.box({
                    key: "m.ei." + r + "." + c,
                    w: CELL, h: CELL, shrink: false, fill: ui.hex(pal.E), radius: 0,
                    loop: reducedMotion ? undefined : "blink:3.2:0.02",
                })]));
                c += 1;
                continue;
            }
            let run = 1;
            while (c + run < line.length && line[c + run] === ch) run += 1;
            parts.push(ui.box({
                key: "m.r." + r + "." + c,
                w: run * CELL, h: CELL, shrink: false, radius: 0,
                fill: ui.hex(ch === "A" ? pal.A : (ch === "L" ? pal.L : (ch === "E" ? pal.E : pal.S))),
            }));
            c += run;
        }
        const rowProps = {
            key: "m.row." + r,
            h: CELL, gap: 0, align: "center", shrink: false,
        };
        if (loops && loops[r]) rowProps.loop = loops[r];
        lines.push(ui.row(rowProps, parts));
    }
    return lines;
}

function pushParticles(ctx, runtime) {
    const now = nowMs();
    const colors = ["#f472b6", "#fbbf24", "#f472b6", "#38bdf8", "#f472b6"];
    for (let i = 0; i < 3; i++) {
        runtime.particleSeq += 1;
        const seq = runtime.particleSeq;
        runtime.particles.push({
            id: seq,
            symbol: PARTICLES[seq % PARTICLES.length],
            color: colors[seq % colors.length],
            dx: ((seq % 3) - 1) * 5,
            dy: -(seq % 4) * 2 - (seq % 2),
            at: now,
        });
    }
    if (runtime.particles.length > 8) runtime.particles = runtime.particles.slice(-8);
}

function scheduleParticleClear(runtime, opts) {
    if (runtime.particleTimer) { try { clearTimeout(runtime.particleTimer); } catch (_e) { /* ignore */ } }
    runtime.particleTimer = setTimeout(function () {
        runtime.particles = [];
        runtime.particleTimer = null;
        fireRuntime(runtime, opts);
    }, 1200);
}

function onPet(ctx, runtime, opts) {
    const now = nowMs();
    if (runtime.forceSleep) runtime.forceSleep = false;
    runtime.petCount += 1;
    runtime.petsAt = now;
    const happy = runtime.petCount % 3 === 0;
    runtime.happyUntil = now + (happy ? 1100 : 700);
    runtime.pokedAt = 0;
    runtime.pokeState = "";
    const quips = common.isRu(ctx) ? PET_QUIPS_RU : PET_QUIPS_EN;
    runtime.quip = quips[(runtime.petCount - 1) % quips.length];
    pushParticles(ctx, runtime);
    scheduleParticleClear(runtime, opts);
    if (runtime.petTimer) { try { clearTimeout(runtime.petTimer); } catch (_e) { /* ignore */ } }
    runtime.petTimer = setTimeout(function () {
        runtime.happyUntil = 0;
        runtime.petTimer = null;
        fireRuntime(runtime, opts);
    }, happy ? 1100 : 700);
    fireRuntime(runtime, opts);
}

function onPress(ctx, runtime, opts) {
    const now = nowMs();
    if (now < runtime.suppressPressUntil) {
        runtime.suppressPressUntil = 0;
        return;
    }
    if (runtime.forceSleep) {
        runtime.forceSleep = false;
        runtime.quip = common.isRu(ctx) ? "Проснулся!" : "I'm awake!";
        fireRuntime(runtime, opts);
    }
    runtime.clicks = runtime.clicks.filter(function (t) { return now - t <= TICKLE_WINDOW_MS; });
    runtime.clicks.push(now);
    runtime.pokeDir = (runtime.pokeDir + 1) % 2;
    runtime.pokeCount += 1;
    runtime.happyUntil = 0;
    const tickle = runtime.clicks.length >= 4;
    runtime.pokeState = tickle ? "tickle" : (runtime.pokeDir === 0 ? "poke-left" : "poke-right");
    runtime.pokedAt = now;
    const quips = common.isRu(ctx) ? QUIPS_RU : QUIPS_EN;
    runtime.quip = quips[(runtime.pokeCount - 1) % quips.length];
    if (runtime.timer) { try { clearTimeout(runtime.timer); } catch (_e) { /* ignore */ } }
    runtime.timer = setTimeout(function () {
        runtime.pokedAt = 0;
        runtime.quip = "";
        runtime.pokeState = "";
        runtime.clicks = [];
        runtime.timer = null;
        fireRuntime(runtime, opts);
    }, tickle ? TICKLE_MS : POKE_MS);
    if (opts && typeof opts.onPoke === "function") {
        try { opts.onPoke({ tickle: tickle, count: runtime.pokeCount, state: runtime.pokeState }); } catch (_e) { /* ignore */ }
    }
    fireRuntime(runtime, opts);
}

function dragPoint(ev) {
    if (!ev) return null;
    if (typeof ev.fx === "number" && isFinite(ev.fx)) {
        return [ev.fx, typeof ev.fy === "number" && isFinite(ev.fy) ? ev.fy : 0];
    }
    if (typeof ev.nx === "number" && isFinite(ev.nx)) {
        return [ev.nx, typeof ev.ny === "number" && isFinite(ev.ny) ? ev.ny : 0];
    }
    if (typeof ev.x === "number" && typeof ev.y === "number" && ev.width > 0 && ev.height > 0) {
        return [ev.x / ev.width, ev.y / ev.height];
    }
    return null;
}

function currentOffset(snapshot, runtime) {
    if (runtime.liveOffset) return { x: runtime.liveOffset.x, y: runtime.liveOffset.y };
    const off = snapshot && snapshot.mascotOffset;
    return {
        x: common.clamp(off && off.x, -320, 40) || 0,
        y: common.clamp(off && off.y, -90, 20) || 0,
    };
}

function onDragMask(ctx, runtime, opts, ev) {
    if (!ev) return;
    const phase = String(ev.phase || "");
    const now = nowMs();
    if (phase === "down") {
        const base = currentOffset(opts && opts.snapshot, runtime);
        runtime.drag.active = true;
        runtime.drag.startX = base.x;
        runtime.drag.startY = base.y;
        runtime.drag.moved = 0;
        runtime.liveOffset = { x: base.x, y: base.y };
        return;
    }
    if (phase === "move" && runtime.drag.active) {
        const dx = Number(ev.dx) || 0;
        const dy = Number(ev.dy) || 0;
        const dist = Math.sqrt(dx * dx + dy * dy);
        if (dist > runtime.drag.moved) runtime.drag.moved = dist;
        const x = common.clamp(runtime.drag.startX + dx, -320, 40);
        const y = common.clamp(runtime.drag.startY + dy, -90, 20);
        runtime.liveOffset = { x: x, y: y };
        if (dist >= 4) runtime.suppressPressUntil = now + 150;
        fireRuntime(runtime, opts);
        return;
    }
    if (phase === "up" && runtime.drag.active) {
        const moved = runtime.drag.moved >= 4 && !ev.cancelled;
        runtime.drag.active = false;
        if (moved) {
            const final = runtime.liveOffset || currentOffset(opts && opts.snapshot, runtime);
            runtime.suppressPressUntil = now + 150;
            if (opts && typeof opts.update === "function") {
                try { opts.update({ mascotOffset: { x: final.x, y: final.y } }); } catch (_e) { /* ignore */ }
            }
        } else {
            runtime.liveOffset = null;
        }
        fireRuntime(runtime, opts);
    }
}

async function openContextMenu(ctx, runtime, opts) {
    const Menu = common.service(ctx, "Menu");
    if (!Menu || typeof Menu.OpenAsync !== "function") return;
    const ru = common.isRu(ctx);
    let picked = null;
    try {
        picked = await Menu.OpenAsync({
            anchorKey: (opts && opts.key) || "excode.mascot.clawd",
            label: "Clawd",
            align: "end",
            items: [
                { id: "sleep", title: ru ? "Усыпить" : "Sleep", checked: runtime.forceSleep },
                { id: "wake", title: ru ? "Разбудить" : "Wake up", enabled: runtime.forceSleep },
                { id: "reset", title: ru ? "Сбросить позицию" : "Reset position" },
            ],
        });
    } catch (_e) { return; }
    if (picked === "sleep") {
        runtime.forceSleep = true;
        runtime.pokedAt = 0;
        runtime.pokeState = "";
        runtime.quip = "";
        fireRuntime(runtime, opts);
    } else if (picked === "wake") {
        runtime.forceSleep = false;
        fireRuntime(runtime, opts);
    } else if (picked === "reset") {
        runtime.forceSleep = false;
        runtime.liveOffset = { x: 0, y: 0 };
        if (opts && typeof opts.update === "function") {
            try { opts.update({ mascotOffset: { x: 0, y: 0 } }); } catch (_e) { /* ignore */ }
        }
        fireRuntime(runtime, opts);
    }
}

function renderMascot(ui, ctx, snapshot, opts) {
    if (!ui) return null;
    opts = opts || {};
    if (opts.enabled === false) return null;
    if (snapshot && (snapshot.mascotEnabled === false || snapshot.mascot === false || snapshot.mascotHidden === true)) return null;
    const view = opts.view || null;
    const dark = typeof opts.dark === "boolean" ? opts.dark : common.isDarkState(ctx, view);
    const reducedMotion = Boolean(opts.reducedMotion || (view && view.reducedMotion));
    const rt = runtimeFor(ctx);
    const now = nowMs();
    const active = rt.pokedAt > 0 && now - rt.pokedAt < ((rt.pokeState === "tickle") ? TICKLE_MS : POKE_MS);
    const happyNow = now < rt.happyUntil;
    const detected = rt.forceSleep ? "sleeping" : (opts.state || detectMascotState(ctx));
    let state = active ? rt.pokeState : (happyNow ? (rt.petCount % 3 === 0 ? "happy" : "petted") : detected);
    if (!active && !happyNow && state === "coding" && opts.frame === 1) state = "coding-b";
    const rows = SPRITES[state] || IDLE;
    const pal = paletteFor(snapshot, dark, state);
    const shift = active && state === "poke-left" ? -1 : (active && state === "poke-right" ? 1 : 0);
    const snapping = { snapshot: snapshot };
    const slotOpts = Object.assign({}, opts, snapping, { snapshot: snapshot });
    const offset = currentOffset(snapshot, rt);

    const crab = ui.frame({
        key: opts.key || "excode.mascot.clawd",
        direction: "col",
        role: "button",
        label: "Clawd",
        help: common.isRu(ctx) ? "Потяните или погладьте Clawd" : "Drag or pet Clawd",
        helpSide: "top",
        focusable: true,
        cursor: rt.drag.active ? "grabbing" : "grab",
        shrink: true,
        gap: 0,
        offset: { x: offset.x + shift, y: offset.y },
        pressScale: 0.94,
        hoverTransition: 0.12,
        onPress: function () { onPress(ctx, rt, slotOpts); },
        onHover: function (ev) {
            if (ev && ev.entered) onPet(ctx, rt, slotOpts);
        },
        onDrag: function (ev) { onDragMask(ctx, rt, slotOpts, ev); },
        onContextMenu: function () { return openContextMenu(ctx, rt, slotOpts); },
    }, buildRows(ui, rows, pal, state, reducedMotion));

    const liveParticles = rt.particles.filter(function (item) { return now - item.at < 1200; });
    const crabVisual = liveParticles.length
        ? ui.row({ key: (opts.key || "excode.mascot.clawd") + ".wrap", align: "end", gap: 2, shrink: true }, [
            ui.row({ key: "excode.mascot.particles", align: "end", gap: 2, shrink: true, pb: 8 }, liveParticles.map(function (item) {
                const age = (now - item.at) / 1200;
                return ui.text(item.symbol, {
                    key: "excode.mascot.particle." + item.id,
                    size: 10,
                    weight: "bold",
                    color: ui.hex(common.withAlpha(item.color, Math.max(0.15, 1 - age))),
                    noWrap: true,
                });
            })),
            crab,
        ])
        : crab;

    const label = (common.isRu(ctx) ? STATE_LABELS_RU : STATE_LABELS_EN)[state] || "Clawd";
    const accent = pal.A;
    const pillText = active && rt.quip ? rt.quip : label;
    const pill = ui.row({
        key: "excode.mascot.pill",
        align: "center", gap: 6, px: 8, py: 3, radius: 999,
        fill: ui.hex(dark ? "#1b1e26" : "#ffffff"),
        border: ui.hex(dark ? "#2c3038" : "#d4d8e3"),
        borderWidth: 1, shrink: true,
    }, [
        ui.box({ key: "excode.mascot.dot", w: 6, h: 6, radius: 999, fill: ui.hex(accent), shrink: false }),
        ui.text(pillText, { key: "excode.mascot.label", size: 11, weight: "medium", color: ui.hex(dark ? "#acb5c0" : "#4a4f5a"), noWrap: true }),
    ]);

    if (opts.placement === "inline") {
        return ui.row({ key: (opts.key || "excode.mascot") + ".inline", align: "center", justify: "center", gap: 6 }, [pill, crabVisual]);
    }
    return ui.row({
        key: opts.rowKey || "excode.mascot.row",
        w: "full",
        justify: "end",
        align: "end",
        pr: 8,
        pb: 0,
        gap: 6,
        shrink: true,
    }, [pill, crabVisual]);
}

module.exports = { renderMascot: renderMascot, detectMascotState: detectMascotState };
