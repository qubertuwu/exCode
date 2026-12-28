//! Native Rust Clawd pixel-crab companion resting directly above the composer.
//!
//! Replaces `plugins/excode/mascot.js` with zero JS-bridge overhead:
//! - 1:1 free drag-and-lift along the composer ledge + gravity drop with tactile squish landing
//! - Click poke / rapid triple-click tickle, pet, treat (cookie), toss-up, and sleep toggle
//! - Floating particles and skin-aware speech bubble (Original / Material You / Liquid Glass)
//! - Driven at 60fps by `crate::tick::poll` only while an animation or timer is active (0 CPU at rest).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use opencode_ui::excode_style::{self, ExcodeSkin};
use opencode_ui::palette::Pal;
use rune::{Color, Drag, El, Phase, TextStyle, Tx, col, el, row, spacer, text};

const BUBBLE_STYLE: TextStyle = TextStyle::new(11.0, 520.0).lh(14.0);
const PARTICLE_STYLE: TextStyle = TextStyle::new(11.0, 500.0).lh(14.0);

fn hex(s: &str) -> Color {
    rune::color::hex(s).unwrap_or(Color::TRANSPARENT)
}

use super::clawd_sprites::MascotSprite;
use crate::App;

const CELL: f32 = 2.0; // 24x16 -> 48x32 pt
const POKE_MS: u64 = 1200;
const TICKLE_MS: u64 = 1400;
const TREAT_MS: u64 = 1800;
const SQUISH_MS: u64 = 220;
const PARTICLE_MS: u64 = 1400;
const TICKLE_WINDOW_MS: u64 = 550;

const QUIPS_RU: &[&str] = &[
    "Привет! Что кодим?",
    "Готов к рефакторингу ✦",
    "Щёлк-щёлк клешнями!",
    "Надёжный код — счастливый краб",
    "Хей, щекотно!",
    "Клешни на клавиатуре!",
];
const QUIPS_EN: &[&str] = &[
    "Hey! What are we building?",
    "Ready to refactor ✦",
    "Click-clack goes the claw!",
    "Clean code makes a happy crab",
    "Hey, that tickles!",
    "Claws on the keyboard!",
];
const LIFT_QUIPS_RU: &[&str] = &["Уи-и-и! Высоко!", "Я летаю! ✦", "Отпусти клешни!", "Ого, какой вид!"];
const LIFT_QUIPS_EN: &[&str] = &["Wheee! So high!", "I'm flying! ✦", "Put me down!", "Whoa, nice view!"];
const LAND_QUIPS_RU: &[&str] = &["Бух! Приземлился!", "Плюх! Мягко ✦", "Фух, снова на месте!"];
const LAND_QUIPS_EN: &[&str] = &["Boing! Landed!", "Plop! Soft landing ✦", "Back on the ledge!"];
const PET_QUIPS_RU: &[&str] = &["♥ Мур-р-р", "✦ Ещё погладь!", "♥ Тёплые клешни", "✦ Так уютно!", "♥ Обожаю!"];
const PET_QUIPS_EN: &[&str] = &["♥ Purrr", "✦ Pet me again!", "♥ Warm claws", "✦ So cozy!", "♥ Love it!"];
const TREAT_QUIPS_RU: &[&str] = &["🍪 Хрум-хрум! Вкусно!", "🍪 Ещё печеньку!", "✦ Энергия +100!"];
const TREAT_QUIPS_EN: &[&str] = &["🍪 Nom nom! Delicious!", "🍪 Another cookie!", "✦ Energy +100!"];
const PARTICLE_GLYPHS: &[&str] = &["♥", "✦", "✧", "♥", "♡", "♪"];

static GEN: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug)]
struct Particle {
    glyph: &'static str,
    color: Color,
    dx: f32,
    at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PokeKind {
    Left,
    Right,
    Tickle,
}

struct MascotRuntime {
    poked_at: Option<Instant>,
    poke_kind: PokeKind,
    happy_until: Option<Instant>,
    treat_until: Option<Instant>,
    squish_until: Option<Instant>,
    force_sleep: bool,
    quip: String,
    clicks: Vec<Instant>,
    seq: usize,
    pet_count: usize,
    particles: Vec<Particle>,
    // Drag & gravity drop physics
    dragging: bool,
    drag_start: (f32, f32),
    drag_moved: f32,
    live_offset: Option<(f32, f32)>,
    drop_vy: f32,
    dropping: bool,
}

impl Default for MascotRuntime {
    fn default() -> Self {
        Self {
            poked_at: None,
            poke_kind: PokeKind::Left,
            happy_until: None,
            treat_until: None,
            squish_until: None,
            force_sleep: false,
            quip: String::new(),
            clicks: Vec::new(),
            seq: 0,
            pet_count: 0,
            particles: Vec::new(),
            dragging: false,
            drag_start: (0.0, 0.0),
            drag_moved: 0.0,
            live_offset: None,
            drop_vy: 0.0,
            dropping: false,
        }
    }
}

fn runtime() -> &'static Mutex<MascotRuntime> {
    static RT: OnceLock<Mutex<MascotRuntime>> = OnceLock::new();
    RT.get_or_init(|| Mutex::new(MascotRuntime::default()))
}

fn bump() {
    GEN.fetch_add(1, Ordering::Relaxed);
}

pub(crate) fn version() -> u64 {
    GEN.load(Ordering::Relaxed)
}

fn is_ru() -> bool {
    opencode_i18n::locale().id().starts_with("ru")
}

fn push_particles(rt: &mut MascotRuntime, accent: Color, count: usize) {
    let now = Instant::now();
    let palette = [
        accent,
        hex("#FF9EC9"),
        hex("#FFD37A"),
        hex("#8FE0FF"),
        hex("#B59BFF"),
    ];
    for i in 0..count {
        let idx = rt.seq.wrapping_add(i);
        let glyph = PARTICLE_GLYPHS[idx % PARTICLE_GLYPHS.len()];
        let color = palette[idx % palette.len()];
        let dx = ((idx % 5) as f32 - 2.0) * 8.0;
        rt.particles.push(Particle { glyph, color, dx, at: now });
    }
    if rt.particles.len() > 12 {
        let drain = rt.particles.len() - 12;
        rt.particles.drain(0..drain);
    }
}

fn persist_offset(x: f32, y: f32) {
    let (_, snap) = excode_style::update(|a| {
        a.mascot_offset = (x.clamp(-600.0, 60.0), y.clamp(-320.0, 0.0));
    });
    let ns = opencode_storage::plugin_namespace("excode");
    crate::plugin_host::stores::set(&ns, "state", snap.to_json().to_string());
}

/// Public interactive actions (used by both the mascot itself and Settings › exCode › Mascot).
pub fn action_pet() {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    rt.force_sleep = false;
    rt.pet_count += 1;
    rt.seq += 1;
    rt.happy_until = Some(now + Duration::from_millis(1600));
    rt.squish_until = Some(now + Duration::from_millis(SQUISH_MS));
    let quips = if is_ru() { PET_QUIPS_RU } else { PET_QUIPS_EN };
    rt.quip = quips[rt.pet_count % quips.len()].to_owned();
    push_particles(&mut rt, hex("#FF9EC9"), 4);
    bump();
}

pub fn action_treat() {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    rt.force_sleep = false;
    rt.seq += 1;
    rt.treat_until = Some(now + Duration::from_millis(TREAT_MS));
    rt.squish_until = Some(now + Duration::from_millis(SQUISH_MS));
    let quips = if is_ru() { TREAT_QUIPS_RU } else { TREAT_QUIPS_EN };
    rt.quip = quips[rt.seq % quips.len()].to_owned();
    push_particles(&mut rt, hex("#FFD37A"), 5);
    bump();
}

pub fn action_toss_up() {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    rt.force_sleep = false;
    rt.seq += 1;
    let base = rt.live_offset.unwrap_or_else(excode_style::mascot_offset);
    rt.live_offset = Some((base.0, -96.0));
    rt.drop_vy = -120.0;
    rt.dropping = true;
    let quips = if is_ru() { LIFT_QUIPS_RU } else { LIFT_QUIPS_EN };
    rt.quip = quips[rt.seq % quips.len()].to_owned();
    push_particles(&mut rt, hex("#8FE0FF"), 3);
    bump();
}

pub fn action_toggle_sleep() {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    rt.force_sleep = !rt.force_sleep;
    rt.poked_at = None;
    rt.happy_until = None;
    rt.treat_until = None;
    rt.quip = if rt.force_sleep {
        if is_ru() { "Zzz... сплю" } else { "Zzz... napping" }.to_owned()
    } else {
        if is_ru() { "Проснулся! ✦" } else { "Wide awake! ✦" }.to_owned()
    };
    bump();
}

pub fn action_reset_position() {
    {
        let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
        rt.live_offset = None;
        rt.dropping = false;
        rt.dragging = false;
        rt.drop_vy = 0.0;
        bump();
    }
    persist_offset(0.0, 0.0);
}

fn on_poke() {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    rt.force_sleep = false;
    rt.clicks.retain(|t| now.duration_since(*t).as_millis() < TICKLE_WINDOW_MS as u128);
    rt.clicks.push(now);
    rt.seq += 1;
    let tickle = rt.clicks.len() >= 3;
    rt.poked_at = Some(now);
    rt.poke_kind = if tickle {
        PokeKind::Tickle
    } else if rt.seq % 2 == 0 {
        PokeKind::Left
    } else {
        PokeKind::Right
    };
    rt.squish_until = Some(now + Duration::from_millis(SQUISH_MS));
    let quips = if is_ru() { QUIPS_RU } else { QUIPS_EN };
    rt.quip = if tickle {
        if is_ru() { "Хи-хи-хи! Хватит щекотать! ✦" } else { "Hehehe! Stop tickling! ✦" }.to_owned()
    } else {
        quips[rt.seq % quips.len()].to_owned()
    };
    push_particles(&mut rt, hex("#D97757"), if tickle { 5 } else { 3 });
    bump();
}

/// Advances mascot gravity drop, squish, poke, and particle timers.
/// Returns `true` only while an animation is actively in flight so `tick::poll` sleeps at rest.
pub(crate) fn tick(dt: f32) -> bool {
    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    let mut active = false;
    let mut changed = false;

    if rt.dropping {
        if let Some((x, mut y)) = rt.live_offset {
            rt.drop_vy += 1280.0 * dt;
            y += rt.drop_vy * dt;
            if y >= 0.0 {
                rt.live_offset = Some((x, 0.0));
                rt.dropping = false;
                rt.drop_vy = 0.0;
                rt.squish_until = Some(now + Duration::from_millis(SQUISH_MS));
                rt.seq += 1;
                let quips = if is_ru() { LAND_QUIPS_RU } else { LAND_QUIPS_EN };
                rt.quip = quips[rt.seq % quips.len()].to_owned();
                push_particles(&mut rt, hex("#D97757"), 3);
                drop(rt);
                persist_offset(x, 0.0);
                bump();
                return true;
            } else {
                rt.live_offset = Some((x, y));
                active = true;
                changed = true;
            }
        } else {
            rt.dropping = false;
        }
    }

    if let Some(t) = rt.poked_at {
        let dur = if rt.poke_kind == PokeKind::Tickle { TICKLE_MS } else { POKE_MS };
        if now.duration_since(t) >= Duration::from_millis(dur) {
            rt.poked_at = None;
            changed = true;
        } else {
            active = true;
        }
    }
    if let Some(until) = rt.happy_until {
        if now >= until {
            rt.happy_until = None;
            changed = true;
        } else {
            active = true;
        }
    }
    if let Some(until) = rt.treat_until {
        if now >= until {
            rt.treat_until = None;
            changed = true;
        } else {
            active = true;
        }
    }
    if let Some(until) = rt.squish_until {
        if now >= until {
            rt.squish_until = None;
            changed = true;
        } else {
            active = true;
        }
    }
    let before_p = rt.particles.len();
    rt.particles.retain(|p| now.duration_since(p.at) < Duration::from_millis(PARTICLE_MS));
    if !rt.particles.is_empty() {
        active = true;
        changed = true;
    } else if before_p != 0 {
        changed = true;
    }

    if changed {
        bump();
    }
    active
}

fn sprite_rows_el(sprite: MascotSprite, dark: bool, squished: bool) -> El {
    let body = hex("#D97757");
    let eye = hex("#141413");
    let accent = if dark { hex("#E8E4DF") } else { hex("#1F1D1B") };
    let cell_w = if squished { 2.6 } else { CELL };
    let cell_h = if squished { 1.35 } else { CELL };

    let mut stack = col().gap(0.0);
    for line in sprite.rows() {
        let mut r = row().h(cell_h).gap(0.0);
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == b {
                j += 1;
            }
            let w = (j - i) as f32 * cell_w;
            let cell = match b {
                b'S' => el().size(w, cell_h).fill(body),
                b'E' => el().size(w, cell_h).fill(eye),
                b'A' => el().size(w, cell_h).fill(accent),
                _ => el().size(w, cell_h),
            };
            r = r.child(cell);
            i = j;
        }
        stack = stack.child(r);
    }
    stack
}

/// Renders the interactive Clawd mascot right-aligned above the composer.
/// Returns `None` when disabled in exCode settings.
pub(crate) fn composer_mascot(s: &App, p: &Pal, is_draft: bool) -> Option<El> {
    if !excode_style::mascot_enabled() {
        return None;
    }
    let busy = !is_draft
        && matches!(*rune::Tracked::untracked(&s.route), crate::Route::Session { ref id, .. } if s.busy(id));
    let reduced = s.effective_reduced_motion(false);
    let now = Instant::now();

    let (sprite, squished, speech, show_bubble, offset, particles) = {
        let rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
        let poked = rt.poked_at.is_some_and(|t| {
            let dur = if rt.poke_kind == PokeKind::Tickle { TICKLE_MS } else { POKE_MS };
            now.duration_since(t) < Duration::from_millis(dur)
        });
        let happy = rt.happy_until.is_some_and(|u| now < u);
        let treat = rt.treat_until.is_some_and(|u| now < u);
        let squished = !reduced && rt.squish_until.is_some_and(|u| now < u);
        let off = rt.live_offset.unwrap_or_else(excode_style::mascot_offset);
        let airborne = rt.dragging || off.1 < -12.0;

        let sprite = if airborne {
            MascotSprite::Drag
        } else if treat {
            MascotSprite::Treat
        } else if poked {
            match rt.poke_kind {
                PokeKind::Tickle => MascotSprite::Tickle,
                PokeKind::Left => MascotSprite::PokeLeft,
                PokeKind::Right => MascotSprite::PokeRight,
            }
        } else if happy {
            MascotSprite::Happy
        } else if rt.force_sleep {
            MascotSprite::Sleeping
        } else if busy {
            MascotSprite::Thinking
        } else {
            MascotSprite::Idle
        };

        let active_msg = poked || happy || treat || airborne || squished;
        let speech = if active_msg && !rt.quip.is_empty() {
            rt.quip.clone()
        } else if rt.force_sleep {
            if is_ru() { "Zzz...".to_owned() } else { "Zzz...".to_owned() }
        } else if busy {
            if is_ru() { "Думаю...".to_owned() } else { "Thinking...".to_owned() }
        } else {
            String::new()
        };
        let show_bubble = !speech.is_empty() && (active_msg || busy);
        let parts: Vec<(&'static str, Color, f32, f32)> = if reduced {
            Vec::new()
        } else {
            rt.particles
                .iter()
                .filter_map(|pt| {
                    let age = now.duration_since(pt.at).as_secs_f32() / (PARTICLE_MS as f32 / 1000.0);
                    (age < 1.0).then_some((pt.glyph, pt.color, pt.dx, age))
                })
                .collect()
        };
        (sprite, squished, speech, show_bubble, off, parts)
    };

    let skin = excode_style::skin();
    let bubble_el = show_bubble.then(|| {
        let base = el()
            .key("mascot-bubble")
            .px(10.0)
            .py(4.0)
            .radius(999.0)
            .child(text(speech).font(BUBBLE_STYLE).color(p.text));
        match skin {
            ExcodeSkin::LiquidGlass => opencode_ui::excode_fx::glass_surface(
                base,
                12.0,
                p.dark,
                excode_style::glass_tinted(),
                p.accent,
            ),
            ExcodeSkin::MaterialYou => base.fill(p.layer2),
            ExcodeSkin::Original => base.fill(p.layer1).border(1.0, p.border),
        }
    });

    let particle_row = (!particles.is_empty()).then(|| {
        let mut r = row().key("mascot-particles").gap(4.0).center_y();
        for (glyph, color, _dx, age) in particles {
            let alpha = (1.0 - age).clamp(0.0, 1.0);
            r = r.child(text(glyph).font(PARTICLE_STYLE).color(Color { a: alpha, ..color }));
        }
        r
    });

    let body = sprite_rows_el(sprite, p.dark, squished);
    let interactive = col()
        .key("excode-clawd-sprite")
        .items_center()
        .gap(3.0)
        .cursor(rune::Cursor::Grab)
        .children(particle_row)
        .children(bubble_el)
        .child(body)
        .on_drag(|_s: &mut App, drag: &mut Drag, tx: &mut Tx| {
            match drag.phase {
                Phase::Down => {
                    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
                    let base = rt.live_offset.unwrap_or_else(excode_style::mascot_offset);
                    rt.dragging = true;
                    rt.dropping = false;
                    rt.drag_start = base;
                    rt.drag_moved = 0.0;
                    bump();
                }
                Phase::Move => {
                    let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
                    let dist = (drag.dx * drag.dx + drag.dy * drag.dy).sqrt();
                    rt.drag_moved = rt.drag_moved.max(dist);
                    if rt.drag_moved >= 4.0 {
                        let x = (rt.drag_start.0 + drag.dx).clamp(-600.0, 60.0);
                        let y = (rt.drag_start.1 + drag.dy).clamp(-320.0, 12.0);
                        rt.live_offset = Some((x, y));
                        if y < -14.0 && rt.quip.is_empty() {
                            let quips = if is_ru() { LIFT_QUIPS_RU } else { LIFT_QUIPS_EN };
                            rt.quip = quips[rt.seq % quips.len()].to_owned();
                        }
                        bump();
                    }
                }
                Phase::Up => {
                    let (moved, final_off) = {
                        let mut rt = runtime().lock().unwrap_or_else(|e| e.into_inner());
                        rt.dragging = false;
                        let moved = rt.drag_moved >= 4.0;
                        let off = rt.live_offset.unwrap_or_else(excode_style::mascot_offset);
                        if moved && !drag.cancelled() {
                            if off.1 < -4.0 {
                                rt.dropping = true;
                                rt.drop_vy = 0.0;
                                bump();
                            } else {
                                rt.live_offset = Some((off.0, 0.0));
                                bump();
                            }
                        }
                        (moved, off)
                    };
                    if !moved {
                        on_poke();
                    } else if final_off.1 >= -4.0 && !drag.cancelled() {
                        persist_offset(final_off.0, 0.0);
                    }
                }
            }
            tx.wake_after(Duration::from_millis(16));
        });

    let right_pad = (22.0 - offset.0).clamp(0.0, 640.0);
    let bottom_lift = (-offset.1).max(0.0);

    Some(
        row()
            .key("excode-mascot-bar")
            .w_full()
            .pr(right_pad)
            .pb(bottom_lift)
            .child(spacer())
            .child(interactive),
    )
}
