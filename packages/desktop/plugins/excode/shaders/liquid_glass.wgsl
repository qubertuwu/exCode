// eXCode v0.8.0 — Apple Liquid Glass procedural wallpaper (macOS 26 Tahoe palette).
// Shared sample_bg() matches GLASS_PANEL_WGSL in crates/opencode-ui/src/excode_fx.rs:
// deep sapphire/azure/indigo in dark, airy pearlescent pale blue in light. No user photo.
// Uniform params (rune_param 0..23):
//   0,1 click x/y (normalized)     2 click time (s)      3,4,5 window bg color
//   6,7,8 ink color                9,10,11 accent color
//   12 skin_mode (2 Glass Clear, 3 Glass Tinted)
//   13 idle alpha                  14 is_dark            15 ripple enabled
//   16,17 live mouse x/y (0..1)    18 mouse speed        19 mouse active
//   20,21 live click x/y           22 live click time    23 now (s)

fn sample_bg(uv: vec2<f32>, time: f32, dark: f32) -> vec3<f32> {
    let p = uv * vec2<f32>(1.7777778, 1.0);
    let t = time * 0.04;
    let sx = sin(p.y * 2.1 + t * 1.1) * 0.14;
    let sy = cos(p.x * 1.8 - t * 0.9) * 0.11;
    let q = p + vec2<f32>(sx, sy);
    let w1 = 0.5 + 0.5 * sin(q.x * 2.2 + q.y * 3.0 + t * 0.8);
    let w2 = 0.5 + 0.5 * sin(q.x * 3.7 - q.y * 2.4 - t * 0.6 + 1.9);
    let w3 = 0.5 + 0.5 * cos(q.x * 1.5 + q.y * 4.1 + t * 0.5 + 0.7);
    let diag = clamp(uv.x * 0.58 + uv.y * 0.42, 0.0, 1.0);
    let dark_top = vec3<f32>(0.020, 0.055, 0.165);
    let dark_mid = vec3<f32>(0.045, 0.155, 0.430);
    let dark_bot = vec3<f32>(0.095, 0.070, 0.360);
    let light_top = vec3<f32>(0.835, 0.905, 0.990);
    let light_mid = vec3<f32>(0.760, 0.865, 0.985);
    let light_bot = vec3<f32>(0.905, 0.880, 0.985);
    let top = mix(light_top, dark_top, dark);
    let mid = mix(light_mid, dark_mid, dark);
    let bot = mix(light_bot, dark_bot, dark);
    var col = mix(top, mid, smoothstep(0.0, 0.55, diag));
    col = mix(col, bot, smoothstep(0.48, 1.0, diag));
    let cyan = mix(vec3<f32>(0.86, 0.95, 1.0), vec3<f32>(0.13, 0.62, 0.99), dark);
    let violet = mix(vec3<f32>(0.96, 0.87, 1.0), vec3<f32>(0.38, 0.32, 0.96), dark);
    col = col + cyan * pow(clamp(w1 * 0.65 + w2 * 0.35, 0.0, 1.0), 2.2) * mix(0.08, 0.20, dark);
    col = col + violet * pow(clamp(w2 * 0.55 + w3 * 0.45, 0.0, 1.0), 2.6) * mix(0.07, 0.17, dark);
    let ribbon_y = 0.50 + 0.16 * sin(q.x * 2.0 + t * 0.9) + 0.05 * sin(q.x * 4.6 - t * 0.5);
    let ribbon = exp(-abs(q.y - ribbon_y) * 7.5);
    let ribbon_col = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.38, 0.78, 1.0), dark);
    col = col + ribbon_col * ribbon * mix(0.10, 0.11, dark);
    let hl = exp(-length((uv - vec2<f32>(0.18, 0.12)) * vec2<f32>(1.2, 1.6)) * 3.2);
    let hl_col = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.50, 0.78, 1.0), dark);
    col = col + hl_col * hl * mix(0.12, 0.13, dark);
    return clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample_srgb(in.uv);
    let skin_mode = rune_param(12u);
    if (skin_mode < 1.5) {
        return rune_from_srgb(base);
    }
    let bg = vec3<f32>(rune_param(3u), rune_param(4u), rune_param(5u));
    let bg_mask = 1.0 - smoothstep(0.008, 0.035, length(base.rgb - bg));
    let dark = clamp(rune_param(14u), 0.0, 1.0);
    let col = sample_bg(in.uv, u_rune.time, dark);
    let out_rgb = mix(base.rgb, col, clamp(bg_mask, 0.0, 1.0));
    return rune_from_srgb(vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
