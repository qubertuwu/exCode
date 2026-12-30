// Physical 3D iOS 26 / OriginOS 7 Liquid Glass SDF optical lens shader:
//   - Quarter-circle convex glass meniscus profile with pronounced 3D optical bevel
//   - True Snell's law refraction + convex interior lens magnification driven live by IOR (1.00..2.20)
//   - True 7-tap Cauchy spectral RGB dispersion driven live by dispersion (0..100%)
//   - Living shimmering glass edges: gliding specular catchlight + delicate pearlescent rim iridescence
//   - Smooth liquid-droplet press ripple & specular shift on click/hover
//   - Premultiplied-alpha aware + region-clamped mirror UV sampling (zero atlas bleed)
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
    // Optics: [dark_01, tinted_01, ior, dispersion_01].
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

fn mirror_in_region(raw: vec2<f32>, reg: vec4<f32>) -> vec2<f32> {
    let lo = clamp(reg.xy, vec2<f32>(0.0), vec2<f32>(1.0));
    let hi = max(clamp(reg.zw, vec2<f32>(0.0), vec2<f32>(1.0)), lo + vec2<f32>(1e-4));
    let span = hi - lo;
    let rel = (raw - lo) / span;
    let mx = select(rel.x, -rel.x, rel.x < 0.0);
    let my = select(rel.y, -rel.y, rel.y < 0.0);
    let m = clamp(
        vec2<f32>(select(mx, 2.0 - mx, mx > 1.0), select(my, 2.0 - my, my > 1.0)),
        vec2<f32>(0.0),
        vec2<f32>(1.0),
    );
    return lo + m * span;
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

    let dark_01 = clamp(u.fx2.x, 0.0, 1.0);
    let tinted_01 = clamp(u.fx2.y, 0.0, 1.0);
    let is_dark = dark_01 > 0.5;
    let ior = select(1.52, clamp(u.fx2.z, 1.0, 2.2), u.fx2.z > 0.5);
    let disp_param = clamp(u.fx2.w, 0.0, 1.0);
    let optical_on = smoothstep(1.0, 1.03, ior);
    let inv_place = 1.0 / max(u.place.zw, vec2<f32>(1.0));

    // Fast path when optical shader is disabled or IOR == 1.00 (flat frosted glass).
    if (optical_on <= 0.001) {
        let base_uv = mirror_in_region((screen - u.place.xy) * inv_place, u.region);
        let s = textureSampleLevel(blurred, smp, base_uv, 0.0);
        return vec4<f32>(clamp(s.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(s.a, 0.0, 1.0)) * cov;
    }

    // Analytical finite-difference outward SDF normal.
    let eps = 0.75;
    let nx = sd_rounded(p + vec2<f32>(eps, 0.0), half, i.radii) - sd_rounded(p - vec2<f32>(eps, 0.0), half, i.radii);
    let ny = sd_rounded(p + vec2<f32>(0.0, eps), half, i.radii) - sd_rounded(p - vec2<f32>(0.0, eps), half, i.radii);
    let n_len = length(vec2<f32>(nx, ny));
    let n = select(vec2<f32>(0.0, -1.0), vec2<f32>(nx, ny) / n_len, n_len > 1e-5);

    let ior_norm = clamp((ior - 1.0) / 0.42, 0.0, 2.85);
    let ior_eff = 1.0 + (ior - 1.0) * 1.65;
    let press = clamp(u.fx.w, 0.0, 1.0);

    let min_half = min(half.x, half.y);
    let min_r = min(min(i.radii.x, i.radii.y), min(i.radii.z, i.radii.w));
    let is_pill = (min_half <= 38.0) || (min_r >= min_half * 0.82);

    // Smooth liquid-glass press ripple radiating from pointer (only near the pressed element).
    var fluid_wave = 0.0;
    var local_press = 0.0;
    if (press > 0.005 && (u.fx.y > 0.0 || u.fx.z > 0.0)) {
        let wave_d = length(screen - u.fx.yz);
        let reach = max(max(half.x, half.y) * 1.4, 140.0);
        let prox = exp(-(wave_d * wave_d) / (reach * reach));
        local_press = press * prox;
        fluid_wave = sin(wave_d * 0.075 - u.fx.x * 8.0) * exp(-wave_d / 130.0) * local_press;
    }

    // Pronounced thick-glass convex meniscus bevel: sharp crystal-clear center + real edge lens
    // refraction that bends background lines cleanly at the rim.
    let bezel = clamp(min_half * select(0.32, 0.58, is_pill), select(14.0, 10.0, is_pill), select(26.0, 24.0, is_pill));
    let depth = max(-d, 0.0);
    let t = clamp(depth / bezel, 0.0, 1.0);
    let bevel_curve = (1.0 - t) * (1.0 - t * 0.25);
    let sin_i = bevel_curve * select(0.88, 0.94, is_pill);
    let sin_t = sin_i / ior_eff;
    let cos_i = sqrt(max(0.002, 1.0 - sin_i * sin_i));
    let cos_t = sqrt(max(0.002, 1.0 - sin_t * sin_t));
    let snell_deflect = clamp((sin_i / cos_i) - (sin_t / cos_t), 0.0, 2.85);
    let glass_h = min(min_half * select(0.54, 0.88, is_pill), select(25.0, 32.0, is_pill))
        * (1.0 + 0.22 * local_press + 0.14 * fluid_wave);

    // Convex interior lens magnification driven directly by IOR.
    let dome_norm = p / max(half, vec2<f32>(1.0));
    let r_sq = clamp(dot(dome_norm, dome_norm), 0.0, 1.0);
    let dome_weight = smoothstep(0.0, bezel * 0.85, depth);
    let dome_disp_px = -dome_norm * (1.0 - r_sq * 0.32)
        * (min_half * select(0.055, 0.20, is_pill))
        * ior_norm
        * (1.0 + 0.18 * local_press)
        * dome_weight;

    let base_shift = -n * (glass_h * snell_deflect) + dome_disp_px;

    // Physical 7-tap Cauchy spectral dispersion strictly from refracted backdrop samples.
    let rim_factor = mix(0.36, 1.0, smoothstep(bezel * 1.35, 0.0, depth));
    let disp = clamp(
        disp_param * select(0.80, 1.0, is_pill) * mix(1.0, 0.72, tinted_01) * (1.0 + 0.18 * local_press),
        0.0,
        1.0,
    ) * rim_factor;

    var premul_rgb = vec3<f32>(0.0);
    var a = 1.0;
    if (disp <= 0.004) {
        let raw_uv = (screen + base_shift - u.place.xy) * inv_place;
        let s = textureSampleLevel(blurred, smp, mirror_in_region(raw_uv, u.region), 0.0);
        premul_rgb = s.rgb;
        a = s.a;
    } else {
        var wsum = vec3<f32>(0.0);
        for (var k = 0; k < 7; k += 1) {
            let f = f32(k) / 6.0;
            let w = vec3<f32>(1.0 - f, 1.0 - abs(2.0 * f - 1.0), f);
            let raw_uv = (screen + base_shift * (1.0 + (f - 0.5) * 2.8 * disp) - u.place.xy) * inv_place;
            let s = textureSampleLevel(blurred, smp, mirror_in_region(raw_uv, u.region), 0.0);
            premul_rgb += w * s.rgb;
            wsum += w;
            if (k == 3) {
                a = s.a;
            }
        }
        premul_rgb = premul_rgb / max(wsum, vec3<f32>(1e-4));
    }

    // Subtle crystal optical contrast inside dark Clear glass so floating elements separate crisply.
    if (is_dark && tinted_01 < 0.5) {
        premul_rgb = premul_rgb * 0.90;
    }

    // Physical Schlick Fresnel across the curved meniscus bevel (concentrated near the rim so
    // narrow pills keep a deep, crystal-clear center instead of a milky grey wash).
    let f0_ratio = (ior_eff - 1.0) / (ior_eff + 1.0);
    let f0 = f0_ratio * f0_ratio;
    let fresnel = (f0 + (1.0 - f0) * pow(1.0 - cos_i, 5.0)) * smoothstep(1.0, 1.08, ior);
    let env_tint = select(vec3<f32>(0.97, 0.99, 1.0), vec3<f32>(0.88, 0.94, 1.0), is_dark);
    let fresnel_amt = fresnel * select(0.22, 0.15, is_dark) * mix(1.0, 0.58, tinted_01);

    // Signature iOS 26 / OriginOS 7 thick-glass meniscus lighting + living gliding rim shimmer:
    let light_dir = normalize(vec2<f32>(-0.58, -0.81));
    let shadow_dir = -light_dir;
    let light_facing = max(dot(n, light_dir), 0.0);
    let shadow_facing = max(dot(n, shadow_dir), 0.0);
    let glint_arc = pow(light_facing, 2.2);
    let bounce_arc = pow(shadow_facing, 2.4);

    // Dark internal-refraction groove just inside the outer bright rim (bright -> dark -> bright = 3D glass).
    let groove_mask = smoothstep(bezel * 0.72, 2.6, depth) * smoothstep(0.6, 3.2, depth);
    let groove_dark = groove_mask * (0.14 + 0.14 * shadow_facing) * select(0.95, 1.0, is_dark) * optical_on;
    premul_rgb = premul_rgb * (1.0 - groove_dark);

    // Living gliding glass-edge shimmer ("переливающиеся края"):
    // Two counter-gliding specular light lobes + delicate pearlescent iridescence strictly on the 2.2px curved rim.
    let rim_angle = atan2(n.y, n.x);
    let el_phase = dot(i.rect.xy, vec2<f32>(0.0027, 0.0019));
    let t_flow = u.fx.x * 0.85 + el_phase;
    let shimmer_a = pow(0.5 + 0.5 * cos(rim_angle - t_flow), 5.0);
    let shimmer_b = pow(0.5 + 0.5 * cos(rim_angle + t_flow * 0.65 + 2.4), 6.0);
    let rim_band = smoothstep(2.4, 0.0, depth);
    let shimmer_wave = (shimmer_a * 0.72 + shimmer_b * 0.45) * rim_band * optical_on;

    // Refined pearlescent liquid-crystal iridescence (ice cyan -> pearl white -> soft orchid, never neon green).
    let irid_phase = rim_angle * 1.5 - t_flow * 1.15;
    let irid_tint = mix(
        vec3<f32>(0.72, 0.90, 1.00), // crisp ice-cyan pearl
        mix(
            vec3<f32>(0.90, 0.80, 1.00), // soft orchid-lavender pearl
            vec3<f32>(1.00, 0.94, 0.88), // warm champagne glint
            0.5 + 0.5 * sin(irid_phase + 2.0),
        ),
        0.5 + 0.5 * cos(irid_phase),
    );
    let shimmer_strength = select(0.32, 0.44, is_pill) * (0.45 + 0.55 * disp_param) * (1.0 + 0.45 * local_press);
    let shimmer_amt = shimmer_wave * shimmer_strength;

    // Crisp outer glass specular catchlight + wide curved inner meniscus refraction glow.
    let spec_primary = smoothstep(1.9, 0.0, depth) * glint_arc * select(0.68, 0.84, is_pill) * optical_on;
    let bevel_glow_top = smoothstep(bezel * 0.36, 0.0, depth) * pow(light_facing, 1.8) * select(0.14, 0.18, is_pill) * optical_on;
    let spec_bounce = smoothstep(1.8, 0.0, depth) * bounce_arc * select(0.34, 0.48, is_pill) * optical_on;
    let bevel_glow_bot = smoothstep(bezel * 0.30, 0.0, depth) * pow(shadow_facing, 2.2) * select(0.07, 0.10, is_pill) * optical_on;
    let micro_edge = smoothstep(1.1, 0.0, depth) * select(0.045, 0.055, is_dark) * optical_on;
    let top_curve = sat(-dome_norm.y) * select(0.024, 0.018, is_dark) * optical_on;

    // Cursor-reactive liquid specular shift & smooth press caustic glow (localized to hovered rim).
    var ptr_glow = 0.0;
    if (u.fx.y > 0.0 || u.fx.z > 0.0) {
        let ptr_d = screen - u.fx.yz;
        let ptr_r = max(min_half * 1.6, 56.0);
        let ptr_falloff = exp(-dot(ptr_d, ptr_d) / (ptr_r * ptr_r));
        let ptr_dir = normalize(ptr_d + vec2<f32>(0.0001));
        let bevel_sheen = smoothstep(bezel * 0.58, 0.0, depth) * pow(max(dot(n, -ptr_dir), 0.0), 2.2) * ptr_falloff * (0.24 + 0.34 * local_press);
        ptr_glow = (ptr_falloff * (0.025 + 0.12 * local_press) + bevel_sheen + max(fluid_wave, 0.0) * 0.22) * optical_on;
    }

    let white_hl = sat(spec_primary + bevel_glow_top + spec_bounce + bevel_glow_bot + micro_edge + top_curve + ptr_glow);
    let refl_a = sat(fresnel_amt + white_hl + shimmer_amt);
    let refl_rgb = env_tint * fresnel_amt + vec3<f32>(1.0) * white_hl + irid_tint * shimmer_amt;

    let out_rgb = premul_rgb * (1.0 - refl_a * 0.35) + refl_rgb * (1.0 - premul_rgb * 0.28);
    let out_a = sat(a + refl_a * (1.0 - a));

    return vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), out_a) * cov;
}
