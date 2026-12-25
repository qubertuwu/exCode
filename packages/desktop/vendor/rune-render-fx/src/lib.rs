//! Offscreen layer compositor, backdrop blur, Gaussian layer blur, effect-backdrop batching, and
//! background effect-pipeline prewarming for Rune.
//!
//! Populates `rune-render-core`'s lazy `OnceLock` hook tables (`FxBreakerHooks`,
//! `FxWindfoilWarmHooks`, `RendererFxHooks`, `FxMakeHooks`, and `FxBootstrap`) via
//! [`install_fx_bootstrap`] or [`register_fx_bootstrap`] without eagerly activating any individual
//! effect hook, preserving Thin LTO dead-stripping on flat frames.

#![allow(private_interfaces, private_bounds)]

#[doc(hidden)]
#[allow(unused_imports, ambiguous_glob_reexports)]
pub use rune_render_core::*;

#[allow(unused_imports)]
pub(crate) use rune_core::{Blend, BlendMode};

/// Unified DX12 precompiled bytecode namespace combining core passes from `rune-render-core` with
/// FX passes from [`fx_passes`].
#[doc(hidden)]
#[allow(unused_imports)]
pub mod dxbc {
    #[cfg(target_os = "windows")]
    pub use crate::fx_passes::*;
    pub use rune_render_core::dxbc::*;
}

#[doc(hidden)]
pub mod backdrop_blur;

/// Per-frame optical backdrop state shared by the compositor: pointer position in window
/// pixels, press amount, tone/skin flags, and live Liquid Glass optical parameters.
#[derive(Clone, Copy)]
pub(crate) struct BackdropFx {
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub press: f32,
    pub dark: bool,
    pub tinted: bool,
    pub ior: f32,
    pub dispersion: f32,
}

impl Default for BackdropFx {
    fn default() -> Self {
        Self {
            pointer_x: 0.0,
            pointer_y: 0.0,
            press: 0.0,
            dark: true,
            tinted: false,
            ior: 1.52,
            dispersion: 0.22,
        }
    }
}

static BACKDROP_FX: std::sync::OnceLock<std::sync::Mutex<BackdropFx>> = std::sync::OnceLock::new();

/// Updates the optical backdrop shimmer/pointer state consumed by `backdrop_composite.wgsl`.
pub fn set_backdrop_fx(pointer_x: f32, pointer_y: f32, press: f32, dark: bool, tinted: bool) {
    let state = BACKDROP_FX.get_or_init(|| std::sync::Mutex::new(BackdropFx::default()));
    let mut fx = state.lock().unwrap_or_else(|e| e.into_inner());
    fx.pointer_x = if pointer_x.is_finite() { pointer_x } else { 0.0 };
    fx.pointer_y = if pointer_y.is_finite() { pointer_y } else { 0.0 };
    fx.press = if press.is_finite() { press.clamp(0.0, 1.0) } else { 0.0 };
    fx.dark = dark;
    fx.tinted = tinted;
}

/// Updates live Liquid Glass refraction (IOR) and Cauchy RGB dispersion parameters.
pub fn set_backdrop_optics(ior: f32, dispersion: f32) {
    let state = BACKDROP_FX.get_or_init(|| std::sync::Mutex::new(BackdropFx::default()));
    let mut fx = state.lock().unwrap_or_else(|e| e.into_inner());
    fx.ior = if ior.is_finite() { ior.clamp(1.0, 2.2) } else { 1.52 };
    fx.dispersion = if dispersion.is_finite() { dispersion.clamp(0.0, 1.0) } else { 0.22 };
}

pub(crate) fn backdrop_fx() -> BackdropFx {
    BACKDROP_FX
        .get_or_init(|| std::sync::Mutex::new(BackdropFx::default()))
        .lock()
        .map_or_else(|e| *e.into_inner(), |fx| *fx)
}
#[doc(hidden)]
pub mod effect_backdrop;
#[doc(hidden)]
pub mod effect_warm;
#[cfg(target_os = "windows")]
#[doc(hidden)]
#[path = "dxbc/fx_passes.rs"]
pub mod fx_passes;
#[doc(hidden)]
pub mod fx_wgsl;
#[doc(hidden)]
pub mod layer_blur;
#[doc(hidden)]
pub mod layers;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod draw_frame_fx_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod dxbc_freshness;
#[cfg(all(test, target_os = "windows"))]
mod fx_passes_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod fx_precompiled_check;
#[cfg(test)]
mod fx_trim_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod fx_wgsl_gen_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod owned_residency_tests;
#[cfg(test)]
mod pose_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod windfoil_warm_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
use fx_wgsl_gen_tests::{
    check_dxbc_keys, extract_escaped_const, gi_section, glass_section, parse_spv_table_keys,
    read_lf_rel,
};

/// Publishes the FX companion hook tables (`FxBreakerHooks`, `FxWindfoilWarmHooks`,
/// `RendererFxHooks`, `FxMakeHooks`) strictly before the primary `FxBootstrap` handle into
/// `rune-render-core` without eagerly activating any lazy effect hook. Idempotent.
#[doc(hidden)]
#[inline]
pub fn install_fx_bootstrap() {
    layers::hooks::install_fx_bootstrap();
}

/// Registers [`install_fx_bootstrap`] as `rune-render-core`'s lazy bootstrap loader (first caller
/// wins). Safe to invoke from pre-main native constructors because it writes only a static `fn()`
/// pointer into a `OnceLock`.
#[doc(hidden)]
#[inline]
pub fn register_fx_bootstrap() {
    rune_render_core::register_fx_bootstrap_loader(install_fx_bootstrap);
}

/// Extension trait exposing concrete FX-typed helpers on [`rune_render_core::Renderer`] without
/// defining inherent `impl` blocks on a foreign type (`E0116`).
#[doc(hidden)]
pub trait RendererFxAccessExt {
    fn target_bytes(t: &layers::Target) -> u64;
    fn web_effect_warm_context(&self) -> effect_warm::WebEffectWarmContext;

    #[cfg(any(test, feature = "test-hooks"))]
    fn layers_fx(&self) -> &layers::Layers;
    #[cfg(any(test, feature = "test-hooks"))]
    fn layers_fx_mut(&mut self) -> &mut layers::Layers;
    #[cfg(any(test, feature = "test-hooks"))]
    fn backdrop_blur_fx(&self) -> Option<&backdrop_blur::BackdropBlur>;
    #[cfg(any(test, feature = "test-hooks"))]
    fn backdrop_blur_fx_mut(&mut self) -> Option<&mut backdrop_blur::BackdropBlur>;
    #[cfg(any(test, feature = "test-hooks"))]
    fn effect_warm_fx(&self) -> &effect_warm::EffectWarm;
    #[cfg(any(test, feature = "test-hooks"))]
    fn effect_warm_fx_mut(&mut self) -> &mut effect_warm::EffectWarm;
}

impl RendererFxAccessExt for rune_render_core::Renderer {
    #[inline(always)]
    fn target_bytes(t: &layers::Target) -> u64 {
        <Self as layers::fx_ext::LayersFxExt>::target_bytes(t)
    }

    #[inline(always)]
    fn web_effect_warm_context(&self) -> effect_warm::WebEffectWarmContext {
        <Self as layers::fx_ext::EffectWarmWebFxExt>::web_effect_warm_context(self)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn layers_fx(&self) -> &layers::Layers {
        use crate::layers::LayersFxStateExt as _;
        self.layers
            .fx_state()
            .expect("test-hooks initializes Layers FX slot")
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn layers_fx_mut(&mut self) -> &mut layers::Layers {
        use crate::layers::LayersFxStateExt as _;
        self.layers.fx_state_or_init()
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn backdrop_blur_fx(&self) -> Option<&backdrop_blur::BackdropBlur> {
        use crate::backdrop_blur::BackdropBlurFxExt as _;
        self.backdrop_blur.blur_ref()
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn backdrop_blur_fx_mut(&mut self) -> Option<&mut backdrop_blur::BackdropBlur> {
        use crate::backdrop_blur::BackdropBlurFxExt as _;
        self.backdrop_blur.blur_mut()
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn effect_warm_fx(&self) -> &effect_warm::EffectWarm {
        use crate::effect_warm::EffectWarmSlotFxExt as _;
        self.effect_warm
            .state_ref()
            .expect("test-hooks initializes EffectWarm FX slot")
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[inline]
    fn effect_warm_fx_mut(&mut self) -> &mut effect_warm::EffectWarm {
        use crate::effect_warm::EffectWarmSlotFxExt as _;
        self.effect_warm.state_or_init()
    }
}

/// Extension trait exposing concrete FX-slot accessors on [`rune_render_core::WarmRenderer`] for
/// tests and `test-hooks` builds (`E0116`-free).
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub trait WarmRendererFxAccessExt {
    fn layers_fx(&self) -> &layers::Layers;
    fn layers_fx_mut(&mut self) -> &mut layers::Layers;
    fn backdrop_blur_fx(&self) -> Option<&backdrop_blur::BackdropBlur>;
    fn backdrop_blur_fx_mut(&mut self) -> Option<&mut backdrop_blur::BackdropBlur>;
    fn effect_warm_fx(&self) -> &effect_warm::EffectWarm;
    fn effect_warm_fx_mut(&mut self) -> &mut effect_warm::EffectWarm;
}

#[cfg(any(test, feature = "test-hooks"))]
impl WarmRendererFxAccessExt for rune_render_core::WarmRenderer {
    #[inline]
    fn layers_fx(&self) -> &layers::Layers {
        use crate::layers::LayersFxStateExt as _;
        self.layers
            .fx_state()
            .expect("test-hooks initializes Layers FX slot")
    }

    #[inline]
    fn layers_fx_mut(&mut self) -> &mut layers::Layers {
        use crate::layers::LayersFxStateExt as _;
        self.layers.fx_state_or_init()
    }

    #[inline]
    fn backdrop_blur_fx(&self) -> Option<&backdrop_blur::BackdropBlur> {
        use crate::backdrop_blur::BackdropBlurFxExt as _;
        self.backdrop_blur.blur_ref()
    }

    #[inline]
    fn backdrop_blur_fx_mut(&mut self) -> Option<&mut backdrop_blur::BackdropBlur> {
        use crate::backdrop_blur::BackdropBlurFxExt as _;
        self.backdrop_blur.blur_mut()
    }

    #[inline]
    fn effect_warm_fx(&self) -> &effect_warm::EffectWarm {
        use crate::effect_warm::EffectWarmSlotFxExt as _;
        self.effect_warm
            .state_ref()
            .expect("test-hooks initializes EffectWarm FX slot")
    }

    #[inline]
    fn effect_warm_fx_mut(&mut self) -> &mut effect_warm::EffectWarm {
        use crate::effect_warm::EffectWarmSlotFxExt as _;
        self.effect_warm.state_or_init()
    }
}
