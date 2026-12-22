// eXCode context bar + /compact, perched above the composer frame (v0.4.0).
"use strict";
const common = require("./common.js");

function sessionSpeed(session) {
    if (!session) return 0;
    const created = Number(session.created || 0);
    const updated = Number(session.updated || 0);
    const output = Number(session.usage && session.usage.output || 0);
    if (!(created > 0) || !(updated > created) || !(output > 0)) return 0;
    const secs = Math.max(1, (updated - created) / 1000);
    return Math.round(output / secs);
}

function toggleQuotaPopover(ctx) {
    const pop = common.service(ctx, "Popover");
    if (pop && typeof pop.Toggle === "function") {
        try { pop.Toggle({ id: "excode-quota", anchorKey: "excode.ctx.quota", side: "top", align: "end", gap: 8 }); } catch (_e) { /* ignore */ }
    }
}

function closePopover(ctx) {
    const pop = common.service(ctx, "Popover");
    if (pop && typeof pop.Close === "function") {
        try { pop.Close(); } catch (_e) { /* ignore */ }
    }
}

function renderContextBar(ui, ctx, snapshot, props) {
    if (!ui) return null;
    if (snapshot && (snapshot.contextBarEnabled === false || snapshot.contextBarHidden === true)) return null;
    const dark = common.isDarkState(ctx, props && props.view);
    const tok = common.surfaceTokens(snapshot, dark, ctx);
    const data = common.contextForSlot(ctx, props || {});
    const info = data.info;
    const session = data.session;
    const cats = common.CONTEXT_CATS;
    const total = Math.max(1, info.total);
    const used = Math.max(0, info.used);
    const remainPct = Math.max(0, Math.min(100, Math.round(((total - used) / total) * 100)));
    const remainColor = remainPct <= 10 ? "#dc3c3d" : (remainPct <= 20 ? "#fbb315" : "#60a5fa");
    const speed = sessionSpeed(session);

    const segments = [];
    let sum = 0;
    for (let i = 0; i < cats.length; i++) sum += Math.max(0, Number(info.values[cats[i].id]) || 0);
    if (sum > 0) {
        for (let i = 0; i < cats.length; i++) {
            const value = Math.max(0, Number(info.values[cats[i].id]) || 0);
            if (value <= 0) continue;
            segments.push(ui.box({
                key: "excode.ctx.seg." + cats[i].id,
                h: 4, grow: value, minW: 1, radius: 999,
                fill: ui.hex(cats[i].color), shrink: true,
            }));
        }
    }

    const track = ui.row({
        key: "excode.ctx.track", w: "full", h: 4, radius: 999,
        fill: ui.hex(tok.well), gap: 1, clip: true, align: "center",
    }, segments);

    const left = ui.row({ key: "excode.ctx.info.left", align: "center", gap: 10, shrink: true }, [
        ui.text("Ост. " + remainPct + "% (" + common.fmtK(used) + " / " + common.fmtK(total) + ")", {
            key: "excode.ctx.remain", size: 11, weight: "medium", color: ui.hex(remainColor), tabular: true, noWrap: true,
        }),
        ui.text("Использовано " + common.fmtTokens(used), {
            key: "excode.ctx.used", size: 11, color: ui.hex(tok.muted), tabular: true, noWrap: true,
        }),
        ui.text("Кэш " + info.cachePct + "%", {
            key: "excode.ctx.cache", size: 11, color: ui.hex(tok.muted), tabular: true, noWrap: true,
        }),
        ui.text("⚡ " + speed + " tok/s", {
            key: "excode.ctx.speed", size: 11, color: ui.hex(tok.muted), tabular: true, noWrap: true,
        }),
    ]);

    const quota = ui.box({
        key: "excode.ctx.quota",
        role: "button",
        label: common.isRu(ctx) ? "HUD контекста и токенов" : "Context and token HUD",
        help: common.isRu(ctx) ? "Открыть HUD контекста" : "Open context HUD",
        helpSide: "top",
        focusable: true,
        cursor: "pointer",
        shrink: true,
        px: 9, py: 3, radius: 999,
        fill: ui.hex(tok.chipBg),
        border: ui.hex(tok.chipBorder),
        borderWidth: tok.cardBorderWidth ? 1 : 0,
        hover: ui.hex(tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () { toggleQuotaPopover(ctx); },
    }, [
        ui.text("◯ Квота " + remainPct + "%", {
            key: "excode.ctx.quota.text", size: 11, weight: "medium",
            color: ui.hex(tok.text), tabular: true, noWrap: true,
        }),
    ]);

    const compact = ui.box({
        key: "excode.ctx.compact",
        role: "button",
        label: "/compact",
        help: common.isRu(ctx) ? "Сжать контекст сеанса" : "Compact session context",
        helpSide: "top",
        focusable: true,
        cursor: "pointer",
        shrink: true,
        px: 8, py: 3, radius: 999,
        fill: ui.hex(tok.chipBg),
        border: ui.hex(tok.chipBorder),
        borderWidth: tok.cardBorderWidth ? 1 : 0,
        hover: ui.hex(tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () { common.compactComposer(ctx); },
    }, [
        ui.text("/compact", { key: "excode.ctx.compact.text", size: 11, weight: "medium", color: ui.hex(tok.text), noWrap: true }),
    ]);

    const right = ui.row({ key: "excode.ctx.info.right", align: "center", gap: 6, shrink: true }, [quota, compact]);

    return ui.col({ key: "excode.context-bar", w: "full", maxW: 696, gap: 0, py: 2 }, [
        track,
        ui.row({ key: "excode.ctx.info", w: "full", align: "center", justify: "between", gap: 10, py: 4 }, [left, right]),
    ]);
}

function renderQuotaPopover(ui, ctx, snapshot, props) {
    if (!ui) return null;
    props = props || {};
    const dark = common.isDarkState(ctx, props && props.view);
    const tok = common.surfaceTokens(snapshot, dark, ctx);
    const data = common.contextForSlot(ctx, props || {});
    const info = data.info;
    const cats = common.CONTEXT_CATS;
    const total = Math.max(1, info.total);
    const used = Math.max(0, info.used);
    const remainPct = Math.max(0, Math.min(100, Math.round(((total - used) / total) * 100)));
    const remainColor = remainPct <= 10 ? "#dc3c3d" : (remainPct <= 20 ? "#fbb315" : tok.accent);
    const ru = common.isRu(ctx);

    let sum = 0;
    for (let i = 0; i < cats.length; i++) sum += Math.max(0, Number(info.values[cats[i].id]) || 0);
    const rows = [];
    for (let i = 0; i < cats.length; i++) {
        const cat = cats[i];
        const value = Math.max(0, Number(info.values[cat.id]) || 0);
        const share = sum > 0 ? Math.round((value / sum) * 100) : 0;
        rows.push(ui.row({ key: "excode.quota.cat." + cat.id, w: "full", align: "center", gap: 8 }, [
            ui.box({ key: "dot", w: 8, h: 8, radius: 999, fill: ui.hex(cat.color), shrink: false }),
            ui.text(ru ? cat.ru : cat.en, { key: "name", size: 11, color: ui.hex(tok.text), grow: 1, minW: 0, truncate: true, noWrap: true }),
            ui.text(common.fmtTokens(value), { key: "value", size: 11, color: ui.hex(tok.muted), tabular: true, noWrap: true }),
            ui.text(share + "%", { key: "share", size: 11, color: ui.hex(tok.subtle), tabular: true, noWrap: true, w: 34, textAlign: "right" }),
        ]));
    }

    const compactBtn = ui.box({
        key: "excode.quota.compact",
        role: "button",
        label: "/compact",
        focusable: true,
        cursor: "pointer",
        grow: 1,
        align: "center",
        justify: "center",
        px: 10, py: 6, radius: 999,
        fill: ui.hex(tok.accentContainer || tok.chipBg),
        hover: ui.hex(tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () { common.compactComposer(ctx); closePopover(ctx); },
    }, [ui.text("/compact", { key: "t", size: 12, weight: "semibold", color: ui.hex(tok.onAccentContainer || tok.text), noWrap: true })]);

    const studioBtn = ui.box({
        key: "excode.quota.studio",
        role: "button",
        label: ru ? "Открыть Claude Studio" : "Open Claude Studio",
        focusable: true,
        cursor: "pointer",
        grow: 1,
        align: "center",
        justify: "center",
        px: 10, py: 6, radius: 999,
        fill: ui.hex(tok.chipBg),
        border: ui.hex(tok.chipBorder),
        borderWidth: tok.cardBorderWidth ? 1 : 0,
        hover: ui.hex(tok.hover),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () {
            const Layout = common.service(ctx, "Layout");
            if (Layout && typeof Layout.OpenPanel === "function") {
                try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ }
            }
            closePopover(ctx);
        },
    }, [ui.text(ru ? "Открыть Claude Studio ↗" : "Open Claude Studio ↗", { key: "t", size: 12, weight: "semibold", color: ui.hex(tok.text), noWrap: true })]);

    return ui.col({
        key: "excode.quota.popover",
        w: "full",
        maxW: 320,
        radius: 24,
        pad: 14,
        gap: 12,
        fill: ui.hex(tok.popoverBg),
        border: ui.hex(tok.popoverBorder),
        borderWidth: tok.cardBorderWidth,
    }, [
        ui.col({ key: "excode.quota.head", gap: 2, w: "full" }, [
            ui.text(ru ? "HUD контекста и токенов" : "Context & token HUD", { key: "title", size: 14, weight: "bold", color: ui.hex(tok.text), noWrap: true }),
            ui.text((ru ? "Осталось " : "Remaining ") + remainPct + "% · " + common.fmtK(used) + " / " + common.fmtK(total), {
                key: "sub", size: 11, weight: "medium", color: ui.hex(remainColor), tabular: true, noWrap: true,
            }),
        ]),
        ui.col({ key: "excode.quota.cats", w: "full", gap: 5 }, rows),
        ui.row({ key: "excode.quota.actions", w: "full", gap: 8, align: "center" }, [compactBtn, studioBtn]),
    ]);
}

module.exports = {
    renderContextBar: renderContextBar,
    renderQuotaPopover: renderQuotaPopover,
};
