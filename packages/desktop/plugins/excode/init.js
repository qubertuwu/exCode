// eXCode v0.8.0 — skins (Original / Material You / Apple Liquid Glass),
// HCT studio-canvas mesh shader, refraction underlay, interactive Clawd mascot and skin switcher.
"use strict";
const plugin = require("@opencode/plugin");
const themes = require("./themes.js");
const panel = require("./panel.js");
const mascot = require("./mascot.js");
const common = require("./common.js");

const VERSION = "0.8.0";
const DEFAULT_STATE = {
    enabled: true,
    version: VERSION,
    skin: "original",
    glassMode: "clear",
    glassBlur: 14,
    glassIor: 1.52,
    glassDispersion: 22,
    opticalShader: true,
    animationsEnabled: true,
    quickActionsEnabled: true,
    radiusScale: 1.0,
    brandName: "eXCode",
    uiFont: "",
    activeTheme: "excode-antigravity",
    m3Seed: "#6750A4",
    m3ButtonStyle: "cookie",
    wallpaperColor: false,
    customColors: { accent: "#4d6bfe", bg: "#0e1117", text: "#F3F4F6", border: "#252b38", mode: "dark" },
    mascotEnabled: true,
    mascotOffset: { x: 0, y: 0 },
};

function isHex(value) {
    return typeof value === "string" && /^#[0-9a-fA-F]{6}$/.test(value);
}
function normalize(raw) {
    const src = raw && typeof raw === "object" ? raw : {};
    const custom = src.customColors && typeof src.customColors === "object" ? src.customColors : {};
    const scale = Number(src.radiusScale);
    const glassBlur = Number(src.glassBlur);
    const glassIor = Number(src.glassIor);
    const glassDispersion = Number(src.glassDispersion);
    return {
        enabled: src.enabled !== false,
        version: VERSION,
        skin: typeof src.skin === "string" && src.skin ? src.skin : "original",
        glassMode: src.glassMode === "tinted" ? "tinted" : "clear",
        glassBlur: Number.isFinite(glassBlur) ? Math.min(36, Math.max(0, Math.round(glassBlur))) : 14,
        glassIor: Number.isFinite(glassIor) ? Math.min(2.2, Math.max(1.0, Math.round(glassIor * 100) / 100)) : 1.52,
        glassDispersion: Number.isFinite(glassDispersion) ? Math.min(100, Math.max(0, Math.round(glassDispersion))) : 22,
        opticalShader: src.opticalShader !== false,
        animationsEnabled: src.animationsEnabled !== false,
        quickActionsEnabled: src.quickActionsEnabled !== false,
        radiusScale: Number.isFinite(scale) ? Math.min(2.0, Math.max(0.5, scale)) : 1.0,
        brandName: typeof src.brandName === "string" && src.brandName.trim() ? src.brandName.trim().slice(0, 64) : "eXCode",
        uiFont: typeof src.uiFont === "string" ? src.uiFont : "",
        activeTheme: typeof src.activeTheme === "string" && src.activeTheme ? src.activeTheme : "excode-antigravity",
        m3Seed: isHex(src.m3Seed) ? src.m3Seed : "#6750A4",
        m3ButtonStyle: ["pill", "cookie", "squircle", "clover"].indexOf(src.m3ButtonStyle) >= 0 ? src.m3ButtonStyle : "cookie",
        wallpaperColor: Boolean(src.wallpaperColor),
        customColors: {
            accent: isHex(custom.accent) ? custom.accent : "#4d6bfe",
            bg: isHex(custom.bg) ? custom.bg : "#13161d",
            text: isHex(custom.text) ? custom.text : "#f4f9ff",
            border: isHex(custom.border) ? custom.border : "#2c3038",
            mode: custom.mode === "light" ? "light" : "dark",
        },
        mascotEnabled: src.mascotEnabled !== false,
        mascotOffset: {
            x: Math.max(-600, Math.min(60, Number(src.mascotOffset && src.mascotOffset.x) || 0)),
            y: Math.max(-320, Math.min(0, Number(src.mascotOffset && src.mascotOffset.y) || 0)),
        },
    };
}
module.exports = plugin.defineWindow((ctx) => {
    function svc(name) { return common.service(ctx, name); }
    const Store = svc("Store");
    const state = Store.Value("state", DEFAULT_STATE);
    const redraw = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
    let revision = 0;
    let disposed = false;

    function touch() {
        revision += 1;
        if (redraw && typeof redraw.Fire === "function") {
            try { redraw.Fire(); } catch (_e) { /* ignore */ }
        }
    }

    let themeContribs = [];
    let themeSig = "";
    function syncThemes(snapshot) {
        const Theme = svc("Theme");
        const wpSeed = (snapshot.wallpaperColor && Theme && typeof Theme.WallpaperSeed === "function")
            ? (function () { try { return Theme.WallpaperSeed(); } catch (_e) { return null; } })()
            : null;
        const effectiveSeed = isHex(wpSeed) ? wpSeed : snapshot.m3Seed;
        const sig = effectiveSeed + "|" + JSON.stringify(snapshot.customColors || {});
        if (sig === themeSig) return;
        themeSig = sig;
        for (let i = 0; i < themeContribs.length; i++) {
            const c = themeContribs[i];
            if (c && typeof c.Withdraw === "function") {
                try { c.Withdraw(); } catch (_e) { /* ignore */ }
            }
        }
        const effectiveSnapshot = Object.assign({}, snapshot, { m3Seed: effectiveSeed });
        themeContribs = themes.registerAllThemes(ctx, effectiveSnapshot) || [];
    }

    const initial = normalize(state.Get());
    syncThemes(initial);
    try { state.Set(initial); } catch (_e) { /* ignore */ }

    let stateConn = null;
    if (state.Changed && typeof state.Changed.Connect === "function") {
        stateConn = state.Changed.Connect((value) => {
            if (disposed) return;
            const next = normalize(value);
            syncThemes(next);
            touch();
        });
    }
    let themeConn = null;
    const ThemeSvc = svc("Theme");
    if (ThemeSvc && ThemeSvc.Changed && typeof ThemeSvc.Changed.Connect === "function") {
        try {
            themeConn = ThemeSvc.Changed.Connect(() => {
                if (disposed) return;
                syncThemes(normalize(state.Get()));
                touch();
            });
        } catch (_e) { /* ignore */ }
    }

    function update(patch) {
        const before = normalize(state.Get());
        const delta = typeof patch === "function" ? patch(before) : (patch || {});
        const next = normalize(Object.assign({}, before, delta));
        if (delta.customColors) next.customColors = Object.assign({}, before.customColors, delta.customColors);
        try { state.Set(next); } catch (_e) { /* ignore */ }
        syncThemes(next);
        touch();
        return next;
    }

    function versionKey(view) {
        let locale = "";
        const I18n = svc("I18n");
        if (I18n && typeof I18n.Locale === "function") {
            try {
                const loc = I18n.Locale();
                locale = String((loc && (loc.id || loc.locale || loc.code)) || "");
            } catch (_e) { /* ignore */ }
        }
        let storeVersion = 0;
        if (state && typeof state.Version === "function") {
            try { storeVersion = state.Version(); } catch (_e) { /* ignore */ }
        }
        let signalVersion = 0;
        if (redraw && typeof redraw.Version === "function") {
            try { signalVersion = redraw.Version(); } catch (_e) { /* ignore */ }
        }
        let scheme = "";
        const Theme = svc("Theme");
        if (Theme && typeof Theme.Scheme === "function") {
            try { scheme = String(Theme.Scheme() || ""); } catch (_e) { /* ignore */ }
        }
        return [VERSION, revision, storeVersion, signalVersion, locale, scheme, view && view.dark === false ? "light" : "dark"].join("|");
    }
    function memo(view, key, extra, build) {
        if (view && typeof view.Memo === "function") {
            return view.Memo(key, versionKey(view) + "|" + String(extra || ""), build);
        }
        return build();
    }
    function renderShared(view, key) {
        const ui = require("@opencode/ui");
        const snapshot = normalize(state.Get());
        return view.Memo(key, versionKey(view), () => panel.renderPanel(ui, ctx, view, snapshot, { update: update, redraw: touch }));
    }

    // Interactive Clawd mascot, right-aligned above the composer.
    ctx.AddSlot({
        id: "composer-mascot",
        at: "composer.before",
        order: 10,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            if (snapshot.mascotEnabled === false) return null;
            return memo(view, "excode-mascot-slot", (props && props.sessionId) || "", () => mascot.renderMascot(ui, ctx, snapshot, {
                placement: "composer",
                view: view,
                reducedMotion: Boolean(view && view.reducedMotion),
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                onPoke: () => { touch(); },
                onRedraw: touch,
                update: update,
            }));
        },
    });

    // Compact appearance trigger in the sidebar header, opening the skin switcher popover.
    ctx.AddSlot({
        id: "skin-button",
        at: "sidebar.header",
        order: 10,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return panel.renderSidebar(ui, ctx, view, snapshot, {
                update: update,
                redraw: touch,
                openSkinMenu: () => {
                    const Popover = svc("Popover");
                    if (!Popover) return;
                    const spec = { id: "skin-menu", anchorKey: "plugin-sidebar-header", side: "bottom", align: "start", gap: 8 };
                    try {
                        if (typeof Popover.Toggle === "function") Popover.Toggle(spec);
                        else if (typeof Popover.Open === "function") Popover.Open(spec);
                    } catch (_e) { /* ignore */ }
                },
                openSettings: () => {
                    const Popover = svc("Popover");
                    if (Popover && typeof Popover.Close === "function") {
                        try { Popover.Close(); } catch (_e) { /* ignore */ }
                    }
                    const Layout = svc("Layout");
                    if (Layout && typeof Layout.OpenSettings === "function") {
                        try { Layout.OpenSettings("excode"); return; } catch (_e) { /* ignore */ }
                    }
                    if (Layout && typeof Layout.OpenPanel === "function") {
                        try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ }
                    }
                },
            });
        },
    });

    ctx.AddPopover({
        id: "skin-menu",
        title: "eXCode",
        width: 264,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return panel.renderSkinMenu(ui, ctx, view, snapshot, {
                update: update,
                redraw: touch,
                openSettings: () => {
                    const Popover = svc("Popover");
                    if (Popover && typeof Popover.Close === "function") {
                        try { Popover.Close(); } catch (_e) { /* ignore */ }
                    }
                    const Layout = svc("Layout");
                    if (Layout && typeof Layout.OpenSettings === "function") {
                        try { Layout.OpenSettings("excode"); return; } catch (_e) { /* ignore */ }
                    }
                    if (Layout && typeof Layout.OpenPanel === "function") {
                        try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ }
                    }
                },
            });
        },
    });

    // Quick-action chips under the new-session composer.
    ctx.AddSlot({
        id: "quick-actions",
        at: "new-session.composer.after",
        order: 20,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            if (snapshot.quickActionsEnabled === false) return null;
            return panel.renderQuickActions(ui, ctx, view, snapshot, {
                setPrompt: (prompt) => {
                    const Composer = svc("Composer");
                    if (Composer && typeof Composer.SetText === "function") {
                        try { Composer.SetText(prompt); } catch (_e) { /* ignore */ }
                    }
                },
            });
        },
    });

    ctx.AddPanel({
        id: "excode-hub",
        title: "eXCode",
        description: common.t(ctx, "description", "Настройка eXCode", "eXCode Settings"),
        icon: "appearance",
        order: 45,
        wide: true,
        mobile: { title: "eXCode", order: 60, kind: "drawer", icon: "appearance" },
        render: (view) => renderShared(view, "excode-hub-panel"),
    });
    ctx.AddSettingsPage({
        id: "excode",
        title: common.t(ctx, "title", "eXCode", "eXCode"),
        description: common.t(ctx, "description", "Настройка eXCode", "eXCode Settings"),
        icon: "appearance",
        entries: [
            {
                id: "excode-settings",
                title: common.t(ctx, "panel.tab.settings", "Оформление", "Appearance"),
                description: common.t(ctx, "panel.subtitle", "Скины, палитра и Clawd", "Skins, palette and Clawd"),
            },
        ],
        render: (view) => renderShared(view, "excode-settings-panel"),
    });

    ctx.AddCommand({
        id: "open",
        title: common.t(ctx, "command.open", "Открыть eXCode", "Open eXCode"),
        description: common.t(ctx, "command.openDesc", "Открыть панель eXCode", "Open the eXCode panel"),
        group: common.t(ctx, "category.view", "Просмотр", "View"),
        keywords: "excode panel skins palette mascot",
        run: () => {
            const Layout = svc("Layout");
            if (Layout && typeof Layout.OpenPanel === "function") {
                try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ }
            }
            return null;
        },
    });
    ctx.AddCommand({
        id: "cycle-skin",
        title: common.t(ctx, "command.cycleSkin", "Сменить скин eXCode", "Cycle eXCode skin"),
        description: common.t(ctx, "command.cycleSkinDesc", "Переключить Original, Material You и Apple Liquid Glass", "Switch between Original, Material You and Apple Liquid Glass"),
        group: common.t(ctx, "category.view", "Просмотр", "View"),
        keywords: "excode skin original material you liquid glass",
        run: () => {
            const current = normalize(state.Get());
            const index = panel.SKINS.findIndex((skin) => skin.id === current.skin);
            const next = panel.SKINS[(index + 1) % panel.SKINS.length];
            update({
                skin: next.id,
                radiusScale: next.radius,
                activeTheme: next.theme,
                wallpaperColor: next.id === "material-you" ? Boolean(current.wallpaperColor) : false,
            });
            return null;
        },
    });
    ctx.AddCommand({
        id: "toggle-mascot",
        title: common.t(ctx, "command.toggleMascot", "Переключить маскота eXCode", "Toggle eXCode mascot"),
        description: common.t(ctx, "command.toggleMascotDesc", "Показать или скрыть Clawd", "Show or hide Clawd"),
        group: common.t(ctx, "category.view", "Просмотр", "View"),
        keywords: "excode mascot clawd pixel",
        run: () => {
            const current = normalize(state.Get());
            update({ mascotEnabled: !current.mascotEnabled });
            return null;
        },
    });

    ctx.Disposing.Connect(() => {
        disposed = true;
        if (stateConn && typeof stateConn.Disconnect === "function") { try { stateConn.Disconnect(); } catch (_e) { /* ignore */ } stateConn = null; }
        if (themeConn && typeof themeConn.Disconnect === "function") { try { themeConn.Disconnect(); } catch (_e) { /* ignore */ } themeConn = null; }
        if (typeof mascot.dispose === "function") { try { mascot.dispose(ctx); } catch (_e) { /* ignore */ } }
        for (const c of themeContribs) if (c && typeof c.Withdraw === "function") { try { c.Withdraw(); } catch (_e) { /* ignore */ } }
        themeContribs = [];
    });
});
