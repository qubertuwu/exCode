//! Desktop host adapter for `opencode-feature-egg` (`features/egg`).
//!
//! On `wasm32`, the 3D `wgpu` pin board, Brick Breaker game, and Web Audio synth are omitted to
//! keep `app_bg.wasm` lean; only the static new-session wordmark and a zero-sized `EGG` slot
//! remain so `view::draft` and `view::mod` work identically without `opencode-feature-egg`.

use opencode_kernel::Slot;

pub(crate) static EGG: Slot<Egg> = Slot::new();

#[cfg(not(target_arch = "wasm32"))]
mod native {
    pub use opencode_feature_egg::*;

    use opencode_kernel::{CommandEntry, Feature, KernelBuilder};

    use super::EGG;
    use crate::{App, Route};

    impl opencode_feature_egg::EggHost for App {
        fn egg(&self) -> &Egg {
            // Untracked: egg frames step and draw without the view running; `egg::poll` says when
            // the view must rebuild.
            self.kernel.slots.untracked(&EGG)
        }

        fn egg_mut(&mut self) -> &mut Egg {
            self.kernel.slots.get_mut(&EGG)
        }

        fn is_draft_route(&self) -> bool {
            matches!(&*self.route, Route::Draft(_))
        }

        fn interface_sounds(&self) -> bool {
            self.settings.sounds.interface
        }

        fn focus_composer(&mut self) {
            self.composer.focused = true;
        }

        fn is_gpu_renderer(&self) -> bool {
            self.active_renderer().is_gpu()
        }
    }

    /// Kernel feature registration for the new-session Easter egg.
    pub struct EggFeature;

    impl Feature<App> for EggFeature {
        fn id(&self) -> &'static str {
            "feature.egg"
        }

        fn register(&self, builder: &mut KernelBuilder<App>) {
            builder.register_slot(&EGG);
            builder.add_command(
                CommandEntry::from_key(
                    "egg.play",
                    opencode_i18n::key!("rune.egg.play"),
                    crate::commands::order::EGG_PLAY,
                    |s, tx| run_play_command(s, tx),
                )
                .when(|s| can_play_command(s)),
            );
            builder.schedule(crate::tick::stage::INGEST_LOCAL, "egg.poll", |s, now, tx| {
                poll(s, now, tx)
            });
            builder.add_visibility("egg.visibility", |s, shown, tx| visibility(s, shown, tx));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod web {
    use opencode_kernel::{Feature, KernelBuilder};

    use super::EGG;
    use crate::App;

    #[derive(Default)]
    pub struct Egg;

    /// Kernel feature registration for the no-op browser wordmark slot.
    pub struct EggFeature;

    impl Feature<App> for EggFeature {
        fn id(&self) -> &'static str {
            "feature.egg"
        }

        fn register(&self, builder: &mut KernelBuilder<App>) {
            builder.register_slot(&EGG);
        }
    }

    pub mod view {
        use opencode_ui::palette::Pal;
        use rune::{El, el, row};

        use crate::App;

        /// The flat new-session OpenCode wordmark (`new-session/view.tsx:105-113`,
        /// `features/egg/src/view.rs`), without the interactive Easter egg.
        pub fn wordmark(_s: &App, p: &Pal, width: f32, top: Option<f32>, _dark: bool) -> El {
            let width = f64::from(if width > 0.0 { width } else { 1280.0 });
            let span = 0.8 * (width - 48.0).min(720.0);
            let content = (width - 48.0).min(880.0);
            let bx = 24.0 + (width - 48.0 - content) / 2.0 + (content - span) / 2.0;
            let by = f64::from(top.unwrap_or(0.0));
            let bw = span;
            let bh = span * 42.0 / 234.0;
            let pitch = (bw / 78.0).round().max(3.0);
            let sx = (bx + (bw - pitch * 78.0) / 2.0).round();
            let sy = (by + (bh - pitch * 14.0) / 2.0).round();
            let k = (pitch / 3.0) as f32;
            let at = [(sx - bx) as f32, (sy - by) as f32];
            let (stem, weak) = letter_colors(p);
            let (stem, weak) = (stem.alpha(stem.a * 0.16), weak.alpha(weak.a * 0.16));
            let still = logo_at(k, stem, weak).key("wordmark").absolute(at[0], at[1]);
            let boxed =
                el().key("wordmark-box").w(bw as f32).h(bh as f32).instant_changes().child(still);
            row().key("wordmark-row").w_full().justify_center().child(boxed)
        }

        fn logo_at(k: f32, stem: rune::Color, weak: rune::Color) -> El {
            const RECTS: [(f32, f32, f32, f32, bool); 40] = [
                (0., 6., 24., 6., false), (0., 12., 6., 24., false), (18., 12., 6., 24., false), (6., 30., 12., 6., false), (6., 18., 12., 12., true),
                (30., 6., 24., 6., false), (30., 12., 6., 30., false), (48., 12., 6., 24., false), (36., 30., 12., 6., false), (36., 18., 12., 12., true),
                (60., 6., 24., 6., false), (60., 12., 6., 24., false), (78., 12., 6., 12., false), (66., 18., 12., 6., false), (66., 30., 18., 6., false), (66., 24., 18., 6., true),
                (90., 6., 18., 6., false), (90., 12., 6., 24., false), (108., 12., 6., 24., false), (96., 18., 12., 18., true),
                (120., 6., 24., 6., false), (120., 12., 6., 18., false), (120., 30., 24., 6., false), (126., 18., 18., 12., true),
                (150., 6., 24., 6., false), (150., 12., 6., 24., false), (168., 12., 6., 24., false), (156., 30., 12., 6., false), (156., 18., 12., 12., true),
                (180., 6., 18., 6., false), (198., 0., 6., 36., false), (180., 12., 6., 24., false), (186., 30., 12., 6., false), (186., 18., 12., 12., true),
                (210., 6., 24., 6., false), (210., 12., 6., 24., false), (228., 12., 6., 12., false), (216., 18., 12., 6., false), (216., 30., 18., 6., false), (216., 24., 18., 6., true),
            ];
            let mut logo = el().size(78.0 * 3.0 * k, 14.0 * 3.0 * k).dir(rune::Direction::Ltr);
            for (x, y, w, h, counter) in RECTS {
                logo = logo.child(
                    el().absolute(x * k, y * k).size(w * k, h * k).fill(if counter { weak } else { stem }),
                );
            }
            logo
        }

        fn letter_colors(p: &Pal) -> (rune::Color, rune::Color) {
            let hex = |h: &str| rune::color::hex(h).unwrap_or(rune::Color::BLACK);
            match (p.theme, p.dark) {
                (0, true) => (hex("#7e7e7e"), hex("#343434")),
                (0, false) => (hex("#8f8f8f"), hex("#8f8f8f").alpha(0.3)),
                (_, _) => (p.standard.icon, p.standard.icon.alpha(0.3)),
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::*;

/// New-session wordmark: branded text when the exCode plugin names another brand, otherwise the
/// original OpenCode logo unchanged.
pub fn wordmark(s: &crate::App, p: &opencode_ui::palette::Pal, width: f32, top: Option<f32>, dark: bool) -> rune::El {
    let brand = opencode_ui::excode_style::brand_name();
    if brand == "OpenCode" {
        return view::wordmark(s, p, width, top, dark);
    }
    let width = f64::from(if width > 0.0 { width } else { 1280.0 });
    let span = 0.8 * (width - 48.0).min(720.0);
    let bh = span * 42.0 / 234.0;
    let chars = brand.chars().count().max(1) as f32;
    let size = (bh * 0.84)
        .min(span / (f64::from(chars) * 0.64 + 0.25))
        .clamp(12.0, 140.0) as f32;
    let mut font = rune::TextStyle::new(size, 650.0).lh(bh as f32).tracking(if chars <= 6.0 { 2.0 } else { 0.6 });
    font = font.family(opencode_ui::excode_style::ui_font().map_or(rune::Family::Sans, |name| rune::Family::intern(&name)));
    if opencode_ui::excode_style::is_liquid_glass() {
        let anim = if opencode_ui::excode_style::animations_enabled() {
            rune::Transition::offset(0.0, -8.0)
                .combined(rune::Transition::scale(0.94))
                .combined(rune::Transition::opacity())
                .springs(rune::SpringPair::new(
                    rune::Spring::new(0.42, 0.30),
                    rune::Spring::new(0.22, 0.0),
                ))
        } else {
            rune::Transition::none()
        };
        if brand.eq_ignore_ascii_case("exCode") {
            let wm_w = (span as f32 * 0.72).clamp(240.0, 420.0);
            let wm_h = (wm_w / 3.25).clamp(74.0, 128.0);
            let letters = opencode_ui::excode_fx::interactive_pill(
                opencode_ui::excode_fx::liquid_glass_wordmark(
                    rune::el()
                        .key("wordmark-glass-letters")
                        .size(wm_w, wm_h)
                        .cursor(rune::Cursor::Pointer),
                    p.dark,
                    opencode_ui::excode_style::glass_tinted(),
                ),
            );
            let boxed = rune::el()
                .key("wordmark-box")
                .center()
                .child(letters.transition(anim));
            return rune::row().key("wordmark-row").w_full().justify_center().mb(-26.0).child(boxed);
        }
        let glass_size = (size * 0.72).clamp(24.0, 56.0);
        let glass_font = rune::TextStyle::new(glass_size, 700.0)
            .lh((glass_size * 1.18).round())
            .tracking(if chars <= 6.0 { 2.4 } else { 0.8 })
            .family(opencode_ui::excode_style::ui_font().map_or(rune::Family::Sans, |name| rune::Family::intern(&name)));
        let ink = if p.dark {
            rune::Color::WHITE.alpha(0.92)
        } else {
            rune::Color::srgb_u8(15, 23, 42).alpha(0.88)
        };
        let badge = rune::row()
            .key("wordmark-glass-pill")
            .px(32.0)
            .py(10.0)
            .center()
            .radius(999.0)
            .child(
                rune::text(brand)
                    .key("wordmark")
                    .font(glass_font)
                    .color(ink)
                    .align(rune::Align::Center)
                    .truncate(),
            );
        let badge = opencode_ui::excode_fx::interactive_pill(opencode_ui::excode_fx::glass_surface(
            badge,
            999.0,
            p.dark,
            opencode_ui::excode_style::glass_tinted(),
            p.accent,
        ));
        let boxed = rune::el()
            .key("wordmark-box")
            .mb(8.0)
            .center()
            .child(badge.transition(anim));
        return rune::row().key("wordmark-row").w_full().justify_center().mb(4.0).child(boxed);
    }
    let wordmark_color = if opencode_ui::excode_style::is_material_you() {
        p.accent.alpha(if p.dark { 0.44 } else { 0.36 })
    } else {
        p.standard.icon.alpha(0.16)
    };
    let boxed = rune::el()
        .key("wordmark-box")
        .w(span as f32)
        .h(bh as f32)
        .mb(12.0)
        .instant_changes()
        .center()
        .child(
            rune::text(brand)
                .key("wordmark")
                .font(font)
                .color(wordmark_color)
                .align(rune::Align::Center)
                .truncate(),
        );
    rune::row().key("wordmark-row").w_full().justify_center().mb(-42.0).child(boxed)
}
