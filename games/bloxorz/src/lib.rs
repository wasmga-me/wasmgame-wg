//! Bloxorz — native `wasmgame-wg` port decoded from `bloxors.swf`
//! (`flash/decoded/bloxorz/meta.json`, stage `550x300` @ 36 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/frame_15/DoAction.as`:
//!   - Stages 1–12 (`levels[1..=12]`): `levelez`, `levelpq`, `levelji`, `levelwe`, `levelxx`,
//!     `levelgg`, `levelfr`, `levelss`, `levelre`, `levelpp`, `leveldw`, `levelgt` and their
//!     6-digit stage passcodes `levelcodes[1..=12]`.
//!   - Tile encodings: `' '` void, `'b'` normal stone, `'f'` fragile orange (`fallblock`),
//!     `'s'` `O` soft circle switch (`softswitch`), `'h'` `X` heavy cross switch (`hardswitch`),
//!     `'l'`/`'r'` retractable bridges starting OFF (`starton = false`), `'k'`/`'q'` retractable
//!     bridges starting ON (`starton = true`), `'v'` `()` split teleport gate (`splitswitch`),
//!     and `'e'` goal hole (`endblock`).
//!   - Switch tables (`swatchXY` -> `[tx, ty, "on" | "off" | "onoff"]`) and split teleport
//!     target coordinates (`[x0, y0, x1, y1]`).
//! - `scripts/frame_47/DoAction.as`:
//!   - Isometric projection basis: `xGap = 32`, `yGap = 16`, `xShift = 10`, `yShift = 5`,
//!     `xStart = 0`, `yStart = 130`, `gravity = 2` (fitted cleanly into the `550x300` plan).
//! - `scripts/frame_50/PlaceObject3_1152_84/CLIPACTIONRECORD onClipEvent(load|enterFrame|keyDown).as`:
//!   - 1x1x2 cuboid rolling state machine (`up` standing 1x1, `long` lying East-West 2x1,
//!     `far` lying North-South 1x2), `overair2` edge-overhang/void falling, fragile tile shatter
//!     when standing on `'f'`, heavy switch `'h'` requiring upright stance, soft switch `'s'`
//!     triggered by any footprint cell, goal drop on `'e'`, and `split` transition on `'v'`.
//! - `scripts/frame_50/PlaceObject2_829_78/CLIPACTIONRECORD onClipEvent(load|enterFrame).as`:
//!   - Dual 1x1x1 split cubes (`block2`/`block3`), Space (`B`) active cube toggle, `rejoinblocks`
//!     adjacency merge back into a 1x1x2 cuboid, and bridge collapse re-verification.
//! - `scripts/DefineSprite_320/frame_*` & `scripts/frame_51/DoAction.as` & `frame_53/DoAction.as`:
//!   - Retractable bridge passability updates and stage clear/fall reset transitions.

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Board, Game, Input, KeyRepeat, Plain, Pointer, Rng, Screen};

const SAVE_VERSION: u32 = 0x424C_5801;
const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 300.0;
const NUM_STAGES: usize = 12;
const COLS: usize = 15;
const ROWS: usize = 10;
const MAX_BRIDGES: usize = 16;
const MAX_UNDO: usize = 64;

// Isometric basis scaled uniformly from Flash (32, -5) and (10, 16) to fit 550x300 cleanly
const UX: f32 = 29.5;
const UY: f32 = -4.6;
const VX: f32 = 9.4;
const VY: f32 = 15.0;
const Z_SCALE: f32 = 24.0;
const ORIGIN_X: f32 = 28.0;
const ORIGIN_Y: f32 = 136.0;
const TILE_DEPTH: f32 = 0.34;

const HUD_RIGHT: f32 = 540.0;
const HUD_BTN_Y: f32 = 18.0;
const SWIPE_THRESHOLD: f32 = 18.0;

// Directions (aligned with wg::Board::way: 0=up, 1=right, 2=down, 3=left)
const DIR_UP: u32 = 0;
const DIR_RIGHT: u32 = 1;
const DIR_DOWN: u32 = 2;
const DIR_LEFT: u32 = 3;

// Block modes stored in Save
const MODE_STANDING: u32 = 0;
const MODE_LYING_EW: u32 = 1;
const MODE_LYING_NS: u32 = 2;
const MODE_SPLIT: u32 = 3;

// Animation kinds stored in Save
const ANIM_IDLE: u32 = 0;
const ANIM_ROLL: u32 = 1;
const ANIM_FALL: u32 = 2;
const ANIM_WIN_DROP: u32 = 3;
const ANIM_SPLIT: u32 = 4;

const ANIM_ROLL_MS: i32 = 130;
const ANIM_FALL_MS: i32 = 520;
const ANIM_WIN_DROP_MS: i32 = 420;
const ANIM_SPLIT_MS: i32 = 240;

// Bridge switch operations
const OP_ON: u8 = 0;
const OP_OFF: u8 = 1;
const OP_TOGGLE: u8 = 2;

// Palette anchored to `flash/decoded/bloxorz/meta.json`
const C_BG_TOP: u32 = hex(0x060812);
const C_BG_MID: u32 = hex(0x1b1d30);
const C_BG_BOT: u32 = hex(0x28283c);
const C_NEBULA: u32 = hex(0x545378);
const C_STONE_A: u32 = hex(0x9ca6b8);
const C_STONE_B: u32 = hex(0x8c96a8);
const C_STONE_RIM: u32 = hex(0xc6d0e0);
const C_STONE_SHADE: u32 = hex(0x636c7e);
const C_STONE_LEFT: u32 = hex(0x555d70);
const C_STONE_FRONT: u32 = hex(0x3a4052);
const C_FRAG_TOP: u32 = hex(0xff8424);
const C_FRAG_INNER: u32 = hex(0xffb54c);
const C_FRAG_LEFT: u32 = hex(0xc23b00);
const C_FRAG_FRONT: u32 = hex(0x822600);
const C_BRIDGE_TOP: u32 = hex(0x6e84a8);
const C_BRIDGE_RIM: u32 = hex(0xa8bddc);
const C_BRIDGE_LEFT: u32 = hex(0x465878);
const C_BRIDGE_FRONT: u32 = hex(0x303c54);
const C_GOAL_RIM: u32 = hex(0x4f5a70);
const C_GOAL_VOID: u32 = hex(0x04050a);
const C_GOAL_GLOW: u32 = hex(0x66cccc);
const C_SOFT_SW: u32 = hex(0x66cccc);
const C_SOFT_HI: u32 = hex(0xb8ffff);
const C_HARD_SW: u32 = hex(0xffcc00);
const C_HARD_HI: u32 = hex(0xfff099);
const C_SPLIT_A: u32 = hex(0x44aaff);
const C_SPLIT_B: u32 = hex(0xc084ff);
const C_BLOCK_WARM: u32 = hex(0xd96e2c);
const C_BLOCK_HI: u32 = hex(0xf29f54);
const C_BLOCK_DARK: u32 = hex(0x7c3416);
const C_BLOCK_INACT: u32 = hex(0x5e6678);
const C_WHITE: u32 = hex(0xfcfcfc);
const C_HUD_BG: u32 = hex(0x0d101c);
const C_HUD_LINE: u32 = hex(0x4a5270);
const C_GOLD: u32 = hex(0xffcc33);
const C_CYAN: u32 = hex(0x66cccc);
const C_ORANGE: u32 = hex(0xff7100);
const C_CURSOR: u32 = hex(0x66cccc);

#[derive(Clone, Copy)]
struct SwitchAction {
    tx: u8,
    ty: u8,
    op: u8,
}

#[derive(Clone, Copy)]
struct SwitchDef {
    sx: u8,
    sy: u8,
    actions: &'static [SwitchAction],
}

#[derive(Clone, Copy)]
struct SplitDef {
    vx: u8,
    vy: u8,
    x0: u8,
    y0: u8,
    x1: u8,
    y1: u8,
}

#[derive(Clone, Copy)]
struct StageDef {
    passcode: &'static str,
    par: u32,
    start: (i32, i32),
    rows: [&'static str; ROWS],
    switches: &'static [SwitchDef],
    splits: &'static [SplitDef],
}

static STAGES: [StageDef; NUM_STAGES] = [
    // Stage 1 (`levelez`)
    StageDef {
        passcode: "780464",
        par: 7,
        start: (3, 3),
        rows: [
            "               ",
            "               ",
            "  bbb          ",
            "  bbbbbb       ",
            "  bbbbbbbbb    ",
            "   bbbbbbbbb   ",
            "       bbebb   ",
            "        bbb    ",
            "               ",
            "               ",
        ],
        switches: &[],
        splits: &[],
    },
    // Stage 2 (`levelpq`)
    StageDef {
        passcode: "290299",
        par: 17,
        start: (1, 5),
        rows: [
            "               ",
            "      bbbb  bbb",
            "bbbb  bbhb  beb",
            "bbsb  bbbb  bbb",
            "bbbb  bbbb  bbb",
            "bbbblrbbbblrbbb",
            "bbbb  bbbb     ",
            "               ",
            "               ",
            "               ",
        ],
        switches: &[
            SwitchDef {
                sx: 2,
                sy: 3,
                actions: &[SwitchAction { tx: 4, ty: 5, op: OP_TOGGLE }, SwitchAction { tx: 5, ty: 5, op: OP_TOGGLE }],
            },
            SwitchDef {
                sx: 8,
                sy: 2,
                actions: &[
                    SwitchAction { tx: 10, ty: 5, op: OP_TOGGLE },
                    SwitchAction { tx: 11, ty: 5, op: OP_TOGGLE },
                ],
            },
        ],
        splits: &[],
    },
    // Stage 3 (`levelji`)
    StageDef {
        passcode: "918660",
        par: 22,
        start: (1, 5),
        rows: [
            "               ",
            "               ",
            "      bbbbbbb  ",
            "bbbb  bbb  bb  ",
            "bbbbbbbbb  bbbb",
            "bbbb       bbeb",
            "bbbb        bbb",
            "               ",
            "               ",
            "               ",
        ],
        switches: &[],
        splits: &[],
    },
    // Stage 4 (`levelwe`)
    StageDef {
        passcode: "520967",
        par: 28,
        start: (1, 6),
        rows: [
            "               ",
            "   fffffff     ",
            "   fffffff     ",
            "bbbb     bbb   ",
            "bbb       bb   ",
            "bbb       bb   ",
            "bbb  bbbbfffff ",
            "bbb  bbbbfffff ",
            "     beb  ffbf ",
            "     bbb  ffff ",
        ],
        switches: &[],
        splits: &[],
    },
    // Stage 5 (`levelxx`)
    StageDef {
        passcode: "028431",
        par: 33,
        start: (13, 1),
        rows: [
            "           bbbb",
            " bbbbkqbsbbbbbb",
            " bbbb       bbb",
            " bbsb          ",
            " bbbb          ",
            "   bbbsbkqbbb  ",
            "          bbbbs",
            "bbb       bbbbb",
            "bebbbkqbbbbbb  ",
            "bbbb           ",
        ],
        switches: &[
            SwitchDef {
                sx: 8,
                sy: 1,
                actions: &[SwitchAction { tx: 6, ty: 1, op: OP_TOGGLE }, SwitchAction { tx: 5, ty: 1, op: OP_TOGGLE }],
            },
            SwitchDef {
                sx: 6,
                sy: 5,
                actions: &[SwitchAction { tx: 5, ty: 8, op: OP_OFF }, SwitchAction { tx: 6, ty: 8, op: OP_OFF }],
            },
            SwitchDef {
                sx: 3,
                sy: 3,
                actions: &[SwitchAction { tx: 5, ty: 8, op: OP_ON }, SwitchAction { tx: 6, ty: 8, op: OP_ON }],
            },
            SwitchDef {
                sx: 14,
                sy: 6,
                actions: &[SwitchAction { tx: 5, ty: 8, op: OP_TOGGLE }, SwitchAction { tx: 6, ty: 8, op: OP_TOGGLE }],
            },
        ],
        splits: &[],
    },
    // Stage 6 (`levelgg`)
    StageDef {
        passcode: "524383",
        par: 35,
        start: (0, 3),
        rows: [
            "     bbbbbb    ",
            "     b  bbb    ",
            "     b  bbbbb  ",
            "bbbbbb     bbbb",
            "    bbb    bbeb",
            "    bbb     bbb",
            "      b  bb    ",
            "      bbbbb    ",
            "      bbbbb    ",
            "       bbb     ",
        ],
        switches: &[],
        splits: &[],
    },
    // Stage 7 (`levelfr`)
    StageDef {
        passcode: "189493",
        par: 44,
        start: (1, 4),
        rows: [
            "               ",
            "        bbbb   ",
            "        bbbb   ",
            "bbb     b  bbbb",
            "bbbbbbbbb   beb",
            "bbb    bbh  bbb",
            "bbb    bbb  bbb",
            " bbl   b       ",
            "  bbbbbb       ",
            "               ",
        ],
        switches: &[SwitchDef { sx: 9, sy: 5, actions: &[SwitchAction { tx: 3, ty: 7, op: OP_TOGGLE }] }],
        splits: &[],
    },
    // Stage 8 (`levelss`)
    StageDef {
        passcode: "499707",
        par: 15,
        start: (1, 4),
        rows: [
            "         bbb   ",
            "         bbb   ",
            "         bbb   ",
            "bbbbbb   bbbbbb",
            "bbbbvb   bbbbeb",
            "bbbbbb   bbbbbb",
            "         bbb   ",
            "         bbb   ",
            "         bbb   ",
            "               ",
        ],
        switches: &[],
        splits: &[SplitDef { vx: 4, vy: 4, x0: 10, y0: 1, x1: 10, y1: 7 }],
    },
    // Stage 9 (`levelre`)
    StageDef {
        passcode: "074355",
        par: 37,
        start: (1, 4),
        rows: [
            "               ",
            "               ",
            "               ",
            "bbbb   b   bbbb",
            "bbbb   b   bbvb",
            "bbbbbbbbbbbbbbb",
            "      beb      ",
            "      bbb      ",
            "               ",
            "               ",
        ],
        switches: &[],
        splits: &[SplitDef { vx: 13, vy: 4, x0: 12, y0: 4, x1: 2, y1: 4 }],
    },
    // Stage 10 (`levelpp`)
    StageDef {
        passcode: "300590",
        par: 95,
        start: (10, 1),
        rows: [
            " bbb     bbbbbb",
            " beblrblrbbbbvb",
            " bbb     bbbbl ",
            "          bbbl ",
            "            bb ",
            "             b ",
            "             b ",
            "            bb ",
            "     bbbbb  bb ",
            "     bs  bbbhb ",
        ],
        switches: &[
            SwitchDef {
                sx: 12,
                sy: 9,
                actions: &[
                    SwitchAction { tx: 7, ty: 1, op: OP_TOGGLE },
                    SwitchAction { tx: 8, ty: 1, op: OP_TOGGLE },
                    SwitchAction { tx: 13, ty: 2, op: OP_TOGGLE },
                    SwitchAction { tx: 13, ty: 3, op: OP_TOGGLE },
                ],
            },
            SwitchDef {
                sx: 6,
                sy: 9,
                actions: &[SwitchAction { tx: 4, ty: 1, op: OP_TOGGLE }, SwitchAction { tx: 5, ty: 1, op: OP_TOGGLE }],
            },
        ],
        splits: &[SplitDef { vx: 13, vy: 1, x0: 13, y0: 1, x1: 10, y1: 1 }],
    },
    // Stage 11 (`leveldw`)
    StageDef {
        passcode: "291709",
        par: 47,
        start: (2, 5),
        rows: [
            "   bbbk        ",
            "   bebk        ",
            "   bbb         ",
            "   b   bbbbbb  ",
            "   b   bb  bb  ",
            "  bbbbbbb  bbb ",
            "       bs    b ",
            "       bbbb  b ",
            "       bbbbbbb ",
            "          bbb  ",
        ],
        switches: &[SwitchDef {
            sx: 8,
            sy: 6,
            actions: &[SwitchAction { tx: 6, ty: 0, op: OP_OFF }, SwitchAction { tx: 6, ty: 1, op: OP_OFF }],
        }],
        splits: &[],
    },
    // Stage 12 (`levelgt`)
    StageDef {
        passcode: "958640",
        par: 65,
        start: (3, 6),
        rows: [
            "             h ",
            "      bbb  bbb ",
            "      bhbbbbbl ",
            "    bbbbb  bb  ",
            "    bebl   bb  ",
            "  bbbbb   bbbb ",
            " bbbb     bbbb ",
            " bbbb  bbbbb   ",
            "      bbb      ",
            "      bbb      ",
        ],
        switches: &[
            SwitchDef { sx: 7, sy: 2, actions: &[SwitchAction { tx: 13, ty: 2, op: OP_TOGGLE }] },
            SwitchDef { sx: 13, sy: 0, actions: &[SwitchAction { tx: 7, ty: 4, op: OP_TOGGLE }] },
        ],
        splits: &[],
    },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UndoSnap {
    pub mode: u32,
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub split_active: u32,
    pub bridge_mask: u32,
    pub total_moves: u32,
    pub stage_moves: u32,
}
unsafe impl Plain for UndoSnap {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub score: u32,
    pub total_moves: u32,
    pub stage_moves: u32,
    pub stage_falls: u32,
    pub over: u32,
    pub won: u32,
    pub mode: u32,
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub split_active: u32,
    pub bridge_mask: u32,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub repeat: KeyRepeat,
    pub anim_kind: u32,
    pub anim_dir: u32,
    pub anim_ms: i32,
    pub anim_dur: i32,
    pub prev_mode: u32,
    pub prev_x0: i32,
    pub prev_y0: i32,
    pub prev_x1: i32,
    pub prev_y1: i32,
    pub prev_active: u32,
    pub fall_drift_x: f32,
    pub fall_drift_y: f32,
    pub fall_from_fragile: u32,
    pub fall_fx: i32,
    pub fall_fy: i32,
    pub drag_active: u32,
    pub drag_swiped: u32,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub undo_head: u32,
    pub undo_len: u32,
    pub undo: [UndoSnap; MAX_UNDO],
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
            gameover_emitted: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            score: 0,
            total_moves: 0,
            stage_moves: 0,
            stage_falls: 0,
            over: 0,
            won: 0,
            mode: MODE_STANDING,
            x0: 3,
            y0: 3,
            x1: 0,
            y1: 0,
            split_active: 0,
            bridge_mask: 0,
            cursor_x: 3,
            cursor_y: 3,
            repeat: KeyRepeat(0),
            anim_kind: ANIM_IDLE,
            anim_dir: DIR_RIGHT,
            anim_ms: 0,
            anim_dur: 0,
            prev_mode: MODE_STANDING,
            prev_x0: 3,
            prev_y0: 3,
            prev_x1: 0,
            prev_y1: 0,
            prev_active: 0,
            fall_drift_x: 0.0,
            fall_drift_y: 0.0,
            fall_from_fragile: 0,
            fall_fx: -1,
            fall_fy: -1,
            drag_active: 0,
            drag_swiped: 0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            undo_head: 0,
            undo_len: 0,
            undo: [UndoSnap::default(); MAX_UNDO],
        }
    }
}

pub struct Bloxorz {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    pulse_phase: f32,
    hover_icon: Option<Icon>,
    hover_cell: Option<(i32, i32)>,
}

impl Default for Bloxorz {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
struct BoxBounds {
    x0: f32,
    x1: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
}

#[inline]
fn iso(wx: f32, wy: f32, wz: f32) -> (f32, f32) {
    let sx = ORIGIN_X + (wx - 0.5) * UX + (wy - 0.5) * VX;
    let sy = ORIGIN_Y + (wx - 0.5) * UY + (wy - 0.5) * VY - wz * Z_SCALE;
    (sx, sy)
}

#[inline]
fn tile_center(x: i32, y: i32) -> (f32, f32) {
    iso(x as f32 + 0.5, y as f32 + 0.5, 0.0)
}

fn unproject_floor(sx: f32, sy: f32) -> (f32, f32) {
    let dx = sx - ORIGIN_X;
    let dy = sy - ORIGIN_Y;
    let det = UX * VY - VX * UY;
    let gx = (dx * VY - dy * VX) / det + 0.5;
    let gy = (UX * dy - UY * dx) / det + 0.5;
    (gx, gy)
}

fn dir_delta(dir: u32) -> (i32, i32) {
    match dir {
        DIR_UP => (0, -1),
        DIR_RIGHT => (1, 0),
        DIR_DOWN => (0, 1),
        _ => (-1, 0),
    }
}

fn dir_from_vec(dx: f32, dy: f32) -> u32 {
    // Compare against unit isometric axes so both straight screen swipes and iso-aligned swipes work naturally.
    let axes = [(DIR_UP, -VX, -VY), (DIR_RIGHT, UX, UY), (DIR_DOWN, VX, VY), (DIR_LEFT, -UX, -UY)];
    let mut best_dir = DIR_RIGHT;
    let mut best_dot = f32::NEG_INFINITY;
    for (d, ax, ay) in axes {
        let inv = 1.0 / ax.hypot(ay);
        let dot = dx * (ax * inv) + dy * (ay * inv);
        if dot > best_dot {
            best_dot = dot;
            best_dir = d;
        }
    }
    best_dir
}

fn stage_def(level: i32) -> &'static StageDef {
    &STAGES[(level as usize).min(NUM_STAGES - 1)]
}

fn tile_char(level: i32, x: i32, y: i32) -> u8 {
    if !(0..COLS as i32).contains(&x) || !(0..ROWS as i32).contains(&y) {
        return b' ';
    }
    stage_def(level).rows[y as usize].as_bytes()[x as usize]
}

fn bridge_info(level: i32, tx: i32, ty: i32) -> Option<usize> {
    let st = stage_def(level);
    let mut idx = 0usize;
    for y in 0..ROWS as i32 {
        for x in 0..COLS as i32 {
            let ch = st.rows[y as usize].as_bytes()[x as usize];
            if matches!(ch, b'l' | b'r' | b'k' | b'q') {
                if x == tx && y == ty {
                    return Some(idx);
                }
                idx += 1;
            }
        }
    }
    None
}

fn bridge_count(level: i32) -> usize {
    let st = stage_def(level);
    let mut count = 0usize;
    for row in &st.rows {
        for &ch in row.as_bytes() {
            if matches!(ch, b'l' | b'r' | b'k' | b'q') {
                count += 1;
            }
        }
    }
    count
}

fn initial_bridge_mask(level: i32) -> u32 {
    let st = stage_def(level);
    let mut mask = 0u32;
    let mut idx = 0usize;
    for row in &st.rows {
        for &ch in row.as_bytes() {
            if matches!(ch, b'l' | b'r' | b'k' | b'q') {
                if matches!(ch, b'k' | b'q') && idx < MAX_BRIDGES {
                    mask |= 1u32 << idx;
                }
                idx += 1;
            }
        }
    }
    mask
}

fn is_solid(level: i32, bridge_mask: u32, x: i32, y: i32) -> bool {
    let ch = tile_char(level, x, y);
    if ch == b' ' {
        return false;
    }
    if matches!(ch, b'l' | b'r' | b'k' | b'q') {
        if let Some(idx) = bridge_info(level, x, y) {
            return (bridge_mask & (1u32 << idx)) != 0;
        }
        return false;
    }
    true
}

fn apply_switch(level: i32, bridge_mask: &mut u32, sx: i32, sy: i32) -> bool {
    let st = stage_def(level);
    let mut changed = false;
    for sw in st.switches {
        if sw.sx as i32 == sx && sw.sy as i32 == sy {
            for act in sw.actions {
                if let Some(idx) = bridge_info(level, act.tx as i32, act.ty as i32) {
                    let bit = 1u32 << idx;
                    let before = *bridge_mask;
                    match act.op {
                        OP_ON => *bridge_mask |= bit,
                        OP_OFF => *bridge_mask &= !bit,
                        _ => *bridge_mask ^= bit,
                    }
                    if *bridge_mask != before {
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

fn block_bounds(mode: u32, x0: i32, y0: i32, x1: i32, y1: i32, active: u32) -> BoxBounds {
    match mode {
        MODE_STANDING => {
            BoxBounds { x0: x0 as f32, x1: (x0 + 1) as f32, y0: y0 as f32, y1: (y0 + 1) as f32, z0: 0.0, z1: 2.0 }
        }
        MODE_LYING_EW => {
            BoxBounds { x0: x0 as f32, x1: (x0 + 2) as f32, y0: y0 as f32, y1: (y0 + 1) as f32, z0: 0.0, z1: 1.0 }
        }
        MODE_LYING_NS => {
            BoxBounds { x0: x0 as f32, x1: (x0 + 1) as f32, y0: y0 as f32, y1: (y0 + 2) as f32, z0: 0.0, z1: 1.0 }
        }
        _ => {
            let (cx, cy) = if active == 0 { (x0, y0) } else { (x1, y1) };
            BoxBounds { x0: cx as f32, x1: (cx + 1) as f32, y0: cy as f32, y1: (cy + 1) as f32, z0: 0.0, z1: 1.0 }
        }
    }
}

fn rotate_point_roll(b: BoxBounds, dir: u32, angle: f32, p: (f32, f32, f32)) -> (f32, f32, f32) {
    let (c, s) = (angle.cos(), angle.sin());
    match dir {
        DIR_RIGHT => {
            let px = b.x1;
            let dx = p.0 - px;
            let dz = p.2;
            (px + dx * c + dz * s, p.1, -dx * s + dz * c)
        }
        DIR_LEFT => {
            let px = b.x0;
            let dx = p.0 - px;
            let dz = p.2;
            (px + dx * c - dz * s, p.1, dx * s + dz * c)
        }
        DIR_DOWN => {
            let py = b.y1;
            let dy = p.1 - py;
            let dz = p.2;
            (p.0, py + dy * c + dz * s, -dy * s + dz * c)
        }
        _ => {
            let py = b.y0;
            let dy = p.1 - py;
            let dz = p.2;
            (p.0, py + dy * c - dz * s, dy * s + dz * c)
        }
    }
}

fn rotate_normal_roll(dir: u32, angle: f32, n: (f32, f32, f32)) -> (f32, f32, f32) {
    let (c, s) = (angle.cos(), angle.sin());
    match dir {
        DIR_RIGHT => (n.0 * c + n.2 * s, n.1, -n.0 * s + n.2 * c),
        DIR_LEFT => (n.0 * c - n.2 * s, n.1, n.0 * s + n.2 * c),
        DIR_DOWN => (n.0, n.1 * c + n.2 * s, -n.1 * s + n.2 * c),
        _ => (n.0, n.1 * c - n.2 * s, n.1 * s + n.2 * c),
    }
}

impl Bloxorz {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Undo, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn setup_stage(&mut self, lvl: i32, reset_moves_and_undo: bool) {
        let lvl = lvl.clamp(0, NUM_STAGES as i32 - 1);
        let st = stage_def(lvl);
        self.s.level = lvl;
        self.s.mode = MODE_STANDING;
        self.s.x0 = st.start.0;
        self.s.y0 = st.start.1;
        self.s.x1 = st.start.0;
        self.s.y1 = st.start.1;
        self.s.split_active = 0;
        self.s.bridge_mask = initial_bridge_mask(lvl);
        self.s.cursor_x = st.start.0;
        self.s.cursor_y = st.start.1;
        self.s.anim_kind = ANIM_IDLE;
        self.s.anim_dir = DIR_RIGHT;
        self.s.anim_ms = 0;
        self.s.anim_dur = 0;
        self.s.prev_mode = MODE_STANDING;
        self.s.prev_x0 = st.start.0;
        self.s.prev_y0 = st.start.1;
        self.s.prev_x1 = st.start.0;
        self.s.prev_y1 = st.start.1;
        self.s.prev_active = 0;
        self.s.fall_drift_x = 0.0;
        self.s.fall_drift_y = 0.0;
        self.s.fall_from_fragile = 0;
        self.s.fall_fx = -1;
        self.s.fall_fy = -1;
        self.s.repeat = KeyRepeat(0);
        if reset_moves_and_undo {
            self.s.stage_moves = 0;
            self.s.stage_falls = 0;
            self.s.undo_head = 0;
            self.s.undo_len = 0;
        }
    }

    fn push_undo(&mut self) {
        let idx = (self.s.undo_head as usize) % MAX_UNDO;
        self.s.undo[idx] = UndoSnap {
            mode: self.s.mode,
            x0: self.s.x0,
            y0: self.s.y0,
            x1: self.s.x1,
            y1: self.s.y1,
            split_active: self.s.split_active,
            bridge_mask: self.s.bridge_mask,
            total_moves: self.s.total_moves,
            stage_moves: self.s.stage_moves,
        };
        self.s.undo_head = ((idx + 1) % MAX_UNDO) as u32;
        if (self.s.undo_len as usize) < MAX_UNDO {
            self.s.undo_len += 1;
        }
    }

    fn undo(&mut self) -> bool {
        if self.s.over != 0 || self.s.undo_len == 0 {
            return false;
        }
        let idx = ((self.s.undo_head as usize) + MAX_UNDO - 1) % MAX_UNDO;
        let snap = self.s.undo[idx];
        self.s.undo_head = idx as u32;
        self.s.undo_len -= 1;
        self.s.mode = snap.mode;
        self.s.x0 = snap.x0;
        self.s.y0 = snap.y0;
        self.s.x1 = snap.x1;
        self.s.y1 = snap.y1;
        self.s.split_active = snap.split_active;
        self.s.bridge_mask = snap.bridge_mask;
        self.s.total_moves = snap.total_moves;
        self.s.stage_moves = snap.stage_moves;
        self.s.anim_kind = ANIM_IDLE;
        self.s.anim_ms = 0;
        self.s.anim_dur = 0;
        self.s.fall_from_fragile = 0;
        self.s.fall_fx = -1;
        self.s.fall_fy = -1;
        self.s.repeat = KeyRepeat(0);
        let (cx, cy) = self.active_cell();
        self.s.cursor_x = cx.clamp(0, COLS as i32 - 1);
        self.s.cursor_y = cy.clamp(0, ROWS as i32 - 1);
        true
    }

    fn toggle_split(&mut self) -> bool {
        if self.s.over != 0 || self.s.mode != MODE_SPLIT || self.is_blocking_anim() {
            return false;
        }
        self.s.split_active ^= 1;
        if self.s.anim_kind == ANIM_ROLL {
            self.s.anim_kind = ANIM_IDLE;
            self.s.anim_ms = 0;
            self.s.anim_dur = 0;
        }
        let (cx, cy) = self.active_cell();
        self.s.cursor_x = cx.clamp(0, COLS as i32 - 1);
        self.s.cursor_y = cy.clamp(0, ROWS as i32 - 1);
        let (px, py) = tile_center(cx, cy);
        self.fx.emit(px, py - 12.0, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, C_CYAN, 0.8, 220, true);
        true
    }

    fn is_blocking_anim(&self) -> bool {
        self.s.anim_kind == ANIM_FALL || self.s.anim_kind == ANIM_WIN_DROP
    }

    fn active_cell(&self) -> (i32, i32) {
        if self.s.mode == MODE_SPLIT && self.s.split_active != 0 {
            (self.s.x1, self.s.y1)
        } else {
            (self.s.x0, self.s.y0)
        }
    }

    fn active_center_grid(&self) -> (f32, f32) {
        match self.s.mode {
            MODE_STANDING => (self.s.x0 as f32 + 0.5, self.s.y0 as f32 + 0.5),
            MODE_LYING_EW => (self.s.x0 as f32 + 1.0, self.s.y0 as f32 + 0.5),
            MODE_LYING_NS => (self.s.x0 as f32 + 0.5, self.s.y0 as f32 + 1.0),
            _ => {
                let (cx, cy) = self.active_cell();
                (cx as f32 + 0.5, cy as f32 + 0.5)
            }
        }
    }

    fn restart_action(&mut self) -> u32 {
        let start_lvl = self.s.opt[0].clamp(0, NUM_STAGES as i32 - 1);
        if self.s.over != 0 || self.s.level == start_lvl {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
        } else {
            self.push_undo();
            let lvl = self.s.level;
            self.setup_stage(lvl, false);
            self.s.stage_moves = 0;
            self.s.stage_falls = 0;
            self.fx.reset();
            self.popups.reset();
            self.shake.reset();
        }
        wg::EV_BLIP
    }

    fn trigger_fall(&mut self, tip_dir: u32, from_fragile: bool, fx_x: i32, fx_y: i32) {
        self.s.anim_kind = ANIM_FALL;
        self.s.anim_dir = tip_dir;
        self.s.anim_ms = 0;
        self.s.anim_dur = ANIM_FALL_MS;
        self.s.fall_from_fragile = from_fragile as u32;
        self.s.fall_fx = fx_x;
        self.s.fall_fy = fx_y;
        let (dx, dy) = if from_fragile { (0, 0) } else { dir_delta(tip_dir) };
        self.s.fall_drift_x = dx as f32 * 0.45;
        self.s.fall_drift_y = dy as f32 * 0.45;
        self.s.repeat = KeyRepeat(0);

        let (px, py) = tile_center(fx_x.clamp(0, 14), fx_y.clamp(0, 9));
        if from_fragile {
            self.fx.burst(&mut self.s.rng, px, py, 16, 110.0, 4.2, 480, C_ORANGE, 220.0);
            self.shake.trigger(4.5, 220);
            self.popups.push("SHATTER!", px, py - 24.0, 11.0, C_FRAG_INNER, 650);
        } else {
            self.fx.burst(&mut self.s.rng, px, py, 10, 75.0, 3.0, 380, C_NEBULA, 160.0);
            self.shake.trigger(3.0, 180);
            self.popups.push("FALL!", px, py - 22.0, 11.0, C_ORANGE, 600);
        }
    }

    fn apply_move(&mut self, dir: u32, said: Option<&mut String>) -> u32 {
        if self.s.over != 0 || self.is_blocking_anim() {
            return 0;
        }
        self.push_undo();
        self.s.prev_mode = self.s.mode;
        self.s.prev_x0 = self.s.x0;
        self.s.prev_y0 = self.s.y0;
        self.s.prev_x1 = self.s.x1;
        self.s.prev_y1 = self.s.y1;
        self.s.prev_active = self.s.split_active;

        self.s.total_moves = self.s.total_moves.saturating_add(1);
        self.s.stage_moves = self.s.stage_moves.saturating_add(1);

        let lvl = self.s.level;
        let mut ev = wg::EV_BLIP;

        if self.s.mode != MODE_SPLIT {
            let (dx, dy) = dir_delta(dir);
            let (nmode, nx, ny) = match self.s.mode {
                MODE_STANDING => match dir {
                    DIR_LEFT => (MODE_LYING_EW, self.s.x0 - 2, self.s.y0),
                    DIR_RIGHT => (MODE_LYING_EW, self.s.x0 + 1, self.s.y0),
                    DIR_UP => (MODE_LYING_NS, self.s.x0, self.s.y0 - 2),
                    _ => (MODE_LYING_NS, self.s.x0, self.s.y0 + 1),
                },
                MODE_LYING_EW => match dir {
                    DIR_LEFT => (MODE_STANDING, self.s.x0 - 1, self.s.y0),
                    DIR_RIGHT => (MODE_STANDING, self.s.x0 + 2, self.s.y0),
                    _ => (MODE_LYING_EW, self.s.x0, self.s.y0 + dy),
                },
                _ => match dir {
                    DIR_UP => (MODE_STANDING, self.s.x0, self.s.y0 - 1),
                    DIR_DOWN => (MODE_STANDING, self.s.x0, self.s.y0 + 2),
                    _ => (MODE_LYING_NS, self.s.x0 + dx, self.s.y0),
                },
            };

            self.s.mode = nmode;
            self.s.x0 = nx;
            self.s.y0 = ny;
            self.s.cursor_x = nx.clamp(0, COLS as i32 - 1);
            self.s.cursor_y = ny.clamp(0, ROWS as i32 - 1);

            if nmode == MODE_STANDING {
                if !is_solid(lvl, self.s.bridge_mask, nx, ny) {
                    self.trigger_fall(dir, false, nx, ny);
                    if let Some(s) = said {
                        s.push_str("Fell into void");
                    }
                    return wg::EV_LOSE;
                }
                let ch = tile_char(lvl, nx, ny);
                if ch == b'f' {
                    self.trigger_fall(dir, true, nx, ny);
                    if let Some(s) = said {
                        s.push_str("Orange fragile tile broke");
                    }
                    return wg::EV_LOSE;
                }
                if ch == b'e' {
                    self.s.anim_kind = ANIM_WIN_DROP;
                    self.s.anim_dir = dir;
                    self.s.anim_ms = 0;
                    self.s.anim_dur = ANIM_WIN_DROP_MS;
                    self.s.repeat = KeyRepeat(0);
                    let (px, py) = tile_center(nx, ny);
                    self.fx.burst(&mut self.s.rng, px, py - 8.0, 22, 130.0, 4.0, 560, C_GOAL_GLOW, 40.0);
                    self.fx.burst(&mut self.s.rng, px, py - 8.0, 12, 100.0, 3.2, 460, C_GOLD, 20.0);
                    let label = if lvl as usize + 1 == NUM_STAGES { "ALL CLEAR!" } else { "STAGE CLEAR!" };
                    self.popups.push(label, px, py - 32.0, 12.5, C_GOLD, 820);
                    if let Some(s) = said {
                        s.push_str("Dropped into goal hole");
                    }
                    return wg::EV_HIT;
                }
                if ch == b'v' {
                    if let Some(sp) = stage_def(lvl).splits.iter().find(|sp| sp.vx as i32 == nx && sp.vy as i32 == ny) {
                        self.s.mode = MODE_SPLIT;
                        self.s.x0 = sp.x0 as i32;
                        self.s.y0 = sp.y0 as i32;
                        self.s.x1 = sp.x1 as i32;
                        self.s.y1 = sp.y1 as i32;
                        self.s.split_active = 0;
                        self.s.cursor_x = self.s.x0;
                        self.s.cursor_y = self.s.y0;
                        self.s.anim_kind = ANIM_SPLIT;
                        self.s.anim_dir = dir;
                        self.s.anim_ms = 0;
                        self.s.anim_dur = ANIM_SPLIT_MS;
                        let (px, py) = tile_center(nx, ny);
                        let (p0x, p0y) = tile_center(self.s.x0, self.s.y0);
                        let (p1x, p1y) = tile_center(self.s.x1, self.s.y1);
                        self.fx.emit(px, py - 8.0, 0.0, 0.0, 0.0, 0.0, 4.0, 28.0, C_SPLIT_A, 0.9, 260, true);
                        self.fx.burst(&mut self.s.rng, p0x, p0y - 8.0, 10, 80.0, 3.0, 340, C_SPLIT_A, 0.0);
                        self.fx.burst(&mut self.s.rng, p1x, p1y - 8.0, 10, 80.0, 3.0, 340, C_SPLIT_B, 0.0);
                        self.popups.push("SPLIT!", px, py - 24.0, 11.0, C_SPLIT_A, 600);
                        if let Some(s) = said {
                            s.push_str("Split into two half-blocks");
                        }
                        return wg::EV_HIT;
                    }
                }
                if ch == b's' || ch == b'h' {
                    let mut mask = self.s.bridge_mask;
                    if apply_switch(lvl, &mut mask, nx, ny) {
                        self.s.bridge_mask = mask;
                        ev |= wg::EV_HIT;
                        let (px, py) = tile_center(nx, ny);
                        let sw_col = if ch == b'h' { C_HARD_SW } else { C_SOFT_SW };
                        self.fx.emit(px, py - 2.0, 0.0, 0.0, 0.0, 0.0, 4.0, 24.0, sw_col, 0.9, 240, true);
                    }
                    if !is_solid(lvl, self.s.bridge_mask, nx, ny) {
                        self.trigger_fall(dir, false, nx, ny);
                        if let Some(s) = said {
                            s.push_str("Bridge closed beneath block");
                        }
                        return wg::EV_LOSE;
                    }
                }
            } else {
                let (ax, ay) = (nx, ny);
                let (bx, by) = if nmode == MODE_LYING_EW { (nx + 1, ny) } else { (nx, ny + 1) };
                let sa = is_solid(lvl, self.s.bridge_mask, ax, ay);
                let sb = is_solid(lvl, self.s.bridge_mask, bx, by);
                if !sa || !sb {
                    let tip_dir = if sa && !sb {
                        if nmode == MODE_LYING_EW {
                            DIR_RIGHT
                        } else {
                            DIR_DOWN
                        }
                    } else if !sa && sb {
                        if nmode == MODE_LYING_EW {
                            DIR_LEFT
                        } else {
                            DIR_UP
                        }
                    } else {
                        dir
                    };
                    let (fx_x, fx_y) = if !sa { (ax, ay) } else { (bx, by) };
                    self.trigger_fall(tip_dir, false, fx_x, fx_y);
                    if let Some(s) = said {
                        s.push_str("Slipped over edge");
                    }
                    return wg::EV_LOSE;
                }
                for &(cx, cy) in &[(ax, ay), (bx, by)] {
                    if tile_char(lvl, cx, cy) == b's' {
                        let mut mask = self.s.bridge_mask;
                        if apply_switch(lvl, &mut mask, cx, cy) {
                            self.s.bridge_mask = mask;
                            ev |= wg::EV_HIT;
                            let (px, py) = tile_center(cx, cy);
                            self.fx.emit(px, py - 2.0, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, C_SOFT_SW, 0.85, 220, true);
                        }
                    }
                }
                if !is_solid(lvl, self.s.bridge_mask, ax, ay) || !is_solid(lvl, self.s.bridge_mask, bx, by) {
                    let tip_dir = if !is_solid(lvl, self.s.bridge_mask, ax, ay) {
                        if nmode == MODE_LYING_EW {
                            DIR_LEFT
                        } else {
                            DIR_UP
                        }
                    } else if nmode == MODE_LYING_EW {
                        DIR_RIGHT
                    } else {
                        DIR_DOWN
                    };
                    self.trigger_fall(tip_dir, false, ax, ay);
                    if let Some(s) = said {
                        s.push_str("Bridge closed beneath block");
                    }
                    return wg::EV_LOSE;
                }
            }

            self.s.anim_kind = ANIM_ROLL;
            self.s.anim_dir = dir;
            self.s.anim_ms = 0;
            self.s.anim_dur = ANIM_ROLL_MS;
            if let Some(s) = said {
                let pose = match self.s.mode {
                    MODE_STANDING => "standing",
                    MODE_LYING_EW => "lying east-west",
                    _ => "lying north-south",
                };
                s.push_str(&format!("Rolled, now {pose} at ({}, {})", self.s.x0, self.s.y0));
            }
            ev
        } else {
            // Split mode: slide active 1x1x1 cube
            let (dx, dy) = dir_delta(dir);
            let (cx, cy) = self.active_cell();
            let (ox, oy) = if self.s.split_active == 0 { (self.s.x1, self.s.y1) } else { (self.s.x0, self.s.y0) };
            let (nx, ny) = (cx + dx, cy + dy);

            if self.s.split_active == 0 {
                self.s.x0 = nx;
                self.s.y0 = ny;
            } else {
                self.s.x1 = nx;
                self.s.y1 = ny;
            }
            self.s.cursor_x = nx.clamp(0, COLS as i32 - 1);
            self.s.cursor_y = ny.clamp(0, ROWS as i32 - 1);

            if !is_solid(lvl, self.s.bridge_mask, nx, ny) {
                self.trigger_fall(dir, false, nx, ny);
                if let Some(s) = said {
                    s.push_str("Half-block fell into void");
                }
                return wg::EV_LOSE;
            }
            if tile_char(lvl, nx, ny) == b's' {
                let mut mask = self.s.bridge_mask;
                if apply_switch(lvl, &mut mask, nx, ny) {
                    self.s.bridge_mask = mask;
                    ev |= wg::EV_HIT;
                    let (px, py) = tile_center(nx, ny);
                    self.fx.emit(px, py - 2.0, 0.0, 0.0, 0.0, 0.0, 4.0, 22.0, C_SOFT_SW, 0.85, 220, true);
                }
                if !is_solid(lvl, self.s.bridge_mask, nx, ny) || !is_solid(lvl, self.s.bridge_mask, ox, oy) {
                    self.trigger_fall(dir, false, nx, ny);
                    if let Some(s) = said {
                        s.push_str("Bridge closed beneath half-block");
                    }
                    return wg::EV_LOSE;
                }
            }

            if (nx - ox).abs() + (ny - oy).abs() == 1 {
                // Rejoin adjacent split cubes back into 1x1x2 cuboid
                if ny == oy {
                    self.s.mode = MODE_LYING_EW;
                    self.s.x0 = nx.min(ox);
                    self.s.y0 = ny;
                } else {
                    self.s.mode = MODE_LYING_NS;
                    self.s.x0 = nx;
                    self.s.y0 = ny.min(oy);
                }
                self.s.cursor_x = self.s.x0;
                self.s.cursor_y = self.s.y0;
                self.s.anim_kind = ANIM_ROLL;
                self.s.anim_dir = dir;
                self.s.anim_ms = 0;
                self.s.anim_dur = ANIM_ROLL_MS;
                let (px, py) = tile_center(nx, ny);
                self.fx.burst(&mut self.s.rng, px, py - 10.0, 12, 85.0, 3.0, 360, C_GOLD, 0.0);
                self.popups.push("MERGED!", px, py - 26.0, 11.0, C_GOLD, 620);
                if let Some(s) = said {
                    s.push_str("Half-blocks merged back together");
                }
                return ev | wg::EV_HIT;
            }

            self.s.anim_kind = ANIM_ROLL;
            self.s.anim_dir = dir;
            self.s.anim_ms = 0;
            self.s.anim_dur = ANIM_ROLL_MS;
            if let Some(s) = said {
                s.push_str(&format!("Moved half-block to ({nx}, {ny})"));
            }
            ev
        }
    }

    fn complete_stage(&mut self) -> u32 {
        let lvl = self.s.level;
        let st = stage_def(lvl);
        let base = 1000 + (lvl as u32 + 1) * 150;
        let move_pen = self.s.stage_moves.saturating_sub(st.par) * 20;
        let fall_pen = self.s.stage_falls.saturating_mul(120);
        let level_score = base.saturating_sub(move_pen + fall_pen).max(200);

        self.s.last_cleared = lvl;
        self.s.last_level_score = level_score;
        self.s.score = self.s.score.saturating_add(level_score);
        self.s.best = self.s.best.max(self.s.score);

        if (lvl as usize) + 1 < NUM_STAGES {
            let next_lvl = lvl + 1;
            self.s.reached = self.s.reached.max(next_lvl);
            self.setup_stage(next_lvl, true);
            wg::EV_LEVEL
        } else {
            self.s.over = 1;
            self.s.won = 1;
            self.s.gameover_emitted = 1;
            self.s.anim_kind = ANIM_IDLE;
            self.s.anim_ms = 0;
            self.s.anim_dur = 0;
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        }
    }

    fn hit_inactive_cube(&self, px: f32, py: f32) -> bool {
        if self.s.mode != MODE_SPLIT {
            return false;
        }
        let (ix, iy) = if self.s.split_active == 0 { (self.s.x1, self.s.y1) } else { (self.s.x0, self.s.y0) };
        let (cx, cy) = tile_center(ix, iy);
        (px - cx).abs() <= 21.0 && (py - (cy - 11.0)).abs() <= 21.0
    }

    fn draw_tile(&self, s: &mut Screen, x: i32, y: i32, ch: u8, active_bridge: bool) {
        let p00 = iso(x as f32, y as f32, 0.0);
        let p10 = iso(x as f32 + 1.0, y as f32, 0.0);
        let p11 = iso(x as f32 + 1.0, y as f32 + 1.0, 0.0);
        let p01 = iso(x as f32, y as f32 + 1.0, 0.0);

        let b00 = iso(x as f32, y as f32, -TILE_DEPTH);
        let b11 = iso(x as f32 + 1.0, y as f32 + 1.0, -TILE_DEPTH);
        let b01 = iso(x as f32, y as f32 + 1.0, -TILE_DEPTH);

        if matches!(ch, b'l' | b'r' | b'k' | b'q') && !active_bridge {
            // Retracted bridge ghost outline + subtle hinge strip on open edge
            s.quad(p00, p10, p11, p01, C_NEBULA, 0.16);
            s.polyline(&[p00, p10, p11, p01], true, 0.55, C_CYAN, 0.28);
            if ch == b'l' || ch == b'k' {
                s.line(p00.0, p00.1, p01.0, p01.1, 1.3, C_BRIDGE_RIM, 0.5);
            } else {
                s.line(p10.0, p10.1, p11.0, p11.1, 1.3, C_BRIDGE_RIM, 0.5);
            }
            return;
        }

        let checker = ((x + y) & 1) == 0;
        let (top_c, rim_c, left_c, front_c) = match ch {
            b'f' => (C_FRAG_TOP, C_FRAG_INNER, C_FRAG_LEFT, C_FRAG_FRONT),
            b'l' | b'r' | b'k' | b'q' => (C_BRIDGE_TOP, C_BRIDGE_RIM, C_BRIDGE_LEFT, C_BRIDGE_FRONT),
            b'e' => (C_GOAL_RIM, C_STONE_RIM, C_STONE_LEFT, C_STONE_FRONT),
            _ => (if checker { C_STONE_A } else { C_STONE_B }, C_STONE_RIM, C_STONE_LEFT, C_STONE_FRONT),
        };

        // Soft drop shadow beneath floating tile
        let sh_off = 5.5;
        s.quad(
            (b00.0, b00.1 + sh_off),
            (b01.0, b01.1 + sh_off),
            (b11.0, b11.1 + sh_off),
            (p10.0, p10.1 + TILE_DEPTH * Z_SCALE + sh_off),
            C_BG_TOP,
            0.22,
        );

        // Left bevel (-X) & Front bevel (+Y)
        s.quad(p00, p01, b01, b00, left_c, 1.0);
        s.quad(p01, p11, b11, b01, front_c, 1.0);

        if ch == b'e' {
            // Goal hole: rim + dark recessed interior shaft
            s.quad(p00, p10, p11, p01, C_GOAL_VOID, 1.0);
            let m = 0.14;
            let q00 = iso(x as f32 + m, y as f32 + m, 0.0);
            let q10 = iso(x as f32 + 1.0 - m, y as f32 + m, 0.0);
            let q11 = iso(x as f32 + 1.0 - m, y as f32 + 1.0 - m, 0.0);
            let q01 = iso(x as f32 + m, y as f32 + 1.0 - m, 0.0);
            // Outer stone frame strips around hole
            s.quad(p00, p10, q10, q00, top_c, 1.0);
            s.quad(p10, p11, q11, q10, top_c, 1.0);
            s.quad(p11, p01, q01, q11, top_c, 1.0);
            s.quad(p01, p00, q00, q01, top_c, 1.0);
            // Inner shaft bevel depth
            let d00 = iso(x as f32 + m, y as f32 + m, -0.26);
            let d10 = iso(x as f32 + 1.0 - m, y as f32 + m, -0.26);
            let d01 = iso(x as f32 + m, y as f32 + 1.0 - m, -0.26);
            s.quad(q00, q10, d10, d00, C_STONE_FRONT, 0.85);
            s.quad(q00, d00, d01, q01, C_STONE_LEFT, 0.75);
            let glow = 0.45 + 0.35 * self.pulse_phase.sin().abs();
            s.polyline(&[q00, q10, q11, q01], true, 0.65, C_GOAL_GLOW, glow);
        } else {
            s.quad(p00, p10, p11, p01, top_c, 1.0);
            // Crisp top-left sunlit rim & bottom-right shadow seam
            s.line(p00.0, p00.1, p10.0, p10.1, 0.55, rim_c, 0.8);
            s.line(p00.0, p00.1, p01.0, p01.1, 0.55, rim_c, 0.75);
            s.line(p10.0, p10.1, p11.0, p11.1, 0.5, C_STONE_SHADE, 0.75);
            s.line(p01.0, p01.1, p11.0, p11.1, 0.5, C_STONE_SHADE, 0.8);
        }

        // Tile surface emblems
        let (cx, cy) = tile_center(x, y);
        match ch {
            b'f' => {
                // Fragile orange inner recessed frame + cross slats
                let i00 = iso(x as f32 + 0.16, y as f32 + 0.16, 0.0);
                let i10 = iso(x as f32 + 0.84, y as f32 + 0.16, 0.0);
                let i11 = iso(x as f32 + 0.84, y as f32 + 0.84, 0.0);
                let i01 = iso(x as f32 + 0.16, y as f32 + 0.84, 0.0);
                s.quad(i00, i10, i11, i01, C_FRAG_INNER, 0.75);
                s.line(i00.0, i00.1, i11.0, i11.1, 0.6, C_FRAG_LEFT, 0.65);
                s.line(i10.0, i10.1, i01.0, i01.1, 0.6, C_FRAG_LEFT, 0.65);
            }
            b's' => {
                // O Soft circle switch
                s.ellipse(cx, cy + 1.2, 8.2, 4.4, C_STONE_FRONT, 0.85);
                s.ellipse(cx, cy, 8.0, 4.2, C_SOFT_SW, 1.0);
                s.ellipse(cx, cy - 0.5, 5.2, 2.7, C_SOFT_HI, 0.85);
            }
            b'h' => {
                // X Heavy cross switch
                let a0 = iso(x as f32 + 0.22, y as f32 + 0.22, 0.02);
                let a1 = iso(x as f32 + 0.78, y as f32 + 0.78, 0.02);
                let b0 = iso(x as f32 + 0.78, y as f32 + 0.22, 0.02);
                let b1 = iso(x as f32 + 0.22, y as f32 + 0.78, 0.02);
                s.line(a0.0, a0.1 + 1.2, a1.0, a1.1 + 1.2, 2.1, C_STONE_FRONT, 0.8);
                s.line(b0.0, b0.1 + 1.2, b1.0, b1.1 + 1.2, 2.1, C_STONE_FRONT, 0.8);
                s.line(a0.0, a0.1, a1.0, a1.1, 1.85, C_HARD_SW, 1.0);
                s.line(b0.0, b0.1, b1.0, b1.1, 1.85, C_HARD_SW, 1.0);
                s.line(a0.0, a0.1, a1.0, a1.1, 0.75, C_HARD_HI, 0.9);
                s.line(b0.0, b0.1, b1.0, b1.1, 0.75, C_HARD_HI, 0.9);
            }
            b'v' => {
                // () Split teleporter gate
                s.ellipse(cx, cy, 9.2, 4.9, C_STONE_FRONT, 0.85);
                s.arc(cx - 2.0, cy, 5.4, PI * 0.65, PI * 1.35, 1.4, C_SPLIT_A, 0.95);
                s.arc(cx + 2.0, cy, 5.4, -PI * 0.35, PI * 0.35, 1.4, C_SPLIT_B, 0.95);
                s.disc(cx, cy, 2.2, C_WHITE, 0.85);
            }
            b'l' | b'r' | b'k' | b'q' => {
                // Bridge plate seam & rivets
                let m0 = iso(x as f32 + 0.22, y as f32 + 0.22, 0.01);
                let m1 = iso(x as f32 + 0.78, y as f32 + 0.22, 0.01);
                let m2 = iso(x as f32 + 0.78, y as f32 + 0.78, 0.01);
                let m3 = iso(x as f32 + 0.22, y as f32 + 0.78, 0.01);
                s.polyline(&[m0, m1, m2, m3], true, 0.5, C_BRIDGE_RIM, 0.65);
            }
            _ => {}
        }
    }

    fn draw_sky_backdrop(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
        s.rect_grad(bx0, by0 + 20.0, bx1 - bx0, (by1 - by0) * 0.55, 0.0, C_BG_MID, C_BG_BOT, 0.45);
        // Soft atmospheric nebula glow bands reminiscent of Flash Bloxorz backdrop
        s.disc_grad(130.0, 95.0, 145.0, C_NEBULA, C_BG_MID, 0.24, 0.0);
        s.disc_grad(410.0, 185.0, 175.0, C_NEBULA, C_BG_BOT, 0.22, 0.0);
        s.line(bx0, by1 * 0.42, bx1, by0 + 30.0, 26.0, C_NEBULA, 0.07);
        s.line(bx0, by1 * 0.72, bx1, by0 + 95.0, 18.0, C_CYAN, 0.04);
    }

    fn draw_foreground_tile_accents(&self, s: &mut Screen) {
        let lvl = self.s.level;
        let pulse = 0.45 + 0.35 * self.pulse_phase.sin().abs();
        for y in 0..ROWS as i32 {
            for x in 0..COLS as i32 {
                let ch = tile_char(lvl, x, y);
                if ch == b' ' {
                    continue;
                }
                let (cx, cy) = tile_center(x, y);
                match ch {
                    b's' => s.ellipse(cx, cy - 0.5, 4.4, 2.2, C_SOFT_HI, pulse),
                    b'h' => s.disc(cx, cy - 0.5, 2.2, C_HARD_HI, pulse * 0.8),
                    b'v' => {
                        let sp = 0.5 + 0.45 * (self.pulse_phase * 1.4).sin().abs();
                        s.disc(cx, cy, 2.4, C_WHITE, sp);
                    }
                    b'e' => {
                        let m = 0.14;
                        let q00 = iso(x as f32 + m, y as f32 + m, 0.0);
                        let q10 = iso(x as f32 + 1.0 - m, y as f32 + m, 0.0);
                        let q11 = iso(x as f32 + 1.0 - m, y as f32 + 1.0 - m, 0.0);
                        let q01 = iso(x as f32 + m, y as f32 + 1.0 - m, 0.0);
                        s.polyline(&[q00, q10, q11, q01], true, 0.65, C_GOAL_GLOW, pulse);
                    }
                    _ => {}
                }
                if self.hover_cell == Some((x, y)) || (self.s.cursor_x == x && self.s.cursor_y == y) {
                    let p00 = iso(x as f32, y as f32, 0.0);
                    let p10 = iso(x as f32 + 1.0, y as f32, 0.0);
                    let p11 = iso(x as f32 + 1.0, y as f32 + 1.0, 0.0);
                    let p01 = iso(x as f32, y as f32 + 1.0, 0.0);
                    let col = if self.s.cursor_x == x && self.s.cursor_y == y { C_CURSOR } else { C_WHITE };
                    s.polyline(&[p00, p10, p11, p01], true, 0.75, col, 0.55);
                }
            }
        }
    }

    fn draw_goal_front_lip(&self, s: &mut Screen, x: i32, y: i32) {
        // Masks the bottom portion of the block while descending down the recessed goal shaft
        let m = 0.14;
        let q10 = iso(x as f32 + 1.0 - m, y as f32 + m, 0.0);
        let q11 = iso(x as f32 + 1.0 - m, y as f32 + 1.0 - m, 0.0);
        let q01 = iso(x as f32 + m, y as f32 + 1.0 - m, 0.0);
        let q00 = iso(x as f32 + m, y as f32 + m, 0.0);

        let p00 = iso(x as f32, y as f32, 0.0);
        let p10 = iso(x as f32 + 1.0, y as f32, 0.0);
        let p11 = iso(x as f32 + 1.0, y as f32 + 1.0, 0.0);
        let p01 = iso(x as f32, y as f32 + 1.0, 0.0);
        let b00 = iso(x as f32, y as f32, -TILE_DEPTH);
        let b11 = iso(x as f32 + 1.0, y as f32 + 1.0, -TILE_DEPTH);
        let b01 = iso(x as f32, y as f32 + 1.0, -TILE_DEPTH);

        s.quad(p11, p01, q01, q11, C_GOAL_RIM, 1.0);
        s.quad(p01, p00, q00, q01, C_GOAL_RIM, 1.0);
        s.quad(p10, p11, q11, q10, C_GOAL_RIM, 1.0);
        s.quad(p00, p01, b01, b00, C_STONE_LEFT, 1.0);
        s.quad(p01, p11, b11, b01, C_STONE_FRONT, 1.0);
    }

    fn draw_cuboid(
        &self,
        s: &mut Screen,
        bounds: BoxBounds,
        roll_pivot: Option<(BoxBounds, u32, f32)>,
        offset: (f32, f32, f32),
        scale: f32,
        tint_active: bool,
        alpha: f32,
    ) {
        let cx = 0.5 * (bounds.x0 + bounds.x1);
        let cy = 0.5 * (bounds.y0 + bounds.y1);
        let cz = 0.5 * (bounds.z0 + bounds.z1);

        let raw = [
            (bounds.x0, bounds.y0, bounds.z0), // 0: minx, miny, minz
            (bounds.x1, bounds.y0, bounds.z0), // 1: maxx, miny, minz
            (bounds.x1, bounds.y1, bounds.z0), // 2: maxx, maxy, minz
            (bounds.x0, bounds.y1, bounds.z0), // 3: minx, maxy, minz
            (bounds.x0, bounds.y0, bounds.z1), // 4: minx, miny, maxz
            (bounds.x1, bounds.y0, bounds.z1), // 5: maxx, miny, maxz
            (bounds.x1, bounds.y1, bounds.z1), // 6: maxx, maxy, maxz
            (bounds.x0, bounds.y1, bounds.z1), // 7: minx, maxy, maxz
        ];

        let mut pts = [(0.0f32, 0.0f32); 8];
        for (i, &p) in raw.iter().enumerate() {
            let sp = (cx + (p.0 - cx) * scale, cy + (p.1 - cy) * scale, cz + (p.2 - cz) * scale);
            let rp = if let Some((pb, dir, ang)) = roll_pivot { rotate_point_roll(pb, dir, ang, sp) } else { sp };
            pts[i] = iso(rp.0 + offset.0, rp.1 + offset.1, rp.2 + offset.2);
        }

        // Subtle shadow on floor under block when above ground
        if offset.2 >= -0.05 && scale > 0.25 {
            let s0 = pts[0];
            let s1 = pts[1];
            let s2 = pts[2];
            let s3 = pts[3];
            let min_z_drop = 2.5;
            s.quad(
                (s0.0 + 1.5, s0.1 + min_z_drop),
                (s1.0 + 1.5, s1.1 + min_z_drop),
                (s2.0 + 1.5, s2.1 + min_z_drop),
                (s3.0 + 1.5, s3.1 + min_z_drop),
                C_BG_TOP,
                0.28 * alpha,
            );
        }

        // 6 faces in outward-facing CCW order
        let faces: [([usize; 4], (f32, f32, f32)); 6] = [
            ([4, 5, 6, 7], (0.0, 0.0, 1.0)),  // +Z top
            ([3, 2, 1, 0], (0.0, 0.0, -1.0)), // -Z bottom
            ([0, 4, 7, 3], (-1.0, 0.0, 0.0)), // -X left
            ([1, 2, 6, 5], (1.0, 0.0, 0.0)),  // +X right
            ([3, 7, 6, 2], (0.0, 1.0, 0.0)),  // +Y front
            ([0, 1, 5, 4], (0.0, -1.0, 0.0)), // -Y back
        ];

        let base_hi = if tint_active { C_BLOCK_HI } else { mix(C_WHITE, C_BLOCK_INACT, 0.25) };
        let base_mid = if tint_active { C_BLOCK_WARM } else { C_BLOCK_INACT };
        let base_dark = if tint_active { C_BLOCK_DARK } else { mix(C_BG_TOP, C_BLOCK_INACT, 0.5) };
        let light_dir = (-0.38f32, 0.34f32, 0.86f32);

        for (idx, n_local) in faces {
            let p0 = pts[idx[0]];
            let p1 = pts[idx[1]];
            let p2 = pts[idx[2]];
            let p3 = pts[idx[3]];
            let cross = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
            if cross <= 0.35 {
                continue;
            }
            let n = if let Some((_, dir, ang)) = roll_pivot { rotate_normal_roll(dir, ang, n_local) } else { n_local };
            let ndotl = (n.0 * light_dir.0 + n.1 * light_dir.1 + n.2 * light_dir.2).clamp(-1.0, 1.0);
            let shade = (ndotl * 0.5 + 0.5).clamp(0.0, 1.0);
            let col = if shade > 0.55 {
                mix(base_hi, base_mid, ((shade - 0.55) / 0.45).clamp(0.0, 1.0))
            } else {
                mix(base_mid, base_dark, (shade / 0.55).clamp(0.0, 1.0))
            };
            s.quad(p0, p1, p2, p3, col, alpha);
            let edge_c = if tint_active { mix(C_WHITE, base_hi, 0.28) } else { C_CYAN };
            s.polyline(&[p0, p1, p2, p3], true, 0.55, edge_c, 0.55 * alpha);
        }
    }

    fn draw_active_blocks(&self, s: &mut Screen) {
        if self.s.mode == MODE_SPLIT {
            let t = if self.s.anim_dur > 0 {
                (self.s.anim_ms as f32 / self.s.anim_dur as f32).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let (mut b0, mut r0, mut off0, mut sc0) = (
                BoxBounds {
                    x0: self.s.x0 as f32,
                    x1: (self.s.x0 + 1) as f32,
                    y0: self.s.y0 as f32,
                    y1: (self.s.y0 + 1) as f32,
                    z0: 0.0,
                    z1: 1.0,
                },
                None,
                (0.0f32, 0.0f32, 0.0f32),
                1.0f32,
            );
            let (mut b1, mut r1, mut off1, mut sc1) = (
                BoxBounds {
                    x0: self.s.x1 as f32,
                    x1: (self.s.x1 + 1) as f32,
                    y0: self.s.y1 as f32,
                    y1: (self.s.y1 + 1) as f32,
                    z0: 0.0,
                    z1: 1.0,
                },
                None,
                (0.0f32, 0.0f32, 0.0f32),
                1.0f32,
            );

            match self.s.anim_kind {
                ANIM_SPLIT => {
                    let e = tween::out_back(t);
                    off0.2 = (1.0 - e) * 1.4;
                    off1.2 = (1.0 - e) * 1.4;
                    sc0 = e.clamp(0.2, 1.0);
                    sc1 = e.clamp(0.2, 1.0);
                }
                ANIM_ROLL => {
                    let e = tween::out_quad(t);
                    let target_ang = match self.s.anim_dir {
                        DIR_RIGHT | DIR_DOWN => FRAC_PI_2,
                        _ => -FRAC_PI_2,
                    };
                    let pb = block_bounds(
                        self.s.prev_mode,
                        self.s.prev_x0,
                        self.s.prev_y0,
                        self.s.prev_x1,
                        self.s.prev_y1,
                        self.s.prev_active,
                    );
                    if self.s.prev_active == 0 {
                        b0 = pb;
                        r0 = Some((pb, self.s.anim_dir, target_ang * e));
                    } else {
                        b1 = pb;
                        r1 = Some((pb, self.s.anim_dir, target_ang * e));
                    }
                }
                ANIM_FALL => {
                    let pb = block_bounds(
                        self.s.prev_mode,
                        self.s.prev_x0,
                        self.s.prev_y0,
                        self.s.prev_x1,
                        self.s.prev_y1,
                        self.s.prev_active,
                    );
                    let sign = match self.s.anim_dir {
                        DIR_RIGHT | DIR_DOWN => 1.0,
                        _ => -1.0,
                    };
                    let (ang, dz) = if t < 0.35 {
                        (sign * FRAC_PI_2 * (t / 0.35), 0.0)
                    } else {
                        let ft = (t - 0.35) / 0.65;
                        (sign * (FRAC_PI_2 + 0.7 * ft), -4.2 * ft * ft)
                    };
                    if self.s.split_active == 0 {
                        b0 = pb;
                        r0 = Some((pb, self.s.anim_dir, ang));
                        off0 = (self.s.fall_drift_x * t, self.s.fall_drift_y * t, dz);
                    } else {
                        b1 = pb;
                        r1 = Some((pb, self.s.anim_dir, ang));
                        off1 = (self.s.fall_drift_x * t, self.s.fall_drift_y * t, dz);
                    }
                }
                _ => {}
            }

            // Painter's order between the two split cubes: draw back cube first
            let d0 = (self.s.y0 - self.s.x0) * 10;
            let d1 = (self.s.y1 - self.s.x1) * 10;
            if d0 <= d1 {
                self.draw_cuboid(s, b0, r0, off0, sc0, self.s.split_active == 0, 1.0);
                self.draw_cuboid(s, b1, r1, off1, sc1, self.s.split_active == 1, 1.0);
            } else {
                self.draw_cuboid(s, b1, r1, off1, sc1, self.s.split_active == 1, 1.0);
                self.draw_cuboid(s, b0, r0, off0, sc0, self.s.split_active == 0, 1.0);
            }
            // Active cube floating marker diamond
            let (ax, ay) = self.active_cell();
            let (px, py) = tile_center(ax, ay);
            let bob = (self.pulse_phase * 2.0).sin() * 2.0;
            s.tri((px, py - 35.0 + bob), (px - 4.0, py - 41.0 + bob), (px + 4.0, py - 41.0 + bob), C_CYAN, 0.95);
            return;
        }

        let t =
            if self.s.anim_dur > 0 { (self.s.anim_ms as f32 / self.s.anim_dur as f32).clamp(0.0, 1.0) } else { 1.0 };
        let cur_b = block_bounds(self.s.mode, self.s.x0, self.s.y0, self.s.x1, self.s.y1, 0);
        match self.s.anim_kind {
            ANIM_ROLL if self.s.prev_mode != MODE_SPLIT => {
                let pb = block_bounds(self.s.prev_mode, self.s.prev_x0, self.s.prev_y0, 0, 0, 0);
                let e = tween::out_quad(t);
                let sign = match self.s.anim_dir {
                    DIR_RIGHT | DIR_DOWN => 1.0,
                    _ => -1.0,
                };
                self.draw_cuboid(
                    s,
                    pb,
                    Some((pb, self.s.anim_dir, sign * FRAC_PI_2 * e)),
                    (0.0, 0.0, 0.0),
                    1.0,
                    true,
                    1.0,
                );
            }
            ANIM_FALL => {
                if self.s.fall_from_fragile != 0 {
                    let drop = if t < 0.25 {
                        let e = tween::out_quad(t / 0.25);
                        let pb = block_bounds(self.s.prev_mode, self.s.prev_x0, self.s.prev_y0, 0, 0, 0);
                        let sign = match self.s.anim_dir {
                            DIR_RIGHT | DIR_DOWN => 1.0,
                            _ => -1.0,
                        };
                        self.draw_cuboid(
                            s,
                            pb,
                            Some((pb, self.s.anim_dir, sign * FRAC_PI_2 * e)),
                            (0.0, 0.0, 0.0),
                            1.0,
                            true,
                            1.0,
                        );
                        return;
                    } else {
                        let ft = (t - 0.25) / 0.75;
                        -4.8 * ft * ft
                    };
                    let alpha = (1.0 - ((t - 0.55).max(0.0) / 0.45)).clamp(0.0, 1.0);
                    self.draw_cuboid(s, cur_b, None, (0.0, 0.0, drop), 1.0, true, alpha);
                } else {
                    let pb = block_bounds(self.s.prev_mode, self.s.prev_x0, self.s.prev_y0, 0, 0, 0);
                    let sign = match self.s.anim_dir {
                        DIR_RIGHT | DIR_DOWN => 1.0,
                        _ => -1.0,
                    };
                    let (ang, dz) = if t < 0.34 {
                        (sign * FRAC_PI_2 * (t / 0.34), 0.0)
                    } else {
                        let ft = (t - 0.34) / 0.66;
                        (sign * (FRAC_PI_2 + 0.85 * ft), -4.5 * ft * ft)
                    };
                    let alpha = (1.0 - ((t - 0.6).max(0.0) / 0.4)).clamp(0.0, 1.0);
                    self.draw_cuboid(
                        s,
                        pb,
                        Some((pb, self.s.anim_dir, ang)),
                        (self.s.fall_drift_x * t, self.s.fall_drift_y * t, dz),
                        1.0,
                        true,
                        alpha,
                    );
                }
            }
            ANIM_WIN_DROP => {
                if t < 0.28 {
                    let e = tween::out_quad(t / 0.28);
                    let pb = block_bounds(self.s.prev_mode, self.s.prev_x0, self.s.prev_y0, 0, 0, 0);
                    let sign = match self.s.anim_dir {
                        DIR_RIGHT | DIR_DOWN => 1.0,
                        _ => -1.0,
                    };
                    self.draw_cuboid(
                        s,
                        pb,
                        Some((pb, self.s.anim_dir, sign * FRAC_PI_2 * e)),
                        (0.0, 0.0, 0.0),
                        1.0,
                        true,
                        1.0,
                    );
                } else {
                    let dt = (t - 0.28) / 0.72;
                    let drop = -3.1 * tween::in_quad(dt);
                    let alpha = (1.0 - ((dt - 0.55).max(0.0) / 0.45)).clamp(0.0, 1.0);
                    self.draw_cuboid(s, cur_b, None, (0.0, 0.0, drop), 0.94, true, alpha);
                    self.draw_goal_front_lip(s, self.s.x0, self.s.y0);
                }
            }
            _ => {
                self.draw_cuboid(s, cur_b, None, (0.0, 0.0, 0.0), 1.0, true, 1.0);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let st = stage_def(self.s.level);

        // Top-left compact HUD bar
        s.rect(8.0, 6.0, 342.0, 24.0, 6.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 6.0, 342.0, 24.0, 6.0, 0.85, C_HUD_LINE, 0.85);

        let stg_str = format!("STAGE {}/{}", self.s.level + 1, NUM_STAGES);
        let mov_str = format!("MOVES {}", self.s.total_moves);
        let code_str = format!("CODE {}", st.passcode);
        s.text(&stg_str, 16.0, 18.0, 10.5, C_GOLD, 1.0);
        s.text(&mov_str, 104.0, 18.0, 10.5, C_WHITE, 1.0);
        s.text(&code_str, 192.0, 18.0, 9.5, C_CYAN, 0.92);

        let mode_lbl = match self.s.mode {
            MODE_STANDING => "UP",
            MODE_LYING_EW | MODE_LYING_NS => "FLAT",
            _ => {
                if self.s.split_active == 0 {
                    "SPLIT 1"
                } else {
                    "SPLIT 2"
                }
            }
        };
        let mode_col = if self.s.mode == MODE_SPLIT { C_SPLIT_A } else { C_BLOCK_HI };
        s.rect(286.0, 10.0, 56.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(286.0, 10.0, 56.0, 16.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_lbl, 314.0, 18.0, 8.8, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(
            s,
            self.hover_icon,
            |icon| match icon {
                Icon::Undo => self.s.undo_len > 0 && self.s.over == 0,
                Icon::Restart => true,
                _ => false,
            },
            HUD_RIGHT,
        );

        // Subtle footer hint or victory banner
        if self.s.won != 0 {
            s.rect(115.0, 266.0, 320.0, 26.0, 6.0, C_HUD_BG, 0.92);
            s.rect_outline(115.0, 266.0, 320.0, 26.0, 6.0, 1.0, C_GOLD, 0.95);
            let win_msg = format!("ALL 12 STAGES CLEARED! SCORE {}  PRESS R", self.s.score);
            s.text_c(&win_msg, STAGE_W * 0.5, 279.0, 9.8, C_GOLD, 1.0);
        } else if self.s.mode == MODE_SPLIT {
            s.text_c(
                "SPLIT MODE: PRESS B / SPACE OR CLICK OTHER CUBE TO SWITCH",
                STAGE_W * 0.5,
                289.0,
                8.4,
                C_CYAN,
                0.88,
            );
        }

        // Portrait framing when tall aspect ratio provides vertical margins
        if vy0 < -20.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_NEBULA, 0.45);
            s.text_c("BLOXORZ", STAGE_W * 0.5, -24.0, 16.0, C_WHITE, 0.95);
        }
        if vy1 > STAGE_H + 20.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_NEBULA, 0.45);
            s.rect(20.0, STAGE_H + 18.0, STAGE_W - 40.0, 62.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(20.0, STAGE_H + 18.0, STAGE_W - 40.0, 62.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            s.text_c("SWIPE OR TAP BESIDE BLOCK TO ROLL", STAGE_W * 0.5, STAGE_H + 38.0, 10.5, C_WHITE, 0.95);
            let info = format!("SCORE {}   TIME {}   PAR {}", self.s.score, wg::clock(self.s.elapsed_ms), st.par);
            s.text_c(&info, STAGE_W * 0.5, STAGE_H + 58.0, 9.5, C_GOLD, 0.95);
        }
    }
}

impl Game for Bloxorz {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_STAGES as i32];

    fn new() -> Self {
        let mut g = Bloxorz {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            pulse_phase: 0.0,
            hover_icon: None,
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
        let start_lvl = self.s.opt[0].clamp(0, NUM_STAGES as i32 - 1);
        let best = self.s.best;
        self.s = Save {
            version: SAVE_VERSION,
            opt: [start_lvl],
            rng: Rng::new(seed),
            best,
            level: start_lvl,
            reached: start_lvl,
            ..Save::default()
        };
        self.setup_stage(start_lvl, true);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.pulse_phase = 0.0;
        self.hover_icon = None;
        self.hover_cell = None;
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
        self.pulse_phase = (self.pulse_phase + dt_s * 3.2) % TAU;

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 {
                    wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
                } else {
                    wg::EV_GAMEOVER | wg::EV_LOSE
                };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let mut events = 0u32;

        // Progress active animation
        if self.s.anim_kind != ANIM_IDLE {
            self.s.anim_ms = (self.s.anim_ms + dt_ms).min(self.s.anim_dur);
            if self.s.anim_ms >= self.s.anim_dur {
                match self.s.anim_kind {
                    ANIM_FALL => {
                        self.s.stage_falls = self.s.stage_falls.saturating_add(1);
                        let lvl = self.s.level;
                        self.setup_stage(lvl, false);
                        return wg::EV_BLIP;
                    }
                    ANIM_WIN_DROP => {
                        return self.complete_stage();
                    }
                    _ => {
                        self.s.anim_kind = ANIM_IDLE;
                        self.s.anim_ms = 0;
                        self.s.anim_dur = 0;
                    }
                }
            } else if self.s.anim_kind == ANIM_FALL && (input.pressed & wg::A != 0) && self.s.anim_ms >= 150 {
                self.s.stage_falls = self.s.stage_falls.saturating_add(1);
                let lvl = self.s.level;
                self.setup_stage(lvl, false);
                return wg::EV_BLIP;
            }
        }

        if self.is_blocking_anim() {
            return events;
        }

        // B (or A/Space in split mode) switches active half-cube
        if (input.pressed & wg::B) != 0 || (self.s.mode == MODE_SPLIT && (input.pressed & wg::A) != 0) {
            if self.toggle_split() {
                events |= wg::EV_BLIP;
            }
        }

        let dirs = self.s.repeat.dirs(input);
        if dirs != 0 {
            let dir = if (dirs & wg::UP) != 0 {
                DIR_UP
            } else if (dirs & wg::RIGHT) != 0 {
                DIR_RIGHT
            } else if (dirs & wg::DOWN) != 0 {
                DIR_DOWN
            } else {
                DIR_LEFT
            };
            events |= self.apply_move(dir, None);
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_cell = if p.inside && self.hover_icon.is_none() {
            let (fx, fy) = unproject_floor(p.x, p.y);
            let gx = fx.floor() as i32;
            let gy = fy.floor() as i32;
            if (0..COLS as i32).contains(&gx)
                && (0..ROWS as i32).contains(&gy)
                && tile_char(self.s.level, gx, gy) != b' '
            {
                Some((gx, gy))
            } else {
                None
            }
        } else {
            None
        };

        if (p.pressed & wg::M_LEFT) != 0 {
            if let Some(icon) = self.hover_icon {
                return match icon {
                    Icon::Restart => self.restart_action(),
                    Icon::Undo => {
                        if self.undo() {
                            wg::EV_BLIP
                        } else {
                            0
                        }
                    }
                    _ => 0,
                };
            }
            if self.s.over == 0 && !self.is_blocking_anim() {
                self.s.drag_active = 1;
                self.s.drag_swiped = 0;
                self.s.drag_start_x = p.x;
                self.s.drag_start_y = p.y;
            }
        }

        if self.s.drag_active != 0 && self.s.drag_swiped == 0 && (p.held & wg::M_LEFT) != 0 && p.inside {
            let dx = p.x - self.s.drag_start_x;
            let dy = p.y - self.s.drag_start_y;
            if dx.hypot(dy) >= SWIPE_THRESHOLD {
                self.s.drag_swiped = 1;
                let dir = dir_from_vec(dx, dy);
                return self.apply_move(dir, None);
            }
        }

        if (p.released & wg::M_LEFT) != 0 || (p.held & wg::M_LEFT) == 0 {
            if self.s.drag_active != 0 && self.s.drag_swiped == 0 && self.s.over == 0 && !self.is_blocking_anim() {
                self.s.drag_active = 0;
                if self.hit_inactive_cube(p.x, p.y) && self.toggle_split() {
                    return wg::EV_BLIP;
                }
                let (fx, fy) = unproject_floor(p.x, p.y);
                let gx = fx.floor() as i32;
                let gy = fy.floor() as i32;
                if self.s.mode == MODE_SPLIT {
                    let (ix, iy) =
                        if self.s.split_active == 0 { (self.s.x1, self.s.y1) } else { (self.s.x0, self.s.y0) };
                    if gx == ix && gy == iy && self.toggle_split() {
                        return wg::EV_BLIP;
                    }
                }
                let (cx, cy) = self.active_center_grid();
                let dfx = fx - cx;
                let dfy = fy - cy;
                if dfx.hypot(dfy) >= 0.45 {
                    let dir = if dfx.abs() >= dfy.abs() {
                        if dfx > 0.0 {
                            DIR_RIGHT
                        } else {
                            DIR_LEFT
                        }
                    } else if dfy > 0.0 {
                        DIR_DOWN
                    } else {
                        DIR_UP
                    };
                    return self.apply_move(dir, None);
                }
            }
            self.s.drag_active = 0;
            self.s.drag_swiped = 0;
        }

        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart_action();
            return true;
        }
        if matches!(code, 8 | 127) || matches!(char::from_u32(code as u32), Some('u' | 'U')) {
            return self.undo();
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        let lvl = self.s.level;
        let is_falling = self.s.anim_kind == ANIM_FALL || self.shake.busy();

        if is_falling {
            let sky_key = ((lvl as u32) + 1) | 0x8000_0000;
            s.background(sky_key, |s| {
                self.draw_sky_backdrop(s);
            });
        } else {
            let board_key = (((lvl as u32) + 1) << 20) | (self.s.bridge_mask & 0xFFFF);
            s.background(board_key, |s| {
                self.draw_sky_backdrop(s);
                for y in 0..ROWS as i32 {
                    for x in (0..COLS as i32).rev() {
                        let ch = tile_char(lvl, x, y);
                        if ch != b' ' {
                            let active = is_solid(lvl, self.s.bridge_mask, x, y);
                            self.draw_tile(s, x, y, ch, active);
                        }
                    }
                }
            });
        }

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            if is_falling {
                let t = if self.s.anim_dur > 0 {
                    (self.s.anim_ms as f32 / self.s.anim_dur as f32).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                if self.s.anim_kind == ANIM_FALL && t > 0.35 {
                    let (bx, by) = if self.s.fall_from_fragile != 0 {
                        (self.s.x0, self.s.y0)
                    } else {
                        (self.s.prev_x0, self.s.prev_y0)
                    };
                    for y in 0..ROWS as i32 {
                        for x in (0..COLS as i32).rev() {
                            if y > by || x < bx {
                                continue;
                            }
                            if self.s.fall_from_fragile != 0 && x == self.s.fall_fx && y == self.s.fall_fy {
                                continue;
                            }
                            let ch = tile_char(lvl, x, y);
                            if ch != b' ' {
                                let active = is_solid(lvl, self.s.bridge_mask, x, y);
                                self.draw_tile(s, x, y, ch, active);
                            }
                        }
                    }
                    self.draw_active_blocks(s);
                    for y in 0..ROWS as i32 {
                        for x in (0..COLS as i32).rev() {
                            if !(y > by || x < bx) {
                                continue;
                            }
                            if self.s.fall_from_fragile != 0 && x == self.s.fall_fx && y == self.s.fall_fy {
                                continue;
                            }
                            let ch = tile_char(lvl, x, y);
                            if ch != b' ' {
                                let active = is_solid(lvl, self.s.bridge_mask, x, y);
                                self.draw_tile(s, x, y, ch, active);
                            }
                        }
                    }
                } else {
                    for y in 0..ROWS as i32 {
                        for x in (0..COLS as i32).rev() {
                            let ch = tile_char(lvl, x, y);
                            if ch != b' ' {
                                let active = is_solid(lvl, self.s.bridge_mask, x, y);
                                self.draw_tile(s, x, y, ch, active);
                            }
                        }
                    }
                    self.draw_active_blocks(s);
                }
            } else {
                self.draw_foreground_tile_accents(s);
                self.draw_active_blocks(s);
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.s.anim_kind != ANIM_IDLE || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Undo) => 1u8,
            Some(Icon::Restart) => 2u8,
            _ => 0u8,
        };
        let (hx, hy) = self.hover_cell.unwrap_or((-1, -1));
        h = hash(h, &[hov, hx as u8, hy as u8]);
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
        self.s.reached.clamp(0, NUM_STAGES as i32 - 1)
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared >= 0 && self.s.last_cleared < NUM_STAGES as i32 {
            Some((self.s.last_cleared, self.s.last_level_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.total_moves as i32,
            1 => self.s.level + 1,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..NUM_STAGES as i32).contains(&self.s.opt[0])
            || !(0..NUM_STAGES as i32).contains(&self.s.level)
            || !(self.s.level..NUM_STAGES as i32).contains(&self.s.reached)
            || !(-1..NUM_STAGES as i32).contains(&self.s.last_cleared)
        {
            return false;
        }
        if self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.elapsed_ms < 0
            || self.s.mode > MODE_SPLIT
            || self.s.split_active > 1
            || self.s.anim_kind > ANIM_SPLIT
            || self.s.anim_dir > DIR_LEFT
            || self.s.anim_ms < 0
            || self.s.anim_dur < 0
            || self.s.anim_dur > 5000
            || self.s.anim_ms > self.s.anim_dur
            || self.s.prev_mode > MODE_SPLIT
            || self.s.prev_active > 1
            || self.s.fall_from_fragile > 1
            || !(-1..COLS as i32).contains(&self.s.fall_fx)
            || !(-1..ROWS as i32).contains(&self.s.fall_fy)
            || !(0..COLS as i32).contains(&self.s.cursor_x)
            || !(0..ROWS as i32).contains(&self.s.cursor_y)
        {
            return false;
        }
        let bc = bridge_count(self.s.level);
        if bc < 32 && self.s.bridge_mask >= (1u32 << bc) {
            return false;
        }
        let (x_min, x_max, y_min, y_max) = if self.s.anim_kind == ANIM_FALL {
            (-3, COLS as i32 + 2, -3, ROWS as i32 + 2)
        } else {
            (0, COLS as i32 - 1, 0, ROWS as i32 - 1)
        };
        if !(x_min..=x_max).contains(&self.s.x0)
            || !(y_min..=y_max).contains(&self.s.y0)
            || !(x_min..=x_max).contains(&self.s.x1)
            || !(y_min..=y_max).contains(&self.s.y1)
            || !(-3..=COLS as i32 + 2).contains(&self.s.prev_x0)
            || !(-3..=ROWS as i32 + 2).contains(&self.s.prev_y0)
            || !(-3..=COLS as i32 + 2).contains(&self.s.prev_x1)
            || !(-3..=ROWS as i32 + 2).contains(&self.s.prev_y1)
        {
            return false;
        }
        let floats = [self.s.fall_drift_x, self.s.fall_drift_y, self.s.drag_start_x, self.s.drag_start_y];
        if floats.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.undo_head >= MAX_UNDO as u32 || self.s.undo_len > MAX_UNDO as u32 {
            return false;
        }
        for i in 0..self.s.undo_len as usize {
            let idx = (self.s.undo_head as usize + MAX_UNDO - 1 - i) % MAX_UNDO;
            let u = self.s.undo[idx];
            if u.mode > MODE_SPLIT
                || u.split_active > 1
                || !(0..COLS as i32).contains(&u.x0)
                || !(0..ROWS as i32).contains(&u.y0)
                || !(0..COLS as i32).contains(&u.x1)
                || !(0..ROWS as i32).contains(&u.y1)
                || (bc < 32 && u.bridge_mask >= (1u32 << bc))
            {
                return false;
            }
        }
        self.s.drag_active = 0;
        self.s.drag_swiped = 0;
        self.s.repeat = KeyRepeat(0);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_cell = None;
        true
    }
}

impl Board for Bloxorz {
    const ARROWS: bool = true;

    fn grid(&self) -> Option<(i32, i32)> {
        Some((COLS as i32, ROWS as i32))
    }

    fn cursor(&self) -> (i32, i32) {
        (self.s.cursor_x.clamp(0, COLS as i32 - 1), self.s.cursor_y.clamp(0, ROWS as i32 - 1))
    }

    fn focus(&mut self, x: i32, y: i32) {
        self.s.cursor_x = x.clamp(0, COLS as i32 - 1);
        self.s.cursor_y = y.clamp(0, ROWS as i32 - 1);
    }

    fn rect(&self) -> (f32, f32, f32) {
        (8.5, 62.0, 29.5)
    }

    fn cell_box(&self, x: i32, y: i32) -> Option<(f32, f32, f32, f32)> {
        if !(0..COLS as i32).contains(&x) || !(0..ROWS as i32).contains(&y) {
            return None;
        }
        let (cx, cy) = tile_center(x, y);
        let hw = 0.5 * (UX.abs() + VX.abs());
        let hh = 0.5 * (UY.abs() + VY.abs());
        Some((cx - hw, cy - hh, hw * 2.0, hh * 2.0))
    }

    fn cell(&self, x: i32, y: i32, out: &mut String) {
        if !(0..COLS as i32).contains(&x) || !(0..ROWS as i32).contains(&y) {
            out.push_str("void");
            return;
        }
        let ch = tile_char(self.s.level, x, y);
        let open = is_solid(self.s.level, self.s.bridge_mask, x, y);
        match ch {
            b' ' => out.push_str("empty void"),
            b'b' => out.push_str("stone tile"),
            b'f' => out.push_str("orange fragile tile"),
            b's' => out.push_str("O soft switch"),
            b'h' => out.push_str("X heavy switch"),
            b'v' => out.push_str("split teleport gate"),
            b'e' => out.push_str("goal hole"),
            b'l' | b'r' | b'k' | b'q' => {
                if open {
                    out.push_str("open bridge");
                } else {
                    out.push_str("closed bridge gap");
                }
            }
            _ => out.push_str("stone tile"),
        }

        if self.s.anim_kind != ANIM_FALL {
            match self.s.mode {
                MODE_STANDING if x == self.s.x0 && y == self.s.y0 => out.push_str(", block standing"),
                MODE_LYING_EW if (x == self.s.x0 || x == self.s.x0 + 1) && y == self.s.y0 => {
                    out.push_str(", block lying east-west")
                }
                MODE_LYING_NS if x == self.s.x0 && (y == self.s.y0 || y == self.s.y0 + 1) => {
                    out.push_str(", block lying north-south")
                }
                MODE_SPLIT => {
                    if x == self.s.x0 && y == self.s.y0 {
                        out.push_str(if self.s.split_active == 0 {
                            ", active half-block"
                        } else {
                            ", inactive half-block"
                        });
                    } else if x == self.s.x1 && y == self.s.y1 {
                        out.push_str(if self.s.split_active == 1 {
                            ", active half-block"
                        } else {
                            ", inactive half-block"
                        });
                    }
                }
                _ => {}
            }
        }
    }

    fn way(&self, dir: i32) -> &'static str {
        match dir {
            0 => "Roll up",
            1 => "Roll right",
            2 => "Roll down",
            _ => "Roll left",
        }
    }

    fn status(&self, out: &mut String) {
        if self.s.won != 0 {
            out.push_str(&format!(
                "Stage {} of {} cleared! {} moves, Won!",
                NUM_STAGES, NUM_STAGES, self.s.total_moves
            ));
            return;
        }
        let pose = match self.s.mode {
            MODE_STANDING => format!("standing at ({}, {})", self.s.x0, self.s.y0),
            MODE_LYING_EW => format!("lying east-west at ({}-{}, {})", self.s.x0, self.s.x0 + 1, self.s.y0),
            MODE_LYING_NS => format!("lying north-south at ({}, {}-{})", self.s.x0, self.s.y0, self.s.y0 + 1),
            _ => {
                let (ax, ay) = self.active_cell();
                format!("split mode, active half-block at ({ax}, {ay})")
            }
        };
        out.push_str(&format!(
            "Stage {} of {}, {} moves, block {}",
            self.s.level + 1,
            NUM_STAGES,
            self.s.total_moves,
            pose
        ));
    }

    fn keys(&self) -> &'static str {
        "Arrows roll block, B switches split half-block, U or Backspace undoes, R restarts, Shift+Arrows move focus."
    }

    fn act(&mut self, x: i32, y: i32, a: i32, said: &mut String) -> u32 {
        self.focus(x, y);
        if self.s.over != 0 {
            self.status(said);
            return 0;
        }
        if a == 1 {
            if self.s.mode == MODE_SPLIT && self.toggle_split() {
                let (ax, ay) = self.active_cell();
                said.push_str(&format!("Switched to half-block at ({ax}, {ay})"));
                return wg::EV_BLIP;
            }
            self.cell(x, y, said);
            return 0;
        }

        if self.s.mode == MODE_SPLIT {
            let (ix, iy) = if self.s.split_active == 0 { (self.s.x1, self.s.y1) } else { (self.s.x0, self.s.y0) };
            if x == ix && y == iy && self.toggle_split() {
                said.push_str(&format!("Switched to half-block at ({x}, {y})"));
                return wg::EV_BLIP;
            }
        }

        let (cx, cy) = self.active_center_grid();
        let dx = (x as f32 + 0.5) - cx;
        let dy = (y as f32 + 0.5) - cy;
        if dx.hypot(dy) < 0.45 {
            if self.s.mode == MODE_SPLIT && self.toggle_split() {
                said.push_str("Switched active half-block");
                return wg::EV_BLIP;
            }
            self.status(said);
            return 0;
        }
        let dir = if dx.abs() >= dy.abs() {
            if dx > 0.0 {
                DIR_RIGHT
            } else {
                DIR_LEFT
            }
        } else if dy > 0.0 {
            DIR_DOWN
        } else {
            DIR_UP
        };
        self.apply_move(dir, Some(said))
    }
}

wg::game!(Bloxorz);
wg::board!(Bloxorz);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn press_dir(btn: u32) {
        wg_frame(btn as i32, 16);
        wg_frame(0, 16);
    }

    fn play_path(path: &str) -> i32 {
        let mut last_ev = 0i32;
        let chars: Vec<char> = path.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            if ch == '0' || ch == '1' {
                let want = if ch == '0' { 0 } else { 1 };
                if WG_GAME.get().game.s.split_active != want {
                    wg_frame(wg::B as i32, 16);
                    wg_frame(0, 16);
                }
                i += 1;
                continue;
            }
            let btn = match ch {
                'U' => wg::UP,
                'R' => wg::RIGHT,
                'D' => wg::DOWN,
                'L' => wg::LEFT,
                _ => panic!("bad step {ch}"),
            };
            let ev = wg_frame(btn as i32, 16);
            if ev != 0 {
                last_ev = ev;
            }
            let ev0 = wg_frame(0, 16);
            if ev0 != 0 {
                last_ev = ev0;
            }
            i += 1;
        }
        // Let goal drop / win animation settle
        for _ in 0..45 {
            let ev = wg_frame(0, 16);
            if ev != 0 {
                last_ev |= ev;
            }
        }
        last_ev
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

    #[test]
    fn init_and_12_level_picker() {
        let _g = lock_wg();
        for stage in 0..12 {
            assert_eq!(wg_option(0, stage), stage);
            wg_init(10 + stage as u32);
            wg_resize(800, 600);
            wg_frame(0, 16);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_reached(), stage);
            assert_eq!(wg_stat(0), 0);
            assert_eq!(wg_stat(1), stage + 1);
            assert!(wg_stat(2) >= 0);
            assert_eq!(wg_stat(3), -1);
            assert_eq!(wg_cleared(), -1);
        }
    }

    #[test]
    fn cuboid_rolling_switches_fragile_and_undo() {
        let _g = lock_wg();
        // Stage 2 (`levelpq`): O switch at (2,3) toggles (4,5),(5,5); X switch at (8,2) toggles (10,5),(11,5)
        wg_option(0, 1);
        wg_init(7);
        wg_resize(400, 300);
        assert_eq!(WG_GAME.get().game.s.mode, MODE_STANDING);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (1, 5));

        // Roll UP from (1,5) -> lying north-south at (1,3)-(1,4)
        press_dir(wg::UP);
        assert_eq!(WG_GAME.get().game.s.mode, MODE_LYING_NS);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (1, 3));
        // Roll RIGHT onto (2,3)-(2,4) -> triggers O soft switch at (2,3)!
        press_dir(wg::RIGHT);
        assert_eq!(WG_GAME.get().game.s.bridge_mask & 0b0011, 0b0011);

        // Undo steps back 1 move and closes bridge
        assert!(WG_GAME.get().game.undo());
        assert_eq!(WG_GAME.get().game.s.bridge_mask & 0b0011, 0);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (1, 3));

        // Move across to X heavy switch at (8,2) on Stage 2:
        // First roll flat across (8,2) without standing -> heavy switch must NOT fire!
        for d in [wg::RIGHT, wg::DOWN, wg::RIGHT, wg::RIGHT, wg::RIGHT, wg::RIGHT, wg::UP] {
            press_dir(d);
        }
        // Now lying NS at (8,3)-(8,4). Detour L, U, R -> lying EW at (8,2)-(9,2) over 'h'
        for d in [wg::LEFT, wg::UP, wg::RIGHT] {
            press_dir(d);
        }
        assert_eq!(WG_GAME.get().game.s.mode, MODE_LYING_EW);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (8, 2));
        assert_eq!(WG_GAME.get().game.s.bridge_mask, 0b0011);

        // Return and step UPRIGHT onto (8,2) -> heavy switch triggers bridges (10,5),(11,5)!
        for d in [wg::LEFT, wg::DOWN, wg::RIGHT, wg::UP] {
            press_dir(d);
        }
        assert_eq!(WG_GAME.get().game.s.mode, MODE_STANDING);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (8, 2));
        assert_eq!(WG_GAME.get().game.s.bridge_mask, 0b1111);

        // Stage 4 (`levelwe`): test fragile orange tiles ('f') safe when lying, shatter when standing!
        wg_option(0, 3);
        wg_init(7);
        // Start (1,6) -> U L U R R -> standing (3,3), U -> lying NS (3,1)-(3,2) on 'f' (safe!)
        for d in [wg::UP, wg::LEFT, wg::UP, wg::RIGHT, wg::RIGHT, wg::UP] {
            press_dir(d);
        }
        assert_eq!(WG_GAME.get().game.s.mode, MODE_LYING_NS);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (3, 1));
        assert_eq!(WG_GAME.get().game.s.anim_kind, ANIM_ROLL);

        // Roll across 'f' rows 1-2 to (9,1)-(9,2), D -> standing (9,3), R -> (10,3)-(11,3), D*4 -> (10,7)-(11,7)..(10,9)-(11,9) lying on 'f', R -> standing on 'f' at (12,9)!
        for d in [
            wg::RIGHT,
            wg::RIGHT,
            wg::RIGHT,
            wg::RIGHT,
            wg::RIGHT,
            wg::RIGHT,
            wg::DOWN,
            wg::RIGHT,
            wg::DOWN,
            wg::DOWN,
            wg::DOWN,
            wg::DOWN,
            wg::DOWN,
            wg::DOWN,
        ] {
            press_dir(d);
        }
        assert_eq!(WG_GAME.get().game.s.mode, MODE_LYING_EW);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (10, 9));
        assert_eq!(WG_GAME.get().game.s.anim_kind, ANIM_ROLL);
        press_dir(wg::RIGHT);
        assert_eq!(WG_GAME.get().game.s.anim_kind, ANIM_FALL);
        assert_eq!(WG_GAME.get().game.s.fall_from_fragile, 1);
        for _ in 0..40 {
            wg_frame(0, 16);
        }
        // Respawned cleanly at Stage 4 start (1,6)
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (1, 6));
        assert_eq!(WG_GAME.get().game.s.stage_falls, 1);
    }

    #[test]
    fn split_teleporter_toggle_and_merge() {
        let _g = lock_wg();
        wg_option(0, 7); // Stage 8 (`levelss`)
        wg_init(19);
        wg_resize(400, 300);
        // Start (1,4) -> RIGHT -> lying EW (2,4)-(3,4) -> RIGHT -> standing on 'v' at (4,4)
        press_dir(wg::RIGHT);
        press_dir(wg::RIGHT);
        assert_eq!(WG_GAME.get().game.s.mode, MODE_SPLIT);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (10, 1));
        assert_eq!((WG_GAME.get().game.s.x1, WG_GAME.get().game.s.y1), (10, 7));
        assert_eq!(WG_GAME.get().game.s.split_active, 0);

        // Press B to toggle active cube to cube 1 at (10,7)
        wg_frame(wg::B as i32, 16);
        wg_frame(0, 16);
        assert_eq!(WG_GAME.get().game.s.split_active, 1);

        // Toggle back to cube 0, slide down 4 times, cube 1 up 1 -> merges into LyingNS at (10,5)-(10,6)!
        wg_frame(wg::B as i32, 16);
        wg_frame(0, 16);
        for _ in 0..4 {
            press_dir(wg::DOWN);
        }
        assert_eq!(WG_GAME.get().game.s.mode, MODE_SPLIT);
        wg_frame(wg::B as i32, 16);
        wg_frame(0, 16);
        press_dir(wg::UP);
        assert_eq!(WG_GAME.get().game.s.mode, MODE_LYING_NS);
        assert_eq!((WG_GAME.get().game.s.x0, WG_GAME.get().game.s.y0), (10, 5));

        wg_init(19);
        let ev = play_path("RR0D0D0D0D1UURR");
        assert_ne!(ev & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_cleared(), 7);
        assert_eq!(wg_reached(), 8);
    }

    #[test]
    fn solve_stage1_and_stage12_win_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(1);
        wg_resize(400, 300);

        let ev = play_path("RRDRRRD");
        assert_ne!(ev & wg::EV_LEVEL as i32, 0);
        assert_eq!(ev & wg::EV_WIN as i32, 0);
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() >= 1000);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_stat(1), 2);
        assert_eq!(wg_over(), 0);

        // Now pick Stage 12 (`levelgt`) and solve it to verify EV_LEVEL | EV_WIN | EV_GAMEOVER emitted once
        wg_option(0, 11);
        wg_init(2);
        wg_resize(400, 300);
        let win_ev = play_path("LDRURURURURDLURRRDDDLURUUULLLRRRDDDLDRURDLUUURRUDLDDDLURULULLLDDL");
        let expected = (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        assert_eq!(win_ev & expected, expected);
        assert_eq!(wg_cleared(), 11);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_over(), 1);
        assert!(wg_score() >= 2000);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::RIGHT as i32, 16), 0);
            assert_eq!(wg_won(), 1);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn all_12_stages_verified_solvable() {
        let _g = lock_wg();
        wg_resize(240, 160);
        let solutions = [
            "RRDRRRD",
            "URDRRRRUUDRDRRURU",
            "URDLURRRRUURDLURRRDDDR",
            "ULURRURRRRRRDRDDDDDRULLLLLLD",
            "LLLRLLLLLDRDDRRRRDRRRRLLLLDLLLLLL",
            "RRRDRDDRDDRULLLUULUUURRRDDLURRDRDDR",
            "DLURRRRRDRLULLLLLDRDRDRRRUURDLURUURRRDRDRDLU",
            "RR0D0D0D0D1UURR",
            "RDRRRRRRUR0D0L0L0L0L0L0U1R1D1R1R1R1RD",
            "RR0L0D0D0D0R0D0D0D0D0D0L0L0L0L0U0L0L0L0D0U0R0R0R0D0R0R0R0U1R1R1D1D1D1R1D1D1D1LDURUUUULLULDLLLLL",
            "RRRRULDDDRRRDLULLLUURURRDRULLLDDLLLUURUULDRURDL",
            "LDRURURURURDLURRRDDDLURUUULLLRRRDDDLDRURDLUUURRUDLDDDLURULULLLDDL",
        ];
        for (idx, sol) in solutions.iter().enumerate() {
            wg_option(0, idx as i32);
            wg_init(100 + idx as u32);
            let ev = play_path(sol);
            assert_ne!(ev & wg::EV_LEVEL as i32, 0, "stage {} did not clear", idx + 1);
            assert_eq!(wg_cleared(), idx as i32, "stage {} cleared mismatch", idx + 1);
        }
    }

    #[test]
    fn board_a11y_exports_and_actions() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(42);
        wg_resize(800, 600);
        wg_frame(0, 16);

        assert_eq!(wg_a11y_grid(), (15 << 16) | 10);
        assert_eq!(wg_a11y_arrows(), 1);
        assert_eq!(a11y_text(wg::board::WAY, 0, 0), "Roll up");
        assert_eq!(a11y_text(wg::board::WAY, 1, 0), "Roll right");
        assert_eq!(a11y_text(wg::board::WAY, 2, 0), "Roll down");
        assert_eq!(a11y_text(wg::board::WAY, 3, 0), "Roll left");
        assert!(!a11y_text(wg::board::STATUS, 0, 0).is_empty());
        assert!(!a11y_text(wg::board::KEYS, 0, 0).is_empty());
        assert!(a11y_text(wg::board::CELL, 3, 3).contains("block standing"));
        assert!(a11y_text(wg::board::CELL, 9, 6).contains("goal hole"));

        // Isometric tile box in pixels
        assert!(wg_a11y_box(3, 3, 0) >= 0);
        assert!(wg_a11y_box(3, 3, 2) > 20);
        assert!(wg_a11y_box(3, 3, 3) > 10);
        assert_eq!(wg_a11y_box(15, 0, 0), -1);

        let rev0 = wg_a11y_rev();
        wg_a11y_act(4, 3, 0); // click tile right of (3,3) -> roll right
        assert_ne!(wg_a11y_rev(), rev0);
        assert_eq!(wg_a11y_cursor(), (3 << 16) | 4);
        assert!(a11y_text(wg::board::SAID, 0, 0).contains("lying east-west"));
        assert_ne!(wg_frame(0, 16) & wg::EV_BLIP as i32, 0);

        wg_a11y_focus(9, 6);
        assert_eq!(wg_a11y_cursor(), (6 << 16) | 9);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(77);
        wg_resize(800, 600);
        press_dir(wg::UP);
        press_dir(wg::RIGHT);

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_moves = wg_stat(0);
        let saved_stage = wg_stat(1);
        let saved_mask = WG_GAME.get().game.s.bridge_mask;
        assert_eq!(saved_moves, 2);

        press_dir(wg::DOWN);
        assert_ne!(wg_stat(0), saved_moves);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(0), saved_moves);
        assert_eq!(wg_stat(1), saved_stage);
        assert_eq!(WG_GAME.get().game.s.bridge_mask, saved_mask);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_pointer_swipe() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Swipe right on 800x600
        wg_resize(800, 600);
        wg_frame(0, 16);
        wg_mouse(300, 300, 1);
        wg_mouse(380, 300, 1);
        wg_mouse(380, 300, 0);
        assert_ne!(wg_frame(0, 16) & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 1);

        // Click top-right Undo icon, then Restart icon
        let (undo_px, undo_py, rst_px, rst_py) = {
            let rt = WG_GAME.get();
            let row = Bloxorz::controls_row();
            let u = rt.screen.px(row[0].x, row[0].y);
            let r = rt.screen.px(row[1].x, row[1].y);
            (u.0.round() as i32, u.1.round() as i32, r.0.round() as i32, r.1.round() as i32)
        };
        wg_mouse(undo_px, undo_py, 1);
        wg_mouse(undo_px, undo_py, 0);
        assert_ne!(wg_frame(0, 16) & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 0);

        press_dir(wg::RIGHT);
        assert_eq!(wg_stat(0), 1);
        wg_mouse(rst_px, rst_py, 1);
        wg_mouse(rst_px, rst_py, 0);
        assert_ne!(wg_frame(0, 16) & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 0);
    }
}
