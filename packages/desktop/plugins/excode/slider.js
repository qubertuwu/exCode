// eXCode model variant slider: five reasoning effort steps in Claude Studio's
// blue ramp, rendered as a compact composer-toolbar pill.
"use strict";

const EFFORT_LEVELS = Object.freeze([
    Object.freeze({ index: 0, value: 0, id: "default", label: "Auto", color: "#88929f" }),
    Object.freeze({ index: 1, value: 1, id: "low", label: "Low", color: "#4d6bfe" }),
    Object.freeze({ index: 2, value: 2, id: "medium", label: "Med", color: "#6b84ff" }),
    Object.freeze({ index: 3, value: 3, id: "high", label: "High", color: "#8fa4ff" }),
    Object.freeze({ index: 4, value: 4, id: "xhigh", label: "Max", color: "#b0bfff" }),
]);

const DEFAULT_STATE = { enabled: true, modelVariant: "default" };
const SIGNALS = typeof WeakMap === "function" ? new WeakMap() : null;

function service(ctx, name) {
    try { return ctx && typeof ctx.GetService === "function" ? ctx.GetService(name) : null; } catch (_e) { return null; }
}

function isDark(ctx, props) {
    if (props && typeof props.dark === "boolean") return props.dark;
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.IsDark === "function") {
        try { return Boolean(Theme.IsDark()); } catch (_e) { /* default */ }
    }
    return true;
}

function clamp(n, lo, hi) { return n < lo ? lo : n > hi ? hi : n; }

function toIndex(raw) {
    if (raw === null || raw === undefined) return -1;
    if (typeof raw === "string") {
        const s = raw.trim().toLowerCase();
        if (s === "") return 0;
        if (/^\d+$/.test(s)) return clamp(parseInt(s, 10), 0, 4);
        if (s === "default" || s === "auto" || s === "none" || s === "off") return 0;
        if (s === "minimal" || s === "low" || s === "light") return 1;
        if (s === "medium" || s === "med" || s === "mid") return 2;
        if (s === "high" || s === "on") return 3;
        if (s === "xhigh" || s === "x-high" || s === "extra" || s === "max" || s === "ultra") return 4;
        return -1;
    }
    const n = Number(raw);
    return Number.isFinite(n) ? clamp(Math.round(n), 0, 4) : -1;
}

function readState(stateVal) {
    if (!stateVal) return null;
    try {
        if (typeof stateVal.Get === "function") { const v = stateVal.Get(); return v && typeof v === "object" ? v : null; }
        if (typeof stateVal.get === "function") { const v = stateVal.get(); return v && typeof v === "object" ? v : null; }
        if (typeof stateVal === "function") { const v = stateVal(); return v && typeof v === "object" ? v : null; }
    } catch (_e) { return null; }
    return typeof stateVal === "object" ? stateVal : null;
}

function persistedIndex(state) {
    if (!state || typeof state !== "object") return -1;
    const raw = state.modelVariant !== undefined ? state.modelVariant
        : state.effortLevel !== undefined ? state.effortLevel
            : state.effort !== undefined ? state.effort : state.variant;
    const idx = raw === undefined || raw === null ? -1 : toIndex(raw);
    return idx >= 0 ? idx : -1;
}

function getModel(Composer) {
    if (!Composer || typeof Composer.Model !== "function") return null;
    try { const m = Composer.Model(); return m && typeof m === "object" ? m : null; } catch (_e) { return null; }
}

function currentIndex(state, props, model) {
    if (props) {
        if (props.value !== undefined) { const i = toIndex(props.value); if (i >= 0) return i; }
        if (props.level !== undefined) { const i = toIndex(props.level); if (i >= 0) return i; }
    }
    const mv = model && typeof model.variant === "string" ? model.variant.trim() : "";
    if (mv) { const i = toIndex(mv); if (i >= 0) return i; }
    const persisted = persistedIndex(state);
    return persisted >= 0 ? persisted : 0;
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

function requestRedraw(ctx, props) {
    if (props && typeof props.onRedraw === "function") {
        try { props.onRedraw(); } catch (_e) { /* ignore */ }
    }
    const sig = signalFor(ctx);
    if (sig && typeof sig.Fire === "function") {
        try { sig.Fire(); } catch (_e) { /* ignore */ }
    }
}

function applyVariant(Composer, index) {
    if (!Composer || typeof Composer.SetVariant !== "function") return { attempted: false, ok: true };
    const level = EFFORT_LEVELS[index];
    const attempts = index === 0 ? [undefined, ""] : (level.id === "xhigh" ? ["xhigh", "max"] : [level.id]);
    for (let i = 0; i < attempts.length; i++) {
        let res;
        try { res = Composer.SetVariant(attempts[i]); } catch (_e) { res = false; }
        if (res !== false) return { attempted: true, ok: true };
    }
    return { attempted: true, ok: false };
}

function writeHandle(handle, level) {
    if (!handle) return false;
    try {
        if (typeof handle.Set === "function" || typeof handle.set === "function") {
            const getter = typeof handle.Get === "function" ? handle.Get : (typeof handle.get === "function" ? handle.get : null);
            let cur = null;
            if (getter) { try { cur = getter.call(handle); } catch (_e) { cur = null; } }
            const base = cur && typeof cur === "object" && !Array.isArray(cur) ? cur : {};
            const next = Object.assign({}, base, { modelVariant: level.id, effortLevel: level.value });
            if (typeof handle.Set === "function") handle.Set(next); else handle.set(next);
            return true;
        }
    } catch (_e) { return false; }
    return false;
}

function persistIndex(ctx, stateVal, props, index) {
    const level = EFFORT_LEVELS[index];
    let saved = false;
    if (props && props.stateRef) saved = writeHandle(props.stateRef, level);
    if (!saved && stateVal && typeof stateVal === "object" && (typeof stateVal.Set === "function" || typeof stateVal.set === "function")) {
        saved = writeHandle(stateVal, level);
    }
    if (!saved) {
        const Store = service(ctx, "Store");
        if (Store && typeof Store.Value === "function") {
            try { saved = writeHandle(Store.Value("state", DEFAULT_STATE), level); } catch (_e) { saved = false; }
        }
    }
    return saved;
}

function renderModelSlider(ui, ctx, stateVal, props) {
    if (!ui) return null;
    props = props || {};
    const state = readState(stateVal);
    if (state && (state.sliderEnabled === false || state.sliderHidden === true)) return null;
    const Composer = service(ctx, "Composer");
    const model = getModel(Composer);
    const index = currentIndex(state, props, model);
    const level = EFFORT_LEVELS[index];
    const dark = isDark(ctx, props);
    const label = level.label;

    function handleChange(event) {
        if (event && event.committed === false) return;
        const raw = typeof event === "number" ? event : event && (event.numberValue !== undefined ? event.numberValue : event.value);
        const next = toIndex(raw);
        if (next < 0 || next === index) return;
        const res = applyVariant(Composer, next);
        if (res.attempted && !res.ok) {
            if (typeof props.onUnsupported === "function") {
                try { props.onUnsupported(EFFORT_LEVELS[next].id); } catch (_e) { /* ignore */ }
            }
            requestRedraw(ctx, props);
            return;
        }
        persistIndex(ctx, stateVal, props, next);
        if (typeof props.onVariantChange === "function") {
            try { props.onVariantChange(EFFORT_LEVELS[next].id, EFFORT_LEVELS[next]); } catch (_e) { /* ignore */ }
        }
        requestRedraw(ctx, props);
    }

    return ui.row({
        key: "excode.slider.pill",
        align: "center",
        gap: 6,
        px: 8,
        py: 3,
        radius: 999,
        shrink: true,
        fill: ui.hex(dark ? "#161922" : "#f0f1f4"),
        border: ui.hex(dark ? "#2c3038" : "#d4d8e3"),
        borderWidth: 1,
        role: "group",
        label: label,
        help: label,
        helpSide: "top",
    }, [
        ui.box({ key: "excode.slider.dot", w: 6, h: 6, radius: 999, shrink: false, fill: ui.hex(level.color) }),
        ui.text(label, {
            key: "excode.slider.label",
            size: 11,
            weight: "medium",
            color: ui.hex(dark ? "#acb5c0" : "#4a4f5a"),
            noWrap: true,
            lineHeight: 15,
        }),
        ui.slider({
            key: "excode.slider.range",
            w: 68,
            value: index,
            min: 0,
            max: EFFORT_LEVELS.length - 1,
            step: 1,
            size: "small",
            showValue: false,
            disabled: props.disabled === true,
            onChange: handleChange,
        }),
    ]);
}

function registerModelSliderSlot(ctx, stateRef) {
    if (!ctx || typeof ctx.AddSlot !== "function") return null;
    let resolvedRef = stateRef;
    if (!resolvedRef) {
        const Store = service(ctx, "Store");
        if (Store && typeof Store.Value === "function") {
            try { resolvedRef = Store.Value("state", DEFAULT_STATE); } catch (_e) { resolvedRef = null; }
        }
    }
    const onRedraw = function () {
        const sig = signalFor(ctx);
        if (sig && typeof sig.Fire === "function") { try { sig.Fire(); } catch (_e) { /* ignore */ } }
    };
    try {
        return ctx.AddSlot({
            id: "model-slider", at: "composer.toolbar", order: 60,
            render: function (view, slotProps) {
                let uiMod = null;
                try { uiMod = require("@opencode/ui"); } catch (_e) { return null; }
                const snapshot = readState(resolvedRef);
                const props = Object.assign({}, slotProps || {}, {
                    key: "excode-model-slider", reducedMotion: Boolean(view && view.reducedMotion),
                    stateRef: resolvedRef, onRedraw: onRedraw,
                });
                return renderModelSlider(uiMod, ctx, snapshot, props);
            },
        });
    } catch (_e) { return null; }
}

module.exports = { EFFORT_LEVELS: EFFORT_LEVELS, renderModelSlider: renderModelSlider, registerModelSliderSlot: registerModelSliderSlot };
