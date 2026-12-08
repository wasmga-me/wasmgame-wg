//! Bubble Shooter — native `wasmgame-wg` port decoded from `bubble-shooter.swf`
//! (`flash/decoded/bubble-shooter/meta.json`, stage `800x600` @ 100 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/scripts/frame_1/DoAction.as`:
//!   - Arena & grid constants: `cB = 24` (border offset), `cD = 32` (bubble diameter),
//!     `cR = 16` (bubble radius), `cBR = 40` (ceiling snap y = `cB + cR`),
//!     `cDM = 24` / `cDMM = 576` (collision threshold), `cXNext = 40`, `cYNext = 552`,
//!     `cXCur = 296`, `cYCur = 552`, `vStartRC = 9` (9 initial bubble rows across `17` columns),
//!     playfield walls `[24, 584]` (`cB` to `cR + cD * 17 + cB`), `vDelta = 6` @ 100 fps (`600 px/s`).
//!   - `RColor()`: color culling — next/descending bubbles are sampled strictly from
//!     colors remaining alive on the board (`CC[i] > 0`).
//!   - `BRemoveCalc()` / `BRemove()`: connected same-color BFS popping clusters of `>= 3`.
//!   - `BFRemoveCalc()` / `_BFR()`: ceiling-anchored BFS from `row == 0` dropping any
//!     floating unanchored avalanche islands.
//!   - `SetLevel()` / `DecLevelStep()` / `MoveRowDown()`: 5-pip silver foul meter (`vLMax = 5`)
//!     consuming 1 pip per non-popping shot and descending a new ceiling row when empty.
//!   - `vDColor = 0xC0C0FF` (`ColorMake`) metallic periwinkle beveled frame palette.
//! - `scripts/scripts/frame_1/PlaceObject2_230_93/CLIPACTIONRECORD onClipEvent(mouseMove).as`
//!   & `mouseDown.as`: turret rotation clamped to `[-78, +78]` degrees around vertical,
//!   firing inside `[24, 584]` playfield bounds.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::grid::hex_neighbors;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Sprite, Transform};

const SAVE_VERSION: u32 = 0x4255_4201;

const STAGE_W: f32 = 800.0;
const STAGE_H: f32 = 600.0;

// Authentic Flash geometry (`cB = 24`, `cD = 32`, `cR = 16`, 17 columns)
const ARENA_X0: f32 = 24.0;
const ARENA_Y0: f32 = 24.0;
const COLS: usize = 17;
const ROWS: usize = 16; // rows 0..14 playable; settling on row 15 crosses DANGER_Y -> Lose
const GRID_CELLS: usize = COLS * ROWS;
const INITIAL_ROWS: usize = 9; // vStartRC = 9

const BUBBLE_R: f32 = 16.0;
const BUBBLE_D: f32 = 32.0;
const ROW_H: f32 = 27.712_813; // BUBBLE_R * sqrt(3): exact hex close-packing pitch
const ARENA_W: f32 = COLS as f32 * BUBBLE_D + BUBBLE_R; // 560.0 -> ARENA_X1 = 584.0
const ARENA_X1: f32 = ARENA_X0 + ARENA_W; // 584.0
const ARENA_Y1: f32 = 576.0;

const WALL_LEFT: f32 = ARENA_X0 + BUBBLE_R; // 40.0
const WALL_RIGHT: f32 = ARENA_X1 - BUBBLE_R; // 568.0
const CEILING_Y: f32 = ARENA_Y0 + BUBBLE_R; // 40.0 (`cBR = 40`)
const DANGER_Y: f32 = 452.0; // bottom danger line above cannon lane

const CANNON_X: f32 = (ARENA_X0 + ARENA_X1) * 0.5; // 304.0 centered in well
const CANNON_Y: f32 = 538.0;
const NEXT_X: f32 = 56.0;
const NEXT_Y: f32 = 540.0;
const FOUL_START_X: f32 = 106.0;
const FOUL_STEP_X: f32 = 24.0;
const FOUL_Y: f32 = 540.0;

const MAX_AIM_RAD: f32 = 78.0 * PI / 180.0;
const AIM_SPEED: f32 = 1.65; // rad/s for keyboard LEFT/RIGHT
const SHOT_SPEED: f32 = 720.0; // slightly snappier than Flash vDelta=6 @ 100fps (600 px/s)
const HIT_DIST: f32 = 26.8; // allows threading 1-bubble hex gaps cleanly while hitting contacts
const HIT_DIST_SQ: f32 = HIT_DIST * HIT_DIST;
const SUBSTEP_MAX_PX: f32 = 2.5;

const FOUL_MAX: u32 = 5; // vLMax = 5 silver pips
const MAX_COLORS: usize = 8;
const MAX_DROPS: usize = 128;

const SPRITE_SIZE: f32 = 36.0;
const SPRITE_HALF: f32 = 18.0;

const HUD_RIGHT: f32 = 782.0;
const HUD_BTN_Y: f32 = 30.0;

// Palette anchored to `flash/decoded/bubble-shooter/meta.json` & `vDColor = 0xC0C0FF`
const C_BG_TOP: u32 = hex(0x090e20);
const C_BG_BOT: u32 = hex(0x141d3c);
const C_WELL_TOP: u32 = hex(0x0d1630);
const C_WELL_BOT: u32 = hex(0x16244b);
const C_WELL_GRID: u32 = hex(0x25386b);
const C_FRAME_BASE: u32 = hex(0x6c76a8);
const C_FRAME_PERI: u32 = hex(0xc0c0ff); // Flash vDColor = 12632319
const C_FRAME_HI: u32 = hex(0xe8e8ff);
const C_FRAME_DARK: u32 = hex(0x3a436e);
const C_PANEL_BG: u32 = hex(0x101833);
const C_PANEL_LINE: u32 = hex(0x4c5a8a);
const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffd166);
const C_MUTED: u32 = hex(0x9fb0d9);
const C_DANGER: u32 = hex(0xff3b52);
const C_FOUL_WARN: u32 = hex(0xff9f43);
const C_WIN_GREEN: u32 = hex(0x38e58c);

// Glossy 3D bubble palette: (light_core, mid_body, dark_rim)
const BUBBLE_PALETTE: [(u32, u32, u32); MAX_COLORS] = [
    (hex(0x6699ff), hex(0x1a56f0), hex(0x092488)), // 1: Royal Blue (#0000ff)
    (hex(0x6cf46c), hex(0x1ec81e), hex(0x086812)), // 2: Emerald Green (#1ec81e)
    (hex(0x88ffff), hex(0x00d4e6), hex(0x006678)), // 3: Electric Cyan (#00ffff)
    (hex(0xffff88), hex(0xf2d400), hex(0x947000)), // 4: Bright Yellow (#ffff00)
    (hex(0xff7474), hex(0xee1c26), hex(0x860810)), // 5: Ruby Red (#ff0000)
    (hex(0xf282ff), hex(0xc422ec), hex(0x640982)), // 6: Vivid Magenta/Purple
    (hex(0xffbd66), hex(0xff7800), hex(0x963a00)), // 7: Amber Orange (8-color mode)
    (hex(0xff99ce), hex(0xf23892), hex(0x860d4c)), // 8: Hot Rose (8-color mode)
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub color: u32,
    pub active: u32,
}
unsafe impl Plain for Shot {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub popped: u32,
    pub shots: u32,
    pub elapsed_ms: i32,
    pub row_parity: u32,
    pub foul_pips: u32,
    pub cur_col: u32,
    pub next_col: u32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub aim_angle: f32,
    pub shot: Shot,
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
            popped: 0,
            shots: 0,
            elapsed_ms: 0,
            row_parity: 0,
            foul_pips: FOUL_MAX,
            cur_col: 1,
            next_col: 1,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            aim_angle: 0.0,
            shot: Shot::default(),
            grid: [0; GRID_CELLS],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct FallingBubble {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color: u32,
    active: bool,
}

pub struct BubbleShooter {
    s: Save,
    fx: Particles<192>,
    popups: Popups<8>,
    shake: Shake,
    drops: [FallingBubble; MAX_DROPS],
    bubble_sprites: [Sprite; MAX_COLORS],
    pip_sprite: Sprite,
    aim_phase: f32,
    pulse_phase: f32,
    drop_offset: f32,
    ceiling_flash: f32,
    fire_queued: bool,
    hover_icon: Option<Icon>,
}

impl Default for BubbleShooter {
    fn default() -> Self {
        Self::new()
    }
}

impl BubbleShooter {
    fn num_colors(&self) -> u32 {
        if self.s.opt[0] == 1 {
            8
        } else {
            6
        }
    }

    #[inline]
    fn odd_right(&self) -> bool {
        (self.s.row_parity & 1) == 0
    }

    #[inline]
    fn cell_center(&self, col: usize, row: usize) -> (f32, f32) {
        let shift_right = ((row & 1) != 0) == self.odd_right();
        let x = ARENA_X0 + BUBBLE_R + col as f32 * BUBBLE_D + if shift_right { BUBBLE_R } else { 0.0 };
        let y = ARENA_Y0 + BUBBLE_R + row as f32 * ROW_H;
        (x, y)
    }

    #[inline]
    fn cell(&self, col: usize, row: usize) -> u8 {
        self.s.grid[row * COLS + col]
    }

    #[inline]
    fn set_cell(&mut self, col: usize, row: usize, val: u8) {
        self.s.grid[row * COLS + col] = val;
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn board_count(&self) -> usize {
        self.s.grid.iter().filter(|&&c| c != 0).count()
    }

    fn color_counts(&self) -> [u32; MAX_COLORS] {
        let mut counts = [0u32; MAX_COLORS];
        let max_col = self.num_colors() as u8;
        for &c in &self.s.grid {
            if c >= 1 && c <= max_col {
                counts[(c - 1) as usize] += 1;
            }
        }
        counts
    }

    fn pick_board_color(&mut self) -> u32 {
        let counts = self.color_counts();
        let max_c = self.num_colors() as usize;
        let mut alive = [0u32; MAX_COLORS];
        let mut n = 0usize;
        for (i, &cnt) in counts[..max_c].iter().enumerate() {
            if cnt > 0 {
                alive[n] = (i + 1) as u32;
                n += 1;
            }
        }
        if n == 0 {
            return 1;
        }
        alive[self.s.rng.below(n as u32) as usize]
    }

    fn advance_queue(&mut self) {
        if self.board_count() == 0 {
            return;
        }
        let counts = self.color_counts();
        let max_c = self.num_colors();
        let next_alive = self.s.next_col >= 1 && self.s.next_col <= max_c && counts[(self.s.next_col - 1) as usize] > 0;
        self.s.cur_col = if next_alive { self.s.next_col } else { self.pick_board_color() };
        self.s.next_col = self.pick_board_color();
    }

    fn aim_from_pointer(&mut self, px: f32, py: f32) {
        if self.s.over != 0 {
            return;
        }
        if px < ARENA_X0 - 24.0 || px > ARENA_X1 + 24.0 || py < ARENA_Y0 - 12.0 || py >= CANNON_Y - 8.0 {
            return;
        }
        let dx = px - CANNON_X;
        let dy = (CANNON_Y - py).max(8.0);
        self.s.aim_angle = dx.atan2(dy).clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
    }

    fn fire_shot(&mut self) -> u32 {
        if self.s.over != 0 || self.s.shot.active != 0 {
            return 0;
        }
        if self.s.cur_col == 0 || self.s.cur_col > self.num_colors() {
            self.s.cur_col = self.pick_board_color();
        }
        let ang = self.s.aim_angle.clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
        let dir_x = ang.sin();
        let dir_y = -ang.cos();
        self.s.shot = Shot {
            x: CANNON_X + dir_x * 16.0,
            y: CANNON_Y + dir_y * 16.0,
            vx: dir_x * SHOT_SPEED,
            vy: dir_y * SHOT_SPEED,
            color: self.s.cur_col,
            active: 1,
        };
        self.s.shots = self.s.shots.saturating_add(1);
        let c = BUBBLE_PALETTE[(self.s.cur_col - 1) as usize].0;
        self.fx.burst(&mut self.s.rng, CANNON_X + dir_x * 22.0, CANNON_Y + dir_y * 22.0, 6, 85.0, 2.8, 220, c, 0.0);
        wg::EV_BLIP
    }

    fn has_occupied_neighbor(&self, col: usize, row: usize) -> bool {
        let odd_right = self.odd_right();
        for (nc, nr) in hex_neighbors(col as i32, row as i32, odd_right) {
            if nc >= 0 && nc < COLS as i32 && nr >= 0 && nr < ROWS as i32 && self.cell(nc as usize, nr as usize) != 0 {
                return true;
            }
        }
        false
    }

    fn find_snap_cell(&self, x: f32, y: f32, hit_ceiling: bool) -> Option<(usize, usize)> {
        let odd_right = self.odd_right();
        let mut best: Option<(usize, usize)> = None;
        let mut best_d2 = f32::MAX;

        let mut consider = |c: i32, r: i32| {
            if c < 0 || c >= COLS as i32 || r < 0 || r >= ROWS as i32 {
                return;
            }
            let (uc, ur) = (c as usize, r as usize);
            if self.cell(uc, ur) != 0 {
                return;
            }
            let (cx, cy) = self.cell_center(uc, ur);
            let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            if d2 < best_d2 {
                best_d2 = d2;
                best = Some((uc, ur));
            }
        };

        if hit_ceiling || y <= CEILING_Y + BUBBLE_R * 0.75 {
            for c in 0..COLS as i32 {
                consider(c, 0);
            }
        }

        let search_r2 = (BUBBLE_D + 6.0) * (BUBBLE_D + 6.0);
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.cell(c, r) == 0 {
                    continue;
                }
                let (cx, cy) = self.cell_center(c, r);
                let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                if d2 <= search_r2 {
                    for (nc, nr) in hex_neighbors(c as i32, r as i32, odd_right) {
                        consider(nc, nr);
                    }
                }
            }
        }

        if best.is_some() {
            return best;
        }

        // Fallback: nearest empty cell that is anchored to ceiling or an occupied bubble
        for r in 0..ROWS {
            for c in 0..COLS {
                if self.cell(c, r) == 0 && (r == 0 || self.has_occupied_neighbor(c, r)) {
                    let (cx, cy) = self.cell_center(c, r);
                    let d2 = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = Some((c, r));
                    }
                }
            }
        }
        best
    }

    fn bfs_same_color(&self, start_c: usize, start_r: usize, color: u8) -> Vec<(usize, usize)> {
        let mut visited = [false; GRID_CELLS];
        let mut queue = Vec::with_capacity(32);
        if color == 0 || self.cell(start_c, start_r) != color {
            return queue;
        }
        let odd_right = self.odd_right();
        visited[start_r * COLS + start_c] = true;
        queue.push((start_c, start_r));
        let mut head = 0usize;
        while head < queue.len() {
            let (c, r) = queue[head];
            head += 1;
            for (nc, nr) in hex_neighbors(c as i32, r as i32, odd_right) {
                if nc >= 0 && nc < COLS as i32 && nr >= 0 && nr < ROWS as i32 {
                    let (uc, ur) = (nc as usize, nr as usize);
                    let idx = ur * COLS + uc;
                    if !visited[idx] && self.s.grid[idx] == color {
                        visited[idx] = true;
                        queue.push((uc, ur));
                    }
                }
            }
        }
        queue
    }

    fn collect_unanchored(&self) -> Vec<(usize, usize)> {
        let mut anchored = [false; GRID_CELLS];
        let mut queue = Vec::with_capacity(GRID_CELLS);
        let odd_right = self.odd_right();
        for c in 0..COLS {
            if self.cell(c, 0) != 0 {
                anchored[c] = true;
                queue.push((c, 0usize));
            }
        }
        let mut head = 0usize;
        while head < queue.len() {
            let (c, r) = queue[head];
            head += 1;
            for (nc, nr) in hex_neighbors(c as i32, r as i32, odd_right) {
                if nc >= 0 && nc < COLS as i32 && nr >= 0 && nr < ROWS as i32 {
                    let (uc, ur) = (nc as usize, nr as usize);
                    let idx = ur * COLS + uc;
                    if !anchored[idx] && self.s.grid[idx] != 0 {
                        anchored[idx] = true;
                        queue.push((uc, ur));
                    }
                }
            }
        }
        let mut floating = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                let idx = r * COLS + c;
                if self.s.grid[idx] != 0 && !anchored[idx] {
                    floating.push((c, r));
                }
            }
        }
        floating
    }

    fn spawn_drop_bubble(&mut self, x: f32, y: f32, color: u32) {
        let slot = self.drops.iter().position(|d| !d.active).unwrap_or(0);
        self.drops[slot] = FallingBubble {
            x,
            y,
            vx: (self.s.rng.float() - 0.5) * 110.0,
            vy: -35.0 - self.s.rng.float() * 45.0,
            color,
            active: true,
        };
    }

    fn descend_row(&mut self) {
        // Shift existing rows down by 1; toggle row_parity so every existing bubble
        // preserves its exact horizontal world X position and hex_neighbors remains exact.
        for r in (1..ROWS).rev() {
            let dst_off = r * COLS;
            let src_off = (r - 1) * COLS;
            self.s.grid.copy_within(src_off..src_off + COLS, dst_off);
        }
        self.s.row_parity ^= 1;

        // Fill new top row (row 0) strictly from colors currently alive on the board
        let mut counts = [0u32; MAX_COLORS];
        let max_c = self.num_colors() as usize;
        for r in 1..ROWS {
            for c in 0..COLS {
                let col = self.cell(c, r);
                if col >= 1 && (col as usize) <= max_c {
                    counts[(col - 1) as usize] += 1;
                }
            }
        }
        let mut alive = [0u8; MAX_COLORS];
        let mut n_alive = 0usize;
        for (i, &cnt) in counts[..max_c].iter().enumerate() {
            if cnt > 0 {
                alive[n_alive] = (i + 1) as u8;
                n_alive += 1;
            }
        }
        for c in 0..COLS {
            let chosen = if n_alive > 0 {
                alive[self.s.rng.below(n_alive as u32) as usize]
            } else {
                (self.s.rng.below(self.num_colors()) + 1) as u8
            };
            self.set_cell(c, 0, chosen);
        }

        self.drop_offset = -ROW_H;
        self.ceiling_flash = 1.0;
    }

    fn danger_line_crossed(&self) -> bool {
        for r in 0..ROWS {
            let (_, cy) = self.cell_center(0, r);
            if cy + BUBBLE_R > DANGER_Y {
                for c in 0..COLS {
                    if self.cell(c, r) != 0 {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn resolve_landing(&mut self, col: usize, row: usize, color: u8) -> u32 {
        self.set_cell(col, row, color);
        let mut events = 0u32;

        let cluster = self.bfs_same_color(col, row, color);
        if cluster.len() >= 3 {
            events |= wg::EV_HIT;
            let mut sum_x = 0.0f32;
            let mut sum_y = 0.0f32;
            let pal = BUBBLE_PALETTE[(color as usize).saturating_sub(1).min(MAX_COLORS - 1)];
            for &(pc, pr) in &cluster {
                self.set_cell(pc, pr, 0);
                let (px, py) = self.cell_center(pc, pr);
                sum_x += px;
                sum_y += py;
                self.fx.burst(&mut self.s.rng, px, py, 10, 145.0, 4.2, 420, pal.0, 120.0);
                self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 6.0, 24.0, C_WHITE, 0.85, 220, true);
            }
            let n_pop = cluster.len() as u32;
            let pts = n_pop * 10;
            self.s.popped = self.s.popped.saturating_add(n_pop);
            self.s.score = self.s.score.saturating_add(pts);
            let cx = sum_x / n_pop as f32;
            let cy = sum_y / n_pop as f32;
            let lbl = format!("+{pts}");
            self.popups.push(&lbl, cx, cy - 8.0, 14.0, pal.0, 750);
            if n_pop >= 5 {
                self.shake.trigger(4.2, 220);
            }

            // Avalanche check: drop any bubbles no longer anchored to row 0
            let floating = self.collect_unanchored();
            if !floating.is_empty() {
                let mut fsum_x = 0.0f32;
                let mut fsum_y = 0.0f32;
                let n_drop = floating.len() as u32;
                for &(fc, fr) in &floating {
                    let fcol = self.cell(fc, fr);
                    self.set_cell(fc, fr, 0);
                    let (fx_x, fx_y) = self.cell_center(fc, fr);
                    fsum_x += fx_x;
                    fsum_y += fx_y;
                    self.spawn_drop_bubble(fx_x, fx_y, fcol as u32);
                    let fpal = BUBBLE_PALETTE[(fcol as usize).saturating_sub(1).min(MAX_COLORS - 1)];
                    self.fx.burst(&mut self.s.rng, fx_x, fx_y, 5, 80.0, 3.0, 320, fpal.0, 40.0);
                }
                let drop_pts = n_drop * 20;
                self.s.popped = self.s.popped.saturating_add(n_drop);
                self.s.score = self.s.score.saturating_add(drop_pts);
                let ax = (fsum_x / n_drop as f32).clamp(ARENA_X0 + 70.0, ARENA_X1 - 70.0);
                let ay = (fsum_y / n_drop as f32).clamp(ARENA_Y0 + 30.0, DANGER_Y - 30.0);
                self.popups.push("AVALANCHE!", ax, ay - 12.0, 15.0, C_GOLD, 950);
                let dlbl = format!("+{drop_pts}");
                self.popups.push(&dlbl, ax, ay + 8.0, 12.5, C_WHITE, 850);
                self.shake.trigger(5.5, 280);
            }

            self.s.best = self.s.best.max(self.s.score);

            // Check Win (all board bubbles cleared)
            if self.board_count() == 0 {
                self.s.won = 1;
                self.s.over = 1;
                self.s.gameover_emitted = 1;
                self.s.best = self.s.best.max(self.s.score);
                for k in 0..6 {
                    let bx = ARENA_X0 + 70.0 + k as f32 * 82.0;
                    let pal = BUBBLE_PALETTE[k % MAX_COLORS].0;
                    self.fx.burst(&mut self.s.rng, bx, 180.0, 16, 175.0, 4.5, 700, pal, 180.0);
                }
                self.popups.push("BOARD CLEARED!", CANNON_X, 210.0, 18.0, C_WIN_GREEN, 1400);
                return events | wg::EV_WIN | wg::EV_GAMEOVER;
            }
        } else {
            // Non-popping shot consumes 1 foul pip; when empty, descend a new ceiling row
            let (sx, sy) = self.cell_center(col, row);
            self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, BUBBLE_R * 0.85, BUBBLE_R * 1.35, C_WHITE, 0.55, 160, true);
            self.s.foul_pips = self.s.foul_pips.saturating_sub(1);
            if self.s.foul_pips == 0 {
                self.descend_row();
                self.s.foul_pips = FOUL_MAX;
                self.shake.trigger(4.5, 240);
                self.popups.push("CEILING DROP!", CANNON_X, ARENA_Y0 + 48.0, 14.0, C_FOUL_WARN, 900);
            }
            if !self.danger_line_crossed() {
                events |= wg::EV_BLIP;
            }
        }

        // Check Lose (any bubble settled at or below bottom danger line)
        if self.danger_line_crossed() {
            self.s.won = 0;
            self.s.over = 1;
            self.s.gameover_emitted = 1;
            self.s.best = self.s.best.max(self.s.score);
            self.shake.trigger(7.5, 420);
            self.popups.push("GAME OVER", CANNON_X, DANGER_Y - 24.0, 17.0, C_DANGER, 1300);
            return events | wg::EV_GAMEOVER | wg::EV_LOSE;
        }

        self.advance_queue();
        events
    }

    fn step_shot(&mut self, dt_s: f32) -> u32 {
        if self.s.shot.active == 0 {
            return 0;
        }
        let speed = self.s.shot.vx.hypot(self.s.shot.vy).max(1.0);
        let total_dist = speed * dt_s;
        let substeps = (total_dist / SUBSTEP_MAX_PX).ceil().clamp(1.0, 32.0) as usize;
        let sub_dt = dt_s / substeps as f32;
        let mut events = 0u32;

        for _ in 0..substeps {
            let mut nx = self.s.shot.x + self.s.shot.vx * sub_dt;
            let ny = self.s.shot.y + self.s.shot.vy * sub_dt;

            let mut bounced = false;
            while nx < WALL_LEFT || nx > WALL_RIGHT {
                if nx < WALL_LEFT {
                    nx = WALL_LEFT + (WALL_LEFT - nx);
                    self.s.shot.vx = self.s.shot.vx.abs();
                    bounced = true;
                } else if nx > WALL_RIGHT {
                    nx = WALL_RIGHT - (nx - WALL_RIGHT);
                    self.s.shot.vx = -self.s.shot.vx.abs();
                    bounced = true;
                }
            }
            if bounced {
                events |= wg::EV_BLIP;
                let wx = if self.s.shot.vx > 0.0 { ARENA_X0 + 2.0 } else { ARENA_X1 - 2.0 };
                self.fx.burst(&mut self.s.rng, wx, ny, 5, 70.0, 2.5, 180, C_FRAME_PERI, 0.0);
            }

            let hit_ceiling = ny <= CEILING_Y;
            let mut hit_bubble = false;
            if !hit_ceiling {
                'scan: for r in 0..ROWS {
                    let (_, cy) = self.cell_center(0, r);
                    if (ny - cy).abs() > HIT_DIST + 1.0 {
                        continue;
                    }
                    for c in 0..COLS {
                        if self.cell(c, r) == 0 {
                            continue;
                        }
                        let (cx, cy) = self.cell_center(c, r);
                        let dx = nx - cx;
                        let dy = ny - cy;
                        if dx * dx + dy * dy < HIT_DIST_SQ {
                            hit_bubble = true;
                            break 'scan;
                        }
                    }
                }
            }

            if hit_ceiling || hit_bubble {
                let clamp_x = nx.clamp(WALL_LEFT, WALL_RIGHT);
                let clamp_y = ny.max(CEILING_Y);
                let shot_col = self.s.shot.color as u8;
                self.s.shot.active = 0;
                if let Some((sc, sr)) = self.find_snap_cell(clamp_x, clamp_y, hit_ceiling) {
                    events |= self.resolve_landing(sc, sr, shot_col);
                }
                return events;
            }

            self.s.shot.x = nx;
            self.s.shot.y = ny;
        }
        events
    }

    fn compute_aim_path(&self) -> ([(f32, f32); 5], usize, Option<(usize, usize)>) {
        let mut pts = [(0.0f32, 0.0f32); 5];
        let mut n_pts = 0usize;
        let ang = self.s.aim_angle.clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
        let mut x = CANNON_X;
        let mut y = CANNON_Y;
        let mut vx = ang.sin();
        let vy = -ang.cos();
        pts[0] = (x, y);
        n_pts += 1;

        let step = 3.0f32;
        let max_steps = 460;
        let mut bounces = 0usize;
        let mut target = None;

        for _ in 0..max_steps {
            let mut nx = x + vx * step;
            let ny = y + vy * step;
            if nx < WALL_LEFT || nx > WALL_RIGHT {
                if nx < WALL_LEFT {
                    let t = ((WALL_LEFT - x) / (nx - x).min(-1e-5)).clamp(0.0, 1.0);
                    let by = y + (ny - y) * t;
                    if n_pts < pts.len() {
                        pts[n_pts] = (WALL_LEFT, by);
                        n_pts += 1;
                    }
                    nx = WALL_LEFT + (WALL_LEFT - nx);
                    vx = vx.abs();
                } else {
                    let t = ((WALL_RIGHT - x) / (nx - x).max(1e-5)).clamp(0.0, 1.0);
                    let by = y + (ny - y) * t;
                    if n_pts < pts.len() {
                        pts[n_pts] = (WALL_RIGHT, by);
                        n_pts += 1;
                    }
                    nx = WALL_RIGHT - (nx - WALL_RIGHT);
                    vx = -vx.abs();
                }
                bounces += 1;
                if bounces > 2 {
                    if n_pts < pts.len() {
                        pts[n_pts] = (nx, ny);
                        n_pts += 1;
                    }
                    break;
                }
            }

            let hit_ceiling = ny <= CEILING_Y;
            let mut hit_bubble = false;
            if !hit_ceiling {
                'scan: for r in 0..ROWS {
                    let (_, cy) = self.cell_center(0, r);
                    if (ny - cy).abs() > HIT_DIST + 1.0 {
                        continue;
                    }
                    for c in 0..COLS {
                        if self.cell(c, r) == 0 {
                            continue;
                        }
                        let (cx, cy) = self.cell_center(c, r);
                        let dx = nx - cx;
                        let dy = ny - cy;
                        if dx * dx + dy * dy < HIT_DIST_SQ {
                            hit_bubble = true;
                            break 'scan;
                        }
                    }
                }
            }

            x = nx;
            y = ny;
            if hit_ceiling || hit_bubble {
                if n_pts < pts.len() {
                    pts[n_pts] = (x, y.max(CEILING_Y));
                    n_pts += 1;
                }
                target = self.find_snap_cell(x.clamp(WALL_LEFT, WALL_RIGHT), y.max(CEILING_Y), hit_ceiling);
                break;
            }
        }
        (pts, n_pts, target)
    }

    fn draw_glossy_bubble(s: &mut Screen, cx: f32, cy: f32, r: f32, light: u32, body: u32, dark: u32) {
        s.disc(cx + 0.8, cy + 1.2, r * 0.96, hex(0x050914), 0.36);
        s.disc(cx, cy, r - 0.3, dark, 1.0);
        s.disc_grad(cx - r * 0.14, cy - r * 0.16, r * 0.90, light, body, 1.0, 1.0);
        s.arc(cx, cy, r * 0.72, 0.25, 1.35, r * 0.09, light, 0.42);
        s.arc(cx, cy, r * 0.62, -2.55, -1.65, r * 0.12, C_WHITE, 0.50);
        s.ellipse(cx - r * 0.33, cy - r * 0.36, r * 0.23, r * 0.14, C_WHITE, 0.88);
        s.disc(cx - r * 0.15, cy - r * 0.50, r * 0.08, C_WHITE, 0.92);
        s.ring(cx, cy, r - 0.25, 0.65, dark, 0.70);
    }

    fn ensure_sprites(&mut self, s: &mut Screen) {
        for i in 0..MAX_COLORS {
            let (light, body, dark) = BUBBLE_PALETTE[i];
            let key = (i as u32) + 1;
            s.sprite_make_alpha(&mut self.bubble_sprites[i], key, 0.0, 0.0, SPRITE_SIZE, SPRITE_SIZE, |s| {
                Self::draw_glossy_bubble(s, SPRITE_HALF, SPRITE_HALF, BUBBLE_R, light, body, dark);
            });
        }
        s.sprite_make_alpha(&mut self.pip_sprite, 99, 0.0, 0.0, 22.0, 22.0, |s| {
            Self::draw_glossy_bubble(s, 11.0, 11.0, 9.2, hex(0xe8eefc), hex(0x8e9bb8), hex(0x46506b));
        });
    }

    fn draw_bubble_sprite(&self, s: &mut Screen, cx: f32, cy: f32, color: u32) {
        if color >= 1 && (color as usize) <= MAX_COLORS {
            s.sprite(&self.bubble_sprites[(color - 1) as usize], cx - SPRITE_HALF, cy - SPRITE_HALF);
        }
    }

    fn draw_aim_preview(&self, s: &mut Screen) {
        if self.s.over != 0 || self.s.shot.active != 0 {
            return;
        }
        let (pts, n_pts, target) = self.compute_aim_path();
        if n_pts < 2 {
            return;
        }
        let col_idx = (self.s.cur_col as usize).saturating_sub(1).min(MAX_COLORS - 1);
        let dot_col = BUBBLE_PALETTE[col_idx].0;
        let spacing = 14.0f32;
        let mut cursor = self.aim_phase * spacing;
        let mut traveled = 0.0f32;

        for seg in 0..(n_pts - 1) {
            let (ax, ay) = pts[seg];
            let (bx, by) = pts[seg + 1];
            let dx = bx - ax;
            let dy = by - ay;
            let len = dx.hypot(dy);
            if len < 1e-3 {
                continue;
            }
            let (ux, uy) = (dx / len, dy / len);
            while cursor <= traveled + len {
                let along = cursor - traveled;
                if cursor >= 28.0 {
                    let px = ax + ux * along;
                    let py = ay + uy * along;
                    let fade = (1.0 - cursor / 950.0).clamp(0.35, 1.0);
                    s.disc(px, py, 3.2, dot_col, 0.55 * fade);
                    s.disc(px, py, 1.7, C_WHITE, 0.90 * fade);
                }
                cursor += spacing;
            }
            traveled += len;
        }

        if let Some((tc, tr)) = target {
            let (tx, ty) = self.cell_center(tc, tr);
            let pulse = 0.40 + 0.25 * self.pulse_phase.sin().abs();
            s.disc(tx, ty, BUBBLE_R - 2.0, dot_col, 0.14 * pulse);
            s.ring(tx, ty, BUBBLE_R - 0.5, 1.4, dot_col, pulse);
        }
    }

    fn draw_cannon(&self, s: &mut Screen) {
        let xf = Transform::trs(CANNON_X, CANNON_Y, self.s.aim_angle, 1.0, 1.0);

        // Turret base socket
        s.disc(CANNON_X, CANNON_Y + 3.0, 29.0, hex(0x060a18), 0.55);
        s.disc_grad(CANNON_X, CANNON_Y, 27.0, C_FRAME_PERI, C_FRAME_DARK, 1.0, 1.0);
        s.disc(CANNON_X, CANNON_Y, 22.0, hex(0x131d3d), 1.0);
        s.ring(CANNON_X, CANNON_Y, 26.5, 1.4, C_FRAME_HI, 0.75);

        // Rotating barrel rails & nozzle
        let barrel = [(-11.0, 4.0), (-13.0, -34.0), (13.0, -34.0), (11.0, 4.0)];
        s.fill_poly_xf(&barrel, &xf, hex(0x2a3761), 0.95);
        s.polyline_xf(&barrel, true, &xf, 0.9, C_FRAME_PERI, 0.9);

        let left_rail = [(-14.5, 2.0), (-14.5, -36.0), (-9.5, -36.0), (-9.5, 2.0)];
        let right_rail = [(9.5, 2.0), (9.5, -36.0), (14.5, -36.0), (14.5, 2.0)];
        s.fill_poly_xf(&left_rail, &xf, C_FRAME_BASE, 1.0);
        s.fill_poly_xf(&right_rail, &xf, C_FRAME_BASE, 1.0);

        let tip = [(0.0, -45.0), (-7.0, -35.0), (7.0, -35.0)];
        s.fill_poly_xf(&tip, &xf, C_GOLD, 0.95);

        // Loaded bubble inside cannon cradle
        if self.s.shot.active == 0 && self.s.over == 0 {
            self.draw_bubble_sprite(s, CANNON_X, CANNON_Y, self.s.cur_col);
        }

        // Foreground sight pin
        s.disc(CANNON_X, CANNON_Y + 21.0, 4.0, C_FRAME_PERI, 0.85);
        s.disc(CANNON_X, CANNON_Y + 21.0, 1.8, C_WHITE, 0.9);
    }

    fn draw_next_and_foul(&self, s: &mut Screen) {
        // Next Bubble chamber
        s.rect(28.0, 504.0, 56.0, 64.0, 8.0, hex(0x0b1228), 0.85);
        s.rect_outline(28.0, 504.0, 56.0, 64.0, 8.0, 0.9, C_PANEL_LINE, 0.85);
        s.text_c("NEXT", NEXT_X, 514.0, 8.5, C_MUTED, 1.0);
        s.disc(NEXT_X, NEXT_Y, 19.0, hex(0x070c1c), 0.95);
        s.ring(NEXT_X, NEXT_Y, 19.0, 1.0, C_FRAME_BASE, 0.75);
        if self.s.over == 0 {
            self.draw_bubble_sprite(s, NEXT_X, NEXT_Y, self.s.next_col);
        }

        // Foul Meter: 5 grey silver pip bubbles beside the Next-Bubble preview
        s.rect(90.0, 504.0, 128.0, 64.0, 8.0, hex(0x0b1228), 0.85);
        s.rect_outline(90.0, 504.0, 128.0, 64.0, 8.0, 0.9, C_PANEL_LINE, 0.85);
        let foul_col = if self.s.foul_pips <= 1 { C_FOUL_WARN } else { C_MUTED };
        s.text_c("FOUL METER", 154.0, 514.0, 8.5, foul_col, 1.0);
        for i in 0..FOUL_MAX {
            let px = FOUL_START_X + i as f32 * FOUL_STEP_X;
            s.disc(px, FOUL_Y, 9.8, hex(0x070c1c), 0.95);
            s.ring(px, FOUL_Y, 9.8, 0.8, hex(0x303d66), 0.8);
            if i < self.s.foul_pips {
                if self.s.foul_pips == 1 {
                    let glow = 0.35 + 0.35 * self.pulse_phase.sin().abs();
                    s.disc(px, FOUL_Y, 12.0, C_FOUL_WARN, glow);
                }
                s.sprite(&self.pip_sprite, px - 11.0, FOUL_Y - 11.0);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Right Sidebar Header
        s.text("BUBBLE", 614.0, 26.0, 14.5, C_WHITE, 1.0);
        s.text("SHOOTER", 614.0, 42.0, 14.5, C_FRAME_PERI, 1.0);

        let mode_label = if self.s.opt[0] == 1 { "8 COLORS" } else { "6 COLORS" };
        let mode_col = if self.s.opt[0] == 1 { C_FOUL_WARN } else { BUBBLE_PALETTE[2].0 };
        s.rect(614.0, 56.0, 82.0, 18.0, 4.0, mode_col, 0.18);
        s.rect_outline(614.0, 56.0, 82.0, 18.0, 4.0, 0.8, mode_col, 0.8);
        s.text_c(mode_label, 655.0, 65.0, 9.5, mode_col, 1.0);

        // Score & Best Card
        s.rect(612.0, 86.0, 164.0, 98.0, 8.0, hex(0x0b1228), 0.9);
        s.rect_outline(612.0, 86.0, 164.0, 98.0, 8.0, 0.9, C_PANEL_LINE, 0.85);
        s.text("SCORE", 624.0, 101.0, 9.5, C_MUTED, 1.0);
        let score_str = format!("{}", self.s.score);
        s.text(&score_str, 624.0, 122.0, 20.0, C_GOLD, 1.0);
        s.line(624.0, 139.0, 764.0, 139.0, 0.6, C_PANEL_LINE, 0.55);
        s.text("BEST", 624.0, 154.0, 9.0, C_MUTED, 1.0);
        let best_str = format!("{}", self.best());
        s.text(&best_str, 624.0, 171.0, 13.5, C_WHITE, 1.0);

        // Stats Card (Popped, Shots, Time, Left)
        s.rect(612.0, 196.0, 164.0, 138.0, 8.0, hex(0x0b1228), 0.9);
        s.rect_outline(612.0, 196.0, 164.0, 138.0, 8.0, 0.9, C_PANEL_LINE, 0.85);

        let popped_str = format!("{}", self.s.popped);
        let shots_str = format!("{}", self.s.shots);
        let time_str = wg::clock(self.s.elapsed_ms);
        let left_str = format!("{}", self.board_count());

        let rows = [
            ("POPPED", popped_str.as_str(), C_WIN_GREEN),
            ("SHOTS", shots_str.as_str(), C_WHITE),
            ("TIME", time_str.as_str(), C_GOLD),
            ("REMAINING", left_str.as_str(), C_FRAME_PERI),
        ];
        for (i, &(label, val, col)) in rows.iter().enumerate() {
            let ry = 216.0 + i as f32 * 30.0;
            s.text(label, 624.0, ry, 9.5, C_MUTED, 1.0);
            s.text_r(val, 764.0, ry, 12.0, col, 1.0);
            if i < 3 {
                s.line(624.0, ry + 14.0, 764.0, ry + 14.0, 0.45, C_PANEL_LINE, 0.4);
            }
        }

        // Active Colors Palette Strip
        s.rect(612.0, 346.0, 164.0, 66.0, 8.0, hex(0x0b1228), 0.9);
        s.rect_outline(612.0, 346.0, 164.0, 66.0, 8.0, 0.9, C_PANEL_LINE, 0.85);
        s.text("ALIVE COLORS", 624.0, 361.0, 9.0, C_MUTED, 1.0);
        let counts = self.color_counts();
        let n_cols = self.num_colors() as usize;
        let step_x = if n_cols == 8 { 18.0 } else { 24.0 };
        let start_x = 694.0 - ((n_cols - 1) as f32 * step_x) * 0.5;
        for (i, &cnt) in counts[..n_cols].iter().enumerate() {
            let cx = start_x + i as f32 * step_x;
            let cy = 387.0;
            let pal = BUBBLE_PALETTE[i];
            if cnt > 0 {
                s.disc(cx, cy, 7.2, pal.1, 1.0);
                s.disc(cx - 2.0, cy - 2.0, 2.2, C_WHITE, 0.75);
                s.ring(cx, cy, 7.2, 0.7, pal.2, 0.9);
            } else {
                s.disc(cx, cy, 5.5, hex(0x161f3b), 0.85);
                s.ring(cx, cy, 5.5, 0.6, hex(0x323e66), 0.65);
            }
        }

        // Controls Card
        s.rect(612.0, 424.0, 164.0, 146.0, 8.0, hex(0x0b1228), 0.9);
        s.rect_outline(612.0, 424.0, 164.0, 146.0, 8.0, 0.9, C_PANEL_LINE, 0.85);
        s.text("CONTROLS", 624.0, 441.0, 9.5, C_GOLD, 1.0);
        s.text("Mouse / Left-Right", 624.0, 463.0, 9.5, C_WHITE, 0.95);
        s.text("Aim Turret", 624.0, 477.0, 8.5, C_MUTED, 0.9);
        s.text("Click / Space / Up", 624.0, 501.0, 9.5, C_WHITE, 0.95);
        s.text("Fire Bubble", 624.0, 515.0, 8.5, C_MUTED, 0.9);
        s.text("R Key / Top-Right", 624.0, 539.0, 9.5, C_WHITE, 0.95);
        s.text("Restart Run", 624.0, 553.0, 8.5, C_MUTED, 0.9);

        // Win / Loss Banner inside arena
        if self.s.over != 0 {
            s.rect(124.0, 224.0, 360.0, 96.0, 12.0, hex(0x090f24), 0.93);
            let border_col = if self.s.won != 0 { C_WIN_GREEN } else { C_DANGER };
            s.rect_outline(124.0, 224.0, 360.0, 96.0, 12.0, 1.5, border_col, 0.95);
            let title = if self.s.won != 0 { "BOARD CLEARED!" } else { "GAME OVER" };
            s.text_c(title, CANNON_X, 250.0, 20.0, border_col, 1.0);
            let summary = format!("SCORE {}  •  POPPED {}  •  SHOTS {}", self.s.score, self.s.popped, self.s.shots);
            s.text_c(&summary, CANNON_X, 278.0, 10.5, C_WHITE, 0.95);
            s.text_c("PRESS R OR CLICK RESTART", CANNON_X, 300.0, 10.0, C_GOLD, 0.95);
        }

        // Portrait responsive framing above/below 800x600 stage
        if vy0 < -40.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.5, C_FRAME_PERI, 0.45);
            s.text_c("BUBBLE SHOOTER", STAGE_W * 0.5, -36.0, 22.0, C_FRAME_PERI, 0.95);
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.5, C_FRAME_PERI, 0.45);
            s.rect(24.0, STAGE_H + 24.0, STAGE_W - 48.0, 74.0, 10.0, C_PANEL_BG, 0.88);
            s.rect_outline(24.0, STAGE_H + 24.0, STAGE_W - 48.0, 74.0, 10.0, 1.1, C_PANEL_LINE, 0.85);
            s.text_c("TAP OR CLICK PLAYFIELD TO SHOOT", STAGE_W * 0.5, STAGE_H + 49.0, 14.5, C_WHITE, 0.95);
            let p_info = format!("{}  •  TIME {}  •  BEST {}", mode_label, time_str, self.best());
            s.text_c(&p_info, STAGE_W * 0.5, STAGE_H + 74.0, 12.0, C_GOLD, 0.95);
        }
    }
}

impl Game for BubbleShooter {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = BubbleShooter {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            drops: [FallingBubble::default(); MAX_DROPS],
            bubble_sprites: core::array::from_fn(|_| Sprite::default()),
            pip_sprite: Sprite::default(),
            aim_phase: 0.0,
            pulse_phase: 0.0,
            drop_offset: 0.0,
            ceiling_flash: 0.0,
            fire_queued: false,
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
        let n_cols = if opt[0] == 1 { 8 } else { 6 };
        for r in 0..INITIAL_ROWS {
            for c in 0..COLS {
                let col = (self.s.rng.below(n_cols) + 1) as u8;
                self.s.grid[r * COLS + c] = col;
            }
        }
        self.s.cur_col = self.pick_board_color();
        self.s.next_col = self.pick_board_color();

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.drops = [FallingBubble::default(); MAX_DROPS];
        self.aim_phase = 0.0;
        self.pulse_phase = 0.0;
        self.drop_offset = 0.0;
        self.ceiling_flash = 0.0;
        self.fire_queued = false;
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
        self.aim_phase = (self.aim_phase + dt_s * 2.4).fract();
        self.pulse_phase = (self.pulse_phase + dt_s * 4.5) % TAU;
        self.drop_offset = tween::damp(self.drop_offset, 0.0, 20.0, dt_ms);
        if self.drop_offset.abs() < 0.1 {
            self.drop_offset = 0.0;
        }
        self.ceiling_flash = (self.ceiling_flash - dt_s * 3.0).max(0.0);

        // Tick falling unanchored avalanche bubbles
        for d in &mut self.drops {
            if !d.active {
                continue;
            }
            d.vy += 760.0 * dt_s;
            d.x += d.vx * dt_s;
            d.y += d.vy * dt_s;
            if d.x < WALL_LEFT {
                d.x = WALL_LEFT;
                d.vx = d.vx.abs() * 0.7;
            } else if d.x > WALL_RIGHT {
                d.x = WALL_RIGHT;
                d.vx = -d.vx.abs() * 0.7;
            }
            if d.y >= STAGE_H - 22.0 {
                d.active = false;
                let pal = BUBBLE_PALETTE[(d.color as usize).saturating_sub(1).min(MAX_COLORS - 1)].0;
                self.fx.burst(&mut self.s.rng, d.x, STAGE_H - 24.0, 6, 95.0, 3.0, 260, pal, 180.0);
            }
        }

        if self.s.over != 0 {
            self.fire_queued = false;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        // Keyboard aiming (smooth LEFT / RIGHT)
        let left = (input.held & wg::LEFT) != 0;
        let right = (input.held & wg::RIGHT) != 0;
        if left && !right {
            self.s.aim_angle = (self.s.aim_angle - AIM_SPEED * dt_s).clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
        } else if right && !left {
            self.s.aim_angle = (self.s.aim_angle + AIM_SPEED * dt_s).clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
        }

        let mut events = 0u32;
        let want_fire = (input.pressed & (wg::UP | wg::A)) != 0 || self.fire_queued;
        self.fire_queued = false;
        if want_fire && self.s.shot.active == 0 {
            events |= self.fire_shot();
        }

        if self.s.shot.active != 0 {
            events |= self.step_shot(dt_s);
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        if p.pressed & wg::M_LEFT != 0 && self.hover_icon == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if p.inside && self.s.over == 0 && self.hover_icon.is_none() {
            self.aim_from_pointer(p.x, p.y);
            if p.pressed & wg::M_LEFT != 0
                && (ARENA_X0..=ARENA_X1).contains(&p.x)
                && (ARENA_Y0..=STAGE_H).contains(&p.y)
            {
                return self.fire_shot();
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
        if code == 32 && self.s.over == 0 && self.s.shot.active == 0 {
            self.fire_queued = true;
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        self.ensure_sprites(s);

        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);

            // Subtle ambient decorative grid across full-bleed viewport
            let mut gx = (bx0 / 48.0).floor() * 48.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.35, C_WELL_GRID, 0.16);
                gx += 48.0;
            }
            let mut gy = (by0 / 48.0).floor() * 48.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.35, C_WELL_GRID, 0.14);
                gy += 48.0;
            }

            // Outer beveled periwinkle-metallic Flash frame (`vDColor = 0xC0C0FF`)
            s.shadow(16.0, 16.0, 576.0, 568.0, 10.0, 10.0, hex(0x040712), 0.65);
            s.rect(16.0, 16.0, 576.0, 568.0, 10.0, C_FRAME_BASE, 1.0);
            s.line(18.0, 17.5, 588.0, 17.5, 1.5, C_FRAME_HI, 0.85);
            s.line(17.5, 18.0, 17.5, 580.0, 1.5, C_FRAME_HI, 0.75);
            s.line(18.0, 582.5, 590.0, 582.5, 1.5, C_FRAME_DARK, 0.95);
            s.line(590.5, 18.0, 590.5, 582.0, 1.5, C_FRAME_DARK, 0.95);
            s.rect_outline(16.0, 16.0, 576.0, 568.0, 10.0, 1.0, C_FRAME_PERI, 0.65);

            // Inner playfield well
            s.rect_grad(ARENA_X0, ARENA_Y0, ARENA_W, ARENA_Y1 - ARENA_Y0, 4.0, C_WELL_TOP, C_WELL_BOT, 1.0);
            s.rect_outline(ARENA_X0, ARENA_Y0, ARENA_W, ARENA_Y1 - ARENA_Y0, 4.0, 1.1, C_FRAME_DARK, 0.95);

            // Faint hex-cell alignment rings inside well
            for r in 0..14 {
                let shift = (r & 1) != 0;
                let cy = ARENA_Y0 + BUBBLE_R + r as f32 * ROW_H;
                for c in 0..COLS {
                    let cx = ARENA_X0 + BUBBLE_R + c as f32 * BUBBLE_D + if shift { BUBBLE_R } else { 0.0 };
                    s.ring(cx, cy, BUBBLE_R - 3.5, 0.5, C_WELL_GRID, 0.16);
                }
            }

            // Launcher deck divider
            s.rect(ARENA_X0, 494.0, ARENA_W, 82.0, 0.0, hex(0x0b1227), 0.72);
            s.line(ARENA_X0, 494.0, ARENA_X1, 494.0, 1.0, C_FRAME_BASE, 0.65);

            // Right Sidebar panel
            s.shadow(602.0, 16.0, 184.0, 568.0, 10.0, 8.0, hex(0x040712), 0.55);
            s.rect(602.0, 16.0, 184.0, 568.0, 10.0, C_PANEL_BG, 0.96);
            s.rect_outline(602.0, 16.0, 184.0, 568.0, 10.0, 1.2, C_FRAME_BASE, 0.85);
            s.line(608.0, 79.0, 780.0, 79.0, 0.7, C_PANEL_LINE, 0.65);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Ceiling bumper bar (flashes when a new row descends)
            let bar_col = mix(C_FOUL_WARN, C_FRAME_PERI, self.ceiling_flash);
            let bar_y = ARENA_Y0 + self.drop_offset;
            s.rect_grad(ARENA_X0 + 1.0, bar_y - 3.0, ARENA_W - 2.0, 5.0, 2.0, C_FRAME_HI, bar_col, 0.9);

            // Dashed bottom danger line
            let near_danger = self.s.grid[(ROWS - 3) * COLS..].iter().any(|&c| c != 0);
            let danger_alpha = if near_danger { 0.55 + 0.40 * self.pulse_phase.sin().abs() } else { 0.42 };
            let mut dx = ARENA_X0 + 4.0;
            while dx < ARENA_X1 - 8.0 {
                let seg_end = (dx + 10.0).min(ARENA_X1 - 4.0);
                s.line(dx, DANGER_Y, seg_end, DANGER_Y, 1.1, C_DANGER, danger_alpha);
                dx += 18.0;
            }
            s.text_r("DANGER LINE", ARENA_X1 - 8.0, DANGER_Y - 10.0, 7.5, C_DANGER, danger_alpha);

            // Grid bubbles (offset smoothly during row descent)
            for r in 0..ROWS {
                for c in 0..COLS {
                    let col = self.cell(c, r);
                    if col == 0 {
                        continue;
                    }
                    let (cx, cy) = self.cell_center(c, r);
                    self.draw_bubble_sprite(s, cx, cy + self.drop_offset, col as u32);
                }
            }

            self.draw_aim_preview(s);
            self.draw_next_and_foul(s);
            self.draw_cannon(s);

            // Active projectile bubble
            if self.s.shot.active != 0 {
                let pal = BUBBLE_PALETTE[(self.s.shot.color as usize).saturating_sub(1).min(MAX_COLORS - 1)].0;
                let sp = self.s.shot.vx.hypot(self.s.shot.vy).max(1.0);
                let tx = self.s.shot.x - (self.s.shot.vx / sp) * 18.0;
                let ty = self.s.shot.y - (self.s.shot.vy / sp) * 18.0;
                s.line_grad(tx, ty, self.s.shot.x, self.s.shot.y, 3.0, 12.0, pal, C_WHITE, 0.35);
                self.draw_bubble_sprite(s, self.s.shot.x, self.s.shot.y, self.s.shot.color);
            }

            // Falling unanchored avalanche bubbles
            for d in &self.drops {
                if d.active {
                    self.draw_bubble_sprite(s, d.x, d.y, d.color);
                }
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
            || self.drops.iter().any(|d| d.active)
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
            0 => self.s.popped as i32,
            1 => self.s.shots as i32,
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
        if self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || self.s.row_parity > 1
            || self.s.foul_pips > FOUL_MAX
            || self.s.elapsed_ms < 0
        {
            return false;
        }
        let max_col = self.num_colors();
        if !self.s.aim_angle.is_finite() || self.s.aim_angle.abs() > MAX_AIM_RAD + 0.02 {
            return false;
        }
        for &cell in &self.s.grid {
            if cell > max_col as u8 {
                return false;
            }
        }
        if self.s.won == 0 {
            if self.s.cur_col == 0 || self.s.cur_col > max_col || self.s.next_col == 0 || self.s.next_col > max_col {
                return false;
            }
        } else if self.s.cur_col > max_col || self.s.next_col > max_col {
            return false;
        }
        let sh = &self.s.shot;
        if sh.active > 1
            || !sh.x.is_finite()
            || !sh.y.is_finite()
            || !sh.vx.is_finite()
            || !sh.vy.is_finite()
            || sh.color > max_col
        {
            return false;
        }
        if sh.active == 1 {
            if sh.color == 0
                || !(ARENA_X0 - BUBBLE_D..=ARENA_X1 + BUBBLE_D).contains(&sh.x)
                || !(ARENA_Y0 - BUBBLE_D..=STAGE_H + BUBBLE_D).contains(&sh.y)
                || sh.vx.abs() > 2000.0
                || sh.vy.abs() > 2000.0
            {
                return false;
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.drops = [FallingBubble::default(); MAX_DROPS];
        self.drop_offset = 0.0;
        self.ceiling_flash = 0.0;
        self.fire_queued = false;
        self.hover_icon = None;
        true
    }
}

wg::game!(BubbleShooter);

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
    fn init_and_6_or_8_color_options() {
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

        {
            let game = &WG_GAME.get().game;
            assert_eq!(game.board_count(), INITIAL_ROWS * COLS);
            for &c in &game.s.grid {
                assert!(c <= 6, "6-color mode produced invalid color {c}");
            }
            let counts = game.color_counts();
            assert!(counts[(game.s.cur_col - 1) as usize] > 0);
            assert!(counts[(game.s.next_col - 1) as usize] > 0);
        }

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        {
            let game = &WG_GAME.get().game;
            assert_eq!(game.board_count(), INITIAL_ROWS * COLS);
            let mut has_high = false;
            for &c in &game.s.grid {
                assert!(c <= 8, "8-color mode produced invalid color {c}");
                if c >= 7 {
                    has_high = true;
                }
            }
            assert!(has_high, "8-color mode should spawn colors 7 or 8");
        }
    }

    #[test]
    fn aiming_shooting_and_wall_bounce() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);

        // Clear lower rows so shot has clean runway to bounce off right wall
        {
            let game = &mut WG_GAME.get().game;
            game.s.grid.fill(0);
            game.set_cell(0, 0, 1);
            game.s.cur_col = 2;
            game.s.next_col = 1;
            game.s.aim_angle = 0.0;
        }

        // Smooth RIGHT keyboard aim
        for _ in 0..25 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let aimed = WG_GAME.get().game.s.aim_angle;
        assert!(aimed > 0.4, "RIGHT key should aim turret right, got {aimed}");

        // Steep right aim -> fire via UP -> must bounce off right wall (vx flips negative)
        WG_GAME.get().game.s.aim_angle = 68.0f32.to_radians();
        let ev = wg_frame(wg::UP as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 1);
        assert!(wg_stat(2) > 0);

        let mut saw_bounce = false;
        for _ in 0..160 {
            wg_frame(0, 16);
            let sh = WG_GAME.get().game.s.shot;
            if sh.active != 0 && sh.vx < 0.0 {
                saw_bounce = true;
            }
            if sh.active == 0 {
                break;
            }
        }
        assert!(saw_bounce, "shot aimed steeply right should reflect off right wall");
        assert_eq!(WG_GAME.get().game.s.shot.active, 0, "shot should settle onto ceiling/grid");
        assert_eq!(WG_GAME.get().game.board_count(), 2);
    }

    #[test]
    fn cluster_pop_avalanche_and_color_culling() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(11);
        wg_resize(800, 600);

        // Build deterministic hex cluster + unanchored island using odd_right = true (`row_parity = 0`):
        // Row 0: (4,0)=Blue(1), (5,0)=Blue(1) + distant (0,0)=Red(5) so board stays alive for culling check.
        // Row 1 (shifted right): (4,1)=Green(2) touches ONLY (4,0) and (5,0) in row 0.
        // Row 2: (4,2)=Green(2) hangs from (4,1).
        // Shooting Blue(1) into (6,0) forms a 3-Blue cluster {(4,0),(5,0),(6,0)}, popping all 3 (+30)
        // and unanchoring {(4,1),(4,2)} which avalanche drop (+40)!
        let target_x;
        let target_y;
        {
            let game = &mut WG_GAME.get().game;
            game.s.grid.fill(0);
            game.s.row_parity = 0;
            game.set_cell(0, 0, 5); // Red anchor far away
            game.set_cell(4, 0, 1); // Blue
            game.set_cell(5, 0, 1); // Blue
            game.set_cell(4, 1, 2); // Green hanging under (4,0) & (5,0)
            game.set_cell(4, 2, 2); // Green hanging under (4,1)
            game.s.cur_col = 1; // Blue
            game.s.next_col = 2; // Green (will become extinct after avalanche!)
            (target_x, target_y) = game.cell_center(6, 0);
            let dx = target_x - CANNON_X;
            let dy = CANNON_Y - target_y;
            game.s.aim_angle = dx.atan2(dy);
        }

        let mut hit_seen = false;
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        for _ in 0..90 {
            let f_ev = wg_frame(0, 16);
            if (f_ev & wg::EV_HIT as i32) != 0 {
                hit_seen = true;
            }
            if WG_GAME.get().game.s.shot.active == 0 {
                break;
            }
        }
        assert!(hit_seen, "expected EV_HIT when >=3 cluster pops");
        assert_eq!(wg_score(), 70, "3 popped * 10 + 2 avalanche * 20 = 70");
        assert_eq!(wg_stat(0), 5, "total popped + dropped should be 5");

        let game = &WG_GAME.get().game;
        assert_eq!(game.board_count(), 1, "only distant Red (0,0) should remain");
        assert_eq!(game.s.cur_col, 5, "extinct Green next_col must cull to remaining Red(5)");
        assert_eq!(game.s.next_col, 5, "next_col must only pick colors alive on board");
        assert!(game.drops.iter().any(|d| d.active), "avalanche bubbles should fall visibly");
    }

    #[test]
    fn foul_row_descent_win_and_lose_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(19);
        wg_resize(800, 600);

        // 1. Foul counter (5 misses) descends a new ceiling row and flips row_parity
        {
            let game = &mut WG_GAME.get().game;
            game.s.grid.fill(0);
            game.s.row_parity = 0;
            game.s.foul_pips = FOUL_MAX;
            // Single anchor bubble at (0,0) = Red(5); fire Blue(1) 5 times without popping
            game.set_cell(0, 0, 5);
            game.set_cell(1, 0, 5);
            game.s.aim_angle = 0.0;
        }
        for miss in 0..5 {
            {
                let game = &mut WG_GAME.get().game;
                game.s.cur_col = if miss % 2 == 0 { 1 } else { 2 };
                game.s.next_col = 1;
                game.s.aim_angle = (-0.3 + miss as f32 * 0.18).clamp(-MAX_AIM_RAD, MAX_AIM_RAD);
            }
            wg_frame(wg::A as i32, 16);
            for _ in 0..80 {
                wg_frame(0, 16);
                if WG_GAME.get().game.s.shot.active == 0 {
                    break;
                }
            }
        }
        {
            let game = &WG_GAME.get().game;
            assert_eq!(game.s.row_parity, 1, "5 fouls must descend a row and toggle row_parity");
            assert_eq!(game.s.foul_pips, FOUL_MAX, "foul pips must refill after row descent");
            assert_eq!(game.cell(0, 1), 5, "old (0,0) must shift cleanly to (0,1)");
            for c in 0..COLS {
                assert_ne!(game.cell(c, 0), 0, "new ceiling row 0 must be completely populated");
            }
        }

        // 2. Win emits EV_WIN | EV_GAMEOVER strictly once
        wg_init(23);
        {
            let game = &mut WG_GAME.get().game;
            game.s.grid.fill(0);
            game.s.row_parity = 0;
            game.set_cell(8, 0, 3);
            game.set_cell(9, 0, 3);
            game.s.cur_col = 3;
            game.s.next_col = 3;
            let (tx, ty) = game.cell_center(7, 0);
            game.s.aim_angle = (tx - CANNON_X).atan2(CANNON_Y - ty);
        }
        wg_frame(wg::A as i32, 16);
        let mut win_events = 0;
        let expected_win = (wg::EV_HIT | wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for _ in 0..80 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev, expected_win);
                win_events += 1;
            }
        }
        assert_eq!(win_events, 1, "win gameover must emit exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        for _ in 0..25 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
        }

        // 3. Lose emits EV_GAMEOVER | EV_LOSE strictly once
        wg_init(29);
        {
            let game = &mut WG_GAME.get().game;
            game.s.grid.fill(0);
            game.s.row_parity = 0;
            // Anchor chain down column 8 down to row 14 (last safe row)
            for r in 0..=14 {
                game.set_cell(8, r, if r % 2 == 0 { 1 } else { 2 });
            }
            game.s.cur_col = 4; // Yellow will snap to row 15 and cross DANGER_Y
            game.s.next_col = 1;
            let (tx, ty) = game.cell_center(8, 14);
            game.s.aim_angle = (tx - CANNON_X).atan2(CANNON_Y - ty);
        }
        wg_frame(wg::A as i32, 16);
        let mut lose_events = 0;
        let expected_lose = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..60 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev, expected_lose);
                lose_events += 1;
            }
        }
        assert_eq!(lose_events, 1, "lose gameover must emit exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        for _ in 0..25 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        wg_frame(wg::A as i32, 16);
        for _ in 0..50 {
            wg_frame(wg::RIGHT as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_shots = wg_stat(1);
        let saved_time = wg_stat(2);
        assert!(saved_shots >= 1);
        assert!(saved_time > 0);

        for _ in 0..20 {
            wg_frame(0, 16);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_shots);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);

        // Out-of-range grid color byte rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        WG_GAME.get().game.s.grid[0] = 7; // invalid in 6-color mode (opt[0] == 0)
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_pointer_restart() {
        let _g = lock_wg();
        wg_option(0, 1); // 8-color mode for maximum visual richness
        wg_init(123);

        wg_resize(800, 600);
        wg_mouse(400, 220, 1);
        wg_frame(0, 16);
        wg_mouse(400, 220, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert_eq!(wg_stat(1), 1, "pointer click inside arena should fire shot");
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 24, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 24, "portrait had only {port_colors} colors");

        // Top-right Restart icon button at plan (769, 30)
        wg_resize(800, 600);
        assert!(wg_best(500) >= 500);
        wg_mouse(769, 30, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(769, 30, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_best(-1), 500);

        // Keyboard 'r' restart via controls::is_restart_key
        wg_frame(wg::A as i32, 16);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(1), 0);
    }
}
