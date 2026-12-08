//! Pong (Neave) — native `wasmgame-wg` port decoded from `neave-pong.swf`
//! (`flash/decoded/neave-pong/meta.json`, stage `400x300` @ `32.0` fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: stage `400x300` @ `32.0` fps, `#000000` background, `#ffffff`
//!   minimalist arcade palette, frame labels `start`, `loop`, `action`, `nextball`,
//!   `p1win`, `p2win`.
//! - `scripts/frame_2/DoAction.as`: `ballsize = 8`, `speedx = -4`, `speedy = 2`,
//!   `gameleft = 0`, `gameright = 400`, `gametop = 12`, `gamebottom = 284`,
//!   `pause = 30` (30 frames @ 32 fps = `0.9375s` serve delay).
//! - `scripts/frame_3/DoAction.as`: paddle center `148`, vertical clamp `44..=253`;
//!   left `paddle1` tracks pointer Y smoothly; right `paddle2` (CPU) drifts back
//!   to center when `ball._X < 240` or `speedx < 0` and pursues `ball._Y` when
//!   ball approaches.
//! - `scripts/frame_5/DoAction.as`: top/bottom bounce within `gametop + ballsize`
//!   and `gamebottom - ballsize`; paddle collision boxes at `x in 12..18` (left)
//!   and `x in 382..388` (right) with `±30` half-height; wall `"pong"` (`EV_BLIP`)
//!   and paddle `"ping"` (`EV_HIT`) audio cues; goal detection beyond `0..400`.
//! - `scripts/frame_6/DoAction.as`: `nextball` resets ball to center, reverses
//!   serve direction (`speedx = -speedx`), and arms `pause = 30`.
//!
//! Adapted for `wasmgame-wg` with a top HUD strip (`y = 0..32`) keeping
//! `Icon::Restart` clear of the court (`COURT_TOP = 34.0..COURT_BOT = 286.0`),
//! first-to-`11` scoring, speed escalation, offset + paddle-velocity deflection,
//! Classic/Turbo speed options (`CHOICES = &[2]`), and `wg::fx` visuals.

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{circle_vs_rect, Rect, Vec2};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x4E50_4701;
const FLASH_FPS: f32 = 32.0;

const STAGE_W: f32 = 400.0;
const STAGE_H: f32 = 300.0;

const COURT_LEFT: f32 = 8.0;
const COURT_RIGHT: f32 = 392.0;
const COURT_TOP: f32 = 34.0;
const COURT_BOT: f32 = 286.0;
const COURT_CX: f32 = 200.0;
const COURT_CY: f32 = 160.0;

const PLAYER_X: f32 = 18.0;
const CPU_X: f32 = 382.0;
const PADDLE_W: f32 = 8.0;
const PADDLE_HW: f32 = PADDLE_W * 0.5;
const PADDLE_HH: f32 = 28.0;
const PADDLE_MIN_Y: f32 = COURT_TOP + PADDLE_HH + 4.0;
const PADDLE_MAX_Y: f32 = COURT_BOT - PADDLE_HH - 4.0;

const BALL_R: f32 = 7.5;
const WIN_SCORE: u32 = 11;
const SERVE_PAUSE_FRAMES: f32 = 30.0;

// Speeds measured in plan units per 32 fps Flash frame
const BASE_SPEED_CLASSIC: f32 = 4.8;
const BASE_SPEED_TURBO: f32 = 6.5;
const SPEED_STEP_CLASSIC: f32 = 0.28;
const SPEED_STEP_TURBO: f32 = 0.36;
const MAX_SPEED_CLASSIC: f32 = 10.8;
const MAX_SPEED_TURBO: f32 = 13.8;

const KEY_SPEED_CLASSIC: f32 = 8.4;
const KEY_SPEED_TURBO: f32 = 10.2;
const CPU_IDLE_SPEED_CLASSIC: f32 = 1.3;
const CPU_IDLE_SPEED_TURBO: f32 = 1.7;
const CPU_MAX_SPEED_CLASSIC: f32 = 4.15;
const CPU_MAX_SPEED_TURBO: f32 = 5.65;

const HUD_RIGHT: f32 = 392.0;
const HUD_BTN_Y: f32 = 17.0;

// Retro-modern Paul Neave glowing arcade palette
const C_BG_TOP: u32 = hex(0x05080f);
const C_BG_BOT: u32 = hex(0x0b1220);
const C_COURT_TOP: u32 = hex(0x0d1626);
const C_COURT_MID: u32 = hex(0x111d30);
const C_COURT_BOT: u32 = hex(0x080f1c);
const C_COURT_GOAL: u32 = hex(0x09111f);
const C_GRID: u32 = hex(0x182842);
const C_BORDER_DIM: u32 = hex(0x233f66);
const C_BORDER_GLOW: u32 = hex(0x38bdf8);
const C_CENTER_DASH: u32 = hex(0x32527d);
const C_CENTER_RING: u32 = hex(0x223b5c);

const C_PLAYER_DARK: u32 = hex(0x0284c7);
const C_PLAYER_BRIGHT: u32 = hex(0x38bdf8);
const C_PLAYER_CORE: u32 = hex(0xe0f7ff);

const C_CPU_DARK: u32 = hex(0xe11d48);
const C_CPU_BRIGHT: u32 = hex(0xfb7185);
const C_CPU_CORE: u32 = hex(0xffe4e6);

const C_BALL_RIM: u32 = hex(0xbae6fd);
const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffd166);
const C_ORANGE: u32 = hex(0xff8822);
const C_HUD_BG: u32 = hex(0x070d18);
const C_HUD_BORDER: u32 = hex(0x243b5c);
const C_MUTED: u32 = hex(0x7a96ba);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub over: u32,
    pub won: u32,
    pub player_score: u32,
    pub cpu_score: u32,
    pub rally: u32,
    pub best_rally: u32,
    pub total_hits: u32,
    pub serve_dir: i32,
    pub ptr_tracking: u32,
    pub ptr_serve_pulse: u32,
    pub player_y: f32,
    pub player_vy: f32,
    pub player_target_y: f32,
    pub cpu_y: f32,
    pub cpu_vy: f32,
    pub cpu_aim_offset: f32,
    pub ball_x: f32,
    pub ball_y: f32,
    pub ball_vx: f32,
    pub ball_vy: f32,
    pub ball_spin: f32,
    pub serve_pause: f32,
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
            over: 0,
            won: 0,
            player_score: 0,
            cpu_score: 0,
            rally: 0,
            best_rally: 0,
            total_hits: 0,
            serve_dir: -1,
            ptr_tracking: 0,
            ptr_serve_pulse: 0,
            player_y: COURT_CY,
            player_vy: 0.0,
            player_target_y: COURT_CY,
            cpu_y: COURT_CY,
            cpu_vy: 0.0,
            cpu_aim_offset: 0.0,
            ball_x: COURT_CX,
            ball_y: COURT_CY,
            ball_vx: 0.0,
            ball_vy: 0.0,
            ball_spin: 0.0,
            serve_pause: SERVE_PAUSE_FRAMES,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct WallRipple {
    x: f32,
    y: f32,
    top: bool,
    age_ms: i32,
    life_ms: i32,
    color: u32,
    active: bool,
}

pub struct NeavePong {
    s: Save,
    fx: Particles<128>,
    popups: Popups<6>,
    shake: Shake,
    trail: Trail<24>,
    ripples: [WallRipple; 8],
    player_flash: f32,
    player_hit_y: f32,
    cpu_flash: f32,
    cpu_hit_y: f32,
    score_flash_you: f32,
    score_flash_cpu: f32,
    anim_phase: f32,
    portrait_pad: bool,
    hover_icon: Option<Icon>,
}

impl Default for NeavePong {
    fn default() -> Self {
        Self::new()
    }
}

impl NeavePong {
    #[inline]
    fn is_turbo(&self) -> bool {
        self.s.opt[0] == 1
    }

    #[inline]
    fn base_ball_speed(&self) -> f32 {
        if self.is_turbo() {
            BASE_SPEED_TURBO
        } else {
            BASE_SPEED_CLASSIC
        }
    }

    #[inline]
    fn speed_step(&self) -> f32 {
        if self.is_turbo() {
            SPEED_STEP_TURBO
        } else {
            SPEED_STEP_CLASSIC
        }
    }

    #[inline]
    fn max_ball_speed(&self) -> f32 {
        if self.is_turbo() {
            MAX_SPEED_TURBO
        } else {
            MAX_SPEED_CLASSIC
        }
    }

    #[inline]
    fn key_paddle_speed(&self) -> f32 {
        if self.is_turbo() {
            KEY_SPEED_TURBO
        } else {
            KEY_SPEED_CLASSIC
        }
    }

    #[inline]
    fn cpu_max_speed(&self) -> f32 {
        if self.is_turbo() {
            CPU_MAX_SPEED_TURBO
        } else {
            CPU_MAX_SPEED_CLASSIC
        }
    }

    #[inline]
    fn cpu_idle_speed(&self) -> f32 {
        if self.is_turbo() {
            CPU_IDLE_SPEED_TURBO
        } else {
            CPU_IDLE_SPEED_CLASSIC
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn pick_cpu_aim_offset(&mut self) {
        let roll = self.s.rng.below(100);
        let mag = if self.is_turbo() {
            if roll < 74 {
                self.s.rng.float() * 12.0
            } else if roll < 93 {
                12.0 + self.s.rng.float() * 12.0
            } else {
                24.0 + self.s.rng.float() * 10.0
            }
        } else if roll < 68 {
            self.s.rng.float() * 14.0
        } else if roll < 90 {
            14.0 + self.s.rng.float() * 13.0
        } else {
            27.0 + self.s.rng.float() * 12.0
        };
        let sign = if self.s.rng.below(2) == 0 { -1.0 } else { 1.0 };
        self.s.cpu_aim_offset = sign * mag;
    }

    fn spawn_wall_ripple(&mut self, x: f32, y: f32, top: bool) {
        let col = if self.s.rally >= 8 { C_GOLD } else { C_BORDER_GLOW };
        let slot = self.ripples.iter().position(|r| !r.active).unwrap_or(0);
        self.ripples[slot] = WallRipple {
            x: x.clamp(COURT_LEFT + 14.0, COURT_RIGHT - 14.0),
            y,
            top,
            age_ms: 0,
            life_ms: 340,
            color: col,
            active: true,
        };
        self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 3.0, 22.0, col, 0.85, 280, true);
        let ny = if top { 1.0 } else { -1.0 };
        for _ in 0..6 {
            let spread = (self.s.rng.float() - 0.5) * 2.2;
            let spd = 45.0 + self.s.rng.float() * 85.0;
            self.fx.emit(x, y, spread * spd * 0.55, ny * spd, 0.0, 3.0, 2.2, 0.3, col, 0.9, 260, false);
        }
    }

    fn launch_serve(&mut self) {
        let spd = self.base_ball_speed();
        let ang = 0.26 + self.s.rng.float() * 0.22;
        let sign_y = if self.s.rng.below(2) == 0 { -1.0 } else { 1.0 };
        self.s.ball_x = COURT_CX;
        self.s.ball_y = COURT_CY;
        self.s.ball_vx = (self.s.serve_dir as f32) * spd * ang.cos();
        self.s.ball_vy = sign_y * spd * ang.sin();
        self.s.ball_spin = 0.0;
        self.s.serve_pause = 0.0;
        self.trail.reset();
        self.trail.push(self.s.ball_x, self.s.ball_y, 0.0);
        self.pick_cpu_aim_offset();
        let dir_col = if self.s.serve_dir < 0 { C_PLAYER_BRIGHT } else { C_CPU_BRIGHT };
        self.fx.emit(COURT_CX, COURT_CY, 0.0, 0.0, 0.0, 0.0, 4.0, 26.0, dir_col, 0.85, 280, true);
        self.fx.burst(&mut self.s.rng, COURT_CX, COURT_CY, 10, 90.0, 2.2, 280, C_WHITE, 0.0);
    }

    fn reset_next_ball(&mut self) {
        self.s.serve_dir = if self.s.serve_dir < 0 { 1 } else { -1 };
        self.s.ball_x = COURT_CX;
        self.s.ball_y = COURT_CY;
        self.s.ball_vx = 0.0;
        self.s.ball_vy = 0.0;
        self.s.ball_spin = 0.0;
        self.s.serve_pause = SERVE_PAUSE_FRAMES;
        self.trail.reset();
    }

    fn step_paddles(&mut self, sub_f: f32, sub_ms: i32, dir_y: f32) {
        let prev_py = self.s.player_y;
        if dir_y != 0.0 {
            self.s.ptr_tracking = 0;
            let next_y = (prev_py + dir_y * self.key_paddle_speed() * sub_f).clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
            self.s.player_y = next_y;
            self.s.player_target_y = next_y;
            self.s.player_vy = ((next_y - prev_py) / sub_f.max(1e-4)).clamp(-18.0, 18.0);
        } else if self.s.ptr_tracking != 0 {
            let mut next_y = tween::damp(prev_py, self.s.player_target_y, 55.0, sub_ms);
            if (self.s.player_target_y - next_y).abs() < 0.15 {
                next_y = self.s.player_target_y;
            }
            next_y = next_y.clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
            self.s.player_y = next_y;
            self.s.player_vy = ((next_y - prev_py) / sub_f.max(1e-4)).clamp(-18.0, 18.0);
        } else {
            self.s.player_vy *= 0.72f32.powf(sub_f);
        }

        // Balanced CPU AI (Flash frame_3: drift to center when ball is away, track when approaching)
        let prev_cy = self.s.cpu_y;
        if self.s.serve_pause <= 0.0 && self.s.ball_vx > 0.0 && self.s.ball_x >= 135.0 {
            let target = (self.s.ball_y + self.s.cpu_aim_offset).clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
            let gain = if self.is_turbo() { 0.34 } else { 0.27 };
            let max_spd = self.cpu_max_speed();
            let desired_vy = ((target - prev_cy) * gain).clamp(-max_spd, max_spd);
            let accel = if self.is_turbo() { 1.35 } else { 1.05 } * sub_f;
            self.s.cpu_vy = tween::approach(self.s.cpu_vy, desired_vy, accel);
            self.s.cpu_y = (prev_cy + self.s.cpu_vy * sub_f).clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
        } else {
            let idle = self.cpu_idle_speed();
            let desired_vy = ((COURT_CY - prev_cy) * 0.12).clamp(-idle, idle);
            self.s.cpu_vy = tween::approach(self.s.cpu_vy, desired_vy, 0.45 * sub_f);
            self.s.cpu_y = (prev_cy + self.s.cpu_vy * sub_f).clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
        }
        if (self.s.cpu_y - prev_cy).abs() < 1e-4 {
            self.s.cpu_vy = 0.0;
        }
    }

    fn apply_paddle_bounce(&mut self, hit_y: f32, is_player: bool) {
        let (paddle_y, paddle_vy, px, face_x, sign_x, col, hit_label_col) = if is_player {
            (
                self.s.player_y,
                self.s.player_vy,
                PLAYER_X,
                PLAYER_X + PADDLE_HW + BALL_R + 0.25,
                1.0f32,
                C_PLAYER_BRIGHT,
                C_PLAYER_CORE,
            )
        } else {
            (self.s.cpu_y, self.s.cpu_vy, CPU_X, CPU_X - PADDLE_HW - BALL_R - 0.25, -1.0f32, C_CPU_BRIGHT, C_CPU_CORE)
        };

        let reach = PADDLE_HH + BALL_R * 0.65;
        let offset = ((hit_y - paddle_y) / reach).clamp(-1.0, 1.0);
        let vy_impulse = (paddle_vy * 0.24).clamp(-1.8, 1.8);

        let cur_spd = self.s.ball_vx.hypot(self.s.ball_vy).max(self.base_ball_speed());
        let new_spd = (cur_spd + self.speed_step()).min(self.max_ball_speed());
        let max_ang = 56.0f32.to_radians();
        let ang = (offset * 46.0f32.to_radians() + vy_impulse * 0.14).clamp(-max_ang, max_ang);

        self.s.ball_x = face_x;
        self.s.ball_y = hit_y.clamp(COURT_TOP + BALL_R, COURT_BOT - BALL_R);
        self.s.ball_vx = sign_x * new_spd * ang.cos();
        self.s.ball_vy = new_spd * ang.sin();
        self.s.ball_spin = (paddle_vy * 0.008).clamp(-0.06, 0.06);

        self.s.rally = self.s.rally.saturating_add(1);
        self.s.best_rally = self.s.best_rally.max(self.s.rally);
        self.s.total_hits = self.s.total_hits.saturating_add(1);
        self.s.best = self.s.best.max(self.score());

        if is_player {
            self.player_flash = 1.0;
            self.player_hit_y = self.s.ball_y;
            self.pick_cpu_aim_offset();
        } else {
            self.cpu_flash = 1.0;
            self.cpu_hit_y = self.s.ball_y;
        }

        // Sparks & impact flash
        let spark_x = px + sign_x * PADDLE_HW;
        let spark_y = self.s.ball_y;
        self.fx.emit(spark_x, spark_y, 0.0, 0.0, 0.0, 0.0, 3.0, 22.0, col, 0.9, 260, true);
        for _ in 0..10 {
            let spread_a = (self.s.rng.float() - 0.5) * 2.1;
            let spd = 65.0 + self.s.rng.float() * 125.0;
            let vx = sign_x * spread_a.cos() * spd;
            let vy = spread_a.sin() * spd + self.s.ball_vy * 12.0;
            let c = if self.s.rng.below(3) == 0 { hit_label_col } else { col };
            self.fx.emit(spark_x, spark_y, vx, vy, 0.0, 2.8, 2.5, 0.3, c, 0.95, 320, false);
        }

        if self.s.rally >= 8 {
            self.shake.trigger(2.6, 130);
        } else if self.s.rally >= 4 {
            self.shake.trigger(1.4, 90);
        }
        if self.s.rally > 0 && self.s.rally.is_multiple_of(5) {
            let lbl = format!("{}x RALLY!", self.s.rally);
            self.popups.push(&lbl, COURT_CX, 60.0, 11.0, C_GOLD, 750);
        }
    }

    fn step_ball(&mut self, sub_f: f32) -> u32 {
        let mut events = 0u32;
        let prev_x = self.s.ball_x;
        let prev_y = self.s.ball_y;

        self.s.ball_vy += self.s.ball_spin * sub_f;
        self.s.ball_x += self.s.ball_vx * sub_f;
        self.s.ball_y += self.s.ball_vy * sub_f;

        // Top / bottom wall bounce with ripples
        if self.s.ball_y - BALL_R < COURT_TOP {
            let over = (COURT_TOP + BALL_R) - self.s.ball_y;
            self.s.ball_y = (COURT_TOP + BALL_R + over).min(COURT_BOT - BALL_R);
            self.s.ball_vy = self.s.ball_vy.abs().max(0.65);
            self.s.ball_spin *= 0.45;
            self.spawn_wall_ripple(self.s.ball_x, COURT_TOP, true);
            events |= wg::EV_BLIP;
        } else if self.s.ball_y + BALL_R > COURT_BOT {
            let over = self.s.ball_y - (COURT_BOT - BALL_R);
            self.s.ball_y = (COURT_BOT - BALL_R - over).max(COURT_TOP + BALL_R);
            self.s.ball_vy = -self.s.ball_vy.abs().max(0.65);
            self.s.ball_spin *= 0.45;
            self.spawn_wall_ripple(self.s.ball_x, COURT_BOT, false);
            events |= wg::EV_BLIP;
        }

        // Left Player paddle collision
        let p_face = PLAYER_X + PADDLE_HW;
        if self.s.ball_vx < 0.0 {
            let crossed = prev_x - BALL_R >= p_face - 1.5 && self.s.ball_x - BALL_R <= p_face;
            let p_rect = Rect::from_center(PLAYER_X, self.s.player_y, PADDLE_W, PADDLE_HH * 2.0);
            let overlap = circle_vs_rect(Vec2::new(self.s.ball_x, self.s.ball_y), BALL_R, p_rect).is_some();
            if crossed || overlap {
                let dx = prev_x - self.s.ball_x;
                let t = if dx.abs() > 1e-5 { ((prev_x - BALL_R - p_face) / dx).clamp(0.0, 1.0) } else { 1.0 };
                let hit_y = (prev_y + (self.s.ball_y - prev_y) * t).clamp(COURT_TOP + BALL_R, COURT_BOT - BALL_R);
                if (hit_y - self.s.player_y).abs() <= PADDLE_HH + BALL_R * 0.65 || overlap {
                    self.apply_paddle_bounce(hit_y, true);
                    return events | wg::EV_HIT;
                }
            }
        }

        // Right CPU paddle collision
        let c_face = CPU_X - PADDLE_HW;
        if self.s.ball_vx > 0.0 {
            let crossed = prev_x + BALL_R <= c_face + 1.5 && self.s.ball_x + BALL_R >= c_face;
            let c_rect = Rect::from_center(CPU_X, self.s.cpu_y, PADDLE_W, PADDLE_HH * 2.0);
            let overlap = circle_vs_rect(Vec2::new(self.s.ball_x, self.s.ball_y), BALL_R, c_rect).is_some();
            if crossed || overlap {
                let dx = self.s.ball_x - prev_x;
                let t = if dx.abs() > 1e-5 { ((c_face - (prev_x + BALL_R)) / dx).clamp(0.0, 1.0) } else { 1.0 };
                let hit_y = (prev_y + (self.s.ball_y - prev_y) * t).clamp(COURT_TOP + BALL_R, COURT_BOT - BALL_R);
                if (hit_y - self.s.cpu_y).abs() <= PADDLE_HH + BALL_R * 0.65 || overlap {
                    self.apply_paddle_bounce(hit_y, false);
                    return events | wg::EV_HIT;
                }
            }
        }

        // Goal checks (`gameleft = 0`, `gameright = 400`)
        if self.s.ball_x + BALL_R < 0.0 {
            self.s.cpu_score = self.s.cpu_score.saturating_add(1).min(WIN_SCORE);
            self.score_flash_cpu = 1.0;
            let gy = self.s.ball_y.clamp(COURT_TOP + 12.0, COURT_BOT - 12.0);
            self.fx.burst(&mut self.s.rng, 6.0, gy, 24, 170.0, 4.2, 520, C_CPU_BRIGHT, 0.0);
            self.fx.emit(6.0, gy, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_CPU_CORE, 0.9, 320, true);
            self.shake.trigger(5.5, 280);
            self.s.rally = 0;
            self.trail.reset();

            if self.s.cpu_score >= WIN_SCORE {
                self.s.over = 1;
                self.s.won = 0;
                self.s.ball_vx = 0.0;
                self.s.ball_vy = 0.0;
                self.s.ball_spin = 0.0;
                self.s.best = self.s.best.max(self.score());
                self.popups.push("CPU WINS!", COURT_CX, COURT_CY - 18.0, 14.0, C_CPU_BRIGHT, 1200);
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return events | wg::EV_GAMEOVER | wg::EV_LOSE;
                }
                return events;
            }
            self.popups.push("CPU POINT", COURT_CX, COURT_CY - 22.0, 11.5, C_CPU_BRIGHT, 750);
            self.reset_next_ball();
            events |= wg::EV_LOSE;
        } else if self.s.ball_x - BALL_R > STAGE_W {
            self.s.player_score = self.s.player_score.saturating_add(1).min(WIN_SCORE);
            self.score_flash_you = 1.0;
            let gy = self.s.ball_y.clamp(COURT_TOP + 12.0, COURT_BOT - 12.0);
            self.fx.burst(&mut self.s.rng, STAGE_W - 6.0, gy, 24, 170.0, 4.2, 520, C_PLAYER_BRIGHT, 0.0);
            self.fx.emit(STAGE_W - 6.0, gy, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_PLAYER_CORE, 0.9, 320, true);
            self.shake.trigger(5.5, 280);
            self.s.rally = 0;
            self.trail.reset();
            self.s.best = self.s.best.max(self.score());

            if self.s.player_score >= WIN_SCORE {
                self.s.over = 1;
                self.s.won = 1;
                self.s.ball_vx = 0.0;
                self.s.ball_vy = 0.0;
                self.s.ball_spin = 0.0;
                self.s.best = self.s.best.max(self.score());
                self.popups.push("YOU WIN!", COURT_CX, COURT_CY - 18.0, 15.0, C_GOLD, 1200);
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return events | wg::EV_WIN | wg::EV_GAMEOVER;
                }
                return events;
            }
            self.popups.push("YOU SCORE!", COURT_CX, COURT_CY - 22.0, 11.5, C_PLAYER_BRIGHT, 750);
            self.reset_next_ball();
            events |= wg::EV_LEVEL;
        }

        events
    }

    fn draw_court_bg(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);

        // Subtle outer architectural grid lines across full bleed
        let mut gx = (bx0 / 40.0).floor() * 40.0;
        while gx <= bx1 {
            s.line(gx, by0, gx, by1, 0.35, C_GRID, 0.25);
            gx += 40.0;
        }
        let mut gy = (by0 / 40.0).floor() * 40.0;
        while gy <= by1 {
            s.line(bx0, gy, bx1, gy, 0.35, C_GRID, 0.22);
            gy += 40.0;
        }

        // Court outer ambient shadow & multi-shaded obsidian/slate court surface
        let cw = COURT_RIGHT - COURT_LEFT;
        let ch = COURT_BOT - COURT_TOP;
        s.shadow(COURT_LEFT, COURT_TOP, cw, ch, 6.0, 8.0, C_BORDER_GLOW, 0.14);
        s.rect_grad(COURT_LEFT, COURT_TOP, cw, ch, 6.0, C_COURT_TOP, C_COURT_BOT, 0.96);

        // Inner center elevation band & side goal danger zones
        s.rect_grad(COURT_LEFT + 28.0, COURT_TOP + 12.0, cw - 56.0, ch - 24.0, 4.0, C_COURT_MID, C_COURT_TOP, 0.55);
        s.rect(COURT_LEFT + 1.0, COURT_TOP + 2.0, 20.0, ch - 4.0, 3.0, C_COURT_GOAL, 0.55);
        s.rect(COURT_RIGHT - 21.0, COURT_TOP + 2.0, 20.0, ch - 4.0, 3.0, C_COURT_GOAL, 0.55);

        // Subtle court scanlines for retro-modern CRT sheen
        let mut sy = COURT_TOP + 10.0;
        while sy < COURT_BOT - 4.0 {
            s.line(COURT_LEFT + 4.0, sy, COURT_RIGHT - 4.0, sy, 0.3, C_BG_TOP, 0.22);
            sy += 12.0;
        }

        // Center faceoff circle & service crosshairs
        s.ring(COURT_CX, COURT_CY, 38.0, 1.0, C_CENTER_RING, 0.72);
        s.ring(COURT_CX, COURT_CY, 39.5, 2.2, C_BORDER_GLOW, 0.10);
        s.disc(COURT_CX, COURT_CY, 3.0, C_CENTER_DASH, 0.55);

        // Crisp dashed centerline
        let dash_count = 12;
        let span = ch - 18.0;
        let step = span / dash_count as f32;
        for i in 0..dash_count {
            let y0 = COURT_TOP + 9.0 + i as f32 * step;
            let y1 = y0 + step * 0.54;
            s.line(COURT_CX, y0, COURT_CX, y1, 2.4, C_BORDER_GLOW, 0.10);
            s.line(COURT_CX, y0, COURT_CX, y1, 1.15, C_CENTER_DASH, 0.85);
        }

        // Court glow border & bright top/bottom containment rails
        s.rect_outline(COURT_LEFT, COURT_TOP, cw, ch, 6.0, 1.1, C_BORDER_DIM, 0.9);
        s.line(COURT_LEFT + 6.0, COURT_TOP + 0.6, COURT_RIGHT - 6.0, COURT_TOP + 0.6, 1.8, C_BORDER_GLOW, 0.18);
        s.line(COURT_LEFT + 6.0, COURT_TOP + 0.6, COURT_RIGHT - 6.0, COURT_TOP + 0.6, 0.85, C_BORDER_GLOW, 0.65);
        s.line(COURT_LEFT + 6.0, COURT_BOT - 0.6, COURT_RIGHT - 6.0, COURT_BOT - 0.6, 1.8, C_BORDER_GLOW, 0.18);
        s.line(COURT_LEFT + 6.0, COURT_BOT - 0.6, COURT_RIGHT - 6.0, COURT_BOT - 0.6, 0.85, C_BORDER_GLOW, 0.65);

        // Subtle left/right goal line markers
        s.line(COURT_LEFT + 1.0, COURT_TOP + 8.0, COURT_LEFT + 1.0, COURT_BOT - 8.0, 0.8, C_PLAYER_DARK, 0.45);
        s.line(COURT_RIGHT - 1.0, COURT_TOP + 8.0, COURT_RIGHT - 1.0, COURT_BOT - 8.0, 0.8, C_CPU_DARK, 0.45);
    }

    fn draw_ripples(&self, s: &mut Screen) {
        for r in &self.ripples {
            if !r.active || r.life_ms <= 0 {
                continue;
            }
            let t = (r.age_ms as f32 / r.life_ms as f32).clamp(0.0, 1.0);
            let e = tween::out_cubic(t);
            let a = (1.0 - t) * (1.0 - t);
            let span = 8.0 + e * 44.0;
            let x0 = (r.x - span).max(COURT_LEFT + 6.0);
            let x1 = (r.x + span).min(COURT_RIGHT - 6.0);
            s.line_grad(x0, r.y, r.x, r.y, 0.4, 2.2 * (1.0 - t * 0.5), r.color, C_WHITE, a * 0.88);
            s.line_grad(r.x, r.y, x1, r.y, 2.2 * (1.0 - t * 0.5), 0.4, C_WHITE, r.color, a * 0.88);
            let rad = 4.0 + e * 28.0;
            if r.top {
                s.arc(r.x, r.y + 1.0, rad, 0.15, core::f32::consts::PI - 0.15, 0.85, r.color, a * 0.55);
            } else {
                s.arc(r.x, r.y - 1.0, rad, core::f32::consts::PI + 0.15, TAU - 0.15, 0.85, r.color, a * 0.55);
            }
        }
    }

    fn draw_court_scores(&self, s: &mut Screen) {
        let you_str = format!("{}", self.s.player_score);
        let cpu_str = format!("{}", self.s.cpu_score);

        let you_col = mix(C_WHITE, C_PLAYER_BRIGHT, self.score_flash_you * 0.75);
        let cpu_col = mix(C_WHITE, C_CPU_BRIGHT, self.score_flash_cpu * 0.75);
        let you_a = 0.42 + self.score_flash_you * 0.42;
        let cpu_a = 0.42 + self.score_flash_cpu * 0.42;

        s.text_c("YOU", 134.0, 45.0, 7.5, C_PLAYER_BRIGHT, 0.55);
        s.text_c(&you_str, 134.5, 70.5, 36.0, C_BG_TOP, 0.35);
        s.text_c(&you_str, 134.0, 70.0, 36.0, you_col, you_a);

        s.text_c("CPU", 266.0, 45.0, 7.5, C_CPU_BRIGHT, 0.55);
        s.text_c(&cpu_str, 266.5, 70.5, 36.0, C_BG_TOP, 0.35);
        s.text_c(&cpu_str, 266.0, 70.0, 36.0, cpu_col, cpu_a);
    }

    fn draw_speed_lines(&self, s: &mut Screen) {
        if self.s.rally < 8 || self.s.serve_pause > 0.0 || self.s.over != 0 {
            return;
        }
        let intensity = ((self.s.rally - 7) as f32 / 8.0).clamp(0.25, 1.0);
        let dir = if self.s.ball_vx >= 0.0 { -1.0 } else { 1.0 };
        let col = if self.s.rally >= 12 { C_GOLD } else { C_PLAYER_BRIGHT };
        let phase = self.anim_phase * 14.0;
        for i in 0..7 {
            let fi = i as f32;
            let y = COURT_TOP + 22.0 + ((fi * 37.0 + 11.0) % (COURT_BOT - COURT_TOP - 44.0));
            let travel = (phase * (1.2 + fi * 0.17) + fi * 63.0) % 340.0;
            let x_head = if dir < 0.0 { 370.0 - travel } else { 30.0 + travel };
            let len = 24.0 + (fi % 3.0) * 14.0 + intensity * 16.0;
            let x_tail = (x_head - dir * len).clamp(COURT_LEFT + 14.0, COURT_RIGHT - 14.0);
            let x_clamped = x_head.clamp(COURT_LEFT + 14.0, COURT_RIGHT - 14.0);
            if (x_clamped - x_tail).abs() > 4.0 {
                s.line_grad(x_tail, y, x_clamped, y, 0.25, 0.9, col, C_WHITE, 0.16 * intensity);
            }
        }
    }

    fn draw_paddle(&self, s: &mut Screen, is_player: bool) {
        let (cx, cy, vy, flash, hit_y, dark, bright, core) = if is_player {
            (
                PLAYER_X,
                self.s.player_y,
                self.s.player_vy,
                self.player_flash,
                self.player_hit_y,
                C_PLAYER_DARK,
                C_PLAYER_BRIGHT,
                C_PLAYER_CORE,
            )
        } else {
            (CPU_X, self.s.cpu_y, self.s.cpu_vy, self.cpu_flash, self.cpu_hit_y, C_CPU_DARK, C_CPU_BRIGHT, C_CPU_CORE)
        };

        let h = PADDLE_HH * 2.0;
        let tilt = (vy * 0.022).clamp(-0.14, 0.14) * if is_player { 1.0 } else { -1.0 };

        // Velocity motion-blur afterimage trail behind rapid paddle movement
        if vy.abs() > 0.35 {
            for k in 1..=3 {
                let kf = k as f32;
                let gy = (cy - vy * kf * 1.15).clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
                let ga = (0.20 - kf * 0.05) * (vy.abs() / 6.0).clamp(0.35, 1.0);
                s.rect_turned(cx, gy, PADDLE_W, h, 3.5, tilt * 0.7, bright, ga);
            }
        }

        // Ambient glow halo
        let halo_a = 0.20 + flash * 0.35;
        s.rect_turned(cx, cy, PADDLE_W + 6.0, h + 6.0, 5.5, tilt, bright, halo_a);

        // Outer beveled casing
        let body_col = if flash > 0.01 { mix(core, dark, flash * 0.55) } else { dark };
        s.rect_turned(cx, cy, PADDLE_W, h, 3.5, tilt, body_col, 1.0);

        // Glowing inner energy bar
        let inner_col = if flash > 0.01 { mix(C_WHITE, bright, flash * 0.65) } else { bright };
        s.rect_turned(cx, cy, PADDLE_W - 2.6, h - 5.0, 2.2, tilt, inner_col, 0.96);

        // Front-face crisp specular bevel strip
        let face_shift = if is_player { 1.6 } else { -1.6 };
        s.rect_turned(cx + face_shift, cy, 2.0, h - 10.0, 1.0, tilt, core, 0.75 + flash * 0.25);

        // Center notch indicator for judging bounce angles
        s.disc(cx, cy, 1.5, C_WHITE, 0.65);

        // Hot localized impact flare at the hit point
        if flash > 0.04 {
            let fy = hit_y.clamp(cy - PADDLE_HH + 4.0, cy + PADDLE_HH - 4.0);
            s.disc_grad(cx + face_shift, fy, 11.0 * flash + 3.0, C_WHITE, bright, flash * 0.75, 0.0);
        }
    }

    fn draw_ball(&self, s: &mut Screen) {
        let (bx, by) = (self.s.ball_x, self.s.ball_y);
        let speed = self.s.ball_vx.hypot(self.s.ball_vy);
        let hot = self.s.rally >= 8 || speed >= 8.2;
        let glow_col = if self.s.rally >= 12 {
            C_ORANGE
        } else if hot {
            C_GOLD
        } else {
            C_PLAYER_BRIGHT
        };

        if self.s.serve_pause <= 0.0 && self.s.over == 0 {
            self.trail.draw(s, BALL_R * 0.85, glow_col, 0.74);
        }

        // Serve countdown pulse & directional launch indicator
        if self.s.serve_pause > 0.0 && self.s.over == 0 {
            let pulse = 0.5 + 0.5 * (self.anim_phase * 5.0).sin();
            let dir_col = if self.s.serve_dir < 0 { C_PLAYER_BRIGHT } else { C_CPU_BRIGHT };
            let r_ring = BALL_R + 5.0 + pulse * 5.0;
            s.ring(bx, by, r_ring, 1.1, dir_col, 0.55 - pulse * 0.25);
            let sx = bx + (self.s.serve_dir as f32) * (16.0 + pulse * 4.0);
            let s0 = (sx + (self.s.serve_dir as f32) * 6.0, by);
            let s1 = (sx, by - 4.0);
            let s2 = (sx, by + 4.0);
            s.tri(s0, s1, s2, dir_col, 0.75);
        }

        // Outer ambient bloom
        s.disc_grad(bx, by, BALL_R * 2.1, glow_col, C_COURT_MID, 0.36, 0.0);
        // Crisp rim + spherical gradient body + bright core
        s.disc(bx, by, BALL_R, C_BALL_RIM, 1.0);
        s.disc_grad(bx - 1.5, by - 1.5, BALL_R * 0.88, C_WHITE, glow_col, 0.96, 0.40);
        s.disc(bx - 2.0, by - 2.0, BALL_R * 0.36, C_WHITE, 0.92);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_turbo() { "TURBO" } else { "CLASSIC" };
        let mode_col = if self.is_turbo() { C_ORANGE } else { C_PLAYER_BRIGHT };

        // Top HUD bar above court (`y = 4..30`)
        s.rect(8.0, 4.0, 350.0, 24.0, 6.0, C_HUD_BG, 0.88);
        s.rect_outline(8.0, 4.0, 350.0, 24.0, 6.0, 0.85, C_HUD_BORDER, 0.85);

        // Mode pill
        s.rect(13.0, 8.0, 56.0, 16.0, 4.0, mode_col, 0.20);
        s.rect_outline(13.0, 8.0, 56.0, 16.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 41.0, 16.0, 8.5, mode_col, 1.0);

        let rally_col = if self.s.rally >= 8 { C_GOLD } else { C_WHITE };
        let rally_str = format!("RALLY {}", self.s.rally);
        let best_rally_str = format!("BEST {}", self.s.best_rally);
        let score_str = format!("PTS {}", self.score());
        s.text(&rally_str, 78.0, 16.0, 9.5, rally_col, 1.0);
        s.text(&best_rally_str, 142.0, 16.0, 9.5, C_PLAYER_BRIGHT, 0.95);
        s.text(&score_str, 206.0, 16.0, 9.5, C_GOLD, 1.0);
        s.text_r("FIRST TO 11", 349.0, 16.0, 8.0, C_MUTED, 0.95);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Serve / Game Over banner
        if self.s.over != 0 {
            let (title, border_col, txt_col) = if self.s.won != 0 {
                (format!("YOU WIN! {} - {}", self.s.player_score, self.s.cpu_score), C_GOLD, C_GOLD)
            } else {
                (format!("CPU WINS! {} - {}", self.s.player_score, self.s.cpu_score), C_CPU_BRIGHT, C_WHITE)
            };
            s.rect(108.0, 198.0, 184.0, 38.0, 8.0, C_HUD_BG, 0.92);
            s.rect_outline(108.0, 198.0, 184.0, 38.0, 8.0, 1.1, border_col, 0.95);
            s.text_c(&title, COURT_CX, 211.0, 11.0, txt_col, 1.0);
            let sub = format!("SCORE {}  ·  PRESS R TO RESTART", self.score());
            s.text_c(&sub, COURT_CX, 226.0, 7.5, C_MUTED, 0.95);
        } else if self.s.serve_pause > 0.0 {
            let pulse = 0.72 + 0.28 * (self.anim_phase * 4.5).sin().abs();
            s.rect(116.0, 238.0, 168.0, 22.0, 6.0, C_HUD_BG, 0.84);
            s.rect_outline(116.0, 238.0, 168.0, 22.0, 6.0, 0.85, C_PLAYER_BRIGHT, 0.75 * pulse);
            s.text_c("CLICK / SPACE TO SERVE", COURT_CX, 249.0, 8.5, C_WHITE, pulse);
        }

        // Bottom strip below court (`y = 287..300`)
        s.text_c("MOUSE / UP-DOWN TO MOVE  ·  SPACE SERVES  ·  R RESTART", COURT_CX, 293.5, 7.2, C_MUTED, 0.85);

        // Portrait framing for tall mobile screens
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_BORDER_GLOW, 0.45);
            s.text_c("NEAVE PONG", COURT_CX, -22.0, 14.0, C_PLAYER_BRIGHT, 0.92);
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_BORDER_GLOW, 0.45);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 84.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 84.0, 8.0, 0.9, C_HUD_BORDER, 0.82);

            let track_x = COURT_CX;
            s.line(track_x, STAGE_H + 34.0, track_x, STAGE_H + 86.0, 1.0, C_GRID, 0.85);
            let norm_y = (self.s.player_y - PADDLE_MIN_Y) / (PADDLE_MAX_Y - PADDLE_MIN_Y);
            let ind_y = STAGE_H + 36.0 + norm_y.clamp(0.0, 1.0) * 48.0;
            s.disc(track_x, ind_y, 7.0, C_PLAYER_BRIGHT, 0.78);
            s.disc(track_x, ind_y, 3.0, C_WHITE, 0.9);

            s.text_c("SLIDE VERTICALLY TO STEER", COURT_CX, STAGE_H + 27.0, 8.0, C_WHITE, 0.92);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let best_str = format!("BEST {}", self.best());
            s.text(&time_str, 28.0, STAGE_H + 92.0, 8.5, C_GOLD, 0.95);
            s.text_r(&best_str, STAGE_W - 28.0, STAGE_H + 92.0, 8.5, mode_col, 0.95);
        }
    }
}

impl Game for NeavePong {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = NeavePong {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
            ripples: [WallRipple::default(); 8],
            player_flash: 0.0,
            player_hit_y: COURT_CY,
            cpu_flash: 0.0,
            cpu_hit_y: COURT_CY,
            score_flash_you: 0.0,
            score_flash_cpu: 0.0,
            anim_phase: 0.0,
            portrait_pad: false,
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
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.ripples = [WallRipple::default(); 8];
        self.player_flash = 0.0;
        self.player_hit_y = COURT_CY;
        self.cpu_flash = 0.0;
        self.cpu_hit_y = COURT_CY;
        self.score_flash_you = 0.0;
        self.score_flash_cpu = 0.0;
        self.anim_phase = 0.0;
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
        self.anim_phase = (self.anim_phase + dt_s * 3.0) % TAU;
        self.player_flash = (self.player_flash - dt_s * 4.0).max(0.0);
        self.cpu_flash = (self.cpu_flash - dt_s * 4.0).max(0.0);
        self.score_flash_you = (self.score_flash_you - dt_s * 2.5).max(0.0);
        self.score_flash_cpu = (self.score_flash_cpu - dt_s * 2.5).max(0.0);
        for r in &mut self.ripples {
            if r.active {
                r.age_ms += dt_ms;
                if r.age_ms >= r.life_ms {
                    r.active = false;
                }
            }
        }

        if self.s.over != 0 {
            self.s.ptr_serve_pulse = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let dir_y = match ((input.held & wg::UP) != 0, (input.held & wg::DOWN) != 0) {
            (true, false) => -1.0f32,
            (false, true) => 1.0f32,
            _ => 0.0f32,
        };
        let serve_trigger = (input.pressed & wg::A) != 0 || self.s.ptr_serve_pulse != 0;
        self.s.ptr_serve_pulse = 0;

        let mut events = 0u32;
        let substeps = ((dt_ms + 15) / 16).max(1);
        let sub_ms = (dt_ms / substeps).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);

        for step_idx in 0..substeps {
            self.step_paddles(sub_f, sub_ms, dir_y);

            if self.s.serve_pause > 0.0 {
                if step_idx == 0 && serve_trigger {
                    self.launch_serve();
                    events |= wg::EV_BLIP;
                } else {
                    self.s.serve_pause = (self.s.serve_pause - sub_f).max(0.0);
                    if self.s.serve_pause <= 0.0 {
                        self.launch_serve();
                        events |= wg::EV_BLIP;
                    }
                }
            } else {
                events |= self.step_ball(sub_f);
                if self.s.over != 0 {
                    return events;
                }
            }
        }

        if self.s.serve_pause <= 0.0 && self.s.over == 0 {
            self.trail.push(self.s.ball_x, self.s.ball_y, 1.5);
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
            if self.s.over == 0 && self.s.serve_pause > 0.0 {
                self.s.ptr_serve_pulse = 1;
            }
        }

        let track_ptr = p.inside
            && self.s.over == 0
            && ((p.held & wg::M_LEFT) != 0 || Self::controls_row().hit(p.x, p.y).is_none());
        if track_ptr {
            let mapped_y = if self.portrait_pad && p.y > STAGE_H + 10.0 {
                let t = ((p.y - (STAGE_H + 24.0)) / 72.0).clamp(0.0, 1.0);
                PADDLE_MIN_Y + t * (PADDLE_MAX_Y - PADDLE_MIN_Y)
            } else {
                p.y
            };
            self.s.player_target_y = mapped_y.clamp(PADDLE_MIN_Y, PADDLE_MAX_Y);
            self.s.ptr_tracking = 1;
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        if code == ' ' as i32 && self.s.over == 0 && self.s.serve_pause > 0.0 {
            self.s.ptr_serve_pulse = 1;
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        self.portrait_pad = s.visible().3 > STAGE_H + 40.0;
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            self.draw_court_bg(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_court_scores(s);
            self.draw_ripples(s);
            self.draw_speed_lines(s);
            self.draw_paddle(s, true);
            self.draw_paddle(s, false);
            self.draw_ball(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0
            || self.fx.busy()
            || self.shake.busy()
            || self.popups.busy()
            || self.player_flash > 0.0
            || self.cpu_flash > 0.0
            || self.score_flash_you > 0.0
            || self.score_flash_cpu > 0.0
            || self.ripples.iter().any(|r| r.active)
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        h = hash(h, &[hov, u8::from(self.moving())]);
        h
    }

    fn score(&self) -> u32 {
        let rally_bonus = self.s.best_rally * 20;
        let margin_bonus = if self.s.won != 0 { self.s.player_score.saturating_sub(self.s.cpu_score) * 50 } else { 0 };
        self.s.player_score * 100 + rally_bonus + margin_bonus
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.score())
    }

    fn over(&self) -> bool {
        self.s.over != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.player_score as i32,
            1 => self.s.cpu_score as i32,
            2 => self.s.best_rally as i32,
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
            || self.s.over > 1
            || self.s.won > 1
            || self.s.ptr_tracking > 1
            || self.s.ptr_serve_pulse > 1
        {
            return false;
        }
        if self.s.serve_dir != -1 && self.s.serve_dir != 1 {
            return false;
        }
        if self.s.player_score > WIN_SCORE || self.s.cpu_score > WIN_SCORE || self.s.rally > self.s.best_rally {
            return false;
        }
        if self.s.over == 0 && (self.s.player_score >= WIN_SCORE || self.s.cpu_score >= WIN_SCORE) {
            return false;
        }
        if self.s.over != 0 && self.s.player_score < WIN_SCORE && self.s.cpu_score < WIN_SCORE {
            return false;
        }
        if self.s.won != 0 && (self.s.over == 0 || self.s.player_score < WIN_SCORE) {
            return false;
        }

        let scalars = [
            self.s.player_y,
            self.s.player_vy,
            self.s.player_target_y,
            self.s.cpu_y,
            self.s.cpu_vy,
            self.s.cpu_aim_offset,
            self.s.ball_x,
            self.s.ball_y,
            self.s.ball_vx,
            self.s.ball_vy,
            self.s.ball_spin,
            self.s.serve_pause,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(PADDLE_MIN_Y..=PADDLE_MAX_Y).contains(&self.s.player_y)
            || !(PADDLE_MIN_Y..=PADDLE_MAX_Y).contains(&self.s.player_target_y)
            || !(PADDLE_MIN_Y..=PADDLE_MAX_Y).contains(&self.s.cpu_y)
            || self.s.player_vy.abs() > 60.0
            || self.s.cpu_vy.abs() > 60.0
            || self.s.cpu_aim_offset.abs() > 100.0
            || !(-40.0..=STAGE_W + 40.0).contains(&self.s.ball_x)
            || !(COURT_TOP - 20.0..=COURT_BOT + 20.0).contains(&self.s.ball_y)
            || self.s.ball_vx.abs() > 40.0
            || self.s.ball_vy.abs() > 40.0
            || self.s.ball_spin.abs() > 2.0
            || !(0.0..=60.0).contains(&self.s.serve_pause)
        {
            return false;
        }

        self.s.ptr_tracking = 0;
        self.s.ptr_serve_pulse = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.ripples = [WallRipple::default(); 8];
        self.player_flash = 0.0;
        self.cpu_flash = 0.0;
        self.score_flash_you = 0.0;
        self.score_flash_cpu = 0.0;
        self.hover_icon = None;
        true
    }
}

wg::game!(NeavePong);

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
    fn init_and_classic_vs_turbo_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // During serve pause ball stays centered until A/SPACE or countdown finishes
        for _ in 0..8 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert!((WG_GAME.get().game.s.ball_x - COURT_CX).abs() < 1e-4);
        assert!(WG_GAME.get().game.s.serve_pause > 0.0);

        // Pressing A serves immediately and starts Classic ball motion
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.serve_pause, 0.0);
        let classic_vx = WG_GAME.get().game.s.ball_vx.abs();
        assert!(classic_vx > 3.5);

        // Turbo mode (option 1) launches noticeably faster
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let ev_turbo = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_turbo & wg::EV_BLIP as i32, 0);
        let turbo_vx = WG_GAME.get().game.s.ball_vx.abs();
        assert!(turbo_vx > classic_vx * 1.2, "turbo_vx ({turbo_vx}) should exceed classic_vx ({classic_vx})");
    }

    #[test]
    fn paddle_movement_ball_bounce_wall_ripple_and_rally_stats() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(800, 600);

        // Keyboard UP moves paddle smoothly upward
        let y0 = WG_GAME.get().game.s.player_y;
        for _ in 0..8 {
            wg_frame(wg::UP as i32, 16);
        }
        let y_up = WG_GAME.get().game.s.player_y;
        assert!(y_up < y0 - 15.0, "UP should move paddle up: {y0} -> {y_up}");

        // Pointer hover inside court tracks paddle Y directly
        wg_mouse(240, 440, 0); // plan (120, 220)
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let y_ptr = WG_GAME.get().game.s.player_y;
        assert!((y_ptr - 220.0).abs() < 2.0, "pointer hover should move paddle to ~220, got {y_ptr}");

        // Setup approaching ball toward player paddle while paddle sweeps upward for spin/velocity deflection
        {
            let g = &mut WG_GAME.get().game;
            g.s.serve_pause = 0.0;
            g.s.ball_x = PLAYER_X + PADDLE_HW + BALL_R + 6.0;
            g.s.ball_y = 175.0;
            g.s.ball_vx = -4.6;
            g.s.ball_vy = 0.4;
            g.s.player_y = 190.0;
            g.s.player_target_y = 190.0;
            g.s.ptr_tracking = 0;
        }
        let pre_speed = WG_GAME.get().game.s.ball_vx.hypot(WG_GAME.get().game.s.ball_vy);
        let mut saw_hit = false;
        for _ in 0..6 {
            let ev = wg_frame(wg::UP as i32, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                saw_hit = true;
                break;
            }
        }
        assert!(saw_hit, "player paddle must return ball and emit EV_HIT");
        let g = &WG_GAME.get().game;
        assert!(g.s.ball_vx > 0.0, "ball must bounce rightward");
        let post_speed = g.s.ball_vx.hypot(g.s.ball_vy);
        assert!(post_speed > pre_speed, "ball should speed up on hit: {pre_speed} -> {post_speed}");
        assert_eq!(wg_stat(2), 1, "longest rally stat should be 1 after first return");
        assert!(wg_score() > 0, "rally bonus should contribute to score");

        // Verify top wall bounce emits EV_BLIP and creates a wall ripple
        {
            let g = &mut WG_GAME.get().game;
            g.s.ball_x = 180.0;
            g.s.ball_y = COURT_TOP + BALL_R + 1.0;
            g.s.ball_vx = 4.0;
            g.s.ball_vy = -3.5;
        }
        let wall_ev = wg_frame(0, 16);
        assert_ne!(wall_ev & wg::EV_BLIP as i32, 0);
        assert!(WG_GAME.get().game.s.ball_vy > 0.0);
        assert!(WG_GAME.get().game.ripples.iter().any(|r| r.active));
        assert!(!WG_GAME.get().game.trail.is_empty());

        // Let ball cross to CPU and verify AI tracks & returns it cleanly (rally >= 2)
        let mut cpu_returned = false;
        for _ in 0..180 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 && WG_GAME.get().game.s.ball_vx < 0.0 {
                cpu_returned = true;
                break;
            }
        }
        assert!(cpu_returned, "CPU should track and return ball during live rally");
        assert!(wg_stat(2) >= 2, "longest rally stat should advance to >= 2");
    }

    #[test]
    fn scoring_to_11_player_win_emits_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);

        {
            let g = &mut WG_GAME.get().game;
            g.s.serve_pause = 0.0;
            g.s.player_score = 10;
            g.s.cpu_score = 6;
            g.s.best_rally = 5;
            g.s.ball_x = STAGE_W - 2.0;
            g.s.ball_y = 120.0;
            g.s.ball_vx = 9.0;
            g.s.ball_vy = 0.0;
        }

        let mut ev = 0;
        let mut gameover_hits = 0;
        let expected = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for _ in 0..8 {
            let f = wg_frame(0, 16);
            if (f & wg::EV_GAMEOVER as i32) != 0 {
                ev = f;
                gameover_hits += 1;
            }
        }
        assert_eq!(gameover_hits, 1, "winning 11th point must emit gameover once");
        assert_eq!(ev & expected, expected, "winning 11th point must emit EV_WIN | EV_GAMEOVER");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), 11);
        assert_eq!(wg_stat(1), 6);
        assert_eq!(wg_stat(2), 5);
        // Score = 11*100 + 5*20 + (11-6)*50 = 1100 + 100 + 250 = 1450
        assert_eq!(wg_score(), 1450);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0, "gameover must only emit once");
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn scoring_to_11_cpu_win_emits_lose_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(11);
        wg_resize(800, 600);

        {
            let g = &mut WG_GAME.get().game;
            g.s.serve_pause = 0.0;
            g.s.player_score = 4;
            g.s.cpu_score = 10;
            g.s.best_rally = 3;
            g.s.ball_x = 2.0;
            g.s.ball_y = 200.0;
            g.s.ball_vx = -9.0;
            g.s.ball_vy = 0.0;
        }

        let mut ev = 0;
        let mut gameover_hits = 0;
        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..8 {
            let f = wg_frame(0, 16);
            if (f & wg::EV_GAMEOVER as i32) != 0 {
                ev = f;
                gameover_hits += 1;
            }
        }
        assert_eq!(gameover_hits, 1, "CPU 11th point must emit gameover once");
        assert_eq!(ev & expected, expected, "CPU 11th point must emit EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(0), 4);
        assert_eq!(wg_stat(1), 11);
        // Score = 4*100 + 3*20 + 0 = 460
        assert_eq!(wg_score(), 460);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0, "lose gameover must only emit once");
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(99);
        wg_resize(800, 600);

        wg_frame(wg::A as i32, 16);
        {
            let g = &mut WG_GAME.get().game;
            g.s.player_score = 5;
            g.s.cpu_score = 3;
            g.s.rally = 4;
            g.s.best_rally = 7;
        }
        for _ in 0..10 {
            wg_frame(wg::DOWN as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_bx = WG_GAME.get().game.s.ball_x;
        let saved_py = WG_GAME.get().game.s.player_y;

        for _ in 0..15 {
            wg_frame(wg::UP as i32, 16);
        }
        assert_ne!(WG_GAME.get().game.s.ball_x, saved_bx);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), 5);
        assert_eq!(wg_stat(1), 3);
        assert_eq!(wg_stat(2), 7);
        assert!((WG_GAME.get().game.s.ball_x - saved_bx).abs() < 1e-5);
        assert!((WG_GAME.get().game.s.player_y - saved_py).abs() < 1e-5);

        // NaN float in valid-version save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        WG_GAME.get().game.s.ball_x = f32::NAN;
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        {
            let g = &mut WG_GAME.get().game;
            g.s.rally = 9;
            g.s.best_rally = 9;
        }
        for _ in 0..12 {
            wg_frame(wg::UP as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_serve_restart_key_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(320) >= 320);

        // Clicking inside court during serve pause immediately launches ball
        wg_mouse(400, 320, 1);
        let ev_serve = wg_frame(0, 16);
        wg_mouse(400, 320, 0);
        assert_ne!(ev_serve & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.serve_pause, 0.0);

        // Clicking top-right Restart icon (379, 17 in plan -> 758, 34 on 800x600) resets match
        {
            let g = &mut WG_GAME.get().game;
            g.s.player_score = 4;
        }
        assert!(wg_score() >= 400);
        wg_mouse(758, 34, 1);
        let ev_rst = wg_frame(0, 16);
        wg_mouse(758, 34, 0);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);

        // Key ' ' serves during serve pause, and 'r' restarts
        assert_eq!(wg_key(' ' as i32), 1);
        let ev_space = wg_frame(0, 16);
        assert_ne!(ev_space & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_key('r' as i32), 1);
        assert!(WG_GAME.get().game.s.serve_pause > 0.0);
    }
}
