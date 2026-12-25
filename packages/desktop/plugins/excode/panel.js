// eXCode v1.0.0 — Redesigned Settings UI (ported 1:1 from OpenPencil):
// - Structured sub-nav: Themes / Plugins / Mascot
// - Visual mini-window skin previews (Original / Material You M3 / Apple Liquid Glass)
// - Liquid Glass: zero fake wallpaper background (pure transparent over live desktop) + Clear/Tinted
// - Unified theme browser: AI IDEs + Кастом (25 OllieCode palettes incl. ✦ animated + Vibrant/Custom)
// - Device scheme (System / Dark / Light), Wallpaper color sync with vivid accent icon, full 2D color palette picker
"use strict";
const themes = require("./themes.js");
const m3 = require("./m3.js");
const common = require("./common.js");
const ds = require("./tokens.js");

const SKINS = [
    {
        id: "original", radius: 1.0, theme: "excode-antigravity", name: "Original", short: "Orig", badge: "Orig",
        descRu: "Нативный OpenCode · чистый контраст", descEn: "Native OpenCode · clean contrast",
        swatches: ["#0e1117", "#1a1f2a", "#4a63ef"],
    },
    {
        id: "material-you", radius: 1.0, theme: "excode-material-you", name: "Material You (M3)", short: "M3", badge: "M3",
        descRu: "Анимированные обои · HCT палитра", descEn: "Animated wallpaper · HCT palette",
        swatches: ["#EADDFF", "#6750A4", "#4F378B"],
    },
    {
        id: "liquid-glass", radius: 1.0, theme: "excode-liquid-glass", name: "Apple Liquid Glass", short: "Glass", badge: "Glass",
        descRu: "Преломление и дисперсия · без фона", descEn: "Refraction & dispersion · clear",
        swatches: ["#0C0D10", "#FFFFFF", "#7DD3FC"],
    },
];
const FONTS = [
    { value: "Inter", label: "Inter" }, { value: "OpenMono", label: "OpenMono" },
    { value: "CommitMono", label: "CommitMono" }, { value: "JetBrains Mono", label: "JetBrains Mono" },
    { value: "", label: "System" },
];
const COLOR_FIELDS = ["accent", "bg", "text", "border"];
const OLLIE_ANIMATED = {
    "excode-ollie-frost": true,
    "excode-ollie-obsidian": true,
    "excode-ollie-phosphor": true,
    "excode-ollie-porcelain": true,
    "excode-ollie-prism": true,
    "excode-ollie-vapor": true,
    "excode-ollie-aurora": true,
};
const THEMES_PER_PAGE = 6;
const HUE_STEPS = [0, 15, 30, 45, 60, 75, 90, 105, 120, 135, 150, 165, 180, 195, 210, 225, 240, 255, 270, 285, 300, 315, 330, 345];
const SHADE_ROWS = [
    { s: 96, l: 88 },
    { s: 94, l: 76 },
    { s: 92, l: 64 },
    { s: 88, l: 54 },
    { s: 82, l: 44 },
    { s: 72, l: 34 },
    { s: 58, l: 24 },
    { s: 42, l: 16 },
];
const SHADE_SAT_COLS = [0.06, 0.14, 0.22, 0.30, 0.38, 0.46, 0.54, 0.62, 0.70, 0.78, 0.85, 0.90, 0.94, 0.97, 0.99, 1.0];
const SHADE_LIGHT_SHIFT = [8, 7, 6, 5, 4, 3, 2, 1, 0, -1, -2, -3, -5, -7, -9, -12];

const LOCAL_STATE = {
    tab: "themes",
    pluginFilter: "all",
    mascotPreviewClicks: 0,
    dragHex: null,
    dragHue: null,
    dragSat: null,
    dragVal: null,
};
const GLASS_ACCENTS_DARK = ["#7DD3FC", "#A78BFA", "#34D399", "#F472B6", "#FBBF24"];
const GLASS_ACCENTS_LIGHT = ["#2563EB", "#7C3AED", "#059669", "#E11D48", "#D97706"];
const CLAWD_PREVIEW_QUIPS_RU = [
    "Привет! Я Clawd — можешь погладить или перетащить меня ✨",
    "Мурр! Приятно познакомиться 🐾",
    "Хе-хе, щекотно! Готов кодить вместе 🚀",
    "Попробуй перетащить меня над композером!",
];
const CLAWD_PREVIEW_QUIPS_EN = [
    "Hi! I'm Clawd — you can pet or drag me ✨",
    "Purr! Nice to meet you 🐾",
    "Hehe, that tickles! Ready to code 🚀",
    "Try dragging me above the composer!",
];
let CACHED_EDITOR = null;
let LAST_SNAPSHOT = null;

function service(ctx, name) { return common.service(ctx, name); }
function t(ctx, key, ru, en) { return common.t(ctx, key, ru, en); }
function isRu(ctx) { return common.isRu(ctx); }

function tokens(dark, ctx, snapshot) {
    const s = snapshot || LAST_SNAPSHOT || null;
    const st = common.surfaceTokens(s, dark, ctx);
    const isGlass = common.skinId(s, ctx) === "liquid-glass";
    const isTinted = isGlass && s && s.glassMode === "tinted";
    return Object.assign({}, st, {
        isGlass: isGlass,
        isTinted: isTinted,
        canvas: isGlass ? "#00000000" : (st.canvas || st.well),
        well: st.tileBg || st.well,
        card: isGlass
            ? (isTinted ? (dark ? "#161B28AA" : "#F4F7FECC") : (dark ? "#FFFFFF0F" : "#FFFFFF9E"))
            : st.cardBg,
        tileBg: isGlass
            ? (isTinted ? (dark ? "#1E2536BB" : "#FFFFFFD8") : (dark ? "#FFFFFF14" : "#FFFFFFB8"))
            : st.tileBg,
        borderSubtle: st.divider,
        border: isGlass
            ? (isTinted ? (dark ? "#FFFFFF38" : "#0F172A24") : (dark ? "#FFFFFF28" : "#0F172A1C"))
            : st.cardBorder,
        cardBorderWidth: isGlass ? 1 : (st.cardBorderWidth || 0),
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

function hexToHsv(hex) {
    const clean = hexValue(hex) || "#6750A4";
    const r = parseInt(clean.slice(1, 3), 16) / 255;
    const g = parseInt(clean.slice(3, 5), 16) / 255;
    const b = parseInt(clean.slice(5, 7), 16) / 255;
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const d = max - min;
    let h = 0;
    if (d > 1e-5) {
        if (max === r) h = 60 * (((g - b) / d) % 6);
        else if (max === g) h = 60 * ((b - r) / d + 2);
        else h = 60 * ((r - g) / d + 4);
    }
    if (h < 0) h += 360;
    const s = max > 1e-5 ? d / max : 0;
    return { h: h, s: s, v: max };
}

function hsvToHex(h, s, v) {
    const hh = ((h % 360) + 360) % 360;
    const ss = Math.max(0, Math.min(1, s));
    const vv = Math.max(0, Math.min(1, v));
    const c = vv * ss;
    const x = c * (1 - Math.abs(((hh / 60) % 2) - 1));
    const m = vv - c;
    let r = 0, g = 0, b = 0;
    if (hh < 60) { r = c; g = x; }
    else if (hh < 120) { r = x; g = c; }
    else if (hh < 180) { g = c; b = x; }
    else if (hh < 240) { g = x; b = c; }
    else if (hh < 300) { r = x; b = c; }
    else { r = c; b = x; }
    const to2 = (n) => Math.round((n + m) * 255).toString(16).padStart(2, "0").toUpperCase();
    return "#" + to2(r) + to2(g) + to2(b);
}

function hslToHex(h, s, l) {
    const hh = ((h % 360) + 360) % 360;
    const ss = Math.max(0, Math.min(100, s)) / 100;
    const ll = Math.max(0, Math.min(100, l)) / 100;
    const c = (1 - Math.abs(2 * ll - 1)) * ss;
    const x = c * (1 - Math.abs(((hh / 60) % 2) - 1));
    const m = ll - c / 2;
    let r = 0, g = 0, b = 0;
    if (hh < 60) { r = c; g = x; }
    else if (hh < 120) { r = x; g = c; }
    else if (hh < 180) { g = c; b = x; }
    else if (hh < 240) { g = x; b = c; }
    else if (hh < 300) { r = x; b = c; }
    else { r = c; b = x; }
    const to2 = (n) => Math.round((n + m) * 255).toString(16).padStart(2, "0").toUpperCase();
    return "#" + to2(r) + to2(g) + to2(b);
}

function contrastInkFor(hex) {
    const clean = hexValue(hex);
    if (!clean) return "#FFFFFF";
    const r = parseInt(clean.slice(1, 3), 16);
    const g = parseInt(clean.slice(3, 5), 16);
    const b = parseInt(clean.slice(5, 7), 16);
    const luma = 0.299 * r + 0.587 * g + 0.114 * b;
    return luma > 152 ? "#111318" : "#FFFFFF";
}

function seedEditor(ctx, initial) {
    if (!CACHED_EDITOR) {
        if (!ctx || typeof ctx.CreateEditor !== "function") return null;
        try { CACHED_EDITOR = ctx.CreateEditor(String(initial || "")); } catch (_e) { return null; }
    }
    return CACHED_EDITOR;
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
function currentScheme(ctx, dark) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.Scheme === "function") {
        try {
            const v = String(Theme.Scheme() || "").toLowerCase();
            if (v === "system" || v === "dark" || v === "light") return v;
        } catch (_e) { /* ignore */ }
    }
    return dark ? "dark" : "light";
}
function setScheme(ctx, mode) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.SetScheme === "function") {
        const target = (mode === "light" || mode === "dark" || mode === "system") ? mode : "dark";
        try { Theme.SetScheme(target); } catch (_e) { /* ignore */ }
    }
}
function detectWallpaperSeed(ctx) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.WallpaperSeed === "function") {
        try {
            const val = Theme.WallpaperSeed();
            if (typeof val === "string") return hexValue(val);
        } catch (_e) { /* ignore */ }
    }
    return null;
}
function detectWallpaperAccent(ctx) {
    const Theme = service(ctx, "Theme");
    if (Theme && typeof Theme.WallpaperAccent === "function") {
        try {
            const val = Theme.WallpaperAccent();
            if (typeof val === "string") return hexValue(val);
        } catch (_e) { /* ignore */ }
    }
    return detectWallpaperSeed(ctx);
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

// Flex-row pill button (skin-animated via ui.frame: Liquid Glass fluid spring + refraction / M3 ink ripple + expressive spring).
function pillButton(ui, tok, opts) {
    const active = Boolean(opts.active);
    const primary = Boolean(opts.primary);
    const disabled = Boolean(opts.disabled);
    const bg = primary
        ? tok.accentContainer
        : (active ? tok.accentContainer : tok.tileBg);
    const fg = (primary || active) ? tok.onAccentContainer : tok.text;
    const kids = [];
    if (opts.icon) {
        kids.push(ui.icon(opts.icon, { key: "ic", size: 15, color: ui.hex(fg) }));
    }
    if (opts.text) {
        kids.push(ui.text(opts.text, {
            key: "t", size: 12, weight: (active || primary) ? "semibold" : "medium",
            color: ui.hex(fg), noWrap: true, lineHeight: 16,
        }));
    }
    if (opts.badge != null && opts.badge !== "") {
        kids.push(ui.text(String(opts.badge), {
            key: "b", size: 10, weight: "semibold",
            color: ui.hex((active || primary) ? tok.onAccentContainer : tok.accent),
            noWrap: true,
        }));
    }
    const props = {
        key: opts.key, direction: "row", h: opts.h || 32, px: opts.px || 13, gap: 6, radius: 999,
        align: "center", justify: "center", shrink: true,
        surface: primary ? "accent-pill" : (active ? "pill-active" : "pill"),
        focusable: !disabled, disabled: disabled, role: "button", cursor: disabled ? "default" : "pointer",
        selected: active, pressScale: disabled ? 1.0 : (tok.isGlass ? 0.93 : 0.92), hoverTransition: tok.isGlass ? 0.16 : 0.14,
        fill: ui.hex(bg),
        hover: disabled ? undefined : ui.hex(tok.hover),
        border: ui.hex(tok.isGlass ? tok.border : (opts.bordered ? tok.border : "#00000000")),
        borderWidth: (tok.isGlass || opts.bordered) ? 1 : 0,
        onPress: disabled ? undefined : () => {
            if (typeof opts.onPress === "function") opts.onPress();
            return false;
        },
    };
    if (opts.matched && active) props.matched = opts.matched;
    return ui.frame(props, kids);
}

function section(ui, ctx, opts) {
    const tok = tokens(opts.dark, ctx);
    const radius = common.cardRadius(LAST_SNAPSHOT, ctx) + 4;
    const headRight = opts.right || null;
    const header = headRight
        ? ui.row({ key: opts.key + "-head-row", w: "full", align: "center", justify: "between", gap: 10, wrap: true }, [
            ui.col({ key: opts.key + "-head", gap: 3, grow: 1, minW: 180, shrink: true }, [
                ui.text(opts.title, { key: "title", size: 15, weight: "semibold", color: ui.hex(tok.text), noWrap: true }),
                opts.hint ? ui.text(opts.hint, { key: "hint", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 16 }) : null,
            ].filter(Boolean)),
            headRight,
        ])
        : ui.col({ key: opts.key + "-head", gap: 3, shrink: true }, [
            ui.text(opts.title, { key: "title", size: 15, weight: "semibold", color: ui.hex(tok.text), noWrap: true }),
            opts.hint ? ui.text(opts.hint, { key: "hint", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 16 }) : null,
        ].filter(Boolean));
    return ui.frame({
        key: opts.key, direction: "col", surface: "card", w: "full", gap: 14, pad: 18, radius: radius, shrink: true,
        fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
    }, [header].concat(opts.children || []).filter(Boolean));
}

// Mini-window visual preview for each interface skin (matches OpenPencil redesign).
function skinMiniPreview(ui, skin, dark) {
    if (skin.id === "original") {
        const bg = dark ? "#0E1117" : "#F8FAFC";
        const sb = dark ? "#151922" : "#EFF3F9";
        const chat = dark ? "#12161E" : "#FFFFFF";
        const rowBg = dark ? "#262D3D" : "#CBD5E1";
        return ui.row({ key: "prev-orig", w: "full", h: 68, pad: 7, gap: 6, radius: 12, fill: ui.hex(bg), border: ui.hex(dark ? "#242936" : "#E2E8F0"), borderWidth: 1 }, [
            ui.col({ key: "sb", w: 40, h: "full", pad: 4, gap: 4, radius: 7, fill: ui.hex(sb) }, [
                ui.box({ key: "btn", w: "full", h: 9, radius: 4, fill: ui.hex("#4A63EF") }),
                ui.box({ key: "r1", w: "full", h: 5, radius: 3, fill: ui.hex(rowBg) }),
                ui.box({ key: "r2", w: 24, h: 5, radius: 3, fill: ui.hex(rowBg) }),
            ]),
            ui.col({ key: "ch", grow: 1, h: "full", pad: 5, justify: "between", radius: 7, fill: ui.hex(chat) }, [
                ui.box({ key: "m1", w: 72, h: 8, radius: 4, fill: ui.hex(rowBg) }),
                ui.box({ key: "in", w: "full", h: 14, radius: 5, fill: ui.hex(sb) }),
            ]),
        ]);
    }
    if (skin.id === "material-you") {
        const bg = dark ? "#141620" : "#F6F2FF";
        const sb = dark ? "#1D202C" : "#EFE8FA";
        const chat = dark ? "#181B26" : "#FAF7FF";
        const accent = dark ? "#BBC5EE" : "#6750A4";
        const pill = dark ? "#3C4462" : "#D8CBEF";
        return ui.row({ key: "prev-m3", w: "full", h: 68, pad: 7, gap: 6, radius: 14, fill: ui.hex(bg) }, [
            ui.col({ key: "sb", w: 40, h: "full", pad: 4, gap: 4, radius: 9, fill: ui.hex(sb) }, [
                ui.box({ key: "fab", w: "full", h: 10, radius: 999, fill: ui.hex(accent) }),
                ui.box({ key: "r1", w: "full", h: 5, radius: 999, fill: ui.hex(pill) }),
                ui.box({ key: "r2", w: 24, h: 5, radius: 999, fill: ui.hex(pill) }),
            ]),
            ui.col({ key: "ch", grow: 1, h: "full", pad: 5, justify: "between", radius: 9, fill: ui.hex(chat) }, [
                ui.box({ key: "m1", w: 76, h: 8, radius: 999, fill: ui.hex(pill) }),
                ui.box({ key: "in", w: "full", h: 14, radius: 999, fill: ui.hex(sb) }),
            ]),
        ]);
    }
    // Apple Liquid Glass: iridescent refractive prism tint over crisp translucent glass panes
    const bg = dark ? "#172033" : "#DCEBFF";
    const panel = dark ? "#FFFFFF1C" : "#FFFFFFB8";
    const chat = dark ? "#38BDF81E" : "#93C5FD38";
    const rim = dark ? "#FFFFFF44" : "#FFFFFFEE";
    const accent = dark ? "#7DD3FC" : "#2563EB";
    return ui.row({ key: "prev-glass", w: "full", h: 68, pad: 7, gap: 6, radius: 14, fill: ui.hex(bg), border: ui.hex(rim), borderWidth: 1 }, [
        ui.col({ key: "sb", w: 40, h: "full", pad: 4, gap: 4, radius: 9, fill: ui.hex(panel), border: ui.hex(rim), borderWidth: 1 }, [
            ui.box({ key: "btn", w: "full", h: 10, radius: 999, fill: ui.hex(accent) }),
            ui.box({ key: "r1", w: "full", h: 5, radius: 999, fill: ui.hex(rim) }),
        ]),
        ui.col({ key: "ch", grow: 1, h: "full", pad: 5, justify: "between", radius: 9, fill: ui.hex(chat), border: ui.hex(rim), borderWidth: 1 }, [
            ui.box({ key: "m1", w: 76, h: 8, radius: 999, fill: ui.hex(rim) }),
            ui.box({ key: "in", w: "full", h: 14, radius: 999, fill: ui.hex(panel), border: ui.hex(rim), borderWidth: 1 }),
        ]),
    ]);
}

function skinCard(ui, ctx, opts) {
    const skin = opts.skin, dark = opts.dark, tok = tokens(dark, ctx), active = opts.active;
    const m3Skin = common.skinId(LAST_SNAPSHOT, ctx) === "material-you";
    return ui.frame({
        key: "skin-" + skin.id, direction: "col", surface: "card",
        w: "31%", minW: 170, grow: 1, shrink: true, pad: 12, gap: 9, radius: 20,
        align: "start", selected: active, focusable: true, role: "button", cursor: "pointer", hoverTransition: 0.14,
        onPress: () => { opts.onPress(skin); return false; },
        fill: ui.hex(active ? tok.accentContainer : tok.tileBg),
        border: ui.hex(active ? tok.accent : (tok.isGlass ? tok.border : "#00000000")),
        borderWidth: active ? (m3Skin ? 1.5 : 1.5) : (tok.isGlass ? 1 : 0),
        hover: ui.hex(tok.hover), pressScale: 0.96,
    }, [
        skinMiniPreview(ui, skin, dark),
        ui.row({ key: "meta", w: "full", align: "center", justify: "between", gap: 6 }, [
            ui.col({ key: "txt", grow: 1, gap: 2, shrink: true }, [
                ui.text(skin.name, { key: "name", w: "full", size: 12, weight: "semibold", color: ui.hex(active ? tok.onAccentContainer : tok.text), wrap: true, lineHeight: 16 }),
                ui.text(isRu(ctx) ? skin.descRu : skin.descEn, { key: "desc", w: "full", size: 11, color: ui.hex(active ? tok.onAccentContainer : tok.muted), wrap: true, lineHeight: 15 }),
            ]),
            active ? ui.row({
                key: "chk", w: 22, h: 22, radius: 999, shrink: false, align: "center", justify: "center",
                fill: ui.hex(tok.accent),
            }, [
                ui.icon("check", { key: "ic", size: 13, color: ui.hex(contrastInkFor(tok.accent)) }),
            ]) : null,
        ].filter(Boolean)),
    ]);
}

function renderTopHeader(ui, ctx, dark, s, deps) {
    const tok = tokens(dark, ctx);
    const activeSkin = activeSkinFor(s, ctx);
    const isGlass = activeSkin.id === "liquid-glass";
    const scheme = currentScheme(ctx, dark);
    const schemeLabel = scheme === "system"
        ? t(ctx, "scheme.system", "Системная", "System")
        : (scheme === "light" ? t(ctx, "scheme.light", "Светлая", "Light") : t(ctx, "scheme.dark", "Тёмная", "Dark"));
    const wpAccent = detectWallpaperAccent(ctx) || s.m3Seed;
    const isOriginal = activeSkin.id === "original";
    const originalAccent = (s.activeTheme === "excode-custom" && s.customColors && hexValue(s.customColors.accent))
        || (tok && hexValue(tok.accent))
        || s.m3Seed;
    const statusDot = s.wallpaperColor
        ? wpAccent
        : (isGlass ? (dark ? "#7DD3FC" : "#2563EB") : (isOriginal ? originalAccent : s.m3Seed));
    const statusText = isGlass
        ? ("Liquid Glass · " + (s.glassMode === "tinted" ? "Tinted" : "Clear") + " · " + schemeLabel)
        : (activeSkin.name + " · " + String(statusDot).toUpperCase() + " · " + schemeLabel);

    const tabs = [
        { id: "themes", icon: "palette", label: t(ctx, "tab.themes", "Темы", "Themes") },
        { id: "plugins", icon: "extensions", label: t(ctx, "tab.plugins", "Плагины", "Plugins") },
        { id: "mascot", icon: "auto-awesome", label: t(ctx, "tab.mascot", "Маскот", "Mascot") },
    ];
    const subNav = ui.frame({
        key: "excode-subnav", direction: "row", surface: "card", gap: 6, wrap: true, align: "center", shrink: true,
        pad: 5, radius: 999, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
    }, tabs.map((tab) => pillButton(ui, tok, {
        key: "subtab-" + tab.id,
        icon: tab.icon,
        text: tab.label,
        h: 34,
        px: 16,
        active: LOCAL_STATE.tab === tab.id,
        matched: "excode-subtab-active",
        onPress: () => {
            LOCAL_STATE.tab = tab.id;
            if (deps.redraw) deps.redraw();
        },
    })));

    let rightBadge;
    if (LOCAL_STATE.tab === "plugins") {
        rightBadge = pillButton(ui, tok, {
            key: "excode-install-module",
            icon: "plus",
            text: isGlass
                ? t(ctx, "plugins.add", "Добавить модуль", "Add module")
                : t(ctx, "plugins.install", "Установить модуль", "Install module"),
            h: 34,
            px: 16,
            primary: true,
            onPress: () => {
                const Layout = service(ctx, "Layout");
                if (Layout && typeof Layout.OpenSettings === "function") {
                    try { Layout.OpenSettings("extensions"); return false; } catch (_e) { /* ignore */ }
                }
                LOCAL_STATE.pluginFilter = "soon";
                if (deps.redraw) deps.redraw();
                return false;
            },
        });
    } else if (LOCAL_STATE.tab === "mascot") {
        const mascotOn = s.mascotEnabled !== false;
        rightBadge = ui.frame({
            key: "excode-mascot-status-pill", direction: "row", surface: "card", h: 34, px: 14, gap: 8, radius: 999,
            align: "center", shrink: true, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
        }, [
            ui.box({ key: "dot", w: 8, h: 8, radius: 999, shrink: false, fill: ui.hex(mascotOn ? "#4ADE80" : tok.muted) }),
            ui.text(
                mascotOn
                    ? (isRu(ctx) ? "Clawd активен" : "Clawd active")
                    : (isRu(ctx) ? "Clawd скрыт" : "Clawd hidden"),
                { key: "st", size: 11, weight: "medium", color: ui.hex(tok.text), noWrap: true },
            ),
        ]);
    } else {
        rightBadge = ui.frame({
            key: "excode-status-pill", direction: "row", surface: "card", h: 34, px: 14, gap: 8, radius: 999,
            align: "center", shrink: true, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
        }, [
            ui.box({ key: "dot", w: 9, h: 9, radius: 999, shrink: false, fill: safeHex(ui, statusDot, "#6750A4") }),
            ui.text(statusText, { key: "st", size: 11, weight: "medium", color: ui.hex(tok.muted), noWrap: true }),
        ]);
    }

    return ui.row({
        key: "excode-top-bar", w: "full", align: "center", justify: "between", gap: 10, wrap: true,
    }, [subNav, rightBadge]);
}

function renderThemesTab(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx);
    const update = deps.update;
    const applySkin = (skin) => update({
        skin: skin.id,
        radiusScale: skin.radius,
        activeTheme: skin.theme,
        wallpaperColor: skin.id === "material-you" ? Boolean(s.wallpaperColor) : false,
    });
    const activeSkin = activeSkinFor(s, ctx);
    const skinId = activeSkin.id;
    const children = [];

    // 1 · Interface Skin + Unified Theme Browser (AI IDEs + Custom)
    const glassToggle = skinId === "liquid-glass" ? ui.frame({
        key: "glass-mode-pills", direction: "row", surface: "card", gap: 4, pad: 3, radius: 999, align: "center", shrink: true,
        fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 1,
    }, [
        pillButton(ui, tok, {
            key: "glass-clear", text: t(ctx, "glass.clear", "Clear", "Clear"), h: 28, px: 12,
            active: s.glassMode !== "tinted",
            onPress: () => update({ glassMode: "clear", skin: "liquid-glass", radiusScale: 1.0, activeTheme: "excode-liquid-glass" }),
        }),
        pillButton(ui, tok, {
            key: "glass-tinted", text: t(ctx, "glass.tinted", "Tinted", "Tinted"), h: 28, px: 12,
            active: s.glassMode === "tinted",
            onPress: () => update({ glassMode: "tinted", skin: "liquid-glass", radiusScale: 1.0, activeTheme: "excode-liquid-glass" }),
        }),
    ]) : null;

    const catalog = themes.getThemeCatalog(s.m3Seed, s.customColors);
    const listed = catalog.filter((th) => th.group === "AI IDEs");

    const applyThemeItem = (th) => {
        update({ skin: "original", radiusScale: 1.0, activeTheme: th.id, wallpaperColor: false });
    };

    const grid = ui.row({ key: "theme-grid", w: "full", wrap: true, gap: 9, align: "stretch" }, listed.map((th) => {
        const pc = previewColors(th.spec, dark);
        const active = s.activeTheme === th.id && skinId === "original";
        const cleanName = String(th.name || "").replace(/^eXCode ·\s*/, "");
        return ui.frame({
            key: "theme-" + th.id, direction: "row", surface: "card",
            w: "31%", minW: 165, grow: 1, px: 12, py: 11, gap: 8, radius: 16,
            align: "center", justify: "between", selected: active, focusable: true, role: "button", cursor: "pointer", hoverTransition: 0.14,
            fill: ui.hex(active ? tok.accentContainer : tok.tileBg),
            border: ui.hex(active ? tok.accent : (tok.isGlass ? tok.border : "#00000000")),
            borderWidth: active ? 1 : (tok.isGlass ? 1 : 0),
            hover: ui.hex(tok.hover), pressScale: 0.96,
            onPress: () => { applyThemeItem(th); return false; },
        }, [
            ui.row({ key: "l", gap: 8, align: "center", grow: 1, shrink: true }, [
                ui.row({ key: "sw", gap: 4, align: "center", shrink: false }, [
                    ui.box({ key: "bg", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.bg, "#13161d") }),
                    ui.box({ key: "cd", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.card, "#1b1e26") }),
                    ui.box({ key: "ac", w: 12, h: 12, radius: 999, shrink: false, fill: safeHex(ui, pc.accent, "#d97757") }),
                ]),
                ui.text(cleanName, {
                    key: "n", size: 12, weight: active ? "semibold" : "medium",
                    color: ui.hex(active ? tok.onAccentContainer : tok.text),
                    grow: 1, noWrap: true, truncate: true, lineHeight: 16,
                }),
            ]),
            ui.text("IDE", {
                key: "ide-tag", size: 10, weight: "medium",
                color: ui.hex(active ? tok.onAccentContainer : tok.muted), noWrap: true,
            }),
        ]);
    }));

    const skinsHint = skinId === "liquid-glass"
        ? (dark
            ? t(ctx, "personal.skinsHintGlassDark", "Оптическое стекло с преломлением Снеллиуса и темами AI IDEs.", "Optical glass with Snell refraction and AI IDEs themes.")
            : t(ctx, "personal.skinsHintGlassLight", "Кристальное стекло со светлым преломлением и темами AI IDEs.", "Crystal glass with light refraction and AI IDEs themes."))
        : t(ctx, "personal.skinsHint", "Выберите визуальный движок окна или готовую тему AI IDE.", "Choose the window engine or an AI IDE theme.");

    children.push(section(ui, ctx, {
        key: "skins-section", dark: dark,
        title: t(ctx, "personal.skins", "Скин интерфейса и темы", "Interface skin & themes"),
        hint: skinsHint,
        right: glassToggle,
        children: [
            ui.row({ key: "skins-row", w: "full", wrap: true, gap: 10, align: "stretch" }, SKINS.map((skin) =>
                skinCard(ui, ctx, { skin: skin, state: s, dark: dark, active: activeSkin.id === skin.id, onPress: applySkin }),
            )),
            grid,
        ].filter(Boolean),
    }));

    // 2 · Palette & Device Scheme
    const wallpaperHex = detectWallpaperSeed(ctx);
    const wallpaperAccent = detectWallpaperAccent(ctx) || wallpaperHex || tok.accent || s.m3Seed;
    const wallpaperOn = Boolean(s.wallpaperColor);
    const committedSeed = skinId === "original"
        ? ((s.activeTheme === "excode-custom" && s.customColors && hexValue(s.customColors.accent)) || (tok && hexValue(tok.accent)) || s.m3Seed)
        : ((wallpaperOn && wallpaperHex) ? wallpaperHex : s.m3Seed);
    const effectiveSeed = LOCAL_STATE.dragHex || committedSeed;
    const editor = seedEditor(ctx, effectiveSeed);
    if (!LOCAL_STATE.dragHex) syncEditor(editor, committedSeed);

    const applyHexSeed = (hex) => {
        const clean = hexValue(hex);
        if (!clean) return;
        LOCAL_STATE.dragHex = null;
        LOCAL_STATE.dragHue = null;
        LOCAL_STATE.dragSat = null;
        LOCAL_STATE.dragVal = null;
        if (editor) { try { editor.SetText(clean); } catch (_e) { /* ignore */ } }
        if (skinId === "original") {
            const nextCustom = Object.assign({}, s.customColors || {}, { accent: clean, mode: dark ? "dark" : "light" });
            update({ m3Seed: clean, customColors: nextCustom, wallpaperColor: false, skin: "original", radiusScale: 1.0, activeTheme: "excode-custom" });
        } else {
            update({ m3Seed: clean, wallpaperColor: false, skin: "material-you", radiusScale: 1.0, activeTheme: "excode-material-you" });
        }
    };
    const applySeedFromField = () => applyHexSeed(editorText(editor, effectiveSeed));

    const schemeVal = currentScheme(ctx, dark);
    const schemeItems = [
        { id: "system", icon: "devices", label: t(ctx, "scheme.system", "Системная", "System") },
        { id: "dark", icon: "moon", label: t(ctx, "scheme.dark", "Тёмная", "Dark") },
        { id: "light", icon: "sun", label: t(ctx, "scheme.light", "Светлая", "Light") },
    ];
    // Clean skin-tailored scheme switcher (crisp spring + surface sheen, zero matched-geometry jump).
    const schemePills = ui.row({
        key: "scheme-pills", gap: 4, pad: 4, radius: 999, align: "center", shrink: true,
        fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: tok.isGlass ? 1 : 0,
    }, schemeItems.map((it) => {
        const active = schemeVal === it.id;
        return ui.frame({
            key: "scheme-" + it.id, direction: "row", h: 30, px: 12, gap: 6, radius: 999,
            align: "center", justify: "center", shrink: true,
            surface: active ? "pill-active" : "pill",
            focusable: true, role: "button", cursor: "pointer", selected: active,
            pressScale: 0.94, hoverTransition: 0.16,
            fill: ui.hex(active ? tok.accentContainer : "#00000000"),
            hover: ui.hex(tok.hover),
            border: ui.hex(active && tok.isGlass ? tok.border : "#00000000"),
            borderWidth: active && tok.isGlass ? 1 : 0,
            onPress: () => {
                setScheme(ctx, it.id);
                if (deps.redraw) deps.redraw();
                return false;
            },
        }, [
            ui.icon((!tok.isGlass && active) ? "check" : it.icon, { key: "ic", size: 14, color: ui.hex(active ? tok.onAccentContainer : tok.muted) }),
            ui.text(it.label, {
                key: "t", size: 12, weight: active ? "semibold" : "medium",
                color: ui.hex(active ? tok.onAccentContainer : tok.text), noWrap: true, lineHeight: 16,
            }),
        ]);
    }));

    if (skinId === "liquid-glass") {
        // Liquid Glass does not support custom palette or wallpaper color — show only scheme switcher.
        children.push(section(ui, ctx, {
            key: "glass-scheme-section", dark: dark,
            title: t(ctx, "personal.schemeTitle", "Тема устройства", "Appearance mode"),
            hint: t(ctx, "personal.schemeGlassHint", "Переключение светлого и тёмного стекла или синхронизация с системой.", "Switch between light and dark glass or follow the system theme."),
            right: schemePills,
            children: [],
        }));
    } else {
        const wallpaperRow = ui.row({
            key: "wallpaper-color-row", w: "full", align: "center", justify: "between", gap: 12,
            pad: 12, radius: 18, fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 0,
        }, [
            ui.row({ key: "wp-left", gap: 12, align: "center", grow: 1, shrink: true }, [
                ui.row({
                    key: "wp-swatch", w: 36, h: 36, radius: 999, shrink: false,
                    align: "center", justify: "center",
                    fill: safeHex(ui, wallpaperAccent, "#6750A4"),
                }, [
                    ui.icon("wallpaper", { key: "wp-ic", size: 18, color: ui.hex(contrastInkFor(wallpaperAccent)) }),
                ]),
                ui.col({ key: "wp-text", gap: 2, grow: 1, shrink: true }, [
                    ui.text(t(ctx, "personal.wallpaperColor", "Тема под цвет обоев", "Match wallpaper color"), {
                        key: "t", size: 13, weight: "semibold", color: ui.hex(tok.text), noWrap: true,
                    }),
                    ui.text(
                        wallpaperAccent
                            ? (isRu(ctx) ? "Цвет обоев / системы: " + wallpaperAccent + " · автообновление" : "Wallpaper / system color: " + wallpaperAccent + " · live sync")
                            : t(ctx, "personal.wallpaperColorHint", "Автоматически подстраивает палитру под обои устройства", "Automatically syncs palette to your device wallpaper"),
                        { key: "d", size: 11, color: ui.hex(tok.muted), wrap: true },
                    ),
                ]),
            ]),
            ui.switch({
                key: "switch-wallpaper-color",
                checked: wallpaperOn,
                onChange: (ev) => {
                    if (!ev || typeof ev.checked !== "boolean") return;
                    if (ev.checked) {
                        const patch = { wallpaperColor: true, skin: "material-you", radiusScale: 1.0, activeTheme: "excode-material-you" };
                        if (wallpaperHex) patch.m3Seed = wallpaperHex;
                        update(patch);
                    } else {
                        update({ wallpaperColor: false });
                    }
                },
            }),
        ]);

        // Lag-free GPU circular HSV Color Wheel + Brightness slider:
        // Live preview updates only local state while dragging (zero theme rebuild), commits once on release!
        const baseHsv = hexToHsv(committedSeed);
        const curHue = LOCAL_STATE.dragHue != null ? LOCAL_STATE.dragHue : baseHsv.h;
        const curSat = LOCAL_STATE.dragSat != null ? LOCAL_STATE.dragSat : baseHsv.s;
        const wheelVal = Math.max(0.15, LOCAL_STATE.dragVal != null ? LOCAL_STATE.dragVal : (baseHsv.v || 0.92));

        const onWheelDrag = (ev) => {
            if (!ev || typeof ev.fx !== "number" || typeof ev.fy !== "number") return;
            const dx = ev.fx - 0.5;
            const dy = ev.fy - 0.5;
            const sat = Math.min(1, Math.hypot(dx, dy) * 2);
            let hue = (Math.atan2(dy, dx) * 180) / Math.PI;
            if (hue < 0) hue += 360;
            const picked = hsvToHex(hue, sat, wheelVal);
            if (ev.phase === "up" || ev.phase === "end") {
                applyHexSeed(picked);
            } else {
                LOCAL_STATE.dragHue = hue;
                LOCAL_STATE.dragSat = sat;
                LOCAL_STATE.dragVal = wheelVal;
                LOCAL_STATE.dragHex = picked;
                if (editor) { try { editor.SetText(picked); } catch (_e) { /* ignore */ } }
                if (deps.redraw) deps.redraw();
            }
        };

        const colorWheel = ui.col({ key: "wheel-col", align: "center", justify: "center", gap: 12, grow: 1, minW: 220, shrink: true }, [
            ui.frame({
                key: "hsv-color-wheel", direction: "box", surface: "color-wheel",
                w: 196, h: 196, radius: 999, shrink: false,
                wheelHue: curHue, wheelSat: curSat, wheelVal: wheelVal,
            }, [
                ui.box({
                    key: "wheel-hit", w: "full", h: "full", radius: 999,
                    cursor: "pointer", onDrag: onWheelDrag,
                }),
            ]),
            ui.row({ key: "wheel-val-row", w: "full", maxW: 220, gap: 8, align: "center" }, [
                ui.icon("sun", { key: "v-ic", size: 14, color: ui.hex(tok.muted) }),
                ui.box({ key: "v-sl-wrap", grow: 1, shrink: true }, [
                    ui.slider({
                        key: "wheel-brightness", min: 15, max: 100, step: 1, value: Math.round(wheelVal * 100), size: "small",
                        onChange: (ev) => {
                            if (ev && typeof ev.numberValue === "number" && Number.isFinite(ev.numberValue)) {
                                const nextV = Math.max(0.15, Math.min(1, ev.numberValue / 100));
                                const picked = hsvToHex(curHue, curSat, nextV);
                                if (ev.committed) {
                                    applyHexSeed(picked);
                                } else {
                                    LOCAL_STATE.dragHue = curHue;
                                    LOCAL_STATE.dragSat = curSat;
                                    LOCAL_STATE.dragVal = nextV;
                                    LOCAL_STATE.dragHex = picked;
                                    if (deps.redraw) deps.redraw();
                                }
                            }
                        },
                    }),
                ]),
                ui.text(Math.round(wheelVal * 100) + "%", { key: "v-pct", size: 11, weight: "medium", color: ui.hex(tok.muted), noWrap: true }),
            ]),
        ]);

        const quickSwatches = (m3.M3_PRESET_SEEDS || []).slice(0, 8);
        const seedSwatches = ui.row({ key: "seed-swatches", w: "full", wrap: true, gap: 8, align: "center" }, quickSwatches.map((preset) => {
            const selected = !wallpaperOn && String(effectiveSeed).toUpperCase() === String(preset.seed).toUpperCase();
            return ui.box({
                key: "seed-" + preset.id, w: 26, h: 26, radius: 999, shrink: false, focusable: true, role: "button",
                fill: safeHex(ui, preset.seed, "#6750A4"),
                border: ui.hex(selected ? tok.text : "#00000000"), borderWidth: selected ? 2 : 0,
                selected: selected, label: preset.name, help: preset.name + " · " + preset.seed, helpSide: "top", cursor: "pointer",
                pressScale: 0.90, hoverTransition: 0.12,
                onPress: () => { applyHexSeed(preset.seed); return false; },
            });
        }));

        const seedField = editor ? ui.field({
            key: "seed-field", editor: editor, placeholder: "#6750A4", size: "small", mono: true, w: 102,
            onSubmit: () => applySeedFromField(),
        }) : null;

        const seedSubtitle = skinId === "original" ? "Original Accent" : "HCT Seed · M3";

        const m3RoleStrip = skinId === "material-you" ? (() => {
            const sc = m3.scheme(effectiveSeed, dark);
            const roles = [
                { k: "primary", label: "Primary", bg: sc.primary, fg: sc.onPrimary },
                { k: "pcont", label: "Primary Cont.", bg: sc.primaryContainer, fg: sc.onPrimaryContainer },
                { k: "scont", label: "Secondary", bg: sc.secondaryContainer, fg: sc.onSecondaryContainer },
                { k: "tcont", label: "Tertiary", bg: sc.tertiaryContainer, fg: sc.onTertiaryContainer },
                { k: "surf", label: "Surface High", bg: sc.surfaceContainerHigh, fg: sc.onSurface },
            ];
            return ui.row({ key: "m3-role-strip", w: "full", wrap: true, gap: 8, align: "center" }, roles.map((r) =>
                ui.row({
                    key: "role-" + r.k, grow: 1, minW: 92, h: 32, px: 10, gap: 6, radius: 14,
                    align: "center", justify: "center", shrink: true,
                    fill: safeHex(ui, r.bg, tok.tileBg),
                    border: ui.hex(r.k === "surf" ? tok.border : "#00000000"),
                    borderWidth: r.k === "surf" ? 1 : 0,
                }, [
                    ui.text(r.label, {
                        key: "l", size: 11, weight: "semibold",
                        color: safeHex(ui, r.fg, tok.text), noWrap: true, truncate: true,
                    }),
                ]),
            ));
        })() : null;

        children.push(section(ui, ctx, {
            key: "palette-section", dark: dark,
            title: t(ctx, "personal.palette", "Палитра", "Palette"),
            hint: skinId === "original"
                ? (isRu(ctx) ? "Настройте собственный акцентный цвет для скина Original или синхронизируйте с обоями." : "Pick a custom accent color for Original skin or sync with wallpaper.")
                : t(ctx, "personal.paletteHint", "Выберите любой цвет на круге для Material You, либо подстройте под обои.", "Pick any color on the wheel for Material You, or sync with wallpaper."),
            right: schemePills,
            children: [
                wallpaperRow,
                m3RoleStrip,
                ui.row({ key: "color-picker-block", w: "full", wrap: true, gap: 16, pad: 16, radius: 18, align: "center", fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 0, shrink: true }, [
                    colorWheel,
                    ui.col({ key: "cp-right-col", w: 276, minW: 245, gap: 12, shrink: true }, [
                        ui.row({
                            key: "cp-preview-card", w: "full", align: "center", justify: "between", gap: 10,
                            pad: 10, radius: 14, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: 1,
                        }, [
                            ui.row({ key: "cp-sw-meta", gap: 10, align: "center", grow: 1, minW: 0, shrink: true }, [
                                ui.box({ key: "dot", w: 28, h: 28, radius: 999, shrink: false, fill: safeHex(ui, effectiveSeed, "#6750A4"), border: ui.hex(tok.text), borderWidth: 1 }),
                                ui.col({ key: "meta", gap: 1, grow: 1, minW: 0, shrink: true }, [
                                    ui.text(String(effectiveSeed).toUpperCase(), { key: "hex", size: 13, weight: "semibold", color: ui.hex(tok.text), noWrap: true, truncate: true }),
                                    ui.text(seedSubtitle, { key: "sub", size: 10, color: ui.hex(tok.muted), noWrap: true, truncate: true }),
                                ]),
                            ]),
                            pillButton(ui, tok, {
                                key: "seed-apply",
                                text: t(ctx, "personal.apply", "Применить", "Apply"),
                                h: 30,
                                px: 14,
                                primary: true,
                                onPress: applySeedFromField,
                            }),
                        ]),
                        seedField ? ui.row({ key: "seed-input-row", w: "full", align: "center", justify: "between", gap: 8 }, [
                            ui.text(t(ctx, "personal.quickAccents", "Быстрые акценты", "Quick accents"), {
                                key: "qa-lbl", size: 11, color: ui.hex(tok.muted), grow: 1, minW: 0, noWrap: true, truncate: true,
                            }),
                            seedField,
                        ]) : null,
                        seedSwatches,
                    ].filter(Boolean)),
                ]),
            ].filter(Boolean),
        }));
    }

    // 3 · Material You Expressive: Button Style selector + Wallpaper animation & spring physics
    if (skinId === "material-you") {
        const animOn = s.animationsEnabled !== false;
        const curBtnStyle = s.m3ButtonStyle || "cookie";
        const m3Styles = [
            { id: "pill", icon: "m3-pill", label: isRu(ctx) ? "Пилюли" : "Pill" },
            { id: "cookie", icon: "m3-cookie", label: isRu(ctx) ? "Печенька" : "Cookie" },
            { id: "squircle", icon: "m3-squircle", label: isRu(ctx) ? "Сквиркл" : "Squircle" },
            { id: "clover", icon: "m3-clover", label: isRu(ctx) ? "Клевер" : "Clover" },
        ];
        children.push(section(ui, ctx, {
            key: "m3-buttons-section", dark: dark,
            title: isRu(ctx) ? "Дизайн кнопок Material You (M3)" : "Material You (M3) button style",
            hint: isRu(ctx) ? "Выберите форму кнопок, пилюль и FAB-элементов в стиле M3 Expressive." : "Choose the shape for buttons, pills and FAB controls in M3 Expressive.",
            children: [
                ui.row({ key: "m3-btn-styles", w: "full", wrap: true, gap: 8, align: "center" }, m3Styles.map((st) =>
                    pillButton(ui, tok, {
                        key: "m3-style-" + st.id,
                        icon: curBtnStyle === st.id ? "check" : st.icon,
                        text: st.label,
                        h: 36,
                        px: 16,
                        active: curBtnStyle === st.id,
                        onPress: () => update({ m3ButtonStyle: st.id }),
                    }),
                )),
            ],
        }));
        children.push(ui.frame({
            key: "m3-motion-card", direction: "row", surface: "card", w: "full", align: "center", justify: "between", gap: 12, wrap: true,
            px: 18, py: 14, radius: 22, fill: ui.hex(tok.card), border: ui.hex(tok.border), borderWidth: tok.cardBorderWidth,
        }, [
            ui.row({ key: "mc-l", gap: 12, align: "center", grow: 1, minW: 220, shrink: true }, [
                ui.row({
                    key: "mc-ic", w: 36, h: 36, radius: 12, shrink: false, align: "center", justify: "center",
                    fill: ui.hex(tok.accentContainer),
                }, [
                    ui.icon("sparkles", { key: "ic", size: 18, color: ui.hex(tok.onAccentContainer) }),
                ]),
                ui.col({ key: "mc-tx", gap: 2, grow: 1, shrink: true }, [
                    ui.text(t(ctx, "anim.title", "Анимация обоев и spring-отклик кнопок", "Wallpaper animation & spring controls"), {
                        key: "t", size: 13, weight: "semibold", color: ui.hex(tok.text),
                    }),
                    ui.text(t(ctx, "anim.desc", "Живой шейдер 30 FPS · пружинная физика переключателей и пилюль", "Live 30 FPS shader · spring physics for toggles and pills"), {
                        key: "d", size: 11, color: ui.hex(tok.muted), wrap: true,
                    }),
                ]),
            ]),
            ui.row({ key: "mc-r", gap: 10, align: "center", shrink: true }, [
                ui.row({
                    key: "fps-badge", h: 26, px: 10, radius: 999, align: "center",
                    fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 1,
                }, [
                    ui.text(
                        animOn ? t(ctx, "anim.badge", "30 FPS · Плавные", "30 FPS · Smooth") : (isRu(ctx) ? "Откл." : "Off"),
                        { key: "fb", size: 11, weight: "medium", color: ui.hex(tok.muted), noWrap: true },
                    ),
                ]),
                ui.switch({
                    key: "switch-m3-animations",
                    checked: animOn,
                    onChange: (ev) => {
                        if (ev && typeof ev.checked === "boolean") update({ animationsEnabled: ev.checked });
                    },
                }),
            ]),
        ]));
    }

    return children;
}

// Interactive Clawd preview stage (used in Mascot tab and Liquid Glass Plugins+Mascot view).
function renderMascotPreviewStage(ui, ctx, dark, tok, s, deps, compact) {
    const isGlass = tok.isGlass;
    const quips = isRu(ctx) ? CLAWD_PREVIEW_QUIPS_RU : CLAWD_PREVIEW_QUIPS_EN;
    const quip = quips[LOCAL_STATE.mascotPreviewClicks % quips.length];
    const happy = LOCAL_STATE.mascotPreviewClicks > 0 && (LOCAL_STATE.mascotPreviewClicks % 2 === 1);
    const bodyColor = "#DE7E5D";
    const eyeColor = "#14161D";

    const px = 4;
    const clawdFigure = ui.frame({
        key: "clawd-preview-actor", direction: "col", surface: "pill",
        align: "center", justify: "center", gap: 0, px: 4, py: 2, radius: 10,
        fill: ui.hex("#00000000"),
        focusable: true, role: "button", cursor: "pointer", pressScale: 0.88, hoverTransition: 0.14,
        onPress: () => {
            LOCAL_STATE.mascotPreviewClicks = (LOCAL_STATE.mascotPreviewClicks + 1) % 100;
            if (deps && deps.redraw) deps.redraw();
            return false;
        },
    }, [
        // Row 1: top head
        ui.box({ key: "c-r1", w: 9 * px, h: px, fill: ui.hex(bodyColor) }),
        // Row 2: eyes row
        ui.row({ key: "c-r2", gap: 0, align: "center" }, [
            ui.box({ key: "b1", w: 2 * px, h: px, fill: ui.hex(bodyColor) }),
            ui.box({ key: "el", w: px, h: px, fill: ui.hex(happy ? "#FFF3EC" : eyeColor) }),
            ui.box({ key: "b2", w: 3 * px, h: px, fill: ui.hex(bodyColor) }),
            ui.box({ key: "er", w: px, h: px, fill: ui.hex(happy ? "#FFF3EC" : eyeColor) }),
            ui.box({ key: "b3", w: 2 * px, h: px, fill: ui.hex(bodyColor) }),
        ]),
        // Row 3: arms + torso
        ui.box({ key: "c-r3", w: 11 * px, h: px, fill: ui.hex(bodyColor) }),
        // Row 4: lower torso
        ui.box({ key: "c-r4", w: 9 * px, h: px, fill: ui.hex(bodyColor) }),
        // Row 5: 4 pixel legs
        ui.row({ key: "c-r5", gap: px, align: "center" }, [
            ui.box({ key: "l1", w: px, h: px, fill: ui.hex(bodyColor) }),
            ui.box({ key: "l2", w: px, h: px, fill: ui.hex(bodyColor) }),
            ui.box({ key: "gap", w: px, h: px, fill: ui.hex("#00000000") }),
            ui.box({ key: "l3", w: px, h: px, fill: ui.hex(bodyColor) }),
            ui.box({ key: "l4", w: px, h: px, fill: ui.hex(bodyColor) }),
        ]),
    ]);

    const mockComposer = ui.frame({
        key: "mock-composer", direction: "row", surface: isGlass ? "glass" : "card",
        w: "full", maxW: 460, h: 46, pl: 18, pr: 7, radius: 999,
        align: "center", justify: "between", gap: 10,
        fill: ui.hex(isGlass ? (dark ? "#FFFFFF14" : "#FFFFFFB8") : tok.tileBg),
        border: ui.hex(tok.border), borderWidth: 1,
    }, [
        ui.text(isRu(ctx) ? "Спросите что угодно..." : "Ask anything...", {
            key: "ph", size: 12, color: ui.hex(tok.muted), noWrap: true,
        }),
        ui.row({
            key: "send-btn", w: 32, h: 32, radius: 999, align: "center", justify: "center", shrink: false,
            fill: ui.hex(isGlass ? (dark ? "#FFFFFFCC" : "#111827") : tok.accentContainer),
        }, [
            ui.icon("arrow-up", { key: "ic", size: 15, color: ui.hex(isGlass ? (dark ? "#0F172A" : "#FFFFFF") : tok.onAccentContainer) }),
        ]),
    ]);

    return ui.frame({
        key: "mascot-preview-stage", direction: "col", surface: isGlass ? "glass" : "card",
        w: "full", px: 20, py: compact ? 20 : 28, gap: 12, radius: 18,
        align: "center", justify: "center",
        fill: ui.hex(dark ? "#0E101788" : "#0F172A08"),
        border: ui.hex(tok.border), borderWidth: 1,
    }, [
        !compact ? ui.row({
            key: "clawd-bubble", px: 14, py: 7, radius: 999, align: "center", justify: "center",
            fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 1,
        }, [
            ui.text(quip, { key: "q", size: 11, weight: "medium", color: ui.hex(tok.text), noWrap: true }),
        ]) : null,
        clawdFigure,
        mockComposer,
    ].filter(Boolean));
}

function renderPluginsTab(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx);
    const update = deps.update;
    const isGlass = common.skinId(s, ctx) === "liquid-glass";

    const moduleCard = (key, iconName, title, sub, desc, enabled, onToggle) => ui.frame({
        key: key, direction: "col", surface: "card", w: "48%", minW: 230, grow: 1, pad: 15, gap: 10, radius: 18,
        fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: 1, shrink: true,
    }, [
        ui.row({ key: "top", w: "full", align: "center", justify: "between", gap: 10 }, [
            ui.row({ key: "l", gap: 10, align: "center", grow: 1, shrink: true }, [
                ui.row({
                    key: "ic-wrap", w: 38, h: 38, radius: 12, shrink: false,
                    align: "center", justify: "center", fill: ui.hex(tok.accentContainer),
                }, [
                    ui.icon(iconName, { key: "ic", size: 18, color: ui.hex(tok.onAccentContainer) }),
                ]),
                ui.col({ key: "tx", gap: 2, grow: 1, shrink: true }, [
                    ui.text(title, { key: "t", size: 13, weight: "semibold", color: ui.hex(tok.text), noWrap: true, truncate: true }),
                    ui.text(sub, { key: "s", size: 11, color: ui.hex(tok.muted), noWrap: true, truncate: true }),
                ]),
            ]),
            onToggle ? ui.switch({ key: "sw-" + key, checked: enabled, onChange: onToggle }) : null,
        ].filter(Boolean)),
        ui.text(desc, { key: "d", size: 11, color: ui.hex(tok.muted), wrap: true, lineHeight: 16 }),
    ]);

    const futureSlot = ui.frame({
        key: "mod-future", direction: "col", surface: "card", w: "48%", minW: 230, grow: 1, pad: 18, gap: 6, radius: 18,
        align: "center", justify: "center", fill: ui.hex(tok.tileBg),
        border: ui.hex(tok.border), borderWidth: 1, shrink: true,
    }, [
        ui.row({ key: "pl-ic", w: 36, h: 36, radius: 999, align: "center", justify: "center", fill: ui.hex(tok.card) }, [
            ui.icon("plus", { key: "ic", size: 16, color: ui.hex(tok.accent) }),
        ]),
        ui.text(t(ctx, "plugins.readyTitle", "Слот для новых плагинов", "Slot for new plugins"), {
            key: "t", size: 12, weight: "semibold", color: ui.hex(tok.text),
        }),
        ui.text(t(ctx, "plugins.readyDesc", "Новые модули eXCode появятся здесь", "New eXCode modules will appear here"), {
            key: "d", size: 11, color: ui.hex(tok.muted),
        }),
    ]);

    if (isGlass) {
        // Matches OpenPencil Frame 6: Liquid Glass Modules + Mascot Clawd preview card
        return [
            section(ui, ctx, {
                key: "glass-plugins-section", dark: dark,
                title: t(ctx, "plugins.glassTitle", "Модули eXCode", "eXCode Modules"),
                children: [
                    ui.row({ key: "glass-plugins-grid", w: "full", wrap: true, gap: 10, align: "stretch" }, [
                        moduleCard(
                            "mod-optical", "sparkles",
                            t(ctx, "plugins.optical", "Оптический шейдер", "Optical shader"),
                            "7-tap Cauchy + Snell + Fresnel",
                            t(ctx, "plugins.opticalDesc", "Реальное преломление фона через панели и пилюли без искажения шрифтов.", "Real backdrop refraction through panels and pills without distorting fonts."),
                            s.opticalShader !== false,
                            (ev) => { if (ev && typeof ev.checked === "boolean") update({ opticalShader: ev.checked }); },
                        ),
                        moduleCard(
                            "mod-quick-actions", "bolt",
                            t(ctx, "plugins.quickActions", "Быстрые действия", "Quick actions"),
                            t(ctx, "plugins.quickActionsSub", "Чипы под композером", "Composer chips"),
                            t(ctx, "plugins.quickActionsDesc", "Пресеты «Объяснить код», «Найти баги», «Рефакторинг» и «Написать тесты» в один клик.", "One-click Explain code, Find bugs, Refactor and Write tests presets."),
                            s.quickActionsEnabled !== false,
                            (ev) => { if (ev && typeof ev.checked === "boolean") update({ quickActionsEnabled: ev.checked }); },
                        ),
                        futureSlot,
                    ]),
                ],
            }),
            section(ui, ctx, {
                key: "glass-mascot-section", dark: dark,
                title: t(ctx, "personal.mascot", "Маскот Clawd", "Mascot Clawd"),
                hint: isRu(ctx) ? "Пиксельный компаньон поверх стеклянного композера" : "Pixel companion above the glass composer",
                right: ui.switch({
                    key: "switch-glass-mascot",
                    checked: s.mascotEnabled !== false,
                    onChange: (ev) => { if (ev && typeof ev.checked === "boolean") update({ mascotEnabled: ev.checked }); },
                }),
                children: [
                    renderMascotPreviewStage(ui, ctx, dark, tok, s, deps, true),
                ],
            }),
        ];
    }

    // Material You / Original — matches OpenPencil Frame 2 with filter pills
    const filterPills = ui.row({ key: "plugins-filters", gap: 6, align: "center", shrink: true }, [
        pillButton(ui, tok, {
            key: "pf-all", text: isRu(ctx) ? "Все (4)" : "All (4)", h: 28, px: 12,
            active: LOCAL_STATE.pluginFilter === "all", matched: "excode-plugin-filter",
            onPress: () => { LOCAL_STATE.pluginFilter = "all"; if (deps.redraw) deps.redraw(); },
        }),
        pillButton(ui, tok, {
            key: "pf-visual", text: isRu(ctx) ? "Визуальные" : "Visual", h: 28, px: 12,
            active: LOCAL_STATE.pluginFilter === "visual", matched: "excode-plugin-filter",
            onPress: () => { LOCAL_STATE.pluginFilter = "visual"; if (deps.redraw) deps.redraw(); },
        }),
        pillButton(ui, tok, {
            key: "pf-soon", text: isRu(ctx) ? "Скоро" : "Soon", h: 28, px: 12,
            active: LOCAL_STATE.pluginFilter === "soon", matched: "excode-plugin-filter",
            onPress: () => { LOCAL_STATE.pluginFilter = "soon"; if (deps.redraw) deps.redraw(); },
        }),
    ]);

    const cards = [];
    if (LOCAL_STATE.pluginFilter === "all" || LOCAL_STATE.pluginFilter === "visual") {
        cards.push(moduleCard(
            "mod-wallpapers", "auto-awesome",
            t(ctx, "plugins.wallpapers", "Анимированные обои", "Animated Wallpapers"),
            "M3 & OllieCode",
            t(ctx, "plugins.wallpapersDesc", "Плавные векторные и атмосферные шейдеры фона с частотой 30 FPS и поддержкой reduced motion.", "Smooth 30 FPS vector and atmospheric background shaders with reduced motion support."),
            s.animationsEnabled !== false,
            (ev) => { if (ev && typeof ev.checked === "boolean") update({ animationsEnabled: ev.checked }); },
        ));
        cards.push(moduleCard(
            "mod-wp-sync", "wallpaper",
            t(ctx, "plugins.wpSync", "Синхронизация обоев", "Wallpaper Color Sync"),
            "Quickshell · Matugen",
            t(ctx, "plugins.wpSyncDesc", "Автоматически считывает акцентный цвет обоев рабочего стола и перекрашивает HCT-палитру.", "Automatically reads your desktop wallpaper accent color and updates the HCT palette."),
            Boolean(s.wallpaperColor),
            (ev) => {
                if (ev && typeof ev.checked === "boolean") {
                    update(ev.checked ? { wallpaperColor: true, skin: "material-you", activeTheme: "excode-material-you" } : { wallpaperColor: false });
                }
            },
        ));
        cards.push(moduleCard(
            "mod-quick-actions", "bolt",
            t(ctx, "plugins.quickActions", "Быстрые действия", "Quick actions"),
            t(ctx, "plugins.quickActionsSub", "Чипы под композером", "Composer chips"),
            t(ctx, "plugins.quickActionsDesc", "Пресеты «Объяснить код», «Найти баги», «Рефакторинг» и «Написать тесты» в один клик.", "One-click Explain code, Find bugs, Refactor and Write tests presets."),
            s.quickActionsEnabled !== false,
            (ev) => { if (ev && typeof ev.checked === "boolean") update({ quickActionsEnabled: ev.checked }); },
        ));
    }
    if (LOCAL_STATE.pluginFilter === "all" || LOCAL_STATE.pluginFilter === "soon") {
        cards.push(futureSlot);
    }

    return [
        section(ui, ctx, {
            key: "plugins-section", dark: dark,
            title: t(ctx, "plugins.title", "Плагины eXCode", "eXCode Plugins"),
            hint: t(ctx, "plugins.hint", "Управляйте встроенными модулями оформления, обоев и будущими расширениями.", "Manage built-in appearance, wallpaper and upcoming extension modules."),
            right: filterPills,
            children: [
                ui.row({ key: "plugins-grid", w: "full", wrap: true, gap: 10, align: "stretch" }, cards),
            ],
        }),
    ];
}

function renderMascotTab(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx);
    const update = deps.update;
    const ox = Math.round((s.mascotOffset && s.mascotOffset.x) || 0);
    const oy = Math.round((s.mascotOffset && s.mascotOffset.y) || 0);
    return [
        section(ui, ctx, {
            key: "mascot-section", dark: dark,
            title: t(ctx, "personal.mascot", "Маскот Clawd", "Mascot Clawd"),
            hint: t(ctx, "personal.mascotHint", "Интерактивный пиксельный компаньон над полем ввода: погладьте, кликните или перетащите.", "Interactive pixel companion above the input field: pet, click or drag."),
            children: [
                renderMascotPreviewStage(ui, ctx, dark, tok, s, deps, false),
                ui.frame({
                    key: "row-mascot-toggle", direction: "row", surface: "card", w: "full", align: "center", justify: "between", gap: 12,
                    pad: 14, radius: 16, fill: ui.hex(tok.tileBg), border: ui.hex(tok.border), borderWidth: tok.isGlass ? 1 : 0,
                }, [
                    ui.col({ key: "tx", gap: 2, grow: 1, shrink: true }, [
                        ui.text(t(ctx, "studio.mascot", "Показывать Clawd", "Show Clawd"), { key: "t", size: 13, weight: "semibold", color: ui.hex(tok.text) }),
                        ui.text(t(ctx, "studio.mascotDesc", "Отображать пиксельного компаньона над композером", "Display the pixel companion above the composer"), { key: "d", size: 11, color: ui.hex(tok.muted) }),
                    ]),
                    ui.switch({
                        key: "switch-excode-mascot", checked: s.mascotEnabled !== false,
                        onChange: (ev) => { if (ev && typeof ev.checked === "boolean") update({ mascotEnabled: ev.checked }); },
                    }),
                ]),
                ui.row({ key: "mascot-actions", w: "full", align: "center", justify: "between", gap: 8, shrink: true }, [
                    ui.text((isRu(ctx) ? "Текущее смещение: " : "Current offset: ") + "X " + ox + " px · Y " + oy + " px", {
                        key: "pos", size: 11, color: ui.hex(tok.muted), noWrap: true,
                    }),
                    pillButton(ui, tok, {
                        key: "mascot-reset-pos",
                        icon: "refresh",
                        text: t(ctx, "personal.mascotReset", "Сбросить позицию", "Reset position"),
                        h: 34,
                        px: 15,
                        bordered: true,
                        onPress: () => update({ mascotOffset: { x: 0, y: 0 } }),
                    }),
                ]),
            ],
        }),
    ];
}

function renderSettings(ui, ctx, view, s, deps) {
    const dark = !view || view.dark !== false;
    let body = [];
    if (LOCAL_STATE.tab === "plugins") {
        body = renderPluginsTab(ui, ctx, view, s, deps);
    } else if (LOCAL_STATE.tab === "mascot") {
        body = renderMascotTab(ui, ctx, view, s, deps);
    } else {
        body = renderThemesTab(ui, ctx, view, s, deps);
    }
    return ui.col({ key: "excode-settings", w: "full", gap: 14, shrink: true }, [
        renderTopHeader(ui, ctx, dark, s, deps),
    ].concat(body));
}

function renderPanel(ui, ctx, view, s, deps) {
    if (!ui) return null;
    LAST_SNAPSHOT = s;
    const dark = !view || view.dark !== false;
    const tok = tokens(dark, ctx, s);
    const skin = common.skinId(s, ctx);
    const panelRadius = skin === "material-you" ? 26 : (skin === "liquid-glass" ? 0 : 20);
    return ui.col({
        key: "excode-hub-panel", w: "full", gap: 14, pad: 14, shrink: true,
        radius: panelRadius, clip: panelRadius > 0,
        fill: ui.hex(tok.canvas), role: "region", label: "eXCode",
    }, [renderSettings(ui, ctx, view, s, deps)]);
}

function renderSidebar(ui, ctx, view, s, deps) {
    if (!ui) return null;
    deps = deps || {};
    LAST_SNAPSHOT = s;
    const dark = !view || view.dark !== false;
    const tk = ds.resolve(s, dark, ctx);
    const glass = tk.isGlass;
    const isM3 = tk.isM3;
    const help = "eXCode · " + t(ctx, "description", "Настройка eXCode", "eXCode Settings");
    if (isM3) {
        const animOn = s.animationsEnabled !== false && !(view && view.reducedMotion);
        return ui.row({
            key: "excode-sidebar-skin", h: 30, pl: 4, pr: 12, gap: 7, radius: ds.RADIUS.PILL,
            align: "center", justify: "center", shrink: true,
            focusable: true, role: "button", cursor: "pointer", pressScale: 0.94, hoverTransition: 0.14,
            label: help, help: help, helpSide: "bottom",
            fill: ui.hex(tk.semantic.primaryContainer),
            border: ui.hex(tk.primitives.outlineVariant),
            borderWidth: 0,
            hover: ui.hex(tk.semantic.hover),
            onPress: () => {
                if (typeof deps.openSettings === "function") deps.openSettings();
                else if (typeof deps.openSkinMenu === "function") deps.openSkinMenu();
                return false;
            },
        }, [
            ui.row({
                key: "excode-badge-icon", w: 22, h: 22, radius: 999, shrink: false,
                align: "center", justify: "center",
                fill: ui.hex(tk.semantic.primary),
            }, [
                ui.icon("sparkles", { key: "ic", size: 13, color: ui.hex(tk.semantic.onPrimary) }),
            ]),
            ui.text("eXCode", {
                key: "label", size: ds.TYPE.SYSTEM, weight: "semibold",
                color: ui.hex(tk.semantic.onPrimaryContainer),
                noWrap: true, lineHeight: ds.TYPE.SYSTEM_LH,
            }),
        ]);
    }
    return ui.row({
        key: "excode-sidebar-skin", h: 28, px: 12, gap: 5, radius: ds.RADIUS.PILL,
        align: "center", justify: "center", shrink: true,
        focusable: true, role: "button", cursor: "pointer", pressScale: 0.94, hoverTransition: 0.14,
        label: help, help: help, helpSide: "bottom",
        fill: ui.hex(glass ? tk.semantic.surfaceContainerHigh : tk.semantic.secondaryContainer),
        border: ui.hex(glass ? tk.primitives.rim : tk.primitives.outline),
        borderWidth: glass ? 1 : (tk.component.card.borderWidth || 0),
        hover: ui.hex(tk.semantic.hover),
        onPress: () => {
            if (typeof deps.openSettings === "function") deps.openSettings();
            else if (typeof deps.openSkinMenu === "function") deps.openSkinMenu();
            return false;
        },
    }, [
        ui.text("✦ eXCode", {
            key: "label", size: ds.TYPE.SYSTEM, weight: "semibold",
            color: ui.hex(glass ? tk.semantic.onSurface : tk.semantic.onSecondaryContainer),
            noWrap: true, lineHeight: ds.TYPE.SYSTEM_LH,
        }),
    ]);
}

function renderSkinMenu(ui, ctx, view, s, deps) {
    if (!ui) return null;
    deps = deps || {};
    LAST_SNAPSHOT = s;
    const dark = !view || view.dark !== false;
    const tk = ds.resolve(s, dark, ctx);
    const activeSkin = activeSkinFor(s, ctx);
    const skinId = activeSkin.id;
    const glass = tk.isGlass;
    const clear = ui.hex(ds.TRANSPARENT);
    const rim = ui.hex(tk.primitives.rim);
    const labelColor = ui.hex(tk.semantic.onSurfaceVariant);
    const track = (key, children, bordered) => ui.row({
        key: key, w: "full", gap: ds.SPACE.XS / 2, align: "center", shrink: true,
        pad: ds.SPACE.XS / 2, radius: ds.RADIUS.PILL,
        fill: ui.hex(tk.semantic.surfaceContainerHigh),
        border: rim, borderWidth: bordered && glass ? 1 : 0,
    }, children);
    const segment = (key, label, active, onPress, primary, title, matchedGroup) => {
        const props = {
            key: key, direction: "row", surface: primary ? "accent-pill" : (active ? "pill-active" : "pill"),
            grow: 1, align: "center", justify: "center",
            px: ds.SPACE.S, py: 5, radius: ds.RADIUS.PILL,
            focusable: true, role: "button", cursor: "pointer", selected: active, hoverTransition: 0.14,
            label: title || label, pressScale: 0.94,
            onPress: onPress,
            fill: active ? ui.hex(primary ? tk.semantic.primaryContainer : tk.semantic.secondaryContainer) : clear,
            border: rim, borderWidth: active && glass ? 1 : 0,
            hover: ui.hex(tk.semantic.hover),
        };
        if (matchedGroup && active) props.matched = matchedGroup;
        return ui.frame(props, [
            ui.text(label, {
                key: "t", size: ds.TYPE.SYSTEM, weight: active ? "semibold" : "medium",
                color: ui.hex(active ? (primary ? tk.semantic.onPrimaryContainer : tk.semantic.onSecondaryContainer) : tk.semantic.onSurfaceVariant),
                noWrap: true, lineHeight: ds.TYPE.SYSTEM_LH,
            }),
        ]);
    };

    const applySkin = (skin) => {
        if (typeof deps.update === "function") {
            deps.update({
                skin: skin.id,
                radiusScale: 1.0,
                activeTheme: skin.theme,
                wallpaperColor: skin.id === "material-you" ? Boolean(s.wallpaperColor) : false,
            });
        }
        return false;
    };
    const segmentLabel = (skin) => skin.id === "original" ? "Original" : skin.id === "material-you" ? "M3" : "Liquid Glass";
    const scheme = currentScheme(ctx, dark);
    const themeBtn = (mode, label) => segment("menu-scheme-" + mode, label, scheme === mode, () => {
        setScheme(ctx, mode);
        if (typeof deps.redraw === "function") deps.redraw();
        return false;
    }, true, label, null);

    return ui.col({ key: "excode-skin-menu", w: "full", gap: ds.SPACE.S, shrink: true }, [
        ui.text(t(ctx, "description", "Настройка eXCode", "eXCode Settings"), {
            key: "menu-label", size: ds.TYPE.META, weight: "medium", color: labelColor, noWrap: true,
        }),
        track("excode-skin-segmented", SKINS.map((skin) => segment(
            "menu-skin-" + skin.id, segmentLabel(skin), skinId === skin.id, () => applySkin(skin), false, skin.name, "excode-menu-skin",
        )), true),
        track("excode-theme-segmented", [
            themeBtn("system", t(ctx, "scheme.systemShort", "Авто", "Auto")),
            themeBtn("dark", t(ctx, "scheme.dark", "Тёмная", "Dark")),
            themeBtn("light", t(ctx, "scheme.light", "Светлая", "Light")),
        ], true),
        ui.row({
            key: "excode-open-all-settings", w: "full", px: ds.SPACE.M, py: ds.SPACE.S, gap: ds.SPACE.S,
            align: "center", radius: ds.RADIUS.ROW, fill: clear, hover: ui.hex(tk.semantic.hover),
            focusable: true, role: "button", cursor: "pointer", pressScale: 0.96, hoverTransition: 0.14,
            onPress: () => { if (typeof deps.openSettings === "function") deps.openSettings(); return false; },
        }, [
            ui.text(t(ctx, "menu.allSettings", "Настройка eXCode…", "eXCode Settings…"), {
                key: "t", size: ds.TYPE.CONTROL, weight: "medium",
                color: ui.hex(tk.semantic.onSurface), grow: 1, noWrap: true, truncate: true, lineHeight: ds.TYPE.CONTROL_LH,
            }),
            ui.icon("chevron-right", { key: "ic", size: 14, color: ui.hex(tk.semantic.onSurfaceVariant) }),
        ]),
    ]);
}

const QUICK_ACTIONS = [
    {
        id: "explain", icon: "book-open",
        ru: "Объяснить код", en: "Explain code",
        promptRu: "Объясни, как устроен этот проект и его основные модули.",
        promptEn: "Explain how this project is structured and what its main modules do.",
    },
    {
        id: "bug", icon: "magnifying-glass",
        ru: "Найти баги", en: "Find bugs",
        promptRu: "Проверь код на потенциальные баги, гонки и краевые случаи.",
        promptEn: "Check the code for potential bugs, race conditions, and edge cases.",
    },
    {
        id: "refactor", icon: "pencil-line",
        ru: "Рефакторинг", en: "Refactor",
        promptRu: "Предложи аккуратный рефакторинг с минимальными правками и сохранением поведения.",
        promptEn: "Suggest a clean, minimal refactor that preserves existing behavior.",
    },
    {
        id: "tests", icon: "checklist",
        ru: "Написать тесты", en: "Write tests",
        promptRu: "Напиши тесты для ключевых сценариев и краевых случаев.",
        promptEn: "Write tests for the key scenarios and edge cases.",
    },
];

function renderQuickActions(ui, ctx, view, s, deps) {
    if (!ui) return null;
    deps = deps || {};
    const dark = !view || view.dark !== false;
    const tk = ds.resolve(s, dark, ctx);
    const ru = isRu(ctx);
    const isM3 = common.skinId(s, ctx) === "material-you";
    const isGlass = common.skinId(s, ctx) === "liquid-glass";
    return ui.row({
        key: "excode-quick-actions", w: "full", wrap: true, gap: ds.SPACE.S,
        justify: "center", align: "center", mt: ds.SPACE.M,
    }, QUICK_ACTIONS.map((a, idx) => {
        const label = ru ? a.ru : a.en;
        const prompt = ru ? a.promptRu : a.promptEn;
        const chipRadius = isM3 ? 14 : (isGlass ? 999 : ds.RADIUS.CARD);
        const chipBg = isM3
            ? tk.semantic.surfaceContainerHigh
            : (isGlass ? (dark ? "#ffffff16" : "#ffffff94") : tk.component.card.bg);
        const chipBorder = isGlass
            ? (dark ? "#ffffff2e" : "#0f172a1c")
            : (isM3 ? tk.primitives.outlineVariant : tk.component.card.border);
        const chipBorderW = isGlass ? 1 : (isM3 ? 1 : tk.component.card.borderWidth);
        const m3BadgeColors = isM3 ? [
            [tk.semantic.primaryContainer, tk.semantic.onPrimaryContainer],
            [tk.semantic.tertiaryContainer, tk.semantic.onTertiaryContainer],
            [tk.semantic.secondaryContainer, tk.semantic.onSecondaryContainer],
            [tk.semantic.primaryContainer, tk.semantic.onPrimaryContainer],
        ][idx % 4] : null;
        const iconNode = isM3
            ? ui.row({
                key: "ic-badge", w: 24, h: 24, radius: 9, shrink: false,
                align: "center", justify: "center",
                fill: ui.hex(m3BadgeColors[0]),
            }, [
                ui.icon(a.icon, { key: "ic", size: 13, color: ui.hex(m3BadgeColors[1]) }),
            ])
            : ui.icon(a.icon, { key: "ic", size: 14, color: ui.hex(tk.semantic.onSurfaceVariant) });
        return ui.frame({
            key: "quick-action-" + a.id, direction: "row", surface: "card",
            h: isM3 ? 38 : 36, pl: isM3 ? 8 : 12, pr: 14, py: 6, gap: 8, radius: chipRadius,
            align: "center", justify: "center", shrink: true,
            focusable: true, role: "button", cursor: "pointer", pressScale: 0.94, hoverTransition: 0.14,
            fill: ui.hex(chipBg),
            border: ui.hex(chipBorder),
            borderWidth: chipBorderW,
            hover: ui.hex(tk.semantic.hover),
            onPress: () => {
                if (typeof deps.setPrompt === "function") deps.setPrompt(prompt);
                return false;
            },
        }, [
            iconNode,
            ui.text(label, {
                key: "t", size: ds.TYPE.CONTROL, weight: "medium",
                color: ui.hex(tk.semantic.onSurface),
                noWrap: true, lineHeight: ds.TYPE.CONTROL_LH,
            }),
        ]);
    }));
}

module.exports = { renderPanel, renderSkinMenu, renderSidebar, renderQuickActions, SKINS, FONTS, COLOR_FIELDS };
