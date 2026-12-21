// eXCode hub: the single UI shared by the side panel (`excode-hub`) and the
// settings page (`excode`). Four sections, three of them architectural slots
// for later phases; Personalization is fully wired to the persistent state.
"use strict";

const themes = require("./themes.js");
const m3 = require("./m3.js");
const mascot = require("./mascot.js");
const heatmap = require("./heatmap.js");

const SKINS = [
    { id: "original", radius: 1.0, theme: "excode-antigravity" },
    { id: "material-you", radius: 1.45, theme: "excode-material-you" },
    { id: "liquid-glass", radius: 1.65, theme: "excode-liquid-glass" },
];

const FONTS = [
    { value: "", label: "System" },
    { value: "Inter", label: "Inter" },
    { value: "OpenMono", label: "OpenMono" },
    { value: "CommitMono", label: "CommitMono" },
    { value: "JetBrains Mono", label: "JetBrains Mono" },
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

function hexValue(v) {
    const s = String(v == null ? "" : v).trim();
    if (/^#[0-9a-fA-F]{6}$/.test(s)) return s.toUpperCase();
    if (/^[0-9a-fA-F]{6}$/.test(s)) return "#" + s.toUpperCase();
    return null;
}

function safeHex(ui, value, fallback) {
    const v = hexValue(value) || fallback;
    return ui.hex(v);
}

function localFor(ctx) {
    if (!LOCALS) return { group: "OllieCode" };
    if (!LOCALS.has(ctx)) LOCALS.set(ctx, { group: "OllieCode" });
    return LOCALS.get(ctx);
}

function makeEditor(ctx, initial) {
    if (!ctx || typeof ctx.CreateEditor !== "function") return null;
    try { return ctx.CreateEditor(String(initial || "")); } catch (_e) { return null; }
}

function editorsFor(ctx, s) {
    if (!EDITORS) {
        return {
            seed: makeEditor(ctx, s.m3Seed), brand: makeEditor(ctx, s.brandName),
            accent: makeEditor(ctx, s.customColors.accent), bg: makeEditor(ctx, s.customColors.bg),
            text: makeEditor(ctx, s.customColors.text), border: makeEditor(ctx, s.customColors.border),
        };
    }
    let ed = EDITORS.get(ctx);
    if (!ed) {
        ed = {
            seed: makeEditor(ctx, s.m3Seed), brand: makeEditor(ctx, s.brandName),
            accent: makeEditor(ctx, s.customColors.accent), bg: makeEditor(ctx, s.customColors.bg),
            text: makeEditor(ctx, s.customColors.text), border: makeEditor(ctx, s.customColors.border),
        };
        EDITORS.set(ctx, ed);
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

function previewColors(spec) {
    const dark = (spec && (spec.dark || spec.light)) || {};
    const ov = dark.overrides || {};
    const pal = dark.palette || {};
    return {
        bg: ov["background-base"] || pal.neutral || "#12141b",
        accent: ov["icon-interactive-base"] || pal.primary || "#6c8eff",
        border: ov["border-base"] || pal.primary || "#2a3040",
        text: ov["text-base"] || pal.ink || "#e8ecf5",
    };
}

function section(ui, ctx, opts) {
    const dark = opts.dark;
    return ui.col({
        key: opts.key, w: "full", gap: 10, pad: 12, radius: 14, shrink: true,
        fill: ui.hex(dark ? "#181b23" : "#ffffff"),
        border: ui.hex(dark ? "#2a3040" : "#dfe3ee"), borderWidth: 1,
    }, [
        ui.row({ key: opts.key + "-head", w: "full", align: "center", justify: "between", gap: 8 }, [
            ui.text(opts.title, { key: "title", size: 13, weight: "semibold", color: ui.hex(dark ? "#e8ecf5" : "#161922"), noWrap: true }),
            opts.badge ? ui.badge({ key: "badge", text: opts.badge, variant: "subtle" }) : null,
        ].filter(Boolean)),
        opts.hint ? ui.text(opts.hint, { key: "hint", size: 12, color: ui.hex(dark ? "#88929f" : "#646871"), wrap: true, lineHeight: 17 }) : null,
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
    const s = opts.state, skin = opts.skin, dark = opts.dark, active = s.skin === skin.id;
    return ui.box({
        key: "skin-" + skin.id, w: "31%", minW: 165, grow: true, pad: 10, gap: 4, radius: 12,
        align: "start", selected: active, focusable: true, onPress: () => opts.onPress(skin),
        fill: ui.hex(active ? (dark ? "#1d2436" : "#eef3ff") : (dark ? "#141720" : "#f7f8fc")),
        border: ui.hex(active ? "#6c8eff" : (dark ? "#2a3040" : "#dfe3ee")), borderWidth: active ? 2 : 1,
    }, [
        ui.row({ key: "top", w: "full", align: "center", justify: "between", gap: 6 }, [
            ui.text(opts.name, { key: "name", size: 12, weight: "semibold", color: ui.hex(dark ? "#e8ecf5" : "#161922"), noWrap: true }),
            active ? ui.badge({ key: "on", text: t(ctx, "panel.active", "Активно", "Active"), variant: "accent" }) : null,
        ].filter(Boolean)),
        ui.text(opts.desc, { key: "desc", size: 11, color: ui.hex(dark ? "#88929f" : "#646871"), wrap: true, lineHeight: 15 }),
    ]);
}


function uiColorStatic(darkHex, lightHex, dark) { return dark ? darkHex : lightHex; }

function renderAutorotation(ui, ctx, dark) {
    const I = (ru, en) => (isRu(ctx) ? ru : en);
    const card = (key, title, desc) => ui.row({ key: key, w: "full", gap: 8, align: "start" }, [
        ui.box({ key: "dot", w: 7, h: 7, mt: 5, radius: 4, shrink: false, fill: ui.hex(dark ? "#46506a" : "#c2c9da") }),
        ui.col({ key: "txt", gap: 1, grow: 1 }, [
            ui.text(title, { key: "t", size: 12, weight: "medium", color: ui.hex(dark ? "#e8ecf5" : "#161922") }),
            ui.text(desc, { key: "d", size: 11, color: ui.hex(dark ? "#88929f" : "#646871"), wrap: true, lineHeight: 15 }),
        ]),
    ]);
    return section(ui, ctx, {
        key: "autoro-section", dark: dark, title: t(ctx, "autorotation.gateway", "Шлюз", "Gateway"),
        badge: t(ctx, "panel.phase3", "Фаза 3", "Phase 3"),
        hint: t(ctx, "autorotation.desc", "Подключение к шлюзу и автоматическая смена моделей появятся вместе с мостом шлюза.", "Gateway connection and automatic model switching arrive with the gateway bridge."),
        children: [
            ui.row({ key: "gateway-status", w: "full", align: "center", gap: 8, pad: 10, radius: 10, fill: ui.hex(dark ? "#141720" : "#f7f8fc"), border: ui.hex(dark ? "#2a3040" : "#dfe3ee"), borderWidth: 1 }, [
                ui.box({ key: "dot", w: 8, h: 8, radius: 4, fill: ui.hex("#88929f") }),
                ui.col({ key: "txt", gap: 1, grow: 1 }, [
                    ui.text(t(ctx, "autorotation.status.disconnected", "Шлюз не подключён", "Gateway is not connected"), { key: "s", size: 12, weight: "medium", color: ui.hex(dark ? "#e8ecf5" : "#161922") }),
                    ui.text(t(ctx, "autorotation.phase", "Архитектурный слот Фазы 3", "Phase 3 architectural slot"), { key: "p", size: 11, color: ui.hex(dark ? "#88929f" : "#646871") }),
                ]),
            ]),
            ui.text(t(ctx, "autorotation.controls", "Будущие настройки", "Planned controls"), { key: "controls", size: 12, weight: "semibold", color: ui.hex(dark ? "#e8ecf5" : "#161922") }),
            card("auto-endpoint", t(ctx, "autorotation.control.endpoint", "Адрес шлюза", "Gateway endpoint"), t(ctx, "autorotation.control.endpointDesc", "Подключение к локальному или удалённому шлюзу", "Connect to a local or remote gateway")),
            card("auto-policy", t(ctx, "autorotation.control.policy", "Правила переключения", "Switching policy"), t(ctx, "autorotation.control.policyDesc", "Лимиты, приоритеты и здоровье провайдеров", "Limits, priorities and provider health")),
            card("auto-health", t(ctx, "autorotation.control.health", "Проверка доступности", "Health checks"), t(ctx, "autorotation.control.healthDesc", "Автоматический обход недоступных моделей", "Skip unavailable models automatically")),
            ui.text(t(ctx, "autorotation.notice", "Контролы появятся после подключения шлюза в Фазе 3.", "Controls appear once the Phase 3 gateway is connected."), { key: "note", size: 11, color: ui.hex(dark ? "#88929f" : "#646871"), wrap: true }),
            ] ,
    });
}

function renderAutoprompts(ui, ctx, dark) {
    const preset = (key, name) => ui.row({ key: key, w: "full", align: "center", justify: "between", gap: 8, pad: 9, px: 10, radius: 9, fill: ui.hex(dark ? "#141720" : "#f7f8fc"), border: ui.hex(dark ? "#2a3040" : "#dfe3ee"), borderWidth: 1 }, [
        ui.text(name, { key: "n", size: 12, weight: "medium", color: ui.hex(dark ? "#e8ecf5" : "#161922") }),
        ui.badge({ key: "b", text: t(ctx, "autoprompts.preview", "Превью", "Preview"), variant: "subtle" }),
    ]);
    return section(ui, ctx, {
        key: "prompts-section", dark: dark, title: t(ctx, "autoprompts.autoJb", "Auto JB", "Auto JB"),
        badge: t(ctx, "panel.phase3", "Фаза 3", "Phase 3"),
        hint: t(ctx, "autoprompts.notice", "Архитектурный слот Фаз 3–4", "Architectural slot for Phases 3–4"),
        children: [
            ui.text(t(ctx, "autoprompts.autoJbDesc", "Пресеты автономного режима", "Autonomous mode presets"), { key: "auto-desc", size: 12, color: ui.hex(dark ? "#88929f" : "#646871") }),
            preset("preset-base", t(ctx, "autoprompts.preset.base", "Базовый", "Baseline")),
            preset("preset-strict", t(ctx, "autoprompts.preset.strict", "Строгий", "Strict")),
            preset("preset-research", t(ctx, "autoprompts.preset.research", "Исследование", "Research")),
        ],
    });
}

function renderPersonalization(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const darkHex = { card: "#181b23", soft: "#141720", border: "#2a3040", text: "#e8ecf5", muted: "#88929f" };
    const lightHex = { card: "#ffffff", soft: "#f7f8fc", border: "#dfe3ee", text: "#161922", muted: "#646871" };
    const pal = dark ? darkHex : lightHex;
    const ed = editorsFor(ctx, s);
    const local = localFor(ctx);
    const update = deps.update;
    const applySkin = (skin) => update({ skin: skin.id, radiusScale: skin.radius, activeTheme: skin.theme });
    const children = [];

    // 1. Skins
    const skinDefs = [
        { skin: SKINS[0], name: "Original", desc: t(ctx, "skin.originalDesc", "Классические радиусы и палитра eXCode", "Classic radii and the eXCode palette") },
        { skin: SKINS[1], name: "Material You", desc: t(ctx, "skin.materialYouDesc", "Мягкие скругления и динамические цвета M3", "Rounded geometry and dynamic M3 color") },
        { skin: SKINS[2], name: "Apple Liquid Glass", desc: t(ctx, "skin.liquidGlassDesc", "Крупные радиусы и прозрачные поверхности", "Large radii and translucent surfaces") },
    ];
    children.push(section(ui, ctx, {
        key: "skins-section", dark: dark, title: t(ctx, "personal.skins", "Скины интерфейса", "Interface skins"),
        children: [ui.row({ key: "skins-row", w: "full", wrap: true, gap: 8, align: "stretch" }, [
            skinCard(ui, ctx, { skin: skinDefs[0].skin, name: skinDefs[0].name, desc: skinDefs[0].desc, state: s, dark: dark, onPress: applySkin }),
            skinCard(ui, ctx, { skin: skinDefs[1].skin, name: skinDefs[1].name, desc: skinDefs[1].desc, state: s, dark: dark, onPress: applySkin }),
            skinCard(ui, ctx, { skin: skinDefs[2].skin, name: skinDefs[2].name, desc: skinDefs[2].desc, state: s, dark: dark, onPress: applySkin }),
        ])],
    }));

    // 2. Theme gallery
    const catalog = themes.getThemeCatalog(s.m3Seed, s.customColors);
    const groups = themes.THEME_GROUPS || ["OllieCode", "AI IDEs", "Vibrant", "Skins", "Custom"];
    if (groups.indexOf(local.group) < 0) local.group = groups[0];
    const listed = catalog.filter((th) => th.group === local.group);
    const filters = ui.row({ key: "theme-filters", w: "full", wrap: true, gap: 5, align: "center" }, groups.map((g) =>
        ui.button({
            key: "filter-" + g, text: g, size: "small", variant: local.group === g ? "primary" : "ghost",
            pressed: local.group === g,
            onPress: () => { local.group = g; if (deps.redraw) deps.redraw(); },
        }),
    ));
    const grid = ui.row({ key: "theme-grid", w: "full", wrap: true, gap: 7, align: "stretch" }, listed.map((th) => {
        const pc = previewColors(th.spec);
        const active = s.activeTheme === th.id;
        return ui.box({
            key: "theme-" + th.id, w: "48%", minW: 190, grow: true, pad: 8, px: 9, gap: 8, radius: 10,
            align: "center", selected: active, focusable: true, hoverTransition: 0.12,
            fill: ui.hex(active ? (dark ? "#1d2436" : "#eef3ff") : uiColorStatic("#141720", "#f7f8fc", dark)),
            border: ui.hex(active ? "#6c8eff" : pal.border), borderWidth: active ? 2 : 1,
            onPress: () => update({ activeTheme: th.id }),
        }, [
            ui.row({ key: "sw", gap: 3, align: "center", shrink: false }, [
                ui.box({ key: "bg", w: 18, h: 18, radius: 5, fill: safeHex(ui, pc.bg, "#12141b"), border: safeHex(ui, pc.border, "#2a3040"), borderWidth: 1 }),
                ui.box({ key: "ac", w: 9, h: 18, radius: 4, fill: safeHex(ui, pc.accent, "#6c8eff") }),
                ui.box({ key: "tx", w: 4, h: 18, radius: 2, fill: safeHex(ui, pc.text, "#e8ecf5") }),
            ]),
            ui.col({ key: "name", gap: 1, grow: 1, align: "start" }, [
                ui.text(th.name, { key: "n", size: 12, weight: active ? "semibold" : "medium", color: ui.hex(pal.text), noWrap: true, truncate: true }),
                ui.text(th.id, { key: "id", size: 10, color: ui.hex(pal.muted), mono: true, noWrap: true, truncate: true }),
            ]),
            active ? ui.badge({ key: "on", text: "✓", variant: "accent" }) : null,
        ].filter(Boolean));
    }));
    children.push(section(ui, ctx, {
        key: "themes-section", dark: dark, title: t(ctx, "personal.themes", "Галерея тем", "Theme gallery"),
        hint: t(ctx, "personal.themesHint", "Выбранная тема сохраняется в activeTheme. Палитра применяется в Настройки › Оформление.", "The selection is saved in activeTheme. Pick the active palette in Settings › Appearance."),
        children: [filters, grid],
    }));

    // 3. Material You seed
    const seedColors = m3.M3_PRESET_SEEDS || [];
    const seedSwatches = ui.row({ key: "seed-swatches", w: "full", wrap: true, gap: 6, align: "center" }, seedColors.map((preset) => ui.box({
        key: "seed-" + preset.id, w: 28, h: 28, radius: 14, shrink: false, focusable: true,
        fill: safeHex(ui, preset.seed, "#6750A4"),
        border: safeHex(ui, s.m3Seed === preset.seed ? "#e8ecf5" : "#2a3040", "#2a3040"), borderWidth: s.m3Seed === preset.seed ? 2 : 1,
        selected: s.m3Seed === preset.seed, help: preset.name + " · " + preset.seed, helpSide: "top",
        onPress: () => { setEditor(ed.seed, preset.seed); update({ m3Seed: preset.seed, skin: "material-you", radiusScale: 1.45, activeTheme: "excode-material-you" }); },
    })));
    syncEditor(ed.seed, s.m3Seed);
    const seedApply = () => {
        const next = hexValue(editorText(ed.seed, s.m3Seed));
        if (next) update({ m3Seed: next, skin: "material-you", radiusScale: 1.45, activeTheme: "excode-material-you" });
    };
    const seedField = ed.seed ? ui.field({
        key: "seed-field", editor: ed.seed, placeholder: "#6750A4", size: "small", mono: true, w: 130,
        onSubmit: () => seedApply(),
    }) : null;
    children.push(section(ui, ctx, {
        key: "seed-section", dark: dark, title: t(ctx, "personal.seed", "Динамический seed Material You", "Material You dynamic seed"),
        hint: t(ctx, "personal.seedDesc", "Цвет-источник для пересборки темы excode-material-you.", "Source color used to rebuild excode-material-you."),
        children: [seedSwatches, ui.row({ key: "seed-row", w: "full", gap: 8, align: "center", wrap: true }, [
            seedField,
            ui.button({ key: "seed-apply", text: t(ctx, "personal.apply", "Применить", "Apply"), size: "small", variant: "primary", onPress: seedApply }),
        ].filter(Boolean))],
    }));

    // 4. Custom theme constructor + branding
    const custom = s.customColors || {};
    const colorField = (key) => {
        const editor = ed[key] || null;
        const current = hexValue(custom[key]) || "#000000";
        syncEditor(editor, custom[key] || "");
        const labelKey = key === "accent" ? t(ctx, "color.accent", "Акцент", "Accent")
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
            ui.box({ key: "swatch", w: 24, h: 24, radius: 7, shrink: false, fill: safeHex(ui, current, "#6c8eff"), border: ui.hex(pal.border), borderWidth: 1 }),
            ui.text(labelKey, { key: "label", size: 12, color: ui.hex(pal.text), w: 76, noWrap: true }),
            editor ? ui.field({
                key: "field-" + key, editor: editor, placeholder: current, size: "small", mono: true, grow: true, minW: 100,
                onSubmit: applyOne,
            }) : null,
            ui.button({ key: "apply-" + key, text: t(ctx, "personal.apply", "Применить", "Apply"), size: "small", variant: "ghost", onPress: applyOne }),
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
    const fontSelect = ui.select({
        key: "font-select", w: 190, shrink: true, value: s.uiFont || "", options: FONTS,
        onChange: (ev) => { if (ev && typeof ev.value === "string") update({ uiFont: ev.value }); },
    });
    syncEditor(ed.brand, s.brandName || "eXCode");
    const applyBrand = (force) => {
        const raw = force !== undefined ? force : editorText(ed.brand, s.brandName || "eXCode");
        const value = String(raw || "").trim() || "eXCode";
        setEditor(ed.brand, value);
        update({ brandName: value });
    };
    const brandField = ed.brand ? ui.field({
        key: "brand-field", editor: ed.brand, placeholder: "eXCode", size: "small", grow: true, minW: 150,
        onSubmit: () => applyBrand(),
    }) : null;
    children.push(section(ui, ctx, {
        key: "custom-section", dark: dark, title: t(ctx, "personal.custom", "Конструктор темы и бренд", "Theme constructor and brand"),
        children: [
            ...COLOR_FIELDS.map(colorField),
            ui.row({ key: "custom-actions", w: "full", gap: 8, align: "center", wrap: true }, [
                ui.button({ key: "apply-colors", text: t(ctx, "personal.applyColors", "Применить цвета", "Apply colors"), size: "small", variant: "primary", onPress: applyColors }),
                modeSegment,
            ]),
            ui.row({ key: "radius-row", w: "full", gap: 6, align: "center", wrap: true }, [
                ui.text(t(ctx, "personal.radius", "Скругления", "Corner radius"), { key: "rl", size: 12, color: ui.hex(pal.text), w: 100 }),
                ui.box({ key: "rs", grow: true, minW: 180 }, [radiusSlider]),
                ui.text(String((Number(s.radiusScale) || 1).toFixed(2)), { key: "rv", size: 12, mono: true, tabular: true, color: ui.hex(pal.muted) }),
            ]),
            ui.settingsRow(
                { key: "font-row", id: "excode-font", title: t(ctx, "personal.font", "Шрифт интерфейса", "Interface font") },
                fontSelect,
            ),
            ui.row({ key: "brand-row", w: "full", gap: 8, align: "center", wrap: true }, [
                ui.text(t(ctx, "personal.brand", "Бренд (вместо «OpenCode»)", "Brand (instead of “OpenCode”)"), { key: "bl", size: 12, color: ui.hex(pal.text), w: "full" }),
                brandField,
                ui.button({ key: "brand-excode", text: "eXCode", size: "small", variant: "neutral", onPress: () => applyBrand("eXCode") }),
                ui.button({ key: "brand-opencode", text: "OpenCode", size: "small", variant: "neutral", onPress: () => applyBrand("OpenCode") }),
            ].filter(Boolean)),
        ],
    }));

    // 5. Claude Studio visuals
    const studioChildren = [
        settingsToggle(ui, ctx, { id: "excode-mascot", title: t(ctx, "studio.mascot", "Маскот", "Mascot"), description: t(ctx, "studio.mascotDesc", "Пиксельный маскот в сайдбаре и предпросмотре", "Pixel mascot in the sidebar and preview"), checked: s.mascotEnabled, onChange: (v) => update({ mascotEnabled: v }) }),
        settingsToggle(ui, ctx, { id: "excode-heatmap", title: t(ctx, "studio.heatmap", "Тепловая карта", "Heatmap"), description: t(ctx, "studio.heatmapDesc", "Тепловая карта активности сессий", "Session activity heatmap"), checked: s.heatmapEnabled, onChange: (v) => update({ heatmapEnabled: v }) }),
        settingsToggle(ui, ctx, { id: "excode-heatmap-sidebar", title: t(ctx, "studio.heatmapSidebar", "Heatmap в сайдбаре", "Heatmap in sidebar"), description: t(ctx, "studio.heatmapSidebarDesc", "Компактная тепловая карта в боковой панели", "Compact heatmap in the sidebar"), checked: s.heatmapInSidebar, onChange: (v) => update({ heatmapInSidebar: v }) }),
        settingsToggle(ui, ctx, { id: "excode-slider", title: t(ctx, "studio.slider", "Ползунок модели", "Model slider"), description: t(ctx, "studio.sliderDesc", "Выбор варианта модели в панели композера", "Choose the model variant in the composer toolbar"), checked: s.sliderEnabled, onChange: (v) => update({ sliderEnabled: v }) }),
        ui.text(t(ctx, "studio.preview", "Живой предпросмотр", "Live preview"), { key: "preview-title", size: 12, weight: "semibold", color: ui.hex(pal.text) }),
    ];
    if (s.mascotEnabled) {
        const m = mascot.renderMascot(ui, ctx, s, { key: "excode-mascot-preview", view: view, reducedMotion: Boolean(view && view.reducedMotion), compact: false });
        if (m) studioChildren.push(m);
    } else {
        studioChildren.push(ui.text(t(ctx, "studio.mascotOff", "Маскот выключен", "Mascot is off"), { key: "mascot-off", size: 11, color: ui.hex(pal.muted) }));
    }
    if (s.heatmapEnabled) {
        const h = heatmap.renderHeatmap(ui, ctx, s, { key: "excode-heatmap-preview", compact: false, weeks: 8, enabled: true });
        if (h) studioChildren.push(h);
    } else {
        studioChildren.push(ui.text(t(ctx, "studio.heatmapOff", "Тепловая карта выключена", "Heatmap is off"), { key: "heatmap-off", size: 11, color: ui.hex(pal.muted) }));
    }
    children.push(section(ui, ctx, { key: "studio-section", dark: dark, title: t(ctx, "personal.studio", "Визуал Claude Studio", "Claude Studio visuals"), children: studioChildren }));

    return ui.col({ key: "excode-personalization", w: "full", gap: 12, shrink: true }, children);
}

function renderHub(ui, ctx, dark) {
    const item = (key, value, label) => ui.col({ key: "stat-" + key, grow: true, minW: 120, gap: 2, pad: 12, radius: 12, align: "center", fill: ui.hex(dark ? "#141720" : "#f7f8fc"), border: ui.hex(dark ? "#2a3040" : "#dfe3ee"), borderWidth: 1 }, [
        ui.text(String(value), { key: "v", size: 24, weight: "bold", tabular: true, color: ui.hex(dark ? "#e8ecf5" : "#161922") }),
        ui.text(label, { key: "l", size: 11, color: ui.hex(dark ? "#88929f" : "#646871"), textAlign: "center" }),
    ]);
    return section(ui, ctx, {
        key: "hub-section", dark: dark, title: t(ctx, "hub.indexed", "Проиндексировано", "Indexed"),
        badge: t(ctx, "panel.phase4", "Фаза 4", "Phase 4"),
        hint: t(ctx, "hub.desc", "Каталог магазинов и установка расширений появятся в Фазе 4. Индекс Фазы 1 уже готов.", "Store catalog and extension installs arrive in Phase 4. The Phase 1 index is ready."),
        children: [
            ui.row({ key: "hub-stats", w: "full", wrap: true, gap: 8, align: "stretch" }, [
                item("skills", 728, t(ctx, "hub.skills", "скиллов", "skills")),
                item("categories", 14, t(ctx, "hub.categories", "категорий", "categories")),
                item("mcp", 17, t(ctx, "hub.mcp", "MCP-серверов", "MCP servers")),
            ]),
            ui.text(t(ctx, "hub.phase", "Архитектурный слот Фазы 4", "Phase 4 architectural slot"), { key: "hub-note", size: 11, color: ui.hex(dark ? "#88929f" : "#646871") }),
        ],
    });
}

function renderPanel(ui, ctx, view, s, deps) {
    if (!ui) return null;
    const dark = !view || view.dark !== false;
    const tab = ["autorotation", "autoprompts", "personalization", "hub"].indexOf(s.activeTab) >= 0 ? s.activeTab : "personalization";
    const palette = dark
        ? { text: "#e8ecf5", muted: "#88929f", border: "#2a3040", card: "#181b23" }
        : { text: "#161922", muted: "#646871", border: "#dfe3ee", card: "#ffffff" };
    const header = ui.row({ key: "excode-panel-header", w: "full", align: "center", justify: "between", gap: 10, wrap: true }, [
        ui.row({ key: "brand", align: "center", gap: 10, shrink: true }, [
            ui.box({ key: "logo", w: 34, h: 34, radius: 10, center: true, fill: ui.hex("#6c8eff") }, [
                ui.text("eX", { key: "mark", size: 13, weight: "bold", color: ui.hex("#0b1020") }),
            ]),
            ui.col({ key: "titles", gap: 1, shrink: true }, [
                ui.text(t(ctx, "title", "eXCode", "eXCode"), { key: "title", size: 19, weight: "bold", color: ui.hex(palette.text), noWrap: true }),
                ui.text(t(ctx, "panel.subtitle", "Темы, скины и визуал", "Themes, skins and visuals"), { key: "sub", size: 12, color: ui.hex(palette.muted), noWrap: true }),
            ]),
        ]),
        ui.row({ key: "meta", align: "center", gap: 6, shrink: true }, [
            ui.badge({ key: "ver", text: "v" + (s.version || "0.2.0"), variant: "subtle", mono: true }),
            ui.badge({ key: "theme", text: s.activeTheme || "excode-antigravity", variant: "accent" }),
        ]),
    ]);
    const tabs = ui.tabs({
        key: "excode-panel-tabs", w: "full", value: tab, variant: "pill", size: "small",
        items: [
            { id: "autorotation", label: t(ctx, "panel.tab.autorotation", "Авторотация", "Autorotation"), icon: "refresh" },
            { id: "autoprompts", label: t(ctx, "panel.tab.autoprompts", "Автопромпты", "Autoprompts"), icon: "prompt" },
            { id: "personalization", label: t(ctx, "panel.tab.personalization", "Персонализация", "Personalization"), icon: "sliders" },
            { id: "hub", label: t(ctx, "panel.tab.hub", "Хаб магазинов", "Store hub"), icon: "cube" },
        ],
        onChange: (ev) => { if (ev && ev.value && ev.value !== tab) deps.update({ activeTab: ev.value }); },
    });
    const body = tab === "autorotation" ? renderAutorotation(ui, ctx, dark)
        : tab === "autoprompts" ? renderAutoprompts(ui, ctx, dark)
            : tab === "hub" ? renderHub(ui, ctx, dark)
                : renderPersonalization(ui, ctx, view, s, deps);
    return ui.col({
        key: "excode-hub-panel", w: "full", h: "full", gap: 12, pad: 14, shrink: true,
        fill: ui.hex(palette.card), role: "region", label: "eXCode",
    }, [header, tabs, body]);
}

function renderSidebar(ui, ctx, view, s) {
    if (!ui) return null;
    const dark = !view || view.dark !== false;
    const Layout = service(ctx, "Layout");
    const open = () => { if (Layout && typeof Layout.OpenPanel === "function") { try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ } } };
    const children = [
        ui.pill({
            key: "excode-sidebar-open", text: "eXCode", icon: "sparkles", tone: "accent", pressed: false,
            help: t(ctx, "panel.openHint", "Открыть панель eXCode", "Open the eXCode panel"), helpSide: "right", onPress: open,
        }),
    ];
    if (s.mascotEnabled) {
        const m = mascot.renderMascot(ui, ctx, s, { key: "excode-sidebar-mascot", compact: true, view: view, reducedMotion: Boolean(view && view.reducedMotion), onPoke: open });
        if (m) children.push(m);
    }
    if (s.heatmapEnabled && s.heatmapInSidebar) {
        const h = heatmap.renderHeatmap(ui, ctx, s, { key: "excode-sidebar-heatmap", compact: true, weeks: 8, enabled: true });
        if (h) children.push(h);
    }
    return ui.col({ key: "excode-sidebar", w: "full", gap: 6, shrink: true }, children);
}

module.exports = {
    renderPanel: renderPanel,
    renderSidebar: renderSidebar,
    SKINS: SKINS,
    FONTS: FONTS,
    COLOR_FIELDS: COLOR_FIELDS,
};
