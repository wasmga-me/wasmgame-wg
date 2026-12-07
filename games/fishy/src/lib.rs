//! Fishy! — native `wasmgame-wg` port decoded from `flash_fishy.swf`
//! (`flash/decoded/fishy/meta.json`, stage `550x400` @ 30 fps).
//!
//! Decoded ActionScript references and authentic gameplay constants:
//! - `flash/decoded/fishy/meta.json`: stage `550x400`, `30.0` fps, title `"Fishy!"`.
//! - `scripts/scripts/frame_15/DoAction.as`:
//!   - Initial player size `f_size = 15`, splash drop `ymove = 7`, initial `score = 0`,
//!     `deadfish = 0`, 10 swaying seabed plants (`plant1..10`), and fishbone tally counters
//!     (single, 5-pack blue, 25-pack purple).
//!   - Enemy spawn `x = -90` (going right) or `x = 640` (going left), `y = random(400)`,
//!     base size `random(72) + 2`, speed `(random(6) - 3) * 2` (non-zero `±2..±6` px/frame).
//! - `scripts/scripts/DefineSprite_190/frame_1/DoAction.as`:
//!   - Underwater momentum & drag: `xmove *= 0.97`, `ymove *= 0.97`, swim acceleration
//!     `swimspeed = 0.25` per 30 fps frame (`0.5` with turbo boost), interpolated smoothly
//!     across variable `dt`.
//!   - Horizontal wrap at `0 <-> 550` (`STAGE_W`), vertical clamp inside pond bounds with
//!     `ymove = 0` on edge contact, and rising mouth/pond bubbles (`dy = -(2 + i / 4)`).
//! - `scripts/scripts/DefineSprite_190/frame_2/DoAction.as`:
//!   - Elliptical fish overlap: `|dx| < f_size + fishsize` and `|dy| < (f_size + fishsize) / 3`.
//!   - Eating smaller fish (`f_size > fishsize`): growth `f_size += fishsize / 50`,
//!     score `+= fishsize * 6`, increments `deadfish` (`eaten`), and triggers apex win screen
//!     (`frame_19`, here `WIN_SIZE = 240.0` so the apex fish fills the `550x400` pond).
//!   - Touching a larger or equal fish triggers defeat (`frame_16`, `EV_GAMEOVER | EV_LOSE`).

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4649_5301;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const PLAY_TOP: f32 = 8.0;
const PLAY_BOT: f32 = 392.0;

// Authentic 30 fps Flash physics & growth constants from `frame_15` & `DefineSprite_190`
const START_SIZE: f32 = 15.0;
const WIN_SIZE: f32 = 240.0;
const WATER_DRAG: f32 = 0.97;
const SWIM_ACCEL: f32 = 0.25;
const TURBO_ACCEL: f32 = 0.42;
const GROWTH_DIV: f32 = 50.0;
const SCORE_MULT: f32 = 6.0;

const MAX_FISH: usize = 32;
const MAX_BUBBLES: usize = 18;
const NORMAL_TARGET_FISH: usize = 15;
const FRENZY_TARGET_FISH: usize = 24;

const HUD_RIGHT: f32 = 538.0;
const HUD_BTN_Y: f32 = 22.0;

// Tropical reef & pond palette
const C_SKY_TOP: u32 = hex(0x6ad4ff);
const C_SKY_HORIZON: u32 = hex(0xd4f7ff);
const C_SURFACE_GLINT: u32 = hex(0xcffcff);
const C_WATER_TOP: u32 = hex(0x3bc8eb);
const C_WATER_MID: u32 = hex(0x1680b8);
const C_WATER_DEEP: u32 = hex(0x0b426b);
const C_WATER_ABYSS: u32 = hex(0x072947);
const C_CAUSTIC: u32 = hex(0xa8f8ff);

const C_REEF_FAR: u32 = hex(0x0d507a);
const C_REEF_MID: u32 = hex(0x13638f);
const C_SAND_LIGHT: u32 = hex(0xebca82);
const C_SAND_MID: u32 = hex(0xc79c52);
const C_SAND_DARK: u32 = hex(0x8c6332);
const C_PEBBLE_A: u32 = hex(0x7c5a37);
const C_PEBBLE_B: u32 = hex(0xa88454);

const C_KELP_DARK: u32 = hex(0x146940);
const C_KELP_MID: u32 = hex(0x26a85d);
const C_KELP_BRIGHT: u32 = hex(0x67e88d);
const C_CORAL_PINK: u32 = hex(0xf26b8a);
const C_CORAL_VIOLET: u32 = hex(0x9a64d9);

const C_PLAYER_BODY: u32 = hex(0xff8c1a);
const C_PLAYER_BACK: u32 = hex(0xffca3a);
const C_PLAYER_BELLY: u32 = hex(0xffeaa3);
const C_PLAYER_FIN: u32 = hex(0xff5a14);
const C_PLAYER_OUTLINE: u32 = hex(0x5c2205);

const C_EDIBLE_HALO: u32 = hex(0x5eff9e);
const C_DANGER_EYE: u32 = hex(0xffe14d);
const C_DANGER_BROW: u32 = hex(0x24090d);
const C_MOUTH_DARK: u32 = hex(0x52121a);

const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x101824);
const C_GOLD: u32 = hex(0xffd447);
const C_CYAN: u32 = hex(0x66e8ff);
const C_GREEN: u32 = hex(0x47f58b);
const C_CORAL_RED: u32 = hex(0xff5252);
const C_ORANGE: u32 = hex(0xff9b26);
const C_HUD_BG: u32 = hex(0x082238);
const C_HUD_LINE: u32 = hex(0x3ba4d1);

const NUM_PALETTES: usize = 8;

#[derive(Clone, Copy)]
struct FishPalette {
    body: u32,
    back: u32,
    belly: u32,
    fin: u32,
    stripe: u32,
    outline: u32,
    pattern: u8,
}

const REEF_PALETTES: [FishPalette; NUM_PALETTES] = [
    // 0: Tropical Clownfish (coral orange + crisp white bands)
    FishPalette {
        body: hex(0xff6b2b),
        back: hex(0xff9c47),
        belly: hex(0xffdab8),
        fin: hex(0xff3b1f),
        stripe: hex(0xffffff),
        outline: hex(0x4a190a),
        pattern: 0,
    },
    // 1: Electric Yellow Tang
    FishPalette {
        body: hex(0xffd21f),
        back: hex(0xfff066),
        belly: hex(0xfff6b8),
        fin: hex(0xff9d00),
        stripe: hex(0xff7b00),
        outline: hex(0x543c04),
        pattern: 2,
    },
    // 2: Emerald Reef Chromis
    FishPalette {
        body: hex(0x24c778),
        back: hex(0x69f0a8),
        belly: hex(0xc7ffe0),
        fin: hex(0x11996e),
        stripe: hex(0xafffd1),
        outline: hex(0x0b422b),
        pattern: 1,
    },
    // 3: Turquoise Damselfish
    FishPalette {
        body: hex(0x22c8e6),
        back: hex(0x7af0ff),
        belly: hex(0xd1fbff),
        fin: hex(0x1680c2),
        stripe: hex(0xfff078),
        outline: hex(0x0b3957),
        pattern: 2,
    },
    // 4: Pink Coral Anthias
    FishPalette {
        body: hex(0xf5588c),
        back: hex(0xff8cb3),
        belly: hex(0xffd4e2),
        fin: hex(0xd12c6b),
        stripe: hex(0xffe17d),
        outline: hex(0x52112a),
        pattern: 1,
    },
    // 5: Royal Blue Tang (indigo & yellow tail accent)
    FishPalette {
        body: hex(0x2d68d6),
        back: hex(0x5996ff),
        belly: hex(0xb3d4ff),
        fin: hex(0xffcf26),
        stripe: hex(0x122759),
        outline: hex(0x0b1636),
        pattern: 0,
    },
    // 6: Crimson Snapper / Barracuda
    FishPalette {
        body: hex(0xd9303e),
        back: hex(0xff5967),
        belly: hex(0xffbdc2),
        fin: hex(0x961422),
        stripe: hex(0x5c0a14),
        outline: hex(0x3b080e),
        pattern: 0,
    },
    // 7: Violet Lionfish
    FishPalette {
        body: hex(0x8c3fd9),
        back: hex(0xb575ff),
        belly: hex(0xe3c7ff),
        fin: hex(0x5f1fa3),
        stripe: hex(0xff96d5),
        outline: hex(0x2d0b52),
        pattern: 1,
    },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EnemyFish {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub phase: f32,
    pub palette: u32,
    pub active: u32,
}
unsafe impl Plain for EnemyFish {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub eaten: u32,
    pub elapsed_ms: i32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub px: f32,
    pub py: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub facing: i32,
    pub swimming: u32,
    pub ptr_active: u32,
    pub ptr_x: f32,
    pub ptr_y: f32,
    pub spawn_timer: f32,
    pub chomp_frames: f32,
    pub hurt_frames: f32,
    pub fish: [EnemyFish; MAX_FISH],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            score: 0,
            eaten: 0,
            elapsed_ms: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            px: STAGE_W * 0.5,
            py: 170.0,
            vx: 0.0,
            vy: 2.5,
            size: START_SIZE,
            facing: 1,
            swimming: 0,
            ptr_active: 0,
            ptr_x: STAGE_W * 0.5,
            ptr_y: 170.0,
            spawn_timer: 4.0,
            chomp_frames: 0.0,
            hurt_frames: 0.0,
            fish: [EnemyFish::default(); MAX_FISH],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct AmbientBubble {
    x: f32,
    y: f32,
    r: f32,
    speed: f32,
    wobble: f32,
}

pub struct Fishy {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    bubbles: [AmbientBubble; MAX_BUBBLES],
    anim_time: f32,
    player_tail: f32,
    player_tilt: f32,
    hover_icon: Option<Icon>,
}

impl Default for Fishy {
    fn default() -> Self {
        Self::new()
    }
}

impl Fishy {
    fn is_frenzy(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn target_fish_count(&self) -> usize {
        if self.is_frenzy() {
            FRENZY_TARGET_FISH
        } else {
            let bonus = ((self.s.size - START_SIZE) / 55.0).clamp(0.0, 4.0) as usize;
            (NORMAL_TARGET_FISH + bonus).min(MAX_FISH)
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn init_bubbles(&mut self) {
        let mut r = Rng::new(self.s.rng.0 ^ 0x51A7_2025);
        for b in &mut self.bubbles {
            *b = AmbientBubble {
                x: 20.0 + r.float() * (STAGE_W - 40.0),
                y: 20.0 + r.float() * (STAGE_H - 40.0),
                r: 1.6 + r.float() * 3.0,
                speed: 22.0 + r.float() * 32.0,
                wobble: r.float() * TAU,
            };
        }
    }

    fn pick_enemy_size(&mut self, force_edible: bool) -> f32 {
        let p = self.s.size;
        let u = self.s.rng.float();
        let raw = if force_edible || u < 0.48 {
            // Guaranteed smaller prey: mix of tiny minnows and juicy medium prey
            if !force_edible && u < 0.12 && p > 28.0 {
                4.5 + self.s.rng.float() * (p * 0.28).min(18.0)
            } else {
                let lo = (p * 0.30).max(4.0);
                let hi = (p - 1.2).max(lo + 0.5);
                lo + self.s.rng.float() * (hi - lo)
            }
        } else if u < 0.74 {
            // Near-size rivals just smaller or slightly larger
            let s = p * (0.82 + 0.48 * self.s.rng.float());
            if (s - p).abs() < 1.0 {
                if self.s.rng.below(2) == 0 {
                    (p - 1.4).max(4.0)
                } else {
                    p + 1.5
                }
            } else {
                s
            }
        } else {
            // Dangerous predators scaling alongside player up to apex range
            let lo = (p * 1.16).max(20.0).min(WIN_SIZE + 8.0);
            let hi = (p * 2.05).max(74.0).min(WIN_SIZE + 28.0);
            let span = (hi - lo).max(4.0);
            lo + self.s.rng.float() * span
        };
        raw.clamp(3.8, WIN_SIZE + 30.0)
    }

    fn spawn_enemy(&mut self, on_stage: bool, force_edible: bool) {
        let Some(slot) = self.s.fish.iter().position(|f| f.active == 0) else {
            return;
        };
        let size = self.pick_enemy_size(force_edible);
        let dir = if self.s.rng.below(2) == 0 { 1.0 } else { -1.0 };
        let size_factor = 1.14 - 0.32 * (size / 220.0).clamp(0.0, 1.0);
        let base_spd = if self.is_frenzy() { 2.3 + self.s.rng.float() * 4.8 } else { 1.5 + self.s.rng.float() * 3.8 };
        let vx = dir * (base_spd * size_factor).max(1.2);
        let vy = (self.s.rng.float() - 0.5) * 0.42;

        let margin = size * 1.25 + 22.0;
        let (x, y) = if on_stage {
            // Safe initial placement away from player start (px, py)
            let mut sx = 35.0 + self.s.rng.float() * (STAGE_W - 70.0);
            let mut sy = 26.0 + self.s.rng.float() * (STAGE_H - 60.0);
            for _ in 0..8 {
                let dx = (sx - self.s.px).abs();
                let dy = (sy - self.s.py).abs();
                if size < self.s.size || dx > size + self.s.size + 70.0 || dy > 80.0 {
                    break;
                }
                sx = 35.0 + self.s.rng.float() * (STAGE_W - 70.0);
                sy = 26.0 + self.s.rng.float() * (STAGE_H - 60.0);
            }
            (sx, sy)
        } else {
            let sx = if dir > 0.0 { -margin } else { STAGE_W + margin };
            let sy = 24.0 + self.s.rng.float() * (STAGE_H - 54.0);
            (sx, sy)
        };

        // Pick reef palette; predators lean slightly more toward bold reds/violets/blues
        let pal = if size >= self.s.size && self.s.rng.below(3) != 0 {
            match self.s.rng.below(4) {
                0 => 6,
                1 => 7,
                2 => 5,
                _ => 0,
            }
        } else {
            self.s.rng.below(NUM_PALETTES as u32)
        };

        self.s.fish[slot] = EnemyFish { x, y, vx, vy, size, phase: self.s.rng.float() * TAU, palette: pal, active: 1 };
    }

    fn eat_fish(&mut self, idx: usize) -> u32 {
        let f = self.s.fish[idx];
        let fx = f.x.clamp(24.0, STAGE_W - 24.0);
        let fy = f.y.clamp(24.0, STAGE_H - 24.0);
        let gain = f.size / GROWTH_DIV;
        let pts = ((f.size * SCORE_MULT).round() as u32).max(6);

        self.s.size += gain;
        self.s.score = self.s.score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);
        self.s.eaten = self.s.eaten.saturating_add(1);
        self.s.chomp_frames = 7.5;
        self.s.fish[idx].active = 0;

        // Bubble burst + splash ring at eaten position
        let pal = REEF_PALETTES[(f.palette as usize) % NUM_PALETTES];
        self.fx.burst(&mut self.s.rng, fx, fy, 10, 120.0, 3.2, 460, C_CYAN, -65.0);
        self.fx.burst(&mut self.s.rng, fx, fy, 6, 95.0, 2.5, 360, pal.body, 25.0);
        self.fx.emit(fx, fy, 0.0, 0.0, 0.0, 0.0, 3.0, 22.0 + f.size * 0.4, C_WHITE, 0.75, 280, true);
        self.popups.push("CHOMP!", fx, (fy - 14.0).max(38.0), 13.0, C_GOLD, 650);

        if self.s.size >= WIN_SIZE {
            self.s.won = 1;
            self.s.over = 1;
            self.s.ptr_active = 0;
            self.fx.burst(&mut self.s.rng, self.s.px, self.s.py, 26, 190.0, 5.0, 780, C_GOLD, -40.0);
            self.fx.burst(&mut self.s.rng, self.s.px, self.s.py, 22, 165.0, 4.5, 720, C_CYAN, -75.0);
            self.popups.push("APEX KING!", STAGE_W * 0.5, 130.0, 18.0, C_GOLD, 1600);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_WIN | wg::EV_GAMEOVER;
            }
            return 0;
        }

        if f.size >= self.s.size * 0.48 {
            wg::EV_BLIP | wg::EV_HIT
        } else {
            wg::EV_BLIP
        }
    }

    fn kill_player(&mut self) -> u32 {
        self.s.over = 1;
        self.s.won = 0;
        self.s.hurt_frames = 14.0;
        self.s.ptr_active = 0;
        self.s.best = self.s.best.max(self.s.score);

        let (px, py) = (self.s.px, self.s.py);
        self.fx.burst(&mut self.s.rng, px, py, 20, 175.0, 4.8, 620, C_CORAL_RED, 30.0);
        self.fx.burst(&mut self.s.rng, px, py, 16, 145.0, 3.6, 540, C_CYAN, -70.0);
        self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 4.0, 44.0, C_WHITE, 0.9, 360, true);
        self.shake.trigger(8.5, 440);
        self.popups.push("GULP!", px, (py - 18.0).max(40.0), 15.0, C_CORAL_RED, 950);

        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }
        0
    }

    fn step_physics(&mut self, f: f32, input: &Input) -> (u32, bool) {
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;

        let turbo = (input.held & (wg::A | wg::B)) != 0;
        let accel = if turbo { TURBO_ACCEL } else { SWIM_ACCEL };

        if (input.held & wg::LEFT) != 0 {
            ax -= accel;
        }
        if (input.held & wg::RIGHT) != 0 {
            ax += accel;
        }
        if (input.held & wg::UP) != 0 {
            ay -= accel;
        }
        if (input.held & wg::DOWN) != 0 {
            ay += accel;
        }

        // Pointer / touch steering toward cursor while M_LEFT is held
        if self.s.ptr_active != 0 && ax == 0.0 && ay == 0.0 {
            let dx = self.s.ptr_x - self.s.px;
            let dy = self.s.ptr_y - self.s.py;
            let dist = dx.hypot(dy);
            if dist > 4.0 {
                let ramp = (dist / 22.0).clamp(0.25, 1.0);
                ax = (dx / dist) * accel * ramp;
                ay = (dy / dist) * accel * ramp;
            }
        }

        self.s.swimming = u32::from(ax != 0.0 || ay != 0.0);
        if ax < -0.02 {
            self.s.facing = -1;
        } else if ax > 0.02 {
            self.s.facing = 1;
        }

        // Exact analytical continuous integration of Flash `v = v * 0.97 + accel`
        let damp = WATER_DRAG.powf(f);
        let inv_one_minus_drag = 1.0 / (1.0 - WATER_DRAG);
        if ax != 0.0 {
            let v_eq = ax * inv_one_minus_drag;
            self.s.vx = v_eq + (self.s.vx - v_eq) * damp;
        } else {
            self.s.vx *= damp;
        }
        if ay != 0.0 {
            let v_eq = ay * inv_one_minus_drag;
            self.s.vy = v_eq + (self.s.vy - v_eq) * damp;
        } else {
            self.s.vy *= damp;
        }

        // Horizontal wrap at stage bounds 0 <-> 550
        self.s.px += self.s.vx * f;
        if self.s.px > STAGE_W {
            self.s.px -= STAGE_W;
        } else if self.s.px < 0.0 {
            self.s.px += STAGE_W;
        }

        // Vertical clamp inside pond with vy zeroed on edge touch
        let next_y = self.s.py + self.s.vy * f;
        if next_y > PLAY_TOP && next_y < PLAY_BOT {
            self.s.py = next_y;
        } else {
            self.s.py = next_y.clamp(PLAY_TOP, PLAY_BOT);
            self.s.vy = 0.0;
        }

        if self.s.chomp_frames > 0.0 {
            self.s.chomp_frames = (self.s.chomp_frames - f).max(0.0);
        }
        if self.s.hurt_frames > 0.0 {
            self.s.hurt_frames = (self.s.hurt_frames - f).max(0.0);
        }

        // Update enemy fish & check Flash-style elliptical overlap
        let mut ev = 0u32;
        for i in 0..MAX_FISH {
            if self.s.fish[i].active == 0 {
                continue;
            }
            self.s.fish[i].x += self.s.fish[i].vx * f;
            self.s.fish[i].y += self.s.fish[i].vy * f;
            self.s.fish[i].phase = (self.s.fish[i].phase + 0.18 * f * (1.0 + self.s.fish[i].vx.abs() * 0.14)) % TAU;

            // Gentle vertical bounce inside pond so schools stay visible
            if self.s.fish[i].y < 20.0 {
                self.s.fish[i].y = 20.0;
                self.s.fish[i].vy = self.s.fish[i].vy.abs();
            } else if self.s.fish[i].y > STAGE_H - 26.0 {
                self.s.fish[i].y = STAGE_H - 26.0;
                self.s.fish[i].vy = -self.s.fish[i].vy.abs();
            }

            let margin = self.s.fish[i].size * 1.4 + 48.0;
            if self.s.fish[i].x > STAGE_W + margin || self.s.fish[i].x < -margin {
                self.s.fish[i].active = 0;
                continue;
            }

            // Authentic Fishy! collision check: |dx| < s1 + s2 && |dy| < (s1 + s2) / 3
            let sum = self.s.size + self.s.fish[i].size;
            let dx = (self.s.fish[i].x - self.s.px).abs();
            let dy = (self.s.fish[i].y - self.s.py).abs();
            if dx < sum && dy < sum / 3.0 {
                if self.s.size > self.s.fish[i].size {
                    ev |= self.eat_fish(i);
                    if self.s.over != 0 {
                        return (ev, true);
                    }
                } else {
                    ev |= self.kill_player();
                    return (ev, true);
                }
            }
        }

        // Maintain active school density
        let active_count = self.s.fish.iter().filter(|e| e.active != 0).count();
        let target = self.target_fish_count();
        self.s.spawn_timer = (self.s.spawn_timer - f).max(0.0);
        if active_count < target && self.s.spawn_timer <= 0.0 {
            let edible_count = self.s.fish.iter().filter(|e| e.active != 0 && e.size < self.s.size).count();
            let force_edible = edible_count < (target / 3).max(2);
            self.spawn_enemy(false, force_edible);
            self.s.spawn_timer =
                if self.is_frenzy() { 2.2 + self.s.rng.float() * 3.5 } else { 6.0 + self.s.rng.float() * 7.5 };
        }

        (ev, false)
    }

    fn draw_pond_background(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let w = bx1 - bx0;

        // Tall portrait sky above surface if viewport shows y < 0
        if by0 < 0.0 {
            s.rect_grad(bx0, by0, w, -by0 + 2.0, 0.0, C_SKY_TOP, C_SKY_HORIZON, 1.0);
            s.disc(110.0, -75.0, 26.0, C_GOLD, 0.9);
            s.disc(110.0, -75.0, 38.0, C_GOLD, 0.2);
            s.ellipse(270.0, -68.0, 44.0, 14.0, C_WHITE, 0.72);
            s.ellipse(420.0, -90.0, 36.0, 12.0, C_WHITE, 0.68);
        }

        // Main tropical pond water gradient
        let top_y = 0.0f32.max(by0);
        let water_bot = STAGE_H.max(by1);
        s.rect_grad(bx0, top_y, w, (STAGE_H - top_y).max(1.0), 0.0, C_WATER_TOP, C_WATER_MID, 1.0);
        s.rect_grad(bx0, STAGE_H * 0.48, w, STAGE_H * 0.52, 0.0, C_WATER_MID, C_WATER_DEEP, 0.88);
        if water_bot > STAGE_H {
            s.rect_grad(bx0, STAGE_H, w, water_bot - STAGE_H, 0.0, C_WATER_DEEP, C_WATER_ABYSS, 1.0);
        }

        // Static sunlit diagonal rays from water surface
        for i in 0..6 {
            let x_top = -30.0 + i as f32 * 108.0;
            let rw = 26.0 + (i % 3) as f32 * 12.0;
            s.quad(
                (x_top, 0.0),
                (x_top + rw, 0.0),
                (x_top + rw + 120.0, STAGE_H - 20.0),
                (x_top + 65.0, STAGE_H - 20.0),
                C_CAUSTIC,
                0.08 + (i % 2) as f32 * 0.03,
            );
        }

        // Distant reef silhouettes along lower pond
        let reef_hills = [
            (bx0, STAGE_H - 36.0),
            (45.0, STAGE_H - 64.0),
            (130.0, STAGE_H - 42.0),
            (225.0, STAGE_H - 76.0),
            (330.0, STAGE_H - 46.0),
            (430.0, STAGE_H - 70.0),
            (525.0, STAGE_H - 44.0),
            (bx1, STAGE_H - 52.0),
            (bx1, STAGE_H),
            (bx0, STAGE_H),
        ];
        s.fill_poly(&reef_hills, C_REEF_FAR, 0.65);

        let mid_hills = [
            (bx0, STAGE_H - 24.0),
            (95.0, STAGE_H - 48.0),
            (185.0, STAGE_H - 28.0),
            (285.0, STAGE_H - 54.0),
            (395.0, STAGE_H - 30.0),
            (485.0, STAGE_H - 50.0),
            (bx1, STAGE_H - 28.0),
            (bx1, STAGE_H),
            (bx0, STAGE_H),
        ];
        s.fill_poly(&mid_hills, C_REEF_MID, 0.55);

        // Decorative seabed corals
        let corals = [
            (62.0, STAGE_H - 22.0, 14.0, C_CORAL_PINK),
            (204.0, STAGE_H - 20.0, 12.0, C_CORAL_VIOLET),
            (356.0, STAGE_H - 21.0, 15.0, C_CORAL_PINK),
            (492.0, STAGE_H - 22.0, 13.0, C_CORAL_VIOLET),
        ];
        for (cx, cy, ch, col) in corals {
            s.line(cx, cy, cx - 5.0, cy - ch, 2.2, col, 0.85);
            s.line(cx, cy, cx, cy - ch * 1.2, 2.4, col, 0.9);
            s.line(cx, cy, cx + 5.5, cy - ch * 0.9, 2.1, col, 0.85);
            s.disc(cx - 5.0, cy - ch, 2.6, col, 0.9);
            s.disc(cx, cy - ch * 1.2, 2.8, col, 0.9);
            s.disc(cx + 5.5, cy - ch * 0.9, 2.4, col, 0.9);
        }

        // Sandy seabed floor
        let sand_y = STAGE_H - 24.0;
        s.rect_grad(bx0, sand_y, w, 28.0, 0.0, C_SAND_LIGHT, C_SAND_MID, 1.0);
        if by1 > STAGE_H {
            s.rect_grad(bx0, STAGE_H, w, by1 - STAGE_H, 0.0, C_SAND_MID, C_SAND_DARK, 1.0);
        }
        // Soft sand dunes & seabed pebbles
        for i in 0..7 {
            let dx = 38.0 + i as f32 * 82.0;
            s.ellipse(dx, sand_y + 2.0, 52.0, 8.5, C_SAND_LIGHT, 0.72);
        }
        let pebbles = [
            (34.0, STAGE_H - 12.0, 6.0, 3.2, C_PEBBLE_A),
            (92.0, STAGE_H - 8.0, 4.5, 2.4, C_PEBBLE_B),
            (158.0, STAGE_H - 13.0, 7.2, 3.5, C_PEBBLE_A),
            (242.0, STAGE_H - 9.0, 5.5, 2.8, C_PEBBLE_B),
            (318.0, STAGE_H - 14.0, 6.8, 3.0, C_PEBBLE_A),
            (412.0, STAGE_H - 8.0, 5.0, 2.5, C_PEBBLE_B),
            (476.0, STAGE_H - 12.0, 7.5, 3.4, C_PEBBLE_A),
            (522.0, STAGE_H - 9.0, 4.6, 2.3, C_PEBBLE_B),
        ];
        for (px, py, rx, ry, col) in pebbles {
            s.ellipse(px, py, rx, ry, col, 0.88);
        }

        // Crisp water surface shimmer line
        s.line(bx0, 1.5, bx1, 1.5, 1.6, C_SURFACE_GLINT, 0.65);
    }

    fn draw_seaweed_and_rays(&self, s: &mut Screen) {
        // Gentle moving caustic light columns
        for i in 0..3 {
            let drift = (self.anim_time * 0.55 + i as f32 * 2.1).sin() * 22.0;
            let x = 95.0 + i as f32 * 165.0 + drift;
            s.quad((x, 0.0), (x + 28.0, 0.0), (x + 92.0, STAGE_H - 22.0), (x + 48.0, STAGE_H - 22.0), C_CAUSTIC, 0.06);
        }

        // 10 swaying underwater plants (referencing Flash `plant1..10`)
        let bases = [26.0, 74.0, 128.0, 176.0, 232.0, 288.0, 344.0, 398.0, 462.0, 518.0];
        for (idx, &bx) in bases.iter().enumerate() {
            let h = 44.0 + ((idx * 17) % 34) as f32;
            let segs = 5;
            let seg_h = h / segs as f32;
            let mut px = bx;
            let mut py = STAGE_H - 18.0;
            let col = if idx % 2 == 0 { C_KELP_MID } else { C_KELP_DARK };
            let tip_col = if idx % 2 == 0 { C_KELP_BRIGHT } else { C_KELP_MID };
            for step in 1..=segs {
                let frac = step as f32 / segs as f32;
                let sway = (self.anim_time * 2.1 + idx as f32 * 0.78 + frac * 1.4).sin() * (4.5 * frac * frac);
                let nx = bx + sway;
                let ny = STAGE_H - 18.0 - step as f32 * seg_h;
                let r0 = 3.2 * (1.0 - 0.55 * ((step - 1) as f32 / segs as f32));
                let r1 = 3.2 * (1.0 - 0.65 * frac);
                let c = mix(tip_col, col, frac);
                s.line_grad(px, py, nx, ny, r0, r1, c, c, 0.9);
                px = nx;
                py = ny;
            }
        }

        // Rising ambient bubbles
        for b in &self.bubbles {
            let wx = b.x + (self.anim_time * 2.4 + b.wobble).sin() * 3.5;
            s.disc(wx, b.y, b.r, C_CAUSTIC, 0.14);
            s.ring(wx, b.y, b.r, (b.r * 0.25).max(0.5), C_WHITE, 0.42);
            s.disc(wx - b.r * 0.3, b.y - b.r * 0.3, (b.r * 0.28).max(0.4), C_WHITE, 0.65);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_vector_fish(
        &self,
        s: &mut Screen,
        x: f32,
        y: f32,
        size: f32,
        facing: f32,
        tilt: f32,
        tail_phase: f32,
        pal: FishPalette,
        predator: bool,
        is_player: bool,
        chomp: f32,
    ) {
        let sc = size / 20.0;
        let xf = Transform::trs(x, y, tilt, facing * sc, sc);
        let wag = tail_phase.sin() * if is_player { 4.2 } else { 3.5 };
        let fin_wag = (tail_phase * 1.3).cos() * 1.4;

        // Soft safe-to-eat glow behind smaller edible fish
        if !is_player && !predator {
            s.ellipse(x, y, size * 1.05, size * 0.56, C_EDIBLE_HALO, 0.15);
        }

        // Tail fin
        if predator {
            let tail = [
                (-13.2, -2.4),
                (-24.2, -9.6 + wag * 0.72),
                (-18.2, wag * 0.4),
                (-24.2, 9.6 + wag * 0.72),
                (-13.2, 2.4),
            ];
            s.fill_poly_xf(&tail, &xf, pal.fin, 0.96);
            s.polyline_xf(&tail, true, &xf, 0.5, pal.outline, 0.78);
        } else {
            let tail = [
                (-11.4, -2.2),
                (-21.2, -7.8 + wag * 0.72),
                (-18.5, wag * 0.45),
                (-21.2, 7.8 + wag * 0.72),
                (-11.4, 2.2),
            ];
            s.fill_poly_xf(&tail, &xf, pal.fin, 0.96);
            s.polyline_xf(&tail, true, &xf, 0.45, pal.outline, 0.72);
        }

        // Dorsal & ventral fins
        if predator {
            let dorsal = [(-5.0, -7.8), (-1.8, -14.8), (3.8, -12.6), (5.0, -7.6)];
            s.fill_poly_xf(&dorsal, &xf, pal.fin, 0.96);
            s.polyline_xf(&dorsal, true, &xf, 0.45, pal.outline, 0.75);
            let ventral = [(-5.0, 6.2), (-7.2, 11.4), (-1.2, 10.0), (1.0, 6.8)];
            s.fill_poly_xf(&ventral, &xf, pal.fin, 0.92);
        } else {
            let dorsal = [(-5.8, -6.4), (-3.2, -12.8), (2.8, -11.6), (5.8, -7.4)];
            s.fill_poly_xf(&dorsal, &xf, pal.fin, 0.95);
            s.polyline_xf(&dorsal, true, &xf, 0.42, pal.outline, 0.65);
            let ventral = [(-5.0, 6.0), (-6.5, 10.8), (-1.0, 9.8), (1.2, 6.6)];
            s.fill_poly_xf(&ventral, &xf, pal.fin, 0.92);
        }

        // Main body silhouette
        if predator {
            let body = [
                (20.5, -0.8),
                (14.5, -5.2),
                (6.5, -8.4),
                (-3.0, -8.6),
                (-11.5, -5.0),
                (-14.5, -2.4),
                (-14.5, 2.4),
                (-10.5, 5.4),
                (-2.0, 7.6),
                (7.5, 6.8),
                (13.0, 5.0),
                (18.8, 3.6),
                (12.8, 1.8),
                (13.2, 1.0),
            ];
            s.fill_poly_xf(&body, &xf, pal.body, 1.0);

            // Dorsal shading & belly highlight
            let back = [
                (19.2, -1.0),
                (14.0, -4.8),
                (6.5, -7.9),
                (-2.5, -8.1),
                (-10.5, -4.8),
                (-5.0, -3.5),
                (6.0, -3.6),
                (14.5, -2.2),
            ];
            s.fill_poly_xf(&back, &xf, pal.back, 0.72);
            let belly = [(-10.5, 4.8), (-2.0, 7.1), (7.5, 6.4), (12.6, 4.6), (10.0, 2.5), (1.0, 3.0), (-7.0, 2.4)];
            s.fill_poly_xf(&belly, &xf, pal.belly, 0.72);

            // Predator stripes
            let s1 = [(2.5, -7.6), (4.8, -7.8), (3.8, 1.5), (1.5, 1.5)];
            let s2 = [(-3.8, -8.0), (-1.4, -8.1), (-2.4, 2.0), (-4.8, 1.8)];
            s.fill_poly_xf(&s1, &xf, pal.stripe, 0.55);
            s.fill_poly_xf(&s2, &xf, pal.stripe, 0.55);

            // Open jaw cavity + sharp white teeth
            let jaw = [(19.5, -0.4), (13.2, 1.0), (12.8, 1.8), (18.2, 3.3), (14.8, 1.6)];
            s.fill_poly_xf(&jaw, &xf, C_MOUTH_DARK, 0.95);
            let t1 = xf.apply(18.4, -0.3);
            let t2 = xf.apply(16.6, -0.1);
            let t3 = xf.apply(17.5, 1.4);
            s.tri(t1, t2, t3, C_WHITE, 0.96);
            let b1 = xf.apply(17.2, 3.1);
            let b2 = xf.apply(15.4, 2.5);
            let b3 = xf.apply(16.2, 1.3);
            s.tri(b1, b2, b3, C_WHITE, 0.96);

            s.polyline_xf(&body, true, &xf, 0.55, pal.outline, 0.88);
        } else {
            let body = [
                (18.0, 0.0),
                (15.2, -4.6),
                (9.2, -7.8),
                (1.0, -8.8),
                (-7.5, -6.4),
                (-12.2, -2.6),
                (-12.2, 2.6),
                (-7.5, 6.4),
                (1.0, 8.8),
                (9.2, 7.8),
                (15.2, 4.6),
            ];
            s.fill_poly_xf(&body, &xf, pal.body, 1.0);

            let back = [
                (16.5, -1.2),
                (13.8, -4.4),
                (8.8, -7.2),
                (1.0, -8.2),
                (-7.0, -5.8),
                (-10.8, -2.4),
                (-4.0, -3.5),
                (5.0, -3.6),
                (12.5, -2.2),
            ];
            s.fill_poly_xf(&back, &xf, pal.back, 0.78);

            let belly = [(15.0, 2.2), (9.2, 7.2), (1.0, 8.2), (-7.2, 5.8), (-11.0, 2.4), (-4.0, 2.2), (6.0, 2.6)];
            s.fill_poly_xf(&belly, &xf, pal.belly, 0.78);

            // Species markings
            match pal.pattern {
                0 => {
                    let b1 = [(4.0, -8.0), (6.5, -7.5), (6.2, 7.6), (3.6, 8.0)];
                    let b2 = [(-4.2, -7.2), (-1.8, -7.8), (-2.0, 7.8), (-4.5, 7.2)];
                    s.fill_poly_xf(&b1, &xf, pal.stripe, 0.72);
                    s.fill_poly_xf(&b2, &xf, pal.stripe, 0.72);
                }
                1 => {
                    for (sx, sy, sr) in [(2.5, -2.5, 2.0), (-3.0, 1.5, 1.8), (-7.0, -1.5, 1.4)] {
                        let c = xf.apply(sx, sy);
                        s.disc(c.0, c.1, (sr * sc).max(0.8), pal.stripe, 0.78);
                    }
                }
                _ => {
                    let stripe = [(-10.5, -1.0), (8.5, -1.5), (8.5, 0.8), (-10.5, 1.0)];
                    s.fill_poly_xf(&stripe, &xf, pal.stripe, 0.78);
                }
            }

            s.polyline_xf(&body, true, &xf, if is_player { 0.65 } else { 0.5 }, pal.outline, 0.85);

            // Chomp mouth or friendly smile
            if is_player && chomp > 0.05 {
                let mc = xf.apply(16.0, 1.0);
                s.disc(mc.0, mc.1, (3.2 * sc * chomp.clamp(0.4, 1.0)).max(1.2), C_MOUTH_DARK, 0.95);
            } else {
                let m0 = xf.apply(14.8, 1.8);
                let m1 = xf.apply(17.5, 0.8);
                s.line(m0.0, m0.1, m1.0, m1.1, (0.55 * sc).max(0.45), pal.outline, 0.82);
            }
        }

        // Gill line & fluttering pectoral fin
        let gill = [(7.0, -3.2), (8.0, 0.0), (6.6, 3.2)];
        s.polyline_xf(&gill, false, &xf, 0.45, pal.outline, 0.6);

        let pec = [(2.6, 1.2), (-3.2, 2.8 + fin_wag * 0.45), (-4.6, 6.0 + fin_wag), (1.8, 4.8)];
        s.fill_poly_xf(&pec, &xf, pal.fin, 0.92);
        s.polyline_xf(&pec, true, &xf, 0.35, pal.outline, 0.65);

        // Expressive eye
        let eye_c = xf.apply(if predator { 11.8 } else { 11.2 }, if predator { -2.8 } else { -2.4 });
        let eye_r = (3.1 * sc).max(1.3);
        let sclera = if predator { C_DANGER_EYE } else { C_WHITE };
        s.disc(eye_c.0, eye_c.1, eye_r, sclera, 1.0);
        s.ring(eye_c.0, eye_c.1, eye_r, (0.45 * sc).max(0.35), pal.outline, 0.85);

        let pup_c = xf.apply(if predator { 12.6 } else { 11.9 }, if predator { -2.8 } else { -2.4 });
        let pup_r = (1.65 * sc).max(0.75);
        s.disc(pup_c.0, pup_c.1, pup_r, C_BLACK, 1.0);

        let glint_c = xf.apply(if predator { 13.0 } else { 12.4 }, -3.2);
        s.disc(glint_c.0, glint_c.1, (0.72 * sc).max(0.4), C_WHITE, 0.9);

        if predator {
            let b0 = xf.apply(9.0, -5.6);
            let b1 = xf.apply(14.6, -4.0);
            s.line(b0.0, b0.1, b1.0, b1.1, (0.75 * sc).max(0.6), C_DANGER_BROW, 0.92);
        }
    }

    fn draw_player(&self, s: &mut Screen) {
        let player_pal = FishPalette {
            body: C_PLAYER_BODY,
            back: C_PLAYER_BACK,
            belly: C_PLAYER_BELLY,
            fin: C_PLAYER_FIN,
            stripe: C_WHITE,
            outline: C_PLAYER_OUTLINE,
            pattern: 0,
        };
        let chomp = (self.s.chomp_frames / 7.5).clamp(0.0, 1.0);
        let bounce = 1.0 + 0.10 * (chomp * PI).sin();
        let draw_size = self.s.size * bounce;
        let facing = self.s.facing as f32;
        let tilt = self.player_tilt * facing;

        if self.s.over != 0 && self.s.won == 0 {
            // Brief flash aura on defeat before settling
            if self.s.hurt_frames > 0.0 {
                s.disc(self.s.px, self.s.py, self.s.size * 0.9, C_CORAL_RED, 0.25);
            }
            return;
        }

        // Apex glow when near WIN_SIZE
        if self.s.size >= WIN_SIZE * 0.72 {
            let pulse = 0.14 + 0.08 * (self.anim_time * 4.5).sin();
            s.ellipse(self.s.px, self.s.py, draw_size * 1.15, draw_size * 0.62, C_GOLD, pulse);
        }

        self.draw_vector_fish(
            s,
            self.s.px,
            self.s.py,
            draw_size,
            facing,
            tilt,
            self.player_tail,
            player_pal,
            false,
            true,
            chomp,
        );

        // Seamless horizontal edge wrap visual mirror
        let margin = draw_size * 1.3;
        if self.s.px < margin {
            self.draw_vector_fish(
                s,
                self.s.px + STAGE_W,
                self.s.py,
                draw_size,
                facing,
                tilt,
                self.player_tail,
                player_pal,
                false,
                true,
                chomp,
            );
        } else if self.s.px > STAGE_W - margin {
            self.draw_vector_fish(
                s,
                self.s.px - STAGE_W,
                self.s.py,
                draw_size,
                facing,
                tilt,
                self.player_tail,
                player_pal,
                false,
                true,
                chomp,
            );
        }
    }

    fn draw_enemies(&self, s: &mut Screen) {
        // Draw smaller fish first, larger predators on top
        let mut order: [usize; MAX_FISH] = core::array::from_fn(|i| i);
        let active_len = {
            let mut n = 0;
            for i in 0..MAX_FISH {
                if self.s.fish[i].active != 0 {
                    order[n] = i;
                    n += 1;
                }
            }
            n
        };
        order[..active_len].sort_by(|&a, &b| self.s.fish[a].size.total_cmp(&self.s.fish[b].size));

        for &idx in &order[..active_len] {
            let f = self.s.fish[idx];
            let facing = if f.vx >= 0.0 { 1.0 } else { -1.0 };
            let tilt = (f.vy * 0.08).clamp(-0.22, 0.22) * facing;
            let pal = REEF_PALETTES[(f.palette as usize) % NUM_PALETTES];
            let predator = f.size >= self.s.size;
            self.draw_vector_fish(s, f.x, f.y, f.size, facing, tilt, f.phase, pal, predator, false, 0.0);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_frenzy() { "FRENZY" } else { "NORMAL" };
        let mode_col = if self.is_frenzy() { C_ORANGE } else { C_CYAN };

        // Top-left frosted glass HUD card
        s.rect(8.0, 7.0, 412.0, 30.0, 7.0, C_HUD_BG, 0.82);
        s.rect_outline(8.0, 7.0, 412.0, 30.0, 7.0, 0.9, C_HUD_LINE, 0.78);

        let score_str = format!("SCORE {}", self.s.score);
        let size_int = self.s.size.round() as i32;
        let size_str = format!("SIZE {}", size_int);
        let eaten_str = format!("EATEN {}", self.s.eaten);

        s.text(&score_str, 17.0, 22.0, 11.5, C_WHITE, 1.0);
        s.text(&size_str, 114.0, 22.0, 11.0, C_GOLD, 1.0);

        // Growth progress bar toward WIN_SIZE
        let prog = ((self.s.size - START_SIZE) / (WIN_SIZE - START_SIZE)).clamp(0.0, 1.0);
        let bar_x = 176.0;
        let bar_y = 17.0;
        let bar_w = 88.0;
        let bar_h = 10.0;
        s.rect(bar_x, bar_y, bar_w, bar_h, 4.0, C_BLACK, 0.55);
        if prog > 0.01 {
            let fill_c = if prog > 0.75 {
                C_GOLD
            } else if prog > 0.35 {
                C_GREEN
            } else {
                C_CYAN
            };
            s.rect(bar_x + 1.0, bar_y + 1.0, ((bar_w - 2.0) * prog).max(4.0), bar_h - 2.0, 3.5, fill_c, 0.95);
        }
        s.rect_outline(bar_x, bar_y, bar_w, bar_h, 4.0, 0.7, C_HUD_LINE, 0.75);

        s.text(&eaten_str, 274.0, 22.0, 11.0, C_GREEN, 1.0);

        s.rect(354.0, 13.0, 58.0, 18.0, 4.5, mode_col, 0.22);
        s.rect_outline(354.0, 13.0, 58.0, 18.0, 4.5, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 383.0, 22.0, 9.5, mode_col, 1.0);

        // Top-right Restart icon button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Gentle opening hint while small
        if self.s.over == 0 && self.s.elapsed_ms < 4500 && self.s.eaten < 2 {
            let alpha = if self.s.elapsed_ms > 3400 { 1.0 - (self.s.elapsed_ms - 3400) as f32 / 1100.0 } else { 1.0 };
            s.rect(105.0, 344.0, 340.0, 26.0, 7.0, C_HUD_BG, 0.78 * alpha);
            s.rect_outline(105.0, 344.0, 340.0, 26.0, 7.0, 0.8, C_CYAN, 0.7 * alpha);
            s.text_c("SWIM WITH ARROWS / WASD OR DRAG • EAT SMALLER FISH", STAGE_W * 0.5, 357.0, 9.5, C_WHITE, alpha);
        }

        // End-of-run overlay banner
        if self.s.over != 0 {
            let (title, sub, accent) = if self.s.won != 0 {
                (
                    "APEX KING! YOU RULE THE POND!",
                    format!("SCORE {} • EATEN {} • PRESS R TO PLAY AGAIN", self.s.score, self.s.eaten),
                    C_GOLD,
                )
            } else {
                (
                    "CHOMPED BY A BIGGER FISH!",
                    format!("SIZE {} • SCORE {} • PRESS R TO RESTART", size_int, self.s.score),
                    C_CORAL_RED,
                )
            };
            s.rect(105.0, 156.0, 340.0, 62.0, 10.0, C_HUD_BG, 0.88);
            s.rect_outline(105.0, 156.0, 340.0, 62.0, 10.0, 1.2, accent, 0.92);
            s.text_c(title, STAGE_W * 0.5, 177.0, 13.5, accent, 1.0);
            s.text_c(&sub, STAGE_W * 0.5, 200.0, 10.0, C_WHITE, 0.96);
        }

        // Portrait framing when tall screen reveals extra headroom/footer
        if vy1 > STAGE_H + 38.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_HUD_LINE, 0.48);
            s.rect(20.0, STAGE_H + 20.0, STAGE_W - 40.0, 52.0, 9.0, C_HUD_BG, 0.84);
            s.rect_outline(20.0, STAGE_H + 20.0, STAGE_W - 40.0, 52.0, 9.0, 0.9, C_HUD_LINE, 0.78);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let best_str = format!("BEST {}", self.best());
            s.text("TOUCH & DRAG ANYWHERE TO STEER FISHY", 34.0, STAGE_H + 38.0, 10.5, C_WHITE, 0.96);
            s.text(&time_str, 34.0, STAGE_H + 56.0, 10.0, C_GOLD, 0.96);
            s.text_r(&best_str, STAGE_W - 34.0, STAGE_H + 56.0, 10.0, C_CYAN, 0.96);
        }
        if vy0 < -38.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_SURFACE_GLINT, 0.5);
            s.text_c("FISHY! REEF SURVIVAL", STAGE_W * 0.5, -22.0, 13.5, C_HUD_BG, 0.85);
        }
    }
}

impl Game for Fishy {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Fishy {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            bubbles: [AmbientBubble::default(); MAX_BUBBLES],
            anim_time: 0.0,
            player_tail: 0.0,
            player_tilt: 0.0,
            hover_icon: None,
        };
        g.start(1);
        g
    }

    fn save(&mut self) -> &mut Save {
        &mut self.s
    }

    fn options(&mut self) -> &mut [i32] {
        &mut self.s.opt
    }

    fn start(&mut self, seed: u32) {
        let opt = self.s.opt;
        let best = self.s.best;
        self.s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed), best, ..Save::default() };

        // Pre-populate pond with balanced mix of edible fish & predators safely away from player
        let initial_n = if self.is_frenzy() { 16 } else { 10 };
        for i in 0..initial_n {
            let on_stage = i < (initial_n * 2 / 3);
            let force_edible = i % 2 == 0;
            self.spawn_enemy(on_stage, force_edible);
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.init_bubbles();
        self.anim_time = 0.0;
        self.player_tail = 0.0;
        self.player_tilt = 0.0;
        self.hover_icon = None;
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let dt_ms = input.dt;
        let dt_s = dt_ms as f32 / 1000.0;

        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);
        self.anim_time += dt_s;

        for b in &mut self.bubbles {
            b.y -= b.speed * dt_s;
            if b.y < -8.0 {
                b.y = STAGE_H - 12.0;
            }
        }

        if self.s.over != 0 {
            self.s.ptr_active = 0;
            if self.s.hurt_frames > 0.0 {
                self.s.hurt_frames = (self.s.hurt_frames - dt_s * FLASH_FPS).max(0.0);
            }
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_WIN | wg::EV_GAMEOVER } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let speed_mag = self.s.vx.hypot(self.s.vy);
        let tail_rate = 6.5 + speed_mag * 2.2 + if self.s.swimming != 0 { 5.0 } else { 0.0 };
        self.player_tail = (self.player_tail + dt_s * tail_rate) % TAU;
        let target_tilt = (self.s.vy * 0.05).clamp(-0.28, 0.28);
        self.player_tilt = tween::damp(self.player_tilt, target_tilt, 14.0, dt_ms);

        let substeps = ((dt_ms + 16) / 17).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);
        let mut events = 0u32;
        for _ in 0..substeps {
            let (step_ev, ended) = self.step_physics(sub_f, input);
            events |= step_ev;
            if ended {
                break;
            }
        }
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.over == 0 && p.inside {
                self.s.ptr_active = 1;
                self.s.ptr_x = p.x;
                self.s.ptr_y = p.y;
            }
        }
        if (p.held & wg::M_LEFT) != 0 && self.s.over == 0 && p.inside && self.s.ptr_active != 0 {
            self.s.ptr_x = p.x;
            self.s.ptr_y = p.y;
        }
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.ptr_active = 0;
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            self.draw_pond_background(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_seaweed_and_rays(s);
            self.draw_enemies(s);
            self.draw_player(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        h = hash(h, &[hov]);
        h
    }

    fn score(&self) -> u32 {
        self.s.score
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.score)
    }

    fn over(&self) -> bool {
        self.s.over != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.size.round() as i32,
            1 => self.s.eaten as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..=1).contains(&self.s.opt[0]) {
            return false;
        }
        if self.s.elapsed_ms < 0
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || self.s.swimming > 1
            || self.s.ptr_active > 1
            || (self.s.won == 1 && self.s.over == 0)
            || (self.s.facing != -1 && self.s.facing != 1)
        {
            return false;
        }
        let scalars = [
            self.s.px,
            self.s.py,
            self.s.vx,
            self.s.vy,
            self.s.size,
            self.s.ptr_x,
            self.s.ptr_y,
            self.s.spawn_timer,
            self.s.chomp_frames,
            self.s.hurt_frames,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=STAGE_W).contains(&self.s.px)
            || !(0.0..=STAGE_H).contains(&self.s.py)
            || self.s.vx.abs() > 45.0
            || self.s.vy.abs() > 45.0
            || !(5.0..=400.0).contains(&self.s.size)
            || self.s.ptr_x.abs() > 5000.0
            || self.s.ptr_y.abs() > 5000.0
            || !(0.0..=200.0).contains(&self.s.spawn_timer)
            || !(0.0..=60.0).contains(&self.s.chomp_frames)
            || !(0.0..=60.0).contains(&self.s.hurt_frames)
        {
            return false;
        }
        for f in &self.s.fish {
            if f.active > 1
                || !f.x.is_finite()
                || !f.y.is_finite()
                || !f.vx.is_finite()
                || !f.vy.is_finite()
                || !f.size.is_finite()
                || !f.phase.is_finite()
            {
                return false;
            }
            if f.active != 0
                && (!(-500.0..=(STAGE_W + 500.0)).contains(&f.x)
                    || !(-20.0..=(STAGE_H + 20.0)).contains(&f.y)
                    || f.vx.abs() > 40.0
                    || f.vx.abs() < 0.05
                    || f.vy.abs() > 10.0
                    || !(1.0..=360.0).contains(&f.size)
                    || f.palette >= NUM_PALETTES as u32)
            {
                return false;
            }
        }
        self.s.ptr_active = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.init_bubbles();
        self.hover_icon = None;
        true
    }
}

wg::game!(Fishy);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn unique_rgb_count() -> usize {
        let len = (wg_w() * wg_h()) as usize;
        let px = unsafe { core::slice::from_raw_parts(wg_fb(), len) };
        let mut uniq: Vec<u32> = px.iter().map(|&p| p & 0x00ff_ffff).collect();
        uniq.sort_unstable();
        uniq.dedup();
        uniq.len()
    }

    #[test]
    fn init_and_normal_frenzy_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), START_SIZE as i32);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        for _ in 0..45 {
            wg_frame(0, 33);
        }
        assert!(wg_stat(2) > 0);
        let normal_save = unsafe { &*(wg_state() as *const Save) };
        let normal_active = normal_save.fish.iter().filter(|f| f.active != 0).count();
        let normal_avg_spd = normal_save.fish.iter().filter(|f| f.active != 0).map(|f| f.vx.abs()).sum::<f32>()
            / (normal_active.max(1) as f32);

        assert_eq!(wg_option(0, 1), 1);
        assert_eq!(wg_option(0, 99), 1); // out of range leaves option unchanged
        wg_init(42);
        for _ in 0..45 {
            wg_frame(0, 33);
        }
        let frenzy_save = unsafe { &*(wg_state() as *const Save) };
        let frenzy_active = frenzy_save.fish.iter().filter(|f| f.active != 0).count();
        let frenzy_avg_spd = frenzy_save.fish.iter().filter(|f| f.active != 0).map(|f| f.vx.abs()).sum::<f32>()
            / (frenzy_active.max(1) as f32);

        assert!(
            frenzy_active > normal_active,
            "Frenzy ({frenzy_active}) should have denser schools than Normal ({normal_active})"
        );
        assert!(
            frenzy_avg_spd > normal_avg_spd,
            "Frenzy ({frenzy_avg_spd}) should spawn faster fish than Normal ({normal_avg_spd})"
        );
    }

    #[test]
    fn swimming_eating_growth_score_and_stats() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(101);
        wg_resize(800, 600);

        // Swim right with momentum & wrap check
        let s0 = unsafe { &*(wg_state() as *const Save) };
        let start_x = s0.px;
        for _ in 0..10 {
            wg_frame(wg::RIGHT as i32, 33);
        }
        let s1 = unsafe { &*(wg_state() as *const Save) };
        assert!(s1.vx > 1.5, "expected rightward velocity, got {}", s1.vx);
        assert!(s1.px > start_x || s1.px < 50.0);

        // Water drag glides smoothly when key released
        let vx_before = s1.vx;
        wg_frame(0, 33);
        let s2 = unsafe { &*(wg_state() as *const Save) };
        assert!(s2.vx > 0.0 && s2.vx < vx_before, "water drag should damp velocity smoothly");

        // Place three edible fish along player's path via valid state load
        let sz = wg_state_size() as usize;
        let mut snap = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let edit = unsafe { &mut *(snap.as_mut_ptr() as *mut Save) };
        edit.fish = [EnemyFish::default(); MAX_FISH];
        edit.px = 180.0;
        edit.py = 200.0;
        edit.vx = 4.0;
        edit.vy = 0.0;
        edit.size = START_SIZE;
        edit.score = 0;
        edit.eaten = 0;
        for k in 0..3 {
            edit.fish[k] = EnemyFish {
                x: 196.0 + k as f32 * 18.0,
                y: 200.0,
                vx: -1.0,
                vy: 0.0,
                size: 12.0,
                phase: 0.0,
                palette: k as u32,
                active: 1,
            };
        }
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&snap);
        assert_eq!(wg_state_loaded(), 1);

        let mut saw_eat_ev = false;
        for _ in 0..16 {
            let ev = wg_frame(wg::RIGHT as i32, 33);
            if (ev & (wg::EV_BLIP | wg::EV_HIT) as i32) != 0 {
                saw_eat_ev = true;
            }
        }
        assert!(saw_eat_ev, "eating smaller fish should emit EV_BLIP / EV_HIT");
        assert_eq!(wg_stat(1), 3, "expected 3 eaten fish");
        assert_eq!(wg_score(), 3 * 72);
        assert!(wg_stat(0) > START_SIZE as i32, "expected size stat > 15, got {}", wg_stat(0));
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
    }

    #[test]
    fn predator_death_and_win_gameover_emitted_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        let sz = wg_state_size() as usize;
        // 1. Predator collision -> EV_GAMEOVER | EV_LOSE emitted exactly once
        let mut snap = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let s = unsafe { &mut *(snap.as_mut_ptr() as *mut Save) };
        s.fish = [EnemyFish::default(); MAX_FISH];
        s.px = 260.0;
        s.py = 200.0;
        s.vx = 0.0;
        s.vy = 0.0;
        s.size = 18.0;
        s.fish[0] = EnemyFish { x: 270.0, y: 200.0, vx: -2.0, vy: 0.0, size: 64.0, phase: 0.0, palette: 6, active: 1 };
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&snap);
        assert_eq!(wg_state_loaded(), 1);

        let lose_ev = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut lose_hits = 0;
        for _ in 0..25 {
            let ev = wg_frame(0, 33);
            if ev != 0 {
                assert_eq!(ev, lose_ev);
                lose_hits += 1;
            }
        }
        assert_eq!(lose_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // 2. Reaching WIN_SIZE -> EV_WIN | EV_GAMEOVER emitted exactly once
        wg_init(88);
        let mut win_snap = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let ws = unsafe { &mut *(win_snap.as_mut_ptr() as *mut Save) };
        ws.fish = [EnemyFish::default(); MAX_FISH];
        ws.px = 250.0;
        ws.py = 200.0;
        ws.vx = 2.0;
        ws.vy = 0.0;
        ws.size = WIN_SIZE - 0.3;
        ws.fish[0] = EnemyFish { x: 268.0, y: 200.0, vx: -1.5, vy: 0.0, size: 30.0, phase: 0.0, palette: 2, active: 1 };
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&win_snap);
        assert_eq!(wg_state_loaded(), 1);

        let win_ev = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        let mut win_hits = 0;
        for _ in 0..25 {
            let ev = wg_frame(wg::RIGHT as i32, 33);
            if ev != 0 {
                assert_eq!(ev, win_ev);
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1, "expected exactly one EV_WIN | EV_GAMEOVER");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert!(wg_stat(0) >= WIN_SIZE as i32);
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(99);
        wg_resize(800, 600);

        for i in 0..35 {
            let btn = if i % 2 == 0 { wg::RIGHT } else { wg::UP };
            wg_frame(btn as i32, 33);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "save size {sz} must be < 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_size = wg_stat(0);
        let saved_eaten = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_over = wg_over();
        assert!(saved_time > 0);

        for _ in 0..20 {
            wg_frame(wg::LEFT as i32, 33);
        }
        assert!(wg_stat(2) != saved_time || wg_over() != saved_over);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_size);
        assert_eq!(wg_stat(1), saved_eaten);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_over(), saved_over);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), START_SIZE as i32);

        // 0x00 corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        // NaN inside otherwise valid save must be rejected
        let mut bad_nan = saved.clone();
        let bad_save = unsafe { &mut *(bad_nan.as_mut_ptr() as *mut Save) };
        bad_save.px = f32::NAN;
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&bad_nan);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        for i in 0..16 {
            let btn = if i < 8 { wg::RIGHT } else { wg::UP };
            wg_frame(btn as i32, 33);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 33);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_steering_restart_and_best_score() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(420) >= 420);

        // Hold pointer at left side of pond -> Fishy steers left
        let s0 = unsafe { &*(wg_state() as *const Save) };
        let start_x = s0.px;
        wg_mouse(120, 300, 1);
        for _ in 0..12 {
            wg_frame(0, 33);
        }
        wg_mouse(120, 300, 0);
        let s1 = unsafe { &*(wg_state() as *const Save) };
        assert!(s1.px < start_x && s1.vx < 0.0, "pointer should steer Fishy leftward");

        // Click top-right Restart icon (plan 525, 22 -> ~764, 41 on 800x600)
        wg_mouse(764, 41, 1);
        let ev = wg_frame(0, 33);
        wg_mouse(764, 41, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), START_SIZE as i32);

        // Press R key to restart
        wg_frame(wg::RIGHT as i32, 33);
        assert!(wg_stat(2) > 0);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(2), 16);
        assert_eq!(wg_score(), 0);
    }
}
