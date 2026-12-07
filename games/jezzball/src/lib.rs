//! JezzBall — native `wasmgame-wg` port decoded from `jezzball.swf`
//! (`flash/decoded/jezzball/meta.json`, stage `550x400` @ 25 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/scripts/frame_5/DoAction.as`:
//!   - `field.createField(32, 20, 16, 16, 19, 40, 100, 2)`: `32x20` chamber grid of
//!     `16x16` cells anchored at `(19, 40)` (`512x320` playfield inside `550x400` stage),
//!     with `clearingSpeed = 2` (1 cell every 2 frames @ 25 fps = `200 px/s`).
//!   - `getCleared() >= 75`: `75%` captured-area threshold to clear each level.
//!   - Keyboard shortcuts: `Space`/`Enter` toggles wall split orientation.
//! - `scripts/scripts/__Packages/Field.as`:
//!   - `numbOfBallsInLevel = level + 1` (1-based `1..=10` -> `level + 2` atoms in 0-based `0..=9`).
//!   - `lives = numbOfBallsInLevel` (`level + 2` lives per level).
//!   - `addBalls()`: diagonal launch angles `[45, 60, 30, 135, 120, 150]` deg * `[-1, 1]`,
//!     chamber bounds `[19, 40, 512, 320]`, speed factor `0.44` @ 25 fps.
//!   - `clearing()`: dual opposite growing wall beams (blue & red/gold) along chosen axis;
//!     each half-beam independently solidifies on reaching an existing wall/border or shatters
//!     (losing 1 life) if struck by an atom before completing.
//!   - `checkField()`: 4-connected flood-fill capturing any enclosed atom-free regions
//!     (implemented natively via `wg::grid::flood_region`), awarding level-scaled points.
//! - `scripts/scripts/__Packages/Ball.as`:
//!   - Continuous reflection against chamber borders & solidified tiles plus elastic atom-atom bounces.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::circle_vs_rect;
use wg::grid::flood_region;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Vec2};

const SAVE_VERSION: u32 = 0x4A45_5A01;
const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;
const NUM_LEVELS: i32 = 10;

// Authentic 32x20 chamber of 16x16 tiles centered at (19, 40) from `frame_5/DoAction.as`
const GRID_W: usize = 32;
const GRID_H: usize = 20;
const GRID_CELLS: usize = GRID_W * GRID_H;
const CELL: f32 = 16.0;
const CHAMBER_X: f32 = 19.0;
const CHAMBER_Y: f32 = 40.0;
const CHAMBER_W: f32 = GRID_W as f32 * CELL; // 512.0
const CHAMBER_H: f32 = GRID_H as f32 * CELL; // 320.0

const MAX_ATOMS: usize = 11; // level 9 (Level 10) has 9 + 2 = 11 atoms
const ATOM_R: f32 = 6.5;
const BASE_ATOM_SPEED: f32 = 122.0;
const ATOM_SPEED_PER_LEVEL: f32 = 6.5;
const BEAM_SPEED: f32 = 220.0;
const BEAM_PAD: f32 = 1.0;
const CURSOR_SPEED: f32 = 260.0;
const CLEAR_HOLD_MS: i32 = 1100;
const CLEAR_SKIP_GRACE_MS: i32 = 250;
const CAPTURE_TARGET_PCT: i32 = 75;

const CELL_OPEN: u8 = 0;
const CELL_CAPTURED: u8 = 1;

const ORIENT_H: u32 = 0;
const ORIENT_V: u32 = 1;

const HUD_RIGHT: f32 = 532.0;
const HUD_BTN_Y: f32 = 19.0;

// Palette anchored to `flash/decoded/jezzball/meta.json`
const C_NAVY_DEEP: u32 = hex(0x06006e);
const C_VOID: u32 = hex(0x00001a);
const C_BG_MID: u32 = hex(0x0d1b3e);
const C_STEEL_DARK: u32 = hex(0x333333);
const C_STEEL_MID: u32 = hex(0x666666);
const C_STEEL_LIGHT: u32 = hex(0x999999);
const C_TILE_A: u32 = hex(0xe6f2ff);
const C_TILE_B: u32 = hex(0xd8ebff);
const C_TILE_LINE: u32 = hex(0x84c1ff);
const C_CAPTURED_TOP: u32 = hex(0x1f3668);
const C_CAPTURED_BOT: u32 = hex(0x0b1636);
const C_CAPTURED_EDGE: u32 = hex(0x369afe);
const C_BEAM_BLUE: u32 = hex(0x0055ff);
const C_BEAM_CYAN: u32 = hex(0x00ccff);
const C_BEAM_RED: u32 = hex(0xff1a2b);
const C_BEAM_GOLD: u32 = hex(0xffb703);
const C_ATOM_RED: u32 = hex(0xff1e2d);
const C_ATOM_WHITE: u32 = hex(0xf2f9ff);
const C_ICE: u32 = hex(0xc1eaff);
const C_LAVENDER: u32 = hex(0xd5c4ff);
const C_VIOLET: u32 = hex(0x5800dd);
const C_GREEN: u32 = hex(0x22e584);
const C_HUD_BG: u32 = hex(0x0a122a);
const C_WHITE: u32 = hex(0xffffff);

const LAUNCH_ANGLES_DEG: [f32; 6] = [45.0, 60.0, 30.0, 135.0, 120.0, 150.0];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Atom {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}
unsafe impl Plain for Atom {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Beam {
    pub active: u32,
    pub axis: u32,
    pub dir: i32,
    pub fixed: i32,
    pub start_cell: i32,
    pub target_cell: i32,
    pub origin_px: f32,
    pub tip_px: f32,
    pub goal_px: f32,
}
unsafe impl Plain for Beam {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub level_score: u32,
    pub elapsed_ms: i32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub lives: u32,
    pub orient: u32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub clear_ms: i32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub num_atoms: u32,
    pub atoms: [Atom; MAX_ATOMS],
    pub beams: [Beam; 2],
    pub grid: [u8; GRID_CELLS],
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
            level_score: 0,
            elapsed_ms: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            lives: 2,
            orient: ORIENT_V,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            clear_ms: 0,
            cursor_x: CHAMBER_X + CHAMBER_W * 0.5,
            cursor_y: CHAMBER_Y + CHAMBER_H * 0.5,
            num_atoms: 2,
            atoms: [Atom::default(); MAX_ATOMS],
            beams: [Beam::default(); 2],
            grid: [CELL_OPEN; GRID_CELLS],
        }
    }
}

pub struct Jezzball {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    atom_phase: f32,
    pulse_phase: f32,
    hover_icon: Option<Icon>,
    hover_orient: bool,
}

impl Default for Jezzball {
    fn default() -> Self {
        Self::new()
    }
}

impl Jezzball {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn orient_pill_rect() -> Rect {
        Rect::new(410.0, 6.0, 86.0, 26.0)
    }

    fn chamber_rect() -> Rect {
        Rect::new(CHAMBER_X, CHAMBER_Y, CHAMBER_W, CHAMBER_H)
    }

    #[inline]
    fn cell(&self, gx: usize, gy: usize) -> u8 {
        self.s.grid[gy * GRID_W + gx]
    }

    #[inline]
    fn set_cell(&mut self, gx: usize, gy: usize, val: u8) {
        self.s.grid[gy * GRID_W + gx] = val;
    }

    fn captured_count(&self) -> usize {
        self.s.grid.iter().filter(|&&c| c == CELL_CAPTURED).count()
    }

    fn area_pct(&self) -> i32 {
        ((self.captured_count() * 100) / GRID_CELLS) as i32
    }

    fn level_atom_speed(&self) -> f32 {
        BASE_ATOM_SPEED + self.s.level.clamp(0, NUM_LEVELS - 1) as f32 * ATOM_SPEED_PER_LEVEL
    }

    fn level_cell_points(&self) -> u32 {
        10 * ((self.s.level.max(0) as u32 / 3) + 1)
    }

    fn cursor_cell(&self) -> (usize, usize) {
        let gx = ((self.s.cursor_x - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
        let gy = ((self.s.cursor_y - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
        (gx, gy)
    }

    fn clamp_cursor(&mut self) {
        self.s.cursor_x = self.s.cursor_x.clamp(CHAMBER_X + 0.5 * CELL, CHAMBER_X + CHAMBER_W - 0.5 * CELL);
        self.s.cursor_y = self.s.cursor_y.clamp(CHAMBER_Y + 0.5 * CELL, CHAMBER_Y + CHAMBER_H - 0.5 * CELL);
    }

    fn setup_level(&mut self, lvl: i32) {
        let lvl = lvl.clamp(0, NUM_LEVELS - 1);
        let count = (lvl + 2) as usize;
        self.s.level = lvl;
        self.s.level_score = 0;
        self.s.lives = count as u32;
        self.s.clear_ms = 0;
        self.s.num_atoms = count as u32;
        self.s.beams = [Beam::default(); 2];
        self.s.grid.fill(CELL_OPEN);
        self.s.cursor_x = CHAMBER_X + CHAMBER_W * 0.5;
        self.s.cursor_y = CHAMBER_Y + CHAMBER_H * 0.5;

        let speed = self.level_atom_speed();
        let margin = 32.0;
        let x_span = CHAMBER_W - 2.0 * margin;
        let y_span = CHAMBER_H - 2.0 * margin;
        let min_sep2 = (ATOM_R * 2.6) * (ATOM_R * 2.6);

        for i in 0..count {
            let mut ax = CHAMBER_X + margin + self.s.rng.float() * x_span;
            let mut ay = CHAMBER_Y + margin + self.s.rng.float() * y_span;
            for _ in 0..48 {
                let cx = CHAMBER_X + margin + self.s.rng.float() * x_span;
                let cy = CHAMBER_Y + margin + self.s.rng.float() * y_span;
                let ok = (0..i).all(|j| {
                    let dx = cx - self.s.atoms[j].x;
                    let dy = cy - self.s.atoms[j].y;
                    dx * dx + dy * dy >= min_sep2
                });
                ax = cx;
                ay = cy;
                if ok {
                    break;
                }
            }
            let ang_idx = (self.s.rng.next() as usize) % LAUNCH_ANGLES_DEG.len();
            let sign = if (self.s.rng.next() & 1) == 0 { 1.0 } else { -1.0 };
            let rad = (LAUNCH_ANGLES_DEG[ang_idx] * sign).to_radians();
            self.s.atoms[i] = Atom { x: ax, y: ay, vx: rad.cos() * speed, vy: rad.sin() * speed };
        }
    }

    fn beam_rect(b: &Beam) -> Rect {
        if b.axis == ORIENT_H {
            let x0 = b.origin_px.min(b.tip_px);
            let w = (b.origin_px - b.tip_px).abs().max(0.5);
            let y0 = CHAMBER_Y + b.fixed as f32 * CELL + BEAM_PAD;
            Rect::new(x0, y0, w, CELL - 2.0 * BEAM_PAD)
        } else {
            let x0 = CHAMBER_X + b.fixed as f32 * CELL + BEAM_PAD;
            let y0 = b.origin_px.min(b.tip_px);
            let h = (b.origin_px - b.tip_px).abs().max(0.5);
            Rect::new(x0, y0, CELL - 2.0 * BEAM_PAD, h)
        }
    }

    fn beams_active(&self) -> bool {
        self.s.beams[0].active != 0 || self.s.beams[1].active != 0
    }

    fn try_fire_at_cursor(&mut self) -> u32 {
        if self.s.over != 0 || self.s.clear_ms > 0 || self.beams_active() {
            return 0;
        }
        let (cx, cy) = self.cursor_cell();
        if self.cell(cx, cy) != CELL_OPEN {
            return 0;
        }

        if self.s.orient == ORIENT_H {
            let mut min_x = cx;
            while min_x > 0 && self.cell(min_x - 1, cy) == CELL_OPEN {
                min_x -= 1;
            }
            let mut max_x = cx;
            while max_x + 1 < GRID_W && self.cell(max_x + 1, cy) == CELL_OPEN {
                max_x += 1;
            }
            let origin_px = CHAMBER_X + cx as f32 * CELL;
            self.s.beams[0] = if min_x < cx {
                Beam {
                    active: 1,
                    axis: ORIENT_H,
                    dir: -1,
                    fixed: cy as i32,
                    start_cell: (cx - 1) as i32,
                    target_cell: min_x as i32,
                    origin_px,
                    tip_px: origin_px,
                    goal_px: CHAMBER_X + min_x as f32 * CELL,
                }
            } else {
                Beam::default()
            };
            self.s.beams[1] = Beam {
                active: 1,
                axis: ORIENT_H,
                dir: 1,
                fixed: cy as i32,
                start_cell: cx as i32,
                target_cell: max_x as i32,
                origin_px,
                tip_px: origin_px,
                goal_px: CHAMBER_X + (max_x + 1) as f32 * CELL,
            };
        } else {
            let mut min_y = cy;
            while min_y > 0 && self.cell(cx, min_y - 1) == CELL_OPEN {
                min_y -= 1;
            }
            let mut max_y = cy;
            while max_y + 1 < GRID_H && self.cell(cx, max_y + 1) == CELL_OPEN {
                max_y += 1;
            }
            let origin_px = CHAMBER_Y + cy as f32 * CELL;
            self.s.beams[0] = if min_y < cy {
                Beam {
                    active: 1,
                    axis: ORIENT_V,
                    dir: -1,
                    fixed: cx as i32,
                    start_cell: (cy - 1) as i32,
                    target_cell: min_y as i32,
                    origin_px,
                    tip_px: origin_px,
                    goal_px: CHAMBER_Y + min_y as f32 * CELL,
                }
            } else {
                Beam::default()
            };
            self.s.beams[1] = Beam {
                active: 1,
                axis: ORIENT_V,
                dir: 1,
                fixed: cx as i32,
                start_cell: cy as i32,
                target_cell: max_y as i32,
                origin_px,
                tip_px: origin_px,
                goal_px: CHAMBER_Y + (max_y + 1) as f32 * CELL,
            };
        }

        wg::EV_BLIP
    }

    fn normalize_atom_velocity(&mut self, idx: usize) {
        let speed = self.level_atom_speed();
        let a = &mut self.s.atoms[idx];
        let mut vx = a.vx;
        let mut vy = a.vy;
        let len = vx.hypot(vy);
        if len < 1e-4 {
            vx = speed * core::f32::consts::FRAC_1_SQRT_2;
            vy = speed * core::f32::consts::FRAC_1_SQRT_2;
        } else {
            vx = vx / len * speed;
            vy = vy / len * speed;
        }
        // Prevent degenerate axis-locked bounces (authentic JezzBall diagonal motion)
        let min_comp = speed * 0.22;
        if vx.abs() < min_comp {
            vx = if vx < 0.0 { -min_comp } else { min_comp };
            let rem = (speed * speed - vx * vx).max(1.0).sqrt();
            vy = if vy < 0.0 { -rem } else { rem };
        }
        if vy.abs() < min_comp {
            vy = if vy < 0.0 { -min_comp } else { min_comp };
            let rem = (speed * speed - vy * vy).max(1.0).sqrt();
            vx = if vx < 0.0 { -rem } else { rem };
        }
        a.vx = vx;
        a.vy = vy;
    }

    fn resolve_atom_grid_x(&mut self, idx: usize) {
        let (mut x, y, vx) = (self.s.atoms[idx].x, self.s.atoms[idx].y, self.s.atoms[idx].vx);
        let mut bounced = false;
        let x_min = CHAMBER_X + ATOM_R;
        let x_max = CHAMBER_X + CHAMBER_W - ATOM_R;
        if x < x_min {
            x = x_min;
            bounced = true;
        } else if x > x_max {
            x = x_max;
            bounced = true;
        }

        let gx0 = (((x - ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
        let gx1 = (((x + ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
        let gy0 = (((y - ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
        let gy1 = (((y + ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;

        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                if self.cell(gx, gy) == CELL_CAPTURED {
                    let rx = CHAMBER_X + gx as f32 * CELL;
                    let ry = CHAMBER_Y + gy as f32 * CELL;
                    let rect = Rect::new(rx, ry, CELL, CELL);
                    if circle_vs_rect(Vec2::new(x, y), ATOM_R, rect).is_some() {
                        if vx > 0.0 {
                            x = rx - ATOM_R - 1e-3;
                        } else {
                            x = rx + CELL + ATOM_R + 1e-3;
                        }
                        bounced = true;
                    }
                }
            }
        }
        self.s.atoms[idx].x = x;
        if bounced {
            self.s.atoms[idx].vx = -vx;
        }
    }

    fn resolve_atom_grid_y(&mut self, idx: usize) {
        let (x, mut y, vy) = (self.s.atoms[idx].x, self.s.atoms[idx].y, self.s.atoms[idx].vy);
        let mut bounced = false;
        let y_min = CHAMBER_Y + ATOM_R;
        let y_max = CHAMBER_Y + CHAMBER_H - ATOM_R;
        if y < y_min {
            y = y_min;
            bounced = true;
        } else if y > y_max {
            y = y_max;
            bounced = true;
        }

        let gx0 = (((x - ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
        let gx1 = (((x + ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
        let gy0 = (((y - ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
        let gy1 = (((y + ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;

        for gy in gy0..=gy1 {
            for gx in gx0..=gx1 {
                if self.cell(gx, gy) == CELL_CAPTURED {
                    let rx = CHAMBER_X + gx as f32 * CELL;
                    let ry = CHAMBER_Y + gy as f32 * CELL;
                    let rect = Rect::new(rx, ry, CELL, CELL);
                    if circle_vs_rect(Vec2::new(x, y), ATOM_R, rect).is_some() {
                        if vy > 0.0 {
                            y = ry - ATOM_R - 1e-3;
                        } else {
                            y = ry + CELL + ATOM_R + 1e-3;
                        }
                        bounced = true;
                    }
                }
            }
        }
        self.s.atoms[idx].y = y;
        if bounced {
            self.s.atoms[idx].vy = -vy;
        }
    }

    fn push_atoms_clear_of_captured(&mut self) {
        let n = (self.s.num_atoms as usize).min(MAX_ATOMS);
        for idx in 0..n {
            for _ in 0..4 {
                let mut moved = false;
                let (mut x, mut y) = (self.s.atoms[idx].x, self.s.atoms[idx].y);
                let gx0 = (((x - ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
                let gx1 = (((x + ATOM_R) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
                let gy0 = (((y - ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
                let gy1 = (((y + ATOM_R) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
                for gy in gy0..=gy1 {
                    for gx in gx0..=gx1 {
                        if self.cell(gx, gy) == CELL_CAPTURED {
                            let rect =
                                Rect::new(CHAMBER_X + gx as f32 * CELL, CHAMBER_Y + gy as f32 * CELL, CELL, CELL);
                            if let Some((normal, depth)) = circle_vs_rect(Vec2::new(x, y), ATOM_R, rect) {
                                x += normal.x * (depth + 1e-3);
                                y += normal.y * (depth + 1e-3);
                                moved = true;
                            }
                        }
                    }
                }
                self.s.atoms[idx].x = x.clamp(CHAMBER_X + ATOM_R, CHAMBER_X + CHAMBER_W - ATOM_R);
                self.s.atoms[idx].y = y.clamp(CHAMBER_Y + ATOM_R, CHAMBER_Y + CHAMBER_H - ATOM_R);
                if !moved {
                    break;
                }
            }
        }
    }

    fn step_atoms(&mut self, dt_s: f32) {
        let n = (self.s.num_atoms as usize).min(MAX_ATOMS);
        for i in 0..n {
            self.s.atoms[i].x += self.s.atoms[i].vx * dt_s;
            self.resolve_atom_grid_x(i);
            self.s.atoms[i].y += self.s.atoms[i].vy * dt_s;
            self.resolve_atom_grid_y(i);
        }

        // Elastic atom-atom collisions (`Ball.as` `hitTestBalls`)
        let target_speed = self.level_atom_speed();
        let min_d = 2.0 * ATOM_R;
        let min_d2 = min_d * min_d;
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = self.s.atoms[j].x - self.s.atoms[i].x;
                let dy = self.s.atoms[j].y - self.s.atoms[i].y;
                let d2 = dx * dx + dy * dy;
                if d2 < min_d2 {
                    let dist = d2.sqrt();
                    let (nx, ny) = if dist > 1e-5 { (dx / dist, dy / dist) } else { (1.0, 0.0) };
                    let pen = (min_d - dist) * 0.5;
                    self.s.atoms[i].x -= nx * pen;
                    self.s.atoms[i].y -= ny * pen;
                    self.s.atoms[j].x += nx * pen;
                    self.s.atoms[j].y += ny * pen;

                    let rvx = self.s.atoms[i].vx - self.s.atoms[j].vx;
                    let rvy = self.s.atoms[i].vy - self.s.atoms[j].vy;
                    let rel_n = rvx * nx + rvy * ny;
                    if rel_n > 0.0 {
                        self.s.atoms[i].vx -= rel_n * nx;
                        self.s.atoms[i].vy -= rel_n * ny;
                        self.s.atoms[j].vx += rel_n * nx;
                        self.s.atoms[j].vy += rel_n * ny;
                        self.normalize_atom_velocity(i);
                        self.normalize_atom_velocity(j);
                    }
                    self.resolve_atom_grid_x(i);
                    self.resolve_atom_grid_y(i);
                    self.resolve_atom_grid_x(j);
                    self.resolve_atom_grid_y(j);
                }
            }
            if (self.s.atoms[i].vx.hypot(self.s.atoms[i].vy) - target_speed).abs() > 1.0 {
                self.normalize_atom_velocity(i);
            }
        }
    }

    fn solidify_beam_and_capture(&mut self, b: Beam) -> u32 {
        let mut wall_cells = 0u32;
        let lo = b.start_cell.min(b.target_cell).max(0) as usize;
        let hi = b.start_cell.max(b.target_cell);

        if b.axis == ORIENT_H {
            let gy = b.fixed.clamp(0, (GRID_H - 1) as i32) as usize;
            let hi = (hi as usize).min(GRID_W - 1);
            for gx in lo..=hi {
                if self.cell(gx, gy) == CELL_OPEN {
                    self.set_cell(gx, gy, CELL_CAPTURED);
                    wall_cells += 1;
                }
            }
        } else {
            let gx = b.fixed.clamp(0, (GRID_W - 1) as i32) as usize;
            let hi = (hi as usize).min(GRID_H - 1);
            for gy in lo..=hi {
                if self.cell(gx, gy) == CELL_OPEN {
                    self.set_cell(gx, gy, CELL_CAPTURED);
                    wall_cells += 1;
                }
            }
        }

        // Gentle boundary nudge in case an atom grazed within BEAM_PAD of the new wall
        self.push_atoms_clear_of_captured();

        // Seed `wg::grid::flood_region` from every active atom's grid cell(s)
        let n = (self.s.num_atoms as usize).min(MAX_ATOMS);
        let mut seeds = [(0usize, 0usize); MAX_ATOMS * 4];
        let mut seed_count = 0usize;
        for i in 0..n {
            let ax = self.s.atoms[i].x;
            let ay = self.s.atoms[i].y;
            let gx0 = (((ax - ATOM_R + 1.0) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
            let gx1 = (((ax + ATOM_R - 1.0) - CHAMBER_X) / CELL).floor().clamp(0.0, (GRID_W - 1) as f32) as usize;
            let gy0 = (((ay - ATOM_R + 1.0) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
            let gy1 = (((ay + ATOM_R - 1.0) - CHAMBER_Y) / CELL).floor().clamp(0.0, (GRID_H - 1) as f32) as usize;
            for gy in gy0..=gy1 {
                for gx in gx0..=gx1 {
                    if self.cell(gx, gy) == CELL_OPEN && seed_count < seeds.len() {
                        seeds[seed_count] = (gx, gy);
                        seed_count += 1;
                    }
                }
            }
        }

        let mut visited = [0u8; GRID_CELLS];
        flood_region(
            GRID_W,
            GRID_H,
            &seeds[..seed_count],
            |x, y| self.s.grid[y * GRID_W + x] == CELL_OPEN,
            &mut visited,
        );

        let mut enclosed_cells = 0u32;
        let mut sum_x = 0.0f32;
        let mut sum_y = 0.0f32;
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                let idx = gy * GRID_W + gx;
                if self.s.grid[idx] == CELL_OPEN && visited[idx] == 0 {
                    self.s.grid[idx] = CELL_CAPTURED;
                    enclosed_cells += 1;
                    let cx = CHAMBER_X + (gx as f32 + 0.5) * CELL;
                    let cy = CHAMBER_Y + (gy as f32 + 0.5) * CELL;
                    sum_x += cx;
                    sum_y += cy;
                    if enclosed_cells <= 18 && (enclosed_cells & 1) == 1 {
                        self.fx.burst(&mut self.s.rng, cx, cy, 2, 65.0, 2.8, 360, C_BEAM_CYAN, 25.0);
                    }
                }
            }
        }

        let unit = self.level_cell_points();
        let gained = wall_cells * unit + enclosed_cells * unit * 2;
        self.s.level_score = self.s.level_score.saturating_add(gained);
        self.s.score = self.s.score.saturating_add(gained);
        self.s.best = self.s.best.max(self.s.score);

        if enclosed_cells > 0 {
            let px = (sum_x / enclosed_cells as f32).clamp(CHAMBER_X + 40.0, CHAMBER_X + CHAMBER_W - 40.0);
            let py = (sum_y / enclosed_cells as f32).clamp(CHAMBER_Y + 30.0, CHAMBER_Y + CHAMBER_H - 20.0);
            let pct_gain = ((enclosed_cells as f32 / GRID_CELLS as f32) * 100.0).round().max(1.0) as u32;
            let msg = format!("+CAP {}% (+{})", pct_gain, gained);
            self.popups.push(&msg, px, py, 12.0, C_GREEN, 900);
        }

        if self.area_pct() >= CAPTURE_TARGET_PCT {
            let extra_pct = (self.area_pct() - CAPTURE_TARGET_PCT).max(0) as u32;
            let clear_bonus = (self.s.level as u32 + 1) * 150 + self.s.lives * 75 + extra_pct * 25;
            self.s.level_score = self.s.level_score.saturating_add(clear_bonus);
            self.s.score = self.s.score.saturating_add(clear_bonus);
            self.s.best = self.s.best.max(self.s.score);
            self.s.beams = [Beam::default(); 2];
            self.s.last_cleared = self.s.level;
            self.s.last_level_score = self.s.level_score;

            self.fx.burst(
                &mut self.s.rng,
                CHAMBER_X + CHAMBER_W * 0.5,
                CHAMBER_Y + CHAMBER_H * 0.5,
                36,
                190.0,
                4.5,
                680,
                C_BEAM_GOLD,
                40.0,
            );
            self.fx.burst(
                &mut self.s.rng,
                CHAMBER_X + CHAMBER_W * 0.5,
                CHAMBER_Y + CHAMBER_H * 0.5,
                24,
                160.0,
                3.8,
                560,
                C_GREEN,
                30.0,
            );

            if self.s.level >= NUM_LEVELS - 1 {
                self.s.over = 1;
                self.s.won = 1;
                self.s.gameover_emitted = 1;
                self.popups.push(
                    "ALL LEVELS CLEAR!",
                    CHAMBER_X + CHAMBER_W * 0.5,
                    CHAMBER_Y + CHAMBER_H * 0.5,
                    16.0,
                    C_BEAM_GOLD,
                    1200,
                );
                return wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
            } else {
                self.s.reached = self.s.reached.max(self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                self.s.clear_ms = CLEAR_HOLD_MS;
                let msg = format!("LEVEL {} CLEAR!", self.s.level + 1);
                self.popups.push(&msg, CHAMBER_X + CHAMBER_W * 0.5, CHAMBER_Y + CHAMBER_H * 0.5, 15.0, C_GREEN, 1000);
                return wg::EV_LEVEL;
            }
        }

        wg::EV_BLIP
    }

    fn step_physics(&mut self, sub_dt: f32) -> u32 {
        let mut events = 0u32;
        let mut completed = [false; 2];

        for i in 0..2 {
            let b = &mut self.s.beams[i];
            if b.active != 0 {
                b.tip_px += b.dir as f32 * BEAM_SPEED * sub_dt;
                if (b.dir < 0 && b.tip_px <= b.goal_px) || (b.dir > 0 && b.tip_px >= b.goal_px) {
                    b.tip_px = b.goal_px;
                    completed[i] = true;
                }
            }
        }

        self.step_atoms(sub_dt);

        // Check active beams against every atom before completing solidification
        let n = (self.s.num_atoms as usize).min(MAX_ATOMS);
        for i in 0..2 {
            if self.s.beams[i].active == 0 {
                continue;
            }
            let rect = Self::beam_rect(&self.s.beams[i]);
            let mut hit_pos = None;
            for a_idx in 0..n {
                let p = Vec2::new(self.s.atoms[a_idx].x, self.s.atoms[a_idx].y);
                if circle_vs_rect(p, ATOM_R, rect).is_some() {
                    hit_pos = Some(p);
                    break;
                }
            }
            if let Some(p) = hit_pos {
                completed[i] = false;
                self.s.beams[i].active = 0;
                let col = if i == 0 { C_BEAM_CYAN } else { C_BEAM_RED };
                self.fx.burst(&mut self.s.rng, p.x, p.y, 18, 150.0, 4.0, 460, col, 65.0);
                self.fx.emit(p.x, p.y, 0.0, 0.0, 0.0, 0.0, 2.0, 22.0, C_WHITE, 0.9, 260, true);
                self.shake.trigger(5.5, 280);
                self.popups.push("-1 LIFE", p.x, (p.y - 12.0).max(CHAMBER_Y + 18.0), 12.0, C_BEAM_RED, 750);
                self.s.lives = self.s.lives.saturating_sub(1);
                events |= wg::EV_HIT;

                if self.s.lives == 0 {
                    self.s.beams = [Beam::default(); 2];
                    self.s.over = 1;
                    self.s.won = 0;
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return wg::EV_GAMEOVER | wg::EV_LOSE;
                    }
                    return events;
                }
            }
        }

        // Solidify completed half-beams and run `flood_region` area capture
        for i in 0..2 {
            if self.s.beams[i].active != 0 && completed[i] {
                let finished = self.s.beams[i];
                self.s.beams[i].active = 0;
                let cap_ev = self.solidify_beam_and_capture(finished);
                if (cap_ev & (wg::EV_LEVEL | wg::EV_GAMEOVER)) != 0 {
                    return cap_ev;
                }
                events |= cap_ev;
            }
        }

        events
    }

    fn draw_chamber_tiles(&self, s: &mut Screen) {
        // Outer metallic frame & drop shadow
        s.shadow(CHAMBER_X - 4.0, CHAMBER_Y - 4.0, CHAMBER_W + 8.0, CHAMBER_H + 8.0, 5.0, 7.0, C_VOID, 0.6);
        s.rect_grad(
            CHAMBER_X - 4.0,
            CHAMBER_Y - 4.0,
            CHAMBER_W + 8.0,
            CHAMBER_H + 8.0,
            4.0,
            C_STEEL_LIGHT,
            C_STEEL_DARK,
            1.0,
        );
        s.rect_outline(CHAMBER_X - 4.0, CHAMBER_Y - 4.0, CHAMBER_W + 8.0, CHAMBER_H + 8.0, 4.0, 1.0, C_ICE, 0.45);
        s.rect_outline(CHAMBER_X - 2.0, CHAMBER_Y - 2.0, CHAMBER_W + 4.0, CHAMBER_H + 4.0, 2.0, 1.4, C_STEEL_MID, 0.9);

        // Open playfield base
        s.rect(CHAMBER_X, CHAMBER_Y, CHAMBER_W, CHAMBER_H, 0.0, C_TILE_A, 1.0);

        for gy in 0..GRID_H {
            let y = CHAMBER_Y + gy as f32 * CELL;
            for gx in 0..GRID_W {
                let x = CHAMBER_X + gx as f32 * CELL;
                if self.cell(gx, gy) == CELL_CAPTURED {
                    s.rect_grad(x, y, CELL, CELL, 0.0, C_CAPTURED_TOP, C_CAPTURED_BOT, 1.0);
                    s.rect(x + 1.5, y + 1.5, CELL - 3.0, CELL - 3.0, 1.5, C_NAVY_DEEP, 0.45);
                    // Crisp inner highlights only on edges bordering open space or stage edge
                    if gy == 0 || self.cell(gx, gy - 1) == CELL_OPEN {
                        s.line(x + 0.5, y + 0.8, x + CELL - 0.5, y + 0.8, 0.7, C_CAPTURED_EDGE, 0.85);
                    }
                    if gy + 1 == GRID_H || self.cell(gx, gy + 1) == CELL_OPEN {
                        s.line(x + 0.5, y + CELL - 0.8, x + CELL - 0.5, y + CELL - 0.8, 0.7, C_VOID, 0.85);
                    }
                    if gx == 0 || self.cell(gx - 1, gy) == CELL_OPEN {
                        s.line(x + 0.8, y + 0.5, x + 0.8, y + CELL - 0.5, 0.7, C_CAPTURED_EDGE, 0.85);
                    }
                    if gx + 1 == GRID_W || self.cell(gx + 1, gy) == CELL_OPEN {
                        s.line(x + CELL - 0.8, y + 0.5, x + CELL - 0.8, y + CELL - 0.5, 0.7, C_VOID, 0.85);
                    }
                } else if ((gx + gy) & 1) == 1 {
                    s.rect(x, y, CELL, CELL, 0.0, C_TILE_B, 0.85);
                }
            }
        }

        // Subtle grid hairline mesh across chamber
        for gx in 1..GRID_W {
            let x = CHAMBER_X + gx as f32 * CELL;
            s.line(x, CHAMBER_Y, x, CHAMBER_Y + CHAMBER_H, 0.28, C_TILE_LINE, 0.35);
        }
        for gy in 1..GRID_H {
            let y = CHAMBER_Y + gy as f32 * CELL;
            s.line(CHAMBER_X, y, CHAMBER_X + CHAMBER_W, y, 0.28, C_TILE_LINE, 0.35);
        }
    }

    fn draw_beams(&self, s: &mut Screen) {
        let pulse = 0.75 + 0.25 * self.pulse_phase.sin();
        for (idx, b) in self.s.beams.iter().enumerate() {
            if b.active == 0 {
                continue;
            }
            let r = Self::beam_rect(b);
            let (body_c, edge_c, tip_c) =
                if idx == 0 { (C_BEAM_BLUE, C_BEAM_CYAN, C_ICE) } else { (C_BEAM_RED, C_BEAM_GOLD, C_WHITE) };
            if b.axis == ORIENT_H {
                s.rect_grad(r.x, r.y, r.w, r.h, 2.0, edge_c, body_c, 0.96);
                s.rect(r.x + 1.0, r.y + r.h * 0.3, (r.w - 2.0).max(1.0), r.h * 0.28, 1.0, C_WHITE, 0.48);
                let tip_x = b.tip_px;
                let tip_y = r.y + r.h * 0.5;
                s.disc_grad(tip_x, tip_y, 8.5 * pulse, tip_c, edge_c, 0.72, 0.0);
                s.disc(tip_x, tip_y, 3.4, tip_c, 1.0);
            } else {
                s.rect_grad_h(r.x, r.y, r.w, r.h, 2.0, body_c, edge_c, 0.96);
                s.rect(r.x + r.w * 0.3, r.y + 1.0, r.w * 0.28, (r.h - 2.0).max(1.0), 1.0, C_WHITE, 0.48);
                let tip_x = r.x + r.w * 0.5;
                let tip_y = b.tip_px;
                s.disc_grad(tip_x, tip_y, 8.5 * pulse, tip_c, edge_c, 0.72, 0.0);
                s.disc(tip_x, tip_y, 3.4, tip_c, 1.0);
            }
        }
    }

    fn draw_atoms(&self, s: &mut Screen) {
        let n = (self.s.num_atoms as usize).min(MAX_ATOMS);
        for i in 0..n {
            let a = self.s.atoms[i];
            let spin = self.atom_phase * if (i & 1) == 0 { 1.0 } else { -1.15 } + i as f32 * 0.9;

            // Shadow
            s.disc(a.x + 1.4, a.y + 1.8, ATOM_R + 0.3, C_VOID, 0.26);
            // Outer rim + bright sphere base
            s.disc(a.x, a.y, ATOM_R + 0.5, C_NAVY_DEEP, 0.95);
            s.disc(a.x, a.y, ATOM_R - 0.2, C_ATOM_WHITE, 1.0);
            // Opposite spinning red quadrants (classic striped JezzBall atom)
            s.sector(a.x, a.y, ATOM_R - 0.3, spin, spin + PI * 0.58, C_ATOM_RED, 1.0);
            s.sector(a.x, a.y, ATOM_R - 0.3, spin + PI, spin + PI * 1.58, C_ATOM_RED, 1.0);
            // Inner blue equator ring & specular shine
            s.ring(a.x, a.y, ATOM_R - 0.3, 0.85, C_NAVY_DEEP, 0.7);
            s.disc(a.x - 2.0, a.y - 2.1, 1.85, C_WHITE, 0.88);
        }
    }

    fn draw_cursor_preview(&self, s: &mut Screen) {
        if self.s.over != 0 || self.s.clear_ms > 0 {
            return;
        }
        let (gx, gy) = self.cursor_cell();
        let open = self.cell(gx, gy) == CELL_OPEN;
        let cell_x = CHAMBER_X + gx as f32 * CELL;
        let cell_y = CHAMBER_Y + gy as f32 * CELL;
        let cx = cell_x + 0.5 * CELL;
        let cy = cell_y + 0.5 * CELL;

        let active_col = if !open {
            C_STEEL_LIGHT
        } else if self.s.orient == ORIENT_H {
            C_BEAM_RED
        } else {
            C_BEAM_BLUE
        };

        // Preview guide line along split axis
        if open && !self.beams_active() {
            if self.s.orient == ORIENT_H {
                let mut min_x = gx;
                while min_x > 0 && self.cell(min_x - 1, gy) == CELL_OPEN {
                    min_x -= 1;
                }
                let mut max_x = gx;
                while max_x + 1 < GRID_W && self.cell(max_x + 1, gy) == CELL_OPEN {
                    max_x += 1;
                }
                let x0 = CHAMBER_X + min_x as f32 * CELL;
                let x1 = CHAMBER_X + (max_x + 1) as f32 * CELL;
                s.rect(x0, cell_y + 1.0, x1 - x0, CELL - 2.0, 2.0, active_col, 0.14);
                s.line(x0 + 2.0, cy, x1 - 2.0, cy, 0.65, active_col, 0.42);
            } else {
                let mut min_y = gy;
                while min_y > 0 && self.cell(gx, min_y - 1) == CELL_OPEN {
                    min_y -= 1;
                }
                let mut max_y = gy;
                while max_y + 1 < GRID_H && self.cell(gx, max_y + 1) == CELL_OPEN {
                    max_y += 1;
                }
                let y0 = CHAMBER_Y + min_y as f32 * CELL;
                let y1 = CHAMBER_Y + (max_y + 1) as f32 * CELL;
                s.rect(cell_x + 1.0, y0, CELL - 2.0, y1 - y0, 2.0, active_col, 0.14);
                s.line(cx, y0 + 2.0, cx, y1 - 2.0, 0.65, active_col, 0.42);
            }
        }

        // Targeted cell highlight + split arrows
        s.rect_outline(cell_x + 0.5, cell_y + 0.5, CELL - 1.0, CELL - 1.0, 2.0, 1.1, active_col, 0.9);
        if self.s.orient == ORIENT_H {
            // Left arrow (blue) & right arrow (red)
            s.tri((cx - 12.0, cy), (cx - 5.0, cy - 4.5), (cx - 5.0, cy + 4.5), C_BEAM_BLUE, 0.95);
            s.tri((cx + 12.0, cy), (cx + 5.0, cy - 4.5), (cx + 5.0, cy + 4.5), C_BEAM_RED, 0.95);
        } else {
            // Up arrow (blue) & down arrow (red)
            s.tri((cx, cy - 12.0), (cx - 4.5, cy - 5.0), (cx + 4.5, cy - 5.0), C_BEAM_BLUE, 0.95);
            s.tri((cx, cy + 12.0), (cx - 4.5, cy + 5.0), (cx + 4.5, cy + 5.0), C_BEAM_RED, 0.95);
        }
        s.disc(cx, cy, 2.0, C_WHITE, 0.9);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let pct = self.area_pct();

        // Top HUD bar (x = 18..404, leaving 410..496 for orientation pill and 506..532 for Restart)
        s.rect(18.0, 6.0, 386.0, 26.0, 6.0, C_HUD_BG, 0.88);
        s.rect_outline(18.0, 6.0, 386.0, 26.0, 6.0, 0.9, C_CAPTURED_EDGE, 0.8);

        let lvl_str = format!("LVL {}/{}", self.s.level + 1, NUM_LEVELS);
        s.text(&lvl_str, 26.0, 19.0, 10.2, C_BEAM_GOLD, 1.0);

        // Area% / 75% bar
        let bar_col = if pct >= CAPTURE_TARGET_PCT { C_GREEN } else { C_BEAM_CYAN };
        let area_str = format!("{}% / 75%", pct);
        s.text(&area_str, 88.0, 19.0, 9.8, bar_col, 1.0);
        s.rect(144.0, 13.0, 74.0, 12.0, 3.0, C_VOID, 0.95);
        let fill_w = (70.0 * (pct as f32 / 100.0).clamp(0.0, 1.0)).max(if pct > 0 { 2.0 } else { 0.0 });
        if fill_w > 0.0 {
            s.rect(146.0, 15.0, fill_w, 8.0, 2.0, bar_col, 0.96);
        }
        // 75% threshold tick line
        let tick_x = 146.0 + 70.0 * 0.75;
        s.line(tick_x, 12.0, tick_x, 26.0, 0.85, C_BEAM_GOLD, 0.9);
        s.rect_outline(144.0, 13.0, 74.0, 12.0, 3.0, 0.7, C_CAPTURED_EDGE, 0.75);

        let lives_str = format!("LIVES {}", self.s.lives);
        let lives_col = if self.s.lives <= 1 { C_BEAM_RED } else { C_WHITE };
        s.text(&lives_str, 228.0, 19.0, 9.8, lives_col, 1.0);

        let score_str = format!("SCORE {}", self.s.score);
        s.text(&score_str, 294.0, 19.0, 9.8, C_LAVENDER, 1.0);

        // Clickable H/V Orientation Pill
        let pill = Self::orient_pill_rect();
        let (pill_col, pill_lbl) =
            if self.s.orient == ORIENT_H { (C_BEAM_RED, "HORIZ  <->") } else { (C_BEAM_BLUE, "VERT   ^v") };
        let pill_fill = if self.hover_orient { mix(C_WHITE, pill_col, 0.22) } else { mix(pill_col, C_HUD_BG, 0.45) };
        s.rect(pill.x, pill.y, pill.w, pill.h, 6.0, pill_fill, 0.96);
        s.rect_outline(pill.x, pill.y, pill.w, pill.h, 6.0, 1.0, C_ICE, 0.85);
        s.text_c(pill_lbl, pill.x + pill.w * 0.5, pill.y + pill.h * 0.5, 9.2, C_WHITE, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom bar
        s.rect(18.0, 368.0, 514.0, 24.0, 6.0, C_HUD_BG, 0.85);
        s.rect_outline(18.0, 368.0, 514.0, 24.0, 6.0, 0.8, C_CAPTURED_EDGE, 0.65);
        let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
        let best_str = format!("BEST {}", self.best());
        s.text(&time_str, 28.0, 380.0, 9.2, C_ICE, 0.95);
        s.text(&best_str, 108.0, 380.0, 9.2, C_BEAM_GOLD, 0.95);
        s.text_r("CLICK/SPACE: SPLIT  |  R-CLICK/X: FLIP H/V  |  R: RESTART", 522.0, 380.0, 8.2, C_TILE_LINE, 0.9);

        // Status overlays (level clear / win / game over)
        if self.s.over != 0 {
            let (title, sub, col) = if self.s.won != 0 {
                ("ALL 10 LEVELS CLEARED!", "VICTORY! PRESS R OR RESTART TO PLAY AGAIN", C_GREEN)
            } else {
                ("OUT OF LIVES — GAME OVER", "PRESS R OR RESTART TO RETRY", C_BEAM_RED)
            };
            s.rect(105.0, 166.0, 340.0, 66.0, 10.0, C_HUD_BG, 0.92);
            s.rect_outline(105.0, 166.0, 340.0, 66.0, 10.0, 1.4, col, 0.96);
            s.text_c(title, 275.0, 188.0, 14.0, col, 1.0);
            s.text_c(sub, 275.0, 212.0, 9.6, C_WHITE, 0.95);
        } else if self.s.clear_ms > 0 {
            s.rect(135.0, 168.0, 280.0, 60.0, 10.0, C_HUD_BG, 0.9);
            s.rect_outline(135.0, 168.0, 280.0, 60.0, 10.0, 1.3, C_GREEN, 0.95);
            let msg = format!("LEVEL {} CLEARED ({}%)", self.s.level + 1, pct);
            s.text_c(&msg, 275.0, 188.0, 13.0, C_GREEN, 1.0);
            s.text_c("PREPARE FOR NEXT LEVEL...", 275.0, 210.0, 9.5, C_BEAM_GOLD, 0.95);
        }

        // Portrait framing header and telemetry card
        if vy0 < -30.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_CAPTURED_EDGE, 0.55);
            s.text_c("JEZZBALL", STAGE_W * 0.5, -42.0, 20.0, C_ICE, 0.98);
            s.text_c("CONTAIN ATOMS TO >= 75% TO CLEAR EACH LEVEL", STAGE_W * 0.5, -18.0, 10.5, C_BEAM_CYAN, 0.9);
        }
        if vy1 > STAGE_H + 30.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_CAPTURED_EDGE, 0.6);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 74.0, 10.0, C_HUD_BG, 0.88);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 74.0, 10.0, 1.0, C_CAPTURED_EDGE, 0.85);
            let stat_line =
                format!("LEVEL {}/{}   AREA {}% / 75%   LIVES {}", self.s.level + 1, NUM_LEVELS, pct, self.s.lives);
            s.text_c(&stat_line, STAGE_W * 0.5, STAGE_H + 40.0, 11.2, C_WHITE, 0.98);
            let sub = "TAP CHAMBER TO SPLIT  •  TAP H/V PILL ABOVE TO FLIP";
            s.text_c(sub, STAGE_W * 0.5, STAGE_H + 64.0, 9.5, C_BEAM_GOLD, 0.95);
        }
    }
}

impl Game for Jezzball {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = Jezzball {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            atom_phase: 0.0,
            pulse_phase: 0.0,
            hover_icon: None,
            hover_orient: false,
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
            orient: ORIENT_V,
            ..Save::default()
        };
        self.setup_level(start_lvl);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.atom_phase = 0.0;
        self.pulse_phase = 0.0;
        self.hover_icon = None;
        self.hover_orient = false;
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
        self.atom_phase = (self.atom_phase + dt_s * 5.2) % TAU;
        self.pulse_phase = (self.pulse_phase + dt_s * 9.0) % TAU;

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        if self.s.clear_ms > 0 {
            let elapsed_clear = CLEAR_HOLD_MS - self.s.clear_ms;
            let skip = elapsed_clear >= CLEAR_SKIP_GRACE_MS && (input.pressed & wg::A) != 0;
            self.s.clear_ms = if skip { 0 } else { (self.s.clear_ms - dt_ms).max(0) };
            if self.s.clear_ms == 0 {
                let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                self.setup_level(next_lvl);
                let msg = format!("LEVEL {}", next_lvl + 1);
                self.popups.push(
                    &msg,
                    CHAMBER_X + CHAMBER_W * 0.5,
                    CHAMBER_Y + CHAMBER_H * 0.5,
                    14.0,
                    C_BEAM_GOLD,
                    800,
                );
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let mut events = 0u32;

        if (input.pressed & wg::B) != 0 {
            self.s.orient = 1 - self.s.orient;
            events |= wg::EV_BLIP;
        }

        // Smooth keyboard/D-pad aiming cursor
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        if (input.held & wg::LEFT) != 0 {
            dx -= 1.0;
        }
        if (input.held & wg::RIGHT) != 0 {
            dx += 1.0;
        }
        if (input.held & wg::UP) != 0 {
            dy -= 1.0;
        }
        if (input.held & wg::DOWN) != 0 {
            dy += 1.0;
        }
        if dx != 0.0 || dy != 0.0 {
            let len = dx.hypot(dy);
            self.s.cursor_x += (dx / len) * CURSOR_SPEED * dt_s;
            self.s.cursor_y += (dy / len) * CURSOR_SPEED * dt_s;
            self.clamp_cursor();
        }

        if (input.pressed & wg::A) != 0 {
            events |= self.try_fire_at_cursor();
        }

        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_dt = dt_s / substeps as f32;
        for _ in 0..substeps {
            let step_ev = self.step_physics(sub_dt);
            if (step_ev & (wg::EV_LEVEL | wg::EV_GAMEOVER)) != 0 {
                return step_ev;
            }
            events |= step_ev;
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_orient = p.inside && Self::orient_pill_rect().contains(p.x, p.y);

        if p.pressed & wg::M_LEFT != 0 && self.hover_icon == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if self.s.over != 0 {
            return 0;
        }

        if p.inside && Self::chamber_rect().contains(p.x, p.y) {
            self.s.cursor_x = p.x;
            self.s.cursor_y = p.y;
            self.clamp_cursor();
        }

        if (p.pressed & wg::M_RIGHT) != 0 {
            self.s.orient = 1 - self.s.orient;
            return wg::EV_BLIP;
        }

        if (p.pressed & wg::M_LEFT) != 0 {
            if self.hover_orient {
                self.s.orient = 1 - self.s.orient;
                return wg::EV_BLIP;
            }
            if self.s.clear_ms > 0 {
                if CLEAR_HOLD_MS - self.s.clear_ms >= CLEAR_SKIP_GRACE_MS {
                    self.s.clear_ms = 0;
                    let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                    self.setup_level(next_lvl);
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if p.inside && Self::chamber_rect().contains(p.x, p.y) {
                return self.try_fire_at_cursor();
            }
        }

        0
    }

    fn wheel(&mut self, lines: f32) -> u32 {
        if lines.abs() > 0.01 && self.s.over == 0 {
            self.s.orient = 1 - self.s.orient;
            return wg::EV_BLIP;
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
        let mut bg_key = hash(self.s.level as u32 + 1, &self.s.grid);
        bg_key = hash(bg_key, &[self.s.opt[0] as u8]);
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_NAVY_DEEP, C_VOID, 1.0);
            s.rect_grad(bx0, 12.0, bx1 - bx0, STAGE_H - 24.0, 0.0, C_BG_MID, C_VOID, 0.45);
            // Subtle outer circuitry accent lines
            s.line(bx0, 36.0, bx1, 36.0, 0.45, C_VIOLET, 0.35);
            s.line(bx0, 364.0, bx1, 364.0, 0.45, C_VIOLET, 0.35);
            self.draw_chamber_tiles(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_beams(s);
            self.draw_atoms(s);
            self.draw_cursor_preview(s);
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
        h = hash(h, &[hov, self.hover_orient as u8]);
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
            0 => self.area_pct(),
            1 => self.s.lives as i32,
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
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.orient > 1
            || self.s.clear_ms < 0
            || self.s.clear_ms > 5000
            || self.s.lives > 100
            || (self.s.lives == 0 && self.s.over == 0)
            || !(2..=MAX_ATOMS as u32).contains(&self.s.num_atoms)
        {
            return false;
        }
        if !self.s.cursor_x.is_finite()
            || !self.s.cursor_y.is_finite()
            || !(CHAMBER_X - 4.0..=CHAMBER_X + CHAMBER_W + 4.0).contains(&self.s.cursor_x)
            || !(CHAMBER_Y - 4.0..=CHAMBER_Y + CHAMBER_H + 4.0).contains(&self.s.cursor_y)
        {
            return false;
        }
        if self.s.grid.iter().any(|&c| c > CELL_CAPTURED) {
            return false;
        }

        let n = self.s.num_atoms as usize;
        for i in 0..n {
            let a = self.s.atoms[i];
            if !a.x.is_finite() || !a.y.is_finite() || !a.vx.is_finite() || !a.vy.is_finite() {
                return false;
            }
            if !(CHAMBER_X + ATOM_R - 1.0..=CHAMBER_X + CHAMBER_W - ATOM_R + 1.0).contains(&a.x)
                || !(CHAMBER_Y + ATOM_R - 1.0..=CHAMBER_Y + CHAMBER_H - ATOM_R + 1.0).contains(&a.y)
            {
                return false;
            }
            let spd = a.vx.hypot(a.vy);
            if !(10.0..=1000.0).contains(&spd) {
                return false;
            }
        }

        for b in &self.s.beams {
            if b.active > 1 || b.axis > 1 {
                return false;
            }
            if b.active != 0 {
                if b.dir != -1 && b.dir != 1 {
                    return false;
                }
                if !b.origin_px.is_finite() || !b.tip_px.is_finite() || !b.goal_px.is_finite() {
                    return false;
                }
                let max_coord = STAGE_W.max(STAGE_H) + 10.0;
                if !(0.0..=max_coord).contains(&b.origin_px)
                    || !(0.0..=max_coord).contains(&b.tip_px)
                    || !(0.0..=max_coord).contains(&b.goal_px)
                {
                    return false;
                }
                let max_axis = if b.axis == ORIENT_H { GRID_W as i32 } else { GRID_H as i32 };
                let max_fixed = if b.axis == ORIENT_H { GRID_H as i32 } else { GRID_W as i32 };
                if !(0..max_fixed).contains(&b.fixed)
                    || !(0..max_axis).contains(&b.start_cell)
                    || !(0..max_axis).contains(&b.target_cell)
                {
                    return false;
                }
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.atom_phase = 0.0;
        self.pulse_phase = 0.0;
        self.hover_icon = None;
        self.hover_orient = false;
        true
    }
}

wg::game!(Jezzball);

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

    fn plan_to_800x600(px: f32, py: f32) -> (i32, i32) {
        let k = (800.0f32 / STAGE_W).min(600.0f32 / STAGE_H);
        let ox = (800.0 - STAGE_W * k) * 0.5;
        let oy = (600.0 - STAGE_H * k) * 0.5;
        ((ox + px * k).round() as i32, (oy + py * k).round() as i32)
    }

    #[test]
    fn init_and_ten_level_picker() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for lvl in 0..NUM_LEVELS {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(100 + lvl as u32);
            wg_resize(800, 600);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_level_score(), 0);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), 0); // Area%
            assert_eq!(wg_stat(1), lvl + 2); // Lives
            assert_eq!(wg_stat(2), 0); // Time ms
            assert_eq!(wg_stat(3), -1);
            assert_eq!(WG_GAME.get().game.s.num_atoms as i32, lvl + 2);
        }
    }

    #[test]
    fn orientation_toggle_dual_beam_and_flood_region_capture() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);

        assert_eq!(WG_GAME.get().game.s.orient, ORIENT_V);

        // Toggle via B key -> Horizontal
        let ev_b = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_b & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.orient, ORIENT_H);

        // Toggle via right-click -> Vertical
        let (cx, cy) = plan_to_800x600(CHAMBER_X + 100.0, CHAMBER_Y + 100.0);
        wg_mouse(cx, cy, wg::M_RIGHT as i32);
        let ev_mr = wg_frame(0, 16);
        wg_mouse(cx, cy, 0);
        assert_ne!(ev_mr & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.orient, ORIENT_V);

        // Toggle via clickable HUD orientation pill -> Horizontal
        let pill = Jezzball::orient_pill_rect();
        let (px, py) = plan_to_800x600(pill.x + pill.w * 0.5, pill.y + pill.h * 0.5);
        wg_mouse(px, py, wg::M_LEFT as i32);
        let ev_pill = wg_frame(0, 16);
        wg_mouse(px, py, 0);
        assert_ne!(ev_pill & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.orient, ORIENT_H);

        // Park the 2 atoms inside the bottom half (`gy >= 12`) so row `gy = 4` splits cleanly
        {
            let g = &mut WG_GAME.get().game.s;
            g.atoms[0] = Atom { x: CHAMBER_X + 160.0, y: CHAMBER_Y + 240.0, vx: 90.0, vy: 80.0 };
            g.atoms[1] = Atom { x: CHAMBER_X + 340.0, y: CHAMBER_Y + 250.0, vx: -90.0, vy: 80.0 };
        }

        // Fire Horizontal wall along row `gy = 4` (`cx = 16`, `cy = 4`)
        let (fx, fy) = plan_to_800x600(CHAMBER_X + 16.5 * CELL, CHAMBER_Y + 4.5 * CELL);
        wg_mouse(fx, fy, wg::M_LEFT as i32);
        let fire_ev = wg_frame(0, 16);
        wg_mouse(fx, fy, 0);
        assert_ne!(fire_ev & wg::EV_BLIP as i32, 0);
        assert!(WG_GAME.get().game.beams_active());

        // Step frames until dual beams complete and flood_region captures rows 0..=3 (4 * 32 = 128 cells + 32 wall cells = 160 cells = 25%)
        for _ in 0..80 {
            wg_frame(0, 20);
        }
        assert!(!WG_GAME.get().game.beams_active());
        assert_eq!(wg_stat(0), 25); // 160 / 640 = 25% captured!
        assert!(wg_score() > 0);
        assert_eq!(wg_stat(1), 2); // No lives lost
    }

    #[test]
    fn level_clear_advances_and_final_level_wins() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Pre-fill rows 0..=14 (`15 * 32 = 480` -> let's pre-fill 14 rows = 448 cells = 70%),
        // then split row 15 horizontally while atoms stay in rows 17..=19 so flood_region triggers >= 75%
        {
            let g = &mut WG_GAME.get().game;
            for gy in 0..14 {
                for gx in 0..GRID_W {
                    g.set_cell(gx, gy, CELL_CAPTURED);
                }
            }
            g.s.orient = ORIENT_H;
            g.s.atoms[0] = Atom { x: CHAMBER_X + 120.0, y: CHAMBER_Y + 18.8 * CELL, vx: 90.0, vy: 18.0 };
            g.s.atoms[1] = Atom { x: CHAMBER_X + 360.0, y: CHAMBER_Y + 18.8 * CELL, vx: -90.0, vy: 18.0 };
            g.s.cursor_x = CHAMBER_X + 16.5 * CELL;
            g.s.cursor_y = CHAMBER_Y + 15.5 * CELL;
        }

        let mut clear_ev = 0;
        wg_frame(wg::A as i32, 16);
        for _ in 0..80 {
            let ev = wg_frame(0, 20);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                clear_ev = ev;
                break;
            }
        }
        assert_eq!(clear_ev, wg::EV_LEVEL as i32);
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Wait past celebration hold into Level 2
        for _ in 0..30 {
            wg_frame(0, 50);
        }
        assert_eq!(WG_GAME.get().game.s.level, 1);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 3);

        // Final level (Level 10 -> option 9): clearing >= 75% emits EV_LEVEL | EV_WIN | EV_GAMEOVER
        assert_eq!(wg_option(0, 9), 9);
        wg_init(88);
        wg_resize(800, 600);
        {
            let g = &mut WG_GAME.get().game;
            for gy in 0..14 {
                for gx in 0..GRID_W {
                    g.set_cell(gx, gy, CELL_CAPTURED);
                }
            }
            g.s.orient = ORIENT_H;
            for i in 0..g.s.num_atoms as usize {
                g.s.atoms[i] =
                    Atom { x: CHAMBER_X + (36.0 + i as f32 * 40.0), y: CHAMBER_Y + 18.8 * CELL, vx: 75.0, vy: 15.0 };
            }
            g.s.cursor_x = CHAMBER_X + 16.5 * CELL;
            g.s.cursor_y = CHAMBER_Y + 15.5 * CELL;
        }

        let mut win_ev = 0;
        wg_frame(wg::A as i32, 16);
        for _ in 0..80 {
            let ev = wg_frame(0, 20);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                win_ev = ev;
                break;
            }
        }
        assert_eq!(win_ev, (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_cleared(), 9);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_frame(wg::A as i32, 50), 0);
    }

    #[test]
    fn beam_hit_loses_lives_and_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);
        wg_resize(800, 600);
        assert_eq!(wg_stat(1), 2);

        // Strike 1: place atom directly in front of expanding right beam
        {
            let g = &mut WG_GAME.get().game.s;
            g.orient = ORIENT_H;
            g.atoms[0] = Atom { x: CHAMBER_X + 18.5 * CELL, y: CHAMBER_Y + 10.5 * CELL, vx: -85.0, vy: 85.0 };
            g.atoms[1] = Atom { x: CHAMBER_X + 400.0, y: CHAMBER_Y + 260.0, vx: -85.0, vy: -85.0 };
            g.cursor_x = CHAMBER_X + 16.5 * CELL;
            g.cursor_y = CHAMBER_Y + 10.5 * CELL;
        }
        let mut hit_ev = 0;
        let ev0 = wg_frame(wg::A as i32, 16);
        if (ev0 & wg::EV_HIT as i32) != 0 {
            hit_ev = ev0;
        }
        for _ in 0..20 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                hit_ev = ev;
                break;
            }
        }
        assert_ne!(hit_ev & wg::EV_HIT as i32, 0);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_over(), 0);

        // Finish remaining half-beam before second strike
        for _ in 0..60 {
            wg_frame(0, 20);
        }

        // Strike 2: shatter on remaining life emits EV_GAMEOVER | EV_LOSE exactly once
        {
            let g = &mut WG_GAME.get().game.s;
            g.orient = ORIENT_V;
            g.atoms[0] = Atom { x: CHAMBER_X + 16.5 * CELL, y: CHAMBER_Y + 14.5 * CELL, vx: 85.0, vy: -85.0 };
            g.atoms[1] = Atom { x: CHAMBER_X + 420.0, y: CHAMBER_Y + 260.0, vx: -85.0, vy: -85.0 };
            g.cursor_x = CHAMBER_X + 16.5 * CELL;
            g.cursor_y = CHAMBER_Y + 13.5 * CELL;
        }
        let mut go_count = 0;
        let mut go_ev = 0;
        let ev_a = wg_frame(wg::A as i32, 16);
        if (ev_a & wg::EV_GAMEOVER as i32) != 0 {
            go_count += 1;
            go_ev = ev_a;
        }
        for _ in 0..30 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                go_count += 1;
                go_ev = ev;
            }
        }
        assert_eq!(go_count, 1);
        assert_eq!(go_ev, (wg::EV_GAMEOVER | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // Subsequent frames must not re-emit gameover
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 20), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2);
        wg_init(303);
        wg_resize(800, 600);

        {
            let g = &mut WG_GAME.get().game;
            g.set_cell(5, 5, CELL_CAPTURED);
            g.set_cell(6, 5, CELL_CAPTURED);
            g.s.score = 420;
            g.s.orient = ORIENT_H;
        }
        for _ in 0..12 {
            wg_frame(0, 25);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_area = wg_stat(0);
        let saved_lives = wg_stat(1);
        let saved_time = wg_stat(2);
        assert!(saved_time > 0);

        for _ in 0..15 {
            wg_frame(0, 25);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_area);
        assert_eq!(wg_stat(1), saved_lives);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(WG_GAME.get().game.s.orient, ORIENT_H);

        // Reject 0xFF corruption
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // Reject 0x00 corruption
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        wg_resize(800, 600);
        assert!(wg_best(777) >= 777);
        WG_GAME.get().game.s.score = 150;
        wg_frame(0, 32);
        assert!(wg_stat(2) > 0);

        // Click top-right Restart icon button
        let (rx, ry) = plan_to_800x600(HUD_RIGHT - controls::R, HUD_BTN_Y);
        wg_mouse(rx, ry, wg::M_LEFT as i32);
        let ev = wg_frame(0, 0);
        wg_mouse(rx, ry, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert!(wg_best(-1) >= 777);

        // Press 'r' key to restart
        wg_frame(0, 32);
        assert!(wg_stat(2) > 0);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 0);
        assert_eq!(wg_stat(2), 0);
    }
}
