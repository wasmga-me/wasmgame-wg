//! Lunar Lander — native `wasmgame-wg` port decoded from `lunar-lander.swf`
//! (`flash/decoded/lunar-lander/meta.json`, stage `800x600` @ 24 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `scripts/__Packages/Constants.as`: lunar gravity `g = 1.6` m/s^2.
//! - `scripts/__Packages/Lander.as`:
//!   - `massEmpty = 6839` kg, `initialFuel = 816.5` kg (`currentMass = massEmpty + remainingFuel`).
//!   - `maxThrust = 45000` N, `specificI = 3050` m/s (`remainingFuel -= thrust * dt / specificI`).
//!   - `ax = thrust * sin(angle) / currentMass`, `ay = thrust * cos(angle) / currentMass - g`.
//!   - Velocity Verlet step (`x += dt*vx + 0.5*dt^2*ax`, `vx += ax*dt`), angle step `3 deg`,
//!     soft landing `< 2` m/s, hard landing `< 6` m/s, damage/crash `>= 6` m/s (`damageLandingSpeed = 12`),
//!     safe angle tolerance `< 0.2` rad, low-fuel alarm below `10%` of `initialFuel`.
//! - `scripts/frame_1/DoAction.as`: `pixPerMeter = 7`, altitude-triggered view magnification
//!   (`resetView` zooming in on ground approach), `angleLeft`/`angleRight`, thrust & reset (`R`).
//! - `scripts/__Packages/ScoreKeeper.as`: multi-pad landing zones with multiplier tiers (`1x`..`5x`)
//!   and soft/hard landing scoring; `DefineSprite_52` (green/red fuel bar at `10%` cutoff) and
//!   `DefineSprite_55`/`58` (`v_y`/`v_x` signed velocity readouts).

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::circle_vs_seg;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4C4E_4401;
const STAGE_W: f32 = 800.0;
const STAGE_H: f32 = 600.0;

// Authentic physics constants from `Constants.as` and `Lander.as`
const PIX_PER_M: f32 = 7.0;
const LUNAR_G: f32 = 1.6;
const MASS_EMPTY: f32 = 6839.0;
const INITIAL_FUEL: f32 = 816.5;
const MAX_THRUST: f32 = 45000.0;
const FINE_THRUST_FRAC: f32 = 0.36;
const SPECIFIC_I: f32 = 3050.0;
const SOFT_LANDING_SPEED: f32 = 2.0;
const HARD_LANDING_SPEED: f32 = 6.0;
const MAX_SAFE_VX: f32 = 3.5;
const MAX_SAFE_ANGLE: f32 = 0.20;
const ROTATE_RATE: f32 = 1.85;

const FOOT_HALF_W: f32 = 8.5;
const FOOT_Y: f32 = 11.0;

const BASE_LANDING_SCORE: u32 = 100;
const NUM_LEVELS: i32 = 5;
const CELEBRATE_DURATION_MS: i32 = 1200;

const MAX_VERTS: usize = 64;
const MAX_PADS: usize = 5;

const HUD_RIGHT: f32 = 788.0;
const HUD_BTN_Y: f32 = 23.0;

// Palette anchored to `flash/decoded/lunar-lander/meta.json`
const C_SPACE_TOP: u32 = hex(0x000000);
const C_SPACE_BOT: u32 = hex(0x0b1224);
const C_STAR_WHITE: u32 = hex(0xffffff);
const C_STAR_WARM: u32 = hex(0xffff66);
const C_STAR_COOL: u32 = hex(0x9be6ff);
const C_EARTH_BLUE: u32 = hex(0x2d68c4);
const C_EARTH_GLOW: u32 = hex(0x66b3ff);
const C_RIDGE_FAR: u32 = hex(0x141b2d);
const C_RIDGE_RIM: u32 = hex(0x2b3654);

const C_REGOLITH_TOP: u32 = hex(0x7c7143);
const C_REGOLITH_DARK: u32 = hex(0x232015);
const C_CRATER_INNER: u32 = hex(0x16140d);
const C_CRATER_RIM: u32 = hex(0x91834e);
const C_SURFACE_LINE: u32 = hex(0xe0cc76);
const C_KHAKI: u32 = hex(0xab9c5a);

const C_PAD_DECK: u32 = hex(0xcccccc);
const C_PAD_DARK: u32 = hex(0x222630);
const C_GREEN: u32 = hex(0x00ff00);
const C_LIME: u32 = hex(0x66ff00);
const C_DARK_GREEN: u32 = hex(0x009900);
const C_GOLD: u32 = hex(0xffcc00);
const C_GOLD_WARM: u32 = hex(0xffcc66);
const C_AMBER: u32 = hex(0xff9900);
const C_FLAME_OUTER: u32 = hex(0xff6600);
const C_FLAME_YELLOW: u32 = hex(0xffff33);
const C_FLAME_CORE: u32 = hex(0xffff00);
const C_RED: u32 = hex(0xff0000);

const C_CABIN_LIGHT: u32 = hex(0xcccccc);
const C_CABIN_DARK: u32 = hex(0x727c8f);
const C_GLASS: u32 = hex(0x163459);
const C_TRAIL: u32 = hex(0x66ccff);
const C_HUD_BG: u32 = hex(0x060b14);
const C_HUD_BORDER: u32 = hex(0x285a44);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TerrainPt {
    pub x: f32,
    pub y: f32,
}
unsafe impl Plain for TerrainPt {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Pad {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
    pub mult: u32,
    pub landed: u32,
}
unsafe impl Plain for Pad {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub landings: u32,
    pub elapsed_ms: i32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub celebrate_ms: i32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub crash_reason: u32,
    pub thrust_level: u32,
    pub side_rcs: i32,
    pub pointer_down: u32,
    pub pointer_pulse: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub fuel: f32,
    pub alt_m: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub cam_zoom: f32,
    pub num_verts: u32,
    pub num_pads: u32,
    pub verts: [TerrainPt; MAX_VERTS],
    pub pads: [Pad; MAX_PADS],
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
            landings: 0,
            elapsed_ms: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            celebrate_ms: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            crash_reason: 0,
            thrust_level: 0,
            side_rcs: 0,
            pointer_down: 0,
            pointer_pulse: 0,
            x: 128.0,
            y: 92.0,
            vx: 0.0,
            vy: 0.0,
            angle: 0.0,
            fuel: INITIAL_FUEL,
            alt_m: 60.0,
            cam_x: STAGE_W * 0.5,
            cam_y: STAGE_H * 0.5,
            cam_zoom: 1.0,
            num_verts: 2,
            num_pads: 1,
            verts: [TerrainPt::default(); MAX_VERTS],
            pads: [Pad::default(); MAX_PADS],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TouchBtn {
    None,
    RotLeft,
    RotRight,
    Thrust,
}

pub struct LunarLander {
    s: Save,
    fx: Particles<128>,
    popups: Popups<6>,
    shake: Shake,
    trail: Trail<64>,
    flame_phase: f32,
    beacon_phase: f32,
    hover_icon: Option<Icon>,
    touch_btn: TouchBtn,
    drag_active: bool,
    drag_origin_x: f32,
    drag_steer: i32,
    portrait: bool,
}

impl Default for LunarLander {
    fn default() -> Self {
        Self::new()
    }
}

struct SectorSpec {
    spawn_x: f32,
    spawn_y: f32,
    spawn_vx: f32,
    spawn_vy: f32,
    nodes: &'static [(f32, f32, u32)], // (x, y, pad_mult_or_0)
}

const SECTORS: [SectorSpec; 5] = [
    // Sector 1: Tranquility Basin
    SectorSpec {
        spawn_x: 128.0,
        spawn_y: 92.0,
        spawn_vx: 2.0,
        spawn_vy: 0.0,
        nodes: &[
            (0.0, 442.0, 0),
            (72.0, 492.0, 0),
            (132.0, 528.0, 0),
            (170.0, 538.0, 1),
            (252.0, 538.0, 0),
            (294.0, 472.0, 0),
            (338.0, 488.0, 2),
            (396.0, 488.0, 0),
            (446.0, 518.0, 0),
            (494.0, 546.0, 3),
            (540.0, 546.0, 0),
            (598.0, 404.0, 0),
            (644.0, 446.0, 0),
            (668.0, 448.0, 5),
            (702.0, 448.0, 0),
            (748.0, 398.0, 0),
            (800.0, 444.0, 0),
        ],
    },
    // Sector 2: Tycho Twin Peaks
    SectorSpec {
        spawn_x: 112.0,
        spawn_y: 88.0,
        spawn_vx: 2.8,
        spawn_vy: 0.4,
        nodes: &[
            (0.0, 396.0, 0),
            (68.0, 468.0, 0),
            (126.0, 526.0, 1),
            (196.0, 526.0, 0),
            (254.0, 362.0, 0),
            (310.0, 422.0, 0),
            (356.0, 440.0, 3),
            (400.0, 440.0, 0),
            (446.0, 356.0, 0),
            (492.0, 512.0, 0),
            (518.0, 550.0, 4),
            (554.0, 550.0, 0),
            (606.0, 462.0, 0),
            (656.0, 492.0, 2),
            (710.0, 492.0, 0),
            (758.0, 412.0, 0),
            (800.0, 452.0, 0),
        ],
    },
    // Sector 3: Copernicus Gorge
    SectorSpec {
        spawn_x: 110.0,
        spawn_y: 84.0,
        spawn_vx: 3.5,
        spawn_vy: 0.7,
        nodes: &[
            (0.0, 352.0, 0),
            (72.0, 418.0, 0),
            (152.0, 446.0, 2),
            (204.0, 446.0, 0),
            (268.0, 336.0, 0),
            (326.0, 476.0, 0),
            (368.0, 556.0, 5),
            (398.0, 556.0, 0),
            (438.0, 456.0, 0),
            (486.0, 414.0, 0),
            (510.0, 414.0, 3),
            (550.0, 414.0, 0),
            (604.0, 476.0, 0),
            (662.0, 522.0, 1),
            (724.0, 522.0, 0),
            (766.0, 448.0, 0),
            (800.0, 408.0, 0),
        ],
    },
    // Sector 4: Kepler Ridges (East-to-West approach)
    SectorSpec {
        spawn_x: 682.0,
        spawn_y: 84.0,
        spawn_vx: -3.8,
        spawn_vy: 0.8,
        nodes: &[
            (0.0, 422.0, 0),
            (52.0, 488.0, 0),
            (84.0, 524.0, 1),
            (144.0, 524.0, 0),
            (198.0, 384.0, 0),
            (246.0, 514.0, 0),
            (274.0, 550.0, 5),
            (302.0, 550.0, 0),
            (346.0, 358.0, 0),
            (402.0, 414.0, 0),
            (426.0, 414.0, 4),
            (460.0, 414.0, 0),
            (518.0, 464.0, 0),
            (580.0, 492.0, 2),
            (630.0, 492.0, 0),
            (704.0, 344.0, 0),
            (754.0, 402.0, 0),
            (800.0, 372.0, 0),
        ],
    },
    // Sector 5: Mare Orientale Citadel
    SectorSpec {
        spawn_x: 108.0,
        spawn_y: 80.0,
        spawn_vx: 4.2,
        spawn_vy: 1.0,
        nodes: &[
            (0.0, 368.0, 0),
            (64.0, 462.0, 0),
            (112.0, 516.0, 1),
            (168.0, 516.0, 0),
            (218.0, 428.0, 0),
            (252.0, 548.0, 3),
            (290.0, 548.0, 0),
            (342.0, 342.0, 0),
            (382.0, 374.0, 5),
            (408.0, 374.0, 0),
            (454.0, 434.0, 0),
            (494.0, 556.0, 0),
            (514.0, 556.0, 4),
            (546.0, 556.0, 0),
            (606.0, 418.0, 0),
            (664.0, 468.0, 2),
            (710.0, 468.0, 0),
            (758.0, 378.0, 0),
            (800.0, 422.0, 0),
        ],
    },
];

fn terrain_y_at(verts: &[TerrainPt], x: f32) -> f32 {
    if verts.is_empty() {
        return 540.0;
    }
    let x = x.clamp(verts[0].x, verts[verts.len() - 1].x);
    for w in verts.windows(2) {
        let (a, b) = (w[0], w[1]);
        if x <= b.x {
            let span = b.x - a.x;
            if span <= 1e-4 {
                return a.y.min(b.y);
            }
            let t = (x - a.x) / span;
            return a.y + (b.y - a.y) * t;
        }
    }
    verts[verts.len() - 1].y
}

impl LunarLander {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn touch_rects(&self) -> (Rect, Rect, Rect) {
        if self.portrait {
            (
                Rect::new(40.0, 728.0, 190.0, 88.0),
                Rect::new(570.0, 728.0, 190.0, 88.0),
                Rect::new(252.0, 728.0, 296.0, 88.0),
            )
        } else {
            (
                Rect::new(14.0, 558.0, 48.0, 32.0),
                Rect::new(70.0, 558.0, 48.0, 32.0),
                Rect::new(684.0, 558.0, 102.0, 32.0),
            )
        }
    }

    fn build_sector(&mut self, level: i32) {
        let lvl = level.clamp(0, NUM_LEVELS - 1);
        let spec = &SECTORS[lvl as usize];
        self.s.level = lvl;
        self.s.x = spec.spawn_x;
        self.s.y = spec.spawn_y;
        self.s.vx = spec.spawn_vx;
        self.s.vy = spec.spawn_vy;
        self.s.angle = 0.0;
        self.s.thrust_level = 0;
        self.s.side_rcs = 0;
        self.s.celebrate_ms = 0;
        self.s.cam_x = STAGE_W * 0.5;
        self.s.cam_y = STAGE_H * 0.5;
        self.s.cam_zoom = 1.0;

        self.s.verts = [TerrainPt::default(); MAX_VERTS];
        self.s.pads = [Pad::default(); MAX_PADS];

        let mut v_len = 0usize;
        let mut p_len = 0usize;

        for i in 0..spec.nodes.len() {
            let (ax, ay, mult) = spec.nodes[i];
            if v_len < MAX_VERTS {
                self.s.verts[v_len] = TerrainPt { x: ax, y: ay };
                v_len += 1;
            }
            if mult > 0 && i + 1 < spec.nodes.len() && p_len < MAX_PADS {
                let (bx, by, _) = spec.nodes[i + 1];
                self.s.pads[p_len] = Pad { x0: ax, x1: bx, y: ay.min(by), mult, landed: 0 };
                p_len += 1;
                continue;
            }
            // Subdivide non-pad slope spans for craggy lunar silhouette
            if i + 1 < spec.nodes.len() {
                let (bx, by, _) = spec.nodes[i + 1];
                let span = bx - ax;
                if span > 44.0 && v_len + 2 < MAX_VERTS {
                    let mid_x = 0.5 * (ax + bx);
                    let jitter = (self.s.rng.float() - 0.5) * 14.0;
                    let mid_y = (0.5 * (ay + by) + jitter).clamp(310.0, 574.0);
                    self.s.verts[v_len] = TerrainPt { x: mid_x, y: mid_y };
                    v_len += 1;
                }
            }
        }

        self.s.num_verts = v_len as u32;
        self.s.num_pads = p_len as u32;
        self.update_altitude();
        self.trail.reset();
        self.trail.push(self.s.x, self.s.y, 2.0);
    }

    fn update_altitude(&mut self) {
        let nv = (self.s.num_verts as usize).min(MAX_VERTS);
        let ground_y = terrain_y_at(&self.s.verts[..nv], self.s.x);
        let foot_y = self.s.y + FOOT_Y;
        self.s.alt_m = ((ground_y - foot_y) / PIX_PER_M).max(0.0);
    }

    fn update_camera(&mut self, dt_ms: i32) {
        let target_zoom = if self.s.celebrate_ms > 0 || self.s.won != 0 {
            2.15
        } else {
            let alt_px = self.s.alt_m * PIX_PER_M;
            if alt_px < 135.0 {
                let t = tween::smoothstep((135.0 - alt_px) / 105.0);
                tween::lerp(1.0, 2.25, t)
            } else {
                1.0
            }
        };
        self.s.cam_zoom = tween::damp(self.s.cam_zoom, target_zoom, 5.5, dt_ms).clamp(1.0, 2.35);

        let half_w = (STAGE_W * 0.5) / self.s.cam_zoom;
        let half_h = (STAGE_H * 0.5) / self.s.cam_zoom;
        let tx = self.s.x.clamp(half_w, STAGE_W - half_w);
        let ty = (self.s.y + 30.0).clamp(half_h, STAGE_H - half_h);
        self.s.cam_x = tween::damp(self.s.cam_x, tx, 7.0, dt_ms).clamp(half_w, STAGE_W - half_w);
        self.s.cam_y = tween::damp(self.s.cam_y, ty, 7.0, dt_ms).clamp(half_h, STAGE_H - half_h);
    }

    fn trigger_crash(&mut self, reason: u32) {
        self.s.over = 1;
        self.s.won = 0;
        self.s.crash_reason = reason;
        self.s.thrust_level = 0;
        self.s.side_rcs = 0;
        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.s.fuel = 0.0;

        let (hx, hy) = (self.s.x.clamp(12.0, STAGE_W - 12.0), self.s.y.clamp(12.0, STAGE_H - 12.0));
        self.fx.burst(&mut self.s.rng, hx, hy, 28, 175.0, 5.5, 680, C_FLAME_OUTER, 45.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 20, 140.0, 4.0, 540, C_FLAME_CORE, 25.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 16, 110.0, 3.2, 820, C_CABIN_LIGHT, 65.0);
        self.fx.emit(hx, hy, 0.0, 0.0, 0.0, 0.0, 5.0, 44.0, C_STAR_WHITE, 0.92, 380, true);
        self.fx.emit(hx, hy, 0.0, 0.0, 0.0, 0.0, 3.0, 30.0, C_RED, 0.85, 320, true);
        self.shake.trigger(8.5, 480);
        let msg = match reason {
            3 => "OUT OF SECTOR!",
            _ => "CRASH!",
        };
        self.popups.push(msg, hx, (hy - 22.0).max(48.0), 15.0, C_RED, 1100);
    }

    fn handle_safe_landing(&mut self, pad_idx: usize, speed: f32) -> u32 {
        let pad = self.s.pads[pad_idx];
        self.s.pads[pad_idx].landed = 1;
        self.s.y = pad.y - FOOT_Y;
        self.s.x = self.s.x.clamp(pad.x0 + FOOT_HALF_W + 1.0, pad.x1 - FOOT_HALF_W - 1.0);
        self.s.vx = 0.0;
        self.s.vy = 0.0;
        self.s.angle = 0.0;
        self.s.thrust_level = 0;
        self.s.side_rcs = 0;
        self.s.alt_m = 0.0;

        let is_soft = speed < SOFT_LANDING_SPEED && self.s.angle.abs() <= 0.14;
        let fuel_bonus = ((self.s.fuel / INITIAL_FUEL) * 150.0).round() as u32;
        let soft_bonus = if is_soft { 100 } else { 0 };
        let lvl_score = fuel_bonus + pad.mult * BASE_LANDING_SCORE + soft_bonus;

        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);
        self.s.landings = self.s.landings.saturating_add(1);
        self.s.last_cleared = self.s.level;
        self.s.last_level_score = lvl_score;

        if self.s.level < NUM_LEVELS - 1 {
            let refuel = if is_soft { 140.0 } else { 80.0 };
            self.s.fuel = (self.s.fuel + refuel).min(INITIAL_FUEL);
        }

        let px = self.s.x;
        let py = pad.y - 6.0;
        let pop_col = if is_soft { C_LIME } else { C_GOLD };
        self.fx.burst(&mut self.s.rng, px, py, 18, 95.0, 3.2, 560, pop_col, 25.0);
        self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, pop_col, 0.85, 340, true);
        if !is_soft {
            self.shake.trigger(3.5, 220);
        }
        let label = if is_soft {
            format!("SOFT {}x +{}", pad.mult, lvl_score)
        } else {
            format!("LANDED {}x +{}", pad.mult, lvl_score)
        };
        self.popups.push(&label, px, (py - 28.0).max(56.0), 14.0, pop_col, 1150);

        if self.s.level >= NUM_LEVELS - 1 {
            self.s.reached = NUM_LEVELS - 1;
            self.s.won = 1;
            self.s.over = 1;
            self.s.gameover_emitted = 1;
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        } else {
            self.s.reached = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
            self.s.celebrate_ms = CELEBRATE_DURATION_MS;
            wg::EV_LEVEL
        }
    }

    fn step_physics(&mut self, dt_s: f32, thrust_lvl: u32, rot_dir: i32) -> u32 {
        if rot_dir != 0 {
            self.s.angle = (self.s.angle + rot_dir as f32 * ROTATE_RATE * dt_s).clamp(-2.35, 2.35);
            self.s.side_rcs = rot_dir;
        } else {
            self.s.side_rcs = 0;
        }

        let active_thrust = if self.s.fuel > 0.0 { thrust_lvl } else { 0 };
        self.s.thrust_level = active_thrust;
        let thrust_n = match active_thrust {
            2 => MAX_THRUST,
            1 => MAX_THRUST * FINE_THRUST_FRAC,
            _ => 0.0,
        };

        let mass = MASS_EMPTY + self.s.fuel;
        let (sin_a, cos_a) = (self.s.angle.sin(), self.s.angle.cos());
        let ax = (thrust_n * sin_a) / mass;
        let ay = LUNAR_G - (thrust_n * cos_a) / mass;

        // Velocity Verlet kinematic update matching `Lander.as`
        let dx_m = self.s.vx * dt_s + 0.5 * ax * dt_s * dt_s;
        let dy_m = self.s.vy * dt_s + 0.5 * ay * dt_s * dt_s;
        self.s.x += dx_m * PIX_PER_M;
        self.s.y += dy_m * PIX_PER_M;
        self.s.vx += ax * dt_s;
        self.s.vy += ay * dt_s;

        if thrust_n > 0.0 {
            let prev_fuel = self.s.fuel;
            self.s.fuel = (self.s.fuel - thrust_n * dt_s / SPECIFIC_I).max(0.0);
            if prev_fuel > INITIAL_FUEL * 0.10 && self.s.fuel <= INITIAL_FUEL * 0.10 {
                self.popups.push("LOW FUEL!", self.s.x, (self.s.y - 24.0).max(52.0), 12.5, C_RED, 950);
            }
        }

        self.update_altitude();
        self.trail.push(self.s.x, self.s.y, 4.5);

        // Emit exhaust particles & lunar dust kickup near ground
        if active_thrust > 0 && self.s.rng.float() < 0.72 {
            let xf = Transform::trs(self.s.x, self.s.y, self.s.angle, 1.0, 1.0);
            let (nx, ny) = xf.apply(0.0, 10.5);
            let dir_x = -sin_a;
            let dir_y = cos_a;
            let spd = if active_thrust == 2 { 115.0 } else { 70.0 };
            let jx = (self.s.rng.float() - 0.5) * 24.0;
            let jy = (self.s.rng.float() - 0.5) * 24.0;
            let col = if self.s.rng.float() < 0.45 { C_FLAME_YELLOW } else { C_FLAME_OUTER };
            self.fx.emit(nx, ny, dir_x * spd + jx, dir_y * spd + jy, 14.0, 2.2, 2.8, 0.4, col, 0.85, 260, false);
            if self.s.alt_m < 8.0 && self.s.rng.float() < 0.55 {
                let dust_vx = (self.s.rng.float() - 0.5) * 90.0;
                self.fx.emit(
                    nx,
                    ny + self.s.alt_m * PIX_PER_M,
                    dust_vx,
                    -18.0 - self.s.rng.float() * 22.0,
                    22.0,
                    2.6,
                    2.0,
                    4.2,
                    C_KHAKI,
                    0.45,
                    320,
                    false,
                );
            }
        }

        // Bounds check
        if self.s.x < 8.0 || self.s.x > STAGE_W - 8.0 || self.s.y < -80.0 {
            self.trigger_crash(3);
            return if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                wg::EV_GAMEOVER | wg::EV_LOSE
            } else {
                0
            };
        }

        // Check pad touchdown first (both landing legs aligned on flat pad)
        let xf = Transform::trs(self.s.x, self.s.y, self.s.angle, 1.0, 1.0);
        let (flx, fly) = xf.apply(-FOOT_HALF_W, FOOT_Y);
        let (frx, fry) = xf.apply(FOOT_HALF_W, FOOT_Y);
        let np = (self.s.num_pads as usize).min(MAX_PADS);
        for i in 0..np {
            let pad = self.s.pads[i];
            let foot_max_y = fly.max(fry);
            if foot_max_y >= pad.y - 0.25 && self.s.y <= pad.y - 4.0 && self.s.vy >= -0.6 {
                let feet_on_pad =
                    flx >= pad.x0 - 1.5 && frx <= pad.x1 + 1.5 && self.s.x >= pad.x0 + 2.0 && self.s.x <= pad.x1 - 2.0;
                if feet_on_pad {
                    let speed = self.s.vx.hypot(self.s.vy);
                    let upright = self.s.angle.abs() <= MAX_SAFE_ANGLE;
                    let safe_vel =
                        self.s.vx.abs() <= MAX_SAFE_VX && self.s.vy <= HARD_LANDING_SPEED && speed < HARD_LANDING_SPEED;
                    if upright && safe_vel {
                        return self.handle_safe_landing(i, speed);
                    } else {
                        self.trigger_crash(1);
                        return if self.s.gameover_emitted == 0 {
                            self.s.gameover_emitted = 1;
                            wg::EV_GAMEOVER | wg::EV_LOSE
                        } else {
                            0
                        };
                    }
                }
            }
        }

        // Check general terrain segment collision
        let nv = (self.s.num_verts as usize).min(MAX_VERTS);
        let verts = &self.s.verts[..nv];
        let body_circles = [(0.0f32, -3.5f32, 5.4f32), (0.0, 3.5, 5.6), (-6.2, 7.2, 2.4), (6.2, 7.2, 2.4)];
        for w in verts.windows(2) {
            let a = Vec2::new(w[0].x, w[0].y);
            let b = Vec2::new(w[1].x, w[1].y);
            for &(lx, ly, r) in &body_circles {
                let (cx, cy) = xf.apply(lx, ly);
                if circle_vs_seg(Vec2::new(cx, cy), r, a, b).is_some() {
                    self.trigger_crash(2);
                    return if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        wg::EV_GAMEOVER | wg::EV_LOSE
                    } else {
                        0
                    };
                }
            }
        }
        if fly >= terrain_y_at(verts, flx) || fry >= terrain_y_at(verts, frx) {
            self.trigger_crash(2);
            return if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                wg::EV_GAMEOVER | wg::EV_LOSE
            } else {
                0
            };
        }

        0
    }

    fn draw_space_bg(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_SPACE_TOP, C_SPACE_BOT, 1.0);

        // Subtle atmospheric horizon glow near the bottom of deep space
        s.rect_grad(bx0, 260.0, bx1 - bx0, 340.0, 0.0, C_SPACE_TOP, hex(0x131d36), 0.35);

        // Distant Crescent Earth in upper-right sky
        let ex = 668.0 - (self.s.level as f32) * 26.0;
        let ey = 96.0 + (self.s.level as f32) * 6.0;
        s.disc_grad(ex, ey, 42.0, C_EARTH_GLOW, C_SPACE_TOP, 0.28, 0.0);
        s.disc(ex, ey, 22.0, C_EARTH_BLUE, 0.95);
        s.disc(ex - 4.0, ey - 5.0, 7.0, hex(0x4b9e6d), 0.55);
        s.disc(ex + 5.0, ey + 4.0, 5.5, hex(0x4b9e6d), 0.45);
        s.arc(ex, ey, 16.0, -2.5, -0.3, 1.8, C_STAR_WHITE, 0.45);
        s.disc(ex + 8.5, ey + 6.0, 20.5, hex(0x040814), 0.96);

        // Starfield spanning full visible viewport (covers tall portrait sky too)
        let mut srng = Rng::new(0x5741_0001u32 ^ ((self.s.level as u32 + 1).wrapping_mul(0x9E37_79B9)));
        let w = (bx1 - bx0).max(STAGE_W);
        let h = (by1 - by0).max(STAGE_H);
        for i in 0..120 {
            let sx = bx0 + srng.float() * w;
            let sy = by0 + srng.float() * h;
            let rad = 0.65 + srng.float() * 1.15;
            let col = match i % 7 {
                0 => C_STAR_WARM,
                1 => C_STAR_COOL,
                2 => C_CABIN_LIGHT,
                _ => C_STAR_WHITE,
            };
            let alpha = 0.45 + srng.float() * 0.55;
            s.disc(sx, sy, rad, col, alpha);
            if i % 19 == 0 {
                s.line(sx - 3.6, sy, sx + 3.6, sy, 0.4, col, 0.55);
                s.line(sx, sy - 3.6, sx, sy + 3.6, 0.4, col, 0.55);
            }
        }
    }

    fn draw_terrain_layers(&self, s: &mut Screen) {
        let (vis_x0, _, vis_x1, vis_y1) = s.visible();
        let bottom_y = vis_y1.max(STAGE_H + 90.0);

        // Distant lunar mountain silhouette with gentle horizontal parallax
        let px_off = (self.s.cam_x - STAGE_W * 0.5) * 0.22;
        let far_top_y = 414.0f32;
        let far_nodes: [(f32, f32); 10] = [
            (-80.0 + px_off, 412.0),
            (40.0 + px_off, 342.0),
            (130.0 + px_off, 388.0),
            (220.0 + px_off, 310.0),
            (325.0 + px_off, 378.0),
            (430.0 + px_off, 298.0),
            (535.0 + px_off, 366.0),
            (635.0 + px_off, 316.0),
            (745.0 + px_off, 362.0),
            (880.0 + px_off, 330.0),
        ];
        for w in far_nodes.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.0 < vis_x0 - 4.0 || a.0 > vis_x1 + 4.0 {
                continue;
            }
            s.poly(&[a, b, (b.0, far_top_y), (a.0, far_top_y)], C_RIDGE_FAR, 0.88);
        }
        if bottom_y > far_top_y {
            s.rect(-80.0 + px_off, far_top_y, 960.0, bottom_y - far_top_y + 1.0, 0.0, C_RIDGE_FAR, 0.88);
        }
        for w in far_nodes.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.0 < vis_x0 - 4.0 || a.0 > vis_x1 + 4.0 {
                continue;
            }
            s.line(a.0, a.1, b.0, b.1, 0.8, C_RIDGE_RIM, 0.55);
        }

        // Main playable lunar crust: per-segment tight triangle + rect base
        let nv = (self.s.num_verts as usize).min(MAX_VERTS);
        let verts = &self.s.verts[..nv];
        let max_ridge_y = verts.iter().map(|v| v.y).fold(320.0f32, f32::max);
        for w in verts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.x < vis_x0 - 4.0 || a.x > vis_x1 + 4.0 {
                continue;
            }
            let y_lo = a.y.max(b.y);
            if (b.y - a.y).abs() > 0.25 {
                let corner = if a.y < b.y { (a.x, y_lo) } else { (b.x, y_lo) };
                s.tri((a.x, a.y), (b.x, b.y), corner, C_REGOLITH_DARK, 1.0);
            }
            if max_ridge_y + 1.0 > y_lo {
                s.rect(a.x, y_lo - 0.4, (b.x - a.x) + 0.4, max_ridge_y + 1.5 - y_lo, 0.0, C_REGOLITH_DARK, 1.0);
            }
        }
        if bottom_y > max_ridge_y {
            s.rect(0.0, max_ridge_y, STAGE_W, bottom_y - max_ridge_y + 1.0, 0.0, C_REGOLITH_DARK, 1.0);
        }

        // Crisp vector surface ridge & upper regolith strata
        let strata_col = mix(C_REGOLITH_TOP, C_REGOLITH_DARK, 0.55);
        for w in verts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.x < vis_x0 - 6.0 || a.x > vis_x1 + 6.0 {
                continue;
            }
            s.line(a.x, a.y + 3.0, b.x, b.y + 3.0, 3.8, strata_col, 1.0);
            s.line(a.x, a.y, b.x, b.y, 1.7, C_KHAKI, 1.0);
            s.line(a.x, a.y, b.x, b.y, 0.85, C_SURFACE_LINE, 1.0);
        }

        // Embedded craters & geological pebbles inside lunar crust
        let craters: [(f32, f32, f32, f32); 7] = [
            (92.0, 562.0, 26.0, 7.5),
            (235.0, 574.0, 32.0, 8.5),
            (355.0, 542.0, 22.0, 6.5),
            (468.0, 568.0, 28.0, 7.5),
            (590.0, 540.0, 24.0, 6.5),
            (694.0, 566.0, 30.0, 8.0),
            (156.0, 588.0, 18.0, 5.0),
        ];
        for (i, &(cx, cy, rx, ry)) in craters.iter().enumerate() {
            if cx + rx < vis_x0 || cx - rx > vis_x1 {
                continue;
            }
            let gy = terrain_y_at(verts, cx);
            let y = cy.max(gy + 18.0 + (i % 3) as f32 * 8.0);
            s.ellipse(cx, y + 1.4, rx, ry, C_CRATER_RIM, 0.36);
            s.ellipse(cx, y, rx, ry, C_CRATER_INNER, 0.78);
        }
    }

    fn draw_world(&self, s: &mut Screen, draw_terrain: bool) {
        if draw_terrain {
            self.draw_terrain_layers(s);
        }

        // Landing pads (1x..5x) with glowing beacons and multiplier plaques
        let pulse = 0.6 + 0.4 * self.beacon_phase.sin();
        let np = (self.s.num_pads as usize).min(MAX_PADS);
        for i in 0..np {
            let p = self.s.pads[i];
            let pw = p.x1 - p.x0;
            let cx = 0.5 * (p.x0 + p.x1);
            let accent = if p.landed != 0 {
                C_GREEN
            } else if p.mult >= 5 {
                C_FLAME_YELLOW
            } else if p.mult >= 3 {
                C_GOLD
            } else {
                C_LIME
            };

            // Guidance column shimmer when unlanded
            if p.landed == 0 {
                s.rect_grad(p.x0 + 3.0, p.y - 26.0, (pw - 6.0).max(4.0), 24.0, 0.0, C_SPACE_TOP, accent, 0.08 * pulse);
            }

            // Pad deck & support struts
            s.rect(p.x0, p.y - 2.5, pw, 6.0, 1.5, C_PAD_DARK, 1.0);
            s.rect(p.x0 + 1.0, p.y - 1.8, (pw - 2.0).max(2.0), 3.4, 1.0, C_PAD_DECK, 0.95);
            s.line(p.x0 + 2.0, p.y - 1.8, p.x1 - 2.0, p.y - 1.8, 0.8, accent, 0.95);

            // End beacons
            for bx in [p.x0 + 2.5, p.x1 - 2.5] {
                s.disc_grad(bx, p.y - 4.5, 6.0, accent, C_SPACE_TOP, 0.45 * pulse, 0.0);
                s.disc(bx, p.y - 4.5, 2.0, accent, 0.98);
            }

            // Multiplier badge below pad
            let label = format!("{}x", p.mult);
            s.rect(cx - 12.0, p.y + 6.0, 24.0, 13.0, 3.5, C_HUD_BG, 0.86);
            s.rect_outline(cx - 12.0, p.y + 6.0, 24.0, 13.0, 3.5, 0.7, accent, 0.85);
            s.text_c(&label, cx, p.y + 12.5, 8.8, accent, 1.0);
        }

        // Trajectory trail
        self.trail.draw(s, 1.7, C_TRAIL, 0.55);

        // Lunar Module
        self.draw_lander(s);

        // Particles & Score popups
        self.fx.draw(s);
        self.popups.draw(s);
    }

    fn draw_lander(&self, s: &mut Screen) {
        if self.s.over != 0 && self.s.won == 0 {
            // Scorched wreckage
            let xf = Transform::trs(self.s.x, self.s.y + 3.0, 0.55, 1.0, 1.0);
            let wreck = [(-7.0, -2.0), (5.0, -4.0), (8.0, 4.0), (-6.0, 5.0)];
            s.fill_poly_xf(&wreck, &xf, hex(0x4b3f31), 0.95);
            s.polyline_xf(&wreck, true, &xf, 0.8, C_FLAME_OUTER, 0.85);
            let glow = xf.apply(0.0, 0.0);
            s.disc_grad(glow.0, glow.1, 10.0, C_FLAME_OUTER, C_SPACE_TOP, 0.4, 0.0);
            return;
        }

        let xf = Transform::trs(self.s.x, self.s.y, self.s.angle, 1.0, 1.0);

        // Main thruster exhaust plume
        if self.s.thrust_level > 0 && self.s.fuel > 0.0 && self.s.over == 0 {
            let scale = if self.s.thrust_level == 2 { 1.0 } else { 0.52 };
            let flick = 0.82 + 0.28 * self.flame_phase.sin().abs();
            let len = (18.0 + 11.0 * flick) * scale;
            let o1 = xf.apply(-3.6, 9.2);
            let o2 = xf.apply(3.6, 9.2);
            let o3 = xf.apply(0.0, 9.2 + len);
            s.tri(o1, o2, o3, C_FLAME_OUTER, 0.90);

            let m1 = xf.apply(-2.5, 9.2);
            let m2 = xf.apply(2.5, 9.2);
            let m3 = xf.apply(0.0, 9.2 + len * 0.72);
            s.tri(m1, m2, m3, C_AMBER, 0.94);

            let c1 = xf.apply(-1.4, 9.2);
            let c2 = xf.apply(1.4, 9.2);
            let c3 = xf.apply(0.0, 9.2 + len * 0.44);
            s.tri(c1, c2, c3, C_FLAME_YELLOW, 0.98);
        }

        // Side RCS attitude puffs
        if self.s.side_rcs != 0 && self.s.over == 0 {
            let f = 0.7 + 0.3 * self.flame_phase.cos().abs();
            if self.s.side_rcs > 0 {
                // Turning clockwise -> left upper RCS pushes right
                let r1 = xf.apply(-6.5, -4.5);
                let r2 = xf.apply(-6.5, -2.5);
                let r3 = xf.apply(-13.5 - 3.0 * f, -3.5);
                s.tri(r1, r2, r3, C_STAR_COOL, 0.88);
            } else {
                let r1 = xf.apply(6.5, -4.5);
                let r2 = xf.apply(6.5, -2.5);
                let r3 = xf.apply(13.5 + 3.0 * f, -3.5);
                s.tri(r1, r2, r3, C_STAR_COOL, 0.88);
            }
        }

        // Landing struts and footpads
        let struts = [
            ((-4.8, 5.0), (-8.5, FOOT_Y)),
            ((4.8, 5.0), (8.5, FOOT_Y)),
            ((-4.0, 6.2), (-6.8, 7.6)),
            ((4.0, 6.2), (6.8, 7.6)),
        ];
        for &(a, b) in &struts {
            let (ax, ay) = xf.apply(a.0, a.1);
            let (bx, by) = xf.apply(b.0, b.1);
            s.line(ax, ay, bx, by, 0.95, C_CABIN_LIGHT, 1.0);
        }
        for &fx in &[-FOOT_HALF_W, FOOT_HALF_W] {
            let (p0x, p0y) = xf.apply(fx - 2.2, FOOT_Y);
            let (p1x, p1y) = xf.apply(fx + 2.2, FOOT_Y);
            s.line(p0x, p0y, p1x, p1y, 1.2, C_SURFACE_LINE, 1.0);
        }

        // Thruster nozzle bell
        let nozzle = [(-2.6, 6.2), (2.6, 6.2), (4.1, 9.6), (-4.1, 9.6)];
        s.fill_poly_xf(&nozzle, &xf, hex(0x454d5e), 1.0);
        s.polyline_xf(&nozzle, true, &xf, 0.55, C_CABIN_LIGHT, 0.8);

        // Gold Kapton-foil descent stage
        let descent = [(-7.0, 1.2), (7.0, 1.2), (6.0, 6.4), (-6.0, 6.4)];
        s.fill_poly_xf(&descent, &xf, C_SURFACE_LINE, 1.0);
        let descent_shade = [(-6.5, 3.6), (6.5, 3.6), (6.0, 6.4), (-6.0, 6.4)];
        s.fill_poly_xf(&descent_shade, &xf, C_KHAKI, 0.92);
        s.polyline_xf(&descent, true, &xf, 0.6, C_GOLD, 0.9);

        // Ascent module hull
        let cabin = [(-4.2, -8.2), (4.2, -8.2), (6.4, -4.0), (6.0, 1.2), (-6.0, 1.2), (-6.4, -4.0)];
        s.fill_poly_xf(&cabin, &xf, C_CABIN_LIGHT, 1.0);
        let cabin_side = [(1.2, -8.2), (4.2, -8.2), (6.4, -4.0), (6.0, 1.2), (1.2, 1.2)];
        s.fill_poly_xf(&cabin_side, &xf, C_CABIN_DARK, 0.72);
        s.polyline_xf(&cabin, true, &xf, 0.6, C_STAR_WHITE, 0.85);

        // Triangular cockpit windows + glint
        let win_l = [(-4.4, -5.8), (-0.8, -5.8), (-1.4, -2.0), (-4.6, -2.6)];
        let win_r = [(0.8, -5.8), (4.4, -5.8), (4.6, -2.6), (1.4, -2.0)];
        s.fill_poly_xf(&win_l, &xf, C_GLASS, 0.96);
        s.fill_poly_xf(&win_r, &xf, C_GLASS, 0.96);
        let glint_l = xf.apply(-3.3, -4.8);
        let glint_r = xf.apply(2.1, -4.8);
        s.disc(glint_l.0, glint_l.1, 0.9, C_STAR_COOL, 0.85);
        s.disc(glint_r.0, glint_r.1, 0.9, C_STAR_COOL, 0.85);

        // Top antenna mast + beacon
        let (ma, mb) = (xf.apply(0.0, -8.2), xf.apply(0.0, -11.8));
        s.line(ma.0, ma.1, mb.0, mb.1, 0.75, C_CABIN_LIGHT, 0.95);
        s.disc(mb.0, mb.1, 1.3, C_GOLD, 0.95);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top telemetry panel
        s.rect(10.0, 8.0, 560.0, 30.0, 7.0, C_HUD_BG, 0.86);
        s.rect_outline(10.0, 8.0, 560.0, 30.0, 7.0, 0.9, C_HUD_BORDER, 0.9);

        let sec_str = format!("SEC {}/{}", self.s.level + 1, NUM_LEVELS);
        let score_str = format!("SCORE {}", self.s.score);
        let alt_str = format!("ALT {}m", self.s.alt_m.round() as i32);
        let vx_str = format!("VX {:+.1}", self.s.vx);
        let vy_str = format!("VY {:+.1}", self.s.vy);

        s.text(&sec_str, 20.0, 23.0, 11.5, C_GOLD, 1.0);
        s.text(&score_str, 90.0, 23.0, 11.5, C_STAR_WHITE, 1.0);

        // Fuel bar with 10% red alarm cutoff matching `DefineSprite_52`
        let fuel_frac = (self.s.fuel / INITIAL_FUEL).clamp(0.0, 1.0);
        let fuel_col = if fuel_frac > 0.10 { C_GREEN } else { C_RED };
        s.text("FUEL", 196.0, 23.0, 10.5, C_CABIN_LIGHT, 0.95);
        s.rect(236.0, 16.0, 74.0, 14.0, 3.5, hex(0x111926), 0.95);
        if fuel_frac > 0.0 {
            s.rect(237.5, 17.5, (71.0 * fuel_frac).max(2.0), 11.0, 2.5, fuel_col, 0.95);
        }
        s.rect_outline(236.0, 16.0, 74.0, 14.0, 3.5, 0.7, C_DARK_GREEN, 0.85);
        let fuel_kg = format!("{}kg", self.s.fuel.round() as i32);
        s.text(&fuel_kg, 316.0, 23.0, 10.5, fuel_col, 1.0);

        s.text(&alt_str, 368.0, 23.0, 10.5, C_STAR_COOL, 1.0);

        let vx_col = if self.s.vx.abs() <= MAX_SAFE_VX { C_LIME } else { C_AMBER };
        let vy_col = if self.s.vy.abs() < SOFT_LANDING_SPEED {
            C_GREEN
        } else if self.s.vy < HARD_LANDING_SPEED {
            C_GOLD
        } else {
            C_RED
        };
        s.text(&vx_str, 444.0, 23.0, 10.5, vx_col, 1.0);
        s.text(&vy_str, 506.0, 23.0, 10.5, vy_col, 1.0);

        // Top-right Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // On-screen touch / mouse buttons
        let (r_left, r_right, r_thrust) = self.touch_rects();
        let draw_btn = |s: &mut Screen, r: Rect, label: &str, active: bool, col: u32| {
            let bg = if active { mix(col, C_HUD_BG, 0.35) } else { C_HUD_BG };
            s.rect(r.x, r.y, r.w, r.h, 8.0, bg, 0.84);
            s.rect_outline(r.x, r.y, r.w, r.h, 8.0, 1.0, col, if active { 1.0 } else { 0.72 });
            let size = if self.portrait { 15.0 } else { 11.5 };
            s.text_c(label, r.x + r.w * 0.5, r.y + r.h * 0.5, size, col, 1.0);
        };
        draw_btn(s, r_left, "<", self.s.side_rcs < 0, C_STAR_COOL);
        draw_btn(s, r_right, ">", self.s.side_rcs > 0, C_STAR_COOL);
        draw_btn(
            s,
            r_thrust,
            "THRUST",
            self.s.thrust_level > 0 && self.s.fuel > 0.0,
            if self.s.fuel > INITIAL_FUEL * 0.10 { C_AMBER } else { C_RED },
        );

        // Status / instructions banners
        if self.s.won != 0 {
            s.rect(210.0, 56.0, 380.0, 44.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(210.0, 56.0, 380.0, 44.0, 9.0, 1.3, C_GOLD, 0.95);
            s.text_c("ALL 5 SECTORS CLEARED!", 400.0, 72.0, 14.0, C_GOLD, 1.0);
            s.text_c("PRESS R TO LAUNCH AGAIN", 400.0, 89.0, 10.5, C_LIME, 0.95);
        } else if self.s.over != 0 {
            s.rect(235.0, 56.0, 330.0, 44.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(235.0, 56.0, 330.0, 44.0, 9.0, 1.3, C_RED, 0.95);
            s.text_c("LANDER LOST!", 400.0, 72.0, 14.0, C_RED, 1.0);
            s.text_c("PRESS R OR RESTART TO RETRY", 400.0, 89.0, 10.5, C_GOLD_WARM, 0.95);
        } else if self.s.celebrate_ms > 0 {
            s.rect(240.0, 56.0, 320.0, 42.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(240.0, 56.0, 320.0, 42.0, 9.0, 1.2, C_LIME, 0.95);
            let msg = format!("SECTOR {} CLEARED!", self.s.level + 1);
            s.text_c(&msg, 400.0, 71.0, 13.0, C_LIME, 1.0);
            s.text_c("PREPARING NEXT SECTOR...", 400.0, 87.0, 10.0, C_GOLD, 0.95);
        } else if self.s.elapsed_ms < 2400 && self.s.landings == 0 {
            s.rect(170.0, 558.0, 460.0, 30.0, 7.0, C_HUD_BG, 0.85);
            s.rect_outline(170.0, 558.0, 460.0, 30.0, 7.0, 0.9, C_SURFACE_LINE, 0.7);
            s.text_c(
                "UP / SPACE TO THRUST - LEFT / RIGHT TO TILT - LAND ON 1x-5x PADS",
                400.0,
                573.0,
                10.0,
                C_STAR_WHITE,
                0.95,
            );
        }

        // Portrait telemetry header & flight deck when viewport has extra vertical headroom
        if vy0 < -45.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.2, C_HUD_BORDER, 0.55);
            s.text_c("LUNAR LANDER", STAGE_W * 0.5, -52.0, 22.0, C_SURFACE_LINE, 0.95);
            let sub = format!("SECTOR {} OF {} - APOLLO DESCENT", self.s.level + 1, NUM_LEVELS);
            s.text_c(&sub, STAGE_W * 0.5, -24.0, 12.5, C_STAR_COOL, 0.9);
        }
        if vy1 > STAGE_H + 50.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.4, C_HUD_BORDER, 0.7);
            s.rect(28.0, STAGE_H + 18.0, STAGE_W - 56.0, 96.0, 10.0, C_HUD_BG, 0.88);
            s.rect_outline(28.0, STAGE_H + 18.0, STAGE_W - 56.0, 96.0, 10.0, 1.1, C_HUD_BORDER, 0.85);

            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let angle_deg = self.s.angle.to_degrees().round() as i32;
            let tilt_str = format!("TILT {:+} deg", angle_deg);
            let land_str = format!("LANDINGS {}", self.s.landings);
            let best_str = format!("BEST {}", self.best());

            s.text("FLIGHT COMPUTER TELEMETRY", 48.0, STAGE_H + 40.0, 13.0, C_GOLD, 0.98);
            s.text_r(&time_str, STAGE_W - 48.0, STAGE_H + 40.0, 13.0, C_STAR_WHITE, 0.95);
            s.text(&tilt_str, 48.0, STAGE_H + 68.0, 12.5, C_STAR_COOL, 0.95);
            s.text(&land_str, 290.0, STAGE_H + 68.0, 12.5, C_LIME, 0.95);
            s.text_r(&best_str, STAGE_W - 48.0, STAGE_H + 68.0, 12.5, C_GOLD_WARM, 0.95);
            s.text("SAFE TOUCHDOWN: VY < 6.0 m/s / SOFT: < 2.0 m/s", 48.0, STAGE_H + 94.0, 11.0, C_CABIN_LIGHT, 0.85);
        }
    }
}

impl Game for LunarLander {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = LunarLander {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
            flame_phase: 0.0,
            beacon_phase: 0.0,
            hover_icon: None,
            touch_btn: TouchBtn::None,
            drag_active: false,
            drag_origin_x: 0.0,
            drag_steer: 0,
            portrait: false,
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
        let start_lvl = self.s.opt[0].clamp(0, NUM_LEVELS - 1);
        let best = self.s.best;
        self.s = Save {
            version: SAVE_VERSION,
            opt: [start_lvl],
            rng: Rng::new(seed),
            best,
            level: start_lvl,
            reached: start_lvl,
            last_cleared: -1,
            last_level_score: 0,
            fuel: INITIAL_FUEL,
            ..Save::default()
        };
        self.build_sector(start_lvl);

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.flame_phase = 0.0;
        self.beacon_phase = 0.0;
        self.hover_icon = None;
        self.touch_btn = TouchBtn::None;
        self.drag_active = false;
        self.drag_origin_x = 0.0;
        self.drag_steer = 0;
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
        self.flame_phase = (self.flame_phase + dt_s * 42.0) % TAU;
        self.beacon_phase = (self.beacon_phase + dt_s * 4.5) % TAU;

        if self.s.over != 0 {
            self.s.pointer_pulse = 0;
            self.s.thrust_level = 0;
            self.s.side_rcs = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        // Brief celebration hold between sectors
        if self.s.celebrate_ms > 0 {
            let skip = self.s.celebrate_ms <= CELEBRATE_DURATION_MS - 350
                && ((input.pressed & (wg::A | wg::UP)) != 0 || self.s.pointer_pulse != 0);
            self.s.pointer_pulse = 0;
            self.s.celebrate_ms = if skip { 0 } else { (self.s.celebrate_ms - dt_ms).max(0) };
            self.update_camera(dt_ms);
            if self.s.celebrate_ms == 0 {
                let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                self.build_sector(next_lvl);
                let msg = format!("SECTOR {}", next_lvl + 1);
                self.popups.push(&msg, self.s.x, self.s.y + 34.0, 14.0, C_GOLD, 950);
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let key_full = (input.held & (wg::UP | wg::A)) != 0 || (input.pressed & (wg::UP | wg::A)) != 0;
        let key_fine = (input.held & wg::B) != 0 || (input.pressed & wg::B) != 0;
        let ptr_thrust =
            (self.s.pointer_down != 0 && self.touch_btn != TouchBtn::RotLeft && self.touch_btn != TouchBtn::RotRight)
                || (self.s.pointer_pulse != 0 && self.touch_btn == TouchBtn::Thrust);
        self.s.pointer_pulse = 0;

        let thrust_lvl = if key_full || ptr_thrust {
            2
        } else if key_fine {
            1
        } else {
            0
        };

        let mut rot_dir = 0i32;
        if (input.held & wg::LEFT) != 0 || self.touch_btn == TouchBtn::RotLeft {
            rot_dir -= 1;
        }
        if (input.held & wg::RIGHT) != 0 || self.touch_btn == TouchBtn::RotRight {
            rot_dir += 1;
        }
        if rot_dir == 0 && self.drag_active {
            rot_dir = self.drag_steer;
        }

        let substeps = ((dt_ms + 15) / 16).max(1);
        let sub_dt = dt_s / substeps as f32;
        for _ in 0..substeps {
            let ev = self.step_physics(sub_dt, thrust_lvl, rot_dir);
            if ev != 0 {
                self.update_camera(dt_ms);
                return ev;
            }
        }
        self.update_camera(dt_ms);
        0
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        let (r_left, r_right, r_thrust) = self.touch_rects();
        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.over == 0 {
                self.s.pointer_down = 1;
                self.s.pointer_pulse = 1;
                if r_left.contains(p.x, p.y) {
                    self.touch_btn = TouchBtn::RotLeft;
                } else if r_right.contains(p.x, p.y) {
                    self.touch_btn = TouchBtn::RotRight;
                } else if r_thrust.contains(p.x, p.y) {
                    self.touch_btn = TouchBtn::Thrust;
                } else {
                    self.touch_btn = TouchBtn::None;
                    self.drag_active = true;
                    self.drag_origin_x = p.x;
                    self.drag_steer = 0;
                }
            }
        }

        if p.held & wg::M_LEFT != 0 && self.s.over == 0 {
            if self.drag_active {
                let dx = p.x - self.drag_origin_x;
                self.drag_steer = if dx < -14.0 {
                    -1
                } else if dx > 14.0 {
                    1
                } else {
                    0
                };
            } else if r_left.contains(p.x, p.y) {
                self.touch_btn = TouchBtn::RotLeft;
            } else if r_right.contains(p.x, p.y) {
                self.touch_btn = TouchBtn::RotRight;
            } else if r_thrust.contains(p.x, p.y) {
                self.touch_btn = TouchBtn::Thrust;
            }
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.pointer_down = 0;
            self.touch_btn = TouchBtn::None;
            self.drag_active = false;
            self.drag_steer = 0;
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
        let (_, _, _, vy1) = s.visible();
        self.portrait = vy1 > STAGE_H + 50.0;

        let static_terrain = self.s.cam_zoom <= 1.001 && !self.shake.busy();
        let mut bg_key = hash(self.s.level as u32 + 1, bytes_of(&self.s.verts));
        bg_key = hash(bg_key, &[static_terrain as u8, self.s.opt[0] as u8]);
        s.background(bg_key, |s| {
            self.draw_space_bg(s);
            if static_terrain {
                self.draw_terrain_layers(s);
            }
        });

        let (ox, oy) = self.shake.offset();
        let inv_z = 1.0 / self.s.cam_zoom.max(1.0);
        s.with_view(self.s.cam_x, self.s.cam_y, self.s.cam_zoom, |s| {
            s.with_offset(ox * inv_z, oy * inv_z, |s| {
                self.draw_world(s, !static_terrain);
            });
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
        let tbtn = self.touch_btn as u8;
        h = hash(h, &[hov, tbtn]);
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

    fn reached(&self) -> i32 {
        self.s.reached.clamp(0, NUM_LEVELS - 1)
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared >= 0 && self.s.last_cleared < NUM_LEVELS {
            Some((self.s.last_cleared, self.s.last_level_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.fuel.round().max(0.0) as i32,
            1 => self.s.landings as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..NUM_LEVELS).contains(&self.s.opt[0])
            || !(0..NUM_LEVELS).contains(&self.s.level)
            || !(self.s.level..NUM_LEVELS).contains(&self.s.reached)
            || !(-1..NUM_LEVELS).contains(&self.s.last_cleared)
        {
            return false;
        }
        if self.s.elapsed_ms < 0
            || self.s.celebrate_ms < 0
            || self.s.celebrate_ms > 5000
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.crash_reason > 3
            || self.s.thrust_level > 2
            || !(-1..=1).contains(&self.s.side_rcs)
            || self.s.pointer_down > 1
            || self.s.pointer_pulse > 1
            || self.s.landings > 10000
        {
            return false;
        }
        let scalars = [
            self.s.x,
            self.s.y,
            self.s.vx,
            self.s.vy,
            self.s.angle,
            self.s.fuel,
            self.s.alt_m,
            self.s.cam_x,
            self.s.cam_y,
            self.s.cam_zoom,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-120.0..=STAGE_W + 120.0).contains(&self.s.x)
            || !(-220.0..=STAGE_H + 120.0).contains(&self.s.y)
            || self.s.vx.abs() > 200.0
            || self.s.vy.abs() > 200.0
            || self.s.angle.abs() > 20.0
            || !(0.0..=INITIAL_FUEL + 1.0).contains(&self.s.fuel)
            || !(0.0..=500.0).contains(&self.s.alt_m)
            || !(0.0..=STAGE_W).contains(&self.s.cam_x)
            || !(0.0..=STAGE_H).contains(&self.s.cam_y)
            || !(0.9..=3.0).contains(&self.s.cam_zoom)
        {
            return false;
        }
        let nv = self.s.num_verts as usize;
        let np = self.s.num_pads as usize;
        if !(2..=MAX_VERTS).contains(&nv) || !(1..=MAX_PADS).contains(&np) {
            return false;
        }
        for i in 0..nv {
            let v = self.s.verts[i];
            if !v.x.is_finite()
                || !v.y.is_finite()
                || !(0.0..=STAGE_W).contains(&v.x)
                || !(200.0..=STAGE_H).contains(&v.y)
            {
                return false;
            }
            if i > 0 && v.x < self.s.verts[i - 1].x {
                return false;
            }
        }
        for i in 0..np {
            let p = self.s.pads[i];
            if !p.x0.is_finite()
                || !p.x1.is_finite()
                || !p.y.is_finite()
                || p.x0 < 0.0
                || p.x1 > STAGE_W
                || p.x1 <= p.x0
                || !(200.0..=STAGE_H).contains(&p.y)
                || !(1..=5).contains(&p.mult)
                || p.landed > 1
            {
                return false;
            }
        }

        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.s.thrust_level = 0;
        self.s.side_rcs = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.trail.push(self.s.x, self.s.y, 2.0);
        self.hover_icon = None;
        self.touch_btn = TouchBtn::None;
        self.drag_active = false;
        self.drag_steer = 0;
        true
    }
}

wg::game!(LunarLander);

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

    fn guide_onto_pad(pad_idx: usize, max_frames: usize) -> i32 {
        for _ in 0..max_frames {
            let (x, y, vx, vy, angle, pad_x, pad_y) = {
                let g = &WG_GAME.get().game.s;
                let p = g.pads[pad_idx.min(g.num_pads as usize - 1)];
                (g.x, g.y, g.vx, g.vy, g.angle, 0.5 * (p.x0 + p.x1), p.y)
            };
            let dx = pad_x - x;
            let dist_y = (pad_y - (y + FOOT_Y)).max(0.0);
            let dist_m = dist_y / PIX_PER_M;
            let t_rem = (dist_m / vy.max(1.8)).clamp(0.4, 7.5);
            let target_vx = ((dx / PIX_PER_M) / t_rem).clamp(-3.5, 3.5);
            let vx_err = target_vx - vx;

            let desired_angle = if dist_y < 22.0 && dx.abs() < 12.0 && vx.abs() < 1.8 {
                0.0
            } else {
                let a = (vx_err * 0.24).clamp(-0.42, 0.42);
                if dist_y < 36.0 {
                    a.clamp(-0.12, 0.12)
                } else {
                    a
                }
            };
            let max_safe_vy = (2.0 * 2.8 * dist_m + 0.85 * 0.85).sqrt().min(5.2);

            let mut btn = 0u32;
            if angle < desired_angle - 0.025 {
                btn |= wg::RIGHT;
            } else if angle > desired_angle + 0.025 {
                btn |= wg::LEFT;
            }
            let horiz_brake = vx_err.abs() > 0.65 && (angle - desired_angle).abs() < 0.14 && dist_y > 55.0 && vy > 0.4;
            if vy > max_safe_vy || (dist_y < 18.0 && vy > 1.1) || horiz_brake {
                btn |= wg::UP;
            }

            let ev = wg_frame(btn as i32, 32);
            if ev != 0 {
                return ev;
            }
        }
        0
    }

    #[test]
    fn init_and_level_picker_options() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for lvl in 0..5 {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(42 + lvl as u32);
            wg_resize(800, 600);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_level_score(), 0);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), INITIAL_FUEL.round() as i32);
            assert_eq!(wg_stat(1), 0);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);
        }
    }

    #[test]
    fn flight_thrust_rotation_and_fuel_consumption() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        let fuel0 = wg_stat(0);
        let (x0, y0) = {
            let s = &WG_GAME.get().game.s;
            (s.x, s.y)
        };

        // Free fall under lunar gravity
        for _ in 0..20 {
            wg_frame(0, 16);
        }
        let y_fall = WG_GAME.get().game.s.y;
        assert!(y_fall > y0, "lander should descend under gravity: {y_fall} > {y0}");
        assert_eq!(wg_stat(0), fuel0, "coasting should not consume fuel");
        assert!(wg_stat(2) > 0);

        // Fire main thruster + rotate right
        for _ in 0..25 {
            wg_frame((wg::UP | wg::RIGHT) as i32, 16);
        }
        let (x1, _y1, ang1) = {
            let s = &WG_GAME.get().game.s;
            (s.x, s.y, s.angle)
        };
        assert!(wg_stat(0) < fuel0, "thrusting must consume fuel");
        assert!(ang1 > 0.1, "RIGHT key must tilt lander clockwise");
        assert!(x1 > x0, "tilted thrust must push lander horizontally");

        // Restart key 'r' resets cleanly
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(0), fuel0);
        assert_eq!(wg_stat(1), 0);
    }

    #[test]
    fn hard_crash_emits_gameover_lose_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(9);
        wg_resize(800, 600);

        let mut hits = 0;
        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..500 {
            let ev = wg_frame(0, 24);
            if ev != 0 {
                assert_eq!(ev, expected);
                hits += 1;
            }
        }
        assert_eq!(hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 24), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn pad_landing_advances_level_and_final_level_wins() {
        let _g = lock_wg();
        // Level 0 landing emits EV_LEVEL, sets cleared=(0, >0), reached=1
        assert_eq!(wg_option(0, 0), 0);
        wg_init(15);
        wg_resize(800, 600);
        let ev0 = guide_onto_pad(0, 1400);
        assert_eq!(ev0, wg::EV_LEVEL as i32, "landing on sector 1 pad must emit EV_LEVEL");
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert!(WG_GAME.get().game.s.cam_zoom > 1.2, "zoom should engage near terrain");

        // Advance past celebration pause into Sector 2
        for _ in 0..60 {
            wg_frame(0, 24);
        }
        assert_eq!(WG_GAME.get().game.s.level, 1);

        // Level 4 (Sector 5) landing emits EV_LEVEL | EV_WIN | EV_GAMEOVER
        assert_eq!(wg_option(0, 4), 4);
        wg_init(25);
        wg_resize(800, 600);
        let ev4 = guide_onto_pad(0, 1400);
        assert_eq!(ev4, (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_cleared(), 4);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_reached(), 4);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_frame(wg::UP as i32, 24), 0);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2);
        wg_init(303);
        wg_resize(800, 600);
        for i in 0..45 {
            let btn = if i % 2 == 0 { wg::UP | wg::LEFT } else { wg::RIGHT };
            wg_frame(btn as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_fuel = wg_stat(0);
        let saved_time = wg_stat(2);
        let saved_reached = wg_reached();
        let saved_x = WG_GAME.get().game.s.x;

        for _ in 0..40 {
            wg_frame(wg::UP as i32, 16);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(0), saved_fuel);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_reached(), saved_reached);
        assert!((WG_GAME.get().game.s.x - saved_x).abs() < 1e-5);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        for _ in 0..15 {
            wg_frame(wg::UP as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(wg::UP as i32, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_restart_and_touch_controls() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(88);
        wg_resize(800, 600);
        wg_frame(0, 0);

        let fuel0 = wg_stat(0);
        assert!(wg_best(420) >= 420);

        // Hold pointer in sky -> fires main thruster & consumes fuel
        wg_mouse(400, 300, 1);
        for _ in 0..12 {
            wg_frame(0, 16);
        }
        wg_mouse(400, 300, 0);
        assert!(wg_stat(0) < fuel0);

        // Hold on-screen '>' rotate right button (70..118, 558..590)
        let ang_before = WG_GAME.get().game.s.angle;
        wg_mouse(94, 574, 1);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        wg_mouse(94, 574, 0);
        assert!(WG_GAME.get().game.s.angle > ang_before + 0.1);

        // Click top-right Restart icon (775, 23)
        wg_mouse(775, 23, 1);
        let ev = wg_frame(0, 0);
        wg_mouse(775, 23, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), fuel0);
        assert_eq!(wg_stat(2), 0);
        assert!(wg_best(-1) >= 420);
    }
}
