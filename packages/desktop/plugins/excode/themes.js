"use strict";

/*
 * eXCode — theme registry.
 *
 * Single source of truth for every theme the module contributes through
 * `ctx.AddTheme(spec)` (contract 1.22). Palettes come from the real OllieCode
 * kit (25 palettes), the Claude Studio spec (obsidian / claude) and a handful
 * of curated eXCode palettes. Skins (Material You / Liquid Glass / Custom) are
 * generated on demand so a seed or constructor change re-registers cleanly.
 *
 * Public API:
 *   EXCODE_THEMES                       -> [{ id, name, group, spec }]
 *   getThemeCatalog(seedHex, custom)    -> fresh catalog (skins regenerated)
 *   registerAllThemes(ctx, stateVal)    -> Contribution[]
 *   buildSkinThemeId(skin)              -> theme id
 *   THEME_GROUPS                        -> group order
 */

const m3 = require("./m3.js");

const DEFAULT_SEED = "#6750A4";

const THEME_GROUPS = ["OllieCode", "AI IDEs", "Vibrant", "Skins", "Custom"];

function isHex(v) {
  return typeof v === "string" && /^#[0-9a-fA-F]{6}$/.test(v);
}

/* ------------------------------------------------------------------ */
/* variant builder                                                     */
/* ------------------------------------------------------------------ */

/**
 * Build a ThemeVariant from a flat palette description.
 * `accent` is the brand colour, `accentFill` what sits behind on-accent text
 * and `accentText` the readable variant used for accent-coloured text/icons.
 */
function variant(p) {
  const accent = p.accent;
  const fill = p.accentFill || accent;
  const accentText = p.accentText || accent;
  const hover = p.accentHover || accent;
  const onAccent = p.onAccent || "#111218";
  const info = p.info || accent;

  return {
    palette: {
      neutral: p.bg,
      ink: p.text,
      primary: fill,
      accent: accent,
      interactive: fill,
      success: p.success,
      warning: p.warn,
      error: p.danger,
      info: info
    },
    overrides: {
      "background-base": p.bg,
      "background-weak": p.subtle,
      "background-strong": p.l1,
      "background-stronger": p.l2,
      "surface-base": p.bg,
      "surface-weak": p.subtle,
      "surface-raised-base": p.l1,
      "surface-raised-stronger-non-alpha": p.l2,
      "surface-raised-base-hover": p.l2,
      "surface-base-hover": p.l1,
      "surface-base-active": p.l2,
      "surface-inset-base": p.l3,
      "surface-inset-base-hover": p.l3,
      "text-stronger": p.text,
      "text-strong": p.text,
      "text-base": p.text,
      "text-weak": p.muted,
      "text-weaker": p.faint,
      "icon-base": p.muted,
      "icon-strong-base": p.text,
      "icon-weak-base": p.faint,
      "icon-interactive-base": accentText,
      "icon-warning-base": p.warn,
      "border-base": p.border,
      "border-weak-base": p.border,
      "border-strong": p.borderStrong,
      "input-text-base": p.text,
      "input-placeholder": p.muted,
      "syntax-comment": p.faint,
      "syntax-string": p.success,
      "syntax-keyword": accentText,
      "syntax-primitive": p.warn,
      "syntax-property": p.text,
      "syntax-type": accentText,
      "syntax-constant": p.warn,
      "syntax-punctuation": p.muted,
      "syntax-operator": p.muted,
      "syntax-regexp": accentText,
      "syntax-info": info,
      "syntax-variable": p.text,
      "syntax-diff-add": p.success,
      "syntax-diff-delete": p.danger
    },
    v2Overrides: {
      "v2-background-bg-base": p.bg,
      "v2-background-bg-deep": p.subtle,
      "v2-background-bg-layer-01": p.l1,
      "v2-background-bg-layer-02": p.l2,
      "v2-background-bg-layer-03": p.l3,
      "v2-background-bg-layer-04": p.l3,
      "v2-background-bg-accent": fill,
      "v2-background-bg-contrast": fill,
      "v2-background-bg-icon-button-contrast": fill,
      "v2-background-bg-button-neutral": p.l1,
      "v2-background-bg-code-path": p.l1,
      "v2-text-text-base": p.text,
      "v2-text-text-muted": p.muted,
      "v2-text-text-faint": p.faint,
      "v2-text-text-accent": accentText,
      "v2-text-text-accent-hover": hover,
      "v2-text-text-contrast": onAccent,
      "v2-text-text-code-accent": accentText,
      "v2-text-text-code-path": accentText,
      "v2-icon-icon-base": p.text,
      "v2-icon-icon-muted": p.muted,
      "v2-icon-icon-faint": p.faint,
      "v2-icon-icon-accent": accentText,
      "v2-icon-icon-accent-hover": hover,
      "v2-icon-icon-contrast": onAccent,
      "v2-border-border-base": p.border,
      "v2-border-border-muted": p.border,
      "v2-border-border-strong": p.borderStrong,
      "v2-border-border-focus": fill
    }
  };
}

function makeSpec(id, name, light, dark) {
  return {
    id: id,
    name: name,
    light: variant(light),
    dark: variant(dark || light)
  };
}

/* ------------------------------------------------------------------ */
/* OllieCode kit — 25 real palettes                                    */
/* ------------------------------------------------------------------ */

/* id, label, bg, subtle, l1, l2, l3, accent, accentHover, onAccent,
 * text, muted, faint, border, borderStrong, danger, warn, success */
const OLLIE_ROWS = [
  ["aurora", "Aurora", "#10101c", "#161622", "#1b1b26", "#22222d", "#2a2a35", "#b6a4ff", "#bfafff", "#111218", "#f1f2f6", "#bbbcc2", "#a9aab0", "#34343e", "#585860", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["graphite", "Graphite", "#141517", "#1a1b1d", "#1f2021", "#262728", "#2e2f31", "#d4d6dc", "#d9dbe0", "#111218", "#f1f2f6", "#bcbdc0", "#aaabaf", "#37383a", "#5b5b5d", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["ink", "Ink", "#000000", "#060606", "#0b0b0b", "#131313", "#1c1c1c", "#ffffff", "#ffffff", "#111218", "#f1f2f6", "#b7b8bb", "#a4a5a7", "#262626", "#4d4d4d", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["lagoon", "Lagoon", "#08191c", "#0e1f22", "#132326", "#1b2a2d", "#233235", "#69dfcf", "#7be3d5", "#111218", "#f1f2f6", "#b9bec2", "#a6adb0", "#2d3c3e", "#525e60", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["ember", "Ember", "#1b1310", "#211916", "#251e1b", "#2c2522", "#342d2a", "#ffb182", "#ffba91", "#111218", "#f1f2f6", "#bebcbf", "#adabac", "#3d3634", "#5f5a58", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["neon", "Neon", "#170e1e", "#1d1424", "#211928", "#28202f", "#312937", "#f6a2e1", "#f7ade5", "#111218", "#f1f2f6", "#bdbbc2", "#aba9b1", "#3a3240", "#5d5662", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["frost", "Frost", "#101a28", "#16202d", "#1b2432", "#222b38", "#2a3340", "#91d8fa", "#9eddfb", "#111218", "#f1f2f6", "#bbbec5", "#a9adb4", "#343c48", "#585f69", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["obsidian", "Obsidian", "#101112", "#161718", "#1b1c1d", "#222324", "#2a2b2c", "#ece5db", "#eee8df", "#111218", "#f1f2f6", "#bbbcbf", "#a9aaad", "#343536", "#585859", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["phosphor", "Phosphor", "#0b160f", "#111c15", "#16201a", "#1d2721", "#263029", "#91e9a3", "#9eecae", "#111218", "#f1f2f6", "#babdbf", "#a7acac", "#303933", "#545c57", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["prism", "Prism", "#141522", "#1a1b28", "#1f202c", "#262733", "#2e2f3a", "#acbaff", "#b6c2ff", "#111218", "#f1f2f6", "#bcbdc3", "#aaabb2", "#373843", "#5b5b64", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["vapor", "Vapor", "#201329", "#26192e", "#2a1e33", "#312539", "#392d41", "#ffb8a0", "#ffc1ab", "#111218", "#f1f2f6", "#bfbcc5", "#aeabb4", "#413649", "#635a69", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["midnight", "Midnight", "#0c1525", "#121b2a", "#17202f", "#1e2735", "#272f3d", "#8fb8ff", "#9cc1ff", "#111218", "#f1f2f6", "#babdc4", "#a8abb3", "#303846", "#555b66", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["forest", "Forest", "#111b16", "#17211c", "#1c2520", "#232c27", "#2b3430", "#b0d998", "#b9dea4", "#111218", "#f1f2f6", "#bbbec0", "#a9adae", "#353d39", "#585f5c", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["espresso", "Espresso", "#211914", "#271f1a", "#2b231f", "#322a26", "#39322e", "#dfbb8b", "#e3c399", "#111218", "#f1f2f6", "#bfbec0", "#aeadae", "#423c37", "#645e5b", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["oxblood", "Oxblood", "#221318", "#28191e", "#2c1e22", "#332529", "#3a2d31", "#f0a7b8", "#f2b2c1", "#111218", "#f1f2f6", "#bfbcc1", "#afabaf", "#43363b", "#645a5d", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["slate", "Slate", "#182026", "#1e262b", "#222a30", "#293136", "#31393e", "#a5d2dd", "#b0d7e1", "#111218", "#f1f2f6", "#bdc0c4", "#acafb3", "#3b4147", "#5d6367", "#ff9bac", "#f1cc83", "#9bddb1"],
  ["paper", "Paper", "#fafafa", "#f5f5f5", "#f0f0f1", "#eaeaeb", "#e2e3e4", "#34343d", "#2e2e36", "#ffffff", "#242530", "#575860", "#606169", "#dadadc", "#bababd", "#ad2943", "#75520b", "#22683d"],
  ["porcelain", "Porcelain", "#f9f7f2", "#f4f2ed", "#efeee9", "#e9e7e3", "#e2e0dd", "#645145", "#58473d", "#ffffff", "#242530", "#57575f", "#606066", "#d9d8d5", "#b9b8b8", "#ad2943", "#75520b", "#22683d"],
  ["sakura", "Sakura", "#fff5f8", "#faf0f3", "#f5ecef", "#efe5e9", "#e7dee2", "#9c2955", "#89244b", "#ffffff", "#242530", "#595760", "#615f68", "#ded6da", "#bdb7bc", "#ad2943", "#75520b", "#22683d"],
  ["linen", "Linen", "#f7f3e9", "#f2eee4", "#eeeae1", "#e7e4db", "#e0dcd5", "#70531c", "#634919", "#ffffff", "#242530", "#57565c", "#5f5f64", "#d7d4cd", "#b8b5b2", "#ad2943", "#75520b", "#22683d"],
  ["cloud", "Cloud", "#f3f7fe", "#eef2f9", "#eaeef5", "#e3e7ef", "#dce0e7", "#285cad", "#235198", "#ffffff", "#242530", "#565761", "#5e606a", "#d4d8df", "#b5b8c0", "#ad2943", "#75520b", "#22683d"],
  ["mint", "Mint", "#f0f9f4", "#ebf4ef", "#e7efeb", "#e1e9e5", "#dae2de", "#246345", "#20573d", "#ffffff", "#242530", "#55585f", "#5d6067", "#d1d9d7", "#b3b9b9", "#ad2943", "#75520b", "#22683d"],
  ["lavender", "Lavender", "#f7f3ff", "#f2eefa", "#eeeaf6", "#e7e4ef", "#e0dce8", "#6644a0", "#5a3c8d", "#ffffff", "#242530", "#575662", "#5f5f6a", "#d7d4e0", "#b8b5c1", "#ad2943", "#75520b", "#22683d"],
  ["sand", "Sand", "#fff5ec", "#faf0e7", "#f5ece4", "#efe5de", "#e7ded7", "#994321", "#873b1d", "#ffffff", "#242530", "#59575d", "#615f65", "#ded6d0", "#bdb7b4", "#ad2943", "#75520b", "#22683d"],
  ["clear", "Clear", "#0b1026", "#121a2c", "#18223a", "#1e2a45", "#25334f", "#7dd3fc", "#bae6fd", "#07121b", "#f0f6ff", "#b6c4e0", "#93a3c4", "#2b3550", "#414d6e", "#fb7185", "#fcd34d", "#6ee7b7"]
];

const OLLIE_KEYS = [
  "id", "label", "bg", "subtle", "l1", "l2", "l3", "accent", "accentHover",
  "onAccent", "text", "muted", "faint", "border", "borderStrong",
  "danger", "warn", "success"
];

function rowToPalette(row) {
  const p = {};
  for (let i = 0; i < OLLIE_KEYS.length; i++) p[OLLIE_KEYS[i]] = row[i];
  return p;
}

/* ------------------------------------------------------------------ */
/* AI IDEs                                                             */
/* ------------------------------------------------------------------ */

const AI_IDE_PALETTES = {
  antigravity: {
    light: {
      bg: "#fbfcff", subtle: "#f7f9ff", l1: "#ffffff", l2: "#f0f2f7", l3: "#e6eaf2",
      accent: "#4d6bfe", accentFill: "#3b56d9", accentText: "#3b56d9", accentHover: "#2f46b8",
      onAccent: "#ffffff", text: "#131416", muted: "#646871", faint: "#6c727c",
      border: "#e3e6ef", borderStrong: "#c9cfdd",
      danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#3b56d9"
    },
    dark: {
      bg: "#0e1117", subtle: "#141821", l1: "#1a1f2a", l2: "#212633", l3: "#2a3040",
      accent: "#6c8eff", accentFill: "#4a63ef", accentText: "#8fa4ff", accentHover: "#a7b8ff",
      onAccent: "#ffffff", text: "#F3F4F6", muted: "#A6B0BE", faint: "#8690A0",
      border: "#252b38", borderStrong: "#32394a",
      danger: "#ef8585", warn: "#e2a45f", success: "#63c59a", info: "#8fa4ff"
    }
  },
  claude: {
    light: {
      bg: "#ffffff", subtle: "#fafafa", l1: "#fafafa", l2: "#f2f2f2", l3: "#e9e9e9",
      accent: "#d97757", accentFill: "#b4562f", accentText: "#a34a26", accentHover: "#8f3f21",
      onAccent: "#ffffff", text: "#161616", muted: "#70696b", faint: "#766e70",
      border: "#e9e9e9", borderStrong: "#dedede",
      danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#184f95"
    },
    dark: {
      bg: "#191919", subtle: "#141414", l1: "#232323", l2: "#2a2a2a", l3: "#313131",
      accent: "#d97757", accentFill: "#b4562f", accentText: "#e08b6d", accentHover: "#f0a184",
      onAccent: "#ffffff", text: "#fdfdfd", muted: "#9c9395", faint: "#8a8284",
      border: "#2b2b2b", borderStrong: "#3a3a3a",
      danger: "#ef8585", warn: "#e2a45f", success: "#63c59a", info: "#8ab4f8"
    }
  },
  codex: {
    light: {
      bg: "#ffffff", subtle: "#f7f8f9", l1: "#f7f8f9", l2: "#eef0f2", l3: "#e5e8eb",
      accent: "#059669", accentFill: "#047857", accentText: "#047857", accentHover: "#036b4e",
      onAccent: "#ffffff", text: "#111417", muted: "#5b6167", faint: "#6b7178",
      border: "#dcdfe3", borderStrong: "#c3c8ce",
      danger: "#c02643", warn: "#8a6a06", success: "#047857", info: "#1d4ed8"
    },
    dark: {
      bg: "#101214", subtle: "#0b0d0e", l1: "#16191c", l2: "#1c2023", l3: "#23272b",
      accent: "#10b981", accentFill: "#0f9d70", accentText: "#34d399", accentHover: "#6ee7b7",
      onAccent: "#04120c", text: "#e8eaed", muted: "#9aa0a6", faint: "#8b9198",
      border: "#2b3034", borderStrong: "#3a4147",
      danger: "#f87171", warn: "#fbbf24", success: "#34d399", info: "#60a5fa"
    }
  },
  cursor: {
    light: {
      bg: "#fcfcfc", subtle: "#f4f5f7", l1: "#ffffff", l2: "#eef0f4", l3: "#e4e7ee",
      accent: "#0284c7", accentFill: "#0369a1", accentText: "#0369a1", accentHover: "#075985",
      onAccent: "#ffffff", text: "#111318", muted: "#5a6270", faint: "#737b8a",
      border: "#e2e6ed", borderStrong: "#cbd2de",
      danger: "#dc2626", warn: "#b45309", success: "#15803d", info: "#0284c7"
    },
    dark: {
      bg: "#141416", subtle: "#101012", l1: "#1b1c1f", l2: "#222327", l3: "#2a2c32",
      accent: "#38bdf8", accentFill: "#0284c7", accentText: "#7dd3fc", accentHover: "#bae6fd",
      onAccent: "#082f49", text: "#f2f4f8", muted: "#9ca3af", faint: "#7d8594",
      border: "#2a2d34", borderStrong: "#3a3e48",
      danger: "#f87171", warn: "#fbbf24", success: "#34d399", info: "#38bdf8"
    }
  },
  windsurf: {
    light: {
      bg: "#f7fbfb", subtle: "#eef6f6", l1: "#ffffff", l2: "#e4f0ef", l3: "#d7e8e6",
      accent: "#09b6a2", accentFill: "#0d9488", accentText: "#0f766e", accentHover: "#115e59",
      onAccent: "#ffffff", text: "#0f1c1e", muted: "#516669", faint: "#6d8285",
      border: "#d8e6e5", borderStrong: "#bfd4d2",
      danger: "#dc2626", warn: "#b45309", success: "#0d9488", info: "#0284c7"
    },
    dark: {
      bg: "#0b1215", subtle: "#080e10", l1: "#111b1f", l2: "#172429", l3: "#1f2f36",
      accent: "#2dd4bf", accentFill: "#0d9488", accentText: "#5eead4", accentHover: "#99f6e4",
      onAccent: "#042f2e", text: "#edf7f6", muted: "#8ca6a8", faint: "#6e878a",
      border: "#1f3238", borderStrong: "#2d454d",
      danger: "#f87171", warn: "#fbbf24", success: "#2dd4bf", info: "#38bdf8"
    }
  }
};

/* ------------------------------------------------------------------ */
/* Vibrant                                                             */
/* ------------------------------------------------------------------ */

const VIBRANT_PALETTES = {
  neon: {
    light: {
      bg: "#f6fbff", subtle: "#eef5fd", l1: "#ffffff", l2: "#e6effa", l3: "#dde8f6",
      accent: "#00f5d4", accentFill: "#00796b", accentText: "#00796b", accentHover: "#006257",
      onAccent: "#ffffff", text: "#0b1020", muted: "#4d5a70", faint: "#5f6c82",
      border: "#d5e2f0", borderStrong: "#b9cbe0",
      danger: "#be123c", warn: "#8a6a06", success: "#0f7a4f", info: "#6d28d9"
    },
    dark: {
      bg: "#090914", subtle: "#0d0d1c", l1: "#101024", l2: "#15152e", l3: "#1c1c3a",
      accent: "#00f5d4", accentFill: "#00d9bc", accentText: "#00f5d4", accentHover: "#5cffe9",
      onAccent: "#04120f", text: "#e8f6ff", muted: "#a9b8cc", faint: "#8fa3bd",
      border: "#232345", borderStrong: "#33335c",
      danger: "#ff5c8a", warn: "#ffd166", success: "#4ade80", info: "#7c5cff"
    }
  },
  crimson: {
    light: {
      bg: "#fff5f7", subtle: "#fdeaef", l1: "#ffffff", l2: "#f9dfe6", l3: "#f5d3dd",
      accent: "#e11d48", accentFill: "#be123c", accentText: "#be123c", accentHover: "#9f1239",
      onAccent: "#ffffff", text: "#1a0a10", muted: "#6b4551", faint: "#7d5563",
      border: "#f0c9d4", borderStrong: "#e0a9b9",
      danger: "#be123c", warn: "#8a6a06", success: "#0f7a4f", info: "#6d28d9"
    },
    dark: {
      bg: "#12090d", subtle: "#0c0609", l1: "#1a0f14", l2: "#21131a", l3: "#281820",
      accent: "#fb7185", accentFill: "#e11d48", accentText: "#fb7185", accentHover: "#fda4af",
      onAccent: "#ffffff", text: "#ffeef2", muted: "#d3a9b3", faint: "#c39aa5",
      border: "#3a2029", borderStrong: "#4d2b37",
      danger: "#fb7185", warn: "#fcd34d", success: "#6ee7b7", info: "#a78bfa"
    }
  }
};

/* ------------------------------------------------------------------ */
/* Skins                                                               */
/* ------------------------------------------------------------------ */

const LIQUID_GLASS = {
  light: {
    bg: "#F4F6F9", subtle: "#F8FAFC", l1: "#FFFFFF", l2: "#EDF0F4", l3: "#E4E8ED",
    accent: "#14161A", accentFill: "#14161A", accentText: "#14161A", accentHover: "#000000",
    onAccent: "#FFFFFF", text: "#14161A", muted: "#565A63", faint: "#70757F",
    border: "#ffffff00", borderStrong: "#ffffff00",
    danger: "#c02643", warn: "#8a6a06", success: "#17743f", info: "#0284c7"
  },
  dark: {
    bg: "#0C0D10", subtle: "#111216", l1: "#17191D", l2: "#1C1E23", l3: "#22252A",
    accent: "#F5F7FA", accentFill: "#F5F7FA", accentText: "#F5F7FA", accentHover: "#FFFFFF",
    onAccent: "#14161A", text: "#F5F7FA", muted: "#B8BCC6", faint: "#8E929C",
    border: "#ffffff00", borderStrong: "#ffffff00",
    danger: "#ff6b81", warn: "#ffd166", success: "#4ade80", info: "#7dd3fc"
  }
};

/* ------------------------------------------------------------------ */
/* registry                                                            */
/* ------------------------------------------------------------------ */

const STATIC_THEMES = [];

(function buildStatic() {
  const ai = [
    ["excode-antigravity", "Antigravity", AI_IDE_PALETTES.antigravity],
    ["excode-claude-code", "Claude Code", AI_IDE_PALETTES.claude],
    ["excode-codex", "Codex", AI_IDE_PALETTES.codex],
    ["excode-cursor", "Cursor", AI_IDE_PALETTES.cursor],
    ["excode-windsurf", "Windsurf", AI_IDE_PALETTES.windsurf]
  ];
  for (let i = 0; i < ai.length; i++) {
    const id = ai[i][0];
    const name = "eXCode · " + ai[i][1];
    STATIC_THEMES.push({
      id: id, name: name, group: "AI IDEs",
      spec: makeSpec(id, name, ai[i][2].light, ai[i][2].dark)
    });
  }

  const vibrant = [
    ["excode-neon", "Neon", VIBRANT_PALETTES.neon],
    ["excode-crimson", "Crimson Red", VIBRANT_PALETTES.crimson]
  ];
  for (let i = 0; i < vibrant.length; i++) {
    const id = vibrant[i][0];
    const name = "eXCode · " + vibrant[i][1];
    STATIC_THEMES.push({
      id: id, name: name, group: "Vibrant",
      spec: makeSpec(id, name, vibrant[i][2].light, vibrant[i][2].dark)
    });
  }
})();

function skinThemes(seedHex, custom) {
  const seed = isHex(seedHex) ? seedHex : DEFAULT_SEED;
  const glassId = "excode-liquid-glass";
  return [
    {
      id: "excode-material-you",
      name: "eXCode · Material You",
      group: "Skins",
      spec: m3.buildM3ThemeSpec("excode-material-you", "eXCode · Material You", seed)
    },
    {
      id: glassId,
      name: "eXCode · Liquid Glass",
      group: "Skins",
      spec: makeSpec(glassId, "eXCode · Liquid Glass", LIQUID_GLASS.light, LIQUID_GLASS.dark)
    },
    {
      id: "excode-custom",
      name: "eXCode · Custom",
      group: "Custom",
      spec: m3.buildCustomThemeSpec(custom || {})
    }
  ];
}

/** Full catalog; skins/custom are regenerated from the current state. */
function getThemeCatalog(seedHex, custom) {
  const list = STATIC_THEMES.slice();
  const dynamic = skinThemes(seedHex, custom);
  for (let i = 0; i < dynamic.length; i++) list.push(dynamic[i]);
  return list;
}

/** Registry snapshot using the default seed (used for listings/tests). */
const EXCODE_THEMES = getThemeCatalog(DEFAULT_SEED, {});

/**
 * Register every theme with the host and return the contributions so the
 * caller can Withdraw() them before re-registering after a seed/colour change.
 */
function registerAllThemes(ctx, stateVal) {
  const st = stateVal || {};
  const seed = isHex(st.m3Seed) ? st.m3Seed : DEFAULT_SEED;
  const custom = st.customColors || st.custom || null;
  const catalog = getThemeCatalog(seed, custom);
  const contributions = [];

  if (!ctx || typeof ctx.AddTheme !== "function") return contributions;

  for (let i = 0; i < catalog.length; i++) {
    try {
      const c = ctx.AddTheme(catalog[i].spec);
      if (c) contributions.push(c);
    } catch (err) {
      // A single bad theme must never break the whole module.
    }
  }
  return contributions;
}

const SKIN_ALIASES = {
  "material-you": "excode-material-you",
  "material": "excode-material-you",
  "m3": "excode-material-you",
  "liquid-glass": "excode-liquid-glass",
  "glass": "excode-liquid-glass",
  "custom": "excode-custom"
};

function buildSkinThemeId(skin) {
  const key = String(skin == null ? "" : skin).trim().toLowerCase();
  if (!key) return "excode-material-you";
  if (SKIN_ALIASES[key]) return SKIN_ALIASES[key];
  if (key.indexOf("excode-") === 0) return key;
  return "excode-" + key;
}

module.exports = {
  EXCODE_THEMES: EXCODE_THEMES,
  THEME_GROUPS: THEME_GROUPS,
  getThemeCatalog: getThemeCatalog,
  registerAllThemes: registerAllThemes,
  buildSkinThemeId: buildSkinThemeId
};
