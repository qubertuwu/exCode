// eXCode v0.8.0 — clean settings page and minimal sidebar skin switcher.
"use strict";
const themes = require("./themes.js");
const m3 = require("./m3.js");
const common = require("./common.js");

const SKINS = [
    {
        id: "original", radius: 1.0, theme: "excode-antigravity", name: "Original", short: "Orig", badge: "Orig",
        descRu: "Нативный OpenCode · чистая палитра", descEn: "Native OpenCode · clean palette",
        swatches: ["#13161d", "#1f2128", "#d97757"],
    },
    {
        id: "material-you", radius: 1.5, theme: "excode-material-you", name: "Material You (M3 Expressive)", short: "M3", badge: "M3",
        descRu: "Официальная палитра M3 SchemeTonalSpot · 10 seeds", descEn: "Official M3 SchemeTonalSpot · 10 seeds",
        swatches: ["#EADDFF", "#6750A4", "#4F378B"],
    },
    {
        id: "liquid-glass", radius: 1.65, theme: "excode-liquid-glass", name: "Apple Liquid Glass", short: "Glass", badge: "Glass",
        descRu: "Обои Tahoe · преломление и дисперсия · Clear / Tinted", descEn: "Tahoe wallpaper · refraction & dispersion · Clear / Tinted",
        swatches: ["#253775", "#483a8c", "#38f2ff"],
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
const SNAPSHOTS = typeof WeakMap === "function" ? new WeakMap() : null;

function service(ctx, name) { return common.service(ctx, name); }
function t(ctx, key, ru, en) { return common.t(ctx, key, ru, en); }
function isRu(ctx) { return common.isRu(ctx); }

function tokens(dark, ctx, snapshot) {
    const s = snapshot || (ctx && SNAPSHOTS ? SNAPSHOTS.get(ctx) : null) || null;
    const st = common.surfaceTokens(s, dark, ctx);
    return Object.assign({}, st, {
        canvas: st.canvas || st.well,
        well: st.tileBg || st.well,
        card: st.cardBg,
        borderSubtle: st.divider,
        border: st.cardBorder,
        accent: st.accent,
        text: st.text,
        text2: st.muted,
        muted: st.subtle || st.muted,
    });
}

function hexValue(v) {
    const s = String(v == null ? "" : v).trim();
    if (/^#[0-9a-fA-F]{6}$/.test(s)) return s.toUpperCase();
    if (/^[0-9a-fA-F]{6}$/.test(s)) return "#" + s.toUpperCase();
    return null;
}
function safeHex(ui, value, fallback) { return ui.hex(hexValue(value) || fallback); }

function localFor(ctx) {
    if (!LOCALS) return { group: "AI IDEs" };
    if (!LOCALS.has(ctx)) LOCALS.set(ctx, { group: "AI IDEs" });
    return LOCALS.get(ctx);
}
function seedEditor(ctx, initial) {
    if (!EDITORS) return null;
    if (!EDITORS.has(ctx)) {
        if (!ctx || typeof ctx.CreateEditor !== "function") return null;
        try { EDITORS.set(ctx, ctx.CreateEditor(String(initial || ""))); } catch (_e) { return null; }
    }
    return EDITORS.get(ctx);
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
    const v2 = (v && v.v2Overrides) || {};
    const pal = (v && v.palette) || {};
    return {
        bg: v2["v2-background-bg-base"] || ov["background-base"] || pal.neutral || "#13161d",
        card: v2["v2-background-bg-layer-01"] || ov["surface-raised-base"] || pal.neutral || "#1b1e26",
        accent: v2["v2-text-text-accent"] || ov["icon-interactive-base"] || pal.primary || "#4d6bfe",
    };
}
function activeSkinFor(s, ctx) {
    const id = common.skinId(s, ctx);
    return SKINS.find((skin) => skin.id === id) || SKINS[0];
}

function section(ui, ctx, opts) {
    const tok = tokens(opts.dark, ctx);
    const snap = SNAPSHOTS ? SNAPSHOTS.get(ctx) : null;
    const radius = common.cardRadius(snap, ctx);
    return ui.col({
        key: opts.key, w: "full", gap: 12, pad: 14, radius: radius, shrink: true,
        fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
    }, [
        ui.col({ key: opts.key + "-head", gap: 3, shrink: true }, [
            ui.text(opts.title, { key: "title", size: 14, weight: "semibold", color: ui.hex(tok.text), noWrap: true }),
            opts.hint ? ui.text(opts.hint, { key: "hint", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 16 }) : null,
        ].filter(Boolean)),
    ].concat(opts.children || []).filter(Boolean));
}

function skinCard(ui, ctx, opts) {
    const skin = opts.skin, dark = opts.dark, tok = tokens(dark, ctx), active = opts.active;
    const m3Skin = common.skinId(SNAPSHOTS ? SNAPSHOTS.get(ctx) : null, ctx) === "material-you";
    const strip = ui.row({ key: "strip", w: "full", gap: 4, align: "center" }, skin.swatches.map((color, i) =>
        ui.box({ key: "sw" + i, h: 6, grow: 1, minW: 8, radius: 999, fill: safeHex(ui, color, "#d97757") }),
    ));
    return ui.col({
        key: "skin-" + skin.id, w: "31%", minW: 160, grow: 1, shrink: true, pad: 11, gap: 7, radius: 18,
        align: "start", selected: active, focusable: true, cursor: "pointer", hoverTransition: 0.12,
        onPress: () => opts.onPress(skin),
        fill: ui.hex(m3Skin && active ? tok.accentContainer : (active ? tok.tileBg : tok.card)),
        border: ui.hex(m3Skin ? "#00000000" : (active ? tok.accent : tok.border)),
        borderWidth: (m3Skin || skin.id === "liquid-glass") ? 0 : (active ? 1 : (tok.cardBorderWidth ? 1 : 0)),
        hover: ui.hex(tok.hover), pressScale: 0.98,
    }, [
        strip,
        ui.text(skin.name, { key: "name", w: "full", size: 12, weight: "semibold", color: ui.hex(active && m3Skin ? tok.onAccentContainer : tok.text), wrap: true, lineHeight: 16 }),
        ui.text(isRu(ctx) ? skin.descRu : skin.descEn, { key: "desc", w: "full", size: 11, color: ui.hex(active && m3Skin ? tok.onAccentContainer : tok.muted), wrap: true, lineHeight: 15 }),
    ]);
}

function renderSettings(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx);
    const local = localFor(ctx);
    const update = deps.update;
    const applySkin = (skin) => update({ skin: skin.id, radiusScale: skin.radius, activeTheme: skin.theme });
    const activeSkin = activeSkinFor(s, ctx);
    const skinId = activeSkin.id;
    const children = [];

    // 1 · Interface skin
    const glassRow = skinId === "liquid-glass" ? ui.row({
        key: "glass-mode-row", w: "full", align: "center", justify: "between", gap: 10, wrap: true,
    }, [
        ui.col({ key: "glass-mode-label", gap: 1, grow: 1, minW: 140 }, [
            ui.text(t(ctx, "personal.glassMode", "Liquid Glass", "Liquid Glass"), { key: "t", size: 12, weight: "medium", color: ui.hex(tok.text), noWrap: true }),
            ui.text(t(ctx, "personal.glassModeDesc", "Clear — прозрачное стекло, Tinted — тонированное", "Clear — airy glass, Tinted — accent-tinted glass"), { key: "d", size: 11, color: ui.hex(tok.muted), wrap: true }),
        ]),
        ui.segmented({
            key: "excode-glass-mode", shrink: true, showLabels: true,
            value: s.glassMode === "tinted" ? "tinted" : "clear",
            items: [
                { id: "clear", label: t(ctx, "glass.clear", "Clear", "Clear") },
                { id: "tinted", label: t(ctx, "glass.tinted", "Tinted", "Tinted") },
            ],
            onChange: (ev) => {
                if (!ev || !ev.value) return;
                update({ glassMode: ev.value === "tinted" ? "tinted" : "clear", skin: "liquid-glass", radiusScale: 1.65, activeTheme: "excode-liquid-glass" });
                if (deps.redraw) deps.redraw();
            },
        }),
    ]) : null;

    children.push(section(ui, ctx, {
        key: "skins-section", dark: dark,
        title: t(ctx, "personal.skins", "Скин интерфейса", "Interface skin"),
        hint: t(ctx, "personal.skinsHint", "Выберите оформление окна, панелей и композера.", "Choose the look for the window, panels and composer."),
        children: [
            ui.row({ key: "skins-row", w: "full", wrap: true, gap: 9, align: "stretch" }, SKINS.map((skin) =>
                skinCard(ui, ctx, { skin: skin, state: s, dark: dark, active: activeSkin.id === skin.id, onPress: applySkin }),
            )),
            glassRow,
        ].filter(Boolean),
    }));

    // 2 · Palette: Material You seed + theme catalog
    const catalog = themes.getThemeCatalog(s.m3Seed, s.customColors);
    const groups = ["AI IDEs", "Skins", "Vibrant", "OllieCode", "Custom"];
    if (groups.indexOf(local.group) < 0) local.group = "AI IDEs";
    const listed = catalog.filter((th) => th.group === local.group);
    const editor = seedEditor(ctx, s.m3Seed);
    const seeds = m3.M3_PRESET_SEEDS || [];
    const seedSwatches = ui.row({ key: "seed-swatches", w: "full", wrap: true, gap: 7, align: "center" }, seeds.map((preset) => {
        const selected = String(s.m3Seed).toUpperCase() === String(preset.seed).toUpperCase();
        return ui.box({
            key: "seed-" + preset.id, w: 24, h: 24, radius: 999, shrink: false, focusable: true, role: "button",
            fill: safeHex(ui, preset.seed, "#6750A4"),
            border: ui.hex(selected ? tok.text : "#00000000"), borderWidth: selected ? 2 : 0,
            selected: selected, label: preset.name, help: preset.name + " · " + preset.seed, helpSide: "top", cursor: "pointer",
            pressScale: 0.94,
            onPress: () => {
                if (editor) { try { editor.SetText(preset.seed); } catch (_e) { /* ignore */ } }
                update({ m3Seed: preset.seed, skin: "material-you", radiusScale: 1.5, activeTheme: "excode-material-you" });
            },
        });
    }));
    syncEditor(editor, s.m3Seed);
    const applySeed = () => {
        const next = hexValue(editorText(editor, s.m3Seed));
        if (next) update({ m3Seed: next, skin: "material-you", radiusScale: 1.5, activeTheme: "excode-material-you" });
    };
    const seedField = editor ? ui.field({
        key: "seed-field", editor: editor, placeholder: "#6750A4", size: "small", mono: true, w: 128,
        onSubmit: () => applySeed(),
    }) : null;
    const filters = groups.map((g) => ui.button({
        key: "filter-" + g, text: g, size: "small", variant: local.group === g ? "primary" : "ghost",
        pressed: local.group === g,
        onPress: () => { local.group = g; if (deps.redraw) deps.redraw(); },
    }));
    const schemeToggle = ui.segmented({
        key: "excode-scheme", shrink: true, value: dark ? "dark" : "light", showLabels: true,
        items: [{ id: "dark", label: t(ctx, "scheme.dark", "Тёмная", "Dark") }, { id: "light", label: t(ctx, "scheme.light", "Светлая", "Light") }],
        onChange: (ev) => {
            if (!ev || !ev.value) return;
            setScheme(ctx, ev.value === "light" ? "light" : "dark");
            if (deps.redraw) deps.redraw();
        },
    });
    const grid = ui.row({ key: "theme-grid", w: "full", wrap: true, gap: 8, align: "stretch" }, listed.map((th) => {
        const pc = previewColors(th.spec, dark);
        const active = s.activeTheme === th.id;
        return ui.box({
            key: "theme-" + th.id, w: "31%", minW: 150, grow: 1, pad: 9, gap: 6, radius: 16,
            align: "start", selected: active, focusable: true, cursor: "pointer", hoverTransition: 0.12,
            fill: ui.hex(active && skinId === "material-you" ? tok.accentContainer : tok.tileBg),
            border: ui.hex(skinId === "material-you" ? "#00000000" : (active ? tok.accent : tok.border)),
            borderWidth: (skinId === "material-you" || skinId === "liquid-glass") ? 0 : (active ? 1 : (tok.cardBorderWidth ? 1 : 0)),
            hover: ui.hex(tok.hover), pressScale: 0.98,
            onPress: () => update({ activeTheme: th.id }),
        }, [
            ui.row({ key: "sw", gap: 4, align: "center", shrink: false }, [
                ui.box({ key: "bg", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.bg, "#13161d") }),
                ui.box({ key: "cd", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.card, "#1b1e26") }),
                ui.box({ key: "ac", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.accent, "#d97757") }),
            ]),
            ui.text(th.name, { key: "n", size: 11, weight: active ? "semibold" : "medium", color: ui.hex(active && skinId === "material-you" ? tok.onAccentContainer : tok.text), noWrap: true, truncate: true, lineHeight: 15 }),
        ]);
    }));
    children.push(section(ui, ctx, {
        key: "palette-section", dark: dark,
        title: t(ctx, "personal.palette", "Палитра", "Palette"),
        hint: t(ctx, "personal.paletteHint", "Seed Material You перекрашивает все тональные поверхности и акценты.", "The Material You seed recolors every tonal surface and accent."),
        children: [
            ui.col({ key: "seed-block", w: "full", gap: 8, shrink: true }, [
                ui.text(t(ctx, "personal.seed", "Динамический seed Material You", "Material You dynamic seed"), { key: "seed-title", size: 12, weight: "medium", color: ui.hex(tok.text), noWrap: true }),
                seedSwatches,
                ui.row({ key: "seed-row", w: "full", gap: 8, align: "center", wrap: true }, [
                    seedField,
                    ui.button({ key: "seed-apply", text: t(ctx, "personal.apply", "Применить", "Apply"), size: "small", variant: "primary", onPress: applySeed }),
                ].filter(Boolean)),
            ]),
            ui.row({ key: "theme-controls", w: "full", align: "center", justify: "between", gap: 8, wrap: true }, [
                ui.row({ key: "theme-filters", wrap: true, gap: 5, align: "center", grow: 1 }, filters),
                schemeToggle,
            ]),
            grid,
        ],
    }));

    // 3 · Mascot Clawd
    children.push(section(ui, ctx, {
        key: "mascot-section", dark: dark,
        title: t(ctx, "personal.mascot", "Маскот Clawd", "Mascot Clawd"),
        hint: t(ctx, "personal.mascotHint", "Интерактивный пиксельный Clawd над композером: погладьте, кликните или перетащите.", "Interactive pixel Clawd above the composer: pet, poke or drag him."),
        children: [
            ui.settingsRow(
                { key: "row-mascot-toggle", id: "excode-mascot", title: t(ctx, "studio.mascot", "Показывать Clawd", "Show Clawd"), description: t(ctx, "studio.mascotDesc", "Пиксельный Clawd над полем ввода", "Pixel Clawd above the composer") },
                ui.switch({
                    key: "switch-excode-mascot", checked: s.mascotEnabled !== false,
                    onChange: (ev) => { if (ev && typeof ev.checked === "boolean") update({ mascotEnabled: ev.checked }); },
                }),
            ),
            ui.row({ key: "mascot-actions", w: "full", align: "center", gap: 8, shrink: true }, [
                ui.button({
                    key: "mascot-reset-pos", text: t(ctx, "personal.mascotReset", "Сбросить позицию", "Reset position"), size: "small", variant: "neutral",
                    onPress: () => update({ mascotOffset: { x: 0, y: 0 } }),
                }),
            ]),
        ],
    }));

    return ui.col({ key: "excode-settings", w: "full", gap: 12, shrink: true }, children);
}

function renderPanel(ui, ctx, view, s, deps) {
    if (!ui) return null;
    if (SNAPSHOTS) SNAPSHOTS.set(ctx, s);
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx, s);
    return ui.col({
        key: "excode-hub-panel", w: "full", gap: 12, pad: 14, shrink: true,
        fill: ui.hex(tok.canvas), role: "region", label: "eXCode",
    }, [renderSettings(ui, ctx, view, s, deps)]);
}

function renderSidebar(ui, ctx, view, s, deps) {
    if (!ui) return null;
    deps = deps || {};
    if (SNAPSHOTS) SNAPSHOTS.set(ctx, s);
    const dark = !view || view.dark !== false;
    const tok = common.surfaceTokens(s, dark, ctx);
    const activeSkin = activeSkinFor(s, ctx);
    const skinId = activeSkin.id;
    const applySkin = (skin) => { if (typeof deps.update === "function") deps.update({ skin: skin.id, radiusScale: skin.radius, activeTheme: skin.theme }); return false; };
    const m3 = skinId === "material-you";
    const glass = skinId === "liquid-glass";
    const glassMode = common.glassMode(s, ctx);

    let topRow;
    if (m3) {
        topRow = ui.row({
            key: "excode-sidebar-skins", w: "full", gap: 2, align: "center", shrink: true,
            radius: 999, fill: ui.hex(tok.layer2),
        }, SKINS.map((skin) => {
            const active = skinId === skin.id;
            return ui.box({
                key: "sidebar-skin-" + skin.id, grow: 1, align: "center", justify: "center", px: 6, py: 6, radius: 6,
                focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.14,
                label: skin.name, help: skin.name, helpSide: "top", pressScale: 0.93,
                onPress: () => applySkin(skin),
                fill: ui.hex(active ? tok.headerPill : "#00000000"),
                hover: ui.hex(tok.hover),
            }, [
                ui.text((active ? "✓ " : "") + skin.short, {
                    key: "t", size: 11, weight: active ? "semibold" : "medium",
                    color: ui.hex(active ? tok.activeText : tok.text), noWrap: true, lineHeight: 14,
                }),
            ]);
        }));
    } else if (glass) {
        const tinted = glassMode === "tinted";
        topRow = ui.row({
            key: "excode-sidebar-skins", w: "full", gap: 0, align: "center", shrink: true,
            radius: 999, fill: ui.hex(tok.chipBg), border: ui.hex(tok.chipBorder), borderWidth: tok.cardBorderWidth || 0,
        }, SKINS.map((skin) => {
            const active = skinId === skin.id;
            const activeFill = tinted ? tok.accentContainer : tok.headerPill;
            return ui.box({
                key: "sidebar-skin-" + skin.id, grow: 1, align: "center", justify: "center", px: 6, py: 5, radius: 999,
                focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.14,
                label: skin.name, help: skin.name, helpSide: "top", pressScale: 0.95,
                onPress: () => applySkin(skin),
                fill: ui.hex(active ? activeFill : "#00000000"),
                gradient: active ? [ui.hex("#ffffff40"), ui.hex("#ffffff08")] : undefined,
                angle: active ? 135 : undefined,
                border: ui.hex(active ? tok.chipBorder : "#00000000"), borderWidth: active ? (tok.cardBorderWidth || 0) : 0,
                hover: ui.hex(dark ? "#ffffff1a" : "#0f172a14"),
                shadow: active ? "floating" : undefined,
            }, [
                ui.text(skin.short, { key: "t", size: 11, weight: active ? "semibold" : "medium", color: ui.hex(active ? tok.activeText : tok.muted), noWrap: true, lineHeight: 14 }),
            ]);
        }));
    } else {
        topRow = ui.row({ key: "excode-sidebar-skins", w: "full", gap: 4, align: "center", shrink: true }, SKINS.map((skin) => {
            const active = skinId === skin.id;
            return ui.box({
                key: "sidebar-skin-" + skin.id, grow: 1, align: "center", justify: "center", px: 6, py: 6, radius: 999,
                focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.14,
                label: skin.name, help: skin.name, helpSide: "top", pressScale: 0.97,
                onPress: () => applySkin(skin),
                fill: ui.hex(active ? tok.headerPill : "#00000000"),
                hover: ui.hex(tok.hover),
            }, [
                ui.text(skin.short, { key: "t", size: 11, weight: active ? "semibold" : "medium", color: ui.hex(active ? tok.activeText : tok.muted), noWrap: true, lineHeight: 14 }),
            ]);
        }));
    }

    const children = [topRow];

    if (glass) {
        const modePill = (mode, label) => {
            const active = glassMode === mode;
            const tinted = mode === "tinted";
            return ui.box({
                key: "excode-glass-" + mode, grow: 1, align: "center", justify: "center", px: 6, py: 3, radius: 999,
                focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.14,
                label: label, helpSide: "top", pressScale: 0.95,
                onPress: () => {
                    if (typeof deps.update === "function") deps.update({ glassMode: mode, skin: "liquid-glass", radiusScale: 1.65, activeTheme: "excode-liquid-glass" });
                    return false;
                },
                fill: ui.hex(active ? (tinted ? tok.accentContainer : tok.headerPill) : "#00000000"),
                gradient: active ? [ui.hex("#ffffff38"), ui.hex("#ffffff06")] : undefined,
                angle: active ? 135 : undefined,
                border: ui.hex(active ? tok.chipBorder : "#00000000"), borderWidth: active ? (tok.cardBorderWidth || 0) : 0,
                hover: ui.hex(dark ? "#ffffff1a" : "#0f172a14"),
            }, [
                ui.text(label, { key: "t", size: 10, weight: active ? "semibold" : "medium", color: ui.hex(active ? tok.activeText : tok.muted), noWrap: true, lineHeight: 13 }),
            ]);
        };
        children.push(ui.row({
            key: "excode-sidebar-glass-mode", w: "full", gap: 2, align: "center", shrink: true,
            radius: 999, fill: ui.hex(tok.chipBg), border: ui.hex(tok.chipBorder), borderWidth: tok.cardBorderWidth || 0,
        }, [
            modePill("clear", t(ctx, "glass.clearShort", "Clear", "Clear")),
            modePill("tinted", t(ctx, "glass.tintedShort", "Tinted", "Tinted")),
        ]));
    }

    return ui.col({ key: "excode-sidebar-entry", w: "full", gap: 5, shrink: true }, children);
}

module.exports = { renderPanel, renderSidebar, SKINS, FONTS, COLOR_FIELDS };
