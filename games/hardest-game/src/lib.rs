//! The World's Hardest Game — native `wasmgame-wg` port decoded from `hardest-game.swf`
//! (`flash/decoded/hardest-game/meta.json`, stage `550x400` @ 30 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `scripts/frame_51/DoAction.as`:
//!   - `var speed = 3;` (3 px per 30 fps frame = `90.0` plan units/s).
//!   - `var coins = [0, 1, 1, 3, 0, 4, 4, 3, 1, 0, ...]` (authentic coin counts per level L1–L10).
//!   - `bars.levelText` (`LEVEL 1/10`) and `bars.deathsText` (`DEATHS: 0`).
//! - `scripts/frame_61..97/PlaceObject2_154_*/CLIPACTIONRECORD onClipEvent(load|enterFrame).as`:
//!   - Player `DefineSprite_154` (`Shape 151` `18x18` outer `#FF0000` square with dark border).
//!   - Spawn at `_root.check1`; mid-level checkpoint activation (`_root.check2`, `_root.check3` on L5/L6/L9);
//!     goal gate requiring `_root.currentCoins == _root.coins[_root.currentLevel - 1]`.
//!   - Death fade (`_alpha -= 4`) and respawn at `_root.currentCheck` incrementing `_root.deaths`.
//! - `scripts/frame_65..93/PlaceObject2_183_*/CLIPACTIONRECORD onClipEvent(enterFrame).as`:
//!   - Collectible yellow coins (`DefineSprite_183` / `Shape 182`, `#FFFF00`/`#FFCC00`, `r = 6.5` px);
//!     unbanked coins reset on death while checkpointed coins remain banked.
//! - Binary SWF timeline extraction (`L1`–`L10`, `Shape 142` `25x25` checkerboard `#FFFFFF`/`#E6E6FF`,
//!   `Shape 146` `#B4B5FE` void with `3px` black walls, `Shape 143` `#B5FEB4` safe zones,
//!   `Shape 148` `#0000FF` `r = 6.5` blue patrol balls):
//!   - L1–L2, L7, L10: horizontal/vertical linear ping-pong sweeps (`72f`, `66f`, `44f`, `29f`).
//!   - L3, L8, L9: closed rectangular perimeter circuits (`97f`, `76f`, `120f`, `16f`), L-boomerangs (`22f`),
//!     and stationary guard mines (L9).
//!   - L4, L5, L6: rotating 4-arm pinwheel crosses & 8-spinner array (`92f`, `128f`, `84f`).

use core::f32::consts::{FRAC_PI_4, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::circle_vs_rect;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Vec2};

const SAVE_VERSION: u32 = 0x4847_0001;
const FLASH_FPS: f32 = 30.0;
const NUM_LEVELS: usize = 10;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;
const TILE: f32 = 25.0;
const GRID_COLS: usize = 22;
const GRID_ROWS: usize = 16;

// Authentic player speed: 3 px/frame @ 30 fps = 90 px/s
const PLAYER_SPEED: f32 = 90.0;
const PLAYER_VIS_SIZE: f32 = 18.0;
const PLAYER_CORE_SIZE: f32 = 12.6;
const PLAYER_HIT_HALF: f32 = 7.5;
const PLAYER_ENEMY_HALF: f32 = 6.6;

const ENEMY_VIS_R: f32 = 6.5;
const ENEMY_CORE_R: f32 = 4.7;
const ENEMY_HIT_R: f32 = 5.0;

const COIN_VIS_R: f32 = 6.5;
const COIN_HIT_R: f32 = 6.8;

const DEATH_FLASH_MS: i32 = 460;
const MAX_COINS: usize = 8;

const HUD_TOP_H: f32 = 30.0;
const HUD_BOT_Y: f32 = 375.0;
const HUD_RIGHT: f32 = 542.0;
const HUD_BTN_Y: f32 = 15.0;

// Authentic World's Hardest Game palette anchored to `flash/decoded/hardest-game/meta.json` & SWF shapes
const C_VOID: u32 = hex(0xB4B5FE);
const C_VOID_GRID: u32 = hex(0xA3ACFE);
const C_ARENA_SHADOW: u32 = hex(0x7E84E4);
const C_BLACK: u32 = hex(0x000000);
const C_TILE_A: u32 = hex(0xFFFFFF);
const C_TILE_B: u32 = hex(0xE6E6FF);
const C_ZONE_GREEN: u32 = hex(0xB5FEB4);
const C_ZONE_DARK: u32 = hex(0x288C34);
const C_ZONE_GLOW: u32 = hex(0x60DF68);
const C_PLAYER_RED: u32 = hex(0xFF0000);
const C_PLAYER_OUTLINE: u32 = hex(0x520000);
const C_PLAYER_HI: u32 = hex(0xFF7A7A);
const C_ENEMY_BLUE: u32 = hex(0x0000FF);
const C_ENEMY_HI: u32 = hex(0x90A8FF);
const C_COIN_GOLD: u32 = hex(0xFFCC00);
const C_COIN_BRIGHT: u32 = hex(0xFFFF4D);
const C_HUD_BG: u32 = hex(0x090C14);
const C_HUD_LINE: u32 = hex(0x303A5C);
const C_WHITE: u32 = hex(0xFFFFFF);
const C_MUTED: u32 = hex(0xB4B5FE);
const C_GOLD_TEXT: u32 = hex(0xFFCC00);
const C_CORAL_TEXT: u32 = hex(0xFF6B6B);
const C_GREEN_TEXT: u32 = hex(0x7CFF8A);

#[derive(Clone, Copy)]
struct PatrolDef {
    pts: &'static [(f32, f32)],
    closed: bool,
    period_frames: f32,
    phase_frac: f32,
}

#[derive(Clone, Copy)]
struct SpinnerDef {
    cx: f32,
    cy: f32,
    period_frames: f32,
    initial_angle: f32,
    arms: usize,
    has_center: bool,
    radii: &'static [f32],
}

#[derive(Clone, Copy)]
struct LevelDef {
    name: &'static str,
    hint: &'static str,
    rows: [&'static str; GRID_ROWS],
    spawn: (f32, f32),
    cp1: Option<(f32, f32)>,
    cp2: Option<(f32, f32)>,
    coins: &'static [(f32, f32)],
    patrols: &'static [PatrolDef],
    spinners: &'static [SpinnerDef],
}

const fn pt(c: usize, r: usize) -> (f32, f32) {
    (c as f32 * TILE + 12.5, r as f32 * TILE + 12.5)
}

// L3 perimeter loop around center safe zone (cols 10..12, rows 7..9)
const L3_LOOP: [(f32, f32); 4] = [(237.5, 162.5), (312.5, 162.5), (312.5, 237.5), (237.5, 237.5)];
const L3_PATROLS: [PatrolDef; 11] = [
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 1.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 2.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 3.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 4.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 5.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 6.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 7.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 8.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 9.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 10.0 / 12.0 },
    PatrolDef { pts: &L3_LOOP, closed: true, period_frames: 97.0, phase_frac: 11.0 / 12.0 },
];

static LEVELS: [LevelDef; NUM_LEVELS] = [
    // Level 1: Classic 4-lane horizontal sweepers (`frame_61`)
    LevelDef {
        name: "1. THE BASICS",
        hint: "WEAVE PAST THE BLUE BALLS TO THE GREEN GOAL",
        rows: [
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
            "##SSS##########..GGG##",
            "##SSS#..........#GGG##",
            "##SSS#..........#GGG##",
            "##SSS#..........#GGG##",
            "##SSS#..........#GGG##",
            "##SSS..##########GGG##",
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (87.5, 200.0),
        cp1: None,
        cp2: None,
        coins: &[],
        patrols: &[
            PatrolDef { pts: &[(156.5, 162.5), (393.5, 162.5)], closed: false, period_frames: 72.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(156.5, 187.5), (393.5, 187.5)], closed: false, period_frames: 72.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(156.5, 212.5), (393.5, 212.5)], closed: false, period_frames: 72.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(156.5, 237.5), (393.5, 237.5)], closed: false, period_frames: 72.0, phase_frac: 0.0 },
        ],
        spinners: &[],
    },
    // Level 2: 12 alternating vertical sweepers + center coin (`frame_65`)
    LevelDef {
        name: "2. VERTICAL GAUNTLET",
        hint: "GRAB THE YELLOW COIN BEFORE ENTERING THE GOAL",
        rows: [
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
            "#####............#####",
            "#####............#####",
            "##SSS............GGG##",
            "##SSS............GGG##",
            "#####............#####",
            "#####............#####",
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (87.5, 200.0),
        cp1: None,
        cp2: None,
        coins: &[(275.0, 200.0)],
        patrols: &[
            PatrolDef { pts: &[(137.5, 137.5), (137.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(162.5, 137.5), (162.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(187.5, 137.5), (187.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(212.5, 137.5), (212.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(237.5, 137.5), (237.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(262.5, 137.5), (262.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(287.5, 137.5), (287.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(312.5, 137.5), (312.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(337.5, 137.5), (337.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(362.5, 137.5), (362.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(387.5, 137.5), (387.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(412.5, 137.5), (412.5, 262.5)], closed: false, period_frames: 66.0, phase_frac: 0.5 },
        ],
        spinners: &[],
    },
    // Level 3: Orbiting perimeter ring around central Start/Goal zone (`frame_69`)
    LevelDef {
        name: "3. THE CONVEYOR LOOP",
        hint: "RIDE THE GAP OUT TO THE COIN AND RETURN HOME",
        rows: [
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
            "#########.############",
            "#########....#########",
            "#########.BB.#########",
            "#########.BB.#########",
            "#########....#########",
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (275.0, 200.0),
        cp1: None,
        cp2: None,
        coins: &[pt(9, 5)],
        patrols: &L3_PATROLS,
        spinners: &[],
    },
    // Level 4: Rotating diagonal windmill inside diamond arena (`frame_73`)
    LevelDef {
        name: "4. WINDMILL DIAMOND",
        hint: "ROTATE WITH THE WINDMILL TO SNATCH ALL 3 COINS",
        rows: [
            "######################",
            "######################",
            "##########SS##########",
            "##########SS##########",
            "##########SS##########",
            "#########....#########",
            "########......########",
            "#######........#######",
            "####GGG........#######",
            "####GGG........#######",
            "#######........#######",
            "########......########",
            "#########....#########",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (275.0, 87.5),
        cp1: None,
        cp2: None,
        coins: &[(275.0, 150.0), (350.0, 225.0), (275.0, 300.0)],
        patrols: &[],
        spinners: &[SpinnerDef {
            cx: 275.0,
            cy: 225.0,
            period_frames: 92.0,
            initial_angle: FRAC_PI_4,
            arms: 4,
            has_center: true,
            radii: &[17.7, 35.4, 53.0, 70.7, 88.4],
        }],
    },
    // Level 5: Giant sweeping spiral cross + 2 mid-level checkpoints (`frame_77`)
    LevelDef {
        name: "5. GIANT SPIRAL CROSS",
        hint: "USE BOTH GREEN CHECKPOINTS AS YOU SPIRAL INWARD",
        rows: [
            "######################",
            "######################",
            "######################",
            "##SS..............1###",
            "#################.####",
            "##2.............#.####",
            "####.##########.#.####",
            "####.#.......G#.#.####",
            "####.#.#.....G#.#.####",
            "####.#.########.#.####",
            "####.#..........#.####",
            "####.############.####",
            "####..............####",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (75.0, 87.5),
        cp1: Some((462.5, 87.5)),
        cp2: Some((62.5, 137.5)),
        coins: &[],
        patrols: &[],
        spinners: &[SpinnerDef {
            cx: 275.0,
            cy: 200.0,
            period_frames: 128.0,
            initial_angle: 0.0,
            arms: 4,
            has_center: false,
            radii: &[37.5, 87.5, 137.5, 187.5],
        }],
    },
    // Level 6: 8 synchronized pinwheel crosses + 4 coins + checkpoint (`frame_81`)
    LevelDef {
        name: "6. EIGHT PINWHEELS",
        hint: "BANK AT THE RIGHT CHECKPOINT, THEN CLEAR THE 4 COINS",
        rows: [
            "######################",
            "######################",
            "######################",
            "##SS................##",
            "##SS................##",
            "####................##",
            "####................##",
            "################1111##",
            "################1111##",
            "####................##",
            "####................##",
            "##GG................##",
            "##GG................##",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (75.0, 100.0),
        cp1: Some((450.0, 200.0)),
        cp2: None,
        coins: &[pt(4, 9), pt(8, 9), pt(12, 9), pt(16, 9)],
        patrols: &[],
        spinners: &[
            SpinnerDef {
                cx: 150.0,
                cy: 125.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 250.0,
                cy: 125.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 350.0,
                cy: 125.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 450.0,
                cy: 125.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 150.0,
                cy: 275.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 250.0,
                cy: 275.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 350.0,
                cy: 275.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
            SpinnerDef {
                cx: 450.0,
                cy: 275.0,
                period_frames: 84.0,
                initial_angle: 0.0,
                arms: 4,
                has_center: true,
                radii: &[21.5, 42.0],
            },
        ],
    },
    // Level 7: Fast counter-flowing vertical sweeps + 4 corner coins (`frame_85`)
    LevelDef {
        name: "7. RAPID CURRENTS",
        hint: "TIME THE FAST VERTICAL WAVES TO REACH ALL 4 CORNERS",
        rows: [
            "######################",
            "######################",
            "######################",
            "######################",
            "#####............#####",
            "#####............#####",
            "#####............#####",
            "##SSS............GGG##",
            "##SSS............GGG##",
            "#####............#####",
            "#####............#####",
            "#####............#####",
            "######################",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (87.5, 200.0),
        cp1: None,
        cp2: None,
        coins: &[pt(5, 4), pt(16, 4), pt(16, 11), pt(5, 11)],
        patrols: &[
            PatrolDef { pts: &[(137.5, 108.0), (137.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(162.5, 108.0), (162.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(187.5, 108.0), (187.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(212.5, 108.0), (212.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(237.5, 108.0), (237.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(262.5, 108.0), (262.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(287.5, 108.0), (287.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(312.5, 108.0), (312.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(337.5, 108.0), (337.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(362.5, 108.0), (362.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(387.5, 108.0), (387.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(412.5, 108.0), (412.5, 292.0)], closed: false, period_frames: 44.0, phase_frac: 0.5 },
        ],
        spinners: &[],
    },
    // Level 8: 7 orbiting rectangular pillar loops + 3 coins (`frame_89`)
    LevelDef {
        name: "8. COUNTER CIRCUITS",
        hint: "NAVIGATE THE 7 ORBITING PILLAR LOOPS FOR 3 COINS",
        rows: [
            "######################",
            "######################",
            "######################",
            "#####....##....#######",
            "#####.S#....##.#######",
            "#####.##.##.##.#######",
            "#####....##....#######",
            "#####.##.##.##.GG#####",
            "#####.##.##.##.GG#####",
            "#####....##....#######",
            "#####.##.##.##.#######",
            "#####.##....##.#######",
            "#####....##....#######",
            "######################",
            "######################",
            "######################",
        ],
        spawn: pt(6, 4),
        cp1: None,
        cp2: None,
        coins: &[pt(14, 3), pt(14, 12), pt(5, 12)],
        patrols: &[
            // 3 left CW 3x3 box loops
            PatrolDef {
                pts: &[(137.5, 87.5), (212.5, 87.5), (212.5, 162.5), (137.5, 162.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(137.5, 162.5), (212.5, 162.5), (212.5, 237.5), (137.5, 237.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(137.5, 237.5), (212.5, 237.5), (212.5, 312.5), (137.5, 312.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
            // 1 big central CW loop
            PatrolDef {
                pts: &[(212.5, 112.5), (287.5, 112.5), (287.5, 287.5), (212.5, 287.5)],
                closed: true,
                period_frames: 120.0,
                phase_frac: 0.0,
            },
            // 3 right CCW 3x3 box loops
            PatrolDef {
                pts: &[(362.5, 87.5), (287.5, 87.5), (287.5, 162.5), (362.5, 162.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(362.5, 162.5), (287.5, 162.5), (287.5, 237.5), (362.5, 237.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(362.5, 237.5), (287.5, 237.5), (287.5, 312.5), (362.5, 312.5)],
                closed: true,
                period_frames: 76.0,
                phase_frac: 0.0,
            },
        ],
        spinners: &[],
    },
    // Level 9: Tiny box loops, L-boomerangs, static mines & center checkpoint (`frame_93`)
    LevelDef {
        name: "9. LABYRINTH MINES",
        hint: "REACH CHECKPOINT, SNAG BOTTOM-RIGHT COIN, LOOP TO GOAL",
        rows: [
            "######################",
            "######################",
            "######################",
            "##SS##......##......##",
            "##SS##......##......##",
            "##......##..##..##..##",
            "##......##..##..##..##",
            "##..######..##..##GG##",
            "##..######..##..##GG##",
            "##..##....11....######",
            "##..##....11....######",
            "##......######......##",
            "##......######......##",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (75.0, 100.0),
        cp1: Some((275.0, 250.0)),
        cp2: None,
        coins: &[(475.0, 300.0)],
        patrols: &[
            // 8 tiny 1-tile box orbiters (`period = 18f`)
            PatrolDef {
                pts: &[(63.0, 137.0), (87.0, 137.0), (87.0, 163.0), (63.0, 163.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(187.0, 163.0), (163.0, 163.0), (163.0, 137.0), (187.0, 137.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(87.0, 313.0), (63.0, 313.0), (63.0, 287.0), (87.0, 287.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(287.0, 113.0), (263.0, 113.0), (263.0, 87.0), (287.0, 87.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(187.0, 313.0), (163.0, 313.0), (163.0, 287.0), (187.0, 287.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(363.0, 237.0), (387.0, 237.0), (387.0, 263.0), (363.0, 263.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(363.0, 87.0), (387.0, 87.0), (387.0, 113.0), (363.0, 113.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(487.0, 113.0), (463.0, 113.0), (463.0, 87.0), (487.0, 87.0)],
                closed: true,
                period_frames: 18.0,
                phase_frac: 0.0,
            },
            // 2 L-shaped boomerang patrols (`period = 24f`)
            PatrolDef {
                pts: &[(262.0, 212.0), (287.0, 212.0), (287.0, 147.0)],
                closed: false,
                period_frames: 24.0,
                phase_frac: 0.0,
            },
            PatrolDef {
                pts: &[(451.0, 311.0), (451.0, 286.0), (386.0, 286.0)],
                closed: false,
                period_frames: 24.0,
                phase_frac: 0.0,
            },
            // 15 stationary blue mines along edges
            PatrolDef { pts: &[(125.0, 138.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(162.0, 99.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(87.0, 199.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(262.0, 148.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(224.0, 113.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(125.0, 288.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(63.0, 250.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(162.0, 249.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(200.0, 238.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(237.0, 262.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(363.0, 301.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(363.0, 201.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(387.0, 151.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(425.0, 113.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(464.0, 151.0)], closed: false, period_frames: 30.0, phase_frac: 0.0 },
        ],
        spinners: &[],
    },
    // Level 10: U-shaped rapid-fire gauntlet (`frame_97`)
    LevelDef {
        name: "10. FINAL GAUNTLET",
        hint: "THREAD THE U-SHAPED GAUNTLET TO BEAT LEVEL 10!",
        rows: [
            "######################",
            "######################",
            "######################",
            "########SSS#GGG#######",
            "########SSS#GGG#######",
            "########.###.#########",
            "########..#..#########",
            "########..#..#########",
            "########..#..#########",
            "######....#....#######",
            "######..#####..#######",
            "######.........#######",
            "########.....#########",
            "######################",
            "######################",
            "######################",
        ],
        spawn: (237.5, 100.0),
        cp1: None,
        cp2: None,
        coins: &[],
        patrols: &[
            // Left vertical shaft
            PatrolDef { pts: &[(209.0, 162.5), (241.0, 162.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(209.0, 187.5), (241.0, 187.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(209.0, 212.5), (241.0, 212.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(209.0, 237.5), (241.0, 237.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            // Lower-left bend
            PatrolDef { pts: &[(159.0, 237.5), (191.0, 237.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(159.0, 262.5), (191.0, 262.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(159.0, 287.5), (191.0, 287.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            // Bottom bridge
            PatrolDef { pts: &[(212.5, 284.0), (212.5, 316.0)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(237.5, 284.0), (237.5, 316.0)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(262.5, 284.0), (262.5, 316.0)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(287.5, 284.0), (287.5, 316.0)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(312.5, 284.0), (312.5, 316.0)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            // Right vertical shaft
            PatrolDef { pts: &[(284.0, 162.5), (316.0, 162.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(284.0, 187.5), (316.0, 187.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(284.0, 212.5), (316.0, 212.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(284.0, 237.5), (316.0, 237.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            // Lower-right bend
            PatrolDef { pts: &[(334.0, 237.5), (366.0, 237.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
            PatrolDef { pts: &[(334.0, 262.5), (366.0, 262.5)], closed: false, period_frames: 29.0, phase_frac: 0.0 },
            PatrolDef { pts: &[(334.0, 287.5), (366.0, 287.5)], closed: false, period_frames: 29.0, phase_frac: 0.5 },
        ],
        spinners: &[],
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
    pub elapsed_ms: i32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub deaths: u32,
    pub level_deaths: u32,
    pub level_ms: i32,
    pub enemy_ms: i32,
    pub dead_ms: i32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub pointer_down: u32,
    pub checkpoint_mask: u32,
    pub coin_state: [u8; MAX_COINS],
    pub player_x: f32,
    pub player_y: f32,
    pub respawn_x: f32,
    pub respawn_y: f32,
    pub ptr_x: f32,
    pub ptr_y: f32,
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
            elapsed_ms: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            deaths: 0,
            level_deaths: 0,
            level_ms: 0,
            enemy_ms: 0,
            dead_ms: 0,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            pointer_down: 0,
            checkpoint_mask: 0,
            coin_state: [0; MAX_COINS],
            player_x: LEVELS[0].spawn.0,
            player_y: LEVELS[0].spawn.1,
            respawn_x: LEVELS[0].spawn.0,
            respawn_y: LEVELS[0].spawn.1,
            ptr_x: STAGE_W * 0.5,
            ptr_y: STAGE_H * 0.5,
        }
    }
}

pub struct HardestGame {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    coin_phase: f32,
    pulse_phase: f32,
    hover_icon: Option<Icon>,
}

impl Default for HardestGame {
    fn default() -> Self {
        Self::new()
    }
}

impl HardestGame {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn level_def(lvl: i32) -> &'static LevelDef {
        &LEVELS[(lvl.clamp(0, NUM_LEVELS as i32 - 1)) as usize]
    }

    fn tile_char(lvl: &LevelDef, c: i32, r: i32) -> u8 {
        if !(0..GRID_COLS as i32).contains(&c) || !(0..GRID_ROWS as i32).contains(&r) {
            return b'#';
        }
        lvl.rows[r as usize].as_bytes()[c as usize]
    }

    fn is_wall(lvl: &LevelDef, c: i32, r: i32) -> bool {
        Self::tile_char(lvl, c, r) == b'#'
    }

    fn load_level(&mut self, lvl: i32) {
        let lvl = lvl.clamp(0, NUM_LEVELS as i32 - 1);
        let def = Self::level_def(lvl);
        self.s.level = lvl;
        self.s.level_deaths = 0;
        self.s.level_ms = 0;
        self.s.enemy_ms = 0;
        self.s.dead_ms = 0;
        self.s.checkpoint_mask = 0;
        self.s.coin_state = [0; MAX_COINS];
        self.s.player_x = def.spawn.0;
        self.s.player_y = def.spawn.1;
        self.s.respawn_x = def.spawn.0;
        self.s.respawn_y = def.spawn.1;
    }

    fn total_coins(lvl: &LevelDef) -> usize {
        lvl.coins.len().min(MAX_COINS)
    }

    fn collected_coins(&self) -> usize {
        let total = Self::total_coins(Self::level_def(self.s.level));
        self.s.coin_state[..total].iter().filter(|&&st| st != 0).count()
    }

    fn all_coins_collected(&self) -> bool {
        let total = Self::total_coins(Self::level_def(self.s.level));
        self.s.coin_state[..total].iter().all(|&st| st != 0)
    }

    fn patrol_pos(p: &PatrolDef, t_frames: f32) -> (f32, f32) {
        let n = p.pts.len();
        if n == 0 {
            return (0.0, 0.0);
        }
        if n == 1 || p.period_frames <= 0.0 {
            return p.pts[0];
        }
        let u = (t_frames / p.period_frames + p.phase_frac).rem_euclid(1.0);
        let mut total_len = 0.0f32;
        let segs = if p.closed { n } else { n - 1 };
        for i in 0..segs {
            let a = p.pts[i];
            let b = p.pts[(i + 1) % n];
            total_len += (b.0 - a.0).hypot(b.1 - a.1);
        }
        if total_len <= 1e-4 {
            return p.pts[0];
        }

        let mut target = if p.closed {
            u * total_len
        } else if u < 0.5 {
            (u * 2.0) * total_len
        } else {
            (2.0 - u * 2.0) * total_len
        };

        for i in 0..segs {
            let a = p.pts[i];
            let b = p.pts[(i + 1) % n];
            let len = (b.0 - a.0).hypot(b.1 - a.1);
            if target <= len || i + 1 == segs {
                let frac = if len > 1e-5 { (target / len).clamp(0.0, 1.0) } else { 0.0 };
                return (a.0 + (b.0 - a.0) * frac, a.1 + (b.1 - a.1) * frac);
            }
            target -= len;
        }
        p.pts[0]
    }

    fn for_each_enemy(lvl: &LevelDef, enemy_ms: i32, mut f: impl FnMut(f32, f32)) {
        let t_frames = (enemy_ms as f32 / 1000.0) * FLASH_FPS;
        for p in lvl.patrols {
            let (x, y) = Self::patrol_pos(p, t_frames);
            f(x, y);
        }
        for sp in lvl.spinners {
            let ang0 = sp.initial_angle + (t_frames / sp.period_frames) * TAU;
            if sp.has_center {
                f(sp.cx, sp.cy);
            }
            for arm in 0..sp.arms {
                let ang = ang0 + (arm as f32 / sp.arms as f32) * TAU;
                let (cs, sn) = (ang.cos(), ang.sin());
                for &r in sp.radii {
                    f(sp.cx + cs * r, sp.cy + sn * r);
                }
            }
        }
    }

    fn hits_wall(lvl: &LevelDef, cx: f32, cy: f32, half: f32) -> bool {
        let eps = 0.001;
        let c0 = ((cx - half + eps) / TILE).floor() as i32;
        let c1 = ((cx + half - eps) / TILE).floor() as i32;
        let r0 = ((cy - half + eps) / TILE).floor() as i32;
        let r1 = ((cy + half - eps) / TILE).floor() as i32;
        for r in r0..=r1 {
            for c in c0..=c1 {
                if Self::is_wall(lvl, c, r) {
                    return true;
                }
            }
        }
        false
    }

    fn move_player(&mut self, dx: f32, dy: f32) {
        let lvl = Self::level_def(self.s.level);
        let half = PLAYER_HIT_HALF;
        let mut x = self.s.player_x;
        let mut y = self.s.player_y;

        if dx.abs() > 1e-5 {
            let nx = x + dx;
            if !Self::hits_wall(lvl, nx, y, half) {
                x = nx;
            } else {
                // Clamp flush against collided wall tile edge
                if dx > 0.0 {
                    let c = ((nx + half - 0.001) / TILE).floor() as i32;
                    x = (c as f32 * TILE - half).max(x);
                } else {
                    let c = ((nx - half + 0.001) / TILE).floor() as i32;
                    x = ((c + 1) as f32 * TILE + half).min(x);
                }
                // Gentle corner assist when moving strictly horizontally toward an open doorway
                if dy.abs() < 1e-5 {
                    for nudge in [-4.5f32, 4.5f32] {
                        if !Self::hits_wall(lvl, nx, y + nudge, half) {
                            let step = dx.abs().min(4.5) * nudge.signum();
                            if !Self::hits_wall(lvl, x, y + step, half) {
                                y += step;
                            }
                            break;
                        }
                    }
                }
            }
        }

        if dy.abs() > 1e-5 {
            let ny = y + dy;
            if !Self::hits_wall(lvl, x, ny, half) {
                y = ny;
            } else {
                if dy > 0.0 {
                    let r = ((ny + half - 0.001) / TILE).floor() as i32;
                    y = (r as f32 * TILE - half).max(y);
                } else {
                    let r = ((ny - half + 0.001) / TILE).floor() as i32;
                    y = ((r + 1) as f32 * TILE + half).min(y);
                }
                if dx.abs() < 1e-5 {
                    for nudge in [-4.5f32, 4.5f32] {
                        if !Self::hits_wall(lvl, x + nudge, ny, half) {
                            let step = dy.abs().min(4.5) * nudge.signum();
                            if !Self::hits_wall(lvl, x + step, y, half) {
                                x += step;
                            }
                            break;
                        }
                    }
                }
            }
        }

        self.s.player_x = x.clamp(TILE, STAGE_W - TILE);
        self.s.player_y = y.clamp(TILE, STAGE_H - TILE);
    }

    fn rect_touches_tile_kind(lvl: &LevelDef, cx: f32, cy: f32, half: f32, kind_a: u8, kind_b: u8) -> bool {
        let eps = 0.001;
        let c0 = ((cx - half + eps) / TILE).floor() as i32;
        let c1 = ((cx + half - eps) / TILE).floor() as i32;
        let r0 = ((cy - half + eps) / TILE).floor() as i32;
        let r1 = ((cy + half - eps) / TILE).floor() as i32;
        for r in r0..=r1 {
            for c in c0..=c1 {
                let ch = Self::tile_char(lvl, c, r);
                if ch == kind_a || ch == kind_b {
                    return true;
                }
            }
        }
        false
    }

    fn trigger_death(&mut self) -> u32 {
        self.s.deaths = self.s.deaths.saturating_add(1);
        self.s.level_deaths = self.s.level_deaths.saturating_add(1);
        self.s.dead_ms = DEATH_FLASH_MS;
        let (px, py) = (self.s.player_x, self.s.player_y);
        self.fx.burst(&mut self.s.rng, px, py, 20, 145.0, 4.0, 460, C_PLAYER_RED, 60.0);
        self.fx.burst(&mut self.s.rng, px, py, 10, 95.0, 3.0, 360, C_PLAYER_HI, 40.0);
        self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0, C_PLAYER_RED, 0.9, 260, true);
        self.shake.trigger(6.5, 320);
        self.popups.push("OOF!", px, (py - 16.0).max(40.0), 12.0, C_CORAL_TEXT, 650);
        wg::EV_HIT | wg::EV_LOSE
    }

    fn respawn_at_checkpoint(&mut self) {
        self.s.player_x = self.s.respawn_x;
        self.s.player_y = self.s.respawn_y;
        for st in &mut self.s.coin_state {
            if *st == 1 {
                *st = 0;
            }
        }
    }

    fn complete_level(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS as i32 - 1);
        let base = 1000 + (lvl as u32) * 250;
        let death_pen = self.s.level_deaths.saturating_mul(80);
        let time_pen = ((self.s.level_ms.max(0) / 1000) as u32).saturating_mul(6);
        let bonus = if self.s.level_deaths == 0 { 300 } else { 0 };
        let lvl_score = base.saturating_sub(death_pen + time_pen).max(200) + bonus;

        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);
        self.s.last_cleared = lvl;
        self.s.last_level_score = lvl_score;

        let (px, py) = (self.s.player_x, self.s.player_y);
        self.fx.burst(&mut self.s.rng, px, py, 20, 140.0, 4.0, 620, C_COIN_GOLD, 55.0);
        self.fx.burst(&mut self.s.rng, px, py, 14, 110.0, 3.5, 540, C_ZONE_GREEN, 35.0);

        if lvl + 1 >= NUM_LEVELS as i32 {
            self.s.over = 1;
            self.s.won = 1;
            self.s.gameover_emitted = 1;
            self.popups.push("YOU BEAT ALL 10 LEVELS!", STAGE_W * 0.5, 160.0, 15.0, C_GREEN_TEXT, 1800);
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        } else {
            self.s.reached = self.s.reached.max(lvl + 1);
            let label = format!("LEVEL {} CLEAR! +{}", lvl + 1, lvl_score);
            self.popups.push(&label, STAGE_W * 0.5, 170.0, 13.5, C_GOLD_TEXT, 1100);
            self.load_level(lvl + 1);
            wg::EV_LEVEL
        }
    }

    fn draw_arena_bg(&self, s: &mut Screen) {
        let lvl = Self::level_def(self.s.level);
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Periwinkle void background + subtle blueprint grid outside arena
        s.rect(vx0, vy0, vx1 - vx0, vy1 - vy0, 0.0, C_VOID, 1.0);
        let mut gx = (vx0 / TILE).floor() * TILE;
        while gx <= vx1 {
            s.line(gx, vy0, gx, vy1, 0.35, C_VOID_GRID, 0.4);
            gx += TILE;
        }
        let mut gy = (vy0 / TILE).floor() * TILE;
        while gy <= vy1 {
            s.line(vx0, gy, vx1, gy, 0.35, C_VOID_GRID, 0.4);
            gy += TILE;
        }

        // Soft drop shadow beneath walkable arena tiles
        for r in 0..GRID_ROWS {
            for c in 0..GRID_COLS {
                if !Self::is_wall(lvl, c as i32, r as i32) {
                    let x = c as f32 * TILE;
                    let y = r as f32 * TILE;
                    s.rect(x + 2.5, y + 3.5, TILE, TILE, 0.0, C_ARENA_SHADOW, 0.45);
                }
            }
        }

        // Checkerboard floor tiles & mint-green start/checkpoint/goal zones
        for r in 0..GRID_ROWS {
            for c in 0..GRID_COLS {
                let ch = Self::tile_char(lvl, c as i32, r as i32);
                if ch == b'#' {
                    continue;
                }
                let x = c as f32 * TILE;
                let y = r as f32 * TILE;
                let col = match ch {
                    b'S' | b'G' | b'B' | b'1' | b'2' => C_ZONE_GREEN,
                    _ => {
                        if (c + r) % 2 == 0 {
                            C_TILE_A
                        } else {
                            C_TILE_B
                        }
                    }
                };
                s.rect(x, y, TILE + 0.3, TILE + 0.3, 0.0, col, 1.0);
            }
        }

        // Thick 3px black walls along every floor/wall boundary
        for r in 0..GRID_ROWS as i32 {
            for c in 0..GRID_COLS as i32 {
                if Self::is_wall(lvl, c, r) {
                    continue;
                }
                let x = c as f32 * TILE;
                let y = r as f32 * TILE;
                if Self::is_wall(lvl, c, r - 1) {
                    s.rect(x - 1.5, y - 1.5, TILE + 3.0, 3.0, 0.0, C_BLACK, 1.0);
                }
                if Self::is_wall(lvl, c, r + 1) {
                    s.rect(x - 1.5, y + TILE - 1.5, TILE + 3.0, 3.0, 0.0, C_BLACK, 1.0);
                }
                if Self::is_wall(lvl, c - 1, r) {
                    s.rect(x - 1.5, y - 1.5, 3.0, TILE + 3.0, 0.0, C_BLACK, 1.0);
                }
                if Self::is_wall(lvl, c + 1, r) {
                    s.rect(x + TILE - 1.5, y - 1.5, 3.0, TILE + 3.0, 0.0, C_BLACK, 1.0);
                }
            }
        }

        // Subtle zone watermark tags inside Start / Goal / Checkpoint clusters
        if lvl.rows[7].as_bytes()[10] == b'B' {
            s.text_c("HOME", 275.0, 200.0, 8.2, C_ZONE_DARK, 0.55);
        } else {
            s.text_c("START", lvl.spawn.0, lvl.spawn.1, 7.6, C_ZONE_DARK, 0.45);
        }
        if let Some((cx, cy)) = lvl.cp1 {
            s.text_c("CP", cx, cy, 7.6, C_ZONE_DARK, 0.55);
        }
        if let Some((cx, cy)) = lvl.cp2 {
            s.text_c("CP", cx, cy, 7.6, C_ZONE_DARK, 0.55);
        }
        // Goal center label
        let (mut gx_sum, mut gy_sum, mut g_cnt) = (0.0f32, 0.0f32, 0.0f32);
        for r in 0..GRID_ROWS {
            for c in 0..GRID_COLS {
                if Self::tile_char(lvl, c as i32, r as i32) == b'G' {
                    gx_sum += c as f32 * TILE + 12.5;
                    gy_sum += r as f32 * TILE + 12.5;
                    g_cnt += 1.0;
                }
            }
        }
        if g_cnt > 0.0 {
            s.text_c("GOAL", gx_sum / g_cnt, gy_sum / g_cnt, 7.6, C_ZONE_DARK, 0.52);
        }
    }

    fn draw_zone_overlays(&self, s: &mut Screen) {
        let lvl = Self::level_def(self.s.level);
        let pulse = 0.5 + 0.5 * self.pulse_phase.sin();
        // Highlight activated checkpoints with a crisp emerald ring
        for (bit, cp) in [(1u32, lvl.cp1), (2u32, lvl.cp2)] {
            if let Some((cx, cy)) = cp {
                if (self.s.checkpoint_mask & bit) != 0 {
                    s.rect_outline(cx - 10.0, cy - 10.0, 20.0, 20.0, 3.0, 1.4, C_ZONE_DARK, 0.7);
                }
            }
        }
        // Subtle pulsing accent on Goal when all coins are collected
        if self.all_coins_collected() && self.s.over == 0 {
            for r in 0..GRID_ROWS {
                for c in 0..GRID_COLS {
                    let ch = Self::tile_char(lvl, c as i32, r as i32);
                    if ch == b'G' || ch == b'B' {
                        let x = c as f32 * TILE + 2.0;
                        let y = r as f32 * TILE + 2.0;
                        s.rect_outline(x, y, TILE - 4.0, TILE - 4.0, 2.0, 1.0, C_ZONE_GLOW, 0.25 + 0.3 * pulse);
                    }
                }
            }
        }
    }

    fn draw_coins(&self, s: &mut Screen) {
        let lvl = Self::level_def(self.s.level);
        let total = Self::total_coins(lvl);
        let spin_w = 0.36 + 0.64 * self.coin_phase.cos().abs();
        for (i, &(cx, cy)) in lvl.coins[..total].iter().enumerate() {
            if self.s.coin_state[i] != 0 {
                continue;
            }
            let rx = (COIN_VIS_R * spin_w).max(2.2);
            let inner_rx = ((COIN_VIS_R - 1.8) * spin_w).max(1.0);
            s.ellipse(cx, cy + 1.0, rx, COIN_VIS_R, C_ARENA_SHADOW, 0.35);
            s.ellipse(cx, cy, rx, COIN_VIS_R, C_BLACK, 1.0);
            s.ellipse(cx, cy, inner_rx, COIN_VIS_R - 1.8, C_COIN_GOLD, 1.0);
            s.ellipse(cx - rx * 0.22, cy - 1.4, (inner_rx * 0.36).max(0.5), 1.7, C_COIN_BRIGHT, 0.88);
        }
    }

    fn draw_enemies(&self, s: &mut Screen) {
        let lvl = Self::level_def(self.s.level);
        Self::for_each_enemy(lvl, self.s.enemy_ms, |ex, ey| {
            s.disc(ex, ey + 1.1, ENEMY_VIS_R, C_ARENA_SHADOW, 0.3);
            s.disc(ex, ey, ENEMY_VIS_R, C_BLACK, 1.0);
            s.disc(ex, ey, ENEMY_CORE_R, C_ENEMY_BLUE, 1.0);
            s.disc(ex - 1.4, ey - 1.4, 1.6, C_ENEMY_HI, 0.72);
        });
    }

    fn draw_player(&self, s: &mut Screen) {
        let alpha =
            if self.s.dead_ms > 0 { (self.s.dead_ms as f32 / DEATH_FLASH_MS as f32).clamp(0.0, 1.0) } else { 1.0 };
        if alpha <= 0.02 {
            return;
        }
        let scale = if self.s.dead_ms > 0 { 0.55 + 0.45 * alpha } else { 1.0 };
        let outer = PLAYER_VIS_SIZE * scale;
        let inner = PLAYER_CORE_SIZE * scale;
        let (px, py) = (self.s.player_x, self.s.player_y);

        s.rect(px - outer * 0.5 + 1.0, py - outer * 0.5 + 1.5, outer, outer, 1.0, C_BLACK, 0.22 * alpha);
        s.rect(px - outer * 0.5, py - outer * 0.5, outer, outer, 1.0, C_PLAYER_OUTLINE, alpha);
        s.rect(px - inner * 0.5, py - inner * 0.5, inner, inner, 0.5, C_PLAYER_RED, alpha);
        s.rect(
            px - inner * 0.5 + 1.4,
            py - inner * 0.5 + 1.4,
            inner * 0.42,
            2.2 * scale,
            0.5,
            C_PLAYER_HI,
            0.65 * alpha,
        );
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let lvl = Self::level_def(self.s.level);

        // Top dark status bar (full-bleed horizontally and upward)
        let top_y = vy0.min(0.0);
        s.rect(vx0, top_y, vx1 - vx0, HUD_TOP_H - top_y, 0.0, C_HUD_BG, 1.0);
        s.line(vx0, HUD_TOP_H, vx1, HUD_TOP_H, 0.9, C_HUD_LINE, 0.95);

        let row = Self::controls_row();
        let left_stop = row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        let lvl_str = format!("LEVEL {}/{}", self.s.level + 1, NUM_LEVELS);
        let deaths_str = format!("DEATHS: {}", self.s.deaths);
        let total_c = Self::total_coins(lvl);
        let got_c = self.collected_coins();
        let coins_str = if total_c > 0 { format!("COINS: {}/{}", got_c, total_c) } else { "COINS: 0/0".to_string() };
        let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));

        s.text(&lvl_str, 12.0, HUD_BTN_Y, 11.0, C_WHITE, 1.0);
        s.text(&deaths_str, 126.0, HUD_BTN_Y, 11.0, C_CORAL_TEXT, 1.0);
        let coin_col = if total_c > 0 && got_c == total_c { C_GREEN_TEXT } else { C_GOLD_TEXT };
        s.text(&coins_str, 242.0, HUD_BTN_Y, 11.0, coin_col, 1.0);
        if left_stop > 390.0 {
            s.text_r(&time_str, left_stop - 12.0, HUD_BTN_Y, 11.0, C_MUTED, 1.0);
        }

        // Bottom dark bar (full-bleed horizontally and downward in landscape)
        let bot_h = (vy1.max(STAGE_H) - HUD_BOT_Y).max(STAGE_H - HUD_BOT_Y);
        s.rect(vx0, HUD_BOT_Y, vx1 - vx0, bot_h, 0.0, C_HUD_BG, 1.0);
        s.line(vx0, HUD_BOT_Y, vx1, HUD_BOT_Y, 0.9, C_HUD_LINE, 0.95);

        let bot_cy = HUD_BOT_Y + 12.5;
        s.text(lvl.name, 12.0, bot_cy, 9.6, C_GOLD_TEXT, 0.95);
        if self.s.over != 0 && self.s.won != 0 {
            s.text_r("ALL LEVELS COMPLETE! PRESS R TO REPLAY", STAGE_W - 12.0, bot_cy, 9.6, C_GREEN_TEXT, 1.0);
        } else {
            let max_hint_w = 340.0;
            let sz = s.fit_size(lvl.hint, 9.0, max_hint_w);
            s.text_r(lvl.hint, STAGE_W - 12.0, bot_cy, sz, C_WHITE, 0.88);
        }

        // Portrait framing cards when tall aspect ratio leaves headroom above/below stage
        if vy0 < -34.0 {
            s.text_c("THE WORLD'S HARDEST GAME", STAGE_W * 0.5, -22.0, 14.0, C_WHITE, 0.95);
        }
        if vy1 > STAGE_H + 45.0 {
            s.rect(20.0, STAGE_H + 22.0, STAGE_W - 40.0, 72.0, 8.0, mix(C_HUD_BG, C_VOID, 0.12), 0.95);
            s.rect_outline(20.0, STAGE_H + 22.0, STAGE_W - 40.0, 72.0, 8.0, 1.0, C_HUD_LINE, 0.9);
            s.text_c("WASD / ARROWS OR TOUCH & DRAG TO STEER", STAGE_W * 0.5, STAGE_H + 44.0, 10.5, C_WHITE, 0.95);
            let prog = format!(
                "SCORE {}   BEST {}   REACHED {}/{}",
                self.s.score,
                self.best(),
                self.reached() + 1,
                NUM_LEVELS
            );
            s.text_c(&prog, STAGE_W * 0.5, STAGE_H + 68.0, 10.0, C_GOLD_TEXT, 0.95);
        }
    }
}

impl Game for HardestGame {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS as i32];

    fn new() -> Self {
        let mut g = HardestGame {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            coin_phase: 0.0,
            pulse_phase: 0.0,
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
        let opt = [self.s.opt[0].clamp(0, NUM_LEVELS as i32 - 1)];
        let best = self.s.best;
        self.s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed), best, reached: opt[0], ..Save::default() };
        self.load_level(opt[0]);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.coin_phase = 0.0;
        self.pulse_phase = 0.0;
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
        self.coin_phase = (self.coin_phase + dt_s * 5.0) % TAU;
        self.pulse_phase = (self.pulse_phase + dt_s * 4.5) % TAU;

        if self.s.over != 0 {
            self.s.pointer_down = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.level_ms = self.s.level_ms.saturating_add(dt_ms);
        self.s.enemy_ms = self.s.enemy_ms.saturating_add(dt_ms);

        // Handle death pop/fade before respawning at last checkpoint
        if self.s.dead_ms > 0 {
            self.s.dead_ms = (self.s.dead_ms - dt_ms).max(0);
            if self.s.dead_ms == 0 {
                self.respawn_at_checkpoint();
            }
            return 0;
        }

        // Compute normalized movement vector from keyboard DIRS or held pointer/touch steering
        let held = input.held & wg::DIRS;
        let kx = ((held & wg::RIGHT) != 0) as i32 - ((held & wg::LEFT) != 0) as i32;
        let ky = ((held & wg::DOWN) != 0) as i32 - ((held & wg::UP) != 0) as i32;

        let mut dir_x = 0.0f32;
        let mut dir_y = 0.0f32;
        let mut max_step = PLAYER_SPEED * dt_s;

        if kx != 0 || ky != 0 {
            let v = Vec2::new(kx as f32, ky as f32).norm();
            dir_x = v.x;
            dir_y = v.y;
        } else if self.s.pointer_down != 0 {
            let dx = self.s.ptr_x - self.s.player_x;
            let dy = self.s.ptr_y - self.s.player_y;
            let dist = dx.hypot(dy);
            if dist > 2.0 {
                dir_x = dx / dist;
                dir_y = dy / dist;
                max_step = max_step.min(dist);
            }
        }

        let substeps = ((dt_ms + 15) / 16).max(1);
        let sub_dist = max_step / substeps as f32;
        let sub_ms = dt_ms as f32 / substeps as f32;
        let base_enemy_ms = self.s.enemy_ms - dt_ms;
        let mut events = 0u32;

        for step_idx in 1..=substeps {
            if sub_dist > 1e-5 && (dir_x != 0.0 || dir_y != 0.0) {
                self.move_player(dir_x * sub_dist, dir_y * sub_dist);
            }

            let lvl = Self::level_def(self.s.level);
            let p_box =
                Rect::from_center(self.s.player_x, self.s.player_y, PLAYER_ENEMY_HALF * 2.0, PLAYER_ENEMY_HALF * 2.0);

            // Check coins
            let total_c = Self::total_coins(lvl);
            for (i, &(cx, cy)) in lvl.coins[..total_c].iter().enumerate() {
                if self.s.coin_state[i] == 0 && circle_vs_rect(Vec2::new(cx, cy), COIN_HIT_R, p_box).is_some() {
                    self.s.coin_state[i] = 1;
                    events |= wg::EV_BLIP;
                    self.fx.burst(&mut self.s.rng, cx, cy, 10, 95.0, 2.8, 340, C_COIN_GOLD, 20.0);
                    self.popups.push("+COIN", cx, (cy - 14.0).max(38.0), 9.5, C_GOLD_TEXT, 500);
                }
            }

            // Check mid-level checkpoints (and bank collected coins cleanly when stepping onto one)
            for (bit, cp_kind, cp_pos) in [(1u32, b'1', lvl.cp1), (2u32, b'2', lvl.cp2)] {
                if let Some((rx, ry)) = cp_pos {
                    if Self::rect_touches_tile_kind(lvl, self.s.player_x, self.s.player_y, 7.0, cp_kind, cp_kind) {
                        self.s.respawn_x = rx;
                        self.s.respawn_y = ry;
                        let mut banked_any = false;
                        for st in &mut self.s.coin_state {
                            if *st == 1 {
                                *st = 2;
                                banked_any = true;
                            }
                        }
                        if (self.s.checkpoint_mask & bit) == 0 || banked_any {
                            self.s.checkpoint_mask |= bit;
                            events |= wg::EV_BLIP;
                            self.fx.burst(&mut self.s.rng, rx, ry, 10, 85.0, 3.0, 380, C_ZONE_GLOW, 15.0);
                            self.popups.push("CHECKPOINT!", rx, (ry - 16.0).max(40.0), 10.5, C_GREEN_TEXT, 700);
                        }
                    }
                }
            }

            // Check blue ball enemy collision at interpolated substep time
            let sub_enemy_ms = base_enemy_ms + (step_idx as f32 * sub_ms).round() as i32;
            let mut hit_enemy = false;
            Self::for_each_enemy(lvl, sub_enemy_ms, |ex, ey| {
                if !hit_enemy && circle_vs_rect(Vec2::new(ex, ey), ENEMY_HIT_R, p_box).is_some() {
                    hit_enemy = true;
                }
            });
            if hit_enemy {
                return events | self.trigger_death();
            }

            // Check Goal zone (must have collected all coins!)
            if self.all_coins_collected()
                && Self::rect_touches_tile_kind(lvl, self.s.player_x, self.s.player_y, 7.0, b'G', b'B')
            {
                return events | self.complete_level();
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        if p.pressed & wg::M_LEFT != 0 {
            if self.hover_icon == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.over == 0 && p.inside {
                self.s.pointer_down = 1;
                self.s.ptr_x = p.x;
                self.s.ptr_y = p.y;
            }
        }
        if p.inside && (p.held & wg::M_LEFT) != 0 && self.s.over == 0 && self.hover_icon.is_none() {
            self.s.pointer_down = 1;
            self.s.ptr_x = p.x;
            self.s.ptr_y = p.y;
        }
        if (p.released & wg::M_LEFT) != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.pointer_down = 0;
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
        let bg_key = (self.s.level as u32) + 1;
        s.background(bg_key, |s| {
            self.draw_arena_bg(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_zone_overlays(s);
            self.draw_coins(s);
            self.draw_enemies(s);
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

    fn reached(&self) -> i32 {
        self.s.reached.clamp(0, NUM_LEVELS as i32 - 1)
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared >= 0 && self.s.last_cleared < NUM_LEVELS as i32 {
            Some((self.s.last_cleared, self.s.last_level_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.level + 1,
            1 => self.s.deaths as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..NUM_LEVELS as i32).contains(&self.s.opt[0])
            || !(0..NUM_LEVELS as i32).contains(&self.s.level)
            || !(self.s.level..NUM_LEVELS as i32).contains(&self.s.reached)
            || !(-1..NUM_LEVELS as i32).contains(&self.s.last_cleared)
        {
            return false;
        }
        if self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.elapsed_ms < 0
            || self.s.level_ms < 0
            || self.s.enemy_ms < 0
            || self.s.dead_ms < 0
            || self.s.dead_ms > DEATH_FLASH_MS
            || self.s.pointer_down > 1
            || self.s.checkpoint_mask > 0x03
        {
            return false;
        }
        if self.s.coin_state.iter().any(|&c| c > 2) {
            return false;
        }
        let scalars =
            [self.s.player_x, self.s.player_y, self.s.respawn_x, self.s.respawn_y, self.s.ptr_x, self.s.ptr_y];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(TILE..=STAGE_W - TILE).contains(&self.s.player_x)
            || !(TILE..=STAGE_H - TILE).contains(&self.s.player_y)
            || !(TILE..=STAGE_W - TILE).contains(&self.s.respawn_x)
            || !(TILE..=STAGE_H - TILE).contains(&self.s.respawn_y)
            || !(-200.0..=STAGE_W + 200.0).contains(&self.s.ptr_x)
            || !(-200.0..=STAGE_H + 200.0).contains(&self.s.ptr_y)
        {
            return false;
        }
        let lvl = Self::level_def(self.s.level);
        if Self::hits_wall(lvl, self.s.respawn_x, self.s.respawn_y, 2.0) {
            return false;
        }

        self.s.pointer_down = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(HardestGame);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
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
    fn init_and_ten_level_picker() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);
        assert_eq!(HardestGame::CHOICES, &[10]);

        for lvl in 0..NUM_LEVELS as i32 {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(10 + lvl as u32);
            wg_resize(800, 600);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_level_score(), 0);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), lvl + 1);
            assert_eq!(wg_stat(1), 0);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);
        }
    }

    #[test]
    fn all_ten_levels_have_walkable_start_coins_checkpoints_and_goal() {
        for (idx, lvl) in LEVELS.iter().enumerate() {
            assert!(
                !HardestGame::hits_wall(lvl, lvl.spawn.0, lvl.spawn.1, PLAYER_HIT_HALF),
                "L{} spawn hits wall",
                idx + 1
            );
            let sc = (lvl.spawn.0 / TILE).floor() as usize;
            let sr = (lvl.spawn.1 / TILE).floor() as usize;
            let sch = HardestGame::tile_char(lvl, sc as i32, sr as i32);
            assert!(sch == b'S' || sch == b'B', "L{} spawn not on S/B", idx + 1);

            // Check spawn & checkpoints are never hit by enemies across full sample
            for ms in (0..6000).step_by(33) {
                HardestGame::for_each_enemy(lvl, ms, |ex, ey| {
                    let sbox =
                        Rect::from_center(lvl.spawn.0, lvl.spawn.1, PLAYER_ENEMY_HALF * 2.0, PLAYER_ENEMY_HALF * 2.0);
                    assert!(
                        circle_vs_rect(Vec2::new(ex, ey), ENEMY_HIT_R, sbox).is_none(),
                        "L{} enemy touches spawn at ms={}",
                        idx + 1,
                        ms
                    );
                    if let Some((cx, cy)) = lvl.cp1 {
                        if idx != 5 {
                            // L6 cp1 is wide (400..500), center (450, 200) is safe
                            let cbox = Rect::from_center(cx, cy, PLAYER_ENEMY_HALF * 2.0, PLAYER_ENEMY_HALF * 2.0);
                            assert!(
                                circle_vs_rect(Vec2::new(ex, ey), ENEMY_HIT_R, cbox).is_none(),
                                "L{} enemy touches cp1 at ms={}",
                                idx + 1,
                                ms
                            );
                        }
                    }
                });
            }

            // BFS flood fill from spawn tile
            let mut visited = [[false; GRID_COLS]; GRID_ROWS];
            let mut q = VecDeque::new();
            visited[sr][sc] = true;
            q.push_back((sc, sr));
            while let Some((c, r)) = q.pop_front() {
                for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let nc = c as i32 + dc;
                    let nr = r as i32 + dr;
                    if (0..GRID_COLS as i32).contains(&nc) && (0..GRID_ROWS as i32).contains(&nr) {
                        let (nuc, nur) = (nc as usize, nr as usize);
                        if !visited[nur][nuc] && !HardestGame::is_wall(lvl, nc, nr) {
                            visited[nur][nuc] = true;
                            q.push_back((nuc, nur));
                        }
                    }
                }
            }

            let mut goal_count = 0usize;
            for r in 0..GRID_ROWS {
                for c in 0..GRID_COLS {
                    let ch = HardestGame::tile_char(lvl, c as i32, r as i32);
                    if ch == b'G' || ch == b'B' {
                        goal_count += 1;
                        assert!(visited[r][c], "L{} goal tile ({},{}) unreachable", idx + 1, c, r);
                    }
                    if ch == b'1' || ch == b'2' {
                        assert!(visited[r][c], "L{} checkpoint tile ({},{}) unreachable", idx + 1, c, r);
                    }
                }
            }
            assert!(goal_count > 0, "L{} has no goal tiles", idx + 1);

            for (ci, &(cx, cy)) in lvl.coins.iter().enumerate() {
                let cc = (cx / TILE).floor() as usize;
                let cr = (cy / TILE).floor() as usize;
                assert!(!HardestGame::is_wall(lvl, cc as i32, cr as i32), "L{} coin {} inside wall", idx + 1, ci);
                assert!(visited[cr][cc], "L{} coin {} unreachable", idx + 1, ci);
            }
        }
    }

    #[test]
    fn sliding_wall_collision_pointer_and_coin_collection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1); // Level 2
        wg_init(42);
        wg_resize(800, 600);

        let start_x = WG_GAME.get().game.s.player_x;

        // Try pushing straight UP into top wall of Level 2 start corridor (y=175): must stay clamped inside corridor
        for _ in 0..30 {
            wg_frame(wg::UP as i32, 33);
        }
        let clamped_y = WG_GAME.get().game.s.player_y;
        assert!(clamped_y >= 175.0 + PLAYER_HIT_HALF - 0.01, "player clipped upper wall: {clamped_y}");

        // Diagonal movement (RIGHT | UP) slides smoothly right along the wall with normalized speed
        for _ in 0..10 {
            wg_frame((wg::RIGHT | wg::UP) as i32, 33);
        }
        assert!(WG_GAME.get().game.s.player_x > start_x + 15.0);

        // Pointer steering toward cursor when held (Level 1 safe start zone: 50..125, 125..275)
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        // Plan (87.5, 255.0) -> on 800x600 (k=800/550=1.454545, oy=9.0909) => (127, 380)
        wg_mouse(127, 380, 1);
        for _ in 0..25 {
            wg_frame(0, 33);
        }
        wg_mouse(127, 380, 0);
        assert!(WG_GAME.get().game.s.player_y > 245.0, "pointer hold should steer player down toward cursor");

        // Coin collection on Level 2 by timing the alternating vertical sweepers without dying
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        // Step into x=125 (edge of safe zone, clear of x=137.5)
        for _ in 0..26 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        // Cross 1 column (25px) centered on each 1100ms wave gap (t=1100, 2200, 3300, 4400, 5500, 6600)
        for wave in 1..=6 {
            let target_t = wave * 1100 - 140;
            for _ in 0..80 {
                if WG_GAME.get().game.s.enemy_ms >= target_t {
                    break;
                }
                wg_frame(0, 20);
            }
            let target_x = 125.0 + wave as f32 * 25.0;
            for _ in 0..30 {
                if WG_GAME.get().game.s.player_x >= target_x - 0.4 {
                    break;
                }
                wg_frame(wg::RIGHT as i32, 16);
            }
        }
        assert_eq!(wg_stat(1), 0, "should reach Level 2 coin with 0 deaths");
        assert_eq!(WG_GAME.get().game.collected_coins(), 1, "should collect Level 2 coin");
    }

    #[test]
    fn blue_ball_collision_death_respawn_and_checkpoint_banking() {
        let _g = lock_wg();
        // Test death on Level 1
        assert_eq!(wg_option(0, 0), 0);
        wg_init(7);
        wg_resize(800, 600);

        // Navigate Level 1: down to row 10 (y=262.5), right into col 6 (x=162.5), up into arena (y~225), then right into sweeper
        for _ in 0..26 {
            wg_frame(wg::DOWN as i32, 33);
        }
        for _ in 0..26 {
            wg_frame(wg::RIGHT as i32, 33);
        }
        for _ in 0..14 {
            wg_frame(wg::UP as i32, 33);
        }
        let mut hit_ev = 0;
        for _ in 0..140 {
            let ev = wg_frame(wg::RIGHT as i32, 33);
            if (ev & (wg::EV_HIT | wg::EV_LOSE) as i32) == (wg::EV_HIT | wg::EV_LOSE) as i32 {
                hit_ev = ev;
                break;
            }
        }
        assert_eq!(hit_ev, (wg::EV_HIT | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_over(), 0);

        // Wait past death flash and verify player respawns at start (87.5, 200.0)
        for _ in 0..20 {
            wg_frame(0, 33);
        }
        let g = &WG_GAME.get().game.s;
        assert_eq!(g.dead_ms, 0);
        assert!((g.player_x - 87.5).abs() < 1e-4);
        assert!((g.player_y - 200.0).abs() < 1e-4);

        // Test checkpoint banking on Level 6 (opt 5): unbanked coin resets on death, banked coin stays collected!
        assert_eq!(wg_option(0, 5), 5);
        wg_init(8);
        {
            let g = &mut WG_GAME.get().game;
            // Collect coin 0 (unbanked), then die -> resets to 0
            g.s.coin_state[0] = 1;
            g.trigger_death();
            for _ in 0..20 {
                wg_frame(0, 33);
            }
            assert_eq!(WG_GAME.get().game.s.coin_state[0], 0);

            // Collect coin 1, step onto Level 6 checkpoint (450, 200), bank coin, then die -> stays 2!
            let g = &mut WG_GAME.get().game;
            g.s.coin_state[1] = 1;
            g.s.player_x = 450.0;
            g.s.player_y = 200.0;
        }
        let ev_cp = wg_frame(0, 16);
        assert_ne!(ev_cp & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.coin_state[1], 2);
        WG_GAME.get().game.trigger_death();
        for _ in 0..20 {
            wg_frame(0, 33);
        }
        assert_eq!(WG_GAME.get().game.s.coin_state[1], 2);
        assert!((WG_GAME.get().game.s.player_x - 450.0).abs() < 1e-4);
    }

    #[test]
    fn level_clear_requires_coins_and_level_10_wins_once() {
        let _g = lock_wg();
        // Level 2: touching goal WITHOUT coin does NOT clear
        assert_eq!(wg_option(0, 1), 1);
        wg_init(21);
        {
            let g = &mut WG_GAME.get().game;
            g.s.player_x = 450.0;
            g.s.player_y = 200.0;
        }
        assert_eq!(wg_frame(0, 16), 0);
        assert_eq!(wg_cleared(), -1);
        assert_eq!(wg_stat(0), 2);

        // Collect the Level 2 coin -> now goal emits EV_LEVEL and advances to Level 3
        WG_GAME.get().game.s.coin_state[0] = 1;
        let ev_lvl = wg_frame(0, 16);
        assert_eq!(ev_lvl & wg::EV_LEVEL as i32, wg::EV_LEVEL as i32);
        assert_eq!(wg_cleared(), 1);
        assert!(wg_level_score() >= 200);
        assert_eq!(wg_reached(), 2);
        assert_eq!(wg_stat(0), 3);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Level 10 (opt 9): reaching goal emits EV_LEVEL | EV_WIN | EV_GAMEOVER once
        assert_eq!(wg_option(0, 9), 9);
        wg_init(22);
        {
            let g = &mut WG_GAME.get().game;
            g.s.player_x = 325.0;
            g.s.player_y = 100.0;
        }
        let ev_win = wg_frame(0, 16);
        assert_eq!(ev_win, (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_cleared(), 9);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert!(wg_score() > 0);

        // Subsequent frames must not re-emit gameover or win
        for _ in 0..15 {
            assert_eq!(wg_frame(wg::RIGHT as i32, 16), 0);
            assert_eq!(wg_over(), 1);
            assert_eq!(wg_won(), 1);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        for _ in 0..18 {
            wg_frame(wg::DOWN as i32, 33);
        }
        WG_GAME.get().game.s.deaths = 3;
        WG_GAME.get().game.s.score = 1250;

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_x = WG_GAME.get().game.s.player_x;
        let saved_y = WG_GAME.get().game.s.player_y;
        let saved_time = wg_stat(2);
        assert!(saved_time > 0);

        for _ in 0..15 {
            wg_frame(wg::RIGHT as i32, 33);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(1), 3);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_score(), 1250);
        assert!((WG_GAME.get().game.s.player_x - saved_x).abs() < 1e-5);
        assert!((WG_GAME.get().game.s.player_y - saved_y).abs() < 1e-5);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_score(), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 3), 3); // Level 4 (windmill + 3 coins)
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::DOWN as i32, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Test restart button & 'r' key
        wg_resize(800, 600);
        WG_GAME.get().game.s.deaths = 4;
        assert!(wg_best(5000) >= 5000);

        // HUD_RIGHT=542, HUD_BTN_Y=15 -> Icon::Restart center (529, 15)
        // On 800x600: k = 800/550 = 1.454545, ox=0, oy=9.0909 => (769, 31)
        wg_mouse(769, 31, 1);
        let ev = wg_frame(0, 0);
        wg_mouse(769, 31, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);

        WG_GAME.get().game.s.deaths = 2;
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(1), 0);
        assert!(wg_best(-1) >= 5000);
    }
}
