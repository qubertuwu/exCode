// eXCode v0.5.0 — Apple Liquid Glass velvet mesh backdrop.
// Clean, calm gradient with three soft colour fields and a delicate cursor glow.
// No glyphs, no grid, no white bands or overlays on top of content.
// Uniform params (rune_param 0..23):
//   0,1 click x/y (normalized)     2 click time (s)      3,4,5 window bg color
//   6,7,8 ink color                9,10,11 accent color
//   12 skin_mode (2 Glass Clear, 3 Glass Tinted)
//   13 idle alpha                  14 is_dark            15 ripple enabled
//   16,17 live mouse x/y (0..1)    18 mouse speed        19 mouse active
//   20,21 live click x/y           22 live click time    23 now (s)

fn mesh_soft(uv: vec2<f32>, center: vec2<f32>, radius: f32) -> f32 {
    let d = length(uv - center) / max(radius, 0.001);
    let f = clamp(1.0 - d, 0.0, 1.0);
    return f * f * (3.0 - 2.0 * f);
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
    let bg_mask = 1.0 - smoothstep(0.025, 0.12, length(base.rgb - bg));

    let dark = clamp(rune_param(14u), 0.0, 1.0);
    let tinted = select(0.0, 1.0, skin_mode > 2.5);
    let is_clear = 1.0 - tinted;

    // Aspect-corrected normalized space for soft, round colour fields.
    let aspect = size.x / size.y;
    let uv = vec2<f32>(in.uv.x * aspect, in.uv.y);

    // Velvet base gradient.
    let top_dark = vec3<f32>(0.027, 0.051, 0.102);      // #070d1a
    let bot_dark = vec3<f32>(0.043, 0.082, 0.157);      // #0b1528
    let top_light = vec3<f32>(0.910, 0.941, 0.988);     // #e8f0fc
    let bot_light = vec3<f32>(0.863, 0.906, 0.969);     // #dce7f7
    let top = mix(top_light, top_dark, dark);
    let bot = mix(bot_light, bot_dark, dark);
    let grad_t = smoothstep(0.0, 1.0, clamp(in.uv.y, 0.0, 1.0));
    var col = mix(top, bot, grad_t);

    // Three drifting mesh blobs. Slow, gentle motion only.
    let c1 = vec2<f32>(0.22 * aspect + 0.025 * sin(time * 0.11), 0.24 + 0.02 * cos(time * 0.13));
    let c2 = vec2<f32>(0.79 * aspect + 0.025 * cos(time * 0.09), 0.34 + 0.025 * sin(time * 0.12));
    let c3 = vec2<f32>(0.52 * aspect + 0.03 * sin(time * 0.07 + 1.7), 0.84 + 0.02 * cos(time * 0.10));

    let b1 = mesh_soft(uv, c1, 0.62);
    let b2 = mesh_soft(uv, c2, 0.68);
    let b3 = mesh_soft(uv, c3, 0.58);

    let azure_a = vec3<f32>(0.114, 0.306, 0.847);       // #1d4ed8
    let azure_b = vec3<f32>(0.055, 0.647, 0.914);       // #0ea5e9
    let indigo_a = vec3<f32>(0.388, 0.400, 0.945);      // #6366f1
    let violet_b = vec3<f32>(0.486, 0.227, 0.929);      // #7c3aed
    let teal_a = vec3<f32>(0.008, 0.518, 0.780);        // #0284c7

    let light_blue = vec3<f32>(0.576, 0.773, 0.992);    // #93c5fd
    let light_violet = vec3<f32>(0.769, 0.710, 0.992);  // #c4b5fd
    let light_sky = vec3<f32>(0.729, 0.902, 0.992);     // #bae6fd

    let blob1 = mix(light_blue, mix(azure_a, azure_b, 0.55 + 0.35 * sin(time * 0.08)), 0.35 + 0.65 * dark);
    let blob2 = mix(light_violet, mix(indigo_a, violet_b, 0.5 + 0.4 * cos(time * 0.07)), 0.32 + 0.68 * dark);
    let blob3 = mix(light_sky, teal_a, 0.30 + 0.70 * dark);

    let a1 = mix(0.28, 0.22, dark) * b1;
    let a2 = mix(0.22, 0.18, dark) * b2;
    let a3 = mix(0.25, 0.16, dark) * b3;

    col = mix(col, blob1, clamp(a1, 0.0, 0.5));
    col = mix(col, blob2, clamp(a2, 0.0, 0.5));
    col = mix(col, blob3, clamp(a3, 0.0, 0.5));

    // Delicate live cursor glow from feed_pointer (slots 16..19).
    let mouse = vec2<f32>(rune_param(16u), rune_param(17u)) * size;
    let mouse_speed = clamp(rune_param(18u), 0.0, 1.0);
    let mouse_active = clamp(rune_param(19u), 0.0, 1.0);
    let mdist = length(px - mouse);
    let halo = 1.0 - smoothstep(0.0, 280.0, mdist);
    let halo_w = halo * halo * (0.78 + 0.22 * mouse_speed) * mouse_active;
    let halo_dark_col = vec3<f32>(0.490, 0.827, 0.988); // #7dd3fc
    let halo_light_col = vec3<f32>(0.850, 0.945, 1.000);
    let halo_col = mix(halo_light_col, halo_dark_col, dark);
    let halo_alpha = mix(0.08, mix(0.06, 0.09, is_clear), dark);
    col = mix(col, halo_col, clamp(halo_w * halo_alpha, 0.0, 0.12));

    // Tinted glass leans slightly deeper and cooler, never muddy.
    let tint_dark = vec3<f32>(0.055, 0.118, 0.224);
    let tint_light = vec3<f32>(0.760, 0.870, 1.000);
    let tint_col = mix(tint_light, tint_dark, dark);
    col = mix(col, tint_col, tinted * mix(0.06, 0.14, dark));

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
