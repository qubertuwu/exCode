// eXCode per-message telemetry capsule (slot session.message.footer).
"use strict";
const common = require("./common.js");

function shortModelName(props) {
    const raw = String((props && (props.model || props.provider)) || "model");
    const tail = raw.split("/").pop() || raw;
    const clean = tail.replace(/^claude-/, "").replace(/-\d{8}$/, "");
    return clean.length > 20 ? clean.slice(0, 19) + "…" : clean;
}

function turnNumber(ctx, props) {
    const timeline = common.service(ctx, "Timeline");
    const sessionId = props && props.sessionId;
    if (timeline && sessionId && typeof timeline.Turns === "function") {
        try {
            const turns = timeline.Turns(sessionId);
            if (turns && typeof turns.length === "number") {
                const id = props.messageId;
                for (let i = 0; i < turns.length; i++) {
                    const t = turns[i];
                    if (t && (t.messageId === id || t.id === id || t.id === props.sessionId)) return i + 1;
                }
                return Math.max(1, turns.length);
            }
        } catch (_e) { /* ignore */ }
    }
    return 1;
}

function speedOf(ctx, props) {
    const sessions = common.service(ctx, "Sessions");
    const out = common.num(props && props.outputTokens);
    if (!sessions || !props || !props.sessionId) return 0;
    try {
        const session = typeof sessions.Get === "function" ? sessions.Get(props.sessionId, props.server) : null;
        if (!session) return 0;
        const start = common.num(session.usageCreated || session.windowStart || session.created);
        const end = common.num(session.updated);
        if (start > 0 && end > start && out > 0) return Math.round(out / Math.max(1, (end - start) / 1000));
    } catch (_e) { /* ignore */ }
    return 0;
}

function renderMessageFooter(ui, ctx, snapshot, props) {
    if (!ui) return null;
    const p = props || {};
    const input = common.num(p.inputTokens);
    const output = common.num(p.outputTokens);
    const reasoning = common.num(p.reasoningTokens);
    const cacheRead = common.num(p.cacheReadTokens);
    const cacheWrite = common.num(p.cacheWriteTokens);
    const steps = common.num(p.steps);
    const ctxUsed = input + cacheRead + cacheWrite;
    const delta = input + cacheWrite;
    const deltaColor = delta >= 15000 ? "#f87171" : (delta >= 5000 ? "#fbb315" : "#10b981");
    const deltaBg = delta >= 15000 ? "#4c1d24" : (delta >= 5000 ? "#fbb31524" : "#10b9811f");
    const denom = input + cacheRead + cacheWrite;
    const cachePct = denom > 0 ? Math.round((cacheRead / denom) * 100) : 0;
    const speed = speedOf(ctx, p);
    const turn = turnNumber(ctx, p);

    const children = [
        ui.text("#T" + turn, { key: "excode.mf.turn", size: 11, weight: "bold", color: ui.hex("#60a5fa"), tabular: true, noWrap: true }),
        ui.text(shortModelName(p), { key: "excode.mf.model", size: 11, color: ui.hex("#d8dee9"), noWrap: true }),
        ui.text("· Конт. " + common.fmtTokens(ctxUsed), { key: "excode.mf.ctx", size: 11, color: ui.hex("#949aa6"), tabular: true, noWrap: true }),
        ui.box({
            key: "excode.mf.delta", px: 5, py: 1, radius: 999, fill: ui.hex(deltaBg), shrink: true, align: "center", justify: "center",
        }, [ui.text("+" + common.fmtTokens(delta), {
            key: "excode.mf.delta.t", size: 10, weight: "semibold", color: ui.hex(deltaColor), tabular: true, noWrap: true,
        })]),
        ui.text("· Вывод " + common.fmtTokens(output), { key: "excode.mf.out", size: 11, color: ui.hex("#f4f9ff"), tabular: true, noWrap: true }),
    ];
    if (reasoning > 0) {
        children.push(ui.text("Разм. " + common.fmtTokens(reasoning), { key: "excode.mf.reason", size: 11, color: ui.hex("#a78bfa"), tabular: true, noWrap: true }));
    }
    if (steps > 0) {
        children.push(ui.text("🔧 ×" + steps, { key: "excode.mf.steps", size: 11, color: ui.hex("#949aa6"), tabular: true, noWrap: true }));
    }
    children.push(ui.row({ key: "excode.mf.speed", align: "center", gap: 3, shrink: true }, [
        ui.text("⚡", { key: "excode.mf.bolt", size: 11, color: ui.hex("#eab308"), noWrap: true }),
        ui.text(speed + " tok/s", { key: "excode.mf.speed.text", size: 11, color: ui.hex("#949aa6"), tabular: true, noWrap: true }),
    ]));
    children.push(ui.text("Кэш " + cachePct + "%", { key: "excode.mf.cache", size: 11, color: ui.hex("#949aa6"), tabular: true, noWrap: true }));

    return ui.row({
        key: "excode.message-footer",
        align: "center",
        gap: 8,
        px: 9,
        py: 4,
        radius: 8,
        fill: ui.hex("#191c24"),
        border: ui.hex("#2b2f3b"),
        borderWidth: 1,
        wrap: true,
    }, children);
}

module.exports = { renderMessageFooter: renderMessageFooter };
