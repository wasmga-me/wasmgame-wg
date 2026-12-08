//! SHIFT — native `wasmgame-wg` port decoded from `shift-751817f.swf` (`shift-puzzle.swf`)
//! (`flash/decoded/shift-puzzle/meta.json`, stage `500x500` @ 25 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `scripts/DefineSprite_129/frame_1/DoAction.as`:
//!   - Movement & jump constants at 25 fps: `xSpeed = 6` (150 px/s -> tuned 155 px/s for
//!     crisp `25px` tile stepping), `jumpHeight = -10` (-250 px/s, `ySpeed++` gravity ->
//!     `57.7px` apex clearing 2-tile ledges while 3-tile walls require SHIFTing).
//!   - `shiftManagement()` & `manage_flipSwitch()`: verifies flippable ground under the
//!     stickman's left/center/right footing (`GROUND.hitTest(...) && WALL.hitTest(...) == false`),
//!     flips `MAN._yscale` vertically into the floor while swapping monochrome tint at the
//!     boundary (`0..100` -> `-100`), and rotates the entire room `180` deg around `(250, 250)`
//!     as `Inversion` toggles (`1` <-> `-1`), turning solid ground into open space and vice versa.
//!   - `doorSwitchGreen` / `Yellow` / `Red` / `Blue` (`DefineSprite_87`): spinning keys
//!     unlocking color-coded barrier doors (`WALL.Door_*`).
//!   - `newSplatter()` & `updateBlood()` (`DefineSprite_81`): spike contact shatters the
//!     stickman into gravity-driven splatter particles and respawns at the room entrance.
//! - `scripts/DefineSprite_84/frame_1/DoAction.as` & `DefineSprite_89/frame_1/DoAction.as`:
//!   - Exit doorway detection (`levelComplete`) advancing across rooms until `ENDGAME`.
//! - `scripts/frame_8/DoAction.as`: `displayText = Math.round(_root.timer * 10 / 25) / 10 + " SECONDS"`.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x5348_4601;

const STAGE_W: f32 = 500.0;
const STAGE_H: f32 = 500.0;
const TILE: f32 = 25.0;
const GRID: usize = 20;
const NUM_ROOMS: usize = 12;

// Physics constants derived from Flash 25 fps (`xSpeed = 6`, `jumpHeight = -10`, `g = +1/frame`)
const RUN_SPEED: f32 = 155.0;
const JUMP_VEL: f32 = 300.0;
const GRAVITY: f32 = 780.0;
const MAX_FALL: f32 = 460.0;

const PLAYER_HALF_W: f32 = 6.0;
const PLAYER_H: f32 = 21.0;

const COYOTE_MS: i32 = 90;
const JUMP_BUF_MS: i32 = 90;
const FLIP_DUR_MS: i32 = 440;
const DEAD_DUR_MS: i32 = 420;

const HUD_H: f32 = 26.0;
const HUD_RIGHT: f32 = 492.0;
const HUD_BTN_Y: f32 = 13.0;
const HUD_SHIFT_RECT: Rect = Rect::new(348.0, 3.5, 96.0, 19.0);

// Portrait touch control layout (visible in tall viewports below y = 500)
const TOUCH_LEFT_RECT: Rect = Rect::new(16.0, 524.0, 102.0, 74.0);
const TOUCH_RIGHT_RECT: Rect = Rect::new(128.0, 524.0, 102.0, 74.0);
const TOUCH_JUMP_RECT: Rect = Rect::new(268.0, 524.0, 102.0, 74.0);
const TOUCH_SHIFT_RECT: Rect = Rect::new(380.0, 524.0, 104.0, 74.0);

// Palette anchored to `flash/decoded/shift-puzzle/meta.json` + crisp monochrome/accent tones
const C_PURE_WHITE: u32 = hex(0xFFFFFF);
const C_PAPER: u32 = hex(0xFBFAF2);
const C_IVORY: u32 = hex(0xF1EFE6);
const C_BULB_HALO: u32 = hex(0xE6E6C4);
const C_BULB_GLOW: u32 = hex(0xCAC968);
const C_BULB_OLIVE: u32 = hex(0xABAB41);
const C_STONE_LIGHT: u32 = hex(0xD1D1D1);
const C_STONE_MID: u32 = hex(0xC8C8C8);
const C_WARM_ASH: u32 = hex(0xBAB3A3);
const C_SLATE: u32 = hex(0x3C3C3C);
const C_BORDER_TOP: u32 = hex(0x23262E);
const C_BORDER_BOT: u32 = hex(0x16181E);
const C_OUTER_BG: u32 = hex(0x101218);
const C_OUTER_GRID: u32 = hex(0x1A1E28);
const C_BLACK_TOP: u32 = hex(0x111216);
const C_PURE_BLACK: u32 = hex(0x000000);
const C_HUD_BG: u32 = hex(0x12141A);
const C_HUD_LINE: u32 = hex(0x363A46);
const C_EXIT_GLOW: u32 = hex(0x34D399);
const C_EXIT_DARK: u32 = hex(0x0F766E);
const C_SPIKE_SHADE: u32 = hex(0x8E8B82);
const C_SHATTER_RED: u32 = hex(0xFB7185);
const C_GOLD: u32 = hex(0xFACC15);
const C_GOLD_DARK: u32 = hex(0xA16207);
const C_CYAN: u32 = hex(0x22D3EE);
const C_CYAN_DARK: u32 = hex(0x0E7490);
const C_ROSE: u32 = hex(0xFB7185);
const C_ROSE_DARK: u32 = hex(0xBE123C);

struct RoomDef {
    name: &'static str,
    hint: &'static str,
    par_shifts: u32,
    rows: [&'static str; GRID],
}

static ROOMS: [RoomDef; NUM_ROOMS] = [
    // Room 1: Learn SHIFT negative-space inversion into the monochrome monolith
    RoomDef {
        name: "1. THE FIRST SHIFT",
        hint: "STAND ON BLACK & PRESS SHIFT / S / F TO INVERT",
        par_shifts: 1,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X........##........X",
            "X........##........X",
            "X..L.....##.....L..X",
            "X........##........X",
            "X..................X",
            "X........########e#X",
            "X........##########X",
            "X........##........X",
            "X........##........X",
            "X........##........X",
            "X........##........X",
            "X........##........X",
            "X.S......##........X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 2: Invert under the dividing wall, then un-invert onto a high ledge
    RoomDef {
        name: "2. BOTH SIDES",
        hint: "SHIFT UNDER THE WALL, THEN SHIFT BACK TO CLIMB",
        par_shifts: 2,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X........##........X",
            "X........##........X",
            "X..L.....##.....L..X",
            "X........##........X",
            "X........##.....E..X",
            "X........######.###X",
            "X........##........X",
            "X........##...###..X",
            "X........##........X",
            "X........##..###...X",
            "X........##........X",
            "X........##...###..X",
            "X.S......##........X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 3: Climb shelves, invert into upper sky box for Key 0, unlock Gate A
    RoomDef {
        name: "3. GOLDEN GATE",
        hint: "FIND THE AMBER KEY INSIDE THE DARK BLOCK",
        par_shifts: 2,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X.............#....X",
            "X..L..........#..L.X",
            "X.............#....X",
            "X.............#....X",
            "X........#4#..#....X",
            "X.......#####.#....X",
            "X.............#....X",
            "X....###......#....X",
            "X.............#....X",
            "X..###........#....X",
            "X.............#....X",
            "X....###......A....X",
            "X.S...........A..E.X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 4: Wide spike pit forces shifting upside-down underneath the teeth
    RoomDef {
        name: "4. SPIKE PITFALL",
        hint: "TOO WIDE TO JUMP — SHIFT BENEATH THE SPIKES",
        par_shifts: 2,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X..................X",
            "X..L............L..X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X..................X",
            "X.....^^^^^^^^.....X",
            "X.S...###mm#####.E.X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 5: Climb the staircase to the ceiling roof, invert and hop dark spikes
    RoomDef {
        name: "5. CEILING WALK",
        hint: "SCALE THE STAIRS AND FLIP INTO THE CEILING",
        par_shifts: 1,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X##################X",
            "X..................X",
            "X.e###mm###########X",
            "X....######........X",
            "X##########........X",
            "X##############...#X",
            "X..L.............L.X",
            "X...........#####..X",
            "X..................X",
            "X..............###.X",
            "X..................X",
            "X...........###....X",
            "X..................X",
            "X........###.......X",
            "X..................X",
            "X.....###..........X",
            "X.S................X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 6: Cross-polarity lock chain (Amber key in white -> Cyan key in black -> Exit)
    RoomDef {
        name: "6. DUAL LOCKS",
        hint: "KEYS UNLOCK BARRIERS IN THE OPPOSITE WORLD",
        par_shifts: 2,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X...............#..X",
            "X######a###5##..#..X",
            "X######a###5##..#..X",
            "X##.............#..X",
            "X##..L.......L..#..X",
            "X##.............#..X",
            "X##.............#..X",
            "X##.............#..X",
            "X##.............#..X",
            "X##.............#..X",
            "X##..1..........B..X",
            "X##.###.........B..X",
            "X##..S..........B.EX",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 7: Vertical tower climb + deep chute drop into the locked bottom vault
    RoomDef {
        name: "7. CHECKERED SHAFT",
        hint: "CLIMB FOR THE KEY, THEN DROP THROUGH THE FLOOR",
        par_shifts: 3,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X..................X",
            "X.......###4#......X",
            "X.......#####......X",
            "X........#.........X",
            "X........#.........X",
            "X........#####.....X",
            "X..L............L..X",
            "X.....###..........X",
            "X..................X",
            "X.........###......X",
            "X..................X",
            "X.....###..........X",
            "X..................X",
            "X.........###......X",
            "X..................X",
            "X.....###..........X",
            "X.S...........#a#e#X",
            "X##############.###X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 8: Monolith vault — invert into the central black cube to ascend its white ledges
    RoomDef {
        name: "8. MONOLITH VAULT",
        hint: "DROP INTO THE CORE AND CLIMB THE WHITE LEDGES",
        par_shifts: 1,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X..................X",
            "X..L............L..X",
            "X..................X",
            "X..................X",
            "X.....#########5#..X",
            "X.....###..######..X",
            "X.....###########..X",
            "X.....######....#..X",
            "X.....#######b#e#..X",
            "X.....#######.###..X",
            "X.....###########..X",
            "X.....###########..X",
            "X.S....##..........X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 9: Precision safe pockets nestled between opposing floor spikes
    RoomDef {
        name: "9. SPIKE POCKETS",
        hint: "LAND BETWEEN SPIKES BEFORE SHIFTING BACK",
        par_shifts: 4,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X.....#......#...#.X",
            "X..L..#......#.L.#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#......#...#.X",
            "X.....#...1..#...#.X",
            "X.S^^^^..###..^..AEX",
            "X####mm######mm####X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 10: Three-key zig-zag labyrinth ending in the top dark corridor
    RoomDef {
        name: "10. MIRROR MAZE",
        hint: "CHAIN THREE KEYS ACROSS BOTH POLARITIES",
        par_shifts: 3,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X..................X",
            "X......#e###c##....X",
            "X......#....#.#....X",
            "X.............#....X",
            "X.............#.3..X",
            "X.............####.X",
            "X.............#....X",
            "X.............B..##X",
            "X.S.^^.1......B....X",
            "X#########a##5#####X",
            "X#########.########X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 11: Alternating ascent and inverted drop across a tall spike shaft
    RoomDef {
        name: "11. NEGATIVE ASCENT",
        hint: "ASCEND IN LIGHT, DROP IN DARK, UNLOCK THE SUMMIT",
        par_shifts: 4,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X.............#....X",
            "X...#4#.......A..E.X",
            "X..######.#########X",
            "X..................X",
            "X.......###........X",
            "X..................X",
            "X...........###....X",
            "X..................X",
            "X..........###m###.X",
            "X..........#..#....X",
            "X..........#.......X",
            "X..........#.......X",
            "X..........#.......X",
            "X.........####.....X",
            "X..................X",
            "X......###.........X",
            "X.S.^^.............X",
            "X##################X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
    // Room 12: Grand finale — three keys, tower climb, and final inverted sanctum
    RoomDef {
        name: "12. FINAL PARADOX",
        hint: "THREE KEYS, FOUR SHIFTS — REACH THE FINAL DOOR",
        par_shifts: 4,
        rows: [
            "XXXXXXXXXXXXXXXXXXXX",
            "X..................X",
            "X..e#c#m#b###......X",
            "X.....###.###......X",
            "X...........#..3...X",
            "X...........#####..X",
            "X..................X",
            "X................##X",
            "X..................X",
            "X.............##...X",
            "X..................X",
            "X................##X",
            "X..................X",
            "X.............##...X",
            "X..................X",
            "X.......1........##X",
            "X.......##.........X",
            "X.S.^^....#a#m#5##.X",
            "X##########.#######X",
            "XXXXXXXXXXXXXXXXXXXX",
        ],
    },
];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub shifts: u32,
    pub room_shifts: u32,
    pub deaths: u32,
    pub room_deaths: u32,
    pub elapsed_ms: i32,
    pub room_ms: i32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub inverted: u32,
    pub key_mask: u32,
    pub on_ground: u32,
    pub facing: i32,
    pub px: f32,
    pub feet_y: f32,
    pub vx: f32,
    pub vy_local: f32,
    pub coyote_ms: i32,
    pub jump_buf_ms: i32,
    pub flip_active: u32,
    pub flip_ms: i32,
    pub flip_from_inv: u32,
    pub dead_ms: i32,
    pub key_shift_req: u32,
    pub ptr_shift_req: u32,
    pub ptr_left: u32,
    pub ptr_right: u32,
    pub ptr_jump: u32,
    pub ptr_jump_pulse: u32,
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
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            shifts: 0,
            room_shifts: 0,
            deaths: 0,
            room_deaths: 0,
            elapsed_ms: 0,
            room_ms: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            inverted: 0,
            key_mask: 0,
            on_ground: 1,
            facing: 1,
            px: 62.5,
            feet_y: 350.0,
            vx: 0.0,
            vy_local: 0.0,
            coyote_ms: 0,
            jump_buf_ms: 0,
            flip_active: 0,
            flip_ms: 0,
            flip_from_inv: 0,
            dead_ms: 0,
            key_shift_req: 0,
            ptr_shift_req: 0,
            ptr_left: 0,
            ptr_right: 0,
            ptr_jump: 0,
            ptr_jump_pulse: 0,
        }
    }
}

pub struct ShiftGame {
    s: Save,
    fx: Particles<96>,
    popups: Popups<4>,
    shake: Shake,
    stride_phase: f32,
    pulse_phase: f32,
    hover_icon: Option<Icon>,
    hover_shift: bool,
    portrait_pad: bool,
}

impl Default for ShiftGame {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Polarity {
    White,
    Black,
}

impl ShiftGame {
    fn room_def(level: i32) -> &'static RoomDef {
        &ROOMS[(level as usize).min(NUM_ROOMS - 1)]
    }

    fn tile_char(level: i32, c: i32, r: i32) -> u8 {
        if !(0..GRID as i32).contains(&c) || !(0..GRID as i32).contains(&r) {
            return b'X';
        }
        Self::room_def(level).rows[r as usize].as_bytes()[c as usize]
    }

    fn key_color(idx: u32) -> (u32, u32) {
        match idx {
            0 => (C_GOLD, C_GOLD_DARK),
            1 => (C_CYAN, C_CYAN_DARK),
            _ => (C_ROSE, C_ROSE_DARK),
        }
    }

    fn lock_key_idx(ch: u8) -> Option<(u32, Polarity)> {
        match ch {
            b'A' => Some((0, Polarity::White)),
            b'B' => Some((1, Polarity::White)),
            b'C' => Some((2, Polarity::White)),
            b'a' => Some((0, Polarity::Black)),
            b'b' => Some((1, Polarity::Black)),
            b'c' => Some((2, Polarity::Black)),
            _ => None,
        }
    }

    fn key_item_idx(ch: u8) -> Option<(u32, u32)> {
        // Returns (key_idx, required_inverted)
        match ch {
            b'1' => Some((0, 0)),
            b'2' => Some((1, 0)),
            b'3' => Some((2, 0)),
            b'4' => Some((0, 1)),
            b'5' => Some((1, 1)),
            b'6' => Some((2, 1)),
            _ => None,
        }
    }

    fn is_lock_locked(key_mask: u32, ch: u8) -> bool {
        if let Some((idx, _)) = Self::lock_key_idx(ch) {
            (key_mask & (1 << idx)) == 0
        } else {
            false
        }
    }

    /// True if tile `(c, r)` is solid under `inverted` & `key_mask`.
    fn is_solid(level: i32, inverted: u32, key_mask: u32, c: i32, r: i32) -> bool {
        let ch = Self::tile_char(level, c, r);
        match ch {
            b'X' => true,
            b'A' | b'B' | b'C' => {
                if Self::is_lock_locked(key_mask, ch) {
                    true
                } else {
                    inverted != 0 // unlocked white door is solid when inverted
                }
            }
            b'a' | b'b' | b'c' => {
                if Self::is_lock_locked(key_mask, ch) {
                    true
                } else {
                    inverted == 0 // unlocked black door is solid when normal
                }
            }
            b'.' | b'S' | b'E' | b'L' | b'^' | b'v' | b'1' | b'2' | b'3' => inverted != 0,
            b'#' | b'e' | b'l' | b'm' | b'u' | b'4' | b'5' | b'6' => inverted == 0,
            _ => true,
        }
    }

    /// True if tile `(c, r)` can be shifted INTO from the current polarity `inverted`.
    /// Must become AIR in `inverted ^ 1`, must not be a permanent border/locked door/spike/exit.
    fn is_shiftable_floor(level: i32, inverted: u32, key_mask: u32, c: i32, r: i32) -> bool {
        let ch = Self::tile_char(level, c, r);
        match ch {
            b'#' | b'l' | b'4' | b'5' | b'6' => inverted == 0,
            b'.' | b'S' | b'L' | b'1' | b'2' | b'3' => inverted != 0,
            b'a' | b'b' | b'c' => inverted == 0 && !Self::is_lock_locked(key_mask, ch),
            b'A' | b'B' | b'C' => inverted != 0 && !Self::is_lock_locked(key_mask, ch),
            _ => false,
        }
    }

    fn find_spawn(level: i32) -> (f32, f32) {
        for r in 0..GRID {
            for c in 0..GRID {
                if Self::tile_char(level, c as i32, r as i32) == b'S' {
                    return (c as f32 * TILE + TILE * 0.5, (r + 1) as f32 * TILE);
                }
            }
        }
        (2.5 * TILE, 14.0 * TILE)
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn load_room(&mut self, level: i32) {
        let lvl = level.clamp(0, NUM_ROOMS as i32 - 1);
        self.s.level = lvl;
        self.s.room_shifts = 0;
        self.s.room_deaths = 0;
        self.s.room_ms = 0;
        self.reset_room_state();
    }

    fn reset_room_state(&mut self) {
        let (sx, sy) = Self::find_spawn(self.s.level);
        self.s.inverted = 0;
        self.s.key_mask = 0;
        self.s.on_ground = 1;
        self.s.facing = 1;
        self.s.px = sx;
        self.s.feet_y = sy;
        self.s.vx = 0.0;
        self.s.vy_local = 0.0;
        self.s.coyote_ms = COYOTE_MS;
        self.s.jump_buf_ms = 0;
        self.s.flip_active = 0;
        self.s.flip_ms = 0;
        self.s.flip_from_inv = 0;
        self.s.dead_ms = 0;
        self.s.key_shift_req = 0;
        self.s.ptr_shift_req = 0;
        self.stride_phase = 0.0;
    }

    #[inline]
    fn dir_x(&self) -> f32 {
        if self.s.inverted == 0 {
            1.0
        } else {
            -1.0
        }
    }

    #[inline]
    fn dir_y(&self) -> f32 {
        if self.s.inverted == 0 {
            1.0
        } else {
            -1.0
        }
    }

    fn world_to_screen_pt(wx: f32, wy: f32, rot: f32) -> (f32, f32) {
        let xf = Transform::translate(-250.0, -250.0)
            .then(&Transform::rotate(rot))
            .then(&Transform::translate(250.0, 250.0));
        xf.apply(wx, wy)
    }

    fn current_rot(&self) -> f32 {
        let base = if self.s.flip_active != 0 {
            if self.s.flip_from_inv == 0 {
                0.0
            } else {
                PI
            }
        } else if self.s.inverted == 0 {
            0.0
        } else {
            PI
        };
        if self.s.flip_active == 0 {
            return base;
        }
        let t = (self.s.flip_ms as f32 / FLIP_DUR_MS as f32).clamp(0.0, 1.0);
        if t <= 0.40 {
            base
        } else {
            let rt = ((t - 0.40) / 0.60).clamp(0.0, 1.0);
            let smooth = rt * rt * (3.0 - 2.0 * rt);
            base + PI * smooth
        }
    }

    fn player_aabb(&self) -> (f32, f32, f32, f32) {
        let x0 = self.s.px - PLAYER_HALF_W;
        let x1 = self.s.px + PLAYER_HALF_W;
        if self.s.inverted == 0 {
            (x0, self.s.feet_y - PLAYER_H, x1, self.s.feet_y)
        } else {
            (x0, self.s.feet_y, x1, self.s.feet_y + PLAYER_H)
        }
    }

    fn overlaps_solid(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        let c0 = ((x0 + 0.01) / TILE).floor() as i32;
        let c1 = ((x1 - 0.01) / TILE).floor() as i32;
        let r0 = ((y0 + 0.01) / TILE).floor() as i32;
        let r1 = ((y1 - 0.01) / TILE).floor() as i32;
        for r in r0..=r1 {
            for c in c0..=c1 {
                if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c, r) {
                    return true;
                }
            }
        }
        false
    }

    fn check_grounded(&self) -> bool {
        let dir_y = self.dir_y();
        let probe_y = self.s.feet_y + dir_y * 0.75;
        let r = (probe_y / TILE).floor() as i32;
        let c0 = ((self.s.px - PLAYER_HALF_W + 0.5) / TILE).floor() as i32;
        let c1 = ((self.s.px + PLAYER_HALF_W - 0.5) / TILE).floor() as i32;
        for c in c0..=c1 {
            if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c, r) {
                return true;
            }
        }
        false
    }

    /// Computes whether SHIFT can execute right now; returns `Some(snapped_px)` if valid.
    fn compute_shift_target(&self) -> Option<f32> {
        if self.s.over != 0 || self.s.dead_ms != 0 || self.s.flip_active != 0 || self.s.on_ground == 0 {
            return None;
        }
        let dir_y = self.dir_y();
        let target_row = ((self.s.feet_y + dir_y * 2.0) / TILE).floor() as i32;
        let body_row = if self.s.inverted == 0 { target_row - 1 } else { target_row + 1 };

        let check_at = |px: f32| -> bool {
            let c0 = ((px - PLAYER_HALF_W + 0.8) / TILE).floor() as i32;
            let c1 = ((px + PLAYER_HALF_W - 0.8) / TILE).floor() as i32;
            for c in c0..=c1 {
                if !Self::is_shiftable_floor(self.s.level, self.s.inverted, self.s.key_mask, c, target_row) {
                    return false;
                }
                if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c, body_row) {
                    return false;
                }
            }
            true
        };

        if check_at(self.s.px) {
            return Some(self.s.px);
        }

        // Gentle <= 5px edge snap if standing slightly past a flippable ledge corner
        let center_col = (self.s.px / TILE).floor() as i32;
        if Self::is_shiftable_floor(self.s.level, self.s.inverted, self.s.key_mask, center_col, target_row) {
            let min_px = center_col as f32 * TILE + PLAYER_HALF_W + 0.2;
            let max_px = (center_col + 1) as f32 * TILE - PLAYER_HALF_W - 0.2;
            let snapped = self.s.px.clamp(min_px, max_px);
            if (snapped - self.s.px).abs() <= 5.5 && check_at(snapped) {
                return Some(snapped);
            }
        }
        None
    }

    fn start_shift(&mut self) -> bool {
        let Some(snapped_px) = self.compute_shift_target() else {
            return false;
        };
        let dir_y = self.dir_y();
        let target_row = ((self.s.feet_y + dir_y * 2.0) / TILE).floor() as i32;
        self.s.px = snapped_px;
        self.s.feet_y = if self.s.inverted == 0 { target_row as f32 * TILE } else { (target_row + 1) as f32 * TILE };
        self.s.vx = 0.0;
        self.s.vy_local = 0.0;
        self.s.flip_active = 1;
        self.s.flip_ms = 0;
        self.s.flip_from_inv = self.s.inverted;
        self.s.shifts = self.s.shifts.saturating_add(1);
        self.s.room_shifts = self.s.room_shifts.saturating_add(1);

        let (sx, sy) = Self::world_to_screen_pt(self.s.px, self.s.feet_y, self.current_rot());
        let burst_col = if self.s.inverted == 0 { C_BULB_GLOW } else { C_CYAN };
        self.fx.burst(&mut self.s.rng, sx, sy, 14, 115.0, 3.2, 360, burst_col, 40.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0, C_PURE_WHITE, 0.85, 240, true);
        self.shake.trigger(2.4, 150);
        true
    }

    fn finish_shift(&mut self) {
        self.s.flip_active = 0;
        self.s.flip_ms = 0;
        self.s.inverted ^= 1;
        self.s.on_ground = u32::from(self.check_grounded());
        self.s.coyote_ms = if self.s.on_ground != 0 { COYOTE_MS } else { 0 };
    }

    fn step_physics(&mut self, dt_s: f32, move_dir: f32) {
        let dir_x = self.dir_x();
        let dir_y = self.dir_y();

        self.s.vx = move_dir * RUN_SPEED * dir_x;
        if move_dir != 0.0 {
            self.s.facing = if move_dir > 0.0 { 1 } else { -1 };
        }

        // Horizontal movement + resolution
        let dx = self.s.vx * dt_s;
        if dx.abs() > 1e-5 {
            self.s.px += dx;
            let (x0, y0, x1, y1) = self.player_aabb();
            let r0 = ((y0 + 0.6) / TILE).floor() as i32;
            let r1 = ((y1 - 0.6) / TILE).floor() as i32;
            let c0 = ((x0 + 0.02) / TILE).floor() as i32;
            let c1 = ((x1 - 0.02) / TILE).floor() as i32;
            if dx > 0.0 {
                for r in r0..=r1 {
                    if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c1, r) {
                        self.s.px = c1 as f32 * TILE - PLAYER_HALF_W;
                        self.s.vx = 0.0;
                        break;
                    }
                }
            } else {
                for r in r0..=r1 {
                    if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c0, r) {
                        self.s.px = (c0 + 1) as f32 * TILE + PLAYER_HALF_W;
                        self.s.vx = 0.0;
                        break;
                    }
                }
            }
        }

        // Vertical gravity + resolution
        self.s.vy_local = (self.s.vy_local + GRAVITY * dt_s).min(MAX_FALL);
        let dy = self.s.vy_local * dir_y * dt_s;
        self.s.feet_y += dy;

        let (x0, y0, x1, y1) = self.player_aabb();
        let c0 = ((x0 + 0.6) / TILE).floor() as i32;
        let c1 = ((x1 - 0.6) / TILE).floor() as i32;
        if self.s.vy_local >= 0.0 {
            // Moving toward floor in `dir_y`
            let floor_r = if self.s.inverted == 0 {
                ((y1 - 0.02) / TILE).floor() as i32
            } else {
                ((y0 + 0.02) / TILE).floor() as i32
            };
            let mut hit = false;
            for c in c0..=c1 {
                if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c, floor_r) {
                    hit = true;
                    break;
                }
            }
            if hit {
                self.s.feet_y = if self.s.inverted == 0 { floor_r as f32 * TILE } else { (floor_r + 1) as f32 * TILE };
                self.s.vy_local = 0.0;
                self.s.on_ground = 1;
                self.s.coyote_ms = COYOTE_MS;
            } else {
                self.s.on_ground = u32::from(self.check_grounded());
                if self.s.on_ground != 0 {
                    self.s.coyote_ms = COYOTE_MS;
                }
            }
        } else {
            // Rising toward ceiling in `-dir_y`
            let ceil_r = if self.s.inverted == 0 {
                ((y0 + 0.02) / TILE).floor() as i32
            } else {
                ((y1 - 0.02) / TILE).floor() as i32
            };
            let mut hit = false;
            for c in c0..=c1 {
                if Self::is_solid(self.s.level, self.s.inverted, self.s.key_mask, c, ceil_r) {
                    hit = true;
                    break;
                }
            }
            if hit {
                self.s.feet_y = if self.s.inverted == 0 {
                    (ceil_r + 1) as f32 * TILE + PLAYER_H
                } else {
                    ceil_r as f32 * TILE - PLAYER_H
                };
                self.s.vy_local = 0.0;
            }
            self.s.on_ground = 0;
        }
    }

    fn check_interactions(&mut self) -> (u32, bool, bool) {
        let mut events = 0u32;
        let (x0, y0, x1, y1) = self.player_aabb();
        let c0 = ((x0 + 0.5) / TILE).floor() as i32;
        let c1 = ((x1 - 0.5) / TILE).floor() as i32;
        let r0 = ((y0 + 0.5) / TILE).floor() as i32;
        let r1 = ((y1 - 0.5) / TILE).floor() as i32;

        // 1. Check active spikes first
        for r in r0..=r1 {
            for c in c0..=c1 {
                let ch = Self::tile_char(self.s.level, c, r);
                let tx = c as f32 * TILE;
                let ty = r as f32 * TILE;
                let spike_rect = match (self.s.inverted, ch) {
                    (0, b'^') => Some((tx + 2.5, ty + 16.0, tx + TILE - 2.5, ty + TILE)),
                    (0, b'v') => Some((tx + 2.5, ty, tx + TILE - 2.5, ty + 9.0)),
                    (1, b'm') => Some((tx + 2.5, ty, tx + TILE - 2.5, ty + 9.0)),
                    (1, b'u') => Some((tx + 2.5, ty + 16.0, tx + TILE - 2.5, ty + TILE)),
                    _ => None,
                };
                if let Some((sx0, sy0, sx1, sy1)) = spike_rect {
                    if x1 > sx0 && x0 < sx1 && y1 > sy0 && y0 < sy1 {
                        return (events, true, false);
                    }
                }
            }
        }

        // 2. Check keys & exit door
        for r in r0..=r1 {
            for c in c0..=c1 {
                let ch = Self::tile_char(self.s.level, c, r);
                if let Some((k_idx, req_inv)) = Self::key_item_idx(ch) {
                    if req_inv == self.s.inverted && (self.s.key_mask & (1 << k_idx)) == 0 {
                        self.s.key_mask |= 1 << k_idx;
                        events |= wg::EV_BLIP;
                        let cx = c as f32 * TILE + TILE * 0.5;
                        let cy = r as f32 * TILE + TILE * 0.5;
                        let (sx, sy) = Self::world_to_screen_pt(cx, cy, self.current_rot());
                        let (kc, _) = Self::key_color(k_idx);
                        self.fx.burst(&mut self.s.rng, sx, sy, 14, 100.0, 3.0, 380, kc, 30.0);
                        self.popups.push("UNLOCKED!", sx, (sy - 16.0).clamp(40.0, 440.0), 10.5, kc, 650);
                    }
                }
                let is_exit = (ch == b'E' && self.s.inverted == 0) || (ch == b'e' && self.s.inverted == 1);
                if is_exit {
                    let ex = c as f32 * TILE + TILE * 0.5;
                    let ey = r as f32 * TILE + TILE * 0.5;
                    let mid_y = 0.5 * (y0 + y1);
                    if (self.s.px - ex).abs() <= 11.5 && (mid_y - ey).abs() <= 14.0 {
                        return (events, false, true);
                    }
                }
            }
        }

        (events, false, false)
    }

    fn trigger_death(&mut self) -> u32 {
        self.s.dead_ms = DEAD_DUR_MS;
        self.s.deaths = self.s.deaths.saturating_add(1);
        self.s.room_deaths = self.s.room_deaths.saturating_add(1);
        self.s.vx = 0.0;
        self.s.vy_local = 0.0;
        self.s.jump_buf_ms = 0;

        let (_, y0, _, y1) = self.player_aabb();
        let (sx, sy) = Self::world_to_screen_pt(self.s.px, 0.5 * (y0 + y1), self.current_rot());
        let ink = if self.s.inverted == 0 { C_PURE_BLACK } else { C_PURE_WHITE };
        self.fx.burst(&mut self.s.rng, sx, sy, 18, 155.0, 3.6, 440, ink, 260.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 10, 125.0, 2.8, 360, C_SHATTER_RED, 180.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0, C_SHATTER_RED, 0.85, 240, true);
        self.shake.trigger(6.5, 280);
        self.popups.push("SHATTERED!", sx, (sy - 18.0).clamp(40.0, 440.0), 11.0, C_SHATTER_RED, 600);
        wg::EV_HIT | wg::EV_LOSE
    }

    fn complete_room(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_ROOMS as i32 - 1);
        let room = Self::room_def(lvl);
        let base = 1000 + (lvl as u32) * 200;
        let shift_pen = self.s.room_shifts.saturating_sub(room.par_shifts).saturating_mul(40);
        let death_pen = self.s.room_deaths.saturating_mul(100);
        let time_pen = ((self.s.room_ms.max(0) / 1000) as u32).saturating_mul(5);
        let bonus = if self.s.room_deaths == 0 && self.s.room_shifts <= room.par_shifts { 300 } else { 0 };
        let lvl_score = base.saturating_sub(shift_pen + death_pen + time_pen).max(200) + bonus;

        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);
        self.s.last_cleared = lvl;
        self.s.last_level_score = lvl_score;

        let (_, y0, _, y1) = self.player_aabb();
        let (sx, sy) = Self::world_to_screen_pt(self.s.px, 0.5 * (y0 + y1), self.current_rot());
        self.fx.burst(&mut self.s.rng, sx, sy, 20, 145.0, 3.6, 560, C_EXIT_GLOW, 45.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 14, 110.0, 3.0, 480, C_BULB_GLOW, 30.0);

        if lvl + 1 >= NUM_ROOMS as i32 {
            self.s.over = 1;
            self.s.won = 1;
            self.s.gameover_emitted = 1;
            self.popups.push("ALL 12 ROOMS CLEARED!", STAGE_W * 0.5, 220.0, 15.0, C_GOLD, 1800);
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        } else {
            self.s.reached = self.s.reached.max(lvl + 1);
            let msg = format!("ROOM {} CLEAR! +{}", lvl + 1, lvl_score);
            self.popups.push(&msg, STAGE_W * 0.5, 210.0, 13.0, C_EXIT_GLOW, 1000);
            self.load_room(lvl + 1);
            wg::EV_LEVEL
        }
    }

    fn draw_outer_backdrop(s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        s.rect(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_OUTER_BG, 1.0);
        let mut gx = (bx0 / 25.0).floor() * 25.0;
        while gx <= bx1 {
            s.line(gx, by0, gx, by1, 0.35, C_OUTER_GRID, 0.55);
            gx += 25.0;
        }
        let mut gy = (by0 / 25.0).floor() * 25.0;
        while gy <= by1 {
            s.line(bx0, gy, bx1, gy, 0.35, C_OUTER_GRID, 0.55);
            gy += 25.0;
        }
    }

    fn draw_world(&self, s: &mut Screen) {
        let rot = self.current_rot();
        let xf = Transform::translate(-250.0, -250.0)
            .then(&Transform::rotate(rot))
            .then(&Transform::translate(250.0, 250.0));
        let visual_inv = if self.s.flip_active != 0 { self.s.flip_from_inv } else { self.s.inverted };
        let axis_aligned = self.s.flip_active == 0 || (rot - 0.0).abs() < 1e-4 || (rot - PI).abs() < 1e-4;

        let air_col = if visual_inv == 0 { C_PAPER } else { C_BLACK_TOP };
        let air_col_bot = if visual_inv == 0 { C_IVORY } else { C_PURE_BLACK };
        let solid_col = if visual_inv == 0 { C_PURE_BLACK } else { C_PURE_WHITE };
        let solid_accent = if visual_inv == 0 { C_SLATE } else { C_STONE_LIGHT };

        // Base 500x500 stage canvas
        if axis_aligned {
            s.rect_grad(0.0, 0.0, STAGE_W, STAGE_H, 0.0, air_col, air_col_bot, 1.0);
        } else {
            let room_quad = [(0.0, 0.0), (STAGE_W, 0.0), (STAGE_W, STAGE_H), (0.0, STAGE_H)];
            s.fill_poly_xf(&room_quad, &xf, air_col, 1.0);
        }

        // Subtle monochrome architectural grid inside stage
        if axis_aligned {
            let grid_col = if visual_inv == 0 { C_STONE_LIGHT } else { C_SLATE };
            let grid_alpha = if visual_inv == 0 { 0.24 } else { 0.14 };
            for i in 1..GRID {
                let p = i as f32 * TILE;
                s.line(p, TILE, p, STAGE_H - TILE, 0.3, grid_col, grid_alpha);
                s.line(TILE, p, STAGE_W - TILE, p, 0.3, grid_col, grid_alpha);
            }
        }

        // Draw solid and border runs per row (horizontal run merging for clean crisp speed)
        for r in 0..GRID {
            let mut c = 0;
            while c < GRID {
                let ch = Self::tile_char(self.s.level, c as i32, r as i32);
                let kind = if ch == b'X' {
                    2u8 // permanent border
                } else if Self::is_solid(self.s.level, visual_inv, self.s.key_mask, c as i32, r as i32)
                    && !Self::is_lock_locked(self.s.key_mask, ch)
                {
                    1u8 // flippable solid
                } else {
                    0u8
                };
                if kind == 0 {
                    c += 1;
                    continue;
                }
                let mut end = c + 1;
                while end < GRID {
                    let ch2 = Self::tile_char(self.s.level, end as i32, r as i32);
                    let k2 = if ch2 == b'X' {
                        2u8
                    } else if Self::is_solid(self.s.level, visual_inv, self.s.key_mask, end as i32, r as i32)
                        && !Self::is_lock_locked(self.s.key_mask, ch2)
                    {
                        1u8
                    } else {
                        0u8
                    };
                    if k2 != kind {
                        break;
                    }
                    end += 1;
                }
                let x = c as f32 * TILE;
                let y = r as f32 * TILE;
                let w = (end - c) as f32 * TILE;
                let fill_top = if kind == 2 { C_BORDER_TOP } else { solid_col };
                let fill_bot = if kind == 2 { C_BORDER_BOT } else { solid_col };
                if axis_aligned {
                    let (sx, sy) = xf.apply(x, y);
                    let (ex, ey) = xf.apply(x + w, y + TILE);
                    let rx = sx.min(ex);
                    let ry = sy.min(ey);
                    let rw = (ex - sx).abs();
                    let rh = (ey - sy).abs();
                    s.rect_grad(rx, ry, rw, rh, 0.0, fill_top, fill_bot, 1.0);
                    if kind == 1 {
                        s.rect_outline(rx, ry, rw, rh, 0.0, 0.4, solid_accent, 0.25);
                    } else {
                        s.rect_outline(rx, ry, rw, rh, 0.0, 0.6, C_WARM_ASH, 0.16);
                    }
                } else {
                    let quad = [(x, y), (x + w, y), (x + w, y + TILE), (x, y + TILE)];
                    s.fill_poly_xf(&quad, &xf, fill_top, 1.0);
                }
                c = end;
            }
        }

        // Draw props: lightbulbs, spikes, lock barriers, keys, start & exit doors
        let pulse = 0.5 + 0.5 * self.pulse_phase.sin();
        for r in 0..GRID {
            for c in 0..GRID {
                let ch = Self::tile_char(self.s.level, c as i32, r as i32);
                let x = c as f32 * TILE;
                let y = r as f32 * TILE;
                let cx = x + TILE * 0.5;
                let cy = y + TILE * 0.5;

                // Lightbulb
                if (ch == b'L' && visual_inv == 0) || (ch == b'l' && visual_inv == 1) {
                    let (bx, by) = xf.apply(cx, cy + 1.0);
                    let (ca, cb) = (xf.apply(cx, y), xf.apply(cx, cy - 4.0));
                    let cord_col = if visual_inv == 0 { C_SLATE } else { C_STONE_MID };
                    s.disc_grad(bx, by, 30.0 + 3.0 * pulse, C_BULB_HALO, C_BULB_GLOW, 0.32, 0.0);
                    s.line(ca.0, ca.1, cb.0, cb.1, 0.7, cord_col, 0.85);
                    s.disc(bx, by, 4.4, C_BULB_OLIVE, 0.95);
                    s.disc(bx, by, 2.8, C_BULB_GLOW, 1.0);
                    s.disc(bx - 0.8, by - 0.8, 1.2, C_PAPER, 0.9);
                }

                // Spikes (only active polarity spikes)
                if (ch == b'^' && visual_inv == 0)
                    || (ch == b'v' && visual_inv == 0)
                    || (ch == b'm' && visual_inv == 1)
                    || (ch == b'u' && visual_inv == 1)
                {
                    let spike_fill = if visual_inv == 0 { C_PURE_BLACK } else { C_PURE_WHITE };
                    let spike_hi = if visual_inv == 0 { C_SLATE } else { C_SPIKE_SHADE };
                    let on_bottom_edge = ch == b'^' || ch == b'u';
                    let base_y = if on_bottom_edge { y + TILE } else { y };
                    let tip_y = if on_bottom_edge { y + TILE - 11.5 } else { y + 11.5 };
                    for k in 0..3 {
                        let bx0 = x + 1.5 + k as f32 * 7.3;
                        let bx1 = bx0 + 7.3;
                        let mx = 0.5 * (bx0 + bx1);
                        let p0 = xf.apply(bx0, base_y);
                        let p1 = xf.apply(bx1, base_y);
                        let p2 = xf.apply(mx, tip_y);
                        s.tri(p0, p1, p2, spike_fill, 1.0);
                        s.line(p0.0, p0.1, p2.0, p2.1, 0.45, spike_hi, 0.85);
                    }
                }

                // Checkered Lock Blocks
                if let Some((k_idx, _)) = Self::lock_key_idx(ch) {
                    if Self::is_lock_locked(self.s.key_mask, ch) {
                        let (kc, kd) = Self::key_color(k_idx);
                        let quad = [(x, y), (x + TILE, y), (x + TILE, y + TILE), (x, y + TILE)];
                        s.fill_poly_xf(&quad, &xf, kd, 1.0);
                        let half = TILE * 0.5;
                        for sy_i in 0..2 {
                            for sx_i in 0..2 {
                                let col = if (sx_i + sy_i) % 2 == 0 { kc } else { C_BORDER_BOT };
                                let qx = x + sx_i as f32 * half;
                                let qy = y + sy_i as f32 * half;
                                let sq = [(qx, qy), (qx + half, qy), (qx + half, qy + half), (qx, qy + half)];
                                s.fill_poly_xf(&sq, &xf, col, 0.92);
                            }
                        }
                        s.polyline_xf(&quad, true, &xf, 0.7, C_PURE_WHITE, 0.65);
                        let (lcx, lcy) = xf.apply(cx, cy);
                        s.disc(lcx, lcy, 4.2, C_BORDER_BOT, 0.92);
                        s.disc(lcx, lcy - 0.6, 2.0, kc, 1.0);
                    }
                }

                // Spinning Keys
                if let Some((k_idx, req_inv)) = Self::key_item_idx(ch) {
                    if (self.s.key_mask & (1 << k_idx)) == 0 && req_inv == visual_inv {
                        let (kc, kd) = Self::key_color(k_idx);
                        let (kx, ky) = xf.apply(cx, cy);
                        let bob = (self.pulse_phase * 1.4 + c as f32).sin() * 2.0;
                        let spin = 0.45 + 0.55 * (self.pulse_phase * 1.8).cos().abs();
                        s.disc_grad(kx, ky + bob, 14.0, kc, kd, 0.25, 0.0);
                        let kxf = Transform::trs(kx, ky + bob, self.pulse_phase * 0.7, spin, 1.0);
                        let diamond = [(0.0, -7.5), (5.2, 0.0), (0.0, 7.5), (-5.2, 0.0)];
                        s.fill_poly_xf(&diamond, &kxf, kc, 1.0);
                        s.polyline_xf(&diamond, true, &kxf, 0.7, C_PURE_WHITE, 0.85);
                        s.disc(kx, ky + bob, 2.1, kd, 1.0);
                    }
                }

                // Start Door 'S'
                if ch == b'S' {
                    let door_bg = if visual_inv == 0 { C_STONE_MID } else { C_SLATE };
                    let door_fg = if visual_inv == 0 { C_SLATE } else { C_STONE_LIGHT };
                    let door_pts = [(x + 5.0, y + 4.0), (x + 20.0, y + 4.0), (x + 20.0, y + TILE), (x + 5.0, y + TILE)];
                    s.fill_poly_xf(&door_pts, &xf, door_bg, 0.65);
                    s.polyline_xf(&door_pts, true, &xf, 0.65, door_fg, 0.8);
                    let (dcx, dcy) = xf.apply(cx, cy + 2.0);
                    s.text_c("IN", dcx, dcy, 6.2, door_fg, 0.85);
                }

                // Exit Door 'E' (white space) or 'e' (black space)
                if ch == b'E' || ch == b'e' {
                    let matching_inv = u32::from(ch == b'e');
                    let active_here = matching_inv == visual_inv;
                    let (dcx, dcy) = xf.apply(cx, cy);
                    if active_here {
                        s.disc_grad(dcx, dcy, 21.0 + 3.0 * pulse, C_EXIT_GLOW, C_EXIT_DARK, 0.36, 0.0);
                    }
                    let frame_col = if active_here { C_EXIT_GLOW } else { C_BULB_OLIVE };
                    let inner_col = if ch == b'E' { C_SLATE } else { C_BORDER_TOP };
                    let door_pts = [(x + 4.0, y + 3.0), (x + 21.0, y + 3.0), (x + 21.0, y + TILE), (x + 4.0, y + TILE)];
                    s.fill_poly_xf(&door_pts, &xf, inner_col, if active_here { 0.95 } else { 0.55 });
                    s.polyline_xf(&door_pts, true, &xf, 0.95, frame_col, if active_here { 1.0 } else { 0.72 });
                    let (knob_x, knob_y) = xf.apply(x + 17.5, y + 14.5);
                    s.disc(knob_x, knob_y, 1.5, C_GOLD, 0.95);
                    let (lbl_x, lbl_y) = xf.apply(cx, y + 11.0);
                    s.text_c("EXIT", lbl_x, lbl_y, 5.8, C_PURE_WHITE, if active_here { 0.95 } else { 0.65 });
                }
            }
        }
    }

    fn draw_player(&self, s: &mut Screen) {
        if self.s.dead_ms > 0 {
            return;
        }
        let rot = self.current_rot();
        let world_xf = Transform::translate(-250.0, -250.0)
            .then(&Transform::rotate(rot))
            .then(&Transform::translate(250.0, 250.0));

        // Phase 1 of flip scales sy from +1.0 -> -1.0 into the floor around the feet
        let (flip_sy, swapped_tint) = if self.s.flip_active != 0 {
            let t = (self.s.flip_ms as f32 / FLIP_DUR_MS as f32).clamp(0.0, 1.0);
            if t <= 0.40 {
                let ft = t / 0.40;
                let sy = 1.0 - 2.0 * ft;
                (
                    if sy.abs() < 0.08 {
                        if sy >= 0.0 {
                            0.08
                        } else {
                            -0.08
                        }
                    } else {
                        sy
                    },
                    sy < 0.0,
                )
            } else {
                (-1.0, true)
            }
        } else {
            (1.0, false)
        };

        let base_inv = if self.s.flip_active != 0 { self.s.flip_from_inv } else { self.s.inverted };
        let visual_inv = base_inv ^ u32::from(swapped_tint);
        let body_col = if visual_inv == 0 { C_PURE_BLACK } else { C_PURE_WHITE };
        let rim_col = if visual_inv == 0 { C_SLATE } else { C_STONE_LIGHT };

        // Local frame: origin at player's feet in current base_inv orientation
        let base_local_scale_y = if base_inv == 0 { 1.0 } else { -1.0 };
        let base_local_scale_x = if base_inv == 0 { 1.0 } else { -1.0 };
        let facing = self.s.facing as f32;
        let local_xf = Transform::scale(facing * base_local_scale_x, flip_sy * base_local_scale_y)
            .then(&Transform::translate(self.s.px, self.s.feet_y))
            .then(&world_xf);

        let running = self.s.vx.abs() > 8.0 && self.s.on_ground != 0 && self.s.flip_active == 0;
        let jumping = self.s.on_ground == 0 && self.s.flip_active == 0;
        let stride = if running { self.stride_phase.sin() } else { 0.0 };
        let bob = if running { -(self.stride_phase * 2.0).sin().abs() } else { 0.0 };

        // Legs
        let (lfoot, rfoot) =
            if jumping { ((-4.2, -2.5), (4.2, -3.2)) } else { ((-2.8 - stride * 3.8, 0.0), (2.8 + stride * 3.8, 0.0)) };
        let hip = (0.0, -7.5 + bob);
        let p_hip = local_xf.apply(hip.0, hip.1);
        let p_lf = local_xf.apply(lfoot.0, lfoot.1);
        let p_rf = local_xf.apply(rfoot.0, rfoot.1);
        s.line(p_hip.0, p_hip.1, p_lf.0, p_lf.1, 1.35, body_col, 1.0);
        s.line(p_hip.0, p_hip.1, p_rf.0, p_rf.1, 1.35, body_col, 1.0);

        // Torso coat silhouette
        let torso = [(-3.8, -14.2 + bob), (3.8, -14.2 + bob), (3.0, -6.5 + bob), (-3.0, -6.5 + bob)];
        s.fill_poly_xf(&torso, &local_xf, body_col, 1.0);
        s.polyline_xf(&torso, true, &local_xf, 0.35, rim_col, 0.7);

        // Arms
        let arm_swing = if jumping { -3.5 } else { stride * 3.5 };
        let sh = local_xf.apply(0.0, -13.0 + bob);
        let h1 = local_xf.apply(-4.5 - arm_swing * 0.6, -8.8 + bob);
        let h2 = local_xf.apply(4.8 + arm_swing * 0.6, -9.2 + bob);
        s.line(sh.0, sh.1, h1.0, h1.1, 1.15, body_col, 1.0);
        s.line(sh.0, sh.1, h2.0, h2.1, 1.15, body_col, 1.0);

        // Head + iconic SHIFT bowler hat
        let head = local_xf.apply(0.0, -16.6 + bob);
        s.disc(head.0, head.1, 2.9, body_col, 1.0);

        let brim_l = local_xf.apply(-5.0, -18.3 + bob);
        let brim_r = local_xf.apply(5.0, -18.3 + bob);
        s.line(brim_l.0, brim_l.1, brim_r.0, brim_r.1, 0.85, body_col, 1.0);

        let crown = [(-3.1, -18.3 + bob), (-2.4, -21.2 + bob), (2.4, -21.2 + bob), (3.1, -18.3 + bob)];
        s.fill_poly_xf(&crown, &local_xf, body_col, 1.0);
        let band_a = local_xf.apply(-2.9, -18.8 + bob);
        let band_b = local_xf.apply(2.9, -18.8 + bob);
        s.line(band_a.0, band_a.1, band_b.0, band_b.1, 0.45, C_BULB_GLOW, 0.9);
    }

    fn draw_hud(&mut self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar (upright across full visible width, sitting over top border row 0)
        s.rect(vx0, 0.0, vx1 - vx0, HUD_H, 0.0, C_HUD_BG, 0.94);
        s.line(vx0, HUD_H, vx1, HUD_H, 0.85, C_HUD_LINE, 0.95);

        let room_str = format!("ROOM {}/{}", self.s.level + 1, NUM_ROOMS);
        let shifts_str = format!("SHIFTS {}", self.s.shifts);
        let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));

        s.text(&room_str, 10.0, HUD_BTN_Y, 10.5, C_PURE_WHITE, 1.0);
        s.text(&shifts_str, 98.0, HUD_BTN_Y, 10.5, C_BULB_GLOW, 1.0);
        s.text(&time_str, 184.0, HUD_BTN_Y, 10.5, C_STONE_LIGHT, 1.0);

        // Polarity badge
        let pol_lbl = if self.s.inverted == 0 { "LIGHT" } else { "DARK" };
        let pol_bg = if self.s.inverted == 0 { C_PAPER } else { C_PURE_BLACK };
        let pol_fg = if self.s.inverted == 0 { C_PURE_BLACK } else { C_CYAN };
        let pol_border = if self.s.inverted == 0 { C_WARM_ASH } else { C_CYAN };
        s.rect(272.0, 4.5, 64.0, 17.0, 4.0, pol_bg, 1.0);
        s.rect_outline(272.0, 4.5, 64.0, 17.0, 4.0, 0.75, pol_border, 0.9);
        s.text_c(pol_lbl, 304.0, HUD_BTN_Y, 8.6, pol_fg, 1.0);

        // Clickable [SHIFT] pill button in HUD
        let can_shift = self.compute_shift_target().is_some();
        let shift_bg = if self.hover_shift && can_shift {
            mix(C_CYAN, C_HUD_BG, 0.35)
        } else if can_shift {
            mix(C_BULB_OLIVE, C_HUD_BG, 0.30)
        } else {
            C_BORDER_TOP
        };
        let shift_border = if can_shift { C_CYAN } else { C_HUD_LINE };
        let shift_txt = if can_shift { C_PURE_WHITE } else { C_WARM_ASH };
        s.rect(HUD_SHIFT_RECT.x, HUD_SHIFT_RECT.y, HUD_SHIFT_RECT.w, HUD_SHIFT_RECT.h, 5.0, shift_bg, 0.96);
        s.rect_outline(
            HUD_SHIFT_RECT.x,
            HUD_SHIFT_RECT.y,
            HUD_SHIFT_RECT.w,
            HUD_SHIFT_RECT.h,
            5.0,
            0.85,
            shift_border,
            0.92,
        );
        s.text_c("SHIFT [S/X]", HUD_SHIFT_RECT.center().x, HUD_BTN_Y, 8.4, shift_txt, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom border bar (room title + hint, upright in both polarities)
        let room = Self::room_def(self.s.level);
        s.rect(vx0, STAGE_H - 25.0, vx1 - vx0, 25.0, 0.0, C_HUD_BG, 0.92);
        s.line(vx0, STAGE_H - 25.0, vx1, STAGE_H - 25.0, 0.85, C_HUD_LINE, 0.95);
        s.text(room.name, 10.0, STAGE_H - 12.5, 9.2, C_BULB_GLOW, 0.98);
        if self.s.over != 0 && self.s.won != 0 {
            s.text_r("ALL 12 ROOMS CLEARED! PRESS R TO REPLAY", STAGE_W - 10.0, STAGE_H - 12.5, 9.0, C_EXIT_GLOW, 1.0);
        } else {
            let sz = s.fit_size(room.hint, 8.6, 305.0);
            s.text_r(room.hint, STAGE_W - 10.0, STAGE_H - 12.5, sz, C_STONE_LIGHT, 0.92);
        }

        // Landscape sidebars when screen is wider than 500x500
        if vx0 < -55.0 {
            let lx = vx0 + 8.0;
            let lw = (-vx0 - 16.0).max(40.0);
            s.rect(lx, 42.0, lw, 160.0, 7.0, C_HUD_BG, 0.86);
            s.rect_outline(lx, 42.0, lw, 160.0, 7.0, 0.8, C_HUD_LINE, 0.85);
            s.text_c("SHIFT", lx + lw * 0.5, 62.0, 12.5, C_BULB_GLOW, 1.0);
            s.text_c("A/D RUN", lx + lw * 0.5, 94.0, 7.8, C_PURE_WHITE, 0.9);
            s.text_c("SPC JUMP", lx + lw * 0.5, 118.0, 7.8, C_PURE_WHITE, 0.9);
            s.text_c("S/X FLIP", lx + lw * 0.5, 142.0, 7.8, C_CYAN, 0.95);
            s.text_c("R RESET", lx + lw * 0.5, 166.0, 7.8, C_WARM_ASH, 0.88);
        }
        if vx1 > STAGE_W + 55.0 {
            let rx = STAGE_W + 8.0;
            let rw = (vx1 - STAGE_W - 16.0).max(40.0);
            s.rect(rx, 42.0, rw, 160.0, 7.0, C_HUD_BG, 0.86);
            s.rect_outline(rx, 42.0, rw, 160.0, 7.0, 0.8, C_HUD_LINE, 0.85);
            s.text_c("STATS", rx + rw * 0.5, 62.0, 10.5, C_BULB_GLOW, 1.0);
            let sc_str = format!("{}", self.s.score);
            let bst_str = format!("{}", self.best());
            let dth_str = format!("{}", self.s.deaths);
            s.text_c("SCORE", rx + rw * 0.5, 86.0, 7.2, C_WARM_ASH, 0.88);
            s.text_c(&sc_str, rx + rw * 0.5, 102.0, 9.5, C_PURE_WHITE, 1.0);
            s.text_c("BEST", rx + rw * 0.5, 124.0, 7.2, C_WARM_ASH, 0.88);
            s.text_c(&bst_str, rx + rw * 0.5, 140.0, 9.5, C_GOLD, 1.0);
            s.text_c("DEATHS", rx + rw * 0.5, 162.0, 7.2, C_WARM_ASH, 0.88);
            s.text_c(&dth_str, rx + rw * 0.5, 178.0, 9.5, C_SHATTER_RED, 1.0);
        }

        // Portrait framing & tactile touch controls when tall aspect ratio leaves headroom
        if vy0 < -30.0 {
            s.text_c("SHIFT", STAGE_W * 0.5, -42.0, 22.0, C_PAPER, 0.98);
            s.text_c("INVERT SPACE TO REACH THE EXIT", STAGE_W * 0.5, -18.0, 9.6, C_BULB_GLOW, 0.92);
        }
        self.portrait_pad = vy1 > STAGE_H + 110.0;
        if self.portrait_pad {
            let draw_btn = |s: &mut Screen, r: Rect, label: &str, active: bool, accent: u32| {
                let fill = if active { mix(accent, C_HUD_BG, 0.45) } else { C_BORDER_TOP };
                s.rect(r.x, r.y, r.w, r.h, 10.0, fill, 0.96);
                s.rect_outline(r.x, r.y, r.w, r.h, 10.0, 1.2, accent, 0.9);
                s.text_c(label, r.center().x, r.center().y, 13.5, C_PURE_WHITE, 1.0);
            };
            draw_btn(s, TOUCH_LEFT_RECT, "LEFT", self.s.ptr_left != 0, C_STONE_LIGHT);
            draw_btn(s, TOUCH_RIGHT_RECT, "RIGHT", self.s.ptr_right != 0, C_STONE_LIGHT);
            draw_btn(s, TOUCH_JUMP_RECT, "JUMP", self.s.ptr_jump != 0, C_EXIT_GLOW);
            draw_btn(s, TOUCH_SHIFT_RECT, "SHIFT", can_shift, C_CYAN);

            s.rect(16.0, 612.0, STAGE_W - 32.0, 56.0, 8.0, C_HUD_BG, 0.92);
            s.rect_outline(16.0, 612.0, STAGE_W - 32.0, 56.0, 8.0, 0.9, C_HUD_LINE, 0.85);
            let prog =
                format!("SCORE {}   BEST {}   REACHED {}/{}", self.s.score, self.best(), self.reached() + 1, NUM_ROOMS);
            s.text_c(&prog, STAGE_W * 0.5, 632.0, 10.5, C_GOLD, 0.98);
            s.text_c("TAP BUTTONS ABOVE OR USE KEYBOARD", STAGE_W * 0.5, 652.0, 8.8, C_STONE_LIGHT, 0.85);
        }
    }
}

impl Game for ShiftGame {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_ROOMS as i32];

    fn new() -> Self {
        let mut g = ShiftGame {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            stride_phase: 0.0,
            pulse_phase: 0.0,
            hover_icon: None,
            hover_shift: false,
            portrait_pad: false,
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
        let start_lvl = self.s.opt[0].clamp(0, NUM_ROOMS as i32 - 1);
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
        self.load_room(start_lvl);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.stride_phase = 0.0;
        self.pulse_phase = 0.0;
        self.hover_icon = None;
        self.hover_shift = false;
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
        self.pulse_phase = (self.pulse_phase + dt_s * 3.6) % TAU;

        if self.s.over != 0 {
            self.s.key_shift_req = 0;
            self.s.ptr_shift_req = 0;
            self.s.ptr_jump_pulse = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.room_ms = self.s.room_ms.saturating_add(dt_ms);

        // Respawn countdown after spike shatter
        if self.s.dead_ms > 0 {
            self.s.key_shift_req = 0;
            self.s.ptr_shift_req = 0;
            self.s.ptr_jump_pulse = 0;
            self.s.dead_ms = (self.s.dead_ms - dt_ms).max(0);
            if self.s.dead_ms == 0 {
                self.reset_room_state();
            }
            return 0;
        }

        // World 180-deg flip transition
        if self.s.flip_active != 0 {
            self.s.key_shift_req = 0;
            self.s.ptr_shift_req = 0;
            self.s.ptr_jump_pulse = 0;
            self.s.flip_ms = (self.s.flip_ms + dt_ms).min(FLIP_DUR_MS);
            if self.s.flip_ms >= FLIP_DUR_MS {
                self.finish_shift();
            }
            return 0;
        }

        let mut events = 0u32;

        // Check SHIFT trigger (wg::B = Shift/X, key() 's'/'f', or on-screen SHIFT button)
        let want_shift = (input.pressed & wg::B) != 0 || self.s.key_shift_req != 0 || self.s.ptr_shift_req != 0;
        self.s.key_shift_req = 0;
        self.s.ptr_shift_req = 0;
        if want_shift && self.start_shift() {
            return wg::EV_BLIP;
        }

        // Coyote & jump buffer timers
        if self.s.on_ground != 0 {
            self.s.coyote_ms = COYOTE_MS;
        } else {
            self.s.coyote_ms = (self.s.coyote_ms - dt_ms).max(0);
        }
        let jump_pressed = (input.pressed & (wg::A | wg::UP)) != 0 || self.s.ptr_jump_pulse != 0;
        self.s.ptr_jump_pulse = 0;
        if jump_pressed {
            self.s.jump_buf_ms = JUMP_BUF_MS;
        } else {
            self.s.jump_buf_ms = (self.s.jump_buf_ms - dt_ms).max(0);
        }

        if self.s.jump_buf_ms > 0 && self.s.coyote_ms > 0 {
            self.s.vy_local = -JUMP_VEL;
            self.s.on_ground = 0;
            self.s.coyote_ms = 0;
            self.s.jump_buf_ms = 0;
            events |= wg::EV_BLIP;
        }

        // Horizontal direction (keyboard or portrait touch buttons)
        let go_left = (input.held & wg::LEFT) != 0 || self.s.ptr_left != 0;
        let go_right = (input.held & wg::RIGHT) != 0 || self.s.ptr_right != 0;
        let move_dir = (go_right as i32 - go_left as i32) as f32;

        if move_dir != 0.0 && self.s.on_ground != 0 {
            self.stride_phase = (self.stride_phase + dt_s * 18.0) % TAU;
        } else {
            self.stride_phase = 0.0;
        }

        // Substepped physics (<= 8 ms per step prevents any tile tunneling)
        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_dt_s = dt_s / substeps as f32;
        for _ in 0..substeps {
            self.step_physics(sub_dt_s, move_dir);
            let (ev, hit_spike, hit_exit) = self.check_interactions();
            events |= ev;
            if hit_spike {
                return events | self.trigger_death();
            }
            if hit_exit {
                return events | self.complete_room();
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        let shift_hit = |x: f32, y: f32| -> bool {
            HUD_SHIFT_RECT.inset(-4.0).contains(x, y) || (self.portrait_pad && TOUCH_SHIFT_RECT.contains(x, y))
        };
        self.hover_shift = p.inside && self.hover_icon.is_none() && shift_hit(p.x, p.y);

        if p.pressed & wg::M_LEFT != 0 {
            if self.hover_icon == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.over == 0 && p.inside && shift_hit(p.x, p.y) {
                self.s.ptr_shift_req = 1;
            }
            if self.s.over == 0 && p.inside && self.portrait_pad && TOUCH_JUMP_RECT.contains(p.x, p.y) {
                self.s.ptr_jump_pulse = 1;
                self.s.ptr_jump = 1;
            }
        }

        if p.inside && (p.held & wg::M_LEFT) != 0 && self.s.over == 0 && self.portrait_pad {
            self.s.ptr_left = u32::from(TOUCH_LEFT_RECT.contains(p.x, p.y));
            self.s.ptr_right = u32::from(TOUCH_RIGHT_RECT.contains(p.x, p.y));
            self.s.ptr_jump = u32::from(TOUCH_JUMP_RECT.contains(p.x, p.y));
        } else {
            self.s.ptr_left = 0;
            self.s.ptr_right = 0;
            self.s.ptr_jump = 0;
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        if matches!(char::from_u32(code as u32), Some('s' | 'S' | 'f' | 'F')) {
            self.s.key_shift_req = 1;
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        s.background(1, |s| {
            Self::draw_outer_backdrop(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_world(s);
            self.draw_player(s);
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
        h = hash(h, &[hov, u8::from(self.hover_shift)]);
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
        self.s.reached.clamp(0, NUM_ROOMS as i32 - 1)
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared >= 0 && self.s.last_cleared < NUM_ROOMS as i32 {
            Some((self.s.last_cleared, self.s.last_level_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.level + 1,
            1 => self.s.shifts as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..NUM_ROOMS as i32).contains(&self.s.opt[0])
            || !(0..NUM_ROOMS as i32).contains(&self.s.level)
            || !(self.s.level..NUM_ROOMS as i32).contains(&self.s.reached)
            || !(-1..NUM_ROOMS as i32).contains(&self.s.last_cleared)
        {
            return false;
        }
        if self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.inverted > 1
            || self.s.on_ground > 1
            || self.s.flip_active > 1
            || self.s.flip_from_inv > 1
            || self.s.key_shift_req > 1
            || self.s.ptr_shift_req > 1
            || self.s.ptr_left > 1
            || self.s.ptr_right > 1
            || self.s.ptr_jump > 1
            || self.s.ptr_jump_pulse > 1
            || (self.s.facing != 1 && self.s.facing != -1)
            || self.s.key_mask > 0x07
            || self.s.elapsed_ms < 0
            || self.s.room_ms < 0
            || !(0..=COYOTE_MS).contains(&self.s.coyote_ms)
            || !(0..=JUMP_BUF_MS).contains(&self.s.jump_buf_ms)
            || !(0..=FLIP_DUR_MS).contains(&self.s.flip_ms)
            || !(0..=DEAD_DUR_MS).contains(&self.s.dead_ms)
        {
            return false;
        }
        let scalars = [self.s.px, self.s.feet_y, self.s.vx, self.s.vy_local];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(TILE..=STAGE_W - TILE).contains(&self.s.px)
            || !(TILE..=STAGE_H - TILE).contains(&self.s.feet_y)
            || self.s.vx.abs() > RUN_SPEED * 2.0
            || self.s.vy_local.abs() > MAX_FALL * 2.0
        {
            return false;
        }
        let (x0, y0, x1, y1) = self.player_aabb();
        if self.overlaps_solid(x0 + 0.5, y0 + 0.5, x1 - 0.5, y1 - 0.5) {
            return false;
        }

        self.s.key_shift_req = 0;
        self.s.ptr_shift_req = 0;
        self.s.ptr_left = 0;
        self.s.ptr_right = 0;
        self.s.ptr_jump = 0;
        self.s.ptr_jump_pulse = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shift = false;
        true
    }
}

wg::game!(ShiftGame);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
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
    fn init_and_twelve_room_picker() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);
        assert_eq!(ShiftGame::CHOICES, &[12]);

        for room in 0..NUM_ROOMS as i32 {
            assert_eq!(wg_option(0, room), room);
            wg_init(100 + room as u32);
            wg_resize(800, 600);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_reached(), room);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), room + 1);
            assert_eq!(wg_stat(1), 0);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);

            // Validate room dimensions, borders, start & exit tiles
            let rdef = &ROOMS[room as usize];
            let mut starts = 0;
            let mut exits = 0;
            for (ry, row) in rdef.rows.iter().enumerate() {
                assert_eq!(row.len(), GRID, "room {} row {} width mismatch", room + 1, ry);
                for (rx, &ch) in row.as_bytes().iter().enumerate() {
                    if ry == 0 || ry == GRID - 1 || rx == 0 || rx == GRID - 1 {
                        assert_eq!(ch, b'X', "room {} border not X at ({rx},{ry})", room + 1);
                    }
                    if ch == b'S' {
                        starts += 1;
                    }
                    if ch == b'E' || ch == b'e' {
                        exits += 1;
                    }
                }
            }
            assert_eq!(starts, 1, "room {} needs 1 start", room + 1);
            assert_eq!(exits, 1, "room {} needs 1 exit", room + 1);
        }
    }

    #[test]
    fn run_jump_shift_inversion_and_key_unlock() {
        let _g = lock_wg();
        wg_option(0, 2); // Room 3: GOLDEN GATE (climb shelves, shift, grab Key 4, unlock A)
        wg_init(7);
        wg_resize(800, 600);

        // Shift using key('s') in Room 1 first to verify key('s') / key('f') and SHIFT mechanics
        wg_option(0, 0);
        wg_init(7);
        let ev0 = wg_frame(0, 16);
        assert_eq!(ev0, 0);
        assert_eq!(wg_key('s' as i32), 1);
        let ev_shift = wg_frame(0, 16);
        assert_ne!(ev_shift & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 1);

        // Wait for flip animation to complete
        for _ in 0..35 {
            wg_frame(0, 16);
        }

        // Now test Room 3 key unlocking via direct ShiftGame physics
        let mut g = ShiftGame::new();
        g.options()[0] = 2;
        g.start(1);
        assert_eq!(g.s.key_mask, 0);
        assert!(ShiftGame::is_solid(2, 0, g.s.key_mask, 14, 13)); // Lock A solid

        // Verify jump works on ground
        let y_before = g.s.feet_y;
        let ev_j = g.update(&Input { held: wg::A, pressed: wg::A, dt: 16 });
        assert_ne!(ev_j & wg::EV_BLIP, 0);
        for _ in 0..6 {
            g.update(&Input { held: 0, pressed: 0, dt: 16 });
        }
        assert!(g.s.feet_y < y_before, "player should rise during jump");

        // Verify SHIFT flips orientation cleanly and collecting Key 4 opens Lock A
        g.s.inverted = 1;
        g.s.px = 9.0 * TILE + 12.5;
        g.s.feet_y = 5.0 * TILE;
        g.s.vy_local = 0.0;
        g.s.on_ground = 1;
        let mut got_key = false;
        for _ in 0..15 {
            let ev_k = g.update(&Input { held: wg::LEFT, pressed: 0, dt: 16 });
            if (ev_k & wg::EV_BLIP) != 0 {
                got_key = true;
            }
        }
        assert!(got_key, "should emit EV_BLIP when picking up Key 4");
        assert_ne!(g.s.key_mask & 1, 0, "Amber key 4 should be collected");
        assert!(!ShiftGame::is_solid(2, 0, g.s.key_mask, 14, 13), "Lock A should open");
    }

    #[test]
    fn spike_hit_emits_lose_and_respawns_at_start() {
        let _g = lock_wg();
        wg_option(0, 3); // Room 4: SPIKE PITFALL (spikes on col 6..13 row 12)
        wg_init(15);
        wg_resize(800, 600);

        // Run right and jump onto the spike bed
        for _ in 0..16 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let mut got_lose = false;
        let expected_lose = (wg::EV_HIT | wg::EV_LOSE) as i32;
        for i in 0..60 {
            let btn = if i == 0 { (wg::RIGHT | wg::A) as i32 } else { wg::RIGHT as i32 };
            let ev = wg_frame(btn, 16);
            if (ev & expected_lose) == expected_lose {
                got_lose = true;
                break;
            }
        }
        assert!(got_lose, "expected EV_HIT | EV_LOSE when hitting Room 4 spikes");
        assert_eq!(wg_over(), 0, "spike death in SHIFT respawns rather than ending campaign");

        // Tick past respawn delay and verify player is back at Room 4 start
        for _ in 0..40 {
            wg_frame(0, 16);
        }
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 4);
    }

    #[test]
    fn room_1_clear_and_room_12_win_once() {
        let _g = lock_wg();
        // Clear Room 1 via real wg_frame inputs!
        wg_option(0, 0);
        wg_init(21);
        wg_resize(800, 600);

        // Run right to the wall, press SHIFT (wg::B), wait flip, then hold LEFT to drop into 'e'
        for _ in 0..18 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let ev_b = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_b & wg::EV_BLIP as i32, 0);
        for _ in 0..32 {
            wg_frame(0, 16);
        }
        let mut cleared_r1 = false;
        for _ in 0..160 {
            let ev = wg_frame(wg::LEFT as i32, 16);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                cleared_r1 = true;
                break;
            }
        }
        assert!(cleared_r1, "Room 1 should clear via SHIFT + LEFT into exit");
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() >= 200);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Now test Room 12 completion emits EV_LEVEL | EV_WIN | EV_GAMEOVER exactly once
        let mut g = ShiftGame::new();
        g.options()[0] = 11;
        g.start(33);
        g.s.inverted = 1;
        g.s.key_mask = 0b111;
        g.s.px = 4.0 * TILE + 12.5;
        g.s.feet_y = 2.0 * TILE;
        g.s.on_ground = 1;

        let mut win_hits = 0;
        let mut last_ev = 0;
        for _ in 0..40 {
            let ev = g.update(&Input { held: wg::RIGHT, pressed: 0, dt: 16 });
            if ev != 0 {
                last_ev = ev;
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1);
        assert_eq!(last_ev, wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER);
        assert!(g.over());
        assert!(g.won());
        assert_eq!(g.cleared().map(|c| c.0), Some(11));

        // Subsequent frames emit 0
        for _ in 0..20 {
            assert_eq!(g.update(&Input { held: wg::A, pressed: wg::A, dt: 16 }), 0);
        }
    }

    #[test]
    fn all_twelve_rooms_verified_solvable_by_physics_bfs() {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        struct Node {
            col: i32,
            row: i32,
            inv: u32,
            keys: u32,
        }

        for lvl in 0..NUM_ROOMS as i32 {
            let mut g0 = ShiftGame::new();
            g0.options()[0] = lvl;
            g0.start(1);

            let start_node = Node {
                col: (g0.s.px / TILE).floor() as i32,
                row: (g0.s.feet_y / TILE).floor() as i32,
                inv: g0.s.inverted,
                keys: g0.s.key_mask,
            };

            let mut visited: HashSet<Node> = HashSet::new();
            let mut q: VecDeque<(Node, Save)> = VecDeque::new();
            visited.insert(start_node);
            q.push_back((start_node, g0.s));

            let mut solved = false;
            // (button_mask, walk_frames, release_air_ctrl)
            let actions: [(u32, usize, bool); 6] = [
                (wg::LEFT, 10, true),
                (wg::RIGHT, 10, true),
                (wg::A | wg::LEFT, 52, false),
                (wg::A | wg::RIGHT, 52, false),
                (wg::A, 48, true),
                (wg::B, 34, true),
            ];

            while let Some((_, state)) = q.pop_front() {
                for &(act, base_steps, release_air) in &actions {
                    let mut sim = ShiftGame::new();
                    sim.s = state;
                    sim.fx.reset();
                    sim.popups.reset();
                    sim.shake.reset();

                    let mut died = false;
                    let mut cleared = false;

                    // Run macro action + settle fall if airborne
                    let max_steps = if act == wg::B { base_steps } else { base_steps + 75 };
                    for step in 0..max_steps {
                        let first = step == 0;
                        let held = if act == wg::B {
                            if first {
                                wg::B
                            } else {
                                0
                            }
                        } else if step < base_steps {
                            if release_air && (act & (wg::LEFT | wg::RIGHT)) != 0 && sim.s.on_ground == 0 {
                                0
                            } else if (act & wg::A) != 0 && !first {
                                act & !wg::A
                            } else {
                                act
                            }
                        } else {
                            0
                        };
                        let pressed = if first { act } else { 0 };

                        let ev = sim.update(&Input { held, pressed, dt: 16 });
                        if sim.s.dead_ms > 0 || (ev & wg::EV_LOSE) != 0 {
                            died = true;
                            break;
                        }
                        if sim.s.level != lvl || sim.s.won != 0 {
                            cleared = true;
                            break;
                        }
                        if step >= base_steps && sim.s.on_ground != 0 && sim.s.flip_active == 0 {
                            break;
                        }
                        if (act & wg::A) != 0 && step >= 6 && sim.s.on_ground != 0 {
                            break;
                        }
                    }

                    if died {
                        continue;
                    }
                    if cleared {
                        solved = true;
                        break;
                    }
                    if sim.s.on_ground == 0 || sim.s.flip_active != 0 {
                        continue;
                    }

                    let node = Node {
                        col: (sim.s.px / TILE).floor() as i32,
                        row: (sim.s.feet_y / TILE).floor() as i32,
                        inv: sim.s.inverted,
                        keys: sim.s.key_mask,
                    };
                    if visited.insert(node) {
                        q.push_back((node, sim.s));
                    }
                }
                if solved {
                    break;
                }
            }

            let min_r = visited.iter().map(|n| (n.row, n.col, n.inv)).min();
            assert!(
                solved,
                "Room {} ({}) was NOT solvable in physics BFS! visited={}, min={:?}",
                lvl + 1,
                ROOMS[lvl as usize].name,
                visited.len(),
                min_r
            );
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(44);
        wg_resize(800, 600);

        for _ in 0..12 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        wg_frame(wg::B as i32, 16);
        for _ in 0..35 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_shifts = wg_stat(1);
        let saved_time = wg_stat(2);
        assert_eq!(saved_shifts, 1);
        assert!(saved_time > 0);

        for _ in 0..20 {
            wg_frame(wg::LEFT as i32, 16);
        }
        assert!(wg_stat(2) > saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(1), saved_shifts);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(1), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(1), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_richness() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);

        wg_resize(800, 600);
        wg_frame(wg::RIGHT as i32, 16);
        wg_frame(wg::B as i32, 16);
        for _ in 0..16 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_hud_shift_and_restart_and_best() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(1500) >= 1500);
        // On 800x600 with PLAN 500x500: k=1.2, ox=100, oy=0 -> px = 100 + plan_x * 1.2
        // HUD_SHIFT_RECT center is (396, 13) -> screen (100 + 396*1.2 = 575, 13*1.2 = 16)
        wg_mouse(575, 16, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(575, 16, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0, "clicking HUD SHIFT pill should trigger SHIFT");
        assert_eq!(wg_stat(1), 1);

        // Click top-right Restart icon (center 479, 13 -> screen 100 + 479*1.2 = 675, 16)
        wg_mouse(675, 16, 1);
        let ev_r = wg_frame(0, 16);
        wg_mouse(675, 16, 0);
        assert_ne!(ev_r & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_score(), 0);

        // Switch to portrait 390x844 (k=0.78, ox=0, oy=227) and test portrait touch SHIFT + 'f' key
        wg_resize(390, 844);
        wg_frame(0, 16);
        let touch_shift_x = (TOUCH_SHIFT_RECT.center().x * 0.78).round() as i32;
        let touch_shift_y = (227.0 + TOUCH_SHIFT_RECT.center().y * 0.78).round() as i32;
        wg_mouse(touch_shift_x, touch_shift_y, 1 | 8);
        let ev_ts = wg_frame(0, 16);
        wg_mouse(touch_shift_x, touch_shift_y, 0);
        assert_ne!(ev_ts & wg::EV_BLIP as i32, 0, "portrait touch SHIFT should trigger");
        assert_eq!(wg_stat(1), 1);

        for _ in 0..35 {
            wg_frame(0, 16);
        }
        assert_eq!(wg_key('f' as i32), 1);
        let ev_f = wg_frame(0, 16);
        assert_ne!(ev_f & wg::EV_BLIP as i32, 0, "'f' key should shift back");
        assert_eq!(wg_stat(1), 2);
    }
}
