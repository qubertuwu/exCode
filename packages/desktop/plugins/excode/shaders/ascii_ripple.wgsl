// eXCode interactive ASCII ripple / Material You / Apple Liquid Glass backdrop.
// Uniform params (rune_param 0..23):
//  0,1 click x/y (normalized)   2 click time (s)     3,4,5 bg color
//  6,7,8 ink color              9,10,11 wave color
//  12 skin_mode (0 Original, 1 Material You, 2 Glass Clear, 3 Glass Tinted)
//  13 idle_alpha                14 is_dark           15 ripple_enabled
//  16,17 live mouse x/y         18 mouse speed       19 mouse active
//  20,21 live click x/y         22 live click time   23 now (s)

fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn cloud_fbm(p: vec2<f32>) -> f32 {
    let v = vnoise(p) * 0.5
        + vnoise(p * 2.03 + vec2<f32>(17.3, 9.1)) * 0.25
        + vnoise(p * 4.11 + vec2<f32>(3.7, 27.9)) * 0.125;
    return v / 0.875;
}

fn cell_hash(col: u32, row: u32, tick: u32) -> u32 {
    var h = col * 374761393u + row * 668265263u + tick * 2246822519u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    h = h ^ (h >> 16u);
    return h;
}

fn glyph_bit(idx: u32, row: u32, col: u32) -> f32 {
    var glyphs = array<u32, 140>(
    14u, 17u, 19u, 21u, 25u, 17u, 14u, 4u, 12u, 4u, 4u, 4u, 4u, 14u,
    14u, 17u, 1u, 2u, 4u, 8u, 31u, 30u, 1u, 1u, 14u, 1u, 1u, 30u,
    2u, 6u, 10u, 18u, 31u, 2u, 2u, 31u, 16u, 30u, 1u, 1u, 17u, 14u,
    6u, 8u, 16u, 30u, 17u, 17u, 14u, 31u, 1u, 2u, 4u, 8u, 8u, 8u,
    14u, 17u, 17u, 14u, 17u, 17u, 14u, 14u, 17u, 17u, 15u, 1u, 2u, 12u,
    14u, 17u, 17u, 31u, 17u, 17u, 17u, 30u, 17u, 17u, 30u, 17u, 17u, 30u,
    14u, 17u, 16u, 16u, 16u, 17u, 14u, 30u, 17u, 17u, 17u, 17u, 17u, 30u,
    31u, 16u, 16u, 30u, 16u, 16u, 31u, 31u, 16u, 16u, 30u, 16u, 16u, 16u,
    0u, 4u, 4u, 31u, 4u, 4u, 0u, 0u, 4u, 4u, 0u, 4u, 4u, 0u,
    0u, 0u, 0u, 0u, 0u, 4u, 4u, 1u, 1u, 2u, 4u, 8u, 16u, 16u
    );
    let bits = glyphs[(idx * 7u + row) % 140u];
    let bit = (bits >> (4u - col)) & 1u;
    return f32(bit);
}

fn ascii_field(px: vec2<f32>, time: f32, tick_speed: f32) -> vec4<f32> {
    let cell_w = 7.0;
    let cell_h = 15.0;
    let cell = vec2<f32>(floor(px.x / cell_w), floor(px.y / cell_h));
    let local = vec2<f32>(fract(px.x / cell_w), fract(px.y / cell_h));
    let gx = floor(local.x * cell_w) - 1.0;
    let gy = floor(local.y * cell_h) - 4.0;
    let col = u32(max(cell.x, 0.0));
    let row = u32(max(cell.y, 0.0));
    let tick = u32(floor(time * tick_speed));
    let idx = cell_hash(col, row, tick) % 20u;
    var glyph = 0.0;
    if (gx >= 0.0 && gx < 5.0 && gy >= 0.0 && gy < 7.0) {
        glyph = glyph_bit(idx, u32(gy), u32(gx));
    }
    let drift = vec2<f32>(time * 8.0, time * 1.5);
    let cloud = cloud_fbm((px + drift) / 100.0);
    let cloud_clear = 0.22 + 0.78 * smoothstep(0.32, 0.68, cloud);
    return vec4<f32>(vec3<f32>(1.0), cloud_clear * glyph);
}

fn sdRoundedBox(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - b + vec2<f32>(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0))) - r;
}

fn sdfNormal(p: vec2<f32>, b: vec2<f32>, r: f32) -> vec2<f32> {
    let e = 1.0;
    let dx = sdRoundedBox(p + vec2<f32>(e, 0.0), b, r) - sdRoundedBox(p - vec2<f32>(e, 0.0), b, r);
    let dy = sdRoundedBox(p + vec2<f32>(0.0, e), b, r) - sdRoundedBox(p - vec2<f32>(0.0, e), b, r);
    let n = vec2<f32>(dx, dy);
    let len = length(n);
    if (len < 1e-8) {
        return vec2<f32>(0.0, 0.0);
    }
    return n / len;
}

fn atmosphere(uv: vec2<f32>, time: f32, dark: f32) -> vec3<f32> {
    let top = mix(vec3<f32>(0.922, 0.949, 0.988), vec3<f32>(0.024, 0.055, 0.122), dark);
    let bottom = mix(vec3<f32>(0.835, 0.898, 0.973), vec3<f32>(0.047, 0.106, 0.212), dark);
    var col = mix(top, bottom, clamp(uv.y, 0.0, 1.0));
    let c1 = vec2<f32>(0.22 + 0.10 * sin(time * 0.11), 0.24 + 0.08 * cos(time * 0.13));
    let c2 = vec2<f32>(0.78 + 0.09 * cos(time * 0.09), 0.32 + 0.10 * sin(time * 0.12));
    let c3 = vec2<f32>(0.55 + 0.12 * sin(time * 0.07 + 1.7), 0.82 + 0.06 * cos(time * 0.10));
    let s1 = exp(-pow(length(uv - c1) / 0.42, 2.0)) * 0.11;
    let s2 = exp(-pow(length(uv - c2) / 0.46, 2.0)) * 0.11;
    let s3 = exp(-pow(length(uv - c3) / 0.38, 2.0)) * 0.11;
    col = mix(col, vec3<f32>(0.220, 0.741, 0.973), s1);
    col = mix(col, vec3<f32>(0.388, 0.400, 0.945), s2);
    col = mix(col, vec3<f32>(0.659, 0.333, 0.969), s3);
    let pearl = exp(-pow(length(uv - vec2<f32>(0.38, 0.18)) / 0.3, 2.0)) * 0.08 * (1.0 - dark);
    col = col + vec3<f32>(1.0, 0.98, 0.96) * pearl;
    return col;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample_srgb(in.uv);
    let size = max(u_rune.size, vec2<f32>(1.0));
    let px = in.uv * size;
    let time = u_rune.time;

    let bg = vec3<f32>(rune_param(3u), rune_param(4u), rune_param(5u));
    let bg_dist = length(base.rgb - bg);
    let bg_mask = 1.0 - smoothstep(0.025, 0.12, bg_dist);

    let skin_mode = rune_param(12u);
    let is_dark = rune_param(14u);
    let ink = vec3<f32>(rune_param(6u), rune_param(7u), rune_param(8u));
    let wave_col = vec3<f32>(rune_param(9u), rune_param(10u), rune_param(11u));
    let ripple_on = rune_param(15u);

    let mouse = vec2<f32>(rune_param(16u), rune_param(17u)) * size;
    let mouse_speed = clamp(rune_param(18u), 0.0, 1.5);
    let mouse_active = clamp(rune_param(19u), 0.0, 1.0);
    let click_center = vec2<f32>(rune_param(20u), rune_param(21u)) * size;
    let click_time = rune_param(22u);
    let mdist = length(px - mouse);
    let cursor_wake = exp(-pow(mdist / 155.0, 2.0)) * (0.55 + 0.45 * clamp(mouse_speed, 0.0, 1.0)) * mouse_active;

    let dt_click = select(max(0.0, time - click_time), time - 6.0 * floor(time / 6.0), click_time <= 0.0001);
    let click_dist = length(px - click_center);
    let click_ring = exp(-pow((click_dist - dt_click * 340.0) / 48.0, 2.0)) * exp(-dt_click * 0.85) * ripple_on;

    var out_rgb = base.rgb;

    // 0 · Original / Claude Studio ASCII matrix + live cursor shimmer + click ripple
    if (skin_mode < 0.5) {
        let glyph = ascii_field(px, time, 2.0 + cursor_wake * 3.0);
        let shimmer = sin(mdist * 0.07 - time * 8.0) * 0.5 + 0.5;
        let wave_val = clamp(click_ring * (0.65 + 0.35 * sin(click_dist * 0.08 - dt_click * 14.0)), 0.0, 1.0);
        let wake_col = mix(ink, wave_col, clamp(cursor_wake * (0.35 + 0.45 * shimmer) + wave_val * 0.8, 0.0, 1.0));
        let idle_alpha = rune_param(13u);
        let alpha = clamp((idle_alpha * glyph.a + cursor_wake * glyph.a * 0.65 + wave_val * glyph.a * 0.85) * bg_mask, 0.0, 0.92);
        let field_col = mix(ink, wake_col, clamp(cursor_wake * 0.9 + wave_val, 0.0, 1.0));
        let field = vec4<f32>(field_col, alpha);
        out_rgb = mix(out_rgb, field.rgb, field.a);
    }

    // 1 · Material You tonal ambient glow
    if (skin_mode >= 0.5 && skin_mode < 1.5) {
        let corner = length(in.uv - vec2<f32>(0.15, 0.08));
        let glow = (1.0 - smoothstep(0.0, 0.85, corner)) * 0.04;
        let pulse = glow + cursor_wake * 0.03 + click_ring * 0.025;
        out_rgb = mix(out_rgb, wave_col, clamp(pulse, 0.0, 0.08) * bg_mask);
    }

    // 2/3 · Apple Liquid Glass (Clear = 2, Tinted = 3)
    if (skin_mode >= 1.5) {
        let is_clear = select(0.0, 1.0, skin_mode < 2.5);
        var glass = atmosphere(in.uv, time, is_dark);

        // icy ASCII grid beneath the glass
        let grid = ascii_field(px, time, 1.4);
        let icy_ink = mix(vec3<f32>(0.16, 0.36, 0.62), vec3<f32>(0.72, 0.86, 1.0), is_dark);
        glass = mix(glass, icy_ink, grid.a * 0.35);

        // live cursor halo
        glass = glass + vec3<f32>(0.58, 0.80, 1.0) * exp(-pow(mdist / 260.0, 2.0)) * 0.08 * mouse_active;

        // click ripple in glass
        let ripple_glow = exp(-pow((click_dist - dt_click * 340.0) / 60.0, 2.0)) * exp(-dt_click * 0.85) * ripple_on;
        glass = glass + vec3<f32>(0.55, 0.78, 1.0) * ripple_glow * 0.16;

        // physical rounded glass frame: refraction, dispersion, Fresnel rim and glare
        let center = size * 0.5;
        let half_size = vec2<f32>(size.x * 0.44, size.y * 0.42);
        let frame_r = 30.0;
        let p = px - center;
        let sd = sdRoundedBox(p, half_size, frame_r);
        let thickness = select(18.0, 32.0, is_clear > 0.5);
        let edge_depth = clamp(-sd, 0.0, thickness);
        let inside = select(0.0, 1.0, sd < 0.0);
        let u = 1.0 - edge_depth / thickness;
        let rise = sqrt(max(1.0 - u * u, 0.0));
        let n = sdfNormal(p, half_size, frame_r);
        let ior = select(1.35, 1.5, is_clear > 0.5);
        let refract = (1.0 - 1.0 / ior) * rise;
        let offset = n * refract * thickness * 0.14;
        let delta = offset / size;
        let ch_r = rune_sample_srgb(in.uv + delta * 0.98).rgb;
        let ch_g = rune_sample_srgb(in.uv + delta).rgb;
        let ch_b = rune_sample_srgb(in.uv + delta * 1.02).rgb;
        let refracted = vec3<f32>(ch_r.r, ch_g.g, ch_b.b);
        let refract_mask = inside * smoothstep(0.0, 1.0, edge_depth / thickness + 0.001) * bg_mask;
        glass = mix(glass, refracted, refract_mask * select(0.42, 0.62, is_clear > 0.5));

        // chromatic rim dispersion
        let edge_factor = inside * (1.0 - smoothstep(0.0, thickness, edge_depth));
        let theta_L = atan2(mouse.y - center.y, mouse.x - center.x);
        let theta_n = atan2(p.y, p.x);
        let glare = pow(0.5 + 0.5 * sin((theta_n - theta_L) * 2.0), 3.0) * (0.55 + 0.45 * mouse_active);
        let fresnel = pow(edge_factor, 4.0);
        let rim_clear = vec3<f32>(0.98, 0.99, 1.0);
        let rim_tint = vec3<f32>(0.22, 0.74, 0.97);
        let rim_col = mix(rim_tint, rim_clear, is_clear);
        let rim_strength = select(0.35, 0.62, is_clear > 0.5);
        glass = glass + rim_col * fresnel * (rim_strength + glare * 0.7) * bg_mask;
        let chroma_r = exp(-pow(abs(edge_depth - thickness * 0.18) / 3.0, 2.0)) * 0.10 * is_clear;
        let chroma_b = exp(-pow(abs(edge_depth - thickness * 0.36) / 3.0, 2.0)) * 0.10 * is_clear;
        glass = glass + vec3<f32>(1.0, 0.25, 0.22) * chroma_r * inside * bg_mask;
        glass = glass + vec3<f32>(0.22, 0.55, 1.0) * chroma_b * inside * bg_mask;

        // inner dark edge for crisp separation
        let rim_shade = exp(-edge_depth / 7.0) * inside * select(0.34, 0.18, is_clear > 0.5);
        glass = glass * (1.0 - rim_shade);

        // Tinted variant: denser, matte, mild diffuse accent tint
        if (is_clear < 0.5) {
            glass = mix(glass, vec3<f32>(0.055, 0.13, 0.26), 0.34 * bg_mask);
            glass = glass + vec3<f32>(0.22, 0.74, 0.97) * 0.08 * bg_mask;
        } else {
            glass = mix(glass, vec3<f32>(0.86, 0.93, 1.0), 0.10 * bg_mask);
        }

        // top specular highlight
        let spec = (1.0 - smoothstep(0.0, 0.02, in.uv.y)) * 0.10;
        glass = glass + vec3<f32>(1.0) * spec;
        out_rgb = mix(out_rgb, glass, bg_mask);
    }

    return rune_from_srgb(vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
