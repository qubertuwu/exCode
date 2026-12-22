// eXCode "Глубина рассуждений" star-purple slider track.
// params: 0 = progress (0..1), 1 = active level, 2 = dark flag

fn hash11(n: f32) -> f32 {
    return fract(sin(n * 127.1 + 311.7) * 43758.5453123);
}

fn cosmic_gradient(t: f32) -> vec3<f32> {
    let c0 = vec3<f32>(0.180, 0.063, 0.396); // #2e1065
    let c1 = vec3<f32>(0.302, 0.420, 0.996); // #4d6bfe
    let c2 = vec3<f32>(0.486, 0.227, 0.929); // #7c3aed
    let c3 = vec3<f32>(0.753, 0.518, 0.988); // #c084fc
    let a = mix(c0, c1, clamp(t / 0.32, 0.0, 1.0));
    let b = mix(c1, c2, clamp((t - 0.32) / 0.34, 0.0, 1.0));
    let c = mix(c2, c3, clamp((t - 0.66) / 0.34, 0.0, 1.0));
    if (t < 0.32) {
        return a;
    }
    if (t < 0.66) {
        return b;
    }
    return c;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let size = max(u_rune.size, vec2<f32>(1.0));
    let px = in.uv * size;
    let time = u_rune.time;
    let progress = clamp(rune_param(0u), 0.0, 1.0);

    let card = vec3<f32>(0.106, 0.106, 0.141);
    var color = mix(card, vec3<f32>(1.0), 0.08);

    // Filled cosmic gradient
    let edge = 1.0 - smoothstep(progress - 0.006, progress + 0.006, in.uv.x);
    let grad_t = clamp(in.uv.x / max(progress, 0.001), 0.0, 1.0);
    let fill = cosmic_gradient(grad_t);
    color = mix(color, fill, edge);

    // Light sweep across the track
    let sweep_pos = fract(time * 0.14);
    let sweep = exp(-pow((in.uv.x - sweep_pos) / 0.07, 2.0)) * 0.12;
    color = color + vec3<f32>(0.80, 0.72, 1.0) * sweep * (0.35 + 0.65 * edge);

    // Twinkling stars
    var stars = vec3<f32>(0.0);
    for (var i: i32 = 0; i < 20; i = i + 1) {
        let fi = f32(i);
        let hx = hash11(fi + 0.31);
        let hy = hash11(fi * 1.73 + 4.17);
        let hphase = hash11(fi * 2.11 + 9.4);
        let hspeed = hash11(fi * 3.37 + 1.9);
        let sp = vec2<f32>(0.03 + hx * 0.94, 0.18 + hy * 0.64) * size;
        let d = length(px - sp);
        let tw = 0.5 + 0.5 * sin(time * (1.1 + hspeed * 2.4) + hphase * 6.2831);
        let core = smoothstep(1.6, 0.3, d);
        let halo = exp(-d / 3.4) * 0.55 + exp(-d / 8.0) * 0.18;
        let star_col = mix(vec3<f32>(0.961, 0.953, 1.0), vec3<f32>(0.847, 0.706, 0.996), hash11(fi + 7.7));
        stars = stars + star_col * ((core * 1.25 + halo) * (0.35 + 0.65 * tw));
    }
    color = color + stars * 0.75;

    // White round knob at progress with soft purple shadow/glow
    let knob_c = vec2<f32>(progress * size.x, size.y * 0.5);
    let kd = length(px - knob_c);
    let glow = exp(-pow(kd / 17.0, 2.0)) * 0.5;
    color = color + vec3<f32>(0.66, 0.48, 1.0) * glow;
    let shadow = exp(-pow(length(px - (knob_c + vec2<f32>(0.0, 2.5))) / 12.0, 2.0)) * 0.35;
    color = color - vec3<f32>(0.12, 0.05, 0.22) * shadow;
    let knob = smoothstep(13.4, 11.8, kd);
    color = mix(color, vec3<f32>(1.0), knob);

    return rune_from_srgb(vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
