//! Age of War — native `wasmgame-wg` port decoded from `age_of_war.swf`
//! (`flash/decoded/age-of-war/meta.json`, stage `650x450` @ 40 fps).
//!
//! Decoded ActionScript references and authentic mechanics:
//! - `meta.json`: stage `650.0 x 450.0`, `40.0 fps`, warm desert-sand (`#ceab73`,
//!   `#f2ede1`, `#ffead5`), deep crimson (`#660000`, `#990000`), sunlit gold (`#eed600`,
//!   `#fef292`, `#ffff00`), and charcoal stone (`#333333`, `#666666`, `#999999`).
//! - `scripts/frame_13/DoAction.as`:
//!   - `EN`, `ES`: 5-Age troop roster (`Melee`, `Ranged`, `Heavy` per Age:
//!     Age 1 Stone `Clubman` `$15` / `Slingshot` `$25` / `Dino Rider` `$100`;
//!     Age 2 Castle `Footman` `$50` / `Archer` `$75` / `Knight` `$200`;
//!     Age 3 Renaissance `Duelist` `$150` / `Musketeer` `$200` / `Cannoneer` `$400`;
//!     Age 4 Modern `Rifleman` `$400` / `Grenadier` `$600` / `Tank` `$1200`;
//!     Age 5 Future `God's Blade` `$1500` / `Laser Blaster` `$2200` / `Super Soldier` `$5000`).
//!   - `TU`, `TS`: Base defense turrets across 5 Ages (`Rock Slingshot`, `Catapult`,
//!     `Double Cannon`, `Missile Battery`, `Ion Turret`), fire cooldowns, damage, and ranges.
//!   - `EV`: XP thresholds for Age evolution (`tech_level` 1..=5).
//! - `scripts/frame_13/DoAction_3.as`:
//!   - `create_game()`: starting `cash = 175`, player & enemy `health = 500`, `max_health = 500`,
//!     left player fortress vs right enemy fortress across a scrolling battlefield (`WORLD_W = 1100`),
//!     and `end_game(win)` on base collapse.
//! - `scripts/DefineSprite_699_ennemy/frame_1/DoAction.as`:
//!   - Difficulty multipliers (`diff = 1/2/3` -> `1.0x`, `1.3x`, `2.0x` enemy HP & damage),
//!     friendly troop stacking (`closest_dist > limit`) with ranged fire over front-line units
//!     (`ed < range_shoot`), kill bounty `round(cost * 1.3)`, XP (`reward * 2` on kill,
//!     `reward / 2` on friendly loss).
//! - `scripts/DefineSprite_212_menu/frame_1/DoAction.as`:
//!   - 5-slot training queue (`tray[0..5]`), training progress bar, and edge-hover camera scroll.
//! - `scripts/DefineButton2_188/BUTTONCONDACTION on(press).as`:
//!   - Age evolution grants `+300 * new_tech_level` to base `health` and `max_health`.
//! - `scripts/DefineSprite_78/frame_1/DoAction.as` & `DefineSprite_978_special1`..`976_special5`:
//!   - Special Attack recharge meter (`timer` starting charged) and 5 era specials:
//!     `Meteor Shower`, `Flaming Arrow Volley`, `Divine Healing & Smite`,
//!     `Carpet Bomber Airstrike`, and `Orbital Laser Beam`.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x414F_5701;
const FLASH_FPS: f32 = 40.0;

const STAGE_W: f32 = 650.0;
const STAGE_H: f32 = 450.0;
const WORLD_W: f32 = 1100.0;
const MAX_CAM_X: f32 = WORLD_W - STAGE_W; // 450.0

const GROUND_Y: f32 = 380.0;
const PLAYER_BASE_X: f32 = 76.0;
const PLAYER_BASE_EDGE: f32 = 134.0;
const PLAYER_SPAWN_X: f32 = 144.0;
const PLAYER_TURRET_X: f32 = 118.0;

const ENEMY_BASE_X: f32 = 1024.0;
const ENEMY_BASE_EDGE: f32 = 966.0;
const ENEMY_SPAWN_X: f32 = 956.0;
const ENEMY_TURRET_X: f32 = 982.0;

const TURRET_Y: f32 = 286.0;

const INITIAL_GOLD: f32 = 175.0;
const INITIAL_BASE_HP: f32 = 500.0;
const SPECIAL_RECHARGE_S: f32 = 30.0;

const MAX_AGES: usize = 5;
const MAX_QUEUE: usize = 5;
const MAX_UNITS: usize = 40;
const MAX_PROJS: usize = 64;
const MAX_BEAMS: usize = 16;

const UNIT_FREE: u32 = 0;
const UNIT_ALIVE: u32 = 1;
const UNIT_DYING: u32 = 2;

const SIDE_PLAYER: u32 = 1;
const SIDE_ENEMY: u32 = 2;

const STATE_IDLE: u32 = 0;
const STATE_WALK: u32 = 1;
const STATE_MELEE: u32 = 2;
const STATE_SHOOT: u32 = 3;
const STATE_SHOOTWALK: u32 = 4;
const STATE_DIE: u32 = 5;

const OUTCOME_NONE: u32 = 0;
const OUTCOME_WIN: u32 = 1;
const OUTCOME_LOSE: u32 = 2;

// Projectile kinds
const PROJ_STONE: u32 = 0;
const PROJ_ARROW: u32 = 1;
const PROJ_BOULDER: u32 = 2;
const PROJ_BULLET: u32 = 3;
const PROJ_CANNON: u32 = 4;
const PROJ_MISSILE: u32 = 5;
const PROJ_LASER: u32 = 6;
const PROJ_METEOR: u32 = 7;
const PROJ_FIRE_ARROW: u32 = 8;
const PROJ_BOMB: u32 = 9;

// HUD layout constants (in 650x450 plan coordinates)
const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 22.0;
const CMD_Y: f32 = 38.0;
const CMD_W: f32 = 88.0;
const CMD_H: f32 = 46.0;
const CMD_GAP: f32 = 6.0;
const CMD_X0: f32 = 10.0;

const PAN_LEFT_RECT: Rect = Rect::new(82.0, 416.0, 26.0, 24.0);
const PAN_BAR_RECT: Rect = Rect::new(112.0, 416.0, 426.0, 24.0);
const PAN_RIGHT_RECT: Rect = Rect::new(542.0, 416.0, 26.0, 24.0);

// Color palette anchored to `flash/decoded/age-of-war/meta.json` & era art
const C_WHITE: u32 = hex(0xffffff);
const C_CREAM: u32 = hex(0xf2ede1);
const C_PEACH: u32 = hex(0xffead5);
const C_INK: u32 = hex(0x0b0d12);
const C_DARK_GREY: u32 = hex(0x333333);
const C_CHARCOAL: u32 = hex(0x373737);
const C_MID_GREY: u32 = hex(0x666666);
const C_SLATE_GREY: u32 = hex(0x7b7b7b);
const C_LIGHT_GREY: u32 = hex(0x999999);
const C_SAND_GOLD: u32 = hex(0xceab73);
const C_GOLD: u32 = hex(0xeed600);
const C_LIGHT_GOLD: u32 = hex(0xfef292);
const C_YELLOW: u32 = hex(0xffff00);
const C_CORAL: u32 = hex(0xff6666);
const C_CRIMSON: u32 = hex(0x990000);
const C_RED_BRIGHT: u32 = hex(0xe63946);
const C_PLAYER_BLUE: u32 = hex(0x2b6cb0);
const C_PLAYER_LIGHT: u32 = hex(0x5aa9ff);
const C_HP_GREEN: u32 = hex(0x38d958);
const C_HP_AMBER: u32 = hex(0xffb703);
const C_CYAN: u32 = hex(0x2de2e6);
const C_MAGENTA: u32 = hex(0xe056fd);
const C_ORANGE: u32 = hex(0xff8c24);
const C_WOOD: u32 = hex(0x8b5a2b);
const C_WOOD_DARK: u32 = hex(0x523418);
const C_DINO_GREEN: u32 = hex(0x4ea843);
const C_DINO_DARK: u32 = hex(0x2b6826);
const C_OLIVE: u32 = hex(0x566b43);
const C_OLIVE_DARK: u32 = hex(0x36452a);
const C_HUD_BG: u32 = hex(0x111723);
const C_HUD_PANEL: u32 = hex(0x1b2436);
const C_HUD_BORDER: u32 = hex(0x4a5e82);

const EVOLVE_XP: [u32; 4] = [700, 2200, 6000, 16000];
const AGE_NAMES: [&str; MAX_AGES] = ["STONE", "CASTLE", "RENAISSANCE", "MODERN", "FUTURE"];
const DIFF_NAMES: [&str; 3] = ["NORMAL", "HARDER", "IMPOSSIBLE"];
const SPECIAL_NAMES: [&str; MAX_AGES] = ["METEOR", "ARROWS", "DIVINE", "BOMBER", "ORBITAL"];

#[derive(Clone, Copy)]
struct UnitDef {
    name: &'static str,
    cost: u32,
    train_s: f32,
    hp: f32,
    dmg_melee: f32,
    dmg_ranged: f32,
    rng_melee: f32,
    rng_shoot: f32,
    speed: f32,
    hit_cd: f32,
    half_w: f32,
    height: f32,
    proj_kind: u32,
}

const UNITS: [[UnitDef; 3]; MAX_AGES] = [
    // Age 1: Stone Age
    [
        UnitDef {
            name: "CLUBMAN",
            cost: 15,
            train_s: 1.0,
            hp: 55.0,
            dmg_melee: 16.0,
            dmg_ranged: 0.0,
            rng_melee: 24.0,
            rng_shoot: 0.0,
            speed: 38.0,
            hit_cd: 0.65,
            half_w: 11.0,
            height: 32.0,
            proj_kind: PROJ_STONE,
        },
        UnitDef {
            name: "SLINGSHOT",
            cost: 25,
            train_s: 1.0,
            hp: 42.0,
            dmg_melee: 10.0,
            dmg_ranged: 9.0,
            rng_melee: 22.0,
            rng_shoot: 125.0,
            speed: 36.0,
            hit_cd: 0.72,
            half_w: 10.0,
            height: 31.0,
            proj_kind: PROJ_STONE,
        },
        UnitDef {
            name: "DINO RIDER",
            cost: 100,
            train_s: 2.2,
            hp: 170.0,
            dmg_melee: 42.0,
            dmg_ranged: 0.0,
            rng_melee: 46.0,
            rng_shoot: 0.0,
            speed: 40.0,
            hit_cd: 0.85,
            half_w: 19.0,
            height: 44.0,
            proj_kind: PROJ_STONE,
        },
    ],
    // Age 2: Castle Age
    [
        UnitDef {
            name: "FOOTMAN",
            cost: 50,
            train_s: 1.4,
            hp: 110.0,
            dmg_melee: 35.0,
            dmg_ranged: 0.0,
            rng_melee: 26.0,
            rng_shoot: 0.0,
            speed: 38.0,
            hit_cd: 0.70,
            half_w: 12.0,
            height: 34.0,
            proj_kind: PROJ_ARROW,
        },
        UnitDef {
            name: "ARCHER",
            cost: 75,
            train_s: 1.2,
            hp: 85.0,
            dmg_melee: 20.0,
            dmg_ranged: 16.0,
            rng_melee: 24.0,
            rng_shoot: 150.0,
            speed: 37.0,
            hit_cd: 0.72,
            half_w: 11.0,
            height: 33.0,
            proj_kind: PROJ_ARROW,
        },
        UnitDef {
            name: "KNIGHT",
            cost: 200,
            train_s: 2.4,
            hp: 320.0,
            dmg_melee: 68.0,
            dmg_ranged: 0.0,
            rng_melee: 56.0,
            rng_shoot: 0.0,
            speed: 42.0,
            hit_cd: 0.85,
            half_w: 20.0,
            height: 46.0,
            proj_kind: PROJ_ARROW,
        },
    ],
    // Age 3: Renaissance
    [
        UnitDef {
            name: "DUELIST",
            cost: 150,
            train_s: 1.5,
            hp: 230.0,
            dmg_melee: 78.0,
            dmg_ranged: 0.0,
            rng_melee: 28.0,
            rng_shoot: 0.0,
            speed: 42.0,
            hit_cd: 0.62,
            half_w: 12.0,
            height: 35.0,
            proj_kind: PROJ_BULLET,
        },
        UnitDef {
            name: "MUSKETEER",
            cost: 200,
            train_s: 1.4,
            hp: 180.0,
            dmg_melee: 40.0,
            dmg_ranged: 36.0,
            rng_melee: 26.0,
            rng_shoot: 165.0,
            speed: 38.0,
            hit_cd: 0.78,
            half_w: 12.0,
            height: 35.0,
            proj_kind: PROJ_BULLET,
        },
        UnitDef {
            name: "CANNONEER",
            cost: 400,
            train_s: 2.8,
            hp: 640.0,
            dmg_melee: 130.0,
            dmg_ranged: 55.0,
            rng_melee: 36.0,
            rng_shoot: 145.0,
            speed: 32.0,
            hit_cd: 1.05,
            half_w: 18.0,
            height: 38.0,
            proj_kind: PROJ_CANNON,
        },
    ],
    // Age 4: Modern Age
    [
        UnitDef {
            name: "RIFLEMAN",
            cost: 400,
            train_s: 1.5,
            hp: 420.0,
            dmg_melee: 115.0,
            dmg_ranged: 45.0,
            rng_melee: 30.0,
            rng_shoot: 145.0,
            speed: 40.0,
            hit_cd: 0.65,
            half_w: 12.0,
            height: 35.0,
            proj_kind: PROJ_BULLET,
        },
        UnitDef {
            name: "GRENADIER",
            cost: 600,
            train_s: 1.8,
            hp: 360.0,
            dmg_melee: 70.0,
            dmg_ranged: 75.0,
            rng_melee: 28.0,
            rng_shoot: 180.0,
            speed: 37.0,
            hit_cd: 0.90,
            half_w: 13.0,
            height: 36.0,
            proj_kind: PROJ_BOULDER,
        },
        UnitDef {
            name: "TANK",
            cost: 1200,
            train_s: 3.2,
            hp: 1400.0,
            dmg_melee: 290.0,
            dmg_ranged: 120.0,
            rng_melee: 72.0,
            rng_shoot: 205.0,
            speed: 34.0,
            hit_cd: 1.10,
            half_w: 25.0,
            height: 38.0,
            proj_kind: PROJ_CANNON,
        },
    ],
    // Age 5: Future Age
    [
        UnitDef {
            name: "GOD BLADE",
            cost: 1500,
            train_s: 1.6,
            hp: 1150.0,
            dmg_melee: 280.0,
            dmg_ranged: 0.0,
            rng_melee: 42.0,
            rng_shoot: 0.0,
            speed: 45.0,
            hit_cd: 0.56,
            half_w: 14.0,
            height: 40.0,
            proj_kind: PROJ_LASER,
        },
        UnitDef {
            name: "BLASTER",
            cost: 2200,
            train_s: 1.8,
            hp: 920.0,
            dmg_melee: 150.0,
            dmg_ranged: 145.0,
            rng_melee: 34.0,
            rng_shoot: 195.0,
            speed: 41.0,
            hit_cd: 0.58,
            half_w: 13.0,
            height: 38.0,
            proj_kind: PROJ_LASER,
        },
        UnitDef {
            name: "SUPER SOLDIER",
            cost: 5000,
            train_s: 3.0,
            hp: 3600.0,
            dmg_melee: 450.0,
            dmg_ranged: 360.0,
            rng_melee: 52.0,
            rng_shoot: 215.0,
            speed: 38.0,
            hit_cd: 0.80,
            half_w: 19.0,
            height: 48.0,
            proj_kind: PROJ_LASER,
        },
    ],
];

#[derive(Clone, Copy)]
struct TurretDef {
    name: &'static str,
    cost: u32,
    range: f32,
    dmg: f32,
    cd: f32,
    proj_kind: u32,
    proj_speed: f32,
    splash: f32,
}

const TURRETS: [TurretDef; MAX_AGES] = [
    TurretDef {
        name: "SLING TURRET",
        cost: 100,
        range: 360.0,
        dmg: 14.0,
        cd: 0.75,
        proj_kind: PROJ_STONE,
        proj_speed: 340.0,
        splash: 0.0,
    },
    TurretDef {
        name: "CATAPULT",
        cost: 250,
        range: 420.0,
        dmg: 40.0,
        cd: 1.35,
        proj_kind: PROJ_BOULDER,
        proj_speed: 310.0,
        splash: 34.0,
    },
    TurretDef {
        name: "DBL CANNON",
        cost: 600,
        range: 480.0,
        dmg: 75.0,
        cd: 1.15,
        proj_kind: PROJ_CANNON,
        proj_speed: 430.0,
        splash: 28.0,
    },
    TurretDef {
        name: "MISSILE POD",
        cost: 1400,
        range: 530.0,
        dmg: 125.0,
        cd: 0.95,
        proj_kind: PROJ_MISSILE,
        proj_speed: 490.0,
        splash: 42.0,
    },
    TurretDef {
        name: "ION TURRET",
        cost: 3500,
        range: 580.0,
        dmg: 175.0,
        cd: 0.55,
        proj_kind: PROJ_LASER,
        proj_speed: 680.0,
        splash: 24.0,
    },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Unit {
    pub active: u32,
    pub side: u32,
    pub age: u32,
    pub kind: u32,
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub dmg_melee: f32,
    pub dmg_ranged: f32,
    pub rng_melee: f32,
    pub rng_shoot: f32,
    pub speed: f32,
    pub reward: u32,
    pub attack_cd: f32,
    pub attack_anim: f32,
    pub walk_phase: f32,
    pub hurt_flash: f32,
    pub die_timer: f32,
    pub state: u32,
}
unsafe impl Plain for Unit {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Projectile {
    pub active: u32,
    pub side: u32,
    pub kind: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub gravity: f32,
    pub dmg: f32,
    pub splash: f32,
    pub rot: f32,
}
unsafe impl Plain for Projectile {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SpecialBeam {
    pub active: u32,
    pub kind: u32,
    pub x: f32,
    pub age: f32,
    pub life: f32,
}
unsafe impl Plain for SpecialBeam {}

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
    pub outcome: u32,
    pub fast_forward: u32,
    pub player_age: u32,
    pub enemy_age: u32,
    pub player_hp: f32,
    pub player_max_hp: f32,
    pub enemy_hp: f32,
    pub enemy_max_hp: f32,
    pub gold: f32,
    pub enemy_gold: f32,
    pub xp: u32,
    pub enemy_xp: u32,
    pub kills: u32,
    pub player_turret: u32,
    pub enemy_turret: u32,
    pub turret_cd: f32,
    pub enemy_turret_cd: f32,
    pub turret_ang: f32,
    pub enemy_turret_ang: f32,
    pub turret_recoil: f32,
    pub enemy_turret_recoil: f32,
    pub cam_x: f32,
    pub queue: [u32; MAX_QUEUE],
    pub queue_len: u32,
    pub train_timer: f32,
    pub train_total: f32,
    pub special_charge: f32,
    pub special_active: u32,
    pub special_timer: f32,
    pub special_tick: f32,
    pub special_x: f32,
    pub ai_timer: f32,
    pub ai_tech_timer: f32,
    pub ai_unit_unlock: u32,
    pub ai_train_timer: f32,
    pub ai_queued_id: u32,
    pub income_accum: f32,
    pub units: [Unit; MAX_UNITS],
    pub projs: [Projectile; MAX_PROJS],
    pub beams: [SpecialBeam; MAX_BEAMS],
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
            outcome: OUTCOME_NONE,
            fast_forward: 0,
            player_age: 0,
            enemy_age: 0,
            player_hp: INITIAL_BASE_HP,
            player_max_hp: INITIAL_BASE_HP,
            enemy_hp: INITIAL_BASE_HP,
            enemy_max_hp: INITIAL_BASE_HP,
            gold: INITIAL_GOLD,
            enemy_gold: 100.0,
            xp: 0,
            enemy_xp: 0,
            kills: 0,
            player_turret: 0,
            enemy_turret: 0,
            turret_cd: 0.0,
            enemy_turret_cd: 0.0,
            turret_ang: 0.0,
            enemy_turret_ang: PI,
            turret_recoil: 0.0,
            enemy_turret_recoil: 0.0,
            cam_x: 0.0,
            queue: [0; MAX_QUEUE],
            queue_len: 0,
            train_timer: 0.0,
            train_total: 0.0,
            special_charge: 1.0,
            special_active: 0,
            special_timer: 0.0,
            special_tick: 0.0,
            special_x: 0.0,
            ai_timer: 0.6,
            ai_tech_timer: 0.0,
            ai_unit_unlock: 1,
            ai_train_timer: 0.0,
            ai_queued_id: 0,
            income_accum: 0.0,
            units: [Unit::default(); MAX_UNITS],
            projs: [Projectile::default(); MAX_PROJS],
            beams: [SpecialBeam::default(); MAX_BEAMS],
        }
    }
}

pub struct AgeOfWar {
    s: Save,
    fx: Particles<128>,
    popups: Popups<12>,
    shake: Shake,
    anim_phase: f32,
    hover_icon: Option<Icon>,
    hover_btn: Option<usize>,
    pan_hover: i8,
    ptr_x: f32,
    ptr_y: f32,
    ptr_inside: bool,
    ptr_touch: bool,
    dragging_pan: bool,
    pending_events: u32,
}

impl Default for AgeOfWar {
    fn default() -> Self {
        Self::new()
    }
}

impl AgeOfWar {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::FastForward, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn cmd_rect(i: usize) -> Rect {
        Rect::new(CMD_X0 + i as f32 * (CMD_W + CMD_GAP), CMD_Y, CMD_W, CMD_H)
    }

    fn hud_button_hit(x: f32, y: f32) -> Option<usize> {
        (0..6).find(|&i| Self::cmd_rect(i).contains(x, y))
    }

    fn diff_mult(&self) -> f32 {
        match self.s.opt[0] {
            1 => 1.3,
            2 => 2.0,
            _ => 1.0,
        }
    }

    fn unit_def(age: usize, kind: usize) -> &'static UnitDef {
        &UNITS[age.min(MAX_AGES - 1)][kind.min(2)]
    }

    fn evolve_threshold(&self) -> Option<u32> {
        EVOLVE_XP.get(self.s.player_age as usize).copied()
    }

    fn turret_upgrade_cost(&self) -> Option<u32> {
        let cur = self.s.player_turret as usize;
        let target = self.s.player_age as usize + 1;
        if cur >= target {
            return None;
        }
        let full = TURRETS[target - 1].cost;
        let refund = if cur > 0 { TURRETS[cur - 1].cost / 2 } else { 0 };
        Some(full.saturating_sub(refund))
    }

    fn enqueue_unit(&mut self, kind: usize) -> bool {
        if self.s.outcome != OUTCOME_NONE || kind >= 3 {
            return false;
        }
        let qlen = self.s.queue_len as usize;
        if qlen >= MAX_QUEUE {
            return false;
        }
        let age = self.s.player_age as usize;
        let def = Self::unit_def(age, kind);
        if self.s.gold + 1e-4 < def.cost as f32 {
            return false;
        }
        self.s.gold -= def.cost as f32;
        let id = (age * 3 + kind + 1) as u32;
        self.s.queue[qlen] = id;
        self.s.queue_len += 1;
        if qlen == 0 {
            self.s.train_timer = def.train_s;
            self.s.train_total = def.train_s;
        }
        self.pending_events |= wg::EV_BLIP;
        true
    }

    fn train_best_affordable(&mut self) -> bool {
        let age = self.s.player_age as usize;
        for kind in (0..3).rev() {
            let def = Self::unit_def(age, kind);
            if self.s.gold + 1e-4 >= def.cost as f32 {
                return self.enqueue_unit(kind);
            }
        }
        false
    }

    fn buy_or_upgrade_turret(&mut self) -> bool {
        if self.s.outcome != OUTCOME_NONE {
            return false;
        }
        let Some(cost) = self.turret_upgrade_cost() else {
            return false;
        };
        if self.s.gold + 1e-4 < cost as f32 {
            return false;
        }
        self.s.gold -= cost as f32;
        let new_tier = self.s.player_age + 1;
        self.s.player_turret = new_tier;
        self.s.turret_cd = 0.1;
        self.popups.push(TURRETS[new_tier as usize - 1].name, PLAYER_TURRET_X, TURRET_Y - 26.0, 10.5, C_CYAN, 950);
        self.fx.burst(&mut self.s.rng, PLAYER_TURRET_X, TURRET_Y, 12, 95.0, 3.0, 420, C_LIGHT_GOLD, 120.0);
        self.pending_events |= wg::EV_BLIP;
        true
    }

    fn evolve_age(&mut self) -> bool {
        if self.s.outcome != OUTCOME_NONE || self.s.player_age >= (MAX_AGES as u32 - 1) {
            return false;
        }
        let Some(need) = self.evolve_threshold() else {
            return false;
        };
        if self.s.xp < need {
            return false;
        }
        self.s.player_age += 1;
        let bonus = 300.0 * (self.s.player_age + 1) as f32;
        self.s.player_max_hp += bonus;
        self.s.player_hp += bonus;
        self.s.score = self.s.score.saturating_add(500 * self.s.player_age);
        self.s.best = self.s.best.max(self.s.score);
        let label = format!("AGE {}: {}", self.s.player_age + 1, AGE_NAMES[self.s.player_age as usize]);
        self.popups.push(&label, PLAYER_BASE_X + 20.0, 210.0, 13.0, C_GOLD, 1300);
        self.fx.burst(&mut self.s.rng, PLAYER_BASE_X + 10.0, 280.0, 22, 150.0, 4.5, 650, C_GOLD, -20.0);
        self.shake.trigger(4.5, 320);
        self.pending_events |= wg::EV_LEVEL;
        true
    }

    fn trigger_special(&mut self) -> bool {
        if self.s.outcome != OUTCOME_NONE || self.s.special_charge < 1.0 - 1e-4 || self.s.special_active != 0 {
            return false;
        }
        let age = self.s.player_age;
        self.s.special_charge = 0.0;
        self.s.special_active = age + 1;
        self.s.special_tick = 0.0;
        match age {
            0 => {
                // Meteor Shower
                self.s.special_timer = 4.6;
                self.s.special_x = 0.0;
                self.popups.push(
                    "METEOR SHOWER!",
                    (self.s.cam_x + STAGE_W * 0.5).clamp(160.0, 940.0),
                    150.0,
                    14.0,
                    C_ORANGE,
                    1100,
                );
            }
            1 => {
                // Flaming Arrow Volley
                self.s.special_timer = 4.2;
                self.s.special_x = 0.0;
                self.popups.push(
                    "ARROW VOLLEY!",
                    (self.s.cam_x + STAGE_W * 0.5).clamp(160.0, 940.0),
                    150.0,
                    14.0,
                    C_YELLOW,
                    1100,
                );
            }
            2 => {
                // Divine Healing & Smite
                self.s.special_timer = 5.5;
                self.s.special_x = 0.0;
                self.popups.push(
                    "DIVINE HEAL!",
                    (self.s.cam_x + STAGE_W * 0.5).clamp(160.0, 940.0),
                    150.0,
                    14.0,
                    C_CYAN,
                    1100,
                );
            }
            3 => {
                // Carpet Bomber Airstrike
                self.s.special_timer = 4.1;
                self.s.special_x = -70.0;
                self.popups.push(
                    "AIRSTRIKE!",
                    (self.s.cam_x + STAGE_W * 0.5).clamp(160.0, 940.0),
                    150.0,
                    14.0,
                    C_RED_BRIGHT,
                    1100,
                );
            }
            _ => {
                // Orbital Laser Beam
                self.s.special_timer = 3.8;
                self.s.special_x = 170.0;
                self.popups.push(
                    "ORBITAL LASER!",
                    (self.s.cam_x + STAGE_W * 0.5).clamp(160.0, 940.0),
                    150.0,
                    14.0,
                    C_CYAN,
                    1100,
                );
            }
        }
        self.shake.trigger(5.0, 350);
        self.pending_events |= wg::EV_BLIP;
        true
    }

    fn spawn_unit(&mut self, unit_id: u32, side: u32) {
        let Some(slot) = self.s.units.iter().position(|u| u.active == UNIT_FREE) else {
            return;
        };
        let idx = (unit_id.saturating_sub(1) as usize).min(MAX_AGES * 3 - 1);
        let age = idx / 3;
        let kind = idx % 3;
        let def = Self::unit_def(age, kind);
        let mult = if side == SIDE_ENEMY { self.diff_mult() } else { 1.0 };
        let jitter = (self.s.rng.float() - 0.5) * 2.0;
        let x = if side == SIDE_PLAYER { PLAYER_SPAWN_X + jitter } else { ENEMY_SPAWN_X + jitter };
        let reward = ((def.cost as f32) * 1.3).round().max(5.0) as u32;
        self.s.units[slot] = Unit {
            active: UNIT_ALIVE,
            side,
            age: age as u32,
            kind: kind as u32,
            x,
            hp: def.hp * mult,
            max_hp: def.hp * mult,
            dmg_melee: def.dmg_melee * mult,
            dmg_ranged: def.dmg_ranged * mult,
            rng_melee: def.rng_melee,
            rng_shoot: def.rng_shoot,
            speed: def.speed,
            reward,
            attack_cd: 0.12,
            attack_anim: 0.0,
            walk_phase: self.s.rng.float() * TAU,
            hurt_flash: 0.0,
            die_timer: 0.0,
            state: STATE_WALK,
        };
    }

    fn spawn_proj(&mut self, mut proj: Projectile) {
        let Some(slot) = self.s.projs.iter().position(|p| p.active == 0) else {
            return;
        };
        proj.active = 1;
        proj.rot = proj.vy.atan2(proj.vx);
        self.s.projs[slot] = proj;
    }

    fn spawn_beam(&mut self, kind: u32, x: f32, life: f32) {
        let Some(slot) = self.s.beams.iter().position(|b| b.active == 0) else {
            return;
        };
        self.s.beams[slot] = SpecialBeam { active: 1, kind, x, age: 0.0, life };
    }

    fn damage_unit(&mut self, idx: usize, dmg: f32) {
        if idx >= MAX_UNITS || self.s.units[idx].active != UNIT_ALIVE {
            return;
        }
        self.s.units[idx].hp -= dmg;
        self.s.units[idx].hurt_flash = 0.16;
        if self.s.units[idx].hp <= 0.0 {
            self.kill_unit(idx);
        }
    }

    fn damage_base(&mut self, target_side: u32, dmg: f32) {
        if self.s.outcome != OUTCOME_NONE {
            return;
        }
        if target_side == SIDE_ENEMY {
            self.s.enemy_hp -= dmg;
            if self.s.enemy_hp <= 0.0 {
                self.s.enemy_hp = 0.0;
                self.trigger_outcome(true);
            }
        } else {
            self.s.player_hp -= dmg;
            if self.s.player_hp <= 0.0 {
                self.s.player_hp = 0.0;
                self.trigger_outcome(false);
            }
        }
    }

    fn kill_unit(&mut self, idx: usize) {
        let u = &mut self.s.units[idx];
        if u.active != UNIT_ALIVE {
            return;
        }
        u.active = UNIT_DYING;
        u.state = STATE_DIE;
        u.die_timer = 0.65;
        let ux = u.x;
        let side = u.side;
        let reward = u.reward;

        if side == SIDE_ENEMY {
            self.s.kills = self.s.kills.saturating_add(1);
            self.s.gold += reward as f32;
            let xp_gain = reward * 2;
            self.s.xp = self.s.xp.saturating_add(xp_gain);
            self.s.score = self.s.score.saturating_add(reward + xp_gain / 2);
            self.s.best = self.s.best.max(self.s.score);
            let label = format!("+{}G", reward);
            self.popups.push(&label, ux, GROUND_Y - 40.0, 10.5, C_GOLD, 850);
            self.fx.burst(&mut self.s.rng, ux, GROUND_Y - 16.0, 10, 95.0, 3.2, 420, C_CRIMSON, 180.0);
        } else {
            self.s.enemy_gold += reward as f32;
            self.s.xp = self.s.xp.saturating_add((reward / 2).max(4));
            self.s.enemy_xp = self.s.enemy_xp.saturating_add(reward * 2);
            self.fx.burst(&mut self.s.rng, ux, GROUND_Y - 16.0, 8, 85.0, 3.0, 400, C_LIGHT_GREY, 160.0);
        }
    }

    fn trigger_outcome(&mut self, win: bool) {
        if self.s.outcome != OUTCOME_NONE {
            return;
        }
        if win {
            self.s.outcome = OUTCOME_WIN;
            let bonus = 1000 + self.s.player_hp.max(0.0) as u32;
            self.s.score = self.s.score.saturating_add(bonus);
            self.s.best = self.s.best.max(self.s.score);
            let bx = ENEMY_BASE_X - 10.0;
            self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 45.0, 40, 210.0, 6.0, 950, C_ORANGE, 140.0);
            self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 60.0, 28, 170.0, 5.0, 800, C_YELLOW, 100.0);
            self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 30.0, 24, 130.0, 7.0, 1100, C_SLATE_GREY, -30.0);
            self.fx.emit(bx, GROUND_Y - 45.0, 0.0, 0.0, 0.0, 0.0, 8.0, 68.0, C_WHITE, 0.95, 450, true);
            self.popups.push("VICTORY!", bx - 30.0, 200.0, 16.0, C_GOLD, 1600);
            self.shake.trigger(10.0, 700);
        } else {
            self.s.outcome = OUTCOME_LOSE;
            self.s.best = self.s.best.max(self.s.score);
            let bx = PLAYER_BASE_X + 10.0;
            self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 45.0, 36, 195.0, 6.0, 920, C_CRIMSON, 140.0);
            self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 55.0, 24, 150.0, 5.0, 760, C_ORANGE, 110.0);
            self.fx.emit(bx, GROUND_Y - 45.0, 0.0, 0.0, 0.0, 0.0, 8.0, 64.0, C_CORAL, 0.9, 450, true);
            self.popups.push("BASE DESTROYED!", bx + 20.0, 200.0, 14.5, C_CORAL, 1600);
            self.shake.trigger(9.5, 650);
        }
    }

    fn step_special(&mut self, dt: f32) {
        if self.s.special_active == 0 {
            return;
        }
        self.s.special_timer -= dt;
        self.s.special_tick -= dt;
        match self.s.special_active {
            1 => {
                // Meteor Shower
                if self.s.special_tick <= 0.0 {
                    self.s.special_tick = 0.24;
                    let tx = self.pick_enemy_zone_x();
                    let sx = (tx - 90.0 + (self.s.rng.float() - 0.5) * 60.0).clamp(150.0, 960.0);
                    let ang = (78.0 + self.s.rng.float() * 22.0).to_radians();
                    let spd = 410.0;
                    self.spawn_proj(Projectile {
                        side: SIDE_PLAYER,
                        kind: PROJ_METEOR,
                        x: sx,
                        y: -24.0,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        gravity: 110.0,
                        dmg: 220.0,
                        splash: 48.0,
                        ..Projectile::default()
                    });
                }
            }
            2 => {
                // Flaming Arrow Volley
                if self.s.special_tick <= 0.0 {
                    self.s.special_tick = 0.11;
                    let tx = self.pick_enemy_zone_x();
                    let sx = (tx - 70.0 + (self.s.rng.float() - 0.5) * 140.0).clamp(150.0, 960.0);
                    let ang = (76.0 + self.s.rng.float() * 20.0).to_radians();
                    let spd = 460.0;
                    self.spawn_proj(Projectile {
                        side: SIDE_PLAYER,
                        kind: PROJ_FIRE_ARROW,
                        x: sx,
                        y: -18.0,
                        vx: ang.cos() * spd,
                        vy: ang.sin() * spd,
                        gravity: 80.0,
                        dmg: 180.0,
                        splash: 18.0,
                        ..Projectile::default()
                    });
                }
            }
            3 => {
                // Divine Healing & Smite
                if self.s.special_tick <= 0.0 {
                    self.s.special_tick = 0.45;
                    for i in 0..MAX_UNITS {
                        if self.s.units[i].active == UNIT_ALIVE && self.s.units[i].side == SIDE_PLAYER {
                            self.s.units[i].hp = (self.s.units[i].hp + 20.0).min(self.s.units[i].max_hp);
                            self.fx.emit(
                                self.s.units[i].x,
                                GROUND_Y - 20.0,
                                (self.s.rng.float() - 0.5) * 16.0,
                                -35.0,
                                -10.0,
                                1.0,
                                2.4,
                                0.3,
                                C_CYAN,
                                0.85,
                                360,
                                false,
                            );
                        }
                    }
                    // Smite one active enemy unit with divine lightning
                    if let Some(ti) = self.s.units.iter().position(|u| u.active == UNIT_ALIVE && u.side == SIDE_ENEMY) {
                        let tx = self.s.units[ti].x;
                        self.spawn_beam(0, tx, 0.32);
                        self.damage_unit(ti, 210.0);
                        self.fx.burst(&mut self.s.rng, tx, GROUND_Y - 18.0, 10, 120.0, 3.2, 340, C_LIGHT_GOLD, 60.0);
                    }
                }
            }
            4 => {
                // Carpet Bomber Airstrike
                self.s.special_x += 310.0 * dt;
                if self.s.special_tick <= 0.0 && self.s.special_x > 160.0 && self.s.special_x < 960.0 {
                    self.s.special_tick = 0.30;
                    self.spawn_proj(Projectile {
                        side: SIDE_PLAYER,
                        kind: PROJ_BOMB,
                        x: self.s.special_x,
                        y: 128.0,
                        vx: 95.0,
                        vy: 30.0,
                        gravity: 420.0,
                        dmg: 420.0,
                        splash: 68.0,
                        ..Projectile::default()
                    });
                }
            }
            5 => {
                // Orbital Laser Beam sweep
                self.s.special_x += 235.0 * dt;
                if self.s.special_tick <= 0.0 && self.s.special_x < 970.0 {
                    self.s.special_tick = 0.32;
                    let bx = self.s.special_x;
                    self.spawn_beam(1, bx, 0.42);
                    for i in 0..MAX_UNITS {
                        if self.s.units[i].active == UNIT_ALIVE
                            && self.s.units[i].side == SIDE_ENEMY
                            && (self.s.units[i].x - bx).abs() <= 66.0
                        {
                            self.damage_unit(i, 950.0);
                        }
                    }
                    self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 10.0, 16, 175.0, 4.5, 420, C_CYAN, 80.0);
                    self.shake.trigger(4.5, 180);
                }
            }
            _ => {}
        }
        if self.s.special_timer <= 0.0 {
            self.s.special_active = 0;
            self.s.special_timer = 0.0;
        }
    }

    fn pick_enemy_zone_x(&mut self) -> f32 {
        let mut sum = 0.0f32;
        let mut cnt = 0u32;
        for u in &self.s.units {
            if u.active == UNIT_ALIVE && u.side == SIDE_ENEMY {
                sum += u.x;
                cnt += 1;
            }
        }
        if cnt > 0 {
            (sum / cnt as f32 + (self.s.rng.float() - 0.5) * 180.0).clamp(180.0, 940.0)
        } else {
            240.0 + self.s.rng.float() * 640.0
        }
    }

    fn step_ai(&mut self, dt: f32) {
        self.s.ai_tech_timer += dt;
        let diff = self.s.opt[0];

        let (unlock2_t, unlock3_t, evolve_t, step_cd, spawn_prob, max_alive) = match diff {
            1 => (14.0, 32.0, 44.0, 0.95, 0.42, 7usize),
            2 => (10.0, 24.0, 36.0, 0.85, 0.50, 8usize),
            _ => (18.0, 38.0, 55.0, 1.10, 0.34, 6usize),
        };

        // Keep pace if player advances Ages rapidly
        let catchup = if self.s.player_age > self.s.enemy_age + 1 { 1.8 } else { 1.0 };
        let tech_t = self.s.ai_tech_timer * catchup;

        if self.s.ai_unit_unlock == 1 && tech_t >= unlock2_t {
            self.s.ai_unit_unlock = 2;
        }
        if self.s.ai_unit_unlock == 2 && tech_t >= unlock3_t {
            self.s.ai_unit_unlock = 3;
        }
        if tech_t >= evolve_t && self.s.enemy_age < (MAX_AGES as u32 - 1) {
            self.s.enemy_age += 1;
            let bonus = 300.0 * (self.s.enemy_age + 1) as f32;
            self.s.enemy_max_hp += bonus;
            self.s.enemy_hp += bonus;
            self.s.ai_tech_timer = 0.0;
            self.s.ai_unit_unlock = 1;
            self.s.enemy_turret = self.s.enemy_age + 1;
        }

        // Build initial AI turret after brief delay in current Age
        if self.s.enemy_turret < self.s.enemy_age + 1 && self.s.ai_tech_timer >= 14.0 {
            self.s.enemy_turret = self.s.enemy_age + 1;
        }

        if self.s.ai_queued_id != 0 {
            self.s.ai_train_timer -= dt;
            if self.s.ai_train_timer <= 0.0 {
                let id = self.s.ai_queued_id;
                self.s.ai_queued_id = 0;
                self.spawn_unit(id, SIDE_ENEMY);
            }
            return;
        }

        self.s.ai_timer -= dt;
        if self.s.ai_timer <= 0.0 {
            self.s.ai_timer = step_cd;
            let alive_enemies = self.s.units.iter().filter(|u| u.active == UNIT_ALIVE && u.side == SIDE_ENEMY).count();
            if alive_enemies < max_alive && self.s.rng.float() < spawn_prob {
                let kind = self.s.rng.range(0, self.s.ai_unit_unlock as i32) as usize;
                let age = self.s.enemy_age as usize;
                let id = (age * 3 + kind + 1) as u32;
                let def = Self::unit_def(age, kind);
                self.s.ai_queued_id = id;
                self.s.ai_train_timer = def.train_s;
            }
        }
    }

    fn step_turret(&mut self, side: u32, dt: f32) -> bool {
        let tier = if side == SIDE_PLAYER { self.s.player_turret } else { self.s.enemy_turret };
        if tier == 0 {
            return false;
        }
        let tdef = &TURRETS[(tier as usize - 1).min(MAX_AGES - 1)];
        let tx = if side == SIDE_PLAYER { PLAYER_TURRET_X } else { ENEMY_TURRET_X };
        let ty = TURRET_Y;

        let mut best_dist = tdef.range;
        let mut best_x = 0.0f32;
        let mut found = false;
        for u in &self.s.units {
            if u.active != UNIT_ALIVE || u.side == side {
                continue;
            }
            let d = (u.x - tx).hypot(GROUND_Y - 16.0 - ty);
            if d < best_dist {
                best_dist = d;
                best_x = u.x;
                found = true;
            }
        }

        let cd = if side == SIDE_PLAYER { &mut self.s.turret_cd } else { &mut self.s.enemy_turret_cd };
        *cd = (*cd - dt).max(0.0);

        let recoil = if side == SIDE_PLAYER { &mut self.s.turret_recoil } else { &mut self.s.enemy_turret_recoil };
        *recoil = (*recoil - dt * 5.0).max(0.0);

        if !found {
            return false;
        }

        let aim_y = GROUND_Y - 18.0;
        let desired_ang = (aim_y - ty).atan2(best_x - tx);
        let cur_ang = if side == SIDE_PLAYER {
            self.s.turret_ang = tween::angle_approach(self.s.turret_ang, desired_ang, 5.5 * dt);
            self.s.turret_ang
        } else {
            self.s.enemy_turret_ang = tween::angle_approach(self.s.enemy_turret_ang, desired_ang, 5.5 * dt);
            self.s.enemy_turret_ang
        };

        if *cd <= 0.0 {
            *cd = tdef.cd;
            if side == SIDE_PLAYER {
                self.s.turret_recoil = 1.0;
            } else {
                self.s.enemy_turret_recoil = 1.0;
            }
            let grav = match tdef.proj_kind {
                PROJ_STONE | PROJ_BOULDER => 190.0,
                PROJ_CANNON => 90.0,
                _ => 0.0,
            };
            let dx = best_x - tx;
            let dy = aim_y - ty;
            let travel_t = (dx.hypot(dy) / tdef.proj_speed).max(0.12);
            let vx = dx / travel_t;
            let vy = dy / travel_t - 0.5 * grav * travel_t;
            let dmg_scale = if side == SIDE_ENEMY && self.s.opt[0] == 2 { 1.25 } else { 1.0 };
            self.spawn_proj(Projectile {
                side,
                kind: tdef.proj_kind,
                x: tx + cur_ang.cos() * 14.0,
                y: ty + cur_ang.sin() * 14.0,
                vx,
                vy,
                gravity: grav,
                dmg: tdef.dmg * dmg_scale,
                splash: tdef.splash,
                ..Projectile::default()
            });
            return true;
        }
        false
    }

    fn step_units(&mut self, dt: f32) -> u32 {
        let mut events = 0u32;
        for i in 0..MAX_UNITS {
            if self.s.units[i].active == UNIT_FREE {
                continue;
            }
            if self.s.units[i].active == UNIT_DYING {
                self.s.units[i].die_timer -= dt;
                if self.s.units[i].die_timer <= 0.0 {
                    self.s.units[i].active = UNIT_FREE;
                }
                continue;
            }

            let side = self.s.units[i].side;
            let ux = self.s.units[i].x;
            let my_def = Self::unit_def(self.s.units[i].age as usize, self.s.units[i].kind as usize);
            let my_hw = my_def.half_w;
            let rng_melee = self.s.units[i].rng_melee;
            let rng_shoot = self.s.units[i].rng_shoot;
            let speed = self.s.units[i].speed;

            self.s.units[i].hurt_flash = (self.s.units[i].hurt_flash - dt).max(0.0);
            self.s.units[i].attack_anim = (self.s.units[i].attack_anim - dt).max(0.0);
            self.s.units[i].attack_cd = (self.s.units[i].attack_cd - dt).max(0.0);

            // Closest unit ahead (friendly or enemy) prevents overlapping, while closest enemy/base ahead drives combat
            let mut closest_any_gap = 999.0f32;
            let mut closest_enemy_dist = 999.0f32;
            let mut target_idx: Option<usize> = None;

            for (j, o) in self.s.units.iter().enumerate() {
                if i == j || o.active != UNIT_ALIVE {
                    continue;
                }
                let ox = o.x;
                let odef = Self::unit_def(o.age as usize, o.kind as usize);
                let ohw = odef.half_w;
                let signed_dx = if side == SIDE_PLAYER { ox - ux } else { ux - ox };
                let is_ahead = signed_dx > 0.0 || (signed_dx.abs() < 0.05 && j < i);
                if !is_ahead {
                    continue;
                }
                let gap = signed_dx - (my_hw + ohw);
                if gap < closest_any_gap {
                    closest_any_gap = gap;
                }
                if o.side != side {
                    let edge_dist = (signed_dx - ohw).max(0.0);
                    if edge_dist < closest_enemy_dist {
                        closest_enemy_dist = edge_dist;
                        target_idx = Some(j);
                    }
                }
            }

            // Include opposing base as a targetable fortress
            let base_dist =
                if side == SIDE_PLAYER { (ENEMY_BASE_EDGE - ux).max(0.0) } else { (ux - PLAYER_BASE_EDGE).max(0.0) };
            let mut target_is_base = false;
            if base_dist < closest_enemy_dist {
                closest_enemy_dist = base_dist;
                target_idx = None;
                target_is_base = true;
            }
            if base_dist - my_hw < closest_any_gap {
                closest_any_gap = base_dist - my_hw;
            }

            let moving = closest_any_gap > 3.0;
            let in_melee = closest_enemy_dist <= rng_melee;
            let in_range = !in_melee && rng_shoot > 0.0 && closest_enemy_dist <= rng_shoot;

            if moving {
                let dir = if side == SIDE_PLAYER { 1.0 } else { -1.0 };
                self.s.units[i].x += dir * speed * dt;
                self.s.units[i].walk_phase = (self.s.units[i].walk_phase + dt * 9.0) % TAU;
            }

            self.s.units[i].state = if in_melee && !moving {
                STATE_MELEE
            } else if in_range && moving {
                STATE_SHOOTWALK
            } else if in_range && !moving {
                STATE_SHOOT
            } else if moving {
                STATE_WALK
            } else {
                STATE_IDLE
            };

            if ((in_melee && !moving) || in_range) && self.s.units[i].attack_cd <= 0.0 {
                self.s.units[i].attack_anim = 0.28;
                if in_melee {
                    self.s.units[i].attack_cd = my_def.hit_cd;
                    let dmg = self.s.units[i].dmg_melee;
                    if target_is_base {
                        let target_side = if side == SIDE_PLAYER { SIDE_ENEMY } else { SIDE_PLAYER };
                        let bx = if target_side == SIDE_ENEMY { ENEMY_BASE_EDGE } else { PLAYER_BASE_EDGE };
                        self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 26.0, 4, 70.0, 2.5, 240, C_ORANGE, 120.0);
                        self.damage_base(target_side, dmg);
                        events |= wg::EV_HIT;
                    } else if let Some(ti) = target_idx {
                        let tx = self.s.units[ti].x;
                        self.fx.burst(&mut self.s.rng, tx, GROUND_Y - 18.0, 4, 65.0, 2.2, 220, C_PEACH, 140.0);
                        self.damage_unit(ti, dmg);
                        events |= wg::EV_HIT;
                    }
                } else {
                    self.s.units[i].attack_cd = my_def.hit_cd * 1.15;
                    let dmg = self.s.units[i].dmg_ranged;
                    let target_x = if target_is_base {
                        if side == SIDE_PLAYER {
                            ENEMY_BASE_EDGE
                        } else {
                            PLAYER_BASE_EDGE
                        }
                    } else if let Some(ti) = target_idx {
                        self.s.units[ti].x
                    } else {
                        continue;
                    };
                    let sx = ux + if side == SIDE_PLAYER { 10.0 } else { -10.0 };
                    let sy = GROUND_Y - 22.0;
                    let tx = target_x;
                    let ty = GROUND_Y - 18.0;
                    let spd = match my_def.proj_kind {
                        PROJ_LASER => 520.0,
                        PROJ_BULLET => 460.0,
                        PROJ_CANNON => 340.0,
                        _ => 290.0,
                    };
                    let grav = match my_def.proj_kind {
                        PROJ_STONE | PROJ_ARROW => 160.0,
                        PROJ_BOULDER => 230.0,
                        _ => 0.0,
                    };
                    let travel_t = ((tx - sx).abs() / spd).max(0.10);
                    let vx = (tx - sx) / travel_t;
                    let vy = (ty - sy) / travel_t - 0.5 * grav * travel_t;
                    let splash =
                        if my_def.proj_kind == PROJ_CANNON || my_def.proj_kind == PROJ_BOULDER { 22.0 } else { 0.0 };
                    self.spawn_proj(Projectile {
                        side,
                        kind: my_def.proj_kind,
                        x: sx,
                        y: sy,
                        vx,
                        vy,
                        gravity: grav,
                        dmg,
                        splash,
                        ..Projectile::default()
                    });
                }
            }
        }
        events
    }

    fn step_projs(&mut self, dt: f32) -> u32 {
        let mut events = 0u32;
        for i in 0..MAX_PROJS {
            if self.s.projs[i].active == 0 {
                continue;
            }
            let p = self.s.projs[i];
            let nx = p.x + p.vx * dt;
            let nvy = p.vy + p.gravity * dt;
            let ny = p.y + nvy * dt;
            let nrot = nvy.atan2(p.vx);

            self.s.projs[i].x = nx;
            self.s.projs[i].y = ny;
            self.s.projs[i].vy = nvy;
            self.s.projs[i].rot = nrot;

            if !(-120.0..=WORLD_W + 120.0).contains(&nx) || ny < -160.0 {
                self.s.projs[i].active = 0;
                continue;
            }

            let hit_unit = self.s.units.iter().position(|u| {
                if u.active != UNIT_ALIVE || u.side == p.side {
                    return false;
                }
                let udef = Self::unit_def(u.age as usize, u.kind as usize);
                (nx - u.x).abs() <= udef.half_w + 5.0 && ny >= GROUND_Y - udef.height - 6.0 && ny <= GROUND_Y + 6.0
            });

            let is_special_proj = matches!(p.kind, PROJ_METEOR | PROJ_FIRE_ARROW | PROJ_BOMB);
            let hit_base = !is_special_proj
                && if p.side == SIDE_PLAYER {
                    nx >= ENEMY_BASE_EDGE && ny >= GROUND_Y - 120.0
                } else {
                    nx <= PLAYER_BASE_EDGE && ny >= GROUND_Y - 120.0
                };

            let hit_ground = ny >= GROUND_Y;

            if hit_unit.is_some() || hit_base || hit_ground {
                self.s.projs[i].active = 0;
                if p.splash > 0.0 {
                    for ui in 0..MAX_UNITS {
                        let u = &self.s.units[ui];
                        if u.active == UNIT_ALIVE && u.side != p.side && (u.x - nx).abs() <= p.splash {
                            self.damage_unit(ui, p.dmg);
                        }
                    }
                    if hit_base {
                        let target_side = if p.side == SIDE_PLAYER { SIDE_ENEMY } else { SIDE_PLAYER };
                        self.damage_base(target_side, p.dmg);
                    }
                    let burst_col = match p.kind {
                        PROJ_METEOR | PROJ_BOMB => C_ORANGE,
                        PROJ_LASER => C_CYAN,
                        _ => C_YELLOW,
                    };
                    self.fx.burst(&mut self.s.rng, nx, ny.min(GROUND_Y - 4.0), 10, 125.0, 3.6, 360, burst_col, 140.0);
                    events |= wg::EV_HIT;
                } else if let Some(ui) = hit_unit {
                    self.damage_unit(ui, p.dmg);
                    let spark = if p.kind == PROJ_LASER { C_CYAN } else { C_PEACH };
                    self.fx.burst(&mut self.s.rng, nx, ny, 4, 65.0, 2.0, 200, spark, 100.0);
                } else if hit_base {
                    let target_side = if p.side == SIDE_PLAYER { SIDE_ENEMY } else { SIDE_PLAYER };
                    self.damage_base(target_side, p.dmg);
                }
            }
        }
        events
    }

    fn step_sim(&mut self, dt: f32) -> u32 {
        let mut events = 0u32;

        // Training queue progression
        if self.s.queue_len > 0 {
            self.s.train_timer -= dt;
            if self.s.train_timer <= 0.0 {
                let id = self.s.queue[0];
                self.spawn_unit(id, SIDE_PLAYER);
                let qlen = self.s.queue_len as usize;
                for i in 1..qlen {
                    self.s.queue[i - 1] = self.s.queue[i];
                }
                self.s.queue[qlen - 1] = 0;
                self.s.queue_len -= 1;
                if self.s.queue_len > 0 {
                    let next_id = self.s.queue[0];
                    let idx = (next_id.saturating_sub(1) as usize).min(MAX_AGES * 3 - 1);
                    let def = Self::unit_def(idx / 3, idx % 3);
                    self.s.train_timer = def.train_s;
                    self.s.train_total = def.train_s;
                } else {
                    self.s.train_timer = 0.0;
                    self.s.train_total = 0.0;
                }
            }
        }

        // Gentle passive gold trickle scales by Age so players never soft-lock
        let trickle = 4.0 * (1 << self.s.player_age.min(4)) as f32;
        self.s.income_accum += trickle * dt;
        if self.s.income_accum >= 1.0 {
            let whole = self.s.income_accum.floor();
            self.s.income_accum -= whole;
            self.s.gold += whole;
        }

        // Special recharge
        if self.s.special_active == 0 && self.s.special_charge < 1.0 {
            self.s.special_charge = (self.s.special_charge + dt / SPECIAL_RECHARGE_S).min(1.0);
        }

        for b in &mut self.s.beams {
            if b.active != 0 {
                b.age += dt;
                if b.age >= b.life {
                    b.active = 0;
                }
            }
        }

        self.step_special(dt);
        self.step_ai(dt);
        self.step_turret(SIDE_PLAYER, dt);
        self.step_turret(SIDE_ENEMY, dt);
        events |= self.step_units(dt);
        events |= self.step_projs(dt);
        events
    }

    // ---------- Rendering ----------

    fn era_sky(age: u32) -> (u32, u32, u32) {
        match age {
            0 => (hex(0x4b9cd3), hex(0x9fd0e0), hex(0xf3cfa0)), // Stone: sunlit sky & savannah haze
            1 => (hex(0x326eb8), hex(0x7fb4e8), hex(0xdcebfa)), // Castle: crisp azure sky
            2 => (hex(0x4a558f), hex(0xb37f90), hex(0xf2ba7d)), // Renaissance: golden twilight
            3 => (hex(0x364a66), hex(0x647d99), hex(0xa2b3c2)), // Modern: tactical steel haze
            _ => (hex(0x101836), hex(0x213a6e), hex(0x3e6fa8)), // Future: deep cyber dusk
        }
    }

    fn era_ground(age: u32) -> (u32, u32, u32) {
        match age {
            0 => (hex(0x529b36), hex(0xb5864c), hex(0x7d582e)), // Mossy turf + ochre dirt
            1 => (hex(0x3d7e2b), hex(0x8e7459), hex(0x5e4a38)), // Medieval grass + packed earth
            2 => (hex(0x597d36), hex(0xa8916f), hex(0x6f5e47)), // Olive turf + sandstone road
            3 => (hex(0x48593c), hex(0x5a5f68), hex(0x373b42)), // Scorched turf + asphalt
            _ => (hex(0x267580), hex(0x323c52), hex(0x1b2230)), // Neon cyan trim + alloy deck
        }
    }

    fn draw_parallax_horizon(&self, s: &mut Screen) {
        let age = self.s.player_age;
        let shift = -self.s.cam_x * 0.35;
        let hill_far = match age {
            0 => hex(0x968566),
            1 => hex(0x5e7d9e),
            2 => hex(0x7c6375),
            3 => hex(0x4a596b),
            _ => hex(0x1b2d56),
        };
        let hill_near = match age {
            0 => hex(0x738a4b),
            1 => hex(0x466b47),
            2 => hex(0x596b45),
            3 => hex(0x394542),
            _ => hex(0x22365c),
        };

        // Sun / cyber moon
        let sun_x = 420.0 + shift * 0.4;
        let sun_c = if age == 4 { C_CYAN } else { C_LIGHT_GOLD };
        s.disc_grad(sun_x, 148.0, 34.0, sun_c, mix(sun_c, C_WHITE, 0.4), 0.75, 0.0);
        s.disc(sun_x, 148.0, 14.0, C_WHITE, 0.55);

        // Distant ridges & era landmarks
        for k in 0..6 {
            let bx = shift + k as f32 * 220.0 - 40.0;
            let h = 68.0 + ((k * 37) % 45) as f32;
            s.poly(&[(bx, GROUND_Y), (bx + 115.0, GROUND_Y - h), (bx + 235.0, GROUND_Y)], hill_far, 0.72);
            if age == 2 && k % 2 == 1 {
                // Distant domed tower silhouette
                s.rect(bx + 92.0, GROUND_Y - h - 22.0, 26.0, h + 22.0, 2.0, hill_far, 0.7);
                s.disc(bx + 105.0, GROUND_Y - h - 22.0, 13.0, hill_far, 0.7);
            } else if age == 3 && k % 2 == 0 {
                // Distant industrial smokestacks / towers
                s.rect(bx + 80.0, GROUND_Y - h - 28.0, 12.0, h + 28.0, 1.0, hill_far, 0.75);
                s.rect(bx + 102.0, GROUND_Y - h - 18.0, 16.0, h + 18.0, 1.0, hill_far, 0.75);
            } else if age == 4 {
                // Futuristic megaspire silhouettes
                s.rect(bx + 96.0, GROUND_Y - h - 55.0, 18.0, h + 55.0, 2.0, hill_far, 0.85);
                s.line(bx + 105.0, GROUND_Y - h - 55.0, bx + 105.0, GROUND_Y - h - 75.0, 1.0, C_CYAN, 0.45);
            }
        }
        for k in 0..7 {
            let bx = shift * 1.45 + k as f32 * 185.0 - 50.0;
            let h = 38.0 + ((k * 53) % 28) as f32;
            s.poly(&[(bx, GROUND_Y), (bx + 95.0, GROUND_Y - h), (bx + 195.0, GROUND_Y)], hill_near, 0.85);
        }
    }

    fn draw_battlefield_ground(&self, s: &mut Screen) {
        let (turf, road, deep) = Self::era_ground(self.s.player_age);
        s.rect_grad(-80.0, GROUND_Y, WORLD_W + 160.0, 14.0, 0.0, turf, road, 1.0);
        s.rect_grad(-80.0, GROUND_Y + 12.0, WORLD_W + 160.0, 80.0, 0.0, road, deep, 1.0);
        s.line(-80.0, GROUND_Y + 1.0, WORLD_W + 80.0, GROUND_Y + 1.0, 1.2, mix(C_WHITE, turf, 0.65), 0.7);
        // Subtle road stones / cyber grid dashes
        let mut x = 20.0f32;
        while x < WORLD_W - 10.0 {
            if self.s.player_age == 4 {
                s.line(x, GROUND_Y + 18.0, x + 22.0, GROUND_Y + 18.0, 0.9, C_CYAN, 0.45);
            } else {
                s.ellipse(x, GROUND_Y + 20.0, 6.0, 2.2, deep, 0.45);
            }
            x += 58.0;
        }
    }

    fn draw_fortress(&self, s: &mut Screen, side: u32) {
        let age = if side == SIDE_PLAYER { self.s.player_age } else { self.s.enemy_age };
        let cx = if side == SIDE_PLAYER { PLAYER_BASE_X } else { ENEMY_BASE_X };
        let dir = if side == SIDE_PLAYER { 1.0f32 } else { -1.0f32 };
        let accent = if side == SIDE_PLAYER { C_PLAYER_BLUE } else { C_CRIMSON };
        let trim = if side == SIDE_PLAYER { C_PLAYER_LIGHT } else { C_CORAL };
        let hp = if side == SIDE_PLAYER { self.s.player_hp } else { self.s.enemy_hp };
        let max_hp = if side == SIDE_PLAYER { self.s.player_max_hp } else { self.s.enemy_max_hp };

        s.shadow(cx - 56.0, GROUND_Y - 6.0, 112.0, 12.0, 4.0, 4.0, C_INK, 0.35);

        match age {
            0 => {
                // Cave rock mound + timber gateway + torch
                let rock = [
                    (cx - 56.0 * dir, GROUND_Y),
                    (cx - 50.0 * dir, GROUND_Y - 76.0),
                    (cx - 14.0 * dir, GROUND_Y - 104.0),
                    (cx + 36.0 * dir, GROUND_Y - 88.0),
                    (cx + 56.0 * dir, GROUND_Y),
                ];
                s.fill_poly(&rock, hex(0x8c7054), 1.0);
                s.polyline(&rock, true, 1.0, hex(0x523f2d), 0.9);
                // Cave archway
                s.rect(cx + 8.0 * dir - 16.0, GROUND_Y - 46.0, 32.0, 46.0, 10.0, C_INK, 0.92);
                // Battlement timber platform for turret
                s.rect(cx + 22.0 * dir - 22.0, GROUND_Y - 94.0, 44.0, 9.0, 2.0, C_WOOD, 1.0);
                // Banner / torch flame
                let fl = 4.0 + (self.anim_phase * 5.0).sin().abs() * 3.0;
                s.disc(cx - 22.0 * dir, GROUND_Y - 108.0, fl + 2.0, C_ORANGE, 0.55);
                s.disc(cx - 22.0 * dir, GROUND_Y - 109.0, fl * 0.7, C_YELLOW, 0.95);
                s.rect(cx - 24.0 * dir, GROUND_Y - 104.0, 4.0, 18.0, 1.0, C_WOOD_DARK, 1.0);
            }
            1 => {
                // Medieval stone castle keep + crenellations + banner
                s.rect_grad(cx - 54.0, GROUND_Y - 92.0, 108.0, 92.0, 2.0, hex(0x9a9ea6), hex(0x696d75), 1.0);
                s.rect_outline(cx - 54.0, GROUND_Y - 92.0, 108.0, 92.0, 2.0, 1.2, C_CHARCOAL, 0.85);
                // Keep tower
                s.rect_grad(
                    cx - 32.0 * dir - 20.0,
                    GROUND_Y - 128.0,
                    40.0,
                    38.0,
                    2.0,
                    hex(0xabb0ba),
                    hex(0x7c818c),
                    1.0,
                );
                // Crenellations
                for m in 0..5 {
                    let mx = cx - 50.0 + m as f32 * 22.0;
                    s.rect(mx, GROUND_Y - 102.0, 12.0, 10.0, 1.0, hex(0xadb2bd), 1.0);
                }
                // Arched gate
                s.rect(cx + 20.0 * dir - 15.0, GROUND_Y - 48.0, 30.0, 48.0, 12.0, C_WOOD_DARK, 1.0);
                s.line(cx + 20.0 * dir, GROUND_Y - 48.0, cx + 20.0 * dir, GROUND_Y, 0.8, C_INK, 0.65);
                // Heraldic banner
                s.rect(cx - 28.0 * dir - 2.0, GROUND_Y - 154.0, 3.0, 28.0, 1.0, C_WOOD, 1.0);
                s.tri(
                    (cx - 28.0 * dir, GROUND_Y - 152.0),
                    (cx - 28.0 * dir + 22.0 * dir, GROUND_Y - 144.0),
                    (cx - 28.0 * dir, GROUND_Y - 136.0),
                    accent,
                    1.0,
                );
            }
            2 => {
                // Renaissance limestone & brick bastion with terracotta dome
                s.rect_grad(cx - 55.0, GROUND_Y - 94.0, 110.0, 94.0, 3.0, hex(0xdcc9a8), hex(0xa89270), 1.0);
                s.rect(cx - 55.0, GROUND_Y - 94.0, 110.0, 10.0, 1.0, C_SAND_GOLD, 1.0);
                s.rect_outline(cx - 55.0, GROUND_Y - 94.0, 110.0, 94.0, 3.0, 1.2, hex(0x6e5a3e), 0.9);
                // Terracotta cupola
                s.disc(cx - 18.0 * dir, GROUND_Y - 102.0, 26.0, hex(0xc25438), 1.0);
                s.rect(cx - 44.0, GROUND_Y - 102.0, 88.0, 10.0, 1.0, hex(0xbeaa87), 1.0);
                s.rect(cx - 18.0 * dir - 3.0, GROUND_Y - 136.0, 6.0, 12.0, 1.0, C_GOLD, 1.0);
                // Gate & arched windows
                s.rect(cx + 22.0 * dir - 15.0, GROUND_Y - 46.0, 30.0, 46.0, 12.0, C_DARK_GREY, 1.0);
                s.rect(cx - 24.0 * dir - 7.0, GROUND_Y - 68.0, 14.0, 22.0, 6.0, accent, 0.9);
            }
            3 => {
                // Modern reinforced concrete bunker + radar + steel blast door
                s.rect_grad(cx - 56.0, GROUND_Y - 90.0, 112.0, 90.0, 3.0, hex(0x7c848e), hex(0x4d535c), 1.0);
                s.rect(cx - 58.0, GROUND_Y - 94.0, 116.0, 10.0, 2.0, hex(0x959ea8), 1.0);
                s.rect(cx + 20.0 * dir - 17.0, GROUND_Y - 48.0, 34.0, 48.0, 2.0, hex(0x2c3038), 1.0);
                s.rect_outline(cx + 20.0 * dir - 17.0, GROUND_Y - 48.0, 34.0, 48.0, 2.0, 1.2, C_GOLD, 0.7);
                // Tactical radar dish
                let rx = cx - 24.0 * dir;
                let ry = GROUND_Y - 112.0;
                s.line(rx, GROUND_Y - 94.0, rx, ry, 2.0, C_SLATE_GREY, 1.0);
                s.arc(rx, ry, 14.0, -0.8 * PI, 0.2 * PI, 2.2, C_CREAM, 0.95);
                s.disc(rx, ry, 3.5, accent, 1.0);
                // Side stripe
                s.rect(cx - 46.0, GROUND_Y - 72.0, 92.0, 6.0, 1.0, accent, 0.95);
            }
            _ => {
                // Future gleaming cyber-spire with glowing energy core
                let hull = [
                    (cx - 56.0, GROUND_Y),
                    (cx - 46.0, GROUND_Y - 96.0),
                    (cx, GROUND_Y - 134.0),
                    (cx + 46.0, GROUND_Y - 96.0),
                    (cx + 56.0, GROUND_Y),
                ];
                s.fill_poly(&hull, hex(0xdbe5f2), 1.0);
                s.polyline(&hull, true, 1.1, hex(0x647a99), 0.95);
                // Glowing energy conduit
                let pulse = 0.7 + 0.3 * (self.anim_phase * 4.0).sin();
                s.rect(cx - 10.0, GROUND_Y - 92.0, 20.0, 92.0, 4.0, hex(0x202a40), 1.0);
                s.rect(cx - 4.0, GROUND_Y - 84.0, 8.0, 74.0, 3.0, trim, pulse);
                s.disc_grad(cx, GROUND_Y - 106.0, 14.0, C_WHITE, trim, 0.9, 0.0);
                // Turret pad
                s.rect(cx + 42.0 * dir - 22.0, GROUND_Y - 98.0, 44.0, 7.0, 2.0, hex(0x4b5d7d), 1.0);
                s.line(cx - 24.0, GROUND_Y - 118.0, cx + 24.0, GROUND_Y - 118.0, 1.2, trim, 0.85);
            }
        }

        // Turret mounted on fortress battlement
        let tier = if side == SIDE_PLAYER { self.s.player_turret } else { self.s.enemy_turret };
        if tier > 0 {
            self.draw_turret(s, side, tier);
        }

        // Fortress HP bar & label above base
        let frac = if max_hp > 0.0 { (hp / max_hp).clamp(0.0, 1.0) } else { 0.0 };
        let bar_w = 88.0;
        let bar_x = cx - bar_w * 0.5;
        let bar_y = GROUND_Y - 168.0;
        s.rect(bar_x - 2.0, bar_y - 2.0, bar_w + 4.0, 13.0, 4.0, C_HUD_BG, 0.86);
        let fill_c = if side == SIDE_PLAYER {
            if frac > 0.35 {
                C_HP_GREEN
            } else {
                C_RED_BRIGHT
            }
        } else {
            C_CORAL
        };
        if frac > 0.0 {
            s.rect(bar_x, bar_y, bar_w * frac, 9.0, 2.5, fill_c, 1.0);
        }
        s.rect_outline(bar_x - 2.0, bar_y - 2.0, bar_w + 4.0, 13.0, 4.0, 0.8, C_WHITE, 0.55);
        let hp_txt = format!("{}", hp.ceil().max(0.0) as i32);
        s.text_c(&hp_txt, cx, bar_y + 4.5, 8.2, C_WHITE, 1.0);
    }

    fn draw_turret(&self, s: &mut Screen, side: u32, tier: u32) {
        let tx = if side == SIDE_PLAYER { PLAYER_TURRET_X } else { ENEMY_TURRET_X };
        let ty = TURRET_Y;
        let ang = if side == SIDE_PLAYER { self.s.turret_ang } else { self.s.enemy_turret_ang };
        let recoil = if side == SIDE_PLAYER { self.s.turret_recoil } else { self.s.enemy_turret_recoil } * 4.5;
        let accent = if side == SIDE_PLAYER { C_PLAYER_LIGHT } else { C_CORAL };

        let xf = Transform::trs(tx - ang.cos() * recoil, ty - ang.sin() * recoil, ang, 1.0, 1.0);
        s.disc(tx, ty + 6.0, 8.5, C_CHARCOAL, 1.0);
        match tier {
            1 => {
                // Rock Slingshot Turret
                s.line(tx - 4.0, ty + 8.0, tx, ty, 2.0, C_WOOD, 1.0);
                let arm = [(-2.0, -4.0), (14.0, -3.0), (14.0, 3.0), (-2.0, 4.0)];
                s.fill_poly_xf(&arm, &xf, C_WOOD, 1.0);
                s.disc(tx, ty, 3.5, C_SAND_GOLD, 1.0);
            }
            2 => {
                // Catapult Turret
                s.rect(tx - 10.0, ty + 2.0, 20.0, 7.0, 1.5, C_WOOD_DARK, 1.0);
                let arm = [(-4.0, -2.5), (17.0, -2.0), (17.0, 2.0), (-4.0, 2.5)];
                s.fill_poly_xf(&arm, &xf, C_WOOD, 1.0);
                let spoon = xf.apply(17.0, 0.0);
                s.disc(spoon.0, spoon.1, 4.0, C_ORANGE, 0.9);
            }
            3 => {
                // Double Cannon Turret
                s.rect(tx - 10.0, ty + 1.0, 20.0, 8.0, 2.0, C_DARK_GREY, 1.0);
                let b1 = [(-3.0, -4.5), (18.0, -4.0), (18.0, -1.0), (-3.0, -1.0)];
                let b2 = [(-3.0, 1.0), (18.0, 1.0), (18.0, 4.0), (-3.0, 4.5)];
                s.fill_poly_xf(&b1, &xf, C_MID_GREY, 1.0);
                s.fill_poly_xf(&b2, &xf, C_LIGHT_GREY, 1.0);
                s.disc(tx, ty, 5.5, C_GOLD, 0.95);
            }
            4 => {
                // Missile Battery Turret
                s.rect(tx - 11.0, ty + 1.0, 22.0, 8.0, 2.0, C_OLIVE_DARK, 1.0);
                let pod = [(-6.0, -6.0), (14.0, -5.5), (14.0, 5.5), (-6.0, 6.0)];
                s.fill_poly_xf(&pod, &xf, C_OLIVE, 1.0);
                let tip = xf.apply(15.0, 0.0);
                s.disc(tip.0, tip.1, 3.0, C_RED_BRIGHT, 1.0);
            }
            _ => {
                // Ion Turret
                s.disc(tx, ty + 3.0, 9.0, C_CREAM, 1.0);
                let rail = [(-6.0, -4.5), (20.0, -2.5), (20.0, 2.5), (-6.0, 4.5)];
                s.fill_poly_xf(&rail, &xf, hex(0xdbe5f2), 1.0);
                let core = xf.apply(10.0, 0.0);
                s.disc(core.0, core.1, 3.5, accent, 1.0);
                s.disc(core.0, core.1, 1.8, C_WHITE, 1.0);
            }
        }
    }

    fn draw_unit(&self, s: &mut Screen, u: &Unit) {
        let dir = if u.side == SIDE_PLAYER { 1.0f32 } else { -1.0f32 };
        let alpha = if u.active == UNIT_DYING { (u.die_timer / 0.65).clamp(0.0, 1.0) } else { 1.0 };
        let hurt = u.hurt_flash > 0.0;
        let team = if hurt {
            C_WHITE
        } else if u.side == SIDE_PLAYER {
            C_PLAYER_BLUE
        } else {
            C_CRIMSON
        };
        let accent = if hurt {
            C_WHITE
        } else if u.side == SIDE_PLAYER {
            C_PLAYER_LIGHT
        } else {
            C_CORAL
        };
        let skin = if hurt { C_WHITE } else { C_PEACH };

        let x = u.x;
        let y = GROUND_Y;
        let stride = if u.state == STATE_WALK || u.state == STATE_SHOOTWALK { u.walk_phase.sin() * 5.0 } else { 0.0 };
        let bob =
            if u.state == STATE_WALK || u.state == STATE_SHOOTWALK { u.walk_phase.sin().abs() * 1.8 } else { 0.0 };
        let swing = if u.attack_anim > 0.0 { ((0.28 - u.attack_anim) / 0.28 * PI).sin() * 0.9 } else { 0.0 };
        let die_rot = if u.active == UNIT_DYING { (1.0 - alpha) * -1.35 * dir } else { 0.0 };

        // Ground shadow
        s.ellipse(x, y + 1.5, 11.0, 3.2, C_INK, 0.28 * alpha);

        // Divine Healing aura (Special 3)
        if self.s.special_active == 3 && u.side == SIDE_PLAYER && u.active == UNIT_ALIVE {
            let glow = 0.32 + 0.18 * (self.anim_phase * 6.0).sin();
            s.ellipse(x, y - 16.0, 16.0, 22.0, C_CYAN, glow);
            s.ring(x, y - 2.0, 13.0, 1.4, C_GOLD, glow + 0.25);
        }

        let xf = Transform::trs(x, y - bob, die_rot, dir, 1.0);

        match (u.age, u.kind) {
            // --- AGE 1: STONE ---
            (0, 2) => {
                // Dino Rider: green raptor + caveman rider with spear
                let leg1 = xf.apply(-4.0 + stride, 0.0);
                let hip = xf.apply(-3.0, -14.0);
                let leg2 = xf.apply(4.0 - stride, 0.0);
                s.line(hip.0, hip.1, leg1.0, leg1.1, 2.2, C_DINO_DARK, alpha);
                s.line(hip.0, hip.1, leg2.0, leg2.1, 2.2, C_DINO_GREEN, alpha);
                let dino = [
                    (-18.0, -14.0),
                    (-6.0, -22.0),
                    (12.0, -24.0),
                    (19.0, -29.0),
                    (22.0, -23.0),
                    (11.0, -14.0),
                    (-8.0, -10.0),
                ];
                s.fill_poly_xf(&dino, &xf, if hurt { C_WHITE } else { C_DINO_GREEN }, alpha);
                let eye = xf.apply(17.0, -26.0);
                s.disc(eye.0, eye.1, 1.6, C_YELLOW, alpha);
                // Rider
                let rt = [(-5.0, -22.0), (4.0, -22.0), (4.0, -34.0), (-5.0, -34.0)];
                s.fill_poly_xf(&rt, &xf, team, alpha);
                let rh = xf.apply(0.0, -38.0);
                s.disc(rh.0, rh.1, 4.2, skin, alpha);
                // Spear thrust
                let sp_a = xf.apply(-4.0 + swing * 8.0, -28.0);
                let sp_b = xf.apply(22.0 + swing * 12.0, -30.0);
                s.line(sp_a.0, sp_a.1, sp_b.0, sp_b.1, 1.3, C_WOOD, alpha);
                s.disc(sp_b.0, sp_b.1, 2.2, C_LIGHT_GREY, alpha);
            }
            // --- AGE 2: CASTLE KNIGHT ---
            (1, 2) => {
                // Armored warhorse + plumed knight + lance
                let h_l1 = xf.apply(-9.0 + stride, 0.0);
                let h_l2 = xf.apply(9.0 - stride, 0.0);
                let h_b1 = xf.apply(-8.0, -13.0);
                let h_b2 = xf.apply(8.0, -13.0);
                s.line(h_b1.0, h_b1.1, h_l1.0, h_l1.1, 1.8, C_WOOD_DARK, alpha);
                s.line(h_b2.0, h_b2.1, h_l2.0, h_l2.1, 1.8, C_WOOD_DARK, alpha);
                let horse =
                    [(-15.0, -12.0), (-13.0, -23.0), (10.0, -24.0), (18.0, -31.0), (21.0, -23.0), (11.0, -12.0)];
                s.fill_poly_xf(&horse, &xf, if hurt { C_WHITE } else { hex(0x8c6343) }, alpha);
                let caparison = [(-12.0, -22.0), (10.0, -22.0), (10.0, -12.0), (-12.0, -12.0)];
                s.fill_poly_xf(&caparison, &xf, team, alpha);
                // Knight
                let kt = [(-5.0, -22.0), (4.0, -22.0), (4.0, -36.0), (-5.0, -36.0)];
                s.fill_poly_xf(&kt, &xf, C_LIGHT_GREY, alpha);
                let kh = xf.apply(0.0, -40.0);
                s.disc(kh.0, kh.1, 4.5, C_CREAM, alpha);
                let plume = [(-2.0, -44.0), (-9.0, -47.0), (-4.0, -40.0)];
                s.fill_poly_xf(&plume, &xf, accent, alpha);
                // Lance
                let la = xf.apply(-2.0 + swing * 7.0, -29.0);
                let lb = xf.apply(26.0 + swing * 12.0, -30.0);
                s.line(la.0, la.1, lb.0, lb.1, 1.5, C_GOLD, alpha);
            }
            // --- AGE 4: TANK ---
            (3, 2) => {
                // Tracked battle tank
                let tread = [(-22.0, -10.0), (22.0, -10.0), (24.0, -3.0), (20.0, 0.0), (-20.0, 0.0), (-24.0, -3.0)];
                s.fill_poly_xf(&tread, &xf, C_CHARCOAL, alpha);
                for w in [-16.0, -6.0, 4.0, 14.0] {
                    let wc = xf.apply(w, -4.5);
                    s.disc(wc.0, wc.1, 3.2, C_MID_GREY, alpha);
                }
                let hull = [(-20.0, -10.0), (-14.0, -21.0), (16.0, -21.0), (22.0, -10.0)];
                s.fill_poly_xf(&hull, &xf, if hurt { C_WHITE } else { C_OLIVE }, alpha);
                let turret = [(-10.0, -21.0), (-6.0, -30.0), (10.0, -30.0), (12.0, -21.0)];
                s.fill_poly_xf(&turret, &xf, team, alpha);
                let ba = xf.apply(10.0 - swing * 4.0, -26.0);
                let bb = xf.apply(29.0 - swing * 4.0, -26.0);
                s.line(ba.0, ba.1, bb.0, bb.1, 2.2, C_DARK_GREY, alpha);
                if u.attack_anim > 0.18 {
                    s.disc(bb.0 + 3.0 * dir, bb.1, 5.0, C_ORANGE, 0.9);
                }
            }
            // --- AGE 5: SUPER SOLDIER ---
            (4, 2) => {
                // Hulking Cyber-Mecha Juggernaut
                let l1 = xf.apply(-6.0 + stride, 0.0);
                let l2 = xf.apply(6.0 - stride, 0.0);
                let p1 = xf.apply(-5.0, -16.0);
                let p2 = xf.apply(5.0, -16.0);
                s.line(p1.0, p1.1, l1.0, l1.1, 3.2, C_CHARCOAL, alpha);
                s.line(p2.0, p2.1, l2.0, l2.1, 3.2, C_CHARCOAL, alpha);
                let armor = [(-13.0, -15.0), (-15.0, -36.0), (13.0, -36.0), (11.0, -15.0)];
                s.fill_poly_xf(&armor, &xf, team, alpha);
                let chest = xf.apply(2.0, -26.0);
                s.disc(chest.0, chest.1, 3.6, C_CYAN, alpha);
                let head = xf.apply(0.0, -41.0);
                s.disc(head.0, head.1, 5.5, C_CREAM, alpha);
                let visor = [(-1.0, -42.5), (6.0, -42.5), (6.0, -39.5), (-1.0, -39.5)];
                s.fill_poly_xf(&visor, &xf, C_CYAN, alpha);
                // Dual shoulder plasma cannon
                let ga = xf.apply(3.0, -32.0);
                let gb = xf.apply(22.0 + swing * 5.0, -31.0);
                s.line(ga.0, ga.1, gb.0, gb.1, 2.4, C_LIGHT_GREY, alpha);
                if u.attack_anim > 0.14 {
                    s.disc(gb.0, gb.1, 4.2, C_CYAN, 0.95);
                }
            }
            // --- STANDARD HUMANOID SOLDIERS (MELEE / RANGED / CANNONEER) ---
            _ => {
                let l1 = xf.apply(-4.0 + stride, 0.0);
                let l2 = xf.apply(4.0 - stride, 0.0);
                let hip = xf.apply(0.0, -12.0);
                s.line(hip.0, hip.1, l1.0, l1.1, 1.8, C_CHARCOAL, alpha);
                s.line(hip.0, hip.1, l2.0, l2.1, 1.8, C_CHARCOAL, alpha);

                let torso = [(-5.5, -12.0), (-6.0, -25.0), (6.0, -25.0), (5.5, -12.0)];
                s.fill_poly_xf(&torso, &xf, team, alpha);

                let head = xf.apply(0.0, -29.5);
                s.disc(head.0, head.1, 4.4, skin, alpha);

                // Age headgear
                match u.age {
                    0 => {
                        // Caveman wild hair
                        let hair = [(-5.0, -31.0), (-2.0, -36.0), (4.0, -34.0), (2.0, -30.0)];
                        s.fill_poly_xf(&hair, &xf, C_WOOD_DARK, alpha);
                    }
                    1 => {
                        // Steel pot helm / hood
                        let helm = [(-5.0, -30.0), (-4.0, -35.5), (4.5, -35.5), (5.0, -30.0)];
                        s.fill_poly_xf(&helm, &xf, if u.kind == 1 { C_DINO_DARK } else { C_LIGHT_GREY }, alpha);
                    }
                    2 => {
                        // Renaissance bicorne/tricorn plumed hat
                        let hat = [(-7.0, -32.0), (0.0, -37.0), (7.0, -32.0)];
                        s.fill_poly_xf(&hat, &xf, C_DARK_GREY, alpha);
                    }
                    3 => {
                        // Modern tactical helmet
                        let helm = [(-5.5, -30.0), (-4.5, -35.5), (4.5, -35.5), (5.5, -30.0)];
                        s.fill_poly_xf(&helm, &xf, C_OLIVE, alpha);
                    }
                    _ => {
                        // Cyber visor helmet
                        let helm = [(-5.0, -29.5), (-4.0, -35.5), (4.5, -35.5), (5.0, -29.5)];
                        s.fill_poly_xf(&helm, &xf, C_CREAM, alpha);
                        let vis = [(0.0, -31.0), (5.0, -31.0), (5.0, -28.5), (0.0, -28.5)];
                        s.fill_poly_xf(&vis, &xf, C_CYAN, alpha);
                    }
                }

                // Class weapon & shield
                let sh = xf.apply(3.0, -21.0);
                match (u.age, u.kind) {
                    (0, 0) => {
                        // Clubman: wooden club
                        let tip = xf.apply(12.0 + swing * 6.0, -26.0 + swing * 12.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 2.0, C_WOOD, alpha);
                        s.disc(tip.0, tip.1, 3.0, C_WOOD_DARK, alpha);
                    }
                    (0, 1) => {
                        // Slingshot: Y-slingshot
                        let tip = xf.apply(11.0, -24.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.3, C_WOOD, alpha);
                        s.disc(tip.0, tip.1 - 2.0, 2.0, C_SAND_GOLD, alpha);
                    }
                    (1, 0) => {
                        // Footman: kite shield + broadsword
                        let tip = xf.apply(15.0 + swing * 6.0, -24.0 + swing * 12.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.4, C_CREAM, alpha);
                        let shield = [(3.0, -24.0), (8.5, -24.0), (8.5, -14.0), (5.5, -11.0), (3.0, -14.0)];
                        s.fill_poly_xf(&shield, &xf, accent, alpha);
                    }
                    (1, 1) => {
                        // Archer: curved longbow
                        let top = xf.apply(10.0, -31.0);
                        let bot = xf.apply(10.0, -13.0);
                        s.line(sh.0, sh.1, top.0, top.1, 1.1, C_WOOD, alpha);
                        s.line(sh.0, sh.1, bot.0, bot.1, 1.1, C_WOOD, alpha);
                        s.line(top.0, top.1, bot.0, bot.1, 0.5, C_CREAM, alpha);
                    }
                    (2, 0) => {
                        // Duelist: flashing rapier
                        let tip = xf.apply(19.0 + swing * 8.0, -21.0 + swing * 4.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.0, C_WHITE, alpha);
                    }
                    (2, 2) => {
                        // Cannoneer: heavy brass hand-cannon + carriage wheel
                        let tip = xf.apply(18.0, -20.0);
                        s.line(sh.0 - 4.0 * dir, sh.1 + 1.0, tip.0, tip.1, 3.0, C_SAND_GOLD, alpha);
                        let wh = xf.apply(10.0, -10.0);
                        s.disc(wh.0, wh.1, 4.5, C_WOOD_DARK, alpha);
                        if u.attack_anim > 0.16 {
                            s.disc(tip.0, tip.1, 4.0, C_ORANGE, 0.9);
                        }
                    }
                    (3, 0) => {
                        // Rifleman: steel assault rifle with bayonet
                        let tip = xf.apply(19.0, -21.0);
                        let bay = xf.apply(24.0 + swing * 6.0, -22.0 + swing * 4.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.5, C_DARK_GREY, alpha);
                        s.line(tip.0, tip.1, bay.0, bay.1, 0.9, C_LIGHT_GREY, alpha);
                        if u.attack_anim > 0.16 {
                            s.disc(tip.0, tip.1, 3.0, C_YELLOW, 0.9);
                        }
                    }
                    (3, 1) => {
                        // Grenadier: heavy grenade launcher + bandolier
                        let tip = xf.apply(16.0, -22.0);
                        s.line(sh.0 - 2.0 * dir, sh.1 + 1.0, tip.0, tip.1, 2.5, C_OLIVE_DARK, alpha);
                        let pack = [(-8.0, -23.0), (-5.0, -23.0), (-5.0, -13.0), (-8.0, -13.0)];
                        s.fill_poly_xf(&pack, &xf, C_SAND_GOLD, alpha);
                        if u.attack_anim > 0.16 {
                            s.disc(tip.0, tip.1, 3.6, C_ORANGE, 0.9);
                        }
                    }
                    (4, 0) => {
                        // God's Blade: radiant golden energy greatsword + wings
                        let wing = [(-4.0, -24.0), (-14.0, -34.0), (-8.0, -18.0)];
                        s.fill_poly_xf(&wing, &xf, C_GOLD, 0.85 * alpha);
                        let tip = xf.apply(20.0 + swing * 8.0, -27.0 + swing * 14.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 2.2, C_GOLD, alpha);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.0, C_WHITE, alpha);
                    }
                    (4, 1) => {
                        // Laser Blaster: cyan plasma rifle
                        let tip = xf.apply(18.0, -21.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.8, C_CYAN, alpha);
                    }
                    _ => {
                        // Musketeer: long brass-fitted musket
                        let tip = xf.apply(19.0, -21.0);
                        s.line(sh.0, sh.1, tip.0, tip.1, 1.5, C_WOOD, alpha);
                        if u.attack_anim > 0.16 {
                            s.disc(tip.0, tip.1, 3.2, C_YELLOW, 0.9);
                        }
                    }
                }
            }
        }

        // Unit HP bar when damaged
        if u.active == UNIT_ALIVE && u.hp < u.max_hp - 0.5 {
            let frac = (u.hp / u.max_hp).clamp(0.0, 1.0);
            let bw = 22.0;
            let by = y - 46.0;
            s.rect(x - bw * 0.5, by, bw, 3.5, 1.0, C_INK, 0.78);
            let fc = if frac > 0.60 {
                C_HP_GREEN
            } else if frac > 0.30 {
                C_HP_AMBER
            } else {
                C_RED_BRIGHT
            };
            s.rect(x - bw * 0.5, by, bw * frac, 3.5, 1.0, fc, 1.0);
        }
    }

    fn draw_projectiles(&self, s: &mut Screen) {
        for p in &self.s.projs {
            if p.active == 0 {
                continue;
            }
            match p.kind {
                PROJ_STONE => {
                    s.disc(p.x, p.y, 2.8, C_SLATE_GREY, 1.0);
                    s.disc(p.x - 0.6, p.y - 0.6, 1.2, C_CREAM, 0.7);
                }
                PROJ_ARROW | PROJ_FIRE_ARROW => {
                    let dx = p.rot.cos() * 8.0;
                    let dy = p.rot.sin() * 8.0;
                    let col = if p.kind == PROJ_FIRE_ARROW { C_ORANGE } else { C_WOOD };
                    s.line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 1.1, col, 1.0);
                    if p.kind == PROJ_FIRE_ARROW {
                        s.disc(p.x + dx, p.y + dy, 3.0, C_YELLOW, 0.95);
                    }
                }
                PROJ_BOULDER => {
                    s.disc(p.x, p.y, 5.2, C_ORANGE, 0.45);
                    s.disc(p.x, p.y, 4.0, C_CHARCOAL, 1.0);
                }
                PROJ_BULLET => {
                    let dx = p.rot.cos() * 6.0;
                    let dy = p.rot.sin() * 6.0;
                    s.line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 1.2, C_LIGHT_GOLD, 1.0);
                }
                PROJ_CANNON => {
                    s.disc(p.x, p.y, 4.5, C_INK, 1.0);
                    s.disc(p.x - 1.2, p.y - 1.2, 1.6, C_LIGHT_GREY, 0.75);
                }
                PROJ_MISSILE => {
                    let dx = p.rot.cos() * 7.0;
                    let dy = p.rot.sin() * 7.0;
                    s.line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 2.0, C_CREAM, 1.0);
                    s.disc(p.x - dx, p.y - dy, 3.2, C_ORANGE, 0.9);
                }
                PROJ_LASER => {
                    let dx = p.rot.cos() * 10.0;
                    let dy = p.rot.sin() * 10.0;
                    let col = if p.side == SIDE_PLAYER { C_CYAN } else { C_MAGENTA };
                    s.line(p.x - dx, p.y - dy, p.x + dx, p.y + dy, 2.2, col, 0.8);
                    s.line(p.x - dx * 0.7, p.y - dy * 0.7, p.x + dx * 0.7, p.y + dy * 0.7, 1.0, C_WHITE, 1.0);
                }
                PROJ_METEOR => {
                    s.disc_grad(p.x, p.y, 13.0, C_ORANGE, C_CRIMSON, 0.85, 0.0);
                    s.disc(p.x, p.y, 6.5, C_CHARCOAL, 1.0);
                    s.disc(p.x - 1.5, p.y - 1.5, 3.2, C_YELLOW, 0.9);
                }
                _ => {
                    // PROJ_BOMB
                    s.rect_turned(p.x, p.y, 9.0, 5.5, 2.5, p.rot, C_DARK_GREY, 1.0);
                    s.disc(p.x, p.y, 2.0, C_RED_BRIGHT, 0.95);
                }
            }
        }
    }

    fn draw_special_effects(&self, s: &mut Screen) {
        // Bomber Jet for Special 4
        if self.s.special_active == 4 {
            let bx = self.s.special_x;
            let by = 122.0;
            let jet = [
                (bx - 36.0, by),
                (bx - 22.0, by - 12.0),
                (bx + 18.0, by - 6.0),
                (bx + 36.0, by),
                (bx + 16.0, by + 6.0),
                (bx - 26.0, by + 5.0),
            ];
            s.fill_poly(&jet, C_CHARCOAL, 0.95);
            s.polyline(&jet, true, 0.9, C_LIGHT_GREY, 0.9);
            s.disc(bx - 36.0, by + 1.0, 4.5, C_ORANGE, 0.9);
        }

        // Orbital beam / Divine lightning pillars
        for b in &self.s.beams {
            if b.active == 0 {
                continue;
            }
            let fade = (1.0 - b.age / b.life).clamp(0.0, 1.0);
            if b.kind == 0 {
                // Divine Smite lightning bolt
                let segs = [
                    (b.x - 8.0, 0.0),
                    (b.x + 10.0, 110.0),
                    (b.x - 12.0, 230.0),
                    (b.x + 6.0, 310.0),
                    (b.x, GROUND_Y - 10.0),
                ];
                s.polyline(&segs, false, 3.2, C_GOLD, 0.7 * fade);
                s.polyline(&segs, false, 1.4, C_WHITE, fade);
            } else {
                // Orbital Ion Laser pillar
                let w = 30.0 * fade;
                s.rect(b.x - w * 0.5, -20.0, w, GROUND_Y + 22.0, 0.0, C_CYAN, 0.45 * fade);
                s.rect(b.x - w * 0.22, -20.0, w * 0.44, GROUND_Y + 22.0, 0.0, C_WHITE, 0.9 * fade);
                s.ellipse(b.x, GROUND_Y, 26.0 * fade, 7.0 * fade, C_CYAN, 0.8 * fade);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top-left Age of War telemetry strip (Row 1)
        s.rect(8.0, 6.0, 562.0, 28.0, 6.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 6.0, 562.0, 28.0, 6.0, 0.9, C_HUD_BORDER, 0.85);

        // Coin icon + Gold
        s.disc(23.0, 20.0, 7.5, C_GOLD, 1.0);
        s.ring(23.0, 20.0, 5.5, 1.1, C_SAND_GOLD, 0.9);
        let gold_str = format!("{}", self.s.gold.floor() as i32);
        s.text(&gold_str, 35.0, 20.0, 11.5, C_GOLD, 1.0);

        // Age badge & XP meter
        let age_idx = self.s.player_age as usize;
        let age_lbl = format!("AGE {}: {}", age_idx + 1, AGE_NAMES[age_idx]);
        s.text(&age_lbl, 118.0, 20.0, 10.2, C_PEACH, 1.0);

        let xp_txt = if let Some(need) = self.evolve_threshold() {
            format!("XP {}/{}", self.s.xp, need)
        } else {
            format!("XP {} MAX", self.s.xp)
        };
        s.text(&xp_txt, 276.0, 20.0, 9.6, C_CYAN, 0.95);

        // Kills, Difficulty, Time
        let kills_txt = format!("KILLS {}", self.s.kills);
        s.text(&kills_txt, 388.0, 20.0, 9.6, C_CREAM, 0.95);

        let diff_col = match self.s.opt[0] {
            1 => C_ORANGE,
            2 => C_CORAL,
            _ => C_HP_GREEN,
        };
        s.text_c(DIFF_NAMES[self.s.opt[0] as usize], 484.0, 20.0, 8.2, diff_col, 1.0);
        s.text_r(&wg::clock(self.s.elapsed_ms), 562.0, 20.0, 9.5, C_LIGHT_GOLD, 0.95);

        // Row 2: 6 Clickable Action Buttons
        for i in 0..6 {
            let r = Self::cmd_rect(i);
            let hovered = self.hover_btn == Some(i);
            let (title, sub, key_ch, ready, accent) = match i {
                0..=2 => {
                    let def = Self::unit_def(age_idx, i);
                    let ok = self.s.gold + 1e-4 >= def.cost as f32 && (self.s.queue_len as usize) < MAX_QUEUE;
                    let key = match i {
                        0 => "1",
                        1 => "2",
                        _ => "3",
                    };
                    (def.name, format!("{}G", def.cost), key, ok, C_GOLD)
                }
                3 => {
                    if let Some(cost) = self.turret_upgrade_cost() {
                        let ok = self.s.gold + 1e-4 >= cost as f32;
                        let lbl = if self.s.player_turret == 0 { "TURRET" } else { "UPG TURRET" };
                        (lbl, format!("{}G", cost), "4", ok, C_CYAN)
                    } else {
                        ("TURRET", "MAX AGE".to_string(), "4", false, C_CYAN)
                    }
                }
                4 => {
                    if let Some(need) = self.evolve_threshold() {
                        let ok = self.s.xp >= need;
                        ("EVOLVE", format!("{} XP", need), "5", ok, C_GOLD)
                    } else {
                        ("EVOLVE", "MAX AGE".to_string(), "5", false, C_GOLD)
                    }
                }
                _ => {
                    let ok = self.s.special_charge >= 1.0 - 1e-4 && self.s.special_active == 0;
                    let pct = (self.s.special_charge * 100.0).round() as i32;
                    let sub = if self.s.special_active != 0 {
                        "ACTIVE!".to_string()
                    } else if ok {
                        "READY!".to_string()
                    } else {
                        format!("{}%", pct)
                    };
                    (SPECIAL_NAMES[age_idx], sub, "6", ok, C_MAGENTA)
                }
            };

            let bg = if hovered && ready {
                mix(accent, C_HUD_PANEL, 0.25)
            } else if ready {
                C_HUD_PANEL
            } else {
                C_HUD_BG
            };
            let border = if ready { accent } else { C_HUD_BORDER };
            let txt_a = if ready { 1.0 } else { 0.55 };

            s.rect(r.x, r.y, r.w, r.h, 5.0, bg, 0.90);
            if i == 5 {
                // Special charge fill bar
                let fill_w = (r.w - 4.0) * self.s.special_charge.clamp(0.0, 1.0);
                if fill_w > 0.5 {
                    s.rect(r.x + 2.0, r.y + r.h - 6.0, fill_w, 4.0, 1.5, accent, 0.95);
                }
            }
            s.rect_outline(
                r.x,
                r.y,
                r.w,
                r.h,
                5.0,
                if ready { 1.2 } else { 0.75 },
                border,
                if ready { 0.95 } else { 0.6 },
            );

            // Key badge
            s.rect(r.x + 3.0, r.y + 3.0, 13.0, 12.0, 3.0, border, 0.30);
            s.text_c(key_ch, r.x + 9.5, r.y + 9.0, 7.8, C_WHITE, txt_a);

            let t_sz = s.fit_size(title, 8.2, r.w - 22.0);
            s.text_c(title, r.x + r.w * 0.5 + 5.0, r.y + 15.0, t_sz, C_WHITE, txt_a);
            let s_sz = s.fit_size(&sub, 8.8, r.w - 10.0);
            s.text_c(&sub, r.x + r.w * 0.5, r.y + 32.0, s_sz, accent, txt_a);
        }

        // Training Queue Bar under unit buttons
        if self.s.queue_len > 0 || self.s.player_age == 0 {
            s.rect(10.0, 88.0, 276.0, 18.0, 4.0, C_HUD_BG, 0.80);
            s.rect_outline(10.0, 88.0, 276.0, 18.0, 4.0, 0.7, C_HUD_BORDER, 0.75);
            for slot in 0..MAX_QUEUE {
                let sx = 16.0 + slot as f32 * 16.0;
                let filled = slot < self.s.queue_len as usize;
                s.rect(
                    sx,
                    92.0,
                    12.0,
                    10.0,
                    2.0,
                    if filled { C_GOLD } else { C_HUD_PANEL },
                    if filled { 0.95 } else { 0.75 },
                );
            }
            if self.s.queue_len > 0 && self.s.train_total > 0.0 {
                let prog = (1.0 - self.s.train_timer / self.s.train_total).clamp(0.0, 1.0);
                s.rect(102.0, 93.0, 176.0, 8.0, 2.5, C_HUD_PANEL, 1.0);
                s.rect(102.0, 93.0, 176.0 * prog, 8.0, 2.5, C_HP_GREEN, 1.0);
            } else {
                s.text("QUEUE EMPTY  SPACE/A: TRAIN", 104.0, 97.0, 7.6, C_CREAM, 0.85);
            }
        }

        // Top-right Icon Row (FastForward + Restart)
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);
        if self.s.fast_forward != 0 {
            s.rect(584.0, 38.0, 22.0, 12.0, 3.0, C_GOLD, 0.95);
            s.text_c("2X", 595.0, 44.0, 8.0, C_HUD_BG, 1.0);
        }

        // Bottom Battlefield Minimap / Camera Pan Bar
        s.rect(PAN_LEFT_RECT.x, PAN_LEFT_RECT.y, PAN_LEFT_RECT.w, PAN_LEFT_RECT.h, 5.0, C_HUD_BG, 0.88);
        s.rect_outline(
            PAN_LEFT_RECT.x,
            PAN_LEFT_RECT.y,
            PAN_LEFT_RECT.w,
            PAN_LEFT_RECT.h,
            5.0,
            0.8,
            C_HUD_BORDER,
            0.85,
        );
        s.text_c("<", PAN_LEFT_RECT.center().x, PAN_LEFT_RECT.center().y, 11.0, C_WHITE, 0.95);

        s.rect(PAN_RIGHT_RECT.x, PAN_RIGHT_RECT.y, PAN_RIGHT_RECT.w, PAN_RIGHT_RECT.h, 5.0, C_HUD_BG, 0.88);
        s.rect_outline(
            PAN_RIGHT_RECT.x,
            PAN_RIGHT_RECT.y,
            PAN_RIGHT_RECT.w,
            PAN_RIGHT_RECT.h,
            5.0,
            0.8,
            C_HUD_BORDER,
            0.85,
        );
        s.text_c(">", PAN_RIGHT_RECT.center().x, PAN_RIGHT_RECT.center().y, 11.0, C_WHITE, 0.95);

        s.rect(PAN_BAR_RECT.x, PAN_BAR_RECT.y, PAN_BAR_RECT.w, PAN_BAR_RECT.h, 5.0, C_HUD_BG, 0.88);
        s.rect_outline(PAN_BAR_RECT.x, PAN_BAR_RECT.y, PAN_BAR_RECT.w, PAN_BAR_RECT.h, 5.0, 0.8, C_HUD_BORDER, 0.85);

        // Minimap units & bases
        let map_x = |wx: f32| PAN_BAR_RECT.x + 8.0 + (wx / WORLD_W).clamp(0.0, 1.0) * (PAN_BAR_RECT.w - 16.0);
        s.rect(map_x(PLAYER_BASE_X) - 4.0, PAN_BAR_RECT.y + 6.0, 8.0, 12.0, 1.5, C_PLAYER_LIGHT, 1.0);
        s.rect(map_x(ENEMY_BASE_X) - 4.0, PAN_BAR_RECT.y + 6.0, 8.0, 12.0, 1.5, C_CORAL, 1.0);
        for u in &self.s.units {
            if u.active == UNIT_ALIVE {
                let c = if u.side == SIDE_PLAYER { C_CYAN } else { C_RED_BRIGHT };
                s.disc(map_x(u.x), PAN_BAR_RECT.center().y, 2.4, c, 0.95);
            }
        }
        // Current camera viewport indicator
        let view_x = PAN_BAR_RECT.x + 4.0 + (self.s.cam_x / WORLD_W) * (PAN_BAR_RECT.w - 8.0);
        let view_w = (STAGE_W / WORLD_W) * (PAN_BAR_RECT.w - 8.0);
        s.rect_outline(view_x, PAN_BAR_RECT.y + 2.0, view_w, PAN_BAR_RECT.h - 4.0, 3.0, 1.2, C_GOLD, 0.92);

        // Gameover / Victory Banner
        if self.s.outcome != OUTCOME_NONE {
            let (title, col) = if self.s.outcome == OUTCOME_WIN {
                ("VICTORY! ENEMY BASE RAZED", C_GOLD)
            } else {
                ("DEFEAT! YOUR BASE FELL", C_CORAL)
            };
            s.rect(175.0, 168.0, 300.0, 56.0, 8.0, C_HUD_BG, 0.90);
            s.rect_outline(175.0, 168.0, 300.0, 56.0, 8.0, 1.4, col, 0.95);
            s.text_c(title, STAGE_W * 0.5, 187.0, 13.0, col, 1.0);
            s.text_c("PRESS R OR CLICK RESTART", STAGE_W * 0.5, 208.0, 9.2, C_WHITE, 0.95);
        }

        // Portrait framing when tall mobile viewport provides extra vertical space
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_GOLD, 0.45);
            s.text_c("AGE OF WAR", STAGE_W * 0.5, -24.0, 15.0, C_GOLD, 0.95);
        }
        if vy1 > STAGE_H + 50.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GOLD, 0.45);
            s.rect(20.0, STAGE_H + 18.0, STAGE_W - 40.0, 62.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(20.0, STAGE_H + 18.0, STAGE_W - 40.0, 62.0, 8.0, 1.0, C_HUD_BORDER, 0.85);
            let p_hp =
                format!("PLAYER BASE: {}/{}", self.s.player_hp.ceil().max(0.0) as i32, self.s.player_max_hp as i32);
            let e_hp = format!("ENEMY BASE: {}/{}", self.s.enemy_hp.ceil().max(0.0) as i32, self.s.enemy_max_hp as i32);
            s.text(&p_hp, 36.0, STAGE_H + 38.0, 10.5, C_PLAYER_LIGHT, 1.0);
            s.text_r(&e_hp, STAGE_W - 36.0, STAGE_H + 38.0, 10.5, C_CORAL, 1.0);
            s.text_c(
                "TAP HUD BUTTONS TO TRAIN, TURRET, EVOLVE + SPECIAL",
                STAGE_W * 0.5,
                STAGE_H + 60.0,
                9.2,
                C_CREAM,
                0.92,
            );
        }
    }
}

impl Game for AgeOfWar {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[3];

    fn new() -> Self {
        let mut g = AgeOfWar {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_phase: 0.0,
            hover_icon: None,
            hover_btn: None,
            pan_hover: 0,
            ptr_x: 0.0,
            ptr_y: 0.0,
            ptr_inside: false,
            ptr_touch: false,
            dragging_pan: false,
            pending_events: 0,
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
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_phase = 0.0;
        self.hover_icon = None;
        self.hover_btn = None;
        self.pan_hover = 0;
        self.dragging_pan = false;
        self.pending_events = 0;
    }

    fn update(&mut self, input: &Input) -> u32 {
        let mut events = self.pending_events;
        self.pending_events = 0;

        if input.dt <= 0 {
            return events;
        }
        let dt_ms = input.dt;
        let dt_s = dt_ms as f32 / 1000.0;
        self.anim_phase = (self.anim_phase + dt_s * 2.5) % TAU;
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);

        // Camera scrolling works anytime (keys + pointer edge hover)
        let mut pan_vel = 0.0f32;
        if input.held & wg::LEFT != 0 {
            pan_vel -= 340.0;
        }
        if input.held & wg::RIGHT != 0 {
            pan_vel += 340.0;
        }
        if self.ptr_inside && !self.ptr_touch && !self.dragging_pan && self.ptr_y > 108.0 && self.ptr_y < 410.0 {
            if self.ptr_x < 75.0 {
                pan_vel -= 320.0 * ((75.0 - self.ptr_x) / 75.0).clamp(0.0, 1.0);
            } else if self.ptr_x > STAGE_W - 75.0 {
                pan_vel += 320.0 * ((self.ptr_x - (STAGE_W - 75.0)) / 75.0).clamp(0.0, 1.0);
            }
        }
        if pan_vel != 0.0 {
            self.s.cam_x = (self.s.cam_x + pan_vel * dt_s).clamp(0.0, MAX_CAM_X);
        }

        if self.s.outcome != OUTCOME_NONE {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                events |= wg::EV_GAMEOVER | if self.s.outcome == OUTCOME_WIN { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return events;
        }

        if input.pressed & wg::A != 0 && self.train_best_affordable() {
            events |= self.pending_events;
            self.pending_events = 0;
        }
        if input.pressed & wg::B != 0 && self.trigger_special() {
            events |= self.pending_events;
            self.pending_events = 0;
        }

        let mult = if self.s.fast_forward != 0 { 2 } else { 1 };
        let sim_ms = dt_ms.saturating_mul(mult);
        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(sim_ms);

        let substeps = ((sim_ms + 24) / 25).max(1);
        let sub_dt = (sim_ms as f32 / 1000.0) / substeps as f32;
        for _ in 0..substeps {
            events |= self.step_sim(sub_dt);
            if self.s.outcome != OUTCOME_NONE {
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    events |= wg::EV_GAMEOVER | if self.s.outcome == OUTCOME_WIN { wg::EV_WIN } else { wg::EV_LOSE };
                }
                return events;
            }
        }
        let _ = FLASH_FPS;
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.ptr_x = p.x;
        self.ptr_y = p.y;
        self.ptr_inside = p.inside;
        self.ptr_touch = p.touch;

        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_btn = if p.inside { Self::hud_button_hit(p.x, p.y) } else { None };
        self.pan_hover = if p.inside && !p.touch && p.y > 108.0 && p.y < 410.0 {
            if p.x < 75.0 {
                -1
            } else if p.x > STAGE_W - 75.0 {
                1
            } else {
                0
            }
        } else {
            0
        };

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.dragging_pan = false;
        }

        let mut events = 0u32;
        if p.pressed & wg::M_LEFT != 0 {
            if let Some(icon) = Self::controls_row().hit(p.x, p.y) {
                match icon {
                    Icon::FastForward => {
                        self.s.fast_forward ^= 1;
                        return wg::EV_BLIP;
                    }
                    Icon::Restart => {
                        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                        self.start(next_seed);
                        return wg::EV_BLIP;
                    }
                    _ => {}
                }
            }
            if PAN_LEFT_RECT.contains(p.x, p.y) {
                self.s.cam_x = (self.s.cam_x - 160.0).clamp(0.0, MAX_CAM_X);
                return wg::EV_BLIP;
            }
            if PAN_RIGHT_RECT.contains(p.x, p.y) {
                self.s.cam_x = (self.s.cam_x + 160.0).clamp(0.0, MAX_CAM_X);
                return wg::EV_BLIP;
            }
            if PAN_BAR_RECT.contains(p.x, p.y) {
                self.dragging_pan = true;
                let t = ((p.x - PAN_BAR_RECT.x) / PAN_BAR_RECT.w).clamp(0.0, 1.0);
                self.s.cam_x = (t * WORLD_W - STAGE_W * 0.5).clamp(0.0, MAX_CAM_X);
                return 0;
            }
            if let Some(btn) = Self::hud_button_hit(p.x, p.y) {
                match btn {
                    0..=2 => {
                        self.enqueue_unit(btn);
                    }
                    3 => {
                        self.buy_or_upgrade_turret();
                    }
                    4 => {
                        self.evolve_age();
                    }
                    5 => {
                        self.trigger_special();
                    }
                    _ => {}
                }
                events |= self.pending_events;
                self.pending_events = 0;
                return events;
            }
        }

        if self.dragging_pan && p.inside && (p.held & wg::M_LEFT) != 0 {
            let t = ((p.x - PAN_BAR_RECT.x) / PAN_BAR_RECT.w).clamp(0.0, 1.0);
            self.s.cam_x = (t * WORLD_W - STAGE_W * 0.5).clamp(0.0, MAX_CAM_X);
        }
        events
    }

    fn wheel(&mut self, lines: f32) -> u32 {
        self.s.cam_x = (self.s.cam_x + lines * 45.0).clamp(0.0, MAX_CAM_X);
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            self.pending_events |= wg::EV_BLIP;
            return true;
        }
        let digit = code & 0xff;
        match digit {
            49 => self.enqueue_unit(0),
            50 => self.enqueue_unit(1),
            51 => self.enqueue_unit(2),
            52 => self.buy_or_upgrade_turret(),
            53 => self.evolve_age(),
            54 => self.trigger_special(),
            70 | 102 => {
                self.s.fast_forward ^= 1;
                self.pending_events |= wg::EV_BLIP;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.player_age + 1) * 16 + (self.s.opt[0] as u32 + 1);
        let (sky_top, sky_mid, sky_bot) = Self::era_sky(self.s.player_age);
        let (_, _, deep_ground) = Self::era_ground(self.s.player_age);

        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, STAGE_H - by0, 0.0, sky_top, sky_bot, 1.0);
            s.rect_grad(bx0, 140.0, bx1 - bx0, GROUND_Y - 140.0, 0.0, sky_mid, sky_bot, 0.45);
            if by1 > STAGE_H {
                s.rect_grad(bx0, STAGE_H, bx1 - bx0, by1 - STAGE_H, 0.0, deep_ground, C_INK, 1.0);
            }
        });

        let (sx, sy) = self.shake.offset();
        s.with_offset(-self.s.cam_x + sx, sy, |s| {
            self.draw_parallax_horizon(s);
            self.draw_battlefield_ground(s);
            self.draw_fortress(s, SIDE_PLAYER);
            self.draw_fortress(s, SIDE_ENEMY);
            for u in &self.s.units {
                if u.active != UNIT_FREE {
                    self.draw_unit(s, u);
                }
            }
            self.draw_projectiles(s);
            self.draw_special_effects(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.outcome == OUTCOME_NONE || self.fx.busy() || self.popups.busy() || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_i = match self.hover_icon {
            Some(Icon::FastForward) => 1u8,
            Some(Icon::Restart) => 2u8,
            _ => 0u8,
        };
        let hov_b = self.hover_btn.map_or(255u8, |b| b as u8);
        h = hash(h, &[hov_i, hov_b, self.pan_hover as u8]);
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
        self.s.outcome != OUTCOME_NONE
    }

    fn won(&self) -> bool {
        self.s.outcome == OUTCOME_WIN
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => (self.s.player_age + 1) as i32,
            1 => self.s.kills as i32,
            2 => self.s.player_hp.ceil().max(0.0) as i32,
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
        if self.s.elapsed_ms < 0
            || self.s.gameover_emitted > 1
            || self.s.outcome > OUTCOME_LOSE
            || self.s.fast_forward > 1
            || self.s.player_age >= MAX_AGES as u32
            || self.s.enemy_age >= MAX_AGES as u32
            || self.s.player_turret > MAX_AGES as u32
            || self.s.enemy_turret > MAX_AGES as u32
            || self.s.queue_len as usize > MAX_QUEUE
            || (self.s.queue_len > 0 && self.s.queue[0] == 0)
            || self.s.special_active > MAX_AGES as u32
            || self.s.ai_unit_unlock == 0
            || self.s.ai_unit_unlock > 3
            || self.s.ai_queued_id > (MAX_AGES * 3) as u32
        {
            return false;
        }
        for &q in &self.s.queue {
            if q > (MAX_AGES * 3) as u32 {
                return false;
            }
        }
        let scalars = [
            self.s.player_hp,
            self.s.player_max_hp,
            self.s.enemy_hp,
            self.s.enemy_max_hp,
            self.s.gold,
            self.s.enemy_gold,
            self.s.turret_cd,
            self.s.enemy_turret_cd,
            self.s.turret_ang,
            self.s.enemy_turret_ang,
            self.s.turret_recoil,
            self.s.enemy_turret_recoil,
            self.s.cam_x,
            self.s.train_timer,
            self.s.train_total,
            self.s.special_charge,
            self.s.special_timer,
            self.s.special_tick,
            self.s.special_x,
            self.s.ai_timer,
            self.s.ai_tech_timer,
            self.s.ai_train_timer,
            self.s.income_accum,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.player_max_hp < 100.0
            || self.s.enemy_max_hp < 100.0
            || self.s.player_hp < 0.0
            || self.s.player_hp > self.s.player_max_hp + 1.0
            || self.s.enemy_hp < 0.0
            || self.s.enemy_hp > self.s.enemy_max_hp + 1.0
            || self.s.gold < 0.0
            || self.s.enemy_gold < 0.0
            || !(0.0..=MAX_CAM_X).contains(&self.s.cam_x)
            || !(0.0..=1.0).contains(&self.s.special_charge)
            || self.s.train_timer < -1.0
            || self.s.train_total < 0.0
        {
            return false;
        }
        for u in &self.s.units {
            if u.active > UNIT_DYING {
                return false;
            }
            if u.active != UNIT_FREE {
                let fs = [
                    u.x,
                    u.hp,
                    u.max_hp,
                    u.dmg_melee,
                    u.dmg_ranged,
                    u.rng_melee,
                    u.rng_shoot,
                    u.speed,
                    u.attack_cd,
                    u.attack_anim,
                    u.walk_phase,
                    u.hurt_flash,
                    u.die_timer,
                ];
                if fs.iter().any(|v| !v.is_finite())
                    || u.side < SIDE_PLAYER
                    || u.side > SIDE_ENEMY
                    || u.age >= MAX_AGES as u32
                    || u.kind >= 3
                    || u.max_hp <= 0.0
                    || u.state > STATE_DIE
                    || !(-50.0..=WORLD_W + 50.0).contains(&u.x)
                {
                    return false;
                }
            }
        }
        for p in &self.s.projs {
            if p.active > 1 {
                return false;
            }
            if p.active != 0 {
                let fs = [p.x, p.y, p.vx, p.vy, p.gravity, p.dmg, p.splash, p.rot];
                if fs.iter().any(|v| !v.is_finite())
                    || p.side < SIDE_PLAYER
                    || p.side > SIDE_ENEMY
                    || p.kind > PROJ_BOMB
                {
                    return false;
                }
            }
        }
        for b in &self.s.beams {
            if b.active > 1
                || !b.x.is_finite()
                || !b.age.is_finite()
                || !b.life.is_finite()
                || b.age < 0.0
                || b.life < 0.0
            {
                return false;
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_btn = None;
        self.pan_hover = 0;
        self.dragging_pan = false;
        self.pending_events = 0;
        true
    }
}

wg::game!(AgeOfWar);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn to_screen(px: f32, py: f32) -> (i32, i32) {
        let rt = WG_GAME.get();
        let (sx, sy) = rt.screen.px(px, py);
        (sx.round() as i32, sy.round() as i32)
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
    fn init_and_three_difficulty_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(11);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(0), 1); // Age 1
        assert_eq!(wg_stat(1), 0); // Kills 0
        assert_eq!(wg_stat(2), 500); // Base HP 500
        assert_eq!(wg_stat(3), -1);
        assert_eq!(wg_option(1, 0), -1);

        // Verify all 3 difficulty choices (Normal, Harder, Impossible)
        let mut hps = [0.0f32; 3];
        for diff in 0..3 {
            assert_eq!(wg_option(0, diff), diff);
            wg_init(22);
            WG_GAME.get().game.spawn_unit(1, SIDE_ENEMY);
            let u = WG_GAME.get().game.s.units.iter().find(|u| u.active == UNIT_ALIVE).unwrap();
            hps[diff as usize] = u.max_hp;
        }
        assert!(hps[0] < hps[1] && hps[1] < hps[2], "expected scaling HP across difficulties: {hps:?}");
        assert!((hps[0] - 55.0).abs() < 0.1);
        assert!((hps[1] - 55.0 * 1.3).abs() < 0.1);
        assert!((hps[2] - 55.0 * 2.0).abs() < 0.1);
    }

    #[test]
    fn unit_training_combat_gold_kills_and_turret_firing() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Key '4' builds Rock Slingshot Turret ($100 from $175 starting gold -> $75 left)
        assert_eq!(wg_key('4' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.player_turret, 1);
        // Key '1' trains Clubman ($15) & wg::A trains Slingshot ($25)
        assert_eq!(wg_key('1' as i32), 1);
        wg_frame(wg::A as i32, 25);
        assert_eq!(WG_GAME.get().game.s.queue_len, 2);

        // Spawn an enemy wave and advance simulation so turret + player units engage and defeat enemies
        WG_GAME.get().game.spawn_unit(1, SIDE_ENEMY);
        WG_GAME.get().game.spawn_unit(2, SIDE_ENEMY);

        let mut saw_proj = false;
        for _ in 0..420 {
            wg_frame(0, 40);
            if WG_GAME.get().game.s.projs.iter().any(|p| p.active != 0) {
                saw_proj = true;
            }
        }
        assert!(saw_proj, "expected turret or slingshot projectiles during combat");
        assert!(wg_stat(1) >= 1, "expected at least 1 enemy kill, got {}", wg_stat(1));
        assert!(wg_score() > 0, "expected positive score after kills");
        assert!(WG_GAME.get().game.s.xp > 0, "expected XP gain from combat");
    }

    #[test]
    fn xp_evolution_and_special_attacks_across_ages() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(33);
        wg_resize(800, 600);

        // Test Age 1 Meteor Shower via wg::B
        WG_GAME.get().game.spawn_unit(1, SIDE_ENEMY);
        let ev = wg_frame(wg::B as i32, 40);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.special_active, 1);
        for _ in 0..20 {
            wg_frame(0, 40);
        }

        // Evolve across Ages 2..=5 and trigger each Age's Special Attack
        for target_age in 1..MAX_AGES {
            {
                let g = &mut WG_GAME.get().game;
                g.s.xp = EVOLVE_XP[target_age - 1];
                g.s.special_charge = 1.0;
                g.s.special_active = 0;
                g.s.gold += 5000.0;
            }
            let prev_hp = WG_GAME.get().game.s.player_max_hp;
            assert_eq!(wg_key('5' as i32), 1);
            let ev_lvl = wg_frame(0, 25);
            assert_ne!(ev_lvl & wg::EV_LEVEL as i32, 0);
            assert_eq!(wg_stat(0), (target_age + 1) as i32);
            assert!(WG_GAME.get().game.s.player_max_hp > prev_hp);

            // Spawn enemies and fire Age-specific Special via '6' key
            WG_GAME.get().game.spawn_unit((target_age * 3 + 1) as u32, SIDE_ENEMY);
            assert_eq!(wg_key('6' as i32), 1);
            assert_eq!(WG_GAME.get().game.s.special_active, (target_age + 1) as u32);
            for _ in 0..25 {
                wg_frame(0, 40);
            }
        }
        assert_eq!(wg_stat(0), 5);
    }

    #[test]
    fn base_destruction_win_and_defeat_emit_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);

        // 1. Victory: player squad razes enemy base
        wg_init(44);
        wg_resize(800, 600);
        {
            let g = &mut WG_GAME.get().game;
            g.s.enemy_hp = 15.0;
            g.spawn_unit(3, SIDE_PLAYER);
            for u in &mut g.s.units {
                if u.active == UNIT_ALIVE && u.side == SIDE_PLAYER {
                    u.x = ENEMY_BASE_EDGE - 15.0;
                }
            }
        }
        let mut win_events = 0;
        let expected_win = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for _ in 0..60 {
            let ev = wg_frame(0, 40);
            if (ev & expected_win) == expected_win {
                win_events += 1;
            }
        }
        assert_eq!(win_events, 1, "expected EV_WIN | EV_GAMEOVER emitted exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 40), 0);
        }

        // 2. Defeat: enemy squad destroys player base
        wg_init(45);
        {
            let g = &mut WG_GAME.get().game;
            g.s.player_hp = 12.0;
            g.spawn_unit(3, SIDE_ENEMY);
            for u in &mut g.s.units {
                if u.active == UNIT_ALIVE && u.side == SIDE_ENEMY {
                    u.x = PLAYER_BASE_EDGE + 15.0;
                }
            }
        }
        let mut lose_events = 0;
        let expected_lose = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..60 {
            let ev = wg_frame(0, 40);
            if (ev & expected_lose) == expected_lose {
                lose_events += 1;
            }
        }
        assert_eq!(lose_events, 1, "expected EV_GAMEOVER | EV_LOSE emitted exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(2), 0);
        for _ in 0..20 {
            assert_eq!(wg_frame(0, 40), 0);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(99);
        wg_resize(800, 600);

        wg_key('1' as i32);
        wg_key('4' as i32);
        for _ in 0..45 {
            wg_frame(wg::RIGHT as i32, 40);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "save size {sz} exceeded 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_cam = WG_GAME.get().game.s.cam_x;
        let saved_turret = WG_GAME.get().game.s.player_turret;
        assert!(saved_cam > 0.0);
        assert_eq!(saved_turret, 1);

        // Mutate state further
        for _ in 0..30 {
            wg_frame(wg::LEFT as i32, 40);
        }
        assert!((WG_GAME.get().game.s.cam_x - saved_cam).abs() > 1.0);

        // Restore valid save
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert!((WG_GAME.get().game.s.cam_x - saved_cam).abs() < 0.01);
        assert_eq!(WG_GAME.get().game.s.player_turret, saved_turret);

        // Reject 0xFF corrupt save
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 500);

        // Reject 0x00 corrupt save
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn landscape_portrait_colors_and_pointer_controls() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);
        wg_resize(800, 600);

        // Click HUD Unit 1 button & Pan Bar in landscape
        let u1 = AgeOfWar::cmd_rect(0).center();
        let (mx, my) = to_screen(u1.x, u1.y);
        wg_mouse(mx, my, 1);
        wg_frame(0, 25);
        wg_mouse(mx, my, 0);
        assert_eq!(WG_GAME.get().game.s.queue_len, 1);

        let pan_r = PAN_RIGHT_RECT.center();
        let (px, py) = to_screen(pan_r.x, pan_r.y);
        wg_mouse(px, py, 1);
        wg_frame(0, 25);
        wg_mouse(px, py, 0);
        assert!(WG_GAME.get().game.s.cam_x > 100.0);

        // Landscape color richness
        for _ in 0..12 {
            wg_frame(0, 40);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        // Portrait color richness
        wg_resize(390, 844);
        wg_frame(0, 25);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        // Best score tracking + restart key
        assert!(wg_best(900) >= 900);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(1), 0);
        assert!(wg_best(-1) >= 900);
    }
}
