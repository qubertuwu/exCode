// eXCode Clawd companion — authentic agy-claude-studio (dsh-claude-style) pixel crab
// resting directly on top of the composer panel with free lift/drag, gravity drop,
// tactile squish, poke/tickle, pet, toss-up, treat, and sleep interactions.
"use strict";
const common = require("./common.js");
const ds = require("./tokens.js");
const SPRITES = require("./clawd_sprites.js");

const CELL = 2; // 24x16 -> 48x32 pt (exact agy-claude-studio scale)
const POKE_MS = 1200;
const TICKLE_MS = 1400;
const TREAT_MS = 1800;
const SQUISH_MS = 220;
const TICKLE_WINDOW_MS = 550;
const DONE_WINDOW_MS = 12000;

const IDLE = SPRITES.idle;

const STATE_ACCENTS = {
    idle: ["#141413", "#141413"],
    "idle-blink": ["#141413", "#141413"],
    "idle-wave": ["#FFD27A", "#B97918"],
    thinking: ["#C5A6FF", "#6A49D8"],
    coding: ["#6FE3B2", "#1E9165"],
    "coding-b": ["#6FE3B2", "#1E9165"],
    done: ["#FFD27A", "#B97918"],
    happy: ["#FFD27A", "#B97918"],
    treat: ["#FFB86C", "#C86D1A"],
    error: ["#FF8E7F", "#D24A3C"],
    sleeping: ["#A9B7FF", "#5B6AD2"],
    petted: ["#FF9EC9", "#CC5A98"],
    "poke-left": ["#8FE0FF", "#2F86AD"],
    "poke-right": ["#8FE0FF", "#2F86AD"],
    tickle: ["#FFB4D3", "#CC5A98"],
    drag: ["#8FE0FF", "#2F86AD"],
    squish: ["#FFB4D3", "#CC5A98"],
};

const QUIPS_RU = [
    "Ой, сплющил! ✦",
    "Мягкий крабик!",
    "Хей, не щекочи клешни!",
    "Потяни меня вверх!",
    "Уютно сижу на панельке!",
    "Мур-мур, код летит",
    "ПКМ — подбросить или угостить",
];
const QUIPS_EN = [
    "Oof, squished! ✦",
    "Squishy crab!",
    "Hey, careful with the claws!",
    "Pick me up!",
    "Comfy right on this ledge!",
    "Purring at your code",
    "Right-click to toss or feed",
];
const LIFT_QUIPS_RU = ["Уи-и-и! Высоко!", "Я летаю! ✦", "Отпусти клешни!", "Ого, какой вид!"];
const LIFT_QUIPS_EN = ["Wheee! So high!", "I'm flying! ✦", "Put me down!", "Whoa, nice view!"];
const LAND_QUIPS_RU = ["Бух! Приземлился!", "Плюх! Мягко ✦", "Фух, снова на месте!"];
const LAND_QUIPS_EN = ["Boing! Landed!", "Plop! Soft landing ✦", "Back on the ledge!"];
const PET_QUIPS_RU = ["♥ Мур-р-р", "✦ Ещё погладь!", "♥ Тёплые клешни", "✦ Так уютно!", "♥ Обожаю!"];
const PET_QUIPS_EN = ["♥ Purrr", "✦ Pet me again!", "♥ Warm claws", "✦ So cozy!", "♥ Love it!"];
const TREAT_QUIPS_RU = ["🍪 Хрум-хрум! Вкусно!", "🍪 Ещё печеньку!", "✦ Энергия +100!"];
const TREAT_QUIPS_EN = ["🍪 Nom nom! Delicious!", "🍪 Another cookie!", "✦ Energy +100!"];
const PARTICLES = ["♥", "✦", "✧", "♥", "♡", "♪"];

const STATE_LABELS_RU = {
    idle: "", thinking: "Думает…", coding: "Пишет…", "coding-b": "Пишет…", done: "Готово ✦",
    error: "Ошибка!", sleeping: "", "poke-left": "Ой!", "poke-right": "Привет!",
    tickle: "Хи-хи-хи!", petted: "Мур-р-р ♥", happy: "Счастлив ✦", treat: "Хрум-хрум 🍪",
    drag: "Уи-и-и!", squish: "Плюх!",
};
const STATE_LABELS_EN = {
    idle: "", thinking: "Thinking…", coding: "Coding…", "coding-b": "Coding…", done: "Done ✦",
    error: "Error!", sleeping: "", "poke-left": "Hey!", "poke-right": "Hi!",
    tickle: "Hehe!", petted: "Purrr ♥", happy: "So happy ✦", treat: "Nom nom 🍪",
    drag: "Wheee!", squish: "Squish!",
};

const RUNTIMES = new WeakMap();

function runtimeFor(ctx) {
    let rt = RUNTIMES.get(ctx);
    if (!rt) {
        const signal = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
        rt = {
            pokeDir: 0, pokeCount: 0, pokedAt: 0, pokeState: "", quip: "", clicks: [], timer: null, signal: signal,
            petCount: 0, petsAt: 0, happyUntil: 0, treatUntil: 0, treatCount: 0, squishUntil: 0, squishTimer: null,
            dropTimer: null, tossTimer: null, liftSeq: 0,
            particles: [], particleSeq: 0, petTimer: null, particleTimer: null, treatTimer: null,
            suppressPressUntil: 0, forceSleep: false, liveOffset: null, hovered: false,
            drag: { active: false, startX: 0, startY: 0, moved: 0 },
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

function accentFor(state, dark) {
    const pair = STATE_ACCENTS[state] || STATE_ACCENTS.idle;
    return dark ? pair[0] : pair[1];
}

function paletteFor(dark, state) {
    const S = "#D97757";
    const E = "#141413";
    const A = dark ? "#E8E4DF" : "#1F1D1B";
    const accent = accentFor(state, dark);
    return { S, E, A, accent };
}

function buildRows(ui, rows, pal, state, reducedMotion, squished) {
    const lines = [];
    const blinkEyes = !reducedMotion && !squished && (state === "idle" || state === "thinking");
    // When squished, stretch horizontally (cellW=3) and compress vertically (cellH=1.4) for juicy cartoon squash!
    const cellW = squished ? 2.6 : CELL;
    const cellH = squished ? 1.35 : CELL;
    for (let r = 0; r < rows.length; r++) {
        const line = rows[r] || "";
        const parts = [];
        let c = 0;
        while (c < line.length) {
            const ch = line[c];
            let run = 1;
            while (c + run < line.length && line[c + run] === ch) run += 1;
            if (ch === ".") {
                parts.push(ui.box({ key: "m.g." + r + "." + c, w: run * cellW, h: cellH, shrink: false, fill: ui.hex("#00000000") }));
                c += run;
                continue;
            }
            if (ch === "E" && blinkEyes) {
                parts.push(ui.box({
                    key: "m.e." + r + "." + c,
                    w: run * cellW, h: cellH, shrink: false, fill: ui.hex(pal.S),
                }, [ui.box({
                    key: "m.ei." + r + "." + c,
                    w: run * cellW, h: cellH, shrink: false, fill: ui.hex(pal.E),
                    loop: "blink:3.8:0.025",
                })]));
                c += run;
                continue;
            }
            const color = ch === "A" ? pal.A : (ch === "E" ? pal.E : pal.S);
            parts.push(ui.box({
                key: "m.r." + r + "." + c,
                w: run * cellW, h: cellH, shrink: false,
                fill: ui.hex(color),
            }));
            c += run;
        }
        lines.push(ui.row({ key: "m.row." + r, h: cellH, gap: 0, align: "center", shrink: false }, parts));
    }
    return lines;
}

function pushParticles(runtime, opts, accent, count) {
    if (opts && opts.reducedMotion) return;
    const now = nowMs();
    const colors = [accent, "#FF9EC9", "#FFD37A", "#8FE0FF", "#B59BFF"];
    const n = count || 3;
    for (let i = 0; i < n; i++) {
        runtime.particleSeq += 1;
        const seq = runtime.particleSeq;
        runtime.particles.push({
            id: seq,
            symbol: PARTICLES[seq % PARTICLES.length],
            color: colors[seq % colors.length],
            at: now,
        });
    }
    if (runtime.particles.length > 7) runtime.particles = runtime.particles.slice(-7);
}

function scheduleParticleClear(runtime, opts) {
    if (runtime.particleTimer) { try { clearTimeout(runtime.particleTimer); } catch (_e) { /* ignore */ } }
    if (opts && opts.reducedMotion) {
        runtime.particles = [];
        runtime.particleTimer = null;
        return;
    }
    runtime.particleTimer = setTimeout(function () {
        runtime.particles = [];
        runtime.particleTimer = null;
        fireRuntime(runtime, opts);
    }, 1400);
}

function triggerSquish(ctx, runtime, opts, ms, quip) {
    const now = nowMs();
    const dur = ms || SQUISH_MS;
    runtime.squishUntil = now + dur;
    if (quip) runtime.quip = quip;
    if (runtime.squishTimer) { try { clearTimeout(runtime.squishTimer); } catch (_e) { /* ignore */ } }
    runtime.squishTimer = setTimeout(function () {
        runtime.squishUntil = 0;
        runtime.squishTimer = null;
        fireRuntime(runtime, opts);
    }, dur);
    fireRuntime(runtime, opts);
}

function animateDropToLedge(ctx, runtime, opts, startX, startY) {
    if (runtime.dropTimer) { try { clearInterval(runtime.dropTimer); } catch (_e) { /* ignore */ } runtime.dropTimer = null; }
    if (opts && opts.reducedMotion) {
        runtime.liveOffset = { x: startX, y: 0 };
        if (opts && typeof opts.update === "function") { try { opts.update({ mascotOffset: { x: startX, y: 0 } }); } catch (_e) { /* ignore */ } }
        fireRuntime(runtime, opts);
        return;
    }
    let y = startY;
    let vy = 0;
    const gravity = 4.2;
    runtime.dropTimer = setInterval(function () {
        vy += gravity;
        y += vy;
        if (y >= 0) {
            clearInterval(runtime.dropTimer);
            runtime.dropTimer = null;
            const settled = { x: startX, y: 0 };
            runtime.liveOffset = settled;
            if (opts && typeof opts.update === "function") {
                try { opts.update({ mascotOffset: settled }); } catch (_e) { /* ignore */ }
            }
            const quips = common.isRu(ctx) ? LAND_QUIPS_RU : LAND_QUIPS_EN;
            const q = quips[runtime.liftSeq % quips.length];
            runtime.pokedAt = nowMs();
            runtime.pokeState = "happy";
            pushParticles(runtime, opts, accentFor("happy", opts && opts.dark), 4);
            scheduleParticleClear(runtime, opts);
            triggerSquish(ctx, runtime, opts, 280, q);
            if (runtime.timer) { try { clearTimeout(runtime.timer); } catch (_e) { /* ignore */ } }
            runtime.timer = setTimeout(function () {
                runtime.pokedAt = 0;
                runtime.pokeState = "";
                runtime.quip = "";
                runtime.timer = null;
                fireRuntime(runtime, opts);
            }, 1100);
            return;
        }
        runtime.liveOffset = { x: startX, y: Math.round(y) };
        fireRuntime(runtime, opts);
    }, 22);
}

function tossUp(ctx, runtime, opts) {
    const base = currentOffset(opts && opts.snapshot, runtime);
    runtime.forceSleep = false;
    runtime.liftSeq += 1;
    const quips = common.isRu(ctx) ? LIFT_QUIPS_RU : LIFT_QUIPS_EN;
    runtime.quip = quips[runtime.liftSeq % quips.length];
    pushParticles(runtime, opts, accentFor("drag", opts && opts.dark), 4);
    scheduleParticleClear(runtime, opts);
    // Jump up to -110px then fall back with gravity + squish landing!
    runtime.liveOffset = { x: base.x, y: -110 };
    fireRuntime(runtime, opts);
    if (runtime.tossTimer) { try { clearTimeout(runtime.tossTimer); } catch (_e) { /* ignore */ } }
    runtime.tossTimer = setTimeout(function () {
        runtime.tossTimer = null;
        animateDropToLedge(ctx, runtime, opts, base.x, -110);
    }, 180);
}

function onPet(ctx, runtime, opts) {
    const now = nowMs();
    if (runtime.drag.active) return;
    // Do not wipe out active click/poke/treat/sleep states on accidental hover.
    if (runtime.forceSleep || (runtime.pokedAt > 0 && now - runtime.pokedAt < POKE_MS) || now < runtime.treatUntil) {
        fireRuntime(runtime, opts);
        return;
    }
    runtime.petCount += 1;
    runtime.petsAt = now;
    const happy = runtime.petCount % 3 === 0;
    runtime.happyUntil = now + (happy ? 1300 : 850);
    const quips = common.isRu(ctx) ? PET_QUIPS_RU : PET_QUIPS_EN;
    runtime.quip = quips[(runtime.petCount - 1) % quips.length];
    pushParticles(runtime, opts, accentFor(happy ? "happy" : "petted", opts && opts.dark), 2);
    scheduleParticleClear(runtime, opts);
    if (runtime.petTimer) { try { clearTimeout(runtime.petTimer); } catch (_e) { /* ignore */ } }
    runtime.petTimer = setTimeout(function () {
        runtime.happyUntil = 0;
        runtime.petTimer = null;
        fireRuntime(runtime, opts);
    }, happy ? 1300 : 850);
    fireRuntime(runtime, opts);
}

function onTreat(ctx, runtime, opts) {
    const now = nowMs();
    runtime.forceSleep = false;
    runtime.treatCount += 1;
    runtime.treatUntil = now + TREAT_MS;
    runtime.pokedAt = 0;
    runtime.pokeState = "";
    const quips = common.isRu(ctx) ? TREAT_QUIPS_RU : TREAT_QUIPS_EN;
    runtime.quip = quips[(runtime.treatCount - 1) % quips.length];
    pushParticles(runtime, opts, accentFor("treat", opts && opts.dark), 5);
    scheduleParticleClear(runtime, opts);
    if (runtime.treatTimer) { try { clearTimeout(runtime.treatTimer); } catch (_e) { /* ignore */ } }
    runtime.treatTimer = setTimeout(function () {
        runtime.treatUntil = 0;
        runtime.quip = "";
        runtime.treatTimer = null;
        fireRuntime(runtime, opts);
    }, TREAT_MS);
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
        runtime.quip = common.isRu(ctx) ? "Проснулся! ✦" : "I'm awake! ✦";
        pushParticles(runtime, opts, accentFor("happy", opts && opts.dark), 3);
        scheduleParticleClear(runtime, opts);
    }
    runtime.clicks = runtime.clicks.filter(function (t) { return now - t <= TICKLE_WINDOW_MS; });
    runtime.clicks.push(now);
    runtime.pokeDir = (runtime.pokeDir + 1) % 2;
    runtime.pokeCount += 1;
    runtime.happyUntil = 0;
    const tickle = runtime.clicks.length >= 3;
    runtime.pokeState = tickle ? "tickle" : (runtime.pokeDir === 0 ? "poke-left" : "poke-right");
    runtime.pokedAt = now;
    const quips = common.isRu(ctx) ? QUIPS_RU : QUIPS_EN;
    const q = tickle
        ? (common.isRu(ctx) ? "Хи-хи, щекотно! ✦" : "Hehe, that tickles! ✦")
        : quips[(runtime.pokeCount - 1) % quips.length];
    pushParticles(runtime, opts, accentFor(runtime.pokeState, opts && opts.dark), tickle ? 5 : 2);
    scheduleParticleClear(runtime, opts);
    // Every click gives a juicy tactile squish!
    triggerSquish(ctx, runtime, opts, tickle ? 260 : SQUISH_MS, q);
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

function currentOffset(snapshot, runtime) {
    if (runtime.liveOffset) return { x: runtime.liveOffset.x, y: runtime.liveOffset.y };
    const off = snapshot && snapshot.mascotOffset;
    return {
        x: common.clamp(off && off.x, -600, 60) || 0,
        y: common.clamp(off && off.y, -320, 0) || 0,
    };
}

function onDragMask(ctx, runtime, opts, ev) {
    if (!ev) return;
    const phase = String(ev.phase || "");
    const now = nowMs();
    if (phase === "down") {
        if (runtime.dropTimer) { try { clearInterval(runtime.dropTimer); } catch (_e) { /* ignore */ } runtime.dropTimer = null; }
        const base = currentOffset(opts && opts.snapshot, runtime);
        runtime.drag.active = true;
        runtime.drag.startX = base.x;
        runtime.drag.startY = base.y;
        runtime.drag.moved = 0;
        runtime.liveOffset = { x: base.x, y: base.y };
        runtime.liftSeq += 1;
        const quips = common.isRu(ctx) ? LIFT_QUIPS_RU : LIFT_QUIPS_EN;
        runtime.quip = quips[runtime.liftSeq % quips.length];
        return;
    }
    if (phase === "move" && runtime.drag.active) {
        const dx = Number(ev.dx) || 0;
        const dy = Number(ev.dy) || 0;
        const dist = Math.sqrt(dx * dx + dy * dy);
        if (dist > runtime.drag.moved) runtime.drag.moved = dist;
        // Free 1:1 lifting up into the air and sliding along the panel!
        const x = common.clamp(runtime.drag.startX + dx, -600, 60);
        const y = common.clamp(runtime.drag.startY + dy, -320, 12);
        runtime.liveOffset = { x: x, y: y };
        if (dist >= 4) runtime.suppressPressUntil = now + 400;
        fireRuntime(runtime, opts);
        return;
    }
    if (phase === "up" && runtime.drag.active) {
        const moved = runtime.drag.moved >= 4;
        runtime.drag.active = false;
        if (moved && !ev.cancelled) {
            const final = runtime.liveOffset || currentOffset(opts && opts.snapshot, runtime);
            runtime.suppressPressUntil = now + 400;
            if (final.y < -14) {
                // Dropped from the air -> gravity fall + squish bounce landing on the panel!
                animateDropToLedge(ctx, runtime, opts, final.x, final.y);
            } else {
                const settled = { x: final.x, y: 0 };
                runtime.liveOffset = null;
                if (opts && typeof opts.update === "function") {
                    try { opts.update({ mascotOffset: settled }); } catch (_e) { /* ignore */ }
                }
                triggerSquish(ctx, runtime, opts, 180, "");
            }
        } else {
            const final = runtime.liveOffset || currentOffset(opts && opts.snapshot, runtime);
            if (final.y < -14) {
                animateDropToLedge(ctx, runtime, opts, final.x, final.y);
            } else {
                runtime.liveOffset = null;
            }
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
                { id: "squish", title: ru ? "Сжать крабика ✦" : "Squish Clawd ✦" },
                { id: "toss", title: ru ? "Подбросить вверх ↑" : "Toss up ↑" },
                { id: "pet", title: ru ? "Погладить ♥" : "Pet Clawd ♥" },
                { id: "treat", title: ru ? "Угостить печенькой 🍪" : "Give a cookie 🍪" },
                { id: "sleep", title: ru ? "Вздремнуть на панельке" : "Take a nap", checked: runtime.forceSleep },
                { id: "wake", title: ru ? "Разбудить" : "Wake up", enabled: runtime.forceSleep },
                { id: "reset", title: ru ? "Вернуть на правый край" : "Reset position" },
            ],
        });
    } catch (_e) { return; }
    if (picked === "squish") {
        pushParticles(runtime, opts, accentFor("squish", opts && opts.dark), 4);
        scheduleParticleClear(runtime, opts);
        triggerSquish(ctx, runtime, opts, 420, ru ? "Ой, сплющил! ✦" : "Squiiish! ✦");
    } else if (picked === "toss") {
        tossUp(ctx, runtime, opts);
    } else if (picked === "pet") {
        onPet(ctx, runtime, opts);
    } else if (picked === "treat") {
        onTreat(ctx, runtime, opts);
    } else if (picked === "sleep") {
        runtime.forceSleep = true;
        runtime.pokedAt = 0;
        runtime.pokeState = "";
        runtime.quip = "";
        fireRuntime(runtime, opts);
    } else if (picked === "wake") {
        runtime.forceSleep = false;
        runtime.quip = ru ? "Доброе утро! ✦" : "Good morning! ✦";
        fireRuntime(runtime, opts);
    } else if (picked === "reset") {
        runtime.forceSleep = false;
        runtime.liveOffset = null;
        if (opts && typeof opts.update === "function") {
            try { opts.update({ mascotOffset: { x: 0, y: 0 } }); } catch (_e) { /* ignore */ }
        }
        fireRuntime(runtime, opts);
    }
}

function bubbleStyle(snapshot, ctx, dark) {
    const skin = common.skinId(snapshot, ctx);
    const glass = skin === "liquid-glass";
    const m3 = skin === "material-you";
    let tk = null;
    try { tk = ds.resolve(snapshot, dark, ctx); } catch (_e) { tk = null; }
    const text = (tk && tk.semantic && tk.semantic.onSurface) || (dark ? "#F5F7FA" : "#14161A");
    if (glass) {
        return {
            fill: dark ? common.withAlpha("#181c26", 0.80) : common.withAlpha("#ffffff", 0.88),
            border: dark ? common.withAlpha("#ffffff", 0.24) : common.withAlpha("#0f172a", 0.14),
            borderWidth: 1,
            text: text,
        };
    }
    if (m3) {
        const bg = (tk && tk.semantic && tk.semantic.secondaryContainer) || (dark ? "#332D41" : "#E8DEF8");
        const fg = (tk && tk.semantic && tk.semantic.onSecondaryContainer) || text;
        return { fill: bg, border: "#00000000", borderWidth: 0, text: fg };
    }
    return {
        fill: dark ? "#1c202a" : "#ffffff",
        border: dark ? "#2e3442" : "#d4d8e3",
        borderWidth: 1,
        text: text,
    };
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
    const treatNow = now < rt.treatUntil;
    const squished = now < rt.squishUntil;
    const airborne = rt.drag.active || (rt.liveOffset && rt.liveOffset.y < -12);
    const detected = rt.forceSleep ? "sleeping" : (opts.state || detectMascotState(ctx));
    let state = airborne
        ? "drag"
        : (treatNow
            ? "treat"
            : (active
                ? rt.pokeState
                : (happyNow ? (rt.petCount % 3 === 0 ? "happy" : "petted") : detected)));
    if (!active && !happyNow && !treatNow && !airborne && state === "coding" && opts.frame === 1) state = "coding-b";

    const rows = SPRITES[state] || IDLE;
    const pal = paletteFor(dark, state);
    const bubble = bubbleStyle(snapshot, ctx, dark);
    const shift = !reducedMotion && active && state === "poke-left" ? -2 : (!reducedMotion && active && state === "poke-right" ? 2 : 0);
    const slotOpts = Object.assign({}, opts, { snapshot: snapshot, dark: dark, reducedMotion: reducedMotion });
    const offset = currentOffset(snapshot, rt);

    const spriteColumn = ui.frame({
        key: "excode.mascot.sprite",
        direction: "col",
        gap: 0,
        align: "center",
        justify: "end",
        shrink: true,
        minH: rows.length * CELL,
        loop: !reducedMotion && !squished && !airborne && (state === "idle" || state === "sleeping") ? "slide:3.2:0:-2" : undefined,
    }, buildRows(ui, rows, pal, state, reducedMotion, squished));

    const liveParticles = reducedMotion ? [] : rt.particles.filter(function (item) { return now - item.at < 1400; });
    const stateLabel = (common.isRu(ctx) ? STATE_LABELS_RU : STATE_LABELS_EN)[state] || "";
    const speechText = (active || happyNow || treatNow || airborne || squished) && rt.quip ? rt.quip : stateLabel;
    // Only show speech bubble on interaction, hover, or active thinking/coding (never permanently stuck on old errors).
    const showBubble = Boolean(speechText) && (active || happyNow || treatNow || airborne || squished || rt.hovered || state === "thinking" || state === "coding");

    const companionChildren = [];

    if (showBubble || liveParticles.length) {
        const bubbleRowChildren = [];
        if (liveParticles.length) {
            bubbleRowChildren.push(ui.row({
                key: "excode.mascot.particles",
                align: "center",
                gap: 2,
                shrink: true,
            }, liveParticles.map(function (item) {
                const age = (now - item.at) / 1400;
                return ui.text(item.symbol, {
                    key: "excode.mascot.particle." + item.id,
                    size: 11,
                    weight: "bold",
                    color: ui.hex(common.withAlpha(item.color, Math.max(0.2, 1 - age))),
                    noWrap: true,
                });
            })));
        }
        if (showBubble) {
            bubbleRowChildren.push(ui.row({
                key: "excode.mascot.bubble",
                align: "center",
                gap: 5,
                px: 9,
                py: 3,
                radius: 999,
                shrink: true,
                fill: ui.hex(bubble.fill),
                border: ui.hex(bubble.border),
                borderWidth: bubble.borderWidth,
            }, [
                ui.box({ key: "excode.mascot.dot", w: 5, h: 5, radius: 999, shrink: false, fill: ui.hex(pal.accent) }),
                ui.text(speechText, {
                    key: "excode.mascot.label",
                    size: 11,
                    weight: "medium",
                    color: ui.hex(bubble.text),
                    noWrap: true,
                }),
            ]));
        }
        companionChildren.push(ui.row({
            key: "excode.mascot.speech-wrap",
            align: "center",
            justify: "end",
            gap: 4,
            mb: 3,
            shrink: true,
        }, bubbleRowChildren));
    }

    companionChildren.push(spriteColumn);

    const mascotInteractive = ui.frame({
        key: opts.key || "excode.mascot.clawd",
        direction: "col",
        role: "button",
        label: "Clawd",
        help: common.isRu(ctx)
            ? "Клик — сжать и потыкать · Тянуть вверх — поднять · Навести — погладить · ПКМ — меню"
            : "Click to squish/poke · Drag up to lift · Hover to pet · Right-click for menu",
        helpSide: "top",
        focusable: true,
        cursor: rt.drag.active ? "grabbing" : "grab",
        shrink: true,
        align: "end",
        justify: "end",
        gap: 2,
        px: 4,
        pt: 2,
        pb: 0,
        mb: 0,
        mr: 28,
        fill: ui.hex("#00000000"),
        offset: { x: offset.x + shift, y: offset.y },
        pressScale: 0.90,
        hoverTransition: 0.14,
        onPress: function () { onPress(ctx, rt, slotOpts); },
        onHover: function (ev) {
            if (ev && ev.entered) {
                rt.hovered = true;
                onPet(ctx, rt, slotOpts);
            } else if (ev && ev.left) {
                rt.hovered = false;
                fireRuntime(rt, slotOpts);
            }
        },
        onDrag: function (ev) { onDragMask(ctx, rt, slotOpts, ev); },
        onContextMenu: function () { return openContextMenu(ctx, rt, slotOpts); },
    }, companionChildren);

    if (opts.placement === "inline") {
        return ui.row({ key: (opts.key || "excode.mascot") + ".inline", align: "end", justify: "center", gap: 8 }, [mascotInteractive]);
    }
    return ui.row({
        key: opts.rowKey || "excode.mascot.row",
        w: "full",
        justify: "end",
        align: "end",
        pr: 4,
        pb: 5,
        mb: 0,
        mr: 0,
        gap: 0,
        shrink: true,
    }, [mascotInteractive]);
}

function dispose(ctx) {
    const rt = RUNTIMES.get(ctx);
    if (!rt) return;
    if (rt.dropTimer) { try { clearInterval(rt.dropTimer); } catch (_e) { /* ignore */ } rt.dropTimer = null; }
    const timeouts = ["timer", "squishTimer", "petTimer", "particleTimer", "treatTimer", "tossTimer"];
    for (let i = 0; i < timeouts.length; i++) {
        const k = timeouts[i];
        if (rt[k]) { try { clearTimeout(rt[k]); } catch (_e) { /* ignore */ } rt[k] = null; }
    }
    RUNTIMES.delete(ctx);
}

module.exports = { renderMascot: renderMascot, detectMascotState: detectMascotState, dispose: dispose };
