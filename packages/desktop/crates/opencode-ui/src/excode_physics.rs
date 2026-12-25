//! Expressive physics primitives shared by Liquid Glass and Material You surfaces.
//!
//! All motion is driven by critically adjustable damped springs. Values are integrated in
//! fixed-size substeps so stiff presets stay stable even after long frame stalls.

#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping_ratio: f32,
}

impl Spring {
    pub const fn new(initial: f32, stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping_ratio,
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Advance the spring and return whether it is still moving.
    pub fn update(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let damping = 2.0 * self.damping_ratio * self.stiffness.sqrt();
        let mut remaining = dt;
        while remaining > f32::EPSILON {
            let step = remaining.min(0.004);
            let force = -self.stiffness * (self.value - self.target) - damping * self.velocity;
            self.velocity += force * step;
            self.value += self.velocity * step;
            remaining -= step;
        }
        let settled = (self.value - self.target).abs() < 0.001 && self.velocity.abs() < 0.001;
        if settled {
            self.value = self.target;
            self.velocity = 0.0;
        }
        !settled
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.001 && self.velocity.abs() < 0.001
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpringVec2 {
    pub x: Spring,
    pub y: Spring,
}

impl SpringVec2 {
    pub const fn new(initial: [f32; 2], stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            x: Spring::new(initial[0], stiffness, damping_ratio),
            y: Spring::new(initial[1], stiffness, damping_ratio),
        }
    }

    pub fn set_target(&mut self, target: [f32; 2]) {
        self.x.set_target(target[0]);
        self.y.set_target(target[1]);
    }

    pub fn update(&mut self, dt: f32) -> bool {
        let x = self.x.update(dt);
        let y = self.y.update(dt);
        x || y
    }

    pub fn value(&self) -> [f32; 2] {
        [self.x.value, self.y.value]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpringVec4 {
    pub c: [Spring; 4],
}

impl SpringVec4 {
    pub const fn new(initial: [f32; 4], stiffness: f32, damping_ratio: f32) -> Self {
        Self {
            c: [
                Spring::new(initial[0], stiffness, damping_ratio),
                Spring::new(initial[1], stiffness, damping_ratio),
                Spring::new(initial[2], stiffness, damping_ratio),
                Spring::new(initial[3], stiffness, damping_ratio),
            ],
        }
    }

    pub fn set_target(&mut self, target: [f32; 4]) {
        for (spring, value) in self.c.iter_mut().zip(target) {
            spring.set_target(value);
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        let mut moving = false;
        for spring in &mut self.c {
            moving |= spring.update(dt);
        }
        moving
    }

    pub fn value(&self) -> [f32; 4] {
        [self.c[0].value, self.c[1].value, self.c[2].value, self.c[3].value]
    }
}

pub const SPATIAL_PILL_STIFFNESS: f32 = 380.0;
pub const SPATIAL_PILL_DAMPING: f32 = 0.72;
pub const SPATIAL_PANEL_STIFFNESS: f32 = 300.0;
pub const SPATIAL_PANEL_DAMPING: f32 = 1.0;
pub const SHAPE_MORPH_STIFFNESS: f32 = 460.0;
pub const SHAPE_MORPH_DAMPING: f32 = 0.72;
pub const LIQUID_SMIN_STIFFNESS: f32 = 320.0;
pub const LIQUID_SMIN_DAMPING: f32 = 0.68;
pub const VELOCITY_STRETCH_STIFFNESS: f32 = 420.0;
pub const VELOCITY_STRETCH_DAMPING: f32 = 0.70;

/// Named spring presets (spec 3): initial value is zero.
pub const SPATIAL_PILL: Spring = Spring::new(0.0, SPATIAL_PILL_STIFFNESS, SPATIAL_PILL_DAMPING);
pub const SPATIAL_PANEL: Spring = Spring::new(0.0, SPATIAL_PANEL_STIFFNESS, SPATIAL_PANEL_DAMPING);
pub const SHAPE_MORPH: Spring = Spring::new(0.0, SHAPE_MORPH_STIFFNESS, SHAPE_MORPH_DAMPING);
pub const LIQUID_SMIN: Spring = Spring::new(0.0, LIQUID_SMIN_STIFFNESS, LIQUID_SMIN_DAMPING);
pub const VELOCITY_STRETCH: Spring = Spring::new(0.0, VELOCITY_STRETCH_STIFFNESS, VELOCITY_STRETCH_DAMPING);

pub const PILL_REST_RADIUS: f32 = 999.0;
pub const PRESSED_RADIUS: f32 = 12.0;

#[derive(Debug, Clone, Copy)]
pub struct LiquidPhysicsState {
    pub pos: SpringVec2,
    pub size: SpringVec2,
    pub stretch: SpringVec2,
    pub smin_k: Spring,
    pub corners_morph: SpringVec4,
    pub press: Spring,
    pub corners: [f32; 4],
}

impl LiquidPhysicsState {
    pub fn new() -> Self {
        Self {
            pos: SpringVec2::new([0.0, 0.0], SPATIAL_PILL_STIFFNESS, SPATIAL_PANEL_DAMPING),
            size: SpringVec2::new([1.0, 1.0], SPATIAL_PANEL_STIFFNESS, SPATIAL_PANEL_DAMPING),
            stretch: SpringVec2::new([1.0, 1.0], VELOCITY_STRETCH_STIFFNESS, VELOCITY_STRETCH_DAMPING),
            smin_k: Spring::new(0.0, LIQUID_SMIN_STIFFNESS, LIQUID_SMIN_DAMPING),
            corners_morph: SpringVec4::new(corners_for_radius(PILL_REST_RADIUS), SHAPE_MORPH_STIFFNESS, SHAPE_MORPH_DAMPING),
            press: Spring::new(0.0, SHAPE_MORPH_STIFFNESS, SHAPE_MORPH_DAMPING),
            corners: corners_for_radius(PILL_REST_RADIUS),
        }
    }

    pub fn set_pill_rest(&mut self, radius: f32) {
        self.corners = corners_for_radius(radius);
        self.corners_morph.set_target(self.corners);
    }

    pub fn set_pressed(&mut self, pressed: bool) {
        self.press.set_target(if pressed { 1.0 } else { 0.0 });
        self.corners_morph.set_target(if pressed {
            [PRESSED_RADIUS; 4]
        } else {
            self.corners
        });
    }

    pub fn set_rest_corners(&mut self, corners: [f32; 4]) {
        self.corners = corners;
        self.corners_morph.set_target(corners);
    }

    pub fn set_velocity(&mut self, vx: f32, vy: f32) {
        let [sx, sy] = area_preserving_stretch(vx, vy);
        self.stretch.x.set_target(sx);
        self.stretch.y.set_target(sy);
    }

    pub fn set_pressed_shape(&mut self, pressed: bool) {
        self.corners_morph.set_target(if pressed {
            [PRESSED_RADIUS; 4]
        } else {
            self.corners
        });
    }

    pub fn update(&mut self, dt: f32) -> bool {
        let mut moving = false;
        moving |= self.pos.update(dt);
        moving |= self.size.update(dt);
        moving |= self.stretch.update(dt);
        moving |= self.smin_k.update(dt);
        moving |= self.corners_morph.update(dt);
        moving |= self.press.update(dt);
        moving
    }

    pub fn is_settled(&self) -> bool {
        self.pos.x.is_settled()
            && self.pos.y.is_settled()
            && self.size.x.is_settled()
            && self.size.y.is_settled()
            && self.stretch.x.is_settled()
            && self.stretch.y.is_settled()
            && self.smin_k.is_settled()
            && self.corners_morph.c.iter().all(Spring::is_settled)
            && self.press.is_settled()
    }
}

impl Default for LiquidPhysicsState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn corners_for_radius(radius: f32) -> [f32; 4] {
    [radius; 4]
}

pub fn area_preserving_stretch(vx: f32, vy: f32) -> [f32; 2] {
    let speed = vx.hypot(vy);
    let elongation = (speed * 0.00035).clamp(0.0, 0.12);
    let along = 1.0 + elongation;
    let perp = 1.0 / along;
    if speed <= 0.001 {
        return [1.0, 1.0];
    }
    let nx = vx / speed;
    let ny = vy / speed;
    // Split the area-preserving axis scales along the velocity direction:
    // sx * sy = along^(nx²+ny²) * perp^(nx²+ny²) = along * perp = 1.
    let sx = along.powf(nx * nx) * perp.powf(ny * ny);
    let sy = perp.powf(nx * nx) * along.powf(ny * ny);
    [sx, sy]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut spring = Spring::new(0.0, 380.0, 0.72);
        spring.set_target(1.0);
        for _ in 0..600 {
            spring.update(1.0 / 60.0);
        }
        assert!((spring.value - 1.0).abs() < 0.001);
        assert!(spring.is_settled());
    }

    #[test]
    fn spring_is_stable_at_large_dt() {
        let mut spring = Spring::new(0.0, 460.0, 0.72);
        spring.set_target(1.0);
        for _ in 0..200 {
            spring.update(0.5);
        }
        assert!(spring.value.is_finite());
        assert!((spring.value - 1.0).abs() < 0.001);
        assert!(spring.velocity.abs() < 0.001);
    }

    #[test]
    fn underdamped_spring_overshoots() {
        let mut spring = Spring::new(0.0, 380.0, 0.72);
        spring.set_target(1.0);
        let mut peak = 0.0_f32;
        for _ in 0..600 {
            spring.update(1.0 / 240.0);
            peak = peak.max(spring.value);
        }
        assert!(peak > 1.001, "underdamped spring should overshoot, peak={peak}");
    }

    #[test]
    fn critically_damped_spring_does_not_overshoot() {
        let mut spring = Spring::new(0.0, 300.0, 1.0);
        spring.set_target(1.0);
        let mut peak = 0.0_f32;
        for _ in 0..2400 {
            spring.update(1.0 / 240.0);
            peak = peak.max(spring.value);
        }
        assert!(peak <= 1.0005, "critically damped spring overshot: {peak}");
    }

    #[test]
    fn squash_stretch_preserves_area() {
        for (vx, vy) in [(0.0, 0.0), (120.0, 0.0), (0.0, -900.0), (250.0, -700.0)] {
            let [sx, sy] = area_preserving_stretch(vx, vy);
            assert!((sx * sy - 1.0).abs() < 1e-3, "stretch must preserve area: {sx} * {sy}");
        }
    }

    #[test]
    fn spring_vec4_morphs_corners() {
        let mut corners = SpringVec4::new([999.0; 4], SHAPE_MORPH_STIFFNESS, SHAPE_MORPH_DAMPING);
        corners.set_target([12.0; 4]);
        for _ in 0..600 {
            corners.update(1.0 / 60.0);
        }
        assert!(corners.value().iter().all(|c| (*c - 12.0).abs() < 0.001));
    }
}
