// eXCode reasoning depth: compact toolbar trigger + starfield cosmic popover.
"use strict";
const common = require("./common.js");

const EFFORT_LEVELS = [
    { index: 0, value: "default", id: "default", label: "Auto", ru: "Авто", color: "#88929f" },
    { index: 1, value: "low", id: "low", label: "Low", ru: "Низкая", color: "#4d6bfe" },
    { index: 2, value: "medium", id: "medium", label: "Medium", ru: "Средняя", color: "#6b84ff" },
    { index: 3, value: "high", id: "high", label: "High", ru: "Высокая", color: "#a855f7" },
    { index: 4, value: "xhigh", id: "xhigh", label: "Extra High", ru: "Максимум", color: "#c084fc" },
];

function toIndex(value) {
    if (typeof value === "number" && isFinite(value)) return Math.max(0, Math.min(4, Math.round(value)));
    const s = String(value || "").trim().toLowerCase();
    if (!s) return 0;
    if (s === "0" || s === "default" || s === "auto" || s === "none") return 0;
    if (s === "1" || s === "low" || s === "minimal") return 1;
    if (s === "2" || s === "medium" || s === "med" || s === "normal") return 2;
    if (s === "3" || s === "high") return 3;
    if (s === "4" || s === "xhigh" || s === "max" || s === "extra" || s === "extra-high") return 4;
    return 0;
}

function currentIndex(ctx, snapshot, props) {
    const composer = common.service(ctx, "Composer");
    if (composer && typeof composer.Model === "function") {
        try {
            const model = composer.Model();
            if (model && model.variant != null && model.variant !== "") return toIndex(model.variant);
        } catch (_e) { /* ignore */ }
    }
    if (props && props.value != null) return toIndex(props.value);
    if (snapshot) {
        if (snapshot.modelVariant != null) return toIndex(snapshot.modelVariant);
        if (snapshot.effortLevel != null) return toIndex(snapshot.effortLevel);
    }
    return 0;
}

function applyVariant(ctx, index) {
    const composer = common.service(ctx, "Composer");
    if (!composer || typeof composer.SetVariant !== "function") return;
    const level = EFFORT_LEVELS[index] || EFFORT_LEVELS[0];
    try {
        if (index === 0) {
            if (!composer.SetVariant(undefined)) composer.SetVariant("");
            return;
        }
        if (index === 4) {
            if (!composer.SetVariant("xhigh")) composer.SetVariant("max");
            return;
        }
        composer.SetVariant(level.id);
    } catch (_e) { /* ignore */ }
}

function selectIndex(ctx, opts, index) {
    const i = Math.max(0, Math.min(4, Math.round(index)));
    applyVariant(ctx, i);
    if (opts && typeof opts.update === "function") {
        try { opts.update({ modelVariant: EFFORT_LEVELS[i].id }); } catch (_e) { /* ignore */ }
    }
    if (opts && typeof opts.onRedraw === "function") {
        try { opts.onRedraw(); } catch (_e) { /* ignore */ }
    }
}

function togglePopover(ctx) {
    const pop = common.service(ctx, "Popover");
    if (pop && typeof pop.Toggle === "function") {
        try {
            pop.Toggle({ id: "effort", anchorKey: "excode.slider.trigger", side: "top", align: "start", gap: 8 });
        } catch (_e) { /* ignore */ }
    }
}

function renderModelSlider(ui, ctx, snapshot, props) {
    if (!ui) return null;
    props = props || {};
    if (props.enabled === false) return null;
    if (snapshot && (snapshot.sliderEnabled === false || snapshot.starSliderEnabled === false || snapshot.sliderHidden === true)) return null;
    const dark = typeof props.dark === "boolean" ? props.dark : common.isDarkState(ctx, props.view);
    const idx = currentIndex(ctx, snapshot, props);
    const level = EFFORT_LEVELS[idx];
    const ru = common.isRu(ctx);
    return ui.row({
        key: "excode.slider.trigger",
        role: "button",
        label: ru ? "Глубина рассуждений" : "Reasoning depth",
        help: ru ? "Глубина рассуждений" : "Reasoning depth",
        helpSide: "top",
        focusable: true,
        shrink: true,
        align: "center",
        gap: 6,
        px: 8, py: 3,
        radius: 999,
        fill: ui.hex(dark ? "#161922" : "#f0f1f4"),
        border: ui.hex(dark ? "#2c3038" : "#d4d8e3"),
        borderWidth: 1,
        hover: ui.hex(dark ? "#1d212b" : "#e6e9f0"),
        pressScale: 0.97,
        hoverTransition: 0.12,
        onPress: function () { togglePopover(ctx); },
    }, [
        ui.box({ key: "excode.slider.dot", w: 6, h: 6, radius: 999, fill: ui.hex(level.color), shrink: false }),
        ui.text(level.label, { key: "excode.slider.label", size: 11, weight: "medium", color: ui.hex(dark ? "#acb5c0" : "#4a4f5a"), noWrap: true }),
    ]);
}

function renderEffortPopover(ui, ctx, snapshot, opts) {
    if (!ui) return null;
    opts = opts || {};
    const dark = typeof opts.dark === "boolean" ? opts.dark : common.isDarkState(ctx, opts.view);
    const idx = currentIndex(ctx, snapshot, opts);
    const level = EFFORT_LEVELS[idx];
    const ru = common.isRu(ctx);
    const progress = idx / 4;
    const shaderId = opts.shaderId || null;
    const uniforms = [progress, idx, dark ? 1 : 0, 0];

    const trackChild = ui.box({ key: "excode.effort.track.bg", w: "full", h: 32, radius: 999, fill: ui.hex("#1b1b24"), shrink: false });
    let track;
    if (shaderId) {
        track = ui.shader({
            key: "excode.effort.track",
            w: "full",
            h: 32,
            radius: 999,
            shader: shaderId,
            uniforms: uniforms,
            clock: true,
            pending: "unshaded",
            shrink: false,
            clip: true,
        }, [trackChild]);
    } else {
        track = ui.row({
            key: "excode.effort.track",
            w: "full", h: 32, radius: 999,
            fill: ui.hex("#1b1b24"),
            border: ui.hex("#3a384c"), borderWidth: 1,
            px: 4, align: "center",
            clip: true,
        }, [
            ui.box({ key: "excode.effort.fill", h: 24, grow: Math.max(0.02, progress), radius: 999, fill: ui.hex("#7c3aed") }),
            ui.box({ key: "excode.effort.rest", h: 24, grow: Math.max(0.02, 1 - progress), fill: ui.hex("#00000000") }),
        ]);
    }

    const buttons = [];
    for (let i = 0; i < EFFORT_LEVELS.length; i++) {
        const lv = EFFORT_LEVELS[i];
        const active = i === idx;
        buttons.push(ui.col({
            key: "excode.effort.opt." + i,
            role: "button",
            label: lv.label,
            focusable: true,
            grow: 1,
            minW: 0,
            align: "center",
            gap: 4,
            py: 4,
            px: 2,
            radius: 8,
            fill: ui.hex(active ? "#2a2438" : "#00000000"),
            onPress: function () { selectIndex(ctx, opts, i); },
            hoverTransition: 0.12,
        }, [
            ui.box({
                key: "excode.effort.optdot." + i,
                w: active ? 8 : 6, h: active ? 8 : 6, radius: 999,
                fill: ui.hex(lv.color),
                shrink: false,
                opacity: active ? 1 : 0.72,
            }),
            ui.text(lv.label === "Extra High" ? (ru ? "Макс." : "Extra") : (ru ? lv.ru : lv.label), {
                key: "excode.effort.optlabel." + i,
                size: 10, weight: active ? "semibold" : "normal",
                color: ui.hex(active ? "#f4f9ff" : "#88929f"),
                noWrap: true,
            }),
        ]));
    }

    return ui.col({
        key: "excode.effort.popover",
        w: "full",
        maxW: 280,
        radius: 16,
        pad: 14,
        gap: 12,
        fill: ui.hex("#1b1b24"),
        border: ui.hex("#3a384c"),
        borderWidth: 1,
    }, [
        ui.row({ key: "excode.effort.header", w: "full", justify: "between", align: "center", gap: 8 }, [
            ui.text(ru ? "Глубина рассуждений" : "Reasoning depth", {
                key: "excode.effort.title", size: 13, weight: "semibold", color: ui.hex("#f4f9ff"), noWrap: true,
            }),
            ui.text(level.label, {
                key: "excode.effort.active", size: 13, weight: "bold", color: ui.hex(idx >= 3 ? "#c084fc" : "#a855f7"), noWrap: true,
            }),
        ]),
        track,
        ui.row({ key: "excode.effort.options", w: "full", gap: 4, align: "center" }, buttons),
    ]);
}

module.exports = {
    EFFORT_LEVELS: EFFORT_LEVELS,
    renderModelSlider: renderModelSlider,
    renderEffortPopover: renderEffortPopover,
    toIndex: toIndex,
};
