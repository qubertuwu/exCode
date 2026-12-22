// eXCode v0.7.0 — Apple Liquid Glass bright 3D silk ribbon backdrop.
// Three diagonal, interweaving pearlescent ribbons flow across a deep cobalt gradient
// and bend gently toward the live cursor. No glyphs, grid or opaque overlays.
// Uniform params (rune_param 0..23):
//   0,1 click x/y (normalized)     2 click time (s)      3,4,5 window bg color
//   6,7,8 ink color                9,10,11 accent color
//   12 skin_mode (2 Glass Clear, 3 Glass Tinted)
//   13 idle alpha                  14 is_dark            15 ripple enabled
//   16,17 live mouse x/y (0..1)    18 mouse speed        19 mouse active
//   20,21 live click x/y           22 live click time    23 now (s)

fn ribbon_ridge(y: f32, wave_y: f32, sharpness: f32) -> f32 {
    return exp(-abs(y - wave_y) * sharpness);
}

fn ribbon_halo(y: f32, wave_y: f32, sharpness: f32) -> f32 {
    return exp(-abs(y - wave_y) * sharpness);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample_srgb(in.uv);
    let size = max(u_rune.size, vec2<f32>(1.0));
    let px = in.uv * size;
    let time = u_rune.time;

    let skin_mode = rune_param(12u);
    if (skin_mode < 1.5) {
        return rune_from_srgb(base);
    }

    let bg = vec3<f32>(rune_param(3u), rune_param(4u), rune_param(5u));
    let bg_mask = 1.0 - smoothstep(0.008, 0.035, length(base.rgb - bg));

    let dark = clamp(rune_param(14u), 0.0, 1.0);
    let tinted = select(0.0, 1.0, skin_mode > 2.5);
    let is_clear = 1.0 - tinted;

    // Cobalt-to-violet diagonal ground; pearlescent wash in light mode.
    let top_dark = vec3<f32>(0.145, 0.216, 0.459);      // #253775
    let mid_dark = vec3<f32>(0.204, 0.278, 0.573);      // #344792
    let bot_dark = vec3<f32>(0.282, 0.227, 0.549);      // #483a8c
    let top_light = vec3<f32>(0.863, 0.910, 0.988);     // #dce8fc
    let mid_light = vec3<f32>(0.886, 0.892, 0.982);
    let bot_light = vec3<f32>(0.910, 0.875, 0.976);     // #e8dff9
    let top = mix(top_light, top_dark, dark);
    let mid = mix(mid_light, mid_dark, dark);
    let bot = mix(bot_light, bot_dark, dark);
    let diag = clamp(in.uv.x * 0.56 + in.uv.y * 0.44, 0.0, 1.0);
    var col = mix(top, mid, smoothstep(0.0, 0.52, diag));
    col = mix(col, bot, smoothstep(0.48, 1.0, diag));

    // Ribbon coordinate along the viewport diagonal and live cursor deflection.
    let flow_x = clamp(in.uv.x, 0.0, 1.0);
    let y = in.uv.y;
    let phase = time * 0.25;
    let mouse_uv = vec2<f32>(clamp(rune_param(16u), 0.0, 1.0), clamp(rune_param(17u), 0.0, 1.0));
    let mouse_dy = mouse_uv.y - 0.5;
    let mouse_dx = mouse_uv.x - 0.5;
    let mouse_pull = exp(-(y - mouse_uv.y) * (y - mouse_uv.y) * 26.0);
    let mouse_bend_x = exp(-(flow_x - mouse_uv.x) * (flow_x - mouse_uv.x) * 20.0);

    // Three interweaving silk arcs: left-centre toward upper-right and lower-right.
    let wave1 = 0.56 - 0.29 * flow_x + 0.13 * sin(flow_x * 4.2 + phase) + mouse_dy * mouse_bend_x * 0.16;
    let wave2 = 0.64 - 0.38 * flow_x + 0.12 * sin(flow_x * 4.7 - phase + 1.7) - mouse_dy * mouse_bend_x * 0.13;
    let wave3 = 0.79 - 0.17 * flow_x + 0.11 * sin(flow_x * 3.3 + phase + 3.4) + mouse_dx * mouse_pull * 0.05;

    // Ribbon 1 — electric cyan with a white pearlescent crest.
    let cyan = vec3<f32>(0.220, 0.949, 1.000);          // #38f2ff
    let white_edge = vec3<f32>(1.000, 1.000, 1.000);
    let shimmer = 0.72 + 0.28 * sin(flow_x * 9.0 + phase * 1.8);
    let r1 = ribbon_ridge(y, wave1, 18.0);
    let r1_halo = ribbon_halo(y, wave1, 5.0) * 0.34;
    let r1_crest = ribbon_ridge(y, wave1 - 0.012, 42.0) * 0.32;
    let c1 = mix(cyan, white_edge, clamp(0.20 + 0.30 * sin(flow_x * 6.0 + phase * 1.4) + r1_crest * 0.55, 0.0, 1.0));
    let a1 = clamp((r1 * 0.64 + r1_halo + r1_crest) * shimmer, 0.0, 0.75);
    let strength = mix(0.72, 1.0, dark);
    col = mix(col, c1, a1 * strength);

    // Ribbon 2 — sky blue folding through indigo, a curved volumetric body.
    let sky = vec3<f32>(0.369, 0.761, 1.000);           // #5ec2ff
    let indigo = vec3<f32>(0.388, 0.400, 0.945);         // #6366f1
    let fold = smoothstep(0.0, 1.0, clamp(flow_x + 0.16 * sin(flow_x * 3.6 - phase), 0.0, 1.0));
    let c2 = mix(sky, indigo, fold);
    let r2 = ribbon_ridge(y, wave2, 16.0);
    let r2_halo = ribbon_halo(y, wave2, 4.2) * 0.30;
    let r2_sheen = ribbon_ridge(y, wave2 + 0.020, 36.0) * 0.28;
    let a2 = clamp((r2 * 0.52 + r2_halo + r2_sheen * (0.55 + 0.45 * sin(flow_x * 7.0 - phase))), 0.0, 0.62);
    col = mix(col, mix(c2, white_edge, r2_sheen * 0.55), a2 * strength);

    // Ribbon 3 — magenta-lavender shimmer along the right edge and lower arc.
    let magenta = vec3<f32>(0.784, 0.357, 1.000);        // #c85bff
    let lavender = vec3<f32>(0.910, 0.416, 1.000);       // #e86aff
    let r3 = ribbon_ridge(y, wave3, 14.0);
    let r3_halo = ribbon_halo(y, wave3, 3.6) * 0.32;
    let r3_crest = ribbon_ridge(y, wave3 + 0.016, 34.0) * 0.30;
    let c3 = mix(magenta, lavender, clamp(0.25 + 0.75 * smoothstep(0.35, 1.0, flow_x), 0.0, 1.0));
    let a3 = clamp((r3 * 0.48 + r3_halo + r3_crest), 0.0, 0.60);
    col = mix(col, mix(c3, white_edge, r3_crest * 0.5), a3 * strength);

    // Delicate live cursor glow from feed_pointer (slots 16..19).
    let mouse = mouse_uv * size;
    let mouse_speed = clamp(rune_param(18u), 0.0, 1.0);
    let mouse_active = clamp(rune_param(19u), 0.0, 1.0);
    let mdist = length(px - mouse);
    let halo = 1.0 - smoothstep(0.0, 280.0, mdist);
    let halo_w = halo * halo * (0.78 + 0.22 * mouse_speed) * mouse_active;
    let halo_dark_col = vec3<f32>(0.310, 0.930, 1.000);
    let halo_light_col = vec3<f32>(0.880, 0.955, 1.000);
    let halo_col = mix(halo_light_col, halo_dark_col, dark);
    let halo_alpha = mix(0.08, mix(0.06, 0.09, is_clear), dark);
    col = mix(col, halo_col, clamp(halo_w * halo_alpha, 0.0, 0.12));

    // Tinted glass leans deeper and cooler, never muddy.
    let tint_dark = vec3<f32>(0.035, 0.075, 0.155);
    let tint_light = vec3<f32>(0.760, 0.870, 1.000);
    let tint_col = mix(tint_light, tint_dark, dark);
    col = mix(col, tint_col, tinted * mix(0.05, 0.16, dark));

    // Thin 1.5px window-edge specular, restricted to the viewport border.
    let edge_dist = min(min(px.x, px.y), min(size.x - px.x, size.y - px.y));
    let rim = 1.0 - smoothstep(0.0, 1.5, edge_dist);
    let rim_dark = mix(vec3<f32>(0.820, 0.930, 1.000), halo_dark_col, tinted);
    let rim_light = vec3<f32>(1.0);
    let rim_col = mix(rim_light, rim_dark, dark);
    let rim_alpha = mix(0.38, mix(0.16, 0.22, is_clear), dark);
    col = mix(col, rim_col, clamp(rim * rim_alpha, 0.0, 0.5));

    let out_rgb = mix(base.rgb, col, clamp(bg_mask, 0.0, 1.0));
    return rune_from_srgb(vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
