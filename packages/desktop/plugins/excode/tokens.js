// eXCode 3-layer design tokens: primitives -> semantic -> component.
// CommonJS only (Psychoscript plugin sandbox). No raw hex in components.
"use strict";

const common = require("./common.js");
const m3 = require("./m3.js");

const TRANSPARENT = "#00000000";

const RADIUS = {
    PANEL: 20, // sidebar, modals, dialogs, popovers, main frame
    CARD: 14,  // cards, composer box, message bubbles
    ROW: 12,   // list/menu rows inside 20 pt panels with ~8 pt padding (outer = inner + pad)
    SMALL: 12, // small inline elements, badges, grouped bubble corners
    PILL: 999, // full capsule for buttons, tabs, pills, chips
};

const SPACE = {
    XS: 4,
    S: 8,
    M: 12,
    L: 16,
    XL: 24,
    XXL: 32,
};

const TYPE = {
    SYSTEM: 12,
    SYSTEM_LH: 16,
    META: 11,
    META_LH: 15,
    BODY: 15,
    BODY_LH: 23.25, // 1.55 line height
    CONTROL: 13,
    CONTROL_LH: 18,
    TITLE: 14,
    TITLE_LH: 20,
};

/**
 * Resolves the 3-layer token tree for the active skin and color scheme.
 * All values derive from `common.surfaceTokens` so components never hardcode hex.
 */
function resolve(snapshot, dark, ctx) {
    const st = common.surfaceTokens(snapshot, dark, ctx);
    const skin = common.skinId(snapshot, ctx);
    const isGlass = skin === "liquid-glass";
    const isM3 = skin === "material-you";

    const m3Scheme = isM3 ? m3.scheme((snapshot && snapshot.m3Seed) || "#6750A4", !!dark) : null;

    const primitives = {
        surfaceBase: st.bgBase || st.well,
        surfaceLow: st.bgDeep || st.well,
        surfaceMid: st.layer1 || st.cardBg,
        surfaceHigh: st.layer2 || st.tileBg,
        surfaceHighest: st.layer3 || st.chipBg,
        ink: st.text,
        inkMuted: st.muted,
        inkFaint: st.subtle || st.muted,
        primary: st.accent,
        primaryContainer: st.accentContainer,
        onPrimaryContainer: st.onAccentContainer,
        secondaryContainer: st.headerPill,
        onSecondaryContainer: st.activeText,
        tertiaryContainer: (m3Scheme && m3Scheme.tertiaryContainer) || st.accentContainer,
        onTertiaryContainer: (m3Scheme && m3Scheme.onTertiaryContainer) || st.onAccentContainer,
        rim: st.crystalRim || TRANSPARENT,
        outline: isGlass ? (st.crystalRim || TRANSPARENT) : (isM3 ? TRANSPARENT : st.cardBorder),
        outlineVariant: (m3Scheme && m3Scheme.outlineVariant) || st.cardBorder || TRANSPARENT,
        transparent: TRANSPARENT,
    };

    const semantic = {
        surface: primitives.surfaceBase,
        surfaceContainerLow: primitives.surfaceLow,
        surfaceContainer: primitives.surfaceMid,
        surfaceContainerHigh: primitives.surfaceHigh,
        surfaceContainerHighest: primitives.surfaceHighest,
        onSurface: primitives.ink,
        onSurfaceVariant: primitives.inkMuted,
        onSurfaceFaint: primitives.inkFaint,
        primary: primitives.primary,
        onPrimary: st.activeText,
        primaryContainer: primitives.primaryContainer,
        onPrimaryContainer: primitives.onPrimaryContainer,
        secondaryContainer: primitives.secondaryContainer,
        onSecondaryContainer: primitives.onSecondaryContainer,
        tertiaryContainer: primitives.tertiaryContainer,
        onTertiaryContainer: primitives.onTertiaryContainer,
        outlineVariant: primitives.outlineVariant,
        hover: st.hover,
        pressed: st.pressed,
        transparent: TRANSPARENT,
    };

    const component = {
        window: { bg: semantic.surface },
        sidebar: { bg: semantic.surfaceContainerLow, border: isM3 ? TRANSPARENT : semantic.outlineVariant, radius: RADIUS.PANEL },
        composer: { bg: semantic.surfaceContainerHigh, border: isM3 ? TRANSPARENT : semantic.outlineVariant, radius: RADIUS.CARD },
        card: { bg: semantic.surfaceContainerHigh, border: isM3 ? TRANSPARENT : semantic.outlineVariant, borderWidth: isM3 ? 0 : (st.cardBorderWidth || 0), radius: RADIUS.CARD },
        popover: { bg: isM3 ? semantic.surfaceContainerHighest : st.popoverBg, border: isM3 ? TRANSPARENT : st.popoverBorder, radius: RADIUS.PANEL },
        row: { radius: RADIUS.ROW, hover: semantic.hover },
        chip: {
            bg: isGlass ? st.chipBg : semantic.surfaceContainer,
            border: isGlass ? primitives.rim : (isM3 ? TRANSPARENT : semantic.outlineVariant),
            borderWidth: isGlass ? 1 : (isM3 ? 0 : 1),
            radius: RADIUS.PILL,
        },
        bubble: { bg: semantic.surfaceContainerHigh, radius: RADIUS.CARD },
    };

    return {
        skin: skin,
        dark: !!dark,
        isGlass: isGlass,
        isM3: isM3,
        primitives: primitives,
        semantic: semantic,
        component: component,
        surface: st,
    };
}

module.exports = {
    TRANSPARENT: TRANSPARENT,
    RADIUS: RADIUS,
    SPACE: SPACE,
    TYPE: TYPE,
    resolve: resolve,
};
