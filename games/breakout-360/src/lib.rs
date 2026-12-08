//! Breakout 360 — native `wasmgame-wg` radial arcade port decoded from
//! `break_out_360.swf` (`flash/decoded/breakout-360/meta.json`, stage `300x350` @ 24 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: stage `300.0 x 350.0` @ `24.0` fps; classic Flash palette
//!   featuring `#ff9900`, `#68c4ff`, `#66ffff`, `#66ff66`, `#ff6600`, `#ffcc66`,
//!   `#339966`, `#ff0000`, `#ffffff`, and `#000000`.
//! - `scripts/frame_2/DoAction.as` .. `scripts/frame_6/DoAction.as`:
//!   `numLives = 3`, `myScore = 0`, `combibonus = 0`, Robert Penner `wabber`
//!   spring tweening, and progressive circular level counts (`brickNum1 = 30`,
//!   `brickNum2 = 40`, `brickNum3 = 30`, `brickNum4 = 40`, `brickNum5 = 24`,
//!   with `obstakelNum2..4 = 4`, `obstakelNum5 = 6`).
//! - `scripts/frame_2/PlaceObject2_14_6` & `PlaceObject2_21_8`:
//!   mouse polar angle tracking via `atan2` mapped onto the circular orbital
//!   `constrainer` track (`_root.wall._rotation`).
//! - `scripts/DefineSprite_27/frame_1/DoAction.as`:
//!   `vx = 0, vy = -5` (@ 24 fps = `120` px/s base velocity), vector reflection
//!   `r = 2 * wallAngle - velAngle`, out-of-bounds life loss (`numLives -= 1`),
//!   and advancing levels when `gTargetList.length == 0`.
//! - `scripts/DefineSprite_45/52/58/69/115/163/171/173/185/200/201/203/209`:
//!   brick point values (`10`, `15`, `20`), `brickcounter` hit streak combo
//!   bonus, and `hindernis` rotating bumper obstacles (`±2..10` deg/frame).

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::Vec2;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x4233_3601;
const FLASH_FPS: f32 = 24.0;

const STAGE_W: f32 = 300.0;
const STAGE_H: f32 = 350.0;

const CX: f32 = 150.0;
const CY: f32 = 196.0;
const ORBIT_R: f32 = 126.0;
const ESCAPE_R: f32 = ORBIT_R + 18.0; // 144.0

const PADDLE_HALF_W: f32 = 4.5;
const PADDLE_BASE_HALF: f32 = 0.255; // ~29.2 deg total arc span ~32 px half-chord
const PADDLE_WIDE_HALF: f32 = 0.420; // ~48.1 deg total arc span
const PADDLE_KEY_SPEED: f32 = 3.55; // rad/s

const BALL_R: f32 = 4.2;
const SPEED_STANDARD: f32 = 5.0 * FLASH_FPS * 1.25; // 150.0 px/s (authentic 5px @ 24fps scaled to arena)
const SPEED_FAST: f32 = 198.0;
const SLOW_FACTOR: f32 = 0.68;

const MAX_LIVES: u32 = 3;
const MAX_RINGS: usize = 4;
const MAX_BRICKS: usize = 64;
const MAX_BALLS: usize = 3;
const MAX_POWERUPS: usize = 8;
const MAX_BUMPERS: usize = 6;

const BRICK_HALF_W: f32 = 6.5;
const BUMPER_HALF_W: f32 = 4.2;
const CORE_R: f32 = 16.0;

const PWR_SPEED_STD: f32 = 58.0;
const PWR_SPEED_FAST: f32 = 72.0;
const WIDE_DURATION_MS: i32 = 10_500;
const SLOW_DURATION_MS: i32 = 9_000;
const PIERCE_DURATION_MS: i32 = 8_000;

const RING_CLEAR_BONUS: u32 = 500;

const HUD_RIGHT: f32 = 294.0;
const HUD_BTN_Y: f32 = 23.0;

// Brick kinds
const BRICK_NORM: u32 = 0;
const BRICK_ARMOR: u32 = 1;
const BRICK_POWER: u32 = 2;

// Power-up kinds
const PWR_NONE: u32 = 0;
const PWR_MULTI: u32 = 1;
const PWR_WIDE: u32 = 2;
const PWR_SLOW: u32 = 3;
const PWR_PIERCE: u32 = 4;

// Palette anchored to `flash/decoded/breakout-360/meta.json`
const C_BG_TOP: u32 = hex(0x050816);
const C_BG_MID: u32 = hex(0x09132b);
const C_BG_BOT: u32 = hex(0x040711);
const C_GRID: u32 = hex(0x112242);
const C_RADAR_RING: u32 = hex(0x193463);
const C_TRACK_DASH: u32 = hex(0x285d96);
const C_ESCAPE_RING: u32 = hex(0x6b1d30);
const C_ESCAPE_HOT: u32 = hex(0xff3b5c);

const C_CORE_BG: u32 = hex(0x0a1630);
const C_CORE_RIM: u32 = hex(0x68c4ff);

const C_PADDLE_BODY: u32 = hex(0x26dcff);
const C_PADDLE_EDGE: u32 = hex(0xbaf8ff);
const C_PADDLE_GLOW: u32 = hex(0x0b7ba0);
const C_PADDLE_WIDE: u32 = hex(0x66ff66);

const C_BALL_CORE: u32 = hex(0xffffff);
const C_BALL_CYAN: u32 = hex(0x68c4ff);
const C_BALL_PIERCE: u32 = hex(0xff6600);
const C_BALL_PIERCE_CORE: u32 = hex(0xffffcc);

const C_BRICK_CYAN: u32 = hex(0x28d7ff);
const C_BRICK_GREEN: u32 = hex(0x3be87a);
const C_BRICK_AMBER: u32 = hex(0xff9900);
const C_BRICK_CORAL: u32 = hex(0xff4769);
const C_BRICK_VIOLET: u32 = hex(0xa855f7);
const C_ARMOR_SILVER: u32 = hex(0xb8c8dc);
const C_ARMOR_GOLD: u32 = hex(0xffcc44);

const C_PWR_MULTI: u32 = hex(0x66ffff);
const C_PWR_WIDE: u32 = hex(0x66ff66);
const C_PWR_SLOW: u32 = hex(0xb48eff);
const C_PWR_PIERCE: u32 = hex(0xff6600);

const C_BUMPER_BODY: u32 = hex(0x64748b);
const C_BUMPER_GLOW: u32 = hex(0xff6600);

const C_HUD_BG: u32 = hex(0x070f21);
const C_HUD_LINE: u32 = hex(0x2d5a8a);
const C_GOLD: u32 = hex(0xffcc66);
const C_ORANGE: u32 = hex(0xff9900);
const C_WHITE: u32 = hex(0xffffff);
const C_MUTED: u32 = hex(0x88a4c7);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Brick {
    pub active: u32,
    pub ring_idx: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub kind: u32,
    pub power_kind: u32,
    pub color_idx: u32,
    pub radius: f32,
    pub half_w: f32,
    pub base_angle: f32,
    pub half_span: f32,
    pub flash: f32,
}
unsafe impl Plain for Brick {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ball {
    pub active: u32,
    pub docked: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}
unsafe impl Plain for Ball {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct PowerUp {
    pub active: u32,
    pub kind: u32,
    pub angle: f32,
    pub r: f32,
    pub radial_vel: f32,
}
unsafe impl Plain for PowerUp {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Bumper {
    pub active: u32,
    pub ring_idx: u32,
    pub radius: f32,
    pub half_w: f32,
    pub base_angle: f32,
    pub half_span: f32,
    pub flash: f32,
}
unsafe impl Plain for Bumper {}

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
    pub broken: u32,
    pub launched_once: u32,
    pub ring: u32,
    pub num_rings: u32,
    pub total_ring_bricks: u32,
    pub bricks_broken: u32,
    pub lives: u32,
    pub combo: u32,
    pub wide_ms: i32,
    pub slow_ms: i32,
    pub pierce_ms: i32,
    pub ptr_down: u32,
    pub ptr_aim: u32,
    pub ptr_launch: u32,
    pub paddle_angle: f32,
    pub paddle_target: f32,
    pub paddle_ang_vel: f32,
    pub paddle_half: f32,
    pub paddle_flash: f32,
    pub escape_flash: f32,
    pub ring_angles: [f32; MAX_RINGS],
    pub ring_omegas: [f32; MAX_RINGS],
    pub bricks: [Brick; MAX_BRICKS],
    pub balls: [Ball; MAX_BALLS],
    pub powerups: [PowerUp; MAX_POWERUPS],
    pub bumpers: [Bumper; MAX_BUMPERS],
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
            broken: 0,
            launched_once: 0,
            ring: 1,
            num_rings: 3,
            total_ring_bricks: 30,
            bricks_broken: 0,
            lives: MAX_LIVES,
            combo: 0,
            wide_ms: 0,
            slow_ms: 0,
            pierce_ms: 0,
            ptr_down: 0,
            ptr_aim: 0,
            ptr_launch: 0,
            paddle_angle: FRAC_PI_2,
            paddle_target: FRAC_PI_2,
            paddle_ang_vel: 0.0,
            paddle_half: PADDLE_BASE_HALF,
            paddle_flash: 0.0,
            escape_flash: 0.0,
            ring_angles: [0.0; MAX_RINGS],
            ring_omegas: [0.0; MAX_RINGS],
            bricks: [Brick::default(); MAX_BRICKS],
            balls: [Ball::default(); MAX_BALLS],
            powerups: [PowerUp::default(); MAX_POWERUPS],
            bumpers: [Bumper::default(); MAX_BUMPERS],
        }
    }
}

pub struct Breakout360 {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    trails: [Trail<18>; MAX_BALLS],
    anim_phase: f32,
    hover_icon: Option<Icon>,
}

impl Default for Breakout360 {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn wrap_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn arc_bounds(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, pad: f32) -> (f32, f32, f32, f32) {
    let (start, end) = if a1 >= a0 { (a0, a1) } else { (a1, a0) };
    let mut min_x = start.cos().min(end.cos());
    let mut max_x = start.cos().max(end.cos());
    let mut min_y = start.sin().min(end.sin());
    let mut max_y = start.sin().max(end.sin());
    if end - start >= TAU {
        min_x = -1.0;
        max_x = 1.0;
        min_y = -1.0;
        max_y = 1.0;
    } else {
        let k0 = (start / FRAC_PI_2).ceil() as i32;
        let k1 = (end / FRAC_PI_2).floor() as i32;
        for k in k0..=k1 {
            let ang = k as f32 * FRAC_PI_2;
            let c = ang.cos();
            let s = ang.sin();
            min_x = min_x.min(c);
            max_x = max_x.max(c);
            min_y = min_y.min(s);
            max_y = max_y.max(s);
        }
    }
    (cx + min_x * r - pad, cy + min_y * r - pad, cx + max_x * r + pad, cy + max_y * r + pad)
}

fn draw_arc_clipped(s: &mut Screen, pos: (f32, f32), r: f32, ang: (f32, f32), w: f32, c: u32, alpha: f32) {
    let (cx, cy) = pos;
    let (a0, a1) = ang;
    let (x0, y0, x1, y1) = arc_bounds(cx, cy, r, a0, a1, w + 2.0);
    s.set_clip(x0, y0, x1 - x0, y1 - y0);
    s.arc(cx, cy, r, a0, a1, w, c, alpha);
    s.no_clip();
}

/// Circle vs round-capped circular arc (`Screen::arc` geometry).
/// Returns `(outward_unit_normal_to_circle, penetration_depth)`.
fn circle_vs_arc(
    pos: Vec2,
    ball_r: f32,
    r_arc: f32,
    half_w: f32,
    theta_c: f32,
    half_stroke: f32,
) -> Option<(Vec2, f32)> {
    let rel = pos - Vec2::new(CX, CY);
    let dist_c = rel.len();
    let reach = half_w + ball_r;
    if dist_c > r_arc + reach || dist_c < (r_arc - reach).max(0.0) {
        return None;
    }
    let ang = rel.y.atan2(rel.x);
    let d_ang = tween::angle_diff(theta_c, ang);
    if d_ang.abs() <= half_stroke {
        let radial_diff = dist_c - r_arc;
        let abs_d = radial_diff.abs();
        if abs_d >= reach {
            return None;
        }
        let u_r = if dist_c > 1e-5 { rel / dist_c } else { Vec2::from_angle(theta_c) };
        let normal = if radial_diff >= 0.0 { u_r } else { -u_r };
        Some((normal, reach - abs_d))
    } else {
        let end_ang = if d_ang >= 0.0 { theta_c + half_stroke } else { theta_c - half_stroke };
        let end_pt = Vec2::new(CX, CY) + Vec2::from_angle(end_ang) * r_arc;
        let d = pos - end_pt;
        let d2 = d.len2();
        if d2 >= reach * reach {
            return None;
        }
        let dist = d2.sqrt();
        let normal = if dist > 1e-5 { d / dist } else { Vec2::from_angle(end_ang) };
        Some((normal, reach - dist))
    }
}

fn brick_palette(color_idx: u32) -> (u32, u32, u32) {
    match color_idx % 5 {
        0 => (C_BRICK_CYAN, hex(0xb3f5ff), hex(0x0b5875)),
        1 => (C_BRICK_GREEN, hex(0xb8ffd1), hex(0x115e30)),
        2 => (C_BRICK_AMBER, hex(0xffe09c), hex(0x7c3d00)),
        3 => (C_BRICK_CORAL, hex(0xffb5c4), hex(0x70152a)),
        _ => (C_BRICK_VIOLET, hex(0xe3bdff), hex(0x4a197d)),
    }
}

fn powerup_color(kind: u32) -> u32 {
    match kind {
        PWR_MULTI => C_PWR_MULTI,
        PWR_WIDE => C_PWR_WIDE,
        PWR_SLOW => C_PWR_SLOW,
        PWR_PIERCE => C_PWR_PIERCE,
        _ => C_WHITE,
    }
}

fn powerup_tag(kind: u32) -> &'static str {
    match kind {
        PWR_MULTI => "M",
        PWR_WIDE => "W",
        PWR_SLOW => "S",
        PWR_PIERCE => "P",
        _ => "+",
    }
}

impl Breakout360 {
    #[inline]
    fn is_fast(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn base_ball_speed(&self) -> f32 {
        let base = if self.is_fast() { SPEED_FAST } else { SPEED_STANDARD };
        let ring_boost = (self.s.ring.saturating_sub(1).min(8) as f32) * 6.5;
        let slow = if self.s.slow_ms > 0 { SLOW_FACTOR } else { 1.0 };
        (base + ring_boost) * slow
    }

    fn target_paddle_half(&self) -> f32 {
        if self.s.wide_ms > 0 {
            PADDLE_WIDE_HALF
        } else {
            PADDLE_BASE_HALF
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn dock_ball_on_paddle(&mut self) {
        self.s.balls = [Ball::default(); MAX_BALLS];
        for t in &mut self.trails {
            t.reset();
        }
        let dock_r = ORBIT_R - PADDLE_HALF_W - BALL_R - 1.5;
        let x = CX + dock_r * self.s.paddle_angle.cos();
        let y = CY + dock_r * self.s.paddle_angle.sin();
        self.s.balls[0] = Ball { active: 1, docked: 1, x, y, vx: 0.0, vy: 0.0 };
    }

    fn launch_docked_balls(&mut self) -> bool {
        let mut launched = false;
        let spd = self.base_ball_speed();
        for (i, b) in self.s.balls.iter_mut().enumerate() {
            if b.active != 0 && b.docked != 0 {
                b.docked = 0;
                // Inward vector (-r_vec) with natural slight launch angle + paddle spin
                let spin = (self.s.paddle_ang_vel * 0.055).clamp(-0.34, 0.34);
                let cant = if spin.abs() < 0.04 { 0.14 } else { spin };
                let launch_ang = self.s.paddle_angle + PI + cant;
                b.vx = launch_ang.cos() * spd;
                b.vy = launch_ang.sin() * spd;
                self.trails[i].reset();
                self.trails[i].push(b.x, b.y, 0.0);
                launched = true;
            }
        }
        if launched {
            self.s.launched_once = 1;
            self.s.paddle_flash = 0.7;
        }
        launched
    }

    fn build_ring_fortress(&mut self, ring: u32) {
        self.s.bricks = [Brick::default(); MAX_BRICKS];
        self.s.bumpers = [Bumper::default(); MAX_BUMPERS];
        self.s.powerups = [PowerUp::default(); MAX_POWERUPS];
        self.s.ring_angles = [0.0; MAX_RINGS];
        self.s.ring_omegas = [0.0; MAX_RINGS];
        self.s.combo = 0;

        let speed_mul = if self.is_fast() { 1.3 } else { 1.0 };
        let tier_mul = (1.0 + (ring.saturating_sub(1).min(6) as f32) * 0.12) * speed_mul;

        let (num_rings, radii, counts): (usize, [f32; 4], [usize; 4]) = if ring == 1 {
            (3, [32.0, 50.0, 68.0, 0.0], [6, 10, 14, 0])
        } else {
            (4, [28.0, 45.0, 62.0, 79.0], [6, 10, 14, 18])
        };
        self.s.num_rings = num_rings as u32;

        // Counter-rotating concentric rings
        let base_omegas = [0.24, -0.19, 0.14, -0.10];
        for r_idx in 0..num_rings {
            let sign = if ring.is_multiple_of(2) { -1.0 } else { 1.0 };
            self.s.ring_omegas[r_idx] = base_omegas[r_idx] * tier_mul * sign;
        }

        let mut cursor = 0usize;
        let mut pwr_cycle = (ring as usize) % 4;
        for r_idx in 0..num_rings {
            let rad = radii[r_idx];
            let count = counts[r_idx];
            let slot_span = TAU / count as f32;
            let seam_half = 2.2 / rad;
            let half_vis = (slot_span * 0.5 - seam_half).max(0.08);
            let half_stroke = (half_vis - BRICK_HALF_W / rad).max(0.03);
            let ring_offset = (r_idx as f32) * (slot_span * 0.5);

            for s_idx in 0..count {
                if cursor >= MAX_BRICKS {
                    break;
                }
                let base_ang = wrap_angle(FRAC_PI_2 + ring_offset + s_idx as f32 * slot_span);

                // Higher rings carve symmetric notches for tactical shots
                if ring >= 3 && r_idx == num_rings - 1 && (s_idx % 4 == 2) {
                    continue;
                }
                if ring >= 4 && r_idx == 2 && (s_idx % 5 == 3) {
                    continue;
                }

                // Determine brick type: armored, power-up, or standard neon
                let mut kind = BRICK_NORM;
                let mut hp = 1u32;
                let mut power_kind = PWR_NONE;

                let is_bottom_target = r_idx == num_rings - 1 && (tween::angle_diff(base_ang, FRAC_PI_2).abs() < 0.35);

                if !is_bottom_target {
                    if r_idx == 0 && (ring >= 2 || s_idx.is_multiple_of(2)) {
                        kind = BRICK_ARMOR;
                        hp = if ring >= 2 && s_idx.is_multiple_of(2) { 3 } else { 2 };
                    } else if ring >= 2 && r_idx == 1 && (s_idx % 3 == 0) {
                        kind = BRICK_ARMOR;
                        hp = if ring >= 4 && s_idx.is_multiple_of(2) { 3 } else { 2 };
                    } else if (r_idx == num_rings - 1 && s_idx % 4 == 1) || (r_idx == 1 && s_idx % 5 == 2) {
                        kind = BRICK_POWER;
                        hp = 1;
                        pwr_cycle = (pwr_cycle + 1) % 4;
                        power_kind = (pwr_cycle as u32) + 1;
                    }
                } else if ring == 1 {
                    // Ensure first shot can crack right into action
                    kind = BRICK_NORM;
                    hp = 1;
                }

                let color_idx = ((r_idx + (ring as usize - 1) + (s_idx % 2)) % 5) as u32;
                self.s.bricks[cursor] = Brick {
                    active: 1,
                    ring_idx: r_idx as u32,
                    hp,
                    max_hp: hp,
                    kind,
                    power_kind,
                    color_idx,
                    radius: rad,
                    half_w: BRICK_HALF_W,
                    base_angle: base_ang,
                    half_span: half_stroke,
                    flash: 0.0,
                };
                cursor += 1;
            }
        }
        self.s.total_ring_bricks = cursor as u32;

        // Rotating obstacle bumpers on Ring 3+ (mirroring Flash `hindernis` obstacles)
        if ring >= 3 {
            let b_count = if ring >= 5 { 4 } else { 2 };
            let b_rad = 97.0;
            let half_stroke = 0.055;
            for (i, bm) in self.s.bumpers.iter_mut().enumerate().take(b_count) {
                let ang = wrap_angle((i as f32) * (TAU / b_count as f32) + 0.4);
                *bm = Bumper {
                    active: 1,
                    ring_idx: (num_rings - 1) as u32,
                    radius: b_rad,
                    half_w: BUMPER_HALF_W,
                    base_angle: ang,
                    half_span: half_stroke,
                    flash: 0.0,
                };
            }
        }
    }

    fn remaining_bricks(&self) -> usize {
        self.s.bricks.iter().filter(|b| b.active != 0 && b.hp > 0).count()
    }

    fn active_ball_count(&self) -> usize {
        self.s.balls.iter().filter(|b| b.active != 0).count()
    }

    fn spawn_powerup(&mut self, kind: u32, x: f32, y: f32) {
        let Some(slot) = self.s.powerups.iter().position(|p| p.active == 0) else {
            return;
        };
        let dx = x - CX;
        let dy = y - CY;
        let angle = dy.atan2(dx);
        let r = dx.hypot(dy).max(16.0);
        let radial_vel = if self.is_fast() { PWR_SPEED_FAST } else { PWR_SPEED_STD };
        self.s.powerups[slot] = PowerUp { active: 1, kind, angle, r, radial_vel };
    }

    fn apply_powerup(&mut self, kind: u32, x: f32, y: f32) {
        self.s.score = self.s.score.saturating_add(50);
        self.s.best = self.s.best.max(self.s.score);
        let col = powerup_color(kind);
        self.fx.burst(&mut self.s.rng, x, y, 14, 110.0, 3.6, 420, col, 0.0);
        self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, col, 0.9, 280, true);
        let label = match kind {
            PWR_MULTI => {
                self.activate_multiball();
                "MULTI x3!"
            }
            PWR_WIDE => {
                self.s.wide_ms = WIDE_DURATION_MS;
                "WIDE PADDLE!"
            }
            PWR_SLOW => {
                self.s.slow_ms = SLOW_DURATION_MS;
                "SLOW BALL!"
            }
            PWR_PIERCE => {
                self.s.pierce_ms = PIERCE_DURATION_MS;
                "PLASMA PIERCE!"
            }
            _ => "BONUS!",
        };
        self.popups.push(label, x, (y - 16.0).max(52.0), 11.0, col, 850);
    }

    fn activate_multiball(&mut self) {
        let src_idx = self
            .s
            .balls
            .iter()
            .position(|b| b.active != 0 && b.docked == 0)
            .or_else(|| self.s.balls.iter().position(|b| b.active != 0));
        let Some(src_idx) = src_idx else {
            return;
        };
        if self.s.balls[src_idx].docked != 0 {
            self.launch_docked_balls();
        }
        let src = self.s.balls[src_idx];
        let base_ang = src.vy.atan2(src.vx);
        let spd = self.base_ball_speed();
        let offsets = [0.42f32, -0.42f32];
        let mut off_i = 0usize;
        for i in 0..MAX_BALLS {
            if self.s.balls[i].active == 0 && off_i < offsets.len() {
                let ang = base_ang + offsets[off_i];
                off_i += 1;
                self.s.balls[i] =
                    Ball { active: 1, docked: 0, x: src.x, y: src.y, vx: ang.cos() * spd, vy: ang.sin() * spd };
                self.trails[i].reset();
                self.trails[i].push(src.x, src.y, 0.0);
            }
        }
    }

    fn add_brick_score(&mut self, brick: &Brick, bx: f32, by: f32, shattered: bool) {
        let ring_pts = match brick.ring_idx {
            0 => 20u32,
            1 => 15,
            _ => 10,
        };
        let armor_pts = if shattered && brick.kind == BRICK_ARMOR { 25 } else { 0 };
        let power_pts = if shattered && brick.kind == BRICK_POWER { 15 } else { 0 };
        self.s.combo = self.s.combo.saturating_add(1);
        let combo_pts = if self.s.combo > 1 { (self.s.combo - 1).min(10) * 10 } else { 0 };
        let pts = ring_pts + armor_pts + power_pts + combo_pts;
        self.s.score = self.s.score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);
        if self.s.combo >= 3 && shattered {
            let txt = format!("+{} x{}", pts, self.s.combo);
            self.popups.push(&txt, bx, by.max(54.0), 10.0, C_GOLD, 650);
        }
    }

    fn step_physics(&mut self, dt_s: f32) -> u32 {
        let mut events = 0u32;
        let num_rings = (self.s.num_rings as usize).min(MAX_RINGS);
        for i in 0..num_rings {
            self.s.ring_angles[i] = wrap_angle(self.s.ring_angles[i] + self.s.ring_omegas[i] * dt_s);
        }

        for b in &mut self.s.bricks {
            if b.flash > 0.0 {
                b.flash = (b.flash - dt_s * 4.5).max(0.0);
            }
        }
        for bm in &mut self.s.bumpers {
            if bm.flash > 0.0 {
                bm.flash = (bm.flash - dt_s * 4.5).max(0.0);
            }
        }

        // Drifting radial power-ups
        let p_half = self.s.paddle_half;
        for idx in 0..MAX_POWERUPS {
            if self.s.powerups[idx].active == 0 {
                continue;
            }
            self.s.powerups[idx].r += self.s.powerups[idx].radial_vel * dt_s;
            let pr = self.s.powerups[idx].r;
            let pang = self.s.powerups[idx].angle;
            let kind = self.s.powerups[idx].kind;

            if (ORBIT_R - PADDLE_HALF_W - 6.0..=ORBIT_R + PADDLE_HALF_W + 6.0).contains(&pr)
                && tween::angle_diff(self.s.paddle_angle, pang).abs() <= p_half + 0.09
            {
                self.s.powerups[idx].active = 0;
                let px = CX + pr * pang.cos();
                let py = CY + pr * pang.sin();
                self.apply_powerup(kind, px, py);
                events |= wg::EV_BLIP;
                continue;
            }
            if pr > ESCAPE_R + 10.0 {
                self.s.powerups[idx].active = 0;
            }
        }

        let target_speed = self.base_ball_speed();
        let dock_r = ORBIT_R - PADDLE_HALF_W - BALL_R - 1.5;
        let paddle_stroke = (self.s.paddle_half - PADDLE_HALF_W / ORBIT_R).max(0.04);
        let center = Vec2::new(CX, CY);

        for bi in 0..MAX_BALLS {
            if self.s.balls[bi].active == 0 {
                continue;
            }
            if self.s.balls[bi].docked != 0 {
                self.s.balls[bi].x = CX + dock_r * self.s.paddle_angle.cos();
                self.s.balls[bi].y = CY + dock_r * self.s.paddle_angle.sin();
                continue;
            }

            let mut pos = Vec2::new(self.s.balls[bi].x, self.s.balls[bi].y);
            let mut vel = Vec2::new(self.s.balls[bi].vx, self.s.balls[bi].vy);
            let spd = vel.len();
            vel = if spd > 1e-4 { vel * (target_speed / spd) } else { Vec2::new(0.0, -target_speed) };

            pos += vel * dt_s;

            // 1. Curved orbiting paddle collision
            if let Some((normal, pen)) =
                circle_vs_arc(pos, BALL_R, ORBIT_R, PADDLE_HALF_W, self.s.paddle_angle, paddle_stroke)
            {
                let rel = pos - center;
                let dist_c = rel.len();
                let moving_out = rel.dot(vel) > 0.0 || vel.dot(normal) < 0.0;
                if dist_c <= ORBIT_R + PADDLE_HALF_W * 0.55 && moving_out {
                    let r_vec = if dist_c > 1e-5 { rel / dist_c } else { Vec2::from_angle(self.s.paddle_angle) };
                    let t_vec = r_vec.perp();
                    if dist_c <= ORBIT_R {
                        pos = center + r_vec * (ORBIT_R - PADDLE_HALF_W - BALL_R - 0.4);
                    } else {
                        pos += normal * (pen + 0.4);
                    }
                    let ball_ang = rel.y.atan2(rel.x);
                    let d_ang = tween::angle_diff(self.s.paddle_angle, ball_ang);
                    let offset_norm = (d_ang / self.s.paddle_half).clamp(-1.0, 1.0);
                    let in_t = vel.dot(t_vec);
                    let spin_kick = (self.s.paddle_ang_vel * ORBIT_R) * 0.22;
                    let max_t = target_speed * 0.87;
                    let out_t = (in_t * 0.52 + offset_norm * target_speed * 0.54 + spin_kick).clamp(-max_t, max_t);
                    let out_r = -(target_speed * target_speed - out_t * out_t).max(0.0).sqrt();
                    vel = r_vec * out_r + t_vec * out_t;

                    self.s.paddle_flash = 1.0;
                    self.s.combo = 0;
                    let hit_pt = center + r_vec * (ORBIT_R - PADDLE_HALF_W);
                    let col = if self.s.wide_ms > 0 { C_PADDLE_WIDE } else { C_PADDLE_BODY };
                    self.fx.burst(&mut self.s.rng, hit_pt.x, hit_pt.y, 7, 85.0, 2.4, 240, col, 0.0);
                    events |= wg::EV_HIT;
                }
            }

            // 2. Rotating obstacle bumpers (Ring 3+)
            for bmi in 0..MAX_BUMPERS {
                if self.s.bumpers[bmi].active == 0 {
                    continue;
                }
                let bm = self.s.bumpers[bmi];
                let ang = wrap_angle(self.s.ring_angles[bm.ring_idx as usize] + bm.base_angle);
                if let Some((normal, pen)) = circle_vs_arc(pos, BALL_R, bm.radius, bm.half_w, ang, bm.half_span) {
                    pos += normal * (pen + 0.35);
                    if vel.dot(normal) < 0.0 {
                        vel = vel.reflect(normal);
                    } else {
                        vel = (vel + normal * 35.0).norm() * target_speed;
                    }
                    self.s.bumpers[bmi].flash = 1.0;
                    self.fx.burst(&mut self.s.rng, pos.x, pos.y, 6, 95.0, 2.2, 220, C_ORANGE, 0.0);
                    events |= wg::EV_HIT;
                    break;
                }
            }

            // 3. Concentric rotating bricks
            let pierce = self.s.pierce_ms > 0;
            let mut best_hit: Option<(usize, Vec2, f32)> = None;
            for idx in 0..MAX_BRICKS {
                let br = self.s.bricks[idx];
                if br.active == 0 || br.hp == 0 {
                    continue;
                }
                let theta = wrap_angle(self.s.ring_angles[br.ring_idx as usize] + br.base_angle);
                if let Some((normal, pen)) = circle_vs_arc(pos, BALL_R, br.radius, br.half_w, theta, br.half_span) {
                    if pierce && br.hp == 1 {
                        // Plasma Pierce slices straight through 1-HP soft bricks!
                        let bx = CX + br.radius * theta.cos();
                        let by = CY + br.radius * theta.sin();
                        self.s.bricks[idx].hp = 0;
                        self.s.bricks[idx].active = 0;
                        self.s.bricks_broken = self.s.bricks_broken.saturating_add(1);
                        self.add_brick_score(&br, bx, by, true);
                        let (bcol, _, _) = brick_palette(br.color_idx);
                        self.fx.burst(&mut self.s.rng, bx, by, 10, 130.0, 2.8, 340, C_BALL_PIERCE, 0.0);
                        self.fx.burst(&mut self.s.rng, bx, by, 6, 95.0, 2.5, 280, bcol, 0.0);
                        if br.kind == BRICK_POWER && br.power_kind != PWR_NONE {
                            self.spawn_powerup(br.power_kind, bx, by);
                        }
                        events |= wg::EV_HIT;
                        continue;
                    }
                    if best_hit.is_none_or(|(_, _, prev_pen)| pen > prev_pen) {
                        best_hit = Some((idx, normal, pen));
                    }
                }
            }

            if let Some((idx, normal, pen)) = best_hit {
                let br = self.s.bricks[idx];
                let theta = wrap_angle(self.s.ring_angles[br.ring_idx as usize] + br.base_angle);
                let bx = CX + br.radius * theta.cos();
                let by = CY + br.radius * theta.sin();

                pos += normal * (pen + 0.35);
                if vel.dot(normal) < 0.0 {
                    vel = vel.reflect(normal);
                } else {
                    vel = (vel + normal * 30.0).norm() * target_speed;
                }

                self.s.bricks[idx].hp = self.s.bricks[idx].hp.saturating_sub(1);
                let shattered = self.s.bricks[idx].hp == 0;
                if shattered {
                    self.s.bricks[idx].active = 0;
                    self.s.bricks_broken = self.s.bricks_broken.saturating_add(1);
                    let col = if br.kind == BRICK_ARMOR {
                        if br.max_hp >= 3 {
                            C_ARMOR_GOLD
                        } else {
                            C_ARMOR_SILVER
                        }
                    } else if br.kind == BRICK_POWER {
                        powerup_color(br.power_kind)
                    } else {
                        brick_palette(br.color_idx).0
                    };
                    self.fx.burst(&mut self.s.rng, bx, by, 11, 125.0, 2.9, 360, col, 0.0);
                    self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 3.0, 16.0, col, 0.85, 240, true);
                    if br.kind == BRICK_POWER && br.power_kind != PWR_NONE {
                        self.spawn_powerup(br.power_kind, bx, by);
                    } else if br.kind == BRICK_ARMOR && self.s.rng.range(0, 6) == 0 {
                        let pk = self.s.rng.range(1, 5) as u32;
                        self.spawn_powerup(pk, bx, by);
                    }
                } else {
                    self.s.bricks[idx].flash = 1.0;
                    self.fx.burst(&mut self.s.rng, pos.x, pos.y, 5, 80.0, 2.0, 200, C_WHITE, 0.0);
                }
                self.add_brick_score(&br, bx, by, shattered);
                events |= wg::EV_HIT;
            }

            // Re-normalize velocity magnitude cleanly
            let cur_len = vel.len();
            if cur_len > 1e-4 {
                vel *= target_speed / cur_len;
            }

            self.s.balls[bi].x = pos.x;
            self.s.balls[bi].y = pos.y;
            self.s.balls[bi].vx = vel.x;
            self.s.balls[bi].vy = vel.y;

            // 4. Ball escape outside ORBIT_R + 18.0
            let dist_c = (pos - center).len();
            if dist_c > ESCAPE_R {
                self.s.balls[bi].active = 0;
                self.trails[bi].reset();
                self.fx.burst(&mut self.s.rng, pos.x, pos.y, 12, 110.0, 3.0, 380, C_ESCAPE_HOT, 0.0);

                if self.active_ball_count() == 0 {
                    self.s.lives = self.s.lives.saturating_sub(1);
                    self.s.combo = 0;
                    self.s.wide_ms = 0;
                    self.s.slow_ms = 0;
                    self.s.pierce_ms = 0;
                    self.s.powerups = [PowerUp::default(); MAX_POWERUPS];
                    self.s.escape_flash = 1.0;
                    self.shake.trigger(7.5, 420);

                    if self.s.lives == 0 {
                        self.s.broken = 1;
                        self.s.best = self.s.best.max(self.s.score);
                        self.popups.push("GAME OVER", CX, CY - 26.0, 14.0, C_ESCAPE_HOT, 1000);
                        if self.s.gameover_emitted == 0 {
                            self.s.gameover_emitted = 1;
                            events |= wg::EV_GAMEOVER | wg::EV_LOSE;
                        }
                        return events;
                    } else {
                        self.popups.push("-1 LIFE", CX, CY + 28.0, 12.0, C_ESCAPE_HOT, 850);
                        self.dock_ball_on_paddle();
                        events |= wg::EV_LOSE;
                        return events;
                    }
                }
            }
        }

        // 5. Check Ring clear
        if self.remaining_bricks() == 0 {
            self.s.score = self.s.score.saturating_add(RING_CLEAR_BONUS);
            self.s.best = self.s.best.max(self.s.score);
            self.s.ring = self.s.ring.saturating_add(1);
            let next_ring = self.s.ring;
            self.fx.burst(&mut self.s.rng, CX, CY, 28, 170.0, 4.2, 620, C_GOLD, 0.0);
            self.fx.emit(CX, CY, 0.0, 0.0, 0.0, 0.0, 12.0, 95.0, C_BALL_CYAN, 0.9, 440, true);
            let label = format!("RING {}! +{}", next_ring, RING_CLEAR_BONUS);
            self.popups.push(&label, CX, CY - 24.0, 13.0, C_GOLD, 1100);
            self.build_ring_fortress(next_ring);
            self.dock_ball_on_paddle();
            events |= wg::EV_LEVEL;
        }

        events
    }

    fn draw_track_and_core(&self, s: &mut Screen) {
        // Outer escape boundary (pulses crimson on life loss or when ball nears perimeter)
        let mut danger = self.s.escape_flash;
        for b in &self.s.balls {
            if b.active != 0 && b.docked == 0 {
                let d = (b.x - CX).hypot(b.y - CY);
                if d > ORBIT_R - 4.0 {
                    danger = danger.max(((d - (ORBIT_R - 4.0)) / 22.0).clamp(0.0, 1.0));
                }
            }
        }
        let esc_col = mix(C_ESCAPE_HOT, C_ESCAPE_RING, danger);
        s.ring(CX, CY, ESCAPE_R, 1.5 + danger * 1.4, esc_col, 0.52 + 0.42 * danger);

        // Dashed orbital paddle track at ORBIT_R
        let dash_n = 24;
        let dash_step = TAU / dash_n as f32;
        for i in 0..dash_n {
            let a0 = i as f32 * dash_step + 0.04;
            let a1 = a0 + dash_step * 0.56;
            draw_arc_clipped(s, (CX, CY), ORBIT_R, (a0, a1), 0.9, C_TRACK_DASH, 0.42);
        }

        // Central fortress reactor core + progress arc
        let total = self.s.total_ring_bricks.max(1) as f32;
        let rem = self.remaining_bricks() as f32;
        let cleared_frac = ((total - rem) / total).clamp(0.04, 1.0);
        s.disc(CX, CY, CORE_R, C_CORE_BG, 0.96);
        s.ring(CX, CY, CORE_R, 1.2, C_HUD_LINE, 0.85);
        s.sector(CX, CY, CORE_R - 3.5, -FRAC_PI_2, -FRAC_PI_2 + cleared_frac * TAU, C_CORE_RIM, 0.25);
        draw_arc_clipped(
            s,
            (CX, CY),
            CORE_R - 3.0,
            (-FRAC_PI_2, -FRAC_PI_2 + cleared_frac * TAU),
            1.4,
            C_CORE_RIM,
            0.85,
        );
        let ring_txt = format!("R{}", self.s.ring);
        s.text_c(&ring_txt, CX, CY, 9.5, C_WHITE, 0.95);
    }

    fn draw_bricks_and_bumpers(&self, s: &mut Screen) {
        let pulse = 0.5 + 0.5 * (self.anim_phase * 5.0).sin();

        for b in &self.s.bricks {
            if b.active == 0 || b.hp == 0 {
                continue;
            }
            let theta = wrap_angle(self.s.ring_angles[b.ring_idx as usize] + b.base_angle);
            let a0 = theta - b.half_span;
            let a1 = theta + b.half_span;
            let (body_base, hi_base, sh_base) = if b.kind == BRICK_ARMOR {
                if b.hp >= 3 {
                    (C_ARMOR_GOLD, hex(0xfff4bc), hex(0x8a5c08))
                } else if b.hp == 2 {
                    (C_ARMOR_SILVER, C_WHITE, hex(0x4b5b6e))
                } else {
                    (hex(0x8899ae), hex(0xdbe8f5), hex(0x3a4654))
                }
            } else if b.kind == BRICK_POWER {
                let pc = powerup_color(b.power_kind);
                (mix(C_WHITE, pc, 0.22 + 0.18 * pulse), C_WHITE, mix(C_BG_BOT, pc, 0.5))
            } else {
                brick_palette(b.color_idx)
            };

            let body = if b.flash > 0.0 { mix(C_WHITE, body_base, b.flash) } else { body_base };
            let hi = if b.flash > 0.0 { C_WHITE } else { hi_base };

            let (x0, y0, x1, y1) = arc_bounds(CX, CY, b.radius, a0, a1, b.half_w + 3.0);
            s.set_clip(x0, y0, x1 - x0, y1 - y0);

            // Soft outer neon halo
            s.arc(CX, CY, b.radius, a0, a1, b.half_w + 1.4, body, 0.22);
            // Main crisp curved brick body
            s.arc(CX, CY, b.radius, a0, a1, b.half_w, body, 1.0);
            // Outer bright bevel highlight & inner shadow rim
            let inset = (b.half_span * 0.25).min(0.05);
            if a1 - a0 > inset * 2.2 {
                s.arc(CX, CY, b.radius + b.half_w * 0.36, a0 + inset, a1 - inset, b.half_w * 0.28, hi, 0.72);
                s.arc(CX, CY, b.radius - b.half_w * 0.42, a0 + inset, a1 - inset, b.half_w * 0.24, sh_base, 0.72);
            }

            // Armor damage cracks / rivets or glowing power-up core
            if b.kind == BRICK_ARMOR {
                let (e0x, e0y) = (CX + b.radius * a0.cos(), CY + b.radius * a0.sin());
                let (e1x, e1y) = (CX + b.radius * a1.cos(), CY + b.radius * a1.sin());
                s.disc(e0x, e0y, 1.4, hi, 0.85);
                s.disc(e1x, e1y, 1.4, hi, 0.85);
                if b.hp < b.max_hp {
                    let (cx0, cy0) = (CX + (b.radius - 4.0) * theta.cos(), CY + (b.radius - 4.0) * theta.sin());
                    let (cx1, cy1) =
                        (CX + (b.radius + 4.0) * (theta + 0.04).cos(), CY + (b.radius + 4.0) * (theta + 0.04).sin());
                    s.line(cx0, cy0, cx1, cy1, 0.9, C_BG_BOT, 0.9);
                }
            } else if b.kind == BRICK_POWER {
                let px = CX + b.radius * theta.cos();
                let py = CY + b.radius * theta.sin();
                s.disc(px, py, 3.3, C_BG_BOT, 0.85);
                s.disc(px, py, 2.2 + 0.6 * pulse, C_WHITE, 0.95);
            }
            s.no_clip();
        }

        // Indestructible obstacle bumpers on Ring 3+
        for bm in &self.s.bumpers {
            if bm.active == 0 {
                continue;
            }
            let theta = wrap_angle(self.s.ring_angles[bm.ring_idx as usize] + bm.base_angle);
            let a0 = theta - bm.half_span;
            let a1 = theta + bm.half_span;
            let col = mix(C_WHITE, C_BUMPER_BODY, bm.flash);
            let rim = mix(C_WHITE, C_BUMPER_GLOW, 0.45 + 0.55 * bm.flash);
            let (x0, y0, x1, y1) = arc_bounds(CX, CY, bm.radius, a0, a1, bm.half_w + 3.0);
            s.set_clip(x0, y0, x1 - x0, y1 - y0);
            s.arc(CX, CY, bm.radius, a0, a1, bm.half_w + 1.5, C_BUMPER_GLOW, 0.25 + 0.3 * bm.flash);
            s.arc(CX, CY, bm.radius, a0, a1, bm.half_w, col, 1.0);
            s.arc(CX, CY, bm.radius, a0, a1, bm.half_w * 0.45, rim, 0.85);
            s.no_clip();
        }
    }

    fn draw_powerups(&self, s: &mut Screen) {
        let spin = self.anim_phase * 4.5;
        for p in &self.s.powerups {
            if p.active == 0 {
                continue;
            }
            let px = CX + p.r * p.angle.cos();
            let py = CY + p.r * p.angle.sin();
            let col = powerup_color(p.kind);
            s.disc_grad(px, py, 10.5, col, col, 0.36, 0.0);
            s.disc(px, py, 6.2, C_BG_BOT, 0.92);
            s.ring(px, py, 6.2, 1.3, col, 0.95);
            draw_arc_clipped(s, (px, py), 8.0, (spin, spin + 2.2), 1.0, C_WHITE, 0.78);
            s.text_c(powerup_tag(p.kind), px, py, 7.5, col, 1.0);
        }
    }

    fn draw_paddle(&self, s: &mut Screen) {
        let p_stroke = (self.s.paddle_half - PADDLE_HALF_W / ORBIT_R).max(0.04);
        let a0 = self.s.paddle_angle - p_stroke;
        let a1 = self.s.paddle_angle + p_stroke;

        let base_col = if self.s.wide_ms > 0 { C_PADDLE_WIDE } else { C_PADDLE_BODY };
        let body = mix(C_WHITE, base_col, self.s.paddle_flash * 0.75);
        let glow = if self.s.wide_ms > 0 { C_PWR_WIDE } else { C_PADDLE_GLOW };

        let (x0, y0, x1, y1) = arc_bounds(CX, CY, ORBIT_R, a0, a1, PADDLE_HALF_W + 5.0);
        s.set_clip(x0, y0, x1 - x0, y1 - y0);
        s.arc(CX, CY, ORBIT_R, a0, a1, PADDLE_HALF_W + 3.2, glow, 0.34 + 0.28 * self.s.paddle_flash);
        s.arc(CX, CY, ORBIT_R, a0, a1, PADDLE_HALF_W, body, 1.0);
        s.arc(CX, CY, ORBIT_R - PADDLE_HALF_W * 0.35, a0 + 0.02, a1 - 0.02, PADDLE_HALF_W * 0.32, C_PADDLE_EDGE, 0.85);
        s.no_clip();

        // Thruster endcaps
        let (t0x, t0y) = (CX + ORBIT_R * a0.cos(), CY + ORBIT_R * a0.sin());
        let (t1x, t1y) = (CX + ORBIT_R * a1.cos(), CY + ORBIT_R * a1.sin());
        s.disc(t0x, t0y, 2.4, C_GOLD, 0.95);
        s.disc(t1x, t1y, 2.4, C_GOLD, 0.95);
    }

    fn draw_balls(&self, s: &mut Screen) {
        let pierce = self.s.pierce_ms > 0;
        let main_col = if pierce { C_BALL_PIERCE } else { C_BALL_CYAN };
        let core_col = if pierce { C_BALL_PIERCE_CORE } else { C_BALL_CORE };

        for (i, b) in self.s.balls.iter().enumerate() {
            if b.active == 0 {
                continue;
            }
            if b.docked == 0 {
                self.trails[i].draw(s, BALL_R * 0.88, main_col, 0.72);
            } else {
                // Dotted inward aim guide while ball is docked on the paddle
                let spin = (self.s.paddle_ang_vel * 0.055).clamp(-0.34, 0.34);
                let cant = if spin.abs() < 0.04 { 0.14 } else { spin };
                let aim_ang = self.s.paddle_angle + PI + cant;
                for step in 1..=4 {
                    let dist = 9.0 * step as f32;
                    let ax = b.x + aim_ang.cos() * dist;
                    let ay = b.y + aim_ang.sin() * dist;
                    s.disc(ax, ay, 1.4, C_GOLD, 0.85 - step as f32 * 0.16);
                }
            }
            s.disc_grad(b.x, b.y, BALL_R * 2.3, main_col, main_col, 0.38, 0.0);
            s.disc(b.x, b.y, BALL_R, main_col, 1.0);
            s.disc(b.x - 1.0, b.y - 1.0, BALL_R * 0.52, core_col, 0.95);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let best = self.best();
        let mode_label = if self.is_fast() { "FAST" } else { "STD" };
        let mode_col = if self.is_fast() { C_ORANGE } else { C_BALL_CYAN };

        // Compact top HUD card leaving room on the right for the Restart button
        s.rect(6.0, 6.0, 256.0, 34.0, 6.0, C_HUD_BG, 0.9);
        s.rect_outline(6.0, 6.0, 256.0, 34.0, 6.0, 0.9, C_HUD_LINE, 0.85);

        let ring_str = format!("RING {}", self.s.ring);
        let score_str = format!("SCORE {}", self.s.score);
        let best_str = format!("BEST {}", best);
        s.text(&ring_str, 13.0, 16.0, 9.5, C_BALL_CYAN, 1.0);
        s.text(&score_str, 74.0, 16.0, 9.5, C_WHITE, 1.0);
        s.text_r(&best_str, 255.0, 16.0, 8.8, C_GOLD, 0.95);

        let bricks_str = format!("BRICKS {}", self.s.bricks_broken);
        s.text(&bricks_str, 13.0, 31.0, 8.5, C_PWR_WIDE, 0.95);

        s.rect(104.0, 24.5, 42.0, 13.0, 4.0, mode_col, 0.22);
        s.rect_outline(104.0, 24.5, 42.0, 13.0, 4.0, 0.65, mode_col, 0.8);
        s.text_c(mode_label, 125.0, 31.0, 7.8, mode_col, 1.0);

        s.text("LIVES", 164.0, 31.0, 8.0, C_MUTED, 0.95);
        for i in 0..MAX_LIVES {
            let lx = 212.0 + i as f32 * 14.0;
            let ly = 31.0;
            if i < self.s.lives {
                s.disc(lx, ly, 4.2, C_BALL_CYAN, 1.0);
                s.disc(lx - 1.0, ly - 1.0, 1.8, C_WHITE, 0.9);
            } else {
                s.ring(lx, ly, 4.0, 0.8, C_MUTED, 0.45);
            }
        }

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Active power-up timers tucked cleanly in bottom corners outside the escape ring
        let mut bx = 8.0;
        let pills = [
            (self.s.wide_ms, "WIDE", C_PWR_WIDE),
            (self.s.slow_ms, "SLOW", C_PWR_SLOW),
            (self.s.pierce_ms, "PIERCE", C_PWR_PIERCE),
        ];
        for (ms, name, col) in pills {
            if ms > 0 {
                let sec = (ms + 999) / 1000;
                let txt = format!("{} {}s", name, sec);
                s.rect(bx, STAGE_H - 22.0, 62.0, 16.0, 4.0, C_HUD_BG, 0.88);
                s.rect_outline(bx, STAGE_H - 22.0, 62.0, 16.0, 4.0, 0.8, col, 0.85);
                s.text_c(&txt, bx + 31.0, STAGE_H - 14.0, 7.6, col, 1.0);
                bx += 66.0;
            }
        }

        // Launch prompt or Game Over banner
        let any_docked = self.s.balls.iter().any(|b| b.active != 0 && b.docked != 0);
        if self.s.broken != 0 {
            s.rect(62.0, CY - 16.0, 176.0, 32.0, 7.0, C_HUD_BG, 0.92);
            s.rect_outline(62.0, CY - 16.0, 176.0, 32.0, 7.0, 1.1, C_ESCAPE_HOT, 0.95);
            s.text_c("GAME OVER - PRESS R", CX, CY, 10.5, C_GOLD, 1.0);
        } else if any_docked && self.s.launched_once == 0 {
            s.rect(42.0, 276.0, 216.0, 34.0, 7.0, C_HUD_BG, 0.88);
            s.rect_outline(42.0, 276.0, 216.0, 34.0, 7.0, 0.9, C_BALL_CYAN, 0.8);
            s.text_c("CLICK OR SPACE TO LAUNCH", CX, 287.0, 8.8, C_WHITE, 1.0);
            s.text_c("MOUSE / LEFT & RIGHT TO ORBIT", CX, 300.0, 7.6, C_BALL_CYAN, 0.95);
        } else if any_docked {
            s.rect(80.0, 284.0, 140.0, 20.0, 5.0, C_HUD_BG, 0.86);
            s.rect_outline(80.0, 284.0, 140.0, 20.0, 5.0, 0.85, C_GOLD, 0.85);
            s.text_c("SPACE / CLICK TO LAUNCH", CX, 294.0, 8.0, C_GOLD, 1.0);
        }

        // Portrait extra framing when tall screen leaves headroom below/above stage
        if vy1 > STAGE_H + 30.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_HUD_LINE, 0.55);
            s.rect(12.0, STAGE_H + 14.0, STAGE_W - 24.0, 44.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(12.0, STAGE_H + 14.0, STAGE_W - 24.0, 44.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text("DRAG TO ORBIT  •  TAP TO LAUNCH", 24.0, STAGE_H + 29.0, 9.0, C_WHITE, 0.95);
            s.text(&time_str, 24.0, STAGE_H + 45.0, 8.8, C_GOLD, 0.95);
            s.text_r(mode_label, STAGE_W - 24.0, STAGE_H + 45.0, 8.8, mode_col, 0.95);
        }
        if vy0 < -30.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_HUD_LINE, 0.55);
            s.text_c("BREAKOUT 360", CX, -18.0, 12.5, C_BALL_CYAN, 0.95);
        }

        // Wide landscape side wings
        if vx0 < -92.0 && vx1 > STAGE_W + 92.0 {
            s.rect(vx0 + 10.0, 68.0, (-vx0 - 20.0).min(110.0), 152.0, 8.0, C_HUD_BG, 0.78);
            s.rect_outline(vx0 + 10.0, 68.0, (-vx0 - 20.0).min(110.0), 152.0, 8.0, 0.8, C_HUD_LINE, 0.7);
            let lx = vx0 + 18.0;
            s.text("POWER-UPS", lx, 84.0, 8.5, C_GOLD, 0.95);
            s.text("M  MULTI x3", lx, 106.0, 8.0, C_PWR_MULTI, 0.95);
            s.text("W  WIDE ARC", lx, 124.0, 8.0, C_PWR_WIDE, 0.95);
            s.text("S  SLOW BALL", lx, 142.0, 8.0, C_PWR_SLOW, 0.95);
            s.text("P  PIERCE", lx, 160.0, 8.0, C_PWR_PIERCE, 0.95);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text(&time_str, lx, 194.0, 8.5, C_WHITE, 0.9);
        }
    }
}

impl Game for Breakout360 {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Breakout360 {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trails: [Trail::new(), Trail::new(), Trail::new()],
            anim_phase: 0.0,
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
        self.build_ring_fortress(1);
        self.dock_ball_on_paddle();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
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
        self.anim_phase = (self.anim_phase + dt_s) % TAU;

        if self.s.broken != 0 {
            self.s.ptr_launch = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        // Decay transient flashes & power-up timers
        self.s.paddle_flash = (self.s.paddle_flash - dt_s * 3.8).max(0.0);
        self.s.escape_flash = (self.s.escape_flash - dt_s * 2.5).max(0.0);
        if self.s.wide_ms > 0 {
            self.s.wide_ms = (self.s.wide_ms - dt_ms).max(0);
        }
        if self.s.slow_ms > 0 {
            self.s.slow_ms = (self.s.slow_ms - dt_ms).max(0);
        }
        if self.s.pierce_ms > 0 {
            self.s.pierce_ms = (self.s.pierce_ms - dt_ms).max(0);
        }
        self.s.paddle_half = tween::damp(self.s.paddle_half, self.target_paddle_half(), 10.0, dt_ms);

        // 360° paddle orbit control (keyboard LEFT/RIGHT or smooth pointer atan2)
        let prev_ang = self.s.paddle_angle;
        let key_left = (input.held & wg::LEFT) != 0;
        let key_right = (input.held & wg::RIGHT) != 0;
        if key_left ^ key_right {
            self.s.ptr_aim = 0;
            let dir = if key_right { 1.0 } else { -1.0 };
            self.s.paddle_angle = wrap_angle(self.s.paddle_angle + dir * PADDLE_KEY_SPEED * dt_s);
            self.s.paddle_target = self.s.paddle_angle;
        } else if self.s.ptr_aim != 0 {
            let diff = tween::angle_diff(self.s.paddle_angle, self.s.paddle_target);
            let k = 1.0 - (-28.0 * dt_s).exp();
            self.s.paddle_angle = wrap_angle(self.s.paddle_angle + diff * k);
        }
        let delta_ang = tween::angle_diff(prev_ang, self.s.paddle_angle);
        let inst_vel = (delta_ang / dt_s.max(1e-4)).clamp(-10.0, 10.0);
        self.s.paddle_ang_vel = tween::damp(self.s.paddle_ang_vel, inst_vel, 18.0, dt_ms);

        let mut events = 0u32;
        let want_launch = (input.pressed & wg::A) != 0 || self.s.ptr_launch != 0;
        if self.s.ptr_launch != 0 && self.s.ptr_aim != 0 && self.s.balls.iter().any(|b| b.active != 0 && b.docked != 0)
        {
            self.s.paddle_angle = self.s.paddle_target;
        }
        self.s.ptr_launch = 0;

        if want_launch && self.launch_docked_balls() {
            events |= wg::EV_BLIP;
        }

        if self.s.launched_once != 0 {
            self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        }

        // Substep physics to keep displacement <= ~2.5 px per substep (anti-tunneling)
        let max_step = (self.base_ball_speed() * dt_s / 2.4).ceil().max(1.0) as usize;
        let substeps = max_step.clamp(((dt_ms + 7) / 8).max(1) as usize, 24);
        let sub_dt_s = dt_s / substeps as f32;

        for _ in 0..substeps {
            let ev = self.step_physics(sub_dt_s);
            events |= ev;
            if self.s.broken != 0 || (ev & (wg::EV_LOSE | wg::EV_LEVEL)) != 0 {
                break;
            }
        }

        // Record motion trails for active flying balls
        for (i, b) in self.s.balls.iter().enumerate() {
            if b.active != 0 && b.docked == 0 {
                self.trails[i].push(b.x, b.y, 2.2);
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
            if self.s.broken == 0 {
                self.s.ptr_down = 1;
                self.s.ptr_launch = 1;
            }
        }
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.ptr_down = 0;
        }
        if p.inside && self.s.broken == 0 && self.hover_icon.is_none() {
            let dx = p.x - CX;
            let dy = p.y - CY;
            if dx * dx + dy * dy > 16.0 {
                self.s.paddle_target = dy.atan2(dx);
                self.s.ptr_aim = 1;
            }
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
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
            s.disc_grad(CX, CY, 168.0, C_BG_MID, C_BG_BOT, 0.72, 0.0);

            // Cyber-space Cartesian grid
            let mut gx = (bx0 / 30.0).floor() * 30.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.35, C_GRID, 0.35);
                gx += 30.0;
            }
            let mut gy = (by0 / 30.0).floor() * 30.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.35, C_GRID, 0.35);
                gy += 30.0;
            }

            // Concentric radar rings & 8 radial crosshair spokes
            for &rr in &[32.0, 56.0, 82.0, 106.0, ORBIT_R] {
                s.ring(CX, CY, rr, 0.55, C_RADAR_RING, 0.45);
            }
            for k in 0..8 {
                let ang = k as f32 * (TAU / 8.0);
                let (c, sn) = (ang.cos(), ang.sin());
                s.line(CX + c * 20.0, CY + sn * 20.0, CX + c * ESCAPE_R, CY + sn * ESCAPE_R, 0.4, C_RADAR_RING, 0.36);
            }

            // Subtle deterministic star specks in outer corners
            let mut star_rng = Rng::new(0x360F_A110);
            for _ in 0..36 {
                let sx = bx0 + star_rng.float() * (bx1 - bx0);
                let sy = by0 + star_rng.float() * (by1 - by0);
                if (sx - CX).hypot(sy - CY) > ESCAPE_R + 10.0 {
                    let sr = 0.7 + star_rng.float() * 0.9;
                    let col = if star_rng.range(0, 3) == 0 { C_BALL_CYAN } else { C_WHITE };
                    s.disc(sx, sy, sr, col, 0.35);
                }
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_track_and_core(s);
            self.draw_bricks_and_bumpers(s);
            self.draw_powerups(s);
            self.draw_paddle(s);
            self.draw_balls(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.broken == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.broken != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.ring as i32,
            1 => self.s.bricks_broken as i32,
            2 => self.s.lives as i32,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION || !(0..=1).contains(&self.s.opt[0]) {
            return false;
        }
        if self.s.elapsed_ms < 0
            || self.s.gameover_emitted > 1
            || self.s.broken > 1
            || self.s.launched_once > 1
            || self.s.ring == 0
            || self.s.ring > 999
            || self.s.num_rings == 0
            || self.s.num_rings > MAX_RINGS as u32
            || self.s.total_ring_bricks > MAX_BRICKS as u32
            || self.s.lives > MAX_LIVES
            || self.s.combo > 10_000
            || self.s.wide_ms < 0
            || self.s.wide_ms > 60_000
            || self.s.slow_ms < 0
            || self.s.slow_ms > 60_000
            || self.s.pierce_ms < 0
            || self.s.pierce_ms > 60_000
            || self.s.ptr_down > 1
            || self.s.ptr_aim > 1
            || self.s.ptr_launch > 1
        {
            return false;
        }
        if self.s.gameover_emitted != 0 && self.s.broken == 0 {
            return false;
        }
        if self.s.broken != 0 && self.s.lives > 0 {
            return false;
        }

        let scalars = [
            self.s.paddle_angle,
            self.s.paddle_target,
            self.s.paddle_ang_vel,
            self.s.paddle_half,
            self.s.paddle_flash,
            self.s.escape_flash,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.paddle_angle.abs() > 10.0
            || self.s.paddle_target.abs() > 10.0
            || self.s.paddle_ang_vel.abs() > 50.0
            || !(0.05..=1.5).contains(&self.s.paddle_half)
            || !(0.0..=5.0).contains(&self.s.paddle_flash)
            || !(0.0..=5.0).contains(&self.s.escape_flash)
        {
            return false;
        }
        for (&a, &w) in self.s.ring_angles.iter().zip(self.s.ring_omegas.iter()) {
            if !a.is_finite() || !w.is_finite() || a.abs() > 10.0 || w.abs() > 20.0 {
                return false;
            }
        }
        for b in &self.s.bricks {
            if b.active > 1
                || b.ring_idx >= MAX_RINGS as u32
                || b.hp > 10
                || b.max_hp > 10
                || b.kind > 3
                || b.power_kind > 4
                || !b.radius.is_finite()
                || !b.half_w.is_finite()
                || !b.base_angle.is_finite()
                || !b.half_span.is_finite()
                || !b.flash.is_finite()
            {
                return false;
            }
            if b.active != 0
                && (b.hp == 0
                    || b.hp > b.max_hp
                    || !(10.0..=ORBIT_R).contains(&b.radius)
                    || !(1.0..=20.0).contains(&b.half_w)
                    || !(0.01..=2.0).contains(&b.half_span)
                    || b.base_angle.abs() > 10.0
                    || b.flash < 0.0)
            {
                return false;
            }
        }
        for b in &self.s.balls {
            if b.active > 1
                || b.docked > 1
                || !b.x.is_finite()
                || !b.y.is_finite()
                || !b.vx.is_finite()
                || !b.vy.is_finite()
            {
                return false;
            }
            if b.active != 0 && ((b.x - CX).hypot(b.y - CY) > 300.0 || b.vx.hypot(b.vy) > 700.0) {
                return false;
            }
        }
        for p in &self.s.powerups {
            if p.active > 1 || p.kind > 4 || !p.angle.is_finite() || !p.r.is_finite() || !p.radial_vel.is_finite() {
                return false;
            }
            if p.active != 0 && (p.kind == 0 || p.r < 0.0 || p.r > 300.0 || p.radial_vel < 0.0 || p.radial_vel > 400.0)
            {
                return false;
            }
        }
        for bm in &self.s.bumpers {
            if bm.active > 1
                || bm.ring_idx >= MAX_RINGS as u32
                || !bm.radius.is_finite()
                || !bm.half_w.is_finite()
                || !bm.base_angle.is_finite()
                || !bm.half_span.is_finite()
                || !bm.flash.is_finite()
            {
                return false;
            }
            if bm.active != 0
                && (!(10.0..=ORBIT_R).contains(&bm.radius)
                    || !(0.5..=20.0).contains(&bm.half_w)
                    || !(0.01..=2.0).contains(&bm.half_span)
                    || bm.base_angle.abs() > 10.0)
            {
                return false;
            }
        }

        self.s.ptr_down = 0;
        self.s.ptr_launch = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        for t in &mut self.trails {
            t.reset();
        }
        self.hover_icon = None;
        true
    }
}

wg::game!(Breakout360);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn plan_to_px(px: f32, py: f32) -> (i32, i32) {
        let sw = wg_w() as f32;
        let sh = wg_h() as f32;
        let k = (sw / STAGE_W).min(sh / STAGE_H);
        let ox = (sw - STAGE_W * k) * 0.5;
        let oy = (sh - STAGE_H * k) * 0.5;
        ((ox + px * k).round() as i32, (oy + py * k).round() as i32)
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
    fn init_and_standard_vs_fast_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 3);
        assert_eq!(wg_stat(3), -1);

        // Idle frames leave ball docked & score 0
        for _ in 0..12 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 3);

        // Compare ball velocity in Standard vs Fast after launch
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        let std_spd = {
            let b = &WG_GAME.get().game.s.balls[0];
            b.vx.hypot(b.vy)
        };

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let ev_fast = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_fast & wg::EV_BLIP as i32, 0);
        let fast_spd = {
            let b = &WG_GAME.get().game.s.balls[0];
            b.vx.hypot(b.vy)
        };
        assert!(fast_spd > std_spd, "fast speed {fast_spd} should exceed standard {std_spd}");
    }

    #[test]
    fn paddle_orbit_launch_brick_shatter_and_ring_clear() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        let a_init = WG_GAME.get().game.s.paddle_angle;
        for _ in 0..8 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let a_right = WG_GAME.get().game.s.paddle_angle;
        assert!(tween::angle_diff(a_init, a_right) > 0.1, "RIGHT should orbit paddle CW");

        for _ in 0..16 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let a_left = WG_GAME.get().game.s.paddle_angle;
        assert!(tween::angle_diff(a_right, a_left) < -0.2, "LEFT should orbit paddle CCW");

        // Aim pointer at right side (angle ~ 0) and verify smooth tracking
        let (mx, my) = plan_to_px(CX + 120.0, CY);
        wg_mouse(mx, my, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let a_ptr = WG_GAME.get().game.s.paddle_angle;
        assert!(a_ptr.abs() < 0.2, "pointer at right should aim paddle near 0 rad, got {a_ptr}");

        // Launch ball inward and step until bricks shatter
        wg_frame(wg::A as i32, 16);
        let mut hit_ev = 0;
        for _ in 0..60 {
            hit_ev |= wg_frame(0, 16);
        }
        assert_ne!(hit_ev & wg::EV_HIT as i32, 0, "expected EV_HIT on brick collision");
        assert!(wg_score() > 0, "expected score > 0 after hitting bricks");
        assert!(wg_stat(1) > 0, "expected Bricks stat > 0");

        // Clear all bricks except one soft brick directly ahead of the ball to test Ring clear
        {
            let g = &mut WG_GAME.get().game;
            for b in &mut g.s.bricks {
                b.active = 0;
                b.hp = 0;
            }
            g.s.bricks[0] = Brick {
                active: 1,
                ring_idx: 2,
                hp: 1,
                max_hp: 1,
                kind: BRICK_NORM,
                power_kind: PWR_NONE,
                color_idx: 0,
                radius: 60.0,
                half_w: BRICK_HALF_W,
                base_angle: 0.0,
                half_span: 0.3,
                flash: 0.0,
            };
            g.s.ring_angles = [0.0; MAX_RINGS];
            g.s.ring_omegas = [0.0; MAX_RINGS];
            g.s.balls = [Ball::default(); MAX_BALLS];
            g.s.balls[0] = Ball { active: 1, docked: 0, x: CX + 75.0, y: CY, vx: -160.0, vy: 0.0 };
        }
        let pre_score = wg_score();
        let mut level_ev = 0;
        for _ in 0..20 {
            level_ev |= wg_frame(0, 16);
        }
        assert_ne!(level_ev & wg::EV_LEVEL as i32, 0, "expected EV_LEVEL on clearing ring");
        assert_eq!(wg_stat(0), 2, "expected progression to Ring 2");
        assert!(wg_score() >= pre_score + RING_CLEAR_BONUS, "expected +500 ring bonus");
        assert_eq!(WG_GAME.get().game.s.balls[0].docked, 1, "ball should re-dock for next ring");
    }

    #[test]
    fn ball_escape_loses_lives_and_emits_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(19);
        wg_resize(800, 600);

        let mut lose_count = 0;
        let mut gameover_events = 0;
        for life_round in 0..3 {
            // Aim ball straight outward through top gap while paddle sits at bottom
            {
                let g = &mut WG_GAME.get().game;
                g.s.paddle_angle = FRAC_PI_2;
                g.s.paddle_target = FRAC_PI_2;
                g.s.ptr_aim = 0;
                g.s.balls = [Ball::default(); MAX_BALLS];
                g.s.balls[0] = Ball { active: 1, docked: 0, x: CX, y: CY - 122.0, vx: 0.0, vy: -180.0 };
            }
            for _ in 0..30 {
                let ev = wg_frame(0, 16);
                if ev & wg::EV_LOSE as i32 != 0 {
                    lose_count += 1;
                }
                if ev & wg::EV_GAMEOVER as i32 != 0 {
                    gameover_events += 1;
                    assert_eq!(ev, (wg::EV_GAMEOVER | wg::EV_LOSE) as i32);
                }
                if wg_stat(2) == 2 - life_round {
                    break;
                }
            }
        }
        assert_eq!(lose_count, 3);
        assert_eq!(gameover_events, 1, "expected EV_GAMEOVER | EV_LOSE exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_stat(2), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn powerups_multiball_wide_slow_and_pierce() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(33);
        wg_resize(800, 600);

        // Launch ball then test collecting all 4 power-up types
        wg_frame(wg::A as i32, 16);

        // 1. Wide Paddle
        {
            let g = &mut WG_GAME.get().game;
            g.s.paddle_angle = 0.0;
            g.s.paddle_target = 0.0;
            g.s.ptr_aim = 0;
            g.s.powerups[0] = PowerUp { active: 1, kind: PWR_WIDE, angle: 0.0, r: ORBIT_R - 2.0, radial_vel: 58.0 };
        }
        let ev_w = wg_frame(0, 16);
        assert_ne!(ev_w & wg::EV_BLIP as i32, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(WG_GAME.get().game.s.wide_ms > 0);
        assert!(WG_GAME.get().game.s.paddle_half > PADDLE_BASE_HALF + 0.05);

        // 2. Slow Ball
        {
            let g = &mut WG_GAME.get().game;
            g.s.powerups[0] = PowerUp { active: 1, kind: PWR_SLOW, angle: 0.0, r: ORBIT_R - 2.0, radial_vel: 58.0 };
        }
        wg_frame(0, 16);
        assert!(WG_GAME.get().game.s.slow_ms > 0);
        let slow_spd = {
            let b = &WG_GAME.get().game.s.balls[0];
            b.vx.hypot(b.vy)
        };
        assert!(slow_spd < SPEED_STANDARD * 0.8);

        // 3. Multi-Ball (x3) and losing 1 ball does not lose a life
        {
            let g = &mut WG_GAME.get().game;
            g.s.powerups[0] = PowerUp { active: 1, kind: PWR_MULTI, angle: 0.0, r: ORBIT_R - 2.0, radial_vel: 58.0 };
        }
        wg_frame(0, 16);
        assert_eq!(WG_GAME.get().game.active_ball_count(), 3);
        {
            let g = &mut WG_GAME.get().game;
            g.s.balls[2].x = CX;
            g.s.balls[2].y = CY - ESCAPE_R - 4.0;
            g.s.balls[2].vx = 0.0;
            g.s.balls[2].vy = -120.0;
        }
        let ev_m = wg_frame(0, 16);
        assert_eq!(ev_m & wg::EV_LOSE as i32, 0, "multi-ball escape with other balls left must not lose life");
        assert_eq!(wg_stat(2), 3);
        assert_eq!(WG_GAME.get().game.active_ball_count(), 2);

        // 4. Plasma Pierce slices straight through 1-HP soft brick without reversing vx
        {
            let g = &mut WG_GAME.get().game;
            g.s.pierce_ms = PIERCE_DURATION_MS;
            g.s.bricks = [Brick::default(); MAX_BRICKS];
            g.s.bricks[0] = Brick {
                active: 1,
                ring_idx: 2,
                hp: 1,
                max_hp: 1,
                kind: BRICK_NORM,
                power_kind: PWR_NONE,
                color_idx: 1,
                radius: 60.0,
                half_w: BRICK_HALF_W,
                base_angle: 0.0,
                half_span: 0.35,
                flash: 0.0,
            };
            g.s.bricks[1] = Brick {
                active: 1,
                ring_idx: 1,
                hp: 1,
                max_hp: 1,
                kind: BRICK_NORM,
                power_kind: PWR_NONE,
                color_idx: 0,
                radius: 30.0,
                half_w: BRICK_HALF_W,
                base_angle: PI,
                half_span: 0.35,
                flash: 0.0,
            };
            g.s.ring_angles = [0.0; MAX_RINGS];
            g.s.ring_omegas = [0.0; MAX_RINGS];
            g.s.balls = [Ball::default(); MAX_BALLS];
            g.s.balls[0] = Ball { active: 1, docked: 0, x: CX + 70.0, y: CY, vx: -120.0, vy: 0.0 };
        }
        for _ in 0..12 {
            wg_frame(0, 16);
        }
        let g = &WG_GAME.get().game;
        assert_eq!(g.s.bricks[0].active, 0, "pierce must shatter 1-HP brick");
        assert!(g.s.balls[0].vx < -50.0, "pierce must keep moving inward without bouncing back");
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);
        wg_option(0, 0);
        wg_init(88);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..45 {
            wg_frame(wg::RIGHT as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_ring = wg_stat(0);
        let saved_bricks = wg_stat(1);
        let saved_lives = wg_stat(2);
        assert!(saved_score > 0);

        for _ in 0..40 {
            wg_frame(0, 16);
        }

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_ring);
        assert_eq!(wg_stat(1), saved_bricks);
        assert_eq!(wg_stat(2), saved_lives);

        // 0xFF corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 3);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(2), 3);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..24 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_restart_key_r_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(500) >= 500);

        // Click playfield to launch ball
        let (cx, cy) = plan_to_px(CX + 20.0, CY + 60.0);
        wg_mouse(cx, cy, 1);
        let ev_launch = wg_frame(0, 16);
        wg_mouse(cx, cy, 0);
        assert_ne!(ev_launch & wg::EV_BLIP as i32, 0);
        for _ in 0..40 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);

        // Click top-right Restart button
        let (rx, ry) = plan_to_px(281.0, HUD_BTN_Y);
        wg_mouse(rx, ry, 1);
        let ev_rst = wg_frame(0, 16);
        wg_mouse(rx, ry, 0);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 3);
        assert_eq!(wg_over(), 0);
        assert!(wg_best(-1) >= 500);

        // Restart via 'r' key
        wg_frame(wg::A as i32, 16);
        for _ in 0..35 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 3);
    }
}
