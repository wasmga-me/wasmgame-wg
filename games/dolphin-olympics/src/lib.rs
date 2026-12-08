//! Dolphin Olympics — native `wasmgame-wg` port decoded from `dolphin-olympics.swf`
//! (`flash/decoded/dolphin-olympics/meta.json`, stage `640x480` @ 31 fps).
//!
//! Decoded ActionScript references and authentic gameplay mechanics:
//! - `scripts/scripts/__Packages/Game.as`: `FRAMERATE = 31`, `GRAVITY = 0.45`,
//!   `WATER_FRICTION = 0.2`, ocean surface crossing (`getTop()`), seafloor bounce
//!   (`getBottom()`), clean nose-aligned re-entry check (`bestLandingAngle = 360 - takeOffAngle`,
//!   tolerance `<= 28` deg), and belly-flop crash damping (`_loc8_ > 28`).
//! - `scripts/scripts/__Packages/Freestyle.as` & `FreestyleUI.as`: `gameTime = 120` sec
//!   timed stunt session (`2 Minutes`, plus `Extended` 180s), `360` deg `Front Flip` /
//!   `Back Flip` (`+500` base), directional `Frontside Rewind` / `Backside Rewind` (`+750`),
//!   `Barrel Roll` / `Corkscrew` (`+150`), `Tailslide` (`+150` + slide distance),
//!   diminishing harmonic multiplier accumulation (`1 / count`), `Nice Entry` speed boost
//!   & multiplier, plus `Celebration!`, `Mission to Mars!`, and `Hail Mary!` milestones.
//! - `scripts/scripts/__Packages/Player.as`, `SwimController.as`, `JumpController.as`,
//!   `SlideController.as`: `vMax = 13`, `power = 1.3`, swim boost, agile aerial flip spin,
//!   barrel roll on `DOWN`, tail-slide pop launch (`popSlide()`), and boosted `sparkle()` trail.
//! - `scripts/scripts/__Packages/Level.as`, `Fish.as`, `PowerUp.as`, `PowerUpManager.as`:
//!   multi-layer parallax waves, seafloor, clouds, seagulls, darting fish (`Gulp!`, `+vBoost`),
//!   golden star power-up rings (`+5` speed boost), and altitude fireworks.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x444F_4C50; // "DOLP"
const FLASH_FPS: f32 = 31.0;

const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 480.0;

const WATER_Y: f32 = 0.0;
const FLOOR_Y: f32 = 340.0;
const PX_PER_FT: f32 = 8.0;

const SESSION_2MIN_S: f32 = 120.0;
const SESSION_EXT_S: f32 = 180.0;

// Physics constants tuned to Flash `31 fps` feel (`vMax=13`, `power=1.3`, `GRAVITY=0.45`)
const AIR_GRAVITY: f32 = 0.45 * FLASH_FPS * FLASH_FPS; // 432.45 px/s^2
const SWIM_CRUISE_SPEED: f32 = 10.0 * FLASH_FPS; // 310 px/s
const SWIM_THRUST_SPEED: f32 = 15.8 * FLASH_FPS; // ~490 px/s
const MAX_BOOST_SPEED: f32 = 2400.0;
const MAX_TOTAL_SPEED: f32 = 2900.0;
const TURN_WATER: f32 = 4.6;
const TURN_AIR: f32 = 7.8;
const CLEAN_ENTRY_RAD: f32 = 0.56; // ~32 deg (Flash <= 28 deg + forgiving wave tangent)

const STATE_SWIM: u32 = 0;
const STATE_AIR: u32 = 1;
const STATE_SLIDE: u32 = 2;

const KIND_FISH: u32 = 1;
const KIND_RING: u32 = 2;

const MAX_COLLECT: usize = 28;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 22.0;

// Palette anchored to `flash/decoded/dolphin-olympics/meta.json` & classic ocean/cosmos gradient
const C_SPACE_TOP: u32 = hex(0x030510);
const C_SPACE_BOT: u32 = hex(0x0b1644);
const C_STRATO_BOT: u32 = hex(0x283685);
const C_SKY_TOP: u32 = hex(0x3a89f0);
const C_SKY_HORIZON: u32 = hex(0xdaf5ff);
const C_SUN: u32 = hex(0xffffcc);
const C_SUN_GLOW: u32 = hex(0xffdf8e);
const C_CLOUD: u32 = hex(0xf7f7f7);
const C_CLOUD_SHADE: u32 = hex(0xc7dcf2);
const C_AURORA_1: u32 = hex(0x2ef2aa);
const C_AURORA_2: u32 = hex(0x8c5cff);
const C_MARS: u32 = hex(0xd95836);
const C_MARS_LITE: u32 = hex(0xff8e63);
const C_ALIEN_GREEN: u32 = hex(0x00ff66);
const C_NEON_PINK: u32 = hex(0xff4da6);
const C_NEON_CYAN: u32 = hex(0x2cf5ff);
const C_DINER_METAL: u32 = hex(0x9cadc6);
const C_DINER_DARK: u32 = hex(0x1b2340);

const C_WATER_TOP: u32 = hex(0x069ad8);
const C_WATER_MID: u32 = hex(0x074b9e);
const C_WATER_DEEP: u32 = hex(0x061860);
const C_WAVE_CREST: u32 = hex(0x06d1e8);
const C_WAVE_FOAM: u32 = hex(0xffffff);
const C_SAND_TOP: u32 = hex(0xd9d885);
const C_SAND_BOT: u32 = hex(0x9a8f4c);
const C_KELP: u32 = hex(0x288c5a);
const C_CORAL: u32 = hex(0xf26b5b);

const C_DOLPHIN_BACK: u32 = hex(0x4c7de0);
const C_DOLPHIN_DARK: u32 = hex(0x1f4799);
const C_DOLPHIN_LIGHT: u32 = hex(0x8db8ff);
const C_DOLPHIN_BELLY: u32 = hex(0xeaf4ff);

const C_GOLD: u32 = hex(0xffd24c);
const C_GOLD_BRIGHT: u32 = hex(0xfff49c);
const C_ORANGE: u32 = hex(0xff922b);
const C_FISH_BODY: u32 = hex(0xff9b42);
const C_FISH_FIN: u32 = hex(0xffe066);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x000000);
const C_HUD_BG: u32 = hex(0x071336);
const C_HUD_LINE: u32 = hex(0x06d1e8);
const C_GREEN_OK: u32 = hex(0x40eb7c);
const C_RED_WARN: u32 = hex(0xff4c4c);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Collectible {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub radius: f32,
    pub phase: f32,
    pub kind: u32,
    pub active: u32,
    pub cooldown: f32,
}
unsafe impl Plain for Collectible {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub session_over: u32,
    pub pointer_down: u32,
    pub slide_ready: u32,
    pub corkscrewing: u32,
    pub state: u32,

    pub time_rem_s: f32,
    pub score: u32,
    pub best_jump: u32,
    pub max_alt_ft: u32,
    pub tricks_landed: u32,
    pub clean_streak: u32,
    pub last_entry_mult: u32,

    pub px: f32,
    pub py: f32,
    pub vx: f32,
    pub vy: f32,
    pub rot: f32,
    pub boost_speed: f32,
    pub tail_phase: f32,
    pub roll_visual: f32,

    pub jump_pts: f32,
    pub jump_mult: f32,
    pub jump_tricks: u32,
    pub jump_air_t: f32,
    pub jump_peak_alt_px: f32,
    pub jump_start_x: f32,
    pub takeoff_facing: f32,
    pub spin_accum: f32,
    pub roll_accum: f32,
    pub slide_dir: f32,
    pub slide_time: f32,

    pub last_flip_dir: i32,
    pub front_flips: u32,
    pub back_flips: u32,
    pub front_rewinds: u32,
    pub back_rewinds: u32,
    pub corkscrews: u32,
    pub tail_slides: u32,

    pub celeb_hit: u32,
    pub strato_hit: u32,
    pub mars_hit: u32,
    pub universe_hit: u32,
    pub hail_hit: u32,

    pub cam_cx: f32,
    pub cam_cy: f32,
    pub cam_zoom: f32,
    pub wave_phase: f32,
    pub ptr_plan_x: f32,
    pub ptr_plan_y: f32,
    pub banner_kind: u32, // 0=none, 1=clean entry, 2=splash, 3=slide banked
    pub banner_rem_s: f32,

    pub items: [Collectible; MAX_COLLECT],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            elapsed_ms: 0,
            gameover_emitted: 0,
            session_over: 0,
            pointer_down: 0,
            slide_ready: 0,
            corkscrewing: 0,
            state: STATE_SWIM,
            time_rem_s: SESSION_2MIN_S,
            score: 0,
            best_jump: 0,
            max_alt_ft: 0,
            tricks_landed: 0,
            clean_streak: 0,
            last_entry_mult: 1,
            px: 0.0,
            py: 120.0,
            vx: SWIM_CRUISE_SPEED,
            vy: 0.0,
            rot: 0.0,
            boost_speed: 0.0,
            tail_phase: 0.0,
            roll_visual: 0.0,
            jump_pts: 0.0,
            jump_mult: 1.0,
            jump_tricks: 0,
            jump_air_t: 0.0,
            jump_peak_alt_px: 0.0,
            jump_start_x: 0.0,
            takeoff_facing: 1.0,
            spin_accum: 0.0,
            roll_accum: 0.0,
            slide_dir: 1.0,
            slide_time: 0.0,
            last_flip_dir: 0,
            front_flips: 0,
            back_flips: 0,
            front_rewinds: 0,
            back_rewinds: 0,
            corkscrews: 0,
            tail_slides: 0,
            celeb_hit: 0,
            strato_hit: 0,
            mars_hit: 0,
            universe_hit: 0,
            hail_hit: 0,
            cam_cx: 40.0,
            cam_cy: 60.0,
            cam_zoom: 1.0,
            wave_phase: 0.0,
            ptr_plan_x: STAGE_W * 0.5,
            ptr_plan_y: STAGE_H * 0.5,
            banner_kind: 0,
            banner_rem_s: 0.0,
            items: [Collectible::default(); MAX_COLLECT],
        }
    }
}

pub struct DolphinOlympics {
    s: Save,
    trail: Trail<42>,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    hover_icon: Option<Icon>,
}

impl Default for DolphinOlympics {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn wrap_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[inline]
fn wave_height(x: f32, phase: f32) -> f32 {
    WATER_Y + (x * 0.022 + phase).sin() * 5.0 + (x * 0.051 - phase * 1.4).cos() * 2.4
}

impl DolphinOlympics {
    fn session_duration_s(&self) -> f32 {
        if self.s.opt[0] == 1 {
            SESSION_EXT_S
        } else {
            SESSION_2MIN_S
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn populate_collectibles(&mut self) {
        for i in 0..MAX_COLLECT {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let spread_x = 180.0 + self.s.rng.float() * 980.0;
            if i < 10 {
                // Underwater darting fish schools
                let y = 55.0 + self.s.rng.float() * (FLOOR_Y - 105.0);
                let dir = if self.s.rng.range(0, 2) == 0 { 1.0 } else { -1.0 };
                self.s.items[i] = Collectible {
                    x: self.s.px + side * spread_x,
                    y,
                    vx: dir * (40.0 + self.s.rng.float() * 45.0),
                    radius: 17.0,
                    phase: self.s.rng.float() * TAU,
                    kind: KIND_FISH,
                    active: 1,
                    cooldown: 0.0,
                };
            } else if i < 18 {
                // Underwater golden star rings
                let y = 52.0 + self.s.rng.float() * (FLOOR_Y - 100.0);
                self.s.items[i] = Collectible {
                    x: self.s.px + side * spread_x,
                    y,
                    vx: 0.0,
                    radius: 22.0,
                    phase: self.s.rng.float() * TAU,
                    kind: KIND_RING,
                    active: 1,
                    cooldown: 0.0,
                };
            } else {
                // Aerial & high-sky golden star rings
                let tier = i - 18;
                let y = if tier < 6 {
                    -(95.0 + self.s.rng.float() * 680.0)
                } else {
                    -(850.0 + self.s.rng.float() * 3400.0)
                };
                self.s.items[i] = Collectible {
                    x: self.s.px + side * spread_x,
                    y,
                    vx: 0.0,
                    radius: 25.0,
                    phase: self.s.rng.float() * TAU,
                    kind: KIND_RING,
                    active: 1,
                    cooldown: 0.0,
                };
            }
        }
    }

    fn respawn_collectible(&mut self, idx: usize) {
        let dir = if self.s.vx.abs() > 25.0 { self.s.vx.signum() } else { 1.0 };
        let ahead = 520.0 + self.s.rng.float() * 760.0;
        let kind = if idx < 10 { KIND_FISH } else { KIND_RING };
        let (y, vx, radius) = if kind == KIND_FISH {
            let fy = 55.0 + self.s.rng.float() * (FLOOR_Y - 105.0);
            let fdir = if self.s.rng.range(0, 2) == 0 { 1.0 } else { -1.0 };
            (fy, fdir * (40.0 + self.s.rng.float() * 45.0), 17.0)
        } else if idx < 18 {
            (52.0 + self.s.rng.float() * (FLOOR_Y - 100.0), 0.0, 22.0)
        } else {
            let base_alt = (-self.s.py).max(160.0);
            let sky_y = if self.s.rng.float() < 0.65 {
                -(90.0 + self.s.rng.float() * 720.0)
            } else {
                -(base_alt * 0.6 + 400.0 + self.s.rng.float() * 2200.0).min(7000.0)
            };
            (sky_y, 0.0, 25.0)
        };
        self.s.items[idx] = Collectible {
            x: self.s.px + dir * ahead,
            y,
            vx,
            radius,
            phase: self.s.rng.float() * TAU,
            kind,
            active: 1,
            cooldown: 0.0,
        };
    }

    fn world_from_plan(&self, plan_x: f32, plan_y: f32) -> (f32, f32) {
        let z = self.s.cam_zoom.max(0.1);
        let wx = self.s.cam_cx + (plan_x - STAGE_W * 0.5) / z;
        let wy = self.s.cam_cy + (plan_y - STAGE_H * 0.5) / z;
        (wx, wy)
    }

    fn clear_jump_accumulators(&mut self) {
        self.s.jump_pts = 0.0;
        self.s.jump_mult = 1.0;
        self.s.jump_tricks = 0;
        self.s.jump_air_t = 0.0;
        self.s.jump_peak_alt_px = 0.0;
        self.s.spin_accum = 0.0;
        self.s.roll_accum = 0.0;
        self.s.last_flip_dir = 0;
        self.s.front_flips = 0;
        self.s.back_flips = 0;
        self.s.front_rewinds = 0;
        self.s.back_rewinds = 0;
        self.s.corkscrews = 0;
        self.s.tail_slides = 0;
        self.s.corkscrewing = 0;
        self.s.celeb_hit = 0;
        self.s.strato_hit = 0;
        self.s.mars_hit = 0;
        self.s.universe_hit = 0;
        self.s.hail_hit = 0;
    }

    fn bank_final_jump(&mut self) {
        if self.s.jump_pts > 0.0 || self.s.jump_tricks > 0 {
            let mult = self.s.jump_mult.max(1.0);
            let earned = (self.s.jump_pts * mult).round() as u32;
            self.s.score = self.s.score.saturating_add(earned);
            self.s.best_jump = self.s.best_jump.max(earned);
            self.s.best = self.s.best.max(self.s.score);
            self.s.tricks_landed = self.s.tricks_landed.saturating_add(self.s.jump_tricks);
        }
        self.clear_jump_accumulators();
    }

    fn trigger_flip_award(&mut self, dir_sign: i32) -> u32 {
        let is_front = (dir_sign as f32 * self.s.takeoff_facing) > 0.0;
        let is_rewind = self.s.last_flip_dir != 0 && self.s.last_flip_dir != dir_sign;
        self.s.last_flip_dir = dir_sign;
        self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);

        let label = if is_rewind {
            self.s.jump_pts += 750.0;
            if is_front {
                self.s.front_rewinds += 1;
                self.s.jump_mult += 1.0 / self.s.front_rewinds as f32;
                "FRONTSIDE REWIND!"
            } else {
                self.s.back_rewinds += 1;
                self.s.jump_mult += 1.0 / self.s.back_rewinds as f32;
                "BACKSIDE REWIND!"
            }
        } else if is_front {
            self.s.jump_pts += 500.0;
            self.s.front_flips += 1;
            self.s.jump_mult += 1.0 / self.s.front_flips as f32;
            match self.s.front_flips {
                1 => "FRONT FLIP!",
                2 => "DOUBLE FRONT FLIP!",
                3 => "TRIPLE FRONT FLIP!",
                _ => "MEGA FRONT FLIP!",
            }
        } else {
            self.s.jump_pts += 500.0;
            self.s.back_flips += 1;
            self.s.jump_mult += 1.0 / self.s.back_flips as f32;
            match self.s.back_flips {
                1 => "BACK FLIP!",
                2 => "DOUBLE BACK FLIP!",
                3 => "TRIPLE BACK FLIP!",
                _ => "MEGA BACK FLIP!",
            }
        };

        self.popups.push(label, self.s.px, self.s.py - 28.0, 14.0, C_GOLD_BRIGHT, 850);
        self.fx.burst(&mut self.s.rng, self.s.px, self.s.py, 10, 120.0, 3.6, 420, C_GOLD, 60.0);
        wg::EV_BLIP
    }

    fn enter_water(&mut self) -> u32 {
        let vel_ang = self.s.vy.atan2(self.s.vx);
        let angle_err = tween::angle_diff(self.s.rot, vel_ang).abs();
        let real_jump = self.s.jump_air_t > 0.20 || self.s.jump_peak_alt_px > 10.0 || self.s.jump_pts > 0.0;
        let surf_y = wave_height(self.s.px, self.s.wave_phase);

        self.s.state = STATE_SWIM;
        self.s.corkscrewing = 0;

        let mut ev = 0u32;
        if real_jump {
            if angle_err <= CLEAN_ENTRY_RAD {
                // Signature Dolphin Olympics Clean Entry!
                self.s.clean_streak = self.s.clean_streak.saturating_add(1);
                let streak_bonus = 1.0 + 0.25 * (self.s.clean_streak.saturating_sub(1) as f32).min(4.0);
                let mult = 2.0 * self.s.jump_mult.max(1.0) * streak_bonus;
                let base = if self.s.jump_pts > 0.0 { self.s.jump_pts } else { (self.s.jump_air_t * 65.0).max(50.0) };
                let earned = (base * mult).round() as u32;
                self.s.score = self.s.score.saturating_add(earned);
                self.s.best_jump = self.s.best_jump.max(earned);
                self.s.best = self.s.best.max(self.s.score);
                self.s.tricks_landed = self.s.tricks_landed.saturating_add(self.s.jump_tricks);

                self.s.boost_speed = (self.s.boost_speed + 240.0).min(MAX_BOOST_SPEED);
                let spd = (self.s.vx.hypot(self.s.vy) + 190.0)
                    .max(SWIM_THRUST_SPEED + self.s.boost_speed)
                    .min(MAX_TOTAL_SPEED);
                self.s.vx = vel_ang.cos() * spd;
                self.s.vy = vel_ang.sin() * spd;
                self.s.rot = vel_ang;

                let mult_disp = mult.round().max(2.0) as u32;
                self.s.last_entry_mult = mult_disp;
                self.s.banner_kind = 1;
                self.s.banner_rem_s = 1.5;

                let lbl = if self.s.clean_streak > 1 {
                    format!("CLEAN ENTRY! x{mult_disp}")
                } else {
                    "CLEAN ENTRY! x2".to_string()
                };
                self.popups.push(&lbl, self.s.px, surf_y - 26.0, 16.0, C_WAVE_CREST, 1100);
                self.fx.emit(self.s.px, surf_y, 0.0, 0.0, 0.0, 0.0, 4.0, 42.0, C_WAVE_CREST, 0.95, 380, true);
                self.fx.burst(&mut self.s.rng, self.s.px, surf_y, 16, 175.0, 3.8, 480, C_GOLD_BRIGHT, 140.0);
                ev |= wg::EV_LEVEL;
            } else {
                // Belly flop / Splash: kills excess speed, banks jump points at 1x!
                self.s.clean_streak = 0;
                self.s.last_entry_mult = 1;
                self.s.boost_speed = 0.0;
                self.s.vx *= 0.40;
                self.s.vy *= 0.40;
                let earned = self.s.jump_pts.round() as u32;
                if earned > 0 {
                    self.s.score = self.s.score.saturating_add(earned);
                    self.s.best_jump = self.s.best_jump.max(earned);
                    self.s.best = self.s.best.max(self.s.score);
                }
                self.s.tricks_landed = self.s.tricks_landed.saturating_add(self.s.jump_tricks);
                self.s.banner_kind = 2;
                self.s.banner_rem_s = 1.2;

                self.popups.push("SPLASH!", self.s.px, surf_y - 24.0, 15.0, C_ORANGE, 950);
                self.fx.burst(&mut self.s.rng, self.s.px, surf_y, 24, 210.0, 4.8, 560, C_WHITE, 260.0);
                self.fx.burst(&mut self.s.rng, self.s.px, surf_y, 14, 150.0, 4.0, 500, C_WAVE_CREST, 220.0);
                self.shake.trigger(5.0, 260);
                ev |= wg::EV_HIT;
            }
        } else {
            self.fx.burst(&mut self.s.rng, self.s.px, surf_y, 8, 95.0, 3.0, 360, C_WHITE, 180.0);
        }

        self.clear_jump_accumulators();
        ev
    }

    fn step_physics(&mut self, dt: f32, held: u32, pressed: u32) -> u32 {
        let mut ev = 0u32;
        self.s.wave_phase = (self.s.wave_phase + dt * 3.1) % TAU;
        if self.s.banner_rem_s > 0.0 {
            self.s.banner_rem_s = (self.s.banner_rem_s - dt).max(0.0);
            if self.s.banner_rem_s == 0.0 {
                self.s.banner_kind = 0;
            }
        }

        // Steering & thrust inputs (keyboard + pointer)
        let mut steer_in = 0.0f32;
        if (held & wg::LEFT) != 0 {
            steer_in -= 1.0;
        }
        if (held & wg::RIGHT) != 0 {
            steer_in += 1.0;
        }
        let key_thrust = (held & (wg::UP | wg::A)) != 0 || (pressed & (wg::UP | wg::A)) != 0;
        let ptr_active = self.s.pointer_down != 0;

        if steer_in == 0.0 && ptr_active {
            let (wx, wy) = self.world_from_plan(self.s.ptr_plan_x, self.s.ptr_plan_y);
            let dx = wx - self.s.px;
            let dy = wy - self.s.py;
            if dx * dx + dy * dy > 144.0 {
                let target_ang = dy.atan2(dx);
                let diff = tween::angle_diff(self.s.rot, target_ang);
                steer_in = (diff * 2.5).clamp(-1.0, 1.0);
            }
        }

        let thrusting = key_thrust || ptr_active;
        let down_held = (held & wg::DOWN) != 0;
        if self.s.state == STATE_SWIM {
            self.s.slide_ready = u32::from(down_held);
        }

        let tail_rate = if thrusting || self.s.boost_speed > 80.0 { 22.0 } else { 11.0 };
        self.s.tail_phase = (self.s.tail_phase + dt * tail_rate) % TAU;

        match self.s.state {
            STATE_SWIM => {
                let spd = self.s.vx.hypot(self.s.vy);
                let speed_turn_bonus = (spd / 420.0).clamp(0.75, 1.35);
                self.s.rot = wrap_angle(self.s.rot + steer_in * TURN_WATER * speed_turn_bonus * dt);

                let base_target = if thrusting { SWIM_THRUST_SPEED } else { SWIM_CRUISE_SPEED };
                let target_spd = (base_target + self.s.boost_speed).min(MAX_TOTAL_SPEED);
                let new_spd = if spd < target_spd {
                    let accel = if thrusting { 960.0 } else { 420.0 };
                    tween::approach(spd, target_spd, accel * dt)
                } else {
                    let drag = (1.0 - 1.3 * dt).max(0.2);
                    target_spd + (spd - target_spd) * drag
                };

                let cur_vel_ang = if spd > 10.0 { self.s.vy.atan2(self.s.vx) } else { self.s.rot };
                let new_vel_ang = tween::angle_approach(cur_vel_ang, self.s.rot, 10.5 * dt);
                self.s.vx = new_vel_ang.cos() * new_spd;
                self.s.vy = new_vel_ang.sin() * new_spd;
                self.s.px += self.s.vx * dt;
                self.s.py += self.s.vy * dt;

                // Gentle decay of boost underwater while preserving momentum into next jump
                self.s.boost_speed = (self.s.boost_speed * (-0.06 * dt).exp() - 8.0 * dt).max(0.0);

                // Emit subtle swim bubbles
                if (thrusting || self.s.boost_speed > 60.0) && self.s.rng.float() < dt * 24.0 {
                    let bx = self.s.px - self.s.rot.cos() * 20.0;
                    let by = self.s.py - self.s.rot.sin() * 20.0;
                    self.fx.emit(
                        bx,
                        by,
                        (self.s.rng.float() - 0.5) * 35.0,
                        -30.0 - self.s.rng.float() * 35.0,
                        -25.0,
                        1.0,
                        1.8,
                        3.8,
                        C_WHITE,
                        0.65,
                        550,
                        false,
                    );
                }

                // Seafloor bounce (`Game.as` getBottom)
                if self.s.py > FLOOR_Y - 12.0 {
                    self.s.py = FLOOR_Y - 12.0;
                    if self.s.vy > 0.0 {
                        self.s.vy = -(self.s.vy * 0.45).max(85.0);
                        self.s.rot = self.s.vy.atan2(self.s.vx);
                        self.s.boost_speed *= 0.45;
                        self.fx.burst(&mut self.s.rng, self.s.px, FLOOR_Y - 2.0, 10, 95.0, 3.2, 420, C_SAND_TOP, 140.0);
                        self.popups.push("SAND BUMP!", self.s.px, FLOOR_Y - 28.0, 11.5, C_SAND_TOP, 700);
                    }
                }

                // Water surface breach check (`Game.as` getTop)
                let new_surf = wave_height(self.s.px, self.s.wave_phase);
                if self.s.py <= new_surf && self.s.vy < 0.0 {
                    let slope = self.s.vy.abs() / self.s.vx.abs().max(1.0);
                    let wants_slide = (down_held || slope < 0.30) && slope < 0.60 && self.s.vx.abs() > 165.0;
                    if wants_slide {
                        self.s.state = STATE_SLIDE;
                        self.s.py = new_surf - 8.0;
                        self.s.slide_dir = if self.s.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.s.vy = 0.0;
                        self.s.slide_time = 0.0;
                        self.s.rot = if self.s.slide_dir > 0.0 { -PI * 0.36 } else { -PI * 0.64 };
                        self.s.tail_slides += 1;
                        self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                        self.s.jump_pts += 150.0;
                        self.s.jump_mult += 1.0 / self.s.tail_slides as f32;
                        self.popups.push("TAIL SLIDE!", self.s.px, new_surf - 26.0, 14.5, C_WAVE_CREST, 900);
                        self.fx.burst(&mut self.s.rng, self.s.px, new_surf, 12, 120.0, 3.2, 420, C_WHITE, 200.0);
                        ev |= wg::EV_BLIP;
                    } else {
                        self.s.state = STATE_AIR;
                        self.s.jump_air_t = 0.0;
                        self.s.jump_peak_alt_px = 0.0;
                        self.s.jump_start_x = self.s.px;
                        self.s.takeoff_facing = if self.s.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.s.spin_accum = 0.0;
                        self.s.roll_accum = 0.0;
                        let count = ((self.s.vy.abs() / 40.0) as usize).clamp(8, 20);
                        self.fx.burst(&mut self.s.rng, self.s.px, new_surf, count, 145.0, 3.4, 440, C_WHITE, 220.0);
                        ev |= wg::EV_BLIP;
                    }
                }
            }
            STATE_AIR => {
                self.s.jump_air_t += dt;
                self.s.vy += AIR_GRAVITY * dt;

                let d_rot = steer_in * TURN_AIR * dt;
                self.s.rot = wrap_angle(self.s.rot + d_rot);
                self.s.spin_accum += d_rot;

                // 360-degree flip trick detection (`Freestyle.as` watch_jump)
                while self.s.spin_accum >= TAU {
                    self.s.spin_accum -= TAU;
                    ev |= self.trigger_flip_award(1);
                }
                while self.s.spin_accum <= -TAU {
                    self.s.spin_accum += TAU;
                    ev |= self.trigger_flip_award(-1);
                }

                // Corkscrew / Barrel Roll (`JumpController.as` DOWN)
                if down_held {
                    self.s.corkscrewing = 1;
                    self.s.roll_visual = (self.s.roll_visual + dt * 15.0) % TAU;
                    self.s.roll_accum += dt;
                    if self.s.roll_accum >= 0.42 {
                        self.s.roll_accum -= 0.42;
                        self.s.corkscrews += 1;
                        self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                        self.s.jump_pts += 150.0;
                        self.s.jump_mult += 1.0 / self.s.corkscrews as f32;
                        self.popups.push("CORKSCREW!", self.s.px, self.s.py - 28.0, 14.0, C_NEON_CYAN, 800);
                        self.fx.emit(self.s.px, self.s.py, 0.0, 0.0, 0.0, 0.0, 3.0, 26.0, C_NEON_CYAN, 0.85, 320, true);
                        ev |= wg::EV_BLIP;
                    }
                } else {
                    self.s.corkscrewing = 0;
                    self.s.roll_visual = 0.0;
                    self.s.roll_accum = 0.0;
                }

                self.s.px += self.s.vx * dt;
                self.s.py += self.s.vy * dt;

                // Altitude & distance milestones (`Freestyle.as`)
                let alt_px = (-self.s.py).max(0.0);
                self.s.jump_peak_alt_px = self.s.jump_peak_alt_px.max(alt_px);
                let alt_ft = (alt_px / PX_PER_FT).round() as u32;
                self.s.max_alt_ft = self.s.max_alt_ft.max(alt_ft);

                if alt_ft >= 160 && self.s.celeb_hit == 0 {
                    self.s.celeb_hit = 1;
                    self.s.jump_pts += 1000.0;
                    self.s.jump_mult += 1.0;
                    self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    self.popups.push("CELEBRATION!", self.s.px, self.s.py - 34.0, 16.0, C_GOLD_BRIGHT, 1100);
                    self.fx.burst(
                        &mut self.s.rng,
                        self.s.px - 60.0,
                        self.s.py - 40.0,
                        16,
                        170.0,
                        4.0,
                        620,
                        C_GOLD,
                        90.0,
                    );
                    self.fx.burst(
                        &mut self.s.rng,
                        self.s.px + 60.0,
                        self.s.py - 45.0,
                        16,
                        170.0,
                        4.0,
                        620,
                        C_NEON_PINK,
                        90.0,
                    );
                    ev |= wg::EV_LEVEL;
                }
                if alt_ft >= 320 && self.s.strato_hit == 0 {
                    self.s.strato_hit = 1;
                    self.s.jump_pts += 1250.0;
                    self.s.jump_mult += 1.0;
                    self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    self.popups.push("STRATOSPHERE!", self.s.px, self.s.py - 34.0, 16.0, C_AURORA_1, 1100);
                    ev |= wg::EV_LEVEL;
                }
                if alt_ft >= 620 && self.s.mars_hit == 0 {
                    self.s.mars_hit = 1;
                    self.s.jump_pts += 1500.0;
                    self.s.jump_mult += 1.0;
                    self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    self.popups.push("MISSION TO MARS!", self.s.px, self.s.py - 34.0, 16.0, C_MARS_LITE, 1200);
                    ev |= wg::EV_LEVEL;
                }
                if alt_ft >= 900 && self.s.universe_hit == 0 {
                    self.s.universe_hit = 1;
                    self.s.jump_pts += 3000.0;
                    self.s.jump_mult += 2.0;
                    self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    self.popups.push("END OF UNIVERSE!", self.s.px, self.s.py - 36.0, 17.0, C_NEON_PINK, 1300);
                    ev |= wg::EV_LEVEL;
                }
                if (self.s.px - self.s.jump_start_x).abs() >= 2600.0 && self.s.hail_hit == 0 {
                    self.s.hail_hit = 1;
                    self.s.jump_pts += 1500.0;
                    self.s.jump_mult += 1.0;
                    self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    self.popups.push("HAIL MARY!", self.s.px, self.s.py - 32.0, 15.5, C_GOLD, 1100);
                    ev |= wg::EV_LEVEL;
                }

                // Water re-entry check
                let new_surf = wave_height(self.s.px, self.s.wave_phase);
                if self.s.py >= new_surf && self.s.vy > 0.0 {
                    self.s.py = new_surf + 1.5;
                    let slope = self.s.vy.abs() / self.s.vx.abs().max(1.0);
                    if down_held && slope < 0.28 && self.s.vx.abs() > 165.0 {
                        // Catch a tail slide on shallow descent!
                        self.s.state = STATE_SLIDE;
                        self.s.py = new_surf - 8.0;
                        self.s.slide_dir = if self.s.vx >= 0.0 { 1.0 } else { -1.0 };
                        self.s.vy = 0.0;
                        self.s.slide_time = 0.0;
                        self.s.rot = if self.s.slide_dir > 0.0 { -PI * 0.36 } else { -PI * 0.64 };
                        self.s.tail_slides += 1;
                        self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                        self.s.jump_pts += 150.0;
                        self.s.jump_mult += 1.0 / self.s.tail_slides as f32;
                        self.popups.push("TAIL SLIDE!", self.s.px, new_surf - 26.0, 14.5, C_WAVE_CREST, 900);
                        ev |= wg::EV_BLIP;
                    } else {
                        ev |= self.enter_water();
                    }
                }
            }
            STATE_SLIDE => {
                self.s.slide_time += dt;
                self.s.px += self.s.vx * dt;
                let new_surf = wave_height(self.s.px, self.s.wave_phase);
                self.s.py = new_surf - 8.0;
                self.s.jump_pts += self.s.vx.abs() * dt * 0.48;
                self.s.vx = tween::approach(self.s.vx, 0.0, 145.0 * dt);

                if self.s.rng.float() < dt * 32.0 {
                    self.fx.emit(
                        self.s.px - self.s.slide_dir * 10.0,
                        new_surf + 2.0,
                        -self.s.slide_dir * (40.0 + self.s.rng.float() * 60.0),
                        -(65.0 + self.s.rng.float() * 75.0),
                        240.0,
                        1.5,
                        3.0,
                        0.4,
                        C_WHITE,
                        0.9,
                        350,
                        false,
                    );
                }

                // Pop out of tail slide into airborne launch (`SlideController.as` popSlide)
                if ((pressed & (wg::UP | wg::A)) != 0 || ((held & (wg::UP | wg::A)) != 0 && self.s.slide_time > 0.14))
                    && self.s.vx.abs() >= 100.0
                {
                    let launch_spd = (self.s.vx.abs() + 180.0).max(340.0);
                    self.s.vx = self.s.slide_dir * launch_spd * 0.78;
                    self.s.vy = -launch_spd * 0.85;
                    self.s.rot = self.s.vy.atan2(self.s.vx);
                    self.s.state = STATE_AIR;
                    self.s.jump_air_t = 0.0;
                    self.s.jump_start_x = self.s.px;
                    self.s.takeoff_facing = self.s.slide_dir;
                    self.s.spin_accum = 0.0;
                    self.popups.push("SLIDE POP!", self.s.px, new_surf - 28.0, 14.0, C_GOLD_BRIGHT, 850);
                    self.fx.burst(&mut self.s.rng, self.s.px, new_surf, 12, 135.0, 3.2, 420, C_WHITE, 210.0);
                    ev |= wg::EV_BLIP;
                } else if self.s.vx.abs() < 85.0 {
                    // End slide gently back into ocean
                    self.s.state = STATE_SWIM;
                    self.s.py = new_surf + 12.0;
                    self.s.vx = self.s.slide_dir * 220.0;
                    self.s.vy = 85.0;
                    self.s.rot = self.s.vy.atan2(self.s.vx);
                    let earned = (self.s.jump_pts * self.s.jump_mult.max(1.0)).round() as u32;
                    if earned > 0 {
                        self.s.score = self.s.score.saturating_add(earned);
                        self.s.best_jump = self.s.best_jump.max(earned);
                        self.s.best = self.s.best.max(self.s.score);
                    }
                    self.s.tricks_landed = self.s.tricks_landed.saturating_add(self.s.jump_tricks);
                    self.s.banner_kind = 3;
                    self.s.banner_rem_s = 1.0;
                    self.clear_jump_accumulators();
                }
            }
            _ => {
                self.s.state = STATE_SWIM;
            }
        }

        // Update collectibles & collisions
        for i in 0..MAX_COLLECT {
            if self.s.items[i].active == 0 {
                self.s.items[i].cooldown -= dt;
                if self.s.items[i].cooldown <= 0.0 {
                    self.respawn_collectible(i);
                }
                continue;
            }
            self.s.items[i].phase = (self.s.items[i].phase + dt * 3.4) % TAU;
            if self.s.items[i].kind == KIND_FISH {
                self.s.items[i].x += self.s.items[i].vx * dt;
            }
            if (self.s.items[i].x - self.s.px).abs() > 1350.0 {
                self.respawn_collectible(i);
                continue;
            }
            let item = self.s.items[i];
            let dx = item.x - self.s.px;
            let dy = item.y - self.s.py;
            let hit_r = item.radius + 16.0;
            if dx * dx + dy * dy <= hit_r * hit_r {
                self.s.items[i].active = 0;
                self.s.items[i].cooldown = 0.6;
                if item.kind == KIND_FISH {
                    // `Fish.as` eat() -> Gulp! + vBoost
                    self.s.boost_speed = (self.s.boost_speed + 125.0).min(MAX_BOOST_SPEED);
                    let cur_spd = self.s.vx.hypot(self.s.vy);
                    let boosted = (cur_spd + 115.0).min(MAX_TOTAL_SPEED);
                    let ang = self.s.vy.atan2(self.s.vx);
                    self.s.vx = ang.cos() * boosted;
                    self.s.vy = ang.sin() * boosted;
                    self.s.score = self.s.score.saturating_add(100);
                    self.s.best = self.s.best.max(self.s.score);
                    self.popups.push("GULP! +100", item.x, item.y - 16.0, 12.0, C_FISH_FIN, 800);
                    self.fx.burst(&mut self.s.rng, item.x, item.y, 10, 110.0, 3.0, 380, C_FISH_FIN, 40.0);
                    ev |= wg::EV_BLIP;
                } else {
                    // Golden Star Ring (`PowerUp.as` +5 vBoost)
                    self.s.boost_speed = (self.s.boost_speed + 230.0).min(MAX_BOOST_SPEED);
                    let cur_spd = self.s.vx.hypot(self.s.vy);
                    let boosted = (cur_spd + 160.0).min(MAX_TOTAL_SPEED);
                    let ang = self.s.vy.atan2(self.s.vx);
                    self.s.vx = ang.cos() * boosted;
                    self.s.vy = ang.sin() * boosted;
                    if self.s.state == STATE_AIR {
                        self.s.jump_pts += 250.0;
                        self.s.jump_tricks = self.s.jump_tricks.saturating_add(1);
                    } else {
                        self.s.score = self.s.score.saturating_add(250);
                        self.s.best = self.s.best.max(self.s.score);
                    }
                    self.popups.push("STAR RING! +250", item.x, item.y - 20.0, 13.5, C_GOLD_BRIGHT, 900);
                    self.fx.emit(item.x, item.y, 0.0, 0.0, 0.0, 0.0, 5.0, 34.0, C_GOLD_BRIGHT, 0.95, 340, true);
                    self.fx.burst(&mut self.s.rng, item.x, item.y, 14, 150.0, 3.6, 440, C_GOLD, 30.0);
                    ev |= wg::EV_LEVEL;
                }
            }
        }

        // Update golden motion trail when boosted or airborne flipping
        if self.s.boost_speed > 75.0 || self.s.state == STATE_AIR {
            let tail_x = self.s.px - self.s.rot.cos() * 20.0;
            let tail_y = self.s.py - self.s.rot.sin() * 20.0;
            self.trail.push(tail_x, tail_y, 5.0);
        }

        ev
    }

    fn update_camera(&mut self, dt_ms: i32) {
        let alt = (-self.s.py).max(0.0);
        let ideal_zoom = if alt <= 20.0 { 1.0 } else { (STAGE_H / (alt * 1.25 + 340.0)).clamp(0.42, 1.0) };
        self.s.cam_zoom = tween::damp(self.s.cam_zoom, ideal_zoom, 8.5, dt_ms).clamp(0.42, 1.0);

        let view_half_h = (STAGE_H * 0.5) / self.s.cam_zoom;
        let target_cx = self.s.px + self.s.vx * 0.16;
        let target_cy = if self.s.py >= 0.0 {
            // Underwater: keep waves & ocean floor comfortably visible
            (self.s.py * 0.35 + 70.0).clamp(20.0, 130.0)
        } else {
            // Airborne: keep water horizon anchored near bottom as zoom expands, then follow smoothly
            let horizon_cy = (WATER_Y + 95.0) - view_half_h;
            if self.s.py > horizon_cy - view_half_h * 0.35 {
                horizon_cy
            } else {
                self.s.py + self.s.vy * 0.10 + view_half_h * 0.12
            }
        };

        self.s.cam_cx = tween::damp(self.s.cam_cx, target_cx, 12.0, dt_ms);
        self.s.cam_cy = tween::damp(self.s.cam_cy, target_cy, 10.0, dt_ms);

        // Keep dolphin reliably framed inside viewport
        let view_half_w = (STAGE_W * 0.5) / self.s.cam_zoom;
        self.s.cam_cx = self.s.cam_cx.clamp(self.s.px - view_half_w * 0.6, self.s.px + view_half_w * 0.6);
        self.s.cam_cy = self.s.cam_cy.clamp(self.s.py - view_half_h * 0.65, self.s.py + view_half_h * 0.65);
    }

    fn draw_band(s: &mut Screen, wx: (f32, f32), y_top: f32, y_bot: f32, c_top: u32, c_bot: u32, wy: (f32, f32)) {
        let a = y_top.max(wy.0);
        let b = y_bot.min(wy.1);
        if b <= a {
            return;
        }
        let span = (y_bot - y_top).max(1.0);
        let ta = ((a - y_top) / span).clamp(0.0, 1.0);
        let tb = ((b - y_top) / span).clamp(0.0, 1.0);
        let ca = mix(c_bot, c_top, ta);
        let cb = mix(c_bot, c_top, tb);
        s.rect_grad(wx.0, a, (wx.1 - wx.0).max(1.0), b - a, 0.0, ca, cb, 1.0);
    }

    fn draw_sky_and_space(&self, s: &mut Screen, wx0: f32, wy0: f32, wx1: f32, wy1: f32) {
        if wy0 >= WATER_Y + 12.0 {
            return;
        }
        let sky_bot = (WATER_Y + 12.0).min(wy1);
        let w = (wx1 - wx0).max(1.0);
        if wy0 < -6200.0 {
            s.rect(wx0, wy0, w, (-6200.0f32).min(sky_bot) - wy0, 0.0, C_SPACE_TOP, 1.0);
        }
        Self::draw_band(s, (wx0, wx1), -6200.0, -2800.0, C_SPACE_TOP, C_SPACE_BOT, (wy0, sky_bot));
        Self::draw_band(s, (wx0, wx1), -2800.0, -1200.0, C_SPACE_BOT, C_STRATO_BOT, (wy0, sky_bot));
        Self::draw_band(s, (wx0, wx1), -1200.0, -450.0, C_STRATO_BOT, C_SKY_TOP, (wy0, sky_bot));
        Self::draw_band(s, (wx0, wx1), -450.0, 14.0, C_SKY_TOP, C_SKY_HORIZON, (wy0, sky_bot));

        // Warm Sun & Halo near horizon sky
        let sun_x = self.s.cam_cx * 0.90 + 185.0;
        let sun_y = -210.0;
        if sun_y + 90.0 >= wy0 && sun_y - 90.0 <= wy1 {
            s.disc_grad(sun_x, sun_y, 76.0, C_SUN_GLOW, C_SKY_TOP, 0.42, 0.0);
            s.disc(sun_x, sun_y, 32.0, C_SUN, 0.95);
        }

        // Parallax Clouds (`Level.as` addClouds)
        if wy0 < -80.0 && wy1 > -1650.0 {
            let span = 260.0;
            let shift = self.s.cam_cx * 0.50;
            let c0 = ((wx0 - shift) / span).floor() as i32 - 1;
            let c1 = ((wx1 - shift) / span).ceil() as i32 + 1;
            for idx in c0..=c1 {
                let h = hash(idx as u32 ^ 0x434C_4431, &[]);
                let cx = idx as f32 * span + shift + (h & 0x7f) as f32 * 0.7;
                let cy = -180.0 - ((h >> 8) & 0x3ff) as f32 * 1.15;
                if cy + 40.0 < wy0 || cy - 40.0 > wy1 {
                    continue;
                }
                let sc = 0.8 + ((h >> 20) & 0x1f) as f32 * 0.035;
                s.ellipse(cx, cy + 7.0 * sc, 38.0 * sc, 15.0 * sc, C_CLOUD_SHADE, 0.75);
                s.ellipse(cx, cy, 36.0 * sc, 16.0 * sc, C_CLOUD, 0.92);
                s.ellipse(cx - 20.0 * sc, cy + 4.0 * sc, 22.0 * sc, 12.0 * sc, C_CLOUD, 0.90);
                s.ellipse(cx + 21.0 * sc, cy + 5.0 * sc, 24.0 * sc, 13.0 * sc, C_CLOUD, 0.90);
            }
        }

        // Seagulls near ocean sky (`DefineSprite_7_seagull`)
        if wy0 < -70.0 && wy1 > -320.0 {
            let g_span = 340.0;
            let g_shift = self.s.cam_cx * 0.25 + (self.s.elapsed_ms as f32 * 0.035);
            let g0 = ((wx0 - g_shift) / g_span).floor() as i32 - 1;
            let g1 = ((wx1 - g_shift) / g_span).ceil() as i32 + 1;
            for idx in g0..=g1 {
                let h = hash(idx as u32 ^ 0x5347_4C31, &[]);
                let gx = idx as f32 * g_span + g_shift;
                let gy = -125.0 - ((h >> 4) & 0x7f) as f32;
                if gy + 20.0 < wy0 || gy - 20.0 > wy1 {
                    continue;
                }
                let flap = (self.s.wave_phase * 2.2 + (h & 0xf) as f32).sin() * 5.0;
                s.line(gx - 11.0, gy - flap, gx, gy + 2.0, 1.4, C_WHITE, 0.9);
                s.line(gx, gy + 2.0, gx + 11.0, gy - flap, 1.4, C_WHITE, 0.9);
            }
        }

        // Stratosphere Aurora ribbons (`-1600..-2700`)
        if wy0 < -1500.0 && wy1 > -2800.0 {
            let bands = 14;
            let step = w / bands as f32;
            for band_i in 0..2 {
                let base_y = if band_i == 0 { -2050.0 } else { -2420.0 };
                if base_y + 160.0 < wy0 || base_y - 160.0 > wy1 {
                    continue;
                }
                let col = if band_i == 0 { C_AURORA_1 } else { C_AURORA_2 };
                for k in 0..bands {
                    let x0 = wx0 + k as f32 * step;
                    let x1 = x0 + step + 1.0;
                    let y0 = base_y + (x0 * 0.006 + self.s.wave_phase * 0.5 + band_i as f32).sin() * 48.0;
                    let y1 = base_y + (x1 * 0.006 + self.s.wave_phase * 0.5 + band_i as f32).sin() * 48.0;
                    s.quad((x0, y0), (x1, y1), (x1, y1 + 85.0), (x0, y0 + 85.0), col, 0.20);
                }
            }
        }

        // Deep Space Starfield (`y < -2000`)
        if wy0 < -2000.0 {
            let cell = 140.0;
            let sx0 = (wx0 / cell).floor() as i32 - 1;
            let sx1 = (wx1 / cell).ceil() as i32 + 1;
            let sy0 = (wy0 / cell).floor() as i32 - 1;
            let sy1 = (wy1.min(-2000.0) / cell).ceil() as i32 + 1;
            for iy in sy0..=sy1 {
                for ix in sx0..=sx1 {
                    let h = hash(ix as u32 ^ 0x5354_4152, &iy.to_le_bytes());
                    let st_x = ix as f32 * cell + (h & 0x7f) as f32;
                    let st_y = iy as f32 * cell + ((h >> 8) & 0x7f) as f32;
                    let twinkle = 0.5 + 0.5 * (self.s.wave_phase * 1.5 + (h & 0x1f) as f32).sin();
                    let r = 1.2 + ((h >> 16) & 3) as f32 * 0.65;
                    let sc = match (h >> 20) & 3 {
                        0 => C_GOLD_BRIGHT,
                        1 => C_NEON_CYAN,
                        _ => C_WHITE,
                    };
                    s.disc(st_x, st_y, r, sc, 0.45 + 0.48 * twinkle);
                }
            }
        }

        // Orbiting Satellites (`y ≈ -3600, -4500`)
        for &(sat_base_x, sat_y) in &[(180.0f32, -3650.0f32), (-420.0, -4550.0)] {
            if sat_y + 70.0 >= wy0 && sat_y - 70.0 <= wy1 {
                let sat_x = self.s.cam_cx + ((sat_base_x - self.s.cam_cx + 700.0).rem_euclid(1400.0) - 700.0);
                // Solar wings
                s.rect(sat_x - 36.0, sat_y - 9.0, 22.0, 18.0, 2.0, C_SKY_TOP, 0.95);
                s.rect(sat_x + 14.0, sat_y - 9.0, 22.0, 18.0, 2.0, C_SKY_TOP, 0.95);
                s.rect_outline(sat_x - 36.0, sat_y - 9.0, 22.0, 18.0, 2.0, 0.8, C_NEON_CYAN, 0.85);
                s.rect_outline(sat_x + 14.0, sat_y - 9.0, 22.0, 18.0, 2.0, 0.8, C_NEON_CYAN, 0.85);
                // Metallic core & dish
                s.rect(sat_x - 10.0, sat_y - 12.0, 20.0, 24.0, 4.0, C_DINER_METAL, 1.0);
                s.disc(sat_x, sat_y + 15.0, 6.0, C_GOLD, 0.95);
                s.line(sat_x, sat_y - 12.0, sat_x, sat_y - 24.0, 1.2, C_WHITE, 0.9);
                s.disc(sat_x, sat_y - 25.0, 2.4, C_NEON_PINK, 0.95);
            }
        }

        // Mars & Friendly Alien Saucer (`Freestyle.as` mission_to_mars, ~620 ft -> -5000)
        let mars_y = -5050.0;
        if mars_y + 110.0 >= wy0 && mars_y - 110.0 <= wy1 {
            let mars_x = self.s.cam_cx * 0.82 + 120.0;
            s.disc_grad(mars_x, mars_y, 78.0, C_MARS_LITE, C_MARS, 0.98, 0.95);
            s.disc(mars_x - 24.0, mars_y - 16.0, 14.0, C_MARS, 0.65);
            s.disc(mars_x + 22.0, mars_y + 18.0, 18.0, C_MARS, 0.55);
            // Hovering UFO saucer
            let ufo_x = mars_x + 92.0;
            let ufo_y = mars_y - 46.0 + self.s.wave_phase.sin() * 6.0;
            s.disc(ufo_x, ufo_y - 6.0, 11.0, C_ALIEN_GREEN, 0.85);
            s.ellipse(ufo_x, ufo_y, 24.0, 8.0, C_DINER_METAL, 1.0);
            s.disc(ufo_x - 10.0, ufo_y, 2.2, C_GOLD_BRIGHT, 1.0);
            s.disc(ufo_x, ufo_y + 2.0, 2.2, C_NEON_CYAN, 1.0);
            s.disc(ufo_x + 10.0, ufo_y, 2.2, C_NEON_PINK, 1.0);
        }

        // Restaurant at the End of the Universe (`y ≈ -7200`, ~900 ft!)
        let diner_y = -7220.0;
        if diner_y + 140.0 >= wy0 && diner_y - 140.0 <= wy1 {
            let diner_x = self.s.cam_cx * 0.9 + 40.0;
            // Cosmic neon halo & asteroid base
            s.disc_grad(diner_x, diner_y, 130.0, C_NEON_PINK, C_SPACE_TOP, 0.28, 0.0);
            s.ellipse(diner_x, diner_y + 26.0, 96.0, 26.0, C_DINER_DARK, 0.98);
            s.ellipse(diner_x, diner_y + 24.0, 96.0, 22.0, C_DINER_METAL, 0.35);
            // Glowing diner glass dome
            s.sector(diner_x, diner_y + 16.0, 56.0, PI, TAU, C_NEON_CYAN, 0.72);
            s.arc(diner_x, diner_y + 16.0, 56.0, PI, TAU, 2.0, C_GOLD_BRIGHT, 0.95);
            // Neon marquee sign
            s.rect(diner_x - 118.0, diner_y - 74.0, 236.0, 32.0, 6.0, C_DINER_DARK, 0.94);
            s.rect_outline(diner_x - 118.0, diner_y - 74.0, 236.0, 32.0, 6.0, 1.6, C_NEON_PINK, 0.95);
            s.text_c("RESTAURANT AT END OF UNIVERSE", diner_x, diner_y - 58.0, 10.5, C_GOLD_BRIGHT, 1.0);
        }
    }

    fn draw_ocean(&self, s: &mut Screen, wx0: f32, wy0: f32, wx1: f32, wy1: f32) {
        if wy1 <= -12.0 {
            return;
        }
        let water_top = wy0.max(-10.0);
        if wy1 > water_top {
            Self::draw_band(s, (wx0, wx1), 0.0, 175.0, C_WATER_TOP, C_WATER_MID, (water_top, wy1));
            Self::draw_band(s, (wx0, wx1), 175.0, FLOOR_Y + 90.0, C_WATER_MID, C_WATER_DEEP, (water_top, wy1));
            if wy1 > FLOOR_Y + 90.0 {
                s.rect(wx0, FLOOR_Y + 90.0, (wx1 - wx0).max(1.0), wy1 - (FLOOR_Y + 90.0), 0.0, C_WATER_DEEP, 1.0);
            }
        }

        // Underwater sunbeams filtering down from waves
        if wy1 > 0.0 && wy0 < FLOOR_Y {
            let beam_span = 160.0;
            let b0 = (wx0 / beam_span).floor() as i32 - 1;
            let b1 = (wx1 / beam_span).ceil() as i32 + 1;
            for bi in b0..=b1 {
                let bx = bi as f32 * beam_span + (self.s.wave_phase * 4.0);
                s.quad(
                    (bx - 16.0, 4.0),
                    (bx + 18.0, 4.0),
                    (bx + 68.0, FLOOR_Y - 10.0),
                    (bx + 8.0, FLOOR_Y - 10.0),
                    C_WAVE_CREST,
                    0.09,
                );
            }
        }

        // Animated ocean wave surface (`Level.as` waves)
        if wy0 < 36.0 && wy1 > -24.0 {
            let segs = 18usize;
            let w = (wx1 - wx0).max(1.0);
            let step = w / segs as f32;
            let foam_col = mix(C_WAVE_FOAM, C_WAVE_CREST, 0.88);
            let mut prev = (wx0, wave_height(wx0, self.s.wave_phase));
            for i in 1..=segs {
                let x = wx0 + i as f32 * step;
                let cur = (x, wave_height(x, self.s.wave_phase));
                s.quad(prev, cur, (cur.0, cur.1 + 18.0), (prev.0, prev.1 + 18.0), C_WAVE_CREST, 0.42);
                s.line(prev.0, prev.1, cur.0, cur.1, 1.8, foam_col, 1.0);
                prev = cur;
            }
        }

        // Sandy seafloor, kelp & coral (`Level.as` floor0/floor1/floor2)
        if wy1 > FLOOR_Y - 45.0 {
            let w = (wx1 - wx0).max(1.0);
            let floor_h = (wy1 - FLOOR_Y).max(1.0);
            s.rect_grad(wx0, FLOOR_Y, w, floor_h, 0.0, C_SAND_TOP, C_SAND_BOT, 1.0);
            s.rect(wx0, FLOOR_Y - 2.0, w, 5.0, 0.0, C_GOLD_BRIGHT, 0.55);

            let prop_span = 110.0;
            let p0 = (wx0 / prop_span).floor() as i32 - 1;
            let p1 = (wx1 / prop_span).ceil() as i32 + 1;
            let kelp_col = mix(C_KELP, C_WATER_DEEP, 0.92);
            for pi in p0..=p1 {
                let h = hash(pi as u32 ^ 0x464C_5231, &[]);
                let px = pi as f32 * prop_span + (h & 0x3f) as f32;
                let sway = (self.s.wave_phase * 0.9 + pi as f32).sin() * 5.0;
                if (h & 3) != 0 {
                    // Swaying kelp stalks
                    let kh = 24.0 + ((h >> 8) & 0x1f) as f32;
                    let mid = (px + sway * 0.65, FLOOR_Y - kh * 0.52);
                    let tip = (px + sway * 1.35, FLOOR_Y - kh);
                    s.line(px, FLOOR_Y + 2.0, mid.0, mid.1, 2.3, kelp_col, 1.0);
                    s.line(mid.0, mid.1, tip.0, tip.1, 2.0, kelp_col, 1.0);
                } else {
                    // Coral cluster
                    s.disc(px, FLOOR_Y - 4.0, 9.0, C_CORAL, 0.92);
                    s.disc(px - 7.0, FLOOR_Y - 2.0, 6.0, C_ORANGE, 0.88);
                    s.disc(px + 7.0, FLOOR_Y - 2.0, 6.5, C_NEON_PINK, 0.85);
                }
            }
        }
    }

    fn draw_collectibles(&self, s: &mut Screen, wx0: f32, wy0: f32, wx1: f32, wy1: f32) {
        for item in &self.s.items {
            if item.active == 0
                || item.x + 48.0 < wx0
                || item.x - 48.0 > wx1
                || item.y + 48.0 < wy0
                || item.y - 48.0 > wy1
            {
                continue;
            }
            match item.kind {
                KIND_FISH => {
                    // `Fish.as`: agile golden-orange fish school darting horizontally
                    let dir = if item.vx >= 0.0 { 1.0 } else { -1.0 };
                    let bob = item.phase.sin() * 4.0;
                    for &(ox, oy, sc) in
                        &[(0.0f32, 0.0f32, 1.0f32), (-14.0 * dir, -8.0, 0.72), (-12.0 * dir, 9.0, 0.72)]
                    {
                        let fx = item.x + ox;
                        let fy = item.y + oy + bob;
                        let wag = (item.phase * 2.5 + ox).sin() * 3.0;
                        s.tri(
                            (fx - dir * 8.0 * sc, fy),
                            (fx - dir * 16.0 * sc, fy - 6.0 * sc + wag),
                            (fx - dir * 16.0 * sc, fy + 6.0 * sc + wag),
                            C_FISH_FIN,
                            0.95,
                        );
                        s.ellipse(fx, fy, 9.5 * sc, 5.2 * sc, C_FISH_BODY, 0.98);
                        s.disc(fx + dir * 4.5 * sc, fy - 1.2 * sc, 1.4 * sc, C_WHITE, 1.0);
                        s.disc(fx + dir * 4.9 * sc, fy - 1.2 * sc, 0.7 * sc, C_BLACK, 1.0);
                    }
                }
                KIND_RING => {
                    // Glowing golden Star Ring (`PowerUp.as` power_up)
                    let pulse = 1.0 + 0.08 * item.phase.sin();
                    let r = item.radius * pulse;
                    s.disc_grad(item.x, item.y, r + 9.0, C_GOLD_BRIGHT, C_GOLD, 0.25, 0.0);
                    s.ring(item.x, item.y, r, 3.6, C_GOLD, 0.95);
                    s.ring(item.x, item.y, r - 1.4, 1.3, C_GOLD_BRIGHT, 0.95);
                    // Orbiting star glints
                    let sx = item.x + item.phase.cos() * r;
                    let sy = item.y + item.phase.sin() * r;
                    s.disc(sx, sy, 3.2, C_WHITE, 0.95);
                }
                _ => {}
            }
        }
    }

    fn draw_dolphin(&self, s: &mut Screen) {
        let boost_t = (self.s.boost_speed / 800.0).clamp(0.0, 1.0);
        if boost_t > 0.08 {
            s.disc_grad(self.s.px, self.s.py, 28.0 + 14.0 * boost_t, C_GOLD_BRIGHT, C_WAVE_CREST, 0.35 * boost_t, 0.0);
        }

        // Visual clean-entry nose-alignment cue when diving back toward waves
        if self.s.state == STATE_AIR && self.s.vy > 75.0 && self.s.py > -180.0 {
            let vel_ang = self.s.vy.atan2(self.s.vx);
            let err = tween::angle_diff(self.s.rot, vel_ang).abs();
            let cue_col = if err <= CLEAN_ENTRY_RAD { C_GREEN_OK } else { C_ORANGE };
            let nx = self.s.px + vel_ang.cos() * 30.0;
            let ny = self.s.py + vel_ang.sin() * 30.0;
            s.line(
                self.s.px + self.s.rot.cos() * 20.0,
                self.s.py + self.s.rot.sin() * 20.0,
                nx,
                ny,
                1.2,
                cue_col,
                0.55,
            );
            s.disc(nx, ny, 2.8, cue_col, 0.75);
        }

        // Flip vertical orientation if dolphin is upside-down (`cos(rot) < 0` keeps belly on bottom naturally)
        let roll_squash = if self.s.corkscrewing != 0 { 0.35 + 0.65 * self.s.roll_visual.cos().abs() } else { 1.0 };
        let sy_flip = if self.s.rot.cos() < 0.0 { -1.0 } else { 1.0 };
        let xf = Transform::trs(self.s.px, self.s.py, self.s.rot, 1.0, sy_flip * roll_squash);

        // Animated tail fluke kick
        let kick = self.s.tail_phase.sin() * 4.5;
        let fluke = [(-18.0, 0.0 + kick * 0.4), (-28.0, -7.5 + kick), (-24.5, 0.0 + kick * 0.7), (-28.0, 7.5 + kick)];
        s.fill_poly_xf(&fluke, &xf, C_DOLPHIN_DARK, 1.0);

        // Dorsal fin
        let dorsal = [(-4.0, -5.5), (-9.5, -14.5), (1.0, -6.5)];
        s.fill_poly_xf(&dorsal, &xf, C_DOLPHIN_DARK, 1.0);

        // Pectoral flipper
        let flipper = [(3.0, 3.5), (-2.0, 11.5), (6.5, 5.5)];
        s.fill_poly_xf(&flipper, &xf, C_DOLPHIN_DARK, 0.95);

        // Sleek sculpted dolphin torso & bottlenose rostrum
        let body = [
            (-19.5, -1.5 + kick * 0.25),
            (-9.0, -6.5),
            (3.0, -7.8),
            (13.0, -5.2),
            (22.5, -1.0),
            (24.5, 1.5),
            (18.0, 4.2),
            (6.0, 6.2),
            (-8.0, 4.8),
            (-19.5, 1.8 + kick * 0.25),
        ];
        s.fill_poly_xf(&body, &xf, C_DOLPHIN_BACK, 1.0);

        // Pale silver/cream underbelly
        let belly = [(-14.0, 1.0), (2.0, 0.5), (17.5, 1.8), (15.0, 4.4), (5.0, 6.0), (-8.0, 4.5)];
        s.fill_poly_xf(&belly, &xf, C_DOLPHIN_BELLY, 0.95);

        // Top specular highlight stripe
        let sheen = [(-8.0, -4.8), (3.0, -6.2), (11.5, -4.2), (3.0, -3.5)];
        s.fill_poly_xf(&sheen, &xf, C_DOLPHIN_LIGHT, 0.65);

        // Expressive eye & glint
        let eye = xf.apply(12.2, -1.6);
        s.disc(eye.0, eye.1, 1.9, C_BLACK, 1.0);
        s.disc(eye.0 + 0.5, eye.1 - 0.5, 0.7, C_WHITE, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let time_ms = (self.s.time_rem_s * 1000.0).ceil() as i32;
        let time_str = wg::clock(time_ms);
        let time_col = if self.s.time_rem_s <= 10.0 && self.s.session_over == 0 { C_RED_WARN } else { C_WHITE };

        // Top telemetry pill
        s.rect(10.0, 8.0, 566.0, 28.0, 7.0, C_HUD_BG, 0.84);
        s.rect_outline(10.0, 8.0, 566.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.85);

        s.text(&format!("TIME {time_str}"), 20.0, 22.0, 12.0, time_col, 1.0);
        s.text(&format!("SCORE {}", self.s.score), 124.0, 22.0, 12.0, C_GOLD_BRIGHT, 1.0);
        s.text(&format!("BEST {}", self.best()), 256.0, 22.0, 12.0, C_GREEN_OK, 1.0);
        let cur_alt = ((-self.s.py).max(0.0) / PX_PER_FT).round() as u32;
        let alt_disp = cur_alt.max(self.s.max_alt_ft);
        s.text(&format!("ALT {alt_disp} ft"), 382.0, 22.0, 11.5, C_WAVE_CREST, 1.0);

        let mode_lbl = if self.s.opt[0] == 1 { "EXTENDED" } else { "2 MIN" };
        let mode_col = if self.s.opt[0] == 1 { C_ORANGE } else { C_WAVE_CREST };
        s.rect(492.0, 13.0, 74.0, 18.0, 4.5, mode_col, 0.22);
        s.rect_outline(492.0, 13.0, 74.0, 18.0, 4.5, 0.75, mode_col, 0.85);
        s.text_c(mode_lbl, 529.0, 22.0, 9.5, mode_col, 1.0);

        // Top-right Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Live jump score & combo streak indicator
        if self.s.state != STATE_SWIM || self.s.jump_pts > 0.0 {
            let jump_val = self.s.jump_pts.round() as u32;
            let mult_str = if self.s.jump_mult > 1.05 {
                format!("JUMP +{jump_val}  x{:.1}", self.s.jump_mult)
            } else {
                format!("JUMP +{jump_val}")
            };
            s.rect(STAGE_W * 0.5 - 110.0, 44.0, 220.0, 24.0, 6.0, C_HUD_BG, 0.78);
            s.rect_outline(STAGE_W * 0.5 - 110.0, 44.0, 220.0, 24.0, 6.0, 0.8, C_GOLD, 0.85);
            s.text_c(&mult_str, STAGE_W * 0.5, 56.0, 11.5, C_GOLD_BRIGHT, 1.0);
        } else if self.s.banner_kind != 0 && self.s.banner_rem_s > 0.0 {
            let (txt, col) = match self.s.banner_kind {
                1 => (format!("CLEAN ENTRY! COMBO x{}", self.s.last_entry_mult), C_WAVE_CREST),
                2 => ("BELLY FLOP SPLASH! 1x".to_string(), C_ORANGE),
                _ => ("TAIL SLIDE BANKED!".to_string(), C_GOLD_BRIGHT),
            };
            s.rect(STAGE_W * 0.5 - 125.0, 44.0, 250.0, 24.0, 6.0, C_HUD_BG, 0.82);
            s.rect_outline(STAGE_W * 0.5 - 125.0, 44.0, 250.0, 24.0, 6.0, 0.8, col, 0.9);
            s.text_c(&txt, STAGE_W * 0.5, 56.0, 11.0, col, 1.0);
        }

        if self.s.clean_streak > 0 && self.s.session_over == 0 {
            s.rect(10.0, 44.0, 108.0, 22.0, 6.0, C_HUD_BG, 0.82);
            s.rect_outline(10.0, 44.0, 108.0, 22.0, 6.0, 0.8, C_GREEN_OK, 0.85);
            s.text_c(&format!("COMBO x{}", self.s.clean_streak + 1), 64.0, 55.0, 10.5, C_GREEN_OK, 1.0);
        }

        // High-altitude ocean indicator when camera is far above waves
        let view_bot_world = self.s.cam_cy + (STAGE_H * 0.5) / self.s.cam_zoom;
        if view_bot_world < WATER_Y - 12.0 && self.s.session_over == 0 {
            s.rect(STAGE_W * 0.5 - 110.0, STAGE_H - 30.0, 220.0, 22.0, 6.0, C_HUD_BG, 0.82);
            s.rect_outline(STAGE_W * 0.5 - 110.0, STAGE_H - 30.0, 220.0, 22.0, 6.0, 0.8, C_WAVE_CREST, 0.85);
            s.text_c(
                &format!("OCEAN {cur_alt} ft BELOW  •  AIM NOSE DOWN"),
                STAGE_W * 0.5,
                STAGE_H - 19.0,
                9.0,
                C_WAVE_CREST,
                1.0,
            );
        }

        // Initial controls hint during first 4 seconds
        if self.s.elapsed_ms < 4500 && self.s.session_over == 0 {
            s.rect(STAGE_W * 0.5 - 215.0, STAGE_H - 34.0, 430.0, 24.0, 6.0, C_HUD_BG, 0.82);
            s.rect_outline(STAGE_W * 0.5 - 215.0, STAGE_H - 34.0, 430.0, 24.0, 6.0, 0.8, C_HUD_LINE, 0.8);
            s.text_c(
                "UP/A: SWIM  •  LEFT/RIGHT: FLIP  •  DOWN: CORKSCREW/SLIDE",
                STAGE_W * 0.5,
                STAGE_H - 22.0,
                9.5,
                C_WHITE,
                0.96,
            );
        }

        // End of session overlay
        if self.s.session_over != 0 {
            s.rect(STAGE_W * 0.5 - 180.0, 74.0, 360.0, 64.0, 9.0, C_HUD_BG, 0.90);
            s.rect_outline(STAGE_W * 0.5 - 180.0, 74.0, 360.0, 64.0, 9.0, 1.2, C_GOLD, 0.95);
            s.text_c("TIME'S UP! SESSION COMPLETE", STAGE_W * 0.5, 92.0, 13.0, C_GOLD_BRIGHT, 1.0);
            s.text_c(
                &format!(
                    "SCORE {}  •  BEST JUMP {}  •  TRICKS {}",
                    self.s.score, self.s.best_jump, self.s.tricks_landed
                ),
                STAGE_W * 0.5,
                111.0,
                9.8,
                C_WHITE,
                0.98,
            );
            s.text_c("PRESS R OR CLICK RESTART", STAGE_W * 0.5, 127.0, 9.0, C_WAVE_CREST, 0.95);
        }

        // Portrait headroom framing (`390x844`, etc.)
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_WAVE_CREST, 0.55);
            s.rect(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 58.0, 8.0, C_HUD_BG, 0.86);
            s.rect_outline(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 58.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            s.text(
                "DRAG TO STEER & BOOST  •  ALIGN NOSE FOR CLEAN ENTRY x2",
                30.0,
                STAGE_H + 40.0,
                10.5,
                C_WHITE,
                0.96,
            );
            s.text(
                &format!("TRICKS: {}   BEST JUMP: {}", self.s.tricks_landed, self.s.best_jump),
                30.0,
                STAGE_H + 60.0,
                10.5,
                C_GOLD_BRIGHT,
                0.96,
            );
            s.text_r(mode_lbl, STAGE_W - 30.0, STAGE_H + 60.0, 10.5, mode_col, 0.96);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_HUD_LINE, 0.5);
            s.text_c("DOLPHIN OLYMPICS", STAGE_W * 0.5, -24.0, 15.0, C_WHITE, 0.95);
        }
    }
}

impl Game for DolphinOlympics {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = DolphinOlympics {
            s: Save::default(),
            trail: Trail::new(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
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
        let mut s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed), best, ..Save::default() };
        s.time_rem_s = if opt[0] == 1 { SESSION_EXT_S } else { SESSION_2MIN_S };
        self.s = s;
        self.populate_collectibles();
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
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

        if self.s.session_over != 0 {
            self.s.pointer_down = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_WIN | wg::EV_GAMEOVER;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.time_rem_s = (self.s.time_rem_s - dt_s).max(0.0);

        let substeps = ((dt_ms + 12) / 13).max(1);
        let sub_dt = dt_s / substeps as f32;
        let mut ev = 0u32;
        for step_i in 0..substeps {
            let p = if step_i == 0 { input.pressed } else { 0 };
            ev |= self.step_physics(sub_dt, input.held, p);
        }
        self.update_camera(dt_ms);

        if self.s.time_rem_s <= 0.0 {
            self.s.time_rem_s = 0.0;
            self.bank_final_jump();
            self.s.session_over = 1;
            self.s.pointer_down = 0;
            self.popups.push("TIME'S UP!", self.s.px, self.s.py - 32.0, 16.0, C_GOLD_BRIGHT, 1400);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_WIN | wg::EV_GAMEOVER;
            }
            return 0;
        }

        ev
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        let on_restart = p.inside && Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart);

        if p.pressed & wg::M_LEFT != 0 && on_restart {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if p.inside {
            self.s.ptr_plan_x = p.x;
            self.s.ptr_plan_y = p.y;
        }

        if self.s.session_over == 0 {
            if p.pressed & wg::M_LEFT != 0 && !on_restart {
                self.s.pointer_down = 1;
            }
            if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
                self.s.pointer_down = 0;
            }
        } else {
            self.s.pointer_down = 0;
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
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect(bx0, by0, (bx1 - bx0).max(1.0), (by1 - by0).max(1.0), 0.0, C_WATER_DEEP, 1.0);
        });

        let (ox, oy) = self.shake.offset();
        let cx = self.s.cam_cx + ox;
        let cy = self.s.cam_cy + oy;
        let zoom = self.s.cam_zoom;
        s.with_view(cx, cy, zoom, |s| {
            let (wx0, wy0, wx1, wy1) = s.visible();
            self.draw_sky_and_space(s, wx0, wy0, wx1, wy1);
            self.draw_ocean(s, wx0, wy0, wx1, wy1);
            self.draw_collectibles(s, wx0, wy0, wx1, wy1);

            if self.s.boost_speed > 75.0 || self.s.state == STATE_AIR {
                let trail_col = if self.s.boost_speed > 260.0 { C_GOLD_BRIGHT } else { C_WAVE_CREST };
                self.trail.draw(s, 5.2, trail_col, 0.72);
            }
            self.draw_dolphin(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.session_over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.session_over != 0
    }

    fn won(&self) -> bool {
        self.s.session_over != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.max_alt_ft as i32,
            1 => self.s.tricks_landed as i32,
            2 => self.s.best_jump as i32,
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
            || self.s.gameover_emitted > 1
            || self.s.session_over > 1
            || self.s.pointer_down > 1
            || self.s.slide_ready > 1
            || self.s.corkscrewing > 1
            || self.s.state > STATE_SLIDE
            || self.s.banner_kind > 3
            || !(-1..=1).contains(&self.s.last_flip_dir)
        {
            return false;
        }
        let scalars = [
            self.s.time_rem_s,
            self.s.px,
            self.s.py,
            self.s.vx,
            self.s.vy,
            self.s.rot,
            self.s.boost_speed,
            self.s.tail_phase,
            self.s.roll_visual,
            self.s.jump_pts,
            self.s.jump_mult,
            self.s.jump_air_t,
            self.s.jump_peak_alt_px,
            self.s.jump_start_x,
            self.s.takeoff_facing,
            self.s.spin_accum,
            self.s.roll_accum,
            self.s.slide_dir,
            self.s.slide_time,
            self.s.cam_cx,
            self.s.cam_cy,
            self.s.cam_zoom,
            self.s.wave_phase,
            self.s.ptr_plan_x,
            self.s.ptr_plan_y,
            self.s.banner_rem_s,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        let max_dur = self.session_duration_s();
        if !(0.0..=max_dur + 1.0).contains(&self.s.time_rem_s)
            || !(-25_000.0..=FLOOR_Y + 80.0).contains(&self.s.py)
            || self.s.vx.abs() > 6000.0
            || self.s.vy.abs() > 6000.0
            || !(0.0..=MAX_BOOST_SPEED + 200.0).contains(&self.s.boost_speed)
            || !(0.0..=200.0).contains(&self.s.jump_mult)
            || self.s.jump_pts < 0.0
            || !(0.2..=2.0).contains(&self.s.cam_zoom)
            || self.s.banner_rem_s < 0.0
        {
            return false;
        }
        for item in &self.s.items {
            if item.active > 1
                || item.kind > KIND_RING
                || !item.x.is_finite()
                || !item.y.is_finite()
                || !item.vx.is_finite()
                || !item.radius.is_finite()
                || !item.phase.is_finite()
                || !item.cooldown.is_finite()
                || !(0.0..=80.0).contains(&item.radius)
            {
                return false;
            }
        }
        self.s.time_rem_s = self.s.time_rem_s.clamp(0.0, max_dur);
        self.s.pointer_down = 0;
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(DolphinOlympics);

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
    fn init_and_session_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        assert_eq!(wg_option(0, 99), 0);
        wg_init(42);
        wg_resize(160, 120);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // 2-minute session must still be active at 119.5s and expire cleanly past 120s
        let expected = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for _ in 0..1195 {
            let ev = wg_frame(0, 100);
            assert_eq!(ev & expected, 0);
        }
        assert_eq!(wg_over(), 0);

        let mut win_hits = 0;
        for _ in 0..20 {
            let ev = wg_frame(0, 100);
            if (ev & expected) != 0 {
                assert_eq!(ev, expected);
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);

        // Extended mode (3 minutes = 180s) stays active past 125s
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        for _ in 0..1250 {
            wg_frame(0, 100);
        }
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
    }

    #[test]
    fn swim_breach_flip_and_clean_entry_multiplier() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Turn upward toward surface (`rot` ~ -60 deg) then thrust out of the ocean
        for _ in 0..14 {
            wg_frame((wg::UP | wg::LEFT) as i32, 16);
        }
        for _ in 0..45 {
            wg_frame(wg::UP as i32, 16);
            if wg_stat(0) > 0 {
                break;
            }
        }
        assert!(wg_stat(0) > 0, "dolphin should breach above water and record MaxAlt");

        // Spin full 360+ deg in air to perform flips, then let dolphin fall back into water
        for _ in 0..64 {
            wg_frame(wg::LEFT as i32, 16);
        }
        for _ in 0..150 {
            wg_frame(0, 16);
            if wg_stat(1) > 0 {
                break;
            }
        }
        assert!(wg_stat(1) >= 1, "expected at least 1 flip trick landed");
        assert!(wg_stat(2) > 0, "expected BestJump > 0");
        assert!(wg_score() > 0, "expected Score > 0");
    }

    #[test]
    fn clean_entry_x2_vs_belly_flop_splash() {
        let mut g_clean = DolphinOlympics::new();
        g_clean.s.state = STATE_AIR;
        g_clean.s.px = 0.0;
        g_clean.s.py = -4.0;
        g_clean.s.vx = 220.0;
        g_clean.s.vy = 260.0;
        g_clean.s.jump_air_t = 0.9;
        g_clean.s.jump_peak_alt_px = 140.0;
        g_clean.s.jump_pts = 500.0;
        g_clean.s.jump_mult = 1.0;
        g_clean.s.jump_tricks = 1;
        // Nose aligned exactly with velocity vector
        g_clean.s.rot = g_clean.s.vy.atan2(g_clean.s.vx);
        let ev_clean = g_clean.enter_water();
        assert_ne!(ev_clean & wg::EV_LEVEL, 0);
        assert_eq!(g_clean.score(), 1000, "Clean Entry should apply 2x multiplier to 500 pts");
        assert_eq!(g_clean.s.clean_streak, 1);
        assert!(g_clean.s.boost_speed >= 200.0, "Clean Entry must grant speed boost");

        let mut g_flop = DolphinOlympics::new();
        g_flop.s.state = STATE_AIR;
        g_flop.s.px = 0.0;
        g_flop.s.py = -4.0;
        g_flop.s.vx = 220.0;
        g_flop.s.vy = 260.0;
        g_flop.s.jump_air_t = 0.9;
        g_flop.s.jump_peak_alt_px = 140.0;
        g_flop.s.jump_pts = 500.0;
        g_flop.s.jump_mult = 1.0;
        g_flop.s.jump_tricks = 1;
        g_flop.s.boost_speed = 400.0;
        g_flop.s.clean_streak = 2;
        // Sideways belly flop (`angle_diff` ~90 deg > CLEAN_ENTRY_RAD)
        g_flop.s.rot = g_flop.s.vy.atan2(g_flop.s.vx) + 1.5;
        let ev_flop = g_flop.enter_water();
        assert_ne!(ev_flop & wg::EV_HIT, 0);
        assert_eq!(g_flop.score(), 500, "Belly flop must bank jump points at 1x");
        assert_eq!(g_flop.s.clean_streak, 0);
        assert_eq!(g_flop.s.boost_speed, 0.0, "Belly flop must kill excess speed boost");
    }

    #[test]
    fn timer_expiry_banks_final_jump_and_emits_win_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        // Set up an active airborne jump with unbanked flip points right before 2:00 ends
        {
            let rt = WG_GAME.get();
            rt.game.s.time_rem_s = 0.15;
            rt.game.s.state = STATE_AIR;
            rt.game.s.py = -180.0;
            rt.game.s.jump_pts = 650.0;
            rt.game.s.jump_mult = 2.0;
            rt.game.s.jump_tricks = 2;
            rt.game.s.score = 300;
        }

        let expected = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        let mut win_hits = 0;
        for _ in 0..8 {
            let ev = wg_frame(0, 50);
            if ev == expected {
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1, "EV_WIN | EV_GAMEOVER must fire exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_score(), 1600, "final jump 650 * 2.0 must bank into score");
        assert_eq!(wg_stat(1), 2, "final jump tricks must bank");
        assert_eq!(wg_stat(2), 1300, "BestJump must reflect final banked jump");

        // Subsequent frames emit nothing
        for _ in 0..10 {
            assert_eq!(wg_frame(wg::A as i32, 33), 0);
        }
    }

    #[test]
    fn tail_slide_and_star_ring_boost() {
        let mut g = DolphinOlympics::new();
        g.start(19);
        // Place a golden star ring right in front of the dolphin
        g.s.items[10] = Collectible {
            x: g.s.px + 18.0,
            y: g.s.py,
            vx: 0.0,
            radius: 25.0,
            phase: 0.0,
            kind: KIND_RING,
            active: 1,
            cooldown: 0.0,
        };
        let input = Input { held: wg::UP, pressed: wg::UP, dt: 32 };
        let ev = g.update(&input);
        assert_ne!(ev & wg::EV_LEVEL, 0);
        assert!(g.score() >= 250);
        assert!(g.s.boost_speed >= 200.0);

        // Approach surface shallowly with DOWN held to enter Tail Slide
        g.s.state = STATE_SWIM;
        g.s.py = 1.0;
        g.s.vx = 380.0;
        g.s.vy = -45.0;
        g.s.rot = g.s.vy.atan2(g.s.vx);
        let slide_ev = g.update(&Input { held: wg::DOWN, pressed: 0, dt: 32 });
        assert_ne!(slide_ev & wg::EV_BLIP, 0);
        assert_eq!(g.s.state, STATE_SLIDE);
        assert!(g.s.tail_slides >= 1);

        // Pop out of Tail Slide with UP
        g.update(&Input { held: wg::UP | wg::A, pressed: wg::UP | wg::A, dt: 32 });
        assert_eq!(g.s.state, STATE_AIR);
        assert!(g.s.vy < -200.0);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(123);
        wg_resize(800, 600);

        for _ in 0..40 {
            wg_frame((wg::UP | wg::LEFT) as i32, 16);
        }
        {
            let rt = WG_GAME.get();
            rt.game.s.score = 2450;
            rt.game.s.best = 2450;
            rt.game.s.best_jump = 1400;
            rt.game.s.tricks_landed = 5;
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_alt = wg_stat(0);
        let saved_tricks = wg_stat(1);
        let saved_jump = wg_stat(2);

        for _ in 0..25 {
            wg_frame(wg::RIGHT as i32, 16);
        }

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_alt);
        assert_eq!(wg_stat(1), saved_tricks);
        assert_eq!(wg_stat(2), saved_jump);
        assert_eq!(wg_option(0, -1), 1);

        // Reject 0xFF bytes
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // Reject 0x00 bytes
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(303);

        wg_resize(800, 600);
        for _ in 0..24 {
            wg_frame((wg::UP | wg::LEFT) as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        assert!(wg_best(1800) >= 1800);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // Click top-right Restart icon (617, 22 in 640x480 -> on 800x600 it's 771, 27)
        wg_resize(800, 600);
        wg_mouse(771, 27, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(771, 27, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
    }
}
