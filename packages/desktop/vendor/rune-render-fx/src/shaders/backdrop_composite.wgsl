// Physical Liquid Glass backdrop composite shader aligned with `ziuus/liquid-glass`:
//   - C1-continuous zero-slope bevel profile (1.0 - smoothstep(0.0, 1.0, t)) — zero bezel kink
//   - 7-tap Cauchy spectral dispersion with mirror UV clamping (no edge stretching)
//   - Physical Schlick Fresnel (F0 = 0.04, IOR ~ 1.5) — zero milky washout
//   - Directional 1.0px specular meniscus glint strictly from top-left key light (-0.45, -0.65)
//   - Zero artificial 360° borders, zero opposite fill lobe, zero idle-burning rim shimmer
// Prepended with `clip.wgsl`.

struct Globals {
    viewport: vec2<f32>,
    pad: vec2<f32>,
    flags: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(3) var<uniform> projection: vec4<f32>;
@group(1) @binding(0) var blurred: texture_2d<f32>;
@group(1) @binding(1) var smp: sampler;

struct Level {
    w: vec4<f32>,
    region: vec4<f32>,
    map: vec4<f32>,
    place: vec4<f32>,
    // Animation: [time_sec, pointer_x_phys_px, pointer_y_phys_px, press].
    fx: vec4<f32>,
    // Tone: [dark_01, tinted_01, reserved, reserved].
    fx2: vec4<f32>,
};
@group(1) @binding(2) var<uniform> u: Level;

struct In {
    @builtin(vertex_index) vi: u32,
    @location(0) rect: vec4<f32>,
    @location(1) radii: vec4<f32>,
    @location(2) fill: vec4<f32>,
    @location(6) clip: vec4<f32>,
    @location(7) fade: vec4<u32>,
};

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) radii: vec4<f32>,
    @location(2) @interpolate(flat) alpha: f32,
    @location(3) @interpolate(flat) clip: vec4<f32>,
    @location(4) @interpolate(flat) fade: vec4<u32>,
};

@vertex
fn vs(i: In) -> Out {
    let corner = vec2<f32>(f32(i.vi & 1u), f32(i.vi >> 1u));
    var lo = i.rect.xy - vec2<f32>(1.0);
    var hi = lo + (i.rect.zw + vec2<f32>(2.0));
    let clip_finite = all((bitcast<vec4<u32>>(i.clip) & vec4<u32>(0x7F800000u)) < vec4<u32>(0x71000000u));
    let quad_finite = all((bitcast<vec4<u32>>(vec4<f32>(lo, hi)) & vec4<u32>(0x7F800000u)) < vec4<u32>(0x71000000u));
    if (clip_finite && quad_finite) {
        if (i.clip.z <= i.clip.x || i.clip.w <= i.clip.y) {
            hi = lo;
        } else {
            lo = max(lo, i.clip.xy - vec2<f32>(1.0));
            hi = min(hi, i.clip.zw + vec2<f32>(1.0));
            if (hi.x <= lo.x || hi.y <= lo.y) {
                hi = lo;
            }
        }
    }
    let p = select(lo, hi, corner > vec2<f32>(0.5));
    let size_px = select(g.viewport, projection.zw, projection.z > 0.0);
    let local = p - projection.xy;
    var o: Out;
    o.pos = vec4<f32>(local.x / size_px.x * 2.0 - 1.0, 1.0 - local.y / size_px.y * 2.0, 0.0, 1.0);
    o.rect = i.rect;
    o.radii = i.radii;
    o.alpha = i.fill.a;
    o.clip = i.clip;
    o.fade = i.fade;
    return o;
}

fn sat(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

fn mirror_uv(raw: vec2<f32>) -> vec2<f32> {
    let mx = select(raw.x, -raw.x, raw.x < 0.0);
    let my = select(raw.y, -raw.y, raw.y < 0.0);
    return clamp(
        vec2<f32>(select(mx, 2.0 - mx, mx > 1.0), select(my, 2.0 - my, my > 1.0)),
        vec2<f32>(0.001),
        vec2<f32>(0.999),
    );
}

@fragment
fn fs(i: Out) -> @location(0) vec4<f32> {
    let screen = i.pos.xy + projection.xy;
    let half = i.rect.zw * 0.5;
    let p = screen - (i.rect.xy + half);
    let d = sd_rounded(p, half, i.radii);
    let cov = clamp(0.5 - d, 0.0, 1.0) * clip_alpha_stops(screen, i.clip, i.fade, g.flags.zw) * i.alpha;
    if (cov <= 0.0001) {
        return vec4<f32>(0.0);
    }

    // Analytical finite-difference outward SDF normal.
    let eps = 0.75;
    let nx = sd_rounded(p + vec2<f32>(eps, 0.0), half, i.radii) - sd_rounded(p - vec2<f32>(eps, 0.0), half, i.radii);
    let ny = sd_rounded(p + vec2<f32>(0.0, eps), half, i.radii) - sd_rounded(p - vec2<f32>(0.0, eps), half, i.radii);
    let n_len = length(vec2<f32>(nx, ny));
    let n = select(vec2<f32>(0.0, -1.0), vec2<f32>(nx, ny) / n_len, n_len > 1e-5);

    let dark_01 = clamp(u.fx2.x, 0.0, 1.0);
    let tinted_01 = clamp(u.fx2.y, 0.0, 1.0);
    let is_dark = dark_01 > 0.5;
    let ior = select(1.52, clamp(u.fx2.z, 1.0, 2.2), u.fx2.z > 0.5);
    let disp_param = clamp(u.fx2.w, 0.0, 1.0);
    let ior_scale = clamp((ior - 1.0) / 0.52, 0.0, 2.3);
    let press = clamp(u.fx.w, 0.0, 1.0);

    // Compact pills get deeper cylindrical lensing; larger panels get restrained plate-glass optics.
    let min_half = min(half.x, half.y);
    let min_r = min(min(i.radii.x, i.radii.y), min(i.radii.z, i.radii.w));
    let is_pill = (min_half <= 34.0) || (min_r >= min_half * 0.82);

    // Fluid liquid-glass press ripple radiating from the pointer.
    var fluid_wave = 0.0;
    if (press > 0.005 && (u.fx.y > 0.0 || u.fx.z > 0.0)) {
        let wave_d = length(screen - u.fx.yz);
        fluid_wave = sin(wave_d * 0.085 - u.fx.x * 7.5) * exp(-wave_d / 150.0) * press;
    }

    // C1-continuous zero-slope bezel profile (`1.0 - smoothstep(0.0, 1.0, t)`):
    // flat derivatives at both t=0 and t=1 eliminate bezel boundary kinks.
    let bezel = clamp(min_half * select(0.28, 0.52, is_pill), 8.0, 22.0);
    let thickness = min(min_half * select(0.42, 0.68, is_pill), 26.0) * ior_scale * (1.0 + 0.26 * press + 0.14 * fluid_wave);
    let depth = max(-d, 0.0);
    let t = clamp(depth / bezel, 0.0, 1.0);
    let lens_profile = 1.0 - smoothstep(0.0, 1.0, t);

    // Gentle plano-convex interior dome magnification (matches ziuus/liquid-glass dome_curve = 0.045).
    let dome_norm = p / max(half, vec2<f32>(1.0));
    let r_sq = clamp(dot(dome_norm, dome_norm), 0.0, 1.0);
    let dome_weight = smoothstep(0.0, bezel * 1.4, depth);
    let dome_disp_px = -dome_norm * (1.0 - r_sq * 0.45)
        * (min_half * select(0.025, 0.045, is_pill))
        * ior_scale
        * (1.0 + 0.22 * press)
        * dome_weight;

    let base_shift = -n * (thickness * lens_profile) + dome_disp_px;
    let inv_place = 1.0 / max(u.place.zw, vec2<f32>(1.0));

    // Smooth 7-tap spectral Cauchy dispersion along the refractive bevel rim with mirror UV clamp.
    let rim_factor = smoothstep(bezel * 1.2, 0.0, depth);
    let disp_gain = disp_param / 0.22;
    let disp = clamp(select(0.11, 0.15, is_pill) * disp_gain * mix(1.0, 0.55, tinted_01) * (1.0 + 0.20 * press), 0.0, 0.34) * rim_factor;
    var rgb = vec3<f32>(0.0);
    var wsum = vec3<f32>(0.0);
    var a = 1.0;
    for (var k = 0; k < 7; k += 1) {
        let f = f32(k) / 6.0; // 0 = red end, 1 = blue end
        let w = vec3<f32>(1.0 - f, 1.0 - abs(2.0 * f - 1.0), f);
        let raw_uv = (screen + base_shift * (1.0 + (f - 0.5) * 2.0 * disp) - u.place.xy) * inv_place;
        let s = textureSampleLevel(blurred, smp, mirror_uv(raw_uv), 0.0);
        rgb += w * s.rgb;
        wsum += w;
        if (k == 3) {
            a = s.a;
        }
    }
    rgb = rgb / max(wsum, vec3<f32>(1e-4));

    // Physical Schlick Fresnel from live IOR across the curved meniscus bevel.
    let slope = (1.0 - t) * select(0.76, 0.88, is_pill);
    let cos_theta = sqrt(max(0.0, 1.0 - slope * slope));
    let f0_ratio = (ior - 1.0) / (ior + 1.0);
    let f0 = f0_ratio * f0_ratio;
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - cos_theta, 5.0);
    let env_tint = select(vec3<f32>(0.97, 0.99, 1.0), vec3<f32>(0.84, 0.90, 1.0), is_dark);
    rgb = mix(rgb, env_tint, fresnel * select(0.38, 0.34, is_dark) * mix(1.0, 0.65, tinted_01));

    // Directional illumination strictly from top-left key light (-0.45, -0.65).
    // Zero artificial 360° stroke, zero opposite bottom-right fake rim, zero idle shimmer.
    let light_dir = normalize(vec2<f32>(-0.45, -0.65));
    let shadow_dir = -light_dir;
    let light_facing = max(dot(n, light_dir), 0.0);
    let shadow_facing = max(dot(n, shadow_dir), 0.0);
    let glint_power = pow(light_facing, 1.8);

    // Subtle directional bottom-right meniscus occlusion (only on shadow-facing bevel edge).
    let shadow_ao = smoothstep(bezel * 0.45, 0.0, depth) * shadow_facing * select(0.12, 0.08, is_dark);
    rgb = rgb * (1.0 - shadow_ao);

    // Crisp crystalline specular meniscus glint strictly along the lit top-left perimeter.
    let spec_line = smoothstep(1.8, 0.0, depth) * glint_power * select(0.72, 0.88, is_pill);

    // Cursor-reactive liquid specular sheen & caustic ripple on hover/press.
    var ptr_glow = 0.0;
    if (u.fx.y > 0.0 || u.fx.z > 0.0) {
        let ptr_d = screen - u.fx.yz;
        let ptr_r = max(min_half * 2.4, 80.0);
        let ptr_falloff = exp(-dot(ptr_d, ptr_d) / (ptr_r * ptr_r));
        let ptr_dir = normalize(ptr_d + vec2<f32>(0.0001));
        let bevel_sheen = smoothstep(bezel * 0.65, 0.0, depth) * pow(max(dot(n, -ptr_dir), 0.0), 2.2) * ptr_falloff * (0.24 + 0.32 * press);
        ptr_glow = ptr_falloff * (0.06 + 0.16 * press) + bevel_sheen + max(fluid_wave, 0.0) * 0.18;
    }

    // Screen-blend directional specular glint + cursor highlight without grey clipping.
    let total_hl = sat(spec_line + ptr_glow);
    rgb = vec3<f32>(1.0) - (vec3<f32>(1.0) - rgb) * (1.0 - total_hl * a);

    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), a) * cov;
}
