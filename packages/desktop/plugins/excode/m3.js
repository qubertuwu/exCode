"use strict";

/*
 * eXCode — Material You (Material Design 3) palette engine.
 *
 * Dependency-free, deterministic OKLab/OKLCh implementation of the TonalSpot
 * scheme described in `docs/excode` guidance (material_you_guide.md §5).
 *
 * Public API:
 *   scheme(seedHex, isDark)                 -> { role: "#RRGGBB", ... }
 *   contrast(a, b)                          -> WCAG ratio (2 decimals)
 *   tone(hue, chromaHCT, toneLevel)         -> "#RRGGBB"
 *   hexToOklab(hex)                         -> { L, a, b }
 *   buildM3ThemeSpec(id, name, seedHex)     -> ThemeSpec (contract 1.22)
 *   buildCustomThemeSpec({ accent, bg, text, border, mode }) -> ThemeSpec
 *   M3_PRESET_SEEDS                         -> [{ id, name, seed }]
 */

const DEFAULT_SEED = "#6750A4";
const HCT2OKLCH = 1 / 380;

const clamp = (v, lo, hi) => (v < lo ? lo : v > hi ? hi : v);

const H = (hex) => String(hex).toUpperCase();

/* ------------------------------------------------------------------ */
/* colour space primitives                                             */
/* ------------------------------------------------------------------ */

function toLin(c) {
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
}

function toSrgb(l) {
  return l <= 0.0031308 ? 12.92 * l : 1.055 * Math.pow(l, 1 / 2.4) - 0.055;
}

function hex2rgb(hex) {
  let h = String(hex == null ? "" : hex).trim().replace(/^#/, "");
  if (h.length === 3) h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
  if (!/^[0-9a-fA-F]{6}$/.test(h)) return null;
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16)
  ];
}

function rgb2hex(r, g, b) {
  const part = (v) => {
    const n = Math.round(clamp(v, 0, 255));
    return (n < 16 ? "0" : "") + n.toString(16).toUpperCase();
  };
  return "#" + part(r) + part(g) + part(b);
}

function rgb2oklab(r, g, b) {
  const R = toLin(r / 255);
  const G = toLin(g / 255);
  const B = toLin(b / 255);
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  return {
    L: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s
  };
}

function oklab2lin(L, a, b) {
  const l = Math.pow(L + 0.3963377774 * a + 0.2158037573 * b, 3);
  const m = Math.pow(L - 0.1055613458 * a - 0.0638541728 * b, 3);
  const s = Math.pow(L - 0.0894841775 * a - 1.291485548 * b, 3);
  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s
  ];
}

function inGamut(rgb) {
  return rgb[0] >= -0.0006 && rgb[0] <= 1.0006 &&
    rgb[1] >= -0.0006 && rgb[1] <= 1.0006 &&
    rgb[2] >= -0.0006 && rgb[2] <= 1.0006;
}

function lin2hex(rgb) {
  return rgb2hex(
    toSrgb(clamp(rgb[0], 0, 1)) * 255,
    toSrgb(clamp(rgb[1], 0, 1)) * 255,
    toSrgb(clamp(rgb[2], 0, 1)) * 255
  );
}

/* HCT tone -> OKLab lightness */
function tone2L(t) {
  const tt = clamp(t, 0, 100);
  return Math.cbrt(tt <= 8 ? tt / 903.2963 : Math.pow((tt + 16) / 116, 3));
}

/**
 * Build a colour at HCT-ish hue/chroma and a perceptual tone level.
 * Chroma is compressed (binary search) until the sRGB gamut is reached.
 */
function tone(hue, chromaHCT, toneLevel) {
  const L = tone2L(toneLevel);
  const C = Math.max(0, Number(chromaHCT) || 0) * HCT2OKLCH;
  const rad = (Number(hue) || 0) * Math.PI / 180;
  const ca = Math.cos(rad);
  const sa = Math.sin(rad);
  let c = C;
  if (C > 0 && !inGamut(oklab2lin(L, ca * C, sa * C))) {
    let lo = 0;
    let hi = C;
    for (let i = 0; i < 18; i++) {
      const mid = (lo + hi) / 2;
      if (inGamut(oklab2lin(L, ca * mid, sa * mid))) lo = mid;
      else hi = mid;
    }
    c = lo;
  }
  return lin2hex(oklab2lin(L, ca * c, sa * c));
}

function hexToOklab(hex) {
  const rgb = hex2rgb(hex);
  if (!rgb) return null;
  return rgb2oklab(rgb[0], rgb[1], rgb[2]);
}

/* ------------------------------------------------------------------ */
/* tonal palettes                                                      */
/* ------------------------------------------------------------------ */

function seedInfo(hex) {
  const lab = hexToOklab(hex) || { L: 0.5, a: 0, b: 0 };
  const chroma = Math.hypot(lab.a, lab.b);
  let hue = Math.atan2(lab.b, lab.a) * 180 / Math.PI;
  if (hue < 0) hue += 360;
  // Achromatic seeds collapse to the M3 "default" purple hue.
  if (chroma < 0.008) hue = 293.7;
  return { h: hue, c: chroma * 380 };
}

function palettes(hex) {
  const s = seedInfo(hex);
  return {
    primary: { h: s.h, c: Math.max(36, s.c) },
    secondary: { h: s.h, c: 16 },
    tertiary: { h: (s.h + 60) % 360, c: 24 },
    neutral: { h: s.h, c: 6 },
    nv: { h: s.h, c: 8 },
    error: { h: 27, c: 84 }
  };
}

/* [palette, lightTone, darkTone] or [lightTone, darkTone] (primary) */
const ROLES = {
  primary: ["primary", 40, 80],
  onPrimary: ["primary", 100, 20],
  primaryContainer: ["primary", 90, 30],
  onPrimaryContainer: ["primary", 10, 90],
  secondary: ["secondary", 40, 80],
  onSecondary: ["secondary", 100, 20],
  secondaryContainer: ["secondary", 90, 30],
  onSecondaryContainer: ["secondary", 10, 90],
  tertiary: ["tertiary", 40, 80],
  onTertiary: ["tertiary", 100, 20],
  tertiaryContainer: ["tertiary", 90, 30],
  onTertiaryContainer: ["tertiary", 10, 90],
  error: ["error", 40, 80],
  onError: ["error", 100, 20],
  errorContainer: ["error", 90, 30],
  onErrorContainer: ["error", 10, 90],
  surface: ["neutral", 98, 6],
  onSurface: ["neutral", 10, 90],
  onSurfaceVariant: ["nv", 30, 80],
  outline: ["nv", 50, 60],
  outlineVariant: ["nv", 80, 30],
  surfaceDim: ["neutral", 87, 6],
  surfaceBright: ["neutral", 98, 24],
  surfaceContainerLowest: ["neutral", 100, 4],
  surfaceContainerLow: ["neutral", 96, 10],
  surfaceContainer: ["neutral", 94, 12],
  surfaceContainerHigh: ["neutral", 92, 17],
  surfaceContainerHighest: ["neutral", 90, 22],
  inverseSurface: ["neutral", 20, 90],
  inverseOnSurface: ["neutral", 95, 20],
  inversePrimary: ["primary", 80, 40],
  scrim: ["neutral", 0, 0],
  shadow: ["neutral", 0, 0],
  primaryFixed: [90, 90],
  primaryFixedDim: [80, 80],
  onPrimaryFixed: [10, 10],
  onPrimaryFixedVariant: [30, 30],
  secondaryFixed: [90, 90],
  secondaryFixedDim: [80, 80],
  onSecondaryFixed: [10, 10],
  onSecondaryFixedVariant: [30, 30],
  tertiaryFixed: [90, 90],
  tertiaryFixedDim: [80, 80],
  onTertiaryFixed: [10, 10],
  onTertiaryFixedVariant: [30, 30]
};

function roleColor(pal, spec, dark) {
  if (spec.length === 2) {
    return tone(pal.primary.h, pal.primary.c, spec[dark ? 1 : 0]);
  }
  const p = pal[spec[0]];
  return tone(p.h, p.c, spec[dark ? 2 : 1]);
}

/** Full M3 role map for a seed colour. */
function scheme(seedHex, isDark) {
  const pal = palettes(seedHex);
  const dark = !!isDark;
  const out = {};
  for (const key in ROLES) {
    if (Object.prototype.hasOwnProperty.call(ROLES, key)) {
      out[key] = roleColor(pal, ROLES[key], dark);
    }
  }
  return out;
}

/* ------------------------------------------------------------------ */
/* contrast                                                            */
/* ------------------------------------------------------------------ */

function relLum(hex) {
  const rgb = hex2rgb(hex);
  if (!rgb) return 0;
  return 0.2126 * toLin(rgb[0] / 255) +
    0.7152 * toLin(rgb[1] / 255) +
    0.0722 * toLin(rgb[2] / 255);
}

/** WCAG 2.x contrast ratio, rounded to two decimals. */
function contrast(a, b) {
  const la = relLum(a);
  const lb = relLum(b);
  const hi = Math.max(la, lb);
  const lo = Math.min(la, lb);
  return Math.round(((hi + 0.05) / (lo + 0.05)) * 100) / 100;
}

/** Keep `fg` only when it is a real colour with enough contrast. */
function pick(fg, bg, min, fallback) {
  if (!fg || !hex2rgb(fg)) return fallback;
  return contrast(fg, bg) >= min ? H(fg) : fallback;
}

/* ------------------------------------------------------------------ */
/* ThemeSpec builders (contract 1.22)                                  */
/* ------------------------------------------------------------------ */

const MIN_TEXT = 4.5;

function hueDistance(a, b) {
  const d = Math.abs(a - b) % 360;
  return d > 180 ? 360 - d : d;
}

/** Move a status hue away from the accent hue (better-colors rule: >=15deg). */
function awayFrom(hue, accentHue, separation) {
  const sep = separation || 18;
  return hueDistance(hue, accentHue) < sep ? (hue + sep + 6) % 360 : hue;
}

/**
 * Build one ThemeVariant from an M3 seed plus optional user overrides.
 * Every text-ish token is measured against the effective background, so a
 * user supplied colour that fails AA falls back to the M3 role.
 */
function buildVariant(seedHex, dark, opts) {
  const o = opts || {};
  const seed = hex2rgb(o.accent) ? o.accent : seedHex;
  const pal = palettes(seed);
  const s = scheme(seed, dark);

  const pH = pal.primary.h;
  const pC = pal.primary.c;
  const nH = pal.neutral.h;

  const bg = H(hex2rgb(o.bg) ? o.bg : s.surface);
  const text = pick(o.text, bg, MIN_TEXT, s.onSurface);
  const muted = pick(s.onSurfaceVariant, bg, MIN_TEXT, text);
  const faint = pick(tone(nH, 8, dark ? 66 : 44), bg, MIN_TEXT, muted);
  const border = H(hex2rgb(o.border) ? o.border : s.outlineVariant);

  const accent = s.primary;
  const accentHover = tone(pH, pC, dark ? 90 : 30);

  const hS = awayFrom(150, pH);
  const hW = awayFrom(75, pH);
  const hI = awayFrom(232, pH);
  const success = tone(hS, 46, dark ? 80 : 38);
  const warning = tone(hW, 60, dark ? 82 : 36);
  const info = tone(hI, 44, dark ? 80 : 40);

  const layer0 = dark ? s.surfaceContainerLowest : s.surface;
  const layer1 = dark ? s.surfaceContainerLow : s.surfaceContainerLow;
  const layer2 = s.surfaceContainer;
  const layer3 = s.surfaceContainerHigh;
  const layer4 = s.surfaceContainerHighest;

  const seeds = {
    neutral: s.surface,
    primary: accent,
    success: success,
    warning: warning,
    error: s.error,
    info: info,
    interactive: accent,
    diffAdd: success,
    diffDelete: s.error
  };

  const overrides = {
    "background-base": bg,
    "background-weak": layer1,
    "background-strong": layer2,
    "background-stronger": layer3,
    "surface-base": bg,
    "surface-weak": layer1,
    "surface-raised-base": layer1,
    "surface-raised-stronger-non-alpha": layer3,
    "surface-raised-base-hover": layer2,
    "surface-base-hover": layer1,
    "surface-base-active": layer2,
    "surface-inset-base": layer4,
    "surface-inset-base-hover": layer4,
    "text-stronger": text,
    "text-strong": text,
    "text-base": text,
    "text-weak": muted,
    "text-weaker": faint,
    "icon-base": muted,
    "icon-strong-base": text,
    "icon-weak-base": faint,
    "icon-interactive-base": accent,
    "icon-warning-base": warning,
    "border-base": border,
    "border-weak-base": border,
    "border-strong": s.outline,
    "input-text-base": text,
    "input-placeholder": muted,
    "syntax-comment": faint,
    "syntax-string": success,
    "syntax-keyword": accent,
    "syntax-primitive": warning,
    "syntax-property": text,
    "syntax-type": s.tertiary,
    "syntax-constant": warning,
    "syntax-punctuation": muted,
    "syntax-operator": muted,
    "syntax-regexp": s.tertiary,
    "syntax-info": info,
    "syntax-variable": text,
    "syntax-diff-add": success,
    "syntax-diff-delete": s.error
  };

  const v2Overrides = {
    "v2-background-bg-base": bg,
    "v2-background-bg-deep": layer0,
    "v2-background-bg-layer-01": layer1,
    "v2-background-bg-layer-02": layer2,
    "v2-background-bg-layer-03": layer3,
    "v2-background-bg-layer-04": layer4,
    "v2-background-bg-accent": accent,
    "v2-background-bg-contrast": accent,
    "v2-background-bg-icon-button-contrast": accent,
    "v2-background-bg-button-neutral": layer2,
    "v2-background-bg-code-path": layer1,
    "v2-background-bg-inverse": s.inverseSurface,
    "v2-text-text-base": text,
    "v2-text-text-muted": muted,
    "v2-text-text-faint": faint,
    "v2-text-text-accent": accent,
    "v2-text-text-accent-hover": accentHover,
    "v2-text-text-inverse": s.inverseOnSurface,
    "v2-text-text-contrast": s.onPrimary,
    "v2-text-text-code-accent": accent,
    "v2-text-text-code-path": accent,
    "v2-icon-icon-base": text,
    "v2-icon-icon-muted": muted,
    "v2-icon-icon-faint": faint,
    "v2-icon-icon-accent": accent,
    "v2-icon-icon-accent-hover": accentHover,
    "v2-icon-icon-contrast": s.onPrimary,
    "v2-icon-icon-inverse": s.inverseOnSurface,
    "v2-border-border-base": border,
    "v2-border-border-muted": border,
    "v2-border-border-strong": s.outline,
    "v2-border-border-focus": accent,
    "v2-border-border-inverse": s.outline
  };

  return { seeds: seeds, overrides: overrides, v2Overrides: v2Overrides };
}

/**
 * Material You theme from a single seed colour (seed == desired primary).
 */
function buildM3ThemeSpec(id, name, seedHex) {
  const seed = hex2rgb(seedHex) ? seedHex : DEFAULT_SEED;
  return {
    id: id || "excode-material-you",
    name: name || "eXCode · Material You",
    light: buildVariant(seed, false, {}),
    dark: buildVariant(seed, true, {})
  };
}

/**
 * Theme constructor output: user picks accent / background / text / border.
 * Colours that would break AA are replaced by the measured M3 role, so the
 * resulting theme is always readable in both variants.
 */
function buildCustomThemeSpec(custom) {
  const c = custom || {};
  const accent = hex2rgb(c.accent) ? c.accent : DEFAULT_SEED;
  const bg = hex2rgb(c.bg) ? c.bg : null;
  const bgLum = bg ? relLum(bg) : null;

  const lightOpts = { accent: accent, text: c.text, border: c.border };
  const darkOpts = { accent: accent, text: c.text, border: c.border };

  if (bg) {
    const prefersDark = c.mode === "dark" || (c.mode !== "light" && bgLum < 0.22);
    if (prefersDark) darkOpts.bg = bg;
    else lightOpts.bg = bg;
  }

  return {
    id: "excode-custom",
    name: "eXCode Custom",
    light: buildVariant(accent, false, lightOpts),
    dark: buildVariant(accent, true, darkOpts)
  };
}

const M3_PRESET_SEEDS = [
  { id: "violet", name: "Violet", seed: "#6750A4" },
  { id: "indigo", name: "Indigo", seed: "#4F5B92" },
  { id: "blue", name: "Blue", seed: "#0B57D0" },
  { id: "teal", name: "Teal", seed: "#00696E" },
  { id: "green", name: "Green", seed: "#386A20" },
  { id: "olive", name: "Olive", seed: "#5C6B21" },
  { id: "amber", name: "Amber", seed: "#8B5000" },
  { id: "rose", name: "Rose", seed: "#8E4585" },
  { id: "crimson", name: "Crimson", seed: "#B3261E" },
  { id: "slate", name: "Slate", seed: "#5A5D72" }
];

module.exports = {
  scheme: scheme,
  contrast: contrast,
  tone: tone,
  hexToOklab: hexToOklab,
  buildM3ThemeSpec: buildM3ThemeSpec,
  buildCustomThemeSpec: buildCustomThemeSpec,
  M3_PRESET_SEEDS: M3_PRESET_SEEDS
};
