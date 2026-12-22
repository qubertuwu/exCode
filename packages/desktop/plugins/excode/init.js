// eXCode (`plugins/excode`) — Phase 2: hub panel, settings page, sidebar
// entry, composer mascot and model slider. Personalization changes are kept
// in the global `state` store, which also drives the Rust appearance hook.
"use strict";
const plugin = require("@opencode/plugin");
const themes = require("./themes.js");
const panel = require("./panel.js");
const mascot = require("./mascot.js");
const slider = require("./slider.js");
const VERSION = "0.2.0";
const DEFAULT_STATE = {
    enabled: true,
    version: VERSION,
    skin: "original",
    radiusScale: 1.0,
    brandName: "eXCode",
    uiFont: "",
    activeTheme: "excode-antigravity",
    m3Seed: "#6750A4",
    customColors: { accent: "#4d6bfe", bg: "#13161d", text: "#f4f9ff", border: "#2c3038", mode: "dark" },
    mascotEnabled: true,
    heatmapEnabled: true,
    heatmapInSidebar: true,
    sliderEnabled: true,
    modelVariant: "default",
    activeTab: "personalization",
    heatmapDays: {},
    stages: { themes: true, skins: true, mascot: true, gateway: false, autoprompts: false, hub: false },
};
const TABS = ["autorotation", "autoprompts", "personalization", "hub"];
function isHex(value) {
    return typeof value === "string" && /^#[0-9a-fA-F]{6}$/.test(value);
}
function normalize(raw) {
    const src = raw && typeof raw === "object" ? raw : {};
    const custom = src.customColors && typeof src.customColors === "object" ? src.customColors : {};
    const stages = src.stages && typeof src.stages === "object" ? src.stages : {};
    const scale = Number(src.radiusScale);
    return {
        enabled: src.enabled !== false,
        version: VERSION,
        skin: typeof src.skin === "string" && src.skin ? src.skin : "original",
        radiusScale: Number.isFinite(scale) ? Math.min(2.2, Math.max(0.5, scale)) : 1.0,
        brandName: typeof src.brandName === "string" && src.brandName.trim() ? src.brandName.trim().slice(0, 64) : "eXCode",
        uiFont: typeof src.uiFont === "string" ? src.uiFont : "",
        activeTheme: typeof src.activeTheme === "string" && src.activeTheme ? src.activeTheme : "excode-antigravity",
        m3Seed: isHex(src.m3Seed) ? src.m3Seed : "#6750A4",
        customColors: {
            accent: isHex(custom.accent) ? custom.accent : "#4d6bfe",
            bg: isHex(custom.bg) ? custom.bg : "#13161d",
            text: isHex(custom.text) ? custom.text : "#f4f9ff",
            border: isHex(custom.border) ? custom.border : "#2c3038",
            mode: custom.mode === "light" ? "light" : "dark",
        },
        mascotEnabled: src.mascotEnabled !== false,
        heatmapEnabled: src.heatmapEnabled !== false,
        heatmapInSidebar: src.heatmapInSidebar !== false,
        sliderEnabled: src.sliderEnabled !== false,
        modelVariant: typeof src.modelVariant === "string" && src.modelVariant ? src.modelVariant : "default",
        activeTab: TABS.indexOf(src.activeTab) >= 0 ? src.activeTab : "personalization",
        heatmapDays: src.heatmapDays && typeof src.heatmapDays === "object" && !Array.isArray(src.heatmapDays) ? src.heatmapDays : {},
        stages: {
            themes: stages.themes !== false,
            skins: stages.skins !== false,
            mascot: stages.mascot !== false,
            gateway: stages.gateway === true,
            autoprompts: stages.autoprompts === true,
            hub: stages.hub === true,
        },
    };
}
module.exports = plugin.defineWindow((ctx) => {
    function svc(name) {
        try { return ctx.GetService(name); } catch (_e) { return null; }
    }
    function isRu() {
        const I18n = svc("I18n");
        if (!I18n || typeof I18n.Locale !== "function") return true;
        try {
            const loc = I18n.Locale();
            const id = String((loc && (loc.id || loc.locale || loc.code)) || "").toLowerCase();
            return id.indexOf("ru") === 0;
        } catch (_e) { return true; }
    }
    function copy(key, ru, en) {
        const I18n = svc("I18n");
        if (I18n && typeof I18n.Has === "function" && typeof I18n.T === "function") {
            try {
                if (I18n.Has(key)) { const value = I18n.T(key); if (typeof value === "string" && value) return value; }
            } catch (_e) { /* fall through */ }
        }
        return isRu() ? ru : en;
    }
    const Store = svc("Store");
    const Layout = svc("Layout");
    const state = Store.Value("state", DEFAULT_STATE);
    const redraw = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
    let revision = 0;
    function touch() {
        revision += 1;
        if (redraw && typeof redraw.Fire === "function") {
            try { redraw.Fire(); } catch (_e) { /* ignore */ }
        }
    }
    let themeContribs = [];
    let themeSig = "";
    function syncThemes(snapshot) {
        const sig = snapshot.m3Seed + "|" + JSON.stringify(snapshot.customColors || {});
        if (sig === themeSig) return;
        themeSig = sig;
        for (let i = 0; i < themeContribs.length; i++) {
            const c = themeContribs[i];
            if (c && typeof c.Withdraw === "function") {
                try { c.Withdraw(); } catch (_e) { /* ignore */ }
            }
        }
        themeContribs = themes.registerAllThemes(ctx, snapshot) || [];
    }
    const initialRaw = state.Get();
    const initial = normalize(initialRaw);
    syncThemes(initial);
    // Always write the normalized state after registering themes so the Rust
    // appearance hook finds `excode:<activeTheme>` and activates it at start.
    try { state.Set(initial); } catch (_e) { /* ignore */ }
    if (state.Changed && typeof state.Changed.Connect === "function") {
        state.Changed.Connect((value) => {
            const next = normalize(value);
            syncThemes(next);
            touch();
        });
    }
    function update(patch) {
        const before = normalize(state.Get());
        const delta = typeof patch === "function" ? patch(before) : (patch || {});
        const next = normalize(Object.assign({}, before, delta));
        if (delta.customColors) next.customColors = Object.assign({}, before.customColors, delta.customColors);
        if (delta.stages) next.stages = Object.assign({}, before.stages, delta.stages);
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
        return [VERSION, revision, storeVersion, signalVersion, locale, view && view.dark === false ? "light" : "dark"].join("|");
    }
    function renderShared(view, key) {
        const ui = require("@opencode/ui");
        const snapshot = normalize(state.Get());
        return view.Memo(key, versionKey(view), () => panel.renderPanel(ui, ctx, view, snapshot, { update: update, redraw: touch }));
    }
    // Clawd and the status pill perched above the composer.
    ctx.AddSlot({
        id: "composer-mascot",
        at: "composer.before",
        order: 10,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return mascot.renderMascot(ui, ctx, snapshot, {
                placement: "composer",
                view: view,
                reducedMotion: Boolean(view && view.reducedMotion),
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                onPoke: touch,
                onRedraw: touch,
            });
        },
    });
    // Model effort slider in the composer toolbar.
    ctx.AddSlot({
        id: "model-slider",
        at: "composer.toolbar",
        order: 60,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return slider.renderModelSlider(ui, ctx, snapshot, {
                view: view,
                stateRef: state,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                onRedraw: touch,
            });
        },
    });
    // Compact sidebar card: entry row, skin pills and optional heatmap.
    ctx.AddSlot({
        id: "sidebar-entry",
        at: "sidebar.section",
        order: 10,
        render: (view) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return panel.renderSidebar(ui, ctx, view, snapshot, { update: update, redraw: touch });
        },
    });
    ctx.AddPanel({
        id: "excode-hub",
        title: copy("title", "eXCode", "eXCode"),
        description: copy("description", "Изолированный модуль eXCode", "The isolated eXCode module"),
        icon: "appearance",
        order: 45,
        wide: true,
        mobile: { title: "eXCode", order: 60, kind: "drawer", icon: "appearance" },
        render: (view) => renderShared(view, "excode-hub-panel"),
    });
    ctx.AddSettingsPage({
        id: "excode",
        title: copy("title", "eXCode", "eXCode"),
        description: copy("description", "Изолированный модуль eXCode", "The isolated eXCode module"),
        icon: "appearance",
        entries: [
            { id: "excode-autorotation", title: copy("panel.tab.autorotation", "Авторотация", "Autorotation"), description: copy("autorotation.phase", "Архитектурный слот Фазы 3", "Phase 3 architectural slot") },
            { id: "excode-autoprompts", title: copy("panel.tab.autoprompts", "Автопромпты", "Autoprompts"), description: copy("autoprompts.notice", "Архитектурный слот Фаз 3–4", "Architectural slot for Phases 3–4") },
            { id: "excode-personalization", title: copy("panel.tab.personalization", "Персонализация", "Personalization"), description: copy("panel.subtitle", "Темы, скины и визуал", "Themes, skins and visuals") },
            { id: "excode-hub-entry", title: copy("panel.tab.hub", "Хаб магазинов", "Store hub"), description: copy("hub.phase", "Архитектурный слот Фазы 4", "Phase 4 architectural slot") },
        ],
        render: (view) => renderShared(view, "excode-settings-panel"),
    });
    function openPanel() {
        if (Layout && typeof Layout.OpenPanel === "function") {
            try { Layout.OpenPanel("excode-hub"); } catch (_e) { /* ignore */ }
        }
    }
    ctx.AddCommand({
        id: "open",
        title: copy("command.open", "Открыть eXCode", "Open eXCode"),
        description: copy("command.openDesc", "Открыть панель eXCode", "Open the eXCode panel"),
        group: copy("category.view", "Просмотр", "View"),
        keywords: "excode hub panel themes skins personalization",
        run: () => { openPanel(); return null; },
    });
    ctx.AddCommand({
        id: "cycle-skin",
        title: copy("command.cycleSkin", "Сменить скин eXCode", "Cycle eXCode skin"),
        description: copy("command.cycleSkinDesc", "Переключить Original, Material You и Apple Liquid Glass", "Switch between Original, Material You and Apple Liquid Glass"),
        group: copy("category.view", "Просмотр", "View"),
        keywords: "excode skin original material you liquid glass radius",
        run: () => {
            const current = normalize(state.Get());
            const index = panel.SKINS.findIndex((skin) => skin.id === current.skin);
            const next = panel.SKINS[(index + 1) % panel.SKINS.length];
            update({ skin: next.id, radiusScale: next.radius, activeTheme: next.theme });
            return null;
        },
    });
    ctx.AddCommand({
        id: "toggle-mascot",
        title: copy("command.toggleMascot", "Переключить маскота eXCode", "Toggle eXCode mascot"),
        description: copy("command.toggleMascotDesc", "Показать или скрыть пиксельного маскота", "Show or hide the pixel mascot"),
        group: copy("category.view", "Просмотр", "View"),
        keywords: "excode mascot clawd crab pixel",
        run: () => {
            const current = normalize(state.Get());
            update({ mascotEnabled: !current.mascotEnabled });
            return null;
        },
    });
    ctx.AddCommand({
        id: "toggle-heatmap",
        title: copy("command.toggleHeatmap", "Переключить тепловую карту eXCode", "Toggle eXCode heatmap"),
        description: copy("command.toggleHeatmapDesc", "Показать или скрыть тепловую карту активности", "Show or hide the activity heatmap"),
        group: copy("category.view", "Просмотр", "View"),
        keywords: "excode heatmap activity sessions",
        run: () => {
            const current = normalize(state.Get());
            update({ heatmapEnabled: !current.heatmapEnabled });
            return null;
        },
    });
    ctx.Disposing.Connect(() => {
        for (const c of themeContribs) if (c && typeof c.Withdraw === "function") { try { c.Withdraw(); } catch (_e) { /* ignore */ } }
        themeContribs = [];
    });
});
