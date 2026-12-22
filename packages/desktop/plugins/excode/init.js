// eXCode (`plugins/excode`) v0.4.0 — Claude Studio hub, Liquid Glass / M3 skins,
// ASCII ripple backdrop, Clawd mascot, context bar, telemetry, home overview card
// and the star reasoning-depth popover.
"use strict";
const plugin = require("@opencode/plugin");
const themes = require("./themes.js");
const m3 = require("./m3.js");
const panel = require("./panel.js");
const mascot = require("./mascot.js");
const slider = require("./slider.js");
const homeCard = require("./home_card.js");
const contextBar = require("./context_bar.js");
const messageFooter = require("./message_footer.js");
const telemetry = require("./telemetry.js");
const common = require("./common.js");
const shadersSrc = require("./shaders_src.js");

const VERSION = "0.4.0";
const TABS = ["chat", "tools", "settings"];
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
    rippleEnabled: true,
    asciiBackground: true,
    homeCardEnabled: true,
    contextBarEnabled: true,
    telemetryEnabled: true,
    heatmapEnabled: true,
    heatmapInSidebar: true,
    sliderEnabled: true,
    modelVariant: "default",
    mascotOffset: { x: 0, y: 0 },
    activeTab: "settings",
    heatmapDays: {},
    stages: { themes: true, skins: true, mascot: true, gateway: false, autoprompts: false, hub: false },
};

function isHex(value) {
    return typeof value === "string" && /^#[0-9a-fA-F]{6}$/.test(value);
}
function normalizeTab(raw) {
    if (raw === "chat" || raw === "tools" || raw === "settings") return raw;
    if (raw === "personalization") return "settings";
    if (raw === "autorotation" || raw === "autoprompts" || raw === "hub") return "tools";
    return "settings";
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
        rippleEnabled: src.rippleEnabled !== false,
        asciiBackground: src.asciiBackground !== false,
        homeCardEnabled: src.homeCardEnabled !== false,
        contextBarEnabled: src.contextBarEnabled !== false,
        telemetryEnabled: src.telemetryEnabled !== false,
        heatmapEnabled: src.heatmapEnabled !== false,
        heatmapInSidebar: src.heatmapInSidebar !== false,
        sliderEnabled: src.sliderEnabled !== false,
        modelVariant: typeof src.modelVariant === "string" && src.modelVariant ? src.modelVariant : "default",
        mascotOffset: {
            x: Math.max(-320, Math.min(40, Number(src.mascotOffset && src.mascotOffset.x) || 0)),
            y: Math.max(-90, Math.min(20, Number(src.mascotOffset && src.mascotOffset.y) || 0)),
        },
        activeTab: normalizeTab(src.activeTab),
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
function hexRgb(hex) {
    const m = /^#([0-9a-fA-F]{2})([0-9a-fA-F]{2})([0-9a-fA-F]{2})$/.exec(String(hex || ""));
    if (!m) return [0, 0, 0];
    return [parseInt(m[1], 16) / 255, parseInt(m[2], 16) / 255, parseInt(m[3], 16) / 255];
}
function m3Primary(seed, dark) {
    try {
        const spec = m3.buildM3ThemeSpec("excode-material-you", "M3", seed);
        const variant = spec && (dark ? spec.dark : spec.light);
        const primary = variant && variant.seeds && variant.seeds.primary;
        if (isHex(primary)) return primary;
        const ov = variant && variant.overrides;
        if (ov && isHex(ov["v2-text-text-accent"])) return ov["v2-text-text-accent"];
    } catch (_e) { /* ignore */ }
    return dark ? "#d0bcff" : "#6750a4";
}

module.exports = plugin.defineWindow((ctx) => {
    function svc(name) { return common.service(ctx, name); }
    function isRu() { return common.isRu(ctx); }
    function copy(key, ru, en) { return common.t(ctx, key, ru, en); }
    const Store = svc("Store");
    const Layout = svc("Layout");
    const state = Store.Value("state", DEFAULT_STATE);
    const redraw = ctx && typeof ctx.CreateSignal === "function" ? ctx.CreateSignal() : null;
    let revision = 0;
    let disposed = false;
    let timer = null;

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

    // ---- Window shaders (ASCII ripple backdrop + cosmic slider) ----
    const Shaders = svc("Shaders");
    const startMs = Date.now();
    function elapsedSec() {
        const System = svc("System");
        if (System && typeof System.Now === "function") {
            try { return Math.max(0, (Number(System.Now()) - startMs) / 1000); } catch (_e) { /* ignore */ }
        }
        return Math.max(0, (Date.now() - startMs) / 1000);
    }
    function currentDark() {
        const Theme = svc("Theme");
        if (Theme && typeof Theme.IsDark === "function") {
            try { return Boolean(Theme.IsDark()); } catch (_e) { /* ignore */ }
        }
        return true;
    }
    const rippleState = { x: 0.52, y: 0.58, time: 0 };
    let rippleShaderId = null;
    let rippleUniformId = null;
    let rippleContrib = null;
    let sliderShaderId = null;
    function rippleUniforms(snapshot, dark) {
        const mode = common.skinMode(snapshot, ctx);
        const enabled = snapshot.rippleEnabled !== false && snapshot.asciiBackground !== false;
        const bgHex = mode === 1
            ? (dark ? "#141316" : "#fdf8fd")
            : (mode >= 2 ? (dark ? "#060e1f" : "#eaf2fc") : (dark ? "#13161d" : "#fbfcff"));
        const bg = hexRgb(bgHex);
        const ink = dark ? [0.533, 0.573, 0.624] : [0.518, 0.533, 0.573];
        let waveHex = "#7fa6ff";
        const activeTheme = String(snapshot.activeTheme || "").toLowerCase();
        if (mode === 1) waveHex = m3Primary(snapshot.m3Seed, dark);
        else if (mode >= 2) waveHex = "#38bdf8";
        else if (activeTheme.indexOf("claude") >= 0) waveHex = "#d97757";
        const wave = hexRgb(waveHex);
        const idle = enabled ? (dark ? 0.24 : 0.22) : 0.0;
        return [
            rippleState.x, rippleState.y, rippleState.time,
            bg[0], bg[1], bg[2],
            ink[0], ink[1], ink[2],
            wave[0], wave[1], wave[2],
            mode, idle, dark ? 1 : 0, enabled ? 1 : 0,
            0.52, 0.56, 0.45, 1.0,
            0.52, 0.56, 0.0, 1.5,
        ];
    }
    function pushRipple(snapshot, dark) {
        if (!Shaders || !rippleUniformId) return;
        try { Shaders.SetUniforms(rippleUniformId, rippleUniforms(snapshot, dark)); } catch (_e) { /* ignore */ }
    }
    function syncRipple(dark) {
        const snapshot = normalize(state.Get());
        pushRipple(snapshot, typeof dark === "boolean" ? dark : currentDark());
    }
    function triggerRipple(x, y) {
        rippleState.x = typeof x === "number" ? x : 0.52;
        rippleState.y = typeof y === "number" ? y : 0.58;
        rippleState.time = elapsedSec();
        syncRipple();
    }
    const IMPULSE_POINTS = [[0.52, 0.58], [0.34, 0.62], [0.66, 0.5], [0.46, 0.4], [0.6, 0.68]];
    let impulseIndex = 0;
    function scheduleImpulse() {
        if (disposed || typeof setTimeout !== "function") return;
        timer = setTimeout(function () {
            if (disposed) return;
            const pt = IMPULSE_POINTS[impulseIndex % IMPULSE_POINTS.length];
            impulseIndex += 1;
            if (normalize(state.Get()).rippleEnabled !== false) triggerRipple(pt[0], pt[1]);
            scheduleImpulse();
        }, 9000);
    }
    if (Shaders) {
        try { rippleShaderId = Shaders.Create(shadersSrc.ASCII_RIPPLE_WGSL); } catch (_e) { /* ignore */ }
        try { sliderShaderId = Shaders.Create(shadersSrc.COSMIC_SLIDER_WGSL); } catch (_e) { /* ignore */ }
    }

    const initialRaw = state.Get();
    const initial = normalize(initialRaw);
    syncThemes(initial);
    try { state.Set(initial); } catch (_e) { /* ignore */ }
    if (Shaders && rippleShaderId) {
        try {
            const values = rippleUniforms(initial, currentDark());
            rippleUniformId = Shaders.Uniforms(values);
            if (rippleUniformId) {
                rippleContrib = Shaders.SetWindowShader("content", {
                    shader: rippleShaderId,
                    uniformId: rippleUniformId,
                    clock: true,
                    order: 10,
                    pending: "unshaded",
                });
            } else {
                rippleContrib = Shaders.SetWindowShader("content", {
                    shader: rippleShaderId,
                    uniforms: values,
                    clock: true,
                    order: 10,
                    pending: "unshaded",
                });
            }
        } catch (_e) { /* ignore */ }
    }
    scheduleImpulse();

    if (state.Changed && typeof state.Changed.Connect === "function") {
        state.Changed.Connect((value) => {
            const next = normalize(value);
            syncThemes(next);
            pushRipple(next, currentDark());
            touch();
        });
    }
    const ThemeSvc = svc("Theme");
    if (ThemeSvc && ThemeSvc.Changed && typeof ThemeSvc.Changed.Connect === "function") {
        try { ThemeSvc.Changed.Connect(() => { syncRipple(); touch(); }); } catch (_e) { /* ignore */ }
    }
    function update(patch) {
        const before = normalize(state.Get());
        const delta = typeof patch === "function" ? patch(before) : (patch || {});
        const next = normalize(Object.assign({}, before, delta));
        if (delta.customColors) next.customColors = Object.assign({}, before.customColors, delta.customColors);
        if (delta.stages) next.stages = Object.assign({}, before.stages, delta.stages);
        try { state.Set(next); } catch (_e) { /* ignore */ }
        syncThemes(next);
        pushRipple(next, currentDark());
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

    // Clawd mascot perched right-aligned above the context bar / composer.
    ctx.AddSlot({
        id: "composer-mascot",
        at: "composer.before",
        order: 10,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-mascot-slot", (props && props.sessionId) || "", () => mascot.renderMascot(ui, ctx, snapshot, {
                placement: "composer",
                view: view,
                reducedMotion: Boolean(view && view.reducedMotion),
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                onPoke: (info) => {
                    const pts = IMPULSE_POINTS;
                    const idx = info && info.tickle ? 2 : ((info && info.count) || 0) % pts.length;
                    const pt = pts[idx % pts.length];
                    triggerRipple(pt[0], pt[1]);
                    touch();
                },
                onRedraw: touch,
                update: update,
            }));
        },
    });
    // Context bar + quota pill + /compact directly above the composer frame.
    ctx.AddSlot({
        id: "context-bar",
        at: "composer.before",
        order: 20,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-context-bar-slot", JSON.stringify(props || {}), () => contextBar.renderContextBar(ui, ctx, snapshot, Object.assign({}, props || {}, {
                view: view,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
            })));
        },
    });
    // Telemetry strip under the composer on the start screen.
    ctx.AddSlot({
        id: "composer-telemetry",
        at: "new-session.composer.after",
        order: 10,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-telemetry-slot", JSON.stringify(props || {}), () => telemetry.renderTelemetry(ui, ctx, snapshot, Object.assign({}, props || {}, {
                view: view,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
            })));
        },
    });
    // Compact telemetry pill + star reasoning-depth slider in the composer toolbar.
    ctx.AddSlot({
        id: "composer-telemetry-toolbar",
        at: "composer.toolbar",
        order: 55,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-telemetry-toolbar-slot", JSON.stringify(props || {}), () => telemetry.renderTelemetryToolbar(ui, ctx, snapshot, Object.assign({}, props || {}, { view: view })));
        },
    });
    ctx.AddSlot({
        id: "model-slider",
        at: "composer.toolbar",
        order: 60,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-slider-slot", (props && props.sessionId) || "", () => slider.renderModelSlider(ui, ctx, snapshot, {
                view: view,
                stateRef: state,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                onRedraw: touch,
                update: update,
            }));
        },
    });
    // Per-message telemetry capsule.
    ctx.AddSlot({
        id: "message-footer",
        at: "session.message.footer",
        order: 10,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            const extra = [props && props.messageId, props && props.model, props && props.inputTokens, props && props.outputTokens, props && props.steps].join(":");
            return memo(view, "excode-message-footer-slot", extra, () => messageFooter.renderMessageFooter(ui, ctx, snapshot, Object.assign({}, props || {}, { view: view })));
        },
    });
    // Overview / Models card on the home screen.
    ctx.AddSlot({
        id: "home-card",
        at: "home.main",
        order: 10,
        render: (view, props) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-home-card-slot", ((props && props.directory) || "") + ":" + homeCard.homeCardVersion(ctx), () => homeCard.renderHomeCard(ui, ctx, snapshot, Object.assign({}, props || {}, { view: view })));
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
    // Star reasoning-depth popover.
    ctx.AddPopover({
        id: "effort",
        title: copy("excode.effort.title", "Глубина рассуждений", "Reasoning depth"),
        width: 280,
        render: (view, popProps) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-effort-popover", "", () => slider.renderEffortPopover(ui, ctx, snapshot, Object.assign({}, popProps || {}, {
                view: view,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                shaderId: sliderShaderId,
                update: update,
                onRedraw: touch,
                stateRef: state,
            })));
        },
    });
    ctx.AddPopover({
        id: "excode-quota",
        title: copy("excode.quota.title", "HUD контекста и токенов", "Context & token HUD"),
        width: 320,
        render: (view, popProps) => {
            const ui = require("@opencode/ui");
            const snapshot = normalize(state.Get());
            return memo(view, "excode-quota-popover", "", () => contextBar.renderQuotaPopover(ui, ctx, snapshot, Object.assign({}, popProps || {}, {
                view: view,
                dark: view && typeof view.dark === "boolean" ? view.dark : undefined,
                update: update,
                onRedraw: touch,
            })));
        },
    });
    ctx.AddPanel({
        id: "excode-hub",
        title: "Claude Studio",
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
            { id: "excode-chat", title: copy("panel.tab.chat", "Чат", "Chat"), description: copy("panel.chatDesc", "Среда, контекст и состояние", "Environment, context and state") },
            { id: "excode-tools", title: copy("panel.tab.tools", "Инструменты", "Tools"), description: copy("panel.toolsDesc", "Авторотация, автопромпты и хаб", "Autorotation, autoprompts and hub") },
            { id: "excode-settings", title: copy("panel.tab.settings", "Настройки", "Settings"), description: copy("panel.subtitle", "Темы, скины и визуал", "Themes, skins and visuals") },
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
        keywords: "excode mascot clawd pixel",
        run: () => {
            const current = normalize(state.Get());
            update({ mascotEnabled: !current.mascotEnabled });
            return null;
        },
    });
    ctx.AddCommand({
        id: "toggle-ripple",
        title: copy("command.toggleRipple", "Переключить ASCII-фон", "Toggle ASCII backdrop"),
        description: copy("command.toggleRippleDesc", "Показать или скрыть интерактивный ASCII-фон с волнами", "Show or hide the interactive ASCII ripple backdrop"),
        group: copy("category.view", "Просмотр", "View"),
        keywords: "excode ripple ascii background shader matrix",
        run: () => {
            const current = normalize(state.Get());
            update({ rippleEnabled: !current.rippleEnabled });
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
    ctx.AddCommand({
        id: "compact-context",
        title: copy("command.compact", "Сжать контекст", "Compact context"),
        description: copy("command.compactDesc", "Вставить команду /compact в композер", "Insert the /compact command into the composer"),
        group: copy("category.session", "Сеанс", "Session"),
        keywords: "excode compact context compress",
        run: () => { common.compactComposer(ctx); return null; },
    });
    ctx.Disposing.Connect(() => {
        disposed = true;
        if (timer !== null && typeof clearTimeout === "function") {
            try { clearTimeout(timer); } catch (_e) { /* ignore */ }
        }
        timer = null;
        for (const c of themeContribs) if (c && typeof c.Withdraw === "function") { try { c.Withdraw(); } catch (_e) { /* ignore */ } }
        themeContribs = [];
        if (rippleContrib && typeof rippleContrib.Withdraw === "function") { try { rippleContrib.Withdraw(); } catch (_e) { /* ignore */ } }
        rippleContrib = null;
        if (Shaders) {
            if (rippleUniformId && typeof Shaders.ReleaseUniforms === "function") { try { Shaders.ReleaseUniforms(rippleUniformId); } catch (_e) { /* ignore */ } }
            rippleUniformId = null;
            if (rippleShaderId && typeof Shaders.Release === "function") { try { Shaders.Release(rippleShaderId); } catch (_e) { /* ignore */ } }
            if (sliderShaderId && typeof Shaders.Release === "function") { try { Shaders.Release(sliderShaderId); } catch (_e) { /* ignore */ } }
            rippleShaderId = null;
            sliderShaderId = null;
        }
    });
});
