//! Pac-Man (Flash) — native `wasmgame-wg` port decoded from `pacman.swf`
//! (`flash/decoded/pac-maze/meta.json`, stage `360x420` @ 21 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: `stage_width = 360.0`, `stage_height = 420.0`, `fps = 21.0`,
//!   `bg_color = "#000000"`, `frame_labels = ["Restart", "Loop", "Over"]`.
//! - `scripts/scripts/frame_4/DoAction.as`:
//!   - 28x31 maze layout `m` (`868` tiles: `240` small dots `.`, `4` corner
//!     energizers `O`, horizontal wrap tunnel `L`/`R` on row `14`, ghost house
//!     at cols `10..=17`, rows `12..=16`).
//!   - `OFFX = 18`, `OFFY = 18`, `12` px per tile (`336x372` playfield centered
//!     horizontally at `x = 12..348`).
//!   - `lives = 3`, `pacX = 14`, `pacY = 23`, `pacDir = 3` (Left), `pacStep = 4`.
//!   - 4 ghosts (`Ghost[1..4]`): Blinky (`0xDD0000` at `(13,11)`), Pinky
//!     (`0xFF9999` at `(13,14)`), Inky (`0x66FFFF` at `(11,14)`), Clyde
//!     (`0xFF9900` at `(15,14)`), `ghPause = 40`, `ghBVal = 162` (~7.7s blue).
//! - `scripts/scripts/frame_4/PlaceObject2_25_Empty_26/CLIPACTIONRECORD onClipEvent(keyDown).as`:
//!   directional codes `38` (Up=0), `39` (Right=1), `40` (Down=2), `37` (Left=3).
//! - `scripts/scripts/frame_5/DoAction.as`:
//!   `level++`, `ghPause` decreases by `4` (min `4`), `ghBVal` decreases by `10`,
//!   `fruitNum` advances up to `14`.
//! - `scripts/scripts/frame_6/DoAction.as`:
//!   - Instant 180-deg reversal (`Math.abs(pacDir - nextPacDir) / 2 == 1`) and
//!     buffered 90-deg corner turns (`nextPacDir` executed at tile centers).
//!   - `pillEat == 244` advances level; dots award `10` pts, energizers award
//!     `50` pts (`10 + 40`); frightened ghost combo `ghKill *= 2` (`200 -> 400
//!     -> 800 -> 1600`); frightened warning flash in final `50` frames (`ghBlue
//!     <= 50`, toggling white `#FFFFFF` / blue `#0033FF` every `5` frames);
//!     extra life at `10,000` pts (`lives < 5`); tunnel wrap on row `14`.
//! - `scripts/scripts/DefineSprite_68/frame_1..15/DoAction.as`:
//!   Bonus fruit duration `fCount = 200` frames (~9.5s) and level values
//!   `[100, 300, 500, 500, 700, 700, 1000, 1000, 2000, 2000, 3000, 3000, 5000]`.
//! - `scripts/scripts/DefineSprite_47/frame_2/DoAction.as`:
//!   Ghost names `"BLINKY"`, `"PINKY"`, `"INKY"`, `"CLYDE"`.

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::grid::{bfs_flow, flow_step};
use wg::{bytes_of, hash, hex, Game, Input, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x5041_0001;
const FLASH_FPS: f32 = 21.0;

const STAGE_W: f32 = 360.0;
const STAGE_H: f32 = 420.0;

const COLS: usize = 28;
const ROWS: usize = 31;
const GRID_LEN: usize = COLS * ROWS; // 868

const TILE: f32 = 12.0;
const MAZE_W: f32 = COLS as f32 * TILE; // 336.0
const MAZE_H: f32 = ROWS as f32 * TILE; // 372.0
const MAZE_X0: f32 = (STAGE_W - MAZE_W) * 0.5; // 12.0
const MAZE_Y0: f32 = 28.0; // 28.0..400.0 leaves 28px top HUD & 20px bottom bar

const HUD_RIGHT: f32 = 354.0;
const HUD_BTN_Y: f32 = 14.0;

// Grid tile codes
const TILE_EMPTY: u8 = 0;
const TILE_WALL: u8 = 1;
const TILE_DOT: u8 = 2;
const TILE_POWER: u8 = 3;
const TILE_DOOR: u8 = 4;
const TILE_PEN: u8 = 5;
const TILE_TUNNEL: u8 = 6;

const TOTAL_PELLETS: u32 = 244;

// Directions matching frame_4/DoAction.as: 0=Up, 1=Right, 2=Down, 3=Left
const DIR_UP: u32 = 0;
const DIR_RIGHT: u32 = 1;
const DIR_DOWN: u32 = 2;
const DIR_LEFT: u32 = 3;

// Ghost modes
const GHOST_IN_PEN: u32 = 0;
const GHOST_EXITING: u32 = 1;
const GHOST_ACTIVE: u32 = 2;
const GHOST_EATEN: u32 = 3;

// Base speed in tiles/sec anchored to Flash 21fps (4..5 px/frame on 12px tiles)
const PAC_BASE_SPEED: f32 = 8.4; // ~100.8 px/s (eating slightly slower ~90%)
const GHOST_BASE_SPEED: f32 = 7.4; // ~88.8 px/s
const FAST_MULT: f32 = 1.35;

const DYING_DURATION_MS: i32 = 480;
const EAT_PAUSE_MS: i32 = 220;
const LEVEL_FLASH_MS: i32 = 540;
const FRUIT_DURATION_MS: i32 = 9500; // 200 frames @ 21 fps

const HOUSE_GOAL_A: (usize, usize) = (13, 14);
const HOUSE_GOAL_B: (usize, usize) = (14, 14);
const FRUIT_X: f32 = 14.0;
const FRUIT_Y: f32 = 17.5;

// Authentic Flash & arcade neon palette
const C_BG_TOP: u32 = hex(0x02040a);
const C_BG_BOT: u32 = hex(0x050a18);
const C_MAZE_BG: u32 = hex(0x020309);
const C_WALL_FILL: u32 = hex(0x071232);
const C_WALL_GLOW: u32 = hex(0x1652d8);
const C_WALL_OUTER: u32 = hex(0x2c82ff);
const C_WALL_INNER: u32 = hex(0x1f64e6);
const C_WALL_HI: u32 = hex(0x7cc4ff);
const C_DOOR_PINK: u32 = hex(0xff99dd);
const C_DOOR_CORE: u32 = hex(0xffdef4);

const C_PAC_YELLOW: u32 = hex(0xffdf1a);
const C_PAC_HI: u32 = hex(0xfff58a);
const C_DOT: u32 = hex(0xffdfb0);
const C_POWER: u32 = hex(0xfff2cc);
const C_POWER_GLOW: u32 = hex(0xffaa33);

const C_BLINKY: u32 = hex(0xee1c1c); // Flash 0xDD0000
const C_PINKY: u32 = hex(0xff94c2); // Flash 0xFF9999
const C_INKY: u32 = hex(0x3ceeff); // Flash 0x66FFFF
const C_CLYDE: u32 = hex(0xff9914); // Flash 0xFF9900
const C_FRIGHT_BLUE: u32 = hex(0x1444ff); // Flash 0x0033FF
const C_FRIGHT_FLASH: u32 = hex(0xffffff);
const C_EYE_WHITE: u32 = hex(0xf6f9ff);
const C_PUPIL: u32 = hex(0x112a6c);
const C_RED: u32 = hex(0xff2a2a);

const C_WHITE: u32 = hex(0xffffff);
const C_CYAN: u32 = hex(0x52e2ff);
const C_GOLD: u32 = hex(0xffcc22);
const C_GREEN: u32 = hex(0x38e568);
const C_HUD_BG: u32 = hex(0x080f22);
const C_HUD_LINE: u32 = hex(0x2856a8);
const C_MUTED: u32 = hex(0x88a4cc);

// Exact 28x31 maze string from `flash/decoded/pac-maze/scripts/scripts/frame_4/DoAction.as`
const MAZE_STR: &str = concat!(
    "############################", // 0
    "#............##............#", // 1
    "#.####.#####.##.#####.####.#", // 2
    "#O####.#####.##.#####.####O#", // 3
    "#.####.#####.##.#####.####.#", // 4
    "#..........................#", // 5
    "#.####.##.########.##.####.#", // 6
    "#.####.##.########.##.####.#", // 7
    "#......##....##....##......#", // 8
    "######.##### ## #####.######", // 9
    "######.##### ## #####.######", // 10
    "######.##          ##.######", // 11
    "######.## ######## ##.######", // 12
    "######.## # # # ## ##.######", // 13
    "L     .   # # # ##   .     R", // 14
    "######.## ### #### ##.######", // 15
    "######.## ######## ##.######", // 16
    "######.##          ##.######", // 17
    "######.## ######## ##.######", // 18
    "######.## ######## ##.######", // 19
    "#............##............#", // 20
    "#.####.#####.##.#####.####.#", // 21
    "#.####.#####.##.#####.####.#", // 22
    "#O..##.......  .......##..O#", // 23
    "###.##.##.########.##.##.###", // 24
    "###.##.##.########.##.##.###", // 25
    "#......##....##....##......#", // 26
    "#.##########.##.##########.#", // 27
    "#.##########.##.##########.#", // 28
    "#..........................#", // 29
    "############################", // 30
);

const FRUIT_POINTS: [u32; 13] = [100, 300, 500, 500, 700, 700, 1000, 1000, 2000, 2000, 3000, 3000, 5000];
const FRUIT_NAMES: [&str; 8] = ["CHERRY", "STRAWBERRY", "ORANGE", "APPLE", "MELON", "GALAXIAN", "BELL", "KEY"];

const fn dir_delta(dir: u32) -> (i32, i32) {
    match dir {
        DIR_UP => (0, -1),
        DIR_RIGHT => (1, 0),
        DIR_DOWN => (0, 1),
        _ => (-1, 0),
    }
}

const fn opp_dir(dir: u32) -> u32 {
    dir ^ 2
}

fn base_tile(c: usize, r: usize) -> u8 {
    // Ghost house (cols 10..=17, rows 12..=16) with 2-tile top gate at (13..=14, 12)
    if (10..=17).contains(&c) && (12..=16).contains(&r) {
        if r == 12 {
            return if c == 13 || c == 14 { TILE_DOOR } else { TILE_WALL };
        }
        if r == 16 || c == 10 || c == 17 {
            return TILE_WALL;
        }
        return TILE_PEN;
    }
    if r == 14
        && (!(6..=21).contains(&c) || c == 0 || c == 27)
        && c != 6
        && c != 21
        && !(7..=9).contains(&c)
        && !(18..=20).contains(&c)
    {
        return TILE_TUNNEL;
    }
    let ch = MAZE_STR.as_bytes()[r * COLS + c];
    match ch {
        b'#' => TILE_WALL,
        b'.' => TILE_DOT,
        b'O' => TILE_POWER,
        b'L' | b'R' => TILE_TUNNEL,
        _ => TILE_EMPTY,
    }
}

fn fill_base_grid(out: &mut [u8; GRID_LEN]) {
    for r in 0..ROWS {
        for c in 0..COLS {
            out[r * COLS + c] = base_tile(c, r);
        }
    }
}

fn wrap_tile_x(x: i32) -> i32 {
    x.rem_euclid(COLS as i32)
}

fn wrap_f32_x(mut x: f32) -> f32 {
    let w = COLS as f32;
    while x < 0.0 {
        x += w;
    }
    while x >= w {
        x -= w;
    }
    x
}

fn wrap_dx(ax: f32, bx: f32) -> f32 {
    let mut d = (ax - bx).abs();
    let w = COLS as f32;
    if d > w * 0.5 {
        d = w - d;
    }
    d
}

fn fruit_points_for_level(level: u32) -> u32 {
    let idx = (level.saturating_sub(1) as usize).min(FRUIT_POINTS.len() - 1);
    FRUIT_POINTS[idx]
}

fn fruit_kind_for_level(level: u32) -> usize {
    match level {
        1 => 0,       // Cherry
        2 => 1,       // Strawberry
        3 | 4 => 2,   // Orange
        5 | 6 => 3,   // Apple
        7 | 8 => 4,   // Melon
        9 | 10 => 5,  // Galaxian
        11 | 12 => 6, // Bell
        _ => 7,       // Key
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GhostSave {
    pub x: f32,
    pub y: f32,
    pub dir: u32,
    pub mode: u32,
    pub frightened: u32,
    pub pen_ms: i32,
    pub bob_dir: i32,
}
unsafe impl Plain for GhostSave {}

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
    pub level: u32,
    pub lives: u32,
    pub total_dots: u32,
    pub level_dots: u32,
    pub ghosts_eaten: u32,
    pub extra_life_given: u32,

    pub pac_x: f32,
    pub pac_y: f32,
    pub pac_dir: u32,
    pub pac_next_dir: u32,
    pub pac_moved: u32,
    pub mouth_phase: f32,

    pub dying_ms: i32,
    pub eat_pause_ms: i32,
    pub level_flash_ms: i32,
    pub fright_ms: i32,
    pub fright_combo: u32,
    pub wave_idx: u32,
    pub wave_ms: i32,
    pub scatter_mode: u32,

    pub fruit_active: u32,
    pub fruit_ms: i32,
    pub fruit_spawned_mask: u32,

    pub ptr_active: u32,
    pub ptr_anchor_x: f32,
    pub ptr_anchor_y: f32,
    pub ptr_dragged: u32,

    pub ghosts: [GhostSave; 4],
    pub grid: [u8; GRID_LEN],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        let mut grid = [0u8; GRID_LEN];
        fill_base_grid(&mut grid);
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            score: 0,
            elapsed_ms: 0,
            gameover_emitted: 0,
            over: 0,
            level: 1,
            lives: 3,
            total_dots: 0,
            level_dots: 0,
            ghosts_eaten: 0,
            extra_life_given: 0,

            pac_x: 14.0,
            pac_y: 23.5,
            pac_dir: DIR_LEFT,
            pac_next_dir: DIR_LEFT,
            pac_moved: 0,
            mouth_phase: 0.0,

            dying_ms: 0,
            eat_pause_ms: 0,
            level_flash_ms: 0,
            fright_ms: 0,
            fright_combo: 0,
            wave_idx: 0,
            wave_ms: 0,
            scatter_mode: 1,

            fruit_active: 0,
            fruit_ms: 0,
            fruit_spawned_mask: 0,

            ptr_active: 0,
            ptr_anchor_x: 0.0,
            ptr_anchor_y: 0.0,
            ptr_dragged: 0,

            ghosts: [GhostSave::default(); 4],
            grid,
        }
    }
}

pub struct PacMaze {
    s: Save,
    eyes_flow: [i32; GRID_LEN],
    fx: Particles<96>,
    popups: Popups<12>,
    shake: Shake,
    anim_ms: i32,
    hover_icon: Option<Icon>,
}

impl Default for PacMaze {
    fn default() -> Self {
        Self::new()
    }
}

impl PacMaze {
    fn rebuild_flow(&mut self) {
        bfs_flow(COLS, ROWS, |x, y| base_tile(x, y) == TILE_WALL, &[HOUSE_GOAL_A, HOUSE_GOAL_B], &mut self.eyes_flow);
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn speed_mult(&self) -> f32 {
        let fast = if self.s.opt[0] == 1 { FAST_MULT } else { 1.0 };
        let lvl_boost = 1.0 + ((self.s.level.saturating_sub(1)) as f32 * 0.055).min(0.45);
        fast * lvl_boost
    }

    fn fright_duration_ms(&self) -> i32 {
        // Flash `ghBVal = 162` @ 21 fps, decreasing by 10 frames per level
        let frames = (162 - (self.s.level.saturating_sub(1) as i32) * 10).max(40);
        ((frames as f32 / FLASH_FPS) * 1000.0).round() as i32
    }

    fn reset_actors(&mut self) {
        self.s.pac_x = 14.0;
        self.s.pac_y = 23.5;
        self.s.pac_dir = DIR_LEFT;
        self.s.pac_next_dir = DIR_LEFT;
        self.s.pac_moved = 0;
        self.s.mouth_phase = 0.25;
        self.s.fright_ms = 0;
        self.s.fright_combo = 0;
        self.s.wave_idx = 0;
        self.s.wave_ms = 0;
        self.s.scatter_mode = 1;
        self.s.dying_ms = 0;
        self.s.eat_pause_ms = 0;

        let pen_scale = (1.0 - (self.s.level.saturating_sub(1) as f32) * 0.14).max(0.25);
        let inky_ms = ((3200.0 * pen_scale) as i32).max(400);
        let clyde_ms = ((6800.0 * pen_scale) as i32).max(800);

        // Blinky: starts outside above ghost house door
        self.s.ghosts[0] =
            GhostSave { x: 14.0, y: 11.5, dir: DIR_LEFT, mode: GHOST_ACTIVE, frightened: 0, pen_ms: 0, bob_dir: 1 };
        // Pinky: center inside house, exits promptly
        self.s.ghosts[1] =
            GhostSave { x: 13.5, y: 14.5, dir: DIR_UP, mode: GHOST_EXITING, frightened: 0, pen_ms: 0, bob_dir: -1 };
        // Inky: left inside house
        self.s.ghosts[2] = GhostSave {
            x: 11.5,
            y: 14.5,
            dir: DIR_DOWN,
            mode: GHOST_IN_PEN,
            frightened: 0,
            pen_ms: inky_ms,
            bob_dir: 1,
        };
        // Clyde: right inside house
        self.s.ghosts[3] = GhostSave {
            x: 15.5,
            y: 14.5,
            dir: DIR_UP,
            mode: GHOST_IN_PEN,
            frightened: 0,
            pen_ms: clyde_ms,
            bob_dir: -1,
        };
    }

    fn pac_can_enter(&self, cx: i32, cy: i32) -> bool {
        if cy < 0 || cy >= ROWS as i32 {
            return false;
        }
        if cx < 0 || cx >= COLS as i32 {
            return cy == 14;
        }
        let t = self.s.grid[cy as usize * COLS + cx as usize];
        t != TILE_WALL && t != TILE_DOOR && t != TILE_PEN
    }

    fn ghost_can_enter(&self, cx: i32, cy: i32) -> bool {
        if cy < 0 || cy >= ROWS as i32 {
            return false;
        }
        if cx < 0 || cx >= COLS as i32 {
            return cy == 14;
        }
        let t = self.s.grid[cy as usize * COLS + cx as usize];
        t != TILE_WALL && t != TILE_DOOR && t != TILE_PEN
    }

    fn add_score(&mut self, pts: u32) -> u32 {
        self.s.score = self.s.score.saturating_add(pts);
        if self.s.score > self.s.best {
            self.s.best = self.s.score;
        }
        if self.s.extra_life_given == 0 && self.s.score >= 10_000 && self.s.lives < 5 {
            self.s.extra_life_given = 1;
            self.s.lives += 1;
            self.popups.push("1UP!", MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 13.0, C_GREEN, 1200);
            return wg::EV_BLIP;
        }
        0
    }

    fn wave_duration_ms(&self, wave_idx: u32) -> i32 {
        let fast_scatter = self.s.level >= 2;
        match wave_idx {
            0 => {
                if fast_scatter {
                    5000
                } else {
                    7000
                }
            }
            1 => 20_000,
            2 => {
                if fast_scatter {
                    5000
                } else {
                    7000
                }
            }
            3 => 20_000,
            4 => 5000,
            5 => 20_000,
            6 => 5000,
            _ => i32::MAX,
        }
    }

    fn reverse_active_ghosts(&mut self) {
        for g in &mut self.s.ghosts {
            if g.mode == GHOST_ACTIVE {
                g.dir = opp_dir(g.dir);
            }
        }
    }

    fn update_wave_timer(&mut self, dt_ms: i32) {
        if self.s.fright_ms > 0 || self.s.wave_idx >= 7 {
            return;
        }
        self.s.wave_ms += dt_ms;
        let dur = self.wave_duration_ms(self.s.wave_idx);
        if self.s.wave_ms >= dur {
            self.s.wave_ms -= dur;
            self.s.wave_idx += 1;
            self.s.scatter_mode = if self.s.wave_idx.is_multiple_of(2) { 1 } else { 0 };
            self.reverse_active_ghosts();
        }
    }

    fn eat_tile_at(&mut self, cx: usize, cy: usize) -> u32 {
        let idx = cy * COLS + cx;
        let tile = self.s.grid[idx];
        if tile != TILE_DOT && tile != TILE_POWER {
            return 0;
        }
        self.s.grid[idx] = TILE_EMPTY;
        self.s.total_dots = self.s.total_dots.saturating_add(1);
        self.s.level_dots = self.s.level_dots.saturating_add(1);

        let mut ev = self.add_score(if tile == TILE_POWER { 50 } else { 10 });
        let px = MAZE_X0 + (cx as f32 + 0.5) * TILE;
        let py = MAZE_Y0 + (cy as f32 + 0.5) * TILE;

        if tile == TILE_POWER {
            ev |= wg::EV_BLIP;
            self.s.fright_ms = self.fright_duration_ms();
            self.s.fright_combo = 0;
            for g in &mut self.s.ghosts {
                if g.mode != GHOST_EATEN {
                    g.frightened = 1;
                    if g.mode == GHOST_ACTIVE {
                        g.dir = opp_dir(g.dir);
                    }
                }
            }
            self.fx.burst(&mut self.s.rng, px, py, 14, 75.0, 3.2, 420, C_POWER_GLOW, 0.0);
            self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 3.0, 18.0, C_POWER, 0.9, 280, true);
        } else {
            self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 2.2, 0.2, C_DOT, 0.85, 160, false);
        }

        // Bonus fruit spawns at 70 and 170 dots in current level
        if self.s.level_dots == 70 && (self.s.fruit_spawned_mask & 1) == 0 {
            self.s.fruit_spawned_mask |= 1;
            self.s.fruit_active = 1;
            self.s.fruit_ms = FRUIT_DURATION_MS;
        } else if self.s.level_dots == 170 && (self.s.fruit_spawned_mask & 2) == 0 {
            self.s.fruit_spawned_mask |= 2;
            self.s.fruit_active = 1;
            self.s.fruit_ms = FRUIT_DURATION_MS;
        }

        // Release pen ghosts early based on dots eaten
        let early_inky = if self.s.level == 1 { 30 } else { 15 };
        let early_clyde = if self.s.level == 1 { 60 } else { 30 };
        if self.s.level_dots >= early_inky && self.s.ghosts[2].mode == GHOST_IN_PEN {
            self.s.ghosts[2].pen_ms = 0;
        }
        if self.s.level_dots >= early_clyde && self.s.ghosts[3].mode == GHOST_IN_PEN {
            self.s.ghosts[3].pen_ms = 0;
        }

        if self.s.level_dots >= TOTAL_PELLETS {
            self.s.level_flash_ms = LEVEL_FLASH_MS;
            self.s.fright_ms = 0;
            self.s.fruit_active = 0;
            self.fx.burst(
                &mut self.s.rng,
                MAZE_X0 + MAZE_W * 0.5,
                MAZE_Y0 + MAZE_H * 0.5,
                28,
                160.0,
                4.0,
                650,
                C_WALL_HI,
                0.0,
            );
            self.popups.push("CLEAR!", MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 14.0, C_GOLD, 650);
        }
        ev
    }

    fn step_pacman(&mut self, dt_s: f32) -> u32 {
        let mut ev = 0u32;

        // Instant 180-degree reversal
        if self.s.pac_next_dir == opp_dir(self.s.pac_dir) {
            self.s.pac_dir = self.s.pac_next_dir;
        }

        let cx_cur = (wrap_f32_x(self.s.pac_x).floor() as usize).min(COLS - 1);
        let cy_cur = (self.s.pac_y.floor() as usize).min(ROWS - 1);
        let on_pellet = matches!(self.s.grid[cy_cur * COLS + cx_cur], TILE_DOT | TILE_POWER);
        let eat_factor = if on_pellet { 0.88 } else { 1.0 };
        let mut rem = PAC_BASE_SPEED * self.speed_mult() * eat_factor * dt_s;
        let mut moved_dist = 0.0f32;

        for _ in 0..2 {
            if rem <= 1e-5 {
                break;
            }
            let (dx, dy) = dir_delta(self.s.pac_dir);
            let horizontal = dx != 0;
            let (pos, s) = if horizontal { (self.s.pac_x, dx as f32) } else { (self.s.pac_y, dy as f32) };

            let nearest_idx = (pos - 0.5).round();
            let already_centered = ((pos - 0.5) - nearest_idx).abs() < 1e-4;

            if already_centered {
                if horizontal {
                    self.s.pac_x = wrap_f32_x(nearest_idx + 0.5);
                    self.s.pac_y = self.s.pac_y.floor() + 0.5;
                } else {
                    self.s.pac_y = nearest_idx + 0.5;
                    self.s.pac_x = wrap_f32_x(self.s.pac_x.floor() + 0.5);
                }

                let cx = wrap_tile_x(self.s.pac_x.floor() as i32);
                let cy = (self.s.pac_y.floor() as i32).clamp(0, ROWS as i32 - 1);
                ev |= self.eat_tile_at(cx as usize, cy as usize);
                if self.s.level_flash_ms > 0 {
                    break;
                }

                if self.s.pac_next_dir != self.s.pac_dir {
                    let (ndx, ndy) = dir_delta(self.s.pac_next_dir);
                    if self.pac_can_enter(cx + ndx, cy + ndy) {
                        self.s.pac_dir = self.s.pac_next_dir;
                    }
                }

                let (cdx, cdy) = dir_delta(self.s.pac_dir);
                if !self.pac_can_enter(cx + cdx, cy + cdy) {
                    break;
                }
                let step = rem.min(0.45);
                if cdx != 0 {
                    self.s.pac_x = wrap_f32_x(self.s.pac_x + cdx as f32 * step);
                } else {
                    self.s.pac_y += cdy as f32 * step;
                }
                moved_dist += step;
                rem -= step;
                continue;
            }

            let next_center = if s > 0.0 { (pos - 0.5).ceil() + 0.5 } else { (pos - 0.5).floor() + 0.5 };
            let d_to_center = ((next_center - pos) * s).max(0.0);

            if rem < d_to_center {
                if horizontal {
                    self.s.pac_x = wrap_f32_x(self.s.pac_x + s * rem);
                } else {
                    self.s.pac_y += s * rem;
                }
                moved_dist += rem;
                break;
            } else {
                if horizontal {
                    self.s.pac_x = wrap_f32_x(next_center);
                    self.s.pac_y = self.s.pac_y.floor() + 0.5;
                } else {
                    self.s.pac_y = next_center;
                    self.s.pac_x = wrap_f32_x(self.s.pac_x.floor() + 0.5);
                }
                moved_dist += d_to_center;
                rem -= d_to_center;
            }
        }

        // Also eat pellet when crossing near center so visual dot disappearance is snappy
        let pcx = wrap_tile_x(self.s.pac_x.floor() as i32) as usize;
        let pcy = (self.s.pac_y.floor() as i32).clamp(0, ROWS as i32 - 1) as usize;
        let d_center = wrap_dx(self.s.pac_x, pcx as f32 + 0.5).hypot(self.s.pac_y - (pcy as f32 + 0.5));
        if d_center < 0.36 && self.s.level_flash_ms == 0 {
            ev |= self.eat_tile_at(pcx, pcy);
        }

        self.s.pac_moved = if moved_dist > 1e-4 { 1 } else { 0 };
        if self.s.pac_moved != 0 {
            self.s.mouth_phase = (self.s.mouth_phase + moved_dist * 3.1) % TAU;
        }
        ev
    }

    fn ghost_target(&self, idx: usize, pac_cx: i32, pac_cy: i32) -> (i32, i32) {
        if self.s.scatter_mode != 0 {
            return match idx {
                0 => (25, -2), // Blinky: top-right
                1 => (2, -2),  // Pinky: top-left
                2 => (27, 32), // Inky: bottom-right
                _ => (0, 32),  // Clyde: bottom-left
            };
        }
        let (pdx, pdy) = dir_delta(self.s.pac_dir);
        match idx {
            0 => (pac_cx, pac_cy), // Blinky: direct chaser
            1 => {
                // Pinky: 4 tiles ahead of Pac-Man
                (pac_cx + pdx * 4, pac_cy + pdy * 4)
            }
            2 => {
                // Inky: flanker using 2-ahead pivot mirrored through Blinky
                let piv_x = pac_cx + pdx * 2;
                let piv_y = pac_cy + pdy * 2;
                let bx = self.s.ghosts[0].x.floor() as i32;
                let by = self.s.ghosts[0].y.floor() as i32;
                (2 * piv_x - bx, 2 * piv_y - by)
            }
            _ => {
                // Clyde: shy chase if > 8 tiles away, else scatter to bottom-left
                let gx = self.s.ghosts[3].x;
                let gy = self.s.ghosts[3].y;
                let d2 = wrap_dx(gx, self.s.pac_x).powi(2) + (gy - self.s.pac_y).powi(2);
                if d2 > 64.0 {
                    (pac_cx, pac_cy)
                } else {
                    (0, 32)
                }
            }
        }
    }

    fn choose_ghost_dir(&mut self, idx: usize, cx: i32, cy: i32) -> u32 {
        let g = self.s.ghosts[idx];

        // Eaten eyes follow BFS flow field back into the ghost house
        if g.mode == GHOST_EATEN {
            let ucx = cx.clamp(0, COLS as i32 - 1) as usize;
            let ucy = cy.clamp(0, ROWS as i32 - 1) as usize;
            if let Some((nx, ny)) = flow_step(COLS, ROWS, &self.eyes_flow, ucx, ucy) {
                let ddx = nx as i32 - ucx as i32;
                let ddy = ny as i32 - ucy as i32;
                return match (ddx, ddy) {
                    (0, -1) => DIR_UP,
                    (1, 0) => DIR_RIGHT,
                    (0, 1) => DIR_DOWN,
                    _ => DIR_LEFT,
                };
            }
            return g.dir;
        }

        // Classic arcade red-zone restriction: active non-frightened ghosts don't turn UP right above pen or start
        let forbid_up =
            g.frightened == 0 && ((cy == 11 && (cx == 12 || cx == 15)) || (cy == 23 && (cx == 12 || cx == 15)));

        let opp = opp_dir(g.dir);
        let priority = [DIR_UP, DIR_LEFT, DIR_DOWN, DIR_RIGHT];
        let mut valid = [0u32; 4];
        let mut count = 0usize;

        for &d in &priority {
            if d == opp {
                continue;
            }
            if forbid_up && d == DIR_UP {
                continue;
            }
            let (dx, dy) = dir_delta(d);
            if self.ghost_can_enter(cx + dx, cy + dy) {
                valid[count] = d;
                count += 1;
            }
        }
        if count == 0 {
            let (dx, dy) = dir_delta(opp);
            if self.ghost_can_enter(cx + dx, cy + dy) {
                return opp;
            }
            for &d in &priority {
                let (dx, dy) = dir_delta(d);
                if self.ghost_can_enter(cx + dx, cy + dy) {
                    return d;
                }
            }
            return g.dir;
        }

        if g.frightened != 0 {
            let pick = self.s.rng.below(count as u32) as usize;
            return valid[pick];
        }

        let pac_cx = wrap_tile_x(self.s.pac_x.floor() as i32);
        let pac_cy = (self.s.pac_y.floor() as i32).clamp(0, ROWS as i32 - 1);
        let (tx, ty) = self.ghost_target(idx, pac_cx, pac_cy);

        let mut best_d = valid[0];
        let mut best_dist2 = i32::MAX;
        for &d in &valid[..count] {
            let (dx, dy) = dir_delta(d);
            let nx = cx + dx;
            let ny = cy + dy;
            let d2 = (nx - tx) * (nx - tx) + (ny - ty) * (ny - ty);
            if d2 < best_dist2 {
                best_dist2 = d2;
                best_d = d;
            }
        }
        best_d
    }

    fn step_ghost(&mut self, idx: usize, dt_ms: i32, dt_s: f32) {
        let mult = self.speed_mult();
        let g_mode = self.s.ghosts[idx].mode;

        if g_mode == GHOST_IN_PEN {
            let speed_pen = 2.6 * dt_s;
            let g = &mut self.s.ghosts[idx];
            g.y += g.bob_dir as f32 * speed_pen;
            if g.y <= 13.85 {
                g.y = 13.85;
                g.bob_dir = 1;
                g.dir = DIR_DOWN;
            } else if g.y >= 15.15 {
                g.y = 15.15;
                g.bob_dir = -1;
                g.dir = DIR_UP;
            }
            let pen_drain = if self.s.opt[0] == 1 { (dt_ms as f32 * FAST_MULT).round() as i32 } else { dt_ms };
            g.pen_ms = (g.pen_ms - pen_drain).max(0);
            if g.pen_ms == 0 {
                g.mode = GHOST_EXITING;
            }
            return;
        }

        if g_mode == GHOST_EXITING {
            let step = 4.2 * mult * dt_s;
            let g = &mut self.s.ghosts[idx];
            let dx_center = 13.5 - g.x;
            if dx_center.abs() > 1e-4 {
                g.dir = if dx_center > 0.0 { DIR_RIGHT } else { DIR_LEFT };
                if dx_center.abs() <= step {
                    g.x = 13.5;
                } else {
                    g.x += dx_center.signum() * step;
                }
            } else {
                g.x = 13.5;
                g.dir = DIR_UP;
                if g.y - step <= 11.5 {
                    g.y = 11.5;
                    g.mode = GHOST_ACTIVE;
                    g.dir = DIR_LEFT;
                } else {
                    g.y -= step;
                }
            }
            return;
        }

        // GHOST_ACTIVE or GHOST_EATEN: move along maze corridors
        let cx_now = (wrap_f32_x(self.s.ghosts[idx].x).floor() as usize).min(COLS - 1);
        let cy_now = (self.s.ghosts[idx].y.floor() as usize).min(ROWS - 1);
        let in_tunnel = self.s.grid[cy_now * COLS + cx_now] == TILE_TUNNEL;

        let elroy_boost = if idx == 0 && self.s.ghosts[0].frightened == 0 && (TOTAL_PELLETS - self.s.level_dots) <= 20 {
            1.08
        } else {
            1.0
        };

        let speed = if g_mode == GHOST_EATEN {
            GHOST_BASE_SPEED * mult * 1.95
        } else if self.s.ghosts[idx].frightened != 0 {
            GHOST_BASE_SPEED * mult * 0.54
        } else if in_tunnel {
            GHOST_BASE_SPEED * mult * 0.58
        } else {
            GHOST_BASE_SPEED * mult * elroy_boost
        };

        let mut rem = speed * dt_s;
        for _ in 0..2 {
            if rem <= 1e-5 {
                break;
            }
            let dir = self.s.ghosts[idx].dir;
            let (dx, dy) = dir_delta(dir);
            let horizontal = dx != 0;
            let (pos, s) =
                if horizontal { (self.s.ghosts[idx].x, dx as f32) } else { (self.s.ghosts[idx].y, dy as f32) };

            let nearest_idx = (pos - 0.5).round();
            let already_centered = ((pos - 0.5) - nearest_idx).abs() < 1e-4;

            if already_centered {
                if horizontal {
                    self.s.ghosts[idx].x = wrap_f32_x(nearest_idx + 0.5);
                    self.s.ghosts[idx].y = self.s.ghosts[idx].y.floor() + 0.5;
                } else {
                    self.s.ghosts[idx].y = nearest_idx + 0.5;
                    self.s.ghosts[idx].x = wrap_f32_x(self.s.ghosts[idx].x.floor() + 0.5);
                }

                let cx = wrap_tile_x(self.s.ghosts[idx].x.floor() as i32);
                let cy = (self.s.ghosts[idx].y.floor() as i32).clamp(0, ROWS as i32 - 1);

                // Check if Eaten eyes arrived at the BFS flow goal inside the ghost house
                if self.s.ghosts[idx].mode == GHOST_EATEN {
                    let ucx = cx as usize;
                    let ucy = cy as usize;
                    if flow_step(COLS, ROWS, &self.eyes_flow, ucx, ucy).is_none()
                        && ((ucx, ucy) == HOUSE_GOAL_A || (ucx, ucy) == HOUSE_GOAL_B)
                    {
                        self.s.ghosts[idx].mode = GHOST_EXITING;
                        self.s.ghosts[idx].frightened = 0;
                        self.s.ghosts[idx].pen_ms = 0;
                        self.s.ghosts[idx].dir = DIR_UP;
                        break;
                    }
                }

                let next_dir = self.choose_ghost_dir(idx, cx, cy);
                self.s.ghosts[idx].dir = next_dir;

                let (ndx, ndy) = dir_delta(next_dir);
                let can_move = if self.s.ghosts[idx].mode == GHOST_EATEN {
                    let tx = cx + ndx;
                    let ty = cy + ndy;
                    (0..ROWS as i32).contains(&ty)
                        && (0..COLS as i32).contains(&tx)
                        && self.s.grid[ty as usize * COLS + tx as usize] != TILE_WALL
                } else {
                    self.ghost_can_enter(cx + ndx, cy + ndy)
                };
                if !can_move {
                    break;
                }

                let step = rem.min(0.45);
                if ndx != 0 {
                    self.s.ghosts[idx].x = wrap_f32_x(self.s.ghosts[idx].x + ndx as f32 * step);
                } else {
                    self.s.ghosts[idx].y += ndy as f32 * step;
                }
                rem -= step;
                continue;
            }

            let next_center = if s > 0.0 { (pos - 0.5).ceil() + 0.5 } else { (pos - 0.5).floor() + 0.5 };
            let d_to_center = ((next_center - pos) * s).max(0.0);

            if rem < d_to_center {
                if horizontal {
                    self.s.ghosts[idx].x = wrap_f32_x(self.s.ghosts[idx].x + s * rem);
                } else {
                    self.s.ghosts[idx].y += s * rem;
                }
                break;
            } else {
                if horizontal {
                    self.s.ghosts[idx].x = wrap_f32_x(next_center);
                    self.s.ghosts[idx].y = self.s.ghosts[idx].y.floor() + 0.5;
                } else {
                    self.s.ghosts[idx].y = next_center;
                    self.s.ghosts[idx].x = wrap_f32_x(self.s.ghosts[idx].x.floor() + 0.5);
                }
                rem -= d_to_center;
            }
        }
    }

    fn check_collisions(&mut self) -> u32 {
        let mut ev = 0u32;

        // Fruit pickup
        if self.s.fruit_active != 0 {
            let d_fruit = wrap_dx(self.s.pac_x, FRUIT_X).hypot(self.s.pac_y - FRUIT_Y);
            if d_fruit < 0.78 {
                self.s.fruit_active = 0;
                let pts = fruit_points_for_level(self.s.level);
                ev |= self.add_score(pts) | wg::EV_BLIP;
                let fx_x = MAZE_X0 + FRUIT_X * TILE;
                let fx_y = MAZE_Y0 + FRUIT_Y * TILE;
                self.popups.push(&format!("+{}", pts), fx_x, fx_y - 6.0, 12.0, C_GOLD, 950);
                self.fx.burst(&mut self.s.rng, fx_x, fx_y, 16, 85.0, 3.0, 440, C_GOLD, 20.0);
            }
        }

        // Ghost collision
        for idx in 0..4 {
            let g = self.s.ghosts[idx];
            if g.mode == GHOST_EATEN || g.mode == GHOST_IN_PEN {
                continue;
            }
            if g.mode == GHOST_EXITING && g.y > 12.2 {
                continue;
            }
            let d = wrap_dx(self.s.pac_x, g.x).hypot(self.s.pac_y - g.y);
            if d < 0.72 {
                if g.frightened != 0 {
                    self.s.fright_combo = (self.s.fright_combo + 1).min(4);
                    let pts = 100u32 << self.s.fright_combo; // 200 -> 400 -> 800 -> 1600
                    ev |= self.add_score(pts) | wg::EV_HIT;
                    self.s.ghosts_eaten = self.s.ghosts_eaten.saturating_add(1);
                    self.s.ghosts[idx].mode = GHOST_EATEN;
                    self.s.ghosts[idx].frightened = 0;
                    self.s.eat_pause_ms = EAT_PAUSE_MS;

                    let gx = MAZE_X0 + g.x * TILE;
                    let gy = MAZE_Y0 + g.y * TILE;
                    self.popups.push(&format!("+{}", pts), gx, gy - 6.0, 12.5, C_CYAN, 950);
                    self.fx.burst(&mut self.s.rng, gx, gy, 16, 110.0, 3.2, 420, C_CYAN, 0.0);
                    self.fx.emit(gx, gy, 0.0, 0.0, 0.0, 0.0, 3.0, 19.0, C_WHITE, 0.9, 260, true);
                    self.shake.trigger(2.6, 160);
                    return ev;
                } else {
                    // Caught by active ghost!
                    self.s.lives = self.s.lives.saturating_sub(1);
                    self.s.dying_ms = DYING_DURATION_MS;
                    self.s.fright_ms = 0;
                    let px = MAZE_X0 + self.s.pac_x * TILE;
                    let py = MAZE_Y0 + self.s.pac_y * TILE;
                    self.fx.burst(&mut self.s.rng, px, py, 22, 130.0, 3.6, 540, C_PAC_YELLOW, 35.0);
                    self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0, C_GOLD, 0.9, 320, true);
                    self.shake.trigger(5.2, 280);
                    if self.s.lives == 0 {
                        self.popups.push("GAME OVER", MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 14.0, C_RED, 1100);
                    } else {
                        self.popups.push("CAUGHT!", px, (py - 12.0).max(MAZE_Y0 + 24.0), 12.0, C_RED, 750);
                    }
                    return wg::EV_HIT;
                }
            }
        }
        ev
    }

    fn advance_next_level(&mut self) {
        self.s.level = self.s.level.saturating_add(1);
        fill_base_grid(&mut self.s.grid);
        self.s.level_dots = 0;
        self.s.fruit_active = 0;
        self.s.fruit_ms = 0;
        self.s.fruit_spawned_mask = 0;
        self.s.level_flash_ms = 0;
        self.reset_actors();
        let msg = format!("LEVEL {}", self.s.level);
        self.popups.push(&msg, MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 14.0, C_GOLD, 1100);
    }

    fn is_wall_contour(c: i32, r: i32) -> bool {
        if (10..=17).contains(&c) && (12..=16).contains(&r) {
            return false;
        }
        if c < 0 || c >= COLS as i32 || r < 0 || r >= ROWS as i32 {
            return r != 14;
        }
        base_tile(c as usize, r as usize) == TILE_WALL
    }

    fn draw_wall_contour(s: &mut Screen, d: f32, r: f32, col: u32, alpha: f32) {
        let w = Self::is_wall_contour;
        for row in 0..ROWS as i32 {
            for col_i in 0..COLS as i32 {
                if !w(col_i, row) {
                    continue;
                }
                let x0 = MAZE_X0 + col_i as f32 * TILE;
                let y0 = MAZE_Y0 + row as f32 * TILE;
                let x1 = x0 + TILE;
                let y1 = y0 + TILE;

                if !w(col_i, row - 1) {
                    let xa = if !w(col_i - 1, row) {
                        x0 + d
                    } else if w(col_i - 1, row - 1) {
                        x0 - d
                    } else {
                        x0
                    };
                    let xb = if !w(col_i + 1, row) {
                        x1 - d
                    } else if w(col_i + 1, row - 1) {
                        x1 + d
                    } else {
                        x1
                    };
                    s.line(xa, y0 + d, xb, y0 + d, r, col, alpha);
                }
                if !w(col_i, row + 1) {
                    let xa = if !w(col_i - 1, row) {
                        x0 + d
                    } else if w(col_i - 1, row + 1) {
                        x0 - d
                    } else {
                        x0
                    };
                    let xb = if !w(col_i + 1, row) {
                        x1 - d
                    } else if w(col_i + 1, row + 1) {
                        x1 + d
                    } else {
                        x1
                    };
                    s.line(xa, y1 - d, xb, y1 - d, r, col, alpha);
                }
                if !w(col_i - 1, row) {
                    let ya = if !w(col_i, row - 1) {
                        y0 + d
                    } else if w(col_i - 1, row - 1) {
                        y0 - d
                    } else {
                        y0
                    };
                    let yb = if !w(col_i, row + 1) {
                        y1 - d
                    } else if w(col_i - 1, row + 1) {
                        y1 + d
                    } else {
                        y1
                    };
                    s.line(x0 + d, ya, x0 + d, yb, r, col, alpha);
                }
                if !w(col_i + 1, row) {
                    let ya = if !w(col_i, row - 1) {
                        y0 + d
                    } else if w(col_i + 1, row - 1) {
                        y0 - d
                    } else {
                        y0
                    };
                    let yb = if !w(col_i, row + 1) {
                        y1 - d
                    } else if w(col_i + 1, row + 1) {
                        y1 + d
                    } else {
                        y1
                    };
                    s.line(x1 - d, ya, x1 - d, yb, r, col, alpha);
                }
            }
        }
    }

    fn draw_maze_background(s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);

        // Subtle arcade cabinet grid glow outside playfield
        let mut gx = (bx0 / 32.0).floor() * 32.0;
        while gx <= bx1 {
            s.line(gx, by0, gx, by1, 0.3, hex(0x0b1a3d), 0.35);
            gx += 32.0;
        }
        let mut gy = (by0 / 32.0).floor() * 32.0;
        while gy <= by1 {
            s.line(bx0, gy, bx1, gy, 0.3, hex(0x0b1a3d), 0.35);
            gy += 32.0;
        }

        // Playfield outer shadow & dark floor
        s.shadow(MAZE_X0 - 1.0, MAZE_Y0 - 1.0, MAZE_W + 2.0, MAZE_H + 2.0, 5.0, 6.0, C_WALL_GLOW, 0.25);
        s.rect(MAZE_X0, MAZE_Y0, MAZE_W, MAZE_H, 3.0, C_MAZE_BG, 1.0);

        // Fill dark navy wall cores cleanly inset from open corridors
        let w = Self::is_wall_contour;
        for row in 0..ROWS as i32 {
            for col_i in 0..COLS as i32 {
                if !w(col_i, row) {
                    continue;
                }
                let x0 = MAZE_X0 + col_i as f32 * TILE;
                let y0 = MAZE_Y0 + row as f32 * TILE;
                let fx0 = if !w(col_i - 1, row) { x0 + 2.2 } else { x0 };
                let fy0 = if !w(col_i, row - 1) { y0 + 2.2 } else { y0 };
                let fx1 = if !w(col_i + 1, row) { x0 + TILE - 2.2 } else { x0 + TILE };
                let fy1 = if !w(col_i, row + 1) { y0 + TILE - 2.2 } else { y0 + TILE };
                if fx1 > fx0 && fy1 > fy0 {
                    s.rect(fx0, fy0, fx1 - fx0, fy1 - fy0, 0.0, C_WALL_FILL, 1.0);
                }
            }
        }

        // Neon blue double-line wall contours
        Self::draw_wall_contour(s, 2.2, 1.8, C_WALL_GLOW, 0.30);
        Self::draw_wall_contour(s, 2.2, 0.95, C_WALL_OUTER, 1.0);
        Self::draw_wall_contour(s, 4.7, 0.72, C_WALL_INNER, 0.92);

        // Outer cabinet double-border around the maze perimeter (open at row 14 wrap tunnel)
        let fx0 = MAZE_X0 + 2.4;
        let fy0 = MAZE_Y0 + 2.4;
        let fx1 = MAZE_X0 + MAZE_W - 2.4;
        let fy1 = MAZE_Y0 + MAZE_H - 2.4;
        let tun_y0 = MAZE_Y0 + 14.0 * TILE + 2.2;
        let tun_y1 = MAZE_Y0 + 15.0 * TILE - 2.2;
        let segs = [
            (fx0, fy0, fx1, fy0),
            (fx0, fy1, fx1, fy1),
            (fx0, fy0, fx0, tun_y0),
            (fx0, tun_y1, fx0, fy1),
            (fx1, fy0, fx1, tun_y0),
            (fx1, tun_y1, fx1, fy1),
            // Tunnel portal lips
            (MAZE_X0, tun_y0, fx0, tun_y0),
            (MAZE_X0, tun_y1, fx0, tun_y1),
            (fx1, tun_y0, MAZE_X0 + MAZE_W, tun_y0),
            (fx1, tun_y1, MAZE_X0 + MAZE_W, tun_y1),
        ];
        for (ax, ay, bx, by) in segs {
            s.line(ax, ay, bx, by, 1.8, C_WALL_GLOW, 0.32);
            s.line(ax, ay, bx, by, 0.95, C_WALL_OUTER, 1.0);
        }

        // Ghost house double-line box (cols 10..=17, rows 12..=16)
        let hx0 = MAZE_X0 + 10.0 * TILE + 2.2;
        let hy0 = MAZE_Y0 + 12.0 * TILE + 2.2;
        let hw = 8.0 * TILE - 4.4;
        let hh = 5.0 * TILE - 4.4;
        s.rect(hx0, hy0, hw, hh, 3.0, C_WALL_FILL, 1.0);
        s.rect_outline(hx0, hy0, hw, hh, 3.0, 2.8, C_WALL_GLOW, 0.28);
        s.rect_outline(hx0, hy0, hw, hh, 3.0, 1.4, C_WALL_OUTER, 1.0);
        s.rect(hx0 + 4.0, hy0 + 4.0, hw - 8.0, hh - 8.0, 2.0, C_MAZE_BG, 1.0);
        s.rect_outline(hx0 + 3.2, hy0 + 3.2, hw - 6.4, hh - 6.4, 2.0, 1.2, C_WALL_INNER, 0.95);

        // Glowing pink ghost house gate across cols 13..=14 on row 12
        let gx0 = MAZE_X0 + 13.0 * TILE - 0.5;
        let gx1 = MAZE_X0 + 15.0 * TILE + 0.5;
        let gy = MAZE_Y0 + 12.0 * TILE + 4.2;
        s.rect(gx0 + 1.0, MAZE_Y0 + 12.0 * TILE + 1.5, gx1 - gx0 - 2.0, 6.0, 0.0, C_MAZE_BG, 1.0);
        s.line(gx0, gy, gx1, gy, 2.2, C_DOOR_PINK, 0.35);
        s.line(gx0, gy, gx1, gy, 1.2, C_DOOR_PINK, 0.95);
        s.line(gx0 + 1.0, gy, gx1 - 1.0, gy, 0.5, C_DOOR_CORE, 0.95);
    }

    fn draw_pellets(&self, s: &mut Screen) {
        let t_s = self.anim_ms as f32 / 1000.0;
        let pulse = 0.5 + 0.5 * (t_s * 6.5).sin();
        for r in 0..ROWS {
            for c in 0..COLS {
                let tile = self.s.grid[r * COLS + c];
                if tile == TILE_DOT {
                    let x = MAZE_X0 + (c as f32 + 0.5) * TILE;
                    let y = MAZE_Y0 + (r as f32 + 0.5) * TILE;
                    s.disc(x, y, 1.65, C_DOT, 0.95);
                } else if tile == TILE_POWER {
                    let x = MAZE_X0 + (c as f32 + 0.5) * TILE;
                    let y = MAZE_Y0 + (r as f32 + 0.5) * TILE;
                    let rad = 3.5 + 0.85 * pulse;
                    s.disc_grad(x, y, rad + 2.6, C_POWER_GLOW, C_MAZE_BG, 0.45 * (0.6 + 0.4 * pulse), 0.0);
                    s.disc(x, y, rad, C_POWER, 0.96);
                    s.disc(x - 0.8, y - 0.8, rad * 0.36, C_WHITE, 0.7);
                }
            }
        }
    }

    fn draw_fruit_icon(s: &mut Screen, x: f32, y: f32, level: u32, scale: f32) {
        let kind = fruit_kind_for_level(level);
        match kind {
            0 => {
                // Cherry
                s.line(
                    x - 2.4 * scale,
                    y + 1.2 * scale,
                    x + 0.5 * scale,
                    y - 4.4 * scale,
                    0.7 * scale,
                    hex(0x88cc44),
                    1.0,
                );
                s.line(
                    x + 2.4 * scale,
                    y + 1.5 * scale,
                    x + 0.5 * scale,
                    y - 4.4 * scale,
                    0.7 * scale,
                    hex(0x88cc44),
                    1.0,
                );
                s.disc(x - 2.4 * scale, y + 1.8 * scale, 2.7 * scale, C_RED, 1.0);
                s.disc(x + 2.4 * scale, y + 2.1 * scale, 2.7 * scale, hex(0xdd1828), 1.0);
                s.disc(x - 3.2 * scale, y + 0.9 * scale, 0.8 * scale, C_WHITE, 0.8);
                s.disc(x + 1.6 * scale, y + 1.2 * scale, 0.8 * scale, C_WHITE, 0.8);
            }
            1 => {
                // Strawberry
                s.poly(
                    &[
                        (x, y + 4.5 * scale),
                        (x - 3.6 * scale, y - 0.5 * scale),
                        (x - 2.2 * scale, y - 3.0 * scale),
                        (x + 2.2 * scale, y - 3.0 * scale),
                        (x + 3.6 * scale, y - 0.5 * scale),
                    ],
                    C_RED,
                    1.0,
                );
                s.rect(x - 2.6 * scale, y - 4.0 * scale, 5.2 * scale, 1.8 * scale, 0.8 * scale, C_GREEN, 1.0);
                s.disc(x - 1.2 * scale, y, 0.55 * scale, C_GOLD, 0.95);
                s.disc(x + 1.2 * scale, y + 0.6 * scale, 0.55 * scale, C_GOLD, 0.95);
                s.disc(x, y + 2.2 * scale, 0.55 * scale, C_GOLD, 0.95);
            }
            2 | 3 => {
                // Orange / Apple
                let c = if kind == 2 { hex(0xff8c1a) } else { hex(0xe82424) };
                s.disc(x, y + 0.6 * scale, 4.0 * scale, c, 1.0);
                s.line(x, y - 3.2 * scale, x + 0.8 * scale, y - 5.2 * scale, 0.8 * scale, hex(0x88cc44), 1.0);
                s.disc(x + 1.6 * scale, y - 3.8 * scale, 1.3 * scale, C_GREEN, 0.95);
                s.disc(x - 1.4 * scale, y - 0.8 * scale, 1.0 * scale, C_WHITE, 0.55);
            }
            4 => {
                // Melon
                s.disc(x, y + 0.4 * scale, 4.2 * scale, C_GREEN, 1.0);
                s.line(x, y - 3.6 * scale, x, y + 4.4 * scale, 0.6 * scale, hex(0x166828), 0.9);
                s.line(
                    x - 1.8 * scale,
                    y - 3.0 * scale,
                    x - 1.8 * scale,
                    y + 3.8 * scale,
                    0.5 * scale,
                    hex(0x166828),
                    0.8,
                );
                s.line(
                    x + 1.8 * scale,
                    y - 3.0 * scale,
                    x + 1.8 * scale,
                    y + 3.8 * scale,
                    0.5 * scale,
                    hex(0x166828),
                    0.8,
                );
            }
            5 => {
                // Galaxian
                s.tri(
                    (x, y - 4.4 * scale),
                    (x - 4.4 * scale, y + 3.2 * scale),
                    (x + 4.4 * scale, y + 3.2 * scale),
                    C_GOLD,
                    1.0,
                );
                s.tri(
                    (x, y - 1.5 * scale),
                    (x - 2.4 * scale, y + 3.2 * scale),
                    (x + 2.4 * scale, y + 3.2 * scale),
                    C_RED,
                    1.0,
                );
                s.disc(x, y - 3.6 * scale, 1.1 * scale, C_CYAN, 1.0);
            }
            6 => {
                // Bell
                s.poly(
                    &[
                        (x - 2.6 * scale, y - 3.2 * scale),
                        (x + 2.6 * scale, y - 3.2 * scale),
                        (x + 4.2 * scale, y + 2.6 * scale),
                        (x - 4.2 * scale, y + 2.6 * scale),
                    ],
                    C_GOLD,
                    1.0,
                );
                s.disc(x, y - 3.2 * scale, 2.6 * scale, C_GOLD, 1.0);
                s.disc(x, y + 3.2 * scale, 1.3 * scale, C_CYAN, 1.0);
            }
            _ => {
                // Key
                s.ring(x, y - 2.4 * scale, 2.6 * scale, 0.9 * scale, C_CYAN, 1.0);
                s.line(x, y + 0.2 * scale, x, y + 4.4 * scale, 0.9 * scale, C_WHITE, 1.0);
                s.line(x, y + 2.6 * scale, x + 2.2 * scale, y + 2.6 * scale, 0.7 * scale, C_WHITE, 1.0);
                s.line(x, y + 4.2 * scale, x + 2.2 * scale, y + 4.2 * scale, 0.7 * scale, C_WHITE, 1.0);
            }
        }
    }

    fn draw_pacman(&self, s: &mut Screen) {
        let px = MAZE_X0 + self.s.pac_x * TILE;
        let py = MAZE_Y0 + self.s.pac_y * TILE;
        let r = 5.4;

        if self.s.dying_ms > 0 {
            let t = 1.0 - (self.s.dying_ms as f32 / DYING_DURATION_MS as f32);
            let mouth = 0.45 + (PI - 0.46) * t;
            let rad = r * (1.0 - 0.35 * t * t);
            if rad > 0.3 && mouth < PI - 0.03 {
                s.sector(px, py, rad, -FRAC_PI_2 + mouth, -FRAC_PI_2 + TAU - mouth, C_PAC_YELLOW, 1.0);
            }
            return;
        }
        if self.s.over != 0 {
            return;
        }

        let base_ang = match self.s.pac_dir {
            DIR_RIGHT => 0.0,
            DIR_DOWN => FRAC_PI_2,
            DIR_LEFT => PI,
            _ => -FRAC_PI_2,
        };
        let mouth = 0.08 + 0.72 * (0.5 + 0.5 * self.s.mouth_phase.sin());
        s.disc_grad(px, py, r + 2.8, C_PAC_YELLOW, C_MAZE_BG, 0.22, 0.0);
        s.sector(px, py, r, base_ang + mouth, base_ang + TAU - mouth, C_PAC_YELLOW, 1.0);
        // Subtle specular eye/highlight opposite mouth
        let hi_ang = base_ang + PI * 0.72;
        s.disc(px + hi_ang.cos() * 2.2, py + hi_ang.sin() * 2.2, 1.35, C_PAC_HI, 0.55);
    }

    fn draw_ghost(&self, s: &mut Screen, idx: usize) {
        let g = self.s.ghosts[idx];
        let gx = MAZE_X0 + g.x * TILE;
        let gy = MAZE_Y0 + g.y * TILE;
        let r = 5.2;

        let t_s = self.anim_ms as f32 / 1000.0;
        let is_eaten = g.mode == GHOST_EATEN;
        let is_fright = !is_eaten && g.frightened != 0;

        // Flash blue/white in final ~2.38s (`50 / 21.0 * 1000` ms from `frame_6/DoAction.as`)
        let flash_white = is_fright && self.s.fright_ms <= 2380 && ((self.s.fright_ms / 220) % 2 == 0);

        if !is_eaten {
            let body_col = if is_fright {
                if flash_white {
                    C_FRIGHT_FLASH
                } else {
                    C_FRIGHT_BLUE
                }
            } else {
                match idx {
                    0 => C_BLINKY,
                    1 => C_PINKY,
                    2 => C_INKY,
                    _ => C_CLYDE,
                }
            };

            // Soft aura
            s.disc_grad(gx, gy, r + 3.0, body_col, C_MAZE_BG, 0.20, 0.0);
            // Rounded dome + lower skirt
            s.sector(gx, gy - 0.6, r, PI, TAU, body_col, 1.0);
            let wave = (t_s * 14.0 + idx as f32 * 1.4).sin() * 0.65;
            s.rect(gx - r, gy - 0.8, 2.0 * r, 4.4, 0.0, body_col, 1.0);
            // 3 wavy skirt scallops
            for k in -1..=1 {
                let sx = gx + k as f32 * (r * 0.66);
                let sy = gy + 3.6 + if k % 2 == 0 { wave } else { -wave };
                s.disc(sx, sy, 1.85, body_col, 1.0);
            }
            // Top rim highlight
            s.disc(gx - 1.5, gy - 2.7, 1.2, C_WHITE, if flash_white { 0.3 } else { 0.26 });
        }

        if is_fright {
            // Frightened face: small wide eyes + jagged wavy mouth
            let face_col = if flash_white { C_RED } else { C_EYE_WHITE };
            s.disc(gx - 1.9, gy - 1.1, 1.05, face_col, 0.96);
            s.disc(gx + 1.9, gy - 1.1, 1.05, face_col, 0.96);
            let pts = [
                (gx - 3.3, gy + 1.7),
                (gx - 2.0, gy + 0.9),
                (gx - 0.7, gy + 1.7),
                (gx + 0.7, gy + 0.9),
                (gx + 2.0, gy + 1.7),
                (gx + 3.3, gy + 0.9),
            ];
            s.polyline(&pts, false, 0.45, face_col, 0.95);
        } else {
            // Expressive directional white eyes + pupils
            let (dx, dy) = dir_delta(g.dir);
            let look_x = dx as f32 * 0.85;
            let look_y = dy as f32 * 0.85;
            for side in [-1.9f32, 1.9f32] {
                let ex = gx + side + look_x * 0.45;
                let ey = gy - 1.1 + look_y * 0.45;
                s.ellipse(ex, ey, 1.65, 2.0, C_EYE_WHITE, 1.0);
                s.disc(ex + look_x * 0.72, ey + look_y * 0.72, 0.92, C_PUPIL, 1.0);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar (y = 0..26, safe above MAZE_Y0 = 28)
        s.rect(6.0, 3.0, 316.0, 22.0, 5.0, C_HUD_BG, 0.86);
        s.rect_outline(6.0, 3.0, 316.0, 22.0, 5.0, 0.85, C_HUD_LINE, 0.85);

        let row = Self::controls_row();
        let right_edge = row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        let score_str = format!("SCORE {}", self.s.score);
        let lv_str = format!("LV {}", self.s.level);
        let dots_str = format!("DOTS {}", self.s.total_dots);
        s.text(&score_str, 14.0, 14.0, 10.2, C_WHITE, 1.0);
        s.text(&lv_str, 134.0, 14.0, 10.2, C_GOLD, 1.0);
        s.text_r(&dots_str, (right_edge - 12.0).min(314.0), 14.0, 9.6, C_CYAN, 1.0);

        // Bottom status strip (y = 401..420)
        s.rect(6.0, 402.0, STAGE_W - 12.0, 16.0, 4.0, C_HUD_BG, 0.82);
        s.rect_outline(6.0, 402.0, STAGE_W - 12.0, 16.0, 4.0, 0.75, C_HUD_LINE, 0.7);
        for i in 0..self.s.lives.min(5) {
            let lx = 20.0 + i as f32 * 14.0;
            s.sector(lx, 410.0, 4.6, 0.45, TAU - 0.45, C_PAC_YELLOW, 1.0);
        }
        let speed_lbl = if self.s.opt[0] == 1 { "FAST" } else { "NORMAL" };
        let speed_col = if self.s.opt[0] == 1 { C_CLYDE } else { C_MUTED };
        s.text_c(speed_lbl, STAGE_W * 0.5, 410.0, 8.8, speed_col, 0.95);

        Self::draw_fruit_icon(s, STAGE_W - 22.0, 410.0, self.s.level, 0.9);
        let f_name = FRUIT_NAMES[fruit_kind_for_level(self.s.level)];
        s.text_r(f_name, STAGE_W - 34.0, 410.0, 8.0, C_GOLD, 0.9);

        // Landscape wide side panels
        if vx0 < -50.0 {
            let px = vx0 + 12.0;
            let pw = (-vx0 - 10.0).min(118.0);
            if pw >= 74.0 {
                s.rect(px, 44.0, pw, 168.0, 7.0, C_HUD_BG, 0.84);
                s.rect_outline(px, 44.0, pw, 168.0, 7.0, 0.9, C_HUD_LINE, 0.8);
                s.text_c("GHOSTS", px + pw * 0.5, 58.0, 9.5, C_GOLD, 1.0);
                let roster = [("BLINKY", C_BLINKY), ("PINKY", C_PINKY), ("INKY", C_INKY), ("CLYDE", C_CLYDE)];
                for (i, (name, col)) in roster.iter().enumerate() {
                    let ry = 84.0 + i as f32 * 32.0;
                    s.disc(px + 18.0, ry, 5.2, *col, 1.0);
                    s.disc(px + 16.5, ry - 1.0, 1.2, C_EYE_WHITE, 1.0);
                    s.disc(px + 19.5, ry - 1.0, 1.2, C_EYE_WHITE, 1.0);
                    s.text(name, px + 30.0, ry, 8.5, *col, 0.96);
                }
            }
        }
        if vx1 > STAGE_W + 50.0 {
            let pw = (vx1 - STAGE_W - 10.0).min(118.0);
            let px = STAGE_W + 10.0;
            if pw >= 74.0 {
                s.rect(px, 44.0, pw, 168.0, 7.0, C_HUD_BG, 0.84);
                s.rect_outline(px, 44.0, pw, 168.0, 7.0, 0.9, C_HUD_LINE, 0.8);
                s.text_c("SCORING", px + pw * 0.5, 58.0, 9.5, C_CYAN, 1.0);
                let best_s = format!("BEST {}", self.best());
                let time_s = format!("TIME {}", wg::clock(self.s.elapsed_ms));
                let g_s = format!("CHOMP {}", self.s.ghosts_eaten);
                s.text(&best_s, px + 10.0, 84.0, 8.6, C_GOLD, 1.0);
                s.text(&time_s, px + 10.0, 108.0, 8.6, C_WHITE, 0.95);
                s.text(&g_s, px + 10.0, 132.0, 8.6, C_CYAN, 0.95);
                s.text("DOT  10", px + 10.0, 160.0, 8.0, C_DOT, 0.9);
                s.text("POWER 50", px + 10.0, 178.0, 8.0, C_POWER, 0.9);
                s.text("BLUE 200+", px + 10.0, 196.0, 8.0, C_WALL_HI, 0.9);
            }
        }

        // Portrait marquee & tactile D-pad below maze
        if vy0 < -36.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.1, C_WALL_OUTER, 0.45);
            s.text_c("PAC-MAZE ARCADE", STAGE_W * 0.5, -22.0, 14.0, C_PAC_YELLOW, 0.95);
        }
        if vy1 > STAGE_H + 54.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.1, C_WALL_OUTER, 0.45);
            let dcx = STAGE_W * 0.5;
            let dcy = STAGE_H + 74.0;
            let btns = [
                (dcx, dcy - 28.0, "U", DIR_UP),
                (dcx + 36.0, dcy, "R", DIR_RIGHT),
                (dcx, dcy + 28.0, "D", DIR_DOWN),
                (dcx - 36.0, dcy, "L", DIR_LEFT),
            ];
            for (bx, by, lbl, d) in btns {
                let active = self.s.pac_next_dir == d;
                let fill = if active { C_WALL_OUTER } else { C_HUD_BG };
                s.rect(bx - 16.0, by - 12.0, 32.0, 24.0, 6.0, fill, 0.88);
                s.rect_outline(bx - 16.0, by - 12.0, 32.0, 24.0, 6.0, 0.9, C_WALL_HI, 0.75);
                s.text_c(lbl, bx, by, 10.0, C_WHITE, 0.95);
            }
            s.text_c("SWIPE OR TAP PAD TO STEER", dcx, STAGE_H + 22.0, 8.8, C_MUTED, 0.95);
        }
    }
}

impl Game for PacMaze {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = PacMaze {
            s: Save::default(),
            eyes_flow: [-1; GRID_LEN],
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_ms: 0,
            hover_icon: None,
        };
        g.rebuild_flow();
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
        self.rebuild_flow();
        self.reset_actors();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_ms = 0;
        self.hover_icon = None;
        self.popups.push("READY!", MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 13.0, C_GOLD, 950);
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

        // Capture directional input (newly pressed priority, then held single direction)
        let dir_press = input.pressed & wg::DIRS;
        let dir_held = input.held & wg::DIRS;
        let d_src = if dir_press != 0 { dir_press } else { dir_held };
        if d_src & wg::UP != 0 {
            self.s.pac_next_dir = DIR_UP;
        } else if d_src & wg::RIGHT != 0 {
            self.s.pac_next_dir = DIR_RIGHT;
        } else if d_src & wg::DOWN != 0 {
            self.s.pac_next_dir = DIR_DOWN;
        } else if d_src & wg::LEFT != 0 {
            self.s.pac_next_dir = DIR_LEFT;
        }

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        // Level-clear flash transition
        if self.s.level_flash_ms > 0 {
            self.s.level_flash_ms = (self.s.level_flash_ms - dt_ms).max(0);
            if self.s.level_flash_ms == 0 {
                self.advance_next_level();
                return wg::EV_LEVEL;
            }
            return 0;
        }

        // Death collapse animation
        if self.s.dying_ms > 0 {
            self.s.dying_ms = (self.s.dying_ms - dt_ms).max(0);
            if self.s.dying_ms == 0 {
                if self.s.lives == 0 {
                    self.s.over = 1;
                    self.s.best = self.s.best.max(self.s.score);
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return wg::EV_GAMEOVER | wg::EV_LOSE;
                    }
                    return 0;
                }
                self.reset_actors();
                self.popups.push("READY!", MAZE_X0 + MAZE_W * 0.5, MAZE_Y0 + 17.5 * TILE, 12.5, C_GOLD, 850);
            }
            return 0;
        }

        // Brief hit-stop when chomping a frightened ghost
        if self.s.eat_pause_ms > 0 {
            self.s.eat_pause_ms = (self.s.eat_pause_ms - dt_ms).max(0);
            return 0;
        }

        // Frightened timer
        if self.s.fright_ms > 0 {
            self.s.fright_ms = (self.s.fright_ms - dt_ms).max(0);
            if self.s.fright_ms == 0 {
                self.s.fright_combo = 0;
                for g in &mut self.s.ghosts {
                    g.frightened = 0;
                }
            }
        }

        // Bonus fruit timer
        if self.s.fruit_active != 0 {
            self.s.fruit_ms = (self.s.fruit_ms - dt_ms).max(0);
            if self.s.fruit_ms == 0 {
                self.s.fruit_active = 0;
            }
        }

        self.update_wave_timer(dt_ms);

        // Substep movement cleanly (<= 8 ms per step) so tile centers & collisions never skip
        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_ms = dt_ms / substeps;
        let rem_ms = dt_ms % substeps;
        let mut ev = 0u32;

        for step_i in 0..substeps {
            let cur_ms = sub_ms + if step_i < rem_ms { 1 } else { 0 };
            let cur_s = cur_ms as f32 / 1000.0;
            ev |= self.step_pacman(cur_s);
            if self.s.level_flash_ms > 0 {
                break;
            }
            for g_idx in 0..4 {
                self.step_ghost(g_idx, cur_ms, cur_s);
            }
            ev |= self.check_collisions();
            if self.s.dying_ms > 0 || self.s.eat_pause_ms > 0 {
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
                // Portrait tactile D-pad check below maze
                if p.y > STAGE_H + 10.0 {
                    let dcx = STAGE_W * 0.5;
                    let dcy = STAGE_H + 74.0;
                    let dx = p.x - dcx;
                    let dy = p.y - dcy;
                    self.s.pac_next_dir = if dx.abs() >= dy.abs() {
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
                self.s.pac_next_dir = if dx.abs() >= dy.abs() {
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
            if self.s.ptr_active != 0 && self.s.ptr_dragged == 0 && self.s.over == 0 && p.inside && p.y >= MAZE_Y0 {
                let pac_sx = MAZE_X0 + self.s.pac_x * TILE;
                let pac_sy = MAZE_Y0 + self.s.pac_y * TILE;
                let dx = p.x - pac_sx;
                let dy = p.y - pac_sy;
                if dx.hypot(dy) >= 4.0 {
                    self.s.pac_next_dir = if dx.abs() >= dy.abs() {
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
        s.background(bg_key, Self::draw_maze_background);

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Optional bright white wall flash on level clear
            if self.s.level_flash_ms > 0 && ((self.s.level_flash_ms / 95) % 2 == 1) {
                Self::draw_wall_contour(s, 2.2, 1.0, C_WHITE, 0.9);
            }

            self.draw_pellets(s);

            if self.s.fruit_active != 0 {
                let fx = MAZE_X0 + FRUIT_X * TILE;
                let fy = MAZE_Y0 + FRUIT_Y * TILE;
                let bob = ((self.anim_ms as f32 / 1000.0) * 5.0).sin() * 1.1;
                s.disc_grad(fx, fy + bob, 8.0, C_GOLD, C_MAZE_BG, 0.25, 0.0);
                Self::draw_fruit_icon(s, fx, fy + bob, self.s.level, 1.15);
            }

            // Clip actors cleanly to maze bounds so horizontal wrap portals stay crisp
            s.set_clip(MAZE_X0 - 1.5, MAZE_Y0 - 1.5, MAZE_W + 3.0, MAZE_H + 3.0);
            self.draw_pacman(s);
            if self.s.dying_ms == 0 {
                for idx in 0..4 {
                    self.draw_ghost(s, idx);
                }
            }
            s.no_clip();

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
        false
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.total_dots as i32,
            1 => self.s.level as i32,
            2 => self.s.ghosts_eaten as i32,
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
        if self.s.gameover_emitted > 1
            || self.s.over > 1
            || self.s.extra_life_given > 1
            || self.s.pac_moved > 1
            || self.s.scatter_mode > 1
            || self.s.fruit_active > 1
            || self.s.fruit_spawned_mask > 3
            || self.s.ptr_active > 1
            || self.s.ptr_dragged > 1
        {
            return false;
        }
        if self.s.elapsed_ms < 0
            || self.s.level == 0
            || self.s.level > 999
            || self.s.lives > 5
            || (self.s.over == 0 && self.s.lives == 0 && self.s.dying_ms == 0)
            || self.s.level_dots > TOTAL_PELLETS
            || self.s.pac_dir >= 4
            || self.s.pac_next_dir >= 4
            || self.s.fright_combo > 4
            || self.s.wave_idx > 16
            || !(0..=5000).contains(&self.s.dying_ms)
            || !(0..=5000).contains(&self.s.eat_pause_ms)
            || !(0..=5000).contains(&self.s.level_flash_ms)
            || !(0..=30_000).contains(&self.s.fright_ms)
            || !(0..=60_000).contains(&self.s.wave_ms)
            || !(0..=30_000).contains(&self.s.fruit_ms)
        {
            return false;
        }
        let scalars = [self.s.pac_x, self.s.pac_y, self.s.mouth_phase, self.s.ptr_anchor_x, self.s.ptr_anchor_y];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=COLS as f32).contains(&self.s.pac_x) || !(0.5..=ROWS as f32 - 0.5).contains(&self.s.pac_y) {
            return false;
        }
        for g in &self.s.ghosts {
            if !g.x.is_finite() || !g.y.is_finite() {
                return false;
            }
            if !(0.0..=COLS as f32).contains(&g.x) || !(0.5..=ROWS as f32 - 0.5).contains(&g.y) {
                return false;
            }
            if g.dir >= 4
                || g.mode > GHOST_EATEN
                || g.frightened > 1
                || !(0..=60_000).contains(&g.pen_ms)
                || (g.bob_dir != -1 && g.bob_dir != 1)
            {
                return false;
            }
        }
        let mut remaining_pellets = 0u32;
        for r in 0..ROWS {
            for c in 0..COLS {
                let got = self.s.grid[r * COLS + c];
                if got > TILE_TUNNEL {
                    return false;
                }
                let expected = base_tile(c, r);
                match expected {
                    TILE_WALL | TILE_DOOR | TILE_PEN | TILE_TUNNEL | TILE_EMPTY => {
                        if got != expected {
                            return false;
                        }
                    }
                    TILE_DOT | TILE_POWER => {
                        if got != expected && got != TILE_EMPTY {
                            return false;
                        }
                        if got != TILE_EMPTY {
                            remaining_pellets += 1;
                        }
                    }
                    _ => return false,
                }
            }
        }
        if remaining_pellets + self.s.level_dots != TOTAL_PELLETS {
            return false;
        }

        self.s.ptr_active = 0;
        self.s.ptr_dragged = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.rebuild_flow();
        true
    }
}

wg::game!(PacMaze);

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
    fn init_and_normal_vs_fast_options() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        assert_eq!(wg_option(0, 0), 0);
        assert_eq!(wg_option(0, 99), 0); // out of range leaves current option
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // Move Left along row 23 in Normal mode
        for _ in 0..45 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let normal_dots = wg_stat(0);
        let normal_score = wg_score();
        assert!(normal_dots > 0, "expected Pac-Man to eat dots in Normal mode");
        assert!(normal_score >= (normal_dots as u32) * 10);

        // Now repeat identically in Fast mode
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        for _ in 0..45 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let fast_dots = wg_stat(0);
        let fast_score = wg_score();
        assert!(
            fast_dots > normal_dots && fast_score > normal_score,
            "Fast ({fast_dots} dots, {fast_score} pts) should outpace Normal ({normal_dots} dots, {normal_score} pts)"
        );
    }

    #[test]
    fn movement_dot_eating_power_pellet_and_eyes_bfs() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Navigate from (14.0, 23.5) -> LEFT to col 6 -> UP to row 20 -> LEFT to col 1 -> DOWN to energizer (1, 23)
        let mut saw_power_blip = false;
        let mut leg = 0u32;
        for _ in 0..320 {
            let btn = {
                let g = &WG_GAME.get().game.s;
                match leg {
                    0 => {
                        if g.pac_x <= 6.6 {
                            leg = 1;
                            wg::UP
                        } else {
                            wg::LEFT
                        }
                    }
                    1 => {
                        if g.pac_y <= 20.6 {
                            leg = 2;
                            wg::LEFT
                        } else {
                            wg::UP
                        }
                    }
                    2 => {
                        if g.pac_x <= 1.6 {
                            leg = 3;
                            wg::DOWN
                        } else {
                            wg::LEFT
                        }
                    }
                    _ => wg::DOWN,
                }
            };
            let ev = wg_frame(btn as i32, 16);
            if (ev & wg::EV_BLIP as i32) != 0 {
                saw_power_blip = true;
                break;
            }
        }
        assert!(saw_power_blip, "expected Pac-Man to reach bottom-left power pellet at (1, 23)");
        assert!(wg_score() >= 50);

        {
            let rt = WG_GAME.get();
            assert!(rt.game.s.fright_ms > 0, "power pellet should frighten ghosts");
            assert_eq!(rt.game.s.ghosts[0].frightened, 1);

            // Place frightened Blinky right in Pac-Man's path to verify 200 -> 400 combo + BFS eyes return
            rt.game.s.ghosts[0].x = rt.game.s.pac_x;
            rt.game.s.ghosts[0].y = rt.game.s.pac_y + 0.3;
            rt.game.s.ghosts[0].mode = GHOST_ACTIVE;
        }

        let ev = wg_frame(0, 16);
        assert_ne!(ev & wg::EV_HIT as i32, 0);
        assert_eq!(wg_stat(2), 1);

        let after_first_score = wg_score();
        {
            let rt = WG_GAME.get();
            assert_eq!(rt.game.s.ghosts[0].mode, GHOST_EATEN);
            assert_eq!(rt.game.s.fright_combo, 1);
            rt.game.s.eat_pause_ms = 0;
            rt.game.s.ghosts[1].x = rt.game.s.pac_x;
            rt.game.s.ghosts[1].y = rt.game.s.pac_y + 0.3;
            rt.game.s.ghosts[1].mode = GHOST_ACTIVE;
            rt.game.s.ghosts[1].frightened = 1;
        }
        wg_frame(0, 16);
        assert_eq!(wg_stat(2), 2);
        assert_eq!(wg_score() - after_first_score, 400);

        // Let Eaten Blinky return through the maze via bfs_flow + flow_step back to the ghost house
        let mut revived = false;
        for _ in 0..320 {
            wg_frame(0, 16);
            let mode = WG_GAME.get().game.s.ghosts[0].mode;
            if mode == GHOST_EXITING || mode == GHOST_ACTIVE {
                revived = true;
                break;
            }
        }
        assert!(revived, "Eaten eyes must follow bfs_flow/flow_step back into ghost house and revive");

        // Verify horizontal wrap tunnel traversal from (0.6, 14.5) -> LEFT -> wraps to col 27
        {
            let rt = WG_GAME.get();
            rt.game.s.pac_x = 0.6;
            rt.game.s.pac_y = 14.5;
            rt.game.s.pac_dir = DIR_LEFT;
            rt.game.s.pac_next_dir = DIR_LEFT;
            for g in &mut rt.game.s.ghosts {
                g.mode = GHOST_IN_PEN;
                g.pen_ms = 20_000;
            }
        }
        for _ in 0..10 {
            wg_frame(wg::LEFT as i32, 16);
        }
        assert!(WG_GAME.get().game.s.pac_x > 25.0, "expected horizontal wrap tunnel to col 27");

        // Verify clearing final pellet advances level and emits EV_LEVEL
        {
            let rt = WG_GAME.get();
            for cell in &mut rt.game.s.grid {
                if *cell == TILE_DOT || *cell == TILE_POWER {
                    *cell = TILE_EMPTY;
                }
            }
            rt.game.s.grid[23 * COLS + 12] = TILE_DOT;
            rt.game.s.level_dots = TOTAL_PELLETS - 1;
            rt.game.s.pac_x = 13.0;
            rt.game.s.pac_y = 23.5;
            rt.game.s.pac_dir = DIR_LEFT;
            rt.game.s.pac_next_dir = DIR_LEFT;
        }
        let mut saw_level = false;
        for _ in 0..60 {
            let ev = wg_frame(wg::LEFT as i32, 16);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                saw_level = true;
                break;
            }
        }
        assert!(saw_level, "clearing 244th pellet must emit EV_LEVEL");
        assert_eq!(wg_stat(1), 2);
    }

    #[test]
    fn losing_all_lives_emits_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(13);
        wg_resize(800, 600);

        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut gameover_hits = 0;

        for _ in 0..300 {
            {
                let rt = WG_GAME.get();
                if rt.game.s.over == 0 && rt.game.s.dying_ms == 0 {
                    // Steer Blinky directly onto Pac-Man to trigger life loss cleanly
                    rt.game.s.ghosts[0].mode = GHOST_ACTIVE;
                    rt.game.s.ghosts[0].frightened = 0;
                    rt.game.s.ghosts[0].x = rt.game.s.pac_x;
                    rt.game.s.ghosts[0].y = rt.game.s.pac_y;
                }
            }
            let ev = wg_frame(0, 16);
            if (ev & expected_over) != 0 {
                assert_eq!(ev, expected_over);
                gameover_hits += 1;
            }
        }

        assert_eq!(gameover_hits, 1, "expected EV_GAMEOVER | EV_LOSE exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::RIGHT as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        for _ in 0..35 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);

        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_dots = wg_stat(0);
        let saved_level = wg_stat(1);
        assert!(saved_score > 0 && saved_dots > 0);

        // Keep going LEFT to col 6 and UP to row 20 so more dots are eaten
        for _ in 0..45 {
            wg_frame(wg::LEFT as i32, 16);
        }
        for _ in 0..30 {
            wg_frame(wg::UP as i32, 16);
        }
        assert_ne!(wg_score(), saved_score);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_dots);
        assert_eq!(wg_stat(1), saved_level);

        // 0xFF corrupt save must fail cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must fail cleanly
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
        for _ in 0..20 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_swipe_restart_key_and_best_score() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(600) >= 600);

        // Swipe right inside maze to steer Right and eat dots along row 23
        let (sx0, sy0) = WG_GAME.get().screen.px(180.0, 250.0);
        let (sx1, sy1) = WG_GAME.get().screen.px(230.0, 250.0);
        wg_mouse(sx0 as i32, sy0 as i32, 1);
        wg_mouse(sx1 as i32, sy1 as i32, 1);
        wg_mouse(sx1 as i32, sy1 as i32, 0);
        for _ in 0..35 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert_eq!(WG_GAME.get().game.s.pac_dir, DIR_RIGHT);

        // Click top-right Restart icon button
        let (rx, ry) = WG_GAME.get().screen.px(HUD_RIGHT - controls::R, HUD_BTN_Y);
        wg_mouse(rx as i32, ry as i32, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(rx as i32, ry as i32, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // Eat dots again, then press R restart key
        for _ in 0..30 {
            wg_frame(wg::LEFT as i32, 16);
        }
        assert!(wg_score() > 0);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
    }
}
