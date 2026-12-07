//! Flash Tetris (`tetromino`) — native `wasmgame-wg` port decoded from `tetromino.swf`
//! (`flash/decoded/tetromino/meta.json`, stage `382x380` @ 18 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `flash/decoded/tetromino/meta.json`: stage `382x380`, `18.0` fps, bg `#ddeeff`,
//!   palette `#7788aa`, `#ddeeff`, `#ffffff`, `#330000`, `#ff6666`, `#cc0000`, `#ff0000`,
//!   `#ffff99`, `#ffcc00`, `#ffff00`, `#001133`, `#000033`, `#6666ff`, `#0000cc`.
//! - `scripts/frame_1/DoAction.as` & `scripts/frame_3/DoAction.as`:
//!   `startLevel` picker (mapped from catalog `CHOICES = &[3]` to Level `1`, `5`, `9`).
//! - `scripts/frame_4/DoAction.as`:
//!   - 10-column playfield (`xPos = 3`, `yPos` top spawn, 20 visible rows + 2 hidden buffer rows);
//!   - `shape_array`: 7 canonical tetrominoes (`O, T, Z, S, L, J, I`) with 4 rotation states;
//!   - Gravity curve: `speed = level >= 10 ? 100 : 600 - level * 50` ms/row
//!     (L1 = `550ms`, L5 = `350ms`, L9 = `150ms`, L10 = `100ms`, tapering smoothly above L10);
//!   - Line-clear scoring: Single `40 * level`, Double `100 * level`,
//!     Triple `300 * level`, Tetris `1200 * level`;
//!   - Level progression: `level = startLevel + lines / 10`.
//! - `scripts/frame_24/DoAction.as` & `scripts/DefineSprite_2/frame_7/DoAction.as`:
//!   Line-clear flash (`bang_mc`) followed by row collapse and next-piece spawn.
//!
//! Enhanced in native `wasmgame-wg` with 7-bag randomization, full SRS wall-kick tables,
//! 0.5s lock delay with move/rotate reset cap, ghost piece outline, Hold swap, Next-3
//! queue, `KeyRepeat` DAS lateral movement, soft/hard drop, and touch swipe/tap + portrait pad.

use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::{bytes_of, hash, hex, mix, Game, Input, KeyRepeat, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x5445_5401;

const STAGE_W: f32 = 382.0;
const STAGE_H: f32 = 380.0;

const COLS: usize = 10;
const VISIBLE_ROWS: usize = 20;
const BUFFER_ROWS: usize = 2;
const TOTAL_ROWS: usize = BUFFER_ROWS + VISIBLE_ROWS; // 22

const CELL: f32 = 16.0;
const BOARD_W: f32 = COLS as f32 * CELL; // 160.0
const BOARD_H: f32 = VISIBLE_ROWS as f32 * CELL; // 320.0
const BOARD_X: f32 = (STAGE_W - BOARD_W) * 0.5; // 111.0
const BOARD_Y: f32 = 44.0;

const LEFT_PANEL_X: f32 = 8.0;
const RIGHT_PANEL_X: f32 = BOARD_X + BOARD_W + 10.0; // 281.0
const SIDE_PANEL_W: f32 = 93.0;

const HUD_RIGHT: f32 = 374.0;
const HUD_BTN_Y: f32 = 17.0;

const LOCK_DELAY_MS: f32 = 500.0;
const MAX_LOCK_RESETS: u32 = 15;
const CLEAR_FLASH_MS: f32 = 165.0;
const SOFT_DROP_MAX_MS: f32 = 48.0;

const SWIPE_STEP_X: f32 = 16.0;
const SWIPE_FAST_DROP_DY: f32 = 28.0;
const SWIPE_HOLD_UP_DY: f32 = -28.0;
const SWIPE_FAST_MS: i32 = 240;
const TOUCH_HOLD_DELAY_MS: f32 = 200.0;
const TOUCH_HOLD_RATE_MS: f32 = 62.0;

// Pending key bits from Game::key()
const KEY_HOLD: u32 = 1;
const KEY_ROT_CW: u32 = 2;
const KEY_ROT_CCW: u32 = 4;

// Touch portrait held button ids
const TOUCH_NONE: u32 = 0;
const TOUCH_LEFT: u32 = 1;
const TOUCH_RIGHT: u32 = 2;
const TOUCH_DOWN: u32 = 3;

// Palette anchored to `flash/decoded/tetromino/meta.json`
const C_BG_OUTER: u32 = hex(0x060a14);
const C_BG_TOP: u32 = hex(0x0b1224);
const C_BG_BOT: u32 = hex(0x070b16);
const C_PANEL_BG: u32 = hex(0x0d152a);
const C_PANEL_INNER: u32 = hex(0x080e1d);
const C_PANEL_BORDER: u32 = hex(0x7788aa);
const C_ICE: u32 = hex(0xddeeff);
const C_WHITE: u32 = hex(0xffffff);
const C_MUTED: u32 = hex(0x8899bb);
const C_GRID_LINE: u32 = hex(0x1a2847);
const C_GRID_SUB: u32 = hex(0x131e38);
const C_GOLD: u32 = hex(0xffcc00);
const C_YELLOW: u32 = hex(0xffff00);
const C_CYAN: u32 = hex(0x38e8ff);
const C_GREEN: u32 = hex(0x3ce66e);
const C_RED: u32 = hex(0xff4d5a);

#[derive(Clone, Copy)]
struct PieceTheme {
    base: u32,
    hi: u32,
    lo: u32,
}

// 0=I, 1=O, 2=T, 3=S, 4=Z, 5=J, 6=L
const PIECE_THEMES: [PieceTheme; 7] = [
    PieceTheme { base: hex(0x00d8f5), hi: hex(0x96f8ff), lo: hex(0x00789e) }, // I - Cyan
    PieceTheme { base: hex(0xffcc00), hi: hex(0xffff99), lo: hex(0xb07400) }, // O - Yellow/Gold
    PieceTheme { base: hex(0xb84dff), hi: hex(0xe8bdff), lo: hex(0x6316a6) }, // T - Violet
    PieceTheme { base: hex(0x28df5a), hi: hex(0xa3ffb8), lo: hex(0x0e7d2b) }, // S - Emerald
    PieceTheme { base: hex(0xff2b3d), hi: hex(0xff8e96), lo: hex(0x990014) }, // Z - Ruby
    PieceTheme { base: hex(0x3366ff), hi: hex(0x9cb8ff), lo: hex(0x0000aa) }, // J - Cobalt
    PieceTheme { base: hex(0xff8c1a), hi: hex(0xffd0a1), lo: hex(0xa34400) }, // L - Amber
];

const PIECE_NAMES: [&str; 7] = ["I", "O", "T", "S", "Z", "J", "L"];

// SRS cells (dx, dy) with +x right, +y down for [piece][rot][4]
const SHAPES: [[[(i8, i8); 4]; 4]; 7] = [
    // 0: I
    [
        [(0, 1), (1, 1), (2, 1), (3, 1)],
        [(2, 0), (2, 1), (2, 2), (2, 3)],
        [(0, 2), (1, 2), (2, 2), (3, 2)],
        [(1, 0), (1, 1), (1, 2), (1, 3)],
    ],
    // 1: O
    [
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
    ],
    // 2: T
    [
        [(1, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (1, 2)],
        [(1, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // 3: S
    [
        [(1, 0), (2, 0), (0, 1), (1, 1)],
        [(1, 0), (1, 1), (2, 1), (2, 2)],
        [(1, 1), (2, 1), (0, 2), (1, 2)],
        [(0, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // 4: Z
    [
        [(0, 0), (1, 0), (1, 1), (2, 1)],
        [(2, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (1, 2), (2, 2)],
        [(1, 0), (0, 1), (1, 1), (0, 2)],
    ],
    // 5: J
    [
        [(0, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (2, 2)],
        [(1, 0), (1, 1), (0, 2), (1, 2)],
    ],
    // 6: L
    [
        [(2, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (1, 2), (2, 2)],
        [(0, 1), (1, 1), (2, 1), (0, 2)],
        [(0, 0), (1, 0), (1, 1), (1, 2)],
    ],
];

// SRS Wall Kick tables (y-down, negated from standard y-up SRS spec).
// CW transitions: 0->1, 1->2, 2->3, 3->0
const KICKS_JLSTZ_CW: [[(i8, i8); 5]; 4] = [
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],  // 0 -> 1
    [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],    // 1 -> 2
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],     // 2 -> 3
    [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)], // 3 -> 0
];

// CCW transitions: 0->3, 1->0, 2->1, 3->2 (indexed by `from_rot`)
const KICKS_JLSTZ_CCW: [[(i8, i8); 5]; 4] = [
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],     // 0 -> 3
    [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],    // 1 -> 0
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],  // 2 -> 1
    [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)], // 3 -> 2
];

// I-piece CW transitions: 0->1, 1->2, 2->3, 3->0
const KICKS_I_CW: [[(i8, i8); 5]; 4] = [
    [(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)], // 0 -> 1
    [(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)], // 1 -> 2
    [(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)], // 2 -> 3
    [(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)], // 3 -> 0
];

// I-piece CCW transitions: 0->3, 1->0, 2->1, 3->2
const KICKS_I_CCW: [[(i8, i8); 5]; 4] = [
    [(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)], // 0 -> 3
    [(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)], // 1 -> 0
    [(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)], // 2 -> 1
    [(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)], // 3 -> 2
];

// Portrait mode touch deck buttons (in plan coordinates below STAGE_H)
const PORTRAIT_PAD_Y: f32 = 398.0;
const PORTRAIT_BTN_LEFT: (f32, f32, f32, f32) = (12.0, PORTRAIT_PAD_Y, 54.0, 48.0);
const PORTRAIT_BTN_DOWN: (f32, f32, f32, f32) = (72.0, PORTRAIT_PAD_Y, 54.0, 48.0);
const PORTRAIT_BTN_RIGHT: (f32, f32, f32, f32) = (132.0, PORTRAIT_PAD_Y, 54.0, 48.0);
const PORTRAIT_BTN_HOLD: (f32, f32, f32, f32) = (196.0, PORTRAIT_PAD_Y, 54.0, 48.0);
const PORTRAIT_BTN_ROT: (f32, f32, f32, f32) = (256.0, PORTRAIT_PAD_Y, 54.0, 48.0);
const PORTRAIT_BTN_DROP: (f32, f32, f32, f32) = (316.0, PORTRAIT_PAD_Y, 54.0, 48.0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub key_repeat: KeyRepeat,
    pub best: u32,
    pub score: u32,
    pub lines: u32,
    pub level: u32,
    pub tetrises: u32,
    pub combo: u32,
    pub elapsed_ms: i32,
    pub gameover: u32,
    pub gameover_emitted: u32,
    pub board: [u8; COLS * VISIBLE_ROWS],
    pub spawn_buf: [u8; COLS * BUFFER_ROWS],
    pub bag: [u8; 7],
    pub bag_pos: u8,
    pub next: [u8; 3],
    pub cur_piece: u8,
    pub cur_rot: u8,
    pub hold_piece: u8,
    pub hold_used: u8,
    pub piece_active: u8,
    pub pad0: [u8; 2],
    pub cur_x: i32,
    pub cur_y: i32,
    pub lock_resets: u32,
    pub clear_mask: u32,
    pub clear_count: u32,
    pub pending_keys: u32,
    pub touch_hold_btn: u32,
    pub drag_active: u32,
    pub drag_moved: u32,
    pub drag_age_ms: i32,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_last_x: f32,
    pub drag_last_y: f32,
    pub fall_accum_ms: f32,
    pub soft_accum_ms: f32,
    pub lock_ms: f32,
    pub clear_timer_ms: f32,
    pub touch_repeat_ms: f32,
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
            lines: 0,
            level: 1,
            tetrises: 0,
            combo: 0,
            elapsed_ms: 0,
            gameover: 0,
            gameover_emitted: 0,
            board: [0; COLS * VISIBLE_ROWS],
            spawn_buf: [0; COLS * BUFFER_ROWS],
            bag: [0, 1, 2, 3, 4, 5, 6],
            bag_pos: 7,
            next: [0; 3],
            cur_piece: 0,
            cur_rot: 0,
            hold_piece: 0,
            hold_used: 0,
            piece_active: 0,
            pad0: [0; 2],
            cur_x: 3,
            cur_y: 1,
            lock_resets: 0,
            clear_mask: 0,
            clear_count: 0,
            pending_keys: 0,
            touch_hold_btn: TOUCH_NONE,
            drag_active: 0,
            drag_moved: 0,
            drag_age_ms: 0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_last_x: 0.0,
            drag_last_y: 0.0,
            fall_accum_ms: 0.0,
            soft_accum_ms: 0.0,
            lock_ms: 0.0,
            clear_timer_ms: 0.0,
            touch_repeat_ms: 0.0,
        }
    }
}

pub struct Tetromino {
    s: Save,
    fx: Particles<128>,
    popups: Popups<6>,
    shake: Shake,
    hover_icon: Option<Icon>,
    has_portrait_pad: bool,
}

impl Default for Tetromino {
    fn default() -> Self {
        Self::new()
    }
}

fn start_level_for_opt(opt0: i32) -> u32 {
    match opt0 {
        1 => 5,
        2 => 9,
        _ => 1,
    }
}

fn gravity_ms(level: u32) -> f32 {
    if level >= 10 {
        (100.0 - ((level - 10) as f32) * 5.0).max(45.0)
    } else {
        (600.0 - (level as f32) * 50.0).max(100.0)
    }
}

fn hit_rect(px: f32, py: f32, r: (f32, f32, f32, f32)) -> bool {
    px >= r.0 && px <= r.0 + r.2 && py >= r.1 && py <= r.1 + r.3
}

impl Tetromino {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn start_level(&self) -> u32 {
        start_level_for_opt(self.s.opt[0])
    }

    fn get_cell(&self, col: i32, row: i32) -> u8 {
        if col < 0 || col >= COLS as i32 || row >= TOTAL_ROWS as i32 {
            return 0xff;
        }
        if row < 0 {
            return 0;
        }
        let c = col as usize;
        let r = row as usize;
        if r < BUFFER_ROWS {
            self.s.spawn_buf[r * COLS + c]
        } else {
            self.s.board[(r - BUFFER_ROWS) * COLS + c]
        }
    }

    fn set_cell(&mut self, col: i32, row: i32, val: u8) {
        if col < 0 || col >= COLS as i32 || row < 0 || row >= TOTAL_ROWS as i32 {
            return;
        }
        let c = col as usize;
        let r = row as usize;
        if r < BUFFER_ROWS {
            self.s.spawn_buf[r * COLS + c] = val;
        } else {
            self.s.board[(r - BUFFER_ROWS) * COLS + c] = val;
        }
    }

    fn can_place(&self, piece: u8, px: i32, py: i32, rot: u8) -> bool {
        let p = (piece as usize) % 7;
        let r = (rot as usize) % 4;
        for &(dx, dy) in &SHAPES[p][r] {
            if self.get_cell(px + dx as i32, py + dy as i32) != 0 {
                return false;
            }
        }
        true
    }

    fn pop_bag(&mut self) -> u8 {
        if self.s.bag_pos >= 7 {
            self.s.bag = [0, 1, 2, 3, 4, 5, 6];
            self.s.rng.shuffle(&mut self.s.bag);
            self.s.bag_pos = 0;
        }
        let idx = self.s.bag_pos as usize;
        self.s.bag_pos += 1;
        self.s.bag[idx]
    }

    fn spawn_piece(&mut self, piece: u8) -> bool {
        self.s.cur_piece = piece % 7;
        self.s.cur_rot = 0;
        self.s.cur_x = 3;
        self.s.cur_y = 1;
        self.s.fall_accum_ms = 0.0;
        self.s.soft_accum_ms = 0.0;
        self.s.lock_ms = 0.0;
        self.s.lock_resets = 0;
        if !self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y, self.s.cur_rot) {
            self.s.piece_active = 0;
            return false;
        }
        // Standard guideline immediate drop into visible skyline if clear
        if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
            self.s.cur_y += 1;
        }
        self.s.piece_active = 1;
        true
    }

    fn spawn_from_queue(&mut self) -> bool {
        let p = self.s.next[0];
        self.s.next[0] = self.s.next[1];
        self.s.next[1] = self.s.next[2];
        self.s.next[2] = self.pop_bag();
        self.spawn_piece(p)
    }

    fn ghost_y(&self) -> i32 {
        let mut gy = self.s.cur_y;
        while self.can_place(self.s.cur_piece, self.s.cur_x, gy + 1, self.s.cur_rot) {
            gy += 1;
        }
        gy
    }

    fn is_grounded(&self) -> bool {
        !self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot)
    }

    fn on_piece_adjusted(&mut self, was_grounded: bool) {
        if was_grounded && self.s.lock_resets < MAX_LOCK_RESETS {
            self.s.lock_ms = 0.0;
            self.s.lock_resets += 1;
        }
    }

    fn try_move_x(&mut self, dx: i32) -> bool {
        if self.s.piece_active == 0 || self.s.gameover != 0 {
            return false;
        }
        let was_grounded = self.is_grounded();
        if self.can_place(self.s.cur_piece, self.s.cur_x + dx, self.s.cur_y, self.s.cur_rot) {
            self.s.cur_x += dx;
            self.on_piece_adjusted(was_grounded);
            return true;
        }
        false
    }

    fn try_rotate(&mut self, cw: bool) -> bool {
        if self.s.piece_active == 0 || self.s.gameover != 0 {
            return false;
        }
        if self.s.cur_piece == 1 {
            // O piece stays symmetric; still count as crisp visual snap if needed
            return false;
        }
        let was_grounded = self.is_grounded();
        let from_rot = (self.s.cur_rot as usize) % 4;
        let to_rot = if cw { (from_rot + 1) % 4 } else { (from_rot + 3) % 4 } as u8;
        let kicks = match (self.s.cur_piece == 0, cw) {
            (true, true) => &KICKS_I_CW[from_rot],
            (true, false) => &KICKS_I_CCW[from_rot],
            (false, true) => &KICKS_JLSTZ_CW[from_rot],
            (false, false) => &KICKS_JLSTZ_CCW[from_rot],
        };
        for &(kx, ky) in kicks {
            let nx = self.s.cur_x + kx as i32;
            let ny = self.s.cur_y + ky as i32;
            if self.can_place(self.s.cur_piece, nx, ny, to_rot) {
                self.s.cur_x = nx;
                self.s.cur_y = ny;
                self.s.cur_rot = to_rot;
                self.on_piece_adjusted(was_grounded);
                return true;
            }
        }
        false
    }

    fn try_hold(&mut self) -> u32 {
        if self.s.piece_active == 0 || self.s.gameover != 0 || self.s.hold_used != 0 {
            return 0;
        }
        self.s.hold_used = 1;
        let cur = self.s.cur_piece;
        let ok = if self.s.hold_piece == 0 {
            self.s.hold_piece = cur + 1;
            self.spawn_from_queue()
        } else {
            let swapped = self.s.hold_piece - 1;
            self.s.hold_piece = cur + 1;
            self.spawn_piece(swapped)
        };
        if !ok {
            return self.trigger_gameover();
        }
        wg::EV_BLIP
    }

    fn trigger_gameover(&mut self) -> u32 {
        self.s.gameover = 1;
        self.s.piece_active = 0;
        self.s.clear_mask = 0;
        self.s.clear_count = 0;
        self.s.best = self.s.best.max(self.s.score);
        let cx = BOARD_X + BOARD_W * 0.5;
        let cy = BOARD_Y + 40.0;
        self.fx.burst(&mut self.s.rng, cx, cy, 24, 150.0, 4.5, 600, C_RED, 160.0);
        self.fx.burst(&mut self.s.rng, cx, cy, 16, 110.0, 3.5, 480, C_GOLD, 120.0);
        self.shake.trigger(6.5, 360);
        self.popups.push("TOP OUT!", cx, cy, 14.0, C_RED, 1100);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            wg::EV_GAMEOVER | wg::EV_LOSE
        } else {
            0
        }
    }

    fn lock_active_piece(&mut self) -> u32 {
        if self.s.piece_active == 0 || self.s.gameover != 0 {
            return 0;
        }
        let p = (self.s.cur_piece as usize) % 7;
        let r = (self.s.cur_rot as usize) % 4;
        let mut all_above_skyline = true;
        for &(dx, dy) in &SHAPES[p][r] {
            let cx = self.s.cur_x + dx as i32;
            let cy = self.s.cur_y + dy as i32;
            if cy >= BUFFER_ROWS as i32 {
                all_above_skyline = false;
            }
            self.set_cell(cx, cy, self.s.cur_piece + 1);
        }

        if all_above_skyline {
            return self.trigger_gameover();
        }

        let mut clear_mask = 0u32;
        let mut clear_count = 0u32;
        for vr in 0..VISIBLE_ROWS {
            let row_start = vr * COLS;
            if self.s.board[row_start..row_start + COLS].iter().all(|&c| c != 0) {
                clear_mask |= 1 << vr;
                clear_count += 1;
            }
        }

        if clear_count > 0 {
            let line_pts = match clear_count {
                1 => 40,
                2 => 100,
                3 => 300,
                _ => 1200,
            } * self.s.level;
            self.s.score = self.s.score.saturating_add(line_pts);
            self.s.lines = self.s.lines.saturating_add(clear_count);
            if clear_count >= 4 {
                self.s.tetrises = self.s.tetrises.saturating_add(1);
            }
            self.s.combo = self.s.combo.saturating_add(1);
            self.s.best = self.s.best.max(self.s.score);

            let new_level = self.start_level() + self.s.lines / 10;
            let leveled = new_level > self.s.level;
            self.s.level = new_level;

            let mut avg_y = 0.0f32;
            let mut n = 0.0f32;
            for vr in 0..VISIBLE_ROWS {
                if (clear_mask & (1 << vr)) == 0 {
                    continue;
                }
                let ry = BOARD_Y + (vr as f32 + 0.5) * CELL;
                avg_y += ry;
                n += 1.0;
                for col in 0..COLS {
                    let cell_v = self.s.board[vr * COLS + col];
                    let color =
                        if (1..=7).contains(&cell_v) { PIECE_THEMES[(cell_v - 1) as usize].hi } else { C_WHITE };
                    if col % 2 == 0 {
                        let rx = BOARD_X + (col as f32 + 0.5) * CELL;
                        self.fx.burst(&mut self.s.rng, rx, ry, 3, 95.0, 2.8, 360, color, 140.0);
                    }
                }
            }
            let pop_y = if n > 0.0 { avg_y / n } else { BOARD_Y + BOARD_H * 0.5 };
            let pop_x = BOARD_X + BOARD_W * 0.5;
            let (label, pop_col) = match clear_count {
                4 => (format!("TETRIS! +{line_pts}"), C_GOLD),
                3 => (format!("TRIPLE! +{line_pts}"), C_CYAN),
                2 => (format!("DOUBLE! +{line_pts}"), C_GREEN),
                _ => (format!("+{line_pts}"), C_ICE),
            };
            self.popups.push(&label, pop_x, pop_y - 4.0, if clear_count >= 4 { 13.5 } else { 11.5 }, pop_col, 850);
            if leveled {
                self.popups.push("LEVEL UP!", pop_x, (pop_y - 22.0).max(BOARD_Y + 14.0), 12.0, C_YELLOW, 950);
            }
            let shake_amp = match clear_count {
                4 => 5.0,
                3 => 3.5,
                2 => 2.2,
                _ => 1.2,
            };
            self.shake.trigger(shake_amp, 220);

            self.s.piece_active = 0;
            self.s.clear_mask = clear_mask;
            self.s.clear_count = clear_count;
            self.s.clear_timer_ms = CLEAR_FLASH_MS;

            let mut ev = wg::EV_HIT;
            if leveled {
                ev |= wg::EV_LEVEL;
            }
            return ev;
        }

        self.s.combo = 0;
        self.s.hold_used = 0;
        self.s.best = self.s.best.max(self.s.score);
        if !self.spawn_from_queue() {
            return self.trigger_gameover();
        }
        wg::EV_BLIP
    }

    fn collapse_cleared_lines(&mut self) -> u32 {
        let mask = self.s.clear_mask;
        if mask != 0 {
            let mut write_y = (TOTAL_ROWS as i32) - 1;
            for read_y in (0..TOTAL_ROWS as i32).rev() {
                if read_y >= BUFFER_ROWS as i32 && (mask & (1 << (read_y - BUFFER_ROWS as i32))) != 0 {
                    continue;
                }
                if write_y != read_y {
                    for x in 0..COLS as i32 {
                        let v = self.get_cell(x, read_y);
                        self.set_cell(x, write_y, v);
                    }
                }
                write_y -= 1;
            }
            while write_y >= 0 {
                for x in 0..COLS as i32 {
                    self.set_cell(x, write_y, 0);
                }
                write_y -= 1;
            }
        }
        self.s.clear_mask = 0;
        self.s.clear_count = 0;
        self.s.clear_timer_ms = 0.0;
        self.s.hold_used = 0;
        if !self.spawn_from_queue() {
            return self.trigger_gameover();
        }
        0
    }

    fn hard_drop(&mut self) -> u32 {
        if self.s.piece_active == 0 || self.s.gameover != 0 {
            return 0;
        }
        let mut rows = 0u32;
        while self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
            self.s.cur_y += 1;
            rows += 1;
        }
        self.s.score = self.s.score.saturating_add(rows * 2);
        self.s.best = self.s.best.max(self.s.score);

        // Landing spark particles at piece base
        let p = (self.s.cur_piece as usize) % 7;
        let r = (self.s.cur_rot as usize) % 4;
        let theme = PIECE_THEMES[p];
        if rows > 0 {
            for &(dx, dy) in &SHAPES[p][r] {
                let gy = self.s.cur_y + dy as i32;
                if gy >= BUFFER_ROWS as i32 {
                    let sx = BOARD_X + (self.s.cur_x + dx as i32) as f32 * CELL + CELL * 0.5;
                    let sy = BOARD_Y + (gy - BUFFER_ROWS as i32) as f32 * CELL + CELL;
                    self.fx.burst(&mut self.s.rng, sx, sy, 2, 48.0, 2.1, 210, theme.hi, 110.0);
                }
            }
            self.shake.trigger(1.2, 70);
        }

        self.lock_active_piece()
    }

    fn draw_mino(&self, s: &mut Screen, x: f32, y: f32, sz: f32, theme: PieceTheme, alpha: f32) {
        if alpha <= 0.01 || sz <= 2.0 {
            return;
        }
        let rad = (sz * 0.14).clamp(1.0, 2.6);
        s.rect(x + 0.3, y + 0.3, sz - 0.6, sz - 0.6, rad, theme.lo, alpha);
        s.rect_grad(
            x + 1.1,
            y + 1.1,
            sz - 2.2,
            sz - 2.2,
            (rad - 0.5).max(0.5),
            mix(theme.hi, theme.base, 0.34),
            theme.base,
            alpha,
        );
        // Glossy top-left bevel highlight & bottom-right bevel shade
        let b = (sz * 0.11).clamp(0.8, 1.8);
        s.line(x + 1.5, y + 1.1, x + sz - 1.7, y + 1.1, b * 0.55, theme.hi, 0.85 * alpha);
        s.line(x + 1.1, y + 1.5, x + 1.1, y + sz - 1.7, b * 0.55, theme.hi, 0.7 * alpha);
        s.line(x + 1.7, y + sz - 1.1, x + sz - 1.4, y + sz - 1.1, b * 0.55, theme.lo, 0.9 * alpha);
        s.line(x + sz - 1.1, y + 1.7, x + sz - 1.1, y + sz - 1.4, b * 0.55, theme.lo, 0.85 * alpha);
        // Inner jewel facet + top-left glint
        if sz >= 10.0 {
            let pad = sz * 0.24;
            s.rect(x + pad, y + pad, sz - pad * 2.0, sz - pad * 2.0, 1.0, theme.hi, 0.22 * alpha);
            s.rect(x + 2.2, y + 2.1, (sz * 0.22).max(2.0), (sz * 0.11).max(1.3), 0.6, C_WHITE, 0.52 * alpha);
        }
    }

    fn draw_mini_piece(&self, s: &mut Screen, piece: u8, cx: f32, cy: f32, cell_sz: f32, alpha: f32) {
        let p = (piece as usize) % 7;
        let shape = SHAPES[p][0];
        let mut min_x = 4i8;
        let mut max_x = 0i8;
        let mut min_y = 4i8;
        let mut max_y = 0i8;
        for &(dx, dy) in &shape {
            min_x = min_x.min(dx);
            max_x = max_x.max(dx);
            min_y = min_y.min(dy);
            max_y = max_y.max(dy);
        }
        let pw = (max_x - min_x + 1) as f32 * cell_sz;
        let ph = (max_y - min_y + 1) as f32 * cell_sz;
        let ox = cx - pw * 0.5 - min_x as f32 * cell_sz;
        let oy = cy - ph * 0.5 - min_y as f32 * cell_sz;
        let theme = PIECE_THEMES[p];
        for &(dx, dy) in &shape {
            self.draw_mino(s, ox + dx as f32 * cell_sz, oy + dy as f32 * cell_sz, cell_sz, theme, alpha);
        }
    }

    fn draw_panel_box(s: &mut Screen, x: f32, y: f32, w: f32, h: f32, accent: u32) {
        s.rect(x, y, w, h, 6.0, C_PANEL_BG, 0.94);
        s.rect_outline(x, y, w, h, 6.0, 0.9, mix(accent, C_PANEL_BORDER, 0.65), 0.85);
        s.line(x + 6.0, y + 1.0, x + w - 6.0, y + 1.0, 0.6, C_ICE, 0.3);
    }

    fn draw_portrait_pad(&self, s: &mut Screen) {
        let btns = [
            (PORTRAIT_BTN_LEFT, "<", false, self.s.touch_hold_btn == TOUCH_LEFT),
            (PORTRAIT_BTN_DOWN, "SOFT", false, self.s.touch_hold_btn == TOUCH_DOWN),
            (PORTRAIT_BTN_RIGHT, ">", false, self.s.touch_hold_btn == TOUCH_RIGHT),
            (PORTRAIT_BTN_HOLD, "HOLD", false, false),
            (PORTRAIT_BTN_ROT, "ROT", true, false),
            (PORTRAIT_BTN_DROP, "DROP", true, false),
        ];
        for (rect, label, accent, pressed) in btns {
            let col = if accent { C_CYAN } else { C_PANEL_BORDER };
            let fill = if pressed { mix(col, C_PANEL_BG, 0.35) } else { C_PANEL_BG };
            s.rect(rect.0, rect.1, rect.2, rect.3, 8.0, fill, 0.94);
            s.rect_outline(rect.0, rect.1, rect.2, rect.3, 8.0, 1.0, col, if pressed { 1.0 } else { 0.72 });
            s.text_c(label, rect.0 + rect.2 * 0.5, rect.1 + rect.3 * 0.5, 10.5, C_WHITE, 0.95);
        }
        s.text_c(
            "SWIPE: MOVE / DROP / HOLD   ·   TAP: ROTATE",
            STAGE_W * 0.5,
            PORTRAIT_PAD_Y + 64.0,
            8.2,
            C_MUTED,
            0.9,
        );
    }
}

impl Game for Tetromino {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[3];

    fn new() -> Self {
        let mut g = Tetromino {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            has_portrait_pad: false,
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
        let start_lvl = start_level_for_opt(opt[0]);
        self.s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed), best, level: start_lvl, ..Save::default() };
        self.s.bag_pos = 7;
        for i in 0..3 {
            self.s.next[i] = self.pop_bag();
        }
        self.spawn_from_queue();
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

        if self.s.drag_active != 0 {
            self.s.drag_age_ms = self.s.drag_age_ms.saturating_add(dt_ms);
        }

        if self.s.gameover != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let mut events = 0u32;

        // Handle active line-clear flash animation
        if self.s.clear_mask != 0 {
            self.s.clear_timer_ms -= dt_ms as f32;
            if self.s.clear_timer_ms <= 0.0 {
                events |= self.collapse_cleared_lines();
            }
            return events;
        }

        // Process queued keys from Game::key() (`c` hold, `e` rot CW, `q` rot CCW)
        let pending = self.s.pending_keys;
        self.s.pending_keys = 0;
        if (pending & KEY_HOLD) != 0 {
            events |= self.try_hold();
            if self.s.gameover != 0 {
                return events;
            }
        }
        if (pending & KEY_ROT_CW) != 0 && self.try_rotate(true) {
            events |= wg::EV_BLIP;
        }
        if (pending & KEY_ROT_CCW) != 0 && self.try_rotate(false) {
            events |= wg::EV_BLIP;
        }

        // Hold (`B`)
        if (input.pressed & wg::B) != 0 {
            events |= self.try_hold();
            if self.s.gameover != 0 {
                return events;
            }
        }

        // Rotate CW (`UP`)
        if (input.pressed & wg::UP) != 0 && self.try_rotate(true) {
            events |= wg::EV_BLIP;
        }

        // Smooth DAS lateral movement (`LEFT` / `RIGHT`) via wg::KeyRepeat
        let horiz_input = Input {
            held: input.held & (wg::LEFT | wg::RIGHT),
            pressed: input.pressed & (wg::LEFT | wg::RIGHT),
            dt: dt_ms,
        };
        let dir_bits = self.s.key_repeat.dirs(&horiz_input);
        let go_left = (dir_bits & wg::LEFT) != 0 && (dir_bits & wg::RIGHT) == 0;
        let go_right = (dir_bits & wg::RIGHT) != 0 && (dir_bits & wg::LEFT) == 0;
        if go_left {
            if self.try_move_x(-1) && (horiz_input.pressed & wg::LEFT) != 0 {
                events |= wg::EV_BLIP;
            }
        } else if go_right {
            if self.try_move_x(1) && (horiz_input.pressed & wg::RIGHT) != 0 {
                events |= wg::EV_BLIP;
            }
        }

        // Portrait held touch buttons (<, >, SOFT)
        if self.s.touch_hold_btn != TOUCH_NONE {
            self.s.touch_repeat_ms += dt_ms as f32;
            while self.s.touch_repeat_ms >= TOUCH_HOLD_RATE_MS {
                self.s.touch_repeat_ms -= TOUCH_HOLD_RATE_MS;
                match self.s.touch_hold_btn {
                    TOUCH_LEFT => {
                        self.try_move_x(-1);
                    }
                    TOUCH_RIGHT => {
                        self.try_move_x(1);
                    }
                    TOUCH_DOWN => {
                        if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                            self.s.cur_y += 1;
                            self.s.score = self.s.score.saturating_add(1);
                            self.s.best = self.s.best.max(self.s.score);
                            self.s.fall_accum_ms = 0.0;
                        }
                    }
                    _ => {}
                }
            }
        }

        // Hard drop (`A` / Space / Z)
        if (input.pressed & wg::A) != 0 {
            events |= self.hard_drop();
            return events;
        }

        // Soft drop (`DOWN`) & gravity step
        let grav = gravity_ms(self.s.level);
        if (input.pressed & wg::DOWN) != 0 {
            self.s.soft_accum_ms = 0.0;
            if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                self.s.cur_y += 1;
                self.s.score = self.s.score.saturating_add(1);
                self.s.best = self.s.best.max(self.s.score);
                self.s.fall_accum_ms = 0.0;
            }
        } else if (input.held & wg::DOWN) != 0 {
            let soft_step = grav.min(SOFT_DROP_MAX_MS);
            self.s.soft_accum_ms += dt_ms as f32;
            let mut drops = 0;
            while self.s.soft_accum_ms >= soft_step && drops < 4 {
                self.s.soft_accum_ms -= soft_step;
                drops += 1;
                if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                    self.s.cur_y += 1;
                    self.s.score = self.s.score.saturating_add(1);
                    self.s.best = self.s.best.max(self.s.score);
                    self.s.fall_accum_ms = 0.0;
                } else {
                    break;
                }
            }
        } else {
            self.s.soft_accum_ms = 0.0;
        }

        if self.is_grounded() {
            self.s.fall_accum_ms = 0.0;
            self.s.lock_ms += dt_ms as f32;
            if self.s.lock_ms >= LOCK_DELAY_MS {
                events |= self.lock_active_piece();
                return events;
            }
        } else {
            self.s.lock_ms = 0.0;
            self.s.fall_accum_ms += dt_ms as f32;
            let mut fell = 0;
            while self.s.fall_accum_ms >= grav && fell < 4 {
                self.s.fall_accum_ms -= grav;
                fell += 1;
                if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                    self.s.cur_y += 1;
                } else {
                    self.s.fall_accum_ms = 0.0;
                    break;
                }
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        let mut events = 0u32;

        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.gameover != 0 || self.s.clear_mask != 0 || self.s.piece_active == 0 {
                return 0;
            }

            // Portrait virtual pad buttons below STAGE_H
            if self.has_portrait_pad && p.y > STAGE_H + 4.0 {
                if hit_rect(p.x, p.y, PORTRAIT_BTN_LEFT) {
                    if self.try_move_x(-1) {
                        events |= wg::EV_BLIP;
                    }
                    self.s.touch_hold_btn = TOUCH_LEFT;
                    self.s.touch_repeat_ms = TOUCH_HOLD_RATE_MS - TOUCH_HOLD_DELAY_MS;
                    return events;
                }
                if hit_rect(p.x, p.y, PORTRAIT_BTN_RIGHT) {
                    if self.try_move_x(1) {
                        events |= wg::EV_BLIP;
                    }
                    self.s.touch_hold_btn = TOUCH_RIGHT;
                    self.s.touch_repeat_ms = TOUCH_HOLD_RATE_MS - TOUCH_HOLD_DELAY_MS;
                    return events;
                }
                if hit_rect(p.x, p.y, PORTRAIT_BTN_DOWN) {
                    if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                        self.s.cur_y += 1;
                        self.s.score = self.s.score.saturating_add(1);
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.fall_accum_ms = 0.0;
                    }
                    self.s.touch_hold_btn = TOUCH_DOWN;
                    self.s.touch_repeat_ms = 0.0;
                    return events;
                }
                if hit_rect(p.x, p.y, PORTRAIT_BTN_HOLD) {
                    return self.try_hold();
                }
                if hit_rect(p.x, p.y, PORTRAIT_BTN_ROT) {
                    if self.try_rotate(true) {
                        return wg::EV_BLIP;
                    }
                    return 0;
                }
                if hit_rect(p.x, p.y, PORTRAIT_BTN_DROP) {
                    return self.hard_drop();
                }
            }

            // Clicking the HOLD bay directly swaps the held piece
            if hit_rect(p.x, p.y, (LEFT_PANEL_X, BOARD_Y, SIDE_PANEL_W, 78.0)) {
                return self.try_hold();
            }

            if p.inside {
                self.s.drag_active = 1;
                self.s.drag_moved = 0;
                self.s.drag_age_ms = 0;
                self.s.drag_start_x = p.x;
                self.s.drag_start_y = p.y;
                self.s.drag_last_x = p.x;
                self.s.drag_last_y = p.y;
            }
        }

        if self.s.drag_active != 0 && (p.held & wg::M_LEFT) != 0 && p.inside {
            let dx_step = p.x - self.s.drag_last_x;
            if dx_step.abs() >= SWIPE_STEP_X {
                let dir = if dx_step > 0.0 { 1 } else { -1 };
                let steps = (dx_step.abs() / SWIPE_STEP_X).floor() as i32;
                for _ in 0..steps.min(4) {
                    self.try_move_x(dir);
                    self.s.drag_last_x += dir as f32 * SWIPE_STEP_X;
                }
                self.s.drag_moved = 1;
                self.s.drag_last_y = p.y;
            } else if self.s.drag_moved == 0 {
                let total_dx = p.x - self.s.drag_start_x;
                let total_dy = p.y - self.s.drag_start_y;
                if total_dy >= SWIPE_FAST_DROP_DY
                    && total_dy > total_dx.abs() * 1.35
                    && self.s.drag_age_ms <= SWIPE_FAST_MS
                {
                    self.s.drag_moved = 1;
                    self.s.drag_active = 0;
                    return self.hard_drop();
                } else if total_dy <= SWIPE_HOLD_UP_DY && (-total_dy) > total_dx.abs() * 1.35 {
                    self.s.drag_moved = 1;
                    self.s.drag_active = 0;
                    return self.try_hold();
                }
            } else {
                // Slow downward drag after horizontal tracking soft-drops
                let dy_step = p.y - self.s.drag_last_y;
                if dy_step >= CELL {
                    let steps = (dy_step / CELL).floor() as i32;
                    for _ in 0..steps.min(4) {
                        if self.can_place(self.s.cur_piece, self.s.cur_x, self.s.cur_y + 1, self.s.cur_rot) {
                            self.s.cur_y += 1;
                            self.s.score = self.s.score.saturating_add(1);
                            self.s.best = self.s.best.max(self.s.score);
                            self.s.fall_accum_ms = 0.0;
                        }
                        self.s.drag_last_y += CELL;
                    }
                }
            }
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.touch_hold_btn = TOUCH_NONE;
            if self.s.drag_active != 0 && self.s.drag_moved == 0 && p.inside && self.s.gameover == 0 {
                if self.try_rotate(true) {
                    events |= wg::EV_BLIP;
                }
            }
            self.s.drag_active = 0;
            self.s.drag_moved = 0;
        }

        events
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        match char::from_u32(code as u32) {
            Some('c') => {
                self.s.pending_keys |= KEY_HOLD;
                true
            }
            Some('e') => {
                self.s.pending_keys |= KEY_ROT_CW;
                true
            }
            Some('q') => {
                self.s.pending_keys |= KEY_ROT_CCW;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);

            // Subtle icy Flash-inspired outer lattice lines
            let mut gx = (bx0 / 24.0).floor() * 24.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.3, C_GRID_SUB, 0.32);
                gx += 24.0;
            }
            let mut gy = (by0 / 24.0).floor() * 24.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.3, C_GRID_SUB, 0.32);
                gy += 24.0;
            }

            // Stage bezel card for the classic 382x380 frame
            s.rect(2.0, 2.0, STAGE_W - 4.0, STAGE_H - 4.0, 9.0, C_BG_OUTER, 0.72);
            s.rect_outline(2.0, 2.0, STAGE_W - 4.0, STAGE_H - 4.0, 9.0, 1.0, C_PANEL_BORDER, 0.55);

            // Well frame & 10x20 matrix grid
            s.rect(BOARD_X - 4.0, BOARD_Y - 4.0, BOARD_W + 8.0, BOARD_H + 8.0, 6.0, C_PANEL_INNER, 0.98);
            s.rect_outline(BOARD_X - 4.0, BOARD_Y - 4.0, BOARD_W + 8.0, BOARD_H + 8.0, 6.0, 1.4, C_ICE, 0.72);
            s.rect_outline(BOARD_X - 2.0, BOARD_Y - 2.0, BOARD_W + 4.0, BOARD_H + 4.0, 4.0, 0.8, C_PANEL_BORDER, 0.85);
            for col in 1..COLS {
                let x = BOARD_X + col as f32 * CELL;
                s.line(x, BOARD_Y, x, BOARD_Y + BOARD_H, 0.35, C_GRID_LINE, 0.65);
            }
            for row in 1..VISIBLE_ROWS {
                let y = BOARD_Y + row as f32 * CELL;
                s.line(BOARD_X, y, BOARD_X + BOARD_W, y, 0.35, C_GRID_LINE, 0.65);
            }
        });

        let (vx0, vy0, vx1, vy1) = s.visible();
        self.has_portrait_pad = vy1 > STAGE_H + 56.0;

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Top bar
            let lvl_opt = self.start_level();
            s.rect(8.0, 6.0, 212.0, 22.0, 6.0, C_PANEL_BG, 0.92);
            s.rect_outline(8.0, 6.0, 212.0, 22.0, 6.0, 0.85, C_PANEL_BORDER, 0.78);
            s.text("FLASH TETRIS", 16.0, 17.0, 11.0, C_ICE, 1.0);
            let mode_str = format!("START L{lvl_opt}");
            let mode_col = match self.s.opt[0] {
                1 => C_GOLD,
                2 => C_RED,
                _ => C_CYAN,
            };
            s.rect(144.0, 9.0, 68.0, 16.0, 4.0, mode_col, 0.18);
            s.rect_outline(144.0, 9.0, 68.0, 16.0, 4.0, 0.7, mode_col, 0.82);
            s.text_c(&mode_str, 178.0, 17.0, 8.6, mode_col, 1.0);

            // Best badge
            s.rect(226.0, 6.0, 114.0, 22.0, 6.0, C_PANEL_BG, 0.92);
            s.rect_outline(226.0, 6.0, 114.0, 22.0, 6.0, 0.85, C_PANEL_BORDER, 0.78);
            let best_str = format!("BEST {}", self.best());
            s.text_c(&best_str, 283.0, 17.0, 9.5, C_GOLD, 1.0);

            // Left Panel: HOLD / SCORE / LINES / LEVEL
            Self::draw_panel_box(s, LEFT_PANEL_X, BOARD_Y, SIDE_PANEL_W, 78.0, C_CYAN);
            s.text_c("HOLD", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 11.0, 9.2, C_CYAN, 1.0);
            s.rect(LEFT_PANEL_X + 8.0, BOARD_Y + 20.0, SIDE_PANEL_W - 16.0, 44.0, 4.0, C_PANEL_INNER, 0.95);
            if self.s.hold_piece >= 1 && self.s.hold_piece <= 7 {
                let a = if self.s.hold_used != 0 { 0.42 } else { 1.0 };
                self.draw_mini_piece(
                    s,
                    self.s.hold_piece - 1,
                    LEFT_PANEL_X + SIDE_PANEL_W * 0.5,
                    BOARD_Y + 42.0,
                    12.0,
                    a,
                );
            } else {
                s.text_c("-", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 42.0, 11.0, C_MUTED, 0.55);
            }
            s.text_c("X / C", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 71.0, 7.2, C_MUTED, 0.85);

            // SCORE box
            Self::draw_panel_box(s, LEFT_PANEL_X, BOARD_Y + 86.0, SIDE_PANEL_W, 56.0, C_GOLD);
            s.text_c("SCORE", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 99.0, 8.8, C_MUTED, 1.0);
            let score_str = format!("{}", self.s.score);
            let sc_sz = s.fit_size(&score_str, 15.0, SIDE_PANEL_W - 14.0);
            s.text_c(&score_str, LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 123.0, sc_sz, C_WHITE, 1.0);

            // LINES box with 10-line progress bar
            Self::draw_panel_box(s, LEFT_PANEL_X, BOARD_Y + 150.0, SIDE_PANEL_W, 60.0, C_GREEN);
            s.text_c("LINES", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 163.0, 8.8, C_MUTED, 1.0);
            let lines_str = format!("{}", self.s.lines);
            s.text_c(&lines_str, LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 184.0, 15.0, C_GREEN, 1.0);
            let prog = (self.s.lines % 10) as f32 / 10.0;
            s.rect(LEFT_PANEL_X + 10.0, BOARD_Y + 199.0, SIDE_PANEL_W - 20.0, 4.5, 2.0, C_PANEL_INNER, 1.0);
            if prog > 0.0 {
                s.rect(LEFT_PANEL_X + 10.0, BOARD_Y + 199.0, (SIDE_PANEL_W - 20.0) * prog, 4.5, 2.0, C_GREEN, 0.95);
            }

            // LEVEL box
            Self::draw_panel_box(s, LEFT_PANEL_X, BOARD_Y + 218.0, SIDE_PANEL_W, 60.0, C_CYAN);
            s.text_c("LEVEL", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 231.0, 8.8, C_MUTED, 1.0);
            let lvl_str = format!("{}", self.s.level);
            s.text_c(&lvl_str, LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 252.0, 16.0, C_GOLD, 1.0);
            let spd_str = format!("{}ms", gravity_ms(self.s.level).round() as i32);
            s.text_c(&spd_str, LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 268.0, 7.6, C_CYAN, 0.88);

            // Left bottom compact controls
            Self::draw_panel_box(s, LEFT_PANEL_X, BOARD_Y + 286.0, SIDE_PANEL_W, 34.0, C_PANEL_BORDER);
            s.text_c("SPACE: DROP", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 298.0, 7.6, C_ICE, 0.9);
            s.text_c("UP / E / Q: ROT", LEFT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 310.0, 7.4, C_MUTED, 0.9);

            // Right Panel: NEXT 3 queue + telemetry
            Self::draw_panel_box(s, RIGHT_PANEL_X, BOARD_Y, SIDE_PANEL_W, 198.0, C_ICE);
            s.text_c("NEXT", RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 12.0, 9.5, C_ICE, 1.0);
            for i in 0..3 {
                let bay_y = BOARD_Y + 22.0 + i as f32 * 56.0;
                let bay_h = 50.0;
                let border_c = if i == 0 { C_CYAN } else { C_GRID_LINE };
                s.rect(RIGHT_PANEL_X + 8.0, bay_y, SIDE_PANEL_W - 16.0, bay_h, 4.0, C_PANEL_INNER, 0.95);
                s.rect_outline(
                    RIGHT_PANEL_X + 8.0,
                    bay_y,
                    SIDE_PANEL_W - 16.0,
                    bay_h,
                    4.0,
                    0.7,
                    border_c,
                    if i == 0 { 0.7 } else { 0.45 },
                );
                let cell_sz = if i == 0 { 12.2 } else { 10.6 };
                let alpha = if i == 0 {
                    1.0
                } else if i == 1 {
                    0.85
                } else {
                    0.72
                };
                self.draw_mini_piece(
                    s,
                    self.s.next[i],
                    RIGHT_PANEL_X + SIDE_PANEL_W * 0.5,
                    bay_y + bay_h * 0.5,
                    cell_sz,
                    alpha,
                );
            }

            // Right lower panel: TIME / TETRISES / PIECE
            Self::draw_panel_box(s, RIGHT_PANEL_X, BOARD_Y + 206.0, SIDE_PANEL_W, 114.0, C_PANEL_BORDER);
            let time_str = wg::clock(self.s.elapsed_ms);
            s.text_c("TIME", RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 219.0, 8.2, C_MUTED, 1.0);
            s.text_c(&time_str, RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 234.0, 12.0, C_ICE, 1.0);
            let tet_str = format!("TETRIS {}", self.s.tetrises);
            s.text_c(&tet_str, RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 256.0, 8.5, C_GOLD, 0.95);
            if self.s.combo > 1 {
                let cmb_str = format!("COMBO x{}", self.s.combo);
                s.text_c(&cmb_str, RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 272.0, 8.5, C_GREEN, 1.0);
            } else {
                let active_str = format!("NOW: {}", PIECE_NAMES[(self.s.cur_piece as usize) % 7]);
                s.text_c(
                    &active_str,
                    RIGHT_PANEL_X + SIDE_PANEL_W * 0.5,
                    BOARD_Y + 272.0,
                    8.5,
                    PIECE_THEMES[(self.s.cur_piece as usize) % 7].hi,
                    0.95,
                );
            }
            s.text_c("ARROWS / WASD", RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 294.0, 7.2, C_MUTED, 0.88);
            s.text_c("R: RESTART", RIGHT_PANEL_X + SIDE_PANEL_W * 0.5, BOARD_Y + 306.0, 7.2, C_MUTED, 0.88);

            // Board cells (clipped cleanly to the 10x20 visible well)
            s.set_clip(BOARD_X, BOARD_Y, BOARD_W, BOARD_H);

            for vr in 0..VISIBLE_ROWS {
                let clearing = (self.s.clear_mask & (1 << vr)) != 0;
                for col in 0..COLS {
                    let v = self.s.board[vr * COLS + col];
                    if v == 0 {
                        continue;
                    }
                    let bx = BOARD_X + col as f32 * CELL;
                    let by = BOARD_Y + vr as f32 * CELL;
                    let theme = PIECE_THEMES[((v - 1) as usize) % 7];
                    if clearing {
                        let t = (self.s.clear_timer_ms / CLEAR_FLASH_MS).clamp(0.0, 1.0);
                        let flash = 0.55 + 0.45 * (t * 14.0).sin().abs();
                        self.draw_mino(s, bx, by, CELL, theme, 0.35 + 0.65 * t);
                        s.rect(bx + 0.5, by + 0.5, CELL - 1.0, CELL - 1.0, 2.0, C_WHITE, flash * 0.88);
                    } else {
                        let alpha = if self.s.gameover != 0 { 0.58 } else { 1.0 };
                        self.draw_mino(s, bx, by, CELL, theme, alpha);
                    }
                }
            }

            // Ghost piece & active piece
            if self.s.piece_active != 0 && self.s.clear_mask == 0 && self.s.gameover == 0 {
                let p = (self.s.cur_piece as usize) % 7;
                let r = (self.s.cur_rot as usize) % 4;
                let theme = PIECE_THEMES[p];
                let gy = self.ghost_y();

                if gy > self.s.cur_y {
                    for &(dx, dy) in &SHAPES[p][r] {
                        let row = gy + dy as i32 - BUFFER_ROWS as i32;
                        if row < 0 || row >= VISIBLE_ROWS as i32 {
                            continue;
                        }
                        let gx = BOARD_X + (self.s.cur_x + dx as i32) as f32 * CELL;
                        let gpy = BOARD_Y + row as f32 * CELL;
                        s.rect(gx + 1.2, gpy + 1.2, CELL - 2.4, CELL - 2.4, 2.0, theme.base, 0.16);
                        s.rect_outline(gx + 1.0, gpy + 1.0, CELL - 2.0, CELL - 2.0, 2.0, 1.2, theme.hi, 0.72);
                    }
                }

                // Active piece (brightens gently near lock-delay completion)
                let lock_frac = if self.is_grounded() { (self.s.lock_ms / LOCK_DELAY_MS).clamp(0.0, 1.0) } else { 0.0 };
                for &(dx, dy) in &SHAPES[p][r] {
                    let row = self.s.cur_y + dy as i32 - BUFFER_ROWS as i32;
                    if row < 0 || row >= VISIBLE_ROWS as i32 {
                        continue;
                    }
                    let ax = BOARD_X + (self.s.cur_x + dx as i32) as f32 * CELL;
                    let ay = BOARD_Y + row as f32 * CELL;
                    self.draw_mino(s, ax, ay, CELL, theme, 1.0);
                    if lock_frac > 0.05 {
                        s.rect(ax + 1.0, ay + 1.0, CELL - 2.0, CELL - 2.0, 2.0, C_WHITE, lock_frac * 0.34);
                    }
                }
            }

            s.no_clip();

            // Subtle lock-delay fuse bar beneath the board
            if self.s.piece_active != 0 && self.s.gameover == 0 && self.is_grounded() {
                let rem = 1.0 - (self.s.lock_ms / LOCK_DELAY_MS).clamp(0.0, 1.0);
                s.rect(BOARD_X, BOARD_Y + BOARD_H + 5.0, BOARD_W, 3.0, 1.5, C_PANEL_INNER, 0.9);
                s.rect(BOARD_X, BOARD_Y + BOARD_H + 5.0, BOARD_W * rem, 3.0, 1.5, C_GOLD, 0.95);
            }

            // Game over overlay banner inside the well
            if self.s.gameover != 0 {
                s.rect(BOARD_X + 10.0, BOARD_Y + 114.0, BOARD_W - 20.0, 74.0, 8.0, C_BG_OUTER, 0.9);
                s.rect_outline(BOARD_X + 10.0, BOARD_Y + 114.0, BOARD_W - 20.0, 74.0, 8.0, 1.2, C_RED, 0.9);
                s.text_c("GAME OVER", BOARD_X + BOARD_W * 0.5, BOARD_Y + 136.0, 14.0, C_RED, 1.0);
                let final_str = format!("SCORE {}", self.s.score);
                s.text_c(&final_str, BOARD_X + BOARD_W * 0.5, BOARD_Y + 156.0, 10.5, C_GOLD, 1.0);
                s.text_c("PRESS R TO RETRY", BOARD_X + BOARD_W * 0.5, BOARD_Y + 174.0, 8.2, C_ICE, 0.95);
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        // Restart icon button (outside shake offset so hit-testing always matches)
        Self::controls_row().draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Portrait framing & virtual touch pad when tall viewport exposes extra height
        if vy0 < -35.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.0, C_CYAN, 0.4);
            s.text_c("FLASH TETRIS · 10x20 SRS", STAGE_W * 0.5, -20.0, 12.0, C_ICE, 0.9);
        }
        if self.has_portrait_pad {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.0, C_PANEL_BORDER, 0.45);
            self.draw_portrait_pad(s);
        }
    }

    fn moving(&self) -> bool {
        self.s.gameover == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        h = hash(h, &[hov, self.has_portrait_pad as u8]);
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
        self.s.gameover != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.lines as i32,
            1 => self.s.level as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..=2).contains(&self.s.opt[0]) {
            return false;
        }
        let expected_level = self.start_level() + self.s.lines / 10;
        if self.s.elapsed_ms < 0
            || self.s.level != expected_level
            || self.s.level > 999
            || self.s.gameover > 1
            || self.s.gameover_emitted > 1
            || self.s.bag_pos > 7
            || self.s.cur_piece >= 7
            || self.s.cur_rot >= 4
            || self.s.hold_piece > 7
            || self.s.hold_used > 1
            || self.s.piece_active > 1
            || self.s.lock_resets > MAX_LOCK_RESETS + 5
            || self.s.clear_mask >= (1 << VISIBLE_ROWS)
            || self.s.clear_count > 4
            || self.s.pending_keys > 0x1f
            || self.s.touch_hold_btn > TOUCH_DOWN
            || self.s.drag_active > 1
            || self.s.drag_moved > 1
            || self.s.drag_age_ms < 0
        {
            return false;
        }
        if !(-4..=10).contains(&self.s.cur_x) || !(-4..=TOTAL_ROWS as i32).contains(&self.s.cur_y) {
            return false;
        }
        if self.s.board.iter().any(|&c| c > 7) || self.s.spawn_buf.iter().any(|&c| c > 7) {
            return false;
        }
        let mut bag_mask = 0u8;
        for &p in &self.s.bag {
            if p >= 7 {
                return false;
            }
            bag_mask |= 1 << p;
        }
        if bag_mask != 0x7f {
            return false;
        }
        if self.s.next.iter().any(|&p| p >= 7) {
            return false;
        }
        let floats = [
            self.s.drag_start_x,
            self.s.drag_start_y,
            self.s.drag_last_x,
            self.s.drag_last_y,
            self.s.fall_accum_ms,
            self.s.soft_accum_ms,
            self.s.lock_ms,
            self.s.clear_timer_ms,
            self.s.touch_repeat_ms,
        ];
        if floats.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=10_000.0).contains(&self.s.fall_accum_ms)
            || !(0.0..=10_000.0).contains(&self.s.soft_accum_ms)
            || !(0.0..=10_000.0).contains(&self.s.lock_ms)
            || !(0.0..=10_000.0).contains(&self.s.clear_timer_ms)
            || !(-5000.0..=5000.0).contains(&self.s.touch_repeat_ms)
        {
            return false;
        }

        // Clear transient pointer/animation states on restore
        self.s.drag_active = 0;
        self.s.drag_moved = 0;
        self.s.touch_hold_btn = TOUCH_NONE;
        self.s.pending_keys = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(Tetromino);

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
    fn init_and_start_level_options() {
        let _g = lock_wg();
        for (opt_val, exp_level) in [(0, 1), (1, 5), (2, 9)] {
            assert_eq!(wg_option(0, opt_val), opt_val);
            wg_init(42);
            wg_resize(800, 600);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), 0);
            assert_eq!(wg_stat(1), exp_level);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);

            wg_frame(0, 16);
            assert!(wg_stat(2) > 0);
        }
        assert_eq!(wg_option(0, 0), 0);
    }

    #[test]
    fn seven_bag_srs_kicks_hold_and_hard_drop() {
        let _g = lock_wg();
        let mut g = Tetromino::new();
        g.start(77);

        // Verify 7-bag outputs all 7 distinct pieces in first 7 spawns and next 7 spawns
        let mut seen = 0u8;
        for i in 0..7 {
            seen |= 1 << g.s.cur_piece;
            if i % 2 == 0 {
                g.try_move_x(-3);
            } else {
                g.try_move_x(3);
            }
            let ev = g.hard_drop();
            assert_eq!(ev & wg::EV_GAMEOVER, 0);
        }
        assert_eq!(seen, 0x7f, "first 7 pieces must contain all 7 tetrominoes");

        let mut seen2 = 0u8;
        for i in 0..7 {
            seen2 |= 1 << g.s.cur_piece;
            if i % 2 == 0 {
                g.try_move_x(-3);
            } else {
                g.try_move_x(3);
            }
            let ev = g.hard_drop();
            assert_eq!(ev & wg::EV_GAMEOVER, 0);
        }
        assert_eq!(seen2, 0x7f, "second 7 pieces must also form a full bag");

        // Verify SRS wall kick: place I-piece vertically flush against right wall and rotate CW
        g.start(12);
        g.s.cur_piece = 0; // I
        g.s.cur_rot = 1; // vertical at dx = 2
        g.s.cur_x = 7; // col 9 (rightmost wall)
        g.s.cur_y = 6;
        assert!(g.can_place(0, 7, 6, 1));
        assert!(g.try_rotate(true), "I-piece should wall-kick inward from right wall");
        assert_eq!(g.s.cur_rot, 2);
        assert!(g.can_place(g.s.cur_piece, g.s.cur_x, g.s.cur_y, g.s.cur_rot));

        // Also verify T-piece wall kick against left wall
        g.s.cur_piece = 2; // T
        g.s.cur_rot = 1; // minos at dx=1,2 -> cols 0,1 when cur_x = -1
        g.s.cur_x = -1;
        g.s.cur_y = 8;
        assert!(g.can_place(2, -1, 8, 1));
        assert!(g.try_rotate(true), "T-piece should wall-kick inward from left wall");
        assert_eq!(g.s.cur_rot, 2);
        assert!(g.can_place(g.s.cur_piece, g.s.cur_x, g.s.cur_y, g.s.cur_rot));

        // Verify Hold swap once per lock & score on hard drop
        g.start(55);
        let first_p = g.s.cur_piece;
        let second_p = g.s.next[0];
        let ev_hold1 = g.try_hold();
        assert_ne!(ev_hold1 & wg::EV_BLIP, 0);
        assert_eq!(g.s.hold_piece, first_p + 1);
        assert_eq!(g.s.cur_piece, second_p);
        // Second hold before locking must be ignored
        assert_eq!(g.try_hold(), 0);
        assert_eq!(g.s.cur_piece, second_p);

        // Hard drop gives +2 per dropped row and re-enables Hold
        let score_before = g.score();
        let drop_dist = (g.ghost_y() - g.s.cur_y) as u32;
        assert!(drop_dist > 10);
        g.hard_drop();
        assert_eq!(g.score(), score_before + drop_dist * 2);
        let ev_hold2 = g.try_hold();
        assert_ne!(ev_hold2 & wg::EV_BLIP, 0);
        assert_eq!(g.s.cur_piece, first_p);
    }

    #[test]
    fn line_clear_scoring_and_level_up() {
        let _g = lock_wg();
        let mut g = Tetromino::new();
        g.options()[0] = 1; // Level 5 start
        g.start(99);
        assert_eq!(g.stat(1), 5);

        // Fill bottom 4 visible rows except col 0, drop a vertical I-piece into col 0 -> Tetris!
        for r in 16..20 {
            for c in 1..10 {
                g.s.board[r * COLS + c] = 2;
            }
        }
        g.s.cur_piece = 0; // I
        g.s.cur_rot = 3; // vertical at dx = 1
        g.s.cur_x = -1; // column 0
        g.s.cur_y = 2;
        let drop_rows = (g.ghost_y() - g.s.cur_y) as u32;
        let ev = g.hard_drop();
        assert_ne!(ev & wg::EV_HIT, 0);
        assert_eq!(g.stat(0), 4);
        assert_eq!(g.score(), drop_rows * 2 + 1200 * 5);

        // Tick past line-clear flash so rows collapse and next piece spawns
        for _ in 0..15 {
            g.update(&Input { held: 0, pressed: 0, dt: 16 });
        }
        assert_eq!(g.s.clear_mask, 0);
        assert_eq!(g.s.piece_active, 1);
        assert!(g.s.board[19 * COLS..20 * COLS].iter().all(|&v| v == 0));

        // Clear 6 more lines (two triples) to reach 10 lines -> level up 5 -> 6 with EV_LEVEL!
        for _ in 0..2 {
            for r in 17..20 {
                for c in 1..10 {
                    g.s.board[r * COLS + c] = 3;
                }
            }
            g.s.cur_piece = 0;
            g.s.cur_rot = 3;
            g.s.cur_x = -1;
            g.s.cur_y = 2;
            let ev2 = g.hard_drop();
            for _ in 0..15 {
                g.update(&Input { held: 0, pressed: 0, dt: 16 });
            }
            if g.stat(0) == 10 {
                assert_ne!(ev2 & wg::EV_LEVEL, 0);
            }
        }
        assert_eq!(g.stat(0), 10);
        assert_eq!(g.stat(1), 6);
    }

    #[test]
    fn top_out_emits_gameover_and_lose_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(17);
        wg_resize(800, 600);

        let mut gameover_hits = 0;
        let mut saw_expected_bits = false;
        for f in 0..160 {
            let btn = if f % 2 == 0 { wg::A as i32 } else { 0 };
            let ev = wg_frame(btn, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                gameover_hits += 1;
                if (ev & (wg::EV_GAMEOVER | wg::EV_LOSE) as i32) == (wg::EV_GAMEOVER | wg::EV_LOSE) as i32 {
                    saw_expected_bits = true;
                }
            }
        }
        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER event");
        assert!(saw_expected_bits, "expected EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // Subsequent inputs after top-out must stay over and never re-emit
        for f in 0..20 {
            let ev = wg_frame(if f % 2 == 0 { wg::A as i32 } else { wg::LEFT as i32 }, 16);
            assert_eq!(ev, 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1); // Level 5
        wg_init(88);
        wg_resize(800, 600);

        // Play some moves, hold, and hard drops
        wg_frame(wg::LEFT as i32, 16);
        wg_frame(wg::UP as i32, 16);
        wg_frame(wg::B as i32, 16);
        wg_frame(wg::A as i32, 16);
        wg_frame(0, 16);
        wg_frame(wg::A as i32, 16);

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "Save size {sz} out of bounds");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_lines = wg_stat(0);
        let saved_level = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_over = wg_over();
        assert!(saved_score > 0);
        assert_eq!(saved_level, 5);

        // Advance further so state diverges
        for f in 0..16 {
            wg_frame(if f % 2 == 0 { wg::A as i32 } else { 0 }, 16);
        }
        assert!(wg_score() != saved_score || wg_stat(2) != saved_time);

        // Restore exact snapshot
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_lines);
        assert_eq!(wg_stat(1), saved_level);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_over(), saved_over);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_option(0, 0), 0);
    }

    #[test]
    fn landscape_portrait_colors_and_pointer_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(314);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        assert_eq!(wg_drawn(), 1);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        assert_eq!(wg_drawn(), 1);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");

        // Test portrait virtual buttons + top-right Restart button
        let mut g = Tetromino::new();
        g.set_best(1500);
        assert_eq!(g.best(), 1500);
        assert!(controls::is_restart_key('r' as i32));

        wg_resize(800, 600);
        wg_frame(0, 16);
        assert!(wg_score() > 0);
        // Restart button center at plan (361, 17) -> ~ (668, 27) on 800x600
        wg_mouse(668, 27, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(668, 27, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn das_soft_drop_keys_and_swipe() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(202);
        wg_resize(800, 600);

        // Soft drop (`DOWN`) adds +1/row
        assert_eq!(wg_score(), 0);
        wg_frame(wg::DOWN as i32, 16);
        assert_eq!(wg_score(), 1);
        for _ in 0..4 {
            wg_frame(wg::DOWN as i32, 48);
        }
        assert!(wg_score() >= 4, "held soft drop should score +1/row");

        // `wg_key` shortcuts: 'e' CW, 'q' CCW, 'c' Hold, 'r' Restart
        assert_eq!(wg_key('e' as i32), 1);
        assert_eq!(wg_key('q' as i32), 1);
        assert_eq!(wg_key('c' as i32), 1);
        let ev_k = wg_frame(0, 16);
        assert_ne!(ev_k & wg::EV_BLIP as i32, 0);

        // KeyRepeat DAS lateral movement after 300ms delay
        let mut g = Tetromino::new();
        g.start(202);
        let start_x = g.s.cur_x;
        g.update(&Input { held: wg::LEFT, pressed: wg::LEFT, dt: 16 });
        assert_eq!(g.s.cur_x, start_x - 1);
        for _ in 0..8 {
            g.update(&Input { held: wg::LEFT, pressed: 0, dt: 50 });
        }
        assert!(g.s.cur_x <= start_x - 2, "KeyRepeat DAS should repeat left movement");

        // Touch swipe fast-down hard drops via pointer()
        let before = g.score();
        g.pointer(&Pointer {
            x: 191.0,
            y: 120.0,
            inside: true,
            held: wg::M_LEFT,
            pressed: wg::M_LEFT,
            released: 0,
            touch: true,
        });
        g.update(&Input { held: 0, pressed: 0, dt: 32 });
        let ev_sw = g.pointer(&Pointer {
            x: 191.0,
            y: 165.0,
            inside: true,
            held: wg::M_LEFT,
            pressed: 0,
            released: 0,
            touch: true,
        });
        assert_ne!(ev_sw, 0);
        assert!(g.score() > before);

        // 'r' restart key resets score to 0
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
    }
}
