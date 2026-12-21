// eXCode model variant slider: five reasoning effort steps in Claude Studio's
// blue ramp (default / low / medium / high / xhigh), wrapped in a compact pill
// with the current model name. Built on the contract 1.22 `ui.slider`; changes
// are committed through `Composer.SetVariant` and persisted in plugin state.
"use strict";

const EFFORT_LEVELS = Object.freeze([
    Object.freeze({ index: 0, value: 0, id: "default", label: "Default", ru: "По умолчанию", color: "#88929f", descRu: "Вариант модели по умолчанию", descEn: "Model default variant" }),
    Object.freeze({ index: 1, value: 1, id: "low", label: "Low", ru: "Низкий", color: "#4d6bfe", descRu: "Быстро · простые правки", descEn: "Fast · quick edits" }),
    Object.freeze({ index: 2, value: 2, id: "medium", label: "Medium", ru: "Средний", color: "#6b84ff", descRu: "Баланс скорости и глубины", descEn: "Balanced speed and depth" }),
    Object.freeze({ index: 3, value: 3, id: "high", label: "High", ru: "Высокий", color: "#8fa4ff", descRu: "Глубокий анализ · сложный код", descEn: "Deep analysis · complex code" }),
    Object.freeze({ index: 4, value: 4, id: "xhigh", label: "XHigh", ru: "Сверхвысокий", color: "#b0bfff", descRu: "Максимальное рассуждение", descEn: "Maximum reasoning" }),
]);

const DEFAULT_STATE = { enabled: true, version: "0.1.0", stages: {} };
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
            if (I18n.Has(key)) { const v = I18n.T(key); if (typeof v === "string" && v) return v; }
        } catch (_e) { /* fall through */ }
    }
    return isRu(ctx) ? ru : en;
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
        if (s === "xhigh" || s === "x-high" || s === "extra" || s === "extra-high" || s === "extra high" || s === "max" || s === "ultra") return 4;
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
    if (raw === undefined || raw === null) return -1;
    const idx = toIndex(raw);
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

// Applies the variant on the active composer. Returns { attempted, ok }.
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
    if (!saved && stateVal && typeof stateVal === "object") {
        if (typeof stateVal.Set === "function" || typeof stateVal.set === "function") {
            saved = writeHandle(stateVal, level);
        } else {
            try { stateVal.modelVariant = level.id; stateVal.effortLevel = level.value; saved = true; } catch (_e) { saved = false; }
        }
    }
    if (!saved) {
        const Store = service(ctx, "Store");
        if (Store && typeof Store.Value === "function") {
            try { saved = writeHandle(Store.Value("state", DEFAULT_STATE), level); } catch (_e) { saved = false; }
        }
    }
    return saved;
}

function renderTicks(ui, index, dark, compact) {
    const track = dark ? "#2c3038" : "#e3e6ef", muted = dark ? "#88929f" : "#646871", ticks = [];
    for (let i = 0; i < EFFORT_LEVELS.length; i++) {
        const lvl = EFFORT_LEVELS[i];
        const fill = lvl.value <= index ? (lvl.id === "default" ? muted : lvl.color) : track;
        ticks.push(ui.box({ key: "tick-" + lvl.id, w: compact ? 14 : 22, h: 3, radius: 2, shrink: false, fill: ui.hex(fill) }));
    }
    return ui.row({ key: "ticks", gap: 2, align: "center", shrink: true }, ticks);
}

function renderModelSlider(ui, ctx, stateVal, props) {
    if (!ui) return null;
    props = props || {};
    const state = readState(stateVal), Composer = service(ctx, "Composer"), model = getModel(Composer);
    if (state && (state.sliderEnabled === false || state.sliderHidden === true)) return null;
    const index = currentIndex(state, props, model), level = EFFORT_LEVELS[index];
    const dark = isDark(ctx, props), ru = isRu(ctx), compact = props.compact === true;

    const levelLabel = t(ctx, "excode.effort." + level.id, ru ? level.ru : level.label, ru ? level.ru : level.label);
    const levelDesc = t(ctx, "excode.effort.desc." + level.id, ru ? level.descRu : level.descEn, ru ? level.descRu : level.descEn);
    const sliderLabel = t(ctx, "excode.effort.label", "Уровень рассуждений", "Reasoning effort");
    const modelName = model && (model.name || model.modelId) ? String(model.name || model.modelId) : "";
    const pillText = modelName ? levelLabel + " · " + modelName : levelLabel;
    const muted = dark ? "#88929f" : "#646871", accent = level.id === "default" ? muted : level.color;
    const pillFill = accent + (dark ? "33" : "22"), pillBorder = accent + (dark ? "88" : "55");

    function handleChange(event) {
        if (!event || event.committed === false) return;
        const raw = event.numberValue !== undefined ? event.numberValue : event.value;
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

    const pill = ui.row({
        key: "pill", align: "center", gap: 5, px: 7, py: 3, radius: 999, shrink: true,
        maxW: compact ? 150 : 240, fill: ui.hex(pillFill), border: ui.hex(pillBorder), borderWidth: 1,
        help: levelDesc + (modelName ? " · " + modelName : ""), helpSide: "top",
    }, [
        ui.box({ key: "dot", w: 6, h: 6, radius: 3, shrink: false, fill: ui.hex(accent) }),
        ui.text(pillText, {
            key: "txt", size: compact ? 11 : 12, weight: "medium", color: ui.hex(dark ? "#f4f9ff" : "#131416"),
            noWrap: true, truncate: true, tabular: true, lineHeight: 15,
        }),
    ]);

    const slider = ui.slider({
        key: "slider", w: compact ? 86 : 132, value: index, min: 0, max: EFFORT_LEVELS.length - 1, step: 1,
        size: "small", disabled: props.disabled === true, showValue: false,
        label: compact ? undefined : sliderLabel, help: levelDesc, helpSide: "top", onChange: handleChange,
    });

    const control = ui.col({ key: "control", gap: 3, shrink: true, align: "stretch" }, [slider, renderTicks(ui, index, dark, compact)]);

    return ui.row({
        key: props.key || "excode-model-slider", align: "center", gap: compact ? 6 : 8, pad: compact ? 2 : 4,
        px: compact ? 6 : 8, radius: 10, shrink: true, fill: ui.hex(dark ? "#1b1e26" : "#ffffff"),
        border: ui.hex(dark ? "#2c3038" : "#e3e6ef"), borderWidth: 1, role: "group",
        label: sliderLabel + ": " + levelLabel,
    }, [pill, control]);
}

// Registers the slider in `composer.toolbar`. `stateRef` may be a StoreValue
// handle, a `{ get, set }` ref, a getter function, or a plain state snapshot.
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
            id: "excode.model-slider", at: "composer.toolbar", order: 60,
            render: function (view, slotProps) {
                let uiMod = null;
                try { uiMod = require("@opencode/ui"); } catch (_e) { return null; }
                const snapshot = readState(resolvedRef);
                const props = Object.assign({}, slotProps || {}, {
                    key: "excode-model-slider", compact: Boolean(slotProps && slotProps.compact),
                    reducedMotion: Boolean(view && view.reducedMotion), stateRef: resolvedRef, onRedraw: onRedraw,
                });
                return renderModelSlider(uiMod, ctx, snapshot, props);
            },
        });
    } catch (_e) { return null; }
}

module.exports = { EFFORT_LEVELS: EFFORT_LEVELS, renderModelSlider: renderModelSlider, registerModelSliderSlot: registerModelSliderSlot };
