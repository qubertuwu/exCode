// eXCode hub: the single UI shared by the side panel (`excode-hub`) and the
// settings page (`excode`). Four tabs, three of them architectural slots;
// Personalization is wired to the persistent state.
"use strict";
const themes = require("./themes.js");
const m3 = require("./m3.js");
const mascot = require("./mascot.js");
const heatmap = require("./heatmap.js");
const SKINS = [
    {
        id: "original", radius: 1.0, theme: "excode-antigravity", name: "Original", short: "Orig", badge: "Original",
        descRu: "Antigravity · 21px", descEn: "Antigravity · 21px",
        swatches: ["#13161d", "#1b1e26", "#4d6bfe"],
    },
    {
        id: "material-you", radius: 1.5, theme: "excode-material-you", name: "Material You", short: "M3", badge: "M3",
        descRu: "M3 tonal · 24px", descEn: "M3 tonal · 24px",
        swatches: ["#13161d", "#1b1e26", "#6750A4"],
    },
    {
        id: "liquid-glass", radius: 1.65, theme: "excode-liquid-glass", name: "Apple Liquid Glass", short: "Glass", badge: "Glass",
        descRu: "Frosted · 22px", descEn: "Frosted · 22px",
        swatches: ["#13161d", "#1b1e26", "#8fa4ff"],
    },
];
const FONTS = [
    { value: "Inter", label: "Inter" }, { value: "OpenMono", label: "OpenMono" },
    { value: "CommitMono", label: "CommitMono" }, { value: "JetBrains Mono", label: "JetBrains Mono" },
    { value: "", label: "System" },
];
const COLOR_FIELDS = ["accent", "bg", "text", "border"];
const EDITORS = typeof WeakMap === "function" ? new WeakMap() : null;
const LOCALS = typeof WeakMap === "function" ? new WeakMap() : null;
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
function tokens(dark) {
    if (dark) {
        return {
            canvas: "#13161d", well: "#0e1117", card: "#1b1e26", borderSubtle: "#23262e",
            border: "#2c3038", accent: "#4d6bfe", accentSoft: "#8fa4ff", text: "#f4f9ff",
            text2: "#acb5c0", muted: "#88929f", success: "#63c59a",
        };
    }
    return {
        canvas: "#fbfcff", well: "#f7f9ff", card: "#ffffff", borderSubtle: "#e3e6ef",
        border: "#d4d8e3", accent: "#4d6bfe", accentSoft: "#3b56d9", text: "#131416",
        text2: "#4a4f5a", muted: "#646871", success: "#1f8b4c",
    };
}
function hexValue(v) {
    const s = String(v == null ? "" : v).trim();
    if (/^#[0-9a-fA-F]{6}$/.test(s)) return s.toUpperCase();
    if (/^[0-9a-fA-F]{6}$/.test(s)) return "#" + s.toUpperCase();
    return null;
}
function safeHex(ui, value, fallback) {
    return ui.hex(hexValue(value) || fallback);
}
function localFor(ctx) {
    if (!LOCALS) return { group: "AI IDEs" };
    if (!LOCALS.has(ctx)) LOCALS.set(ctx, { group: "AI IDEs" });
    return LOCALS.get(ctx);
}
function makeEditor(ctx, initial) {
    if (!ctx || typeof ctx.CreateEditor !== "function") return null;
    try { return ctx.CreateEditor(String(initial || "")); } catch (_e) { return null; }
}
function editorsFor(ctx, s) {
    let ed = EDITORS ? EDITORS.get(ctx) : null;
    if (!ed) {
        ed = {
            seed: makeEditor(ctx, s.m3Seed), brand: makeEditor(ctx, s.brandName),
            accent: makeEditor(ctx, s.customColors.accent), bg: makeEditor(ctx, s.customColors.bg),
            text: makeEditor(ctx, s.customColors.text), border: makeEditor(ctx, s.customColors.border),
        };
        if (EDITORS) EDITORS.set(ctx, ed);
    }
    return ed;
}
function setEditor(editor, text) {
    if (!editor || typeof editor.SetText !== "function") return;
    try { editor.SetText(String(text == null ? "" : text)); } catch (_e) { /* ignore */ }
}
function syncEditor(editor, text) {
    if (!editor) return;
    try {
        const focused = typeof editor.Focused === "function" && editor.Focused();
        const current = typeof editor.Text === "function" ? editor.Text() : null;
        if (!focused && current !== String(text == null ? "" : text)) editor.SetText(String(text == null ? "" : text));
    } catch (_e) { /* ignore */ }
}
function editorText(editor, fallback) {
    try {
        if (editor && typeof editor.Text === "function") {
            const val = editor.Text();
            if (typeof val === "string" && val.trim() !== "") return val;
        }
    } catch (_e) { /* ignore */ }
    return fallback;
}
function setScheme(ctx, mode) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.SetScheme === "function") {
        try { Theme.SetScheme(mode === "light" ? "light" : "dark"); } catch (_e) { /* ignore */ }
    }
}
function previewColors(spec, dark) {
    const v = spec ? (dark ? (spec.dark || spec.light) : (spec.light || spec.dark)) : null;
    const ov = (v && v.overrides) || {};
    const pal = (v && v.palette) || {};
    return {
        bg: ov["background-base"] || pal.neutral || "#13161d",
        card: ov["surface-raised-base"] || pal.neutral || "#1b1e26",
        accent: ov["icon-interactive-base"] || pal.primary || "#4d6bfe",
        border: ov["border-base"] || "#2c3038",
        text: ov["text-base"] || pal.ink || "#f4f9ff",
    };
}
function activeSkinFor(s) {
    const raw = String((s && s.skin) || "").trim().toLowerCase();
    const alias = { antigravity: "original", materialyou: "material-you", m3: "material-you", glass: "liquid-glass" };
    const id = alias[raw] || raw;
    return SKINS.find((skin) => skin.id === id) || SKINS[0];
}
function section(ui, ctx, opts) {
    const tok = tokens(opts.dark);
    return ui.col({
        key: opts.key, w: "full", gap: 10, pad: 12, radius: 14, shrink: true,
        fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.row({ key: opts.key + "-head", w: "full", align: "center", justify: "between", gap: 8 }, [
            ui.text(opts.title, { key: "title", size: 13, weight: "semibold", color: ui.hex(tok.text), noWrap: true }),
            opts.badge ? ui.badge({ key: "badge", text: opts.badge, variant: "subtle" }) : null,
        ].filter(Boolean)),
        opts.hint ? ui.text(opts.hint, { key: "hint", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 16 }) : null,
    ].concat(opts.children || []).filter(Boolean));
}
function settingsToggle(ui, ctx, opts) {
    return ui.settingsRow(
        { key: "row-" + opts.id, id: opts.id, title: opts.title, description: opts.description },
        ui.switch({
            key: "switch-" + opts.id, checked: opts.checked === true,
            onChange: (ev) => { if (ev && typeof ev.checked === "boolean") opts.onChange(ev.checked); },
        }),
    );
}
function skinCard(ui, ctx, opts) {
    const skin = opts.skin, dark = opts.dark, tok = tokens(dark), active = opts.active;
    const strip = ui.row({ key: "strip", w: "full", gap: 4, align: "center" }, skin.swatches.map((color, i) =>
        ui.box({ key: "sw" + i, h: 6, grow: 1, minW: 8, radius: 999, fill: safeHex(ui, color, "#4d6bfe") }),
    ));
    return ui.col({
        key: "skin-" + skin.id, w: "31%", minW: 160, grow: 1, shrink: true, pad: 10, gap: 6, radius: 12,
        align: "start", selected: active, focusable: true, cursor: "pointer", hoverTransition: 0.12,
        onPress: () => opts.onPress(skin),
        fill: ui.hex(active ? tok.card : tok.well),
        border: ui.hex(active ? tok.accent : tok.border), borderWidth: active ? 2 : 1,
    }, [
        strip,
        ui.text(skin.name, {
            key: "name", w: "full", size: 12, weight: "semibold", color: ui.hex(tok.text), wrap: true, lineHeight: 16,
        }),
        ui.text(t(ctx, "skin." + skin.id + "Desc", skin.descRu, skin.descEn), {
            key: "desc", w: "full", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 15,
        }),
    ]);
}
function renderAutorotation(ui, ctx, dark) {
    const tok = tokens(dark);
    const card = (key, title, desc) => ui.row({
        key: key, w: "full", gap: 8, align: "start", pad: 9, px: 10, radius: 10,
        fill: ui.hex(tok.well), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.col({ key: "txt", gap: 1, grow: 1 }, [
            ui.text(title, { key: "t", size: 12, weight: "medium", color: ui.hex(tok.text) }),
            ui.text(desc, { key: "d", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 15 }),
        ]),
    ]);
    return section(ui, ctx, {
        key: "autoro-section", dark: dark,
        title: t(ctx, "panel.tab.autorotation", "Авторотация", "Autorotation"),
        badge: t(ctx, "panel.phase3", "Фаза 3", "Phase 3"),
        hint: t(ctx, "autorotation.desc", "Подключение к шлюзу и автоматическая смена моделей появятся вместе с мостом шлюза.", "Gateway connection and automatic model switching arrive with the gateway bridge."),
        children: [
            ui.row({
                key: "gateway-status", w: "full", align: "center", gap: 8, pad: 10, radius: 10,
                fill: ui.hex(tok.well), border: ui.hex(tok.border), borderWidth: 1,
            }, [
                ui.box({ key: "dot", w: 8, h: 8, radius: 999, fill: ui.hex(tok.muted) }),
                ui.col({ key: "txt", gap: 1, grow: 1 }, [
                    ui.text("127.0.0.1:10808", { key: "addr", size: 12, weight: "semibold", mono: true, color: ui.hex(tok.text) }),
                    ui.text(t(ctx, "autorotation.status.disconnected", "Шлюз не подключён", "Gateway is not connected"), { key: "s", size: 11, color: ui.hex(tok.text2) }),
                ]),
            ]),
            ui.text(t(ctx, "autorotation.controls", "Будущие настройки", "Planned controls"), { key: "controls", size: 12, weight: "semibold", color: ui.hex(tok.text) }),
            card("auto-endpoint", t(ctx, "autorotation.control.endpoint", "Адрес шлюза", "Gateway endpoint"), t(ctx, "autorotation.control.endpointDesc", "Подключение к локальному или удалённому шлюзу", "Connect to a local or remote gateway")),
            card("auto-policy", t(ctx, "autorotation.control.policy", "Правила переключения", "Switching policy"), t(ctx, "autorotation.control.policyDesc", "Лимиты, приоритеты и здоровье провайдеров", "Limits, priorities and provider health")),
            card("auto-health", t(ctx, "autorotation.control.health", "Проверка доступности", "Health checks"), t(ctx, "autorotation.control.healthDesc", "Автоматический обход недоступных моделей", "Skip unavailable models automatically")),
        ],
    });
}
function renderAutoprompts(ui, ctx, dark) {
    const tok = tokens(dark);
    const rows = [
        ["preset-base", t(ctx, "autoprompts.preset.base", "Базовый", "Baseline")],
        ["preset-strict", t(ctx, "autoprompts.preset.strict", "Строгий", "Strict")],
        ["preset-research", t(ctx, "autoprompts.preset.research", "Исследование", "Research")],
    ].map(([key, name]) => ui.row({
        key: key, w: "full", align: "center", justify: "between", gap: 8, pad: 9, px: 10, radius: 10,
        fill: ui.hex(tok.well), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.text(name, { key: "n", size: 12, weight: "medium", color: ui.hex(tok.text) }),
        ui.badge({ key: "b", text: t(ctx, "autoprompts.preview", "Превью", "Preview"), variant: "subtle" }),
    ]));
    return section(ui, ctx, {
        key: "prompts-section", dark: dark, title: "Auto JB",
        badge: t(ctx, "panel.phase3", "Фаза 3", "Phase 3"),
        hint: t(ctx, "autoprompts.notice", "Архитектурный слот Фаз 3–4", "Architectural slot for Phases 3–4"),
        children: [
            ui.text(t(ctx, "autoprompts.autoJbDesc", "Пресеты автономного режима", "Autonomous mode presets"), { key: "auto-desc", size: 12, color: ui.hex(tok.muted) }),
        ].concat(rows),
    });
}
function renderPersonalization(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const tok = tokens(dark);
    const ed = editorsFor(ctx, s);
    const local = localFor(ctx);
    const update = deps.update;
    const applySkin = (skin) => update({ skin: skin.id, radiusScale: skin.radius, activeTheme: skin.theme });
    const children = [];
    const activeSkin = activeSkinFor(s);
    // Skins
    children.push(section(ui, ctx, {
        key: "skins-section", dark: dark, title: t(ctx, "personal.skins", "Скины интерфейса", "Interface skins"),
        children: [ui.row({ key: "skins-row", w: "full", wrap: true, gap: 8, align: "stretch" }, SKINS.map((skin) =>
            skinCard(ui, ctx, { skin: skin, state: s, dark: dark, active: activeSkin.id === skin.id, onPress: applySkin }),
        ))],
    }));
    // Theme gallery (33)
    const catalog = themes.getThemeCatalog(s.m3Seed, s.customColors);
    const groups = ["AI IDEs", "Skins", "Vibrant", "OllieCode", "Custom"];
    if (groups.indexOf(local.group) < 0) local.group = "AI IDEs";
    const listed = catalog.filter((th) => th.group === local.group);
    const filters = groups.map((g) => ui.button({
        key: "filter-" + g, text: g, size: "small", variant: local.group === g ? "primary" : "ghost",
        pressed: local.group === g,
        onPress: () => { local.group = g; if (deps.redraw) deps.redraw(); },
    }));
    const schemeToggle = ui.segmented({
        key: "excode-scheme", shrink: true, value: dark ? "dark" : "light", showLabels: true,
        items: [{ id: "dark", label: "Dark" }, { id: "light", label: "Light" }],
        onChange: (ev) => {
            if (!ev || !ev.value) return;
            setScheme(ctx, ev.value === "light" ? "light" : "dark");
            if (deps.redraw) deps.redraw();
        },
    });
    const grid = ui.row({ key: "theme-grid", w: "full", wrap: true, gap: 7, align: "stretch" }, listed.map((th) => {
        const pc = previewColors(th.spec, dark);
        const active = s.activeTheme === th.id;
        return ui.box({
            key: "theme-" + th.id, w: "31%", minW: 150, grow: 1, pad: 8, gap: 6, radius: 10,
            align: "start", selected: active, focusable: true, cursor: "pointer", hoverTransition: 0.12,
            fill: ui.hex(tok.well), border: ui.hex(active ? tok.accent : tok.border), borderWidth: active ? 2 : 1,
            onPress: () => update({ activeTheme: th.id }),
        }, [
            ui.row({ key: "sw", gap: 4, align: "center", shrink: false }, [
                ui.box({ key: "bg", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.bg, "#13161d") }),
                ui.box({ key: "cd", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.card, "#1b1e26") }),
                ui.box({ key: "ac", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.accent, "#4d6bfe") }),
            ]),
            ui.text(th.name, { key: "n", size: 11, weight: active ? "semibold" : "medium", color: ui.hex(tok.text), noWrap: true, truncate: true, lineHeight: 15 }),
        ]);
    }));
    children.push(section(ui, ctx, {
        key: "themes-section", dark: dark,
        title: t(ctx, "personal.themes", "Галерея тем", "Theme gallery") + " (" + catalog.length + ")",
        children: [
            ui.row({ key: "theme-controls", w: "full", align: "center", justify: "between", gap: 8, wrap: true }, [
                ui.row({ key: "theme-filters", wrap: true, gap: 5, align: "center", grow: 1 }, filters),
                schemeToggle,
            ]),
            grid,
        ],
    }));
    // Material You dynamic seed
    const seeds = m3.M3_PRESET_SEEDS || [];
    const seedSwatches = ui.row({ key: "seed-swatches", w: "full", wrap: true, gap: 6, align: "center" }, seeds.map((preset) => {
        const selected = s.m3Seed === preset.seed;
        return ui.box({
            key: "seed-" + preset.id, w: 22, h: 22, radius: 999, shrink: false, focusable: true,
            fill: safeHex(ui, preset.seed, "#6750A4"),
            border: ui.hex(selected ? tok.accent : tok.border), borderWidth: selected ? 2 : 1,
            selected: selected, help: preset.name + " · " + preset.seed, helpSide: "top", cursor: "pointer",
            onPress: () => {
                setEditor(ed.seed, preset.seed);
                update({ m3Seed: preset.seed, skin: "material-you", radiusScale: 1.5, activeTheme: "excode-material-you" });
            },
        });
    }));
    syncEditor(ed.seed, s.m3Seed);
    const applySeed = () => {
        const next = hexValue(editorText(ed.seed, s.m3Seed));
        if (next) update({ m3Seed: next, skin: "material-you", radiusScale: 1.5, activeTheme: "excode-material-you" });
    };
    const seedField = ed.seed ? ui.field({
        key: "seed-field", editor: ed.seed, placeholder: "#6750A4", size: "small", mono: true, w: 130,
        onSubmit: () => applySeed(),
    }) : null;
    children.push(section(ui, ctx, {
        key: "seed-section", dark: dark,
        title: t(ctx, "personal.seed", "Material You — Динамический цвет", "Material You — Dynamic color"),
        children: [
            seedSwatches,
            ui.row({ key: "seed-row", w: "full", gap: 8, align: "center", wrap: true }, [
                seedField,
                ui.button({ key: "seed-apply", text: t(ctx, "personal.apply", "Применить", "Apply"), size: "small", variant: "primary", onPress: applySeed }),
            ].filter(Boolean)),
        ],
    }));
    // Custom theme constructor + brand
    const custom = s.customColors || {};
    const colorField = (key) => {
        const editor = ed[key] || null;
        const current = hexValue(custom[key]) || "#4d6bfe";
        syncEditor(editor, custom[key] || "");
        const label = key === "accent" ? t(ctx, "color.accent", "Акцент", "Accent")
            : key === "bg" ? t(ctx, "color.bg", "Фон", "Background")
                : key === "text" ? t(ctx, "color.text", "Текст", "Text") : t(ctx, "color.border", "Границы", "Border");
        const applyOne = () => {
            const next = hexValue(editorText(editor, custom[key]));
            if (!next) return;
            const nextColors = Object.assign({}, custom, { [key]: next });
            update({ customColors: nextColors, activeTheme: "excode-custom" });
            setScheme(ctx, nextColors.mode === "light" ? "light" : "dark");
        };
        return ui.row({ key: "color-row-" + key, w: "full", gap: 8, align: "center" }, [
            ui.box({ key: "swatch", w: 18, h: 18, radius: 5, shrink: false, fill: safeHex(ui, current, "#4d6bfe"), border: ui.hex(tok.border), borderWidth: 1 }),
            ui.text(label, { key: "label", size: 12, color: ui.hex(tok.text), w: 84, noWrap: true }),
            editor ? ui.field({
                key: "field-" + key, editor: editor, placeholder: current, size: "small", mono: true, grow: 1, minW: 100,
                onSubmit: applyOne,
            }) : null,
        ].filter(Boolean));
    };
    const applyColors = () => {
        const nextColors = Object.assign({}, custom);
        for (const key of COLOR_FIELDS) {
            const val = hexValue(editorText(ed[key], custom[key]));
            if (val) nextColors[key] = val;
        }
        update({ customColors: nextColors, activeTheme: "excode-custom" });
        setScheme(ctx, nextColors.mode === "light" ? "light" : "dark");
    };
    const modeValue = custom.mode === "light" ? "light" : "dark";
    const modeSegment = ui.segmented({
        key: "custom-mode", shrink: true, value: modeValue, showLabels: true,
        items: [
            { id: "dark", label: t(ctx, "scheme.dark", "Тёмная", "Dark") },
            { id: "light", label: t(ctx, "scheme.light", "Светлая", "Light") },
        ],
        onChange: (ev) => {
            if (!ev || !ev.value) return;
            const mode = ev.value === "light" ? "light" : "dark";
            update({ customColors: Object.assign({}, custom, { mode: mode }), activeTheme: "excode-custom" });
            setScheme(ctx, mode);
        },
    });
    const radiusSlider = ui.slider({
        key: "radius-slider", w: "full", value: Number(s.radiusScale) || 1, min: 0.5, max: 2.2, step: 0.05,
        label: t(ctx, "personal.radius", "Скругления", "Corner radius"), showValue: true,
        onChange: (ev) => {
            if (!ev || ev.committed === false) return;
            const raw = ev.numberValue !== undefined ? ev.numberValue : ev.value;
            const val = Math.round(Math.max(0.5, Math.min(2.2, Number(raw))) * 100) / 100;
            if (Number.isFinite(val)) update({ radiusScale: val });
        },
    });
    const fontPills = ui.row({ key: "font-pills", w: "full", gap: 5, align: "center", wrap: true }, FONTS.map((font) => {
        const active = (s.uiFont || "") === font.value;
        return ui.button({
            key: "font-" + font.label, text: font.label, size: "small", variant: active ? "primary" : "ghost", pressed: active,
            onPress: () => update({ uiFont: font.value }),
        });
    }));
    syncEditor(ed.brand, s.brandName || "eXCode");
    const applyBrand = (force) => {
        const raw = force !== undefined ? force : editorText(ed.brand, s.brandName || "eXCode");
        const value = String(raw || "").trim() || "eXCode";
        setEditor(ed.brand, value);
        update({ brandName: value });
    };
    const brandField = ed.brand ? ui.field({
        key: "brand-field", editor: ed.brand, placeholder: "eXCode", size: "small", grow: 1, minW: 150,
        onSubmit: () => applyBrand(),
    }) : null;
    children.push(section(ui, ctx, {
        key: "custom-section", dark: dark,
        title: t(ctx, "personal.custom", "Конструктор темы и бренд", "Theme constructor and brand"),
        children: [
            ...COLOR_FIELDS.map(colorField),
            ui.col({ key: "custom-radius-group", w: "full", gap: 10, shrink: true }, [
                ui.row({ key: "custom-actions", w: "full", gap: 8, align: "center", wrap: true }, [
                    ui.button({ key: "apply-colors", text: t(ctx, "personal.applyColors", "Применить цвета", "Apply colors"), size: "small", variant: "primary", onPress: applyColors }),
                    modeSegment,
                ]),
                ui.row({ key: "radius-row", w: "full", gap: 6, align: "center", wrap: true }, [
                    ui.text(t(ctx, "personal.radius", "Скругления", "Corner radius"), { key: "rl", size: 12, color: ui.hex(tok.text), w: 100 }),
                    ui.box({ key: "rs", grow: 1, minW: 180 }, [radiusSlider]),
                    ui.text(String((Number(s.radiusScale) || 1).toFixed(2)), { key: "rv", size: 12, mono: true, tabular: true, color: ui.hex(tok.muted) }),
                ]),
            ]),
            fontPills,
            ui.row({ key: "brand-row", w: "full", gap: 8, align: "center", wrap: true }, [
                ui.text(t(ctx, "personal.brand", "Бренд (вместо «OpenCode»)", "Brand (instead of “OpenCode”)"), { key: "bl", size: 12, color: ui.hex(tok.text), w: "full" }),
                brandField,
                ui.button({ key: "brand-excode", text: "eXCode", size: "small", variant: "neutral", onPress: () => applyBrand("eXCode") }),
                ui.button({ key: "brand-opencode", text: "OpenCode", size: "small", variant: "neutral", onPress: () => applyBrand("OpenCode") }),
            ].filter(Boolean)),
        ],
    }));
    // Claude Studio & widgets
    const studioChildren = [
        settingsToggle(ui, ctx, { id: "excode-mascot", title: t(ctx, "studio.mascot", "Маскот над композером", "Mascot over composer"), description: t(ctx, "studio.mascotDesc", "Пиксельный Clawd над полем ввода", "Pixel Clawd above the composer"), checked: s.mascotEnabled, onChange: (v) => update({ mascotEnabled: v }) }),
        settingsToggle(ui, ctx, { id: "excode-slider", title: t(ctx, "studio.slider", "Ползунок модели", "Model slider"), description: t(ctx, "studio.sliderDesc", "Выбор варианта модели в панели композера", "Choose the model variant in the composer toolbar"), checked: s.sliderEnabled, onChange: (v) => update({ sliderEnabled: v }) }),
        settingsToggle(ui, ctx, { id: "excode-heatmap", title: t(ctx, "studio.heatmap", "Тепловая карта", "Heatmap"), description: t(ctx, "studio.heatmapDesc", "Тепловая карта активности сессий", "Session activity heatmap"), checked: s.heatmapEnabled, onChange: (v) => update({ heatmapEnabled: v }) }),
        settingsToggle(ui, ctx, { id: "excode-heatmap-sidebar", title: t(ctx, "studio.heatmapSidebar", "Heatmap в сайдбаре", "Heatmap in sidebar"), description: t(ctx, "studio.heatmapSidebarDesc", "Компактная тепловая карта в боковой панели", "Compact heatmap in the sidebar"), checked: s.heatmapInSidebar, onChange: (v) => update({ heatmapInSidebar: v }) }),
    ];
    if (s.heatmapEnabled) {
        const h = heatmap.renderHeatmap(ui, ctx, s, { key: "excode-heatmap-preview", compact: false, weeks: 12, enabled: true });
        if (h) studioChildren.push(h);
    } else {
        studioChildren.push(ui.text(t(ctx, "studio.heatmapOff", "Тепловая карта выключена", "Heatmap is off"), { key: "heatmap-off", size: 11, color: ui.hex(tok.muted) }));
    }
    children.push(section(ui, ctx, {
        key: "studio-section", dark: dark,
        title: t(ctx, "personal.studio", "Claude Studio и виджеты", "Claude Studio & widgets"),
        children: studioChildren,
    }));
    return ui.col({ key: "excode-personalization", w: "full", gap: 12, shrink: true }, children);
}
function renderHub(ui, ctx, dark) {
    const tok = tokens(dark);
    const item = (key, value, label) => ui.col({
        key: "stat-" + key, grow: 1, minW: 120, gap: 2, pad: 12, radius: 12, align: "center",
        fill: ui.hex(tok.well), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.text(String(value), { key: "v", size: 24, weight: "bold", tabular: true, color: ui.hex(tok.text) }),
        ui.text(label, { key: "l", size: 11, color: ui.hex(tok.muted), textAlign: "center" }),
    ]);
    return section(ui, ctx, {
        key: "hub-section", dark: dark,
        title: t(ctx, "panel.tab.hub", "Хаб магазинов", "Store hub"),
        badge: t(ctx, "panel.phase4", "Фаза 4", "Phase 4"),
        hint: t(ctx, "hub.desc", "Каталог магазинов и установка расширений появятся в Фазе 4. Индекс Фазы 1 уже готов.", "Store catalog and extension installs arrive in Phase 4. The Phase 1 index is ready."),
        children: [
            ui.row({ key: "hub-stats", w: "full", wrap: true, gap: 8, align: "stretch" }, [
                item("skills", 728, t(ctx, "hub.skills", "Скиллов", "Skills")),
                item("categories", 14, t(ctx, "hub.categories", "Категорий", "Categories")),
                item("mcp", 17, t(ctx, "hub.mcp", "MCP-серверов", "MCP servers")),
            ]),
            ui.text(t(ctx, "hub.phase", "Архитектурный слот Фазы 4", "Phase 4 architectural slot"), { key: "hub-note", size: 11, color: ui.hex(tok.muted) }),
        ],
    });
}
function renderPanel(ui, ctx, view, s, deps) {
    if (!ui) return null;
    const dark = !view || view.dark !== false;
    const tok = tokens(dark);
    const tab = ["autorotation", "autoprompts", "personalization", "hub"].indexOf(s.activeTab) >= 0 ? s.activeTab : "personalization";
    const activeSkin = activeSkinFor(s);
    const catalog = themes.getThemeCatalog(s.m3Seed, s.customColors);
    const activeTheme = catalog.find((th) => th.id === s.activeTheme);
    const meta = activeSkin.name + " · " + (activeTheme ? activeTheme.name : (s.activeTheme || "excode-antigravity"));
    const mascotNode = mascot.renderMascot(ui, ctx, s, {
        key: "excode-hero-mascot", placement: "inline", view: view,
        reducedMotion: Boolean(view && view.reducedMotion), dark: dark,
    });
    const hero = ui.row({
        key: "excode-hero", w: "full", align: "center", justify: "between", gap: 14, wrap: true, shrink: true,
        pad: 14, radius: 14, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.col({ key: "hero-left", gap: 4, grow: 1, minW: 200, shrink: true }, [
            ui.row({ key: "hero-title-row", align: "center", gap: 8, wrap: true, shrink: true }, [
                ui.text("eXCode Studio", { key: "title", size: 18, weight: "bold", color: ui.hex(tok.text), noWrap: true }),
                ui.badge({ key: "ver", text: "v" + (s.version || "0.2.0"), variant: "subtle", mono: true }),
            ]),
            ui.text(meta, { key: "meta", size: 12, color: ui.hex(tok.text2), noWrap: true, truncate: true }),
        ]),
        mascotNode,
    ].filter(Boolean));
    const tabs = ui.row({
        key: "excode-tabs", w: "full", fill: ui.hex(tok.well), radius: 10, pad: 4, gap: 4,
        align: "center", shrink: true,
    }, [
        ui.segmented({
            key: "excode-panel-tabs", grow: 1, value: tab, showLabels: true,
            items: [
                { id: "autorotation", label: t(ctx, "panel.tab.autorotation", "Авторотация", "Autorotation"), icon: "refresh" },
                { id: "autoprompts", label: t(ctx, "panel.tab.autoprompts", "Автопромпты", "Autoprompts"), icon: "prompt" },
                { id: "personalization", label: t(ctx, "panel.tab.personalization", "Персонализация", "Personalization"), icon: "sliders" },
                { id: "hub", label: t(ctx, "panel.tab.hub", "Хаб магазинов", "Store hub"), icon: "cube" },
            ],
            onChange: (ev) => { if (ev && ev.value && ev.value !== tab) deps.update({ activeTab: ev.value }); },
        }),
    ]);
    const body = tab === "autorotation" ? renderAutorotation(ui, ctx, dark)
        : tab === "autoprompts" ? renderAutoprompts(ui, ctx, dark)
            : tab === "hub" ? renderHub(ui, ctx, dark)
                : renderPersonalization(ui, ctx, view, s, deps);
    return ui.col({
        key: "excode-hub-panel", w: "full", h: "full", gap: 12, pad: 14, shrink: true,
        fill: ui.hex(tok.canvas), role: "region", label: "eXCode",
    }, [hero, tabs, body]);
}
function renderSidebar(ui, ctx, view, s, deps) {
    if (!ui) return null;
    deps = deps || {};
    const dark = !view || view.dark !== false;
    const tok = tokens(dark);
    const Layout = service(ctx, "Layout");
    const open = () => { if (Layout && typeof Layout.OpenPanel === "function") { try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ } } };
    const activeSkin = activeSkinFor(s);
    const applySkin = (skin) => { if (typeof deps.update === "function") deps.update({ skin: skin.id, radiusScale: skin.radius, activeTheme: skin.theme }); };
    const children = [
        ui.row({
            key: "excode-sidebar-head", w: "full", align: "center", gap: 6, focusable: true, role: "button",
            cursor: "pointer", label: "eXCode", help: t(ctx, "panel.openHint", "Открыть панель eXCode", "Open the eXCode panel"),
            helpSide: "top", onPress: open,
        }, [
            ui.box({ key: "dot", w: 8, h: 8, radius: 999, shrink: false, fill: ui.hex("#4d6bfe") }),
            ui.text("eXCode", { key: "name", size: 13, weight: "bold", color: ui.hex(tok.text), noWrap: true, grow: 1 }),
            ui.badge({ key: "skin-badge", text: activeSkin.badge, variant: "subtle" }),
        ]),
        ui.row({ key: "excode-sidebar-skins", w: "full", gap: 6, align: "center" }, SKINS.map((skin) => {
            const active = activeSkin.id === skin.id;
            return ui.box({
                key: "sidebar-skin-" + skin.id, grow: 1, align: "center", justify: "center", px: 8, py: 4, radius: 999,
                focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.12,
                label: skin.name, help: skin.name, helpSide: "top", onPress: () => applySkin(skin),
                fill: ui.hex(active ? "#4d6bfe" : (dark ? "#0e1117" : "#f0f1f4")),
                border: ui.hex(active ? "#4d6bfe" : tok.border), borderWidth: 1,
            }, [
                ui.text(skin.short, { key: "t", size: 11, weight: active ? "semibold" : "medium", color: ui.hex(active ? "#ffffff" : tok.text2), noWrap: true, lineHeight: 15 }),
            ]);
        })),
    ];
    if (s.heatmapInSidebar !== false && s.heatmapEnabled !== false) {
        const h = heatmap.renderHeatmap(ui, ctx, s, { key: "excode-sidebar-heatmap", compact: true, weeks: 8, enabled: true });
        if (h) children.push(h);
    }
    return ui.col({
        key: "excode-sidebar-entry", w: "full", gap: 8, pad: 10, radius: 12, shrink: true,
        fill: ui.hex(dark ? "#1b1e26" : "#ffffff"), border: ui.hex(dark ? "#2c3038" : "#d4d8e3"), borderWidth: 1,
    }, children.filter(Boolean));
}
module.exports = { renderPanel: renderPanel, renderSidebar: renderSidebar, SKINS: SKINS, FONTS: FONTS, COLOR_FIELDS: COLOR_FIELDS };
