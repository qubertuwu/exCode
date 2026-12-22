// eXCode v0.8.0 — skins (Original / Material You / Apple Liquid Glass),
// Tahoe procedural wallpaper, refraction shader, interactive Clawd mascot and skin switcher.
"use strict";
const plugin = require("@opencode/plugin");
const themes = require("./themes.js");
const panel = require("./panel.js");
const mascot = require("./mascot.js");
const common = require("./common.js");
const shadersSrc = require("./shaders_src.js");

const VERSION = "0.8.0";
const DEFAULT_STATE = {
    enabled: true,
    version: VERSION,
    skin: "original",
    glassMode: "clear",
    radiusScale: 1.0,
    brandName: "eXCode",
    uiFont: "",
    activeTheme: "excode-antigravity",
    m3Seed: "#6750A4",
    customColors: { accent: "#4d6bfe", bg: "#13161d", text: "#f4f9ff", border: "#2c3038", mode: "dark" },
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
    return {
        enabled: src.enabled !== false,
        version: VERSION,
        skin: typeof src.skin === "string" && src.skin ? src.skin : "original",
        glassMode: src.glassMode === "tinted" ? "tinted" : "clear",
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
        mascotOffset: {
            x: Math.max(-320, Math.min(40, Number(src.mascotOffset && src.mascotOffset.x) || 0)),
            y: Math.max(-90, Math.min(20, Number(src.mascotOffset && src.mascotOffset.y) || 0)),
        },
    };
}
function hexRgb(hex) {
    const m = /^#([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})/.exec(String(hex || ""));
    if (!m) return [0, 0, 0];
    return [parseInt(m[1], 16) / 255, parseInt(m[2], 16) / 255, parseInt(m[3], 16) / 255];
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

    function currentDark() {
        const Theme = svc("Theme");
        if (Theme && typeof Theme.IsDark === "function") {
            try { return Boolean(Theme.IsDark()); } catch (_e) { /* ignore */ }
        }
        return true;
    }

    // ---- Apple Liquid Glass velvet mesh backdrop (attached only for Glass) ----
    const Shaders = svc("Shaders");
    let meshShaderId = null;
    let meshUniformId = null;
    let meshContrib = null;
    function meshUniforms(snapshot, dark) {
        const mode = common.skinMode(snapshot, ctx);
        const glass = mode >= 2;
        let bgHex = dark ? "#13161d" : "#fbfcff";
        if (glass) bgHex = dark ? "#253775" : "#dce8fc";
        else {
            const tok = common.surfaceTokens(snapshot, dark, ctx);
            if (isHex(tok && tok.well)) bgHex = tok.well;
        }
        const bg = hexRgb(bgHex);
        const wave = hexRgb(glass ? "#38f2ff" : (dark ? "#d97757" : "#c85e3c"));
        return [
            0, 0, 0,
            bg[0], bg[1], bg[2],
            0, 0, 0,
            wave[0], wave[1], wave[2],
            mode, 0, dark ? 1 : 0, 0,
            0.52, 0.56, 0.0, 0.0,
            0.52, 0.56, 0.0, 1.5,
        ];
    }
    function syncShader(snapshot, dark) {
        if (!Shaders) return;
        const isGlass = common.skinId(snapshot, ctx) === "liquid-glass";
        if (!isGlass) {
            if (meshContrib && typeof meshContrib.Withdraw === "function") {
                try { meshContrib.Withdraw(); } catch (_e) { /* ignore */ }
                meshContrib = null;
            }
            return;
        }
        const values = meshUniforms(snapshot, dark);
        if (meshContrib) {
            if (meshUniformId && typeof Shaders.SetUniforms === "function") {
                try { Shaders.SetUniforms(meshUniformId, values); } catch (_e) { /* ignore */ }
            }
            return;
        }
        try {
            if (!meshShaderId && typeof Shaders.Create === "function") {
                meshShaderId = Shaders.Create(shadersSrc.GLASS_MESH_WGSL);
            }
            if (!meshShaderId) return;
            if (!meshUniformId && typeof Shaders.Uniforms === "function") {
                meshUniformId = Shaders.Uniforms(values);
            }
            if (meshUniformId) {
                meshContrib = Shaders.SetWindowShader("content", {
                    shader: meshShaderId,
                    uniformId: meshUniformId,
                    clock: true,
                    order: 10,
                    pending: "unshaded",
                });
            } else {
                meshContrib = Shaders.SetWindowShader("content", {
                    shader: meshShaderId,
                    uniforms: values,
                    clock: true,
                    order: 10,
                    pending: "unshaded",
                });
            }
        } catch (_e) { /* ignore */ }
    }

    const initial = normalize(state.Get());
    syncThemes(initial);
    try { state.Set(initial); } catch (_e) { /* ignore */ }
    syncShader(initial, currentDark());

    if (state.Changed && typeof state.Changed.Connect === "function") {
        state.Changed.Connect((value) => {
            const next = normalize(value);
            syncThemes(next);
            syncShader(next, currentDark());
            touch();
        });
    }
    const ThemeSvc = svc("Theme");
    if (ThemeSvc && ThemeSvc.Changed && typeof ThemeSvc.Changed.Connect === "function") {
        try { ThemeSvc.Changed.Connect(() => { syncShader(normalize(state.Get()), currentDark()); touch(); }); } catch (_e) { /* ignore */ }
    }

    function update(patch) {
        const before = normalize(state.Get());
        const delta = typeof patch === "function" ? patch(before) : (patch || {});
        const next = normalize(Object.assign({}, before, delta));
        if (delta.customColors) next.customColors = Object.assign({}, before.customColors, delta.customColors);
        try { state.Set(next); } catch (_e) { /* ignore */ }
        syncThemes(next);
        syncShader(next, currentDark());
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

    // Minimal skin switcher in the sidebar: Orig | M3 | Glass (+ Clear | Tinted).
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
        title: "eXCode",
        description: common.t(ctx, "description", "Скины, палитра и маскот eXCode", "eXCode skins, palette and mascot"),
        icon: "appearance",
        order: 45,
        wide: true,
        mobile: { title: "eXCode", order: 60, kind: "drawer", icon: "appearance" },
        render: (view) => renderShared(view, "excode-hub-panel"),
    });
    ctx.AddSettingsPage({
        id: "excode",
        title: common.t(ctx, "title", "eXCode", "eXCode"),
        description: common.t(ctx, "description", "Скины, палитра и маскот eXCode", "eXCode skins, palette and mascot"),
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
            update({ skin: next.id, radiusScale: next.radius, activeTheme: next.theme });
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
        for (const c of themeContribs) if (c && typeof c.Withdraw === "function") { try { c.Withdraw(); } catch (_e) { /* ignore */ } }
        themeContribs = [];
        if (meshContrib && typeof meshContrib.Withdraw === "function") { try { meshContrib.Withdraw(); } catch (_e) { /* ignore */ } }
        meshContrib = null;
        if (Shaders) {
            if (meshUniformId && typeof Shaders.ReleaseUniforms === "function") { try { Shaders.ReleaseUniforms(meshUniformId); } catch (_e) { /* ignore */ } }
            meshUniformId = null;
            if (meshShaderId && typeof Shaders.Release === "function") { try { Shaders.Release(meshShaderId); } catch (_e) { /* ignore */ } }
            meshShaderId = null;
        }
        if (disposed) return;
    });
});
