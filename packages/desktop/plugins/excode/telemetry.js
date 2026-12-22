// eXCode bottom telemetry strip under the composer (start screen + session).
"use strict";
const common = require("./common.js");

function telemetryData(ctx, props) {
    const data = common.contextForSlot(ctx, props || {});
    const session = data.session || {};
    const info = data.info || {};
    const usage = session.usage || {};
    const output = common.num(usage.output);
    const calls = common.num(session.messages);
    let turns = 0;
    const timeline = common.service(ctx, "Timeline");
    if (timeline && typeof timeline.Turns === "function" && session.id) {
        try {
            const list = timeline.Turns(session.id);
            if (list && typeof list.length === "number") turns = list.length;
        } catch (_e) { /* ignore */ }
    }
    const steps = common.num(info.steps);
    const speed = speedOf(session);
    const total = common.num(session.usage ? common.tokensOf(session.usage) : info.used);
    const ctxUsed = common.num(info.used);
    const displayTotal = Math.max(total, ctxUsed);
    return {
        calls: calls,
        steps: steps,
        speed: speed,
        total: displayTotal,
        cache: common.num(info.cachePct),
        turns: turns,
        output: output,
        quota: 88,
    };
}

function speedOf(session) {
    if (!session) return 0;
    const start = common.num(session.usageCreated || session.created);
    const end = common.num(session.updated);
    const out = common.num(session.usage && session.usage.output);
    if (!(start > 0) || !(end > start) || !(out > 0)) return 0;
    return Math.round(out / Math.max(1, (end - start) / 1000));
}

function separator(ui, key) {
    return ui.text("·", { key: key, size: 11, color: ui.hex("#5b6270"), noWrap: true });
}

function renderTelemetry(ui, ctx, snapshot, props) {
    if (!ui) return null;
    if (snapshot && snapshot.telemetryEnabled === false) return null;
    const d = telemetryData(ctx, props);
    const muted = ui.hex("#88929f");
    const val = ui.hex("#d8dee9");

    const line1 = ui.row({ key: "excode.telemetry.line1", align: "center", gap: 6, justify: "center", wrap: true }, [
        ui.row({ key: "excode.telemetry.calls", align: "center", gap: 4, shrink: true }, [
            ui.text(String(d.calls), { key: "excode.telemetry.calls.v", size: 11, weight: "medium", color: val, tabular: true, noWrap: true }),
            ui.text("выз.", { key: "excode.telemetry.calls.l", size: 11, color: muted, noWrap: true }),
        ]),
        ui.row({ key: "excode.telemetry.steps", align: "center", gap: 4, shrink: true }, [
            ui.text(String(d.steps), { key: "excode.telemetry.steps.v", size: 11, weight: "medium", color: val, tabular: true, noWrap: true }),
            ui.text("шагов", { key: "excode.telemetry.steps.l", size: 11, color: muted, noWrap: true }),
        ]),
        separator(ui, "excode.telemetry.s1"),
        ui.row({ key: "excode.telemetry.speed", align: "center", gap: 4, shrink: true }, [
            ui.text("⚡", { key: "excode.telemetry.bolt", size: 11, color: ui.hex("#eab308"), noWrap: true }),
            ui.text(d.speed + " tok/s", { key: "excode.telemetry.speed.v", size: 11, color: muted, tabular: true, noWrap: true }),
        ]),
        separator(ui, "excode.telemetry.s2"),
        ui.text(common.fmtTokens(d.total) + " tok", { key: "excode.telemetry.total", size: 11, color: muted, tabular: true, noWrap: true }),
        separator(ui, "excode.telemetry.s3"),
        ui.text(d.cache + "% Кэш", { key: "excode.telemetry.cache", size: 11, color: muted, tabular: true, noWrap: true }),
    ]);

    const line2 = ui.row({ key: "excode.telemetry.line2", align: "center", gap: 10, justify: "center", wrap: true }, [
        ui.text("Сеанс " + common.fmtTokens(d.total), { key: "excode.telemetry.line2.session", size: 11, color: muted, tabular: true, noWrap: true }),
        ui.text("|", { key: "excode.telemetry.line2.d1", size: 11, color: ui.hex("#4a5060"), noWrap: true }),
        ui.text(d.turns + " ходов / " + d.calls + " вызовов", { key: "excode.telemetry.line2.turns", size: 11, color: muted, tabular: true, noWrap: true }),
        ui.text("|", { key: "excode.telemetry.line2.d2", size: 11, color: ui.hex("#4a5060"), noWrap: true }),
        ui.text("Вывод " + common.fmtTokens(d.output), { key: "excode.telemetry.line2.out", size: 11, color: muted, tabular: true, noWrap: true }),
        ui.text("|", { key: "excode.telemetry.line2.d3", size: 11, color: ui.hex("#4a5060"), noWrap: true }),
        ui.text("Ост. квоты " + d.quota + "%", { key: "excode.telemetry.line2.quota", size: 11, color: muted, tabular: true, noWrap: true }),
    ]);

    return ui.col({
        key: "excode.telemetry",
        w: "full",
        maxW: 696,
        gap: 6,
        pt: 4,
        pb: 2,
    }, [
        line1,
        ui.box({ key: "excode.telemetry.divider", w: "full", h: 1, fill: ui.hex("#252832"), shrink: false }),
        line2,
    ]);
}

function renderTelemetryToolbar(ui, ctx, snapshot, props) {
    if (!ui) return null;
    if (snapshot && snapshot.telemetryEnabled === false) return null;
    const d = telemetryData(ctx, props);
    return ui.row({
        key: "excode.telemetry.toolbar",
        align: "center",
        gap: 6,
        px: 8,
        py: 3,
        radius: 999,
        fill: ui.hex("#161922"),
        border: ui.hex("#2c3038"),
        borderWidth: 1,
        shrink: true,
    }, [
        ui.text("⚡", { key: "excode.telemetry.tb.bolt", size: 11, color: ui.hex("#eab308"), noWrap: true }),
        ui.text(d.speed + " tok/s", { key: "excode.telemetry.tb.speed", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true }),
        ui.text("· " + common.fmtTokens(d.total) + " tok", { key: "excode.telemetry.tb.total", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true }),
        ui.text("· " + d.cache + "% Кэш", { key: "excode.telemetry.tb.cache", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true }),
    ]);
}

module.exports = { renderTelemetry: renderTelemetry, renderTelemetryToolbar: renderTelemetryToolbar };
