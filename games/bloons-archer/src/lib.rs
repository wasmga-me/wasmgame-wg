//! Bloons — native `wasmgame-wg` port decoded from `bloons_old.swf`
//! (`flash/decoded/bloons-archer/meta.json`, stage `640x480` @ 50 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `scripts/scripts/__Packages/PopGame.as`:
//!   - `cellWidth = 25`, `cellHeight = 36`, `gridWidth = 24`, `gridHeight = 13`
//!     (mapped onto `640x480` below the top HUD bar as `25 x 33.5` cells at `(20, 38)`).
//!   - `minpower = 18`, `maxpower = 45`, `powercount += 0.5 * powerdirn` per 50 fps frame.
//!   - Special bloons: `type 1` regular (`-1..-4`), `type 2` Tack (8-way spread at
//!     `power = 7`), `type 3` Extra Darts (`+3`), `type 4` Dart Monkey, `type 5` Bomb
//!     (`r = 100` px radial explosion + `screenShake = 10`), `type 6` Ice (`r = 100` px
//!     freeze), `type 9` Triple-shot (3-dart spread), `type 21` destructible Wood crate,
//!     `type 22` Solid Stone block, `type 23` Rubber Bumper block.
//! - `scripts/scripts/__Packages/Dart.as`:
//!   - `grav = 0.7` per 50 fps frame, launch speed `(power / 1.5).max(13.0)` (`13..=30`
//!     px/frame), dart rotation tangent to `(vx, vy)`, frozen rebound `0.65 * 0.9`,
//!     and rubber bumper rebound `0.85 * 0.95`.
//! - `scripts/scripts/__Packages/Tack.as` & `Bloon.as`:
//!   - Tack `grav = 0.05` per 50 fps frame, `lifespan = 18` frames; `Bloon.frozen`
//!     blocks normal pops until cracked or shattered by Bomb.
//! - `scripts/scripts/frame_11/DoAction.as`:
//!   - 12 authentic handcrafted stages (`Pop Me`, `Surprise`, `The Iron Curtain`,
//!     `Dart from above`, `Holy Moley!`, `Boing`, `Tack-tile`, `Arc`, `Maze`,
//!     `Air Raid`, `Light the fuse`, `Igloos`).

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::circle_vs_rect;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x424C_4F01;
const FLASH_FPS: f32 = 50.0;

const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 480.0;
const NUM_LEVELS: i32 = 12;

const GRID_W: usize = 24;
const GRID_H: usize = 13;
const PLAY_X: f32 = 20.0;
const PLAY_Y: f32 = 38.0;
const CELL_W: f32 = 25.0;
const CELL_H: f32 = 33.5;

const BLOON_RX: f32 = 11.0;
const BLOON_RY: f32 = 14.5;
const DART_R: f32 = 4.0;
const TACK_R: f32 = 3.2;

// Authentic Flash Bloons physics constants (per 50 fps frame)
const GRAVITY: f32 = 0.7;
const MIN_POWER_RAW: f32 = 18.0;
const MAX_POWER_RAW: f32 = 45.0;
const DEFAULT_POWER_RAW: f32 = 35.0;
const POWER_RATE_PER_SEC: f32 = 25.0;
const AIM_RAD_PER_SEC: f32 = 1.35;
const MIN_AIM_RAD: f32 = -1.42;
const MAX_AIM_RAD: f32 = 1.25;
const TRIPLE_FAN_RAD: f32 = 0.14;

const TACK_SPEED: f32 = 7.0;
const TACK_GRAV: f32 = 0.05;
const TACK_LIFE_FRAMES: f32 = 18.0;

const BOMB_RADIUS: f32 = 100.0;
const ICE_RADIUS: f32 = 100.0;
const RUBBER_RESTITUTION: f32 = 0.85 * 0.95;
const ICE_RESTITUTION: f32 = 0.65 * 0.90;
const MAX_REBOUNDS: u32 = 16;
const STUCK_FADE_MS: i32 = 420;

const MAX_ITEMS: usize = 256;
const MAX_DARTS: usize = 3;
const MAX_TACKS: usize = 128;

// Item kinds matching Flash Bloons `type` IDs
const KIND_REGULAR: u32 = 1;
const KIND_TACK: u32 = 2;
const KIND_EXTRA_DARTS: u32 = 3;
const KIND_BOMB: u32 = 5;
const KIND_ICE: u32 = 6;
const KIND_TRIPLE: u32 = 9;
const KIND_WOOD: u32 = 21;
const KIND_STONE: u32 = 22;
const KIND_RUBBER: u32 = 23;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 19.0;

// Classic Bloons palette anchored to `flash/decoded/bloons-archer/meta.json`
const C_SKY_TOP: u32 = hex(0x3a8ef2);
const C_SKY_MID: u32 = hex(0x7ac3ff);
const C_SKY_BOT: u32 = hex(0xcbeeff);
const C_SUN_CORE: u32 = hex(0xfff6b8);
const C_SUN_GLOW: u32 = hex(0xffd142);
const C_HILL_FAR: u32 = hex(0x7ab896);
const C_HILL_MID: u32 = hex(0x52a167);
const C_GRASS_LIGHT: u32 = hex(0x63d455);
const C_GRASS_MAIN: u32 = hex(0x45be45);
const C_GRASS_DARK: u32 = hex(0x009900);
const C_EARTH: u32 = hex(0x3b6e28);
const C_WHITE: u32 = hex(0xffffff);
const C_INK: u32 = hex(0x141821);
const C_HUD_BG: u32 = hex(0x162238);
const C_HUD_LINE: u32 = hex(0x4a6fa5);

// Regular bloon palette (Red, Blue, Green, Yellow)
const C_BLOON_RED: u32 = hex(0xff2e38);
const C_BLOON_BLUE: u32 = hex(0x197bff);
const C_BLOON_GREEN: u32 = hex(0x38c938);
const C_BLOON_YELLOW: u32 = hex(0xffd142);

// Special bloon colors
const C_BLOON_TACK: u32 = hex(0xff52a8);
const C_BLOON_EXTRA: u32 = hex(0x2ad162);
const C_BLOON_BOMB: u32 = hex(0x282b36);
const C_BLOON_ICE: u32 = hex(0x47d4ff);
const C_BLOON_TRIPLE: u32 = hex(0x9966ff);
const C_ICE_FROST: u32 = hex(0xbaf2ff);

// Blocks & Monkey
const C_WOOD_LIGHT: u32 = hex(0xc98341);
const C_WOOD_DARK: u32 = hex(0x7d481b);
const C_STONE_LIGHT: u32 = hex(0x7b8599);
const C_STONE_DARK: u32 = hex(0x464e5e);
const C_RUBBER_LIGHT: u32 = hex(0xb37eff);
const C_RUBBER_DARK: u32 = hex(0x6e32c9);
const C_MONKEY_FUR: u32 = hex(0x7e4c26);
const C_MONKEY_DARK: u32 = hex(0x522e14);
const C_MONKEY_TAN: u32 = hex(0xf0c08b);
const C_LEAF_BRIGHT: u32 = hex(0x5ad448);
const C_LEAF_DARK: u32 = hex(0x1e8024);
const C_ORANGE: u32 = hex(0xff9900);
const C_GOLD: u32 = hex(0xffd142);
const C_DART_TIP: u32 = hex(0xdbe3ee);
const C_DART_SHAFT: u32 = hex(0xff3300);
const C_TACK_METAL: u32 = hex(0xe8eef5);

struct StageDef {
    title: &'static str,
    target: u32,
    darts: u32,
    rows: [&'static str; GRID_H],
}

// 12 Authentic Handcrafted Stages extracted from `flash/decoded/bloons-archer/scripts/scripts/frame_11/DoAction.as`:
// '.' empty, 'o' regular, 'T' tack, '+' extra darts (+3), 'M' monkey, 'B' bomb,
// 'I' ice, '3' triple-shot, 'W' wood crate, '#' solid stone, '=' rubber bumper.
const STAGES: [StageDef; 12] = [
    // Stage 1 (SWF #1: Pop Me)
    StageDef {
        title: "Pop Me",
        target: 32,
        darts: 5,
        rows: [
            "........................",
            "........................",
            ".........oooooo.........",
            "........oooooooo........",
            "........oooooooo........",
            "........oooooooo........",
            "........oooooooo........",
            ".........oooooo.........",
            "........................",
            "...M....................",
            "........................",
            "........................",
            "........................",
        ],
    },
    // Stage 2 (SWF #3: Surprise)
    StageDef {
        title: "Surprise",
        target: 55,
        darts: 3,
        rows: [
            "........................",
            "..........oooooo........",
            ".........oooooooo.......",
            "........oooooooooo......",
            "........ooooTooooo......",
            "........oooooToooo......",
            "........oooooooooo......",
            ".........oooooooo.......",
            "..........oooooo........",
            "........................",
            ".M......................",
            "........................",
            "........................",
        ],
    },
    // Stage 3 (SWF #6: The Iron Curtain)
    StageDef {
        title: "The Iron Curtain",
        target: 29,
        darts: 6,
        rows: [
            "........................",
            "........................",
            "........................",
            "...........#............",
            "...........#............",
            "...........#....ooo.ooo.",
            "...........#....ooo.ooo.",
            "...........#....ooo.ooo.",
            "...........#....ooo.ooo.",
            "...........#....ooo.ooo.",
            "...M.......#....ooo.ooo.",
            "...........#....ooo.ooo.",
            "...........#............",
        ],
    },
    // Stage 4 (SWF #7: Dart from above)
    StageDef {
        title: "Dart from above",
        target: 85,
        darts: 3,
        rows: [
            "........................",
            "...M....................",
            "........................",
            "......oooooooooo........",
            "......ooooooooooo.......",
            "......oooooooooooo......",
            "......ooooooooooooo.....",
            "......oooooooooooooo....",
            "......oooooooooooooo....",
            "......ooooooooooooooo...",
            "......oo3ooooooo3oooo...",
            "........................",
            "........................",
        ],
    },
    // Stage 5 (SWF #8: Holy Moley!)
    StageDef {
        title: "Holy Moley!",
        target: 14,
        darts: 3,
        rows: [
            ".........#..............",
            ".........#..............",
            ".........#..............",
            ".........#..............",
            ".........#oo............",
            ".........WToo...........",
            "..M......WTooo..........",
            ".........WToo...........",
            ".........#oo............",
            ".........#..............",
            ".........#..............",
            ".........#..............",
            ".........#..............",
        ],
    },
    // Stage 6 (SWF #9: Boing)
    StageDef {
        title: "Boing",
        target: 29,
        darts: 4,
        rows: [
            "........................",
            "...M...............=....",
            "......ooooooooo....=....",
            "......ooooooooo....=....",
            "...........oooo....=....",
            "......#########....=....",
            "...................=....",
            "............ooo....=....",
            "...........oooo....=....",
            "...........oooo....=....",
            "........................",
            "........................",
            "........................",
        ],
    },
    // Stage 7 (SWF #11: Tack-tile)
    StageDef {
        title: "Tack-tile",
        target: 32,
        darts: 3,
        rows: [
            ".........#########......",
            ".........#..............",
            ".........#..............",
            "...M.....#..............",
            ".........#.oooooooo..=..",
            "............=........=..",
            "...####======........=..",
            "..............oooooo.=..",
            "..............ooTToo.=..",
            "..............ooTToo....",
            "..............oooooo....",
            "........................",
            "........................",
        ],
    },
    // Stage 8 (SWF #12: Arc)
    StageDef {
        title: "Arc",
        target: 32,
        darts: 3,
        rows: [
            ".............I..........",
            "........................",
            "........ToooooooooT.....",
            "........ooooooooooo.....",
            ".......oo.........oo....",
            "......oo.....I.....oo...",
            ".....oo.............oo..",
            "....oo...............oo.",
            "...oo................oo.",
            "........................",
            ".M......................",
            "........................",
            "........................",
        ],
    },
    // Stage 9 (SWF #14: Maze)
    StageDef {
        title: "Maze",
        target: 60,
        darts: 3,
        rows: [
            "........................",
            "........===========.....",
            "..M.....oooooooooo=.....",
            "........oooooooooo=.....",
            "........=======ooo=.....",
            "........=ooooooooo=.....",
            "........=ooooooooo=.....",
            "........=ooo=======.....",
            "........=oooooooooo.....",
            "........=ooooo+oooo.....",
            "........===========.....",
            "........................",
            "........................",
        ],
    },
    // Stage 10 (SWF #29: Air Raid)
    StageDef {
        title: "Air Raid",
        target: 40,
        darts: 4,
        rows: [
            "........................",
            "........................",
            "........................",
            ".M......................",
            "........................",
            "........................",
            "........................",
            "........................",
            ".........o...o...o...o..",
            "........ooo.ooo.ooo.ooo.",
            ".......ooBoooBoooBoooBoo",
            "........ooo.ooo.ooo.ooo.",
            "........................",
        ],
    },
    // Stage 11 (SWF #19: Light the fuse)
    StageDef {
        title: "Light the fuse",
        target: 58,
        darts: 2,
        rows: [
            "........................",
            "........................",
            ".......oooo.............",
            ".....ooTTTTo............",
            ".....oTooooTo...........",
            "....oTo....oTo..........",
            "....oTo.....oTo.........",
            "...oTo.....#.oTo........",
            "...oTo.....#.ooToo......",
            "....o......#oooTooo.....",
            ".M.........#oooBooo.....",
            ".............ooooo......",
            "........................",
        ],
    },
    // Stage 12 (SWF #34: Igloos)
    StageDef {
        title: "Igloos",
        target: 55,
        darts: 3,
        rows: [
            "........................",
            "...........ooooo........",
            "..........oo3IIoo.......",
            ".......+..oooBIoo.......",
            ".......#..ooITIoo.......",
            ".M....###..ooooo........",
            ".......#................",
            "...........ooooo........",
            "..........oo3IIoo.......",
            "..........oooBIoo.......",
            "..........ooIIIoo.......",
            "...........ooooo........",
            "........................",
        ],
    },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BloonCell {
    pub x: f32,
    pub y: f32,
    pub kind: u32,
    pub color_idx: u32,
    pub active: u32,
    pub frozen: u32,
    pub col: u32,
    pub row: u32,
}
unsafe impl Plain for BloonCell {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DartState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rot: f32,
    pub stuck_ms: i32,
    pub rebounds: u32,
    pub active: u32,
    pub stuck: u32,
    pub pierced: u32,
}
unsafe impl Plain for DartState {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TackState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rot: f32,
    pub age_frames: f32,
    pub active: u32,
}
unsafe impl Plain for TackState {}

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
    pub won: u32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub total_popped: u32,
    pub stage_pops: u32,
    pub target_pops: u32,
    pub total_bloons: u32,
    pub darts_left: u32,
    pub darts_thrown: u32,
    pub total_darts_thrown: u32,
    pub triple_ready: u32,
    pub monkey_x: f32,
    pub monkey_y: f32,
    pub aim_angle: f32,
    pub aim_power: f32,
    pub power_dir: f32,
    pub charging_key: u32,
    pub charging_ptr: u32,
    pub ptr_hold_ms: i32,
    pub ptr_press_x: f32,
    pub ptr_press_y: f32,
    pub ptr_dragged: u32,
    pub throw_anim_ms: i32,
    pub item_count: u32,
    pub items: [BloonCell; MAX_ITEMS],
    pub darts: [DartState; MAX_DARTS],
    pub tacks: [TackState; MAX_TACKS],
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
            gameover_emitted: 0,
            over: 0,
            won: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            total_popped: 0,
            stage_pops: 0,
            target_pops: 0,
            total_bloons: 0,
            darts_left: 0,
            darts_thrown: 0,
            total_darts_thrown: 0,
            triple_ready: 0,
            monkey_x: 95.0,
            monkey_y: 350.0,
            aim_angle: -0.45,
            aim_power: DEFAULT_POWER_RAW,
            power_dir: 1.0,
            charging_key: 0,
            charging_ptr: 0,
            ptr_hold_ms: 0,
            ptr_press_x: 0.0,
            ptr_press_y: 0.0,
            ptr_dragged: 0,
            throw_anim_ms: 0,
            item_count: 0,
            items: [BloonCell::default(); MAX_ITEMS],
            darts: [DartState::default(); MAX_DARTS],
            tacks: [TackState::default(); MAX_TACKS],
        }
    }
}

pub struct BloonsArcher {
    s: Save,
    fx: Particles<128>,
    popups: Popups<12>,
    shake: Shake,
    dart_trails: [Trail<24>; MAX_DARTS],
    tack_trails: [Trail<10>; MAX_TACKS],
    cloud_phase: f32,
    bob_phase: f32,
    ptr_x: f32,
    ptr_y: f32,
    ptr_inside: bool,
    hover_icon: Option<Icon>,
}

impl Default for BloonsArcher {
    fn default() -> Self {
        Self::new()
    }
}

impl BloonsArcher {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    #[inline]
    fn cell_center(col: usize, row: usize) -> (f32, f32) {
        (PLAY_X + (col as f32 + 0.5) * CELL_W, PLAY_Y + (row as f32 + 0.5) * CELL_H)
    }

    #[inline]
    fn cell_rect(col: usize, row: usize) -> Rect {
        Rect::new(PLAY_X + col as f32 * CELL_W, PLAY_Y + row as f32 * CELL_H, CELL_W, CELL_H)
    }

    #[inline]
    fn muzzle_speed(power_raw: f32) -> f32 {
        (power_raw.clamp(MIN_POWER_RAW, MAX_POWER_RAW) / 1.5).max(13.0)
    }

    #[inline]
    fn power_pct(power_raw: f32) -> i32 {
        (((power_raw - MIN_POWER_RAW) / (MAX_POWER_RAW - MIN_POWER_RAW)) * 100.0).round().clamp(0.0, 100.0) as i32
    }

    #[inline]
    fn hand_pos(&self) -> (f32, f32) {
        let shoulder_x = self.s.monkey_x + 4.0;
        let shoulder_y = self.s.monkey_y - 3.0;
        (shoulder_x + self.s.aim_angle.cos() * 17.0, shoulder_y + self.s.aim_angle.sin() * 17.0)
    }

    fn flying_darts(&self) -> usize {
        self.s.darts.iter().filter(|d| d.active != 0 && d.stuck == 0).count()
    }

    fn active_tacks(&self) -> usize {
        self.s.tacks.iter().filter(|t| t.active != 0).count()
    }

    fn settled(&self) -> bool {
        self.flying_darts() == 0 && self.active_tacks() == 0
    }

    fn can_throw(&self) -> bool {
        self.s.over == 0 && self.s.darts_left > 0 && self.settled()
    }

    fn load_stage(&mut self, lvl: i32) {
        let lvl = lvl.clamp(0, NUM_LEVELS - 1);
        let def = &STAGES[lvl as usize];
        self.s.level = lvl;
        self.s.stage_pops = 0;
        self.s.target_pops = def.target;
        self.s.darts_left = def.darts;
        self.s.darts_thrown = 0;
        self.s.triple_ready = 0;
        self.s.charging_key = 0;
        self.s.charging_ptr = 0;
        self.s.ptr_hold_ms = 0;
        self.s.ptr_dragged = 0;
        self.s.throw_anim_ms = 0;
        self.s.item_count = 0;
        self.s.total_bloons = 0;
        self.s.items = [BloonCell::default(); MAX_ITEMS];
        self.s.darts = [DartState::default(); MAX_DARTS];
        self.s.tacks = [TackState::default(); MAX_TACKS];
        for tr in &mut self.dart_trails {
            tr.reset();
        }
        for tr in &mut self.tack_trails {
            tr.reset();
        }

        let mut mx = 95.0f32;
        let mut my = 350.0f32;
        let mut count = 0usize;
        let mut bloons = 0u32;

        for (r, row_str) in def.rows.iter().enumerate() {
            for (c, ch) in row_str.bytes().enumerate().take(GRID_W) {
                let (cx, cy) = Self::cell_center(c, r);
                let kind = match ch {
                    b'M' => {
                        mx = cx;
                        my = cy;
                        0
                    }
                    b'o' => KIND_REGULAR,
                    b'T' => KIND_TACK,
                    b'+' => KIND_EXTRA_DARTS,
                    b'B' => KIND_BOMB,
                    b'I' => KIND_ICE,
                    b'3' => KIND_TRIPLE,
                    b'W' => KIND_WOOD,
                    b'#' => KIND_STONE,
                    b'=' => KIND_RUBBER,
                    _ => 0,
                };
                if kind != 0 && count < MAX_ITEMS {
                    let color_idx = if kind == KIND_REGULAR { self.s.rng.below(4) } else { 0 };
                    self.s.items[count] =
                        BloonCell { x: cx, y: cy, kind, color_idx, active: 1, frozen: 0, col: c as u32, row: r as u32 };
                    count += 1;
                    if kind < 20 {
                        bloons += 1;
                    }
                }
            }
        }
        self.s.monkey_x = mx;
        self.s.monkey_y = my;
        self.s.item_count = count as u32;
        self.s.total_bloons = bloons;
        self.s.aim_angle = if my < STAGE_H * 0.42 { 0.28 } else { -0.46 };
        self.s.aim_power = DEFAULT_POWER_RAW;
        self.s.power_dir = 1.0;
    }

    fn aim_at_point(&mut self, px: f32, py: f32, update_power: bool) {
        let shoulder_x = self.s.monkey_x + 4.0;
        let shoulder_y = self.s.monkey_y - 3.0;
        let dx = (px - shoulder_x).max(10.0);
        let dy = py - shoulder_y;
        self.s.aim_angle = dy.atan2(dx).clamp(MIN_AIM_RAD, MAX_AIM_RAD);
        if update_power {
            let dist = (px - shoulder_x).hypot(dy);
            let frac = ((dist - 40.0) / 380.0).clamp(0.0, 1.0);
            self.s.aim_power = MIN_POWER_RAW + frac * (MAX_POWER_RAW - MIN_POWER_RAW);
        }
    }

    fn fire_dart(&mut self) -> u32 {
        if !self.can_throw() {
            return 0;
        }
        self.s.darts_left -= 1;
        self.s.darts_thrown = self.s.darts_thrown.saturating_add(1);
        self.s.total_darts_thrown = self.s.total_darts_thrown.saturating_add(1);
        self.s.throw_anim_ms = 220;

        let triple = self.s.triple_ready != 0;
        self.s.triple_ready = 0;

        let speed = Self::muzzle_speed(self.s.aim_power);
        let (hx, hy) = self.hand_pos();
        let angles: &[f32] = if triple {
            &[self.s.aim_angle, self.s.aim_angle - TRIPLE_FAN_RAD, self.s.aim_angle + TRIPLE_FAN_RAD]
        } else {
            &[self.s.aim_angle]
        };

        self.s.darts = [DartState::default(); MAX_DARTS];
        for tr in &mut self.dart_trails {
            tr.reset();
        }
        for (idx, &ang) in angles.iter().enumerate() {
            let vx = ang.cos() * speed;
            let vy = ang.sin() * speed;
            self.s.darts[idx] =
                DartState { x: hx, y: hy, vx, vy, rot: ang, stuck_ms: 0, rebounds: 0, active: 1, stuck: 0, pierced: 0 };
            self.dart_trails[idx].push(hx, hy, 2.0);
        }
        if triple {
            self.popups.push(
                "TRIPLE SHOT!",
                self.s.monkey_x + 28.0,
                (self.s.monkey_y - 34.0).max(48.0),
                11.5,
                C_BLOON_TRIPLE,
                700,
            );
        }
        wg::EV_BLIP
    }

    fn regular_color(color_idx: u32) -> u32 {
        match color_idx % 4 {
            0 => C_BLOON_RED,
            1 => C_BLOON_BLUE,
            2 => C_BLOON_GREEN,
            _ => C_BLOON_YELLOW,
        }
    }

    fn bloon_color(cell: &BloonCell) -> u32 {
        match cell.kind {
            KIND_REGULAR => Self::regular_color(cell.color_idx),
            KIND_TACK => C_BLOON_TACK,
            KIND_EXTRA_DARTS => C_BLOON_EXTRA,
            KIND_BOMB => C_BLOON_BOMB,
            KIND_ICE => C_BLOON_ICE,
            KIND_TRIPLE => C_BLOON_TRIPLE,
            KIND_WOOD => C_WOOD_LIGHT,
            KIND_STONE => C_STONE_LIGHT,
            KIND_RUBBER => C_RUBBER_LIGHT,
            _ => C_WHITE,
        }
    }

    fn has_active_block(&self, col: usize, row: usize) -> bool {
        let n = (self.s.item_count as usize).min(MAX_ITEMS);
        for b in &self.s.items[..n] {
            if b.active != 0 && b.kind >= 20 && b.col as usize == col && b.row as usize == row {
                return true;
            }
        }
        false
    }

    fn spawn_tacks(&mut self, px: f32, py: f32) {
        const DIRS: [(f32, f32); 8] = [
            (0.0, -1.0),
            (0.70710677, -0.70710677),
            (1.0, 0.0),
            (0.70710677, 0.70710677),
            (0.0, 1.0),
            (-0.70710677, 0.70710677),
            (-1.0, 0.0),
            (-0.70710677, -0.70710677),
        ];
        for (dx, dy) in DIRS {
            if let Some(slot) = self.s.tacks.iter().position(|t| t.active == 0) {
                let vx = dx * TACK_SPEED;
                let vy = dy * TACK_SPEED;
                self.s.tacks[slot] = TackState { x: px, y: py, vx, vy, rot: vy.atan2(vx), age_frames: 0.0, active: 1 };
                self.tack_trails[slot].reset();
                self.tack_trails[slot].push(px, py, 1.5);
            }
        }
    }

    fn trigger_ice(&mut self, bx: f32, by: f32) {
        self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 10.0, ICE_RADIUS, C_ICE_FROST, 0.85, 340, true);
        self.fx.burst(&mut self.s.rng, bx, by, 18, 130.0, 4.2, 480, C_ICE_FROST, 20.0);
        self.popups.push("FREEZE!", bx.clamp(60.0, STAGE_W - 60.0), (by - 18.0).max(46.0), 12.0, C_BLOON_ICE, 750);

        let n = (self.s.item_count as usize).min(MAX_ITEMS);
        let r2 = ICE_RADIUS * ICE_RADIUS;
        for b in &mut self.s.items[..n] {
            if b.active == 0 || b.kind == KIND_ICE {
                continue;
            }
            let dx = b.x - bx;
            let dy = b.y - by;
            if dx * dx + dy * dy <= r2 {
                b.frozen = 1;
            }
        }
    }

    fn trigger_bomb_chain(&mut self, start_x: f32, start_y: f32) {
        let mut queue = [(0.0f32, 0.0f32); 32];
        let mut q_head = 0usize;
        let mut q_tail = 0usize;
        queue[q_tail] = (start_x, start_y);
        q_tail += 1;

        while q_head < q_tail {
            let (bx, by) = queue[q_head];
            q_head += 1;

            self.shake.trigger(8.5, 360);
            self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 12.0, BOMB_RADIUS, C_ORANGE, 0.92, 340, true);
            self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 6.0, BOMB_RADIUS * 0.65, C_GOLD, 0.95, 250, true);
            self.fx.burst(&mut self.s.rng, bx, by, 22, 185.0, 5.2, 500, C_ORANGE, 65.0);
            self.fx.burst(&mut self.s.rng, bx, by, 14, 145.0, 3.8, 400, C_GOLD, 35.0);

            let mut spawn_tacks_buf = [(0.0f32, 0.0f32); 16];
            let mut tack_n = 0usize;

            let n = (self.s.item_count as usize).min(MAX_ITEMS);
            let r2 = BOMB_RADIUS * BOMB_RADIUS;
            for i in 0..n {
                if self.s.items[i].active == 0 {
                    continue;
                }
                let ix = self.s.items[i].x;
                let iy = self.s.items[i].y;
                let dx = ix - bx;
                let dy = iy - by;
                if dx * dx + dy * dy > r2 {
                    continue;
                }
                let kind = self.s.items[i].kind;
                let was_frozen = self.s.items[i].frozen != 0;
                if kind == KIND_STONE || kind == KIND_RUBBER {
                    if was_frozen {
                        self.s.items[i].frozen = 0;
                        self.fx.burst(&mut self.s.rng, ix, iy, 6, 95.0, 3.0, 320, C_ICE_FROST, 60.0);
                    }
                    continue;
                }
                if kind == KIND_WOOD {
                    self.s.items[i].active = 0;
                    self.s.items[i].frozen = 0;
                    self.fx.burst(&mut self.s.rng, ix, iy, 8, 120.0, 3.2, 380, C_WOOD_LIGHT, 120.0);
                    continue;
                }
                // Bloon caught in explosion (cracks ice & pops!)
                self.s.items[i].active = 0;
                self.s.items[i].frozen = 0;
                self.s.stage_pops = self.s.stage_pops.saturating_add(1);
                self.s.total_popped = self.s.total_popped.saturating_add(1);
                self.s.score = self.s.score.saturating_add(100);
                self.s.best = self.s.best.max(self.s.score);

                let col = Self::bloon_color(&self.s.items[i]);
                self.fx.burst(&mut self.s.rng, ix, iy, 8, 130.0, 3.4, 340, col, 60.0);
                if was_frozen {
                    self.fx.burst(&mut self.s.rng, ix, iy, 7, 110.0, 3.0, 320, C_ICE_FROST, 70.0);
                }
                if kind == KIND_BOMB && q_tail < queue.len() {
                    queue[q_tail] = (ix, iy);
                    q_tail += 1;
                } else if kind == KIND_TACK && tack_n < spawn_tacks_buf.len() {
                    spawn_tacks_buf[tack_n] = (ix, iy);
                    tack_n += 1;
                } else if kind == KIND_EXTRA_DARTS {
                    self.s.darts_left = self.s.darts_left.saturating_add(3);
                    self.popups.push("+3 DARTS!", ix, (iy - 16.0).max(46.0), 11.5, C_BLOON_EXTRA, 800);
                } else if kind == KIND_TRIPLE {
                    self.s.triple_ready = 1;
                    self.popups.push("TRIPLE READY!", ix, (iy - 16.0).max(46.0), 11.5, C_BLOON_TRIPLE, 800);
                }
            }
            for &(tx, ty) in &spawn_tacks_buf[..tack_n] {
                self.spawn_tacks(tx, ty);
            }
        }
        self.popups.push("BOOM!", start_x.clamp(60.0, STAGE_W - 60.0), (start_y - 20.0).max(48.0), 15.0, C_GOLD, 800);
    }

    fn pop_bloon(&mut self, idx: usize) -> u32 {
        let cell = self.s.items[idx];
        if cell.active == 0 || cell.kind >= 20 {
            return 0;
        }
        self.s.items[idx].active = 0;
        self.s.items[idx].frozen = 0;
        self.s.stage_pops = self.s.stage_pops.saturating_add(1);
        self.s.total_popped = self.s.total_popped.saturating_add(1);
        self.s.score = self.s.score.saturating_add(100);
        self.s.best = self.s.best.max(self.s.score);

        let col = Self::bloon_color(&cell);
        self.fx.burst(&mut self.s.rng, cell.x, cell.y, 10, 125.0, 3.4, 340, col, 65.0);
        self.fx.emit(cell.x, cell.y, 0.0, 0.0, 0.0, 0.0, 4.0, 19.0, C_WHITE, 0.85, 190, true);

        match cell.kind {
            KIND_TACK => {
                self.spawn_tacks(cell.x, cell.y);
            }
            KIND_EXTRA_DARTS => {
                self.s.darts_left = self.s.darts_left.saturating_add(3);
                self.popups.push(
                    "+3 DARTS!",
                    cell.x.clamp(60.0, STAGE_W - 60.0),
                    (cell.y - 16.0).max(46.0),
                    12.0,
                    C_BLOON_EXTRA,
                    850,
                );
            }
            KIND_BOMB => {
                self.trigger_bomb_chain(cell.x, cell.y);
            }
            KIND_ICE => {
                self.trigger_ice(cell.x, cell.y);
            }
            KIND_TRIPLE => {
                self.s.triple_ready = 1;
                self.popups.push(
                    "TRIPLE READY!",
                    cell.x.clamp(68.0, STAGE_W - 68.0),
                    (cell.y - 16.0).max(46.0),
                    12.0,
                    C_BLOON_TRIPLE,
                    850,
                );
            }
            _ => {}
        }
        wg::EV_BLIP
    }

    fn resolve_block_normal(&self, b: &BloonCell, mut n: Vec2) -> Vec2 {
        let col = b.col as usize;
        let row = b.row as usize;
        let has_left = col > 0 && self.has_active_block(col - 1, row);
        let has_right = col + 1 < GRID_W && self.has_active_block(col + 1, row);
        let has_up = row > 0 && self.has_active_block(col, row - 1);
        let has_down = row + 1 < GRID_H && self.has_active_block(col, row + 1);

        let orig = n;
        if (n.x < -0.5 && has_left) || (n.x > 0.5 && has_right) {
            n.x = 0.0;
        }
        if (n.y < -0.5 && has_up) || (n.y > 0.5 && has_down) {
            n.y = 0.0;
        }
        if n.len2() > 1e-6 {
            n.norm()
        } else {
            orig.norm()
        }
    }

    fn step_dart(&mut self, di: usize, sub_f: f32) -> u32 {
        let mut d = self.s.darts[di];
        if d.active == 0 || d.stuck != 0 {
            return 0;
        }
        let mut events = 0u32;
        d.vy += GRAVITY * sub_f;
        d.x += d.vx * sub_f;
        d.y += d.vy * sub_f;
        d.rot = d.vy.atan2(d.vx);

        // Out-of-bounds (top is allowed for high lob arcs)
        if d.x > STAGE_W + 25.0 || d.x < -40.0 || d.y > STAGE_H + 45.0 {
            self.s.darts[di].active = 0;
            return 0;
        }

        let tip_x = d.x + d.rot.cos() * 5.0;
        let tip_y = d.y + d.rot.sin() * 5.0;

        let n_items = (self.s.item_count as usize).min(MAX_ITEMS);

        // 1. Block collisions first (Rubber bounce / Wood break / Stone stop)
        for idx in 0..n_items {
            let b = self.s.items[idx];
            if b.active == 0 || b.kind < 20 {
                continue;
            }
            let rect = Self::cell_rect(b.col as usize, b.row as usize);
            let center = Vec2::new(d.x, d.y);
            if let Some((raw_n, pen)) = circle_vs_rect(center, DART_R, rect) {
                let n = self.resolve_block_normal(&b, raw_n);
                match b.kind {
                    KIND_WOOD => {
                        self.s.items[idx].active = 0;
                        self.s.items[idx].frozen = 0;
                        self.fx.burst(&mut self.s.rng, b.x, b.y, 10, 125.0, 3.2, 380, C_WOOD_LIGHT, 120.0);
                        d.stuck = 1;
                        d.vx = 0.0;
                        d.vy = 0.0;
                        d.stuck_ms = STUCK_FADE_MS;
                        self.s.darts[di] = d;
                        return events | wg::EV_HIT;
                    }
                    KIND_STONE => {
                        if b.frozen != 0 {
                            self.s.items[idx].frozen = 0;
                            self.fx.burst(&mut self.s.rng, b.x, b.y, 7, 100.0, 3.0, 320, C_ICE_FROST, 70.0);
                        }
                        self.fx.burst(&mut self.s.rng, d.x, d.y, 6, 85.0, 2.2, 240, C_GOLD, 80.0);
                        d.stuck = 1;
                        d.vx = 0.0;
                        d.vy = 0.0;
                        d.stuck_ms = STUCK_FADE_MS;
                        self.s.darts[di] = d;
                        return events | wg::EV_HIT;
                    }
                    KIND_RUBBER => {
                        if b.frozen != 0 {
                            self.s.items[idx].frozen = 0;
                            self.fx.burst(&mut self.s.rng, b.x, b.y, 6, 95.0, 2.8, 300, C_ICE_FROST, 60.0);
                        }
                        let v = Vec2::new(d.vx, d.vy);
                        if v.dot(n) < 0.0 {
                            let refl = v.reflect(n) * RUBBER_RESTITUTION;
                            d.vx = refl.x;
                            d.vy = refl.y;
                            d.rot = d.vy.atan2(d.vx);
                        }
                        d.x += n.x * (pen + 1.0);
                        d.y += n.y * (pen + 1.0);
                        d.rebounds = d.rebounds.saturating_add(1);
                        self.fx.emit(d.x, d.y, 0.0, 0.0, 0.0, 0.0, 3.0, 14.0, C_RUBBER_LIGHT, 0.85, 200, true);
                        self.fx.burst(&mut self.s.rng, d.x, d.y, 5, 80.0, 2.5, 220, C_RUBBER_LIGHT, 40.0);
                        events |= wg::EV_BLIP;
                        if d.rebounds >= MAX_REBOUNDS || d.vx.hypot(d.vy) < 1.6 {
                            d.stuck = 1;
                            d.vx = 0.0;
                            d.vy = 0.0;
                            d.stuck_ms = STUCK_FADE_MS;
                        }
                        self.s.darts[di] = d;
                        return events;
                    }
                    _ => {}
                }
            }
        }

        // 2. Bloon collisions (pierces unfrozen, bounces & cracks frozen)
        let rx = BLOON_RX + DART_R;
        let ry = BLOON_RY + DART_R;
        for idx in 0..n_items {
            let b = self.s.items[idx];
            if b.active == 0 || b.kind >= 20 {
                continue;
            }
            let hit_center = ((d.x - b.x) / rx).powi(2) + ((d.y - b.y) / ry).powi(2) <= 1.0;
            let hit_tip = ((tip_x - b.x) / rx).powi(2) + ((tip_y - b.y) / ry).powi(2) <= 1.0;
            if hit_center || hit_tip {
                if b.frozen != 0 {
                    // Brittle frozen bloon: rebounds dart & cracks ice shell off!
                    self.s.items[idx].frozen = 0;
                    let raw_n = Vec2::new((d.x - b.x) / (rx * rx), (d.y - b.y) / (ry * ry)).norm();
                    let n = if raw_n.len2() > 1e-6 { raw_n } else { Vec2::new(-1.0, 0.0) };
                    let v = Vec2::new(d.vx, d.vy);
                    if v.dot(n) < 0.0 {
                        let refl = v.reflect(n) * ICE_RESTITUTION;
                        d.vx = refl.x;
                        d.vy = refl.y;
                        d.rot = d.vy.atan2(d.vx);
                    }
                    d.x = b.x + n.x * (rx + 1.2);
                    d.y = b.y + n.y * (ry + 1.2);
                    d.rebounds = d.rebounds.saturating_add(1);
                    self.fx.burst(&mut self.s.rng, b.x, b.y, 10, 120.0, 3.2, 340, C_ICE_FROST, 70.0);
                    self.popups.push("CRACK!", b.x, (b.y - 16.0).max(46.0), 10.5, C_ICE_FROST, 520);
                    if d.rebounds >= MAX_REBOUNDS {
                        d.stuck = 1;
                        d.vx = 0.0;
                        d.vy = 0.0;
                        d.stuck_ms = STUCK_FADE_MS;
                    }
                    self.s.darts[di] = d;
                    return events | wg::EV_HIT;
                } else {
                    d.pierced = d.pierced.saturating_add(1);
                    events |= self.pop_bloon(idx);
                }
            }
        }

        self.s.darts[di] = d;
        events
    }

    fn step_tack(&mut self, ti: usize, sub_f: f32) -> u32 {
        let mut t = self.s.tacks[ti];
        if t.active == 0 {
            return 0;
        }
        t.vy += TACK_GRAV * sub_f;
        t.x += t.vx * sub_f;
        t.y += t.vy * sub_f;
        t.rot = t.vy.atan2(t.vx);
        t.age_frames += sub_f;

        if t.age_frames > TACK_LIFE_FRAMES || t.x < -25.0 || t.x > STAGE_W + 25.0 || t.y > STAGE_H + 30.0 {
            self.s.tacks[ti].active = 0;
            return 0;
        }

        let mut events = 0u32;
        if t.age_frames >= 0.4 {
            let n_items = (self.s.item_count as usize).min(MAX_ITEMS);
            let rx = BLOON_RX + TACK_R;
            let ry = BLOON_RY + TACK_R;
            for idx in 0..n_items {
                let b = self.s.items[idx];
                if b.active == 0 {
                    continue;
                }
                if b.kind >= 20 {
                    let rect = Self::cell_rect(b.col as usize, b.row as usize);
                    if circle_vs_rect(Vec2::new(t.x, t.y), TACK_R, rect).is_some() {
                        if b.kind == KIND_WOOD {
                            self.s.items[idx].active = 0;
                            self.s.items[idx].frozen = 0;
                            self.fx.burst(&mut self.s.rng, b.x, b.y, 7, 110.0, 2.8, 320, C_WOOD_LIGHT, 100.0);
                            events |= wg::EV_HIT;
                        } else if b.frozen != 0 {
                            self.s.items[idx].frozen = 0;
                            self.fx.burst(&mut self.s.rng, b.x, b.y, 5, 90.0, 2.6, 280, C_ICE_FROST, 60.0);
                        }
                        self.s.tacks[ti].active = 0;
                        return events;
                    }
                } else if ((t.x - b.x) / rx).powi(2) + ((t.y - b.y) / ry).powi(2) <= 1.0 {
                    if b.frozen != 0 {
                        self.s.items[idx].frozen = 0;
                        self.fx.burst(&mut self.s.rng, b.x, b.y, 8, 105.0, 2.8, 300, C_ICE_FROST, 60.0);
                        self.s.tacks[ti].active = 0;
                        return events | wg::EV_HIT;
                    }
                    events |= self.pop_bloon(idx);
                }
            }
        }

        self.s.tacks[ti] = t;
        events
    }

    fn step_projectiles(&mut self, dt_ms: i32) -> u32 {
        let mut events = 0u32;

        // Tick fading stuck darts
        for d in &mut self.s.darts {
            if d.active != 0 && d.stuck != 0 {
                d.stuck_ms = (d.stuck_ms - dt_ms).max(0);
                if d.stuck_ms == 0 {
                    d.active = 0;
                    d.stuck = 0;
                }
            }
        }

        if self.flying_darts() == 0 && self.active_tacks() == 0 {
            return 0;
        }

        // Substep at <= ~4 px per step so fast darts never tunnel through bloons or walls
        let substeps = ((dt_ms + 2) / 3).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);

        for _ in 0..substeps {
            for di in 0..MAX_DARTS {
                if self.s.darts[di].active != 0 && self.s.darts[di].stuck == 0 {
                    events |= self.step_dart(di, sub_f);
                }
            }
            for ti in 0..MAX_TACKS {
                if self.s.tacks[ti].active != 0 {
                    events |= self.step_tack(ti, sub_f);
                }
            }
        }

        for di in 0..MAX_DARTS {
            let d = self.s.darts[di];
            if d.active != 0 && d.stuck == 0 {
                self.dart_trails[di].push(d.x, d.y, 3.0);
            }
        }
        for ti in 0..MAX_TACKS {
            let t = self.s.tacks[ti];
            if t.active != 0 {
                self.tack_trails[ti].push(t.x, t.y, 2.2);
            }
        }

        events
    }

    fn complete_stage(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1);
        let extra_pops = self.s.stage_pops.saturating_sub(self.s.target_pops);
        let lvl_score = self.s.stage_pops * 100 + self.s.darts_left * 250 + extra_pops * 50 + (lvl as u32 + 1) * 150;

        self.s.last_cleared = lvl;
        self.s.last_level_score = lvl_score;
        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);

        self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, STAGE_H * 0.45, 24, 185.0, 4.5, 680, C_GOLD, 80.0);
        self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, STAGE_H * 0.45, 18, 160.0, 4.0, 620, C_BLOON_RED, 70.0);
        self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, STAGE_H * 0.45, 18, 160.0, 4.0, 620, C_BLOON_BLUE, 70.0);

        if lvl + 1 >= NUM_LEVELS {
            self.s.over = 1;
            self.s.won = 1;
            self.s.reached = NUM_LEVELS - 1;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                self.popups.push("ALL 12 STAGES CLEARED!", STAGE_W * 0.5, 200.0, 16.0, C_GOLD, 1600);
                return wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
            }
            return wg::EV_LEVEL | wg::EV_WIN;
        }

        self.s.reached = self.s.reached.max(lvl + 1);
        let msg = format!("STAGE {} CLEAR! +{}", lvl + 1, lvl_score);
        self.popups.push(&msg, STAGE_W * 0.5, 180.0, 15.0, C_GOLD, 950);
        self.load_stage(lvl + 1);
        wg::EV_LEVEL
    }

    fn trigger_lose(&mut self) -> u32 {
        self.s.over = 1;
        self.s.won = 0;
        self.shake.trigger(6.0, 300);
        self.popups.push("OUT OF DARTS!", STAGE_W * 0.5, 195.0, 16.0, C_BLOON_RED, 1400);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }
        0
    }

    fn draw_cloud(&self, s: &mut Screen, cx: f32, cy: f32, scale: f32) {
        s.ellipse(cx, cy, 34.0 * scale, 14.0 * scale, C_WHITE, 0.72);
        s.disc(cx - 16.0 * scale, cy - 6.0 * scale, 14.0 * scale, C_WHITE, 0.78);
        s.disc(cx + 8.0 * scale, cy - 9.0 * scale, 17.0 * scale, C_WHITE, 0.80);
        s.disc(cx + 24.0 * scale, cy - 3.0 * scale, 12.0 * scale, C_WHITE, 0.72);
    }

    fn draw_perch(&self, s: &mut Screen) {
        let mx = self.s.monkey_x;
        let my = self.s.monkey_y;
        // Leafy jungle branch extending from left stage edge to monkey perch
        let bx0 = (mx - 110.0).min(0.0);
        let bx1 = mx + 22.0;
        let by = my + 16.0;
        s.line(bx0, by + 10.0, bx1, by, 7.0, C_WOOD_DARK, 1.0);
        s.line(bx0, by + 8.0, bx1 - 2.0, by - 2.0, 3.8, C_WOOD_LIGHT, 0.92);

        // Leafy jungle fronds around the perch
        let leaves = [
            (mx - 22.0, by + 2.0, -0.45f32, 16.0f32),
            (mx - 10.0, by + 7.0, 0.25, 14.0),
            (mx + 14.0, by + 4.0, 0.50, 15.0),
            (mx - 32.0, by + 10.0, -0.75, 14.0),
        ];
        for (lx, ly, ang, len) in leaves {
            let xf = Transform::trs(lx, ly, ang, 1.0, 1.0);
            let leaf = [(0.0, 0.0), (len * 0.45, -5.5), (len, 0.0), (len * 0.45, 5.5)];
            s.fill_poly_xf(&leaf, &xf, C_LEAF_DARK, 1.0);
            let vein = [(1.5, 0.0), (len * 0.5, -3.2), (len * 0.9, 0.0), (len * 0.5, 2.2)];
            s.fill_poly_xf(&vein, &xf, C_LEAF_BRIGHT, 0.85);
        }
    }

    fn draw_dart_shape(&self, s: &mut Screen, x: f32, y: f32, rot: f32, alpha: f32) {
        let xf = Transform::trs(x, y, rot, 1.0, 1.0);
        // Feathered tail fins
        let fin_top = [(-11.0, -1.0), (-15.0, -4.5), (-7.0, -4.5), (-5.0, -1.0)];
        let fin_bot = [(-11.0, 1.0), (-15.0, 4.5), (-7.0, 4.5), (-5.0, 1.0)];
        s.fill_poly_xf(&fin_top, &xf, C_GOLD, alpha);
        s.fill_poly_xf(&fin_bot, &xf, C_ORANGE, alpha);
        // Shaft
        let (sa, sb) = (xf.apply(-10.0, 0.0), xf.apply(5.5, 0.0));
        s.line(sa.0, sa.1, sb.0, sb.1, 1.6, C_DART_SHAFT, alpha);
        // Metallic dart tip
        let tip = [(4.5, -2.4), (12.5, 0.0), (4.5, 2.4)];
        s.fill_poly_xf(&tip, &xf, C_DART_TIP, alpha);
        s.polyline_xf(&tip, true, &xf, 0.45, C_INK, alpha * 0.75);
    }

    fn draw_monkey(&self, s: &mut Screen) {
        let mx = self.s.monkey_x;
        let my = self.s.monkey_y;
        let wag = (self.bob_phase * 1.4).sin() * 2.5;

        // Curled brown tail
        s.cubic_bezier(
            (mx - 6.0, my + 10.0),
            (mx - 20.0, my + 12.0),
            (mx - 24.0, my - 4.0 + wag),
            (mx - 15.0, my - 7.0 + wag),
            2.1,
            C_MONKEY_DARK,
            1.0,
        );

        // Feet on branch
        s.ellipse(mx - 5.0, my + 13.5, 5.0, 3.0, C_MONKEY_TAN, 1.0);
        s.ellipse(mx + 6.0, my + 13.5, 5.0, 3.0, C_MONKEY_TAN, 1.0);

        // Torso & belly
        s.ellipse(mx, my + 3.0, 9.5, 11.5, C_MONKEY_FUR, 1.0);
        s.ellipse(mx + 2.0, my + 4.0, 6.0, 8.0, C_MONKEY_TAN, 0.95);

        // Ears
        s.disc(mx - 10.5, my - 11.5, 4.6, C_MONKEY_FUR, 1.0);
        s.disc(mx - 10.5, my - 11.5, 2.5, C_MONKEY_TAN, 1.0);
        s.disc(mx + 10.5, my - 11.5, 4.6, C_MONKEY_FUR, 1.0);
        s.disc(mx + 10.5, my - 11.5, 2.5, C_MONKEY_TAN, 1.0);

        // Head & muzzle
        s.disc(mx, my - 12.0, 9.8, C_MONKEY_FUR, 1.0);
        s.ellipse(mx + 2.5, my - 10.0, 7.2, 5.5, C_MONKEY_TAN, 1.0);
        s.disc(mx - 1.5, my - 14.0, 3.8, C_MONKEY_TAN, 0.95);
        s.disc(mx + 4.2, my - 14.0, 3.8, C_MONKEY_TAN, 0.95);

        // Eyes (wide & focused when throwing or flying)
        let wide = self.flying_darts() > 0 || self.s.charging_key != 0 || self.s.charging_ptr != 0;
        let er = if wide { 2.3 } else { 1.9 };
        s.disc(mx - 0.8, my - 14.2, er, C_WHITE, 1.0);
        s.disc(mx + 4.8, my - 14.2, er, C_WHITE, 1.0);
        s.disc(mx - 0.3, my - 14.2, 1.15, C_INK, 1.0);
        s.disc(mx + 5.3, my - 14.2, 1.15, C_INK, 1.0);
        // Smile
        s.arc(mx + 2.5, my - 9.2, 3.5, 0.15, PI - 0.15, 0.75, C_MONKEY_DARK, 0.9);

        // Throwing arm aligned with aim_angle (kicks slightly when throwing)
        let throw_kick = if self.s.throw_anim_ms > 0 {
            let t = self.s.throw_anim_ms as f32 / 220.0;
            t * 0.45
        } else {
            0.0
        };
        let arm_ang = self.s.aim_angle + throw_kick;
        let sx = mx + 4.0;
        let sy = my - 3.0;
        let hx = sx + arm_ang.cos() * 15.0;
        let hy = sy + arm_ang.sin() * 15.0;
        s.line(sx, sy, hx, hy, 3.2, C_MONKEY_FUR, 1.0);
        s.disc(hx, hy, 3.4, C_MONKEY_TAN, 1.0);

        // Draw held dart when ready to throw
        if self.can_throw() {
            let (dx, dy) = self.hand_pos();
            self.draw_dart_shape(s, dx, dy, self.s.aim_angle, 1.0);
        }
    }

    fn draw_aim_preview(&self, s: &mut Screen) {
        if self.s.over != 0 || self.s.darts_left == 0 {
            return;
        }
        let speed = Self::muzzle_speed(self.s.aim_power);
        let (mut px, mut py) = self.hand_pos();
        let vx = self.s.aim_angle.cos() * speed;
        let mut vy = self.s.aim_angle.sin() * speed;

        // Dotted trajectory arc preview using authentic gravity = 0.7 / 50fps frame
        for step in 1..=18 {
            vy += GRAVITY * 0.5;
            px += vx;
            py += vy;
            vy += GRAVITY * 0.5;
            if px > STAGE_W + 10.0 || py > STAGE_H + 10.0 {
                break;
            }
            let a = (0.92 - step as f32 * 0.044).clamp(0.15, 0.92);
            let r = (2.6 - step as f32 * 0.08).clamp(1.1, 2.6);
            s.disc(px, py, r + 0.6, C_INK, a * 0.35);
            s.disc(px, py, r, if self.s.triple_ready != 0 { C_GOLD } else { C_WHITE }, a);
        }

        // Triple-shot fan preview hints
        if self.s.triple_ready != 0 {
            for sign in [-1.0f32, 1.0] {
                let ang = self.s.aim_angle + sign * TRIPLE_FAN_RAD;
                let (mut fx, mut fy) = self.hand_pos();
                let fvx = ang.cos() * speed;
                let mut fvy = ang.sin() * speed;
                for step in 1..=8 {
                    fvy += GRAVITY * 0.5;
                    fx += fvx;
                    fy += fvy;
                    fvy += GRAVITY * 0.5;
                    s.disc(fx, fy, 1.6, C_BLOON_TRIPLE, (0.75 - step as f32 * 0.07).max(0.15));
                }
            }
        }

        // Compact aim angle & power bar near monkey perch
        let bar_x = (self.s.monkey_x - 16.0).clamp(8.0, 180.0);
        let bar_y = if self.s.monkey_y > STAGE_H - 96.0 { self.s.monkey_y - 54.0 } else { self.s.monkey_y + 30.0 };
        let bar_w = 104.0;
        let bar_h = 24.0;
        s.rect(bar_x, bar_y, bar_w, bar_h, 5.0, C_HUD_BG, 0.84);
        s.rect_outline(bar_x, bar_y, bar_w, bar_h, 5.0, 0.75, C_HUD_LINE, 0.85);

        let pct = Self::power_pct(self.s.aim_power);
        let deg = (-self.s.aim_angle.to_degrees()).round() as i32;
        let txt = format!("{deg}d  {pct}%");
        s.text_c(&txt, bar_x + bar_w * 0.5, bar_y + 7.5, 7.8, C_WHITE, 1.0);

        let fill_x = bar_x + 7.0;
        let fill_y = bar_y + 14.5;
        let fill_max = bar_w - 14.0;
        s.rect(fill_x, fill_y, fill_max, 5.5, 2.5, C_INK, 0.75);
        let frac = (pct as f32 / 100.0).clamp(0.0, 1.0);
        if frac > 0.0 {
            let col_r = if frac > 0.75 {
                C_DART_SHAFT
            } else if frac > 0.4 {
                C_GOLD
            } else {
                C_GRASS_LIGHT
            };
            s.rect_grad_h(fill_x, fill_y, (fill_max * frac).max(4.0), 5.5, 2.5, C_GRASS_LIGHT, col_r, 1.0);
        }

        // Subtle pointer reticle on playfield
        if self.ptr_inside && self.hover_icon.is_none() && self.ptr_y > 38.0 {
            s.ring(self.ptr_x, self.ptr_y, 7.5, 1.1, C_WHITE, 0.7);
            s.disc(self.ptr_x, self.ptr_y, 1.8, C_GOLD, 0.9);
        }
    }

    fn draw_block(&self, s: &mut Screen, b: &BloonCell) {
        let rect = Self::cell_rect(b.col as usize, b.row as usize);
        let x = rect.x + 0.5;
        let y = rect.y + 0.5;
        let w = rect.w - 1.0;
        let h = rect.h - 1.0;

        match b.kind {
            KIND_WOOD => {
                s.rect_grad(x, y, w, h, 3.0, C_WOOD_LIGHT, C_WOOD_DARK, 1.0);
                s.rect_outline(x, y, w, h, 3.0, 1.1, C_INK, 0.65);
                s.line(x + 3.0, y + 3.0, x + w - 3.0, y + h - 3.0, 1.4, C_WOOD_DARK, 0.8);
                s.line(x + w - 3.0, y + 3.0, x + 3.0, y + h - 3.0, 1.4, C_WOOD_DARK, 0.8);
                s.rect_outline(x + 3.0, y + 3.0, w - 6.0, h - 6.0, 1.5, 1.0, C_GOLD, 0.35);
            }
            KIND_STONE => {
                s.rect_grad(x, y, w, h, 2.5, C_STONE_LIGHT, C_STONE_DARK, 1.0);
                s.rect_outline(x, y, w, h, 2.5, 1.1, C_INK, 0.72);
                s.line(x + 2.0, y + 2.5, x + w - 2.0, y + 2.5, 1.0, C_WHITE, 0.35);
                s.disc(x + 5.0, y + 5.5, 1.3, C_INK, 0.45);
                s.disc(x + w - 5.0, y + 5.5, 1.3, C_INK, 0.45);
                s.disc(x + 5.0, y + h - 5.5, 1.3, C_INK, 0.45);
                s.disc(x + w - 5.0, y + h - 5.5, 1.3, C_INK, 0.45);
            }
            KIND_RUBBER => {
                s.rect_grad(x, y, w, h, 5.5, C_RUBBER_LIGHT, C_RUBBER_DARK, 1.0);
                s.rect_outline(x, y, w, h, 5.5, 1.2, C_WHITE, 0.55);
                s.ellipse(b.x - 3.0, b.y - 6.0, 5.5, 2.5, C_WHITE, 0.38);
                s.ring(b.x, b.y + 1.0, 6.2, 1.2, C_WHITE, 0.35);
            }
            _ => {}
        }

        if b.frozen != 0 {
            s.rect(x - 0.5, y - 0.5, w + 1.0, h + 1.0, 3.0, C_ICE_FROST, 0.55);
            s.rect_outline(x - 0.5, y - 0.5, w + 1.0, h + 1.0, 3.0, 1.2, C_WHITE, 0.85);
        }
    }

    fn draw_bloon(&self, s: &mut Screen, b: &BloonCell) {
        let sway = (self.bob_phase + b.col as f32 * 0.65 + b.row as f32 * 0.45).sin() * 1.35;
        let cx = b.x;
        let cy = b.y + sway;

        // String & knot below bloon
        let knot_y = cy + BLOON_RY;
        s.quad_bezier(
            (cx, knot_y),
            (cx + sway * 1.4, knot_y + 5.5),
            (cx - sway * 0.8, knot_y + 11.0),
            0.55,
            C_WHITE,
            0.78,
        );
        s.tri((cx, knot_y - 1.0), (cx - 2.6, knot_y + 2.6), (cx + 2.6, knot_y + 2.6), Self::bloon_color(b), 1.0);

        let body_col = Self::bloon_color(b);
        let dark_col = mix(C_INK, body_col, 0.68);
        let light_col = mix(C_WHITE, body_col, 0.48);

        // Subtle rim & glossy body
        s.ellipse(cx, cy, BLOON_RX + 0.8, BLOON_RY + 0.8, dark_col, 0.85);
        s.ellipse(cx, cy, BLOON_RX, BLOON_RY, body_col, 1.0);
        // Glossy upper-left shine
        s.ellipse(cx - 4.0, cy - 6.0, 3.2, 4.8, light_col, 0.72);
        s.disc(cx - 4.6, cy - 7.8, 1.4, C_WHITE, 0.82);

        // Crisp icons inside Special Bloons
        match b.kind {
            KIND_BOMB => {
                // Fuse spark + radial bomb emblem
                s.line(cx + 2.0, cy - 11.0, cx + 5.0, cy - 15.0, 1.0, C_GOLD, 1.0);
                s.disc(cx + 5.5, cy - 15.5, 2.2, C_ORANGE, 0.95);
                s.disc(cx, cy + 1.0, 5.2, C_INK, 0.9);
                s.disc(cx, cy + 1.0, 4.0, C_DART_SHAFT, 0.95);
                s.disc(cx, cy + 1.0, 2.0, C_GOLD, 1.0);
            }
            KIND_TACK => {
                // 8 radial tacks pointing outward
                for i in 0..8 {
                    let a = i as f32 * (TAU / 8.0);
                    let (ax, ay) = (cx + a.cos() * 2.0, cy + a.sin() * 2.0);
                    let (bx, by) = (cx + a.cos() * 7.8, cy + a.sin() * 7.8);
                    s.line(ax, ay, bx, by, 0.85, C_WHITE, 0.96);
                }
                s.disc(cx, cy, 2.6, C_GOLD, 1.0);
            }
            KIND_EXTRA_DARTS => {
                // "+3" badge inside emerald bloon
                s.disc(cx, cy, 7.6, C_HUD_BG, 0.72);
                s.text_c("+3", cx, cy + 0.4, 9.2, C_GOLD, 1.0);
            }
            KIND_TRIPLE => {
                // 3 fanned mini-dart lines
                for off in [-0.42f32, 0.0, 0.42] {
                    let a = -FRAC_PI_2 + off;
                    let (ax, ay) = (cx - a.cos() * 5.0, cy + 3.0 - a.sin() * 5.0);
                    let (bx, by) = (cx + a.cos() * 7.5, cy + 1.0 + a.sin() * 7.5);
                    s.line(ax, ay, bx, by, 1.0, C_WHITE, 0.96);
                    s.disc(bx, by, 1.5, C_GOLD, 1.0);
                }
            }
            KIND_ICE => {
                // 6-point snowflake crystal inside ice bloon
                for i in 0..3 {
                    let a = i as f32 * (PI / 3.0);
                    let dx = a.cos() * 6.8;
                    let dy = a.sin() * 6.8;
                    s.line(cx - dx, cy - dy, cx + dx, cy + dy, 0.9, C_WHITE, 0.95);
                }
                s.disc(cx, cy, 2.4, C_ICE_FROST, 1.0);
            }
            _ => {}
        }

        // Brittle frozen ice coating when frozen by an Ice bloon
        if b.frozen != 0 {
            s.ellipse(cx, cy, BLOON_RX + 1.4, BLOON_RY + 1.4, C_ICE_FROST, 0.52);
            s.line(cx - 6.0, cy - 4.0, cx + 5.0, cy + 5.0, 0.85, C_WHITE, 0.85);
            s.line(cx + 5.0, cy - 6.0, cx - 5.0, cy + 4.0, 0.85, C_WHITE, 0.85);
        }
    }

    fn draw_tack_shape(&self, s: &mut Screen, t: &TackState) {
        let xf = Transform::trs(t.x, t.y, t.rot, 1.0, 1.0);
        let spike = [(-3.0, -2.0), (6.5, 0.0), (-3.0, 2.0)];
        s.fill_poly_xf(&spike, &xf, C_TACK_METAL, 1.0);
        let head = [(-5.0, -3.5), (-2.5, -3.5), (-2.5, 3.5), (-5.0, 3.5)];
        s.fill_poly_xf(&head, &xf, C_BLOON_TACK, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar
        s.rect(8.0, 5.0, 586.0, 28.0, 6.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 5.0, 586.0, 28.0, 6.0, 0.9, C_HUD_LINE, 0.85);

        let def = &STAGES[self.s.level.clamp(0, NUM_LEVELS - 1) as usize];
        let stage_str = format!("STAGE {}/{}", self.s.level + 1, NUM_LEVELS);
        s.text(&stage_str, 16.0, 19.0, 10.5, C_GOLD, 1.0);
        s.text(def.title, 102.0, 19.0, 9.5, C_SKY_BOT, 0.95);

        let goal_met = self.s.stage_pops >= self.s.target_pops;
        let pop_col = if goal_met { C_GRASS_LIGHT } else { C_WHITE };
        let pop_str = format!("POPPED {}/{}", self.s.stage_pops, self.s.target_pops);
        s.text(&pop_str, 248.0, 19.0, 10.0, pop_col, 1.0);

        let dart_col = if self.s.darts_left <= 1 { C_ORANGE } else { C_WHITE };
        let darts_str = format!("DARTS {}", self.s.darts_left);
        s.text(&darts_str, 372.0, 19.0, 10.0, dart_col, 1.0);

        if self.s.triple_ready != 0 {
            s.rect(438.0, 9.0, 64.0, 20.0, 4.0, C_BLOON_TRIPLE, 0.85);
            s.text_c("TRIPLE!", 470.0, 19.0, 8.2, C_WHITE, 1.0);
        }

        let score_str = format!("SCORE {}", self.s.score);
        s.text_r(&score_str, 584.0, 19.0, 10.0, C_GOLD, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Helper hint before first throw of the stage
        if self.s.darts_thrown == 0 && self.s.over == 0 {
            s.rect(144.0, STAGE_H - 28.0, 352.0, 22.0, 6.0, C_HUD_BG, 0.82);
            s.rect_outline(144.0, STAGE_H - 28.0, 352.0, 22.0, 6.0, 0.75, C_GOLD, 0.75);
            s.text_c(
                "AIM POINTER OR UP/DOWN  -  HOLD & RELEASE CLICK OR SPACE",
                STAGE_W * 0.5,
                STAGE_H - 17.0,
                8.2,
                C_WHITE,
                0.98,
            );
        }

        // Portrait extra panel
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GRASS_LIGHT, 0.55);
            s.rect(20.0, STAGE_H + 20.0, STAGE_W - 40.0, 66.0, 8.0, C_HUD_BG, 0.86);
            s.rect_outline(20.0, STAGE_H + 20.0, STAGE_W - 40.0, 66.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            let p_str = format!(
                "STAGE {}: {}   |   TARGET {}/{}   |   BEST {}",
                self.s.level + 1,
                def.title,
                self.s.stage_pops,
                self.s.target_pops,
                self.best()
            );
            s.text_c(&p_str, STAGE_W * 0.5, STAGE_H + 40.0, 10.5, C_GOLD, 1.0);
            s.text_c("TAP OR DRAG PLAYFIELD TO AIM & THROW DARTS", STAGE_W * 0.5, STAGE_H + 64.0, 10.0, C_WHITE, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_WHITE, 0.4);
            s.text_c("BLOONS ARCHER", STAGE_W * 0.5, -24.0, 14.0, C_WHITE, 0.92);
        }
    }
}

impl Game for BloonsArcher {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = BloonsArcher {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            dart_trails: [Trail::new(), Trail::new(), Trail::new()],
            tack_trails: core::array::from_fn(|_| Trail::new()),
            cloud_phase: 0.0,
            bob_phase: 0.0,
            ptr_x: 320.0,
            ptr_y: 220.0,
            ptr_inside: false,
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
            ..Save::default()
        };
        self.load_stage(start_lvl);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.cloud_phase = 0.0;
        self.bob_phase = 0.0;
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
        self.cloud_phase = (self.cloud_phase + dt_s * 6.5) % (STAGE_W + 220.0);
        self.bob_phase = (self.bob_phase + dt_s * 3.2) % TAU;
        if self.s.throw_anim_ms > 0 {
            self.s.throw_anim_ms = (self.s.throw_anim_ms - dt_ms).max(0);
        }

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

        let mut events = self.step_projectiles(dt_ms);

        // Settle check for stage clear or out-of-darts loss
        if self.settled() {
            if self.s.stage_pops >= self.s.target_pops {
                return events | self.complete_stage();
            }
            if self.s.darts_left == 0 {
                return events | self.trigger_lose();
            }
        }

        // Keyboard aiming (UP/DOWN angle, LEFT/RIGHT fine power)
        if (input.held & wg::UP) != 0 {
            self.s.aim_angle = (self.s.aim_angle - AIM_RAD_PER_SEC * dt_s).clamp(MIN_AIM_RAD, MAX_AIM_RAD);
        }
        if (input.held & wg::DOWN) != 0 {
            self.s.aim_angle = (self.s.aim_angle + AIM_RAD_PER_SEC * dt_s).clamp(MIN_AIM_RAD, MAX_AIM_RAD);
        }
        if (input.held & wg::LEFT) != 0 {
            self.s.aim_power = (self.s.aim_power - POWER_RATE_PER_SEC * dt_s).clamp(MIN_POWER_RAW, MAX_POWER_RAW);
        }
        if (input.held & wg::RIGHT) != 0 {
            self.s.aim_power = (self.s.aim_power + POWER_RATE_PER_SEC * dt_s).clamp(MIN_POWER_RAW, MAX_POWER_RAW);
        }

        // Hold & release A to charge/oscillate power & fire
        if (input.pressed & wg::A) != 0 && self.can_throw() {
            self.s.charging_key = 1;
        }
        if self.s.charging_key != 0 {
            if (input.held & wg::A) != 0 {
                self.s.aim_power += POWER_RATE_PER_SEC * self.s.power_dir * dt_s;
                if self.s.aim_power >= MAX_POWER_RAW {
                    self.s.aim_power = MAX_POWER_RAW;
                    self.s.power_dir = -1.0;
                } else if self.s.aim_power <= MIN_POWER_RAW {
                    self.s.aim_power = MIN_POWER_RAW;
                    self.s.power_dir = 1.0;
                }
            } else {
                self.s.charging_key = 0;
                events |= self.fire_dart();
            }
        }

        // Stationary pointer hold > 180ms also oscillates power like classic Bloons
        if self.s.charging_ptr != 0 {
            self.s.ptr_hold_ms = self.s.ptr_hold_ms.saturating_add(dt_ms);
            if self.s.ptr_dragged == 0 && self.s.ptr_hold_ms > 180 {
                self.s.aim_power += POWER_RATE_PER_SEC * self.s.power_dir * dt_s;
                if self.s.aim_power >= MAX_POWER_RAW {
                    self.s.aim_power = MAX_POWER_RAW;
                    self.s.power_dir = -1.0;
                } else if self.s.aim_power <= MIN_POWER_RAW {
                    self.s.aim_power = MIN_POWER_RAW;
                    self.s.power_dir = 1.0;
                }
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.ptr_inside = p.inside;
        if p.inside {
            self.ptr_x = p.x;
            self.ptr_y = p.y;
        }
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        if (p.pressed & wg::M_LEFT) != 0 {
            if self.hover_icon == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if p.inside && self.s.over == 0 && self.can_throw() {
                self.s.charging_ptr = 1;
                self.s.ptr_hold_ms = 0;
                self.s.ptr_press_x = p.x;
                self.s.ptr_press_y = p.y;
                self.s.ptr_dragged = 0;
                self.aim_at_point(p.x, p.y, true);
            }
        }

        if p.inside && self.hover_icon.is_none() && self.s.over == 0 {
            if self.s.charging_ptr != 0 {
                if (p.x - self.s.ptr_press_x).hypot(p.y - self.s.ptr_press_y) > 4.0 {
                    self.s.ptr_dragged = 1;
                }
                let update_pow = self.s.ptr_dragged != 0 || self.s.ptr_hold_ms <= 180;
                self.aim_at_point(p.x, p.y, update_pow);
            } else if (p.held & wg::M_LEFT) == 0 {
                self.aim_at_point(p.x, p.y, true);
            }
        }

        if ((p.released & wg::M_LEFT) != 0 || (p.held & wg::M_LEFT) == 0) && self.s.charging_ptr != 0 {
            self.s.charging_ptr = 0;
            self.s.ptr_hold_ms = 0;
            self.s.ptr_dragged = 0;
            return self.fire_dart();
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
        s.background(1, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            // Sunny blue meadow sky
            let sky_h = (STAGE_H - by0).max(STAGE_H);
            s.rect_grad(bx0, by0, bx1 - bx0, sky_h, 0.0, C_SKY_TOP, C_SKY_BOT, 1.0);
            s.rect_grad(bx0, 140.0, bx1 - bx0, 310.0, 0.0, C_SKY_MID, C_SKY_BOT, 0.45);

            // Warm sun in upper right
            s.disc_grad(575.0, 82.0, 74.0, C_SUN_GLOW, C_SKY_MID, 0.45, 0.0);
            s.disc(575.0, 82.0, 26.0, C_SUN_CORE, 0.95);

            // Distant rolling meadow hills
            s.ellipse(160.0, 442.0, 260.0, 72.0, C_HILL_FAR, 0.85);
            s.ellipse(480.0, 446.0, 280.0, 78.0, C_HILL_FAR, 0.85);
            s.ellipse(290.0, 456.0, 340.0, 62.0, C_HILL_MID, 0.92);
            s.ellipse(580.0, 462.0, 220.0, 56.0, C_HILL_MID, 0.92);

            // Sunny green meadow ground extending to bottom of visible viewport
            let ground_y = 446.0;
            let ground_h = (by1 - ground_y).max(60.0);
            s.rect_grad(bx0, ground_y, bx1 - bx0, ground_h, 0.0, C_GRASS_MAIN, C_EARTH, 1.0);
            s.rect_grad(bx0, ground_y, bx1 - bx0, 12.0, 0.0, C_GRASS_LIGHT, C_GRASS_MAIN, 1.0);
            s.line(bx0, ground_y, bx1, ground_y, 1.0, C_GRASS_DARK, 0.75);

            // Soft foliage tuft silhouettes on the left meadow edge
            s.disc(14.0, 446.0, 22.0, C_LEAF_DARK, 0.75);
            s.disc(34.0, 452.0, 16.0, C_GRASS_DARK, 0.80);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Drifting clouds
            let c1 = (self.cloud_phase + 110.0) % (STAGE_W + 200.0) - 100.0;
            let c2 = (self.cloud_phase * 0.7 + 360.0) % (STAGE_W + 200.0) - 100.0;
            let c3 = (self.cloud_phase * 0.45 + 520.0) % (STAGE_W + 200.0) - 100.0;
            self.draw_cloud(s, c1, 86.0, 1.0);
            self.draw_cloud(s, c2, 126.0, 0.82);
            self.draw_cloud(s, c3, 72.0, 0.68);

            // Perch & Dart Monkey
            self.draw_perch(s);
            self.draw_monkey(s);
            self.draw_aim_preview(s);

            // Active blocks & bloons
            let n = (self.s.item_count as usize).min(MAX_ITEMS);
            for b in &self.s.items[..n] {
                if b.active != 0 && b.kind >= 20 {
                    self.draw_block(s, b);
                }
            }
            for b in &self.s.items[..n] {
                if b.active != 0 && b.kind < 20 {
                    self.draw_bloon(s, b);
                }
            }

            // Trails + active tacks & darts
            for (i, t) in self.s.tacks.iter().enumerate() {
                if t.active != 0 {
                    self.tack_trails[i].draw(s, 1.4, C_BLOON_TACK, 0.55);
                    self.draw_tack_shape(s, t);
                }
            }
            for (i, d) in self.s.darts.iter().enumerate() {
                if d.active != 0 {
                    if d.stuck == 0 {
                        self.dart_trails[i].draw(s, 2.2, C_WHITE, 0.72);
                        self.draw_dart_shape(s, d.x, d.y, d.rot, 1.0);
                    } else {
                        let alpha = (d.stuck_ms as f32 / STUCK_FADE_MS as f32).clamp(0.0, 1.0);
                        self.draw_dart_shape(s, d.x, d.y, d.rot, alpha);
                    }
                }
            }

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
        h = hash(h, &[hov, self.ptr_inside as u8]);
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
            0 => self.s.total_popped as i32,
            1 => self.s.darts_left as i32,
            2 => self.s.level + 1,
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
            || self.s.elapsed_ms < 0
            || self.s.triple_ready > 1
            || self.s.charging_key > 1
            || self.s.charging_ptr > 1
            || self.s.ptr_dragged > 1
            || self.s.ptr_hold_ms < 0
            || self.s.ptr_hold_ms > 60_000
            || self.s.throw_anim_ms < 0
            || self.s.throw_anim_ms > 1_000
            || self.s.item_count as usize > MAX_ITEMS
            || self.s.darts_left > 999
            || self.s.target_pops > 500
            || self.s.total_bloons > 500
        {
            return false;
        }
        let scalars = [
            self.s.monkey_x,
            self.s.monkey_y,
            self.s.aim_angle,
            self.s.aim_power,
            self.s.power_dir,
            self.s.ptr_press_x,
            self.s.ptr_press_y,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=STAGE_W).contains(&self.s.monkey_x)
            || !(0.0..=STAGE_H).contains(&self.s.monkey_y)
            || !(-PI..=PI).contains(&self.s.aim_angle)
            || !(MIN_POWER_RAW..=MAX_POWER_RAW).contains(&self.s.aim_power)
            || !(self.s.power_dir == 1.0 || self.s.power_dir == -1.0)
        {
            return false;
        }

        let n_items = self.s.item_count as usize;
        for b in &self.s.items[..n_items] {
            if !b.x.is_finite()
                || !b.y.is_finite()
                || !(-50.0..=STAGE_W + 50.0).contains(&b.x)
                || !(-50.0..=STAGE_H + 50.0).contains(&b.y)
                || b.active > 1
                || b.frozen > 1
                || b.color_idx >= 4
                || b.col as usize >= GRID_W
                || b.row as usize >= GRID_H
                || !matches!(
                    b.kind,
                    KIND_REGULAR
                        | KIND_TACK
                        | KIND_EXTRA_DARTS
                        | KIND_BOMB
                        | KIND_ICE
                        | KIND_TRIPLE
                        | KIND_WOOD
                        | KIND_STONE
                        | KIND_RUBBER
                )
            {
                return false;
            }
        }
        for d in &self.s.darts {
            if d.active > 1
                || d.stuck > 1
                || d.stuck_ms < 0
                || d.stuck_ms > 2_000
                || d.rebounds > 64
                || ![d.x, d.y, d.vx, d.vy, d.rot].iter().all(|v| v.is_finite())
            {
                return false;
            }
            if d.active != 0
                && (!(-200.0..=STAGE_W + 200.0).contains(&d.x) || !(-1200.0..=STAGE_H + 200.0).contains(&d.y))
            {
                return false;
            }
        }
        for t in &self.s.tacks {
            if t.active > 1
                || ![t.x, t.y, t.vx, t.vy, t.rot, t.age_frames].iter().all(|v| v.is_finite())
                || !(0.0..=100.0).contains(&t.age_frames)
            {
                return false;
            }
        }

        self.s.charging_key = 0;
        self.s.charging_ptr = 0;
        self.s.ptr_hold_ms = 0;
        self.s.ptr_dragged = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        for tr in &mut self.dart_trails {
            tr.reset();
        }
        for tr in &mut self.tack_trails {
            tr.reset();
        }
        self.hover_icon = None;
        true
    }
}

wg::game!(BloonsArcher);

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
    fn init_and_12_level_picker() {
        let _g = lock_wg();
        assert_eq!(BloonsArcher::CHOICES, &[12]);
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for lvl in 0..12 {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(100 + lvl as u32);
            wg_resize(800, 600);
            wg_frame(0, 16);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_stat(0), 0);
            assert!(wg_stat(1) >= 2);
            assert_eq!(wg_stat(2), lvl + 1);
            assert_eq!(wg_stat(3), -1);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
        }
    }

    #[test]
    fn aim_power_piercing_and_special_bloons() {
        let _g = lock_wg();
        // 1. Live gameplay: pointer aim & click-hold-release pierces multiple bloons on Stage 1
        wg_option(0, 0);
        wg_init(42);
        wg_resize(640, 480);
        wg_frame(0, 16);

        let init_darts = wg_stat(1);
        assert_eq!(init_darts, 5);
        // Aim at Stage 1 bloon cluster (around x=400, y=200) and fire
        wg_mouse(400, 200, 1);
        wg_frame(0, 16);
        wg_mouse(400, 200, 0);
        for _ in 0..90 {
            wg_frame(0, 16);
        }
        assert!(wg_stat(0) >= 4, "expected piercing shot through Stage 1 cluster, popped {}", wg_stat(0));
        assert_eq!(wg_stat(1), init_darts - 1);

        // 2. Direct mechanics checks on BloonsArcher struct: Bomb, Tack, ExtraDarts(+3), Triple, Ice, Rubber, Wood, Stone
        let mut g = BloonsArcher::new();
        g.s.darts_left = 4;
        g.s.target_pops = 50;
        g.s.item_count = 6;
        // Bomb at (300, 240), Regular at (340, 240), Ice-frozen Regular at (320, 260), Stone at (320, 210)
        g.s.items[0] = BloonCell { x: 300.0, y: 240.0, kind: KIND_BOMB, active: 1, ..Default::default() };
        g.s.items[1] = BloonCell { x: 340.0, y: 240.0, kind: KIND_REGULAR, active: 1, ..Default::default() };
        g.s.items[2] = BloonCell { x: 320.0, y: 260.0, kind: KIND_REGULAR, active: 1, frozen: 1, ..Default::default() };
        g.s.items[3] = BloonCell {
            x: 320.0,
            y: 210.0,
            kind: KIND_STONE,
            active: 1,
            frozen: 1,
            col: 12,
            row: 5,
            ..Default::default()
        };
        g.s.items[4] = BloonCell { x: 480.0, y: 240.0, kind: KIND_EXTRA_DARTS, active: 1, ..Default::default() };
        g.s.items[5] = BloonCell { x: 520.0, y: 240.0, kind: KIND_TRIPLE, active: 1, ..Default::default() };

        g.pop_bloon(0); // Detonate Bomb!
        assert_eq!(g.s.items[0].active, 0);
        assert_eq!(g.s.items[1].active, 0);
        assert_eq!(g.s.items[2].active, 0, "Bomb must shatter & pop frozen bloons nearby");
        assert_eq!(g.s.items[3].active, 1, "Stone block survives bomb");
        assert_eq!(g.s.items[3].frozen, 0, "Bomb cracks ice off nearby stone block");

        // Extra Darts (+3) & Triple-shot
        let before_darts = g.s.darts_left;
        g.pop_bloon(4);
        assert_eq!(g.s.darts_left, before_darts + 3);
        g.pop_bloon(5);
        assert_eq!(g.s.triple_ready, 1);
        g.fire_dart();
        assert_eq!(g.s.triple_ready, 0);
        assert_eq!(g.flying_darts(), 3, "Triple-shot must launch 3 fanned darts");

        // Tack 8-way spread + Ice freeze + brittle crack + Rubber bounce + Wood/Stone stop
        let mut g2 = BloonsArcher::new();
        g2.s.darts_left = 3;
        g2.s.target_pops = 50;
        g2.s.item_count = 5;
        g2.s.items[0] = BloonCell { x: 250.0, y: 220.0, kind: KIND_TACK, active: 1, ..Default::default() };
        g2.s.items[1] = BloonCell { x: 400.0, y: 220.0, kind: KIND_ICE, active: 1, ..Default::default() };
        g2.s.items[2] = BloonCell { x: 430.0, y: 220.0, kind: KIND_REGULAR, active: 1, ..Default::default() };
        g2.s.items[3] =
            BloonCell { x: 300.0, y: 220.0, kind: KIND_RUBBER, active: 1, col: 11, row: 5, ..Default::default() };
        g2.s.items[4] =
            BloonCell { x: 350.0, y: 220.0, kind: KIND_WOOD, active: 1, col: 13, row: 5, ..Default::default() };
        g2.pop_bloon(0);
        assert_eq!(g2.active_tacks(), 8, "Tack bloon must fire 8 radial tacks");
        g2.pop_bloon(1);
        assert_eq!(g2.s.items[2].frozen, 1, "Ice bloon must freeze nearby bloon");

        // Test Rubber bounce vs Wood stop on a direct horizontal dart
        let (rx, ry) = BloonsArcher::cell_center(11, 5);
        g2.s.items[3].x = rx;
        g2.s.items[3].y = ry;
        g2.s.darts[0] =
            DartState { x: rx - CELL_W * 0.5 - 2.0, y: ry, vx: 15.0, vy: 0.0, active: 1, ..Default::default() };
        g2.step_dart(0, 0.25);
        assert!(g2.s.darts[0].vx < 0.0, "Dart must bounce left off Rubber block");
        assert_eq!(g2.s.darts[0].stuck, 0);

        let (wx, wy) = BloonsArcher::cell_center(13, 5);
        g2.s.items[4].x = wx;
        g2.s.items[4].y = wy;
        g2.s.darts[1] =
            DartState { x: wx - CELL_W * 0.5 - 2.0, y: wy, vx: 15.0, vy: 0.0, active: 1, ..Default::default() };
        g2.step_dart(1, 0.25);
        assert_eq!(g2.s.darts[1].stuck, 1, "Dart must stop on Wood block");
        assert_eq!(g2.s.items[4].active, 0, "Wood block breaks when hit");
    }

    #[test]
    fn stage_clear_and_stage_12_win_emit_once() {
        let _g = lock_wg();
        // Stage 1: pop enough bloons via keyboard aim & A charge/release, or simulate Stage 1 clear -> advances to Stage 2
        wg_option(0, 0);
        wg_init(7);
        wg_resize(640, 480);

        // Aim & throw gravity-compensated shots across Stage 1 rows 2..7 until Stage 1 clears
        let mut saw_level = false;
        let aim_targets = [(340, 75), (360, 105), (380, 135), (400, 170), (415, 205)];
        for &(ax, ay) in &aim_targets {
            if saw_level {
                break;
            }
            wg_mouse(ax, ay, 1);
            wg_frame(0, 16);
            wg_mouse(ax, ay, 0);
            for _ in 0..85 {
                let ev = wg_frame(0, 16);
                if (ev & wg::EV_LEVEL as i32) != 0 {
                    saw_level = true;
                    assert_eq!(ev, wg::EV_LEVEL as i32);
                    break;
                }
            }
        }
        assert!(saw_level, "Stage 1 should clear with EV_LEVEL");
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_stat(2), 2);
        assert_eq!(wg_over(), 0);

        // Stage 12 (`opt[0] = 11`): clearing emits EV_LEVEL | EV_WIN | EV_GAMEOVER strictly once
        wg_option(0, 11);
        wg_init(77);
        wg_resize(640, 480);
        assert_eq!(wg_stat(2), 12);

        // Shoot lower Igloos Bomb first (before upper Tack triggers lower Ice), then Triple-shot upper Igloo Bomb!
        let mut win_hits = 0;
        let expected_win = (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for &(ax, ay) in &[(490, 390), (302, 136)] {
            if wg_over() != 0 {
                break;
            }
            wg_mouse(ax, ay, 1);
            wg_frame(0, 16);
            wg_mouse(ax, ay, 0);
            for _ in 0..95 {
                let ev = wg_frame(0, 16);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev, expected_win);
                    win_hits += 1;
                }
            }
        }
        assert_eq!(win_hits, 1, "Stage 12 completion must emit EV_LEVEL | EV_WIN | EV_GAMEOVER once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_cleared(), 11);

        // Subsequent frames emit 0
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn out_of_darts_emits_lose_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(19);
        wg_resize(640, 480);

        let mut lose_hits = 0;
        let expected_lose = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        // Fire all 5 darts straight downward into the ground away from bloons
        for _ in 0..5 {
            wg_mouse(120, 470, 1);
            wg_frame(0, 16);
            wg_mouse(120, 470, 0);
            for _ in 0..60 {
                let ev = wg_frame(0, 16);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev, expected_lose);
                    lose_hits += 1;
                }
            }
        }
        assert_eq!(lose_hits, 1, "Out of darts must emit EV_GAMEOVER | EV_LOSE strictly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(1), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(0, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 2);
        wg_init(55);
        wg_resize(800, 600);

        // Aim with UP/DOWN and shoot with A hold/release
        for _ in 0..5 {
            wg_frame(wg::UP as i32, 16);
        }
        wg_frame(wg::A as i32, 16);
        wg_frame(0, 16);
        for _ in 0..45 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_popped = wg_stat(0);
        let saved_darts = wg_stat(1);
        let saved_stage = wg_stat(2);

        // Mutate state by firing another dart
        wg_mouse(450, 180, 1);
        wg_frame(0, 16);
        wg_mouse(450, 180, 0);
        for _ in 0..40 {
            wg_frame(0, 16);
        }
        assert_ne!(wg_stat(1), saved_darts);

        // Restore saved state
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_popped);
        assert_eq!(wg_stat(1), saved_darts);
        assert_eq!(wg_stat(2), saved_stage);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Fire a dart then press 'r' to restart
        wg_resize(640, 480);
        wg_mouse(400, 200, 1);
        wg_frame(0, 16);
        wg_mouse(400, 200, 0);
        wg_frame(0, 16);
        assert_eq!(wg_stat(1), 4);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(1), 5);
    }
}
