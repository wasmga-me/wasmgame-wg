//! Cubefield — native `wasmgame-wg` 3D port decoded from `cubefield.swf`
//! (`flash/decoded/cubefield/meta.json`, stage `400x300` @ 24 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `frame_72/DoAction.as` & `SimpleProjection.as`: stage `400x300`, `cubeSize = 70`,
//!   `GroundHeight = 150`, `FarPlane = 4000`, `NearPlane = -200` (extended to `-460`
//!   for clean portrait aspect sweep), `SimpleProjection(400, 300, 0.3, 0.22)`
//!   equivalent focal `~646` at `z = 0`.
//! - `CubeField.as`: `Speed = 60` ramping via `(SpeedTarget - Speed) / 2` toward
//!   `SpeedTarget = 100 + 15` (`115` Classic Round 1; `+15` per round), `acceleration =
//!   SpeedTarget / 13`, `drag = 0.88`, `shipZ = 200`, `shipHalfWidth = 13`,
//!   `cubeHalfSize = 35`, `invincibleTime = 24` frames (`1.0 s`), camera bank roll
//!   `XVelocity * 25 / acceleration^2` degrees, `generationWidth = (400 / 70) * 12`,
//!   and 4 visual phases (`styleSet`: Classic warm orange/gold/red on grey, Inverted
//!   black & `#00FF00` neon green wireframe, Noir `#000000` cubes on white, Hyper
//!   `#FF326C` magenta with `#FFFFFF` edges).
//! - `IntakePattern.as`, `HallPattern.as`, `Space.as`, `RandomCubes.as`,
//!   `SpecialRandomCubes.as`, `DiamondPattern.as`, `CurvePattern.as`: 16-pattern
//!   corridor/field sequence advancing `round`, `density`, and `patternWidth`.
//! - `frame_72/PlaceObject2_106_12/CLIPACTIONRECORD onClipEvent(enterFrame).as`:
//!   score advances by `SpeedTarget` per 24 fps frame.
//! - `frame_72/PlaceObject2_103_8/CLIPACTIONRECORD onClipEvent(load).as`: ship
//!   positioned around `YTarget = 270`, blinking during spawn invincibility.

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Camera3D, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x4346_0001;
const FLASH_FPS: f32 = 24.0;

const STAGE_W: f32 = 400.0;
const STAGE_H: f32 = 300.0;
const CX: f32 = STAGE_W * 0.5;
const CY: f32 = STAGE_H * 0.5;

const CUBE_SIZE: f32 = 70.0;
const CUBE_HALF: f32 = CUBE_SIZE * 0.5;
const CUBE_CENTER_Y: f32 = 150.0;
const GROUND_Y: f32 = CUBE_CENTER_Y + CUBE_HALF; // 185.0

const FAR_PLANE: f32 = 4000.0;
const NEAR_PLANE: f32 = -460.0;
const CAM_Z: f32 = -646.0;
const CAM_FOCAL: f32 = 646.0;
const CAM_NEAR: f32 = 20.0;

const SHIP_Z: f32 = 200.0;
const SHIP_Y: f32 = 162.0;
const SHIP_SCREEN_Y: f32 = 274.0;
const SHIP_HALF_WIDTH: f32 = 13.0;
const SHIP_NOSE_Z: f32 = SHIP_Z + 44.0;
const SHIP_TAIL_Z: f32 = SHIP_Z - 32.0;

const GEN_WIDTH_CUBES: f32 = (STAGE_W / CUBE_SIZE) * 12.0; // ~68.57
const HALF_GEN_CUBES: i32 = 34;

const DRAG: f32 = 0.88;
const INVINCIBLE_FRAMES: f32 = 24.0;

const MAX_CUBES: usize = 320;
const NUM_PATTERNS: usize = 16;
const NUM_STYLES: usize = 4;

const HUD_RIGHT: f32 = 390.0;
const HUD_BTN_Y: f32 = 18.0;

const PAT_INTAKE: u32 = 0;
const PAT_HALL: u32 = 1;
const PAT_SPACE: u32 = 2;
const PAT_RANDOM: u32 = 3;
const PAT_DIAMOND: u32 = 4;
const PAT_CURVE: u32 = 5;

const C_WHITE: u32 = hex(0xffffff);

#[derive(Clone, Copy)]
struct PatternSpec {
    kind: u32,
    num_gens: u32,
    gen_dist: f32,
    param: f32,
}

const PATTERN_SEQ: [PatternSpec; NUM_PATTERNS] = [
    PatternSpec { kind: PAT_INTAKE, num_gens: 14, gen_dist: 2.0, param: 35.0 },
    PatternSpec { kind: PAT_HALL, num_gens: 18, gen_dist: 1.9, param: 0.0 },
    PatternSpec { kind: PAT_SPACE, num_gens: 6, gen_dist: 1.0, param: 0.0 },
    PatternSpec { kind: PAT_RANDOM, num_gens: 48, gen_dist: 5.0, param: -0.02 },
    PatternSpec { kind: PAT_INTAKE, num_gens: 14, gen_dist: 2.0, param: 35.0 },
    PatternSpec { kind: PAT_DIAMOND, num_gens: 16, gen_dist: 2.0, param: 0.5 },
    PatternSpec { kind: PAT_DIAMOND, num_gens: 20, gen_dist: 2.0, param: 0.5 },
    PatternSpec { kind: PAT_DIAMOND, num_gens: 16, gen_dist: 2.0, param: 0.5 },
    PatternSpec { kind: PAT_SPACE, num_gens: 8, gen_dist: 1.0, param: 0.0 },
    PatternSpec { kind: PAT_RANDOM, num_gens: 32, gen_dist: 5.0, param: 0.0 },
    PatternSpec { kind: PAT_INTAKE, num_gens: 14, gen_dist: 2.0, param: 35.0 },
    PatternSpec { kind: PAT_CURVE, num_gens: 34, gen_dist: 2.0, param: 7.0 },
    PatternSpec { kind: PAT_CURVE, num_gens: 34, gen_dist: 2.0, param: 9.0 },
    PatternSpec { kind: PAT_CURVE, num_gens: 34, gen_dist: 2.0, param: 7.0 },
    PatternSpec { kind: PAT_SPACE, num_gens: 8, gen_dist: 1.0, param: 0.0 },
    PatternSpec { kind: PAT_RANDOM, num_gens: 40, gen_dist: 5.0, param: 0.02 },
];

#[derive(Clone, Copy)]
struct Theme {
    sky_top: u32,
    sky_hor: u32,
    ground_hor: u32,
    ground_near: u32,
    fog: u32,
    grid: u32,
    grid_alpha: f32,
    cube_fills: [u32; 3],
    cube_top_mix: u32,
    cube_side_mix: u32,
    cube_edge: u32,
    ship_hull: u32,
    ship_wing: u32,
    ship_trim: u32,
    ship_shadow: u32,
    hud_bg: u32,
    hud_border: u32,
    hud_text: u32,
    accent: u32,
    burst_a: u32,
    burst_b: u32,
}

const THEMES: [Theme; NUM_STYLES] = [
    // Style 0: Classic Cubefield — crisp grey/off-white horizon with orange/gold/red-orange cubes
    Theme {
        sky_top: hex(0xcfd4dc),
        sky_hor: hex(0xf2eff4),
        ground_hor: hex(0xf0edf2),
        ground_near: hex(0xdcd9e0),
        fog: hex(0xf0edf2),
        grid: hex(0xb5b8c2),
        grid_alpha: 0.45,
        cube_fills: [hex(0xff3600), hex(0xff9900), hex(0xffcc00)],
        cube_top_mix: hex(0xfff4d4),
        cube_side_mix: hex(0x4a1604),
        cube_edge: hex(0x141418),
        ship_hull: hex(0x3a3f4a),
        ship_wing: hex(0x1e222a),
        ship_trim: hex(0xff7b1a),
        ship_shadow: hex(0x525260),
        hud_bg: hex(0x141923),
        hud_border: hex(0x4b5568),
        hud_text: hex(0xffffff),
        accent: hex(0xff9900),
        burst_a: hex(0xff6600),
        burst_b: hex(0xffdd33),
    },
    // Style 1: Inverted Matrix — pitch-black void with #00FF00 wireframe cubes
    Theme {
        sky_top: hex(0x020603),
        sky_hor: hex(0x081e0a),
        ground_hor: hex(0x071a09),
        ground_near: hex(0x020703),
        fog: hex(0x061608),
        grid: hex(0x00b830),
        grid_alpha: 0.42,
        cube_fills: [hex(0x031405), hex(0x041a07), hex(0x020f04)],
        cube_top_mix: hex(0x0a3812),
        cube_side_mix: hex(0x010702),
        cube_edge: hex(0x00ff00),
        ship_hull: hex(0x08260c),
        ship_wing: hex(0x031205),
        ship_trim: hex(0x00ff00),
        ship_shadow: hex(0x00380a),
        hud_bg: hex(0x041206),
        hud_border: hex(0x00cc33),
        hud_text: hex(0xffffff),
        accent: hex(0x00ff00),
        burst_a: hex(0x00ff44),
        burst_b: hex(0xaaffaa),
    },
    // Style 2: Noir Monochrome — stark alabaster sky/ground with jet-black obsidian cubes
    Theme {
        sky_top: hex(0xdce2ea),
        sky_hor: hex(0xffffff),
        ground_hor: hex(0xfbfcfe),
        ground_near: hex(0xd6dce4),
        fog: hex(0xfafbfd),
        grid: hex(0xa6aebc),
        grid_alpha: 0.48,
        cube_fills: [hex(0x101218), hex(0x1c2028), hex(0x080a0e)],
        cube_top_mix: hex(0x464e5c),
        cube_side_mix: hex(0x000000),
        cube_edge: hex(0x000000),
        ship_hull: hex(0x282d38),
        ship_wing: hex(0x0a0c10),
        ship_trim: hex(0xe8eef6),
        ship_shadow: hex(0x646b78),
        hud_bg: hex(0x11141c),
        hud_border: hex(0x667080),
        hud_text: hex(0xffffff),
        accent: hex(0x52a8ff),
        burst_a: hex(0xffffff),
        burst_b: hex(0x909aa8),
    },
    // Style 3: Hyper Phase — electric midnight plum with hot magenta (#FF326C) & white edges
    Theme {
        sky_top: hex(0x12051c),
        sky_hor: hex(0x3b0d48),
        ground_hor: hex(0x320b3d),
        ground_near: hex(0x160722),
        fog: hex(0x2e0a39),
        grid: hex(0xff4da0),
        grid_alpha: 0.42,
        cube_fills: [hex(0xff326c), hex(0xe81e63), hex(0xff4d88)],
        cube_top_mix: hex(0xffb3cb),
        cube_side_mix: hex(0x520828),
        cube_edge: hex(0xffffff),
        ship_hull: hex(0x2b123d),
        ship_wing: hex(0x160722),
        ship_trim: hex(0xff4d94),
        ship_shadow: hex(0x0c0214),
        hud_bg: hex(0x1a0826),
        hud_border: hex(0xff4d94),
        hud_text: hex(0xffffff),
        accent: hex(0xff326c),
        burst_a: hex(0xff326c),
        burst_b: hex(0xffffff),
    },
];

fn lerp_theme(a: &Theme, b: &Theme, t: f32) -> Theme {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.001 {
        return *a;
    }
    if t >= 0.999 {
        return *b;
    }
    Theme {
        sky_top: mix(b.sky_top, a.sky_top, t),
        sky_hor: mix(b.sky_hor, a.sky_hor, t),
        ground_hor: mix(b.ground_hor, a.ground_hor, t),
        ground_near: mix(b.ground_near, a.ground_near, t),
        fog: mix(b.fog, a.fog, t),
        grid: mix(b.grid, a.grid, t),
        grid_alpha: a.grid_alpha + (b.grid_alpha - a.grid_alpha) * t,
        cube_fills: [
            mix(b.cube_fills[0], a.cube_fills[0], t),
            mix(b.cube_fills[1], a.cube_fills[1], t),
            mix(b.cube_fills[2], a.cube_fills[2], t),
        ],
        cube_top_mix: mix(b.cube_top_mix, a.cube_top_mix, t),
        cube_side_mix: mix(b.cube_side_mix, a.cube_side_mix, t),
        cube_edge: mix(b.cube_edge, a.cube_edge, t),
        ship_hull: mix(b.ship_hull, a.ship_hull, t),
        ship_wing: mix(b.ship_wing, a.ship_wing, t),
        ship_trim: mix(b.ship_trim, a.ship_trim, t),
        ship_shadow: mix(b.ship_shadow, a.ship_shadow, t),
        hud_bg: mix(b.hud_bg, a.hud_bg, t),
        hud_border: mix(b.hud_border, a.hud_border, t),
        hud_text: mix(b.hud_text, a.hud_text, t),
        accent: mix(b.accent, a.accent, t),
        burst_a: mix(b.burst_a, a.burst_a, t),
        burst_b: mix(b.burst_b, a.burst_b, t),
    }
}

fn phase_name(style: u32) -> &'static str {
    match style % NUM_STYLES as u32 {
        0 => "CLASSIC",
        1 => "INVERTED",
        2 => "NOIR",
        _ => "HYPER",
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Cube {
    pub x: f32,
    pub z: f32,
    pub alpha: f32,
    pub variant: u8,
    pub active: u8,
    pub counted: u8,
    pub _pad: u8,
}
unsafe impl Plain for Cube {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub dodged: u32,
    pub round: u32,
    pub elapsed_ms: i32,
    pub dead: u32,
    pub gameover_emitted: u32,
    pub style: u32,
    pub prev_style: u32,
    pub pattern_idx: u32,
    pub gen_idx: u32,
    pub pattern_width: u32,
    pub ptr_active: u32,
    pub ptr_swipe_ms: i32,
    pub cam: Camera3D,
    pub speed: f32,
    pub speed_target: f32,
    pub x_vel: f32,
    pub x_offset: f32,
    pub density: f32,
    pub to_next_gen: f32,
    pub invincible_frames: f32,
    pub score_accum: f32,
    pub style_blend: f32,
    pub z_scroll: f32,
    pub ptr_x: f32,
    pub ptr_anchor_x: f32,
    pub ptr_drag_dist: f32,
    pub ptr_swipe_steer: f32,
    pub cubes: [Cube; MAX_CUBES],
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
            dodged: 0,
            round: 0,
            elapsed_ms: 0,
            dead: 0,
            gameover_emitted: 0,
            style: 0,
            prev_style: 0,
            pattern_idx: 0,
            gen_idx: 0,
            pattern_width: 7,
            ptr_active: 0,
            ptr_swipe_ms: 0,
            cam: Camera3D::new([0.0, 0.0, CAM_Z], CAM_FOCAL, CAM_NEAR),
            speed: 60.0,
            speed_target: 115.0,
            x_vel: 0.0,
            x_offset: 0.0,
            density: 0.30,
            to_next_gen: 250.0,
            invincible_frames: INVINCIBLE_FRAMES,
            score_accum: 0.0,
            style_blend: 1.0,
            z_scroll: 0.0,
            ptr_x: CX,
            ptr_anchor_x: CX,
            ptr_drag_dist: 0.0,
            ptr_swipe_steer: 0.0,
            cubes: [Cube::default(); MAX_CUBES],
        }
    }
}

pub struct Cubefield {
    s: Save,
    fx: Particles<96>,
    popups: Popups<4>,
    shake: Shake,
    hover_icon: Option<Icon>,
}

impl Default for Cubefield {
    fn default() -> Self {
        Self::new()
    }
}

impl Cubefield {
    fn is_master(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn max_density(&self) -> f32 {
        if self.is_master() {
            0.85
        } else {
            0.70
        }
    }

    fn min_width(&self) -> u32 {
        if self.is_master() {
            3
        } else {
            4
        }
    }

    fn acceleration(&self) -> f32 {
        (self.s.speed_target / 13.0).max(1.0)
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn current_theme(&self) -> Theme {
        let a = &THEMES[(self.s.prev_style as usize) % NUM_STYLES];
        let b = &THEMES[(self.s.style as usize) % NUM_STYLES];
        lerp_theme(a, b, self.s.style_blend)
    }

    fn cam_pivot(&self) -> (f32, f32) {
        let scale_ship = self.s.cam.focal / (SHIP_Z - self.s.cam.pos[2]);
        let (sr, cr) = (self.s.cam.roll.sin(), self.s.cam.roll.cos());
        let proj_cx = CX + SHIP_Y * scale_ship * sr;
        let proj_cy = SHIP_SCREEN_Y - SHIP_Y * scale_ship * cr;
        (proj_cx, proj_cy)
    }

    fn advance_round(&mut self, initial: bool) {
        self.s.speed_target += 15.0;
        let max_d = self.max_density();
        let min_w = self.min_width();
        if self.s.density < max_d || self.s.pattern_width > min_w {
            if self.s.density < max_d && (self.s.rng.float() < 0.5 || self.s.pattern_width >= min_w) {
                self.s.density = (self.s.density + 0.1).min(max_d);
            } else if self.s.pattern_width > min_w {
                self.s.pattern_width -= 1;
            }
        } else {
            self.s.speed_target += 10.0;
        }
        if !initial {
            self.s.round = self.s.round.saturating_add(1);
            let theme = self.current_theme();
            self.popups.push("SPEED UP!", CX, 92.0, 13.5, theme.accent, 1100);
        }
    }

    fn next_style(&mut self) {
        self.s.prev_style = self.s.style;
        self.s.style = (self.s.style + 1) % NUM_STYLES as u32;
        self.s.style_blend = 0.0;
        for c in &mut self.s.cubes {
            if c.active != 0 {
                c.variant = self.s.rng.below(3) as u8;
            }
        }
    }

    fn spawn_cube(&mut self, x: f32, z: f32, alpha: f32) {
        if let Some(slot) = self.s.cubes.iter_mut().find(|c| c.active == 0) {
            *slot = Cube { x, z, alpha, variant: self.s.rng.below(3) as u8, active: 1, counted: 0, _pad: 0 };
        }
    }

    fn spawn_pattern_row(&mut self) {
        let pat_i = (self.s.pattern_idx as usize).min(NUM_PATTERNS - 1);
        let spec = PATTERN_SEQ[pat_i];
        let step = self.s.gen_idx;
        let offset = self.s.x_offset;
        let width = self.s.pattern_width as f32;

        match spec.kind {
            PAT_INTAKE => {
                let n = spec.num_gens as f32;
                let width_in = spec.param;
                let coeff = 300.0f32;
                let off = 10.0f32;
                let k = (width_in - width * 0.5) / (coeff * n + off).ln();
                let c_cur = (width_in - k * (coeff * step as f32 + off).ln()).floor() as i32;
                let c_prev = if step == 0 {
                    width_in as i32
                } else {
                    (width_in - k * (coeff * (step - 1) as f32 + off).ln()).floor() as i32
                };
                let count = (c_prev - c_cur + 1).max(1).min(12);
                for j in 0..count {
                    let x = (c_cur + j) as f32 * CUBE_SIZE;
                    self.spawn_cube(x + offset, FAR_PLANE, 0.0);
                    self.spawn_cube(-x + offset, FAR_PLANE, 0.0);
                }
            }
            PAT_HALL => {
                let half = CUBE_SIZE * width * 0.5;
                self.spawn_cube(-half + offset, FAR_PLANE, 0.0);
                self.spawn_cube(half + offset, FAR_PLANE, 0.0);
            }
            PAT_SPACE => {}
            PAT_RANDOM => {
                let dens = (self.s.density + spec.param).clamp(0.15, 0.92);
                let rem = offset % CUBE_SIZE;
                let mut count = 0u32;
                while (count < 4 || self.s.rng.float() < dens) && count <= 15 {
                    let r = (self.s.rng.float() * GEN_WIDTH_CUBES).round() as i32 - HALF_GEN_CUBES;
                    let x = r as f32 * CUBE_SIZE - rem;
                    self.spawn_cube(x, FAR_PLANE, 0.0);
                    count += 1;
                }
            }
            PAT_DIAMOND => {
                let w = 6.0f32;
                let half_w = (w * 0.5).floor();
                let half_gens = spec.num_gens.div_ceil(2);
                let odd_adj = if spec.num_gens % 2 == 1 { 1 } else { 0 };
                let row = if step < half_gens {
                    step
                } else {
                    let off = step - half_gens + odd_adj;
                    half_gens.saturating_sub(1 + off)
                };
                let span = row as f32 * (2.0 * spec.param);
                let outer = (half_w + span) * CUBE_SIZE;
                self.spawn_cube(outer + offset, FAR_PLANE, 0.0);
                self.spawn_cube(-outer + offset, FAR_PLANE, 0.0);
                if row >= 6 {
                    let inner = (span - w) * CUBE_SIZE;
                    self.spawn_cube(inner + offset, FAR_PLANE, 0.0);
                    self.spawn_cube(-inner + offset, FAR_PLANE, 0.0);
                }
            }
            PAT_CURVE => {
                let n = spec.num_gens.max(1) as f32;
                let dt = TAU / n;
                let half = width * 0.5 * CUBE_SIZE;
                let shift = CUBE_SIZE * (spec.param * (step as f32 * dt).sin()).round();
                self.spawn_cube(half + shift + offset, FAR_PLANE, 0.0);
                self.spawn_cube(-half + shift + offset, FAR_PLANE, 0.0);
            }
            _ => {}
        }

        self.s.to_next_gen = CUBE_SIZE * spec.gen_dist;
        self.s.gen_idx += 1;
        if self.s.gen_idx >= spec.num_gens {
            if matches!(spec.kind, PAT_SPACE | PAT_RANDOM) {
                self.s.x_offset = 0.0;
            }
            self.s.gen_idx = 0;
            self.s.pattern_idx += 1;
            if self.s.pattern_idx as usize >= NUM_PATTERNS {
                self.advance_round(false);
                self.s.pattern_idx = 0;
            }
            if self.s.pattern_idx == 1 && self.s.round > 0 {
                self.next_style();
            }
        }
    }

    fn prefill_start_field(&mut self) {
        let dens = if self.is_master() { 0.42 } else { 0.28 };
        for row in 0..8 {
            let z = 1150.0 + row as f32 * (CUBE_SIZE * 5.0);
            let alpha = ((FAR_PLANE - z) / 520.0).clamp(0.0, 1.0);
            // Guarantee flanking corridor cubes so early gameplay looks rich and dodges count cleanly
            let flank_r = 3 + self.s.rng.range(0, 4);
            let flank_sign = if self.s.rng.float() < 0.5 { -1.0 } else { 1.0 };
            self.spawn_cube(flank_sign * flank_r as f32 * CUBE_SIZE, z, alpha);
            let mut count = 1u32;
            while (count < 3 || self.s.rng.float() < dens) && count < 7 {
                let r = 2 + (self.s.rng.float() * (HALF_GEN_CUBES as f32 - 2.0)).round() as i32;
                let sign = if self.s.rng.float() < 0.5 { -1.0 } else { 1.0 };
                let x = sign * r as f32 * CUBE_SIZE;
                self.spawn_cube(x, z, alpha);
                count += 1;
            }
        }
    }

    fn cube_hits_ship(x: f32, prev_x: f32, z: f32, prev_z: f32) -> bool {
        let cube_z_lo = z - CUBE_HALF;
        let cube_z_hi = prev_z + CUBE_HALF;
        if cube_z_hi < SHIP_TAIL_Z || cube_z_lo > SHIP_NOSE_Z {
            return false;
        }
        let overlap_z = (cube_z_lo.max(SHIP_TAIL_Z) + cube_z_hi.min(SHIP_NOSE_Z)) * 0.5;
        let t_ship = ((SHIP_NOSE_Z - overlap_z) / (SHIP_NOSE_Z - SHIP_TAIL_Z)).clamp(0.0, 1.0);
        let ship_half_w = 3.5 + (SHIP_HALF_WIDTH - 3.5) * t_ship;
        let min_x = x.min(prev_x);
        let max_x = x.max(prev_x);
        let limit = ship_half_w + CUBE_HALF;
        min_x < limit && max_x > -limit
    }

    fn trigger_crash(&mut self) {
        self.s.dead = 1;
        self.s.ptr_active = 0;
        self.s.ptr_swipe_ms = 0;
        self.s.best = self.s.best.max(self.s.score);
        let theme = self.current_theme();
        let sx = CX;
        let sy = SHIP_SCREEN_Y;
        self.fx.burst(&mut self.s.rng, sx, sy, 26, 195.0, 5.5, 620, theme.burst_a, 140.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 18, 145.0, 4.0, 480, theme.burst_b, 90.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 14, 105.0, 6.0, 740, theme.cube_edge, 35.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 4.0, 48.0, C_WHITE, 0.92, 360, true);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 2.0, 30.0, theme.accent, 0.9, 280, true);
        self.shake.trigger(8.5, 480);
        self.popups.push("CRASH!", sx, sy - 24.0, 14.0, theme.burst_a, 950);
    }

    fn pointer_steer(&self) -> f32 {
        if self.s.ptr_active != 0 {
            let drag = self.s.ptr_x - self.s.ptr_anchor_x;
            if drag.abs() >= 10.0 {
                return (drag / 52.0).clamp(-1.0, 1.0);
            }
            let off = self.s.ptr_x - CX;
            if off.abs() >= 10.0 {
                return (off / 105.0).clamp(-1.0, 1.0);
            }
        } else if self.s.ptr_swipe_ms > 0 {
            return self.s.ptr_swipe_steer;
        }
        0.0
    }

    fn step_physics(&mut self, f: f32, steer: f32, dt_ms: i32) -> bool {
        let accel = self.acceleration();
        // Flash: Key.RIGHT -> XVelocity -= accel; Key.LEFT -> XVelocity += accel; XVelocity *= 0.88
        let a = -steer * accel;
        let v_eq = a * DRAG / (1.0 - DRAG);
        let damp = DRAG.powf(f);
        self.s.x_vel = v_eq + (self.s.x_vel - v_eq) * damp;
        self.s.x_offset += self.s.x_vel * f;

        // Smooth speed ramp: Speed += (SpeedTarget - Speed) / 2 per 24 fps frame
        let speed_damp = 0.5f32.powf(f);
        self.s.speed = self.s.speed_target + (self.s.speed - self.s.speed_target) * speed_damp;
        if (self.s.speed_target - self.s.speed).abs() < 0.5 {
            self.s.speed = self.s.speed_target;
        }

        // Authentic Flash camera roll angle: XVelocity * 25 / accel^2 (deg)
        let target_roll_deg = (self.s.x_vel * 25.0 / (accel * accel)).clamp(-26.0, 26.0);
        self.s.cam.roll = tween::damp(self.s.cam.roll, target_roll_deg.to_radians(), 14.0, dt_ms.max(1));

        let dz = self.s.speed * f;
        let dx = self.s.x_vel * f;
        self.s.z_scroll = (self.s.z_scroll + dz) % (CUBE_SIZE * 5.0);

        // Score increments by SpeedTarget per 24 fps frame (PlaceObject2_106_12)
        self.s.score_accum += self.s.speed_target * f;
        if self.s.score_accum >= 1.0 {
            let add = self.s.score_accum.floor() as u32;
            self.s.score_accum -= add as f32;
            self.s.score = self.s.score.saturating_add(add);
            self.s.best = self.s.best.max(self.s.score);
        }

        self.s.invincible_frames = (self.s.invincible_frames - f).max(-1.0);
        let can_hit = self.s.invincible_frames < 0.0;

        let mut hit = false;
        let mut dodged_add = 0u32;
        for c in &mut self.s.cubes {
            if c.active == 0 {
                continue;
            }
            let prev_x = c.x;
            let prev_z = c.z;
            c.z -= dz;
            c.x += dx;
            c.alpha = (c.alpha + (dz / 560.0)).min(1.0);

            if can_hit && Self::cube_hits_ship(c.x, prev_x, c.z, prev_z) {
                hit = true;
            }

            if c.counted == 0 && c.z < SHIP_TAIL_Z {
                c.counted = 1;
                if c.x.abs() <= 800.0 {
                    dodged_add += 1;
                }
            }

            if c.z <= NEAR_PLANE {
                c.active = 0;
            }
        }

        if hit {
            self.trigger_crash();
            return true;
        }
        if dodged_add > 0 {
            self.s.dodged = self.s.dodged.saturating_add(dodged_add);
        }

        self.s.to_next_gen -= dz;
        let mut guard = 0;
        while self.s.to_next_gen <= 0.0 && guard < 4 {
            let prev_rem = self.s.to_next_gen;
            self.spawn_pattern_row();
            self.s.to_next_gen += prev_rem;
            guard += 1;
        }
        false
    }

    fn fast_line(s: &mut Screen, ax: f32, ay: f32, bx: f32, by: f32, r_plan: f32, c: u32, alpha: f32) {
        if r_plan <= 0.0 || alpha <= 0.0 || !ax.is_finite() || !ay.is_finite() || !bx.is_finite() || !by.is_finite() {
            return;
        }
        let (sw, sh) = s.size_px();
        let r_px = r_plan * s.k;
        let (mut x0, mut y0) = s.px(ax, ay);
        let (mut x1, mut y1) = s.px(bx, by);

        let pad = r_px + 4.0;
        let min_x = -pad;
        let max_x = sw as f32 + pad;
        let min_y = -pad;
        let max_y = sh as f32 + pad;
        let dx0 = x1 - x0;
        let dy0 = y1 - y0;
        let mut t0 = 0.0f32;
        let mut t1 = 1.0f32;
        for &(p, q) in &[(-dx0, x0 - min_x), (dx0, max_x - x0), (-dy0, y0 - min_y), (dy0, max_y - y0)] {
            if p.abs() < 1e-8 {
                if q < 0.0 {
                    return;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    if r > t1 {
                        return;
                    }
                    t0 = t0.max(r);
                } else {
                    if r < t0 {
                        return;
                    }
                    t1 = t1.min(r);
                }
            }
        }
        x1 = x0 + t1 * dx0;
        y1 = y0 + t1 * dy0;
        x0 += t0 * dx0;
        y0 += t0 * dy0;

        let dx = x1 - x0;
        let dy = y1 - y0;
        let ll = dx * dx + dy * dy;
        let inv = if ll > 1e-8 { 1.0 / ll } else { 0.0 };
        let len = ll.sqrt();
        let r_bound = r_px + 1.0;
        let seg_xmin = x0.min(x1) - r_bound;
        let seg_xmax = x0.max(x1) + r_bound;
        let j0 = ((y0.min(y1) - r_bound).floor() as i32).max(0);
        let j1 = ((y0.max(y1) + r_bound).ceil() as i32).min(sh);
        if j1 <= j0 {
            return;
        }
        let in2 = if r_px > 0.5 { (r_px - 0.5) * (r_px - 0.5) } else { 0.0 };
        let out2 = (r_px + 0.5) * (r_px + 0.5);
        let full = (alpha.clamp(0.0, 1.0) * 256.0) as u32;
        let abs_dy = dy.abs();

        for j in j0..j1 {
            let py = j as f32 + 0.5;
            let (xa, xb) = if abs_dy > 0.5 {
                let xc = x0 + (py - y0) * (dx / dy);
                let hw = r_bound * len / abs_dy + 1.0;
                ((xc - hw).max(seg_xmin), (xc + hw).min(seg_xmax))
            } else {
                (seg_xmin, seg_xmax)
            };
            let i0 = (xa.floor() as i32).max(0);
            let i1 = (xb.ceil() as i32).min(sw);
            if i1 <= i0 {
                continue;
            }
            let row = s.row_px(j);
            for i in i0..i1 {
                let px = i as f32 + 0.5;
                let t = (((px - x0) * dx + (py - y0) * dy) * inv).clamp(0.0, 1.0);
                let qx = x0 + t * dx - px;
                let qy = y0 + t * dy - py;
                let d2 = qx * qx + qy * qy;
                if d2 >= out2 {
                    continue;
                }
                if d2 <= in2 {
                    wg::blend(&mut row[i as usize], c, full);
                } else {
                    let cov = (r_px + 0.5 - d2.sqrt()).clamp(0.0, 1.0);
                    let w = (cov * alpha * 256.0) as u32;
                    wg::blend(&mut row[i as usize], c, w);
                }
            }
        }
    }

    fn draw_backdrop(&self, s: &mut Screen, theme: &Theme, pivot: (f32, f32)) {
        let (sw, sh) = s.size_px();
        let (hpx, hpy) = s.px(pivot.0, pivot.1);
        let vx = -self.s.cam.roll.sin();
        let vy = self.s.cam.roll.cos();
        let inv_k = 1.0 / s.k;
        let step_x = vx * inv_k;
        let mist_col = mix(theme.fog, mix(theme.sky_hor, theme.ground_hor, 0.5), 0.55);

        let mut sky_lut = [0u32; 64];
        let mut gnd_lut = [0u32; 64];
        for i in 0..64 {
            let ts = i as f32 / 63.0;
            sky_lut[i] = mix(theme.sky_hor, theme.sky_top, ts * ts);
            let tg = (1.0 - ts).sqrt();
            gnd_lut[i] = mix(theme.ground_near, theme.ground_hor, tg);
        }

        let sample_col = |dy: f32| -> u32 {
            if dy <= -210.0 {
                theme.sky_top
            } else if dy <= -1.0 {
                let idx = (((1.0 + dy / 210.0) * 63.0).clamp(0.0, 63.0)) as usize;
                sky_lut[idx]
            } else if dy <= 3.0 {
                mist_col
            } else if dy <= 210.0 {
                let idx = (((dy - 3.0) / 207.0 * 63.0).clamp(0.0, 63.0)) as usize;
                gnd_lut[idx]
            } else {
                theme.ground_near
            }
        };

        for j in 0..sh {
            let dy_start = ((0.5 - hpx) * vx + (j as f32 + 0.5 - hpy) * vy) * inv_k;
            let dy_end = dy_start + step_x * (sw - 1).max(0) as f32;
            let dy_min = dy_start.min(dy_end);
            let dy_max = dy_start.max(dy_end);
            let row = s.row_px(j);
            if dy_max <= -210.0 {
                row.fill(theme.sky_top);
                continue;
            }
            if dy_min >= 210.0 {
                row.fill(theme.ground_near);
                continue;
            }
            if step_x.abs() < 1e-5 {
                row.fill(sample_col(dy_start));
                continue;
            }
            let mut dy = dy_start;
            for px in row.iter_mut() {
                *px = sample_col(dy);
                dy += step_x;
            }
        }
    }

    fn draw_ground_grid(&self, s: &mut Screen, theme: &Theme, pivot: (f32, f32)) {
        let (px, py) = pivot;
        let step_x = CUBE_SIZE * 4.0;
        let x_phase = self.s.x_offset.rem_euclid(step_x);
        let z_segs = [(-420.0f32, 650.0f32, 0.0f32), (650.0, 1800.0, 0.35), (1800.0, FAR_PLANE, 0.78)];

        for lane in -4..=4 {
            let wx = lane as f32 * step_x + x_phase - step_x * 0.5;
            for &(za, zb, fog_t) in &z_segs {
                if let Some((a, b)) = self.s.cam.project_seg([wx, GROUND_Y, za], [wx, GROUND_Y, zb], px, py) {
                    let c = mix(theme.fog, theme.grid, fog_t);
                    let alpha = theme.grid_alpha * (1.0 - fog_t * 0.65);
                    Self::fast_line(s, a.0, a.1, b.0, b.1, 0.48, c, alpha);
                }
            }
        }

        let step_z = CUBE_SIZE * 5.0;
        let mut wz = FAR_PLANE - self.s.z_scroll;
        while wz >= -350.0 {
            let fog_t = ((wz - 800.0) / (FAR_PLANE - 800.0)).clamp(0.0, 1.0);
            let col = mix(theme.fog, theme.grid, fog_t * 0.9);
            let alpha = theme.grid_alpha * (1.0 - fog_t * 0.85);
            if alpha > 0.02 {
                if let Some((a, b)) = self.s.cam.project_seg([-1800.0, GROUND_Y, wz], [1800.0, GROUND_Y, wz], px, py) {
                    Self::fast_line(s, a.0, a.1, b.0, b.1, 0.45, col, alpha);
                }
            }
            wz -= step_z;
        }
    }

    fn draw_cube(&self, s: &mut Screen, cube: &Cube, theme: &Theme, pivot: (f32, f32), vis: (f32, f32, f32, f32)) {
        let (px, py) = pivot;
        let x0 = cube.x - CUBE_HALF;
        let x1 = cube.x + CUBE_HALF;
        let y0 = CUBE_CENTER_Y - CUBE_HALF;
        let y1 = CUBE_CENTER_Y + CUBE_HALF;
        let z0 = cube.z - CUBE_HALF;
        let z1 = cube.z + CUBE_HALF;

        let Some((p0x, p0y, sc0)) = self.s.cam.project(x0, y0, z0, px, py) else {
            return;
        };
        let Some((p1x, p1y, _)) = self.s.cam.project(x1, y0, z0, px, py) else {
            return;
        };
        let Some((p2x, p2y, _)) = self.s.cam.project(x0, y0, z1, px, py) else {
            return;
        };
        let Some((p3x, p3y, _)) = self.s.cam.project(x1, y0, z1, px, py) else {
            return;
        };
        let Some((p4x, p4y, _)) = self.s.cam.project(x0, y1, z0, px, py) else {
            return;
        };
        let Some((p5x, p5y, _)) = self.s.cam.project(x1, y1, z0, px, py) else {
            return;
        };

        let min_sx = p0x.min(p1x).min(p2x).min(p3x).min(p4x).min(p5x);
        let max_sx = p0x.max(p1x).max(p2x).max(p3x).max(p4x).max(p5x);
        let min_sy = p0y.min(p1y).min(p2y).min(p3y).min(p4y).min(p5y);
        let max_sy = p0y.max(p1y).max(p2y).max(p3y).max(p4y).max(p5y);
        if max_sx < vis.0 - 4.0 || min_sx > vis.2 + 4.0 || max_sy < vis.1 - 4.0 || min_sy > vis.3 + 4.0 {
            return;
        }

        let p0 = (p0x, p0y);
        let p1 = (p1x, p1y);
        let p2 = (p2x, p2y);
        let p3 = (p3x, p3y);
        let p4 = (p4x, p4y);
        let p5 = (p5x, p5y);

        let fade_in = ((FAR_PLANE - cube.z) / 520.0).clamp(0.0, 1.0) * cube.alpha;
        if fade_in <= 0.04 {
            return;
        }

        let fog_raw = ((cube.z - 950.0) / (FAR_PLANE - 950.0)).clamp(0.0, 1.0);
        let fog_t = fog_raw * fog_raw * (0.35 + 0.65 * fog_raw) * 0.9;

        let base = theme.cube_fills[(cube.variant as usize) % 3];
        let top_raw = mix(theme.cube_top_mix, base, 0.28);
        let side_raw = mix(theme.cube_side_mix, base, 0.36);

        let top_col = mix(theme.fog, top_raw, fog_t);
        let front_col = mix(theme.fog, base, fog_t);
        let side_col = mix(theme.fog, side_raw, fog_t);
        let edge_col = mix(theme.fog, theme.cube_edge, fog_t * 0.85);

        // 1. Top face (skip sub-pixel sliver at very far horizon)
        if sc0 > 0.16 {
            s.quad(p0, p1, p3, p2, top_col, fade_in);
        }

        // 2. Visible side face (left when cube is to right of camera; right when to left)
        let mut side_far: Option<((f32, f32), (f32, f32), (f32, f32))> = None;
        if sc0 > 0.19 {
            if x0 > 1.0 {
                if let Some((p6x, p6y, _)) = self.s.cam.project(x0, y1, z1, px, py) {
                    let p6 = (p6x, p6y);
                    s.quad(p0, p2, p6, p4, side_col, fade_in);
                    side_far = Some((p2, p6, p4));
                }
            } else if x1 < -1.0 {
                if let Some((p7x, p7y, _)) = self.s.cam.project(x1, y1, z1, px, py) {
                    let p7 = (p7x, p7y);
                    s.quad(p1, p3, p7, p5, side_col, fade_in);
                    side_far = Some((p3, p7, p5));
                }
            }
        }

        // 3. Front face
        s.quad(p0, p1, p5, p4, front_col, fade_in);

        // Crisp edges sealing face joins and giving authentic vector line styling
        let edge_r = (0.58 * (sc0 / 0.72)).clamp(0.24, 0.7);
        let is_wire = self.s.style == 1 || self.s.prev_style == 1;
        let edge_a = if is_wire { fade_in } else { fade_in * ((sc0 - 0.14) / 0.28).clamp(0.32, 0.92) };
        if (sc0 > 0.21 || is_wire) && edge_a > 0.04 {
            Self::fast_line(s, p0.0, p0.1, p1.0, p1.1, edge_r, edge_col, edge_a);
            Self::fast_line(s, p1.0, p1.1, p5.0, p5.1, edge_r, edge_col, edge_a);
            Self::fast_line(s, p5.0, p5.1, p4.0, p4.1, edge_r, edge_col, edge_a);
            Self::fast_line(s, p4.0, p4.1, p0.0, p0.1, edge_r, edge_col, edge_a);
            if sc0 > 0.25 || is_wire {
                Self::fast_line(s, p0.0, p0.1, p2.0, p2.1, edge_r * 0.88, edge_col, edge_a * 0.9);
                Self::fast_line(s, p1.0, p1.1, p3.0, p3.1, edge_r * 0.88, edge_col, edge_a * 0.9);
                Self::fast_line(s, p2.0, p2.1, p3.0, p3.1, edge_r * 0.88, edge_col, edge_a * 0.85);
                if let Some((tb, bb, bf)) = side_far {
                    Self::fast_line(s, tb.0, tb.1, bb.0, bb.1, edge_r * 0.85, edge_col, edge_a * 0.85);
                    Self::fast_line(s, bb.0, bb.1, bf.0, bf.1, edge_r * 0.85, edge_col, edge_a * 0.85);
                }
            }
        }
    }

    fn draw_ship(&self, s: &mut Screen, theme: &Theme, pivot: (f32, f32)) {
        if self.s.dead != 0 {
            return;
        }
        // Flash spawn invincibility blink (`PlaceObject2_103_8`: blinkTime % 6 < 3)
        if self.s.invincible_frames > 0.0 && (self.s.invincible_frames as i32 % 4) < 2 {
            return;
        }
        let (px, py) = pivot;

        // Ground shadow projected flush onto tilted GROUND_Y plane directly beneath ship
        let sh_nose = self.s.cam.project(0.0, GROUND_Y, SHIP_NOSE_Z, px, py);
        let sh_left = self.s.cam.project(-15.5, GROUND_Y, SHIP_TAIL_Z, px, py);
        let sh_right = self.s.cam.project(15.5, GROUND_Y, SHIP_TAIL_Z, px, py);
        let sh_tail = self.s.cam.project(0.0, GROUND_Y, SHIP_TAIL_Z + 7.0, px, py);
        if let (Some(sn), Some(sl), Some(sr), Some(st)) = (sh_nose, sh_left, sh_right, sh_tail) {
            s.quad((sn.0, sn.1), (sr.0, sr.1), (st.0, st.1), (sl.0, sl.1), theme.ship_shadow, 0.36);
        }

        // Local 3D craft vertices rotated slightly into turns (`-1.25 * cam.roll` world => `+0.25 * |roll|` screen)
        let local_bank = -self.s.cam.roll * 1.25;
        let (cb, sb) = (local_bank.cos(), local_bank.sin());
        let ship_pt = |lx: f32, ly: f32, lz: f32| -> Option<(f32, f32)> {
            let wx = lx * cb - ly * sb;
            let wy = SHIP_Y + lx * sb + ly * cb;
            self.s.cam.project(wx, wy, lz, px, py).map(|(x, y, _)| (x, y))
        };

        let Some(nose) = ship_pt(0.0, 0.0, SHIP_NOSE_Z) else { return };
        let Some(ridge) = ship_pt(0.0, -7.2, SHIP_TAIL_Z + 11.0) else { return };
        let Some(tail_c) = ship_pt(0.0, 0.8, SHIP_TAIL_Z + 5.0) else { return };
        let Some(wing_l) = ship_pt(-15.0, 3.2, SHIP_TAIL_Z) else { return };
        let Some(wing_r) = ship_pt(15.0, 3.2, SHIP_TAIL_Z) else { return };
        let Some(canopy_f) = ship_pt(0.0, -3.4, SHIP_Z + 14.0) else { return };
        let Some(canopy_l) = ship_pt(-4.2, -1.6, SHIP_TAIL_Z + 13.0) else { return };
        let Some(canopy_r) = ship_pt(4.2, -1.6, SHIP_TAIL_Z + 13.0) else { return };

        // Left & right delta wings
        let left_col = if self.s.cam.roll >= 0.0 { mix(C_WHITE, theme.ship_hull, 0.14) } else { theme.ship_wing };
        let right_col = if self.s.cam.roll < 0.0 { mix(C_WHITE, theme.ship_hull, 0.14) } else { theme.ship_wing };
        s.tri(nose, ridge, wing_l, left_col, 1.0);
        s.tri(nose, ridge, wing_r, right_col, 1.0);

        // Aft bevel facets
        s.tri(ridge, tail_c, wing_l, theme.ship_wing, 0.96);
        s.tri(ridge, tail_c, wing_r, theme.ship_wing, 0.96);

        // Sleek canopy & dorsal accent
        s.tri(canopy_f, canopy_l, ridge, theme.ship_trim, 0.92);
        s.tri(canopy_f, canopy_r, ridge, mix(C_WHITE, theme.ship_trim, 0.35), 0.92);

        // Sharp fuselage edge highlights
        s.line(nose.0, nose.1, wing_l.0, wing_l.1, 0.65, theme.ship_trim, 0.85);
        s.line(nose.0, nose.1, wing_r.0, wing_r.1, 0.65, theme.ship_trim, 0.85);
        s.line(nose.0, nose.1, ridge.0, ridge.1, 0.55, C_WHITE, 0.7);
        s.line(wing_l.0, wing_l.1, tail_c.0, tail_c.1, 0.55, theme.ship_trim, 0.65);
        s.line(wing_r.0, wing_r.1, tail_c.0, tail_c.1, 0.55, theme.ship_trim, 0.65);
    }

    fn draw_hud(&self, s: &mut Screen, theme: &Theme) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_master() { "MASTER" } else { "CLASSIC" };
        let mode_col = if self.is_master() { hex(0xff4d94) } else { theme.accent };

        s.rect(8.0, 6.0, 260.0, 24.0, 6.0, theme.hud_bg, 0.82);
        s.rect_outline(8.0, 6.0, 260.0, 24.0, 6.0, 0.85, theme.hud_border, 0.85);

        let score_str = format!("SCORE {}", self.s.score);
        let round_str = format!("R{}", self.s.round + 1);
        let dodge_str = format!("DODGE {}", self.s.dodged);
        s.text(&score_str, 15.0, 18.0, 10.5, theme.hud_text, 1.0);
        s.text(&round_str, 106.0, 18.0, 10.5, theme.accent, 1.0);
        s.text(&dodge_str, 130.0, 18.0, 9.5, theme.hud_text, 0.9);

        s.rect(198.0, 10.0, 62.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(198.0, 10.0, 62.0, 16.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 229.0, 18.0, 8.5, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        if self.s.dead != 0 {
            s.rect(132.0, 42.0, 136.0, 24.0, 6.0, theme.hud_bg, 0.88);
            s.rect_outline(132.0, 42.0, 136.0, 24.0, 6.0, 1.0, theme.burst_a, 0.92);
            s.text_c("CRASHED! PRESS R", CX, 54.0, 10.5, theme.burst_b, 1.0);
        }

        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, theme.accent, 0.4);
            s.rect(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 46.0, 8.0, theme.hud_bg, 0.84);
            s.rect_outline(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 46.0, 8.0, 0.9, theme.hud_border, 0.75);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let best_str = format!("BEST {}", self.best());
            s.text("SWIPE OR HOLD LEFT / RIGHT TO STEER", 30.0, STAGE_H + 38.0, 9.5, theme.hud_text, 0.95);
            s.text(&time_str, 30.0, STAGE_H + 54.0, 9.5, theme.accent, 0.95);
            s.text_r(&best_str, STAGE_W - 30.0, STAGE_H + 54.0, 9.5, mode_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, theme.accent, 0.4);
            let title = format!("CUBEFIELD // {}", phase_name(self.s.style));
            s.text_c(&title, CX, -24.0, 12.5, theme.accent, 0.92);
        }
    }
}

impl Game for Cubefield {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Cubefield {
            s: Save::default(),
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
        let master = opt[0] == 1;
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng: Rng::new(seed),
            best,
            speed: if master { 85.0 } else { 60.0 },
            speed_target: if master { 135.0 } else { 100.0 },
            density: if master { 0.45 } else { 0.30 },
            pattern_width: if master { 6 } else { 7 },
            ..Save::default()
        };
        self.advance_round(true);
        self.prefill_start_field();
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
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);

        if self.s.style_blend < 1.0 {
            self.s.style_blend = (self.s.style_blend + dt_ms as f32 / 1400.0).min(1.0);
        }

        if self.s.dead != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        if self.s.ptr_swipe_ms > 0 {
            self.s.ptr_swipe_ms = (self.s.ptr_swipe_ms - dt_ms).max(0);
        }

        let key_left = (input.held & wg::LEFT) != 0;
        let key_right = (input.held & wg::RIGHT) != 0;
        let key_steer = match (key_left, key_right) {
            (true, false) => -1.0f32,
            (false, true) => 1.0f32,
            _ => 0.0f32,
        };
        let steer = if key_steer != 0.0 { key_steer } else { self.pointer_steer() };

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_ms = (dt_ms / substeps).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);
        let prev_round = self.s.round;

        for _ in 0..substeps {
            if self.step_physics(sub_f, steer, sub_ms) {
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return wg::EV_GAMEOVER | wg::EV_LOSE;
                }
                return 0;
            }
        }

        if self.s.round > prev_round {
            return wg::EV_BLIP;
        }
        0
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.dead == 0 && p.inside {
                self.s.ptr_active = 1;
                self.s.ptr_x = p.x;
                self.s.ptr_anchor_x = p.x;
                self.s.ptr_drag_dist = 0.0;
                self.s.ptr_swipe_ms = 0;
            }
        }
        if self.s.ptr_active != 0 && (p.held & wg::M_LEFT) != 0 && p.inside {
            self.s.ptr_drag_dist += (p.x - self.s.ptr_x).abs();
            self.s.ptr_x = p.x;
        }
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            if self.s.ptr_active != 0 && self.s.ptr_drag_dist >= 16.0 {
                let drag = self.s.ptr_x - self.s.ptr_anchor_x;
                if drag.abs() >= 10.0 {
                    self.s.ptr_swipe_steer = (drag / 52.0).clamp(-1.0, 1.0);
                    self.s.ptr_swipe_ms = 140;
                }
            }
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
        let theme = self.current_theme();
        let (ox, oy) = self.shake.offset();
        let pivot = self.cam_pivot();
        let (vx0, vy0, vx1, vy1) = s.visible();
        let max_r = (vx1 - CX).abs().max((vx0 - CX).abs()).hypot((vy1 - CY).abs().max((vy0 - CY).abs())) + 60.0;

        // Collect visible cubes for painter's algorithm sorting (far-to-near, outer-X before inner-X)
        let mut order: [(f32, f32, usize); MAX_CUBES] = [(0.0, 0.0, 0); MAX_CUBES];
        let mut count = 0usize;
        for (idx, c) in self.s.cubes.iter().enumerate() {
            if c.active == 0 || c.z > FAR_PLANE + CUBE_HALF || c.z < NEAR_PLANE {
                continue;
            }
            let rz = c.z - self.s.cam.pos[2];
            if rz <= self.s.cam.near + CUBE_HALF {
                continue;
            }
            let sc = self.s.cam.focal / rz;
            if CUBE_SIZE * sc < 0.7 {
                continue;
            }
            if (c.x.abs() - CUBE_HALF * 1.8) * sc > max_r {
                continue;
            }
            order[count] = (c.z, c.x.abs(), idx);
            count += 1;
        }
        order[..count].sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.total_cmp(&a.1)));

        let vis = (vx0, vy0, vx1, vy1);
        s.with_offset(ox, oy, |s| {
            self.draw_backdrop(s, &theme, pivot);
            self.draw_ground_grid(s, &theme, pivot);

            // Split painter's pass at SHIP_Z (Flash lowSurface behind ship, highSurface in front)
            let split = order[..count].partition_point(|item| item.0 >= SHIP_Z);
            for &(_, _, idx) in &order[..split] {
                self.draw_cube(s, &self.s.cubes[idx], &theme, pivot, vis);
            }

            self.draw_ship(s, &theme, pivot);

            for &(_, _, idx) in &order[split..] {
                self.draw_cube(s, &self.s.cubes[idx], &theme, pivot, vis);
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s, &theme);
    }

    fn moving(&self) -> bool {
        self.s.dead == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.dead != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => (self.s.round + 1) as i32,
            1 => self.s.dodged as i32,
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
        if self.s.dead > 1
            || self.s.gameover_emitted > 1
            || self.s.ptr_active > 1
            || self.s.elapsed_ms < 0
            || self.s.style >= NUM_STYLES as u32
            || self.s.prev_style >= NUM_STYLES as u32
            || self.s.pattern_idx as usize >= NUM_PATTERNS
            || !(1..=12).contains(&self.s.pattern_width)
            || self.s.round > 10_000
            || !(0..=1000).contains(&self.s.ptr_swipe_ms)
        {
            return false;
        }
        let pat_gens = PATTERN_SEQ[self.s.pattern_idx as usize].num_gens;
        if self.s.gen_idx >= pat_gens {
            return false;
        }
        let scalars = [
            self.s.cam.pos[0],
            self.s.cam.pos[1],
            self.s.cam.pos[2],
            self.s.cam.yaw,
            self.s.cam.pitch,
            self.s.cam.roll,
            self.s.cam.focal,
            self.s.cam.near,
            self.s.speed,
            self.s.speed_target,
            self.s.x_vel,
            self.s.x_offset,
            self.s.density,
            self.s.to_next_gen,
            self.s.invincible_frames,
            self.s.score_accum,
            self.s.style_blend,
            self.s.z_scroll,
            self.s.ptr_x,
            self.s.ptr_anchor_x,
            self.s.ptr_drag_dist,
            self.s.ptr_swipe_steer,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.cam.pos[0].abs() > 1000.0
            || self.s.cam.pos[1].abs() > 1000.0
            || !(-5000.0..=500.0).contains(&self.s.cam.pos[2])
            || self.s.cam.roll.abs() > 1.5
            || self.s.cam.yaw.abs() > 1.5
            || self.s.cam.pitch.abs() > 1.5
            || !(100.0..=2000.0).contains(&self.s.cam.focal)
            || !(1.0..=500.0).contains(&self.s.cam.near)
            || !(10.0..=2500.0).contains(&self.s.speed)
            || !(20.0..=2500.0).contains(&self.s.speed_target)
            || self.s.x_vel.abs() > 2000.0
            || self.s.x_offset.abs() > 250_000.0
            || !(0.0..=1.5).contains(&self.s.density)
            || !(-500.0..=2000.0).contains(&self.s.to_next_gen)
            || !(-2.0..=100.0).contains(&self.s.invincible_frames)
            || !(0.0..=10_000.0).contains(&self.s.score_accum)
            || !(0.0..=1.0).contains(&self.s.style_blend)
            || !(0.0..=2000.0).contains(&self.s.z_scroll)
            || self.s.ptr_x.abs() > 5000.0
            || self.s.ptr_anchor_x.abs() > 5000.0
            || self.s.ptr_drag_dist < 0.0
            || self.s.ptr_swipe_steer.abs() > 1.0
        {
            return false;
        }
        for c in &self.s.cubes {
            if c.active > 1
                || c.counted > 1
                || c.variant >= 3
                || !c.x.is_finite()
                || !c.z.is_finite()
                || !c.alpha.is_finite()
                || c.x.abs() > 60_000.0
                || !(-1000.0..=10_000.0).contains(&c.z)
                || !(0.0..=1.0).contains(&c.alpha)
            {
                return false;
            }
        }
        self.s.ptr_active = 0;
        self.s.ptr_swipe_ms = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(Cubefield);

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
    fn init_and_classic_vs_master_option() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        for _ in 0..30 {
            wg_frame(0, 16);
        }
        let classic_score = wg_score();
        assert!(classic_score > 0);
        assert!(wg_stat(2) > 0);

        // Master starts faster and denser, yielding higher score rate
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        for _ in 0..30 {
            wg_frame(0, 16);
        }
        let master_score = wg_score();
        assert!(master_score > classic_score, "master {master_score} should outscore classic {classic_score}");
    }

    #[test]
    fn steering_camera_bank_and_dodged_progression() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(800, 600);

        // Steer left then right cleanly without crashing while prefill cubes pass shipZ
        for _ in 0..18 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let bank_left = WG_GAME.get().game.s.cam.roll;
        assert!(bank_left > 0.02, "expected positive roll on LEFT turn, got {bank_left}");

        for _ in 0..24 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let bank_right = WG_GAME.get().game.s.cam.roll;
        assert!(bank_right < -0.02, "expected negative roll on RIGHT turn, got {bank_right}");

        // Continue centered so pre-populated distant cubes pass shipZ
        for _ in 0..25 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert!(wg_stat(1) > 0, "expected dodged cubes > 0, got {}", wg_stat(1));
        assert_eq!(wg_stat(0), 1);
        assert!(wg_stat(2) > 0);
    }

    #[test]
    fn collision_emits_gameover_and_lose_only_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);

        // Drive past spawn invincibility (1s) and steer into approaching corridor/cubes
        let mut gameover_hits = 0;
        let mut saw_fx = false;
        let mut saw_shake = false;
        let expected_ev = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for f in 0..240 {
            let btn = if (115..165).contains(&f) {
                wg::RIGHT as i32
            } else if (165..220).contains(&f) {
                wg::LEFT as i32
            } else {
                0
            };
            let ev = wg_frame(btn, 16);
            if (ev & (wg::EV_GAMEOVER | wg::EV_LOSE) as i32) != 0 {
                assert_eq!(ev, expected_ev);
                gameover_hits += 1;
                saw_fx = WG_GAME.get().game.fx.busy();
                saw_shake = WG_GAME.get().game.shake.busy();
                break;
            }
        }
        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);
        assert!(saw_fx, "crash should emit explosion particles");
        assert!(saw_shake, "crash should trigger camera shake");

        for _ in 0..35 {
            assert_eq!(wg_frame(wg::LEFT as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        for i in 0..45 {
            let btn = if i < 15 { wg::LEFT as i32 } else { 0 };
            wg_frame(btn, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_over = wg_over();
        let saved_round = wg_stat(0);
        let saved_dodged = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_roll = WG_GAME.get().game.s.cam.roll;
        assert!(saved_score > 0);

        for _ in 0..25 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        assert!(wg_score() != saved_score || wg_over() != saved_over);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_over(), saved_over);
        assert_eq!(wg_stat(0), saved_round);
        assert_eq!(wg_stat(1), saved_dodged);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(WG_GAME.get().game.s.cam.roll, saved_roll);

        // NaN field inside valid header must be rejected
        unsafe {
            let ptr = wg_state() as *mut Save;
            (*ptr).cam.roll = f32::NAN;
        }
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
    fn fb_colors_landscape_and_portrait_and_phase_themes() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        for _ in 0..16 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        // Verify multi-phase theme transition renders rich visuals for Inverted, Noir, and Hyper
        wg_resize(800, 600);
        for expected_round in 2..=4 {
            {
                let g = &mut WG_GAME.get().game;
                g.advance_round(false);
                g.next_style();
                g.s.style_blend = 1.0;
            }
            wg_frame(0, 16);
            assert_eq!(wg_stat(0), expected_round);
            let phase_colors = unique_rgb_count();
            assert!(phase_colors >= 12, "round {expected_round} had only {phase_colors} colors");
        }
    }

    #[test]
    fn pointer_swipe_restart_key_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(4500) >= 4500);

        // Touch/pointer swipe right on playfield steers right (negative x_vel, negative roll)
        wg_mouse(400, 360, 1 | 8);
        wg_frame(0, 16);
        wg_mouse(520, 360, 1 | 8);
        for _ in 0..12 {
            wg_frame(0, 16);
        }
        wg_mouse(520, 360, 8);
        assert!(WG_GAME.get().game.s.x_vel < -1.0);
        assert!(WG_GAME.get().game.s.cam.roll < -0.01);
        assert!(wg_score() > 0);

        // Click top-right Restart icon button (plan ~377, 18 -> 754, 36 on 800x600)
        wg_mouse(754, 36, 1);
        let ev = wg_frame(0, 0);
        wg_mouse(754, 36, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);

        // Advance and restart via 'r' key
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
    }
}
