//! Desktop Tower Defense (`field-td`) — native `wasmgame-wg` port decoded from
//! `DesktopTowerDefence.swf` (`flash/decoded/field-td/meta.json`, stage `700x500` @ 32 fps).
//!
//! Decoded ActionScript references and authentic gameplay mechanics:
//! - `frame_5/DoAction.as`: stage `700x500`, `SetMap` grid with dual crossing entrances
//!   (West->East and North->South portals), keyboard shortcuts `1..=6`, `Space`, `N`, `U`, `S`, `0/Esc`.
//! - `scripts/__Packages/Game.as` & `FloodPath.as`:
//!   - Dual-portal flow-field pathfinding (`bfs_flow` + `flow_step` for horizontal `flow_h`
//!     and vertical `flow_v` routes) with authentic anti-blocking validation before placing
//!     any tower so neither portal route nor any active ground creep can ever be trapped.
//!   - 6 authentic towers (`Pellet` $5, `Squirt` $15, `Dart` $40, `Swarm` $80, `Frost` $60,
//!     `Bash` $70) with 6 upgrade levels (up to 5 pips), targeting modes (`First`, `Strong`,
//!     `Closest`, `Weakest`), and 75% sell refunds.
//!   - 30 escalating waves (`Normal`, `Group`, `Fast`, `Immune`, `Spawn` splitters, `Flying`
//!     ignoring maze walls straight across desk, and `Boss`), early-wave send gold bonus
//!     + 5% bank interest, 20 lives, and `Easy` / `Normal` / `Hard` difficulty scaling.
//! - `scripts/__Packages/Tower.as`, `Creep.as`, `Shot.as`:
//!   - Rotating turrets, recoil/slam animation, `Dart` piercing sniper bolts, `Swarm` quad
//!     homing anti-air missiles, `Frost` AoE slow (`slow_ms`), `Bash` seismic stun shockwaves,
//!     and `Spawn` creeps splitting into two fast children on death.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::grid::{bfs_flow, flow_step};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, KeyRepeat, Plain, Pointer, Rect, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4654_4401;

const STAGE_W: f32 = 700.0;
const STAGE_H: f32 = 500.0;

const COLS: usize = 26;
const ROWS: usize = 20;
const CELLS: usize = COLS * ROWS;
const CELL: f32 = 19.0;
const GRID_X: f32 = 24.0;
const GRID_Y: f32 = 54.0;
const GRID_W: f32 = COLS as f32 * CELL; // 494.0
const GRID_H: f32 = ROWS as f32 * CELL; // 380.0

// Symmetric 4-cell entrance/exit portals on outer desk borders
const PORTAL_Y0: usize = 8;
const PORTAL_Y1: usize = 11;
const PORTAL_X0: usize = 11;
const PORTAL_X1: usize = 14;

const GOALS_H: [(usize, usize); 4] = [(COLS - 1, 8), (COLS - 1, 9), (COLS - 1, 10), (COLS - 1, 11)];
const GOALS_V: [(usize, usize); 4] = [(11, ROWS - 1), (12, ROWS - 1), (13, ROWS - 1), (14, ROWS - 1)];

const CELL_EMPTY: u8 = 0;
const CELL_WALL: u8 = 1;
const CELL_PORTAL: u8 = 2;
const CELL_TOWER: u8 = 3;

const MAX_WAVES: u32 = 30;
const MAX_LIVES: u32 = 20;
const MAX_TOWERS: usize = 128;
const MAX_CREEPS: usize = 128;
const MAX_SHOTS: usize = 128;
const MAX_RINGS: usize = 24;
const MAX_SPAWNERS: usize = 8;
const NO_IDX: u32 = u32::MAX;

const PHASE_PLAYING: u32 = 0;
const PHASE_WON: u32 = 1;
const PHASE_LOST: u32 = 2;

const TOWER_PELLET: u32 = 0;
const TOWER_SQUIRT: u32 = 1;
const TOWER_DART: u32 = 2;
const TOWER_SWARM: u32 = 3;
const TOWER_FROST: u32 = 4;
const TOWER_BASH: u32 = 5;
const NUM_TOWERS: usize = 6;
const MAX_TOWER_LVL: u32 = 6;

const TARGET_FIRST: u32 = 0;
const TARGET_STRONG: u32 = 1;
const TARGET_CLOSE: u32 = 2;
const TARGET_WEAK: u32 = 3;

const CREEP_NORMAL: u32 = 0;
const CREEP_GROUP: u32 = 1;
const CREEP_FAST: u32 = 2;
const CREEP_IMMUNE: u32 = 3;
const CREEP_SPAWN: u32 = 4;
const CREEP_FLYING: u32 = 5;
const CREEP_BOSS: u32 = 6;

const HUD_RIGHT: f32 = 690.0;
const HUD_BTN_Y: f32 = 26.0;

// Desktop stationery, graph paper, and DTD 1.5 palette anchored to meta.json
const C_DESK_DARK: u32 = hex(0x523620);
const C_DESK_MID: u32 = hex(0x6e4a2e);
const C_DESK_GRAIN: u32 = hex(0x82593a);
const C_PAPER: u32 = hex(0xfbf8ef);
const C_PAPER_EDGE: u32 = hex(0xd9cfb8);
const C_PAPER_SHADOW: u32 = hex(0x28180d);
const C_GRID_MINOR: u32 = hex(0xd5e4ef);
const C_GRID_MAJOR: u32 = hex(0xa8c2d8);
const C_MARGIN_PINK: u32 = hex(0xe79ca2);
const C_WALL_DARK: u32 = hex(0x262a33);
const C_WALL_MID: u32 = hex(0x3a404d);
const C_WALL_LINE: u32 = hex(0x14171d);
const C_PORTAL_IN: u32 = hex(0x009100);
const C_PORTAL_IN_LT: u32 = hex(0x3bd14f);
const C_PORTAL_OUT: u32 = hex(0xe5483b);
const C_COFFEE: u32 = hex(0xb38353);
const C_PENCIL_YELLOW: u32 = hex(0xf6b93b);
const C_PENCIL_WOOD: u32 = hex(0xebc699);
const C_ERASER_PINK: u32 = hex(0xec8695);

const C_STICKY_YEL: u32 = hex(0xfff08a);
const C_STICKY_YEL_DK: u32 = hex(0xe4cc54);
const C_CARD_BG: u32 = hex(0xfffdf7);
const C_CARD_LINE: u32 = hex(0xb9b19f);
const C_HUD_BG: u32 = hex(0x1f2530);
const C_HUD_BORDER: u32 = hex(0x4b586e);
const C_INK: u32 = hex(0x1c212b);
const C_INK_SOFT: u32 = hex(0x535d6e);
const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffc928);
const C_AMBER: u32 = hex(0xff9900);
const C_ORANGE: u32 = hex(0xff6600);
const C_RED: u32 = hex(0xe03c31);
const C_GREEN: u32 = hex(0x1fa34a);
const C_BLUE: u32 = hex(0x1e78e6);
const C_CYAN: u32 = hex(0x00bcd4);
const C_FROST_LT: u32 = hex(0xb2f2ff);
const C_STEEL: u32 = hex(0x636e7b);
const C_STEEL_LT: u32 = hex(0x9aa5b4);

struct TowerSpec {
    name: &'static str,
    short: &'static str,
    tag: &'static str,
    costs: [u32; 6],   // [build, upg2, upg3, upg4, upg5, upg6]
    damages: [f32; 6], // dmg per level
    ranges: [f32; 6],
    cooldowns: [i32; 6], // ms
    splashes: [f32; 6],
    slow_pcts: [f32; 6],
    stun_chances: [f32; 6],
    color: u32,
    accent: u32,
}

const TOWER_SPECS: [TowerSpec; NUM_TOWERS] = [
    // 1: Pellet ($5) - cheap rapid single-shot mazing staple
    TowerSpec {
        name: "Pellet",
        short: "PELLET",
        tag: "Rapid Shot",
        costs: [5, 10, 20, 40, 80, 160],
        damages: [11.0, 24.0, 52.0, 110.0, 230.0, 520.0],
        ranges: [66.0, 68.0, 70.0, 72.0, 76.0, 138.0],
        cooldowns: [620, 590, 560, 530, 500, 660],
        splashes: [0.0; 6],
        slow_pcts: [0.0; 6],
        stun_chances: [0.0; 6],
        color: hex(0x55606e),
        accent: hex(0x9aa6b4),
    },
    // 2: Squirt ($15) - medium splash water-gun turret
    TowerSpec {
        name: "Squirt",
        short: "SQUIRT",
        tag: "Water Splash",
        costs: [15, 25, 45, 85, 150, 280],
        damages: [9.0, 19.0, 38.0, 76.0, 152.0, 320.0],
        ranges: [74.0, 76.0, 80.0, 84.0, 88.0, 98.0],
        cooldowns: [380, 360, 340, 320, 290, 240],
        splashes: [24.0, 26.0, 29.0, 32.0, 36.0, 42.0],
        slow_pcts: [0.0; 6],
        stun_chances: [0.0; 6],
        color: hex(0x1d75d8),
        accent: hex(0x4fc3f7),
    },
    // 3: Dart ($40) - long-range sniper piercing turret
    TowerSpec {
        name: "Dart",
        short: "DART",
        tag: "Sniper Pierce",
        costs: [40, 55, 95, 165, 275, 440],
        damages: [36.0, 72.0, 145.0, 290.0, 560.0, 1080.0],
        ranges: [126.0, 136.0, 146.0, 158.0, 170.0, 192.0],
        cooldowns: [1240, 1180, 1120, 1060, 980, 880],
        splashes: [0.0; 6],
        slow_pcts: [0.0; 6],
        stun_chances: [0.0; 6],
        color: hex(0x2d7d3a),
        accent: hex(0x66bb6a),
    },
    // 4: Swarm ($80) - anti-air + homing multi-missile launcher
    TowerSpec {
        name: "Swarm",
        short: "SWARM",
        tag: "x4 AA Homing",
        costs: [80, 100, 150, 230, 350, 540],
        damages: [24.0, 46.0, 90.0, 175.0, 340.0, 620.0],
        ranges: [96.0, 102.0, 108.0, 114.0, 122.0, 134.0],
        cooldowns: [860, 820, 780, 740, 700, 620],
        splashes: [14.0, 16.0, 18.0, 22.0, 26.0, 32.0],
        slow_pcts: [0.0; 6],
        stun_chances: [0.0; 6],
        color: hex(0xe86c00),
        accent: hex(0xffb74d),
    },
    // 5: Frost ($60) - AoE frost slow tower
    TowerSpec {
        name: "Frost",
        short: "FROST",
        tag: "AoE Chill",
        costs: [60, 75, 105, 145, 200, 290],
        damages: [14.0, 24.0, 40.0, 65.0, 105.0, 180.0],
        ranges: [72.0, 75.0, 78.0, 82.0, 88.0, 98.0],
        cooldowns: [1040, 1000, 960, 920, 880, 800],
        splashes: [40.0, 44.0, 48.0, 52.0, 58.0, 66.0],
        slow_pcts: [0.35, 0.42, 0.48, 0.54, 0.60, 0.65],
        stun_chances: [0.0; 6],
        color: hex(0x0097a7),
        accent: hex(0x80deea),
    },
    // 6: Bash ($70) - heavy stun/shockwave hammer tower
    TowerSpec {
        name: "Bash",
        short: "BASH",
        tag: "Shock Stun",
        costs: [70, 85, 130, 200, 310, 480],
        damages: [34.0, 65.0, 120.0, 220.0, 400.0, 740.0],
        ranges: [54.0, 56.0, 60.0, 64.0, 68.0, 76.0],
        cooldowns: [1340, 1280, 1220, 1150, 1080, 940],
        splashes: [54.0, 56.0, 60.0, 64.0, 68.0, 76.0],
        slow_pcts: [0.0; 6],
        stun_chances: [0.25, 0.30, 0.36, 0.42, 0.48, 0.55],
        color: hex(0xb72828),
        accent: hex(0xffca28),
    },
];

struct WaveTemplate {
    kind: u32,
    count: u32,
    hp_mult: f32,
    speed: f32,
    interval_ms: i32,
    bounty_mult: f32,
}

fn wave_template(wave: u32) -> WaveTemplate {
    match wave {
        // Boss milestones (waves 8, 16, 24, 30)
        8 => {
            WaveTemplate { kind: CREEP_BOSS, count: 1, hp_mult: 11.0, speed: 30.0, interval_ms: 900, bounty_mult: 12.0 }
        }
        16 => WaveTemplate {
            kind: CREEP_BOSS,
            count: 2,
            hp_mult: 10.5,
            speed: 31.0,
            interval_ms: 1400,
            bounty_mult: 10.0,
        },
        24 => WaveTemplate {
            kind: CREEP_BOSS,
            count: 2,
            hp_mult: 12.5,
            speed: 32.0,
            interval_ms: 1400,
            bounty_mult: 12.0,
        },
        30 => WaveTemplate {
            kind: CREEP_BOSS,
            count: 3,
            hp_mult: 14.0,
            speed: 33.0,
            interval_ms: 1300,
            bounty_mult: 14.0,
        },
        // 7-wave repeating DTD cycle across waves 1..29
        _ => {
            let phase = (wave - 1) % 7;
            match phase {
                0 => WaveTemplate {
                    kind: CREEP_NORMAL,
                    count: 10,
                    hp_mult: 1.0,
                    speed: 44.0,
                    interval_ms: 620,
                    bounty_mult: 1.0,
                },
                1 => WaveTemplate {
                    kind: CREEP_GROUP,
                    count: 16,
                    hp_mult: 0.78,
                    speed: 44.0,
                    interval_ms: 280,
                    bounty_mult: 0.75,
                },
                2 => WaveTemplate {
                    kind: CREEP_FAST,
                    count: 10,
                    hp_mult: 0.92,
                    speed: 70.0,
                    interval_ms: 560,
                    bounty_mult: 1.1,
                },
                3 => WaveTemplate {
                    kind: CREEP_IMMUNE,
                    count: 8,
                    hp_mult: 1.45,
                    speed: 38.0,
                    interval_ms: 720,
                    bounty_mult: 1.35,
                },
                4 => WaveTemplate {
                    kind: CREEP_SPAWN,
                    count: 6,
                    hp_mult: 1.65,
                    speed: 40.0,
                    interval_ms: 820,
                    bounty_mult: 1.6,
                },
                5 => WaveTemplate {
                    kind: CREEP_FLYING,
                    count: 10,
                    hp_mult: 1.10,
                    speed: 48.0,
                    interval_ms: 600,
                    bounty_mult: 1.2,
                },
                _ => WaveTemplate {
                    kind: CREEP_NORMAL,
                    count: 12,
                    hp_mult: 1.25,
                    speed: 48.0,
                    interval_ms: 520,
                    bounty_mult: 1.1,
                },
            }
        }
    }
}

fn creep_kind_label(kind: u32) -> &'static str {
    match kind {
        CREEP_NORMAL => "NORMAL",
        CREEP_GROUP => "GROUP",
        CREEP_FAST => "FAST",
        CREEP_IMMUNE => "IMMUNE",
        CREEP_SPAWN => "SPAWN",
        CREEP_FLYING => "FLYING",
        CREEP_BOSS => "BOSS",
        _ => "NORMAL",
    }
}

fn creep_kind_color(kind: u32) -> u32 {
    match kind {
        CREEP_NORMAL => hex(0x363e4a),
        CREEP_GROUP => hex(0x1f82c4),
        CREEP_FAST => hex(0xd94132),
        CREEP_IMMUNE => hex(0x8833cc),
        CREEP_SPAWN => hex(0x1b9646),
        CREEP_FLYING => hex(0xe39b18),
        CREEP_BOSS => hex(0x9b182e),
        _ => hex(0x363e4a),
    }
}

fn target_mode_label(mode: u32) -> &'static str {
    match mode {
        TARGET_FIRST => "First",
        TARGET_STRONG => "Strong",
        TARGET_CLOSE => "Closest",
        TARGET_WEAK => "Weakest",
        _ => "First",
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Tower {
    pub gx: u32,
    pub gy: u32,
    pub kind: u32,
    pub level: u32,
    pub target_mode: u32,
    pub invested: u32,
    pub cooldown_ms: i32,
    pub aim_angle: f32,
    pub recoil: f32,
    pub active: u32,
}
unsafe impl Plain for Tower {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Creep {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub slow_factor: f32,
    pub slow_ms: i32,
    pub stun_ms: i32,
    pub hit_flash_ms: i32,
    pub next_gx: u32,
    pub next_gy: u32,
    pub lane: u32,
    pub kind: u32,
    pub wave: u32,
    pub bounty: u32,
    pub flying: u32,
    pub immune: u32,
    pub split_gen: u32,
    pub exiting: u32,
    pub active: u32,
}
unsafe impl Plain for Creep {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub tx: f32,
    pub ty: f32,
    pub speed: f32,
    pub damage: f32,
    pub splash: f32,
    pub slow_pct: f32,
    pub kind: u32,
    pub target_idx: u32,
    pub target_id: u32,
    pub last_hit_id: u32,
    pub pierce_left: u32,
    pub dist_left: f32,
    pub active: u32,
}
unsafe impl Plain for Shot {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ShockRing {
    pub x: f32,
    pub y: f32,
    pub r_max: f32,
    pub age_ms: i32,
    pub life_ms: i32,
    pub color: u32,
    pub active: u32,
}
unsafe impl Plain for ShockRing {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct WaveSpawner {
    pub wave: u32,
    pub remaining: u32,
    pub spawned: u32,
    pub timer_ms: i32,
    pub interval_ms: i32,
    pub active: u32,
}
unsafe impl Plain for WaveSpawner {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub gold: u32,
    pub lives: u32,
    pub wave: u32,
    pub kills: u32,
    pub phase: u32,
    pub paused: u32,
    pub fast_forward: u32,
    pub elapsed_ms: i32,
    pub wave_timer_ms: i32,
    pub gameover_emitted: u32,
    pub next_creep_id: u32,
    pub shop_sel: u32,
    pub sel_tower: u32,
    pub cursor_x: u32,
    pub cursor_y: u32,
    pub cursor_active: u32,
    pub block_gx: u32,
    pub block_gy: u32,
    pub block_flash_ms: i32,
    pub key_repeat: KeyRepeat,
    pub cells: [u8; CELLS],
    pub towers: [Tower; MAX_TOWERS],
    pub creeps: [Creep; MAX_CREEPS],
    pub shots: [Shot; MAX_SHOTS],
    pub rings: [ShockRing; MAX_RINGS],
    pub spawners: [WaveSpawner; MAX_SPAWNERS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [1; 1],
            rng: Rng::new(1),
            best: 0,
            score: 0,
            gold: 80,
            lives: MAX_LIVES,
            wave: 0,
            kills: 0,
            phase: PHASE_PLAYING,
            paused: 0,
            fast_forward: 0,
            elapsed_ms: 0,
            wave_timer_ms: 6000,
            gameover_emitted: 0,
            next_creep_id: 1,
            shop_sel: 0,
            sel_tower: NO_IDX,
            cursor_x: 6,
            cursor_y: 6,
            cursor_active: 0,
            block_gx: 0,
            block_gy: 0,
            block_flash_ms: 0,
            key_repeat: KeyRepeat(0),
            cells: [CELL_EMPTY; CELLS],
            towers: [Tower::default(); MAX_TOWERS],
            creeps: [Creep::default(); MAX_CREEPS],
            shots: [Shot::default(); MAX_SHOTS],
            rings: [ShockRing::default(); MAX_RINGS],
            spawners: [WaveSpawner::default(); MAX_SPAWNERS],
        }
    }
}

pub struct FieldTd {
    s: Save,
    flow_h: [i32; CELLS],
    flow_v: [i32; CELLS],
    fx: Particles<160>,
    popups: Popups<16>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_shop: Option<usize>,
    hover_send: bool,
    hover_cell: Option<(usize, usize)>,
    hover_btn: u8,
    anim_phase: f32,
    key_events: u32,
}

impl Default for FieldTd {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn is_portal_h(x: usize, y: usize) -> bool {
    (x == 0 || x == COLS - 1) && (PORTAL_Y0..=PORTAL_Y1).contains(&y)
}

#[inline]
fn is_portal_v(x: usize, y: usize) -> bool {
    (y == 0 || y == ROWS - 1) && (PORTAL_X0..=PORTAL_X1).contains(&x)
}

#[inline]
fn is_interior(x: usize, y: usize) -> bool {
    x >= 1 && x < COLS - 1 && y >= 1 && y < ROWS - 1
}

#[inline]
fn base_cell_kind(x: usize, y: usize) -> u8 {
    if is_portal_h(x, y) || is_portal_v(x, y) {
        CELL_PORTAL
    } else if x == 0 || x == COLS - 1 || y == 0 || y == ROWS - 1 {
        CELL_WALL
    } else {
        CELL_EMPTY
    }
}

#[inline]
fn cell_center(gx: usize, gy: usize) -> (f32, f32) {
    (GRID_X + (gx as f32 + 0.5) * CELL, GRID_Y + (gy as f32 + 0.5) * CELL)
}

#[inline]
fn point_to_cell(px: f32, py: f32) -> Option<(usize, usize)> {
    if px < GRID_X || px >= GRID_X + GRID_W || py < GRID_Y || py >= GRID_Y + GRID_H {
        return None;
    }
    let gx = ((px - GRID_X) / CELL).floor() as isize;
    let gy = ((py - GRID_Y) / CELL).floor() as isize;
    if gx >= 0 && gx < COLS as isize && gy >= 0 && gy < ROWS as isize {
        Some((gx as usize, gy as usize))
    } else {
        None
    }
}

impl FieldTd {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Go, Icon::FastForward, Icon::Pause, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn shop_rect(slot: usize) -> Rect {
        Rect::new(24.0 + slot as f32 * 83.0, 444.0, 78.0, 50.0)
    }

    fn send_rect() -> Rect {
        Rect::new(528.0, 444.0, 162.0, 50.0)
    }

    fn target_btn_rect() -> Rect {
        Rect::new(536.0, 274.0, 146.0, 22.0)
    }

    fn upgrade_btn_rect() -> Rect {
        Rect::new(536.0, 302.0, 146.0, 26.0)
    }

    fn sell_btn_rect() -> Rect {
        Rect::new(536.0, 333.0, 146.0, 24.0)
    }

    fn starting_gold(&self) -> u32 {
        match self.s.opt[0] {
            0 => 100,
            2 => 65,
            _ => 80,
        }
    }

    fn hp_difficulty_mult(&self) -> f32 {
        match self.s.opt[0] {
            0 => 0.75,
            2 => 1.35,
            _ => 1.0,
        }
    }

    fn bounty_difficulty_mult(&self) -> f32 {
        match self.s.opt[0] {
            0 => 1.25,
            _ => 1.0,
        }
    }

    fn inter_wave_ms(&self) -> i32 {
        match self.s.opt[0] {
            0 => 18_000,
            2 => 13_000,
            _ => 15_000,
        }
    }

    fn difficulty_label(&self) -> &'static str {
        match self.s.opt[0] {
            0 => "EASY",
            2 => "HARD",
            _ => "NORMAL",
        }
    }

    fn compute_flow_h(cells: &[u8; CELLS], extra_block: Option<(usize, usize)>, out: &mut [i32; CELLS]) {
        bfs_flow(
            COLS,
            ROWS,
            |x, y| {
                if extra_block == Some((x, y)) || y == 0 || y == ROWS - 1 {
                    return true;
                }
                let c = cells[y * COLS + x];
                c == CELL_WALL || c == CELL_TOWER
            },
            &GOALS_H,
            out,
        );
    }

    fn compute_flow_v(cells: &[u8; CELLS], extra_block: Option<(usize, usize)>, out: &mut [i32; CELLS]) {
        bfs_flow(
            COLS,
            ROWS,
            |x, y| {
                if extra_block == Some((x, y)) || x == 0 || x == COLS - 1 {
                    return true;
                }
                let c = cells[y * COLS + x];
                c == CELL_WALL || c == CELL_TOWER
            },
            &GOALS_V,
            out,
        );
    }

    fn rebuild_flows(&mut self) {
        Self::compute_flow_h(&self.s.cells, None, &mut self.flow_h);
        Self::compute_flow_v(&self.s.cells, None, &mut self.flow_v);
    }

    fn flows_valid(flow_h: &[i32; CELLS], flow_v: &[i32; CELLS]) -> bool {
        for y in PORTAL_Y0..=PORTAL_Y1 {
            if flow_h[y * COLS] < 0 {
                return false;
            }
        }
        for x in PORTAL_X0..=PORTAL_X1 {
            if flow_v[x] < 0 {
                return false;
            }
        }
        true
    }

    fn can_place_without_blocking(&self, gx: usize, gy: usize) -> bool {
        if !is_interior(gx, gy) || self.s.cells[gy * COLS + gx] != CELL_EMPTY {
            return false;
        }
        // Never drop a tower directly on top of a ground creep or its target cell
        for c in &self.s.creeps {
            if c.active == 0 || c.flying != 0 {
                continue;
            }
            if c.next_gx as usize == gx && c.next_gy as usize == gy {
                return false;
            }
            if let Some((cx, cy)) = point_to_cell(c.x, c.y) {
                if cx == gx && cy == gy {
                    return false;
                }
            }
        }

        let mut tmp_h = [0i32; CELLS];
        let mut tmp_v = [0i32; CELLS];
        Self::compute_flow_h(&self.s.cells, Some((gx, gy)), &mut tmp_h);
        Self::compute_flow_v(&self.s.cells, Some((gx, gy)), &mut tmp_v);
        if !Self::flows_valid(&tmp_h, &tmp_v) {
            return false;
        }

        // Ensure every active ground creep retains an unblocked route from its cell/target
        for c in &self.s.creeps {
            if c.active == 0 || c.flying != 0 || c.exiting != 0 {
                continue;
            }
            let flow = if c.lane == 0 { &tmp_h } else { &tmp_v };
            let nx = c.next_gx as usize;
            let ny = c.next_gy as usize;
            if nx >= COLS || ny >= ROWS || flow[ny * COLS + nx] < 0 {
                return false;
            }
            if let Some((cx, cy)) = point_to_cell(c.x, c.y) {
                if flow[cy * COLS + cx] < 0 {
                    return false;
                }
            }
        }
        true
    }

    fn tower_at(&self, gx: usize, gy: usize) -> Option<usize> {
        self.s.towers.iter().position(|t| t.active != 0 && t.gx as usize == gx && t.gy as usize == gy)
    }

    fn try_place_tower(&mut self, gx: usize, gy: usize, kind: usize) -> u32 {
        if self.s.phase != PHASE_PLAYING || kind >= NUM_TOWERS {
            return 0;
        }
        if !is_interior(gx, gy) || self.s.cells[gy * COLS + gx] != CELL_EMPTY {
            return 0;
        }
        let spec = &TOWER_SPECS[kind];
        let cost = spec.costs[0];
        let (cx, cy) = cell_center(gx, gy);
        if self.s.gold < cost {
            self.popups.push(&format!("NEED ${}", cost), cx, cy - 8.0, 10.5, C_AMBER, 850);
            return wg::EV_HIT;
        }
        if !self.can_place_without_blocking(gx, gy) {
            self.s.block_gx = gx as u32;
            self.s.block_gy = gy as u32;
            self.s.block_flash_ms = 600;
            self.popups.push("BLOCKED!", cx, cy - 10.0, 12.0, C_RED, 950);
            self.shake.trigger(2.6, 160);
            return wg::EV_HIT;
        }
        let Some(slot) = self.s.towers.iter().position(|t| t.active == 0) else {
            self.popups.push("MAX TOWERS", cx, cy - 10.0, 10.5, C_RED, 850);
            return wg::EV_HIT;
        };

        self.s.gold -= cost;
        self.s.cells[gy * COLS + gx] = CELL_TOWER;
        self.s.towers[slot] = Tower {
            gx: gx as u32,
            gy: gy as u32,
            kind: kind as u32,
            level: 1,
            target_mode: TARGET_FIRST,
            invested: cost,
            cooldown_ms: 0,
            aim_angle: -PI * 0.5,
            recoil: 0.4,
            active: 1,
        };
        self.rebuild_flows();
        self.fx.burst(&mut self.s.rng, cx, cy, 10, 65.0, 3.0, 320, spec.accent, 20.0);
        self.popups.push(spec.short, cx, cy - 8.0, 9.5, spec.color, 650);
        wg::EV_BLIP
    }

    fn upgrade_selected_tower(&mut self) -> u32 {
        if self.s.phase != PHASE_PLAYING {
            return 0;
        }
        let idx = self.s.sel_tower as usize;
        if self.s.sel_tower == NO_IDX || idx >= MAX_TOWERS || self.s.towers[idx].active == 0 {
            return 0;
        }
        let t = self.s.towers[idx];
        if t.level >= MAX_TOWER_LVL {
            return wg::EV_HIT;
        }
        let spec = &TOWER_SPECS[t.kind as usize];
        let upg_cost = spec.costs[t.level as usize];
        let (cx, cy) = cell_center(t.gx as usize, t.gy as usize);
        if self.s.gold < upg_cost {
            self.popups.push(&format!("NEED ${}", upg_cost), cx, cy - 10.0, 10.5, C_AMBER, 800);
            return wg::EV_HIT;
        }
        self.s.gold -= upg_cost;
        self.s.towers[idx].level += 1;
        self.s.towers[idx].invested += upg_cost;
        self.s.towers[idx].recoil = 0.7;
        self.fx.burst(&mut self.s.rng, cx, cy, 14, 82.0, 3.4, 380, C_GOLD, 10.0);
        self.popups.push(&format!("LV {}!", self.s.towers[idx].level), cx, cy - 12.0, 11.0, C_GOLD, 800);
        wg::EV_BLIP
    }

    fn sell_selected_tower(&mut self) -> u32 {
        if self.s.phase != PHASE_PLAYING {
            return 0;
        }
        let idx = self.s.sel_tower as usize;
        if self.s.sel_tower == NO_IDX || idx >= MAX_TOWERS || self.s.towers[idx].active == 0 {
            return 0;
        }
        let t = self.s.towers[idx];
        let refund = ((t.invested * 3) / 4).max(1);
        let (gx, gy) = (t.gx as usize, t.gy as usize);
        let (cx, cy) = cell_center(gx, gy);
        self.s.towers[idx].active = 0;
        self.s.cells[gy * COLS + gx] = CELL_EMPTY;
        self.s.sel_tower = NO_IDX;
        self.s.gold = self.s.gold.saturating_add(refund);
        self.rebuild_flows();
        self.fx.burst(&mut self.s.rng, cx, cy, 12, 70.0, 3.2, 340, C_GOLD, 30.0);
        self.popups.push(&format!("+${}", refund), cx, cy - 10.0, 11.0, C_GREEN, 850);
        wg::EV_BLIP
    }

    fn cycle_target_mode(&mut self) -> u32 {
        let idx = self.s.sel_tower as usize;
        if self.s.sel_tower == NO_IDX || idx >= MAX_TOWERS || self.s.towers[idx].active == 0 {
            return 0;
        }
        self.s.towers[idx].target_mode = (self.s.towers[idx].target_mode + 1) % 4;
        wg::EV_BLIP
    }

    fn send_next_wave(&mut self) -> u32 {
        if self.s.phase != PHASE_PLAYING || self.s.wave >= MAX_WAVES {
            return 0;
        }
        let next_w = self.s.wave + 1;
        self.start_wave(next_w, true);
        wg::EV_BLIP
    }

    fn start_wave(&mut self, wave_num: u32, early: bool) {
        if wave_num == 0 || wave_num > MAX_WAVES {
            return;
        }
        if early {
            let rem_s = ((self.s.wave_timer_ms.max(0) + 999) / 1000) as u32;
            let early_gold = (rem_s + 3).clamp(4, 22);
            self.s.gold = self.s.gold.saturating_add(early_gold);
            self.s.score = self.s.score.saturating_add(early_gold * 5);
            self.s.best = self.s.best.max(self.s.score);
            self.popups.push(
                &format!("EARLY +${}", early_gold),
                GRID_X + GRID_W * 0.5,
                GRID_Y + 28.0,
                11.5,
                C_GOLD,
                950,
            );
        }
        // 5% bank interest from Wave 2 onward
        if wave_num >= 2 {
            let interest = (self.s.gold / 20).min(25);
            if interest > 0 {
                self.s.gold = self.s.gold.saturating_add(interest);
                self.popups.push(
                    &format!("INT +${}", interest),
                    GRID_X + GRID_W * 0.5,
                    GRID_Y + 46.0,
                    10.5,
                    C_GREEN,
                    900,
                );
            }
        }
        self.s.wave = wave_num;
        let tmpl = wave_template(wave_num);
        if let Some(slot) = self.s.spawners.iter().position(|sp| sp.active == 0) {
            self.s.spawners[slot] = WaveSpawner {
                wave: wave_num,
                remaining: tmpl.count,
                spawned: 0,
                timer_ms: 0,
                interval_ms: tmpl.interval_ms,
                active: 1,
            };
        }
        self.s.wave_timer_ms = if wave_num < MAX_WAVES { self.inter_wave_ms() } else { 0 };
        self.popups.push(
            &format!("WAVE {} {}", wave_num, creep_kind_label(tmpl.kind)),
            GRID_X + GRID_W * 0.5,
            GRID_Y + GRID_H * 0.48,
            13.5,
            creep_kind_color(tmpl.kind),
            1100,
        );
    }

    fn spawn_creep(&mut self, wave_num: u32, lane: u32, spawn_idx: u32) {
        let Some(slot) = self.s.creeps.iter().position(|c| c.active == 0) else {
            return;
        };
        let tmpl = wave_template(wave_num);
        let base_hp = 20.0 * 1.155_f32.powi((wave_num - 1) as i32);
        let max_hp = (base_hp * tmpl.hp_mult * self.hp_difficulty_mult()).round().max(8.0);
        let base_bounty = (1.0 + ((wave_num - 1) / 3) as f32) * tmpl.bounty_mult * self.bounty_difficulty_mult();
        let bounty = base_bounty.round().max(1.0) as u32;
        let flying = u32::from(tmpl.kind == CREEP_FLYING);
        let immune = u32::from(tmpl.kind == CREEP_IMMUNE);

        let (x, y, next_gx, next_gy, angle) = if lane == 0 {
            let ry = PORTAL_Y0 + ((spawn_idx as usize + self.s.rng.range(0, 4) as usize) % (PORTAL_Y1 - PORTAL_Y0 + 1));
            let (_, cy) = cell_center(0, ry);
            let gx = if flying != 0 { COLS - 1 } else { 0 };
            (GRID_X - 4.0, cy, gx as u32, ry as u32, 0.0)
        } else {
            let cx_idx =
                PORTAL_X0 + ((spawn_idx as usize + self.s.rng.range(0, 4) as usize) % (PORTAL_X1 - PORTAL_X0 + 1));
            let (cx, _) = cell_center(cx_idx, 0);
            let gy = if flying != 0 { ROWS - 1 } else { 0 };
            (cx, GRID_Y - 4.0, cx_idx as u32, gy as u32, PI * 0.5)
        };

        let id = self.s.next_creep_id;
        self.s.next_creep_id = self.s.next_creep_id.wrapping_add(1).max(1);

        self.s.creeps[slot] = Creep {
            id,
            x,
            y,
            vx: angle.cos(),
            vy: angle.sin(),
            angle,
            hp: max_hp,
            max_hp,
            speed: tmpl.speed,
            slow_factor: 1.0,
            slow_ms: 0,
            stun_ms: 0,
            hit_flash_ms: 0,
            next_gx,
            next_gy,
            lane,
            kind: tmpl.kind,
            wave: wave_num,
            bounty,
            flying,
            immune,
            split_gen: 0,
            exiting: 0,
            active: 1,
        };
    }

    fn spawn_split_children(&mut self, parent: Creep) {
        let offsets = [(-5.0f32, -4.0f32), (5.0f32, 4.0f32)];
        for (ox, oy) in offsets {
            let Some(slot) = self.s.creeps.iter().position(|c| c.active == 0) else {
                break;
            };
            let id = self.s.next_creep_id;
            self.s.next_creep_id = self.s.next_creep_id.wrapping_add(1).max(1);
            let child_hp = (parent.max_hp * 0.45).round().max(8.0);
            self.s.creeps[slot] = Creep {
                id,
                x: (parent.x + ox).clamp(GRID_X + 2.0, GRID_X + GRID_W - 2.0),
                y: (parent.y + oy).clamp(GRID_Y + 2.0, GRID_Y + GRID_H - 2.0),
                vx: parent.vx,
                vy: parent.vy,
                angle: parent.angle,
                hp: child_hp,
                max_hp: child_hp,
                speed: parent.speed * 1.18,
                slow_factor: 1.0,
                slow_ms: 0,
                stun_ms: 0,
                hit_flash_ms: 100,
                next_gx: parent.next_gx,
                next_gy: parent.next_gy,
                lane: parent.lane,
                kind: CREEP_SPAWN,
                wave: parent.wave,
                bounty: (parent.bounty / 2).max(1),
                flying: 0,
                immune: parent.immune,
                split_gen: 1,
                exiting: parent.exiting,
                active: 1,
            };
        }
    }

    fn damage_creep(&mut self, cidx: usize, dmg: f32, slow_pct: f32, stun_chance: f32) {
        if cidx >= MAX_CREEPS || self.s.creeps[cidx].active == 0 {
            return;
        }
        let c = &mut self.s.creeps[cidx];
        let eff_dmg = if slow_pct > 0.0 && c.immune != 0 { dmg * 0.5 } else { dmg };
        c.hp -= eff_dmg;
        c.hit_flash_ms = 110;
        if c.immune == 0 {
            if slow_pct > 0.0 {
                c.slow_factor = c.slow_factor.min((1.0 - slow_pct).clamp(0.25, 1.0));
                c.slow_ms = c.slow_ms.max(2800);
            }
            if stun_chance > 0.0 && self.s.rng.float() < stun_chance {
                c.stun_ms = c.stun_ms.max(1050);
            }
        }
        if c.hp <= 0.0 {
            let dead = *c;
            c.active = 0;
            self.s.kills = self.s.kills.saturating_add(1);
            self.s.gold = self.s.gold.saturating_add(dead.bounty);
            let pts = dead.bounty * 10 + dead.wave * 2;
            self.s.score = self.s.score.saturating_add(pts);
            self.s.best = self.s.best.max(self.s.score);

            let col = creep_kind_color(dead.kind);
            let burst_n = if dead.kind == CREEP_BOSS { 22 } else { 10 };
            self.fx.burst(&mut self.s.rng, dead.x, dead.y, burst_n, 95.0, 3.2, 400, col, 30.0);
            if dead.kind == CREEP_BOSS {
                self.fx.burst(&mut self.s.rng, dead.x, dead.y, 16, 120.0, 3.8, 520, C_GOLD, 20.0);
                self.shake.trigger(4.2, 260);
            }
            if dead.bounty > 0 {
                self.popups.push(&format!("+${}", dead.bounty), dead.x, dead.y - 8.0, 9.5, C_GOLD, 700);
            }
            if dead.kind == CREEP_SPAWN && dead.split_gen == 0 {
                self.spawn_split_children(dead);
            }
        }
    }

    fn creep_exit_dist(&self, c: &Creep) -> f32 {
        if c.flying != 0 {
            if c.lane == 0 {
                (GRID_X + GRID_W - c.x).max(0.0) / CELL
            } else {
                (GRID_Y + GRID_H - c.y).max(0.0) / CELL
            }
        } else {
            let gx = (c.next_gx as usize).min(COLS - 1);
            let gy = (c.next_gy as usize).min(ROWS - 1);
            let d = if c.lane == 0 { self.flow_h[gy * COLS + gx] } else { self.flow_v[gy * COLS + gx] };
            if d < 0 {
                999.0
            } else {
                d as f32
            }
        }
    }

    fn pick_target(
        &self,
        tx: f32,
        ty: f32,
        range: f32,
        mode: u32,
        ground_only: bool,
        prefer_air: bool,
    ) -> Option<usize> {
        let r2 = range * range;
        let mut best_idx: Option<usize> = None;
        let mut best_air = false;
        let mut best_score = f32::MAX;

        for (i, c) in self.s.creeps.iter().enumerate() {
            if c.active == 0 {
                continue;
            }
            if ground_only && c.flying != 0 {
                continue;
            }
            let dx = c.x - tx;
            let dy = c.y - ty;
            let d2 = dx * dx + dy * dy;
            if d2 > r2 {
                continue;
            }
            let is_air = c.flying != 0;
            let metric = match mode {
                TARGET_STRONG => -c.hp,
                TARGET_CLOSE => d2,
                TARGET_WEAK => c.hp,
                _ => self.creep_exit_dist(c),
            };
            let take = if best_idx.is_none() {
                true
            } else if prefer_air && is_air != best_air {
                is_air
            } else {
                metric < best_score
            };
            if take {
                best_idx = Some(i);
                best_air = is_air;
                best_score = metric;
            }
        }
        best_idx
    }

    fn pick_swarm_targets(&self, tx: f32, ty: f32, range: f32, mode: u32) -> [Option<usize>; 4] {
        let r2 = range * range;
        let mut cands: [(usize, bool, f32); MAX_CREEPS] = [(0, false, 0.0); MAX_CREEPS];
        let mut n = 0usize;
        for (i, c) in self.s.creeps.iter().enumerate() {
            if c.active == 0 {
                continue;
            }
            let dx = c.x - tx;
            let dy = c.y - ty;
            let d2 = dx * dx + dy * dy;
            if d2 <= r2 {
                let metric = match mode {
                    TARGET_STRONG => -c.hp,
                    TARGET_CLOSE => d2,
                    TARGET_WEAK => c.hp,
                    _ => self.creep_exit_dist(c),
                };
                cands[n] = (i, c.flying != 0, metric);
                n += 1;
            }
        }
        cands[..n].sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.total_cmp(&b.2)));
        let mut out = [None; 4];
        for (k, slot) in out.iter_mut().enumerate() {
            if k < n {
                *slot = Some(cands[k].0);
            }
        }
        out
    }

    fn spawn_shot(
        &mut self,
        x: f32,
        y: f32,
        target_idx: usize,
        kind: u32,
        damage: f32,
        splash: f32,
        slow_pct: f32,
        range: f32,
    ) {
        let Some(slot) = self.s.shots.iter().position(|s| s.active == 0) else {
            return;
        };
        let target = &self.s.creeps[target_idx];
        let dx = target.x - x;
        let dy = target.y - y;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let speed = match kind {
            TOWER_PELLET => 280.0,
            TOWER_SQUIRT => 240.0,
            TOWER_DART => 560.0,
            TOWER_SWARM => 260.0,
            TOWER_FROST => 210.0,
            _ => 240.0,
        };
        let pierce_left = if kind == TOWER_DART { 2 } else { 0 };
        self.s.shots[slot] = Shot {
            x,
            y,
            vx: ux * speed,
            vy: uy * speed,
            tx: target.x,
            ty: target.y,
            speed,
            damage,
            splash,
            slow_pct,
            kind,
            target_idx: target_idx as u32,
            target_id: target.id,
            last_hit_id: 0,
            pierce_left,
            dist_left: range * 1.2,
            active: 1,
        };
    }

    fn spawn_ring(&mut self, x: f32, y: f32, r_max: f32, life_ms: i32, color: u32) {
        let slot = self.s.rings.iter().position(|r| r.active == 0).unwrap_or(0);
        self.s.rings[slot] = ShockRing { x, y, r_max, age_ms: 0, life_ms, color, active: 1 };
    }

    fn step_towers(&mut self, dt_ms: i32) {
        let dt_s = dt_ms as f32 / 1000.0;
        for ti in 0..MAX_TOWERS {
            let t = self.s.towers[ti];
            if t.active == 0 {
                continue;
            }
            let lvl = (t.level.clamp(1, MAX_TOWER_LVL) - 1) as usize;
            let kind = t.kind as usize;
            let spec = &TOWER_SPECS[kind];
            let (tx, ty) = cell_center(t.gx as usize, t.gy as usize);
            let range = spec.ranges[lvl];
            let dmg = spec.damages[lvl];
            let splash = spec.splashes[lvl];
            let slow_pct = spec.slow_pcts[lvl];
            let stun_chance = spec.stun_chances[lvl];

            let mut cooldown = (t.cooldown_ms - dt_ms).max(0);
            let mut recoil = (t.recoil - dt_s * 4.5).max(0.0);
            let mut aim_angle = t.aim_angle;

            if t.kind == TOWER_SWARM {
                let targets = self.pick_swarm_targets(tx, ty, range, t.target_mode);
                if let Some(first) = targets[0] {
                    let c = &self.s.creeps[first];
                    let desired = (c.y - ty).atan2(c.x - tx);
                    aim_angle = tween::angle_approach(aim_angle, desired, dt_s * 14.0);
                    if cooldown == 0 {
                        let offsets = [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)];
                        for (k, &m_opt) in targets.iter().enumerate() {
                            let tidx = m_opt.unwrap_or(first);
                            self.spawn_shot(
                                tx + offsets[k].0,
                                ty + offsets[k].1,
                                tidx,
                                TOWER_SWARM,
                                dmg,
                                splash,
                                0.0,
                                range,
                            );
                        }
                        cooldown = spec.cooldowns[lvl];
                        recoil = 1.0;
                    }
                }
            } else if t.kind == TOWER_BASH {
                let has_target = self.pick_target(tx, ty, range, t.target_mode, true, false).is_some();
                if has_target && cooldown == 0 {
                    let r_hit = range + 4.0;
                    let r2 = r_hit * r_hit;
                    for ci in 0..MAX_CREEPS {
                        if self.s.creeps[ci].active == 0 || self.s.creeps[ci].flying != 0 {
                            continue;
                        }
                        let dx = self.s.creeps[ci].x - tx;
                        let dy = self.s.creeps[ci].y - ty;
                        if dx * dx + dy * dy <= r2 {
                            self.damage_creep(ci, dmg, 0.0, stun_chance);
                        }
                    }
                    self.spawn_ring(tx, ty, range, 320, spec.accent);
                    self.fx.burst(&mut self.s.rng, tx, ty, 8, 70.0, 2.5, 260, C_AMBER, 0.0);
                    self.shake.trigger(1.8, 120);
                    cooldown = spec.cooldowns[lvl];
                    recoil = 1.0;
                }
            } else if let Some(tidx) = self.pick_target(tx, ty, range, t.target_mode, false, false) {
                let c = &self.s.creeps[tidx];
                let desired = (c.y - ty).atan2(c.x - tx);
                aim_angle = tween::angle_approach(aim_angle, desired, dt_s * 14.0);
                if cooldown == 0 {
                    let bx = tx + aim_angle.cos() * 8.0;
                    let by = ty + aim_angle.sin() * 8.0;
                    self.spawn_shot(bx, by, tidx, t.kind, dmg, splash, slow_pct, range);
                    cooldown = spec.cooldowns[lvl];
                    recoil = 1.0;
                }
            }

            self.s.towers[ti].cooldown_ms = cooldown;
            self.s.towers[ti].recoil = recoil;
            self.s.towers[ti].aim_angle = aim_angle;
        }
    }

    fn step_shots(&mut self, dt_ms: i32) {
        let dt_s = dt_ms as f32 / 1000.0;
        for si in 0..MAX_SHOTS {
            let mut sh = self.s.shots[si];
            if sh.active == 0 {
                continue;
            }
            if sh.kind == TOWER_DART {
                let step = sh.speed * dt_s;
                sh.x += sh.vx * dt_s;
                sh.y += sh.vy * dt_s;
                sh.dist_left -= step;
                let mut hit_any = false;
                for ci in 0..MAX_CREEPS {
                    let c = self.s.creeps[ci];
                    if c.active == 0 || c.id == sh.last_hit_id {
                        continue;
                    }
                    let dx = c.x - sh.x;
                    let dy = c.y - sh.y;
                    if dx * dx + dy * dy <= 10.5 * 10.5 {
                        sh.last_hit_id = c.id;
                        self.damage_creep(ci, sh.damage, 0.0, 0.0);
                        self.fx.burst(&mut self.s.rng, sh.x, sh.y, 4, 60.0, 2.0, 200, C_GREEN, 0.0);
                        hit_any = true;
                        if sh.pierce_left == 0 {
                            sh.active = 0;
                            break;
                        } else {
                            sh.pierce_left -= 1;
                        }
                    }
                }
                if hit_any && sh.active == 0 {
                    self.s.shots[si] = sh;
                    continue;
                }
                if sh.dist_left <= 0.0
                    || sh.x < GRID_X - 20.0
                    || sh.x > GRID_X + GRID_W + 20.0
                    || sh.y < GRID_Y - 20.0
                    || sh.y > GRID_Y + GRID_H + 20.0
                {
                    sh.active = 0;
                }
                self.s.shots[si] = sh;
                continue;
            }

            // Homing / targeted projectiles (Pellet, Squirt, Swarm, Frost)
            let tidx = sh.target_idx as usize;
            if sh.target_idx != NO_IDX
                && tidx < MAX_CREEPS
                && self.s.creeps[tidx].active != 0
                && self.s.creeps[tidx].id == sh.target_id
            {
                sh.tx = self.s.creeps[tidx].x;
                sh.ty = self.s.creeps[tidx].y;
            }
            let dx = sh.tx - sh.x;
            let dy = sh.ty - sh.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let step = sh.speed * dt_s;
            if dist <= step + 4.0 {
                // Impact!
                let (ix, iy) = (sh.tx, sh.ty);
                if sh.splash <= 0.0 {
                    if sh.target_idx != NO_IDX
                        && tidx < MAX_CREEPS
                        && self.s.creeps[tidx].active != 0
                        && self.s.creeps[tidx].id == sh.target_id
                    {
                        let mult = if sh.kind == TOWER_SWARM && self.s.creeps[tidx].flying != 0 { 1.75 } else { 1.0 };
                        self.damage_creep(tidx, sh.damage * mult, sh.slow_pct, 0.0);
                    }
                    self.fx.burst(&mut self.s.rng, ix, iy, 4, 48.0, 2.0, 180, C_WHITE, 0.0);
                } else {
                    let r2 = sh.splash * sh.splash;
                    for ci in 0..MAX_CREEPS {
                        if self.s.creeps[ci].active == 0 {
                            continue;
                        }
                        let cdx = self.s.creeps[ci].x - ix;
                        let cdy = self.s.creeps[ci].y - iy;
                        if cdx * cdx + cdy * cdy <= r2 {
                            let mult = if sh.kind == TOWER_SWARM && self.s.creeps[ci].flying != 0 { 1.75 } else { 1.0 };
                            self.damage_creep(ci, sh.damage * mult, sh.slow_pct, 0.0);
                        }
                    }
                    let col = match sh.kind {
                        TOWER_SQUIRT => C_CYAN,
                        TOWER_FROST => C_FROST_LT,
                        TOWER_SWARM => C_ORANGE,
                        _ => C_WHITE,
                    };
                    self.spawn_ring(ix, iy, sh.splash, 240, col);
                    self.fx.burst(&mut self.s.rng, ix, iy, 7, 65.0, 2.4, 240, col, 0.0);
                }
                sh.active = 0;
            } else {
                sh.vx = (dx / dist) * sh.speed;
                sh.vy = (dy / dist) * sh.speed;
                sh.x += sh.vx * dt_s;
                sh.y += sh.vy * dt_s;
            }
            self.s.shots[si] = sh;
        }
    }

    fn step_creeps(&mut self, dt_ms: i32) -> u32 {
        let dt_s = dt_ms as f32 / 1000.0;
        let mut events = 0u32;

        for ci in 0..MAX_CREEPS {
            let mut c = self.s.creeps[ci];
            if c.active == 0 {
                continue;
            }
            if c.hit_flash_ms > 0 {
                c.hit_flash_ms = (c.hit_flash_ms - dt_ms).max(0);
            }
            if c.slow_ms > 0 {
                c.slow_ms = (c.slow_ms - dt_ms).max(0);
                if c.slow_ms == 0 {
                    c.slow_factor = 1.0;
                }
            }
            if c.stun_ms > 0 {
                c.stun_ms = (c.stun_ms - dt_ms).max(0);
                self.s.creeps[ci] = c;
                continue;
            }

            let mut rem = c.speed * c.slow_factor * dt_s;
            let mut leaked = false;

            if c.flying != 0 {
                let (tx, ty) = if c.lane == 0 { (GRID_X + GRID_W + 6.0, c.y) } else { (c.x, GRID_Y + GRID_H + 6.0) };
                let dx = tx - c.x;
                let dy = ty - c.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if rem >= dist {
                    leaked = true;
                } else {
                    c.x += (dx / dist) * rem;
                    c.y += (dy / dist) * rem;
                }
            } else {
                for _ in 0..4 {
                    if rem <= 1e-4 {
                        break;
                    }
                    let (base_cx, base_cy) = cell_center(c.next_gx as usize, c.next_gy as usize);
                    let (tx, ty) = if c.exiting != 0 {
                        if c.lane == 0 {
                            (GRID_X + GRID_W + 5.0, base_cy)
                        } else {
                            (base_cx, GRID_Y + GRID_H + 5.0)
                        }
                    } else {
                        (base_cx, base_cy)
                    };
                    let dx = tx - c.x;
                    let dy = ty - c.y;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist > 1e-4 {
                        c.vx = dx / dist;
                        c.vy = dy / dist;
                        let target_ang = dy.atan2(dx);
                        c.angle = tween::angle_approach(c.angle, target_ang, dt_s * 14.0);
                    }
                    if rem < dist {
                        c.x += c.vx * rem;
                        c.y += c.vy * rem;
                        rem = 0.0;
                    } else {
                        c.x = tx;
                        c.y = ty;
                        rem -= dist;
                        if c.exiting != 0 {
                            leaked = true;
                            break;
                        }
                        let flow = if c.lane == 0 { &self.flow_h } else { &self.flow_v };
                        let cur_x = c.next_gx as usize;
                        let cur_y = c.next_gy as usize;
                        if flow[cur_y * COLS + cur_x] == 0 {
                            c.exiting = 1;
                        } else if let Some((nx, ny)) = flow_step(COLS, ROWS, flow, cur_x, cur_y) {
                            c.next_gx = nx as u32;
                            c.next_gy = ny as u32;
                        } else {
                            c.exiting = 1;
                        }
                    }
                }
            }

            if leaked {
                c.active = 0;
                self.s.creeps[ci] = c;
                if self.s.lives > 0 {
                    self.s.lives -= 1;
                    self.shake.trigger(3.8, 220);
                    self.popups.push("-1 LIFE!", c.x.min(GRID_X + GRID_W - 20.0), c.y, 11.5, C_RED, 950);
                    if self.s.lives == 0 {
                        self.s.phase = PHASE_LOST;
                    } else {
                        events |= wg::EV_HIT;
                    }
                }
            } else {
                self.s.creeps[ci] = c;
            }
        }

        events
    }

    fn step_waves(&mut self, dt_ms: i32) -> u32 {
        let mut events = 0u32;
        for si in 0..MAX_SPAWNERS {
            if self.s.spawners[si].active == 0 {
                continue;
            }
            self.s.spawners[si].timer_ms -= dt_ms;
            while self.s.spawners[si].active != 0
                && self.s.spawners[si].timer_ms <= 0
                && self.s.spawners[si].remaining > 0
            {
                let wave = self.s.spawners[si].wave;
                let spawned = self.s.spawners[si].spawned;
                let lane = spawned % 2;
                self.spawn_creep(wave, lane, spawned);
                self.s.spawners[si].spawned += 1;
                self.s.spawners[si].remaining -= 1;
                if self.s.spawners[si].remaining == 0 {
                    self.s.spawners[si].active = 0;
                } else {
                    self.s.spawners[si].timer_ms += self.s.spawners[si].interval_ms;
                }
            }
        }

        let any_spawning = self.s.spawners.iter().any(|sp| sp.active != 0);
        let any_creeps = self.s.creeps.iter().any(|c| c.active != 0);

        if self.s.wave == MAX_WAVES && !any_spawning && !any_creeps && self.s.lives > 0 {
            self.s.phase = PHASE_WON;
            self.s.score = self.s.score.saturating_add(self.s.lives * 50);
            self.s.best = self.s.best.max(self.s.score);
            return events;
        }

        if self.s.wave < MAX_WAVES {
            if self.s.wave > 0 && !any_spawning && !any_creeps && self.s.wave_timer_ms > 3500 {
                self.s.wave_timer_ms = 3500;
            }
            self.s.wave_timer_ms -= dt_ms;
            if self.s.wave_timer_ms <= 0 {
                let next_w = self.s.wave + 1;
                self.start_wave(next_w, false);
                events |= wg::EV_LEVEL;
            }
        }
        events
    }

    fn step_rings(&mut self, dt_ms: i32) {
        for r in &mut self.s.rings {
            if r.active == 0 {
                continue;
            }
            r.age_ms += dt_ms;
            if r.age_ms >= r.life_ms {
                r.active = 0;
            }
        }
    }

    fn step_sim(&mut self, dt_ms: i32) -> u32 {
        let mut ev = 0u32;
        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        if self.s.block_flash_ms > 0 {
            self.s.block_flash_ms = (self.s.block_flash_ms - dt_ms).max(0);
        }
        ev |= self.step_waves(dt_ms);
        if self.s.phase != PHASE_PLAYING {
            return ev;
        }
        self.step_towers(dt_ms);
        self.step_shots(dt_ms);
        ev |= self.step_creeps(dt_ms);
        self.step_rings(dt_ms);
        ev
    }

    fn restart_run(&mut self) {
        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
        self.start(next_seed);
    }

    fn draw_desk_background(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        // Warm wooden desk planks across the full visible canvas
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_DESK_MID, C_DESK_DARK, 1.0);
        let mut py = (by0 / 34.0).floor() * 34.0;
        while py <= by1 {
            s.line(bx0, py, bx1, py, 0.65, C_DESK_DARK, 0.45);
            s.line(bx0, py + 1.5, bx1, py + 1.5, 0.4, C_DESK_GRAIN, 0.25);
            py += 34.0;
        }

        // Desk stationery doodles in outer margins: coffee ring + wooden #2 pencil
        let cup_x = GRID_X + GRID_W + 135.0;
        let cup_y = STAGE_H - 18.0;
        s.ring(cup_x, cup_y, 26.0, 2.2, C_COFFEE, 0.28);
        s.ring(cup_x + 2.5, cup_y - 1.5, 24.0, 1.2, C_DESK_DARK, 0.22);

        // Desk #2 pencil resting along left desk edge
        let lx = if bx0 < -10.0 { bx0 + 14.0 } else { 3.0 };
        s.rect(lx, 120.0, 7.0, 180.0, 2.0, C_PENCIL_YELLOW, 0.92);
        s.rect(lx, 108.0, 7.0, 12.0, 2.0, C_ERASER_PINK, 0.95);
        s.rect(lx, 118.0, 7.0, 5.0, 0.0, C_STEEL_LT, 0.95);
        s.tri((lx, 300.0), (lx + 7.0, 300.0), (lx + 3.5, 314.0), C_PENCIL_WOOD, 0.95);
        s.tri((lx + 2.1, 308.0), (lx + 4.9, 308.0), (lx + 3.5, 314.0), C_INK, 0.95);

        // Cream graph-paper pad resting on the desk with soft drop shadow
        let pad_x = GRID_X - 10.0;
        let pad_y = GRID_Y - 10.0;
        let pad_w = GRID_W + 20.0;
        let pad_h = GRID_H + 20.0;
        s.shadow(pad_x + 3.0, pad_y + 4.0, pad_w, pad_h, 4.0, 6.0, C_PAPER_SHADOW, 0.45);
        s.rect(pad_x, pad_y, pad_w, pad_h, 4.0, C_PAPER, 1.0);
        s.rect_outline(pad_x, pad_y, pad_w, pad_h, 4.0, 1.0, C_PAPER_EDGE, 1.0);

        // Notebook left pink margin rule + spiral punch holes
        s.line(GRID_X - 4.0, pad_y + 2.0, GRID_X - 4.0, pad_y + pad_h - 2.0, 0.65, C_MARGIN_PINK, 0.55);
        for k in 0..10 {
            let hy = GRID_Y + 14.0 + k as f32 * 38.0;
            s.disc(pad_x + 3.5, hy, 2.1, C_DESK_DARK, 0.72);
            s.ring(pad_x + 3.5, hy, 2.4, 0.5, C_STEEL, 0.45);
        }

        // Ruled graph-paper grid lines across playable area
        for gx in 0..=COLS {
            let x = GRID_X + gx as f32 * CELL;
            let major = gx % 2 == 0;
            s.line(
                x,
                GRID_Y,
                x,
                GRID_Y + GRID_H,
                if major { 0.45 } else { 0.3 },
                if major { C_GRID_MAJOR } else { C_GRID_MINOR },
                if major { 0.85 } else { 0.7 },
            );
        }
        for gy in 0..=ROWS {
            let y = GRID_Y + gy as f32 * CELL;
            let major = gy % 2 == 0;
            s.line(
                GRID_X,
                y,
                GRID_X + GRID_W,
                y,
                if major { 0.45 } else { 0.3 },
                if major { C_GRID_MAJOR } else { C_GRID_MINOR },
                if major { 0.85 } else { 0.7 },
            );
        }

        // Desk border barriers (`CELL_WALL`) and entrance/exit portal pads
        for gy in 0..ROWS {
            for gx in 0..COLS {
                let x = GRID_X + gx as f32 * CELL;
                let y = GRID_Y + gy as f32 * CELL;
                match base_cell_kind(gx, gy) {
                    CELL_WALL => {
                        s.rect(x + 0.8, y + 0.8, CELL - 1.6, CELL - 1.6, 2.0, C_WALL_DARK, 0.94);
                        s.rect(x + 2.2, y + 2.2, CELL - 4.4, CELL - 4.4, 1.5, C_WALL_MID, 0.88);
                        s.line(x + 3.0, y + 3.0, x + CELL - 3.0, y + CELL - 3.0, 0.5, C_WALL_LINE, 0.55);
                    }
                    CELL_PORTAL => {
                        let is_in = gx == 0 || gy == 0;
                        let col = if is_in { C_PORTAL_IN } else { C_PORTAL_OUT };
                        s.rect(x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0, 2.0, col, 0.16);
                        s.rect_outline(x + 1.5, y + 1.5, CELL - 3.0, CELL - 3.0, 2.0, 0.6, col, 0.55);
                    }
                    _ => {}
                }
            }
        }

        // Directional IN / OUT portal chevrons
        for ry in PORTAL_Y0..=PORTAL_Y1 {
            let (_, cy) = cell_center(0, ry);
            let ix = GRID_X + 4.0;
            s.tri((ix, cy - 4.5), (ix, cy + 4.5), (ix + 7.5, cy), C_PORTAL_IN, 0.85);
            let ox = GRID_X + GRID_W - 11.5;
            s.tri((ox, cy - 4.5), (ox, cy + 4.5), (ox + 7.5, cy), C_PORTAL_OUT, 0.85);
        }
        for cx_idx in PORTAL_X0..=PORTAL_X1 {
            let (cx, _) = cell_center(cx_idx, 0);
            let iy = GRID_Y + 4.0;
            s.tri((cx - 4.5, iy), (cx + 4.5, iy), (cx, iy + 7.5), C_PORTAL_IN, 0.85);
            let oy = GRID_Y + GRID_H - 11.5;
            s.tri((cx - 4.5, oy), (cx + 4.5, oy), (cx, oy + 7.5), C_PORTAL_OUT, 0.85);
        }
    }

    fn draw_tower_shape(
        &self,
        s: &mut Screen,
        kind: u32,
        level: u32,
        cx: f32,
        cy: f32,
        angle: f32,
        recoil: f32,
        alpha: f32,
    ) {
        let spec = &TOWER_SPECS[kind as usize];
        let xf = Transform::trs(cx, cy, angle, 1.0, 1.0);
        let half = CELL * 0.44;
        let kick = -recoil * 2.5;

        // Tower base pad
        s.shadow(cx - half + 1.0, cy - half + 1.5, half * 2.0, half * 2.0, 3.0, 2.0, C_INK, 0.25 * alpha);
        s.rect(cx - half, cy - half, half * 2.0, half * 2.0, 3.0, C_CARD_BG, 0.95 * alpha);
        s.rect_outline(cx - half, cy - half, half * 2.0, half * 2.0, 3.0, 0.9, spec.color, 0.95 * alpha);

        match kind {
            TOWER_PELLET => {
                s.disc(cx, cy, 5.2, spec.color, alpha);
                s.disc(cx, cy, 3.2, spec.accent, alpha);
                let barrel = [(0.0 + kick, -1.6), (8.8 + kick, -1.6), (8.8 + kick, 1.6), (0.0 + kick, 1.6)];
                s.fill_poly_xf(&barrel, &xf, C_INK, alpha);
            }
            TOWER_SQUIRT => {
                s.disc(cx, cy, 5.8, spec.color, alpha);
                s.disc(cx - 1.2, cy - 1.2, 2.4, spec.accent, 0.9 * alpha);
                let b1 = [(1.0 + kick, -2.8), (8.2 + kick, -2.0), (8.2 + kick, -0.5), (1.0 + kick, -0.5)];
                let b2 = [(1.0 + kick, 0.5), (8.2 + kick, 0.5), (8.2 + kick, 2.0), (1.0 + kick, 2.8)];
                s.fill_poly_xf(&b1, &xf, C_INK, alpha);
                s.fill_poly_xf(&b2, &xf, C_INK, alpha);
            }
            TOWER_DART => {
                s.disc(cx, cy, 5.6, spec.color, alpha);
                let barrel = [(0.0 + kick, -1.2), (10.5 + kick, -0.8), (10.5 + kick, 0.8), (0.0 + kick, 1.2)];
                s.fill_poly_xf(&barrel, &xf, C_INK, alpha);
                let scope = xf.apply(3.5 + kick, 0.0);
                s.disc(scope.0, scope.1, 1.9, spec.accent, alpha);
            }
            TOWER_SWARM => {
                s.rect(cx - 6.0, cy - 6.0, 12.0, 12.0, 2.0, spec.color, alpha);
                for (ox, oy) in [(-3.0, -3.0), (3.0, -3.0), (-3.0, 3.0), (3.0, 3.0)] {
                    s.disc(cx + ox, cy + oy, 1.9, C_INK, alpha);
                    s.disc(cx + ox, cy + oy, 1.1, spec.accent, alpha);
                }
            }
            TOWER_FROST => {
                let mut hex_pts = [(0.0f32, 0.0f32); 6];
                for (i, pt) in hex_pts.iter_mut().enumerate() {
                    let a = angle * 0.4 + i as f32 * TAU / 6.0;
                    *pt = (cx + a.cos() * 6.2, cy + a.sin() * 6.2);
                }
                s.poly(&hex_pts, spec.color, alpha);
                s.disc(cx, cy, 3.6, C_FROST_LT, alpha);
                s.disc(cx, cy, 1.7, C_WHITE, alpha);
            }
            _ => {
                // Bash shock hammer
                let slam = 1.0 + recoil * 0.25;
                s.disc(cx, cy, 6.2 * slam, spec.color, alpha);
                s.ring(cx, cy, 5.8 * slam, 1.4, spec.accent, alpha);
                s.disc(cx, cy, 2.8, C_GOLD, alpha);
            }
        }

        // Upgrade pips (1..=5 gold stars along bottom edge of base)
        let pips = level.saturating_sub(1).min(5);
        for p in 0..pips {
            let px = cx - (pips as f32 - 1.0) * 1.7 + p as f32 * 3.4;
            let py = cy + half - 1.8;
            s.disc(px, py, 1.35, C_INK, alpha);
            s.disc(px, py, 0.95, C_GOLD, alpha);
        }
    }

    fn draw_creeps(&self, s: &mut Screen) {
        // Ground creeps first, then flying creeps on top with ground shadows
        for pass_air in [false, true] {
            for c in &self.s.creeps {
                if c.active == 0 || (c.flying != 0) != pass_air {
                    continue;
                }
                let mut col = creep_kind_color(c.kind);
                if c.hit_flash_ms > 0 {
                    col = mix(C_WHITE, col, 0.55);
                } else if c.slow_ms > 0 {
                    col = mix(C_FROST_LT, col, 0.5);
                }
                let xf = Transform::trs(c.x, c.y, c.angle, 1.0, 1.0);
                let sz = match c.kind {
                    CREEP_BOSS => 7.6,
                    CREEP_GROUP => 4.2,
                    CREEP_IMMUNE | CREEP_SPAWN => 6.0,
                    _ => 5.2,
                };
                let sz = if c.split_gen != 0 { sz * 0.72 } else { sz };

                if c.flying != 0 {
                    // Shadow offset beneath flying wasp/biplane
                    s.ellipse(c.x + 3.5, c.y + 7.5, 5.2, 2.8, C_INK, 0.25);
                    let wing_flap = (self.anim_phase * 22.0 + c.id as f32).sin() * 2.2;
                    let wings =
                        [(-2.0, -7.2 - wing_flap * 0.4), (3.0, -2.5), (3.0, 2.5), (-2.0, 7.2 + wing_flap * 0.4)];
                    s.fill_poly_xf(&wings, &xf, C_WHITE, 0.92);
                    let hull = [(-6.0, -2.0), (6.5, 0.0), (-6.0, 2.0)];
                    s.fill_poly_xf(&hull, &xf, col, 1.0);
                    s.polyline_xf(&hull, true, &xf, 0.55, C_INK, 0.9);
                } else {
                    if c.stun_ms > 0 {
                        let jx = ((self.anim_phase * 40.0 + c.id as f32).sin()) * 1.2;
                        s.ring(c.x + jx, c.y, sz + 2.2, 1.0, C_GOLD, 0.85);
                    }
                    if c.slow_ms > 0 {
                        s.ring(c.x, c.y, sz + 1.6, 1.1, C_CYAN, 0.75);
                    }
                    match c.kind {
                        CREEP_FAST => {
                            let dart = [(-sz, -sz * 0.75), (sz * 1.1, 0.0), (-sz, sz * 0.75), (-sz * 0.35, 0.0)];
                            s.fill_poly_xf(&dart, &xf, col, 1.0);
                            s.polyline_xf(&dart, true, &xf, 0.5, C_INK, 0.9);
                        }
                        CREEP_IMMUNE => {
                            let mut hex_pts = [(0.0f32, 0.0f32); 6];
                            for (i, pt) in hex_pts.iter_mut().enumerate() {
                                let a = c.angle + i as f32 * TAU / 6.0;
                                *pt = (c.x + a.cos() * sz, c.y + a.sin() * sz);
                            }
                            s.poly(&hex_pts, col, 1.0);
                            s.ring(c.x, c.y, sz * 0.58, 0.9, C_WHITE, 0.75);
                        }
                        CREEP_BOSS => {
                            s.disc(c.x, c.y, sz, col, 1.0);
                            s.ring(c.x, c.y, sz, 1.3, C_INK, 0.95);
                            s.disc(c.x, c.y, sz * 0.48, C_GOLD, 0.95);
                        }
                        _ => {
                            s.disc(c.x, c.y, sz, col, 1.0);
                            s.ring(c.x, c.y, sz, 0.75, C_INK, 0.85);
                            let eye = xf.apply(sz * 0.45, 0.0);
                            s.disc(eye.0, eye.1, sz * 0.25, C_WHITE, 0.9);
                        }
                    }
                }

                // Health bar when damaged or Boss
                if c.hp < c.max_hp || c.kind == CREEP_BOSS {
                    let bw = if c.kind == CREEP_BOSS { 18.0 } else { 13.0 };
                    let bh = 2.6;
                    let bx = c.x - bw * 0.5;
                    let by = c.y - sz - 5.5;
                    let ratio = (c.hp / c.max_hp).clamp(0.0, 1.0);
                    let hcol = if ratio > 0.5 {
                        C_GREEN
                    } else if ratio > 0.25 {
                        C_AMBER
                    } else {
                        C_RED
                    };
                    s.rect(bx, by, bw, bh, 0.5, C_INK, 0.85);
                    s.rect(bx + 0.5, by + 0.5, (bw - 1.0) * ratio, bh - 1.0, 0.3, hcol, 1.0);
                }
            }
        }
    }

    fn draw_shots_and_rings(&self, s: &mut Screen) {
        for r in &self.s.rings {
            if r.active == 0 || r.life_ms <= 0 {
                continue;
            }
            let t = (r.age_ms as f32 / r.life_ms as f32).clamp(0.0, 1.0);
            let rad = tween::out_quad(t) * r.r_max;
            let a = (1.0 - t) * 0.8;
            if rad > 1.0 && a > 0.02 {
                s.ring(r.x, r.y, rad, 1.8 * (1.0 - t * 0.5), r.color, a);
            }
        }

        for sh in &self.s.shots {
            if sh.active == 0 {
                continue;
            }
            match sh.kind {
                TOWER_PELLET => {
                    s.disc(sh.x, sh.y, 2.3, C_INK, 0.95);
                    s.disc(sh.x, sh.y, 1.3, C_GOLD, 1.0);
                }
                TOWER_SQUIRT => {
                    s.disc(sh.x, sh.y, 3.0, C_BLUE, 0.9);
                    s.disc(sh.x - 0.6, sh.y - 0.6, 1.4, C_FROST_LT, 0.95);
                }
                TOWER_DART => {
                    let ang = sh.vy.atan2(sh.vx);
                    let tx = sh.x - ang.cos() * 8.0;
                    let ty = sh.y - ang.sin() * 8.0;
                    s.line(tx, ty, sh.x, sh.y, 1.3, C_GREEN, 0.95);
                    s.disc(sh.x, sh.y, 1.8, C_WHITE, 1.0);
                }
                TOWER_SWARM => {
                    let ang = sh.vy.atan2(sh.vx);
                    let tx = sh.x - ang.cos() * 5.0;
                    let ty = sh.y - ang.sin() * 5.0;
                    s.line(tx, ty, sh.x, sh.y, 1.2, C_ORANGE, 0.9);
                    s.disc(sh.x, sh.y, 2.0, C_RED, 1.0);
                }
                TOWER_FROST => {
                    s.disc(sh.x, sh.y, 3.4, C_CYAN, 0.85);
                    s.disc(sh.x, sh.y, 1.8, C_WHITE, 0.95);
                }
                _ => {
                    s.disc(sh.x, sh.y, 2.5, C_AMBER, 0.95);
                }
            }
        }
    }

    fn draw_panels_and_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD Strip
        s.rect(14.0, 7.0, 524.0, 36.0, 6.0, C_HUD_BG, 0.92);
        s.rect_outline(14.0, 7.0, 524.0, 36.0, 6.0, 0.9, C_HUD_BORDER, 0.9);

        let disp_wave = self.s.wave.max(1);
        let wave_txt = format!("WAVE {}/{}", disp_wave, MAX_WAVES);
        let gold_txt = format!("${}", self.s.gold);
        let lives_txt = format!("LIVES {}", self.s.lives);
        let kills_txt = format!("KILLS {}", self.s.kills);
        let score_txt = format!("SCORE {}", self.s.score);

        s.text(&wave_txt, 24.0, 25.0, 11.5, C_WHITE, 1.0);
        s.text(&gold_txt, 128.0, 25.0, 12.0, C_GOLD, 1.0);
        let lives_col = if self.s.lives <= 5 { C_RED } else { C_PORTAL_IN_LT };
        s.text(&lives_txt, 206.0, 25.0, 11.5, lives_col, 1.0);
        s.text(&kills_txt, 298.0, 25.0, 11.0, C_FROST_LT, 1.0);
        s.text(&score_txt, 388.0, 25.0, 11.0, C_WHITE, 0.95);

        let diff_col = match self.s.opt[0] {
            0 => C_GREEN,
            2 => C_RED,
            _ => C_AMBER,
        };
        s.rect(482.0, 15.0, 48.0, 20.0, 4.0, diff_col, 0.22);
        s.rect_outline(482.0, 15.0, 48.0, 20.0, 4.0, 0.7, diff_col, 0.85);
        s.text_c(self.difficulty_label(), 506.0, 25.0, 8.2, diff_col, 1.0);

        let row = Self::controls_row();
        row.draw(
            s,
            self.hover_icon,
            |icon| match icon {
                Icon::Go => self.s.phase == PHASE_PLAYING && self.s.wave < MAX_WAVES,
                _ => true,
            },
            HUD_RIGHT,
        );
        // Active badges on FastForward / Pause buttons
        if self.s.fast_forward != 0 {
            s.text_c("2X", row[1].x, 45.0, 8.0, C_GOLD, 1.0);
        }
        if self.s.paused != 0 {
            s.text_c("PAUSED", row[2].x, 45.0, 8.0, C_AMBER, 1.0);
        }

        // Right Sticky Note: Wave & Next Wave Info
        s.shadow(530.0, 56.0, 162.0, 108.0, 3.0, 4.0, C_PAPER_SHADOW, 0.35);
        s.rect(528.0, 54.0, 162.0, 108.0, 3.0, C_STICKY_YEL, 1.0);
        s.rect_outline(528.0, 54.0, 162.0, 108.0, 3.0, 0.8, C_STICKY_YEL_DK, 0.9);
        s.rect(584.0, 50.0, 50.0, 9.0, 2.0, C_CARD_BG, 0.65);

        let cur_w = self.s.wave.max(1);
        let cur_tmpl = wave_template(cur_w);
        let w_hdr =
            if self.s.wave == 0 { "PREPARE WAVE 1".to_string() } else { format!("WAVE {}/{}", self.s.wave, MAX_WAVES) };
        s.text_c(&w_hdr, 609.0, 68.0, 11.0, C_INK, 1.0);

        let type_col = creep_kind_color(cur_tmpl.kind);
        s.rect(542.0, 80.0, 134.0, 20.0, 4.0, type_col, 0.16);
        s.rect_outline(542.0, 80.0, 134.0, 20.0, 4.0, 0.75, type_col, 0.85);
        s.text_c(creep_kind_label(cur_tmpl.kind), 609.0, 90.0, 10.0, type_col, 1.0);

        if self.s.wave < MAX_WAVES {
            let next_tmpl = wave_template(self.s.wave + 1);
            let secs = ((self.s.wave_timer_ms.max(0) + 999) / 1000).max(0);
            let next_str = format!("Next: {} ({}s)", creep_kind_label(next_tmpl.kind), secs);
            s.text_c(&next_str, 609.0, 116.0, 9.2, C_INK_SOFT, 1.0);
        } else {
            s.text_c("FINAL WAVE!", 609.0, 116.0, 9.5, C_RED, 1.0);
        }
        let spd_str = if self.s.fast_forward != 0 { "Speed: 2x  |  5% Int" } else { "Speed: 1x  |  5% Int" };
        s.text_c(spd_str, 609.0, 136.0, 8.5, C_INK_SOFT, 0.95);
        s.text_c("SPACE/N: Send Early", 609.0, 150.0, 8.0, C_INK_SOFT, 0.85);

        // Right Inspector Card: Selected Placed Tower OR Selected Shop Tower
        s.shadow(530.0, 172.0, 162.0, 196.0, 4.0, 4.0, C_PAPER_SHADOW, 0.35);
        s.rect(528.0, 170.0, 162.0, 196.0, 4.0, C_CARD_BG, 0.98);
        s.rect_outline(528.0, 170.0, 162.0, 196.0, 4.0, 0.9, C_CARD_LINE, 1.0);

        let sel_idx = self.s.sel_tower as usize;
        if self.s.sel_tower != NO_IDX && sel_idx < MAX_TOWERS && self.s.towers[sel_idx].active != 0 {
            let t = self.s.towers[sel_idx];
            let spec = &TOWER_SPECS[t.kind as usize];
            let lvl = (t.level.clamp(1, MAX_TOWER_LVL) - 1) as usize;
            s.text_c(&format!("{} Lv{}", spec.name, t.level), 609.0, 186.0, 11.5, spec.color, 1.0);
            s.text_c(spec.tag, 609.0, 202.0, 8.5, C_INK_SOFT, 1.0);
            s.line(538.0, 212.0, 680.0, 212.0, 0.45, C_CARD_LINE, 0.8);

            s.text(&format!("DMG: {:.0}", spec.damages[lvl]), 538.0, 226.0, 9.2, C_INK, 1.0);
            s.text(&format!("RNG: {:.0}", spec.ranges[lvl]), 614.0, 226.0, 9.2, C_INK, 1.0);
            let rate = 1000.0 / spec.cooldowns[lvl] as f32;
            s.text(&format!("RATE: {:.1}/s", rate), 538.0, 244.0, 9.2, C_INK, 1.0);
            let extra = if spec.splashes[lvl] > 0.0 {
                format!("SPL: {:.0}", spec.splashes[lvl])
            } else if t.kind == TOWER_DART {
                "PIERCE: 3".to_string()
            } else {
                "SINGLE".to_string()
            };
            s.text(&extra, 614.0, 244.0, 9.2, C_INK_SOFT, 1.0);
            if spec.slow_pcts[lvl] > 0.0 {
                s.text_c(&format!("Slow {:.0}%", spec.slow_pcts[lvl] * 100.0), 609.0, 260.0, 8.5, C_CYAN, 1.0);
            } else if spec.stun_chances[lvl] > 0.0 {
                s.text_c(&format!("Stun {:.0}%", spec.stun_chances[lvl] * 100.0), 609.0, 260.0, 8.5, C_RED, 1.0);
            }

            // Target Mode button
            let tb = Self::target_btn_rect();
            let tb_fill = if self.hover_btn == 1 { hex(0xe7eef8) } else { hex(0xf2f4f8) };
            s.rect(tb.x, tb.y, tb.w, tb.h, 4.0, tb_fill, 1.0);
            s.rect_outline(tb.x, tb.y, tb.w, tb.h, 4.0, 0.7, C_STEEL, 0.8);
            s.text_c(
                &format!("Aim: {} [T]", target_mode_label(t.target_mode)),
                tb.x + tb.w * 0.5,
                tb.y + tb.h * 0.5,
                8.8,
                C_INK,
                1.0,
            );

            // Upgrade button
            let ub = Self::upgrade_btn_rect();
            if t.level < MAX_TOWER_LVL {
                let cost = spec.costs[t.level as usize];
                let can = self.s.gold >= cost;
                let ufill = if !can {
                    hex(0xe8e5dc)
                } else if self.hover_btn == 2 {
                    hex(0x28b85a)
                } else {
                    C_GREEN
                };
                s.rect(ub.x, ub.y, ub.w, ub.h, 4.0, ufill, 1.0);
                let txt_col = if can { C_WHITE } else { C_INK_SOFT };
                s.text_c(&format!("UPGRADE ${} [U]", cost), ub.x + ub.w * 0.5, ub.y + ub.h * 0.5, 9.2, txt_col, 1.0);
            } else {
                s.rect(ub.x, ub.y, ub.w, ub.h, 4.0, hex(0xe8e5dc), 1.0);
                s.text_c("MAX LEVEL", ub.x + ub.w * 0.5, ub.y + ub.h * 0.5, 9.0, C_INK_SOFT, 1.0);
            }

            // Sell button
            let sb = Self::sell_btn_rect();
            let refund = ((t.invested * 3) / 4).max(1);
            let sfill = if self.hover_btn == 3 { hex(0xe5594c) } else { C_RED };
            s.rect(sb.x, sb.y, sb.w, sb.h, 4.0, sfill, 0.92);
            s.text_c(&format!("SELL +${} [S]", refund), sb.x + sb.w * 0.5, sb.y + sb.h * 0.5, 9.0, C_WHITE, 1.0);
        } else {
            let show_kind = self.hover_shop.unwrap_or(self.s.shop_sel as usize).min(NUM_TOWERS - 1);
            let spec = &TOWER_SPECS[show_kind];
            s.text_c(&format!("{} Tower", spec.name), 609.0, 188.0, 11.5, spec.color, 1.0);
            s.text_c(spec.tag, 609.0, 204.0, 8.8, C_INK_SOFT, 1.0);
            s.line(538.0, 215.0, 680.0, 215.0, 0.45, C_CARD_LINE, 0.8);
            s.text(&format!("COST: ${}", spec.costs[0]), 538.0, 232.0, 9.8, C_GOLD, 1.0);
            s.text(&format!("DMG: {:.0}", spec.damages[0]), 614.0, 232.0, 9.5, C_INK, 1.0);
            s.text(&format!("RNG: {:.0}", spec.ranges[0]), 538.0, 250.0, 9.5, C_INK, 1.0);
            let rate = 1000.0 / spec.cooldowns[0] as f32;
            s.text(&format!("RATE: {:.1}/s", rate), 614.0, 250.0, 9.2, C_INK, 1.0);

            let role_line = match show_kind as u32 {
                TOWER_PELLET => "Cheap maze builder",
                TOWER_SQUIRT => "Splash water bursts",
                TOWER_DART => "Long-range x3 pierce",
                TOWER_SWARM => "4x homing AA missiles",
                TOWER_FROST => "AoE chill slow field",
                _ => "Ground stun shockwave",
            };
            s.text_c(role_line, 609.0, 278.0, 8.8, C_INK_SOFT, 1.0);
            s.text_c("Click grid cell to build", 609.0, 304.0, 8.4, C_INK_SOFT, 0.9);
            s.text_c("or DIRS + A to place", 609.0, 320.0, 8.4, C_INK_SOFT, 0.9);
            s.text_c("Never blocks all routes!", 609.0, 344.0, 8.3, C_RED, 0.85);
        }

        // Quick Controls Note
        s.rect(528.0, 372.0, 162.0, 62.0, 4.0, C_HUD_BG, 0.88);
        s.rect_outline(528.0, 372.0, 162.0, 62.0, 4.0, 0.7, C_HUD_BORDER, 0.85);
        s.text_c("1-6 Tower  |  R Restart", 609.0, 386.0, 8.0, C_WHITE, 0.92);
        s.text_c("U Upg  S Sell  T Aim", 609.0, 403.0, 8.0, C_FROST_LT, 0.92);
        s.text_c("F 2x  P Pause  B Cycle", 609.0, 420.0, 8.0, C_GOLD, 0.92);

        // Bottom 6 Tower Shop Cards
        for (i, spec) in TOWER_SPECS.iter().enumerate() {
            let r = Self::shop_rect(i);
            let selected = self.s.shop_sel as usize == i && self.s.sel_tower == NO_IDX;
            let hovered = self.hover_shop == Some(i);
            let afford = self.s.gold >= spec.costs[0];

            let bg = if selected {
                hex(0xfff5c2)
            } else if hovered {
                hex(0xf3efe4)
            } else {
                C_CARD_BG
            };
            let border = if selected { C_AMBER } else { C_CARD_LINE };
            s.shadow(r.x + 1.5, r.y + 2.0, r.w, r.h, 5.0, 2.5, C_PAPER_SHADOW, 0.35);
            s.rect(r.x, r.y, r.w, r.h, 5.0, bg, 1.0);
            s.rect_outline(r.x, r.y, r.w, r.h, 5.0, if selected { 1.5 } else { 0.8 }, border, 1.0);

            self.draw_tower_shape(
                s,
                i as u32,
                1,
                r.x + 16.0,
                r.y + 22.0,
                -PI * 0.35,
                0.0,
                if afford { 1.0 } else { 0.5 },
            );
            s.text(&format!("[{}]", i + 1), r.x + 30.0, r.y + 13.0, 7.8, C_INK_SOFT, 0.9);
            s.text(spec.name, r.x + 30.0, r.y + 26.0, 9.2, spec.color, 1.0);
            let cost_col = if afford { C_INK } else { C_RED };
            s.text(&format!("${}", spec.costs[0]), r.x + 30.0, r.y + 40.0, 9.5, cost_col, 1.0);
        }

        // Bottom-Right Send Wave Button
        let sb = Self::send_rect();
        let can_send = self.s.phase == PHASE_PLAYING && self.s.wave < MAX_WAVES;
        let s_bg = if !can_send {
            C_STEEL
        } else if self.hover_send {
            hex(0x28b85a)
        } else {
            C_GREEN
        };
        s.shadow(sb.x + 1.5, sb.y + 2.0, sb.w, sb.h, 5.0, 2.5, C_PAPER_SHADOW, 0.35);
        s.rect(sb.x, sb.y, sb.w, sb.h, 5.0, s_bg, if can_send { 1.0 } else { 0.55 });
        s.rect_outline(sb.x, sb.y, sb.w, sb.h, 5.0, 1.0, C_WHITE, 0.35);
        if can_send {
            s.text_c("SEND WAVE", sb.x + sb.w * 0.5, sb.y + 18.0, 11.2, C_WHITE, 1.0);
            let rem_s = ((self.s.wave_timer_ms.max(0) + 999) / 1000) as u32;
            let bonus = (rem_s + 3).clamp(4, 22);
            s.text_c(&format!("SPACE (+${} Bonus)", bonus), sb.x + sb.w * 0.5, sb.y + 35.0, 8.5, C_GOLD, 1.0);
        } else {
            s.text_c("FINAL WAVE", sb.x + sb.w * 0.5, sb.y + 25.0, 10.5, C_WHITE, 0.85);
        }

        // Win / Loss / Pause overlay banners inside grid center
        if self.s.phase == PHASE_WON {
            s.rect(118.0, 202.0, 306.0, 82.0, 8.0, C_HUD_BG, 0.92);
            s.rect_outline(118.0, 202.0, 306.0, 82.0, 8.0, 1.4, C_GOLD, 1.0);
            s.text_c("DESKTOP DEFENDED!", 271.0, 226.0, 15.0, C_GOLD, 1.0);
            s.text_c(&format!("Wave 30 Cleared · Score {}", self.s.score), 271.0, 250.0, 10.5, C_WHITE, 1.0);
            s.text_c("Press R or Restart to play again", 271.0, 268.0, 9.0, C_FROST_LT, 0.9);
        } else if self.s.phase == PHASE_LOST {
            s.rect(118.0, 202.0, 306.0, 82.0, 8.0, C_HUD_BG, 0.92);
            s.rect_outline(118.0, 202.0, 306.0, 82.0, 8.0, 1.4, C_RED, 1.0);
            s.text_c("OUT OF LIVES!", 271.0, 226.0, 15.0, C_RED, 1.0);
            s.text_c(
                &format!("Reached Wave {} · Kills {}", self.s.wave.max(1), self.s.kills),
                271.0,
                250.0,
                10.5,
                C_WHITE,
                1.0,
            );
            s.text_c("Press R or Restart to retry", 271.0, 268.0, 9.0, C_GOLD, 0.9);
        } else if self.s.paused != 0 {
            s.rect(175.0, 214.0, 192.0, 52.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(175.0, 214.0, 192.0, 52.0, 8.0, 1.2, C_AMBER, 1.0);
            s.text_c("PAUSED", 271.0, 234.0, 14.0, C_GOLD, 1.0);
            s.text_c("Press P or Pause icon to resume", 271.0, 252.0, 8.5, C_WHITE, 0.9);
        }

        // Portrait desk stationery framing above/below stage
        if vy0 < -32.0 {
            s.rect(vx0 + 16.0, -48.0, vx1 - vx0 - 32.0, 34.0, 6.0, C_STICKY_YEL, 0.92);
            s.rect_outline(vx0 + 16.0, -48.0, vx1 - vx0 - 32.0, 34.0, 6.0, 0.8, C_STICKY_YEL_DK, 0.9);
            s.text_c("DESKTOP TOWER DEFENSE", STAGE_W * 0.5, -31.0, 13.0, C_INK, 1.0);
        }
        if vy1 > STAGE_H + 32.0 {
            s.rect(vx0 + 16.0, STAGE_H + 14.0, vx1 - vx0 - 32.0, 44.0, 6.0, C_HUD_BG, 0.88);
            s.rect_outline(vx0 + 16.0, STAGE_H + 14.0, vx1 - vx0 - 32.0, 44.0, 6.0, 0.8, C_HUD_BORDER, 0.85);
            s.text_c(
                "TAP TOWER CARD -> TAP GRAPH GRID TO BUILD MAZE",
                STAGE_W * 0.5,
                STAGE_H + 30.0,
                9.5,
                C_WHITE,
                0.95,
            );
            s.text_c(
                &format!("TIME {}  |  BEST {}", wg::clock(self.s.elapsed_ms), self.best()),
                STAGE_W * 0.5,
                STAGE_H + 46.0,
                9.0,
                C_GOLD,
                0.95,
            );
        }
    }
}

impl Game for FieldTd {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[3];

    fn new() -> Self {
        let mut g = FieldTd {
            s: Save::default(),
            flow_h: [-1; CELLS],
            flow_v: [-1; CELLS],
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_shop: None,
            hover_send: false,
            hover_cell: None,
            hover_btn: 0,
            anim_phase: 0.0,
            key_events: 0,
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
        self.s.gold = self.starting_gold();
        for y in 0..ROWS {
            for x in 0..COLS {
                self.s.cells[y * COLS + x] = base_cell_kind(x, y);
            }
        }
        self.rebuild_flows();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_send = false;
        self.hover_cell = None;
        self.hover_btn = 0;
        self.anim_phase = 0.0;
        self.key_events = 0;
    }

    fn update(&mut self, input: &Input) -> u32 {
        let mut events = self.key_events;
        self.key_events = 0;

        if input.dt <= 0 {
            return events;
        }
        let dt_ms = input.dt;
        let dt_s = dt_ms as f32 / 1000.0;
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);
        self.anim_phase = (self.anim_phase + dt_s) % TAU;

        if self.s.phase != PHASE_PLAYING {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.phase == PHASE_WON {
                    wg::EV_WIN | wg::EV_GAMEOVER
                } else {
                    wg::EV_GAMEOVER | wg::EV_LOSE
                };
            }
            return 0;
        }

        // Keyboard grid cursor movement & A/B actions
        let dirs = self.s.key_repeat.dirs(input);
        if dirs != 0 {
            self.s.cursor_active = 1;
            let mut cx = self.s.cursor_x as isize;
            let mut cy = self.s.cursor_y as isize;
            if dirs & wg::LEFT != 0 {
                cx -= 1;
            }
            if dirs & wg::RIGHT != 0 {
                cx += 1;
            }
            if dirs & wg::UP != 0 {
                cy -= 1;
            }
            if dirs & wg::DOWN != 0 {
                cy += 1;
            }
            self.s.cursor_x = cx.clamp(1, (COLS - 2) as isize) as u32;
            self.s.cursor_y = cy.clamp(1, (ROWS - 2) as isize) as u32;
        }

        if input.pressed & wg::A != 0 {
            self.s.cursor_active = 1;
            let (gx, gy) = (self.s.cursor_x as usize, self.s.cursor_y as usize);
            if let Some(tidx) = self.tower_at(gx, gy) {
                if self.s.sel_tower == tidx as u32 {
                    events |= self.upgrade_selected_tower();
                } else {
                    self.s.sel_tower = tidx as u32;
                    events |= wg::EV_BLIP;
                }
            } else {
                self.s.sel_tower = NO_IDX;
                events |= self.try_place_tower(gx, gy, self.s.shop_sel as usize);
            }
        }

        if input.pressed & wg::B != 0 {
            if self.s.sel_tower != NO_IDX {
                events |= self.sell_selected_tower();
            } else {
                self.s.cursor_active = 1;
                self.s.shop_sel = (self.s.shop_sel + 1) % NUM_TOWERS as u32;
                events |= wg::EV_BLIP;
            }
        }

        if self.s.paused == 0 {
            let speed_mul = if self.s.fast_forward != 0 { 2 } else { 1 };
            let total_ms = dt_ms * speed_mul;
            let substeps = ((total_ms + 16) / 17).max(1);
            let mut rem = total_ms;
            for i in 0..substeps {
                let left = substeps - i;
                let step = rem / left;
                rem -= step;
                if step > 0 {
                    events |= self.step_sim(step);
                    if self.s.phase != PHASE_PLAYING {
                        break;
                    }
                }
            }
        }

        if self.s.phase != PHASE_PLAYING && self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            return if self.s.phase == PHASE_WON {
                wg::EV_WIN | wg::EV_GAMEOVER
            } else {
                wg::EV_GAMEOVER | wg::EV_LOSE
            };
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_shop =
            if p.inside { (0..NUM_TOWERS).find(|&i| Self::shop_rect(i).contains(p.x, p.y)) } else { None };
        self.hover_send = p.inside && Self::send_rect().contains(p.x, p.y);
        self.hover_cell = if p.inside { point_to_cell(p.x, p.y) } else { None };
        self.hover_btn = if p.inside && self.s.sel_tower != NO_IDX {
            if Self::target_btn_rect().contains(p.x, p.y) {
                1
            } else if Self::upgrade_btn_rect().contains(p.x, p.y) {
                2
            } else if Self::sell_btn_rect().contains(p.x, p.y) {
                3
            } else {
                0
            }
        } else {
            0
        };

        if p.pressed & wg::M_RIGHT != 0 {
            self.s.sel_tower = NO_IDX;
            return 0;
        }
        if p.pressed & wg::M_LEFT == 0 {
            return 0;
        }

        if let Some(icon) = self.hover_icon {
            match icon {
                Icon::Restart => {
                    self.restart_run();
                    return wg::EV_BLIP;
                }
                Icon::Pause => {
                    if self.s.phase == PHASE_PLAYING {
                        self.s.paused ^= 1;
                        return wg::EV_BLIP;
                    }
                    return 0;
                }
                Icon::FastForward => {
                    if self.s.phase == PHASE_PLAYING {
                        self.s.fast_forward ^= 1;
                        return wg::EV_BLIP;
                    }
                    return 0;
                }
                Icon::Go => {
                    return self.send_next_wave();
                }
                Icon::Undo => return 0,
            }
        }

        if self.s.phase != PHASE_PLAYING {
            return 0;
        }

        if self.hover_send {
            return self.send_next_wave();
        }

        if let Some(slot) = self.hover_shop {
            self.s.shop_sel = slot as u32;
            self.s.sel_tower = NO_IDX;
            return wg::EV_BLIP;
        }

        if self.s.sel_tower != NO_IDX {
            if Self::target_btn_rect().contains(p.x, p.y) {
                return self.cycle_target_mode();
            }
            if Self::upgrade_btn_rect().contains(p.x, p.y) {
                return self.upgrade_selected_tower();
            }
            if Self::sell_btn_rect().contains(p.x, p.y) {
                return self.sell_selected_tower();
            }
        }

        if let Some((gx, gy)) = self.hover_cell {
            if is_interior(gx, gy) {
                self.s.cursor_x = gx as u32;
                self.s.cursor_y = gy as u32;
                if let Some(tidx) = self.tower_at(gx, gy) {
                    self.s.sel_tower = tidx as u32;
                    return wg::EV_BLIP;
                }
                self.s.sel_tower = NO_IDX;
                return self.try_place_tower(gx, gy, self.s.shop_sel as usize);
            }
        }

        self.s.sel_tower = NO_IDX;
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart_run();
            self.key_events |= wg::EV_BLIP;
            return true;
        }
        if self.s.phase != PHASE_PLAYING {
            return false;
        }
        if code == 8 || code == 127 {
            if self.s.sel_tower != NO_IDX {
                self.key_events |= self.sell_selected_tower();
                return true;
            }
            return false;
        }
        if code == 27 {
            self.s.sel_tower = NO_IDX;
            return true;
        }
        match char::from_u32(code as u32) {
            Some(ch @ '1'..='6') => {
                self.s.shop_sel = (ch as u32) - ('1' as u32);
                self.s.sel_tower = NO_IDX;
                self.key_events |= wg::EV_BLIP;
                true
            }
            Some('0') => {
                self.s.sel_tower = NO_IDX;
                true
            }
            Some(' ' | 'n' | 'N') => {
                self.key_events |= self.send_next_wave();
                true
            }
            Some('u' | 'U') => {
                self.key_events |= self.upgrade_selected_tower();
                true
            }
            Some('s' | 'S') => {
                if self.s.sel_tower != NO_IDX {
                    self.key_events |= self.sell_selected_tower();
                    true
                } else {
                    false
                }
            }
            Some('t' | 'T') => {
                if self.s.sel_tower != NO_IDX {
                    self.key_events |= self.cycle_target_mode();
                    true
                } else {
                    false
                }
            }
            Some('f' | 'F') => {
                self.s.fast_forward ^= 1;
                self.key_events |= wg::EV_BLIP;
                true
            }
            Some('p' | 'P') => {
                self.s.paused ^= 1;
                self.key_events |= wg::EV_BLIP;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = 0x1000 | (self.s.opt[0] as u32 & 3);
        s.background(bg_key, |s| self.draw_desk_background(s));

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Subtle preview of active flow path along open cells? Or placed towers + range rings!
            for t in &self.s.towers {
                if t.active == 0 {
                    continue;
                }
                let (cx, cy) = cell_center(t.gx as usize, t.gy as usize);
                self.draw_tower_shape(s, t.kind, t.level, cx, cy, t.aim_angle, t.recoil, 1.0);
            }

            // Selected tower highlight & range ring
            let sel_idx = self.s.sel_tower as usize;
            if self.s.sel_tower != NO_IDX && sel_idx < MAX_TOWERS && self.s.towers[sel_idx].active != 0 {
                let t = self.s.towers[sel_idx];
                let (cx, cy) = cell_center(t.gx as usize, t.gy as usize);
                let lvl = (t.level.clamp(1, MAX_TOWER_LVL) - 1) as usize;
                let spec = &TOWER_SPECS[t.kind as usize];
                let range = spec.ranges[lvl];
                s.disc(cx, cy, range, spec.accent, 0.12);
                s.ring(cx, cy, range, 1.0, spec.color, 0.72);
                let x0 = GRID_X + t.gx as f32 * CELL;
                let y0 = GRID_Y + t.gy as f32 * CELL;
                s.rect_outline(x0, y0, CELL, CELL, 2.5, 1.3, C_GOLD, 0.95);
            }

            // Hover / keyboard cursor build ghost & range preview
            let preview_cell = self.hover_cell.or_else(|| {
                if self.s.cursor_active != 0 {
                    Some((self.s.cursor_x as usize, self.s.cursor_y as usize))
                } else {
                    None
                }
            });
            if let Some((gx, gy)) = preview_cell {
                if is_interior(gx, gy) && self.s.phase == PHASE_PLAYING {
                    let x0 = GRID_X + gx as f32 * CELL;
                    let y0 = GRID_Y + gy as f32 * CELL;
                    if let Some(tidx) = self.tower_at(gx, gy) {
                        if self.s.sel_tower != tidx as u32 {
                            let t = self.s.towers[tidx];
                            let (cx, cy) = cell_center(gx, gy);
                            let lvl = (t.level.clamp(1, MAX_TOWER_LVL) - 1) as usize;
                            let range = TOWER_SPECS[t.kind as usize].ranges[lvl];
                            s.ring(cx, cy, range, 0.85, C_INK, 0.35);
                            s.rect_outline(x0, y0, CELL, CELL, 2.5, 1.0, C_AMBER, 0.75);
                        }
                    } else if self.s.cells[gy * COLS + gx] == CELL_EMPTY {
                        let kind = self.s.shop_sel as usize;
                        let spec = &TOWER_SPECS[kind];
                        let ok = self.s.gold >= spec.costs[0] && self.can_place_without_blocking(gx, gy);
                        let (cx, cy) = cell_center(gx, gy);
                        let pcol = if ok { C_GREEN } else { C_RED };
                        s.disc(cx, cy, spec.ranges[0], pcol, 0.10);
                        s.ring(cx, cy, spec.ranges[0], 0.9, pcol, 0.55);
                        s.rect(x0 + 1.0, y0 + 1.0, CELL - 2.0, CELL - 2.0, 2.5, pcol, 0.18);
                        s.rect_outline(x0, y0, CELL, CELL, 2.5, 1.0, pcol, 0.85);
                        self.draw_tower_shape(s, kind as u32, 1, cx, cy, -PI * 0.5, 0.0, 0.52);
                    }
                }
            }

            // Blocked placement crimson flash
            if self.s.block_flash_ms > 0 {
                let a = (self.s.block_flash_ms as f32 / 600.0).clamp(0.0, 1.0);
                let x0 = GRID_X + self.s.block_gx as f32 * CELL;
                let y0 = GRID_Y + self.s.block_gy as f32 * CELL;
                s.rect(x0, y0, CELL, CELL, 2.5, C_RED, 0.55 * a);
                s.rect_outline(x0, y0, CELL, CELL, 2.5, 1.4, C_RED, a);
            }

            self.draw_creeps(s);
            self.draw_shots_and_rings(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_panels_and_hud(s);
    }

    fn moving(&self) -> bool {
        (self.s.phase == PHASE_PLAYING && self.s.paused == 0)
            || self.s.block_flash_ms > 0
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let icon_id = match self.hover_icon {
            Some(Icon::Go) => 1u8,
            Some(Icon::FastForward) => 2,
            Some(Icon::Pause) => 3,
            Some(Icon::Restart) => 4,
            _ => 0,
        };
        let shop_id = self.hover_shop.map_or(255u8, |v| v as u8);
        let (hx, hy) = self.hover_cell.map_or((255u8, 255u8), |(x, y)| (x as u8, y as u8));
        h = hash(h, &[icon_id, shop_id, self.hover_send as u8, self.hover_btn, hx, hy]);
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
        self.s.phase != PHASE_PLAYING
    }

    fn won(&self) -> bool {
        self.s.phase == PHASE_WON
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.wave.max(1) as i32,
            1 => self.s.kills as i32,
            2 => self.s.lives as i32,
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
        if self.s.phase > PHASE_LOST
            || self.s.paused > 1
            || self.s.fast_forward > 1
            || self.s.gameover_emitted > 1
            || self.s.elapsed_ms < 0
            || self.s.wave_timer_ms < 0
            || self.s.wave_timer_ms > 60_000
            || self.s.wave > MAX_WAVES
            || self.s.lives > MAX_LIVES
            || self.s.shop_sel >= NUM_TOWERS as u32
            || self.s.cursor_x >= COLS as u32
            || self.s.cursor_y >= ROWS as u32
            || self.s.cursor_active > 1
            || self.s.block_gx >= COLS as u32
            || self.s.block_gy >= ROWS as u32
            || self.s.block_flash_ms < 0
        {
            return false;
        }
        if self.s.sel_tower != NO_IDX && (self.s.sel_tower as usize) >= MAX_TOWERS {
            return false;
        }
        if self.s.sel_tower != NO_IDX && self.s.towers[self.s.sel_tower as usize].active == 0 {
            return false;
        }
        for y in 0..ROWS {
            for x in 0..COLS {
                let c = self.s.cells[y * COLS + x];
                if c > CELL_TOWER {
                    return false;
                }
                if !is_interior(x, y) {
                    if c != base_cell_kind(x, y) {
                        return false;
                    }
                } else if c != CELL_EMPTY && c != CELL_TOWER {
                    return false;
                }
            }
        }
        for t in &self.s.towers {
            if t.active > 1 {
                return false;
            }
            if t.active == 1 {
                if t.kind >= NUM_TOWERS as u32
                    || !(1..=MAX_TOWER_LVL).contains(&t.level)
                    || t.target_mode > TARGET_WEAK
                    || !is_interior(t.gx as usize, t.gy as usize)
                    || self.s.cells[t.gy as usize * COLS + t.gx as usize] != CELL_TOWER
                    || !t.aim_angle.is_finite()
                    || !t.recoil.is_finite()
                    || t.cooldown_ms < 0
                {
                    return false;
                }
            }
        }
        for c in &self.s.creeps {
            if c.active > 1 {
                return false;
            }
            if c.active == 1 {
                if c.kind > CREEP_BOSS
                    || c.lane > 1
                    || c.flying > 1
                    || c.immune > 1
                    || c.split_gen > 1
                    || c.exiting > 1
                    || c.next_gx >= COLS as u32
                    || c.next_gy >= ROWS as u32
                    || !c.x.is_finite()
                    || !c.y.is_finite()
                    || !c.vx.is_finite()
                    || !c.vy.is_finite()
                    || !c.angle.is_finite()
                    || !c.hp.is_finite()
                    || !c.max_hp.is_finite()
                    || !c.speed.is_finite()
                    || !c.slow_factor.is_finite()
                    || c.max_hp <= 0.0
                    || c.speed <= 0.0
                    || !(0.1..=1.0).contains(&c.slow_factor)
                    || c.slow_ms < 0
                    || c.stun_ms < 0
                    || c.hit_flash_ms < 0
                {
                    return false;
                }
            }
        }
        for sh in &self.s.shots {
            if sh.active > 1 {
                return false;
            }
            if sh.active == 1 {
                if sh.kind >= NUM_TOWERS as u32
                    || (sh.target_idx != NO_IDX && (sh.target_idx as usize) >= MAX_CREEPS)
                    || !sh.x.is_finite()
                    || !sh.y.is_finite()
                    || !sh.vx.is_finite()
                    || !sh.vy.is_finite()
                    || !sh.tx.is_finite()
                    || !sh.ty.is_finite()
                    || !sh.speed.is_finite()
                    || !sh.damage.is_finite()
                    || !sh.splash.is_finite()
                    || !sh.slow_pct.is_finite()
                    || !sh.dist_left.is_finite()
                {
                    return false;
                }
            }
        }
        for r in &self.s.rings {
            if r.active > 1 {
                return false;
            }
            if r.active == 1
                && (!r.x.is_finite() || !r.y.is_finite() || !r.r_max.is_finite() || r.age_ms < 0 || r.life_ms <= 0)
            {
                return false;
            }
        }
        for sp in &self.s.spawners {
            if sp.active > 1 {
                return false;
            }
            if sp.active == 1 && (sp.wave == 0 || sp.wave > MAX_WAVES || sp.remaining > 128 || sp.interval_ms <= 0) {
                return false;
            }
        }

        self.rebuild_flows();
        if !Self::flows_valid(&self.flow_h, &self.flow_v) {
            return false;
        }
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_send = false;
        self.hover_cell = None;
        self.hover_btn = 0;
        self.key_events = 0;
        true
    }
}

wg::game!(FieldTd);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn plan_to_screen(x: f32, y: f32) -> (i32, i32) {
        let sc = &WG_GAME.get().screen;
        ((sc.ox + x * sc.k).round() as i32, (sc.oy + y * sc.k).round() as i32)
    }

    fn click_plan(x: f32, y: f32) -> i32 {
        let (sx, sy) = plan_to_screen(x, y);
        wg_mouse(sx, sy, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(sx, sy, 0);
        ev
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
    fn init_and_difficulty_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(900, 650);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 20);
        assert_eq!(wg_stat(3), -1);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        let easy_gold = WG_GAME.get().game.s.gold;

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let norm_gold = WG_GAME.get().game.s.gold;

        assert_eq!(wg_option(0, 2), 2);
        wg_init(42);
        let hard_gold = WG_GAME.get().game.s.gold;

        assert!(easy_gold > norm_gold && norm_gold > hard_gold);
        assert_eq!(wg_option(0, 99), 2);
        assert_eq!(wg_option(1, 0), -1);
    }

    #[test]
    fn tower_placement_and_bfs_anti_blocking_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0); // Easy: $100 gold -> enough for 18 Pellet towers ($5 each)
        wg_init(77);
        wg_resize(900, 650);

        // Place a vertical wall across column 10 from row 1..18, leaving row 18 for last
        for gy in 1..ROWS - 2 {
            let (cx, cy) = cell_center(10, gy);
            let ev = click_plan(cx, cy);
            assert_ne!(ev & wg::EV_BLIP as i32, 0, "expected cell (10, {gy}) placement to succeed");
            assert_eq!(WG_GAME.get().game.s.cells[gy * COLS + 10], CELL_TOWER);
        }

        // Check bfs_flow still reaches West->East via the sole remaining gap at (10, 18)
        {
            let g = &WG_GAME.get().game;
            assert!(g.flow_h[8 * COLS] > 0);
            assert!(flow_step(COLS, ROWS, &g.flow_h, 0, 8).is_some());
            assert!(g.flow_v[11] > 0);
        }

        // Now try to seal the final gap at (10, 18) -> MUST be rejected as BLOCKED!
        let gold_before = WG_GAME.get().game.s.gold;
        let (bx, by) = cell_center(10, ROWS - 2);
        let ev_block = click_plan(bx, by);
        assert_ne!(ev_block & wg::EV_HIT as i32, 0);
        assert_eq!(WG_GAME.get().game.s.gold, gold_before);
        assert_eq!(WG_GAME.get().game.s.cells[(ROWS - 2) * COLS + 10], CELL_EMPTY);
        assert!(WG_GAME.get().game.s.block_flash_ms > 0);

        // Also test keyboard DIRS + A placement at cursor (8, 5)
        WG_GAME.get().game.s.cursor_x = 8;
        WG_GAME.get().game.s.cursor_y = 5;
        let ev_kb = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_kb & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.cells[5 * COLS + 8], CELL_TOWER);

        // Test trapping an active ground creep at (4, 4) inside a 4-wall pocket is rejected
        for (tx, ty) in [(4usize, 3usize), (3, 4), (5, 4)] {
            let (px, py) = cell_center(tx, ty);
            click_plan(px, py);
        }
        {
            let g = &mut WG_GAME.get().game;
            let (cx, cy) = cell_center(4, 4);
            g.s.creeps[0] = Creep {
                id: 999,
                x: cx,
                y: cy,
                vx: 0.0,
                vy: 1.0,
                angle: PI * 0.5,
                hp: 20.0,
                max_hp: 20.0,
                speed: 40.0,
                slow_factor: 1.0,
                next_gx: 4,
                next_gy: 4,
                lane: 0,
                kind: CREEP_NORMAL,
                wave: 1,
                bounty: 1,
                active: 1,
                ..Creep::default()
            };
        }
        let gold_trap = WG_GAME.get().game.s.gold;
        let (tx, ty) = cell_center(4, 5);
        let ev_trap = click_plan(tx, ty);
        assert_ne!(ev_trap & wg::EV_HIT as i32, 0);
        assert_eq!(WG_GAME.get().game.s.gold, gold_trap);
        assert_eq!(WG_GAME.get().game.s.cells[5 * COLS + 4], CELL_EMPTY);
    }

    #[test]
    fn wave_combat_kills_gold_upgrade_and_sell() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0); // Easy: $100 gold
        wg_init(101);
        wg_resize(900, 650);

        // Build 2 Dart ($40 each -> $80) + 2 Pellet ($5 each -> $10) near center-left
        assert_eq!(wg_key('3' as i32), 1); // Dart
        let (d1x, d1y) = cell_center(4, 9);
        click_plan(d1x, d1y);
        let (d2x, d2y) = cell_center(12, 4);
        click_plan(d2x, d2y);

        assert_eq!(wg_key('1' as i32), 1); // Pellet
        let (p1x, p1y) = cell_center(2, 8);
        click_plan(p1x, p1y);
        let (p2x, p2y) = cell_center(11, 2);
        click_plan(p2x, p2y);

        let gold_pre_wave = WG_GAME.get().game.s.gold;
        // Send Wave 1 early via SPACE -> bonus gold
        assert_eq!(wg_key(' ' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(0), 1);
        assert!(WG_GAME.get().game.s.gold > gold_pre_wave);

        // Run simulation frames until creeps die
        for _ in 0..360 {
            wg_frame(0, 50);
        }
        assert!(wg_stat(1) >= 4, "expected creeps killed, got {}", wg_stat(1));
        assert!(wg_score() > 0);
        assert!(wg_best(wg_score() as i32) >= wg_score() as i32);

        // Select Pellet at (2, 8), cycle target mode, upgrade to Lv 2, then sell
        click_plan(p1x, p1y);
        assert_ne!(WG_GAME.get().game.s.sel_tower, NO_IDX);
        assert_eq!(wg_key('t' as i32), 1);
        let tidx = WG_GAME.get().game.s.sel_tower as usize;
        assert_eq!(WG_GAME.get().game.s.towers[tidx].target_mode, TARGET_STRONG);

        let gold_before_upg = WG_GAME.get().game.s.gold;
        assert_eq!(wg_key('u' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.towers[tidx].level, 2);
        assert_eq!(WG_GAME.get().game.s.gold, gold_before_upg - 10); // Pellet Lv2 costs $10

        let gold_before_sell = WG_GAME.get().game.s.gold;
        assert_eq!(wg_key('s' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.cells[8 * COLS + 2], CELL_EMPTY);
        // Invested 5 + 10 = 15, 75% refund = 11
        assert_eq!(WG_GAME.get().game.s.gold, gold_before_sell + 11);
    }

    #[test]
    fn zero_lives_loss_emits_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(19);
        wg_resize(900, 650);

        // Send waves 1 and 2 immediately with no towers built so 20+ creeps leak
        assert_eq!(wg_key('n' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_key('n' as i32), 1);

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut lose_hits = 0;
        for _ in 0..300 {
            let ev = wg_frame(0, 100);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev, expected);
                lose_hits += 1;
            }
        }
        assert_eq!(lose_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(2), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn wave_30_win_emits_win_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(202);
        wg_resize(900, 650);

        // Place a Wave 30 defense and clear Wave 30 cleanly
        {
            let g = &mut WG_GAME.get().game;
            g.s.wave = MAX_WAVES;
            g.s.spawners = [WaveSpawner::default(); MAX_SPAWNERS];
            g.s.creeps = [Creep::default(); MAX_CREEPS];
            g.s.score = 1000;
        }
        let ev = wg_frame(0, 16);
        let expected = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        assert_eq!(ev, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), MAX_WAVES as i32);
        assert_eq!(wg_score(), 1000 + MAX_LIVES * 50);

        for _ in 0..15 {
            assert_eq!(wg_frame(0, 16), 0);
            assert_eq!(wg_won(), 1);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(88);
        wg_resize(900, 650);

        assert_eq!(wg_key('2' as i32), 1); // Squirt
        let (sx, sy) = cell_center(3, 9);
        click_plan(sx, sy);
        assert_eq!(wg_key(' ' as i32), 1);
        for _ in 0..180 {
            wg_frame(0, 50);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_wave = wg_stat(0);
        let saved_kills = wg_stat(1);
        let saved_lives = wg_stat(2);
        let saved_gold = WG_GAME.get().game.s.gold;
        assert!(saved_kills >= 1);

        for _ in 0..80 {
            wg_frame(0, 50);
        }

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_wave);
        assert_eq!(wg_stat(1), saved_kills);
        assert_eq!(wg_stat(2), saved_lives);
        assert_eq!(WG_GAME.get().game.s.gold, saved_gold);
        assert!(FieldTd::flows_valid(&WG_GAME.get().game.flow_h, &WG_GAME.get().game.flow_v));

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(2), MAX_LIVES as i32);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_controls() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);

        // Place multiple tower types & trigger Frost/Bash/Swarm visuals
        WG_GAME.get().game.s.gold = 500;
        for (k, gx, gy) in [('1', 3, 8), ('2', 4, 9), ('3', 5, 10), ('4', 6, 11), ('5', 7, 9), ('6', 8, 10)] {
            assert_eq!(wg_key(k as i32), 1);
            let (cx, cy) = cell_center(gx, gy);
            click_plan(cx, cy);
        }
        wg_resize(900, 650);

        // Click Icon::Go, Icon::FastForward, Icon::Pause via controls row
        let row = FieldTd::controls_row();
        click_plan(row[0].x, row[0].y);
        assert_eq!(wg_stat(0), 1);
        click_plan(row[1].x, row[1].y);
        assert_eq!(WG_GAME.get().game.s.fast_forward, 1);
        click_plan(row[2].x, row[2].y);
        assert_eq!(WG_GAME.get().game.s.paused, 1);
        assert_eq!(wg_key('p' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.paused, 0);

        for _ in 0..45 {
            wg_frame(0, 50);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 32, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 32, "portrait had only {port_colors} colors");

        // Test B cycles shop selection when no tower selected, and Icon::Restart + R restart cleanly
        WG_GAME.get().game.s.sel_tower = NO_IDX;
        let prev_sel = WG_GAME.get().game.s.shop_sel;
        wg_frame(wg::B as i32, 16);
        assert_eq!(WG_GAME.get().game.s.shop_sel, (prev_sel + 1) % NUM_TOWERS as u32);

        click_plan(row[3].x, row[3].y);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 20);
        assert_eq!(WG_GAME.get().game.s.fast_forward, 0);

        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(2), 20);
    }
}
