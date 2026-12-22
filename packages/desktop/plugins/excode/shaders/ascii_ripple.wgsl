// eXCode interactive ASCII / matrix ripple background.
// Uniform params (rune_param 0..15):
//  0,1 click x/y (normalized)   2 click time (s)     3,4,5 bg color
//  6,7,8 ink color              9,10,11 wave color
//  12 skin_mode (0 ascii, 1 m3, 2 liquid glass)
//  13 idle_alpha                14 is_dark           15 ripple_enabled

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

fn ascii_field(px: vec2<f32>, uv: vec2<f32>, time: f32) -> vec4<f32> {
    let cell_w = 7.0;
    let cell_h = 15.0;
    let cell = vec2<f32>(floor(px.x / cell_w), floor(px.y / cell_h));
    let local = vec2<f32>(fract(px.x / cell_w), fract(px.y / cell_h));
    let gx = floor(local.x * cell_w) - 1.0;
    let gy = floor(local.y * cell_h) - 4.0;
    let col = u32(max(cell.x, 0.0));
    let row = u32(max(cell.y, 0.0));
    let tick = u32(floor(time * 2.0));
    let idx = cell_hash(col, row, tick) % 20u;
    var glyph = 0.0;
    if (gx >= 0.0 && gx < 5.0 && gy >= 0.0 && gy < 7.0) {
        glyph = glyph_bit(idx, u32(gy), u32(gx));
    }

    let drift = vec2<f32>(time * 8.0, time * 1.5);
    let cloud = cloud_fbm((px + drift) / 100.0);
    let cloud_clear = 0.22 + 0.78 * smoothstep(0.32, 0.68, cloud);

    let center = vec2<f32>(rune_param(0u), rune_param(1u)) * u_rune.size;
    let click_time = rune_param(2u);
    let ripple_on = rune_param(15u);
    let dt = select(max(0.0, time - click_time), (time - 6.0 * floor(time / 6.0)), click_time <= 0.0001);
    let dist = length(px - center);
    let radius = dt * 320.0;
    let ring = exp(-pow((dist - radius) / 48.0, 2.0)) * exp(-dt * 0.85);
    let wave_val = ring * (0.65 + 0.35 * sin(dist * 0.08 - dt * 14.0)) * ripple_on;

    let idle_alpha = rune_param(13u);
    let alpha = clamp((idle_alpha * cloud_clear + wave_val * 0.65) * glyph, 0.0, 0.92);

    let ink = vec3<f32>(rune_param(6u), rune_param(7u), rune_param(8u));
    let wave = vec3<f32>(rune_param(9u), rune_param(10u), rune_param(11u));
    let color = mix(ink, wave, clamp(wave_val * 1.4, 0.0, 1.0));
    return vec4<f32>(color, alpha);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base = rune_sample_srgb(in.uv);
    let px = in.uv * u_rune.size;
    let time = u_rune.time;

    let bg = vec3<f32>(rune_param(3u), rune_param(4u), rune_param(5u));
    let bg_dist = length(base.rgb - bg);
    let bg_mask = 1.0 - smoothstep(0.025, 0.12, bg_dist);

    let skin_mode = rune_param(12u);
    let is_dark = rune_param(14u);
    let wave_col = vec3<f32>(rune_param(9u), rune_param(10u), rune_param(11u));

    let ripple_on = rune_param(15u);
    let center = vec2<f32>(rune_param(0u), rune_param(1u)) * u_rune.size;
    let click_time = rune_param(2u);
    let dt = select(max(0.0, time - click_time), (time - 6.0 * floor(time / 6.0)), click_time <= 0.0001);
    let dist = length(px - center);
    let ring = exp(-pow((dist - dt * 320.0) / 48.0, 2.0)) * exp(-dt * 0.85);
    let wave_val = ring * (0.65 + 0.35 * sin(dist * 0.08 - dt * 14.0)) * ripple_on;

    var out_rgb = base.rgb;

    // Original / Claude ASCII matrix
    if (skin_mode < 0.5) {
        let glyph = ascii_field(px, in.uv, time);
        out_rgb = mix(out_rgb, glyph.rgb, glyph.a * bg_mask);
    }

    // Material You tonal ambient glow
    if (skin_mode >= 0.5 && skin_mode < 1.5) {
        let corner = length(in.uv - vec2<f32>(0.15, 0.08));
        let glow = (1.0 - smoothstep(0.0, 0.85, corner)) * 0.04;
        let pulse = glow + wave_val * 0.015;
        out_rgb = mix(out_rgb, wave_col, clamp(pulse, 0.0, 0.06) * bg_mask);
    }

    // Apple Liquid Glass aurora + icy matrix + top specular
    if (skin_mode >= 1.5) {
        let top = mix(vec3<f32>(0.0314, 0.0706, 0.1412), vec3<f32>(0.929, 0.957, 0.988), 1.0 - is_dark);
        let bottom = mix(vec3<f32>(0.0549, 0.1176, 0.2275), vec3<f32>(0.863, 0.910, 0.973), 1.0 - is_dark);
        let deep = mix(top, bottom, clamp(in.uv.y, 0.0, 1.0));
        out_rgb = mix(out_rgb, deep, bg_mask);

        let band_a = sin(in.uv.x * 3.4 + time * 0.11) * 0.5 + 0.5;
        let band_b = sin(in.uv.x * 2.1 - in.uv.y * 1.7 + time * 0.07 + 1.3) * 0.5 + 0.5;
        let aurora_mix = clamp(band_a * band_b, 0.0, 1.0);
        let aurora = mix(vec3<f32>(0.220, 0.741, 0.973), vec3<f32>(0.506, 0.549, 0.973), inverseSqrt(1.0 + in.uv.y * in.uv.y));
        out_rgb = mix(out_rgb, aurora, 0.07 * aurora_mix * bg_mask);

        let glyph = ascii_field(px, in.uv, time);
        let icy = mix(vec3<f32>(0.72, 0.86, 1.0), vec3<f32>(0.86, 0.94, 1.0), 1.0 - is_dark);
        out_rgb = mix(out_rgb, icy, glyph.a * 0.55 * bg_mask);

        let spec = (1.0 - smoothstep(0.0, 0.015, in.uv.y)) * 0.08;
        out_rgb = out_rgb + spec * bg_mask;
    }

    return rune_from_srgb(vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base.a));
}
