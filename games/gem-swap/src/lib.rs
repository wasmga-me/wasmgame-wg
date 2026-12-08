//! Bejeweled (Flash) (`gem-swap`) — native `wasmgame-wg` port decoded from
//! `Bejeweled.swf` (`flash/decoded/gem-swap/meta.json`, stage `468x342` @ 29 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/scripts/frame_30/DoAction.as`:
//!   - 8x8 gem grid with `types = 7` gem species (`Ruby`, `Emerald`, `Sapphire`, `Topaz`,
//!     `Amethyst`, `Diamond`, `Citrine`) and `offset = 36` cell cadence (`originx = 180`,
//!     `originy = 36` center-registered, fitted here at `(174.0, 34.0)` with `35.0` cell size
//!     for clear top-bar controls and bottom progress meter).
//!   - Classic (`!timed`) and Time Trial (`timed`) scoring/meter parameters:
//!     `mNormPMBase = 1.0`, `mNormPMMult = 0.5`, `mTimedPMBase = 2.0`, `mTimedPMMult = 0.5`,
//!     `mTimerDelay = 65` (~2.2s grace period per level before energy drain).
//! - `scripts/scripts/frame_40/DoAction.as`:
//!   - `doGame` / `hasSets`: seeds 8x8 board with zero initial 3-in-a-row sets and guarantees
//!     playable moves; `doPick` / `doSwap` (`swing = [2,3,5,8,8,5,3,2]`): smooth swap &
//!     invalid-swap bounce-back (`bads`).
//!   - `doKill` & `RemoveMarkedGems` & `doFill`: cascading match-3+ clearing, chain combo
//!     escalation (`moveClearCount` table: `10, 20, 30, 40, 60, 80, 110, 160` + length bonus),
//!     extended with authentic **Flame Gems** (4-in-a-row, 3x3 blast) and **Hypercubes**
//!     (5-in-a-row or T/L intersection, clears all gems of the swapped color).
//!   - `doHint`: 4-direction valid-move scan; on exhaustion, Classic enters `StartGameOverSequence`
//!     while Time Trial reshuffles via `doFall()` until the draining energy bar hits zero.
//! - `scripts/scripts/DefineButton2_87` & `frame_49/PlaceObject2_76_50` & `DefineSprite_202`:
//!   - Click-select + click-adjacent OR drag-swipe (`12` px threshold) + timed hint sparkles.

use core::f32::consts::{PI, TAU};
use core::fmt::Write as _;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{
    bytes_of, hash, hex, hsv, mix, Board, Game, Input, KeyRepeat, Plain, Pointer, Rng, Screen, A, B, DOWN, LEFT,
    M_LEFT, RIGHT, UP,
};

const SAVE_VERSION: u32 = 0x474D_5301;

const STAGE_W: f32 = 468.0;
const STAGE_H: f32 = 342.0;

const GRID_N: usize = 8;
const CELLS: usize = GRID_N * GRID_N;
const NUM_TYPES: u8 = 7;
const GEM_HYPER: u8 = 8;

const SPECIAL_NONE: u8 = 0;
const SPECIAL_FLAME: u8 = 1;
const SPECIAL_HYPERCUBE: u8 = 2;

const BOARD_X: f32 = 174.0;
const BOARD_Y: f32 = 34.0;
const CELL_SIZE: f32 = 35.0;
const BOARD_W: f32 = CELL_SIZE * GRID_N as f32;
const BOARD_H: f32 = CELL_SIZE * GRID_N as f32;

const HUD_RIGHT: f32 = 460.0;
const HUD_BTN_Y: f32 = 17.0;
const HINT_BTN_RECT: (f32, f32, f32, f32) = (22.0, 258.0, 128.0, 28.0);
const SWIPE_DRAG_DIST: f32 = 11.0;

const PHASE_IDLE: u32 = 0;
const PHASE_SWAP_FWD: u32 = 1;
const PHASE_SWAP_BACK: u32 = 2;
const PHASE_CLEAR: u32 = 3;
const PHASE_FALL: u32 = 4;
const PHASE_OVER: u32 = 5;

const SWAP_MS: i32 = 160;
const CLEAR_MS: i32 = 190;
const FALL_MS: i32 = 220;
const LEVEL_GRACE_MS: i32 = 2240;
const HINT_SHOW_MS: i32 = 3600;

// Classic Bejeweled Flash palette anchored to `flash/decoded/gem-swap/meta.json`
const C_BG_TOP: u32 = hex(0x061326);
const C_BG_MID: u32 = hex(0x0d2544);
const C_BG_BOT: u32 = hex(0x050e1c);
const C_BEVEL_LIGHT: u32 = hex(0xbdcddd);
const C_BEVEL_BLUE: u32 = hex(0x2467aa);
const C_BEVEL_MID: u32 = hex(0x1c5388);
const C_BEVEL_DEEP: u32 = hex(0x003066);
const C_PANEL_DARK: u32 = hex(0x061429);
const C_TILE_A: u32 = hex(0x0a1c36);
const C_TILE_B: u32 = hex(0x0f2748);
const C_CYAN: u32 = hex(0x99ffff);
const C_SKY: u32 = hex(0x6ba5ef);
const C_GOLD: u32 = hex(0xf7e169);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x040810);
const C_GREEN_GLOW: u32 = hex(0x66ff66);
const C_RED_WARN: u32 = hex(0xff3838);
const C_ORANGE: u32 = hex(0xff8c1a);

// 7 vivid jewel palettes: (outer_shadow, mid_body, crown_highlight, glint)
const GEM_COLORS: [(u32, u32, u32, u32); 7] = [
    // 1: Red Ruby
    (hex(0x9e091b), hex(0xf01c38), hex(0xff758a), hex(0xffd6dc)),
    // 2: Green Emerald
    (hex(0x007524), hex(0x10cc4c), hex(0x6eff96), hex(0xd4ffe0)),
    // 3: Blue Sapphire
    (hex(0x0a38a8), hex(0x2074ff), hex(0x7ac0ff), hex(0xdaf0ff)),
    // 4: Yellow Topaz
    (hex(0xb87600), hex(0xffcc18), hex(0xfff07a), hex(0xffffd8)),
    // 5: Purple Amethyst
    (hex(0x62109e), hex(0xb838f5), hex(0xe394ff), hex(0xf8dcff)),
    // 6: White Diamond
    (hex(0x6c8db0), hex(0xc6e2ff), hex(0xf0f8ff), hex(0xffffff)),
    // 7: Orange Citrine
    (hex(0xb23c00), hex(0xff780c), hex(0xffba5c), hex(0xffe8c4)),
];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub key_repeat: KeyRepeat,
    pub best: u32,
    pub score: u32,
    pub matches: u32,
    pub level: u32,
    pub combo: u32,
    pub max_combo: u32,
    pub move_clears: u32,
    pub elapsed_ms: i32,
    pub phase: u32,
    pub phase_ms: i32,
    pub grace_ms: i32,
    pub gameover_emitted: u32,
    pub pending_events: u32,
    pub level_up_pending: u32,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub sel_x: i32,
    pub sel_y: i32,
    pub swap_ax: i32,
    pub swap_ay: i32,
    pub swap_bx: i32,
    pub swap_by: i32,
    pub hint_ax: i32,
    pub hint_ay: i32,
    pub hint_bx: i32,
    pub hint_by: i32,
    pub hint_ms: i32,
    pub bar: f32,
    pub idle_s: f32,
    pub drag_active: u32,
    pub drag_swiped: u32,
    pub drag_cell_x: i32,
    pub drag_cell_y: i32,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub grid: [u8; CELLS],
    pub special: [u8; CELLS],
    pub clear_mask: [u8; CELLS],
    pub promote_special: [u8; CELLS],
    pub fall_dist: [u8; CELLS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            key_repeat: KeyRepeat(0),
            best: 0,
            score: 0,
            matches: 0,
            level: 1,
            combo: 0,
            max_combo: 0,
            move_clears: 0,
            elapsed_ms: 0,
            phase: PHASE_IDLE,
            phase_ms: 0,
            grace_ms: LEVEL_GRACE_MS,
            gameover_emitted: 0,
            pending_events: 0,
            level_up_pending: 0,
            cursor_x: 3,
            cursor_y: 3,
            sel_x: -1,
            sel_y: -1,
            swap_ax: 0,
            swap_ay: 0,
            swap_bx: 0,
            swap_by: 0,
            hint_ax: 0,
            hint_ay: 0,
            hint_bx: 0,
            hint_by: 0,
            hint_ms: 0,
            bar: 0.0,
            idle_s: 0.0,
            drag_active: 0,
            drag_swiped: 0,
            drag_cell_x: 0,
            drag_cell_y: 0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            grid: [1; CELLS],
            special: [SPECIAL_NONE; CELLS],
            clear_mask: [0; CELLS],
            promote_special: [SPECIAL_NONE; CELLS],
            fall_dist: [0; CELLS],
        }
    }
}

pub struct GemSwap {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    anim_phase: f32,
    hover_icon: Option<Icon>,
    hover_hint: bool,
    hover_cell: Option<(i32, i32)>,
}

impl Default for GemSwap {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn idx(x: i32, y: i32) -> usize {
    (y as usize) * GRID_N + (x as usize)
}

#[inline]
fn in_bounds(x: i32, y: i32) -> bool {
    (0..GRID_N as i32).contains(&x) && (0..GRID_N as i32).contains(&y)
}

#[inline]
fn cell_center(x: i32, y: i32) -> (f32, f32) {
    (BOARD_X + (x as f32 + 0.5) * CELL_SIZE, BOARD_Y + (y as f32 + 0.5) * CELL_SIZE)
}

fn gem_name(kind: u8) -> &'static str {
    match kind {
        1 => "Ruby",
        2 => "Emerald",
        3 => "Sapphire",
        4 => "Topaz",
        5 => "Amethyst",
        6 => "Diamond",
        7 => "Citrine",
        GEM_HYPER => "Hypercube",
        _ => "Gem",
    }
}

fn gem_fx_color(kind: u8, rng: &mut Rng) -> u32 {
    if (1..=NUM_TYPES).contains(&kind) {
        GEM_COLORS[(kind - 1) as usize].2
    } else {
        hsv(rng.float(), 0.9, 1.0)
    }
}

fn square_coord(x: i32, y: i32) -> (char, i32) {
    let col = (b'A' + (x.clamp(0, 7) as u8)) as char;
    let row = y.clamp(0, 7) + 1;
    (col, row)
}

impl GemSwap {
    fn is_timed(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn point_multiplier(&self) -> f32 {
        let lvl = self.s.level.saturating_sub(1) as f32;
        if self.is_timed() {
            2.0 + lvl * 0.5
        } else {
            1.0 + lvl * 0.5
        }
    }

    fn level_goal_points(&self) -> f32 {
        let lvl = self.s.level.saturating_sub(1) as f32;
        let mult = self.point_multiplier();
        if self.is_timed() {
            (250.0 + lvl * 15.0) * mult
        } else {
            (300.0 + lvl * 100.0) * mult
        }
    }

    fn time_drain_per_sec(&self) -> f32 {
        let lvl = self.s.level.saturating_sub(1) as f32;
        let base = 0.0115 + lvl * 0.0032;
        let accel = (self.s.idle_s * 0.00045).min(0.014);
        base + accel
    }

    fn has_matches(&self) -> bool {
        for y in 0..GRID_N as i32 {
            let mut run = 1;
            let mut prev = self.s.grid[idx(0, y)];
            for x in 1..GRID_N as i32 {
                let g = self.s.grid[idx(x, y)];
                if g == prev && (1..=NUM_TYPES).contains(&g) {
                    run += 1;
                    if run >= 3 {
                        return true;
                    }
                } else {
                    prev = g;
                    run = 1;
                }
            }
        }
        for x in 0..GRID_N as i32 {
            let mut run = 1;
            let mut prev = self.s.grid[idx(x, 0)];
            for y in 1..GRID_N as i32 {
                let g = self.s.grid[idx(x, y)];
                if g == prev && (1..=NUM_TYPES).contains(&g) {
                    run += 1;
                    if run >= 3 {
                        return true;
                    }
                } else {
                    prev = g;
                    run = 1;
                }
            }
        }
        false
    }

    fn creates_line_at(&self, x: i32, y: i32) -> bool {
        let g = self.s.grid[idx(x, y)];
        if !(1..=NUM_TYPES).contains(&g) {
            return false;
        }
        let mut h = 1;
        let mut cx = x - 1;
        while cx >= 0 && self.s.grid[idx(cx, y)] == g {
            h += 1;
            cx -= 1;
        }
        cx = x + 1;
        while cx < GRID_N as i32 && self.s.grid[idx(cx, y)] == g {
            h += 1;
            cx += 1;
        }
        if h >= 3 {
            return true;
        }
        let mut v = 1;
        let mut cy = y - 1;
        while cy >= 0 && self.s.grid[idx(x, cy)] == g {
            v += 1;
            cy -= 1;
        }
        cy = y + 1;
        while cy < GRID_N as i32 && self.s.grid[idx(x, cy)] == g {
            v += 1;
            cy += 1;
        }
        v >= 3
    }

    fn find_valid_move(&mut self) -> Option<(i32, i32, i32, i32)> {
        // Any Hypercube swapped with any orthogonal neighbor is always valid
        for y in 0..GRID_N as i32 {
            for x in 0..GRID_N as i32 {
                if self.s.special[idx(x, y)] == SPECIAL_HYPERCUBE || self.s.grid[idx(x, y)] == GEM_HYPER {
                    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                        let (nx, ny) = (x + dx, y + dy);
                        if in_bounds(nx, ny) {
                            return Some((x, y, nx, ny));
                        }
                    }
                }
            }
        }

        // Check horizontal and vertical swaps
        for y in 0..GRID_N as i32 {
            for x in 0..GRID_N as i32 {
                let a = idx(x, y);
                if x + 1 < GRID_N as i32 {
                    let b = idx(x + 1, y);
                    if self.s.grid[a] != self.s.grid[b] {
                        self.s.grid.swap(a, b);
                        let ok = self.creates_line_at(x, y) || self.creates_line_at(x + 1, y);
                        self.s.grid.swap(a, b);
                        if ok {
                            return Some((x, y, x + 1, y));
                        }
                    }
                }
                if y + 1 < GRID_N as i32 {
                    let b = idx(x, y + 1);
                    if self.s.grid[a] != self.s.grid[b] {
                        self.s.grid.swap(a, b);
                        let ok = self.creates_line_at(x, y) || self.creates_line_at(x, y + 1);
                        self.s.grid.swap(a, b);
                        if ok {
                            return Some((x, y, x, y + 1));
                        }
                    }
                }
            }
        }
        None
    }

    fn fill_no_matches_grid(&mut self) {
        self.s.special = [SPECIAL_NONE; CELLS];
        self.s.clear_mask = [0; CELLS];
        self.s.promote_special = [SPECIAL_NONE; CELLS];
        for y in 0..GRID_N as i32 {
            for x in 0..GRID_N as i32 {
                let ban_h = if x >= 2 && self.s.grid[idx(x - 1, y)] == self.s.grid[idx(x - 2, y)] {
                    self.s.grid[idx(x - 1, y)]
                } else {
                    0
                };
                let ban_v = if y >= 2 && self.s.grid[idx(x, y - 1)] == self.s.grid[idx(x, y - 2)] {
                    self.s.grid[idx(x, y - 1)]
                } else {
                    0
                };
                let mut avail = [0u8; NUM_TYPES as usize];
                let mut count = 0usize;
                for c in 1..=NUM_TYPES {
                    if c != ban_h && c != ban_v {
                        avail[count] = c;
                        count += 1;
                    }
                }
                let pick = self.s.rng.range(0, count as i32 - 1) as usize;
                self.s.grid[idx(x, y)] = avail[pick];
            }
        }
    }

    fn seed_playable_board(&mut self) {
        for _ in 0..32 {
            self.fill_no_matches_grid();
            if self.find_valid_move().is_some() {
                return;
            }
        }
        // Deterministic guaranteed playable fallback without pre-matches
        let c0 = 1 + (self.s.rng.next() % NUM_TYPES as u32) as u8;
        let c1 = if c0 == NUM_TYPES { 1 } else { c0 + 1 };
        self.s.grid[idx(0, 0)] = c0;
        self.s.grid[idx(1, 0)] = c0;
        self.s.grid[idx(2, 0)] = c1;
        self.s.grid[idx(2, 1)] = c0;
        if self.has_matches() {
            self.fill_no_matches_grid();
        }
    }

    fn award_points(&mut self, pts: u32) {
        self.s.score = self.s.score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);
        let goal = self.level_goal_points().max(1.0);
        let delta = if self.is_timed() { pts as f32 / (goal * 2.0) } else { pts as f32 / goal };
        self.s.bar = (self.s.bar + delta).min(1.0);
        if self.s.bar >= 0.9999 {
            self.s.bar = 1.0;
            self.s.level_up_pending = 1;
        }
    }

    fn begin_swap(&mut self, ax: i32, ay: i32, bx: i32, by: i32) -> u32 {
        if self.s.phase != PHASE_IDLE || !in_bounds(ax, ay) || !in_bounds(bx, by) {
            return 0;
        }
        if (ax - bx).abs() + (ay - by).abs() != 1 {
            return 0;
        }
        self.s.sel_x = -1;
        self.s.sel_y = -1;
        self.s.swap_ax = ax;
        self.s.swap_ay = ay;
        self.s.swap_bx = bx;
        self.s.swap_by = by;
        self.s.phase = PHASE_SWAP_FWD;
        self.s.phase_ms = 0;
        self.s.cursor_x = bx;
        self.s.cursor_y = by;
        wg::EV_BLIP
    }

    fn select_or_swap(&mut self, x: i32, y: i32) -> (u32, &'static str) {
        if self.s.phase != PHASE_IDLE || !in_bounds(x, y) {
            return (0, "");
        }
        self.s.cursor_x = x;
        self.s.cursor_y = y;

        if self.s.sel_x < 0 {
            self.s.sel_x = x;
            self.s.sel_y = y;
            return (wg::EV_BLIP, "selected");
        }
        if self.s.sel_x == x && self.s.sel_y == y {
            self.s.sel_x = -1;
            self.s.sel_y = -1;
            return (wg::EV_BLIP, "deselected");
        }
        let dist = (self.s.sel_x - x).abs() + (self.s.sel_y - y).abs();
        if dist == 1 {
            let (ax, ay) = (self.s.sel_x, self.s.sel_y);
            let ev = self.begin_swap(ax, ay, x, y);
            return (ev, "swapped");
        }
        self.s.sel_x = x;
        self.s.sel_y = y;
        (wg::EV_BLIP, "selected")
    }

    fn trigger_hint(&mut self) -> Option<(i32, i32, i32, i32)> {
        if self.s.phase != PHASE_IDLE {
            return None;
        }
        if let Some((ax, ay, bx, by)) = self.find_valid_move() {
            self.s.hint_ax = ax;
            self.s.hint_ay = ay;
            self.s.hint_bx = bx;
            self.s.hint_by = by;
            self.s.hint_ms = HINT_SHOW_MS;
            let (cx, cy) = cell_center(ax, ay);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, C_GOLD, 0.9, 420, true);
            let (cx2, cy2) = cell_center(bx, by);
            self.fx.emit(cx2, cy2, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, C_GOLD, 0.9, 420, true);
            Some((ax, ay, bx, by))
        } else {
            None
        }
    }

    fn spawn_clear_fx(&mut self, cell_idx: usize, kind: u8, special: u8) {
        let gx = (cell_idx % GRID_N) as i32;
        let gy = (cell_idx / GRID_N) as i32;
        let (cx, cy) = cell_center(gx, gy);
        let col = gem_fx_color(kind, &mut self.s.rng);
        self.fx.burst(&mut self.s.rng, cx, cy, 7, 115.0, 3.0, 380, col, 140.0);
        if special == SPECIAL_FLAME {
            self.fx.burst(&mut self.s.rng, cx, cy, 18, 175.0, 4.6, 520, C_ORANGE, 90.0);
            self.fx.burst(&mut self.s.rng, cx, cy, 12, 140.0, 3.6, 420, C_GOLD, 40.0);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 4.0, 52.0, C_ORANGE, 0.95, 360, true);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 2.0, 36.0, C_WHITE, 0.9, 260, true);
        } else if special == SPECIAL_HYPERCUBE {
            self.fx.burst(&mut self.s.rng, cx, cy, 24, 195.0, 4.2, 580, C_CYAN, 20.0);
            self.fx.burst(&mut self.s.rng, cx, cy, 16, 160.0, 3.8, 520, C_GOLD, 20.0);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 4.0, 48.0, C_WHITE, 0.95, 420, true);
        }
    }

    fn resolve_hypercube_swap(&mut self, a: (i32, i32), b: (i32, i32)) -> u32 {
        let ia = idx(a.0, a.1);
        let ib = idx(b.0, b.1);
        let a_hyper = self.s.special[ia] == SPECIAL_HYPERCUBE || self.s.grid[ia] == GEM_HYPER;
        let b_hyper = self.s.special[ib] == SPECIAL_HYPERCUBE || self.s.grid[ib] == GEM_HYPER;

        self.s.clear_mask = [0; CELLS];
        self.s.promote_special = [SPECIAL_NONE; CELLS];
        self.s.combo = self.s.combo.saturating_add(1);
        self.s.max_combo = self.s.max_combo.max(self.s.combo);
        self.s.matches = self.s.matches.saturating_add(1);
        self.s.hint_ms = 0;
        self.s.idle_s = 0.0;

        let mut blast_queue = [0usize; CELLS];
        let mut q_len = 0usize;

        if a_hyper && b_hyper {
            for i in 0..CELLS {
                self.s.clear_mask[i] = 1;
                self.spawn_clear_fx(i, self.s.grid[i], self.s.special[i]);
            }
            let pts = ((64 * 20) as f32 * self.point_multiplier()).floor() as u32;
            self.award_points(pts);
            self.shake.trigger(8.5, 420);
            self.popups.push("SUPERNOVA!", BOARD_X + BOARD_W * 0.5, BOARD_Y + BOARD_H * 0.5, 16.0, C_GOLD, 950);
        } else {
            let (h_idx, other_idx) = if a_hyper { (ia, ib) } else { (ib, ia) };
            let target_color = self.s.grid[other_idx];
            self.s.clear_mask[h_idx] = 1;
            self.spawn_clear_fx(h_idx, GEM_HYPER, SPECIAL_HYPERCUBE);

            let (hx, hy) = ((h_idx % GRID_N) as i32, (h_idx / GRID_N) as i32);
            let (hcx, hcy) = cell_center(hx, hy);
            let mut cleared = 1u32;

            for i in 0..CELLS {
                if self.s.grid[i] == target_color {
                    self.s.clear_mask[i] = 1;
                    cleared += 1;
                    if self.s.special[i] == SPECIAL_FLAME && q_len < CELLS {
                        blast_queue[q_len] = i;
                        q_len += 1;
                    }
                    let (gx, gy) = ((i % GRID_N) as i32, (i / GRID_N) as i32);
                    let (tcx, tcy) = cell_center(gx, gy);
                    let ray_col = gem_fx_color(target_color, &mut self.s.rng);
                    self.fx.emit(
                        (hcx + tcx) * 0.5,
                        (hcy + tcy) * 0.5,
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        4.0,
                        18.0,
                        ray_col,
                        0.85,
                        280,
                        true,
                    );
                    self.spawn_clear_fx(i, self.s.grid[i], self.s.special[i]);
                }
            }

            self.detonate_flames(&mut blast_queue, &mut q_len);
            let pts = (((50 + cleared * 15) as f32) * self.point_multiplier()).floor() as u32;
            self.award_points(pts);
            self.shake.trigger(6.0, 340);
            self.popups.push("HYPERCUBE!", hcx, (hcy - 12.0).max(BOARD_Y + 18.0), 14.0, C_CYAN, 880);
            let pts_str = format!("+{pts}");
            self.popups.push(&pts_str, hcx, (hcy + 8.0).min(BOARD_Y + BOARD_H - 12.0), 12.0, C_GOLD, 760);
        }

        self.s.phase = PHASE_CLEAR;
        self.s.phase_ms = 0;
        wg::EV_HIT
    }

    fn detonate_flames(&mut self, queue: &mut [usize; CELLS], q_len: &mut usize) {
        let mut head = 0usize;
        while head < *q_len {
            let f_idx = queue[head];
            head += 1;
            let fx = (f_idx % GRID_N) as i32;
            let fy = (f_idx / GRID_N) as i32;
            let f_col = self.s.grid[f_idx];
            self.spawn_clear_fx(f_idx, f_col, SPECIAL_FLAME);
            let (cx, cy) = cell_center(fx, fy);
            self.popups.push("FLAME!", cx, (cy - 10.0).max(BOARD_Y + 16.0), 12.5, C_ORANGE, 750);
            self.shake.trigger(4.8, 260);

            for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = fx + dx;
                    let ny = fy + dy;
                    if !in_bounds(nx, ny) {
                        continue;
                    }
                    let ni = idx(nx, ny);
                    if self.s.promote_special[ni] != SPECIAL_NONE {
                        continue;
                    }
                    if self.s.clear_mask[ni] == 0 {
                        self.s.clear_mask[ni] = 1;
                        self.spawn_clear_fx(ni, self.s.grid[ni], SPECIAL_NONE);
                        if self.s.special[ni] == SPECIAL_FLAME && *q_len < CELLS {
                            queue[*q_len] = ni;
                            *q_len += 1;
                        } else if self.s.special[ni] == SPECIAL_HYPERCUBE && (1..=NUM_TYPES).contains(&f_col) {
                            for k in 0..CELLS {
                                if self.s.grid[k] == f_col
                                    && self.s.clear_mask[k] == 0
                                    && self.s.promote_special[k] == SPECIAL_NONE
                                {
                                    self.s.clear_mask[k] = 1;
                                    self.spawn_clear_fx(k, self.s.grid[k], self.s.special[k]);
                                    if self.s.special[k] == SPECIAL_FLAME && *q_len < CELLS {
                                        queue[*q_len] = k;
                                        *q_len += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn resolve_matches(&mut self, swapped: Option<((i32, i32), (i32, i32))>) -> u32 {
        self.s.clear_mask = [0; CELLS];
        self.s.promote_special = [SPECIAL_NONE; CELLS];

        let mut h_len = [0u8; CELLS];
        let mut v_len = [0u8; CELLS];

        for y in 0..GRID_N as i32 {
            let mut x = 0i32;
            while x < GRID_N as i32 {
                let g = self.s.grid[idx(x, y)];
                let mut len = 1i32;
                while x + len < GRID_N as i32 && self.s.grid[idx(x + len, y)] == g {
                    len += 1;
                }
                if len >= 3 && (1..=NUM_TYPES).contains(&g) {
                    for k in 0..len {
                        let i = idx(x + k, y);
                        h_len[i] = h_len[i].max(len as u8);
                    }
                }
                x += len;
            }
        }

        for x in 0..GRID_N as i32 {
            let mut y = 0i32;
            while y < GRID_N as i32 {
                let g = self.s.grid[idx(x, y)];
                let mut len = 1i32;
                while y + len < GRID_N as i32 && self.s.grid[idx(x, y + len)] == g {
                    len += 1;
                }
                if len >= 3 && (1..=NUM_TYPES).contains(&g) {
                    for k in 0..len {
                        let i = idx(x, y + k);
                        v_len[i] = v_len[i].max(len as u8);
                    }
                }
                y += len;
            }
        }

        let mut visited = [false; CELLS];
        let mut blast_queue = [0usize; CELLS];
        let mut q_len = 0usize;
        let mut total_pts = 0u32;
        let mut found_groups = 0u32;

        let swap_a = swapped.map(|(a, _)| idx(a.0, a.1));
        let swap_b = swapped.map(|(_, b)| idx(b.0, b.1));

        for start in 0..CELLS {
            if visited[start] || (h_len[start] == 0 && v_len[start] == 0) {
                continue;
            }
            let color = self.s.grid[start];
            let mut comp = [0usize; CELLS];
            let mut comp_len = 0usize;
            let mut stack = [0usize; CELLS];
            let mut sp = 1usize;
            stack[0] = start;
            visited[start] = true;

            while sp > 0 {
                sp -= 1;
                let cur = stack[sp];
                comp[comp_len] = cur;
                comp_len += 1;
                let cx = (cur % GRID_N) as i32;
                let cy = (cur / GRID_N) as i32;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nx = cx + dx;
                    let ny = cy + dy;
                    if !in_bounds(nx, ny) {
                        continue;
                    }
                    let ni = idx(nx, ny);
                    if !visited[ni] && (h_len[ni] > 0 || v_len[ni] > 0) && self.s.grid[ni] == color {
                        visited[ni] = true;
                        stack[sp] = ni;
                        sp += 1;
                    }
                }
            }

            found_groups += 1;
            self.s.matches = self.s.matches.saturating_add(1);
            self.s.move_clears = self.s.move_clears.saturating_add(1);

            let mut max_h = 0u8;
            let mut max_v = 0u8;
            let mut has_tl = false;
            let mut tl_idx = None;
            let mut swap_in_comp = None;
            let mut sum_x = 0.0f32;
            let mut sum_y = 0.0f32;

            for &ci in &comp[..comp_len] {
                max_h = max_h.max(h_len[ci]);
                max_v = max_v.max(v_len[ci]);
                if h_len[ci] >= 3 && v_len[ci] >= 3 {
                    has_tl = true;
                    tl_idx = Some(ci);
                }
                if Some(ci) == swap_a || Some(ci) == swap_b {
                    swap_in_comp = Some(ci);
                }
                let (gx, gy) = ((ci % GRID_N) as i32, (ci / GRID_N) as i32);
                let (cx, cy) = cell_center(gx, gy);
                sum_x += cx;
                sum_y += cy;
            }

            let spawn_special = if max_h >= 5 || max_v >= 5 || has_tl {
                SPECIAL_HYPERCUBE
            } else if max_h == 4 || max_v == 4 {
                SPECIAL_FLAME
            } else {
                SPECIAL_NONE
            };

            let spawn_idx = if spawn_special != SPECIAL_NONE {
                Some(swap_in_comp.or(tl_idx).unwrap_or(comp[comp_len / 2]))
            } else {
                None
            };

            for &ci in &comp[..comp_len] {
                if self.s.special[ci] == SPECIAL_FLAME && q_len < CELLS {
                    blast_queue[q_len] = ci;
                    q_len += 1;
                }
                if Some(ci) == spawn_idx {
                    self.s.promote_special[ci] = spawn_special;
                } else {
                    self.s.clear_mask[ci] = 1;
                    self.spawn_clear_fx(ci, color, SPECIAL_NONE);
                }
            }

            // Flash Bejeweled moveClearCount score table (`frame_40/DoAction.as`)
            let mut base_pts: u32 = match self.s.move_clears {
                1 => 10,
                2 => 20,
                3 => 30,
                4 => 40,
                5 => 60,
                6 => 80,
                7 => 110,
                8 => 160,
                n => 160 + (n - 8) * 30,
            };
            if comp_len > 3 {
                base_pts += (comp_len as u32 - 3) * 10;
            }
            if comp_len > 5 {
                base_pts += (comp_len as u32 - 5) * 10;
            }
            if spawn_special == SPECIAL_FLAME {
                base_pts += 20;
            } else if spawn_special == SPECIAL_HYPERCUBE {
                base_pts += 40;
            }
            let pts = (base_pts as f32 * self.point_multiplier()).floor() as u32;
            total_pts = total_pts.saturating_add(pts);

            let avg_x = sum_x / comp_len as f32;
            let avg_y = sum_y / comp_len as f32;
            let pts_label = format!("+{pts}");
            self.popups.push(&pts_label, avg_x, avg_y.max(BOARD_Y + 14.0), 11.5, C_WHITE, 720);
        }

        if found_groups == 0 {
            return 0;
        }

        self.s.combo = self.s.combo.saturating_add(1);
        self.s.max_combo = self.s.max_combo.max(self.s.combo);
        self.s.hint_ms = 0;
        self.s.idle_s = 0.0;

        let before_blasts: u32 = self.s.clear_mask.iter().map(|&m| m as u32).sum();
        self.detonate_flames(&mut blast_queue, &mut q_len);
        let after_blasts: u32 = self.s.clear_mask.iter().map(|&m| m as u32).sum();
        if after_blasts > before_blasts {
            let extra = after_blasts - before_blasts;
            let flame_pts = ((extra * 10 + 20) as f32 * self.point_multiplier()).floor() as u32;
            total_pts = total_pts.saturating_add(flame_pts);
        }

        self.award_points(total_pts);

        if self.s.combo >= 2 {
            let combo_str = if self.s.combo >= 4 {
                format!("{}x MEGA CASCADE!", self.s.combo)
            } else {
                format!("{}x CASCADE!", self.s.combo)
            };
            self.popups.push(&combo_str, BOARD_X + BOARD_W * 0.5, BOARD_Y + 46.0, 13.5, C_GOLD, 880);
            self.shake.trigger((2.2 + self.s.combo as f32 * 0.9).min(7.5), 240);
        }

        self.s.phase = PHASE_CLEAR;
        self.s.phase_ms = 0;
        wg::EV_HIT
    }

    fn apply_gravity_and_refill(&mut self) {
        self.s.fall_dist = [0; CELLS];

        // First apply any newly promoted Flame / Hypercube specials
        for i in 0..CELLS {
            let p = self.s.promote_special[i];
            if p == SPECIAL_FLAME {
                self.s.special[i] = SPECIAL_FLAME;
                self.s.clear_mask[i] = 0;
                let (gx, gy) = ((i % GRID_N) as i32, (i / GRID_N) as i32);
                let (cx, cy) = cell_center(gx, gy);
                self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0, C_ORANGE, 0.9, 320, true);
                self.popups.push("FLAME GEM!", cx, (cy - 14.0).max(BOARD_Y + 14.0), 10.5, C_ORANGE, 720);
            } else if p == SPECIAL_HYPERCUBE {
                self.s.special[i] = SPECIAL_HYPERCUBE;
                self.s.grid[i] = GEM_HYPER;
                self.s.clear_mask[i] = 0;
                let (gx, gy) = ((i % GRID_N) as i32, (i / GRID_N) as i32);
                let (cx, cy) = cell_center(gx, gy);
                self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 3.0, 28.0, C_CYAN, 0.95, 360, true);
                self.popups.push("HYPERCUBE!", cx, (cy - 14.0).max(BOARD_Y + 14.0), 11.0, C_CYAN, 780);
            }
            self.s.promote_special[i] = SPECIAL_NONE;
        }

        for x in 0..GRID_N as i32 {
            let mut write_y = (GRID_N - 1) as i32;
            for read_y in (0..GRID_N as i32).rev() {
                let ri = idx(x, read_y);
                if self.s.clear_mask[ri] == 0 {
                    let wi = idx(x, write_y);
                    self.s.grid[wi] = self.s.grid[ri];
                    self.s.special[wi] = self.s.special[ri];
                    self.s.fall_dist[wi] = (write_y - read_y) as u8;
                    write_y -= 1;
                }
            }
            let drop_rows = (write_y + 1) as u8;
            for y in 0..=write_y {
                let wi = idx(x, y);
                self.s.grid[wi] = 1 + (self.s.rng.next() % NUM_TYPES as u32) as u8;
                self.s.special[wi] = SPECIAL_NONE;
                self.s.fall_dist[wi] = drop_rows;
            }
        }
        self.s.clear_mask = [0; CELLS];
        self.s.phase = PHASE_FALL;
        self.s.phase_ms = 0;
    }

    fn trigger_full_reshuffle(&mut self) {
        self.seed_playable_board();
        self.s.fall_dist.fill(GRID_N as u8);
        self.s.sel_x = -1;
        self.s.sel_y = -1;
        self.s.hint_ms = 0;
        self.s.phase = PHASE_FALL;
        self.s.phase_ms = 0;
        self.popups.push("NO MOVES! REFILL", BOARD_X + BOARD_W * 0.5, BOARD_Y + 60.0, 12.0, C_GOLD, 950);
    }

    fn finish_settle(&mut self) -> u32 {
        let mut events = 0u32;
        if self.s.level_up_pending != 0 {
            self.s.level_up_pending = 0;
            self.s.level = self.s.level.saturating_add(1);
            let bonus = self.s.level * 100;
            self.s.score = self.s.score.saturating_add(bonus);
            self.s.best = self.s.best.max(self.s.score);
            self.s.bar = if self.is_timed() { 0.5 } else { 0.0 };
            self.s.grace_ms = LEVEL_GRACE_MS;
            self.s.idle_s = 0.0;
            events |= wg::EV_LEVEL;
            let lbl = format!("LEVEL {}!", self.s.level);
            self.popups.push(&lbl, BOARD_X + BOARD_W * 0.5, BOARD_Y + BOARD_H * 0.5, 16.0, C_GREEN_GLOW, 950);
            self.fx.burst(
                &mut self.s.rng,
                BOARD_X + BOARD_W * 0.5,
                BOARD_Y + BOARD_H * 0.5,
                28,
                210.0,
                4.2,
                620,
                C_GOLD,
                40.0,
            );
            self.fx.emit(
                BOARD_X + BOARD_W * 0.5,
                BOARD_Y + BOARD_H * 0.5,
                0.0,
                0.0,
                0.0,
                0.0,
                10.0,
                130.0,
                C_CYAN,
                0.85,
                520,
                true,
            );
        }

        if self.find_valid_move().is_none() {
            if self.is_timed() {
                self.trigger_full_reshuffle();
                return events | wg::EV_BLIP;
            } else {
                self.s.phase = PHASE_OVER;
                self.s.phase_ms = 0;
                self.popups.push(
                    "NO MORE MOVES!",
                    BOARD_X + BOARD_W * 0.5,
                    BOARD_Y + BOARD_H * 0.5,
                    14.0,
                    C_ORANGE,
                    1200,
                );
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    events |= wg::EV_GAMEOVER | wg::EV_LOSE;
                }
                return events;
            }
        }

        self.s.combo = 0;
        self.s.move_clears = 0;
        self.s.phase = PHASE_IDLE;
        self.s.phase_ms = 0;
        events
    }

    fn restart(&mut self) {
        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
        self.start(next_seed);
    }

    fn draw_background_scene(&self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (vx0, vy0, vx1, vy1) = s.visible();
            s.rect_grad(vx0, vy0, vx1 - vx0, vy1 - vy0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
            s.rect_grad(vx0, 18.0, vx1 - vx0, STAGE_H - 36.0, 0.0, C_BG_MID, C_BG_BOT, 0.55);

            // Subtle ambient jewel lattice lines in full-bleed background
            let mut gx = (vx0 / 36.0).floor() * 36.0;
            while gx <= vx1 {
                s.line(gx, vy0, gx, vy1, 0.35, C_BEVEL_MID, 0.16);
                gx += 36.0;
            }
            let mut gy = (vy0 / 36.0).floor() * 36.0;
            while gy <= vy1 {
                s.line(vx0, gy, vx1, gy, 0.35, C_BEVEL_MID, 0.14);
                gy += 36.0;
            }

            // Left console housing
            s.shadow(10.0, 10.0, 152.0, 322.0, 10.0, 6.0, C_BLACK, 0.45);
            s.rect_grad(10.0, 10.0, 152.0, 322.0, 10.0, C_BEVEL_BLUE, C_BEVEL_DEEP, 1.0);
            s.rect_outline(10.0, 10.0, 152.0, 322.0, 10.0, 1.2, C_BEVEL_LIGHT, 0.72);
            s.rect(14.0, 14.0, 144.0, 314.0, 7.5, C_PANEL_DARK, 0.92);
            s.rect_outline(14.0, 14.0, 144.0, 314.0, 7.5, 0.7, C_BEVEL_MID, 0.8);

            // Score LED bay & stats card shells
            s.rect(20.0, 62.0, 132.0, 48.0, 6.0, C_BLACK, 0.78);
            s.rect_outline(20.0, 62.0, 132.0, 48.0, 6.0, 0.85, C_BEVEL_BLUE, 0.85);
            s.rect(20.0, 116.0, 132.0, 34.0, 6.0, C_BLACK, 0.68);
            s.rect_outline(20.0, 116.0, 132.0, 34.0, 6.0, 0.75, C_BEVEL_MID, 0.75);
            s.rect(20.0, 156.0, 132.0, 94.0, 6.0, C_BLACK, 0.56);
            s.rect_outline(20.0, 156.0, 132.0, 94.0, 6.0, 0.75, C_BEVEL_MID, 0.7);

            // Board outer frame
            s.shadow(BOARD_X - 6.0, BOARD_Y - 6.0, BOARD_W + 12.0, BOARD_H + 12.0, 8.0, 6.0, C_BLACK, 0.52);
            s.rect_grad(
                BOARD_X - 6.0,
                BOARD_Y - 6.0,
                BOARD_W + 12.0,
                BOARD_H + 12.0,
                8.0,
                C_BEVEL_BLUE,
                C_BEVEL_DEEP,
                1.0,
            );
            s.rect_outline(BOARD_X - 6.0, BOARD_Y - 6.0, BOARD_W + 12.0, BOARD_H + 12.0, 8.0, 1.2, C_BEVEL_LIGHT, 0.78);

            // Checkerboard 8x8 tile bays
            for y in 0..GRID_N as i32 {
                for x in 0..GRID_N as i32 {
                    let tx = BOARD_X + x as f32 * CELL_SIZE;
                    let ty = BOARD_Y + y as f32 * CELL_SIZE;
                    let col = if (x + y) % 2 == 0 { C_TILE_A } else { C_TILE_B };
                    s.rect(tx, ty, CELL_SIZE, CELL_SIZE, 0.0, col, 1.0);
                    s.rect_outline(tx + 0.6, ty + 0.6, CELL_SIZE - 1.2, CELL_SIZE - 1.2, 2.0, 0.4, C_BEVEL_MID, 0.25);
                }
            }

            // Corner rivets on board bezel
            for (rx, ry) in [
                (BOARD_X - 3.0, BOARD_Y - 3.0),
                (BOARD_X + BOARD_W + 3.0, BOARD_Y - 3.0),
                (BOARD_X - 3.0, BOARD_Y + BOARD_H + 3.0),
                (BOARD_X + BOARD_W + 3.0, BOARD_Y + BOARD_H + 3.0),
            ] {
                s.disc(rx, ry, 2.0, C_BEVEL_LIGHT, 0.85);
            }

            // Top status bar shell & bottom meter track shell
            s.rect(BOARD_X, 6.0, 250.0, 22.0, 6.0, C_PANEL_DARK, 0.86);
            s.rect_outline(BOARD_X, 6.0, 250.0, 22.0, 6.0, 0.8, C_BEVEL_BLUE, 0.82);

            s.rect(BOARD_X, 320.0, BOARD_W, 14.0, 7.0, C_BLACK, 0.82);
            s.rect_outline(BOARD_X, 320.0, BOARD_W, 14.0, 7.0, 0.9, C_BEVEL_BLUE, 0.85);
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_gem(
        &self,
        s: &mut Screen,
        cx: f32,
        cy: f32,
        kind: u8,
        special: u8,
        scale: f32,
        alpha: f32,
        seed_phase: f32,
    ) {
        if scale <= 0.03 || alpha <= 0.02 {
            return;
        }
        let r = 13.0 * scale;

        if special == SPECIAL_HYPERCUBE || kind == GEM_HYPER {
            self.draw_hypercube(s, cx, cy, r, alpha);
            return;
        }

        if !(1..=NUM_TYPES).contains(&kind) {
            return;
        }

        // Flame gem fiery aura under the jewel
        if special == SPECIAL_FLAME {
            let pulse = 0.85 + 0.15 * (self.anim_phase * 5.5 + seed_phase).sin();
            s.disc_grad(cx, cy, r * 1.28 * pulse, C_GOLD, C_ORANGE, 0.55 * alpha, 0.0);
            for k in 0..6 {
                let ang = self.anim_phase * 2.4 + k as f32 * (TAU / 6.0);
                let tip_r = r * (1.12 + 0.16 * (self.anim_phase * 7.0 + k as f32).sin());
                let p0 = (cx + (r * 0.68) * (ang - 0.34).cos(), cy + (r * 0.68) * (ang - 0.34).sin());
                let p1 = (cx + (r * 0.68) * (ang + 0.34).cos(), cy + (r * 0.68) * (ang + 0.34).sin());
                let tip = (cx + tip_r * ang.cos(), cy + tip_r * ang.sin());
                s.tri(p0, p1, tip, if k % 2 == 0 { C_ORANGE } else { C_GOLD }, 0.88 * alpha);
            }
        }

        let (c_dark, c_mid, c_hi, c_glint) = GEM_COLORS[(kind - 1) as usize];

        // Soft drop shadow
        s.disc(cx, cy + 1.5 * scale, r * 0.94, C_BLACK, 0.28 * alpha);

        match kind {
            1 => {
                // Red Ruby: Hexagon cut
                let mut outer = [(0.0f32, 0.0f32); 6];
                let mut inner = [(0.0f32, 0.0f32); 6];
                for i in 0..6 {
                    let a = -PI * 0.5 + i as f32 * (TAU / 6.0);
                    outer[i] = (cx + r * a.cos(), cy + r * a.sin());
                    inner[i] = (cx + r * 0.56 * a.cos(), cy + r * 0.56 * a.sin());
                }
                s.poly(&outer, c_dark, alpha);
                s.poly(&[outer[5], outer[0], outer[1], inner[1], inner[5]], c_hi, 0.75 * alpha);
                s.poly(&inner, c_mid, alpha);
                s.tri(inner[5], inner[0], inner[1], c_glint, 0.72 * alpha);
                s.polyline(&outer, true, 0.55 * scale, c_hi, 0.75 * alpha);
                s.disc(cx - r * 0.28, cy - r * 0.35, r * 0.16, C_WHITE, 0.92 * alpha);
            }
            2 => {
                // Green Emerald: Chamfered Octagon / Step-cut square
                let a = r * 0.92;
                let b = r * 0.52;
                let outer = [
                    (cx - b, cy - a),
                    (cx + b, cy - a),
                    (cx + a, cy - b),
                    (cx + a, cy + b),
                    (cx + b, cy + a),
                    (cx - b, cy + a),
                    (cx - a, cy + b),
                    (cx - a, cy - b),
                ];
                let ia = a * 0.62;
                let ib = b * 0.62;
                let inner = [
                    (cx - ib, cy - ia),
                    (cx + ib, cy - ia),
                    (cx + ia, cy - ib),
                    (cx + ia, cy + ib),
                    (cx + ib, cy + ia),
                    (cx - ib, cy + ia),
                    (cx - ia, cy + ib),
                    (cx - ia, cy - ib),
                ];
                s.poly(&outer, c_dark, alpha);
                s.poly(&[outer[7], outer[0], outer[1], inner[1], inner[0], inner[7]], c_hi, 0.8 * alpha);
                s.poly(&[outer[1], outer[2], outer[3], inner[3], inner[2], inner[1]], c_mid, 0.9 * alpha);
                s.poly(&inner, c_mid, alpha);
                s.rect(cx - ib * 0.75, cy - ia * 0.65, ib * 1.5, ia * 0.6, 1.0, c_glint, 0.55 * alpha);
                s.polyline(&outer, true, 0.55 * scale, c_hi, 0.75 * alpha);
                s.disc(cx - r * 0.34, cy - r * 0.42, r * 0.15, C_WHITE, 0.9 * alpha);
            }
            3 => {
                // Blue Sapphire: Inverted Shield / Trilliant cut
                let outer = [
                    (cx - r * 0.94, cy - r * 0.62),
                    (cx, cy - r * 0.96),
                    (cx + r * 0.94, cy - r * 0.62),
                    (cx + r * 0.62, cy + r * 0.34),
                    (cx, cy + r * 1.02),
                    (cx - r * 0.62, cy + r * 0.34),
                ];
                let inner = [
                    (cx - r * 0.52, cy - r * 0.35),
                    (cx, cy - r * 0.56),
                    (cx + r * 0.52, cy - r * 0.35),
                    (cx, cy + r * 0.56),
                ];
                s.poly(&outer, c_dark, alpha);
                s.poly(&[outer[0], outer[1], outer[2], inner[2], inner[0]], c_hi, 0.85 * alpha);
                s.poly(&inner, c_mid, alpha);
                s.tri(inner[0], inner[1], inner[2], c_glint, 0.7 * alpha);
                s.polyline(&outer, true, 0.55 * scale, c_hi, 0.8 * alpha);
                s.disc(cx - r * 0.25, cy - r * 0.44, r * 0.15, C_WHITE, 0.92 * alpha);
            }
            4 => {
                // Yellow Topaz: Radiant Diamond / Rhombus cut
                let outer = [(cx, cy - r * 1.04), (cx + r * 0.98, cy), (cx, cy + r * 1.04), (cx - r * 0.98, cy)];
                let inner = [(cx, cy - r * 0.56), (cx + r * 0.54, cy), (cx, cy + r * 0.56), (cx - r * 0.54, cy)];
                s.poly(&outer, c_dark, alpha);
                s.tri(outer[3], outer[0], inner[0], c_hi, 0.9 * alpha);
                s.tri(outer[0], outer[1], inner[1], c_mid, 0.9 * alpha);
                s.poly(&inner, c_mid, alpha);
                s.tri(inner[3], inner[0], inner[1], c_glint, 0.72 * alpha);
                s.polyline(&outer, true, 0.55 * scale, c_hi, 0.8 * alpha);
                s.disc(cx - r * 0.26, cy - r * 0.32, r * 0.16, C_WHITE, 0.92 * alpha);
            }
            5 => {
                // Purple Amethyst: Pentagon / Crown Oval cut
                let mut outer = [(0.0f32, 0.0f32); 5];
                let mut inner = [(0.0f32, 0.0f32); 5];
                for i in 0..5 {
                    let a = -PI * 0.5 + i as f32 * (TAU / 5.0);
                    outer[i] = (cx + r * 0.96 * a.cos(), cy + r * 1.02 * a.sin());
                    inner[i] = (cx + r * 0.54 * a.cos(), cy + r * 0.56 * a.sin());
                }
                s.poly(&outer, c_dark, alpha);
                s.poly(&[outer[4], outer[0], outer[1], inner[1], inner[4]], c_hi, 0.8 * alpha);
                s.poly(&inner, c_mid, alpha);
                s.tri(inner[4], inner[0], inner[1], c_glint, 0.65 * alpha);
                s.polyline(&outer, true, 0.55 * scale, c_hi, 0.78 * alpha);
                s.disc(cx - r * 0.26, cy - r * 0.34, r * 0.15, C_WHITE, 0.9 * alpha);
            }
            6 => {
                // White Diamond: Brilliant Octagon cut
                let mut outer = [(0.0f32, 0.0f32); 8];
                let mut inner = [(0.0f32, 0.0f32); 8];
                for i in 0..8 {
                    let a = -PI * 0.5 + i as f32 * (TAU / 8.0);
                    outer[i] = (cx + r * a.cos(), cy + r * a.sin());
                    inner[i] = (cx + r * 0.58 * a.cos(), cy + r * 0.58 * a.sin());
                }
                s.poly(&outer, c_dark, alpha);
                for i in 0..8 {
                    let col = if i < 4 { c_hi } else { c_mid };
                    s.tri((cx, cy), outer[i], outer[(i + 1) % 8], col, 0.78 * alpha);
                }
                s.poly(&inner, c_glint, 0.95 * alpha);
                s.polyline(&outer, true, 0.6 * scale, C_WHITE, 0.88 * alpha);
                s.disc(cx - r * 0.28, cy - r * 0.28, r * 0.17, C_WHITE, 0.98 * alpha);
            }
            _ => {
                // 7: Orange Citrine: Cushion cut
                let r_box = r * 0.90;
                s.rect(cx - r_box, cy - r_box, r_box * 2.0, r_box * 2.0, 4.8 * scale, c_dark, alpha);
                s.rect_grad(
                    cx - r_box * 0.86,
                    cy - r_box * 0.86,
                    r_box * 1.72,
                    r_box * 1.72,
                    3.8 * scale,
                    c_hi,
                    c_mid,
                    alpha,
                );
                let in_r = r * 0.52;
                s.rect(cx - in_r, cy - in_r, in_r * 2.0, in_r * 2.0, 2.5 * scale, c_glint, 0.55 * alpha);
                s.rect_outline(
                    cx - r_box,
                    cy - r_box,
                    r_box * 2.0,
                    r_box * 2.0,
                    4.8 * scale,
                    0.55 * scale,
                    c_hi,
                    0.8 * alpha,
                );
                s.disc(cx - r * 0.34, cy - r * 0.34, r * 0.16, C_WHITE, 0.92 * alpha);
            }
        }

        if special == SPECIAL_FLAME {
            let core_a = (0.55 + 0.35 * (self.anim_phase * 8.0 + seed_phase).sin()) * alpha;
            s.ring(cx, cy, r * 0.96, 1.3 * scale, C_GOLD, core_a);
            s.disc(cx, cy, r * 0.26, C_WHITE, 0.75 * alpha);
        }
    }

    fn draw_hypercube(&self, s: &mut Screen, cx: f32, cy: f32, r: f32, alpha: f32) {
        let spin = self.anim_phase * 1.8;
        s.disc_grad(cx, cy, r * 1.25, C_CYAN, C_BEVEL_DEEP, 0.65 * alpha, 0.0);

        let mut outer = [(0.0f32, 0.0f32); 8];
        for (i, pt) in outer.iter_mut().enumerate() {
            let a = spin + i as f32 * (TAU / 8.0);
            let rad = if i % 2 == 0 { r * 1.04 } else { r * 0.84 };
            *pt = (cx + rad * a.cos(), cy + rad * a.sin());
        }
        s.poly(&outer, hex(0x160a30), alpha);
        for i in 0..8 {
            let hue = (self.anim_phase * 0.25 + i as f32 / 8.0).rem_euclid(1.0);
            let fc = hsv(hue, 0.88, 1.0);
            s.tri((cx, cy), outer[i], outer[(i + 1) % 8], fc, 0.88 * alpha);
        }
        s.polyline(&outer, true, 0.65, C_WHITE, 0.9 * alpha);
        s.disc_grad(cx, cy, r * 0.52, C_WHITE, C_CYAN, 0.98 * alpha, 0.2 * alpha);

        // Orbiting prism sparks
        for k in 0..3 {
            let a = -spin * 1.6 + k as f32 * (TAU / 3.0);
            let sx = cx + r * 0.95 * a.cos();
            let sy = cy + r * 0.95 * a.sin();
            s.disc(sx, sy, 1.7, C_WHITE, 0.95 * alpha);
        }
    }

    fn draw_board_gems(&self, s: &mut Screen) {
        s.set_clip(BOARD_X - 2.0, BOARD_Y - 2.0, BOARD_W + 4.0, BOARD_H + 4.0);

        let swap_t = if self.s.phase == PHASE_SWAP_FWD || self.s.phase == PHASE_SWAP_BACK {
            let raw = (self.s.phase_ms as f32 / SWAP_MS as f32).clamp(0.0, 1.0);
            tween::in_out_quad(raw)
        } else {
            0.0
        };
        let clear_t =
            if self.s.phase == PHASE_CLEAR { (self.s.phase_ms as f32 / CLEAR_MS as f32).clamp(0.0, 1.0) } else { 0.0 };
        let fall_t = if self.s.phase == PHASE_FALL {
            tween::out_quad((self.s.phase_ms as f32 / FALL_MS as f32).clamp(0.0, 1.0))
        } else {
            1.0
        };

        for y in 0..GRID_N as i32 {
            for x in 0..GRID_N as i32 {
                let i = idx(x, y);
                let is_swap_a = (self.s.phase == PHASE_SWAP_FWD || self.s.phase == PHASE_SWAP_BACK)
                    && x == self.s.swap_ax
                    && y == self.s.swap_ay;
                let is_swap_b = (self.s.phase == PHASE_SWAP_FWD || self.s.phase == PHASE_SWAP_BACK)
                    && x == self.s.swap_bx
                    && y == self.s.swap_by;
                if is_swap_a || is_swap_b {
                    continue;
                }

                let (cx, mut cy) = cell_center(x, y);
                if self.s.phase == PHASE_FALL && self.s.fall_dist[i] > 0 {
                    let dy = self.s.fall_dist[i] as f32 * CELL_SIZE * (1.0 - fall_t);
                    cy -= dy;
                }

                let mut scale = 1.0f32;
                let mut alpha = 1.0f32;
                if self.s.phase == PHASE_CLEAR {
                    if self.s.clear_mask[i] != 0 {
                        scale = (1.0 - tween::in_quad(clear_t)).max(0.0);
                        alpha = (1.0 - clear_t).max(0.0);
                        if clear_t < 0.35 {
                            s.disc(cx, cy, 14.0 * (1.0 - clear_t), C_WHITE, 0.45 * (1.0 - clear_t / 0.35));
                        }
                    } else if self.s.promote_special[i] != SPECIAL_NONE {
                        scale = 1.0 + 0.25 * (clear_t * PI).sin();
                    }
                } else if self.s.sel_x == x && self.s.sel_y == y {
                    scale = 1.08 + 0.04 * (self.anim_phase * 5.0).sin();
                } else if self.hover_cell == Some((x, y)) && self.s.phase == PHASE_IDLE {
                    scale = 1.05;
                }

                if self.s.phase == PHASE_OVER {
                    alpha = 0.52;
                }

                self.draw_gem(s, cx, cy, self.s.grid[i], self.s.special[i], scale, alpha, i as f32 * 0.43);

                // Hint sparkle ring
                if self.s.hint_ms > 0
                    && ((x == self.s.hint_ax && y == self.s.hint_ay) || (x == self.s.hint_bx && y == self.s.hint_by))
                {
                    let ha = 0.55 + 0.45 * (self.anim_phase * 7.0).sin();
                    s.ring(cx, cy, 15.8, 2.0, C_GOLD, ha);
                }

                // Selected highlight border
                if self.s.sel_x == x && self.s.sel_y == y {
                    let tx = BOARD_X + x as f32 * CELL_SIZE + 1.5;
                    let ty = BOARD_Y + y as f32 * CELL_SIZE + 1.5;
                    s.rect_outline(tx, ty, CELL_SIZE - 3.0, CELL_SIZE - 3.0, 5.0, 1.8, C_WHITE, 0.95);
                    s.rect_outline(tx - 0.8, ty - 0.8, CELL_SIZE - 1.4, CELL_SIZE - 1.4, 5.5, 0.9, C_GOLD, 0.8);
                }
            }
        }

        // Draw swapping pair on top for clean depth overlap
        if self.s.phase == PHASE_SWAP_FWD || self.s.phase == PHASE_SWAP_BACK {
            let (ax0, ay0) = cell_center(self.s.swap_ax, self.s.swap_ay);
            let (bx0, by0) = cell_center(self.s.swap_bx, self.s.swap_by);
            let (t_a, t_b) =
                if self.s.phase == PHASE_SWAP_FWD { (swap_t, swap_t) } else { (1.0 - swap_t, 1.0 - swap_t) };
            let ia = idx(self.s.swap_ax, self.s.swap_ay);
            let ib = idx(self.s.swap_bx, self.s.swap_by);

            let bx = tween::lerp(bx0, ax0, t_b);
            let by = tween::lerp(by0, ay0, t_b);
            self.draw_gem(s, bx, by, self.s.grid[ib], self.s.special[ib], 0.95, 1.0, ib as f32 * 0.43);

            let ax = tween::lerp(ax0, bx0, t_a);
            let ay = tween::lerp(ay0, by0, t_a);
            self.draw_gem(s, ax, ay, self.s.grid[ia], self.s.special[ia], 1.08, 1.0, ia as f32 * 0.43);
        }

        // Keyboard / Accessibility Cursor Brackets
        if self.s.phase != PHASE_OVER {
            let kx = BOARD_X + self.s.cursor_x as f32 * CELL_SIZE + 2.0;
            let ky = BOARD_Y + self.s.cursor_y as f32 * CELL_SIZE + 2.0;
            let sz = CELL_SIZE - 4.0;
            let arm = 7.0;
            let c_cur = C_CYAN;
            let a_cur = 0.72;
            // Top-left
            s.line(kx, ky, kx + arm, ky, 0.9, c_cur, a_cur);
            s.line(kx, ky, kx, ky + arm, 0.9, c_cur, a_cur);
            // Top-right
            s.line(kx + sz - arm, ky, kx + sz, ky, 0.9, c_cur, a_cur);
            s.line(kx + sz, ky, kx + sz, ky + arm, 0.9, c_cur, a_cur);
            // Bottom-left
            s.line(kx, ky + sz - arm, kx, ky + sz, 0.9, c_cur, a_cur);
            s.line(kx, ky + sz, kx + arm, ky + sz, 0.9, c_cur, a_cur);
            // Bottom-right
            s.line(kx + sz - arm, ky + sz, kx + sz, ky + sz, 0.9, c_cur, a_cur);
            s.line(kx + sz, ky + sz - arm, kx + sz, ky + sz, 0.9, c_cur, a_cur);
        }

        // Hint directional connector arrow
        if self.s.hint_ms > 0 {
            let (ax, ay) = cell_center(self.s.hint_ax, self.s.hint_ay);
            let (bx, by) = cell_center(self.s.hint_bx, self.s.hint_by);
            let ha = 0.55 + 0.45 * (self.anim_phase * 7.0).sin();
            s.line(ax, ay, bx, by, 1.2, C_GOLD, ha * 0.85);
        }

        s.no_clip();
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Left console content
        s.text_c("BEJEWELED", 86.0, 26.0, 12.5, C_WHITE, 1.0);
        let mode_lbl = if self.is_timed() { "TIME TRIAL" } else { "CLASSIC" };
        let mode_col = if self.is_timed() { C_GOLD } else { C_CYAN };
        s.rect(34.0, 38.0, 104.0, 16.0, 4.0, mode_col, 0.2);
        s.rect_outline(34.0, 38.0, 104.0, 16.0, 4.0, 0.7, mode_col, 0.82);
        s.text_c(mode_lbl, 86.0, 46.0, 8.8, mode_col, 1.0);

        // Score readout
        s.text_c("SCORE", 86.0, 74.0, 8.2, C_SKY, 0.95);
        let score_str = format!("{}", self.s.score);
        let score_sz = s.fit_size(&score_str, 16.0, 120.0);
        s.text_c(&score_str, 86.0, 94.0, score_sz, C_CYAN, 1.0);

        // Best readout
        let best_str = format!("BEST  {}", self.best());
        s.text_c(&best_str, 86.0, 133.0, 10.0, C_GOLD, 0.95);

        // Stats box
        let lvl_str = format!("{}", self.s.level);
        let mult_str = format!("x{:.1}", self.point_multiplier());
        let match_str = format!("{}", self.s.matches);
        let combo_str = format!("{}x", self.s.max_combo);
        let time_str = wg::clock(self.s.elapsed_ms);

        s.text("LEVEL", 28.0, 171.0, 8.8, C_SKY, 0.95);
        s.text_r(&lvl_str, 114.0, 171.0, 9.8, C_WHITE, 1.0);
        s.text_r(&mult_str, 144.0, 171.0, 8.5, C_GOLD, 0.95);

        s.text("MATCHES", 28.0, 191.0, 8.8, C_SKY, 0.95);
        s.text_r(&match_str, 144.0, 191.0, 9.8, C_WHITE, 1.0);

        s.text("MAX COMBO", 28.0, 211.0, 8.8, C_SKY, 0.95);
        s.text_r(&combo_str, 144.0, 211.0, 9.8, C_GOLD, 1.0);

        s.text("TIME", 28.0, 231.0, 8.8, C_SKY, 0.95);
        s.text_r(&time_str, 144.0, 231.0, 9.8, C_CYAN, 0.95);

        // Hint button
        let (hx, hy, hw, hh) = HINT_BTN_RECT;
        let hint_enabled = self.s.phase == PHASE_IDLE;
        let hint_fill = if self.hover_hint && hint_enabled { mix(C_GOLD, C_BEVEL_BLUE, 0.35) } else { C_BEVEL_MID };
        let hint_alpha = if hint_enabled { 0.96 } else { 0.45 };
        s.rect_grad(hx, hy, hw, hh, 7.0, hint_fill, C_BEVEL_DEEP, hint_alpha);
        s.rect_outline(hx, hy, hw, hh, 7.0, 0.95, C_GOLD, 0.85 * hint_alpha);
        s.disc(hx + 18.0, hy + hh * 0.5, 5.2, C_GOLD, hint_alpha);
        s.text_c("HINT (B)", hx + hw * 0.5 + 8.0, hy + hh * 0.5, 10.2, C_WHITE, hint_alpha);

        s.text_c("SWIPE / ARROWS / R", 86.0, 306.0, 7.8, C_BEVEL_LIGHT, 0.78);

        // Top status strip above board
        let top_msg = if self.s.phase == PHASE_OVER {
            if self.is_timed() {
                "TIME IS UP! PRESS R TO RETRY"
            } else {
                "NO MORE MOVES! PRESS R TO RETRY"
            }
        } else if self.s.combo >= 2 {
            "CASCADE CHAIN ACTIVE!"
        } else if self.s.sel_x >= 0 {
            "SELECT ADJACENT GEM TO SWAP"
        } else {
            "MATCH 3+ GEMS  |  4=FLAME  5=CUBE"
        };
        let top_col = if self.s.phase == PHASE_OVER {
            C_ORANGE
        } else if self.s.combo >= 2 {
            C_GOLD
        } else {
            C_CYAN
        };
        s.text_c(top_msg, BOARD_X + 125.0, 17.0, 9.0, top_col, 0.98);

        // Top-right Restart control icon
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom level / energy progress bar fill
        let pct = self.s.bar.clamp(0.0, 1.0);
        let fill_w = (BOARD_W - 4.0) * pct;
        if fill_w > 1.5 {
            let (c_top, c_bot) = if self.is_timed() && pct < 0.22 {
                let flash = 0.5 + 0.5 * (self.anim_phase * 10.0).sin();
                (mix(C_WHITE, C_RED_WARN, flash * 0.4), C_ORANGE)
            } else if self.is_timed() {
                (C_GOLD, C_ORANGE)
            } else {
                (C_GREEN_GLOW, C_BEVEL_BLUE)
            };
            s.rect_grad(BOARD_X + 2.0, 322.0, fill_w, 10.0, 5.0, c_top, c_bot, 0.96);
        }
        let bar_lbl = if self.is_timed() {
            format!("ENERGY  {}%", (pct * 100.0).round() as i32)
        } else {
            format!("LEVEL {}  {}%", self.s.level, (pct * 100.0).round() as i32)
        };
        s.text_c(&bar_lbl, BOARD_X + BOARD_W * 0.5, 327.0, 8.2, C_WHITE, 0.95);

        // Game over board banner
        if self.s.phase == PHASE_OVER {
            let bx = BOARD_X + 26.0;
            let by = BOARD_Y + 102.0;
            s.rect(bx, by, BOARD_W - 52.0, 74.0, 9.0, C_PANEL_DARK, 0.92);
            s.rect_outline(bx, by, BOARD_W - 52.0, 74.0, 9.0, 1.4, C_GOLD, 0.95);
            let title = if self.is_timed() { "TIME IS UP!" } else { "NO MORE MOVES!" };
            s.text_c(title, BOARD_X + BOARD_W * 0.5, by + 22.0, 14.0, C_ORANGE, 1.0);
            let summary = format!("FINAL SCORE {}   LEVEL {}", self.s.score, self.s.level);
            s.text_c(&summary, BOARD_X + BOARD_W * 0.5, by + 44.0, 9.8, C_WHITE, 1.0);
            s.text_c("PRESS R OR TAP RESTART", BOARD_X + BOARD_W * 0.5, by + 60.0, 8.6, C_CYAN, 0.95);
        }

        // Portrait framing when tall screen exposes top/bottom regions
        if vy0 < -30.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_BEVEL_BLUE, 0.45);
            s.text_c("BEJEWELED FLASH", STAGE_W * 0.5, -24.0, 15.0, C_WHITE, 0.96);
            for k in 0..7u8 {
                let gx = STAGE_W * 0.5 + (k as f32 - 3.0) * 34.0;
                self.draw_gem(s, gx, -52.0, k + 1, SPECIAL_NONE, 0.85, 0.92, k as f32);
            }
        }
        if vy1 > STAGE_H + 30.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_BEVEL_BLUE, 0.45);
            s.rect(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 62.0, 8.0, C_PANEL_DARK, 0.88);
            s.rect_outline(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 62.0, 8.0, 0.9, C_BEVEL_BLUE, 0.82);
            s.text_c("TAP OR SWIPE ADJACENT GEMS TO MATCH 3+", STAGE_W * 0.5, STAGE_H + 37.0, 9.8, C_WHITE, 0.96);
            s.text_c(
                "4 IN A ROW = FLAME BLAST   |   5 OR T/L = HYPERCUBE",
                STAGE_W * 0.5,
                STAGE_H + 56.0,
                8.8,
                C_GOLD,
                0.95,
            );
        }
    }
}

impl Game for GemSwap {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = GemSwap {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_phase: 0.0,
            hover_icon: None,
            hover_hint: false,
            hover_cell: None,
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
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng: Rng::new(seed),
            best,
            bar: if opt[0] == 1 { 0.5 } else { 0.0 },
            grace_ms: LEVEL_GRACE_MS,
            ..Save::default()
        };
        self.seed_playable_board();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_phase = 0.0;
        self.hover_icon = None;
        self.hover_hint = false;
        self.hover_cell = None;
    }

    fn update(&mut self, input: &Input) -> u32 {
        let mut events = self.s.pending_events;
        self.s.pending_events = 0;

        if input.dt <= 0 {
            return events;
        }
        let dt_ms = input.dt;
        let dt_s = dt_ms as f32 / 1000.0;
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);
        self.anim_phase = (self.anim_phase + dt_s) % TAU;

        if self.s.hint_ms > 0 {
            self.s.hint_ms = (self.s.hint_ms - dt_ms).max(0);
        }

        if self.s.phase == PHASE_OVER {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                events |= wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return events;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        match self.s.phase {
            PHASE_SWAP_FWD => {
                self.s.phase_ms += dt_ms;
                if self.s.phase_ms >= SWAP_MS {
                    let a = (self.s.swap_ax, self.s.swap_ay);
                    let b = (self.s.swap_bx, self.s.swap_by);
                    let ia = idx(a.0, a.1);
                    let ib = idx(b.0, b.1);
                    let has_hyper = self.s.special[ia] == SPECIAL_HYPERCUBE
                        || self.s.special[ib] == SPECIAL_HYPERCUBE
                        || self.s.grid[ia] == GEM_HYPER
                        || self.s.grid[ib] == GEM_HYPER;

                    self.s.grid.swap(ia, ib);
                    self.s.special.swap(ia, ib);

                    if has_hyper {
                        events |= self.resolve_hypercube_swap(a, b);
                    } else if self.has_matches() {
                        events |= self.resolve_matches(Some((a, b)));
                    } else {
                        // Swap back cleanly
                        self.s.grid.swap(ia, ib);
                        self.s.special.swap(ia, ib);
                        self.s.phase = PHASE_SWAP_BACK;
                        self.s.phase_ms = 0;
                        events |= wg::EV_BLIP;
                    }
                }
                return events;
            }
            PHASE_SWAP_BACK => {
                self.s.phase_ms += dt_ms;
                if self.s.phase_ms >= SWAP_MS {
                    self.s.phase = PHASE_IDLE;
                    self.s.phase_ms = 0;
                }
                return events;
            }
            PHASE_CLEAR => {
                self.s.phase_ms += dt_ms;
                if self.s.phase_ms >= CLEAR_MS {
                    self.apply_gravity_and_refill();
                }
                return events;
            }
            PHASE_FALL => {
                self.s.phase_ms += dt_ms;
                if self.s.phase_ms >= FALL_MS {
                    self.s.fall_dist = [0; CELLS];
                    if self.has_matches() {
                        events |= self.resolve_matches(None);
                    } else {
                        events |= self.finish_settle();
                    }
                }
                return events;
            }
            _ => {}
        }

        // Time Trial energy bar drain while idle
        if self.is_timed() {
            if self.s.grace_ms > 0 {
                self.s.grace_ms = (self.s.grace_ms - dt_ms).max(0);
            } else {
                self.s.idle_s += dt_s;
                self.s.bar = (self.s.bar - self.time_drain_per_sec() * dt_s).max(0.0);
                if self.s.bar <= 0.0 {
                    self.s.phase = PHASE_OVER;
                    self.s.phase_ms = 0;
                    self.popups.push(
                        "TIME IS UP!",
                        BOARD_X + BOARD_W * 0.5,
                        BOARD_Y + BOARD_H * 0.5,
                        14.0,
                        C_ORANGE,
                        1200,
                    );
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        events |= wg::EV_GAMEOVER | wg::EV_LOSE;
                    }
                    return events;
                }
            }
        }

        // Keyboard / pad navigation & actions
        let dirs = self.s.key_repeat.dirs(input);
        if dirs != 0 {
            if (dirs & LEFT) != 0 {
                self.s.cursor_x = (self.s.cursor_x - 1).clamp(0, GRID_N as i32 - 1);
            }
            if (dirs & RIGHT) != 0 {
                self.s.cursor_x = (self.s.cursor_x + 1).clamp(0, GRID_N as i32 - 1);
            }
            if (dirs & UP) != 0 {
                self.s.cursor_y = (self.s.cursor_y - 1).clamp(0, GRID_N as i32 - 1);
            }
            if (dirs & DOWN) != 0 {
                self.s.cursor_y = (self.s.cursor_y + 1).clamp(0, GRID_N as i32 - 1);
            }
        }
        if (input.pressed & A) != 0 {
            let (ev, _) = self.select_or_swap(self.s.cursor_x, self.s.cursor_y);
            events |= ev;
        }
        if (input.pressed & B) != 0 && self.trigger_hint().is_some() {
            events |= wg::EV_BLIP;
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        let (hx, hy, hw, hh) = HINT_BTN_RECT;
        self.hover_hint =
            p.inside && self.hover_icon.is_none() && p.x >= hx && p.x <= hx + hw && p.y >= hy && p.y <= hy + hh;

        self.hover_cell = if p.inside
            && self.hover_icon.is_none()
            && !self.hover_hint
            && p.x >= BOARD_X
            && p.x < BOARD_X + BOARD_W
            && p.y >= BOARD_Y
            && p.y < BOARD_Y + BOARD_H
        {
            let gx = ((p.x - BOARD_X) / CELL_SIZE).floor() as i32;
            let gy = ((p.y - BOARD_Y) / CELL_SIZE).floor() as i32;
            if in_bounds(gx, gy) {
                Some((gx, gy))
            } else {
                None
            }
        } else {
            None
        };

        if p.pressed & M_LEFT != 0 {
            if self.hover_icon == Some(Icon::Restart) {
                self.restart();
                return wg::EV_BLIP;
            }
            if self.hover_hint {
                if self.trigger_hint().is_some() {
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if self.s.phase == PHASE_IDLE {
                if let Some((gx, gy)) = self.hover_cell {
                    self.s.drag_active = 1;
                    self.s.drag_swiped = 0;
                    self.s.drag_cell_x = gx;
                    self.s.drag_cell_y = gy;
                    self.s.drag_start_x = p.x;
                    self.s.drag_start_y = p.y;
                }
            }
        }

        if self.s.drag_active != 0
            && self.s.drag_swiped == 0
            && (p.held & M_LEFT) != 0
            && p.inside
            && self.s.phase == PHASE_IDLE
        {
            let dx = p.x - self.s.drag_start_x;
            let dy = p.y - self.s.drag_start_y;
            if dx.hypot(dy) >= SWIPE_DRAG_DIST {
                self.s.drag_swiped = 1;
                self.s.drag_active = 0;
                let (ox, oy) = if dx.abs() >= dy.abs() {
                    if dx > 0.0 {
                        (1, 0)
                    } else {
                        (-1, 0)
                    }
                } else if dy > 0.0 {
                    (0, 1)
                } else {
                    (0, -1)
                };
                let tx = self.s.drag_cell_x + ox;
                let ty = self.s.drag_cell_y + oy;
                if in_bounds(tx, ty) {
                    return self.begin_swap(self.s.drag_cell_x, self.s.drag_cell_y, tx, ty);
                }
            }
        }

        if (p.released & M_LEFT) != 0 || (p.held & M_LEFT) == 0 {
            if self.s.drag_active != 0 && self.s.drag_swiped == 0 && self.s.phase == PHASE_IDLE {
                self.s.drag_active = 0;
                let dx = if p.inside { p.x - self.s.drag_start_x } else { 0.0 };
                let dy = if p.inside { p.y - self.s.drag_start_y } else { 0.0 };
                if dx.hypot(dy) >= SWIPE_DRAG_DIST {
                    let (ox, oy) = if dx.abs() >= dy.abs() {
                        if dx > 0.0 {
                            (1, 0)
                        } else {
                            (-1, 0)
                        }
                    } else if dy > 0.0 {
                        (0, 1)
                    } else {
                        (0, -1)
                    };
                    let tx = self.s.drag_cell_x + ox;
                    let ty = self.s.drag_cell_y + oy;
                    if in_bounds(tx, ty) {
                        return self.begin_swap(self.s.drag_cell_x, self.s.drag_cell_y, tx, ty);
                    }
                } else {
                    let (gx, gy) = (self.s.drag_cell_x, self.s.drag_cell_y);
                    return self.select_or_swap(gx, gy).0;
                }
            }
            self.s.drag_active = 0;
            self.s.drag_swiped = 0;
        }

        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart();
            self.s.pending_events |= wg::EV_BLIP;
            return true;
        }
        if matches!(char::from_u32(code as u32), Some('h' | 'H')) {
            if self.trigger_hint().is_some() {
                self.s.pending_events |= wg::EV_BLIP;
            }
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        self.draw_background_scene(s);
        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_board_gems(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });
        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase != PHASE_IDLE
            || self.is_timed()
            || self.s.hint_ms > 0
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
            || self.s.special.iter().any(|&sp| sp != SPECIAL_NONE)
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_icon = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        let (hx, hy) = self.hover_cell.unwrap_or((-1, -1));
        h = hash(h, &[hov_icon, self.hover_hint as u8, hx as u8, hy as u8]);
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
        self.s.phase == PHASE_OVER
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.matches as i32,
            1 => self.s.level as i32,
            2 => self.s.max_combo as i32,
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
            || self.s.level < 1
            || self.s.level > 9999
            || self.s.combo > 999
            || self.s.max_combo > 999
            || self.s.move_clears > 999
            || self.s.phase > PHASE_OVER
            || self.s.phase_ms < 0
            || self.s.phase_ms > 5000
            || self.s.grace_ms < 0
            || self.s.grace_ms > 10000
            || self.s.hint_ms < 0
            || self.s.hint_ms > 20000
            || self.s.gameover_emitted > 1
            || self.s.level_up_pending > 1
            || self.s.pending_events > 63
            || self.s.drag_active > 1
            || self.s.drag_swiped > 1
        {
            return false;
        }
        if !self.s.bar.is_finite()
            || !(0.0..=1.0).contains(&self.s.bar)
            || !self.s.idle_s.is_finite()
            || self.s.idle_s < 0.0
            || !self.s.drag_start_x.is_finite()
            || !self.s.drag_start_y.is_finite()
        {
            return false;
        }
        if !in_bounds(self.s.cursor_x, self.s.cursor_y) {
            return false;
        }
        let sel_none = self.s.sel_x == -1 && self.s.sel_y == -1;
        let sel_some = in_bounds(self.s.sel_x, self.s.sel_y);
        if !sel_none && !sel_some {
            return false;
        }
        if (self.s.phase == PHASE_SWAP_FWD || self.s.phase == PHASE_SWAP_BACK)
            && (!in_bounds(self.s.swap_ax, self.s.swap_ay)
                || !in_bounds(self.s.swap_bx, self.s.swap_by)
                || (self.s.swap_ax - self.s.swap_bx).abs() + (self.s.swap_ay - self.s.swap_by).abs() != 1)
        {
            return false;
        }
        if self.s.hint_ms > 0
            && (!in_bounds(self.s.hint_ax, self.s.hint_ay)
                || !in_bounds(self.s.hint_bx, self.s.hint_by)
                || (self.s.hint_ax - self.s.hint_bx).abs() + (self.s.hint_ay - self.s.hint_by).abs() != 1)
        {
            return false;
        }
        for i in 0..CELLS {
            match self.s.special[i] {
                SPECIAL_NONE | SPECIAL_FLAME => {
                    if !(1..=NUM_TYPES).contains(&self.s.grid[i]) {
                        return false;
                    }
                }
                SPECIAL_HYPERCUBE => {
                    if self.s.grid[i] != GEM_HYPER {
                        return false;
                    }
                }
                _ => return false,
            }
            if self.s.clear_mask[i] > 1
                || self.s.promote_special[i] > SPECIAL_HYPERCUBE
                || self.s.fall_dist[i] > GRID_N as u8
            {
                return false;
            }
        }

        self.s.drag_active = 0;
        self.s.drag_swiped = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_hint = false;
        self.hover_cell = None;
        true
    }
}

impl Board for GemSwap {
    fn grid(&self) -> Option<(i32, i32)> {
        Some((GRID_N as i32, GRID_N as i32))
    }

    fn cursor(&self) -> (i32, i32) {
        (self.s.cursor_x, self.s.cursor_y)
    }

    fn focus(&mut self, x: i32, y: i32) {
        self.s.cursor_x = x.clamp(0, GRID_N as i32 - 1);
        self.s.cursor_y = y.clamp(0, GRID_N as i32 - 1);
    }

    fn rect(&self) -> (f32, f32, f32) {
        (BOARD_X, BOARD_Y, CELL_SIZE)
    }

    fn cell(&self, x: i32, y: i32, out: &mut String) {
        if !in_bounds(x, y) {
            return;
        }
        let i = idx(x, y);
        let sp = self.s.special[i];
        let g = self.s.grid[i];
        if sp == SPECIAL_HYPERCUBE || g == GEM_HYPER {
            out.push_str("Hypercube");
        } else {
            out.push_str(gem_name(g));
            if sp == SPECIAL_FLAME {
                out.push_str(" Flame");
            }
        }
        if self.s.sel_x == x && self.s.sel_y == y {
            out.push_str(", selected");
        }
    }

    fn status(&self, out: &mut String) {
        let _ = write!(
            out,
            "Level {} | Matches: {} | Score: {} | MaxCombo: {}",
            self.s.level, self.s.matches, self.s.score, self.s.max_combo
        );
        if self.is_timed() {
            let _ = write!(out, " | Energy: {}%", (self.s.bar * 100.0).round() as i32);
        }
        if self.over() {
            out.push_str(" | Game Over");
        }
    }

    fn keys(&self) -> &'static str {
        "Arrows move, Space selects or swaps, X shows a hint, I reads status."
    }

    fn act(&mut self, x: i32, y: i32, a: i32, said: &mut String) -> u32 {
        if self.over() {
            said.push_str("Game over");
            return 0;
        }
        if a == 1 {
            if let Some((ax, ay, bx, by)) = self.trigger_hint() {
                let (c0, r0) = square_coord(ax, ay);
                let (c1, r1) = square_coord(bx, by);
                let _ = write!(said, "Hint: swap {c0}{r0} and {c1}{r1}");
                return wg::EV_BLIP;
            }
            said.push_str("No hint available");
            return 0;
        }
        if !in_bounds(x, y) {
            return 0;
        }
        self.focus(x, y);
        if self.s.phase != PHASE_IDLE {
            said.push_str("Busy");
            return 0;
        }
        let (ev, action) = self.select_or_swap(x, y);
        match action {
            "selected" => {
                self.cell(x, y, said);
            }
            "deselected" => {
                said.push_str("Deselected");
            }
            "swapped" => {
                let (c, r) = square_coord(x, y);
                let _ = write!(said, "Swapped with {c}{r}");
            }
            _ => {}
        }
        ev
    }
}

wg::game!(GemSwap);
wg::board!(GemSwap);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn a11y_text(kind: i32, x: i32, y: i32) -> String {
        let n = wg_a11y_text(kind, x, y) as usize;
        String::from_utf8(unsafe { core::slice::from_raw_parts(wg_a11y_buf(), n) }.to_vec()).unwrap()
    }

    fn unique_rgb_count() -> usize {
        let len = (wg_w() * wg_h()) as usize;
        let px = unsafe { core::slice::from_raw_parts(wg_fb(), len) };
        let mut uniq: Vec<u32> = px.iter().map(|&p| p & 0x00ff_ffff).collect();
        uniq.sort_unstable();
        uniq.dedup();
        uniq.len()
    }

    fn step_until_idle(max_frames: usize) -> u32 {
        let mut all_ev = 0u32;
        for _ in 0..max_frames {
            let ev = wg_frame(0, 50) as u32;
            all_ev |= ev;
            if WG_GAME.get().game.s.phase == PHASE_IDLE || WG_GAME.get().game.s.phase == PHASE_OVER {
                break;
            }
        }
        all_ev
    }

    fn fill_nonmatching_base(g: &mut GemSwap) {
        for y in 0..GRID_N as i32 {
            for x in 0..GRID_N as i32 {
                let c = ((x * 2 + y * 3) % NUM_TYPES as i32) as u8 + 1;
                g.s.grid[idx(x, y)] = c;
                g.s.special[idx(x, y)] = SPECIAL_NONE;
                g.s.clear_mask[idx(x, y)] = 0;
                g.s.promote_special[idx(x, y)] = SPECIAL_NONE;
                g.s.fall_dist[idx(x, y)] = 0;
            }
        }
        g.s.phase = PHASE_IDLE;
        g.s.phase_ms = 0;
        g.s.sel_x = -1;
        g.s.sel_y = -1;
        assert!(!g.has_matches(), "base board must have no initial 3-matches");
    }

    #[test]
    fn init_and_classic_vs_time_trial_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        {
            let game = &mut WG_GAME.get().game;
            assert!(!game.has_matches(), "initial board must not contain pre-matches");
            assert!(game.find_valid_move().is_some(), "initial board must have valid move");
            assert!((game.s.bar - 0.0).abs() < 1e-6);
        }

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        wg_frame(0, 16);
        {
            let game = &mut WG_GAME.get().game;
            assert!(!game.has_matches());
            assert!(game.find_valid_move().is_some());
            assert!((game.s.bar - 0.5).abs() < 1e-6, "time trial starts at 50% energy");
        }
    }

    #[test]
    fn valid_swap_cascade_flame_hypercube_and_level_up() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(468, 342);

        // 1. Test 4-in-a-row creates a Flame Gem, and cascading triggers MaxCombo >= 2 & EV_HIT
        {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            // Swapping (2,4)<->(2,5) makes 4x kind 1 at (0..=3,4); (3,3)=6 drops onto (3,4) to match (4,4)=6, (5,4)=6
            game.s.grid[idx(0, 4)] = 1;
            game.s.grid[idx(1, 4)] = 1;
            game.s.grid[idx(2, 4)] = 2;
            game.s.grid[idx(3, 4)] = 1;
            game.s.grid[idx(2, 5)] = 1;
            game.s.grid[idx(0, 3)] = 4;
            game.s.grid[idx(1, 3)] = 5;
            game.s.grid[idx(3, 3)] = 6;
            game.s.grid[idx(4, 4)] = 6;
            game.s.grid[idx(5, 4)] = 6;
            game.s.grid[idx(6, 4)] = 3;
            game.s.grid[idx(4, 3)] = 2;
            game.s.grid[idx(5, 3)] = 4;
            game.s.grid[idx(2, 3)] = 5;
            game.s.grid[idx(3, 2)] = 2;
            game.s.grid[idx(3, 1)] = 3;
            assert!(!game.has_matches());
        }

        wg_a11y_act(2, 4, 0);
        wg_a11y_act(2, 5, 0);
        let ev = step_until_idle(60);
        assert_ne!(ev & wg::EV_HIT, 0, "expected EV_HIT on valid match");
        assert!(wg_score() > 0);
        assert!(wg_stat(0) >= 2, "expected initial match + cascade match");
        assert!(wg_stat(2) >= 2, "expected cascade combo >= 2, got {}", wg_stat(2));

        // Verify a Flame Gem was created and reported by Board::cell
        let flame_pos = {
            let game = &WG_GAME.get().game;
            let mut pos = None;
            for y in 0..GRID_N as i32 {
                for x in 0..GRID_N as i32 {
                    if game.s.special[idx(x, y)] == SPECIAL_FLAME {
                        pos = Some((x, y));
                    }
                }
            }
            pos.expect("4-in-a-row should create a Flame Gem")
        };
        let flame_label = a11y_text(wg::board::CELL, flame_pos.0, flame_pos.1);
        assert!(flame_label.contains("Flame"), "expected Flame label, got {flame_label}");

        // 2. Test Flame Gem detonation (3x3 blast clears surrounding cells & triggers big score jump)
        let pre_flame_score = wg_score();
        {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            game.s.grid[idx(3, 4)] = 1;
            game.s.special[idx(3, 4)] = SPECIAL_FLAME;
            game.s.grid[idx(4, 4)] = 1;
            game.s.grid[idx(5, 3)] = 1;
            game.s.grid[idx(5, 4)] = 4;
            game.s.grid[idx(6, 4)] = 2;
            assert!(!game.has_matches());
        }
        wg_a11y_act(5, 3, 0);
        wg_a11y_act(5, 4, 0);
        let ev_flame = step_until_idle(60);
        assert_ne!(ev_flame & wg::EV_HIT, 0);
        assert!(wg_score() > pre_flame_score + 50, "Flame 3x3 blast should award extra blast points");

        // 3. Test 5-in-a-row creates a Hypercube, and swapping Hypercube clears all gems of swapped color + EV_LEVEL
        {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            game.s.grid[idx(1, 6)] = 2;
            game.s.grid[idx(2, 6)] = 2;
            game.s.grid[idx(3, 6)] = 5;
            game.s.grid[idx(4, 6)] = 2;
            game.s.grid[idx(5, 6)] = 2;
            game.s.grid[idx(3, 7)] = 2;
            game.s.grid[idx(0, 6)] = 7;
            game.s.grid[idx(6, 6)] = 7;
            assert!(!game.has_matches());
        }
        wg_a11y_act(3, 6, 0);
        wg_a11y_act(3, 7, 0);
        let ev2 = step_until_idle(60);
        assert_ne!(ev2 & wg::EV_HIT, 0);

        let hyper_pos = {
            let game = &WG_GAME.get().game;
            let mut pos = None;
            for y in 0..GRID_N as i32 {
                for x in 0..GRID_N as i32 {
                    if game.s.special[idx(x, y)] == SPECIAL_HYPERCUBE {
                        pos = Some((x, y));
                    }
                }
            }
            pos.expect("5-in-a-row should create a Hypercube")
        };
        let hyper_label = a11y_text(wg::board::CELL, hyper_pos.0, hyper_pos.1);
        assert_eq!(hyper_label, "Hypercube");

        // Top off bar right before Hypercube detonation so Hypercube triggers EV_LEVEL
        {
            let game = &mut WG_GAME.get().game;
            game.s.bar = 0.85;
            game.s.level_up_pending = 0;
        }
        let lvl_before = wg_stat(1);
        let nx = if hyper_pos.0 + 1 < 8 { hyper_pos.0 + 1 } else { hyper_pos.0 - 1 };
        let pre_score = wg_score();
        let pre_matches = wg_stat(0);
        wg_a11y_act(hyper_pos.0, hyper_pos.1, 0);
        wg_a11y_act(nx, hyper_pos.1, 0);
        let ev3 = step_until_idle(60);
        assert_ne!(ev3 & wg::EV_HIT, 0);
        assert_ne!(ev3 & wg::EV_LEVEL, 0, "expected EV_LEVEL when progress bar fills");
        assert!(wg_score() > pre_score);
        assert!(wg_stat(0) > pre_matches);
        assert!(wg_stat(1) > lvl_before, "expected level increment");
    }

    #[test]
    fn invalid_swap_bounces_back_with_blip() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(11);
        wg_resize(468, 342);

        let before = {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            game.s.grid
        };

        // (0,0) and (1,0) swap creates no match on our nonmatching base
        wg_a11y_act(0, 0, 0);
        wg_a11y_act(1, 0, 0);
        let ev = step_until_idle(40);
        assert_ne!(ev & wg::EV_BLIP, 0, "invalid swap must emit EV_BLIP");
        assert_eq!(ev & wg::EV_HIT, 0, "invalid swap must not emit EV_HIT");
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(WG_GAME.get().game.s.grid, before, "board must restore identically after bounce-back");
    }

    #[test]
    fn classic_no_moves_and_time_trial_timer_gameover_once() {
        let _g = lock_wg();
        // 1. Classic mode: no valid moves -> EV_GAMEOVER | EV_LOSE exactly once
        wg_option(0, 0);
        wg_init(19);
        wg_resize(468, 342);
        {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            assert!(game.find_valid_move().is_none(), "base pattern has no valid moves");
            let ev = game.finish_settle();
            assert_eq!(ev, wg::EV_GAMEOVER | wg::EV_LOSE);
        }
        assert_eq!(wg_over(), 1);
        for _ in 0..10 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }

        // 2. Time Trial mode: no valid moves reshuffles instead of losing; timer reaching 0 emits EV_GAMEOVER | EV_LOSE once
        wg_option(0, 1);
        wg_init(19);
        wg_resize(468, 342);
        {
            let game = &mut WG_GAME.get().game;
            fill_nonmatching_base(game);
            let ev = game.finish_settle();
            assert_ne!(ev & wg::EV_BLIP, 0);
            assert_eq!(ev & wg::EV_GAMEOVER, 0, "Time Trial should refill on no-moves, not end");
        }
        let mut evs = step_until_idle(30);
        assert_eq!(evs & wg::EV_GAMEOVER, 0);
        assert_eq!(wg_over(), 0);

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut hits = 0;
        for _ in 0..1000 {
            let ev = wg_frame(0, 100);
            if (ev & expected) == expected {
                hits += 1;
            }
            if wg_over() != 0 {
                break;
            }
        }
        assert_eq!(hits, 1, "Time Trial timer reaching 0 must emit EV_GAMEOVER | EV_LOSE once");
        assert_eq!(wg_over(), 1);
        for _ in 0..10 {
            evs = wg_frame(0, 50) as u32;
            assert_eq!(evs, 0);
        }
    }

    #[test]
    fn board_a11y_exports_text_focus_and_hint() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(33);
        wg_resize(468, 342);
        wg_frame(0, 16);

        assert_eq!(wg_a11y_grid(), 0x80008);
        assert_eq!(wg_a11y_rect(0), BOARD_X as i32);
        assert_eq!(wg_a11y_rect(1), BOARD_Y as i32);
        assert_eq!(wg_a11y_rect(2), (CELL_SIZE * 100.0) as i32);

        wg_a11y_focus(2, 5);
        assert_eq!(wg_a11y_cursor(), (5 << 16) | 2);

        let status = a11y_text(wg::board::STATUS, 0, 0);
        assert!(status.contains("Level 1") && status.contains("Matches: 0"), "status: {status}");

        let rev0 = wg_a11y_rev();
        wg_a11y_act(2, 5, 0); // Select (2, 5)
        assert_ne!(wg_a11y_rev(), rev0);
        let cell_txt = a11y_text(wg::board::CELL, 2, 5);
        assert!(cell_txt.contains("selected"), "expected selected gem label, got {cell_txt}");
        let said_sel = a11y_text(wg::board::SAID, 0, 0);
        assert!(said_sel.contains("selected"));
        assert_eq!(a11y_text(wg::board::SAID, 0, 0), "");

        // Trigger Hint via a == 1
        wg_a11y_act(2, 5, 1);
        let hint_said = a11y_text(wg::board::SAID, 0, 0);
        assert!(hint_said.starts_with("Hint:"), "expected hint text, got {hint_said}");
        let ev = wg_frame(0, 16) as u32;
        assert_ne!(ev & wg::EV_BLIP, 0);
        assert!(WG_GAME.get().game.s.hint_ms > 0);
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        {
            let game = &mut WG_GAME.get().game;
            let (ax, ay, bx, by) = game.find_valid_move().unwrap();
            game.begin_swap(ax, ay, bx, by);
        }
        step_until_idle(50);

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_matches = wg_stat(0);
        assert!(saved_score > 0 && saved_matches > 0);

        // Mutate state by triggering another move
        {
            let game = &mut WG_GAME.get().game;
            let (ax, ay, bx, by) = game.find_valid_move().unwrap();
            game.begin_swap(ax, ay, bx, by);
        }
        step_until_idle(50);
        assert!(wg_score() > saved_score);

        // Restore valid snapshot
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_matches);

        // Reject 0xFF
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // Reject 0x00
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_pointer_swipe() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(88);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 24, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 24, "portrait had only {port_colors} colors");

        // Test pointer swipe on 468x342 (1:1 plan)
        wg_resize(468, 342);
        let (ax, ay, bx, by) = WG_GAME.get().game.find_valid_move().unwrap();
        let (px0, py0) = cell_center(ax, ay);
        let (px1, py1) = cell_center(bx, by);
        wg_mouse(px0 as i32, py0 as i32, 1);
        wg_mouse(px1 as i32, py1 as i32, 1);
        wg_mouse(px1 as i32, py1 as i32, 0);
        let ev = step_until_idle(50);
        assert_ne!(ev & wg::EV_HIT, 0, "pointer swipe should match valid pair");
        assert!(wg_score() > 0);

        // Hint via 'h' key and via B pad button
        assert_eq!(wg_key('h' as i32), 1);
        assert_ne!(wg_frame(0, 16) as u32 & wg::EV_BLIP, 0);
        assert_ne!(wg_frame(wg::B as i32, 16) as u32 & wg::EV_BLIP, 0);

        // Restart via top-right Restart icon button
        let rx = (HUD_RIGHT - controls::R) as i32;
        let ry = HUD_BTN_Y as i32;
        wg_mouse(rx, ry, 1);
        let rev = wg_frame(0, 16) as u32;
        wg_mouse(rx, ry, 0);
        assert_ne!(rev & wg::EV_BLIP, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);

        // Keyboard DIRS + A select/swap
        let (kx, ky, nx, ny) = WG_GAME.get().game.find_valid_move().unwrap();
        wg_a11y_focus(kx, ky);
        wg_frame(wg::A as i32, 16);
        let dir = if nx > kx {
            wg::RIGHT
        } else if nx < kx {
            wg::LEFT
        } else if ny > ky {
            wg::DOWN
        } else {
            wg::UP
        };
        wg_frame(dir as i32, 16);
        wg_frame(wg::A as i32, 16);
        let kev = step_until_idle(50);
        assert_ne!(kev & wg::EV_HIT, 0, "keyboard cursor + A should swap valid pair");
        assert!(wg_score() > 0);
    }
}
