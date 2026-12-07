//! Cursor*10 — native `wasmgame-wg` port decoded from `cursor10.swf`
//! (`flash/decoded/cursor-ten/meta.json`, stage `550x400` @ 30 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/frame_3/DoAction.as` & `frame_4/DoAction.as`:
//!   - `randomInt(maxNum)` 1-based PRNG helper; `_quality = "LOW"`; `Mouse.hide()` during play.
//! - `scripts/DefineSprite_124/frame_1/DoAction.as` (main loop & timeline recorder):
//!   - 10 cooperative cursor lives (`cursor_num` 0..=9, `last_cursor = 9 - cursor_num`).
//!   - Trajectory log `ca[0..10]` recording `[nx, ny, object_event, floor_num]` at 30 fps
//!     (`fcnt = 650` frames ≈ 21.7s in SWF; `25.0s` Classic / `18.0s` Speed here).
//!   - `upStairs(n)` floor navigation across `floor_num` 1..=16; countdown pauses on Floor 16;
//!     `clearFloor16()` victory state; `makeHamon(nx, ny)` expanding click ripple rings.
//! - `scripts/DefineSprite_7_past/frame_1/DoAction.as` (ghost cursor replay):
//!   - Past selves (`"No." + my_num`) replay their recorded `(x, y, event, floor)` concurrently
//!     and become visible whenever `floor_num == ca[ptr][3]`.
//! - `scripts/DefineSprite_46` & `DefineSprite_53`: UP (`+1`) and DOWN (`-1`) stair triggers.
//! - `scripts/DefineSprite_90`, `DefineSprite_94`, `DefineSprite_95`, `DefineSprite_107`:
//!   - Hold pressure switches (`press_cnt > 0`) unlocking gated stairs (`staire.setDisp(true)`),
//!     including multi-switch simultaneous gate logic (`sw1 && sw2`).
//! - `scripts/DefineSprite_101`: multi-hit destructible stone monoliths blocking stairs.
//! - `scripts/DefineSprite_85` & `DefineSprite_86`: 13-tile hidden-stairs grid (`randomInt(13)`)
//!   on Floor 6 revealing the concealed staircase (`hit_flg`).
//! - `scripts/DefineSprite_50` & `DefineSprite_110`: bonus pyramid stars (`get_coin_cnt`) and
//!   the Floor 16 Golden Trophy (`clearFloor16()`).

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::{
    bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, A, B, DIRS, DOWN, LEFT, M_LEFT, RIGHT, UP,
};

const SAVE_VERSION: u32 = 0x4331_3002;
const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const MAX_CURSORS: usize = 10;
const NUM_FLOORS: u32 = 16;

// Exact 30 Hz timeline (3 ticks per 100 ms) matching SWF 30 fps:
// 750 ticks = 25.0s Classic, 540 ticks = 18.0s Speed.
const MAX_TICKS: usize = 750;
const TICKS_CLASSIC: u32 = 750;
const TICKS_SPEED: u32 = 540;
const TICK_NUM: i32 = 3;
const TICK_DEN: i32 = 100;

const MAX_SWITCHES: usize = 6;
const MAX_BLOCKS: usize = 5;
const MAX_HIDDEN_TILES: usize = 13;
const MAX_STARS: usize = 8;

const FLAG_HOLD: u8 = 0x01;
const CLICK_SHIFT: u8 = 1;
const MAX_CLICKS_PER_TICK: u32 = 15;

const HUD_RIGHT: f32 = 540.0;
const HUD_BTN_Y: f32 = 22.0;
const NEXT_BTN: Rect = Rect::new(434.0, 10.0, 72.0, 24.0);

const CHAMBER_X: f32 = 18.0;
const CHAMBER_Y: f32 = 52.0;
const CHAMBER_W: f32 = 514.0;
const CHAMBER_H: f32 = 306.0;

const STAIR_HALF: f32 = 27.0;
const DOWN_HALF: f32 = 23.0;
const SWITCH_HALF: f32 = 26.0;
const BLOCK_HALF: f32 = 31.0;
const TILE_HALF: f32 = 25.0;
const STAR_R: f32 = 18.0;
const TROPHY_R: f32 = 40.0;

const KEY_CURSOR_SPEED: f32 = 260.0;

// Palette anchored to `flash/decoded/cursor-ten/meta.json` & Cursor*10 stone aesthetic
const C_BG_TOP: u32 = hex(0xe8edf3);
const C_BG_BOT: u32 = hex(0xd1dae6);
const C_CHAMBER: u32 = hex(0xfafcff);
const C_GRID: u32 = hex(0xe2e8f0);
const C_WALL_DARK: u32 = hex(0x4b5563);
const C_WALL_MID: u32 = hex(0x7c8798);
const C_WALL_LIGHT: u32 = hex(0xcbd5e1);
const C_WATERMARK: u32 = hex(0xe5eaf2);
const C_HUD_BG: u32 = hex(0x161e2b);
const C_HUD_LINE: u32 = hex(0x334155);
const C_HUD_PILL: u32 = hex(0x232f42);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x0f172a);
const C_SLATE: u32 = hex(0x64748b);
const C_SILVER: u32 = hex(0x94a3b8);
const C_GREEN: u32 = hex(0x00e676);
const C_GREEN_NEON: u32 = hex(0x00ff66);
const C_GOLD: u32 = hex(0xffc928);
const C_GOLD_DEEP: u32 = hex(0xe69f00);
const C_GOLD_PALE: u32 = hex(0xfff4c2);
const C_ORANGE: u32 = hex(0xff7b29);
const C_ORANGE_LT: u32 = hex(0xffa94d);
const C_RED: u32 = hex(0xef4444);
const C_BLOCK_TOP: u32 = hex(0x64748b);
const C_BLOCK_BOT: u32 = hex(0x3f4c5e);
const C_WIRE_OFF: u32 = hex(0xcbd5e1);

const GHOST_COLORS: [u32; 9] = [
    hex(0x06b6d4), // No.1 teal
    hex(0x3b82f6), // No.2 blue
    hex(0xf59e0b), // No.3 amber
    hex(0x8b5cf6), // No.4 violet
    hex(0x10b981), // No.5 emerald
    hex(0xf43f5e), // No.6 rose
    hex(0x0ea5e9), // No.7 sky
    hex(0xec4899), // No.8 pink
    hex(0x6366f1), // No.9 indigo
];

#[derive(Clone, Copy)]
struct SwitchDef {
    id: usize,
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
struct BlockDef {
    id: usize,
    max_hp: u8,
}

#[derive(Clone, Copy)]
struct StarDef {
    id: usize,
    x: f32,
    y: f32,
}

#[derive(Clone, Copy)]
struct FloorDef {
    hint: &'static str,
    down_stair: Option<(f32, f32)>,
    up_stair: Option<(f32, f32)>,
    walls: &'static [(f32, f32, f32, f32)],
    switches: &'static [SwitchDef],
    req_switches: &'static [usize],
    block: Option<BlockDef>,
    hidden_grid: bool,
    star: Option<StarDef>,
}

const F1_WALLS: &[(f32, f32, f32, f32)] = &[(242.0, 56.0, 22.0, 165.0)];
const F2_WALLS: &[(f32, f32, f32, f32)] = &[(175.0, 160.0, 220.0, 22.0), (345.0, 56.0, 22.0, 120.0)];
const F3_WALLS: &[(f32, f32, f32, f32)] = &[(215.0, 56.0, 22.0, 185.0), (355.0, 175.0, 22.0, 180.0)];
const F4_WALLS: &[(f32, f32, f32, f32)] = &[(175.0, 56.0, 22.0, 200.0), (310.0, 155.0, 22.0, 200.0)];
const F5_WALLS: &[(f32, f32, f32, f32)] = &[(210.0, 125.0, 145.0, 22.0), (210.0, 125.0, 22.0, 165.0)];
const F7_WALLS: &[(f32, f32, f32, f32)] = &[(170.0, 180.0, 210.0, 22.0), (265.0, 56.0, 22.0, 130.0)];
const F8_WALLS: &[(f32, f32, f32, f32)] = &[(190.0, 56.0, 22.0, 175.0), (355.0, 175.0, 22.0, 180.0)];
const F9_WALLS: &[(f32, f32, f32, f32)] = &[(170.0, 205.0, 220.0, 22.0), (368.0, 100.0, 22.0, 127.0)];
const F10_WALLS: &[(f32, f32, f32, f32)] = &[(150.0, 145.0, 240.0, 22.0), (150.0, 245.0, 240.0, 22.0)];
const F11_WALLS: &[(f32, f32, f32, f32)] = &[(185.0, 56.0, 22.0, 195.0), (345.0, 160.0, 22.0, 195.0)];
const F12_WALLS: &[(f32, f32, f32, f32)] = &[(200.0, 160.0, 160.0, 22.0), (200.0, 160.0, 22.0, 195.0)];
const F13_WALLS: &[(f32, f32, f32, f32)] = &[(130.0, 115.0, 22.0, 180.0), (398.0, 115.0, 22.0, 180.0)];
const F14_WALLS: &[(f32, f32, f32, f32)] = &[(185.0, 165.0, 180.0, 22.0), (185.0, 245.0, 180.0, 22.0)];
const F15_WALLS: &[(f32, f32, f32, f32)] = &[(215.0, 56.0, 22.0, 120.0), (215.0, 235.0, 22.0, 120.0)];
const F16_WALLS: &[(f32, f32, f32, f32)] = &[(150.0, 130.0, 22.0, 150.0), (378.0, 130.0, 22.0, 150.0)];

const F3_SW: &[SwitchDef] = &[SwitchDef { id: 0, x: 96.0, y: 294.0 }];
const F5_SW: &[SwitchDef] = &[SwitchDef { id: 1, x: 454.0, y: 112.0 }];
const F8_SW: &[SwitchDef] = &[SwitchDef { id: 2, x: 100.0, y: 288.0 }];
const F12_SW: &[SwitchDef] = &[SwitchDef { id: 3, x: 454.0, y: 290.0 }];
const F14_SW: &[SwitchDef] = &[SwitchDef { id: 4, x: 98.0, y: 114.0 }, SwitchDef { id: 5, x: 452.0, y: 288.0 }];

const HIDDEN_TILE_POS: [(f32, f32); MAX_HIDDEN_TILES] = [
    (135.0, 128.0),
    (205.0, 128.0),
    (275.0, 128.0),
    (345.0, 128.0),
    (415.0, 128.0),
    (170.0, 205.0),
    (240.0, 205.0),
    (310.0, 205.0),
    (380.0, 205.0),
    (170.0, 282.0),
    (240.0, 282.0),
    (310.0, 282.0),
    (380.0, 282.0),
];

const TROPHY_POS: (f32, f32) = (275.0, 206.0);

const FLOORS: [FloorDef; NUM_FLOORS as usize] = [
    // Floor 1
    FloorDef {
        hint: "CLICK GOLDEN STAIRS TO ASCEND",
        down_stair: None,
        up_stair: Some((460.0, 292.0)),
        walls: F1_WALLS,
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 0, x: 96.0, y: 114.0 }),
    },
    // Floor 2
    FloorDef {
        hint: "NAVIGATE THE GALLERY TO STAIRS",
        down_stair: Some((92.0, 294.0)),
        up_stair: Some((92.0, 108.0)),
        walls: F2_WALLS,
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: false,
        star: None,
    },
    // Floor 3
    FloorDef {
        hint: "HOLD SWITCH FOR YOUR NEXT CURSOR!",
        down_stair: Some((275.0, 296.0)),
        up_stair: Some((462.0, 110.0)),
        walls: F3_WALLS,
        switches: F3_SW,
        req_switches: &[0],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 1, x: 462.0, y: 294.0 }),
    },
    // Floor 4
    FloorDef {
        hint: "CLICK 5X MONOLITH TO SHATTER",
        down_stair: Some((92.0, 110.0)),
        up_stair: Some((456.0, 286.0)),
        walls: F4_WALLS,
        switches: &[],
        req_switches: &[],
        block: Some(BlockDef { id: 0, max_hp: 5 }),
        hidden_grid: false,
        star: None,
    },
    // Floor 5
    FloorDef {
        hint: "HOLD ORANGE PAD TO UNLOCK STAIRS",
        down_stair: Some((92.0, 294.0)),
        up_stair: Some((96.0, 110.0)),
        walls: F5_WALLS,
        switches: F5_SW,
        req_switches: &[1],
        block: None,
        hidden_grid: false,
        star: None,
    },
    // Floor 6
    FloorDef {
        hint: "UNCOVER HIDDEN STAIRS IN THE 13 TILES",
        down_stair: Some((462.0, 292.0)),
        up_stair: None, // resolved dynamically via secret_tile_idx
        walls: &[],
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: true,
        star: Some(StarDef { id: 2, x: 472.0, y: 110.0 }),
    },
    // Floor 7
    FloorDef {
        hint: "CHIP 10X MONOLITH WITH PAST CLICKS",
        down_stair: Some((462.0, 294.0)),
        up_stair: Some((96.0, 286.0)),
        walls: F7_WALLS,
        switches: &[],
        req_switches: &[],
        block: Some(BlockDef { id: 1, max_hp: 10 }),
        hidden_grid: false,
        star: None,
    },
    // Floor 8
    FloorDef {
        hint: "HOLD SWITCH OPEN FOR FUTURE CLONE",
        down_stair: Some((275.0, 112.0)),
        up_stair: Some((458.0, 112.0)),
        walls: F8_WALLS,
        switches: F8_SW,
        req_switches: &[2],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 3, x: 100.0, y: 112.0 }),
    },
    // Floor 9
    FloorDef {
        hint: "ASCEND THROUGH THE UPPER PASS",
        down_stair: Some((96.0, 292.0)),
        up_stair: Some((96.0, 112.0)),
        walls: F9_WALLS,
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 4, x: 458.0, y: 292.0 }),
    },
    // Floor 10
    FloorDef {
        hint: "TEAM UP ON THE 15X STONE SEAL",
        down_stair: Some((458.0, 112.0)),
        up_stair: Some((456.0, 286.0)),
        walls: F10_WALLS,
        switches: &[],
        req_switches: &[],
        block: Some(BlockDef { id: 2, max_hp: 15 }),
        hidden_grid: false,
        star: None,
    },
    // Floor 11
    FloorDef {
        hint: "THREAD THE TWIN STONE PILLARS",
        down_stair: Some((96.0, 290.0)),
        up_stair: Some((275.0, 112.0)),
        walls: F11_WALLS,
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 5, x: 460.0, y: 112.0 }),
    },
    // Floor 12
    FloorDef {
        hint: "HOLD TOWER SWITCH TO UNLOCK GATE",
        down_stair: Some((96.0, 112.0)),
        up_stair: Some((96.0, 290.0)),
        walls: F12_WALLS,
        switches: F12_SW,
        req_switches: &[3],
        block: None,
        hidden_grid: false,
        star: None,
    },
    // Floor 13
    FloorDef {
        hint: "SHATTER THE 15X SANCTUM BLOCK",
        down_stair: Some((458.0, 290.0)),
        up_stair: Some((275.0, 206.0)),
        walls: F13_WALLS,
        switches: &[],
        req_switches: &[],
        block: Some(BlockDef { id: 3, max_hp: 15 }),
        hidden_grid: false,
        star: Some(StarDef { id: 6, x: 94.0, y: 110.0 }),
    },
    // Floor 14
    FloorDef {
        hint: "HOLD BOTH SWITCHES TOGETHER (2 CLONES)!",
        down_stair: Some((96.0, 292.0)),
        up_stair: Some((275.0, 112.0)),
        walls: F14_WALLS,
        switches: F14_SW,
        req_switches: &[4, 5],
        block: None,
        hidden_grid: false,
        star: None,
    },
    // Floor 15
    FloorDef {
        hint: "BREAK THE 10X GOLDEN SEAL",
        down_stair: Some((96.0, 112.0)),
        up_stair: Some((458.0, 206.0)),
        walls: F15_WALLS,
        switches: &[],
        req_switches: &[],
        block: Some(BlockDef { id: 4, max_hp: 10 }),
        hidden_grid: false,
        star: None,
    },
    // Floor 16
    FloorDef {
        hint: "FLOOR 16 SUMMIT — CLICK GOLDEN PYRAMID!",
        down_stair: None,
        up_stair: None,
        walls: F16_WALLS,
        switches: &[],
        req_switches: &[],
        block: None,
        hidden_grid: false,
        star: Some(StarDef { id: 7, x: 110.0, y: 115.0 }),
    },
];

/// Compact 6-byte trajectory sample for a recorded cursor at 30 Hz.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CursorSample {
    pub x: i16,
    pub y: i16,
    pub floor: u8,
    pub flags: u8,
}
unsafe impl Plain for CursorSample {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub cursor_idx: u32,
    pub floor: u32,
    pub highest_floor: u32,
    pub cur_tick: u32,
    pub tick_accum_num: i32,
    pub secret_tile_idx: u32,
    pub stars_count: u32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub mouse_held: u32,
    pub pending_clicks: u32,
    pub ptr_valid: u32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub last_ptr_x: f32,
    pub last_ptr_y: f32,
    pub track_lens: [u16; MAX_CURSORS],
    pub block_hp: [u8; MAX_BLOCKS],
    pub hidden_open: [u8; MAX_HIDDEN_TILES],
    pub star_collected: [u8; MAX_STARS],
    pub switch_press: [u8; MAX_SWITCHES],
    pub tracks: [[CursorSample; MAX_TICKS]; MAX_CURSORS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            elapsed_ms: 0,
            cursor_idx: 0,
            floor: 1,
            highest_floor: 1,
            cur_tick: 0,
            tick_accum_num: 0,
            secret_tile_idx: 0,
            stars_count: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            mouse_held: 0,
            pending_clicks: 0,
            ptr_valid: 0,
            cursor_x: 275.0,
            cursor_y: 220.0,
            last_ptr_x: 275.0,
            last_ptr_y: 220.0,
            track_lens: [0; MAX_CURSORS],
            block_hp: [5, 10, 15, 15, 10],
            hidden_open: [0; MAX_HIDDEN_TILES],
            star_collected: [0; MAX_STARS],
            switch_press: [0; MAX_SWITCHES],
            tracks: [[CursorSample::default(); MAX_TICKS]; MAX_CURSORS],
        }
    }
}

pub struct CursorTen {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    pulse_phase: f32,
    hover_icon: Option<Icon>,
    hover_next: bool,
}

impl Default for CursorTen {
    fn default() -> Self {
        Self::new()
    }
}

impl CursorTen {
    fn life_ticks(&self) -> u32 {
        if self.s.opt[0] == 1 {
            TICKS_SPEED
        } else {
            TICKS_CLASSIC
        }
    }

    fn lives_left(&self) -> u32 {
        if self.s.cursor_idx >= MAX_CURSORS as u32 {
            0
        } else {
            MAX_CURSORS as u32 - self.s.cursor_idx
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn encode_coord(x: f32, y: f32) -> (i16, i16) {
        let qx = (x * 16.0).round().clamp(0.0, STAGE_W * 16.0) as i16;
        let qy = (y * 16.0).round().clamp(0.0, STAGE_H * 16.0) as i16;
        (qx, qy)
    }

    fn decode_coord(s: CursorSample) -> (f32, f32) {
        (s.x as f32 / 16.0, s.y as f32 / 16.0)
    }

    fn reset_floor_objects(&mut self) {
        for (i, fl) in FLOORS.iter().enumerate() {
            let _ = i;
            if let Some(blk) = fl.block {
                self.s.block_hp[blk.id] = blk.max_hp;
            }
        }
        self.s.hidden_open.fill(0);
        self.s.switch_press.fill(0);
    }

    fn floor_up_stair(&self, floor: u32) -> Option<(f32, f32)> {
        let idx = floor.saturating_sub(1) as usize;
        let def = FLOORS.get(idx)?;
        if def.hidden_grid {
            let tidx = (self.s.secret_tile_idx as usize).min(MAX_HIDDEN_TILES - 1);
            Some(HIDDEN_TILE_POS[tidx])
        } else {
            def.up_stair
        }
    }

    fn stair_unlocked(&self, floor: u32) -> bool {
        let Some(def) = FLOORS.get(floor.saturating_sub(1) as usize) else {
            return false;
        };
        if def.hidden_grid {
            let tidx = (self.s.secret_tile_idx as usize).min(MAX_HIDDEN_TILES - 1);
            if self.s.hidden_open[tidx] == 0 {
                return false;
            }
        }
        if let Some(blk) = def.block {
            if self.s.block_hp[blk.id] > 0 {
                return false;
            }
        }
        def.req_switches.iter().all(|&sw| self.s.switch_press[sw] > 0)
    }

    fn hit_box(x: f32, y: f32, cx: f32, cy: f32, half: f32) -> bool {
        (x - cx).abs() <= half && (y - cy).abs() <= half
    }

    fn record_current_sample(&mut self, tick: usize, hold_now: bool) {
        let ci = self.s.cursor_idx as usize;
        if ci >= MAX_CURSORS || tick >= MAX_TICKS {
            return;
        }
        let (qx, qy) = Self::encode_coord(self.s.cursor_x, self.s.cursor_y);
        let prev = self.s.tracks[ci][tick];
        let prev_clicks = ((prev.flags >> CLICK_SHIFT) & 0x0f) as u32;
        let total_clicks = (prev_clicks + self.s.pending_clicks).min(MAX_CLICKS_PER_TICK) as u8;
        let hold_bit = if hold_now { FLAG_HOLD } else { 0 };
        let sample_floor = if prev_clicks > 0 && prev.floor != 0 { prev.floor } else { self.s.floor as u8 };
        self.s.tracks[ci][tick] =
            CursorSample { x: qx, y: qy, floor: sample_floor, flags: hold_bit | (total_clicks << CLICK_SHIFT) };
        self.s.pending_clicks = 0;
        let len = (tick + 1).min(self.life_ticks() as usize) as u16;
        if len > self.s.track_lens[ci] {
            self.s.track_lens[ci] = len;
        }
    }

    fn recompute_switches(&mut self, live_held: u32) {
        self.s.switch_press.fill(0);
        let tick = self.s.cur_tick as usize;
        let active_cursors = (self.s.cursor_idx as usize).min(MAX_CURSORS);
        for g in 0..active_cursors {
            let len = self.s.track_lens[g] as usize;
            if tick >= len {
                continue;
            }
            let smp = self.s.tracks[g][tick];
            if (smp.flags & FLAG_HOLD) == 0 || smp.floor == 0 || smp.floor > NUM_FLOORS as u8 {
                continue;
            }
            let (gx, gy) = Self::decode_coord(smp);
            let def = &FLOORS[(smp.floor - 1) as usize];
            for sw in def.switches {
                if Self::hit_box(gx, gy, sw.x, sw.y, SWITCH_HALF + 2.0) {
                    self.s.switch_press[sw.id] = self.s.switch_press[sw.id].saturating_add(1);
                }
            }
        }
        if self.s.over == 0 && self.s.cursor_idx < MAX_CURSORS as u32 && live_held != 0 {
            let def = &FLOORS[(self.s.floor - 1) as usize];
            for sw in def.switches {
                if Self::hit_box(self.s.cursor_x, self.s.cursor_y, sw.x, sw.y, SWITCH_HALF + 2.0) {
                    self.s.switch_press[sw.id] = self.s.switch_press[sw.id].saturating_add(1);
                }
            }
        }
    }

    fn apply_object_clicks(&mut self, floor: u32, x: f32, y: f32, clicks: u32, is_live: bool, ghost_col: u32) -> u32 {
        if clicks == 0 || floor == 0 || floor > NUM_FLOORS {
            return 0;
        }
        let mut ev = 0u32;
        let def = &FLOORS[(floor - 1) as usize];
        let same_floor = floor == self.s.floor;

        // 1. Multi-hit stone monolith
        if let Some(blk) = def.block {
            if let Some((sx, sy)) = self.floor_up_stair(floor) {
                if self.s.block_hp[blk.id] > 0 && Self::hit_box(x, y, sx, sy, BLOCK_HALF) {
                    let prev_hp = self.s.block_hp[blk.id];
                    let dmg = clicks.min(prev_hp as u32) as u8;
                    self.s.block_hp[blk.id] = prev_hp - dmg;
                    if same_floor {
                        self.fx.burst(&mut self.s.rng, sx, sy, 5, 85.0, 2.6, 260, C_WALL_LIGHT, 80.0);
                    }
                    if self.s.block_hp[blk.id] == 0 {
                        if same_floor {
                            self.fx.burst(&mut self.s.rng, sx, sy, 18, 150.0, 4.2, 480, C_GOLD, 95.0);
                            self.shake.trigger(4.5, 220);
                            self.popups.push("UNLOCKED!", sx, sy - 24.0, 11.5, C_GOLD, 750);
                        }
                        ev |= wg::EV_LEVEL;
                    } else {
                        ev |= wg::EV_HIT;
                    }
                    if is_live {
                        return ev;
                    }
                }
            }
        }

        // 2. Floor 6 hidden 13-tile grid
        if def.hidden_grid {
            let tidx_secret = (self.s.secret_tile_idx as usize).min(MAX_HIDDEN_TILES - 1);
            let mut opened_hidden = false;
            for (i, &(tx, ty)) in HIDDEN_TILE_POS.iter().enumerate() {
                if Self::hit_box(x, y, tx, ty, TILE_HALF) {
                    if self.s.hidden_open[i] == 0 {
                        self.s.hidden_open[i] = 1;
                        opened_hidden = true;
                        if i == tidx_secret {
                            if same_floor {
                                self.fx.burst(&mut self.s.rng, tx, ty, 16, 130.0, 3.8, 450, C_GOLD, 60.0);
                                self.popups.push("STAIRS FOUND!", tx, ty - 22.0, 11.0, C_GOLD, 800);
                            }
                            ev |= wg::EV_LEVEL;
                        } else {
                            if same_floor {
                                self.fx.burst(&mut self.s.rng, tx, ty, 5, 75.0, 2.4, 240, C_SILVER, 70.0);
                            }
                            ev |= wg::EV_HIT;
                        }
                        break;
                    } else if is_live && i == tidx_secret && self.stair_unlocked(floor) {
                        self.climb_to(floor + 1, sx_safe(tx), ty);
                        ev |= wg::EV_BLIP;
                        return ev;
                    }
                }
            }
            if is_live && opened_hidden {
                return ev;
            }
        }

        // 3. Bonus pyramid star
        if let Some(star) = def.star {
            if (x - star.x).hypot(y - star.y) <= STAR_R + 4.0 && self.s.star_collected[star.id] == 0 {
                self.s.star_collected[star.id] = 1;
                self.s.stars_count = self.s.stars_count.saturating_add(1);
                self.update_best();
                if same_floor {
                    self.fx.burst(&mut self.s.rng, star.x, star.y, 14, 120.0, 3.5, 420, C_GOLD, 40.0);
                    self.popups.push("+150 STAR!", star.x, star.y - 18.0, 11.0, C_GOLD, 800);
                }
                ev |= wg::EV_LEVEL;
                if is_live {
                    return ev;
                }
            }
        }

        // 4. Floor 16 Golden Trophy (live cursor only)
        if is_live && floor == NUM_FLOORS && (x - TROPHY_POS.0).hypot(y - TROPHY_POS.1) <= TROPHY_R {
            self.s.won = 1;
            self.s.over = 1;
            self.update_best();
            self.fx.burst(&mut self.s.rng, TROPHY_POS.0, TROPHY_POS.1, 28, 175.0, 4.8, 650, C_GOLD, 50.0);
            self.fx.burst(&mut self.s.rng, TROPHY_POS.0, TROPHY_POS.1, 18, 140.0, 3.6, 520, C_GREEN_NEON, 40.0);
            self.shake.trigger(5.5, 320);
            self.popups.push("TOWER CLEARED!", TROPHY_POS.0, TROPHY_POS.1 - 44.0, 13.5, C_GOLD, 1200);
            return ev;
        }

        // 5. Stairs (live cursor only)
        if is_live {
            if !def.hidden_grid {
                if let Some((ux, uy)) = self.floor_up_stair(floor) {
                    if Self::hit_box(x, y, ux, uy, STAIR_HALF) {
                        if self.stair_unlocked(floor) {
                            self.climb_to(floor + 1, ux, uy);
                            ev |= wg::EV_BLIP;
                            return ev;
                        } else if def.block.is_none() {
                            self.shake.trigger(2.5, 130);
                            let msg = if def.req_switches.len() >= 2 {
                                "HOLD BOTH SWITCHES!"
                            } else {
                                "HOLD SWITCH TO UNLOCK!"
                            };
                            self.popups.push(msg, ux, uy - 24.0, 10.0, C_ORANGE, 650);
                            ev |= wg::EV_HIT;
                            return ev;
                        }
                    }
                }
            }
            if let Some((dx, dy)) = def.down_stair {
                if Self::hit_box(x, y, dx, dy, DOWN_HALF) && floor > 1 {
                    self.climb_to(floor - 1, dx, dy);
                    ev |= wg::EV_BLIP;
                    return ev;
                }
            }
        } else if same_floor && ghost_col != 0 {
            self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 3.0, 18.0, ghost_col, 0.75, 280, true);
        }

        ev
    }

    fn climb_to(&mut self, next_floor: u32, sx: f32, sy: f32) {
        let next_floor = next_floor.clamp(1, NUM_FLOORS);
        self.s.floor = next_floor;
        if next_floor > self.s.highest_floor {
            self.s.highest_floor = next_floor;
        }
        self.update_best();
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 5.0, 24.0, C_GOLD, 0.85, 300, true);
    }

    fn handle_live_click(&mut self, x: f32, y: f32) -> u32 {
        if self.s.over != 0 || self.s.won != 0 || self.s.cursor_idx >= MAX_CURSORS as u32 {
            return 0;
        }
        let click_floor = self.s.floor;
        self.s.pending_clicks = (self.s.pending_clicks + 1).min(MAX_CLICKS_PER_TICK);
        self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 3.0, 20.0, C_GREEN_NEON, 0.85, 280, true);
        // Flush click into the current tick on click_floor before stair climb might alter s.floor
        self.record_current_sample(self.s.cur_tick as usize, true);
        self.apply_object_clicks(click_floor, x, y, 1, true, 0)
    }

    fn advance_cursor(&mut self) -> u32 {
        let ci = self.s.cursor_idx as usize;
        if ci < MAX_CURSORS {
            let final_len = (self.s.cur_tick as usize + 1).min(self.life_ticks() as usize) as u16;
            if self.s.track_lens[ci] < final_len {
                self.record_current_sample(self.s.cur_tick as usize, self.s.mouse_held != 0);
            }
            self.s.track_lens[ci] = self.s.track_lens[ci].max(1).min(self.life_ticks() as u16);
        }
        self.s.cursor_idx = self.s.cursor_idx.saturating_add(1);
        self.s.mouse_held = 0;
        self.s.pending_clicks = 0;
        self.s.cur_tick = 0;
        self.s.tick_accum_num = 0;
        self.s.floor = 1;
        self.reset_floor_objects();

        if self.s.cursor_idx >= MAX_CURSORS as u32 {
            self.s.over = 1;
            self.s.won = 0;
            self.update_best();
            self.popups.push("OUT OF CURSORS!", STAGE_W * 0.5, 190.0, 13.5, C_RED, 1100);
            return self.maybe_emit_gameover();
        }

        let label = format!("CURSOR #{} READY!", self.s.cursor_idx + 1);
        self.popups.push(&label, STAGE_W * 0.5, 118.0, 12.0, C_GOLD, 900);
        self.fx.burst(&mut self.s.rng, self.s.cursor_x, self.s.cursor_y, 10, 90.0, 2.8, 320, C_GREEN_NEON, 30.0);
        self.recompute_switches(0);
        wg::EV_BLIP
    }

    fn maybe_emit_gameover(&mut self) -> u32 {
        if self.s.over != 0 && self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            if self.s.won != 0 {
                return wg::EV_WIN | wg::EV_GAMEOVER;
            } else {
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
        }
        0
    }

    fn update_best(&mut self) {
        let sc = self.score();
        if sc > self.s.best {
            self.s.best = sc;
        }
    }

    fn draw_chamber_static(s: &mut Screen, floor: u32) {
        s.shadow(CHAMBER_X, CHAMBER_Y, CHAMBER_W, CHAMBER_H, 6.0, 6.0, C_WALL_DARK, 0.16);
        s.rect(CHAMBER_X, CHAMBER_Y, CHAMBER_W, CHAMBER_H, 6.0, C_CHAMBER, 1.0);

        // Architectural blueprint grid
        let mut gx = CHAMBER_X + 36.0;
        while gx < CHAMBER_X + CHAMBER_W - 8.0 {
            s.line(gx, CHAMBER_Y + 4.0, gx, CHAMBER_Y + CHAMBER_H - 4.0, 0.4, C_GRID, 0.65);
            gx += 36.0;
        }
        let mut gy = CHAMBER_Y + 34.0;
        while gy < CHAMBER_Y + CHAMBER_H - 8.0 {
            s.line(CHAMBER_X + 4.0, gy, CHAMBER_X + CHAMBER_W - 4.0, gy, 0.4, C_GRID, 0.65);
            gy += 34.0;
        }

        // Large architectural floor watermark in chamber center
        let wm = format!("{:02}", floor);
        s.text_c(&wm, STAGE_W * 0.5, CHAMBER_Y + CHAMBER_H * 0.5 + 4.0, 92.0, C_WATERMARK, 0.78);

        // Floor objective sub-banner
        let def = &FLOORS[(floor - 1) as usize];
        s.rect(CHAMBER_X + 12.0, CHAMBER_Y + 8.0, CHAMBER_W - 24.0, 20.0, 4.0, C_BG_TOP, 0.88);
        s.text_c(def.hint, STAGE_W * 0.5, CHAMBER_Y + 18.0, 9.5, C_WALL_DARK, 0.95);

        // Chamber frame outline
        s.rect_outline(CHAMBER_X, CHAMBER_Y, CHAMBER_W, CHAMBER_H, 6.0, 2.0, C_WALL_MID, 0.95);

        // Interior stone walls
        for &(wx, wy, ww, wh) in def.walls {
            s.shadow(wx, wy, ww, wh, 3.0, 4.0, C_WALL_DARK, 0.18);
            s.rect_grad(wx, wy, ww, wh, 3.0, C_WALL_MID, C_WALL_DARK, 1.0);
            s.rect(wx + 2.0, wy + 2.0, (ww - 4.0).max(2.0), 3.0_f32.min(wh), 1.5, C_WALL_LIGHT, 0.65);
            s.rect_outline(wx, wy, ww, wh, 3.0, 1.0, C_WALL_DARK, 0.9);
        }
    }

    fn draw_wires_and_switches(&self, s: &mut Screen) {
        let def = &FLOORS[(self.s.floor - 1) as usize];
        if let Some((ux, uy)) = self.floor_up_stair(self.s.floor) {
            for sw in def.switches {
                let on = self.s.switch_press[sw.id] > 0;
                let wire_col = if on { C_GREEN } else { C_WIRE_OFF };
                let core_col = if on { C_GREEN_NEON } else { C_ORANGE };
                let mid_x = (sw.x + ux) * 0.5;
                s.line(sw.x, sw.y, mid_x, sw.y, 2.2, wire_col, 0.85);
                s.line(mid_x, sw.y, mid_x, uy, 2.2, wire_col, 0.85);
                s.line(mid_x, uy, ux, uy, 2.2, wire_col, 0.85);

                s.line(sw.x, sw.y, mid_x, sw.y, 0.9, core_col, if on { 0.95 } else { 0.35 });
                s.line(mid_x, sw.y, mid_x, uy, 0.9, core_col, if on { 0.95 } else { 0.35 });
                s.line(mid_x, uy, ux, uy, 0.9, core_col, if on { 0.95 } else { 0.35 });

                if on {
                    let t = (self.pulse_phase / TAU) % 1.0;
                    let (px, py) = if t < 0.33 {
                        let k = t / 0.33;
                        (sw.x + (mid_x - sw.x) * k, sw.y)
                    } else if t < 0.66 {
                        let k = (t - 0.33) / 0.33;
                        (mid_x, sw.y + (uy - sw.y) * k)
                    } else {
                        let k = (t - 0.66) / 0.34;
                        (mid_x + (ux - mid_x) * k, uy)
                    };
                    s.disc(px, py, 3.2, C_WHITE, 0.95);
                }
            }
        }

        for (i, sw) in def.switches.iter().enumerate() {
            let cnt = self.s.switch_press[sw.id];
            let on = cnt > 0;
            let x = sw.x - SWITCH_HALF;
            let y = sw.y - SWITCH_HALF;
            let size = SWITCH_HALF * 2.0;

            s.shadow(x, y, size, size, 8.0, 4.0, C_WALL_DARK, 0.22);
            s.rect(x, y, size, size, 8.0, C_WALL_DARK, 1.0);
            s.rect_outline(x, y, size, size, 8.0, 1.2, C_SILVER, 0.8);

            let pad_inset = if on { 6.5 } else { 4.5 };
            let ps = size - pad_inset * 2.0;
            let top_c = if on { C_GREEN_NEON } else { C_ORANGE_LT };
            let bot_c = if on { C_GREEN } else { C_ORANGE };
            s.rect_grad(x + pad_inset, y + pad_inset, ps, ps, 6.0, top_c, bot_c, 1.0);
            s.rect_outline(x + pad_inset, y + pad_inset, ps, ps, 6.0, 1.0, C_WHITE, 0.65);

            let lbl = if def.switches.len() > 1 {
                if i == 0 {
                    "HOLD A"
                } else {
                    "HOLD B"
                }
            } else if on {
                "ACTIVE"
            } else {
                "HOLD"
            };
            s.text_c(lbl, sw.x, sw.y, 8.5, if on { C_BLACK } else { C_WHITE }, 1.0);
            if cnt > 1 {
                let badge = format!("x{}", cnt);
                s.text_c(&badge, sw.x, sw.y + 13.0, 7.5, C_BLACK, 0.9);
            }
        }
    }

    fn draw_stair_icon(s: &mut Screen, cx: f32, cy: f32, half: f32, up: bool, unlocked: bool) {
        let x = cx - half;
        let y = cy - half;
        let sz = half * 2.0;
        if up {
            let bg = if unlocked { C_GOLD_PALE } else { C_BG_TOP };
            let border = if unlocked { C_GOLD_DEEP } else { C_WALL_MID };
            if unlocked {
                s.shadow(x, y, sz, sz, 7.0, 7.0, C_GOLD, 0.35);
            }
            s.rect(x, y, sz, sz, 7.0, bg, 1.0);
            // Stepped ascending treads
            let steps = 5;
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let step_w = sz * (0.28 + 0.56 * (1.0 - t));
                let step_h = (sz - 16.0) / steps as f32;
                let sx = x + sz - 8.0 - step_w;
                let sy = y + sz - 8.0 - (i + 1) as f32 * step_h;
                let col = if unlocked { mix(C_GOLD, C_GOLD_DEEP, t) } else { C_SILVER };
                s.rect(sx, sy, step_w, step_h - 1.5, 1.5, col, 1.0);
            }
            s.rect_outline(x, y, sz, sz, 7.0, 1.8, border, 1.0);
            s.text_c("UP", cx - 10.0, cy - 11.0, 8.5, if unlocked { C_BLACK } else { C_SLATE }, 0.95);

            if !unlocked {
                // Iron/energy lock gate overlay
                s.rect(x + 2.0, y + 2.0, sz - 4.0, sz - 4.0, 6.0, C_BLACK, 0.45);
                for k in 0..4 {
                    let bx = x + 10.0 + k as f32 * 11.0;
                    s.line(bx, y + 5.0, bx, y + sz - 5.0, 1.5, C_SILVER, 0.9);
                }
                s.rect(x + 6.0, cy - 8.0, sz - 12.0, 16.0, 3.0, C_HUD_BG, 0.9);
                s.text_c("LOCKED", cx, cy, 8.0, C_ORANGE_LT, 1.0);
            }
        } else {
            s.rect(x, y, sz, sz, 6.0, C_BG_TOP, 0.95);
            for i in 0..4 {
                let t = i as f32 / 4.0;
                let step_w = sz * (0.32 + 0.50 * t);
                let step_h = (sz - 14.0) / 4.0;
                let sx = x + 7.0;
                let sy = y + 7.0 + i as f32 * step_h;
                s.rect(sx, sy, step_w, step_h - 1.5, 1.5, C_SILVER, 0.85);
            }
            s.rect_outline(x, y, sz, sz, 6.0, 1.2, C_WALL_MID, 0.9);
            s.text_c("DN", cx + 8.0, cy - 10.0, 8.0, C_WALL_DARK, 0.9);
        }
    }

    fn draw_floor_objects(&self, s: &mut Screen) {
        let def = &FLOORS[(self.s.floor - 1) as usize];

        if let Some((dx, dy)) = def.down_stair {
            Self::draw_stair_icon(s, dx, dy, DOWN_HALF, false, true);
        }

        // Hidden 13-tile grid on Floor 6
        if def.hidden_grid {
            let tidx_secret = (self.s.secret_tile_idx as usize).min(MAX_HIDDEN_TILES - 1);
            for (i, &(tx, ty)) in HIDDEN_TILE_POS.iter().enumerate() {
                if self.s.hidden_open[i] != 0 {
                    if i == tidx_secret {
                        Self::draw_stair_icon(s, tx, ty, TILE_HALF, true, true);
                    } else {
                        let x = tx - TILE_HALF;
                        let y = ty - TILE_HALF;
                        let sz = TILE_HALF * 2.0;
                        s.rect(x, y, sz, sz, 5.0, C_GRID, 0.95);
                        s.rect_outline(x, y, sz, sz, 5.0, 1.0, C_SILVER, 0.85);
                        s.line(x + 12.0, y + 12.0, x + sz - 12.0, y + sz - 12.0, 1.2, C_SILVER, 0.7);
                        s.line(x + sz - 12.0, y + 12.0, x + 12.0, y + sz - 12.0, 1.2, C_SILVER, 0.7);
                    }
                } else {
                    let x = tx - TILE_HALF;
                    let y = ty - TILE_HALF;
                    let sz = TILE_HALF * 2.0;
                    s.shadow(x, y, sz, sz, 5.0, 3.0, C_WALL_DARK, 0.18);
                    s.rect_grad(x, y, sz, sz, 5.0, C_WALL_LIGHT, C_WALL_MID, 1.0);
                    s.rect_outline(x, y, sz, sz, 5.0, 1.2, C_WALL_DARK, 0.85);
                    s.text_c("?", tx, ty, 15.0, C_WALL_DARK, 0.75);
                }
            }
        } else if let Some((ux, uy)) = self.floor_up_stair(self.s.floor) {
            let unlocked = self.stair_unlocked(self.s.floor);
            let block_alive = def.block.is_some_and(|b| self.s.block_hp[b.id] > 0);
            Self::draw_stair_icon(s, ux, uy, STAIR_HALF, true, unlocked && !block_alive);

            if let Some(blk) = def.block {
                let hp = self.s.block_hp[blk.id];
                if hp > 0 {
                    let x = ux - BLOCK_HALF;
                    let y = uy - BLOCK_HALF;
                    let sz = BLOCK_HALF * 2.0;
                    s.shadow(x, y, sz, sz, 6.0, 5.0, C_BLACK, 0.28);
                    s.rect_grad(x, y, sz, sz, 6.0, C_BLOCK_TOP, C_BLOCK_BOT, 1.0);
                    s.rect(x + 4.0, y + 4.0, sz - 8.0, 5.0, 2.0, C_WALL_LIGHT, 0.45);
                    s.rect_outline(x, y, sz, sz, 6.0, 1.8, C_BLACK, 0.85);

                    // Progressive damage crack lines
                    let dmg_ratio = 1.0 - hp as f32 / blk.max_hp.max(1) as f32;
                    if dmg_ratio > 0.15 {
                        s.line(x + 8.0, y + 10.0, ux - 6.0, uy - 4.0, 1.2, C_GOLD_PALE, 0.75);
                    }
                    if dmg_ratio > 0.45 {
                        s.line(x + sz - 9.0, y + 12.0, ux + 5.0, uy + 6.0, 1.3, C_GOLD_PALE, 0.85);
                    }
                    if dmg_ratio > 0.72 {
                        s.line(x + 12.0, y + sz - 10.0, ux + 2.0, uy + 2.0, 1.4, C_GOLD, 0.9);
                    }

                    let hp_str = format!("{}", hp);
                    s.text_c(&hp_str, ux, uy - 2.0, 20.0, C_WHITE, 1.0);
                    s.text_c("CLICK", ux, uy + 18.0, 7.5, C_GOLD_PALE, 0.9);
                }
            }
        }

        // Bonus pyramid star
        if let Some(star) = def.star {
            let collected = self.s.star_collected[star.id] != 0;
            let pulse = 1.0 + 0.08 * self.pulse_phase.sin();
            let r = STAR_R * if collected { 0.82 } else { pulse };
            if collected {
                s.disc(star.x, star.y, r, C_GREEN, 0.18);
                s.ring(star.x, star.y, r, 1.5, C_GREEN, 0.65);
                s.text_c("OK", star.x, star.y, 9.0, C_GREEN, 0.95);
            } else {
                s.disc_grad(star.x, star.y, r + 5.0, C_GOLD, C_GOLD_PALE, 0.35, 0.0);
                let tri = [
                    (star.x, star.y - r),
                    (star.x + r * 0.88, star.y + r * 0.72),
                    (star.x - r * 0.88, star.y + r * 0.72),
                ];
                s.poly(&tri, C_GOLD, 1.0);
                let inner = [
                    (star.x, star.y - r * 0.52),
                    (star.x + r * 0.45, star.y + r * 0.42),
                    (star.x - r * 0.45, star.y + r * 0.42),
                ];
                s.poly(&inner, C_GOLD_PALE, 0.85);
                s.polyline(&tri, true, 1.1, C_GOLD_DEEP, 0.95);
            }
        }

        // Floor 16 Golden Pyramid Trophy
        if self.s.floor == NUM_FLOORS {
            let (tx, ty) = TROPHY_POS;
            let glow = 44.0 + 5.0 * self.pulse_phase.sin();
            s.disc_grad(tx, ty, glow, C_GOLD, C_GOLD_PALE, 0.45, 0.0);
            s.rect(tx - 42.0, ty + 24.0, 84.0, 12.0, 4.0, C_WALL_DARK, 0.95);
            let outer = [(tx, ty - 34.0), (tx + 34.0, ty + 24.0), (tx - 34.0, ty + 24.0)];
            s.poly(&outer, C_GOLD, 1.0);
            let facet = [(tx, ty - 34.0), (tx + 34.0, ty + 24.0), (tx, ty + 24.0)];
            s.poly(&facet, C_GOLD_DEEP, 0.35);
            let core = [(tx, ty - 14.0), (tx + 14.0, ty + 14.0), (tx - 14.0, ty + 14.0)];
            s.poly(&core, C_GOLD_PALE, 0.9);
            s.polyline(&outer, true, 1.5, C_WHITE, 0.85);
            s.text_c("GOAL", tx, ty + 46.0, 10.5, C_GOLD_DEEP, 1.0);
        }
    }

    fn draw_arrow_cursor(s: &mut Screen, x: f32, y: f32, fill: u32, outline: u32, alpha: f32, scale: f32) {
        let shape = [
            (x, y),
            (x, y + 17.5 * scale),
            (x + 4.4 * scale, y + 13.4 * scale),
            (x + 7.6 * scale, y + 20.0 * scale),
            (x + 10.3 * scale, y + 18.7 * scale),
            (x + 7.1 * scale, y + 12.2 * scale),
            (x + 12.6 * scale, y + 12.2 * scale),
        ];
        s.fill_poly(&shape, fill, alpha);
        s.polyline(&shape, true, 0.9 * scale, outline, alpha);
    }

    fn draw_cursors(&self, s: &mut Screen) {
        let tick = self.s.cur_tick as usize;
        let active_ghosts = (self.s.cursor_idx as usize).min(MAX_CURSORS);

        for g in 0..active_ghosts {
            let len = self.s.track_lens[g] as usize;
            if tick >= len {
                continue;
            }
            let smp = self.s.tracks[g][tick];
            if smp.floor as u32 != self.s.floor {
                continue;
            }
            let (gx, gy) = Self::decode_coord(smp);
            let col = GHOST_COLORS[g % GHOST_COLORS.len()];
            let holding = (smp.flags & FLAG_HOLD) != 0;
            if holding {
                s.ring(gx, gy, 11.0 + 2.0 * self.pulse_phase.sin(), 1.8, C_GREEN_NEON, 0.78);
            }
            Self::draw_arrow_cursor(s, gx, gy, col, C_WHITE, 0.78, if holding { 0.92 } else { 1.0 });
            let tag = format!("No.{}", g + 1);
            s.rect(gx + 11.0, gy + 12.0, 26.0, 12.0, 3.0, C_HUD_BG, 0.75);
            s.text_c(&tag, gx + 24.0, gy + 18.0, 7.5, C_WHITE, 0.95);
        }

        if self.s.over == 0 && self.s.cursor_idx < MAX_CURSORS as u32 {
            let (lx, ly) = (self.s.cursor_x, self.s.cursor_y);
            let holding = self.s.mouse_held != 0;
            if holding {
                s.ring(lx, ly, 10.0, 1.8, C_GREEN_NEON, 0.85);
            }
            Self::draw_arrow_cursor(s, lx, ly, C_WHITE, C_BLACK, 1.0, if holding { 0.9 } else { 1.05 });
            if holding {
                s.disc(lx, ly, 2.5, C_GREEN_NEON, 0.95);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar
        s.rect(0.0, 0.0, STAGE_W, 45.0, 0.0, C_HUD_BG, 0.96);
        s.line(0.0, 45.0, STAGE_W, 45.0, 1.0, C_HUD_LINE, 0.9);

        // Floor & cursor status
        let fl_str = format!("FLOOR {:02}/16", self.s.floor);
        let cur_disp = (self.s.cursor_idx + 1).min(MAX_CURSORS as u32);
        let life_str = format!("CURSOR {}/10", cur_disp);
        s.text(&fl_str, 12.0, 14.5, 11.0, C_GOLD, 1.0);
        s.text(&life_str, 12.0, 31.5, 9.5, C_WHITE, 0.92);

        // Timer bar
        let max_ticks = self.life_ticks();
        let rem_ticks = max_ticks.saturating_sub(self.s.cur_tick);
        let frac = rem_ticks as f32 / max_ticks.max(1) as f32;
        let rem_sec = rem_ticks as f32 / 30.0;
        let bar_col = if self.s.floor == NUM_FLOORS {
            C_GOLD
        } else if frac > 0.35 {
            C_GREEN
        } else if frac > 0.18 {
            C_GOLD
        } else {
            C_RED
        };

        let bar_x = 124.0;
        let bar_y = 14.0;
        let bar_w = 186.0;
        let bar_h = 11.0;
        s.rect(bar_x, bar_y, bar_w, bar_h, 4.0, C_HUD_PILL, 1.0);
        if frac > 0.0 {
            s.rect(bar_x + 1.0, bar_y + 1.0, (bar_w - 2.0) * frac, bar_h - 2.0, 3.0, bar_col, 1.0);
        }
        s.rect_outline(bar_x, bar_y, bar_w, bar_h, 4.0, 0.8, C_HUD_LINE, 0.9);

        let t_str = if self.s.floor == NUM_FLOORS { "SUMMIT".to_string() } else { format!("{:.1}s", rem_sec) };
        s.text(&t_str, bar_x, 33.5, 9.0, C_WHITE, 0.92);

        let mode_str = if self.s.opt[0] == 1 { "SPEED" } else { "CLASSIC" };
        let mode_col = if self.s.opt[0] == 1 { C_ORANGE_LT } else { C_GREEN_NEON };
        s.text_r(mode_str, bar_x + bar_w, 33.5, 8.5, mode_col, 0.95);

        // Score & Stars readout
        let sc_str = format!("SCORE {}", self.score());
        let st_str = format!("STARS {}/{}", self.s.stars_count, MAX_STARS);
        s.text(&sc_str, 326.0, 14.5, 9.5, C_WHITE, 0.95);
        s.text(&st_str, 326.0, 31.5, 9.0, C_GOLD, 0.95);

        // Next Cursor (B) button pill
        let next_enabled = self.s.over == 0 && self.s.floor < NUM_FLOORS;
        let next_bg = if !next_enabled {
            C_HUD_PILL
        } else if self.hover_next {
            mix(C_GOLD, C_HUD_PILL, 0.3)
        } else {
            C_HUD_PILL
        };
        s.rect(NEXT_BTN.x, NEXT_BTN.y, NEXT_BTN.w, NEXT_BTN.h, 5.0, next_bg, if next_enabled { 1.0 } else { 0.45 });
        s.rect_outline(
            NEXT_BTN.x,
            NEXT_BTN.y,
            NEXT_BTN.w,
            NEXT_BTN.h,
            5.0,
            1.0,
            if next_enabled { C_GOLD } else { C_HUD_LINE },
            if next_enabled { 0.9 } else { 0.4 },
        );
        s.text_c(
            "NEXT (B)",
            NEXT_BTN.x + NEXT_BTN.w * 0.5,
            NEXT_BTN.y + NEXT_BTN.h * 0.5,
            8.5,
            C_WHITE,
            if next_enabled { 1.0 } else { 0.45 },
        );

        // Standard Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom ghost timeline strip (y = 364..394)
        s.rect(CHAMBER_X, 365.0, CHAMBER_W, 28.0, 5.0, C_HUD_BG, 0.92);
        let pill_w = (CHAMBER_W - 18.0) / MAX_CURSORS as f32;
        let tick = self.s.cur_tick as usize;
        for i in 0..MAX_CURSORS {
            let px = CHAMBER_X + 9.0 + i as f32 * pill_w;
            let py = 369.0;
            let pw = pill_w - 4.0;
            let ph = 20.0;
            let is_cur = self.s.over == 0 && i == self.s.cursor_idx as usize;
            let is_past = i < self.s.cursor_idx as usize;
            if is_cur {
                s.rect(px, py, pw, ph, 4.0, C_GOLD, 0.28);
                s.rect_outline(px, py, pw, ph, 4.0, 1.1, C_GOLD, 0.95);
                let lbl = format!("{}*", i + 1);
                s.text_c(&lbl, px + pw * 0.5, py + ph * 0.5, 8.5, C_GOLD, 1.0);
            } else if is_past {
                let active_now = tick < self.s.track_lens[i] as usize;
                let gcol = GHOST_COLORS[i % GHOST_COLORS.len()];
                let (bg_a, txt_col, txt) = if active_now {
                    let smp = self.s.tracks[i][tick];
                    let hold = (smp.flags & FLAG_HOLD) != 0;
                    let col = if hold { C_GREEN_NEON } else { gcol };
                    (0.32, col, format!("{}:F{}", i + 1, smp.floor))
                } else {
                    (0.10, C_SILVER, format!("{}:END", i + 1))
                };
                s.rect(px, py, pw, ph, 4.0, gcol, bg_a);
                s.rect_outline(px, py, pw, ph, 4.0, 0.7, txt_col, 0.7);
                s.text_c(&txt, px + pw * 0.5, py + ph * 0.5, 7.5, txt_col, 0.95);
            } else {
                s.rect(px, py, pw, ph, 4.0, C_HUD_PILL, 0.7);
                let lbl = format!("{}", i + 1);
                s.text_c(&lbl, px + pw * 0.5, py + ph * 0.5, 8.0, C_SLATE, 0.75);
            }
        }

        // Game Over / Victory summary banner inside chamber
        if self.s.over != 0 {
            s.rect(125.0, 134.0, 300.0, 126.0, 10.0, C_HUD_BG, 0.94);
            let accent = if self.s.won != 0 { C_GOLD } else { C_RED };
            s.rect_outline(125.0, 134.0, 300.0, 126.0, 10.0, 2.0, accent, 0.95);
            let title = if self.s.won != 0 { "TOWER CLEARED!" } else { "OUT OF CURSORS" };
            s.text_c(title, STAGE_W * 0.5, 160.0, 16.0, accent, 1.0);
            let sub = format!(
                "FLOOR {}/16  •  LIVES LEFT {}  •  {}",
                self.s.highest_floor,
                self.lives_left(),
                wg::clock(self.s.elapsed_ms)
            );
            s.text_c(&sub, STAGE_W * 0.5, 192.0, 10.0, C_WHITE, 0.95);
            let sc = format!("FINAL SCORE: {}", self.score());
            s.text_c(&sc, STAGE_W * 0.5, 214.0, 11.5, C_GREEN_NEON, 1.0);
            s.text_c("PRESS R OR CLICK RESTART", STAGE_W * 0.5, 240.0, 9.5, C_SILVER, 0.9);
        }

        // Portrait extra framing for tall screens (e.g., 390x844 mobile)
        if vy1 > STAGE_H + 30.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.2, C_WALL_MID, 0.5);
            s.rect(24.0, STAGE_H + 24.0, STAGE_W - 48.0, 74.0, 8.0, C_HUD_BG, 0.92);
            s.rect_outline(24.0, STAGE_H + 24.0, STAGE_W - 48.0, 74.0, 8.0, 1.0, C_HUD_LINE, 0.85);
            s.text("TAP STAIRS TO CLIMB • HOLD PAD TO LOCK", 40.0, STAGE_H + 45.0, 10.5, C_WHITE, 0.95);
            let info = format!(
                "LIVES LEFT: {}   •   TIME: {}   •   BEST: {}",
                self.lives_left(),
                wg::clock(self.s.elapsed_ms),
                self.best()
            );
            s.text(&info, 40.0, STAGE_H + 72.0, 10.0, C_GOLD, 0.95);
        }
        if vy0 < -30.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.2, C_WALL_MID, 0.5);
            s.text_c("CURSOR * 10", STAGE_W * 0.5, -24.0, 16.0, C_WALL_DARK, 0.95);
        }
    }
}

fn sx_safe(x: f32) -> f32 {
    x.clamp(CHAMBER_X, CHAMBER_X + CHAMBER_W)
}

impl Game for CursorTen {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = CursorTen {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            pulse_phase: 0.0,
            hover_icon: None,
            hover_next: false,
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
        self.s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed.max(1)), best, ..Save::default() };
        self.s.secret_tile_idx = self.s.rng.range(0, MAX_HIDDEN_TILES as i32 - 1) as u32;
        self.reset_floor_objects();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.pulse_phase = 0.0;
        self.hover_icon = None;
        self.hover_next = false;
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return self.maybe_emit_gameover();
        }
        let dt_ms = input.dt;
        let dt_s = dt_ms as f32 / 1000.0;
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);
        self.pulse_phase = (self.pulse_phase + dt_s * 4.5) % TAU;

        if self.s.over != 0 {
            self.s.mouse_held = 0;
            return self.maybe_emit_gameover();
        }

        let mut events = 0u32;

        // Keyboard cursor movement (DIRS)
        let dirs = input.held & DIRS;
        if dirs != 0 {
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if dirs & LEFT != 0 {
                dx -= 1.0;
            }
            if dirs & RIGHT != 0 {
                dx += 1.0;
            }
            if dirs & UP != 0 {
                dy -= 1.0;
            }
            if dirs & DOWN != 0 {
                dy += 1.0;
            }
            let len = (dx * dx + dy * dy).sqrt();
            if len > 0.0 {
                let step = KEY_CURSOR_SPEED * dt_s / len;
                self.s.cursor_x = (self.s.cursor_x + dx * step).clamp(CHAMBER_X + 4.0, CHAMBER_X + CHAMBER_W - 4.0);
                self.s.cursor_y = (self.s.cursor_y + dy * step).clamp(CHAMBER_Y + 4.0, CHAMBER_Y + CHAMBER_H - 4.0);
            }
        }

        // Keyboard A click
        if (input.pressed & A) != 0 {
            events |= self.handle_live_click(self.s.cursor_x, self.s.cursor_y);
            if self.s.over != 0 {
                return events | self.maybe_emit_gameover();
            }
        }

        // Early bank with B
        if (input.pressed & B) != 0 && self.s.floor < NUM_FLOORS {
            events |= self.advance_cursor();
            return events;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let live_held = if self.s.mouse_held != 0 || (input.held & A) != 0 { 1 } else { 0 };

        // Advance exact 30 Hz timeline if below Floor 16
        if self.s.floor < NUM_FLOORS {
            self.s.tick_accum_num += dt_ms * TICK_NUM;
            let max_ticks = self.life_ticks();
            while self.s.tick_accum_num >= TICK_DEN && self.s.over == 0 && self.s.floor < NUM_FLOORS {
                self.s.tick_accum_num -= TICK_DEN;
                self.record_current_sample(self.s.cur_tick as usize, live_held != 0);
                self.s.cur_tick += 1;
                if self.s.cur_tick >= max_ticks {
                    events |= self.advance_cursor();
                    return events;
                }
                // Apply any ghost clicks occurring on this newly entered tick (once per tick!)
                let tick = self.s.cur_tick as usize;
                let active_ghosts = (self.s.cursor_idx as usize).min(MAX_CURSORS);
                for g in 0..active_ghosts {
                    let len = self.s.track_lens[g] as usize;
                    if tick >= len {
                        continue;
                    }
                    let smp = self.s.tracks[g][tick];
                    let g_clicks = ((smp.flags >> CLICK_SHIFT) & 0x0f) as u32;
                    if g_clicks > 0 {
                        let (gx, gy) = Self::decode_coord(smp);
                        let col = GHOST_COLORS[g % GHOST_COLORS.len()];
                        events |= self.apply_object_clicks(smp.floor as u32, gx, gy, g_clicks, false, col);
                    }
                }
            }
        }

        self.recompute_switches(live_held);
        events | self.maybe_emit_gameover()
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_next = p.inside && self.s.over == 0 && self.s.floor < NUM_FLOORS && NEXT_BTN.contains(p.x, p.y);

        if p.inside {
            let moved = self.s.ptr_valid == 0
                || (p.x - self.s.last_ptr_x).abs() > 0.05
                || (p.y - self.s.last_ptr_y).abs() > 0.05
                || (p.pressed & M_LEFT) != 0;
            if moved {
                self.s.cursor_x = p.x.clamp(0.0, STAGE_W);
                self.s.cursor_y = p.y.clamp(0.0, STAGE_H);
                self.s.last_ptr_x = p.x;
                self.s.last_ptr_y = p.y;
                self.s.ptr_valid = 1;
            }
        }

        let mut ev = 0u32;
        if (p.pressed & M_LEFT) != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.over == 0 && self.s.floor < NUM_FLOORS && NEXT_BTN.contains(p.x, p.y) {
                return self.advance_cursor();
            }
            if self.s.over == 0 {
                self.s.mouse_held = 1;
                ev |= self.handle_live_click(self.s.cursor_x, self.s.cursor_y);
            }
        }

        if (p.released & M_LEFT) != 0 || (p.held & M_LEFT) == 0 {
            self.s.mouse_held = 0;
        }
        ev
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
        let floor = self.s.floor;
        let bg_key = ((self.s.opt[0] as u32) << 8) | floor;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
            let mut gx = (bx0 / 44.0).floor() * 44.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.35, C_WALL_LIGHT, 0.45);
                gx += 44.0;
            }
            let mut gy = (by0 / 44.0).floor() * 44.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.35, C_WALL_LIGHT, 0.45);
                gy += 44.0;
            }
            Self::draw_chamber_static(s, floor);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_wires_and_switches(s);
            self.draw_floor_objects(s);
            self.fx.draw(s);
            self.draw_cursors(s);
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
        let hn = self.hover_next as u8;
        h = hash(h, &[hov, hn]);
        h
    }

    fn score(&self) -> u32 {
        let base = self.s.highest_floor.saturating_sub(1) * 200 + self.s.stars_count * 150;
        if self.s.won != 0 {
            let lives_bonus = self.lives_left() * 1000;
            let time_bonus = (180_000 - self.s.elapsed_ms).max(0) as u32 / 100;
            let speed_bonus = if self.s.opt[0] == 1 { 500 } else { 0 };
            lives_bonus + time_bonus + NUM_FLOORS * 200 + self.s.stars_count * 150 + speed_bonus
        } else {
            base
        }
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.score())
    }

    fn over(&self) -> bool {
        self.s.over != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.highest_floor as i32,
            1 => self.lives_left() as i32,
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
        if self.s.elapsed_ms < 0
            || self.s.cursor_idx > MAX_CURSORS as u32
            || !(1..=NUM_FLOORS).contains(&self.s.floor)
            || !(1..=NUM_FLOORS).contains(&self.s.highest_floor)
            || self.s.highest_floor < self.s.floor
            || self.s.cur_tick > self.life_ticks()
            || !(0..TICK_DEN).contains(&self.s.tick_accum_num)
            || self.s.secret_tile_idx as usize >= MAX_HIDDEN_TILES
            || self.s.stars_count > MAX_STARS as u32
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || self.s.mouse_held > 1
            || self.s.pending_clicks > MAX_CLICKS_PER_TICK
            || self.s.ptr_valid > 1
        {
            return false;
        }
        if self.s.won == 1 && (self.s.over == 0 || self.s.floor != NUM_FLOORS) {
            return false;
        }
        if self.s.cursor_idx == MAX_CURSORS as u32 && (self.s.over == 0 || self.s.won != 0) {
            return false;
        }
        let floats = [self.s.cursor_x, self.s.cursor_y, self.s.last_ptr_x, self.s.last_ptr_y];
        if floats.iter().any(|v| !v.is_finite() || *v < -100.0 || *v > 700.0) {
            return false;
        }
        for i in 0..MAX_BLOCKS {
            if self.s.block_hp[i] > 20 {
                return false;
            }
        }
        for i in 0..MAX_HIDDEN_TILES {
            if self.s.hidden_open[i] > 1 {
                return false;
            }
        }
        for i in 0..MAX_STARS {
            if self.s.star_collected[i] > 1 {
                return false;
            }
        }
        for i in 0..MAX_SWITCHES {
            if self.s.switch_press[i] > 16 {
                return false;
            }
        }
        let max_len = self.life_ticks() as u16;
        let max_x = (STAGE_W * 16.0) as i16;
        let max_y = (STAGE_H * 16.0) as i16;
        for c in 0..MAX_CURSORS {
            let len = self.s.track_lens[c];
            if len > max_len {
                return false;
            }
            for t in 0..len as usize {
                let smp = self.s.tracks[c][t];
                if smp.floor > NUM_FLOORS as u8
                    || smp.x < 0
                    || smp.x > max_x
                    || smp.y < 0
                    || smp.y > max_y
                    || smp.flags > ((MAX_CLICKS_PER_TICK as u8) << CLICK_SHIFT) | FLAG_HOLD
                {
                    return false;
                }
            }
        }

        self.s.mouse_held = 0;
        self.s.pending_clicks = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_next = false;
        self.recompute_switches(0);
        true
    }
}

wg::game!(CursorTen);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn plan_to_screen(w: f32, h: f32, px: f32, py: f32) -> (i32, i32) {
        let k = (w / STAGE_W).min(h / STAGE_H);
        let ox = (w - STAGE_W * k) * 0.5;
        let oy = (h - STAGE_H * k) * 0.5;
        ((ox + px * k).round() as i32, (oy + py * k).round() as i32)
    }

    fn plan_to_screen_800x600(px: f32, py: f32) -> (i32, i32) {
        plan_to_screen(800.0, 600.0, px, py)
    }

    fn click_plan_on(w: f32, h: f32, px: f32, py: f32) -> i32 {
        let (sx, sy) = plan_to_screen(w, h, px, py);
        wg_mouse(sx, sy, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(sx, sy, 0);
        let ev2 = wg_frame(0, 16);
        ev | ev2
    }

    fn click_plan(px: f32, py: f32) -> i32 {
        click_plan_on(800.0, 600.0, px, py)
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
    fn init_and_classic_vs_speed_options() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 128 * 1024);
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(110, 80);

        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 10);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);

        // In Speed mode (option 0 = 1, 18.0s), 185 ticks of 100ms = 18.5s expires 1 life!
        wg_option(0, 1);
        wg_init(42);
        for _ in 0..185 {
            wg_frame(0, 100);
        }
        assert_eq!(wg_stat(1), 9, "Speed mode 18.0s life must expire by 18.5s");

        // In Classic mode (option 0 = 0, 25.0s), 18.5s does NOT expire life 1 yet!
        wg_option(0, 0);
        wg_init(42);
        for _ in 0..185 {
            wg_frame(0, 100);
        }
        assert_eq!(wg_stat(1), 10, "Classic mode 25.0s life must still be active at 18.5s");
    }

    #[test]
    fn stair_climbing_switch_gate_and_ghost_replay() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Floor 1 -> Floor 2 -> Floor 3
        click_plan(460.0, 292.0);
        assert_eq!(wg_stat(0), 2);
        click_plan(92.0, 108.0);
        assert_eq!(wg_stat(0), 3);

        // Floor 3 up_stair is locked until Switch 0 is held
        click_plan(462.0, 110.0);
        assert_eq!(wg_stat(0), 3, "Floor 3 gate must remain locked without switch");

        // Cursor 1 moves to Switch 0 (96, 294) and holds M_LEFT for 5 seconds
        let (swx, swy) = plan_to_screen_800x600(96.0, 294.0);
        wg_mouse(swx, swy, 1);
        for _ in 0..150 {
            wg_frame(0, 34);
        }
        wg_mouse(swx, swy, 0);
        wg_frame(0, 16);

        // Bank Cursor 1 early via B
        wg_frame(wg::B as i32, 16);
        assert_eq!(wg_stat(1), 9);

        // Cursor 2 climbs Floor 1 -> Floor 2 -> Floor 3 quickly while Ghost 1 replays switch hold!
        click_plan(460.0, 292.0);
        click_plan(92.0, 108.0);
        // Wait ~2.5s so Ghost 1 reaches Floor 3 & presses Switch 0
        for _ in 0..40 {
            wg_frame(0, 60);
        }
        click_plan(462.0, 110.0);
        assert_eq!(wg_stat(0), 4, "Ghost 1 holding Switch 0 should unlock Floor 3 stairs for Cursor 2");

        // Shatter 5x block on Floor 4 and ascend to Floor 5
        for _ in 0..5 {
            click_plan(456.0, 286.0);
        }
        click_plan(456.0, 286.0);
        assert_eq!(wg_stat(0), 5);
    }

    #[test]
    fn exhausting_ten_lives_emits_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 1); // Speed mode (18.0s per life)
        wg_init(13);
        wg_resize(110, 80);

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut gameover_count = 0;
        for _ in 0..1900 {
            let ev = wg_frame(0, 100);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev, expected);
                gameover_count += 1;
            }
        }
        assert_eq!(gameover_count, 1, "expected exactly one EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(1), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
        }
    }

    #[test]
    fn full_tower_coop_win_through_floor_16() {
        let _g = lock_wg();
        wg_option(0, 0); // Classic 25.0s
        wg_init(303);
        wg_resize(275, 200);
        let click = |px: f32, py: f32| click_plan_on(275.0, 200.0, px, py);
        let to_scr = |px: f32, py: f32| plan_to_screen(275.0, 200.0, px, py);

        let hold_until_next_cursor = |px: f32, py: f32| {
            let before = wg_stat(1);
            let (sx, sy) = to_scr(px, py);
            wg_mouse(sx, sy, 1);
            for _ in 0..260 {
                wg_frame(0, 100);
                if wg_stat(1) < before {
                    break;
                }
            }
            wg_mouse(sx, sy, 0);
            wg_frame(0, 16);
        };

        let climb_f1_to_f3 = || {
            click(460.0, 292.0);
            click(92.0, 108.0);
        };

        // Cursor 1: climb to F3, grab star, hold Switch 0 until end of life
        climb_f1_to_f3();
        click(462.0, 294.0); // F3 bonus star
        hold_until_next_cursor(96.0, 294.0);
        assert_eq!(wg_stat(1), 9);

        // Cursor 2: climb F1->F5 (break F4 5x block along the way), hold Switch 1 on F5
        climb_f1_to_f3();
        for _ in 0..30 {
            wg_frame(0, 50);
        }
        click(462.0, 110.0); // F3 -> F4
        for _ in 0..6 {
            click(456.0, 286.0); // Break 5x + climb F4 -> F5
        }
        assert_eq!(wg_stat(0), 5);
        hold_until_next_cursor(454.0, 112.0);
        assert_eq!(wg_stat(1), 8);

        // Cursor 3: climb F1->F8 (break F6 hidden tiles + F7 10x), hold Switch 2 on F8
        climb_f1_to_f3();
        for _ in 0..25 {
            wg_frame(0, 50);
        }
        click(462.0, 110.0); // -> F4
        for _ in 0..6 {
            click(456.0, 286.0); // -> F5
        }
        for _ in 0..45 {
            wg_frame(0, 50);
        }
        click(96.0, 110.0); // -> F6
        for &(tx, ty) in &HIDDEN_TILE_POS {
            click(tx, ty);
            click(tx, ty);
            if wg_stat(0) >= 7 {
                break;
            }
        }
        assert_eq!(wg_stat(0), 7);
        for _ in 0..11 {
            click(96.0, 286.0); // Break 10x + climb F7 -> F8
        }
        assert_eq!(wg_stat(0), 8);
        hold_until_next_cursor(100.0, 288.0);
        assert_eq!(wg_stat(1), 7);

        // Cursor 4: climb F1->F12 (passing F8, F9, F10 15x, F11), hold Switch 3 on F12
        let climb_to_f12 = || {
            climb_f1_to_f3();
            for _ in 0..25 {
                wg_frame(0, 50);
            }
            click(462.0, 110.0);
            for _ in 0..6 {
                click(456.0, 286.0);
            }
            for _ in 0..45 {
                wg_frame(0, 50);
            }
            click(96.0, 110.0);
            for _ in 0..25 {
                wg_frame(0, 50);
            }
            for &(tx, ty) in &HIDDEN_TILE_POS {
                click(tx, ty);
                click(tx, ty);
                if wg_stat(0) >= 7 {
                    break;
                }
            }
            for _ in 0..11 {
                click(96.0, 286.0);
            }
            for _ in 0..45 {
                wg_frame(0, 50);
            }
            click(458.0, 112.0);
            click(96.0, 112.0);
            for _ in 0..16 {
                click(456.0, 286.0);
            }
            click(275.0, 112.0);
        };

        climb_to_f12();
        assert_eq!(wg_stat(0), 12);
        hold_until_next_cursor(454.0, 290.0);
        assert_eq!(wg_stat(1), 6);

        // Cursor 5: climb F1->F14 (breaking F13 15x), hold Switch 4 (98, 114)
        climb_to_f12();
        for _ in 0..45 {
            wg_frame(0, 50);
        }
        click(96.0, 290.0); // -> F13
        for _ in 0..16 {
            click(275.0, 206.0); // Break F13 15x + climb -> F14
        }
        assert_eq!(wg_stat(0), 14);
        hold_until_next_cursor(98.0, 114.0);
        assert_eq!(wg_stat(1), 5);

        // Cursor 6: climb to F14 and hold Switch 5 (452, 288)
        climb_to_f12();
        for _ in 0..45 {
            wg_frame(0, 50);
        }
        click(96.0, 290.0);
        for _ in 0..16 {
            click(275.0, 206.0);
        }
        hold_until_next_cursor(452.0, 288.0);
        assert_eq!(wg_stat(1), 4);

        // Cursor 7: climb F1->F14 (both switches held by Ghosts 5 & 6!) -> F15 -> break 10x -> F16 -> Win!
        climb_to_f12();
        for _ in 0..45 {
            wg_frame(0, 50);
        }
        click(96.0, 290.0);
        for _ in 0..16 {
            click(275.0, 206.0);
        }
        for _ in 0..40 {
            wg_frame(0, 50);
        }
        click(275.0, 112.0); // -> F15!
        assert_eq!(wg_stat(0), 15);
        for _ in 0..11 {
            click(458.0, 206.0); // Break 10x + climb -> F16!
        }
        assert_eq!(wg_stat(0), 16);

        let win_ev = click(TROPHY_POS.0, TROPHY_POS.1);
        assert_eq!(win_ev & (wg::EV_WIN | wg::EV_GAMEOVER) as i32, (wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_over(), 1);
        assert!(wg_score() >= 4200, "win score {} should include lives_left + floor bonus", wg_score());
        assert_eq!(wg_frame(0, 16), 0, "win event must emit only once");
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        click_plan(96.0, 114.0); // Star 0 (+150)
        click_plan(460.0, 292.0); // -> F2 (+200)
        for _ in 0..20 {
            wg_frame(0, 32);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 128 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_floor = wg_stat(0);
        let saved_lives = wg_stat(1);
        let saved_time = wg_stat(2);
        assert_eq!(saved_floor, 2);
        assert_eq!(saved_score, 350);

        click_plan(92.0, 108.0); // -> F3
        assert_eq!(wg_stat(0), 3);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_floor);
        assert_eq!(wg_stat(1), saved_lives);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 10);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 1);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        wg_resize(800, 600);
        assert!(wg_best(2500) >= 2500);
        click_plan(460.0, 292.0);
        assert_eq!(wg_stat(0), 2);

        // Click top-right Restart icon (527, 22)
        let ev = click_plan(527.0, 22.0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 10);

        // Also verify 'r' restart key
        click_plan(460.0, 292.0);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(0), 1);
    }
}
