//! Curveball — native `wasmgame-wg` 3D port decoded from `curveball.swf`
//! (`flash/decoded/curveball/meta.json`, stage `350x250` @ 30 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: stage `350x250` @ `30.0` fps, iconic neon-green `#3fff11`,
//!   blue `#0000ff`, red `#ff0000`, white `#ffffff`, and void `#000000` palette.
//! - `scripts/frame_44/DoAction.as`: `world.depth = 75`, `playerLives = 5`,
//!   `enemyLives = 3`, `bonusDisplay = 3000`, `hitScore = 100` (`hitDegrade = 10`),
//!   `curveBonus = 50` (`curveDegrade = 5`), `superCurveBonus = 150`
//!   (`superCurveDegrade = 15`), `accuracyBonus = 100` (`accuracyDegrade = 10`),
//!   and level progression arrays across Levels `1..=10`:
//!   - `levelSkillFactor = [17, 14, 11, 9, 7, 5, 3.5, 2.75, 2, 1]`
//!   - `levelSpeed       = [2, 2.33, 2.66, 3, 3.33, 3.66, 4, 4.33, 4.66, 6]`
//!   - `levelCurve       = [25, 22.5, 20, 17.5, 15, 12.5, 10, 10, 10, 10]`
//! - `scripts/frame_45/PlaceObject2_59_43` (`userPaddle`): front-frame paddle
//!   tracking via `(pos - target) / 1.5` per 30 fps frame and computing paddle
//!   velocity `(paddleSpeedX, paddleSpeedY)`.
//! - `scripts/frame_91/PlaceObject2_75_13` (`enemyPaddle`): back-wall (`z = 75`)
//!   AI paddle tracking ball at `1 / skillFactor` while `vz > 0`, returning to
//!   center at `1 / 15` while `vz <= 0`.
//! - `scripts/frame_92/PlaceObject2_77_11`: glowing depth-tracking green
//!   rectangle sliding along tunnel walls at `ballPosZ`.
//! - `scripts/frame_92/PlaceObject2_80_20` (`ball`): perspective `varA = 31.066017`
//!   (`atan(75 / 31.066017) = 67.5°` -> back wall `0.25x` front scale, matching
//!   `Camera3D` with `pos.z = -25`, `focal = 25`), Magnus spin acceleration from
//!   paddle velocity (`spin = -pv / curveAmount` from player, `+ev / curveAmount`
//!   from AI), air decay `curveDecay = 1.004`, wall bounce spin damping
//!   `1 / ((curveDecay - 1) * 50 + 1) = 1 / 1.2`, and accuracy zone `±7 x ±5`.
//! - `scripts/DefineSprite_80/frame_20/DoAction.as`: clearing `enemyLives`
//!   advances `level`, awards `bonusDisplay`, and resets `enemyLives = 3`.

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{circle_vs_rect, Rect, Vec2};
use wg::{bytes_of, hash, hex, mix, tween, Camera3D, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x4356_4201;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 350.0;
const STAGE_H: f32 = 250.0;

const CORRIDOR_CX: f32 = 175.0;
const CORRIDOR_CY: f32 = 134.0;
const TUNNEL_HW: f32 = 148.0;
const TUNNEL_HH: f32 = 96.0;
const TUNNEL_DEPTH: f32 = 75.0;

// Camera3D placed at z = -25 with focal = 25: scale(0) = 1.0, scale(75) = 0.25,
// matching Curveball's exact varA = 31.066017 (1/4 far-wall shrinkage).
const CAM_Z: f32 = -25.0;
const CAM_FOCAL: f32 = 25.0;
const CAM_NEAR: f32 = 0.5;

const PADDLE_HW: f32 = 34.0;
const PADDLE_HH: f32 = 24.0;
const BALL_R: f32 = 14.0;

const ACCURACY_DX: f32 = 7.0;
const ACCURACY_DY: f32 = 5.0;

const CURVE_DECAY: f32 = 1.004;
const WALL_SPIN_DAMP: f32 = (CURVE_DECAY - 1.0) * 50.0 + 1.0; // 1.2

const MAX_LEVEL: u32 = 10;
const INIT_PLAYER_LIVES: u32 = 5;
const INIT_ENEMY_LIVES: u32 = 3;

const KEY_SPEED_X: f32 = 330.0;
const KEY_SPEED_Y: f32 = 260.0;
const MAX_PADDLE_VEL: f32 = 15.0;
const MAX_SPIN: f32 = 0.58;

const HUD_RIGHT: f32 = 342.0;
const HUD_BTN_Y: f32 = 16.0;

const LEVEL_SKILL_FACTOR: [f32; 10] = [17.0, 14.0, 11.0, 9.0, 7.0, 5.0, 3.5, 2.75, 2.0, 1.0];
const LEVEL_SPEED: [f32; 10] = [2.0, 2.33, 2.66, 3.0, 3.33, 3.66, 4.0, 4.33, 4.66, 6.0];
const LEVEL_CURVE: [f32; 10] = [25.0, 22.5, 20.0, 17.5, 15.0, 12.5, 10.0, 10.0, 10.0, 10.0];

// Classic Curveball palette anchored to `flash/decoded/curveball/meta.json`
const C_VOID_TOP: u32 = hex(0x020508);
const C_VOID_BOT: u32 = hex(0x010305);
const C_GRID_BG: u32 = hex(0x0a2914);
const C_WALL_NEAR: u32 = hex(0x0a2e12);
const C_WALL_FAR: u32 = hex(0x020b04);
const C_FLOOR_NEAR: u32 = hex(0x0e3818);
const C_FLOOR_FAR: u32 = hex(0x031106);
const C_NEON_GREEN: u32 = hex(0x3fff11);
const C_NEON_DIM: u32 = hex(0x166e08);
const C_NEON_BRIGHT: u32 = hex(0xa8ff8a);
const C_PLAYER_BLUE: u32 = hex(0x0044ff);
const C_PLAYER_EDGE: u32 = hex(0x4cb8ff);
const C_PLAYER_CORE: u32 = hex(0x9be6ff);
const C_AI_RED: u32 = hex(0xff0000);
const C_AI_EDGE: u32 = hex(0xff6655);
const C_AI_CORE: u32 = hex(0xffc2b3);
const C_BALL_CORE: u32 = hex(0xeaffd8);
const C_BALL_MID: u32 = hex(0x45f522);
const C_BALL_DARK: u32 = hex(0x0d5408);
const C_CYAN: u32 = hex(0x38e8ff);
const C_GOLD: u32 = hex(0xffd166);
const C_ORANGE: u32 = hex(0xff8822);
const C_WHITE: u32 = hex(0xffffff);
const C_HUD_BG: u32 = hex(0x06100a);
const C_HUD_BORDER: u32 = hex(0x287836);

// Hit quadrant indicator constants (matching Flash userPaddle/enemyPaddle frames)
const QUAD_NONE: u8 = 0;
const QUAD_C: u8 = 1;
const QUAD_UR: u8 = 2;
const QUAD_UL: u8 = 3;
const QUAD_BR: u8 = 4;
const QUAD_BL: u8 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub over: u32,
    pub won: u32,
    pub serving: u32,
    pub started_play: u32,
    pub level: u32,
    pub player_lives: u32,
    pub enemy_lives: u32,
    pub player_hits: u32,
    pub player_misses: u32,
    pub rally: u32,
    pub best_rally: u32,
    pub hit_score: u32,
    pub curve_bonus: u32,
    pub super_curve_bonus: u32,
    pub accuracy_bonus: u32,
    pub bonus_display: u32,
    pub bonus_tick: f32,
    pub last_curve_pts: u32,
    pub curve_bonus_total: u32,
    pub ball_x: f32,
    pub ball_y: f32,
    pub ball_z: f32,
    pub ball_vx: f32,
    pub ball_vy: f32,
    pub ball_vz: f32,
    pub spin_x: f32,
    pub spin_y: f32,
    pub paddle_x: f32,
    pub paddle_y: f32,
    pub paddle_tx: f32,
    pub paddle_ty: f32,
    pub paddle_vx: f32,
    pub paddle_vy: f32,
    pub ai_x: f32,
    pub ai_y: f32,
    pub ai_vx: f32,
    pub ai_vy: f32,
    pub cam: Camera3D,
    pub ptr_active: u32,
    pub ptr_serve_pulse: u32,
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
            elapsed_ms: 0,
            gameover_emitted: 0,
            over: 0,
            won: 0,
            serving: 1,
            started_play: 0,
            level: 1,
            player_lives: INIT_PLAYER_LIVES,
            enemy_lives: INIT_ENEMY_LIVES,
            player_hits: 0,
            player_misses: 0,
            rally: 0,
            best_rally: 0,
            hit_score: 100,
            curve_bonus: 50,
            super_curve_bonus: 150,
            accuracy_bonus: 100,
            bonus_display: 3000,
            bonus_tick: 10.0,
            last_curve_pts: 0,
            curve_bonus_total: 0,
            ball_x: 0.0,
            ball_y: 0.0,
            ball_z: 0.0,
            ball_vx: 0.0,
            ball_vy: 0.0,
            ball_vz: 0.0,
            spin_x: 0.0,
            spin_y: 0.0,
            paddle_x: 0.0,
            paddle_y: 0.0,
            paddle_tx: 0.0,
            paddle_ty: 0.0,
            paddle_vx: 0.0,
            paddle_vy: 0.0,
            ai_x: 0.0,
            ai_y: 0.0,
            ai_vx: 0.0,
            ai_vy: 0.0,
            cam: Camera3D::new([0.0, 0.0, CAM_Z], CAM_FOCAL, CAM_NEAR),
            ptr_active: 0,
            ptr_serve_pulse: 0,
        }
    }
}

pub struct Curveball {
    s: Save,
    fx: Particles<96>,
    popups: Popups<8>,
    shake: Shake,
    trail: Trail<28>,
    anim_phase: f32,
    player_flash: f32,
    player_quad: u8,
    ai_flash: f32,
    ai_quad: u8,
    wall_flash: f32,
    wall_flash_side: u8, // 1=L, 2=R, 3=T, 4=B
    hover_icon: Option<Icon>,
}

impl Default for Curveball {
    fn default() -> Self {
        Self::new()
    }
}

impl Curveball {
    #[inline]
    fn is_pro(&self) -> bool {
        self.s.opt[0] == 1
    }

    #[inline]
    fn level_idx(&self) -> usize {
        (self.s.level.saturating_sub(1) as usize).min(9)
    }

    #[inline]
    fn level_speed(&self) -> f32 {
        let base = LEVEL_SPEED[self.level_idx()];
        if self.is_pro() {
            base * 1.30
        } else {
            base
        }
    }

    #[inline]
    fn level_skill_factor(&self) -> f32 {
        let base = LEVEL_SKILL_FACTOR[self.level_idx()];
        if self.is_pro() {
            (base * 0.72).max(1.0)
        } else {
            base
        }
    }

    #[inline]
    fn level_curve_amount(&self) -> f32 {
        let base = LEVEL_CURVE[self.level_idx()];
        if self.is_pro() {
            base * 0.72
        } else {
            base
        }
    }

    #[inline]
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    #[inline]
    fn proj(&self, x: f32, y: f32, z: f32) -> Option<(f32, f32, f32)> {
        self.s.cam.project(x, y, z, CORRIDOR_CX, CORRIDOR_CY)
    }

    fn reset_level_bonuses(&mut self) {
        self.s.hit_score = 100;
        self.s.curve_bonus = 50;
        self.s.super_curve_bonus = 150;
        self.s.accuracy_bonus = 100;
        self.s.bonus_display = 3000;
        self.s.bonus_tick = 10.0;
    }

    fn reset_rally_bonuses(&mut self) {
        self.s.hit_score = 100;
        self.s.curve_bonus = 50;
        self.s.super_curve_bonus = 150;
        self.s.accuracy_bonus = 100;
    }

    fn classify_quadrant(bx: f32, by: f32, px: f32, py: f32) -> u8 {
        if bx > px + ACCURACY_DX {
            if by < py {
                QUAD_UR
            } else {
                QUAD_BR
            }
        } else if bx < px - ACCURACY_DX {
            if by < py {
                QUAD_UL
            } else {
                QUAD_BL
            }
        } else if (by - py).abs() <= ACCURACY_DY {
            QUAD_C
        } else if by < py {
            if bx >= px {
                QUAD_UR
            } else {
                QUAD_UL
            }
        } else if bx >= px {
            QUAD_BR
        } else {
            QUAD_BL
        }
    }

    fn apply_player_spin_and_bonuses(&mut self, is_serve: bool) {
        let curve_amount = self.level_curve_amount();
        let mut sx = (-self.s.paddle_vx) / curve_amount;
        let mut sy = (-self.s.paddle_vy) / curve_amount;

        if is_serve {
            if sx.abs() < 0.01 {
                sx = if self.s.paddle_x < 0.0 { 0.01 } else { -0.01 };
            }
            if sy.abs() < 0.01 {
                sy = if self.s.paddle_y > 0.0 { -0.01 } else { 0.01 };
            }
        }

        self.s.spin_x = sx.clamp(-MAX_SPIN, MAX_SPIN);
        self.s.spin_y = sy.clamp(-MAX_SPIN, MAX_SPIN);

        let quad = Self::classify_quadrant(self.s.ball_x, self.s.ball_y, self.s.paddle_x, self.s.paddle_y);
        self.player_quad = quad;
        self.player_flash = 1.0;

        let mut popup_x = (CORRIDOR_CX + self.s.ball_x).clamp(64.0, STAGE_W - 64.0);
        let mut popup_y = (CORRIDOR_CY + self.s.ball_y - 18.0).clamp(44.0, STAGE_H - 34.0);

        if quad == QUAD_C && self.s.accuracy_bonus > 0 {
            let pts = self.s.accuracy_bonus;
            self.s.score = self.s.score.saturating_add(pts);
            self.s.accuracy_bonus = self.s.accuracy_bonus.saturating_sub(10);
            self.popups.push("ACCURACY!", popup_x, popup_y, 10.5, C_PLAYER_CORE, 700);
            popup_y = (popup_y - 14.0).max(40.0);
        }

        if self.s.spin_x.abs() > 0.1 && self.s.spin_y.abs() > 0.1 {
            let pts = self.s.super_curve_bonus;
            self.s.score = self.s.score.saturating_add(pts);
            self.s.last_curve_pts = pts;
            self.s.curve_bonus_total = self.s.curve_bonus_total.saturating_add(pts);
            self.s.super_curve_bonus = self.s.super_curve_bonus.saturating_sub(15);
            self.popups.push("SUPER CURVE!", popup_x, popup_y, 12.0, C_GOLD, 900);
            if let Some((bx, by, _)) = self.proj(self.s.ball_x, self.s.ball_y, self.s.ball_z) {
                self.fx.burst(&mut self.s.rng, bx, by, 18, 120.0, 3.6, 460, C_GOLD, 0.0);
                self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_CYAN, 0.9, 320, true);
            }
        } else if self.s.spin_x.abs() > 0.05 || self.s.spin_y.abs() > 0.05 {
            let pts = self.s.curve_bonus;
            self.s.score = self.s.score.saturating_add(pts);
            self.s.last_curve_pts = pts;
            self.s.curve_bonus_total = self.s.curve_bonus_total.saturating_add(pts);
            self.s.curve_bonus = self.s.curve_bonus.saturating_sub(5);
            popup_x = popup_x.clamp(56.0, STAGE_W - 56.0);
            self.popups.push("CURVE!", popup_x, popup_y, 11.5, C_CYAN, 800);
            if let Some((bx, by, _)) = self.proj(self.s.ball_x, self.s.ball_y, self.s.ball_z) {
                self.fx.burst(&mut self.s.rng, bx, by, 12, 95.0, 3.0, 380, C_CYAN, 0.0);
            }
        } else {
            self.s.last_curve_pts = 0;
        }

        if let Some((bx, by, _)) = self.proj(self.s.ball_x, self.s.ball_y, self.s.ball_z) {
            self.fx.burst(&mut self.s.rng, bx, by, 10, 85.0, 2.6, 320, C_PLAYER_EDGE, 0.0);
            self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 3.0, 22.0, C_PLAYER_CORE, 0.8, 240, true);
        }

        self.s.best = self.s.best.max(self.s.score);
    }

    fn serve_ball(&mut self) {
        self.s.serving = 0;
        self.s.started_play = 1;
        self.s.ball_x = 0.0;
        self.s.ball_y = 0.0;
        self.s.ball_z = 0.0;
        self.s.ball_vx = 0.0;
        self.s.ball_vy = 0.0;
        self.s.ball_vz = self.level_speed();
        self.trail.reset();

        let paddle_rect = Rect::from_center(self.s.paddle_x, self.s.paddle_y, PADDLE_HW * 2.0, PADDLE_HH * 2.0);
        if circle_vs_rect(Vec2::ZERO, BALL_R, paddle_rect).is_some() {
            self.apply_player_spin_and_bonuses(true);
        } else {
            // Serve launched via SPACE / A / tap while paddle was off-center:
            // impart subtle RNG angle/spin so rally begins cleanly from center.
            let sx = if self.s.rng.float() < 0.5 { 0.015 } else { -0.015 };
            let sy = if self.s.rng.float() < 0.5 { 0.012 } else { -0.012 };
            self.s.spin_x = sx;
            self.s.spin_y = sy;
            self.s.last_curve_pts = 0;
            if let Some((bx, by, _)) = self.proj(0.0, 0.0, 0.0) {
                self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 3.0, 20.0, C_NEON_GREEN, 0.8, 240, true);
            }
        }
    }

    fn step_paddles(&mut self, f: f32, steer_x: f32, steer_y: f32, dt_ms: i32) {
        let max_px = TUNNEL_HW - PADDLE_HW;
        let max_py = TUNNEL_HH - PADDLE_HH;
        let dt_s = (f / FLASH_FPS).max(0.0);

        if steer_x != 0.0 || steer_y != 0.0 {
            self.s.paddle_tx = (self.s.paddle_tx + steer_x * KEY_SPEED_X * dt_s).clamp(-max_px, max_px);
            self.s.paddle_ty = (self.s.paddle_ty + steer_y * KEY_SPEED_Y * dt_s).clamp(-max_py, max_py);
        }

        // Flash `userPaddle`: pos -= (pos - target) / 1.5 per 30 fps frame
        let track_k = 1.0 - (1.0f32 / 3.0).powf(f);
        let new_px = (self.s.paddle_x + (self.s.paddle_tx - self.s.paddle_x) * track_k).clamp(-max_px, max_px);
        let new_py = (self.s.paddle_y + (self.s.paddle_ty - self.s.paddle_y) * track_k).clamp(-max_py, max_py);

        let inv_f = if f > 1e-4 { 1.0 / f } else { 1.0 };
        let inst_vx = ((new_px - self.s.paddle_x) * inv_f).clamp(-MAX_PADDLE_VEL, MAX_PADDLE_VEL);
        let inst_vy = ((new_py - self.s.paddle_y) * inv_f).clamp(-MAX_PADDLE_VEL, MAX_PADDLE_VEL);

        self.s.paddle_x = new_px;
        self.s.paddle_y = new_py;
        self.s.paddle_vx = tween::damp(self.s.paddle_vx, inst_vx, 26.0, dt_ms.max(1));
        self.s.paddle_vy = tween::damp(self.s.paddle_vy, inst_vy, 26.0, dt_ms.max(1));

        // Flash `enemyPaddle`: track ball when `vz > 0`, recenter at `1/15` otherwise
        let (tar_x, tar_y, ai_k) = if self.s.serving == 0 && self.s.ball_vz > 0.0 {
            let skill = self.level_skill_factor();
            // Slight velocity anticipation on later levels / Pro mode (still fooled by Magnus curve)
            let level_t = (self.s.level.saturating_sub(1) as f32) / 9.0;
            let lead = (level_t * 2.2 + if self.is_pro() { 1.1 } else { 0.0 })
                * ((TUNNEL_DEPTH - self.s.ball_z) / TUNNEL_DEPTH).clamp(0.0, 1.0);
            let tx = (self.s.ball_x + self.s.ball_vx * lead).clamp(-max_px, max_px);
            let ty = (self.s.ball_y + self.s.ball_vy * lead).clamp(-max_py, max_py);
            let k = if skill <= 1.02 { 1.0 - 0.14f32.powf(f) } else { 1.0 - (1.0 - 1.0 / skill).powf(f) };
            (tx, ty, k)
        } else {
            let k = 1.0 - (1.0 - 1.0 / 15.0f32).powf(f);
            (0.0, 0.0, k)
        };

        let new_ax = (self.s.ai_x + (tar_x - self.s.ai_x) * ai_k).clamp(-max_px, max_px);
        let new_ay = (self.s.ai_y + (tar_y - self.s.ai_y) * ai_k).clamp(-max_py, max_py);
        self.s.ai_vx = ((new_ax - self.s.ai_x) * inv_f).clamp(-MAX_PADDLE_VEL, MAX_PADDLE_VEL);
        self.s.ai_vy = ((new_ay - self.s.ai_y) * inv_f).clamp(-MAX_PADDLE_VEL, MAX_PADDLE_VEL);
        self.s.ai_x = new_ax;
        self.s.ai_y = new_ay;
    }

    fn emit_wall_bounce_fx(&mut self, wx: f32, wy: f32, wz: f32, side: u8) {
        self.wall_flash = 1.0;
        self.wall_flash_side = side;
        if let Some((sx, sy, sc)) = self.proj(wx, wy, wz) {
            let r = (14.0 * sc).max(4.0);
            self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 2.0, r, C_NEON_GREEN, 0.9, 260, true);
            self.fx.burst(
                &mut self.s.rng,
                sx,
                sy,
                8,
                65.0 * sc.max(0.45),
                (2.5 * sc).max(1.2),
                280,
                C_NEON_BRIGHT,
                0.0,
            );
        }
    }

    fn step_ball(&mut self, f: f32) -> u32 {
        if self.s.serving != 0 || self.s.over != 0 {
            return 0;
        }

        let mut events = 0u32;

        // Leapfrog / midpoint spin acceleration for framerate-invariant Magnus arcs
        self.s.ball_vx = (self.s.ball_vx + self.s.spin_x * f * 0.5).clamp(-18.0, 18.0);
        self.s.ball_vy = (self.s.ball_vy + self.s.spin_y * f * 0.5).clamp(-14.0, 14.0);

        let prev_x = self.s.ball_x;
        let prev_y = self.s.ball_y;
        let prev_z = self.s.ball_z;

        self.s.ball_x += self.s.ball_vx * f;
        self.s.ball_y += self.s.ball_vy * f;
        self.s.ball_z += self.s.ball_vz * f;

        self.s.ball_vx = (self.s.ball_vx + self.s.spin_x * f * 0.5).clamp(-18.0, 18.0);
        self.s.ball_vy = (self.s.ball_vy + self.s.spin_y * f * 0.5).clamp(-14.0, 14.0);

        let decay = (1.0f32 / CURVE_DECAY).powf(f);
        self.s.spin_x *= decay;
        self.s.spin_y *= decay;

        // Level bonus timer ticks down during active flight (Flash `world.bonus` every 10 frames: -25)
        if self.s.ball_vz != 0.0 && self.s.bonus_display > 0 {
            self.s.bonus_tick -= f;
            while self.s.bonus_tick < 0.0 && self.s.bonus_display > 0 {
                self.s.bonus_tick += 10.0;
                self.s.bonus_display = self.s.bonus_display.saturating_sub(25);
            }
        }

        // Corridor wall bounces
        let lim_x = TUNNEL_HW - BALL_R;
        let lim_y = TUNNEL_HH - BALL_R;
        if self.s.ball_x < -lim_x {
            self.s.ball_x = -lim_x + (-lim_x - self.s.ball_x).min(lim_x);
            self.s.ball_vx = self.s.ball_vx.abs();
            self.s.spin_x /= WALL_SPIN_DAMP;
            let bz = self.s.ball_z.clamp(0.0, TUNNEL_DEPTH);
            let by = self.s.ball_y.clamp(-lim_y, lim_y);
            self.emit_wall_bounce_fx(-TUNNEL_HW, by, bz, 1);
            events |= wg::EV_BLIP;
        } else if self.s.ball_x > lim_x {
            self.s.ball_x = lim_x - (self.s.ball_x - lim_x).min(lim_x);
            self.s.ball_vx = -self.s.ball_vx.abs();
            self.s.spin_x /= WALL_SPIN_DAMP;
            let bz = self.s.ball_z.clamp(0.0, TUNNEL_DEPTH);
            let by = self.s.ball_y.clamp(-lim_y, lim_y);
            self.emit_wall_bounce_fx(TUNNEL_HW, by, bz, 2);
            events |= wg::EV_BLIP;
        }

        if self.s.ball_y < -lim_y {
            self.s.ball_y = -lim_y + (-lim_y - self.s.ball_y).min(lim_y);
            self.s.ball_vy = self.s.ball_vy.abs();
            self.s.spin_y /= WALL_SPIN_DAMP;
            let bz = self.s.ball_z.clamp(0.0, TUNNEL_DEPTH);
            let bx = self.s.ball_x.clamp(-lim_x, lim_x);
            self.emit_wall_bounce_fx(bx, -TUNNEL_HH, bz, 3);
            events |= wg::EV_BLIP;
        } else if self.s.ball_y > lim_y {
            self.s.ball_y = lim_y - (self.s.ball_y - lim_y).min(lim_y);
            self.s.ball_vy = -self.s.ball_vy.abs();
            self.s.spin_y /= WALL_SPIN_DAMP;
            let bz = self.s.ball_z.clamp(0.0, TUNNEL_DEPTH);
            let bx = self.s.ball_x.clamp(-lim_x, lim_x);
            self.emit_wall_bounce_fx(bx, TUNNEL_HH, bz, 4);
            events |= wg::EV_BLIP;
        }

        // Far wall (z = TUNNEL_DEPTH): AI paddle check
        if self.s.ball_z >= TUNNEL_DEPTH && self.s.ball_vz > 0.0 {
            let dz = self.s.ball_z - prev_z;
            let t = if dz.abs() > 1e-5 { ((TUNNEL_DEPTH - prev_z) / dz).clamp(0.0, 1.0) } else { 1.0 };
            let hit_x = (prev_x + (self.s.ball_x - prev_x) * t).clamp(-lim_x, lim_x);
            let hit_y = (prev_y + (self.s.ball_y - prev_y) * t).clamp(-lim_y, lim_y);

            let ai_rect = Rect::from_center(self.s.ai_x, self.s.ai_y, PADDLE_HW * 2.0, PADDLE_HH * 2.0);
            if circle_vs_rect(Vec2::new(hit_x, hit_y), BALL_R, ai_rect).is_some() {
                self.s.ball_x = hit_x;
                self.s.ball_y = hit_y;
                self.s.ball_z = TUNNEL_DEPTH;
                self.s.ball_vz = -self.level_speed();

                let curve_amount = self.level_curve_amount();
                self.s.spin_x = (self.s.ai_vx / curve_amount).clamp(-MAX_SPIN, MAX_SPIN);
                self.s.spin_y = (self.s.ai_vy / curve_amount).clamp(-MAX_SPIN, MAX_SPIN);
                if self.s.spin_x.abs() < 0.015 {
                    self.s.spin_x = (hit_x - self.s.ai_x) * 0.0012;
                }
                if self.s.spin_y.abs() < 0.015 {
                    self.s.spin_y = (hit_y - self.s.ai_y) * 0.0012;
                }
                self.ai_quad = Self::classify_quadrant(hit_x, hit_y, self.s.ai_x, self.s.ai_y);
                self.ai_flash = 1.0;
                self.trail.reset();

                if let Some((sx, sy, _)) = self.proj(hit_x, hit_y, TUNNEL_DEPTH) {
                    self.fx.burst(&mut self.s.rng, sx, sy, 10, 55.0, 2.2, 300, C_AI_EDGE, 0.0);
                    self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 2.0, 14.0, C_AI_RED, 0.85, 220, true);
                }
                events |= wg::EV_HIT;
            } else {
                // Player scored a point against AI!
                self.s.enemy_lives = self.s.enemy_lives.saturating_sub(1);
                self.s.rally = 0;
                self.reset_rally_bonuses();
                let point_pts = if self.is_pro() { 350 } else { 250 };
                self.s.score = self.s.score.saturating_add(point_pts);
                self.s.best = self.s.best.max(self.s.score);

                self.s.ball_x = 0.0;
                self.s.ball_y = 0.0;
                self.s.ball_z = 0.0;
                self.s.ball_vx = 0.0;
                self.s.ball_vy = 0.0;
                self.s.ball_vz = 0.0;
                self.s.spin_x = 0.0;
                self.s.spin_y = 0.0;
                self.s.serving = 1;
                self.trail.reset();
                self.shake.trigger(4.5, 240);

                if let Some((sx, sy, _)) = self.proj(hit_x, hit_y, TUNNEL_DEPTH) {
                    self.fx.burst(&mut self.s.rng, sx, sy, 22, 110.0, 3.2, 480, C_NEON_GREEN, 0.0);
                    self.fx.burst(&mut self.s.rng, sx, sy, 14, 80.0, 2.5, 420, C_GOLD, 0.0);
                    self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 3.0, 28.0, C_WHITE, 0.9, 320, true);
                }

                if self.s.enemy_lives == 0 {
                    // Level cleared!
                    let level_bonus = self.s.bonus_display;
                    self.s.score = self.s.score.saturating_add(level_bonus);
                    if self.s.level >= MAX_LEVEL {
                        let life_bonus = self.s.player_lives * 500;
                        self.s.score = self.s.score.saturating_add(life_bonus);
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.serving = 0;
                        self.s.over = 1;
                        self.s.won = 1;
                        self.s.gameover_emitted = 1;
                        self.popups.push("CHAMPION!", CORRIDOR_CX, CORRIDOR_CY - 12.0, 15.0, C_GOLD, 1200);
                        return events | wg::EV_WIN | wg::EV_GAMEOVER;
                    } else {
                        self.s.level += 1;
                        self.s.enemy_lives = INIT_ENEMY_LIVES;
                        if self.s.player_lives < INIT_PLAYER_LIVES {
                            self.s.player_lives += 1;
                        }
                        self.reset_level_bonuses();
                        self.s.best = self.s.best.max(self.s.score);
                        let lbl = format!("LEVEL {}!", self.s.level);
                        self.popups.push(&lbl, CORRIDOR_CX, CORRIDOR_CY - 14.0, 14.0, C_NEON_GREEN, 1000);
                        return events | wg::EV_LEVEL;
                    }
                } else {
                    self.popups.push("POINT!", CORRIDOR_CX, CORRIDOR_CY - 14.0, 13.0, C_NEON_GREEN, 800);
                    events |= wg::EV_HIT;
                }
            }
        }
        // Front wall (z = 0): Player paddle check
        else if self.s.ball_z <= 0.0 && self.s.ball_vz < 0.0 {
            let dz = prev_z - self.s.ball_z;
            let t = if dz.abs() > 1e-5 { (prev_z / dz).clamp(0.0, 1.0) } else { 1.0 };
            let hit_x = (prev_x + (self.s.ball_x - prev_x) * t).clamp(-lim_x, lim_x);
            let hit_y = (prev_y + (self.s.ball_y - prev_y) * t).clamp(-lim_y, lim_y);

            let player_rect = Rect::from_center(self.s.paddle_x, self.s.paddle_y, PADDLE_HW * 2.0, PADDLE_HH * 2.0);
            if circle_vs_rect(Vec2::new(hit_x, hit_y), BALL_R, player_rect).is_some() {
                self.s.ball_x = hit_x;
                self.s.ball_y = hit_y;
                self.s.ball_z = 0.0;
                self.s.ball_vz = self.level_speed();

                // Slight edge bevel deflection outside the center accuracy zone
                let dx_off = hit_x - self.s.paddle_x;
                let dy_off = hit_y - self.s.paddle_y;
                if dx_off.abs() > ACCURACY_DX || dy_off.abs() > ACCURACY_DY {
                    self.s.ball_vx = (self.s.ball_vx + dx_off * 0.025).clamp(-18.0, 18.0);
                    self.s.ball_vy = (self.s.ball_vy + dy_off * 0.025).clamp(-14.0, 14.0);
                }

                self.s.player_hits = self.s.player_hits.saturating_add(1);
                self.s.rally = self.s.rally.saturating_add(1);
                self.s.best_rally = self.s.best_rally.max(self.s.rally);

                let hit_pts = self.s.hit_score;
                self.s.score = self.s.score.saturating_add(hit_pts);
                self.s.hit_score = self.s.hit_score.saturating_sub(10);

                self.apply_player_spin_and_bonuses(false);
                self.trail.reset();
                events |= wg::EV_HIT;
            } else {
                // Player missed the ball
                self.s.player_misses = self.s.player_misses.saturating_add(1);
                self.s.player_lives = self.s.player_lives.saturating_sub(1);
                self.s.rally = 0;
                self.reset_rally_bonuses();

                self.s.ball_x = 0.0;
                self.s.ball_y = 0.0;
                self.s.ball_z = 0.0;
                self.s.ball_vx = 0.0;
                self.s.ball_vy = 0.0;
                self.s.ball_vz = 0.0;
                self.s.spin_x = 0.0;
                self.s.spin_y = 0.0;
                self.trail.reset();
                self.shake.trigger(6.5, 360);

                if let Some((sx, sy, _)) = self.proj(hit_x, hit_y, 0.0) {
                    self.fx.burst(&mut self.s.rng, sx, sy, 20, 140.0, 3.8, 480, C_AI_RED, 0.0);
                    self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 4.0, 36.0, C_ORANGE, 0.9, 320, true);
                }

                if self.s.player_lives == 0 {
                    self.s.serving = 0;
                    self.s.over = 1;
                    self.s.won = 0;
                    self.s.best = self.s.best.max(self.s.score);
                    self.s.gameover_emitted = 1;
                    self.popups.push("GAME OVER!", CORRIDOR_CX, CORRIDOR_CY - 12.0, 14.0, C_AI_EDGE, 1000);
                    return events | wg::EV_GAMEOVER | wg::EV_LOSE;
                } else {
                    self.s.serving = 1;
                    self.popups.push("MISS!", CORRIDOR_CX, CORRIDOR_CY - 14.0, 13.0, C_AI_EDGE, 750);
                    events |= wg::EV_LOSE;
                }
            }
        }

        events
    }

    fn draw_seg3d(&self, s: &mut Screen, a: [f32; 3], b: [f32; 3], r: f32, c: u32, alpha: f32) {
        if let Some((pa, pb)) = self.s.cam.project_seg(a, b, CORRIDOR_CX, CORRIDOR_CY) {
            s.line(pa.0, pa.1, pb.0, pb.1, r, c, alpha);
        }
    }

    fn draw_quad3d(&self, s: &mut Screen, pts: [[f32; 3]; 4], c: u32, alpha: f32) {
        let Some((p0x, p0y, _)) = self.proj(pts[0][0], pts[0][1], pts[0][2]) else { return };
        let Some((p1x, p1y, _)) = self.proj(pts[1][0], pts[1][1], pts[1][2]) else { return };
        let Some((p2x, p2y, _)) = self.proj(pts[2][0], pts[2][1], pts[2][2]) else { return };
        let Some((p3x, p3y, _)) = self.proj(pts[3][0], pts[3][1], pts[3][2]) else { return };
        s.quad((p0x, p0y), (p1x, p1y), (p2x, p2y), (p3x, p3y), c, alpha);
    }

    fn draw_corridor_bg(&self, s: &mut Screen) {
        let hw = TUNNEL_HW;
        let hh = TUNNEL_HH;
        let segs = 6usize;

        // Shaded 3D tunnel wall panels via Screen::quad (cached in Screen::background)
        for i in 0..segs {
            let t0 = i as f32 / segs as f32;
            let t1 = (i + 1) as f32 / segs as f32;
            let za = t0 * TUNNEL_DEPTH;
            let zb = t1 * TUNNEL_DEPTH;
            let tm = 0.5 * (t0 + t1);
            let wall_col = mix(C_WALL_FAR, C_WALL_NEAR, tm);
            let floor_col = mix(C_FLOOR_FAR, C_FLOOR_NEAR, tm);
            let ceil_col = mix(C_VOID_BOT, C_WALL_NEAR, tm * 0.55);

            // Ceiling
            self.draw_quad3d(s, [[-hw, -hh, za], [hw, -hh, za], [hw, -hh, zb], [-hw, -hh, zb]], ceil_col, 0.85);
            // Floor
            self.draw_quad3d(s, [[-hw, hh, za], [hw, hh, za], [hw, hh, zb], [-hw, hh, zb]], floor_col, 0.90);
            // Left wall
            self.draw_quad3d(s, [[-hw, -hh, za], [-hw, hh, za], [-hw, hh, zb], [-hw, -hh, zb]], wall_col, 0.85);
            // Right wall
            self.draw_quad3d(s, [[hw, -hh, za], [hw, hh, za], [hw, hh, zb], [hw, -hh, zb]], wall_col, 0.85);
        }

        // Far back wall panel & crosshair lines (z = TUNNEL_DEPTH)
        self.draw_quad3d(
            s,
            [[-hw, -hh, TUNNEL_DEPTH], [hw, -hh, TUNNEL_DEPTH], [hw, hh, TUNNEL_DEPTH], [-hw, hh, TUNNEL_DEPTH]],
            hex(0x030c05),
            0.92,
        );
        self.draw_seg3d(s, [-hw, 0.0, TUNNEL_DEPTH], [hw, 0.0, TUNNEL_DEPTH], 0.45, C_NEON_DIM, 0.55);
        self.draw_seg3d(s, [0.0, -hh, TUNNEL_DEPTH], [0.0, hh, TUNNEL_DEPTH], 0.45, C_NEON_DIM, 0.55);

        // Longitudinal corner lines
        for &(cx, cy) in &[(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)] {
            self.draw_seg3d(s, [cx, cy, 0.0], [cx, cy, TUNNEL_DEPTH], 1.5, C_NEON_GREEN, 0.20);
            self.draw_seg3d(s, [cx, cy, 0.0], [cx, cy, TUNNEL_DEPTH], 0.72, C_NEON_GREEN, 0.88);
        }

        // Concentric depth tunnel ribs
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let z = t * TUNNEL_DEPTH;
            let col = mix(C_NEON_DIM, C_NEON_GREEN, t * 0.75);
            let r = if i == 0 { 1.15 } else { 0.65 - 0.18 * t };
            let a = if i == 0 { 0.96 } else { 0.78 - 0.28 * t };
            self.draw_seg3d(s, [-hw, -hh, z], [hw, -hh, z], r, col, a);
            self.draw_seg3d(s, [hw, -hh, z], [hw, hh, z], r, col, a);
            self.draw_seg3d(s, [hw, hh, z], [-hw, hh, z], r, col, a);
            self.draw_seg3d(s, [-hw, hh, z], [-hw, -hh, z], r, col, a);
        }
    }

    fn draw_corridor_dynamic(&self, s: &mut Screen) {
        let hw = TUNNEL_HW;
        let hh = TUNNEL_HH;

        // Wall impact flash strip when ball bounces off a corridor side
        if self.wall_flash > 0.02 {
            let wa = self.wall_flash * 0.35;
            let d = TUNNEL_DEPTH;
            let quad = match self.wall_flash_side {
                1 => [[-hw, -hh, 0.0], [-hw, hh, 0.0], [-hw, hh, d], [-hw, -hh, d]],
                2 => [[hw, -hh, 0.0], [hw, hh, 0.0], [hw, hh, d], [hw, -hh, d]],
                3 => [[-hw, -hh, 0.0], [hw, -hh, 0.0], [hw, -hh, d], [-hw, -hh, d]],
                _ => [[-hw, hh, 0.0], [hw, hh, 0.0], [hw, hh, d], [-hw, hh, d]],
            };
            self.draw_quad3d(s, quad, C_NEON_GREEN, wa);
        }

        // Glowing depth-tracking green highlight rectangle sliding at ball's exact z!
        let bz = self.s.ball_z.clamp(0.0, TUNNEL_DEPTH);
        let za = (bz - 1.6).max(0.0);
        let zb = (bz + 1.6).min(TUNNEL_DEPTH);
        let band_a = 0.16 + 0.06 * (self.anim_phase * 2.0).sin().abs();
        self.draw_quad3d(s, [[-hw, -hh, za], [hw, -hh, za], [hw, -hh, zb], [-hw, -hh, zb]], C_NEON_GREEN, band_a);
        self.draw_quad3d(s, [[-hw, hh, za], [hw, hh, za], [hw, hh, zb], [-hw, hh, zb]], C_NEON_GREEN, band_a);
        self.draw_quad3d(s, [[-hw, -hh, za], [-hw, hh, za], [-hw, hh, zb], [-hw, -hh, zb]], C_NEON_GREEN, band_a);
        self.draw_quad3d(s, [[hw, -hh, za], [hw, hh, za], [hw, hh, zb], [hw, -hh, zb]], C_NEON_GREEN, band_a);

        // Bright outer halo + crisp inner neon tracking frame at exact `bz`
        let frame_r = 1.65 - 0.45 * (bz / TUNNEL_DEPTH);
        let core_r = 0.95 - 0.25 * (bz / TUNNEL_DEPTH);
        for &(ax, ay, bx, by) in &[(-hw, -hh, hw, -hh), (hw, -hh, hw, hh), (hw, hh, -hw, hh), (-hw, hh, -hw, -hh)] {
            self.draw_seg3d(s, [ax, ay, bz], [bx, by, bz], frame_r, C_NEON_GREEN, 0.36);
            self.draw_seg3d(s, [ax, ay, bz], [bx, by, bz], core_r, C_NEON_BRIGHT, 0.96);
        }
    }

    fn draw_box_outline(s: &mut Screen, pts: [(f32, f32); 4], r: f32, c: u32, alpha: f32) {
        s.line(pts[0].0, pts[0].1, pts[1].0, pts[1].1, r, c, alpha);
        s.line(pts[1].0, pts[1].1, pts[2].0, pts[2].1, r, c, alpha);
        s.line(pts[2].0, pts[2].1, pts[3].0, pts[3].1, r, c, alpha);
        s.line(pts[3].0, pts[3].1, pts[0].0, pts[0].1, r, c, alpha);
    }

    fn draw_paddle(&self, s: &mut Screen, px: f32, py: f32, z: f32, is_player: bool) {
        let Some((c0x, c0y, sc)) = self.proj(px - PADDLE_HW, py - PADDLE_HH, z) else { return };
        let Some((c1x, c1y, _)) = self.proj(px + PADDLE_HW, py - PADDLE_HH, z) else { return };
        let Some((c2x, c2y, _)) = self.proj(px + PADDLE_HW, py + PADDLE_HH, z) else { return };
        let Some((c3x, c3y, _)) = self.proj(px - PADDLE_HW, py + PADDLE_HH, z) else { return };
        let Some((cx, cy, _)) = self.proj(px, py, z) else { return };

        let (flash, quad_hit, base_fill, edge_col, core_col) = if is_player {
            (self.player_flash, self.player_quad, C_PLAYER_BLUE, C_PLAYER_EDGE, C_PLAYER_CORE)
        } else {
            (self.ai_flash, self.ai_quad, C_AI_RED, C_AI_EDGE, C_AI_CORE)
        };

        let fill_col = if flash > 0.01 { mix(core_col, base_fill, flash * 0.55) } else { base_fill };
        let border_col = if flash > 0.01 { mix(C_WHITE, edge_col, flash * 0.65) } else { edge_col };

        // Translucent shaded energy paddle (alpha = 0.45) via Screen::quad
        s.quad((c0x, c0y), (c1x, c1y), (c2x, c2y), (c3x, c3y), fill_col, 0.45);

        // Hit quadrant flash overlay matching Flash UR/UL/BR/BL/C paddle frames
        if flash > 0.04 && quad_hit != QUAD_NONE {
            let qa = flash * 0.42;
            let (q0, q1, q2, q3) = match quad_hit {
                QUAD_UL => ((c0x, c0y), (cx, c0y), (cx, cy), (c0x, cy)),
                QUAD_UR => ((cx, c0y), (c1x, c1y), (c1x, cy), (cx, cy)),
                QUAD_BR => ((cx, cy), (c1x, cy), (c2x, c2y), (cx, c2y)),
                QUAD_BL => ((c0x, cy), (cx, cy), (cx, c2y), (c3x, c3y)),
                _ => {
                    let ax = ACCURACY_DX * sc;
                    let ay = ACCURACY_DY * sc;
                    ((cx - ax, cy - ay), (cx + ax, cy - ay), (cx + ax, cy + ay), (cx - ax, cy + ay))
                }
            };
            s.quad(q0, q1, q2, q3, core_col, qa);
        }

        // Crisp vector border + subtle glow
        let stroke_r = (1.15 * sc).max(0.55);
        let corners = [(c0x, c0y), (c1x, c1y), (c2x, c2y), (c3x, c3y)];
        Self::draw_box_outline(s, corners, stroke_r * 1.8, edge_col, 0.25);
        Self::draw_box_outline(s, corners, stroke_r, border_col, 0.94);

        // Inner center target box (±7 x ±5 scaled) + crosshairs
        let ax = (ACCURACY_DX * sc).max(1.5);
        let ay = (ACCURACY_DY * sc).max(1.2);
        let ch_r = (0.52 * sc).max(0.32);
        s.line(cx, c0y, cx, cy - ay, ch_r, edge_col, 0.55);
        s.line(cx, cy + ay, cx, c2y, ch_r, edge_col, 0.55);
        s.line(c0x, cy, cx - ax, cy, ch_r, edge_col, 0.55);
        s.line(cx + ax, cy, c1x, cy, ch_r, edge_col, 0.55);

        Self::draw_box_outline(
            s,
            [(cx - ax, cy - ay), (cx + ax, cy - ay), (cx + ax, cy + ay), (cx - ax, cy + ay)],
            ch_r,
            core_col,
            0.85,
        );
    }

    fn draw_ball(&self, s: &mut Screen) {
        let Some((bx, by, sc)) = self.proj(self.s.ball_x, self.s.ball_y, self.s.ball_z) else { return };
        let r = (BALL_R * sc).max(2.2);

        let spin_mag = self.s.spin_x.hypot(self.s.spin_y);
        let trail_col = if self.s.spin_x.abs() > 0.1 && self.s.spin_y.abs() > 0.1 {
            C_GOLD
        } else if spin_mag > 0.05 {
            C_CYAN
        } else {
            C_NEON_GREEN
        };

        // Curved motion trail behind ball
        if self.s.serving == 0 {
            self.trail.draw(s, (r * 0.72).max(1.4), trail_col, 0.75);
        }

        // Ambient glow halo
        let glow_col = if spin_mag > 0.08 { trail_col } else { C_NEON_GREEN };
        s.disc_grad(bx, by, r * 1.45, glow_col, C_VOID_BOT, 0.34, 0.0);

        // Shaded 3D sphere body
        s.disc(bx, by, r, C_BALL_DARK, 1.0);
        s.disc_grad(bx - r * 0.16, by - r * 0.16, r * 0.92, C_BALL_MID, C_BALL_DARK, 0.96, 0.25);

        // Specular highlight & bright rim
        if r >= 3.0 {
            s.disc_grad(bx - r * 0.30, by - r * 0.30, r * 0.44, C_WHITE, C_BALL_CORE, 0.90, 0.0);
            s.ring(bx, by, r, (r * 0.12).max(0.55), C_NEON_BRIGHT, 0.78);
        } else {
            s.disc(bx, by, r * 0.55, C_BALL_CORE, 0.9);
        }

        // Swirling Magnus spin aura arcs when ball carries active curve
        if self.s.serving == 0 && spin_mag > 0.045 && r >= 3.2 {
            let phase = self.anim_phase * (8.0 + spin_mag * 24.0) * self.s.spin_x.signum();
            let arc_w = (r * 0.12).max(0.5);
            s.arc(bx, by, r * 1.18, phase, phase + 1.9, arc_w, trail_col, 0.78);
            s.arc(
                bx,
                by,
                r * 1.18,
                phase + core::f32::consts::PI,
                phase + core::f32::consts::PI + 1.9,
                arc_w,
                trail_col,
                0.78,
            );
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_pro() { "PRO" } else { "STD" };
        let mode_col = if self.is_pro() { C_ORANGE } else { C_CYAN };

        // Top HUD bar
        s.rect(6.0, 4.0, 304.0, 22.0, 5.5, C_HUD_BG, 0.88);
        s.rect_outline(6.0, 4.0, 304.0, 22.0, 5.5, 0.85, C_HUD_BORDER, 0.88);

        let lvl_str = format!("LVL {}", self.s.level);
        let score_str = format!("PTS {}", self.s.score);
        s.text(&lvl_str, 13.0, 15.0, 9.5, C_NEON_GREEN, 1.0);
        s.text(&score_str, 54.0, 15.0, 9.5, C_WHITE, 1.0);

        // Player balls/lives (5 blue pips)
        s.text("YOU", 122.0, 15.0, 7.0, C_PLAYER_CORE, 0.85);
        for i in 0..INIT_PLAYER_LIVES {
            let px = 144.0 + i as f32 * 9.5;
            if i < self.s.player_lives {
                s.disc(px, 15.0, 3.2, C_PLAYER_EDGE, 1.0);
                s.disc(px - 0.8, 14.2, 1.1, C_WHITE, 0.85);
            } else {
                s.ring(px, 15.0, 3.1, 0.7, C_PLAYER_EDGE, 0.32);
            }
        }

        // AI lives (3 red pips)
        s.text("AI", 196.0, 15.0, 7.0, C_AI_CORE, 0.85);
        for i in 0..INIT_ENEMY_LIVES {
            let px = 212.0 + i as f32 * 9.5;
            if i < self.s.enemy_lives {
                s.disc(px, 15.0, 3.2, C_AI_RED, 1.0);
                s.disc(px - 0.8, 14.2, 1.0, C_AI_CORE, 0.85);
            } else {
                s.ring(px, 15.0, 3.1, 0.7, C_AI_EDGE, 0.32);
            }
        }

        // Mode badge
        s.rect(264.0, 7.0, 40.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(264.0, 7.0, 40.0, 16.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 284.0, 15.0, 8.0, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom telemetry bar
        let acc = self.stat(2);
        let rally_str = format!("RALLY {}  BEST {}", self.s.rally, self.s.best_rally);
        let bonus_str = if self.s.last_curve_pts > 0 {
            format!("CURVE +{}", self.s.last_curve_pts)
        } else {
            format!("BONUS {}", self.s.bonus_display)
        };
        let bonus_col = if self.s.last_curve_pts > 0 { C_GOLD } else { C_NEON_GREEN };
        let acc_str = format!("ACC {acc}%");

        s.rect(27.0, 233.0, 296.0, 14.0, 4.0, C_HUD_BG, 0.84);
        s.rect_outline(27.0, 233.0, 296.0, 14.0, 4.0, 0.65, C_HUD_BORDER, 0.75);
        s.text(&rally_str, 34.0, 240.0, 7.5, C_WHITE, 0.92);
        s.text_c(&bonus_str, CORRIDOR_CX, 240.0, 7.5, bonus_col, 0.96);
        s.text_r(&acc_str, 316.0, 240.0, 7.5, C_CYAN, 0.95);

        // Serve / End-of-run prompt banners
        if self.s.over != 0 {
            let (title, border_col, txt_col) = if self.s.won != 0 {
                ("CHAMPION! PRESS R", C_GOLD, C_GOLD)
            } else {
                ("GAME OVER! PRESS R", C_AI_EDGE, C_WHITE)
            };
            s.rect(103.0, 180.0, 144.0, 26.0, 6.0, C_HUD_BG, 0.90);
            s.rect_outline(103.0, 180.0, 144.0, 26.0, 6.0, 1.0, border_col, 0.92);
            s.text_c(title, CORRIDOR_CX, 193.0, 9.5, txt_col, 1.0);
        } else if self.s.serving != 0 {
            let pulse = 0.72 + 0.28 * (self.anim_phase * 4.5).sin().abs();
            s.rect(86.0, 178.0, 178.0, 34.0, 6.0, C_HUD_BG, 0.84);
            s.rect_outline(86.0, 178.0, 178.0, 34.0, 6.0, 0.85, C_NEON_GREEN, 0.78 * pulse);
            s.text_c("CLICK / SPACE TO SERVE", CORRIDOR_CX, 189.0, 9.0, C_WHITE, pulse);
            s.text_c("SWIPE ON IMPACT TO CURVE", CORRIDOR_CX, 203.0, 7.5, C_NEON_GREEN, 0.92);
        }

        // Portrait framing for tall mobile aspect ratios
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_NEON_GREEN, 0.45);
            s.text_c("CURVEBALL 3D", CORRIDOR_CX, -22.0, 13.0, C_NEON_GREEN, 0.92);
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_NEON_GREEN, 0.45);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 92.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 92.0, 8.0, 0.9, C_HUD_BORDER, 0.82);

            // Virtual trackpad crosshairs inside portrait touch zone
            let pad_cy = STAGE_H + 64.0;
            s.line(30.0, pad_cy, STAGE_W - 30.0, pad_cy, 0.45, C_GRID_BG, 0.8);
            s.line(CORRIDOR_CX, STAGE_H + 26.0, CORRIDOR_CX, STAGE_H + 102.0, 0.45, C_GRID_BG, 0.8);
            let ind_x = CORRIDOR_CX + (self.s.paddle_x / (TUNNEL_HW - PADDLE_HW)) * 120.0;
            let ind_y = pad_cy + (self.s.paddle_y / (TUNNEL_HH - PADDLE_HH)) * 32.0;
            s.disc(ind_x, ind_y, 6.0, C_PLAYER_EDGE, 0.65);

            s.text_c("SLIDE HERE TO STEER · TAP TO SERVE", CORRIDOR_CX, STAGE_H + 30.0, 8.0, C_WHITE, 0.92);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let best_str = format!("BEST {}", self.best());
            s.text(&time_str, 26.0, STAGE_H + 98.0, 8.5, C_GOLD, 0.95);
            s.text_r(&best_str, STAGE_W - 26.0, STAGE_H + 98.0, 8.5, mode_col, 0.95);
        }
    }
}

impl Game for Curveball {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Curveball {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
            anim_phase: 0.0,
            player_flash: 0.0,
            player_quad: QUAD_NONE,
            ai_flash: 0.0,
            ai_quad: QUAD_NONE,
            wall_flash: 0.0,
            wall_flash_side: 0,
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
        self.anim_phase = 0.0;
        self.player_flash = 0.0;
        self.player_quad = QUAD_NONE;
        self.ai_flash = 0.0;
        self.ai_quad = QUAD_NONE;
        self.wall_flash = 0.0;
        self.wall_flash_side = 0;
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
        self.player_flash = (self.player_flash - dt_s * 3.8).max(0.0);
        self.ai_flash = (self.ai_flash - dt_s * 3.8).max(0.0);
        self.wall_flash = (self.wall_flash - dt_s * 4.5).max(0.0);

        if self.s.over != 0 {
            self.s.ptr_serve_pulse = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return 0;
        }

        let steer_x = match ((input.held & wg::LEFT) != 0, (input.held & wg::RIGHT) != 0) {
            (true, false) => -1.0f32,
            (false, true) => 1.0f32,
            _ => 0.0f32,
        };
        let steer_y = match ((input.held & wg::UP) != 0, (input.held & wg::DOWN) != 0) {
            (true, false) => -1.0f32,
            (false, true) => 1.0f32,
            _ => 0.0f32,
        };

        let serve_trigger = (input.pressed & wg::A) != 0 || self.s.ptr_serve_pulse != 0;
        self.s.ptr_serve_pulse = 0;

        if self.s.started_play != 0 || serve_trigger {
            self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        }

        let mut events = 0u32;
        let substeps = ((dt_ms + 16) / 17).max(1);
        let sub_ms = (dt_ms / substeps).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);

        for step_idx in 0..substeps {
            self.step_paddles(sub_f, steer_x, steer_y, sub_ms);

            if step_idx == 0 && self.s.serving != 0 && serve_trigger {
                self.serve_ball();
                events |= wg::EV_BLIP;
            }

            if self.s.serving == 0 {
                events |= self.step_ball(sub_f);
                if self.s.over != 0 {
                    return events;
                }
            }
        }

        if self.s.serving == 0 {
            if let Some((bx, by, _)) = self.proj(self.s.ball_x, self.s.ball_y, self.s.ball_z) {
                self.trail.push(bx, by, 1.2);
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
            if self.s.over == 0 {
                self.s.ptr_active = 1;
                if self.s.serving != 0 {
                    self.s.ptr_serve_pulse = 1;
                }
            }
        }

        if p.inside && self.s.over == 0 && Self::controls_row().hit(p.x, p.y).is_none() {
            let max_px = TUNNEL_HW - PADDLE_HW;
            let max_py = TUNNEL_HH - PADDLE_HH;
            self.s.paddle_tx = (p.x - CORRIDOR_CX).clamp(-max_px, max_px);
            let mapped_y = if p.y > STAGE_H + 8.0 {
                let t = ((p.y - (STAGE_H + 18.0)) / 92.0).clamp(0.0, 1.0);
                -max_py + t * (2.0 * max_py)
            } else {
                p.y - CORRIDOR_CY
            };
            self.s.paddle_ty = mapped_y.clamp(-max_py, max_py);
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
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_VOID_TOP, C_VOID_BOT, 1.0);
            let mut gx = (bx0 / 35.0).floor() * 35.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.3, C_GRID_BG, 0.35);
                gx += 35.0;
            }
            let mut gy = (by0 / 35.0).floor() * 35.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.3, C_GRID_BG, 0.35);
                gy += 35.0;
            }
            self.draw_corridor_bg(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            if ox.abs() + oy.abs() > 0.1 {
                self.draw_corridor_bg(s);
            }
            self.draw_corridor_dynamic(s);
            self.draw_paddle(s, self.s.ai_x, self.s.ai_y, TUNNEL_DEPTH, false);
            self.draw_ball(s);
            self.draw_paddle(s, self.s.paddle_x, self.s.paddle_y, 0.0, true);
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
            || self.ai_flash > 0.0
            || self.wall_flash > 0.0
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
            0 => self.s.level as i32,
            1 => self.s.best_rally as i32,
            2 => {
                let denom = (self.s.player_hits + self.s.player_misses).max(1);
                ((self.s.player_hits * 100) / denom) as i32
            }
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
            || self.s.serving > 1
            || self.s.started_play > 1
            || self.s.ptr_active > 1
            || self.s.ptr_serve_pulse > 1
        {
            return false;
        }
        if !(1..=MAX_LEVEL).contains(&self.s.level)
            || self.s.player_lives > INIT_PLAYER_LIVES
            || self.s.enemy_lives > INIT_ENEMY_LIVES
        {
            return false;
        }
        if self.s.over == 0 && (self.s.player_lives == 0 || self.s.enemy_lives == 0) {
            return false;
        }
        if self.s.won != 0 && self.s.over == 0 {
            return false;
        }
        if self.s.rally > self.s.best_rally || self.s.bonus_display > 3000 {
            return false;
        }

        let scalars = [
            self.s.bonus_tick,
            self.s.ball_x,
            self.s.ball_y,
            self.s.ball_z,
            self.s.ball_vx,
            self.s.ball_vy,
            self.s.ball_vz,
            self.s.spin_x,
            self.s.spin_y,
            self.s.paddle_x,
            self.s.paddle_y,
            self.s.paddle_tx,
            self.s.paddle_ty,
            self.s.paddle_vx,
            self.s.paddle_vy,
            self.s.ai_x,
            self.s.ai_y,
            self.s.ai_vx,
            self.s.ai_vy,
            self.s.cam.pos[0],
            self.s.cam.pos[1],
            self.s.cam.pos[2],
            self.s.cam.yaw,
            self.s.cam.pitch,
            self.s.cam.roll,
            self.s.cam.focal,
            self.s.cam.near,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }

        if self.s.ball_x.abs() > TUNNEL_HW + 5.0
            || self.s.ball_y.abs() > TUNNEL_HH + 5.0
            || !(-5.0..=TUNNEL_DEPTH + 5.0).contains(&self.s.ball_z)
            || self.s.ball_vx.abs() > 40.0
            || self.s.ball_vy.abs() > 40.0
            || self.s.ball_vz.abs() > 40.0
            || self.s.spin_x.abs() > 10.0
            || self.s.spin_y.abs() > 10.0
            || self.s.paddle_x.abs() > TUNNEL_HW
            || self.s.paddle_y.abs() > TUNNEL_HH
            || self.s.paddle_tx.abs() > TUNNEL_HW
            || self.s.paddle_ty.abs() > TUNNEL_HH
            || self.s.ai_x.abs() > TUNNEL_HW
            || self.s.ai_y.abs() > TUNNEL_HH
            || self.s.cam.focal <= 1.0
            || self.s.cam.focal > 1000.0
            || self.s.cam.near <= 0.0
            || self.s.cam.near > 50.0
        {
            return false;
        }

        self.s.ptr_active = 0;
        self.s.ptr_serve_pulse = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.player_flash = 0.0;
        self.player_quad = QUAD_NONE;
        self.ai_flash = 0.0;
        self.ai_quad = QUAD_NONE;
        self.wall_flash = 0.0;
        self.wall_flash_side = 0;
        self.hover_icon = None;
        true
    }
}

wg::game!(Curveball);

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
    fn init_and_standard_vs_pro_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(700, 500);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // Idle frames before serve keep ball centered
        for _ in 0..10 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // Standard serve: measure frames until AI bounce event
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        let mut std_frames = 0;
        for f in 1..=150 {
            let e = wg_frame(0, 16);
            if (e & wg::EV_HIT as i32) != 0 {
                std_frames = f;
                break;
            }
        }
        assert!(std_frames > 0, "ball should reach AI paddle in Standard");

        // Pro mode: faster ball speed and stronger curve sensitivity
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        wg_frame(wg::A as i32, 16);
        let mut pro_frames = 0;
        for f in 1..=150 {
            let e = wg_frame(0, 16);
            if (e & wg::EV_HIT as i32) != 0 {
                pro_frames = f;
                break;
            }
        }
        assert!(
            pro_frames > 0 && pro_frames < std_frames,
            "Pro ({pro_frames}) must cross faster than Standard ({std_frames})"
        );
    }

    #[test]
    fn serve_paddle_bounce_curve_spin_and_rally_stats() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(700, 500);

        // Sweep paddle diagonally while serving to impart Magnus Super Curve!
        for _ in 0..4 {
            wg_frame((wg::RIGHT | wg::UP) as i32, 16);
        }
        let serve_ev = wg_frame((wg::A | wg::RIGHT | wg::UP) as i32, 16);
        assert_ne!(serve_ev & wg::EV_BLIP as i32, 0);
        let serve_score = wg_score();
        assert!(serve_score > 0, "curve serve should award curve/super-curve bonus");

        // Wait for AI return and keep paddle centered to bounce the ball back
        let mut saw_ai_hit = false;
        let mut saw_player_return = false;
        // Recenter paddle using mouse while waiting
        wg_mouse(350, 268, 0);
        for _ in 0..240 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                if !saw_ai_hit {
                    saw_ai_hit = true;
                } else {
                    saw_player_return = true;
                    break;
                }
            }
            // Gently sweep right before return so return gets spin too
            let z = WG_GAME.get().game.s.ball_z;
            let vz = WG_GAME.get().game.s.ball_vz;
            if vz < 0.0 && z < 16.0 {
                let bx = CORRIDOR_CX + WG_GAME.get().game.s.ball_x;
                let by = CORRIDOR_CY + WG_GAME.get().game.s.ball_y;
                wg_mouse((bx * 2.0) as i32, (by * 2.0) as i32, 0);
            }
        }
        assert!(saw_ai_hit, "AI should return the served ball");
        assert!(saw_player_return, "player paddle should bounce returned ball");
        assert!(wg_stat(1) >= 1, "best rally stat must increment on return");
        assert_eq!(wg_stat(2), 100, "100% accuracy after 1 hit and 0 misses");
        assert!(wg_score() > serve_score);
    }

    #[test]
    fn losing_all_balls_emits_gameover_and_lose_only_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(700, 500);

        let mut gameover_hits = 0;
        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;

        // Serve 5 times while pinning paddle to top-left corner so every return misses
        for _ in 0..5 {
            if wg_over() != 0 {
                break;
            }
            wg_frame((wg::A | wg::LEFT | wg::UP) as i32, 33);
            for _ in 0..160 {
                let ev = wg_frame((wg::LEFT | wg::UP) as i32, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_over, expected_over);
                    gameover_hits += 1;
                    break;
                }
                if (ev & wg::EV_LOSE as i32) != 0 {
                    break;
                }
            }
        }

        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(2), 0, "0% accuracy when all balls missed");

        // Subsequent frames must not re-emit gameover
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(99);
        wg_resize(700, 500);

        // Move paddle and serve so score & ball state are mid-flight
        wg_frame((wg::RIGHT | wg::DOWN) as i32, 16);
        wg_frame((wg::A | wg::RIGHT | wg::DOWN) as i32, 16);
        for _ in 0..25 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_lvl = wg_stat(0);
        let saved_z = WG_GAME.get().game.s.ball_z;
        assert!(saved_z > 5.0);

        for _ in 0..25 {
            wg_frame(0, 16);
        }
        assert_ne!(WG_GAME.get().game.s.ball_z, saved_z);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_lvl);
        assert!((WG_GAME.get().game.s.ball_z - saved_z).abs() < 1e-5);

        // 0xFF corrupt save must be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);

        // 0x00 corrupt save must also be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(700, 500);
        wg_frame((wg::A | wg::RIGHT) as i32, 16);
        for _ in 0..15 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");
    }

    #[test]
    fn level_clear_and_level10_win_flow() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(700, 500);

        // Position ball just shy of far wall outside AI paddle to verify level advance
        {
            let g = &mut WG_GAME.get().game;
            g.s.serving = 0;
            g.s.started_play = 1;
            g.s.enemy_lives = 1;
            g.s.level = 1;
            g.s.ai_x = -80.0;
            g.s.ai_y = -50.0;
            g.s.ball_x = 90.0;
            g.s.ball_y = 60.0;
            g.s.ball_z = TUNNEL_DEPTH - 0.5;
            g.s.ball_vz = 2.0;
        }
        let ev_lvl = wg_frame(0, 16);
        assert_ne!(ev_lvl & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_over(), 0);
        assert!(wg_score() >= 3000);

        // Beating Level 10 emits EV_WIN | EV_GAMEOVER once and sets wg_won()
        {
            let g = &mut WG_GAME.get().game;
            g.s.serving = 0;
            g.s.level = 10;
            g.s.enemy_lives = 1;
            g.s.ai_x = -80.0;
            g.s.ai_y = -50.0;
            g.s.ball_x = 90.0;
            g.s.ball_y = 60.0;
            g.s.ball_z = TUNNEL_DEPTH - 0.5;
            g.s.ball_vz = 6.0;
        }
        let ev_win = wg_frame(0, 16);
        assert_eq!(ev_win & (wg::EV_WIN | wg::EV_GAMEOVER) as i32, (wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_frame(wg::A as i32, 16), 0);
    }

    #[test]
    fn pointer_restart_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(700, 500);

        assert!(wg_best(450) >= 450);

        // Click tunnel center to serve
        wg_mouse(350, 268, 1);
        let ev_serve = wg_frame(0, 16);
        wg_mouse(350, 268, 0);
        assert_ne!(ev_serve & wg::EV_BLIP as i32, 0);

        // Click top-right Restart icon button (plan ~329, 16 -> 658, 32 on 700x500)
        wg_mouse(658, 32, 1);
        let ev_rst = wg_frame(0, 16);
        wg_mouse(658, 32, 0);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);

        // Restart via 'r' key
        assert_eq!(wg_key('r' as i32), 1);
    }
}
