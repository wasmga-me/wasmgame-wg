//! Pac-Xon — native `wasmgame-wg` port decoded from `pacxon.swf`
//! (`flash/decoded/pac-xon/meta.json`, stage `550x400` @ 24 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: `stage_width = 550.0`, `stage_height = 400.0`, `fps = 24.0`,
//!   palette `#fff201` (Pac-Xon yellow), `#000099` / `#0000ff` (blue wall & border),
//!   `#ff0000` (red ghost / berry), `#627fa2` (steel accent).
//! - `scripts/scripts/__Packages/Game.as`: `myWorld._x = 3`, `myWorld._y = 24`,
//!   cardinal arrow controls, enemy categories `"ordinary"`, `"rear"`, `"great"`, `"contour"`.
//! - `scripts/scripts/frame_4/DoAction.as`:
//!   - Arena grid: `cellWidth = 16`, `cellHeigth = 16`, `columns = 34`, `rows = 23`
//!     (`544x368` playfield centered at `x = 3..547` inside `550x400`; `672` interior tiles).
//!   - Player: `paxon speed = 6` px/frame (`9.0` cells/s @ 24 fps), `15x15` body.
//!   - Enemies (`speed` px/frame @ 24 fps, `addSpeed k = 0.1` per level):
//!     - `ordinary`: `speed = 5`, `mass = 5`, `16x16`, `point = 100` (bouncing open-space ghost)
//!     - `rear`: `speed = 3`, `mass = 5`, `16x16`, `point = 150` (wall-roaming ghost)
//!     - `great`: `speed = 2`, `mass = 50`, `22x22`, `point = 50` (wall-eating ghost)
//!     - `contour`: `speed = 2`, `mass = 5000`, `16x16`, `point = 80` (border-crawling ghost)
//!   - Levels `l1..l8`: `progresNeeded = 80` (80% interior area capture rule),
//!     escalating ghost rosters `(e1, e2, e3, e4)` and per-percent `point` values.
//!   - Bonuses (`bonusTime = 8000` ms, `step = 500`, `steplive = 3000`):
//!     - `fast` (`Cherry`, 35%, 25 pts): doubles Pac-Man speed
//!     - `slow` (`Peach`, 35%, 25 pts): slows all ghosts
//!     - `freez` (`Ice`, 20%, 50 pts): freezes all ghosts
//!     - `ghostEater` (`Strawberry`, 10%, 100 pts): turns ghosts frightened blue & edible
//!     - `live`: extra life milestone every 3000 pts
//! - `scripts/scripts/__Packages/World.as`, `Fild.as`, `Live.as`, `Cell.as`, `Enemy.as`, `Statistic.as`:
//!   - 3 starting lives, outer `"border"` immune to `"great"` (`BigBoom` only chews `"wall"`),
//!     disallowing 180-deg reversal while drawing `"line"`, flood-fill territory capture
//!     excluding regions containing interior ghosts.

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::grid::{bfs_flow, flood_region};
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x5058_0001;
const FLASH_FPS: f32 = 24.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const COLS: usize = 34;
const ROWS: usize = 23;
const GRID_LEN: usize = COLS * ROWS; // 782
const INTERIOR_CELLS: usize = (COLS - 2) * (ROWS - 2); // 672
const TARGET_PCT: u32 = 80;

const CELL: f32 = 16.0;
const GRID_W: f32 = COLS as f32 * CELL; // 544.0
const GRID_H: f32 = ROWS as f32 * CELL; // 368.0
const GRID_X0: f32 = (STAGE_W - GRID_W) * 0.5; // 3.0
const GRID_Y0: f32 = 28.0; // 28.0..396.0 leaves 28px top HUD

const HUD_RIGHT: f32 = 544.0;
const HUD_BTN_Y: f32 = 14.0;

const NUM_LEVELS: i32 = 8;
const INITIAL_LIVES: u32 = 3;
const MAX_LIVES: u32 = 5;
const MAX_GHOSTS: usize = 12;
const MAX_FRUITS: usize = 4;

// Cell states
const CELL_EMPTY: u8 = 0;
const CELL_BORDER: u8 = 1;
const CELL_WALL: u8 = 2;
const CELL_TRAIL: u8 = 3;

// Cardinal directions
const DIR_UP: u32 = 0;
const DIR_RIGHT: u32 = 1;
const DIR_DOWN: u32 = 2;
const DIR_LEFT: u32 = 3;
const DIR_NONE: u32 = 4;

// Enemy ghost kinds matching `Enemy.as` & `frame_4/DoAction.as`
const GHOST_NORMAL: u32 = 0; // "ordinary"
const GHOST_WALL_EATER: u32 = 1; // "great"
const GHOST_CONTOUR: u32 = 2; // "contour"
const GHOST_WALL_ROAMER: u32 = 3; // "rear"

// Bonus fruit kinds matching `frame_4/DoAction.as` & `Fild.as`
const BONUS_FAST: u32 = 0; // Cherry: Speed Boost
const BONUS_SLOW: u32 = 1; // Peach: Slow Ghosts
const BONUS_FREEZE: u32 = 2; // Ice: Freeze Ghosts
const BONUS_EATER: u32 = 3; // Strawberry: Power Pellet (frightens ghosts)

// Speeds anchored to Flash 24 fps & 16px cells (`px/frame * 24 / 16 = cells/s`)
const PAC_BASE_SPEED: f32 = 6.0 * FLASH_FPS / CELL; // 9.0 cells/s
const PAC_FAST_MULT: f32 = 1.85;
const BONUS_DURATION_MS: i32 = 8000;
const FRUIT_TTL_MS: i32 = 15000;
const FRUIT_PERIOD_MS: i32 = 10500;
const DYING_DURATION_MS: i32 = 420;
const LEVEL_CLEAR_MS: i32 = 1050;
const EXTRA_LIFE_STEP: u32 = 3000;
const BONUS_SCORE_STEP: u32 = 500;

const PAC_SPAWN_COL: i32 = (COLS / 2) as i32; // 17
const PAC_SPAWN_ROW: i32 = 0;

// Level specs extracted from `frame_4/DoAction.as` (`l1..l8`):
// (ordinary e1, contour e2, rear e3, great/wall-eater e4, point_per_pct)
const LEVEL_DEFS: [(u8, u8, u8, u8, u32); 8] = [
    (2, 0, 0, 0, 6),  // Level 1: 2 bouncing ghosts
    (2, 1, 0, 0, 6),  // Level 2: +1 border-crawler
    (2, 0, 1, 0, 10), // Level 3: +1 wall-roamer
    (2, 0, 0, 1, 10), // Level 4: +1 wall-eating ghost
    (2, 1, 0, 1, 12), // Level 5: bouncing + crawler + wall-eater
    (3, 0, 1, 1, 14), // Level 6: 3 bouncing + roamer + wall-eater
    (1, 1, 1, 3, 16), // Level 7: 1 bouncing + crawler + roamer + 3 wall-eaters
    (3, 1, 3, 0, 18), // Level 8: 3 bouncing + crawler + 3 wall-roamers
];

// Authentic Pac-Xon & neon arcade palette
const C_BG_TOP: u32 = hex(0x040814);
const C_BG_BOT: u32 = hex(0x09132a);
const C_ARENA_BG: u32 = hex(0x030610);
const C_ARENA_GRID: u32 = hex(0x0e1c3c);
const C_BORDER_DARK: u32 = hex(0x0a2b82);
const C_BORDER_MID: u32 = hex(0x1b5ee8);
const C_BORDER_HI: u32 = hex(0x70c6ff);
const C_WALL_DEEP: u32 = hex(0x0a226c);
const C_WALL_MID: u32 = hex(0x194ad2);
const C_WALL_GLOW: u32 = hex(0x46a2ff);
const C_TRAIL_OUTER: u32 = hex(0x16d2ff);
const C_TRAIL_CORE: u32 = hex(0xb6f8ff);

const C_PAC_YELLOW: u32 = hex(0xfff201); // meta.json #fff201
const C_PAC_HI: u32 = hex(0xfff996);
const C_GHOST_RED: u32 = hex(0xff2424);
const C_GHOST_PINK: u32 = hex(0xff428c);
const C_GHOST_EATER: u32 = hex(0xa828ff); // wall-eater purple
const C_GHOST_CONTOUR: u32 = hex(0x18e498); // border-crawler emerald cyan
const C_GHOST_REAR: u32 = hex(0xff8e1c); // wall-roamer amber
const C_FRIGHT_BLUE: u32 = hex(0x1448ff);
const C_FRIGHT_FLASH: u32 = hex(0xffffff);
const C_FREEZE_ICE: u32 = hex(0x88efff);
const C_EYE_WHITE: u32 = hex(0xf6faff);
const C_PUPIL: u32 = hex(0x0d225c);

const C_CHERRY_RED: u32 = hex(0xf02232);
const C_PEACH: u32 = hex(0xff9838);
const C_ICE_ORB: u32 = hex(0x52ebff);
const C_LEAF_GREEN: u32 = hex(0x3ce664);

const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffcf28);
const C_CYAN: u32 = hex(0x4ee6ff);
const C_GREEN: u32 = hex(0x3ce66a);
const C_RED: u32 = hex(0xff3838);
const C_HUD_BG: u32 = hex(0x070e20);
const C_HUD_LINE: u32 = hex(0x2856a8);
const C_MUTED: u32 = hex(0x8aa8d0);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ghost {
    pub kind: u32,
    pub active: u32,
    pub dormant: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub col: i32,
    pub row: i32,
    pub dir: u32,
    pub cw: i32,
    pub move_t: f32,
    pub eat_cd_ms: i32,
    pub respawn_ms: i32,
}
unsafe impl Plain for Ghost {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Fruit {
    pub kind: u32,
    pub active: u32,
    pub col: i32,
    pub row: i32,
    pub ttl_ms: i32,
}
unsafe impl Plain for Fruit {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub level_score: u32,
    pub last_level_score: u32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub lives: u32,
    pub elapsed_ms: i32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub level_clear_ms: i32,
    pub dying_ms: i32,
    pub bonus_accum: u32,
    pub life_score_accum: u32,
    pub fruit_spawn_ms: i32,
    pub fast_ms: i32,
    pub slow_ms: i32,
    pub freeze_ms: i32,
    pub eater_ms: i32,
    pub captured_count: u32,
    pub ghosts_eaten: u32,
    pub pac_col: i32,
    pub pac_row: i32,
    pub pac_dir: u32,
    pub pac_next_dir: u32,
    pub pac_moving: u32,
    pub pac_move_t: f32,
    pub pac_face_dir: u32,
    pub trail_active: u32,
    pub mouth_phase: f32,
    pub swipe_dir: u32,
    pub ptr_active: u32,
    pub ptr_dragged: u32,
    pub ptr_anchor_x: f32,
    pub ptr_anchor_y: f32,
    pub ghost_count: u32,
    pub ghosts: [Ghost; MAX_GHOSTS],
    pub fruits: [Fruit; MAX_FRUITS],
    pub grid: [u8; GRID_LEN],
    pub pad: [u8; 2],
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
            last_level_score: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            lives: INITIAL_LIVES,
            elapsed_ms: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            level_clear_ms: 0,
            dying_ms: 0,
            bonus_accum: 0,
            life_score_accum: 0,
            fruit_spawn_ms: 6000,
            fast_ms: 0,
            slow_ms: 0,
            freeze_ms: 0,
            eater_ms: 0,
            captured_count: 0,
            ghosts_eaten: 0,
            pac_col: PAC_SPAWN_COL,
            pac_row: PAC_SPAWN_ROW,
            pac_dir: DIR_NONE,
            pac_next_dir: DIR_NONE,
            pac_moving: 0,
            pac_move_t: 0.0,
            pac_face_dir: DIR_RIGHT,
            trail_active: 0,
            mouth_phase: 0.0,
            swipe_dir: DIR_NONE,
            ptr_active: 0,
            ptr_dragged: 0,
            ptr_anchor_x: 0.0,
            ptr_anchor_y: 0.0,
            ghost_count: 0,
            ghosts: [Ghost::default(); MAX_GHOSTS],
            fruits: [Fruit::default(); MAX_FRUITS],
            grid: [CELL_EMPTY; GRID_LEN],
            pad: [0; 2],
        }
    }
}

pub struct PacXon {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    anim_ms: i32,
    hover_icon: Option<Icon>,
    flood_buf: [u8; GRID_LEN],
    bfs_buf: [i32; GRID_LEN],
}

impl Default for PacXon {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn dir_delta(dir: u32) -> (i32, i32) {
    match dir {
        DIR_UP => (0, -1),
        DIR_RIGHT => (1, 0),
        DIR_DOWN => (0, 1),
        DIR_LEFT => (-1, 0),
        _ => (0, 0),
    }
}

#[inline]
fn opposite_dir(dir: u32) -> u32 {
    match dir {
        DIR_UP => DIR_DOWN,
        DIR_RIGHT => DIR_LEFT,
        DIR_DOWN => DIR_UP,
        DIR_LEFT => DIR_RIGHT,
        _ => DIR_NONE,
    }
}

#[inline]
fn dir_from_buttons(mask: u32) -> u32 {
    if mask & wg::UP != 0 {
        DIR_UP
    } else if mask & wg::RIGHT != 0 {
        DIR_RIGHT
    } else if mask & wg::DOWN != 0 {
        DIR_DOWN
    } else if mask & wg::LEFT != 0 {
        DIR_LEFT
    } else {
        DIR_NONE
    }
}

#[inline]
fn cell_center(col: i32, row: i32) -> (f32, f32) {
    (GRID_X0 + (col as f32 + 0.5) * CELL, GRID_Y0 + (row as f32 + 0.5) * CELL)
}

#[inline]
fn ghost_radius(kind: u32) -> f32 {
    match kind {
        GHOST_WALL_EATER => 0.62,
        GHOST_WALL_ROAMER => 0.36,
        _ => 0.45,
    }
}

#[inline]
fn ghost_points(kind: u32) -> u32 {
    match kind {
        GHOST_NORMAL => 100,
        GHOST_WALL_EATER => 50,
        GHOST_CONTOUR => 80,
        GHOST_WALL_ROAMER => 150,
        _ => 100,
    }
}

impl PacXon {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    #[inline]
    fn in_bounds(c: i32, r: i32) -> bool {
        (0..COLS as i32).contains(&c) && (0..ROWS as i32).contains(&r)
    }

    #[inline]
    fn cell_at(&self, c: i32, r: i32) -> u8 {
        if Self::in_bounds(c, r) {
            self.s.grid[r as usize * COLS + c as usize]
        } else {
            CELL_BORDER
        }
    }

    #[inline]
    fn is_solid_tile(cell: u8) -> bool {
        cell == CELL_BORDER || cell == CELL_WALL
    }

    fn is_8adj_to_empty(&self, c: i32, r: i32) -> bool {
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dc == 0 && dr == 0 {
                    continue;
                }
                let nc = c + dc;
                let nr = r + dr;
                if Self::in_bounds(nc, nr) && self.cell_at(nc, nr) == CELL_EMPTY {
                    return true;
                }
            }
        }
        false
    }

    fn area_pct(&self) -> u32 {
        ((self.s.captured_count as usize * 100) / INTERIOR_CELLS).min(100) as u32
    }

    fn recompute_captured(&mut self) -> u32 {
        let mut count = 0u32;
        for r in 1..(ROWS - 1) {
            for c in 1..(COLS - 1) {
                if self.s.grid[r * COLS + c] == CELL_WALL {
                    count += 1;
                }
            }
        }
        self.s.captured_count = count;
        count
    }

    fn ghost_speed(&self, kind: u32) -> f32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1) as f32;
        let base_px = match kind {
            GHOST_NORMAL => 5.0,
            GHOST_WALL_ROAMER => 3.0,
            GHOST_WALL_EATER => 2.0,
            GHOST_CONTOUR => 2.2,
            _ => 4.0,
        };
        let px_per_frame = base_px + lvl * 0.14;
        let mut cells_s = px_per_frame * FLASH_FPS / CELL;
        if self.s.slow_ms > 0 {
            cells_s *= 0.5;
        }
        cells_s
    }

    fn pac_vis_tile(&self) -> (f32, f32) {
        if self.s.pac_moving != 0 && self.s.pac_dir < 4 {
            let (dx, dy) = dir_delta(self.s.pac_dir);
            (
                self.s.pac_col as f32 + 0.5 + dx as f32 * self.s.pac_move_t,
                self.s.pac_row as f32 + 0.5 + dy as f32 * self.s.pac_move_t,
            )
        } else {
            (self.s.pac_col as f32 + 0.5, self.s.pac_row as f32 + 0.5)
        }
    }

    fn pac_screen_pos(&self) -> (f32, f32) {
        let (tx, ty) = self.pac_vis_tile();
        (GRID_X0 + tx * CELL, GRID_Y0 + ty * CELL)
    }

    fn ghost_screen_pos(&self, g: &Ghost) -> (f32, f32) {
        if g.kind == GHOST_CONTOUR {
            let (dx, dy) = dir_delta(g.dir);
            let tx = g.col as f32 + 0.5 + dx as f32 * g.move_t;
            let ty = g.row as f32 + 0.5 + dy as f32 * g.move_t;
            (GRID_X0 + tx * CELL, GRID_Y0 + ty * CELL)
        } else {
            (GRID_X0 + g.x * CELL, GRID_Y0 + g.y * CELL)
        }
    }

    fn add_score(&mut self, pts: u32) {
        if pts == 0 {
            return;
        }
        self.s.score = (self.s.score.saturating_add(pts)).min(9_999_999);
        self.s.level_score = self.s.level_score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);

        self.s.bonus_accum = self.s.bonus_accum.saturating_add(pts);
        if self.s.bonus_accum >= BONUS_SCORE_STEP {
            self.s.bonus_accum %= BONUS_SCORE_STEP;
            self.try_spawn_fruit();
        }

        self.s.life_score_accum = self.s.life_score_accum.saturating_add(pts);
        if self.s.life_score_accum >= EXTRA_LIFE_STEP {
            self.s.life_score_accum %= EXTRA_LIFE_STEP;
            if self.s.lives < MAX_LIVES {
                self.s.lives += 1;
                let (px, py) = self.pac_screen_pos();
                self.popups.push("+1 LIFE!", px, (py - 20.0).max(GRID_Y0 + 18.0), 12.0, C_GOLD, 950);
            }
        }
    }

    fn setup_level(&mut self, lvl_idx: i32) {
        let lvl = lvl_idx.clamp(0, NUM_LEVELS - 1);
        self.s.level = lvl;
        self.s.level_score = 0;
        self.s.captured_count = 0;
        self.s.fast_ms = 0;
        self.s.slow_ms = 0;
        self.s.freeze_ms = 0;
        self.s.eater_ms = 0;
        self.s.fruit_spawn_ms = 5500;
        self.s.dying_ms = 0;
        self.s.level_clear_ms = 0;

        for r in 0..ROWS {
            for c in 0..COLS {
                self.s.grid[r * COLS + c] =
                    if c == 0 || c == COLS - 1 || r == 0 || r == ROWS - 1 { CELL_BORDER } else { CELL_EMPTY };
            }
        }
        for f in &mut self.s.fruits {
            *f = Fruit::default();
        }

        self.reset_pacman_pos();

        let (e1, e2, e3, e4, _) = LEVEL_DEFS[lvl as usize];
        self.s.ghost_count = 0;
        for g in &mut self.s.ghosts {
            *g = Ghost::default();
        }
        for _ in 0..e1 {
            self.spawn_ghost(GHOST_NORMAL);
        }
        for _ in 0..e2 {
            self.spawn_ghost(GHOST_CONTOUR);
        }
        for _ in 0..e3 {
            self.spawn_ghost(GHOST_WALL_ROAMER);
        }
        for _ in 0..e4 {
            self.spawn_ghost(GHOST_WALL_EATER);
        }
    }

    fn reset_pacman_pos(&mut self) {
        self.s.pac_col = PAC_SPAWN_COL;
        self.s.pac_row = PAC_SPAWN_ROW;
        self.s.pac_dir = DIR_NONE;
        self.s.pac_next_dir = DIR_NONE;
        self.s.pac_moving = 0;
        self.s.pac_move_t = 0.0;
        self.s.pac_face_dir = DIR_RIGHT;
        self.s.trail_active = 0;
        self.s.swipe_dir = DIR_NONE;
    }

    fn init_interior_velocity(&mut self, kind: u32, idx: usize) -> (f32, f32) {
        let spd = self.ghost_speed(kind);
        // Authentic diagonal angles (~25..55 deg) with alternating signs
        let ang = 0.44 + (idx as f32 * 0.37 + self.s.rng.float() * 0.45) % 0.55;
        let sx = if self.s.rng.below(2) == 0 { 1.0 } else { -1.0 };
        let sy = if self.s.rng.below(2) == 0 { 1.0 } else { -1.0 };
        (ang.cos() * spd * sx, ang.sin() * spd * sy)
    }

    fn place_interior_ghost(&mut self, idx: usize) {
        let kind = self.s.ghosts[idx].kind;
        let r_pad = ghost_radius(kind).ceil() as i32 + 1;
        let mut best_c = (COLS / 2) as i32;
        let mut best_r = (ROWS / 2) as i32;
        for _ in 0..64 {
            let c = self.s.rng.range(2.max(r_pad), COLS as i32 - 3.max(r_pad + 1));
            let r = self.s.rng.range(4, ROWS as i32 - 3);
            if self.cell_at(c, r) == CELL_EMPTY {
                let d_pac = ((c - self.s.pac_col) as f32).hypot((r - self.s.pac_row) as f32);
                if d_pac >= 5.0 {
                    best_c = c;
                    best_r = r;
                    break;
                }
            }
        }
        // Fallback deterministic scan of all EMPTY cells if random tries didn't match
        if self.cell_at(best_c, best_r) != CELL_EMPTY {
            'outer: for r in 1..(ROWS as i32 - 1) {
                for c in 1..(COLS as i32 - 1) {
                    if self.cell_at(c, r) == CELL_EMPTY {
                        best_c = c;
                        best_r = r;
                        break 'outer;
                    }
                }
            }
        }
        let (vx, vy) = self.init_interior_velocity(kind, idx);
        self.s.ghosts[idx].x = best_c as f32 + 0.5;
        self.s.ghosts[idx].y = best_r as f32 + 0.5;
        self.s.ghosts[idx].vx = vx;
        self.s.ghosts[idx].vy = vy;
        self.s.ghosts[idx].col = best_c;
        self.s.ghosts[idx].row = best_r;
        self.s.ghosts[idx].dormant = 0;
        self.s.ghosts[idx].eat_cd_ms = 0;
        self.s.ghosts[idx].respawn_ms = 0;
    }

    fn place_contour_ghost(&mut self, idx: usize) {
        let mut best = (PAC_SPAWN_COL, ROWS as i32 - 1);
        let mut best_dist = -1.0f32;
        // Prefer bottom/side border tiles far from Pac-Man
        for _ in 0..48 {
            let side = self.s.rng.below(4);
            let (c, r) = match side {
                0 => (self.s.rng.range(0, COLS as i32 - 1), 0),
                1 => (COLS as i32 - 1, self.s.rng.range(0, ROWS as i32 - 1)),
                2 => (self.s.rng.range(0, COLS as i32 - 1), ROWS as i32 - 1),
                _ => (0, self.s.rng.range(0, ROWS as i32 - 1)),
            };
            if Self::is_solid_tile(self.cell_at(c, r)) && self.is_8adj_to_empty(c, r) {
                let d = ((c - self.s.pac_col) as f32).hypot((r - self.s.pac_row) as f32);
                if d > best_dist {
                    best_dist = d;
                    best = (c, r);
                }
                if d >= 10.0 {
                    break;
                }
            }
        }
        let cw = if self.s.rng.below(2) == 0 { 1 } else { -1 };
        let dir = if best.1 == 0 {
            DIR_RIGHT
        } else if best.0 == COLS as i32 - 1 {
            DIR_DOWN
        } else if best.1 == ROWS as i32 - 1 {
            DIR_LEFT
        } else {
            DIR_UP
        };
        let g = &mut self.s.ghosts[idx];
        g.col = best.0;
        g.row = best.1;
        g.x = best.0 as f32 + 0.5;
        g.y = best.1 as f32 + 0.5;
        g.dir = dir;
        g.cw = cw;
        g.move_t = 0.0;
        g.dormant = 0;
        g.respawn_ms = 0;
    }

    fn try_place_wall_roamer(&mut self, idx: usize) -> bool {
        let mut candidates = 0u32;
        let mut chosen = (-1i32, -1i32);
        for r in 1..(ROWS as i32 - 1) {
            for c in 1..(COLS as i32 - 1) {
                if self.cell_at(c, r) == CELL_WALL {
                    let d = ((c - self.s.pac_col) as f32).hypot((r - self.s.pac_row) as f32);
                    if d >= 4.0 {
                        candidates += 1;
                        if self.s.rng.below(candidates) == 0 {
                            chosen = (c, r);
                        }
                    }
                }
            }
        }
        if chosen.0 < 0 {
            self.s.ghosts[idx].dormant = 1;
            self.s.ghosts[idx].respawn_ms = 1200;
            return false;
        }
        let (vx, vy) = self.init_interior_velocity(GHOST_WALL_ROAMER, idx);
        let g = &mut self.s.ghosts[idx];
        g.x = chosen.0 as f32 + 0.5;
        g.y = chosen.1 as f32 + 0.5;
        g.vx = vx;
        g.vy = vy;
        g.col = chosen.0;
        g.row = chosen.1;
        g.dormant = 0;
        g.respawn_ms = 400; // brief materialization grace
        true
    }

    fn spawn_ghost(&mut self, kind: u32) {
        let idx = self.s.ghost_count as usize;
        if idx >= MAX_GHOSTS {
            return;
        }
        self.s.ghost_count += 1;
        self.s.ghosts[idx] = Ghost {
            kind,
            active: 1,
            dormant: if kind == GHOST_WALL_ROAMER { 1 } else { 0 },
            cw: 1,
            ..Ghost::default()
        };
        match kind {
            GHOST_CONTOUR => self.place_contour_ghost(idx),
            GHOST_WALL_ROAMER => {
                self.try_place_wall_roamer(idx);
            }
            _ => self.place_interior_ghost(idx),
        }
    }

    fn try_spawn_fruit(&mut self) {
        let Some(slot) = self.s.fruits.iter().position(|f| f.active == 0) else {
            return;
        };
        // Weighted pick matching `frame_4/DoAction.as`:
        // fast=35%, slow=35%, freez=20%, ghostEater=10%
        let roll = self.s.rng.below(100);
        let kind = if roll < 35 {
            BONUS_FAST
        } else if roll < 70 {
            BONUS_SLOW
        } else if roll < 90 {
            BONUS_FREEZE
        } else {
            BONUS_EATER
        };
        for _ in 0..48 {
            let c = self.s.rng.range(2, COLS as i32 - 3);
            let r = self.s.rng.range(2, ROWS as i32 - 3);
            if self.cell_at(c, r) == CELL_EMPTY {
                let d_pac = ((c - self.s.pac_col) as f32).hypot((r - self.s.pac_row) as f32);
                let overlap = self.s.fruits.iter().any(|f| f.active != 0 && f.col == c && f.row == r);
                if d_pac >= 2.0 && !overlap {
                    self.s.fruits[slot] = Fruit { kind, active: 1, col: c, row: r, ttl_ms: FRUIT_TTL_MS };
                    return;
                }
            }
        }
    }

    fn activate_fruit(&mut self, slot: usize) -> u32 {
        let f = self.s.fruits[slot];
        if f.active == 0 {
            return 0;
        }
        self.s.fruits[slot].active = 0;
        let (fx_x, fx_y) = cell_center(f.col, f.row);
        let (pts, label, col) = match f.kind {
            BONUS_FAST => {
                self.s.fast_ms = BONUS_DURATION_MS;
                (25, "SPEED! +25", C_CHERRY_RED)
            }
            BONUS_SLOW => {
                self.s.slow_ms = BONUS_DURATION_MS;
                (25, "SLOW! +25", C_PEACH)
            }
            BONUS_FREEZE => {
                self.s.freeze_ms = BONUS_DURATION_MS;
                (50, "FREEZE! +50", C_ICE_ORB)
            }
            _ => {
                self.s.eater_ms = BONUS_DURATION_MS;
                (100, "EAT GHOSTS! +100", C_GOLD)
            }
        };
        self.add_score(pts);
        self.fx.burst(&mut self.s.rng, fx_x, fx_y, 12, 95.0, 3.0, 440, col, 30.0);
        self.popups.push(label, fx_x.clamp(70.0, STAGE_W - 70.0), (fx_y - 12.0).max(GRID_Y0 + 18.0), 11.0, col, 850);
        wg::EV_HIT
    }

    fn solidify_and_flood(&mut self) -> u32 {
        self.s.trail_active = 0;

        // 1. Convert all TRAIL tiles into WALL
        let mut trail_cells = 0u32;
        for c in &mut self.s.grid {
            if *c == CELL_TRAIL {
                *c = CELL_WALL;
                trail_cells += 1;
            }
        }

        // 2. Collect flood seeds from active interior ghosts (NOT contour or wall-roamer)
        let mut seeds = [(0usize, 0usize); MAX_GHOSTS * 4];
        let mut seed_len = 0usize;
        for i in 0..self.s.ghost_count as usize {
            let g = self.s.ghosts[i];
            if g.active == 0 || g.dormant != 0 {
                continue;
            }
            if g.kind != GHOST_NORMAL && g.kind != GHOST_WALL_EATER {
                continue;
            }
            let gx = (g.x.floor() as i32).clamp(1, COLS as i32 - 2);
            let gy = (g.y.floor() as i32).clamp(1, ROWS as i32 - 2);
            if self.cell_at(gx, gy) == CELL_EMPTY {
                if seed_len < seeds.len() {
                    seeds[seed_len] = (gx as usize, gy as usize);
                    seed_len += 1;
                }
            } else {
                // If an interior ghost grazed a newly closed wall tile, seed adjacent EMPTY cells
                for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    let nx = gx + dx;
                    let ny = gy + dy;
                    if self.cell_at(nx, ny) == CELL_EMPTY && seed_len < seeds.len() {
                        seeds[seed_len] = (nx as usize, ny as usize);
                        seed_len += 1;
                    }
                }
            }
        }

        // 3. Flood-fill from interior ghost seeds using wg::grid::flood_region
        let mut flood_cells = 0u32;
        if seed_len > 0 {
            let grid_ref = &self.s.grid;
            flood_region(
                COLS,
                ROWS,
                &seeds[..seed_len],
                |x, y| grid_ref[y * COLS + x] == CELL_EMPTY,
                &mut self.flood_buf,
            );
            for r in 1..(ROWS - 1) {
                for c in 1..(COLS - 1) {
                    let idx = r * COLS + c;
                    if self.s.grid[idx] == CELL_EMPTY && self.flood_buf[idx] == 0 {
                        self.s.grid[idx] = CELL_WALL;
                        flood_cells += 1;
                    }
                }
            }
        }

        let prev_pct = self.area_pct();
        self.recompute_captured();
        let new_pct = self.area_pct();
        let total_captured = trail_cells + flood_cells;

        // 4. Relocate any interior ghost that got overlapped onto nearest EMPTY cell
        for i in 0..self.s.ghost_count as usize {
            let g = self.s.ghosts[i];
            if g.active == 0 || g.dormant != 0 {
                continue;
            }
            if g.kind == GHOST_NORMAL || g.kind == GHOST_WALL_EATER {
                let gx = (g.x.floor() as i32).clamp(1, COLS as i32 - 2);
                let gy = (g.y.floor() as i32).clamp(1, ROWS as i32 - 2);
                if self.cell_at(gx, gy) != CELL_EMPTY {
                    self.push_ghost_to_nearest_empty(i, gx as usize, gy as usize);
                }
            } else if g.kind == GHOST_CONTOUR {
                if !self.is_8adj_to_empty(g.col, g.row) {
                    self.relocate_contour_to_coastline(i);
                }
            } else if g.kind == GHOST_WALL_ROAMER && g.dormant != 0 {
                self.try_place_wall_roamer(i);
            }
        }

        // 5. Collect any fruits enclosed inside captured walls
        let mut ev = wg::EV_BLIP;
        for slot in 0..MAX_FRUITS {
            let f = self.s.fruits[slot];
            if f.active != 0 && self.cell_at(f.col, f.row) == CELL_WALL {
                ev |= self.activate_fruit(slot);
            }
        }

        // 6. Scoring, particles & combo popups
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1) as usize;
        let pct_gain = new_pct.saturating_sub(prev_pct);
        let pct_pts = pct_gain * LEVEL_DEFS[lvl].4;
        let combo_pts = if total_captured >= 120 {
            300
        } else if total_captured >= 60 {
            120
        } else if total_captured >= 25 {
            40
        } else {
            0
        };
        let pts = (pct_pts + combo_pts).max(total_captured * 2);
        self.add_score(pts);

        let (px, py) = self.pac_screen_pos();
        if total_captured >= 25 {
            ev |= wg::EV_HIT;
            self.fx.burst(&mut self.s.rng, px, py, 16, 110.0, 3.2, 480, C_CYAN, 20.0);
            let msg = if total_captured >= 80 { format!("MEGA CAPTURE +{}", pts) } else { format!("NICE! +{}", pts) };
            self.popups.push(&msg, px.clamp(80.0, STAGE_W - 80.0), (py - 14.0).max(GRID_Y0 + 18.0), 12.0, C_CYAN, 900);
        } else {
            self.fx.burst(&mut self.s.rng, px, py, 6, 65.0, 2.2, 280, C_WALL_GLOW, 10.0);
        }

        // 7. Check 80% level-clear rule!
        if new_pct >= TARGET_PCT {
            return self.complete_level();
        }
        ev
    }

    fn push_ghost_to_nearest_empty(&mut self, idx: usize, start_x: usize, start_y: usize) {
        let mut goals = [(0usize, 0usize); 64];
        let mut n = 0usize;
        for r in 1..(ROWS - 1) {
            for c in 1..(COLS - 1) {
                if self.s.grid[r * COLS + c] == CELL_EMPTY && n < goals.len() {
                    goals[n] = (c, r);
                    n += 1;
                }
            }
        }
        if n == 0 {
            return;
        }
        let mut best_c = goals[0].0;
        let mut best_r = goals[0].1;
        let mut best_d2 = usize::MAX;
        for &(c, r) in &goals[..n] {
            let dx = c.abs_diff(start_x);
            let dy = r.abs_diff(start_y);
            let d2 = dx * dx + dy * dy;
            if d2 < best_d2 {
                best_d2 = d2;
                best_c = c;
                best_r = r;
            }
        }
        self.s.ghosts[idx].x = best_c as f32 + 0.5;
        self.s.ghosts[idx].y = best_r as f32 + 0.5;
    }

    fn relocate_contour_to_coastline(&mut self, idx: usize) {
        let start = (
            self.s.ghosts[idx].col.clamp(0, COLS as i32 - 1) as usize,
            self.s.ghosts[idx].row.clamp(0, ROWS as i32 - 1) as usize,
        );
        let grid_ref = &self.s.grid;
        bfs_flow(COLS, ROWS, |x, y| !Self::is_solid_tile(grid_ref[y * COLS + x]), &[start], &mut self.bfs_buf);
        let mut best = (0usize, 0usize);
        let mut best_d = i32::MAX;
        for r in 0..ROWS {
            for c in 0..COLS {
                let d = self.bfs_buf[r * COLS + c];
                if d >= 0
                    && d < best_d
                    && Self::is_solid_tile(self.s.grid[r * COLS + c])
                    && self.is_8adj_to_empty(c as i32, r as i32)
                {
                    best_d = d;
                    best = (c, r);
                }
            }
        }
        if best_d < i32::MAX {
            self.s.ghosts[idx].col = best.0 as i32;
            self.s.ghosts[idx].row = best.1 as i32;
            self.s.ghosts[idx].x = best.0 as f32 + 0.5;
            self.s.ghosts[idx].y = best.1 as f32 + 0.5;
            self.s.ghosts[idx].move_t = 0.0;
        } else {
            self.place_contour_ghost(idx);
        }
    }

    fn complete_level(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1);
        let excess = self.area_pct().saturating_sub(TARGET_PCT);
        let clear_bonus = 200 + (lvl as u32) * 100 + excess * 20;
        self.add_score(clear_bonus);

        self.s.last_cleared = lvl;
        self.s.last_level_score = self.s.level_score;

        let cx = STAGE_W * 0.5;
        let cy = GRID_Y0 + GRID_H * 0.45;
        self.fx.burst(&mut self.s.rng, cx, cy, 28, 150.0, 3.8, 720, C_GOLD, 35.0);
        self.fx.burst(&mut self.s.rng, cx, cy, 20, 120.0, 3.2, 620, C_CYAN, 25.0);

        if lvl >= NUM_LEVELS - 1 {
            self.s.reached = NUM_LEVELS - 1;
            self.s.won = 1;
            self.s.over = 1;
            self.s.gameover_emitted = 1;
            self.popups.push("PAC-XON CHAMPION!", cx, cy - 16.0, 16.0, C_GOLD, 1600);
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        } else {
            self.s.reached = self.s.reached.max(lvl + 1).clamp(0, NUM_LEVELS - 1);
            self.s.level_clear_ms = LEVEL_CLEAR_MS;
            let msg = format!("LEVEL {} CLEAR! +{}", lvl + 1, clear_bonus);
            self.popups.push(&msg, cx, cy - 16.0, 15.0, C_GOLD, 1100);
            wg::EV_LEVEL
        }
    }

    fn kill_pacman(&mut self, hit_x: f32, hit_y: f32) -> u32 {
        if self.s.dying_ms > 0 || self.s.over != 0 || self.s.level_clear_ms > 0 {
            return 0;
        }
        // Erase active unclosed trail
        for c in &mut self.s.grid {
            if *c == CELL_TRAIL {
                *c = CELL_EMPTY;
            }
        }
        self.s.trail_active = 0;
        self.s.pac_moving = 0;
        self.s.pac_move_t = 0.0;
        self.s.pac_dir = DIR_NONE;
        self.s.pac_next_dir = DIR_NONE;
        self.s.swipe_dir = DIR_NONE;

        self.s.lives = self.s.lives.saturating_sub(1);
        self.s.dying_ms = DYING_DURATION_MS;
        self.shake.trigger(6.5, 360);
        self.fx.burst(&mut self.s.rng, hit_x, hit_y, 20, 140.0, 3.6, 520, C_PAC_YELLOW, 45.0);
        self.fx.burst(&mut self.s.rng, hit_x, hit_y, 12, 100.0, 2.8, 420, C_RED, 30.0);
        self.popups.push(
            "OUCH!",
            hit_x.clamp(60.0, STAGE_W - 60.0),
            (hit_y - 16.0).max(GRID_Y0 + 18.0),
            13.0,
            C_RED,
            750,
        );
        wg::EV_LOSE
    }

    fn eat_ghost(&mut self, idx: usize) -> u32 {
        let g = self.s.ghosts[idx];
        let (gx, gy) = self.ghost_screen_pos(&g);
        let pts = ghost_points(g.kind);
        self.s.ghosts_eaten = self.s.ghosts_eaten.saturating_add(1);
        self.add_score(pts);
        self.fx.burst(&mut self.s.rng, gx, gy, 16, 125.0, 3.2, 480, C_CYAN, 25.0);
        let lbl = format!("+{}", pts);
        self.popups.push(&lbl, gx.clamp(50.0, STAGE_W - 50.0), (gy - 14.0).max(GRID_Y0 + 18.0), 12.5, C_GOLD, 750);

        match g.kind {
            GHOST_CONTOUR => self.place_contour_ghost(idx),
            GHOST_WALL_ROAMER => {
                self.try_place_wall_roamer(idx);
            }
            _ => self.place_interior_ghost(idx),
        }
        wg::EV_HIT
    }

    fn desired_dir(&self, input: &Input) -> u32 {
        let pressed_d = dir_from_buttons(input.pressed & wg::DIRS);
        if pressed_d != DIR_NONE {
            return pressed_d;
        }
        let held_d = dir_from_buttons(input.held & wg::DIRS);
        if held_d != DIR_NONE {
            return held_d;
        }
        if self.s.swipe_dir < 4 {
            self.s.swipe_dir
        } else {
            DIR_NONE
        }
    }

    fn step_pacman(&mut self, dt_s: f32, input: &Input) -> u32 {
        let mut speed = PAC_BASE_SPEED;
        if self.s.fast_ms > 0 {
            speed *= PAC_FAST_MULT;
        }
        self.s.mouth_phase = (self.s.mouth_phase + dt_s * if self.s.fast_ms > 0 { 22.0 } else { 14.0 }) % TAU;

        // If keyboard direction is newly pressed, clear swipe override
        if input.pressed & wg::DIRS != 0 || input.held & wg::DIRS != 0 {
            self.s.swipe_dir = DIR_NONE;
        }

        let want = self.desired_dir(input);
        if want < 4 {
            self.s.pac_next_dir = want;
        }

        // Allow instant 180-deg reversal when walking safely along walls/borders
        if self.s.pac_moving != 0 && self.s.trail_active == 0 && want < 4 && want == opposite_dir(self.s.pac_dir) {
            let (dx, dy) = dir_delta(self.s.pac_dir);
            let target_c = self.s.pac_col + dx;
            let target_r = self.s.pac_row + dy;
            if Self::is_solid_tile(self.cell_at(target_c, target_r)) {
                self.s.pac_col = target_c;
                self.s.pac_row = target_r;
                self.s.pac_dir = want;
                self.s.pac_face_dir = want;
                self.s.pac_move_t = (1.0 - self.s.pac_move_t).clamp(0.0, 1.0);
            }
        }

        let mut rem = speed * dt_s;
        let mut ev = 0u32;
        while rem > 1e-5 {
            if self.s.pac_moving == 0 {
                // Resting at center of (pac_col, pac_row)
                let cur_solid = Self::is_solid_tile(self.cell_at(self.s.pac_col, self.s.pac_row));
                let choose = if self.s.pac_next_dir < 4 {
                    self.s.pac_next_dir
                } else if self.s.trail_active != 0 && self.s.pac_dir < 4 {
                    self.s.pac_dir
                } else if cur_solid {
                    want
                } else {
                    DIR_NONE
                };
                if choose >= 4 {
                    break;
                }
                if self.s.trail_active != 0 && choose == opposite_dir(self.s.pac_dir) && self.s.pac_dir < 4 {
                    // Disallow 180-deg reverse while laying trail
                    self.s.pac_next_dir = self.s.pac_dir;
                }
                let final_dir =
                    if self.s.trail_active != 0 && choose == opposite_dir(self.s.pac_dir) && self.s.pac_dir < 4 {
                        self.s.pac_dir
                    } else {
                        choose
                    };
                let (dx, dy) = dir_delta(final_dir);
                let nc = self.s.pac_col + dx;
                let nr = self.s.pac_row + dy;
                if !Self::in_bounds(nc, nr) {
                    if self.s.swipe_dir == final_dir {
                        self.s.swipe_dir = DIR_NONE;
                    }
                    self.s.pac_next_dir = DIR_NONE;
                    break;
                }
                let next_cell = self.cell_at(nc, nr);
                if next_cell == CELL_EMPTY {
                    self.s.trail_active = 1;
                }
                self.s.pac_dir = final_dir;
                self.s.pac_face_dir = final_dir;
                self.s.pac_moving = 1;
                self.s.pac_move_t = 0.0;
                self.s.pac_next_dir = DIR_NONE;
            }

            // Advance along current segment from (pac_col, pac_row) -> (nc, nr)
            let left = 1.0 - self.s.pac_move_t;
            if rem < left {
                self.s.pac_move_t += rem;
                rem = 0.0;
            } else {
                rem -= left;
                let (dx, dy) = dir_delta(self.s.pac_dir);
                let nc = self.s.pac_col + dx;
                let nr = self.s.pac_row + dy;
                self.s.pac_col = nc;
                self.s.pac_row = nr;
                self.s.pac_move_t = 0.0;
                self.s.pac_moving = 0;

                // Check bonus fruit pickup at arrived tile
                for slot in 0..MAX_FRUITS {
                    let f = self.s.fruits[slot];
                    if f.active != 0 && f.col == nc && f.row == nr {
                        ev |= self.activate_fruit(slot);
                    }
                }

                let arrived = self.cell_at(nc, nr);
                if arrived == CELL_TRAIL {
                    // Self-intersection on own trail
                    let (px, py) = self.pac_screen_pos();
                    return ev | self.kill_pacman(px, py);
                } else if Self::is_solid_tile(arrived) {
                    if self.s.trail_active != 0 {
                        // Solidify trail & flood-capture enclosed territory!
                        self.s.swipe_dir = DIR_NONE;
                        self.s.pac_next_dir = DIR_NONE;
                        ev |= self.solidify_and_flood();
                        if self.s.over != 0 || self.s.level_clear_ms > 0 {
                            return ev;
                        }
                        break;
                    }
                    // Continue along wall only if a key or swipe is currently active
                    let cont = self.desired_dir(input);
                    if cont >= 4 {
                        self.s.pac_next_dir = DIR_NONE;
                        break;
                    }
                    self.s.pac_next_dir = cont;
                } else {
                    // CELL_EMPTY: convert to CELL_TRAIL and keep cruising automatically!
                    self.s.grid[nr as usize * COLS + nc as usize] = CELL_TRAIL;
                    self.s.trail_active = 1;
                    let turn = if self.s.pac_next_dir < 4 && self.s.pac_next_dir != opposite_dir(self.s.pac_dir) {
                        self.s.pac_next_dir
                    } else {
                        let d_now = self.desired_dir(input);
                        if d_now < 4 && d_now != opposite_dir(self.s.pac_dir) {
                            d_now
                        } else {
                            self.s.pac_dir
                        }
                    };
                    self.s.pac_next_dir = turn;
                }
            }
        }
        ev
    }

    #[inline]
    fn circle_overlaps_cell(gx: f32, gy: f32, r: f32, c: i32, r_row: i32) -> bool {
        let cx = gx.clamp(c as f32, (c + 1) as f32);
        let cy = gy.clamp(r_row as f32, (r_row + 1) as f32);
        let dx = gx - cx;
        let dy = gy - cy;
        dx * dx + dy * dy < r * r
    }

    fn interior_ghost_blocked(&self, kind: u32, gx: f32, gy: f32, r: f32) -> Option<(i32, i32, u8)> {
        let c0 = (gx - r).floor() as i32;
        let c1 = (gx + r).floor() as i32;
        let r0 = (gy - r).floor() as i32;
        let r1 = (gy + r).floor() as i32;
        for rr in r0..=r1 {
            for cc in c0..=c1 {
                let cell = self.cell_at(cc, rr);
                let solid = match kind {
                    GHOST_WALL_ROAMER => cell != CELL_WALL,
                    _ => Self::is_solid_tile(cell),
                };
                if solid && Self::circle_overlaps_cell(gx, gy, r, cc, rr) {
                    return Some((cc, rr, cell));
                }
            }
        }
        None
    }

    fn chew_wall_cell(&mut self, c: i32, r: i32) {
        if Self::in_bounds(c, r) && self.cell_at(c, r) == CELL_WALL {
            self.s.grid[r as usize * COLS + c as usize] = CELL_EMPTY;
            self.s.captured_count = self.s.captured_count.saturating_sub(1);
            let (wx, wy) = cell_center(c, r);
            self.fx.burst(&mut self.s.rng, wx, wy, 7, 70.0, 2.5, 320, C_WALL_GLOW, 30.0);
        }
    }

    fn choose_contour_dir(&self, c: i32, r: i32, cur_dir: u32, cw: i32) -> u32 {
        // Turn priority: hugging interior on right (cw > 0) or left (cw < 0)
        let order = if cw >= 0 {
            [(cur_dir + 1) % 4, cur_dir, (cur_dir + 3) % 4, (cur_dir + 2) % 4]
        } else {
            [(cur_dir + 3) % 4, cur_dir, (cur_dir + 1) % 4, (cur_dir + 2) % 4]
        };
        for d in order {
            let (dx, dy) = dir_delta(d);
            let nc = c + dx;
            let nr = r + dy;
            if Self::in_bounds(nc, nr) && Self::is_solid_tile(self.cell_at(nc, nr)) && self.is_8adj_to_empty(nc, nr) {
                return d;
            }
        }
        // Fallback: any neighboring solid tile
        for d in order {
            let (dx, dy) = dir_delta(d);
            let nc = c + dx;
            let nr = r + dy;
            if Self::in_bounds(nc, nr) && Self::is_solid_tile(self.cell_at(nc, nr)) {
                return d;
            }
        }
        cur_dir
    }

    fn step_ghosts(&mut self, dt_ms: i32, dt_s: f32) -> u32 {
        if self.s.freeze_ms > 0 {
            return 0;
        }
        let frightened = self.s.eater_ms > 0;
        let n = self.s.ghost_count as usize;

        for i in 0..n {
            if self.s.ghosts[i].active == 0 {
                continue;
            }
            if self.s.ghosts[i].eat_cd_ms > 0 {
                self.s.ghosts[i].eat_cd_ms = (self.s.ghosts[i].eat_cd_ms - dt_ms).max(0);
            }
            if self.s.ghosts[i].respawn_ms > 0 {
                self.s.ghosts[i].respawn_ms = (self.s.ghosts[i].respawn_ms - dt_ms).max(0);
            }

            let kind = self.s.ghosts[i].kind;
            if kind == GHOST_WALL_ROAMER && self.s.ghosts[i].dormant != 0 {
                if self.s.ghosts[i].respawn_ms == 0 {
                    self.try_place_wall_roamer(i);
                }
                continue;
            }

            if kind == GHOST_CONTOUR {
                if !self.is_8adj_to_empty(self.s.ghosts[i].col, self.s.ghosts[i].row) {
                    self.relocate_contour_to_coastline(i);
                }
                let spd = self.ghost_speed(GHOST_CONTOUR);
                let mut rem = spd * dt_s;
                while rem > 1e-5 {
                    let g = self.s.ghosts[i];
                    let left = 1.0 - g.move_t;
                    if rem < left {
                        self.s.ghosts[i].move_t += rem;
                        rem = 0.0;
                    } else {
                        rem -= left;
                        let (dx, dy) = dir_delta(g.dir);
                        let nc = g.col + dx;
                        let nr = g.row + dy;
                        if Self::in_bounds(nc, nr) && Self::is_solid_tile(self.cell_at(nc, nr)) {
                            self.s.ghosts[i].col = nc;
                            self.s.ghosts[i].row = nr;
                            let next_d = self.choose_contour_dir(nc, nr, g.dir, g.cw);
                            self.s.ghosts[i].dir = next_d;
                            self.s.ghosts[i].move_t = 0.0;
                        } else {
                            let next_d = self.choose_contour_dir(g.col, g.row, g.dir, g.cw);
                            self.s.ghosts[i].dir = next_d;
                            self.s.ghosts[i].move_t = 0.0;
                            break;
                        }
                    }
                    let (dx, dy) = dir_delta(self.s.ghosts[i].dir);
                    self.s.ghosts[i].x = self.s.ghosts[i].col as f32 + 0.5 + dx as f32 * self.s.ghosts[i].move_t;
                    self.s.ghosts[i].y = self.s.ghosts[i].row as f32 + 0.5 + dy as f32 * self.s.ghosts[i].move_t;
                }
                continue;
            }

            // Interior bouncing ghosts (NORMAL, WALL_EATER) and WALL_ROAMER
            let target_spd = self.ghost_speed(kind);
            let r = ghost_radius(kind);

            // Keep velocity normalized to current level/slow speed and non-degenerate
            let cur_len = self.s.ghosts[i].vx.hypot(self.s.ghosts[i].vy);
            if cur_len > 1e-4 {
                self.s.ghosts[i].vx = self.s.ghosts[i].vx / cur_len * target_spd;
                self.s.ghosts[i].vy = self.s.ghosts[i].vy / cur_len * target_spd;
            } else {
                let (vx, vy) = self.init_interior_velocity(kind, i);
                self.s.ghosts[i].vx = vx;
                self.s.ghosts[i].vy = vy;
            }

            if kind == GHOST_WALL_ROAMER {
                let cur_cell = self.cell_at(self.s.ghosts[i].x.floor() as i32, self.s.ghosts[i].y.floor() as i32);
                if cur_cell != CELL_WALL {
                    self.try_place_wall_roamer(i);
                    continue;
                }
            }

            // Move X
            let old_x = self.s.ghosts[i].x;
            let nx = old_x + self.s.ghosts[i].vx * dt_s;
            if let Some((hc, hr, cell)) = self.interior_ghost_blocked(kind, nx, self.s.ghosts[i].y, r) {
                self.s.ghosts[i].vx = -self.s.ghosts[i].vx;
                self.s.ghosts[i].x = old_x;
                if kind == GHOST_WALL_EATER && !frightened && cell == CELL_WALL && self.s.ghosts[i].eat_cd_ms == 0 {
                    self.chew_wall_cell(hc, hr);
                    self.s.ghosts[i].eat_cd_ms = 140;
                }
            } else {
                self.s.ghosts[i].x = nx;
            }

            // Move Y
            let old_y = self.s.ghosts[i].y;
            let ny = old_y + self.s.ghosts[i].vy * dt_s;
            if let Some((hc, hr, cell)) = self.interior_ghost_blocked(kind, self.s.ghosts[i].x, ny, r) {
                self.s.ghosts[i].vy = -self.s.ghosts[i].vy;
                self.s.ghosts[i].y = old_y;
                if kind == GHOST_WALL_EATER && !frightened && cell == CELL_WALL && self.s.ghosts[i].eat_cd_ms == 0 {
                    self.chew_wall_cell(hc, hr);
                    self.s.ghosts[i].eat_cd_ms = 140;
                }
            } else {
                self.s.ghosts[i].y = ny;
            }

            // Clamp safely inside grid bounds
            self.s.ghosts[i].x = self.s.ghosts[i].x.clamp(1.0 + r * 0.5, COLS as f32 - 1.0 - r * 0.5);
            self.s.ghosts[i].y = self.s.ghosts[i].y.clamp(1.0 + r * 0.5, ROWS as f32 - 1.0 - r * 0.5);
        }

        // Elastic ghost-vs-ghost bounce between active interior ghosts (`EnemyBoomTest`)
        for i in 0..n {
            let ga = self.s.ghosts[i];
            if ga.active == 0 || ga.dormant != 0 || (ga.kind != GHOST_NORMAL && ga.kind != GHOST_WALL_EATER) {
                continue;
            }
            for j in (i + 1)..n {
                let gb = self.s.ghosts[j];
                if gb.active == 0 || gb.dormant != 0 || (gb.kind != GHOST_NORMAL && gb.kind != GHOST_WALL_EATER) {
                    continue;
                }
                let dx = gb.x - ga.x;
                let dy = gb.y - ga.y;
                let min_d = ghost_radius(ga.kind) + ghost_radius(gb.kind);
                let d2 = dx * dx + dy * dy;
                if d2 < min_d * min_d && d2 > 1e-6 {
                    let d = d2.sqrt();
                    let nx = dx / d;
                    let ny = dy / d;
                    let rvx = ga.vx - gb.vx;
                    let rvy = ga.vy - gb.vy;
                    let vn = rvx * nx + rvy * ny;
                    if vn > 0.0 {
                        self.s.ghosts[i].vx -= vn * nx;
                        self.s.ghosts[i].vy -= vn * ny;
                        self.s.ghosts[j].vx += vn * nx;
                        self.s.ghosts[j].vy += vn * ny;
                        for idx_g in [i, j] {
                            let spd = self.ghost_speed(self.s.ghosts[idx_g].kind);
                            let mut vx = self.s.ghosts[idx_g].vx;
                            let mut vy = self.s.ghosts[idx_g].vy;
                            let len = vx.hypot(vy);
                            if len <= 1e-4 {
                                let (nvx, nvy) = self.init_interior_velocity(self.s.ghosts[idx_g].kind, idx_g);
                                vx = nvx;
                                vy = nvy;
                            } else {
                                vx = vx / len * spd;
                                vy = vy / len * spd;
                            }
                            if vx.abs() < 0.25 * spd {
                                vx = if vx >= 0.0 { 0.25 * spd } else { -0.25 * spd };
                            }
                            if vy.abs() < 0.25 * spd {
                                vy = if vy >= 0.0 { 0.25 * spd } else { -0.25 * spd };
                            }
                            let nlen = vx.hypot(vy).max(1e-4);
                            self.s.ghosts[idx_g].vx = vx / nlen * spd;
                            self.s.ghosts[idx_g].vy = vy / nlen * spd;
                        }
                    }
                }
            }
        }

        // Trail & Pac-Man collision check
        let (pac_tx, pac_ty) = self.pac_vis_tile();
        let pac_r = 0.40f32;
        let pac_on_safe = self.s.trail_active == 0
            && Self::is_solid_tile(self.cell_at(self.s.pac_col, self.s.pac_row))
            && self.s.pac_moving == 0;

        for i in 0..n {
            let g = self.s.ghosts[i];
            if g.active == 0 || g.dormant != 0 {
                continue;
            }
            if g.kind == GHOST_WALL_ROAMER && g.respawn_ms > 0 {
                continue;
            }
            let r = ghost_radius(g.kind);

            // 1. Check direct ghost vs Pac-Man contact
            let (gx_tile, gy_tile) = if g.kind == GHOST_CONTOUR {
                let (dx, dy) = dir_delta(g.dir);
                (g.col as f32 + 0.5 + dx as f32 * g.move_t, g.row as f32 + 0.5 + dy as f32 * g.move_t)
            } else {
                (g.x, g.y)
            };
            let dist = (gx_tile - pac_tx).hypot(gy_tile - pac_ty);
            let touch_r = if g.kind == GHOST_CONTOUR || g.kind == GHOST_WALL_ROAMER {
                r + pac_r - 0.12
            } else if pac_on_safe {
                // Interior ghosts cannot reach Pac-Man safely parked on a wall tile
                -1.0
            } else {
                r + pac_r - 0.06
            };

            if dist < touch_r {
                if frightened {
                    return self.eat_ghost(i);
                } else {
                    let (px, py) = self.pac_screen_pos();
                    return self.kill_pacman(px, py);
                }
            }

            // 2. Interior ghost hitting active cyan TRAIL kills player (unless frightened!)
            if !frightened && (g.kind == GHOST_NORMAL || g.kind == GHOST_WALL_EATER) {
                let c0 = (g.x - r).floor() as i32;
                let c1 = (g.x + r).floor() as i32;
                let r0 = (g.y - r).floor() as i32;
                let r1 = (g.y + r).floor() as i32;
                for rr in r0..=r1 {
                    for cc in c0..=c1 {
                        if self.cell_at(cc, rr) == CELL_TRAIL && Self::circle_overlaps_cell(g.x, g.y, r, cc, rr) {
                            let (hx, hy) = cell_center(cc, rr);
                            return self.kill_pacman(hx, hy);
                        }
                    }
                }
            }
        }
        0
    }

    // ---------- Rendering ----------

    fn draw_background(s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
        // Playfield dark backing
        s.rect(GRID_X0, GRID_Y0, GRID_W, GRID_H, 2.0, C_ARENA_BG, 1.0);
        // Subtle retro grid inside playfield
        for c in 1..COLS {
            let x = GRID_X0 + c as f32 * CELL;
            s.line(x, GRID_Y0 + CELL, x, GRID_Y0 + GRID_H - CELL, 0.25, C_ARENA_GRID, 0.36);
        }
        for r in 1..ROWS {
            let y = GRID_Y0 + r as f32 * CELL;
            s.line(GRID_X0 + CELL, y, GRID_X0 + GRID_W - CELL, y, 0.25, C_ARENA_GRID, 0.36);
        }
    }

    fn draw_grid(&self, s: &mut Screen) {
        let t = self.anim_ms as f32 / 1000.0;
        let pulse = 0.5 + 0.5 * (t * 2.4).sin();

        // Draw captured walls & outer border blocks
        for r in 0..ROWS {
            for c in 0..COLS {
                let cell = self.s.grid[r * COLS + c];
                if cell != CELL_BORDER && cell != CELL_WALL {
                    continue;
                }
                let x = GRID_X0 + c as f32 * CELL;
                let y = GRID_Y0 + r as f32 * CELL;

                if cell == CELL_BORDER {
                    s.rect_grad(x, y, CELL + 0.2, CELL + 0.2, 0.0, C_BORDER_MID, C_BORDER_DARK, 1.0);
                    s.rect(x + 2.0, y + 2.0, CELL - 4.0, CELL - 4.0, 1.5, C_BORDER_HI, 0.22);
                    // Crisp inner rim facing interior
                    if r == 0 {
                        s.line(x, y + CELL - 0.8, x + CELL, y + CELL - 0.8, 0.7, C_BORDER_HI, 0.7);
                    } else if r == ROWS - 1 {
                        s.line(x, y + 0.8, x + CELL, y + 0.8, 0.7, C_BORDER_HI, 0.7);
                    }
                    if c == 0 {
                        s.line(x + CELL - 0.8, y, x + CELL - 0.8, y + CELL, 0.7, C_BORDER_HI, 0.7);
                    } else if c == COLS - 1 {
                        s.line(x + 0.8, y, x + 0.8, y + CELL, 0.7, C_BORDER_HI, 0.7);
                    }
                } else {
                    // Captured interior territory
                    let shimmer = (((c * 3 + r * 5) % 7) as f32 / 6.0) * 0.14 + pulse * 0.08;
                    let top_col = mix(C_WALL_GLOW, C_WALL_MID, 0.25 + shimmer);
                    let bot_col = mix(C_WALL_MID, C_WALL_DEEP, 0.55);
                    s.rect_grad(x, y, CELL + 0.2, CELL + 0.2, 0.0, top_col, bot_col, 0.96);
                    s.rect(x + 3.0, y + 3.0, CELL - 6.0, CELL - 6.0, 1.5, C_WALL_GLOW, 0.18 + shimmer * 0.4);

                    // Glowing cyan edge lines along boundaries facing EMPTY
                    if self.cell_at(c as i32, r as i32 - 1) == CELL_EMPTY {
                        s.line(x, y + 0.8, x + CELL, y + 0.8, 0.75, C_BORDER_HI, 0.85);
                    }
                    if self.cell_at(c as i32, r as i32 + 1) == CELL_EMPTY {
                        s.line(x, y + CELL - 0.8, x + CELL, y + CELL - 0.8, 0.75, C_BORDER_HI, 0.85);
                    }
                    if self.cell_at(c as i32 - 1, r as i32) == CELL_EMPTY {
                        s.line(x + 0.8, y, x + 0.8, y + CELL, 0.75, C_BORDER_HI, 0.85);
                    }
                    if self.cell_at(c as i32 + 1, r as i32) == CELL_EMPTY {
                        s.line(x + CELL - 0.8, y, x + CELL - 0.8, y + CELL, 0.75, C_BORDER_HI, 0.85);
                    }
                }
            }
        }

        // Draw active cyan trail tiles + connector up to Pac-Man
        let trail_glow = 0.75 + 0.25 * (t * 8.0).sin();
        for r in 1..(ROWS - 1) {
            for c in 1..(COLS - 1) {
                if self.s.grid[r * COLS + c] != CELL_TRAIL {
                    continue;
                }
                let x = GRID_X0 + c as f32 * CELL;
                let y = GRID_Y0 + r as f32 * CELL;
                s.rect(x + 2.0, y + 2.0, CELL - 4.0, CELL - 4.0, 3.0, C_TRAIL_OUTER, 0.65 * trail_glow);
                s.rect(x + 4.5, y + 4.5, CELL - 9.0, CELL - 9.0, 2.0, C_TRAIL_CORE, 0.92);
            }
        }
        if self.s.trail_active != 0 && self.s.pac_moving != 0 {
            let (ax, ay) = cell_center(self.s.pac_col, self.s.pac_row);
            let (bx, by) = self.pac_screen_pos();
            s.line(ax, ay, bx, by, 4.2, C_TRAIL_OUTER, 0.65 * trail_glow);
            s.line(ax, ay, bx, by, 2.2, C_TRAIL_CORE, 0.92);
        }
    }

    fn draw_fruit(s: &mut Screen, kind: u32, x: f32, y: f32, scale: f32) {
        match kind {
            BONUS_FAST => {
                // Twin Cherries (Speed Boost)
                s.line(
                    x - 2.6 * scale,
                    y + 1.0 * scale,
                    x + 0.4 * scale,
                    y - 4.6 * scale,
                    0.7 * scale,
                    C_LEAF_GREEN,
                    1.0,
                );
                s.line(
                    x + 2.6 * scale,
                    y + 1.4 * scale,
                    x + 0.4 * scale,
                    y - 4.6 * scale,
                    0.7 * scale,
                    C_LEAF_GREEN,
                    1.0,
                );
                s.disc(x - 2.6 * scale, y + 2.0 * scale, 2.8 * scale, C_CHERRY_RED, 1.0);
                s.disc(x + 2.6 * scale, y + 2.4 * scale, 2.8 * scale, hex(0xd01624), 1.0);
                s.disc(x - 3.4 * scale, y + 1.1 * scale, 0.85 * scale, C_WHITE, 0.85);
                s.disc(x + 1.8 * scale, y + 1.5 * scale, 0.85 * scale, C_WHITE, 0.85);
            }
            BONUS_SLOW => {
                // Peach (Slow Ghosts)
                s.disc(x - 0.6 * scale, y + 0.8 * scale, 3.8 * scale, C_PEACH, 1.0);
                s.disc(x + 1.0 * scale, y + 0.8 * scale, 3.6 * scale, hex(0xff7844), 0.85);
                s.line(
                    x + 0.2 * scale,
                    y - 2.8 * scale,
                    x + 1.0 * scale,
                    y - 5.2 * scale,
                    0.75 * scale,
                    hex(0x885522),
                    1.0,
                );
                s.ellipse(x + 2.4 * scale, y - 3.6 * scale, 1.8 * scale, 0.9 * scale, C_LEAF_GREEN, 1.0);
                s.disc(x - 1.8 * scale, y - 0.8 * scale, 1.0 * scale, C_WHITE, 0.6);
            }
            BONUS_FREEZE => {
                // Ice Crystal Apple (Freeze Ghosts)
                s.disc(x, y + 0.4 * scale, 4.4 * scale, C_ICE_ORB, 0.95);
                s.line(x - 4.5 * scale, y + 0.4 * scale, x + 4.5 * scale, y + 0.4 * scale, 0.7 * scale, C_WHITE, 0.9);
                s.line(x, y - 4.1 * scale, x, y + 4.9 * scale, 0.7 * scale, C_WHITE, 0.9);
                s.line(x - 3.0 * scale, y - 2.6 * scale, x + 3.0 * scale, y + 3.4 * scale, 0.55 * scale, C_WHITE, 0.8);
                s.line(x - 3.0 * scale, y + 3.4 * scale, x + 3.0 * scale, y - 2.6 * scale, 0.55 * scale, C_WHITE, 0.8);
            }
            _ => {
                // Strawberry (Power Pellet / Eat Ghosts)
                s.poly(
                    &[
                        (x, y + 5.0 * scale),
                        (x - 4.0 * scale, y - 0.5 * scale),
                        (x - 2.5 * scale, y - 3.2 * scale),
                        (x + 2.5 * scale, y - 3.2 * scale),
                        (x + 4.0 * scale, y - 0.5 * scale),
                    ],
                    C_CHERRY_RED,
                    1.0,
                );
                s.rect(x - 2.8 * scale, y - 4.2 * scale, 5.6 * scale, 1.8 * scale, 0.8 * scale, C_LEAF_GREEN, 1.0);
                s.disc(x - 1.3 * scale, y, 0.6 * scale, C_GOLD, 0.95);
                s.disc(x + 1.3 * scale, y + 0.6 * scale, 0.6 * scale, C_GOLD, 0.95);
                s.disc(x, y + 2.4 * scale, 0.6 * scale, C_GOLD, 0.95);
            }
        }
    }

    fn draw_fruits(&self, s: &mut Screen) {
        let t = self.anim_ms as f32 / 1000.0;
        for (idx, f) in self.s.fruits.iter().enumerate() {
            if f.active == 0 {
                continue;
            }
            // Warning blink in final 2.5 seconds
            if f.ttl_ms <= 2500 && (f.ttl_ms / 180) % 2 == 0 {
                continue;
            }
            let (cx, cy) = cell_center(f.col, f.row);
            let bob = (t * 4.5 + idx as f32).sin() * 1.4;
            let glow_col = match f.kind {
                BONUS_FAST => C_CHERRY_RED,
                BONUS_SLOW => C_PEACH,
                BONUS_FREEZE => C_ICE_ORB,
                _ => C_GOLD,
            };
            s.disc_grad(cx, cy + bob, 10.5, glow_col, C_ARENA_BG, 0.28, 0.0);
            Self::draw_fruit(s, f.kind, cx, cy + bob, 1.15);
        }
    }

    fn draw_pacman(&self, s: &mut Screen) {
        let (px, py) = self.pac_screen_pos();
        let r = 7.4;

        if self.s.dying_ms > 0 {
            let t = 1.0 - (self.s.dying_ms as f32 / DYING_DURATION_MS as f32);
            let mouth = 0.4 + (PI - 0.42) * t;
            let rad = r * (1.0 - 0.35 * t * t);
            if rad > 0.3 && mouth < PI - 0.03 {
                s.sector(px, py, rad, -FRAC_PI_2 + mouth, -FRAC_PI_2 + TAU - mouth, C_PAC_YELLOW, 1.0);
            }
            return;
        }
        if self.s.over != 0 && self.s.won == 0 {
            return;
        }

        let base_ang = match self.s.pac_face_dir {
            DIR_RIGHT => 0.0,
            DIR_DOWN => FRAC_PI_2,
            DIR_LEFT => PI,
            _ => -FRAC_PI_2,
        };
        let mouth = if self.s.pac_moving != 0 || self.s.trail_active != 0 {
            0.10 + 0.68 * (0.5 + 0.5 * self.s.mouth_phase.sin())
        } else {
            0.38
        };
        let aura_col = if self.s.fast_ms > 0 { C_CYAN } else { C_PAC_YELLOW };
        s.disc_grad(px, py, r + 4.0, aura_col, C_ARENA_BG, if self.s.fast_ms > 0 { 0.34 } else { 0.22 }, 0.0);
        s.sector(px, py, r, base_ang + mouth, base_ang + TAU - mouth, C_PAC_YELLOW, 1.0);
        let hi_ang = base_ang + PI * 0.72;
        s.disc(px + hi_ang.cos() * 2.8, py + hi_ang.sin() * 2.8, 1.6, C_PAC_HI, 0.55);
    }

    fn draw_ghost(&self, s: &mut Screen, idx: usize) {
        let g = self.s.ghosts[idx];
        if g.active == 0 || g.dormant != 0 {
            return;
        }
        let (gx, gy) = self.ghost_screen_pos(&g);
        let r = match g.kind {
            GHOST_WALL_EATER => 9.8,
            GHOST_WALL_ROAMER => 6.2,
            _ => 7.2,
        };
        let t_s = self.anim_ms as f32 / 1000.0;
        let is_fright = self.s.eater_ms > 0;
        let is_frozen = self.s.freeze_ms > 0;
        let flash_white = is_fright && self.s.eater_ms <= 2200 && ((self.s.eater_ms / 180) % 2 == 0);

        let body_col = if is_fright {
            if flash_white {
                C_FRIGHT_FLASH
            } else {
                C_FRIGHT_BLUE
            }
        } else if is_frozen {
            C_FREEZE_ICE
        } else {
            match g.kind {
                GHOST_NORMAL => {
                    if idx % 2 == 0 {
                        C_GHOST_RED
                    } else {
                        C_GHOST_PINK
                    }
                }
                GHOST_WALL_EATER => C_GHOST_EATER,
                GHOST_CONTOUR => C_GHOST_CONTOUR,
                _ => C_GHOST_REAR,
            }
        };

        // Soft glow
        s.disc_grad(gx, gy, r + 3.5, body_col, C_ARENA_BG, 0.22, 0.0);

        // Ghost dome & wavy skirt
        s.sector(gx, gy - r * 0.12, r, PI, TAU, body_col, 1.0);
        s.rect(gx - r, gy - r * 0.14, 2.0 * r, r * 0.85, 0.0, body_col, 1.0);
        let wave = if is_frozen { 0.0 } else { (t_s * 14.0 + idx as f32 * 1.3).sin() * (r * 0.12) };
        for k in -1..=1 {
            let sx = gx + k as f32 * (r * 0.65);
            let sy = gy + r * 0.68 + if k % 2 == 0 { wave } else { -wave };
            s.disc(sx, sy, r * 0.34, body_col, 1.0);
        }

        // Wall-eater distinctive fierce horns
        if !is_fright && g.kind == GHOST_WALL_EATER {
            s.tri(
                (gx - r * 0.72, gy - r * 0.6),
                (gx - r * 0.95, gy - r * 1.25),
                (gx - r * 0.30, gy - r * 0.95),
                C_GOLD,
                0.95,
            );
            s.tri(
                (gx + r * 0.72, gy - r * 0.6),
                (gx + r * 0.95, gy - r * 1.25),
                (gx + r * 0.30, gy - r * 0.95),
                C_GOLD,
                0.95,
            );
        }

        // Contour ghost electric ring
        if !is_fright && g.kind == GHOST_CONTOUR {
            s.ring(gx, gy, r + 1.4, 0.7, C_CYAN, 0.55);
        }

        // Rim highlight
        s.disc(gx - r * 0.28, gy - r * 0.45, r * 0.22, C_WHITE, if flash_white { 0.32 } else { 0.25 });

        if is_fright {
            let face_col = if flash_white { C_RED } else { C_EYE_WHITE };
            s.disc(gx - r * 0.35, gy - r * 0.18, r * 0.2, face_col, 0.96);
            s.disc(gx + r * 0.35, gy - r * 0.18, r * 0.2, face_col, 0.96);
            let pts = [
                (gx - r * 0.58, gy + r * 0.28),
                (gx - r * 0.34, gy + r * 0.14),
                (gx - r * 0.12, gy + r * 0.28),
                (gx + r * 0.12, gy + r * 0.14),
                (gx + r * 0.34, gy + r * 0.28),
                (gx + r * 0.58, gy + r * 0.14),
            ];
            s.polyline(&pts, false, 0.55, face_col, 0.95);
        } else {
            let (lx, ly) = if g.kind == GHOST_CONTOUR {
                let (dx, dy) = dir_delta(g.dir);
                (dx as f32 * 0.9, dy as f32 * 0.9)
            } else {
                let l = g.vx.hypot(g.vy).max(1e-4);
                (g.vx / l * 0.9, g.vy / l * 0.9)
            };
            for side in [-r * 0.36, r * 0.36] {
                let ex = gx + side + lx * 0.55;
                let ey = gy - r * 0.18 + ly * 0.55;
                s.ellipse(ex, ey, r * 0.30, r * 0.36, C_EYE_WHITE, 1.0);
                s.disc(ex + lx * (r * 0.16), ey + ly * (r * 0.16), r * 0.17, C_PUPIL, 1.0);
            }
        }

        if is_frozen {
            s.ring(gx, gy, r + 1.8, 0.85, C_WHITE, 0.72);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar (y = 2..25, above GRID_Y0 = 28)
        s.rect(4.0, 2.0, 506.0, 23.0, 6.0, C_HUD_BG, 0.88);
        s.rect_outline(4.0, 2.0, 506.0, 23.0, 6.0, 0.85, C_HUD_LINE, 0.85);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Level pill
        let lv_str = format!("LV {}/{}", self.s.level + 1, NUM_LEVELS);
        s.rect(9.0, 5.0, 56.0, 17.0, 4.0, C_GOLD, 0.18);
        s.rect_outline(9.0, 5.0, 56.0, 17.0, 4.0, 0.7, C_GOLD, 0.75);
        s.text_c(&lv_str, 37.0, 13.5, 9.6, C_GOLD, 1.0);

        // Area% + progress bar toward 80%
        let pct = self.area_pct();
        let area_str = format!("AREA {}% / {}%", pct, TARGET_PCT);
        s.text(&area_str, 73.0, 11.0, 9.4, C_CYAN, 1.0);
        let bar_x = 73.0;
        let bar_y = 18.5;
        let bar_w = 104.0;
        s.rect(bar_x, bar_y, bar_w, 4.0, 2.0, C_ARENA_GRID, 1.0);
        let fill_frac = (pct as f32 / TARGET_PCT as f32).clamp(0.0, 1.0);
        if fill_frac > 0.0 {
            let fill_col = if pct >= TARGET_PCT { C_GREEN } else { C_CYAN };
            s.rect(bar_x, bar_y, (bar_w * fill_frac).max(3.0), 4.0, 2.0, fill_col, 1.0);
        }

        // Score
        let score_str = format!("SCORE {}", self.s.score);
        s.text(&score_str, 188.0, 13.5, 10.2, C_WHITE, 1.0);

        // Active power-up bar (if any buff active)
        let active_buff = if self.s.eater_ms > 0 {
            Some(("EAT!", self.s.eater_ms, C_GOLD))
        } else if self.s.freeze_ms > 0 {
            Some(("ICE", self.s.freeze_ms, C_ICE_ORB))
        } else if self.s.fast_ms > 0 {
            Some(("FAST", self.s.fast_ms, C_CHERRY_RED))
        } else if self.s.slow_ms > 0 {
            Some(("SLOW", self.s.slow_ms, C_PEACH))
        } else {
            None
        };
        if let Some((lbl, rem_ms, bcol)) = active_buff {
            let bx = 294.0;
            s.rect(bx, 5.0, 88.0, 17.0, 4.0, bcol, 0.2);
            s.rect_outline(bx, 5.0, 88.0, 17.0, 4.0, 0.7, bcol, 0.85);
            s.text(lbl, bx + 5.0, 12.0, 8.2, bcol, 1.0);
            let frac = (rem_ms as f32 / BONUS_DURATION_MS as f32).clamp(0.0, 1.0);
            s.rect(bx + 36.0, 11.0, 46.0, 5.0, 2.0, C_ARENA_BG, 0.9);
            s.rect(bx + 36.0, 11.0, (46.0 * frac).max(2.0), 5.0, 2.0, bcol, 1.0);
        } else {
            let best_str = format!("BEST {}", self.best());
            s.text(&best_str, 296.0, 13.5, 9.2, C_MUTED, 0.95);
        }

        // Lives icons
        let lives_shown = self.s.lives.min(MAX_LIVES);
        for i in 0..lives_shown {
            let lx = 496.0 - i as f32 * 16.0;
            s.sector(lx, 13.5, 5.2, 0.42, TAU - 0.42, C_PAC_YELLOW, 1.0);
        }

        // Level clear / Game Over overlays
        if self.s.level_clear_ms > 0 && self.s.over == 0 {
            s.rect(145.0, 158.0, 260.0, 62.0, 10.0, C_HUD_BG, 0.9);
            s.rect_outline(145.0, 158.0, 260.0, 62.0, 10.0, 1.3, C_GOLD, 0.95);
            let t1 = format!("LEVEL {} CLEARED!", self.s.level + 1);
            let t2 = format!("AREA {}%  ·  NEXT LEVEL READY", pct);
            s.text_c(&t1, STAGE_W * 0.5, 179.0, 14.0, C_GOLD, 1.0);
            s.text_c(&t2, STAGE_W * 0.5, 202.0, 10.0, C_CYAN, 0.96);
        } else if self.s.over != 0 {
            let border = if self.s.won != 0 { C_GOLD } else { C_RED };
            s.rect(140.0, 156.0, 270.0, 66.0, 10.0, C_HUD_BG, 0.92);
            s.rect_outline(140.0, 156.0, 270.0, 66.0, 10.0, 1.4, border, 0.95);
            let title = if self.s.won != 0 { "ALL 8 LEVELS CLEARED!" } else { "GAME OVER" };
            let sub = format!("SCORE {}  ·  PRESS R TO RETRY", self.s.score);
            s.text_c(title, STAGE_W * 0.5, 178.0, 14.5, border, 1.0);
            s.text_c(&sub, STAGE_W * 0.5, 203.0, 10.0, C_WHITE, 0.96);
        }

        // Landscape wide side panels
        if vx0 < -60.0 {
            let pw = (-vx0 - 10.0).min(120.0);
            let px = vx0 + 8.0;
            if pw >= 76.0 {
                s.rect(px, 44.0, pw, 172.0, 8.0, C_HUD_BG, 0.85);
                s.rect_outline(px, 44.0, pw, 172.0, 8.0, 0.9, C_HUD_LINE, 0.8);
                s.text_c("GHOSTS", px + pw * 0.5, 58.0, 9.5, C_GOLD, 1.0);
                let items = [
                    ("BOUNCE", C_GHOST_RED),
                    ("EAT WALL", C_GHOST_EATER),
                    ("CRAWLER", C_GHOST_CONTOUR),
                    ("WALL-BUG", C_GHOST_REAR),
                ];
                for (i, (nm, col)) in items.iter().enumerate() {
                    let ry = 84.0 + i as f32 * 32.0;
                    s.disc(px + 18.0, ry, 5.2, *col, 1.0);
                    s.disc(px + 16.4, ry - 1.0, 1.1, C_WHITE, 1.0);
                    s.disc(px + 19.6, ry - 1.0, 1.1, C_WHITE, 1.0);
                    s.text(nm, px + 30.0, ry, 8.2, *col, 0.96);
                }
            }
        }
        if vx1 > STAGE_W + 60.0 {
            let pw = (vx1 - STAGE_W - 10.0).min(120.0);
            let px = STAGE_W + 6.0;
            if pw >= 76.0 {
                s.rect(px, 44.0, pw, 188.0, 8.0, C_HUD_BG, 0.85);
                s.rect_outline(px, 44.0, pw, 188.0, 8.0, 0.9, C_HUD_LINE, 0.8);
                s.text_c("FRUITS", px + pw * 0.5, 58.0, 9.5, C_CYAN, 1.0);
                let fruits = [
                    (BONUS_FAST, "SPEED", C_CHERRY_RED),
                    (BONUS_SLOW, "SLOW", C_PEACH),
                    (BONUS_FREEZE, "FREEZE", C_ICE_ORB),
                    (BONUS_EATER, "EAT!", C_GOLD),
                ];
                for (i, (k, nm, col)) in fruits.iter().enumerate() {
                    let ry = 84.0 + i as f32 * 30.0;
                    Self::draw_fruit(s, *k, px + 18.0, ry, 0.95);
                    s.text(nm, px + 32.0, ry, 8.4, *col, 0.96);
                }
                let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
                s.text(&time_str, px + 10.0, 212.0, 8.6, C_WHITE, 0.92);
            }
        }

        // Portrait marquee & tactile D-pad below arena
        if vy0 < -40.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.2, C_BORDER_MID, 0.55);
            s.text_c("PAC-XON ARCADE", STAGE_W * 0.5, -24.0, 16.0, C_PAC_YELLOW, 0.96);
            let sub = format!("BEST {}  ·  TIME {}", self.best(), wg::clock(self.s.elapsed_ms));
            s.text_c(&sub, STAGE_W * 0.5, -52.0, 10.5, C_CYAN, 0.92);
        }
        if vy1 > STAGE_H + 56.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.2, C_BORDER_MID, 0.55);
            let dcx = STAGE_W * 0.5;
            let dcy = STAGE_H + 92.0;
            let btns = [
                (dcx, dcy - 38.0, "U", DIR_UP),
                (dcx + 52.0, dcy, "R", DIR_RIGHT),
                (dcx, dcy + 38.0, "D", DIR_DOWN),
                (dcx - 52.0, dcy, "L", DIR_LEFT),
            ];
            for (bx, by, lbl, d) in btns {
                let active = self.s.swipe_dir == d || self.s.pac_dir == d;
                let fill = if active { C_BORDER_MID } else { C_HUD_BG };
                s.rect(bx - 22.0, by - 16.0, 44.0, 32.0, 8.0, fill, 0.9);
                s.rect_outline(bx - 22.0, by - 16.0, 44.0, 32.0, 8.0, 1.0, C_BORDER_HI, 0.8);
                s.text_c(lbl, bx, by, 12.0, C_WHITE, 0.96);
            }
            s.text_c("SWIPE OR TAP PAD TO STEER", dcx, STAGE_H + 24.0, 10.5, C_MUTED, 0.95);
        }
    }
}

impl Game for PacXon {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = PacXon {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_ms: 0,
            hover_icon: None,
            flood_buf: [0; GRID_LEN],
            bfs_buf: [-1; GRID_LEN],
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
            ..Save::default()
        };
        self.setup_level(start_lvl);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_ms = 0;
        self.hover_icon = None;
        self.popups.push("CLAIM 80%!", STAGE_W * 0.5, GRID_Y0 + GRID_H * 0.35, 13.0, C_GOLD, 950);
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let dt_ms = input.dt;
        self.anim_ms = self.anim_ms.wrapping_add(dt_ms);
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        // Level-clear transition pause
        if self.s.level_clear_ms > 0 {
            let skip = self.s.level_clear_ms <= LEVEL_CLEAR_MS - 300 && (input.pressed & (wg::A | wg::DIRS) != 0);
            self.s.level_clear_ms = if skip { 0 } else { (self.s.level_clear_ms - dt_ms).max(0) };
            if self.s.level_clear_ms == 0 {
                let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                if self.s.lives < MAX_LIVES {
                    self.s.lives += 1;
                }
                self.setup_level(next_lvl);
                let msg = format!("LEVEL {}", next_lvl + 1);
                self.popups.push(&msg, STAGE_W * 0.5, GRID_Y0 + GRID_H * 0.35, 14.0, C_GOLD, 900);
            }
            return 0;
        }

        // Death animation pause
        if self.s.dying_ms > 0 {
            self.s.dying_ms = (self.s.dying_ms - dt_ms).max(0);
            if self.s.dying_ms == 0 {
                if self.s.lives == 0 {
                    self.s.over = 1;
                    self.s.won = 0;
                    self.s.best = self.s.best.max(self.s.score);
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return wg::EV_GAMEOVER | wg::EV_LOSE;
                    }
                    return 0;
                }
                self.reset_pacman_pos();
                // Push contour & interior ghosts clear of respawn tile
                for i in 0..self.s.ghost_count as usize {
                    if self.s.ghosts[i].kind == GHOST_CONTOUR {
                        self.place_contour_ghost(i);
                    } else if self.s.ghosts[i].kind == GHOST_NORMAL || self.s.ghosts[i].kind == GHOST_WALL_EATER {
                        let d = (self.s.ghosts[i].x - (self.s.pac_col as f32 + 0.5))
                            .hypot(self.s.ghosts[i].y - (self.s.pac_row as f32 + 0.5));
                        if d < 5.0 {
                            self.place_interior_ghost(i);
                        }
                    }
                }
                self.popups.push("READY!", STAGE_W * 0.5, GRID_Y0 + GRID_H * 0.35, 12.5, C_GOLD, 800);
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        // Tick power-up timers
        self.s.fast_ms = (self.s.fast_ms - dt_ms).max(0);
        self.s.slow_ms = (self.s.slow_ms - dt_ms).max(0);
        self.s.freeze_ms = (self.s.freeze_ms - dt_ms).max(0);
        self.s.eater_ms = (self.s.eater_ms - dt_ms).max(0);

        // Tick active fruits and periodic fruit spawn
        for f in &mut self.s.fruits {
            if f.active != 0 {
                f.ttl_ms -= dt_ms;
                if f.ttl_ms <= 0 {
                    f.active = 0;
                }
            }
        }
        self.s.fruit_spawn_ms -= dt_ms;
        if self.s.fruit_spawn_ms <= 0 {
            self.s.fruit_spawn_ms = FRUIT_PERIOD_MS;
            if self.s.fruits.iter().filter(|f| f.active != 0).count() < 2 {
                self.try_spawn_fruit();
            }
        }

        // Substep cleanly (<= 8 ms per step) so movement & collisions never tunnel
        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_ms = dt_ms / substeps;
        let rem_ms = dt_ms % substeps;
        let mut ev = 0u32;

        for step_i in 0..substeps {
            let cur_ms = sub_ms + if step_i < rem_ms { 1 } else { 0 };
            let cur_s = cur_ms as f32 / 1000.0;
            ev |= self.step_pacman(cur_s, input);
            if self.s.dying_ms > 0 || self.s.level_clear_ms > 0 || self.s.over != 0 {
                break;
            }
            ev |= self.step_ghosts(cur_ms, cur_s);
            if self.s.dying_ms > 0 || self.s.level_clear_ms > 0 || self.s.over != 0 {
                break;
            }
        }

        ev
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
                if self.s.level_clear_ms > 0 && self.s.level_clear_ms <= LEVEL_CLEAR_MS - 300 {
                    self.s.level_clear_ms = 0;
                    let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                    if self.s.lives < MAX_LIVES {
                        self.s.lives += 1;
                    }
                    self.setup_level(next_lvl);
                    return wg::EV_BLIP;
                }
                // Portrait tactile D-pad check below stage
                if p.y > STAGE_H + 10.0 {
                    let dcx = STAGE_W * 0.5;
                    let dcy = STAGE_H + 92.0;
                    let dx = p.x - dcx;
                    let dy = p.y - dcy;
                    self.s.swipe_dir = if dx.abs() >= dy.abs() {
                        if dx >= 0.0 {
                            DIR_RIGHT
                        } else {
                            DIR_LEFT
                        }
                    } else if dy >= 0.0 {
                        DIR_DOWN
                    } else {
                        DIR_UP
                    };
                    return 0;
                }
                self.s.ptr_active = 1;
                self.s.ptr_anchor_x = p.x;
                self.s.ptr_anchor_y = p.y;
                self.s.ptr_dragged = 0;
            }
        }

        // Swipe steering while dragging
        if self.s.ptr_active != 0 && (p.held & wg::M_LEFT) != 0 && p.inside {
            let dx = p.x - self.s.ptr_anchor_x;
            let dy = p.y - self.s.ptr_anchor_y;
            if dx.hypot(dy) >= 10.0 {
                self.s.swipe_dir = if dx.abs() >= dy.abs() {
                    if dx >= 0.0 {
                        DIR_RIGHT
                    } else {
                        DIR_LEFT
                    }
                } else if dy >= 0.0 {
                    DIR_DOWN
                } else {
                    DIR_UP
                };
                self.s.ptr_anchor_x = p.x;
                self.s.ptr_anchor_y = p.y;
                self.s.ptr_dragged = 1;
            }
        }

        // Tap-to-steer relative to Pac-Man when released without dragging
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            if self.s.ptr_active != 0
                && self.s.ptr_dragged == 0
                && self.s.over == 0
                && p.inside
                && p.y >= GRID_Y0
                && p.y <= STAGE_H
            {
                let (pac_sx, pac_sy) = self.pac_screen_pos();
                let dx = p.x - pac_sx;
                let dy = p.y - pac_sy;
                if dx.hypot(dy) >= 5.0 {
                    self.s.swipe_dir = if dx.abs() >= dy.abs() {
                        if dx >= 0.0 {
                            DIR_RIGHT
                        } else {
                            DIR_LEFT
                        }
                    } else if dy >= 0.0 {
                        DIR_DOWN
                    } else {
                        DIR_UP
                    };
                }
            }
            self.s.ptr_active = 0;
            self.s.ptr_dragged = 0;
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
        s.background(bg_key, Self::draw_background);

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_grid(s);
            self.draw_fruits(s);
            self.draw_pacman(s);
            for i in 0..self.s.ghost_count as usize {
                self.draw_ghost(s, i);
            }
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.fx.busy() || self.popups.busy() || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        h = hash(h, &[hov]);
        h = hash(h, &self.anim_ms.to_le_bytes());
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
            0 => self.area_pct() as i32,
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
        if self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.lives > 99
            || self.s.elapsed_ms < 0
            || self.s.level_clear_ms < 0
            || self.s.level_clear_ms > 5000
            || self.s.dying_ms < 0
            || self.s.dying_ms > 5000
            || self.s.fruit_spawn_ms < 0
            || self.s.fruit_spawn_ms > 30000
            || self.s.fast_ms < 0
            || self.s.fast_ms > 20000
            || self.s.slow_ms < 0
            || self.s.slow_ms > 20000
            || self.s.freeze_ms < 0
            || self.s.freeze_ms > 20000
            || self.s.eater_ms < 0
            || self.s.eater_ms > 20000
            || self.s.captured_count > INTERIOR_CELLS as u32
            || self.s.ghost_count > MAX_GHOSTS as u32
        {
            return false;
        }
        if !(0..COLS as i32).contains(&self.s.pac_col)
            || !(0..ROWS as i32).contains(&self.s.pac_row)
            || self.s.pac_dir > 4
            || self.s.pac_next_dir > 4
            || self.s.pac_face_dir > 3
            || self.s.swipe_dir > 4
            || self.s.pac_moving > 1
            || self.s.trail_active > 1
        {
            return false;
        }
        let scalars = [self.s.pac_move_t, self.s.mouth_phase, self.s.ptr_anchor_x, self.s.ptr_anchor_y];
        if scalars.iter().any(|v| !v.is_finite()) || !(0.0..=1.0).contains(&self.s.pac_move_t) {
            return false;
        }
        for r in 0..ROWS {
            for c in 0..COLS {
                let b = self.s.grid[r * COLS + c];
                if b > CELL_TRAIL {
                    return false;
                }
                if (c == 0 || c == COLS - 1 || r == 0 || r == ROWS - 1) && b != CELL_BORDER {
                    return false;
                }
            }
        }
        for g in &self.s.ghosts[..self.s.ghost_count as usize] {
            if g.kind > GHOST_WALL_ROAMER
                || g.active > 1
                || g.dormant > 1
                || g.dir > 3
                || (g.cw != -1 && g.cw != 1)
                || g.eat_cd_ms < 0
                || g.respawn_ms < 0
            {
                return false;
            }
            let gf = [g.x, g.y, g.vx, g.vy, g.move_t];
            if gf.iter().any(|v| !v.is_finite())
                || !(0.0..=COLS as f32).contains(&g.x)
                || !(0.0..=ROWS as f32).contains(&g.y)
                || !(0.0..=1.0).contains(&g.move_t)
                || !(0..COLS as i32).contains(&g.col)
                || !(0..ROWS as i32).contains(&g.row)
            {
                return false;
            }
        }
        for f in &self.s.fruits {
            if f.active > 1 || f.kind > BONUS_EATER || f.ttl_ms < 0 {
                return false;
            }
            if f.active != 0 && (!(1..COLS as i32 - 1).contains(&f.col) || !(1..ROWS as i32 - 1).contains(&f.row)) {
                return false;
            }
        }
        self.recompute_captured();
        self.s.ptr_active = 0;
        self.s.ptr_dragged = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(PacXon);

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
    fn init_and_eight_level_picker() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 8), 0); // out of range leaves current
        for lvl in 0..NUM_LEVELS {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(10 + lvl as u32);
            wg_resize(800, 600);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_stat(0), 0); // Area% = 0
            assert_eq!(wg_stat(1), INITIAL_LIVES as i32); // Lives = 3
            assert_eq!(wg_stat(2), 0); // Time = 0
            assert_eq!(wg_stat(3), -1);

            let rt = WG_GAME.get();
            let (e1, e2, e3, e4, _) = LEVEL_DEFS[lvl as usize];
            assert_eq!(rt.game.s.ghost_count, (e1 + e2 + e3 + e4) as u32);
        }
        assert_eq!(wg_option(0, 0), 0);
    }

    #[test]
    fn trail_drawing_and_flood_region_capture() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(42);
        wg_resize(800, 600);

        // Pin both bouncing ghosts on the left side (cols 5..6, rows 10..12) and freeze them
        // so cutting down col 17 captures the entire right side via flood_region!
        {
            let rt = WG_GAME.get();
            rt.game.s.ghosts[0].x = 5.5;
            rt.game.s.ghosts[0].y = 10.5;
            rt.game.s.ghosts[1].x = 7.5;
            rt.game.s.ghosts[1].y = 12.5;
            rt.game.s.freeze_ms = 6000;
        }

        // Step Down into open arena -> should lay CELL_TRAIL
        for _ in 0..10 {
            wg_frame(wg::DOWN as i32, 16);
        }
        {
            let rt = WG_GAME.get();
            assert_eq!(rt.game.s.trail_active, 1);
            assert!(rt.game.s.grid.contains(&CELL_TRAIL), "expected cyan trail tiles");
        }

        // Continue down until Pac-Man hits bottom border (row 22) and closes region
        let mut saw_capture = false;
        for _ in 0..180 {
            wg_frame(wg::DOWN as i32, 16);
            if wg_stat(0) > 0 {
                saw_capture = true;
                break;
            }
        }
        assert!(saw_capture, "returning to bottom border must solidify trail and flood capture");
        assert!(wg_stat(0) >= 40, "expected >= 40% area captured, got {}%", wg_stat(0));
        assert!(wg_score() > 0);
    }

    #[test]
    fn ghost_collision_losing_lives_and_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        let mut gameover_count = 0;
        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;

        for life_step in 0..3 {
            // Move Pac-Man into open space to expose trail
            for _ in 0..8 {
                wg_frame(wg::DOWN as i32, 16);
            }
            // Place ghost right onto Pac-Man's trail tile
            {
                let rt = WG_GAME.get();
                let pc = rt.game.s.pac_col as f32 + 0.5;
                let pr = rt.game.s.pac_row as f32 + 0.5;
                rt.game.s.ghosts[0].x = pc;
                rt.game.s.ghosts[0].y = pr;
            }
            let ev = wg_frame(0, 16);
            assert_ne!(ev & wg::EV_LOSE as i32, 0, "collision {} must emit EV_LOSE", life_step);
            assert_eq!(wg_stat(1), (INITIAL_LIVES - 1 - life_step) as i32);

            // Step through dying animation (~420 ms)
            for _ in 0..35 {
                let ev2 = wg_frame(0, 16);
                if (ev2 & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev2, expected_over);
                    gameover_count += 1;
                }
            }
        }

        assert_eq!(gameover_count, 1, "EV_GAMEOVER | EV_LOSE must emit exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(1), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::RIGHT as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_restore_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 2);
        wg_init(99);
        wg_resize(800, 600);

        for _ in 0..20 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        wg_frame(wg::DOWN as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "Save struct size {sz} must be < 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_time = wg_stat(2);
        let saved_col = WG_GAME.get().game.s.pac_col;
        let saved_row = WG_GAME.get().game.s.pac_row;
        assert!(saved_time > 0);

        for _ in 0..30 {
            wg_frame(wg::LEFT as i32, 16);
        }
        assert!(wg_stat(2) != saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(WG_GAME.get().game.s.pac_col, saved_col);
        assert_eq!(WG_GAME.get().game.s.pac_row, saved_row);
        assert_eq!(wg_option(0, -1), 2);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 4); // Level 5 has bouncing + contour + wall-eater
        wg_init(123);

        // Spawn fruits so palette richness includes fruit icons too
        {
            let rt = WG_GAME.get();
            for k in 0..4 {
                rt.game.s.fruits[k] =
                    Fruit { kind: k as u32, active: 1, col: 6 + k as i32 * 4, row: 8, ttl_ms: FRUIT_TTL_MS };
            }
        }

        wg_resize(800, 600);
        wg_frame(wg::DOWN as i32, 16);
        for _ in 0..16 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 14, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 14, "portrait had only {port_colors} colors");
    }

    #[test]
    fn powerups_wall_eater_contour_swipe_restart_and_level8_win() {
        let _g = lock_wg();
        wg_option(0, 3); // Level 4 has wall-eating ghost (great)
        wg_init(55);
        wg_resize(800, 600);

        // 1. Test wall-eating ghost chews 1 tile of player-built wall on bounce
        {
            let rt = WG_GAME.get();
            rt.game.s.grid[10 * COLS + 15] = CELL_WALL;
            rt.game.s.captured_count = 1;
            let we_idx = (0..rt.game.s.ghost_count as usize)
                .find(|&i| rt.game.s.ghosts[i].kind == GHOST_WALL_EATER)
                .expect("Level 4 must have a wall-eating ghost");
            rt.game.s.ghosts[we_idx].x = 14.3;
            rt.game.s.ghosts[we_idx].y = 10.5;
            rt.game.s.ghosts[we_idx].vx = 6.0;
            rt.game.s.ghosts[we_idx].vy = 0.2;
            rt.game.s.ghosts[we_idx].eat_cd_ms = 0;
        }
        for _ in 0..8 {
            wg_frame(0, 16);
        }
        assert_eq!(
            WG_GAME.get().game.s.grid[10 * COLS + 15],
            CELL_EMPTY,
            "wall-eating ghost should chew out CELL_WALL"
        );

        // 2. Test border-crawling contour ghost patrols along wall edge on Level 2
        wg_option(0, 1);
        wg_init(61);
        let (c_idx, c0_col, c0_row) = {
            let rt = WG_GAME.get();
            let idx = (0..rt.game.s.ghost_count as usize)
                .find(|&i| rt.game.s.ghosts[i].kind == GHOST_CONTOUR)
                .expect("Level 2 must have a contour ghost");
            (idx, rt.game.s.ghosts[idx].col, rt.game.s.ghosts[idx].row)
        };
        for _ in 0..45 {
            wg_frame(0, 16);
        }
        {
            let rt = WG_GAME.get();
            let cg = rt.game.s.ghosts[c_idx];
            assert!(cg.col != c0_col || cg.row != c0_row, "contour ghost must patrol along border");
            assert!(PacXon::is_solid_tile(rt.game.cell_at(cg.col, cg.row)));
            assert!(rt.game.is_8adj_to_empty(cg.col, cg.row));
        }

        // 3. Test Strawberry power pellet makes ghosts edible & Cherry speeds up Pac-Man
        {
            let rt = WG_GAME.get();
            rt.game.s.fruits[0] =
                Fruit { kind: BONUS_EATER, active: 1, col: PAC_SPAWN_COL, row: 1, ttl_ms: FRUIT_TTL_MS };
        }
        for _ in 0..10 {
            wg_frame(wg::DOWN as i32, 16);
        }
        assert!(WG_GAME.get().game.s.eater_ms > 0, "collecting strawberry should activate ghost-eater");

        // 4. Test R key restart and pointer Restart icon button
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);

        // Trigger score and click Restart icon at top-right (plan ~531, 14 -> ~772, 29 on 800x600)
        {
            let rt = WG_GAME.get();
            rt.game.add_score(120);
        }
        assert!(wg_score() >= 120);
        wg_mouse(772, 29, 1);
        let rst_ev = wg_frame(0, 16);
        wg_mouse(772, 29, 0);
        assert_ne!(rst_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);

        // 5. Test Level 1 clear emits EV_LEVEL and advances reached/cleared
        wg_option(0, 0);
        wg_init(33);
        {
            let rt = WG_GAME.get();
            for i in 0..rt.game.s.ghost_count as usize {
                rt.game.s.ghosts[i].x = 2.5;
                rt.game.s.ghosts[i].y = 11.5;
            }
            rt.game.s.freeze_ms = 6000;
            for r in 1..(ROWS - 1) {
                for c in 8..(COLS - 1) {
                    rt.game.s.grid[r * COLS + c] = CELL_WALL;
                }
            }
            rt.game.recompute_captured();
            rt.game.s.pac_col = 7;
            rt.game.s.pac_row = 0;
        }
        let mut lvl1_ev = 0;
        for _ in 0..220 {
            let ev = wg_frame(wg::DOWN as i32, 16);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                lvl1_ev = ev;
                break;
            }
        }
        assert_eq!(lvl1_ev, wg::EV_LEVEL as i32);
        assert_eq!(wg_cleared(), 0);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_over(), 0);

        // 6. Test Level 8 win via swipe emits EV_LEVEL | EV_WIN | EV_GAMEOVER
        wg_option(0, 7);
        wg_init(88);
        {
            let rt = WG_GAME.get();
            // Keep all interior ghosts on left side & freeze ghosts during scripted cut
            for i in 0..rt.game.s.ghost_count as usize {
                if rt.game.s.ghosts[i].kind == GHOST_NORMAL {
                    rt.game.s.ghosts[i].x = 2.5;
                    rt.game.s.ghosts[i].y = 11.5;
                }
            }
            rt.game.s.freeze_ms = 6000;
            // Pre-fill 78% on right so one cut crosses 80%
            for r in 1..(ROWS - 1) {
                for c in 8..(COLS - 1) {
                    rt.game.s.grid[r * COLS + c] = CELL_WALL;
                }
            }
            rt.game.recompute_captured();
            rt.game.s.pac_col = 7;
            rt.game.s.pac_row = 0;
        }
        // Swipe down along col 7 to close remaining slice past 80%
        wg_mouse(120, 20, 1);
        wg_mouse(120, 100, 1);
        wg_mouse(120, 100, 0);
        let mut win_ev = 0;
        for _ in 0..220 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_WIN as i32) != 0 {
                win_ev = ev;
                break;
            }
        }
        assert_eq!(win_ev, (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_cleared(), 7);
        assert_eq!(wg_reached(), 7);
    }
}
