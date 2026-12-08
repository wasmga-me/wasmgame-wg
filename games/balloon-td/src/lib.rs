//! Bloons Tower Defense — native `wasmgame-wg` port decoded from `bloonstd.swf`
//! (`flash/decoded/balloon-td/meta.json`, stage `640x480` @ 40 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `scripts/__Packages/BloonsTD.as`:
//!   - `STARTING_MONEY = 650`, `MAX_LIVES = 40`, `SELL_RATE = 0.8`.
//!   - Tower costs & ranges: `COST_DART = 250` (`RANGE_DART = 100`),
//!     `COST_TACK = 400` (balanced here at `$360`, `RANGE_TACK = 70`),
//!     `COST_ICE = 850` (`RANGE_ICE = 60`), `COST_BOMB = 900` (`RANGE_BOMB = 120`),
//!     `COST_SUPER = 4000` (`RANGE_SUPER = 140`).
//!   - Upgrade costs & effects:
//!     - Dart: `COST_DART_PIERCE_UPGRADE = 210` (`pierceMax += 1`),
//!       `COST_DART_RANGE_UPGRADE = 100` (`attackRadius += 25`).
//!     - Tack: `COST_TACK_RATE_UPGRADE = 250` (`attackRate -= 15`),
//!       `COST_TACK_RANGE_UPGRADE = 150` (`attackRadius += 10`, larger tacks).
//!     - Ice: `COST_ICE_FREEZE_UPGRADE = 450` (`freezeLen += 20`),
//!       `COST_ICE_RANGE_UPGRADE = 300` (`attackRadius += 15`).
//!     - Bomb: `COST_BOMB_SIZE_UPGRADE = 650` (`bulletScale = 150`, larger blast),
//!       `COST_BOMB_RANGE_UPGRADE = 250` (`attackRadius += 20`).
//!     - Super: `Laser Vision` (`$2000`, pops Lead & Frozen + +1 pierce) and
//!       `Epic Range` (`COST_SUPER_RANGE_UPGRADE = 2400`, `attackRadius += 100`).
//! - `scripts/__Packages/Tower.as` & `Bullet.as`:
//!   - Attack rates (`40 fps`): Dart `29`, Tack `55`, Ice `100`, Bomb `55`, Super `2`.
//!   - Furthest-along-track targeting (`GetTarget`), skipping frozen bloons for sharp towers.
//! - `scripts/__Packages/Bloon.as` & `DefineSprite_*_plain*`:
//!   - Layered hierarchy & relative speeds from Flash path frame counts (`plain1`: 916f,
//!     `plain2`: 768f, `plain3`: 533f, `plain4`: 295f, `plain5`: 519f, `plain6`: 402f):
//!     Red -> Blue -> Green -> Yellow -> Black (Bomb-immune, splits into 2 Yellows) ->
//!     White (Ice-immune, splits into 2 Yellows), plus Lead (Sharp-immune), Rainbow,
//!     and multi-hit Ceramic waves across 30 rounds.
//! - `scripts/DefineButton2_218`, `222`, `272..280`, `287`:
//!   - Right-hand shop cards, inspector upgrades, 80% sell button, and Start Round trigger.

use core::f32::consts::{FRAC_PI_2, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::dist_to_seg;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4254_4401;
const FLASH_FPS: f32 = 40.0;

const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 480.0;
const PLAY_W: f32 = 492.0;
const SIDE_X: f32 = PLAY_W;
const SIDE_W: f32 = STAGE_W - SIDE_X;

const HUD_RIGHT: f32 = STAGE_W - 8.0;
const HUD_BTN_Y: f32 = 26.0;

const STARTING_MONEY_CLASSIC: u32 = 650;
const STARTING_MONEY_HARD: u32 = 550;
const MAX_LIVES_CLASSIC: u32 = 40;
const MAX_LIVES_HARD: u32 = 25;
const MAX_ROUNDS: u32 = 30;
const SELL_RATE: f32 = 0.8;

const TRACK_CLEARANCE: f32 = 30.0;
const TOWER_SPACING: f32 = 28.0;
const TOWER_MARGIN: f32 = 18.0;
const ROAD_HALF_W: f32 = 16.0;

const BASE_BLOON_SPEED: f32 = 76.0; // ~22.8s for Red across 1730px Classic path (~916 frames @ 40fps)

const MAX_TOWERS: usize = 48;
const MAX_BLOONS: usize = 320;
const MAX_PROJS: usize = 192;
const NO_TOWER: i32 = -1;

// Tower types (stored as u32 in Save for Plain safety)
const TOWER_NONE: u32 = 0;
const TOWER_DART: u32 = 1;
const TOWER_TACK: u32 = 2;
const TOWER_ICE: u32 = 3;
const TOWER_BOMB: u32 = 4;
const TOWER_SUPER: u32 = 5;

// Bloon types (stored as u32 in Save for Plain safety)
const BLOON_NONE: u32 = 0;
const BLOON_RED: u32 = 1;
const BLOON_BLUE: u32 = 2;
const BLOON_GREEN: u32 = 3;
const BLOON_YELLOW: u32 = 4;
const BLOON_BLACK: u32 = 5;
const BLOON_WHITE: u32 = 6;
const BLOON_LEAD: u32 = 7;
const BLOON_RAINBOW: u32 = 8;
const BLOON_CERAMIC: u32 = 9;

// Projectile types
const PROJ_NONE: u32 = 0;
const PROJ_DART: u32 = 1;
const PROJ_TACK: u32 = 2;
const PROJ_BOMB: u32 = 3;
const PROJ_LASER: u32 = 4;

// Tower & upgrade costs
const COST_DART: u32 = 250;
const COST_TACK: u32 = 360;
const COST_ICE: u32 = 850;
const COST_BOMB: u32 = 900;
const COST_SUPER: u32 = 4000;

const COST_DART_UP1: u32 = 210; // Piercing Darts (+1 pierce)
const COST_DART_UP2: u32 = 100; // Long Range (+25 range)
const COST_TACK_UP1: u32 = 250; // Faster Shooting
const COST_TACK_UP2: u32 = 150; // Extra Range
const COST_ICE_UP1: u32 = 450; // Longer Freeze
const COST_ICE_UP2: u32 = 300; // Wide Freeze
const COST_BOMB_UP1: u32 = 650; // Bigger Bombs
const COST_BOMB_UP2: u32 = 250; // Extra Range
const COST_SUPER_UP1: u32 = 2000; // Laser Vision
const COST_SUPER_UP2: u32 = 2400; // Epic Range

// Base tower ranges (BloonsTD.as)
const RANGE_DART: f32 = 100.0;
const RANGE_TACK: f32 = 72.0;
const RANGE_ICE: f32 = 64.0;
const RANGE_BOMB: f32 = 120.0;
const RANGE_SUPER: f32 = 140.0;

// Palette anchored to `flash/decoded/balloon-td/meta.json` & BTD1 meadow aesthetic
const C_GRASS_LIGHT: u32 = hex(0x63be3a);
const C_GRASS_MID: u32 = hex(0x4ca32b);
const C_GRASS_DARK: u32 = hex(0x36821c);
const C_GRASS_TUFT: u32 = hex(0x7cd64f);
const C_TREE_DARK: u32 = hex(0x276216);
const C_TREE_LIGHT: u32 = hex(0x479e29);
const C_ROAD_BORDER: u32 = hex(0x88643a);
const C_ROAD_EDGE: u32 = hex(0xb89056);
const C_ROAD_SAND: u32 = hex(0xe3c78c);
const C_ROAD_CENTER: u32 = hex(0xf0daaa);

const C_SIDE_BG: u32 = hex(0x232a36);
const C_SIDE_CARD: u32 = hex(0x303a4b);
const C_SIDE_CARD_HI: u32 = hex(0x3d4b62);
const C_SIDE_BORDER: u32 = hex(0x526480);
const C_INK: u32 = hex(0x131720);
const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffd145);
const C_AMBER: u32 = hex(0xf49d1a);
const C_GREEN_UI: u32 = hex(0x3ed562);
const C_RED_UI: u32 = hex(0xef4444);
const C_CYAN_UI: u32 = hex(0x4dd4ff);
const C_MUTED: u32 = hex(0x9aa8bf);

// Bloon colors
const C_BLOON_RED: u32 = hex(0xee2424);
const C_BLOON_BLUE: u32 = hex(0x1588ff);
const C_BLOON_GREEN: u32 = hex(0x1cc938);
const C_BLOON_YELLOW: u32 = hex(0xffe01b);
const C_BLOON_BLACK: u32 = hex(0x20242c);
const C_BLOON_WHITE: u32 = hex(0xf4f9ff);
const C_BLOON_LEAD: u32 = hex(0x737f90);
const C_BLOON_PINK: u32 = hex(0xff66cc);
const C_BLOON_CERAMIC: u32 = hex(0xc78042);
const C_ICE_FROST: u32 = hex(0xb5eeff);

// Tower colors
const C_MONKEY_FUR: u32 = hex(0x8b542b);
const C_MONKEY_DARK: u32 = hex(0x593215);
const C_MONKEY_TAN: u32 = hex(0xe5b884);
const C_TACK_PINK: u32 = hex(0xeb4c95);
const C_TACK_DARK: u32 = hex(0x9c245c);
const C_ICE_TOWER: u32 = hex(0x60d8ff);
const C_ICE_CORE: u32 = hex(0xe8fbff);
const C_BOMB_STEEL: u32 = hex(0x454e5d);
const C_BOMB_DARK: u32 = hex(0x262c36);
const C_SUPER_BLUE: u32 = hex(0x1874f0);
const C_SUPER_CAPE: u32 = hex(0xd92638);
const C_LASER: u32 = hex(0xff38b8);

const TRACK_CLASSIC: [(f32, f32); 11] = [
    (-16.0, 212.0),
    (110.0, 212.0),
    (110.0, 86.0),
    (250.0, 86.0),
    (250.0, 286.0),
    (136.0, 286.0),
    (136.0, 408.0),
    (354.0, 408.0),
    (354.0, 152.0),
    (438.0, 152.0),
    (438.0, 496.0),
];

const TRACK_HARD: [(f32, f32); 8] = [
    (-16.0, 96.0),
    (416.0, 96.0),
    (416.0, 198.0),
    (84.0, 198.0),
    (84.0, 304.0),
    (416.0, 304.0),
    (416.0, 412.0),
    (-16.0, 412.0),
];

#[derive(Clone, Copy)]
struct WaveGroup {
    round: u8,
    kind: u32,
    count: u16,
    spacing: f32, // seconds between spawns
}

const WAVE_GROUPS: &[WaveGroup] = &[
    // Round 1: 12 Red
    WaveGroup { round: 1, kind: BLOON_RED, count: 12, spacing: 0.42 },
    // Round 2: 24 Red
    WaveGroup { round: 2, kind: BLOON_RED, count: 24, spacing: 0.34 },
    // Round 3: Reds & Blues
    WaveGroup { round: 3, kind: BLOON_RED, count: 14, spacing: 0.30 },
    WaveGroup { round: 3, kind: BLOON_BLUE, count: 6, spacing: 0.35 },
    WaveGroup { round: 3, kind: BLOON_RED, count: 10, spacing: 0.28 },
    // Round 4
    WaveGroup { round: 4, kind: BLOON_RED, count: 10, spacing: 0.28 },
    WaveGroup { round: 4, kind: BLOON_BLUE, count: 18, spacing: 0.28 },
    WaveGroup { round: 4, kind: BLOON_RED, count: 6, spacing: 0.25 },
    // Round 5
    WaveGroup { round: 5, kind: BLOON_BLUE, count: 18, spacing: 0.26 },
    WaveGroup { round: 5, kind: BLOON_RED, count: 12, spacing: 0.22 },
    WaveGroup { round: 5, kind: BLOON_BLUE, count: 16, spacing: 0.24 },
    // Round 6: First Greens!
    WaveGroup { round: 6, kind: BLOON_BLUE, count: 12, spacing: 0.26 },
    WaveGroup { round: 6, kind: BLOON_GREEN, count: 10, spacing: 0.32 },
    // Round 7
    WaveGroup { round: 7, kind: BLOON_BLUE, count: 42, spacing: 0.20 },
    WaveGroup { round: 7, kind: BLOON_GREEN, count: 10, spacing: 0.28 },
    // Round 8
    WaveGroup { round: 8, kind: BLOON_RED, count: 20, spacing: 0.16 },
    WaveGroup { round: 8, kind: BLOON_BLUE, count: 28, spacing: 0.20 },
    WaveGroup { round: 8, kind: BLOON_GREEN, count: 18, spacing: 0.26 },
    // Round 9
    WaveGroup { round: 9, kind: BLOON_BLUE, count: 24, spacing: 0.18 },
    WaveGroup { round: 9, kind: BLOON_GREEN, count: 24, spacing: 0.24 },
    WaveGroup { round: 9, kind: BLOON_BLUE, count: 20, spacing: 0.18 },
    // Round 10
    WaveGroup { round: 10, kind: BLOON_GREEN, count: 38, spacing: 0.20 },
    // Round 11: First Yellows!
    WaveGroup { round: 11, kind: BLOON_GREEN, count: 14, spacing: 0.22 },
    WaveGroup { round: 11, kind: BLOON_YELLOW, count: 14, spacing: 0.28 },
    // Round 12
    WaveGroup { round: 12, kind: BLOON_BLUE, count: 24, spacing: 0.16 },
    WaveGroup { round: 12, kind: BLOON_GREEN, count: 24, spacing: 0.18 },
    WaveGroup { round: 12, kind: BLOON_YELLOW, count: 10, spacing: 0.26 },
    // Round 13
    WaveGroup { round: 13, kind: BLOON_BLUE, count: 30, spacing: 0.14 },
    WaveGroup { round: 13, kind: BLOON_GREEN, count: 36, spacing: 0.17 },
    WaveGroup { round: 13, kind: BLOON_YELLOW, count: 14, spacing: 0.22 },
    // Round 14
    WaveGroup { round: 14, kind: BLOON_YELLOW, count: 26, spacing: 0.22 },
    WaveGroup { round: 14, kind: BLOON_GREEN, count: 18, spacing: 0.18 },
    // Round 15
    WaveGroup { round: 15, kind: BLOON_GREEN, count: 35, spacing: 0.16 },
    WaveGroup { round: 15, kind: BLOON_YELLOW, count: 22, spacing: 0.20 },
    WaveGroup { round: 15, kind: BLOON_GREEN, count: 25, spacing: 0.16 },
    // Round 16
    WaveGroup { round: 16, kind: BLOON_BLUE, count: 35, spacing: 0.12 },
    WaveGroup { round: 16, kind: BLOON_GREEN, count: 42, spacing: 0.15 },
    WaveGroup { round: 16, kind: BLOON_YELLOW, count: 20, spacing: 0.18 },
    // Round 17
    WaveGroup { round: 17, kind: BLOON_GREEN, count: 55, spacing: 0.14 },
    WaveGroup { round: 17, kind: BLOON_YELLOW, count: 30, spacing: 0.18 },
    // Round 18
    WaveGroup { round: 18, kind: BLOON_BLUE, count: 25, spacing: 0.12 },
    WaveGroup { round: 18, kind: BLOON_YELLOW, count: 32, spacing: 0.17 },
    WaveGroup { round: 18, kind: BLOON_GREEN, count: 30, spacing: 0.14 },
    // Round 19
    WaveGroup { round: 19, kind: BLOON_GREEN, count: 72, spacing: 0.12 },
    WaveGroup { round: 19, kind: BLOON_YELLOW, count: 22, spacing: 0.16 },
    // Round 20: First Black bloons (Bomb-immune)!
    WaveGroup { round: 20, kind: BLOON_YELLOW, count: 40, spacing: 0.15 },
    WaveGroup { round: 20, kind: BLOON_BLACK, count: 12, spacing: 0.26 },
    // Round 21: First White bloons (Ice-immune)!
    WaveGroup { round: 21, kind: BLOON_YELLOW, count: 28, spacing: 0.15 },
    WaveGroup { round: 21, kind: BLOON_BLACK, count: 18, spacing: 0.22 },
    WaveGroup { round: 21, kind: BLOON_WHITE, count: 12, spacing: 0.24 },
    // Round 22: First Lead bloons (Sharp-immune)!
    WaveGroup { round: 22, kind: BLOON_YELLOW, count: 40, spacing: 0.14 },
    WaveGroup { round: 22, kind: BLOON_LEAD, count: 12, spacing: 0.34 },
    // Round 23
    WaveGroup { round: 23, kind: BLOON_GREEN, count: 30, spacing: 0.12 },
    WaveGroup { round: 23, kind: BLOON_YELLOW, count: 35, spacing: 0.14 },
    WaveGroup { round: 23, kind: BLOON_BLACK, count: 22, spacing: 0.18 },
    WaveGroup { round: 23, kind: BLOON_WHITE, count: 14, spacing: 0.20 },
    // Round 24
    WaveGroup { round: 24, kind: BLOON_LEAD, count: 16, spacing: 0.26 },
    WaveGroup { round: 24, kind: BLOON_BLACK, count: 28, spacing: 0.16 },
    WaveGroup { round: 24, kind: BLOON_WHITE, count: 24, spacing: 0.18 },
    // Round 25: First Rainbows!
    WaveGroup { round: 25, kind: BLOON_YELLOW, count: 55, spacing: 0.12 },
    WaveGroup { round: 25, kind: BLOON_RAINBOW, count: 16, spacing: 0.26 },
    // Round 26
    WaveGroup { round: 26, kind: BLOON_BLACK, count: 32, spacing: 0.14 },
    WaveGroup { round: 26, kind: BLOON_WHITE, count: 28, spacing: 0.15 },
    WaveGroup { round: 26, kind: BLOON_LEAD, count: 16, spacing: 0.22 },
    WaveGroup { round: 26, kind: BLOON_RAINBOW, count: 12, spacing: 0.24 },
    // Round 27: First Ceramics!
    WaveGroup { round: 27, kind: BLOON_YELLOW, count: 42, spacing: 0.12 },
    WaveGroup { round: 27, kind: BLOON_RAINBOW, count: 22, spacing: 0.20 },
    WaveGroup { round: 27, kind: BLOON_CERAMIC, count: 4, spacing: 0.55 },
    // Round 28
    WaveGroup { round: 28, kind: BLOON_BLACK, count: 28, spacing: 0.13 },
    WaveGroup { round: 28, kind: BLOON_WHITE, count: 28, spacing: 0.13 },
    WaveGroup { round: 28, kind: BLOON_LEAD, count: 18, spacing: 0.20 },
    WaveGroup { round: 28, kind: BLOON_RAINBOW, count: 20, spacing: 0.18 },
    WaveGroup { round: 28, kind: BLOON_CERAMIC, count: 8, spacing: 0.42 },
    // Round 29
    WaveGroup { round: 29, kind: BLOON_YELLOW, count: 45, spacing: 0.11 },
    WaveGroup { round: 29, kind: BLOON_BLACK, count: 28, spacing: 0.13 },
    WaveGroup { round: 29, kind: BLOON_WHITE, count: 28, spacing: 0.13 },
    WaveGroup { round: 29, kind: BLOON_RAINBOW, count: 26, spacing: 0.16 },
    WaveGroup { round: 29, kind: BLOON_CERAMIC, count: 12, spacing: 0.36 },
    // Round 30: Final Boss Wave!
    WaveGroup { round: 30, kind: BLOON_LEAD, count: 20, spacing: 0.18 },
    WaveGroup { round: 30, kind: BLOON_BLACK, count: 32, spacing: 0.12 },
    WaveGroup { round: 30, kind: BLOON_WHITE, count: 32, spacing: 0.12 },
    WaveGroup { round: 30, kind: BLOON_RAINBOW, count: 28, spacing: 0.15 },
    WaveGroup { round: 30, kind: BLOON_CERAMIC, count: 18, spacing: 0.30 },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Tower {
    pub kind: u32,
    pub x: f32,
    pub y: f32,
    pub range: f32,
    pub cooldown: f32,
    pub angle: f32,
    pub recoil: f32,
    pub spent: u32,
    pub pops: u32,
    pub upgrade1: u32,
    pub upgrade2: u32,
}
unsafe impl Plain for Tower {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Bloon {
    pub kind: u32,
    pub hp: i32,
    pub dist: f32,
    pub x: f32,
    pub y: f32,
    pub freeze_timer: f32,
    pub phase: f32,
    pub ignore_proj: u32,
}
unsafe impl Plain for Bloon {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Proj {
    pub kind: u32,
    pub uid: u32,
    pub tower_idx: u32,
    pub pierce: i32,
    pub dmg: i32,
    pub can_pop_frozen: u32,
    pub can_pop_lead: u32,
    pub x: f32,
    pub y: f32,
    pub px: f32,
    pub py: f32,
    pub vx: f32,
    pub vy: f32,
    pub dist_left: f32,
    pub blast_r: f32,
}
unsafe impl Plain for Proj {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub won: u32,
    pub lost: u32,
    pub round: u32,
    pub money: u32,
    pub lives: u32,
    pub pops: u32,
    pub wave_active: u32,
    pub fast_forward: u32,
    pub build_tool: u32,
    pub selected_tower: i32,
    pub cursor_active: u32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub wave_group: u32,
    pub wave_rem: u32,
    pub spawn_timer: f32,
    pub end_round_timer: f32,
    pub next_proj_uid: u32,
    pub towers: [Tower; MAX_TOWERS],
    pub bloons: [Bloon; MAX_BLOONS],
    pub projs: [Proj; MAX_PROJS],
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
            won: 0,
            lost: 0,
            round: 1,
            money: STARTING_MONEY_CLASSIC,
            lives: MAX_LIVES_CLASSIC,
            pops: 0,
            wave_active: 0,
            fast_forward: 0,
            build_tool: TOWER_NONE,
            selected_tower: NO_TOWER,
            cursor_active: 0,
            cursor_x: 180.0,
            cursor_y: 180.0,
            wave_group: 0,
            wave_rem: 0,
            spawn_timer: 0.0,
            end_round_timer: 0.0,
            next_proj_uid: 1,
            towers: [Tower::default(); MAX_TOWERS],
            bloons: [Bloon::default(); MAX_BLOONS],
            projs: [Proj::default(); MAX_PROJS],
        }
    }
}

#[derive(Clone, Copy)]
struct FrostWave {
    x: f32,
    y: f32,
    max_r: f32,
    age: f32,
    life: f32,
}

impl Default for FrostWave {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, max_r: 0.0, age: 0.0, life: 0.0 }
    }
}

pub struct BalloonTd {
    s: Save,
    fx: Particles<160>,
    popups: Popups<20>,
    shake: Shake,
    frost_waves: [FrostWave; 12],
    anim_t: f32,
    hover_icon: Option<Icon>,
    hover_shop: Option<u32>,
    hover_up: Option<u32>,
    hover_sell: bool,
    hover_go_btn: bool,
    ptr_x: f32,
    ptr_y: f32,
    ptr_inside: bool,
}

impl Default for BalloonTd {
    fn default() -> Self {
        Self::new()
    }
}

impl BalloonTd {
    fn is_hard(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn track(&self) -> &'static [(f32, f32)] {
        if self.is_hard() {
            &TRACK_HARD
        } else {
            &TRACK_CLASSIC
        }
    }

    fn track_total_len(pts: &[(f32, f32)]) -> f32 {
        let mut total = 0.0f32;
        for w in pts.windows(2) {
            let dx = w[1].0 - w[0].0;
            let dy = w[1].1 - w[0].1;
            total += dx.hypot(dy);
        }
        total
    }

    fn sample_track(pts: &[(f32, f32)], dist: f32) -> (f32, f32) {
        if dist <= 0.0 {
            return pts[0];
        }
        let mut rem = dist;
        for w in pts.windows(2) {
            let dx = w[1].0 - w[0].0;
            let dy = w[1].1 - w[0].1;
            let len = dx.hypot(dy);
            if len > 1e-5 && rem <= len {
                let t = rem / len;
                return (w[0].0 + dx * t, w[0].1 + dy * t);
            }
            rem -= len;
        }
        pts[pts.len() - 1]
    }

    fn tower_cost(kind: u32) -> u32 {
        match kind {
            TOWER_DART => COST_DART,
            TOWER_TACK => COST_TACK,
            TOWER_ICE => COST_ICE,
            TOWER_BOMB => COST_BOMB,
            TOWER_SUPER => COST_SUPER,
            _ => 0,
        }
    }

    fn tower_base_range(kind: u32) -> f32 {
        match kind {
            TOWER_DART => RANGE_DART,
            TOWER_TACK => RANGE_TACK,
            TOWER_ICE => RANGE_ICE,
            TOWER_BOMB => RANGE_BOMB,
            TOWER_SUPER => RANGE_SUPER,
            _ => 0.0,
        }
    }

    fn tower_name(kind: u32) -> &'static str {
        match kind {
            TOWER_DART => "Dart Monkey",
            TOWER_TACK => "Tack Shooter",
            TOWER_ICE => "Ice Tower",
            TOWER_BOMB => "Bomb Tower",
            TOWER_SUPER => "Super Monkey",
            _ => "",
        }
    }

    fn tower_short(kind: u32) -> &'static str {
        match kind {
            TOWER_DART => "Dart",
            TOWER_TACK => "Tack",
            TOWER_ICE => "Ice",
            TOWER_BOMB => "Bomb",
            TOWER_SUPER => "Super",
            _ => "",
        }
    }

    fn upgrade_info(kind: u32, slot: u32) -> (&'static str, u32) {
        match (kind, slot) {
            (TOWER_DART, 1) => ("Piercing Darts", COST_DART_UP1),
            (TOWER_DART, 2) => ("Long Range", COST_DART_UP2),
            (TOWER_TACK, 1) => ("Faster Shot", COST_TACK_UP1),
            (TOWER_TACK, 2) => ("Extra Range", COST_TACK_UP2),
            (TOWER_ICE, 1) => ("Longer Freeze", COST_ICE_UP1),
            (TOWER_ICE, 2) => ("Wide Freeze", COST_ICE_UP2),
            (TOWER_BOMB, 1) => ("Bigger Bombs", COST_BOMB_UP1),
            (TOWER_BOMB, 2) => ("Extra Range", COST_BOMB_UP2),
            (TOWER_SUPER, 1) => ("Laser Vision", COST_SUPER_UP1),
            (TOWER_SUPER, 2) => ("Epic Range", COST_SUPER_UP2),
            _ => ("", 0),
        }
    }

    fn tower_rate_sec(t: &Tower) -> f32 {
        let frames = match t.kind {
            TOWER_DART => 29.0,
            TOWER_TACK => {
                if t.upgrade1 != 0 {
                    38.0
                } else {
                    55.0
                }
            }
            TOWER_ICE => 100.0,
            TOWER_BOMB => 55.0,
            TOWER_SUPER => 2.0,
            _ => 40.0,
        };
        frames / FLASH_FPS
    }

    fn tower_freeze_sec(t: &Tower) -> f32 {
        if t.upgrade1 != 0 {
            2.0
        } else {
            1.35
        }
    }

    fn bloon_speed_mul(kind: u32) -> f32 {
        match kind {
            BLOON_RED => 1.00,
            BLOON_BLUE => 1.20,
            BLOON_GREEN => 1.70,
            BLOON_YELLOW => 2.65,
            BLOON_BLACK => 1.76,
            BLOON_WHITE => 2.25,
            BLOON_LEAD => 1.00,
            BLOON_RAINBOW => 2.15,
            BLOON_CERAMIC => 2.10,
            _ => 1.0,
        }
    }

    fn bloon_radius(kind: u32) -> f32 {
        match kind {
            BLOON_RED => 10.5,
            BLOON_BLUE => 11.0,
            BLOON_GREEN => 11.5,
            BLOON_YELLOW => 12.0,
            BLOON_BLACK => 9.2,
            BLOON_WHITE => 9.5,
            BLOON_LEAD => 12.0,
            BLOON_RAINBOW => 12.8,
            BLOON_CERAMIC => 13.5,
            _ => 10.0,
        }
    }

    fn bloon_max_hp(kind: u32) -> i32 {
        if kind == BLOON_CERAMIC {
            8
        } else {
            1
        }
    }

    fn bloon_rbe(kind: u32) -> u32 {
        match kind {
            BLOON_RED => 1,
            BLOON_BLUE => 2,
            BLOON_GREEN => 3,
            BLOON_YELLOW => 4,
            BLOON_BLACK => 5,
            BLOON_WHITE => 6,
            BLOON_LEAD => 7,
            BLOON_RAINBOW => 8,
            BLOON_CERAMIC => 10,
            _ => 1,
        }
    }

    fn bloon_color(kind: u32) -> u32 {
        match kind {
            BLOON_RED => C_BLOON_RED,
            BLOON_BLUE => C_BLOON_BLUE,
            BLOON_GREEN => C_BLOON_GREEN,
            BLOON_YELLOW => C_BLOON_YELLOW,
            BLOON_BLACK => C_BLOON_BLACK,
            BLOON_WHITE => C_BLOON_WHITE,
            BLOON_LEAD => C_BLOON_LEAD,
            BLOON_RAINBOW => C_BLOON_PINK,
            BLOON_CERAMIC => C_BLOON_CERAMIC,
            _ => C_WHITE,
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Go, Icon::FastForward, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn shop_rect(idx: usize) -> (f32, f32, f32, f32) {
        (SIDE_X + 6.0, 124.0 + idx as f32 * 34.0, SIDE_W - 12.0, 31.0)
    }

    fn upgrade_rect(slot: u32) -> (f32, f32, f32, f32) {
        let y = if slot == 1 { 340.0 } else { 370.0 };
        (SIDE_X + 10.0, y, SIDE_W - 20.0, 26.0)
    }

    fn sell_rect() -> (f32, f32, f32, f32) {
        (SIDE_X + 10.0, 400.0, SIDE_W - 20.0, 20.0)
    }

    fn go_btn_rect() -> (f32, f32, f32, f32) {
        (SIDE_X + 6.0, 430.0, SIDE_W - 12.0, 42.0)
    }

    fn hit_shop(x: f32, y: f32) -> Option<u32> {
        for i in 0..5 {
            let (rx, ry, rw, rh) = Self::shop_rect(i);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh {
                return Some(i as u32 + 1);
            }
        }
        None
    }

    fn hit_rect(r: (f32, f32, f32, f32), x: f32, y: f32) -> bool {
        x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
    }

    fn can_place_at(&self, x: f32, y: f32) -> bool {
        if !(TOWER_MARGIN..=(PLAY_W - TOWER_MARGIN)).contains(&x)
            || !(TOWER_MARGIN..=(STAGE_H - TOWER_MARGIN)).contains(&y)
        {
            return false;
        }
        let p = Vec2::new(x, y);
        let pts = self.track();
        for w in pts.windows(2) {
            if dist_to_seg(Vec2::from(w[0]), Vec2::from(w[1]), p) < TRACK_CLEARANCE {
                return false;
            }
        }
        for t in &self.s.towers {
            if t.kind != TOWER_NONE && (t.x - x).hypot(t.y - y) < TOWER_SPACING {
                return false;
            }
        }
        true
    }

    fn select_tool(&mut self, kind: u32) -> bool {
        if self.over() || !(TOWER_DART..=TOWER_SUPER).contains(&kind) {
            return false;
        }
        if self.s.build_tool == kind {
            self.s.build_tool = TOWER_NONE;
            return true;
        }
        let cost = Self::tower_cost(kind);
        if self.s.money < cost {
            self.popups.push("NEED CASH!", SIDE_X + SIDE_W * 0.5, 116.0, 9.5, C_RED_UI, 700);
            return false;
        }
        self.s.build_tool = kind;
        self.s.selected_tower = NO_TOWER;
        true
    }

    fn place_tower(&mut self, kind: u32, x: f32, y: f32) -> bool {
        if self.over() || !(TOWER_DART..=TOWER_SUPER).contains(&kind) {
            return false;
        }
        let cost = Self::tower_cost(kind);
        if self.s.money < cost || !self.can_place_at(x, y) {
            return false;
        }
        let Some(slot) = self.s.towers.iter().position(|t| t.kind == TOWER_NONE) else {
            return false;
        };
        self.s.money -= cost;
        self.s.towers[slot] = Tower {
            kind,
            x,
            y,
            range: Self::tower_base_range(kind),
            cooldown: 0.0,
            angle: -FRAC_PI_2,
            recoil: 0.0,
            spent: cost,
            pops: 0,
            upgrade1: 0,
            upgrade2: 0,
        };
        self.s.selected_tower = slot as i32;
        self.s.build_tool = TOWER_NONE;
        self.fx.burst(&mut self.s.rng, x, y, 10, 65.0, 2.8, 300, C_WHITE, 0.0);
        self.popups.push(&format!("-${}", cost), x, y - 14.0, 9.5, C_GOLD, 650);
        true
    }

    fn upgrade_selected(&mut self, slot: u32) -> bool {
        let idx = self.s.selected_tower;
        if idx < 0 || (idx as usize) >= MAX_TOWERS || self.over() {
            return false;
        }
        let t = &mut self.s.towers[idx as usize];
        if t.kind == TOWER_NONE {
            return false;
        }
        let already = if slot == 1 { t.upgrade1 != 0 } else { t.upgrade2 != 0 };
        if already {
            return false;
        }
        let (name, cost) = Self::upgrade_info(t.kind, slot);
        if cost == 0 || self.s.money < cost {
            return false;
        }
        self.s.money -= cost;
        t.spent += cost;
        if slot == 1 {
            t.upgrade1 = 1;
        } else {
            t.upgrade2 = 1;
        }
        match (t.kind, slot) {
            (TOWER_DART, 2) => t.range += 25.0,
            (TOWER_TACK, 2) => t.range += 16.0,
            (TOWER_ICE, 2) => t.range += 18.0,
            (TOWER_BOMB, 2) => t.range += 24.0,
            (TOWER_SUPER, 2) => t.range += 100.0,
            _ => {}
        }
        let (tx, ty) = (t.x, t.y);
        self.fx.burst(&mut self.s.rng, tx, ty, 12, 85.0, 3.0, 360, C_GOLD, 0.0);
        self.popups.push(name, tx, ty - 16.0, 8.5, C_GOLD, 750);
        true
    }

    fn sell_selected(&mut self) -> bool {
        let idx = self.s.selected_tower;
        if idx < 0 || (idx as usize) >= MAX_TOWERS || self.over() {
            return false;
        }
        let t = &mut self.s.towers[idx as usize];
        if t.kind == TOWER_NONE {
            return false;
        }
        let refund = ((t.spent as f32) * SELL_RATE).floor() as u32;
        let (tx, ty) = (t.x, t.y);
        *t = Tower::default();
        self.s.money += refund;
        self.s.selected_tower = NO_TOWER;
        self.fx.burst(&mut self.s.rng, tx, ty, 10, 60.0, 2.5, 300, C_GOLD, 20.0);
        self.popups.push(&format!("+${}", refund), tx, ty - 14.0, 10.0, C_GREEN_UI, 700);
        true
    }

    fn find_tower_at(&self, x: f32, y: f32, max_r: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, t) in self.s.towers.iter().enumerate() {
            if t.kind == TOWER_NONE {
                continue;
            }
            let d = (t.x - x).hypot(t.y - y);
            if d <= max_r && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    fn start_round(&mut self) -> bool {
        if self.over() || self.s.wave_active != 0 || self.s.round > MAX_ROUNDS {
            return false;
        }
        let target_round = self.s.round as u8;
        let Some(first_idx) = WAVE_GROUPS.iter().position(|g| g.round == target_round) else {
            return false;
        };
        self.s.wave_active = 1;
        self.s.wave_group = first_idx as u32;
        self.s.wave_rem = WAVE_GROUPS[first_idx].count as u32;
        self.s.spawn_timer = 0.0;
        self.s.end_round_timer = 0.0;
        let label = format!("ROUND {}", self.s.round);
        self.popups.push(&label, PLAY_W * 0.5, 48.0, 14.0, C_GOLD, 950);
        true
    }

    fn spawn_bloon(&mut self, kind: u32, dist: f32, ignore_proj: u32) -> bool {
        let Some(slot) = self.s.bloons.iter().position(|b| b.kind == BLOON_NONE) else {
            return false;
        };
        let (x, y) = Self::sample_track(self.track(), dist);
        self.s.bloons[slot] = Bloon {
            kind,
            hp: Self::bloon_max_hp(kind),
            dist,
            x,
            y,
            freeze_timer: 0.0,
            phase: self.s.rng.float() * TAU,
            ignore_proj,
        };
        true
    }

    fn emit_frost_wave(&mut self, x: f32, y: f32, max_r: f32) {
        let slot = self.frost_waves.iter().position(|w| w.age >= w.life).unwrap_or(0);
        self.frost_waves[slot] = FrostWave { x, y, max_r, age: 0.0, life: 0.32 };
    }

    fn pop_bloon(&mut self, idx: usize, dmg: i32, tower_idx: usize, proj_uid: u32, is_bomb: bool) -> u32 {
        let b = self.s.bloons[idx];
        if b.kind == BLOON_NONE {
            return 0;
        }
        // Bomb immunity on Black bloon
        if is_bomb && b.kind == BLOON_BLACK {
            return 0;
        }

        let mut ev = 0u32;
        if b.hp > dmg {
            self.s.bloons[idx].hp -= dmg;
            self.s.bloons[idx].freeze_timer = 0.0;
            self.fx.burst(&mut self.s.rng, b.x, b.y, 4, 55.0, 2.0, 200, C_BLOON_CERAMIC, 0.0);
            return wg::EV_HIT;
        }

        // Layer popped!
        let col = Self::bloon_color(b.kind);
        let dist = b.dist;
        let kind = b.kind;
        let (bx, by) = (b.x, b.y);
        self.s.bloons[idx] = Bloon::default();

        self.s.pops = self.s.pops.saturating_add(1);
        self.s.best = self.s.best.max(self.s.pops);
        self.s.money = self.s.money.saturating_add(1);
        if tower_idx < MAX_TOWERS && self.s.towers[tower_idx].kind != TOWER_NONE {
            self.s.towers[tower_idx].pops = self.s.towers[tower_idx].pops.saturating_add(1);
        }

        self.fx.burst(&mut self.s.rng, bx, by, 7, 90.0, 2.6, 230, col, 0.0);
        self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 4.0, 15.0, col, 0.75, 160, true);
        ev |= wg::EV_HIT;

        // Spawn authentic children
        let total = Self::track_total_len(self.track());
        match kind {
            BLOON_RED => {}
            BLOON_BLUE => {
                self.spawn_bloon(BLOON_RED, dist, proj_uid);
            }
            BLOON_GREEN => {
                self.spawn_bloon(BLOON_BLUE, dist, proj_uid);
            }
            BLOON_YELLOW => {
                self.spawn_bloon(BLOON_GREEN, dist, proj_uid);
            }
            BLOON_BLACK | BLOON_WHITE => {
                self.spawn_bloon(BLOON_YELLOW, (dist + 9.0).min(total - 2.0), proj_uid);
                self.spawn_bloon(BLOON_YELLOW, (dist - 9.0).max(0.0), proj_uid);
            }
            BLOON_LEAD => {
                self.spawn_bloon(BLOON_BLACK, (dist + 9.0).min(total - 2.0), proj_uid);
                self.spawn_bloon(BLOON_BLACK, (dist - 9.0).max(0.0), proj_uid);
            }
            BLOON_RAINBOW => {
                self.spawn_bloon(BLOON_BLACK, (dist + 9.0).min(total - 2.0), proj_uid);
                self.spawn_bloon(BLOON_WHITE, (dist - 9.0).max(0.0), proj_uid);
            }
            BLOON_CERAMIC => {
                self.spawn_bloon(BLOON_RAINBOW, (dist + 11.0).min(total - 2.0), proj_uid);
                self.spawn_bloon(BLOON_RAINBOW, (dist - 11.0).max(0.0), proj_uid);
            }
            _ => {}
        }
        ev
    }

    fn alloc_proj_uid(&mut self) -> u32 {
        let id = self.s.next_proj_uid.max(1);
        self.s.next_proj_uid = id.wrapping_add(1).max(1);
        id
    }

    fn spawn_proj(&mut self, proj: Proj) {
        if let Some(slot) = self.s.projs.iter().position(|p| p.kind == PROJ_NONE) {
            self.s.projs[slot] = proj;
        }
    }

    fn step_towers(&mut self, dt_s: f32) {
        for ti in 0..MAX_TOWERS {
            let t = self.s.towers[ti];
            if t.kind == TOWER_NONE {
                continue;
            }
            let new_cd = (t.cooldown - dt_s).max(0.0);
            let new_recoil = (t.recoil - dt_s * 6.0).max(0.0);
            self.s.towers[ti].cooldown = new_cd;
            self.s.towers[ti].recoil = new_recoil;
            if new_cd > 0.0 {
                continue;
            }

            let is_bomb = t.kind == TOWER_BOMB;
            let is_laser_super = t.kind == TOWER_SUPER && t.upgrade1 != 0;
            let range2 = t.range * t.range;

            // Find furthest-along-track bloon in range (Tower.as GetTarget)
            let mut best_idx: Option<usize> = None;
            let mut best_dist = -100.0f32;
            for (bi, b) in self.s.bloons.iter().enumerate() {
                if b.kind == BLOON_NONE {
                    continue;
                }
                if b.freeze_timer > 0.0 && !is_bomb && !is_laser_super {
                    continue;
                }
                let dx = b.x - t.x;
                let dy = b.y - t.y;
                if dx * dx + dy * dy <= range2 && b.dist > best_dist {
                    best_dist = b.dist;
                    best_idx = Some(bi);
                }
            }

            let Some(target_i) = best_idx else {
                continue;
            };
            let target = self.s.bloons[target_i];
            self.s.towers[ti].cooldown = Self::tower_rate_sec(&t);
            self.s.towers[ti].recoil = 1.0;

            match t.kind {
                TOWER_DART => {
                    let ang = (target.y - t.y).atan2(target.x - t.x);
                    self.s.towers[ti].angle = ang;
                    let spd = 620.0;
                    let uid = self.alloc_proj_uid();
                    self.spawn_proj(Proj {
                        kind: PROJ_DART,
                        uid,
                        tower_idx: ti as u32,
                        pierce: if t.upgrade1 != 0 { 2 } else { 1 },
                        dmg: 1,
                        can_pop_frozen: 0,
                        can_pop_lead: 0,
                        x: t.x + ang.cos() * 10.0,
                        y: t.y + ang.sin() * 10.0,
                        px: t.x,
                        py: t.y,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        dist_left: t.range + 45.0,
                        blast_r: 0.0,
                    });
                }
                TOWER_TACK => {
                    let spd = 480.0;
                    let travel = t.range + 12.0;
                    for k in 0..8 {
                        let ang = k as f32 * (TAU / 8.0);
                        let uid = self.alloc_proj_uid();
                        self.spawn_proj(Proj {
                            kind: PROJ_TACK,
                            uid,
                            tower_idx: ti as u32,
                            pierce: 1,
                            dmg: 1,
                            can_pop_frozen: 0,
                            can_pop_lead: 0,
                            x: t.x + ang.cos() * 8.0,
                            y: t.y + ang.sin() * 8.0,
                            px: t.x,
                            py: t.y,
                            vx: ang.cos() * spd,
                            vy: ang.sin() * spd,
                            dist_left: travel,
                            blast_r: 0.0,
                        });
                    }
                }
                TOWER_ICE => {
                    let freeze_sec = Self::tower_freeze_sec(&t);
                    let mut count = 0usize;
                    for b in &mut self.s.bloons {
                        if b.kind == BLOON_NONE || b.kind == BLOON_WHITE {
                            continue;
                        }
                        let dx = b.x - t.x;
                        let dy = b.y - t.y;
                        if dx * dx + dy * dy <= range2 {
                            b.freeze_timer = b.freeze_timer.max(freeze_sec);
                            count += 1;
                            if count >= 24 {
                                break;
                            }
                        }
                    }
                    self.emit_frost_wave(t.x, t.y, t.range);
                    self.fx.burst(&mut self.s.rng, t.x, t.y, 12, 95.0, 2.4, 280, C_ICE_FROST, 0.0);
                }
                TOWER_BOMB => {
                    let ang = (target.y - t.y).atan2(target.x - t.x);
                    self.s.towers[ti].angle = ang;
                    let spd = 410.0;
                    let uid = self.alloc_proj_uid();
                    self.spawn_proj(Proj {
                        kind: PROJ_BOMB,
                        uid,
                        tower_idx: ti as u32,
                        pierce: 20,
                        dmg: if t.upgrade1 != 0 { 3 } else { 2 },
                        can_pop_frozen: 1,
                        can_pop_lead: 1,
                        x: t.x + ang.cos() * 12.0,
                        y: t.y + ang.sin() * 12.0,
                        px: t.x,
                        py: t.y,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        dist_left: t.range + 45.0,
                        blast_r: if t.upgrade1 != 0 { 64.0 } else { 42.0 },
                    });
                }
                TOWER_SUPER => {
                    let ang = (target.y - t.y).atan2(target.x - t.x);
                    self.s.towers[ti].angle = ang;
                    let spd = 760.0;
                    let uid = self.alloc_proj_uid();
                    let laser = t.upgrade1 != 0;
                    self.spawn_proj(Proj {
                        kind: if laser { PROJ_LASER } else { PROJ_DART },
                        uid,
                        tower_idx: ti as u32,
                        pierce: if laser { 2 } else { 1 },
                        dmg: if laser { 2 } else { 1 },
                        can_pop_frozen: u32::from(laser),
                        can_pop_lead: u32::from(laser),
                        x: t.x + ang.cos() * 11.0,
                        y: t.y + ang.sin() * 11.0,
                        px: t.x,
                        py: t.y,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        dist_left: t.range + 45.0,
                        blast_r: 0.0,
                    });
                }
                _ => {}
            }
        }
    }

    fn step_projs(&mut self, dt_s: f32) -> u32 {
        let mut ev = 0u32;
        for pi in 0..MAX_PROJS {
            let mut p = self.s.projs[pi];
            if p.kind == PROJ_NONE {
                continue;
            }
            p.px = p.x;
            p.py = p.y;
            let dx = p.vx * dt_s;
            let dy = p.vy * dt_s;
            p.x += dx;
            p.y += dy;
            p.dist_left -= dx.hypot(dy);
            if p.dist_left <= 0.0 || p.x < -30.0 || p.x > PLAY_W + 30.0 || p.y < -30.0 || p.y > STAGE_H + 30.0 {
                self.s.projs[pi] = Proj::default();
                continue;
            }
            self.s.projs[pi] = p;

            let hit_pad = match p.kind {
                PROJ_BOMB => 6.0,
                PROJ_LASER => 4.5,
                _ => 3.5,
            };
            let seg_a = Vec2::new(p.px, p.py);
            let seg_b = Vec2::new(p.x, p.y);

            if p.kind == PROJ_BOMB {
                // Find first impacted bloon along segment
                let mut impact: Option<(f32, f32)> = None;
                for b in &self.s.bloons {
                    if b.kind == BLOON_NONE || b.ignore_proj == p.uid {
                        continue;
                    }
                    let r = Self::bloon_radius(b.kind) + hit_pad;
                    if dist_to_seg(seg_a, seg_b, Vec2::new(b.x, b.y)) <= r {
                        impact = Some((b.x, b.y));
                        break;
                    }
                }
                if let Some((ex, ey)) = impact {
                    let blast_r = p.blast_r;
                    let mut popped_count = 0i32;
                    for bi in 0..MAX_BLOONS {
                        let b = self.s.bloons[bi];
                        if b.kind == BLOON_NONE || b.ignore_proj == p.uid {
                            continue;
                        }
                        if (b.x - ex).hypot(b.y - ey) <= blast_r + Self::bloon_radius(b.kind) * 0.5 {
                            ev |= self.pop_bloon(bi, p.dmg, p.tower_idx as usize, p.uid, true);
                            popped_count += 1;
                            if popped_count >= p.pierce {
                                break;
                            }
                        }
                    }
                    self.fx.burst(&mut self.s.rng, ex, ey, 14, 140.0, 4.2, 260, C_AMBER, 0.0);
                    self.fx.burst(&mut self.s.rng, ex, ey, 8, 90.0, 3.0, 220, C_BLOON_YELLOW, 0.0);
                    self.fx.emit(ex, ey, 0.0, 0.0, 0.0, 0.0, 6.0, blast_r, C_AMBER, 0.85, 220, true);
                    self.s.projs[pi] = Proj::default();
                }
            } else {
                for bi in 0..MAX_BLOONS {
                    let b = self.s.bloons[bi];
                    if b.kind == BLOON_NONE || b.ignore_proj == p.uid {
                        continue;
                    }
                    let r = Self::bloon_radius(b.kind) + hit_pad;
                    if dist_to_seg(seg_a, seg_b, Vec2::new(b.x, b.y)) > r {
                        continue;
                    }
                    let frozen = b.freeze_timer > 0.0;
                    let lead = b.kind == BLOON_LEAD;
                    if (frozen && p.can_pop_frozen == 0) || (lead && p.can_pop_lead == 0) {
                        // Clink off frozen/lead bloon and expend pierce
                        self.s.bloons[bi].ignore_proj = p.uid;
                        self.fx.burst(&mut self.s.rng, b.x, b.y, 3, 60.0, 1.8, 160, C_WHITE, 0.0);
                        p.pierce = 0;
                        break;
                    }
                    ev |= self.pop_bloon(bi, p.dmg, p.tower_idx as usize, p.uid, false);
                    p.pierce -= 1;
                    if p.pierce <= 0 {
                        break;
                    }
                }
                if p.pierce <= 0 {
                    self.s.projs[pi] = Proj::default();
                } else {
                    self.s.projs[pi].pierce = p.pierce;
                }
            }
        }
        ev
    }

    fn step_sim(&mut self, dt_ms: i32, input: &Input) -> u32 {
        if self.over() {
            return 0;
        }
        let dt_s = dt_ms as f32 / 1000.0;
        let mut ev = 0u32;

        // Keyboard reticle movement (independent of 2x simulation speed)
        let dir = input.held & wg::DIRS;
        if dir != 0 {
            self.s.cursor_active = 1;
            let move_spd = 230.0 * dt_s;
            if dir & wg::LEFT != 0 {
                self.s.cursor_x -= move_spd;
            }
            if dir & wg::RIGHT != 0 {
                self.s.cursor_x += move_spd;
            }
            if dir & wg::UP != 0 {
                self.s.cursor_y -= move_spd;
            }
            if dir & wg::DOWN != 0 {
                self.s.cursor_y += move_spd;
            }
            self.s.cursor_x = self.s.cursor_x.clamp(TOWER_MARGIN, PLAY_W - TOWER_MARGIN);
            self.s.cursor_y = self.s.cursor_y.clamp(TOWER_MARGIN, STAGE_H - TOWER_MARGIN);
        }

        if input.pressed & wg::A != 0 {
            if self.s.build_tool != TOWER_NONE {
                self.s.cursor_active = 1;
                if self.place_tower(self.s.build_tool, self.s.cursor_x, self.s.cursor_y) {
                    ev |= wg::EV_BLIP;
                }
            } else if self.s.cursor_active != 0 {
                if let Some(ti) = self.find_tower_at(self.s.cursor_x, self.s.cursor_y, 20.0) {
                    if self.s.selected_tower == ti as i32 {
                        let up_ok = self.upgrade_selected(1) || self.upgrade_selected(2);
                        if up_ok {
                            ev |= wg::EV_BLIP;
                        }
                    } else {
                        self.s.selected_tower = ti as i32;
                        ev |= wg::EV_BLIP;
                    }
                } else if self.s.wave_active == 0 && self.start_round() {
                    ev |= wg::EV_BLIP;
                }
            } else if self.s.wave_active == 0 && self.start_round() {
                ev |= wg::EV_BLIP;
            }
        }

        if input.pressed & wg::B != 0 {
            if self.s.build_tool != TOWER_NONE {
                self.s.build_tool = TOWER_NONE;
                ev |= wg::EV_BLIP;
            } else if self.s.selected_tower != NO_TOWER && self.sell_selected() {
                ev |= wg::EV_BLIP;
            }
        }

        if self.s.wave_active == 0 {
            return ev;
        }

        // Advance wave spawner
        if self.s.wave_rem > 0 {
            self.s.spawn_timer -= dt_s;
            let mut safety = 0;
            while self.s.wave_rem > 0 && self.s.spawn_timer <= 0.0 && safety < 4 {
                safety += 1;
                let gi = self.s.wave_group as usize;
                if gi >= WAVE_GROUPS.len() {
                    self.s.wave_rem = 0;
                    break;
                }
                let grp = WAVE_GROUPS[gi];
                if !self.spawn_bloon(grp.kind, 0.0, 0) {
                    self.s.spawn_timer = 0.05;
                    break;
                }
                self.s.wave_rem -= 1;
                let spacing = if self.is_hard() { grp.spacing * 0.88 } else { grp.spacing };
                if self.s.wave_rem == 0 {
                    let next_gi = gi + 1;
                    if next_gi < WAVE_GROUPS.len() && WAVE_GROUPS[next_gi].round as u32 == self.s.round {
                        self.s.wave_group = next_gi as u32;
                        self.s.wave_rem = WAVE_GROUPS[next_gi].count as u32;
                        self.s.spawn_timer += spacing.max(0.18);
                    }
                } else {
                    self.s.spawn_timer += spacing;
                }
            }
        }

        // Move bloons along track
        let pts = self.track();
        let total_len = Self::track_total_len(pts);
        let mode_speed = if self.is_hard() { 1.25 } else { 1.0 };
        let mut active_bloons = 0usize;

        for bi in 0..MAX_BLOONS {
            let mut b = self.s.bloons[bi];
            if b.kind == BLOON_NONE {
                continue;
            }
            if b.freeze_timer > 0.0 {
                b.freeze_timer = (b.freeze_timer - dt_s).max(0.0);
                self.s.bloons[bi] = b;
                active_bloons += 1;
                continue;
            }
            let spd = BASE_BLOON_SPEED * Self::bloon_speed_mul(b.kind) * mode_speed;
            b.dist += spd * dt_s;
            b.phase = (b.phase + dt_s * 6.0) % TAU;
            if b.dist >= total_len {
                let cost = Self::bloon_rbe(b.kind);
                let (ex, ey) = Self::sample_track(pts, total_len);
                self.s.bloons[bi] = Bloon::default();
                self.s.lives = self.s.lives.saturating_sub(cost);
                self.shake.trigger(4.5, 220);
                self.popups.push(
                    &format!("-{}", cost),
                    ex.clamp(24.0, PLAY_W - 24.0),
                    ey.clamp(24.0, STAGE_H - 24.0),
                    11.0,
                    C_RED_UI,
                    700,
                );
                if self.s.lives == 0 {
                    self.s.lost = 1;
                    self.s.wave_active = 0;
                    self.s.projs = [Proj::default(); MAX_PROJS];
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return wg::EV_GAMEOVER | wg::EV_LOSE;
                    }
                    return 0;
                }
            } else {
                let (nx, ny) = Self::sample_track(pts, b.dist);
                b.x = nx;
                b.y = ny;
                self.s.bloons[bi] = b;
                active_bloons += 1;
            }
        }

        // Towers & Projectiles
        self.step_towers(dt_s);
        ev |= self.step_projs(dt_s);

        // Check end of round
        if self.s.wave_rem == 0 && active_bloons == 0 {
            self.s.end_round_timer += dt_s;
            if self.s.end_round_timer >= 0.25 {
                self.s.projs = [Proj::default(); MAX_PROJS];
                self.s.wave_active = 0;
                self.s.end_round_timer = 0.0;
                let bonus = 100 + self.s.round;
                self.s.money = self.s.money.saturating_add(bonus);
                self.popups.push(&format!("+${} BONUS", bonus), SIDE_X + SIDE_W * 0.5, 110.0, 9.5, C_GOLD, 900);
                if self.s.round >= MAX_ROUNDS {
                    self.s.won = 1;
                    self.s.best = self.s.best.max(self.s.pops);
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
                    }
                    return 0;
                }
                self.s.round += 1;
                ev |= wg::EV_LEVEL;
            }
        }

        ev
    }

    fn draw_meadow_bg(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let bw = (bx1 - bx0).max(1.0);
        let bh = (by1 - by0).max(1.0);
        s.rect_grad(bx0, by0, bw, bh, 0.0, C_GRASS_LIGHT, C_GRASS_DARK, 1.0);

        // Subtle sunny meadow patches & grass tufts
        let patches =
            [(62.0, 56.0, 48.0), (318.0, 68.0, 54.0), (204.0, 344.0, 46.0), (64.0, 356.0, 44.0), (448.0, 74.0, 40.0)];
        for (px, py, pr) in patches {
            s.disc_grad(px, py, pr, C_GRASS_TUFT, C_GRASS_MID, 0.28, 0.0);
        }
        for i in 0..22 {
            let h = hash(0x55AA_1234, &(i as u32).to_le_bytes());
            let gx = 18.0 + (h % 452) as f32;
            let gy = 18.0 + ((h >> 10) % 444) as f32;
            let near_road = self
                .track()
                .windows(2)
                .any(|w| dist_to_seg(Vec2::from(w[0]), Vec2::from(w[1]), Vec2::new(gx, gy)) < 26.0);
            if !near_road {
                s.line(gx, gy, gx - 2.2, gy - 4.5, 0.65, C_GRASS_TUFT, 0.72);
                s.line(gx, gy, gx + 2.4, gy - 4.0, 0.65, C_GRASS_TUFT, 0.72);
            }
        }

        // Decorative corner shade foliage outside tight gameplay corners
        let trees = if self.is_hard() {
            [(466.0, 32.0, 18.0), (466.0, 448.0, 17.0), (26.0, 32.0, 15.0)]
        } else {
            [(28.0, 34.0, 18.0), (462.0, 38.0, 19.0), (30.0, 446.0, 18.0)]
        };
        for (tx, ty, tr) in trees {
            s.disc(tx + 2.0, ty + 3.0, tr, C_INK, 0.2);
            s.disc(tx, ty, tr, C_TREE_DARK, 1.0);
            s.disc(tx - 2.5, ty - 2.5, tr * 0.78, C_TREE_LIGHT, 0.92);
            s.disc(tx - 4.5, ty - 4.5, tr * 0.42, C_GRASS_TUFT, 0.55);
        }

        // Winding sandy tan road with stone/earth border
        let pts = self.track();
        s.polyline(pts, false, ROAD_HALF_W + 3.5, C_ROAD_BORDER, 1.0);
        s.polyline(pts, false, ROAD_HALF_W + 1.5, C_ROAD_EDGE, 1.0);
        s.polyline(pts, false, ROAD_HALF_W, C_ROAD_SAND, 1.0);
        s.polyline(pts, false, ROAD_HALF_W * 0.52, C_ROAD_CENTER, 0.42);

        // Right-hand BTD sidebar base
        s.rect_grad(SIDE_X, by0, (bx1 - SIDE_X).max(SIDE_W), bh, 0.0, C_SIDE_BG, mix(C_SIDE_BG, C_INK, 0.35), 1.0);
        s.line(SIDE_X, by0, SIDE_X, by1, 1.4, C_SIDE_BORDER, 1.0);
    }

    fn draw_tower_icon(s: &mut Screen, kind: u32, x: f32, y: f32, angle: f32, scale: f32, up1: bool, up2: bool) {
        let xf = Transform::trs(x, y, angle + FRAC_PI_2, scale, scale);
        s.disc(x + 1.2 * scale, y + 2.0 * scale, 11.5 * scale, C_INK, 0.25);
        match kind {
            TOWER_DART => {
                // Tail
                let t0 = xf.apply(0.0, 9.0);
                let t1 = xf.apply(5.0, 14.0);
                s.line(t0.0, t0.1, t1.0, t1.1, 1.5 * scale, C_MONKEY_DARK, 1.0);
                // Ears
                let el = xf.apply(-8.5, -1.0);
                let er = xf.apply(8.5, -1.0);
                s.disc(el.0, el.1, 3.2 * scale, C_MONKEY_TAN, 1.0);
                s.disc(er.0, er.1, 3.2 * scale, C_MONKEY_TAN, 1.0);
                // Shoulders & throwing arm
                let sh = [(-9.0, 2.0), (9.0, 2.0), (7.5, 9.0), (-7.5, 9.0)];
                s.fill_poly_xf(&sh, &xf, C_MONKEY_FUR, 1.0);
                let arm_a = xf.apply(7.0, 1.0);
                let arm_b = xf.apply(8.0, -9.5);
                s.line(arm_a.0, arm_a.1, arm_b.0, arm_b.1, 2.2 * scale, C_MONKEY_FUR, 1.0);
                // Head & face
                let hd = xf.apply(0.0, -0.5);
                s.disc(hd.0, hd.1, 7.6 * scale, C_MONKEY_FUR, 1.0);
                let fc = xf.apply(0.0, -3.0);
                s.disc(fc.0, fc.1, 5.2 * scale, C_MONKEY_TAN, 1.0);
                if up1 {
                    let bd = [(-7.2, -2.0), (7.2, -2.0), (6.8, 0.6), (-6.8, 0.6)];
                    s.fill_poly_xf(&bd, &xf, C_RED_UI, 0.95);
                }
                if up2 {
                    let g = xf.apply(0.0, -3.5);
                    s.disc(g.0, g.1, 2.2 * scale, C_GOLD, 0.95);
                }
                let eye_l = xf.apply(-2.2, -3.5);
                let eye_r = xf.apply(2.2, -3.5);
                s.disc(eye_l.0, eye_l.1, 1.2 * scale, C_INK, 1.0);
                s.disc(eye_r.0, eye_r.1, 1.2 * scale, C_INK, 1.0);
            }
            TOWER_TACK => {
                let r = 11.2 * scale;
                s.disc(x, y, r, C_TACK_DARK, 1.0);
                s.disc(x, y, r * 0.86, C_TACK_PINK, 1.0);
                let trim = if up1 { C_GOLD } else { C_WHITE };
                s.ring(x, y, r * 0.72, 1.4 * scale, trim, 0.9);
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    let nx = x + a.cos() * r * 0.78;
                    let ny = y + a.sin() * r * 0.78;
                    s.disc(nx, ny, (if up2 { 2.0 } else { 1.5 }) * scale, C_INK, 1.0);
                }
                s.disc(x, y, r * 0.34, if up2 { C_GOLD } else { C_WHITE }, 0.95);
            }
            TOWER_ICE => {
                let mut hex_pts = [(0.0f32, 0.0f32); 6];
                for (i, pt) in hex_pts.iter_mut().enumerate() {
                    let a = i as f32 * TAU / 6.0;
                    *pt = (x + a.cos() * 11.5 * scale, y + a.sin() * 11.5 * scale);
                }
                s.fill_poly(&hex_pts, mix(C_ICE_TOWER, C_INK, 0.25), 1.0);
                s.polyline(&hex_pts, true, 1.1 * scale, C_WHITE, 0.9);
                let inner_r = if up2 { 8.0 } else { 6.2 };
                s.disc(x, y, inner_r * scale, C_ICE_TOWER, 1.0);
                s.disc(x, y, 3.6 * scale, if up1 { C_WHITE } else { C_ICE_CORE }, 0.95);
            }
            TOWER_BOMB => {
                s.disc(x, y, 11.5 * scale, C_BOMB_DARK, 1.0);
                s.ring(x, y, 10.6 * scale, 1.3 * scale, if up2 { C_GOLD } else { C_BOMB_STEEL }, 0.95);
                let barrel = [(-4.2, -13.5), (4.2, -13.5), (4.8, 3.0), (-4.8, 3.0)];
                s.fill_poly_xf(&barrel, &xf, C_BOMB_STEEL, 1.0);
                let muzzle = [(-5.0, -14.5), (5.0, -14.5), (4.6, -10.5), (-4.6, -10.5)];
                s.fill_poly_xf(&muzzle, &xf, if up1 { C_AMBER } else { C_BOMB_DARK }, 1.0);
                let core = xf.apply(0.0, 0.0);
                s.disc(core.0, core.1, 4.8 * scale, C_BOMB_DARK, 1.0);
            }
            TOWER_SUPER => {
                // Flowing red cape behind
                let cape = [(-8.0, 2.0), (8.0, 2.0), (11.0, 14.5), (-11.0, 14.5)];
                s.fill_poly_xf(&cape, &xf, C_SUPER_CAPE, 0.95);
                // Suit shoulders & head
                let suit = [(-9.5, -1.5), (9.5, -1.5), (8.0, 8.0), (-8.0, 8.0)];
                s.fill_poly_xf(&suit, &xf, C_SUPER_BLUE, 1.0);
                let arm_l = xf.apply(-8.0, -8.5);
                let arm_r = xf.apply(8.0, -8.5);
                s.disc(arm_l.0, arm_l.1, 3.0 * scale, C_MONKEY_TAN, 1.0);
                s.disc(arm_r.0, arm_r.1, 3.0 * scale, C_MONKEY_TAN, 1.0);
                let hd = xf.apply(0.0, -1.5);
                s.disc(hd.0, hd.1, 7.6 * scale, C_SUPER_BLUE, 1.0);
                let fc = xf.apply(0.0, -4.0);
                s.disc(fc.0, fc.1, 4.8 * scale, C_MONKEY_TAN, 1.0);
                let crest = xf.apply(0.0, 3.5);
                s.disc(crest.0, crest.1, 3.2 * scale, if up2 { C_GOLD } else { C_AMBER }, 1.0);
                let eye_c = if up1 { C_LASER } else { C_INK };
                let el = xf.apply(-2.0, -4.5);
                let er = xf.apply(2.0, -4.5);
                s.disc(el.0, el.1, 1.4 * scale, eye_c, 1.0);
                s.disc(er.0, er.1, 1.4 * scale, eye_c, 1.0);
            }
            _ => {}
        }
    }

    fn draw_bloon(&self, s: &mut Screen, b: &Bloon) {
        let r = Self::bloon_radius(b.kind);
        let col = Self::bloon_color(b.kind);
        let sway = (b.phase + self.anim_t * 2.5).sin() * 2.2;

        // Shadow & trailing string
        s.ellipse(b.x + 1.5, b.y + 3.0, r * 0.82, r * 0.92, C_INK, 0.22);
        s.line(b.x, b.y + r * 1.15, b.x + sway, b.y + r * 1.15 + 7.5, 0.55, C_WHITE, 0.65);

        // Knot
        s.tri(
            (b.x - 2.2, b.y + r * 1.15 + 1.5),
            (b.x + 2.2, b.y + r * 1.15 + 1.5),
            (b.x, b.y + r * 0.92),
            mix(col, C_INK, 0.35),
            1.0,
        );

        // Balloon body
        let rx = r * 0.92;
        let ry = r * 1.12;
        s.ellipse(b.x, b.y, rx + 0.7, ry + 0.7, mix(col, C_INK, 0.45), 1.0);
        s.ellipse(b.x, b.y, rx, ry, col, 1.0);

        if b.kind == BLOON_RAINBOW {
            s.ellipse(b.x, b.y - ry * 0.35, rx * 0.8, ry * 0.36, C_BLOON_RED, 0.9);
            s.ellipse(b.x, b.y + ry * 0.05, rx * 0.85, ry * 0.32, C_BLOON_YELLOW, 0.9);
            s.ellipse(b.x, b.y + ry * 0.42, rx * 0.72, ry * 0.3, C_BLOON_BLUE, 0.9);
        } else if b.kind == BLOON_LEAD {
            s.ellipse(b.x, b.y, rx * 0.78, ry * 0.78, hex(0x9aa8ba), 0.55);
            s.disc(b.x - rx * 0.42, b.y + ry * 0.1, 1.1, C_INK, 0.5);
            s.disc(b.x + rx * 0.42, b.y + ry * 0.1, 1.1, C_INK, 0.5);
        } else if b.kind == BLOON_CERAMIC && b.hp < Self::bloon_max_hp(BLOON_CERAMIC) {
            let dmg_t = 1.0 - b.hp as f32 / Self::bloon_max_hp(BLOON_CERAMIC) as f32;
            s.line(b.x - 4.0, b.y - 5.0, b.x + 1.0, b.y + 1.0, 0.85, C_INK, 0.85);
            if dmg_t > 0.35 {
                s.line(b.x + 1.0, b.y + 1.0, b.x + 5.0, b.y - 3.0, 0.8, C_INK, 0.85);
            }
            if dmg_t > 0.65 {
                s.line(b.x + 1.0, b.y + 1.0, b.x - 3.0, b.y + 6.0, 0.8, C_INK, 0.85);
            }
        }

        // Glossy specular highlight
        let shine_col = if b.kind == BLOON_BLACK { hex(0x8c96a8) } else { C_WHITE };
        s.ellipse(b.x - rx * 0.34, b.y - ry * 0.36, rx * 0.25, ry * 0.34, shine_col, 0.72);

        // Ice freeze shell
        if b.freeze_timer > 0.0 {
            s.ellipse(b.x, b.y, rx + 2.4, ry + 2.4, C_ICE_FROST, 0.48);
            s.ring(b.x, b.y, rx + 2.2, 1.1, C_WHITE, 0.75);
        }
    }

    fn draw_projs(&self, s: &mut Screen) {
        for p in &self.s.projs {
            if p.kind == PROJ_NONE {
                continue;
            }
            let len = p.vx.hypot(p.vy).max(1.0);
            let ux = p.vx / len;
            let uy = p.vy / len;
            match p.kind {
                PROJ_DART => {
                    s.line(p.x - ux * 6.0, p.y - uy * 6.0, p.x + ux * 5.0, p.y + uy * 5.0, 1.1, C_INK, 1.0);
                    s.line(p.x - ux * 5.5, p.y - uy * 5.5, p.x + ux * 4.5, p.y + uy * 4.5, 0.7, C_MONKEY_TAN, 1.0);
                    s.disc(p.x + ux * 5.0, p.y + uy * 5.0, 1.4, C_WHITE, 1.0);
                }
                PROJ_TACK => {
                    s.line(p.x - ux * 4.0, p.y - uy * 4.0, p.x + ux * 4.0, p.y + uy * 4.0, 1.1, C_INK, 1.0);
                    s.disc(p.x - ux * 3.8, p.y - uy * 3.8, 1.6, C_TACK_PINK, 1.0);
                }
                PROJ_BOMB => {
                    s.disc(p.x, p.y, 5.0, C_BOMB_DARK, 1.0);
                    s.disc(p.x - 1.4, p.y - 1.4, 1.6, C_WHITE, 0.55);
                    s.disc(p.x - ux * 4.2, p.y - uy * 4.2, 2.0, C_AMBER, 0.95);
                }
                PROJ_LASER => {
                    s.line(p.x - ux * 9.0, p.y - uy * 9.0, p.x + ux * 7.0, p.y + uy * 7.0, 2.2, C_LASER, 0.7);
                    s.line(p.x - ux * 7.5, p.y - uy * 7.5, p.x + ux * 6.5, p.y + uy * 6.5, 1.0, C_WHITE, 0.95);
                }
                _ => {}
            }
        }
    }

    fn draw_sidebar(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Controls row: Go + FastForward + Restart
        let row = Self::controls_row();
        row.draw(
            s,
            self.hover_icon,
            |icon| match icon {
                Icon::Go => self.s.wave_active == 0 && !self.over(),
                _ => true,
            },
            HUD_RIGHT,
        );
        if self.s.fast_forward != 0 && row.len() >= 2 {
            let ff = row[1];
            s.ring(ff.x, ff.y, ff.r + 1.5, 1.4, C_GOLD, 0.95);
        }

        // Mode tag beside controls
        let mode_lbl = if self.is_hard() { "HARD" } else { "STD" };
        let mode_col = if self.is_hard() { C_AMBER } else { C_GREEN_UI };
        s.text_c(mode_lbl, SIDE_X + 19.0, 26.0, 7.6, mode_col, 0.95);

        // Stats summary card
        s.rect(SIDE_X + 6.0, 52.0, SIDE_W - 12.0, 66.0, 7.0, C_SIDE_CARD, 0.95);
        s.rect_outline(SIDE_X + 6.0, 52.0, SIDE_W - 12.0, 66.0, 7.0, 0.9, C_SIDE_BORDER, 0.9);
        let r_str = format!("ROUND {}/{}", self.s.round, MAX_ROUNDS);
        s.text(&r_str, SIDE_X + 13.0, 65.0, 9.2, C_WHITE, 1.0);
        let spd_str = if self.s.fast_forward != 0 { "2X" } else { "1X" };
        s.text_r(spd_str, STAGE_W - 13.0, 65.0, 8.6, if self.s.fast_forward != 0 { C_GOLD } else { C_MUTED }, 1.0);

        let cash_str = format!("${}", self.s.money);
        s.text(&cash_str, SIDE_X + 13.0, 85.0, 11.0, C_GOLD, 1.0);
        let lives_col = if self.s.lives <= 10 { C_RED_UI } else { C_GREEN_UI };
        let lives_str = format!("LIVES {}", self.s.lives);
        s.text_r(&lives_str, STAGE_W - 13.0, 85.0, 9.5, lives_col, 1.0);

        let pops_str = format!("POPS {}", self.s.pops);
        s.text(&pops_str, SIDE_X + 13.0, 104.0, 8.8, C_CYAN_UI, 0.95);

        // 5 Classic Tower Shop Cards
        let kinds = [TOWER_DART, TOWER_TACK, TOWER_ICE, TOWER_BOMB, TOWER_SUPER];
        for (i, &kind) in kinds.iter().enumerate() {
            let (rx, ry, rw, rh) = Self::shop_rect(i);
            let cost = Self::tower_cost(kind);
            let afford = self.s.money >= cost && !self.over();
            let active = self.s.build_tool == kind;
            let hov = self.hover_shop == Some(kind);
            let bg = if active {
                mix(C_GOLD, C_SIDE_CARD_HI, 0.25)
            } else if hov && afford {
                C_SIDE_CARD_HI
            } else {
                C_SIDE_CARD
            };
            let border = if active {
                C_GOLD
            } else if hov {
                C_CYAN_UI
            } else if afford {
                C_SIDE_BORDER
            } else {
                mix(C_SIDE_BORDER, C_INK, 0.5)
            };
            let alpha = if afford || active { 1.0 } else { 0.55 };

            s.rect(rx, ry, rw, rh, 6.0, bg, 0.96);
            s.rect_outline(rx, ry, rw, rh, 6.0, if active { 1.4 } else { 0.9 }, border, alpha);
            Self::draw_tower_icon(s, kind, rx + 16.0, ry + rh * 0.5, -FRAC_PI_2, 0.85, false, false);
            s.text(Self::tower_short(kind), rx + 33.0, ry + 11.0, 8.8, C_WHITE, alpha);
            let key_tag = format!("[{}]", i + 1);
            s.text_r(&key_tag, rx + rw - 6.0, ry + 10.5, 7.2, C_MUTED, alpha);
            let cost_tag = format!("${}", cost);
            s.text(&cost_tag, rx + 33.0, ry + 23.0, 8.5, if afford { C_GOLD } else { C_RED_UI }, alpha);
        }

        // Inspector / Info Box (y = 296..424)
        s.rect(SIDE_X + 6.0, 296.0, SIDE_W - 12.0, 128.0, 7.0, C_SIDE_CARD, 0.95);
        s.rect_outline(SIDE_X + 6.0, 296.0, SIDE_W - 12.0, 128.0, 7.0, 0.9, C_SIDE_BORDER, 0.9);

        let sel_idx = self.s.selected_tower;
        if sel_idx >= 0 && (sel_idx as usize) < MAX_TOWERS && self.s.towers[sel_idx as usize].kind != TOWER_NONE {
            let t = self.s.towers[sel_idx as usize];
            s.text(Self::tower_name(t.kind), SIDE_X + 12.0, 310.0, 8.8, C_GOLD, 1.0);
            let stats_line = format!("RNG {} | POP {}", t.range.round() as i32, t.pops);
            s.text(&stats_line, SIDE_X + 12.0, 326.0, 7.6, C_CYAN_UI, 0.95);

            for slot in [1u32, 2u32] {
                let r = Self::upgrade_rect(slot);
                let bought = if slot == 1 { t.upgrade1 != 0 } else { t.upgrade2 != 0 };
                let (name, cost) = Self::upgrade_info(t.kind, slot);
                let afford = !bought && self.s.money >= cost && !self.over();
                let hov = self.hover_up == Some(slot) && afford;
                let bg = if bought {
                    mix(C_GREEN_UI, C_SIDE_BG, 0.72)
                } else if hov {
                    C_SIDE_CARD_HI
                } else {
                    C_SIDE_BG
                };
                let bcol = if bought {
                    C_GREEN_UI
                } else if afford {
                    C_GOLD
                } else {
                    C_SIDE_BORDER
                };
                let alpha = if bought || afford { 1.0 } else { 0.55 };
                s.rect(r.0, r.1, r.2, r.3, 5.0, bg, 0.95);
                s.rect_outline(r.0, r.1, r.2, r.3, 5.0, 0.85, bcol, alpha);
                s.text(name, r.0 + 5.0, r.1 + 9.0, 7.2, C_WHITE, alpha);
                let tag = if bought { "OWNED".to_string() } else { format!("${}", cost) };
                s.text(&tag, r.0 + 5.0, r.1 + 19.5, 7.5, if bought { C_GREEN_UI } else { C_GOLD }, alpha);
            }

            let sr = Self::sell_rect();
            let refund = ((t.spent as f32) * SELL_RATE).floor() as u32;
            let sbg = if self.hover_sell { mix(C_RED_UI, C_SIDE_BG, 0.65) } else { mix(C_RED_UI, C_SIDE_BG, 0.82) };
            s.rect(sr.0, sr.1, sr.2, sr.3, 5.0, sbg, 0.95);
            s.rect_outline(sr.0, sr.1, sr.2, sr.3, 5.0, 0.85, C_RED_UI, 0.85);
            let sell_lbl = format!("SELL +${} [B]", refund);
            s.text_c(&sell_lbl, sr.0 + sr.2 * 0.5, sr.1 + sr.3 * 0.5, 7.6, C_WHITE, 1.0);
        } else {
            let preview_kind = if self.s.build_tool != TOWER_NONE { Some(self.s.build_tool) } else { self.hover_shop };
            if let Some(k) = preview_kind {
                s.text(Self::tower_name(k), SIDE_X + 12.0, 312.0, 9.0, C_GOLD, 1.0);
                let rng_line = format!("COST ${} | RNG {}", Self::tower_cost(k), Self::tower_base_range(k) as i32);
                s.text(&rng_line, SIDE_X + 12.0, 330.0, 7.6, C_CYAN_UI, 0.95);
                let (d1, d2) = match k {
                    TOWER_DART => ("Aims & throws darts.", "Up: Pierce / Range"),
                    TOWER_TACK => ("8-way radial volley.", "Up: Rate / Range"),
                    TOWER_ICE => ("Freezes non-White.", "Pair with Bombs!"),
                    TOWER_BOMB => ("Splash! Pops Lead/Ice.", "Black is Bomb-immune"),
                    _ => ("Hypersonic darts!", "Up: Laser / Epic Rng"),
                };
                s.text(d1, SIDE_X + 12.0, 352.0, 7.5, C_WHITE, 0.95);
                s.text(d2, SIDE_X + 12.0, 368.0, 7.4, C_MUTED, 0.95);
                s.text("Click meadow to place", SIDE_X + 12.0, 394.0, 7.2, C_GREEN_UI, 0.95);
                s.text("[B] Cancel", SIDE_X + 12.0, 409.0, 7.2, C_MUTED, 0.9);
            } else {
                s.text("BLOONS TD", SIDE_X + 12.0, 312.0, 9.2, C_GOLD, 1.0);
                let tip1 = match self.s.round {
                    1..=2 => "Place Dart or Tack",
                    3..=5 => "Blues split to Reds",
                    6..=10 => "Greens move fast!",
                    11..=19 => "Yellows are speedy",
                    20 => "Black: Bomb-immune!",
                    21 => "White: Ice-immune!",
                    22..=24 => "Lead needs Bomb/Laser",
                    25..=26 => "Rainbows split x2!",
                    _ => "Ceramics take hits!",
                };
                s.text(tip1, SIDE_X + 12.0, 334.0, 7.6, C_WHITE, 0.95);
                s.text("Click [1-5] to build", SIDE_X + 12.0, 358.0, 7.4, C_MUTED, 0.95);
                s.text("Click tower to upgrade", SIDE_X + 12.0, 374.0, 7.4, C_MUTED, 0.95);
                s.text("Arrows+A / Space Go", SIDE_X + 12.0, 394.0, 7.2, C_CYAN_UI, 0.9);
            }
        }

        // Bottom Start Round / Wave / Restart Button
        let gr = Self::go_btn_rect();
        if self.over() {
            let bg = if self.hover_go_btn { C_AMBER } else { C_GOLD };
            s.rect(gr.0, gr.1, gr.2, gr.3, 7.0, bg, 0.98);
            s.text_c("PLAY AGAIN [R]", gr.0 + gr.2 * 0.5, gr.1 + gr.3 * 0.5, 9.2, C_INK, 1.0);
        } else if self.s.wave_active == 0 {
            let pulse = 0.85 + 0.15 * (self.anim_t * 5.0).sin().abs();
            let bg = if self.hover_go_btn { mix(C_WHITE, C_GREEN_UI, 0.8) } else { mix(C_GOLD, C_GREEN_UI, 0.65) };
            s.rect(gr.0, gr.1, gr.2, gr.3, 7.0, bg, pulse);
            s.rect_outline(gr.0, gr.1, gr.2, gr.3, 7.0, 1.2, C_WHITE, 0.7);
            s.text_c("START ROUND", gr.0 + gr.2 * 0.5, gr.1 + 15.0, 9.4, C_INK, 1.0);
            s.text_c("[SPACE / GO]", gr.0 + gr.2 * 0.5, gr.1 + 30.0, 7.4, C_INK, 0.85);
        } else {
            let bg = if self.hover_go_btn { C_SIDE_CARD_HI } else { C_SIDE_CARD };
            s.rect(gr.0, gr.1, gr.2, gr.3, 7.0, bg, 0.95);
            s.rect_outline(gr.0, gr.1, gr.2, gr.3, 7.0, 0.9, C_CYAN_UI, 0.85);
            let lbl = if self.s.fast_forward != 0 { "FAST  2X" } else { "WAVE ACTIVE" };
            s.text_c(lbl, gr.0 + gr.2 * 0.5, gr.1 + 15.0, 8.8, C_GOLD, 1.0);
            s.text_c("CLICK FOR 2X", gr.0 + gr.2 * 0.5, gr.1 + 30.0, 7.2, C_MUTED, 0.9);
        }

        // Win / Lose Overlay Banner on Meadow
        if self.s.won != 0 {
            s.rect(96.0, 184.0, 300.0, 96.0, 10.0, C_SIDE_BG, 0.92);
            s.rect_outline(96.0, 184.0, 300.0, 96.0, 10.0, 1.5, C_GOLD, 0.98);
            s.text_c("VICTORY! ALL 30 ROUNDS!", 246.0, 214.0, 13.0, C_GOLD, 1.0);
            let score_msg = format!("TOTAL POPS: {}   LIVES: {}", self.s.pops, self.s.lives);
            s.text_c(&score_msg, 246.0, 238.0, 9.5, C_WHITE, 0.95);
            s.text_c("PRESS R OR PLAY AGAIN", 246.0, 260.0, 8.5, C_GREEN_UI, 0.95);
        } else if self.s.lost != 0 {
            s.rect(96.0, 184.0, 300.0, 96.0, 10.0, C_SIDE_BG, 0.92);
            s.rect_outline(96.0, 184.0, 300.0, 96.0, 10.0, 1.5, C_RED_UI, 0.98);
            s.text_c("OUT OF LIVES!", 246.0, 214.0, 14.0, C_RED_UI, 1.0);
            let msg = format!("REACHED ROUND {}   POPS: {}", self.s.round, self.s.pops);
            s.text_c(&msg, 246.0, 238.0, 9.5, C_WHITE, 0.95);
            s.text_c("PRESS R OR PLAY AGAIN", 246.0, 260.0, 8.5, C_GOLD, 0.95);
        }

        // Portrait extended layout framing
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GOLD, 0.5);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 62.0, 9.0, C_SIDE_BG, 0.9);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 62.0, 9.0, 0.9, C_SIDE_BORDER, 0.85);
            s.text("TAP [1-5] TOWER THEN MEADOW TO PLACE", 30.0, STAGE_H + 36.0, 9.5, C_WHITE, 0.95);
            s.text("TAP GO / SPACE FOR NEXT ROUND | TAP TOWER TO UPGRADE", 30.0, STAGE_H + 52.0, 8.2, C_GOLD, 0.95);
            let t_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text(&t_str, 30.0, STAGE_H + 68.0, 8.5, C_CYAN_UI, 0.95);
            let b_str = format!("BEST {}", self.best());
            s.text_r(&b_str, STAGE_W - 30.0, STAGE_H + 68.0, 8.5, C_GOLD, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_GOLD, 0.5);
            s.text_c("BLOONS TOWER DEFENSE", STAGE_W * 0.5, -24.0, 14.5, C_GOLD, 0.95);
        }
    }
}

impl Game for BalloonTd {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = BalloonTd {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            frost_waves: [FrostWave::default(); 12],
            anim_t: 0.0,
            hover_icon: None,
            hover_shop: None,
            hover_up: None,
            hover_sell: false,
            hover_go_btn: false,
            ptr_x: -1.0,
            ptr_y: -1.0,
            ptr_inside: false,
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
        let hard = opt[0] == 1;
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng: Rng::new(seed),
            best,
            money: if hard { STARTING_MONEY_HARD } else { STARTING_MONEY_CLASSIC },
            lives: if hard { MAX_LIVES_HARD } else { MAX_LIVES_CLASSIC },
            ..Save::default()
        };
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.frost_waves = [FrostWave::default(); 12];
        self.anim_t = 0.0;
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_up = None;
        self.hover_sell = false;
        self.hover_go_btn = false;
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let raw_dt = input.dt;
        let sim_dt = if self.s.fast_forward != 0 { raw_dt * 2 } else { raw_dt };
        self.fx.tick(sim_dt);
        self.popups.tick(raw_dt);
        self.shake.tick(raw_dt);
        self.anim_t = (self.anim_t + sim_dt as f32 / 1000.0) % 10000.0;
        let sim_s = sim_dt as f32 / 1000.0;
        for fw in &mut self.frost_waves {
            if fw.age < fw.life {
                fw.age += sim_s;
            }
        }

        if self.over() {
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(raw_dt);
        let substeps = ((sim_dt + 12) / 13).max(1);
        let base_step = sim_dt / substeps;
        let rem = sim_dt % substeps;
        let mut events = 0u32;
        for step in 0..substeps {
            if self.over() {
                break;
            }
            let step_ms = base_step + if step < rem { 1 } else { 0 };
            let sub_input = if step == 0 { *input } else { Input { held: input.held, pressed: 0, dt: step_ms } };
            events |= self.step_sim(step_ms, &sub_input);
        }
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.ptr_x = p.x;
        self.ptr_y = p.y;
        self.ptr_inside = p.inside;

        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_shop = if p.inside && !self.over() { Self::hit_shop(p.x, p.y) } else { None };
        let has_sel = self.s.selected_tower >= 0
            && (self.s.selected_tower as usize) < MAX_TOWERS
            && self.s.towers[self.s.selected_tower as usize].kind != TOWER_NONE;
        self.hover_up = if p.inside && has_sel && !self.over() {
            if Self::hit_rect(Self::upgrade_rect(1), p.x, p.y) {
                Some(1)
            } else if Self::hit_rect(Self::upgrade_rect(2), p.x, p.y) {
                Some(2)
            } else {
                None
            }
        } else {
            None
        };
        self.hover_sell = p.inside && has_sel && !self.over() && Self::hit_rect(Self::sell_rect(), p.x, p.y);
        self.hover_go_btn = p.inside && Self::hit_rect(Self::go_btn_rect(), p.x, p.y);

        if p.pressed & wg::M_LEFT == 0 {
            return 0;
        }

        if let Some(icon) = Self::controls_row().hit(p.x, p.y) {
            match icon {
                Icon::Restart => {
                    let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                    self.start(next_seed);
                    return wg::EV_BLIP;
                }
                Icon::FastForward => {
                    self.s.fast_forward ^= 1;
                    return wg::EV_BLIP;
                }
                Icon::Go => {
                    if self.start_round() {
                        return wg::EV_BLIP;
                    }
                    return 0;
                }
                _ => {}
            }
        }

        if Self::hit_rect(Self::go_btn_rect(), p.x, p.y) {
            if self.over() {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            } else if self.s.wave_active == 0 {
                if self.start_round() {
                    return wg::EV_BLIP;
                }
            } else {
                self.s.fast_forward ^= 1;
                return wg::EV_BLIP;
            }
            return 0;
        }

        if self.over() {
            return 0;
        }

        if let Some(kind) = Self::hit_shop(p.x, p.y) {
            if self.select_tool(kind) {
                return wg::EV_BLIP;
            }
            return 0;
        }

        if has_sel {
            if Self::hit_rect(Self::upgrade_rect(1), p.x, p.y) {
                if self.upgrade_selected(1) {
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if Self::hit_rect(Self::upgrade_rect(2), p.x, p.y) {
                if self.upgrade_selected(2) {
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if Self::hit_rect(Self::sell_rect(), p.x, p.y) {
                if self.sell_selected() {
                    return wg::EV_BLIP;
                }
                return 0;
            }
        }

        if p.x >= 0.0 && p.x <= PLAY_W && p.y >= 0.0 && p.y <= STAGE_H {
            self.s.cursor_active = 0;
            if self.s.build_tool != TOWER_NONE {
                if self.place_tower(self.s.build_tool, p.x, p.y) {
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if let Some(ti) = self.find_tower_at(p.x, p.y, 18.0) {
                self.s.selected_tower = ti as i32;
                return wg::EV_BLIP;
            }
            self.s.selected_tower = NO_TOWER;
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        match char::from_u32(code as u32) {
            Some('1') => {
                self.s.cursor_active = 1;
                self.select_tool(TOWER_DART)
            }
            Some('2') => {
                self.s.cursor_active = 1;
                self.select_tool(TOWER_TACK)
            }
            Some('3') => {
                self.s.cursor_active = 1;
                self.select_tool(TOWER_ICE)
            }
            Some('4') => {
                self.s.cursor_active = 1;
                self.select_tool(TOWER_BOMB)
            }
            Some('5') => {
                self.s.cursor_active = 1;
                self.select_tool(TOWER_SUPER)
            }
            Some('f' | 'F') => {
                self.s.fast_forward ^= 1;
                true
            }
            Some('g' | 'G' | ' ') => self.start_round(),
            Some('q' | 'Q') => self.upgrade_selected(1),
            Some('e' | 'E') => self.upgrade_selected(2),
            Some('s' | 'S') => self.sell_selected(),
            _ if code == 27 => {
                self.s.build_tool = TOWER_NONE;
                self.s.selected_tower = NO_TOWER;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32 & 1) | 0x200;
        s.background(bg_key, |s| self.draw_meadow_bg(s));

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Track start/exit indicator arrows when between waves
            if self.s.wave_active == 0 && !self.over() {
                let pts = self.track();
                let (sx, sy) = (10.0, pts[0].1);
                let pulse = 0.55 + 0.45 * (self.anim_t * 4.5).sin().abs();
                s.tri((sx - 4.0, sy - 6.0), (sx - 4.0, sy + 6.0), (sx + 7.0, sy), C_GOLD, pulse);
            }

            // Frost shockwave rings
            for fw in &self.frost_waves {
                if fw.age < fw.life && fw.life > 0.0 {
                    let t = (fw.age / fw.life).clamp(0.0, 1.0);
                    let r = tween::out_quad(t) * fw.max_r;
                    let a = (1.0 - t) * 0.78;
                    s.disc(fw.x, fw.y, r, C_ICE_FROST, a * 0.28);
                    s.ring(fw.x, fw.y, r, 2.2, C_WHITE, a);
                }
            }

            // Selected tower range circle
            let sel_idx = self.s.selected_tower;
            if sel_idx >= 0 && (sel_idx as usize) < MAX_TOWERS {
                let t = self.s.towers[sel_idx as usize];
                if t.kind != TOWER_NONE {
                    s.disc(t.x, t.y, t.range, C_WHITE, 0.14);
                    s.ring(t.x, t.y, t.range, 1.1, C_WHITE, 0.65);
                    s.ring(t.x, t.y, 15.5, 1.4, C_GOLD, 0.9);
                }
            }

            // Placed towers
            for t in &self.s.towers {
                if t.kind == TOWER_NONE {
                    continue;
                }
                let kick = t.recoil * 2.2;
                let tx = t.x - t.angle.cos() * kick;
                let ty = t.y - t.angle.sin() * kick;
                Self::draw_tower_icon(s, t.kind, tx, ty, t.angle, 1.0, t.upgrade1 != 0, t.upgrade2 != 0);
                if t.upgrade1 != 0 {
                    s.disc(t.x - 9.0, t.y + 10.0, 2.2, C_GOLD, 1.0);
                }
                if t.upgrade2 != 0 {
                    s.disc(t.x + 9.0, t.y + 10.0, 2.2, C_CYAN_UI, 1.0);
                }
            }

            // Bloons
            for b in &self.s.bloons {
                if b.kind != BLOON_NONE {
                    self.draw_bloon(s, b);
                }
            }

            // Projectiles & FX
            self.draw_projs(s);
            self.fx.draw(s);
            self.popups.draw(s);

            // Placement ghost or keyboard reticle
            if self.s.build_tool != TOWER_NONE && !self.over() {
                let (gx, gy) = if self.s.cursor_active != 0 {
                    (self.s.cursor_x, self.s.cursor_y)
                } else if self.ptr_inside && self.ptr_x <= PLAY_W {
                    (self.ptr_x, self.ptr_y)
                } else {
                    (self.s.cursor_x, self.s.cursor_y)
                };
                if gx <= PLAY_W {
                    let valid = self.can_place_at(gx, gy);
                    let r = Self::tower_base_range(self.s.build_tool);
                    let col = if valid { C_WHITE } else { C_RED_UI };
                    s.disc(gx, gy, r, col, 0.16);
                    s.ring(gx, gy, r, 1.2, col, 0.72);
                    Self::draw_tower_icon(s, self.s.build_tool, gx, gy, -FRAC_PI_2, 1.0, false, false);
                    if !valid {
                        s.line(gx - 9.0, gy - 9.0, gx + 9.0, gy + 9.0, 1.6, C_RED_UI, 0.95);
                        s.line(gx + 9.0, gy - 9.0, gx - 9.0, gy + 9.0, 1.6, C_RED_UI, 0.95);
                    }
                }
            } else if self.s.cursor_active != 0 && !self.over() {
                let (cx, cy) = (self.s.cursor_x, self.s.cursor_y);
                s.ring(cx, cy, 10.0, 1.1, C_GOLD, 0.85);
                s.line(cx - 14.0, cy, cx - 6.0, cy, 0.85, C_GOLD, 0.85);
                s.line(cx + 6.0, cy, cx + 14.0, cy, 0.85, C_GOLD, 0.85);
                s.line(cx, cy - 14.0, cx, cy - 6.0, 0.85, C_GOLD, 0.85);
                s.line(cx, cy + 6.0, cx, cy + 14.0, 0.85, C_GOLD, 0.85);
            }
        });

        self.draw_sidebar(s);
    }

    fn moving(&self) -> bool {
        let wave_fx = self.frost_waves.iter().any(|fw| fw.age < fw.life);
        self.s.wave_active != 0 || self.fx.busy() || self.popups.busy() || self.shake.busy() || wave_fx
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_i = match self.hover_icon {
            Some(Icon::Go) => 1u8,
            Some(Icon::FastForward) => 2u8,
            Some(Icon::Restart) => 3u8,
            _ => 0u8,
        };
        let hov_s = self.hover_shop.unwrap_or(0) as u8;
        let hov_u = self.hover_up.unwrap_or(0) as u8;
        let flags = (u8::from(self.hover_sell)) | (u8::from(self.hover_go_btn) << 1) | (u8::from(self.ptr_inside) << 2);
        h = hash(h, &[hov_i, hov_s, hov_u, flags]);
        if self.s.build_tool != TOWER_NONE && self.ptr_inside {
            h = hash(h, &(self.ptr_x as i32).to_le_bytes());
            h = hash(h, &(self.ptr_y as i32).to_le_bytes());
        }
        h
    }

    fn score(&self) -> u32 {
        self.s.pops
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.pops)
    }

    fn over(&self) -> bool {
        self.s.lost != 0 || self.s.won != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.round as i32,
            1 => self.s.pops as i32,
            2 => self.s.lives as i32,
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
            || self.s.gameover_emitted > 1
            || self.s.won > 1
            || self.s.lost > 1
            || (self.s.won != 0 && self.s.lost != 0)
            || self.s.round == 0
            || self.s.round > MAX_ROUNDS
            || self.s.lives > MAX_LIVES_CLASSIC
            || self.s.wave_active > 1
            || self.s.fast_forward > 1
            || self.s.build_tool > TOWER_SUPER
            || self.s.cursor_active > 1
            || self.s.selected_tower < NO_TOWER
            || self.s.selected_tower >= MAX_TOWERS as i32
            || (self.s.wave_group as usize) >= WAVE_GROUPS.len()
            || self.s.wave_rem > 500
        {
            return false;
        }
        let scalars = [self.s.cursor_x, self.s.cursor_y, self.s.spawn_timer, self.s.end_round_timer];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-100.0..=STAGE_W + 100.0).contains(&self.s.cursor_x)
            || !(-100.0..=STAGE_H + 100.0).contains(&self.s.cursor_y)
            || !(-5.0..=10.0).contains(&self.s.spawn_timer)
            || !(0.0..=5.0).contains(&self.s.end_round_timer)
        {
            return false;
        }
        for t in &self.s.towers {
            if t.kind > TOWER_SUPER
                || t.upgrade1 > 1
                || t.upgrade2 > 1
                || !t.x.is_finite()
                || !t.y.is_finite()
                || !t.range.is_finite()
                || !t.cooldown.is_finite()
                || !t.angle.is_finite()
                || !t.recoil.is_finite()
            {
                return false;
            }
            if t.kind != TOWER_NONE
                && (!(0.0..=PLAY_W).contains(&t.x)
                    || !(0.0..=STAGE_H).contains(&t.y)
                    || !(10.0..=400.0).contains(&t.range)
                    || !(0.0..=20.0).contains(&t.cooldown))
            {
                return false;
            }
        }
        for b in &self.s.bloons {
            if b.kind > BLOON_CERAMIC
                || b.hp < 0
                || b.hp > 64
                || !b.dist.is_finite()
                || !b.x.is_finite()
                || !b.y.is_finite()
                || !b.freeze_timer.is_finite()
                || !b.phase.is_finite()
            {
                return false;
            }
            if b.kind != BLOON_NONE && (!(-50.0..=3000.0).contains(&b.dist) || !(0.0..=30.0).contains(&b.freeze_timer))
            {
                return false;
            }
        }
        for p in &self.s.projs {
            if p.kind > PROJ_LASER
                || p.pierce < 0
                || p.pierce > 64
                || p.dmg < 0
                || p.dmg > 32
                || p.can_pop_frozen > 1
                || p.can_pop_lead > 1
                || (p.tower_idx as usize) >= MAX_TOWERS
                || !p.x.is_finite()
                || !p.y.is_finite()
                || !p.px.is_finite()
                || !p.py.is_finite()
                || !p.vx.is_finite()
                || !p.vy.is_finite()
                || !p.dist_left.is_finite()
                || !p.blast_r.is_finite()
            {
                return false;
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.frost_waves = [FrostWave::default(); 12];
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_up = None;
        self.hover_sell = false;
        self.hover_go_btn = false;
        self.ptr_inside = false;
        true
    }
}

wg::game!(BalloonTd);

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
    fn init_and_classic_vs_hard_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(640, 480);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 40);
        assert_eq!(wg_stat(3), -1);
        assert_eq!(WG_GAME.get().game.s.money, 650);

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 25);
        assert_eq!(WG_GAME.get().game.s.money, 550);
    }

    #[test]
    fn tower_placement_off_track_vs_on_track_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(640, 480);

        // Select Dart Monkey via key '1'
        assert_eq!(wg_key('1' as i32), 1);
        // Attempt to place directly onto Classic road at (180, 86) -> must be rejected
        wg_mouse(180, 86, 1);
        wg_frame(0, 16);
        wg_mouse(180, 86, 0);
        assert_eq!(WG_GAME.get().game.s.money, 650, "on-track placement must be rejected");
        assert_eq!(WG_GAME.get().game.s.towers[0].kind, TOWER_NONE);

        // Place cleanly inside central pocket (180, 180) -> succeeds!
        wg_mouse(180, 180, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(180, 180, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.money, 400);
        assert_eq!(WG_GAME.get().game.s.towers[0].kind, TOWER_DART);

        // Select Tack Shooter ('2') and try overlapping the same spot -> rejected!
        assert_eq!(wg_key('2' as i32), 1);
        wg_mouse(185, 182, 1);
        wg_frame(0, 16);
        wg_mouse(185, 182, 0);
        assert_eq!(WG_GAME.get().game.s.money, 400);

        // Place Tack Shooter nearby at (180, 220) -> succeeds!
        wg_mouse(180, 220, 1);
        wg_frame(0, 16);
        wg_mouse(180, 220, 0);
        assert_eq!(WG_GAME.get().game.s.money, 40);
        assert_eq!(WG_GAME.get().game.s.towers[1].kind, TOWER_TACK);

        // Sell selected Tack Shooter via key 's' -> +80% of 360 = +288 -> $328
        assert_eq!(wg_key('s' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.money, 328);
        assert_eq!(WG_GAME.get().game.s.towers[1].kind, TOWER_NONE);
    }

    #[test]
    fn dart_tack_ice_bomb_combat_and_layered_popping() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(11);
        wg_resize(640, 480);

        {
            let g = &mut WG_GAME.get().game;
            g.s.money = 5000;
            g.s.fast_forward = 1;
            assert!(g.place_tower(TOWER_DART, 180.0, 180.0));
            assert!(g.upgrade_selected(1)); // Piercing Darts
            assert!(g.upgrade_selected(2)); // Long Range
            assert!(g.place_tower(TOWER_TACK, 180.0, 232.0));
            assert!(g.place_tower(TOWER_ICE, 70.0, 165.0));
            assert!(g.place_tower(TOWER_BOMB, 68.0, 250.0));
            assert!(g.place_tower(TOWER_DART, 240.0, 345.0));
            assert!(g.place_tower(TOWER_DART, 396.0, 260.0));

            // Spawn Black (Bomb-immune) & White (Ice-immune) & Lead (Sharp-immune) + Blue bloons
            g.s.wave_active = 1;
            g.s.wave_rem = 0;
            assert!(g.spawn_bloon(BLOON_BLACK, 80.0, 0));
            assert!(g.spawn_bloon(BLOON_WHITE, 120.0, 0));
            assert!(g.spawn_bloon(BLOON_LEAD, 60.0, 0));
            assert!(g.spawn_bloon(BLOON_BLUE, 150.0, 0));
        }

        let mut saw_freeze = false;
        let mut saw_level = false;
        for _ in 0..900 {
            let ev = wg_frame(0, 25);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                saw_level = true;
            }
            let g = &WG_GAME.get().game;
            if g.s.bloons.iter().any(|b| b.kind != BLOON_NONE && b.freeze_timer > 0.0) {
                saw_freeze = true;
            }
            if g.s.round > 1 {
                break;
            }
        }
        assert!(saw_freeze, "Ice Tower should freeze nearby non-White bloons");
        assert!(saw_level, "EV_LEVEL should emit when round clears");
        assert!(wg_stat(1) >= 24, "Expected layered popping of Black/White/Lead/Blue (got {})", wg_stat(1));
        assert_eq!(wg_stat(0), 2, "Round 1 should complete and advance to Round 2");
        assert_eq!(wg_stat(2), 40, "All bloons should be popped with 0 leaks");
    }

    #[test]
    fn round_30_win_and_zero_lives_gameover_emitted_once() {
        let _g = lock_wg();
        // Part A: Zero lives -> EV_GAMEOVER | EV_LOSE emitted exactly once
        wg_option(0, 1); // Hard (25 lives, fast bloons)
        wg_init(19);
        wg_resize(640, 480);
        {
            let g = &mut WG_GAME.get().game;
            g.s.round = 20; // Fast yellows & blacks with no towers
            g.s.fast_forward = 1;
        }
        assert_ne!(wg_frame(wg::A as i32, 25) & wg::EV_BLIP as i32, 0);

        let expected_lose = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut lose_hits = 0;
        for _ in 0..500 {
            let ev = wg_frame(0, 50);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev, expected_lose);
                lose_hits += 1;
            }
        }
        assert_eq!(lose_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(2), 0);
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 25), 0);
        }

        // Part B: Clearing Round 30 -> EV_WIN | EV_GAMEOVER emitted exactly once
        wg_option(0, 0);
        wg_init(77);
        wg_resize(640, 480);
        {
            let g = &mut WG_GAME.get().game;
            g.s.round = 30;
            g.s.money = 30000;
            g.s.fast_forward = 1;
            assert!(g.place_tower(TOWER_SUPER, 180.0, 180.0));
            assert!(g.upgrade_selected(1));
            assert!(g.upgrade_selected(2));
            assert!(g.place_tower(TOWER_SUPER, 302.0, 290.0));
            assert!(g.upgrade_selected(1));
            assert!(g.upgrade_selected(2));
            assert!(g.place_tower(TOWER_SUPER, 240.0, 345.0));
            assert!(g.upgrade_selected(1));
            assert!(g.upgrade_selected(2));
            assert!(g.place_tower(TOWER_BOMB, 66.0, 165.0));
            assert!(g.upgrade_selected(1));
            assert!(g.place_tower(TOWER_BOMB, 396.0, 260.0));
            assert!(g.upgrade_selected(1));
        }

        // Start Round 30 via Icon::Go button click (center ~546, 26)
        wg_mouse(546, 26, 1);
        wg_frame(0, 16);
        wg_mouse(546, 26, 0);

        let win_mask = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        let mut win_hits = 0;
        for _ in 0..1200 {
            let ev = wg_frame(0, 25);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev & win_mask, win_mask);
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1, "expected exactly one Round 30 EV_WIN | EV_GAMEOVER");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), 30);
        for _ in 0..20 {
            assert_eq!(wg_frame(0, 25), 0);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(640, 480);

        // Select Dart Monkey, place at cursor (180, 180), release A, upgrade with A, then move cursor off-tower & start Round 1
        assert_eq!(wg_key('1' as i32), 1);
        assert_ne!(wg_frame(wg::A as i32, 16) & wg::EV_BLIP as i32, 0); // place Dart ($250)
        wg_frame(0, 16); // release A
        assert_ne!(wg_frame(wg::A as i32, 16) & wg::EV_BLIP as i32, 0); // upgrade Piercing Darts ($210)
        wg_frame(0, 16); // release A
        assert_eq!(WG_GAME.get().game.s.towers[0].upgrade1, 1);
        for _ in 0..8 {
            wg_frame(wg::RIGHT as i32, 20);
        }
        assert_ne!(wg_frame(wg::A as i32, 16) & wg::EV_BLIP as i32, 0); // start Round 1
        for _ in 0..220 {
            wg_frame(0, 25);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "Save size {sz} must be < 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_pops = wg_score();
        let saved_round = wg_stat(0);
        assert!(saved_pops > 0);

        for _ in 0..120 {
            wg_frame(0, 25);
        }
        assert!(wg_score() != saved_pops || wg_stat(0) != saved_round);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_pops);
        assert_eq!(wg_stat(0), saved_round);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        assert_eq!(wg_key('1' as i32), 1);
        wg_frame(wg::A as i32, 16); // place Dart
        assert_eq!(wg_key('g' as i32), 1); // start Round 1
        for _ in 0..80 {
            wg_frame(0, 25);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 18, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 18, "portrait had only {port_colors} colors");
    }
}
