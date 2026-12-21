// eXCode (`plugins/excode`): the isolated eXCode module's window half — a Lane A Psychoscript
// skeleton hot-reloaded under `--plugin-hot`. Phase 1 registers the module's metadata and its
// persistent state only; every later stage plugs into the extension points marked below, so no
// upstream Rust/JS file changes when a stage lands. Nothing is contributed yet on purpose: with
// no commands or panels the plugin stays dormant-silent and its prebaked record stays empty.
//
// Stage plan (one stage per later change, each behind its own extension point):
//   themes       OllieCode palettes      docs/excode/olliecode-themes.json
//   skins        skin presets over themes
//   mascot       pixel mascot + animations docs/excode/claude-studio-spec.md
//   gateway      server/gateway bridge   docs/excode/fork-setup.md
//   autoprompts  OllieCode autoprompt scheme docs/excode/olliecode-spec.md
//   hub          skills/MCP index panel  docs/excode/neyroseti-spec.md

const plugin = require("@opencode/plugin");

module.exports = plugin.defineWindow((ctx) => {
    const Store = ctx.GetService("Store");

    // The module's metadata: the one place later stages read the eXCode identity from.
    const META = {
        id: "excode",
        version: "0.1.0",
        stages: ["themes", "skins", "mascot", "gateway", "autoprompts", "hub"],
    };

    // eXCode's persistent state, kept across launches. Later stages extend this shape instead of
    // adding state to upstream files; the `state` store is declared in `plugin.toml`.
    const state = Store.Value("state", {
        enabled: true,
        version: META.version,
        stages: {},
    });

    // Extension points for the stages above (added when the stage lands, never before):
    //   themes       ctx.AddTheme({ ... })             — palette contributions
    //   skins        ctx.AddTheme({ ... }) / AddPanel  — skin presets over the themes
    //   mascot       ctx.AddPanel({ ... })             — mascot surface and its animations
    //   gateway      ctx.AddMcpTool({ ... })           — gateway/MCP bridge
    //   autoprompts  ctx.AddCommand({ ... })           — autoprompt commands reading `state`
    //   hub          ctx.AddPanel({ ... })             — the eXCode hub panel
    //
    // `META` and `state` are read from those points; they are the module's only Phase 1 payload,
    // and the setup deliberately contributes nothing until a stage lands.
    void META;
    void state;
});
