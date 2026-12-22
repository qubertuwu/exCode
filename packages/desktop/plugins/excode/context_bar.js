// eXCode context bar + /compact, perched above the composer frame.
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

function renderContextBar(ui, ctx, snapshot, props) {
    if (!ui) return null;
    if (snapshot && (snapshot.contextBarEnabled === false || snapshot.contextBarHidden === true)) return null;
    const dark = common.isDarkState(ctx, props && props.view);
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
                h: 4,
                grow: value,
                minW: 1,
                radius: 999,
                fill: ui.hex(cats[i].color),
                shrink: true,
            }));
        }
    }

    const track = ui.row({
        key: "excode.ctx.track",
        w: "full",
        h: 4,
        radius: 999,
        fill: ui.hex("#282b34"),
        gap: 1,
        clip: true,
        align: "center",
    }, segments);

    const left = ui.row({ key: "excode.ctx.info.left", align: "center", gap: 10, shrink: true }, [
        ui.text("Ост. " + remainPct + "% (" + common.fmtK(used) + " / " + common.fmtK(total) + ")", {
            key: "excode.ctx.remain", size: 11, weight: "medium", color: ui.hex(remainColor), tabular: true, noWrap: true,
        }),
        ui.text("Использовано " + common.fmtTokens(used), {
            key: "excode.ctx.used", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true,
        }),
        ui.text("Кэш " + info.cachePct + "%", {
            key: "excode.ctx.cache", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true,
        }),
        ui.text("⚡ " + speed + " tok/s", {
            key: "excode.ctx.speed", size: 11, color: ui.hex("#88929f"), tabular: true, noWrap: true,
        }),
    ]);

    const quota = ui.row({
        key: "excode.ctx.quota",
        align: "center", gap: 4, px: 9, py: 3, radius: 999,
        fill: ui.hex("#1e212a"), border: ui.hex("#353945"), borderWidth: 1, shrink: true,
    }, [
        ui.text("◯ Квота 88%", { key: "excode.ctx.quota.text", size: 11, weight: "medium", color: ui.hex("#d8dee9"), tabular: true, noWrap: true }),
    ]);

    const compact = ui.box({
        key: "excode.ctx.compact",
        role: "button",
        label: "/compact",
        help: common.isRu(ctx) ? "Сжать контекст сеанса" : "Compact session context",
        helpSide: "top",
        focusable: true,
        shrink: true,
        px: 8, py: 3, radius: 6,
        fill: ui.hex("#242731"), border: ui.hex("#3a3f4d"), borderWidth: 1,
        hover: ui.hex("#2b2f3c"),
        pressScale: 0.97,
        onPress: function () {
            common.compactComposer(ctx);
        },
    }, [ui.text("/compact", { key: "excode.ctx.compact.text", size: 11, weight: "medium", color: ui.hex("#d8dee9"), noWrap: true })]);

    const right = ui.row({ key: "excode.ctx.info.right", align: "center", gap: 6, shrink: true }, [quota, compact]);

    return ui.col({
        key: "excode.context-bar",
        w: "full",
        maxW: 696,
        gap: 0,
        py: 2,
    }, [
        track,
        ui.row({
            key: "excode.ctx.info",
            w: "full",
            align: "center",
            justify: "between",
            gap: 10,
            py: 4,
        }, [left, right]),
    ]);
}

module.exports = { renderContextBar: renderContextBar };
