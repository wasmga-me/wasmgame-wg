//! Frogger (Flash) — native `wasmgame-wg` port decoded from `frogger.swf`
//! (`flash/decoded/frogger/meta.json`, stage `448x484` @ 24 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `flash/decoded/frogger/meta.json`: stage `448x484`, `24.0` fps, bg `#000000`,
//!   palette `#21de00`, `#18a612`, `#8fee7f`, `#000047`, `#000023`, `#ff00de`,
//!   `#de6847`, `#ff4700`, `#ffff00`, `#dedede`, `#ffffff`.
//! - `scripts/frame_3/DoAction.as`:
//!   - 13-row grid (`row 0..=12`, `32` px step, `HOME_TOTAL = 5` home bays):
//!     row `0` home alcoves, rows `1..=5` river (`rowWater = true`), row `6` safe median bank,
//!     rows `7..=11` 5-lane highway (`rowWater = false`), row `12` start curb (`frogCol = 7`, `x = 240`).
//!   - Scoring: `+10` per new forward row (`r < maxRow`), `+40` per bay reached,
//!     `round((time - 15) / 20) * 10` time bonus, `+200` bonus fly (`showFly`/`hideFly`),
//!     `+200` Lady Frog passenger (`logGirl_mc`), `+1000` on clearing all 5 home bays,
//!     plus extra life every `10,000` points.
//!   - Timer: `1200` frames (`50.0 s` @ 24 fps), red warning at `<= 240` frames (`10 s`),
//!     timeout at `<= 12` frames (`newTimer`/`timerMover`).
//!   - Level 2+ home crocodile hazard (`showCroc`/`hideCroc`) & crocodile log (`DefineSprite_66`),
//!     Level 3+ median snake (`snakeMover`) and swimming river otter (`otterMover`).
//! - `scripts/frame_4/DoAction.as` .. `scripts/frame_9/DoAction.as`:
//!   - Lane layout & velocities (`px / 24fps frame`):
//!     row `1` `logM` / `logCroc` (`+3`..`+4`), row `2` `turtleC` pairs (`-3`..`-4`),
//!     row `3` `logB` big logs (`+4`), row `4` `logS` + `logGirl` (`+2`..`+3`),
//!     row `5` `turtleT` triples (`-3`..`-6`), row `7` `lorry` (`-3`),
//!     row `8` `racerGrey` (`+2`..`+10`), row `9` `carBub` (`-3`..`-5`),
//!     row `10` `carTruck` bulldozers (`+2`..`+8`), row `11` `racerYel` (`-2`..`-4`).
//! - `scripts/DefineSprite_78/frame_1..40/DoAction.as`:
//!   - Diving turtle clusters (`turtleC1_mc`, `turtleT5_mc`) cycle between floating,
//!     sinking warning ripples, submerged (`hit_mc._visible = true`), and surfacing.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, KeyRepeat, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4652_4701;
const FLASH_FPS: f32 = 24.0;

const STAGE_W: f32 = 448.0;
const STAGE_H: f32 = 484.0;

const TOP_BAR_H: f32 = 26.0;
const CELL: f32 = 32.0;
const FROG_TOP: f32 = TOP_BAR_H + CELL * 0.5; // 42.0 (row 0 center)
const FROG_BOTTOM: f32 = FROG_TOP + 12.0 * CELL; // 426.0 (row 12 center)
const BOARD_BOTTOM: f32 = FROG_BOTTOM + CELL * 0.5; // 442.0
const FROG_LEFT: f32 = 16.0;
const FROG_RIGHT: f32 = STAGE_W - 16.0; // 432.0
const FROG_START_X: f32 = 240.0; // col 7 (`16 + 7 * 32`)

const HOME_TOTAL: usize = 5;
const BAY_CX: [f32; HOME_TOTAL] = [32.0, 128.0, 224.0, 320.0, 416.0];
const BAY_HALF_W: f32 = 22.0;

const LANE_MIN_X: f32 = -96.0;
const LANE_MAX_X: f32 = STAGE_W + 144.0; // 592.0
const LANE_SPAN: f32 = LANE_MAX_X - LANE_MIN_X; // 688.0

const HOP_MS: f32 = 120.0;
const DEATH_PAUSE_MS: f32 = 620.0;
const SWIPE_THRESHOLD: f32 = 18.0;

const TIMER_MAX_NORMAL: f32 = 1200.0; // 50.0 s @ 24 fps
const TIMER_MAX_RUSH: f32 = 912.0; // 38.0 s @ 24 fps
const TIMER_WARN_FRAMES: f32 = 240.0; // 10.0 s @ 24 fps
const TIMER_MIN_FRAMES: f32 = 12.0;

const DIVE_CYCLE_S: f32 = 4.6;
const CROC_CYCLE_S: f32 = 3.6;

const MAX_ENTITIES: usize = 64;

const HUD_RIGHT: f32 = 442.0;
const HUD_BTN_Y: f32 = 13.0;

// Frog states
const STATE_IDLE: u32 = 0;
const STATE_HOPPING: u32 = 1;
const STATE_DYING: u32 = 2;
const STATE_GAMEOVER: u32 = 3;

// Directions
const DIR_UP: u32 = 0;
const DIR_DOWN: u32 = 1;
const DIR_LEFT: u32 = 2;
const DIR_RIGHT: u32 = 3;

// Death kinds
const DEATH_NONE: u32 = 0;
const DEATH_LAND: u32 = 1;
const DEATH_WATER: u32 = 2;

// Entity kinds
const ENT_LOG: u32 = 1;
const ENT_CROC_LOG: u32 = 2;
const ENT_TURTLE_PAIR: u32 = 3;
const ENT_TURTLE_TRIPLE: u32 = 4;
const ENT_LORRY: u32 = 5;
const ENT_RACER_GREY: u32 = 6;
const ENT_SEDAN: u32 = 7;
const ENT_BULLDOZER: u32 = 8;
const ENT_RACER_YEL: u32 = 9;

// Palette anchored to `flash/decoded/frogger/meta.json`
const C_BG_OUTER: u32 = hex(0x060912);
const C_HUD_BG: u32 = hex(0x0a101d);
const C_HUD_LINE: u32 = hex(0x283a5c);
const C_HUD_TEXT: u32 = hex(0xdedede);
const C_WHITE: u32 = hex(0xffffff);
const C_YELLOW: u32 = hex(0xffff00);
const C_GOLD: u32 = hex(0xffd166);
const C_ORANGE: u32 = hex(0xff4700);
const C_RED: u32 = hex(0xff0000);
const C_CRIMSON: u32 = hex(0x990000);

const C_WATER_TOP: u32 = hex(0x000047);
const C_WATER_DEEP: u32 = hex(0x000023);
const C_WATER_RIPPLE: u32 = hex(0x1f3a8f);
const C_FOAM: u32 = hex(0xb8ecff);
const C_SPLASH: u32 = hex(0x4cc9ff);

const C_HEDGE_DARK: u32 = hex(0x0d5910);
const C_HEDGE_MID: u32 = hex(0x18a612);
const C_HEDGE_LIGHT: u32 = hex(0x21de00);
const C_HEDGE_HIGH: u32 = hex(0x8fee7f);

const C_BANK_DARK: u32 = hex(0x3a054d);
const C_BANK_MID: u32 = hex(0x5b0a75);
const C_BANK_TRIM: u32 = hex(0xff00de);
const C_BANK_EDGE: u32 = hex(0xb342a6);

const C_ROAD_TOP: u32 = hex(0x141822);
const C_ROAD_BOT: u32 = hex(0x0d1018);
const C_ROAD_LINE: u32 = hex(0x333c52);
const C_ROAD_DASH: u32 = hex(0xcfd8ea);

const C_FROG_DARK: u32 = hex(0x11730d);
const C_FROG_BODY: u32 = hex(0x21de00);
const C_FROG_LIGHT: u32 = hex(0x8fee7f);
const C_FROG_BELLY: u32 = hex(0xd4ff9c);
const C_GIRL_PINK: u32 = hex(0xff5ed4);
const C_GIRL_LIGHT: u32 = hex(0xffb8ec);

const C_LOG_DARK: u32 = hex(0x542b14);
const C_LOG_MID: u32 = hex(0x8a4822);
const C_LOG_LIGHT: u32 = hex(0xb56836);
const C_LOG_END: u32 = hex(0xd9a366);

const C_TURTLE_SHELL: u32 = hex(0xde6847);
const C_TURTLE_RIM: u32 = hex(0x992e18);
const C_TURTLE_SKIN: u32 = hex(0x2ca832);
const C_CROC_DARK: u32 = hex(0x1b4d16);
const C_CROC_LIGHT: u32 = hex(0x3b8c2a);

const C_LORRY_CAB: u32 = hex(0xd62828);
const C_LORRY_BOX: u32 = hex(0xe8edf5);
const C_RACER_SILVER: u32 = hex(0xdbe3f0);
const C_SEDAN_BLUE: u32 = hex(0x3d9eff);
const C_DOZER_ORANGE: u32 = hex(0xff9914);
const C_RACER_GOLD: u32 = hex(0xffdf2b);
const C_GLASS: u32 = hex(0x88d4ff);
const C_TIRE: u32 = hex(0x161920);
const C_SNAKE_BODY: u32 = hex(0x97ff00);
const C_OTTER_FUR: u32 = hex(0x7c4a2d);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LaneEntity {
    pub x: f32,
    pub w: f32,
    pub speed: f32,
    pub dive_timer: f32,
    pub row: u32,
    pub kind: u32,
    pub dive_kind: u32,
    pub active: u32,
}
unsafe impl Plain for LaneEntity {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub key_repeat: KeyRepeat,
    pub best: u32,
    pub score: u32,
    pub level: u32,
    pub lives: u32,
    pub crossings: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub frog_state: u32,
    pub frog_dir: u32,
    pub frog_row: u32,
    pub max_row: u32,
    pub hop_from_row: u32,
    pub hop_to_row: u32,
    pub death_kind: u32,
    pub has_girl: u32,
    pub girl_on_log: u32,
    pub queued_dir: u32,
    pub drag_active: u32,
    pub drag_swiped: u32,
    pub fly_bay: u32,
    pub croc_bay: u32,
    pub croc_lethal: u32,
    pub home_count: u32,
    pub home_filled: [u32; HOME_TOTAL],
    pub snake_active: u32,
    pub otter_active: u32,
    pub otter_row: u32,
    pub frog_x: f32,
    pub frog_y: f32,
    pub hop_t: f32,
    pub hop_start_x: f32,
    pub hop_start_y: f32,
    pub hop_end_x: f32,
    pub hop_end_y: f32,
    pub land_squash_ms: f32,
    pub death_timer_ms: f32,
    pub timer_frames: f32,
    pub fly_timer_ms: f32,
    pub croc_timer_ms: f32,
    pub river_scroll: f32,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub snake_x: f32,
    pub snake_dx: f32,
    pub otter_x: f32,
    pub otter_dx: f32,
    pub entities: [LaneEntity; MAX_ENTITIES],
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
            level: 1,
            lives: 3,
            crossings: 0,
            elapsed_ms: 0,
            gameover_emitted: 0,
            frog_state: STATE_IDLE,
            frog_dir: DIR_UP,
            frog_row: 12,
            max_row: 12,
            hop_from_row: 12,
            hop_to_row: 12,
            death_kind: DEATH_NONE,
            has_girl: 0,
            girl_on_log: 0,
            queued_dir: 0,
            drag_active: 0,
            drag_swiped: 0,
            fly_bay: 0,
            croc_bay: 0,
            croc_lethal: 0,
            home_count: 0,
            home_filled: [0; HOME_TOTAL],
            snake_active: 0,
            otter_active: 0,
            otter_row: 4,
            frog_x: FROG_START_X,
            frog_y: FROG_BOTTOM,
            hop_t: 0.0,
            hop_start_x: FROG_START_X,
            hop_start_y: FROG_BOTTOM,
            hop_end_x: FROG_START_X,
            hop_end_y: FROG_BOTTOM,
            land_squash_ms: 0.0,
            death_timer_ms: 0.0,
            timer_frames: TIMER_MAX_NORMAL,
            fly_timer_ms: 3500.0,
            croc_timer_ms: 5500.0,
            river_scroll: 0.0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            snake_x: -60.0,
            snake_dx: 72.0,
            otter_x: -40.0,
            otter_dx: 112.0,
            entities: [LaneEntity::default(); MAX_ENTITIES],
        }
    }
}

pub struct Frogger {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    hover_icon: Option<Icon>,
}

impl Default for Frogger {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn row_y(row: u32) -> f32 {
    FROG_TOP + row as f32 * CELL
}

#[inline]
fn is_water_row(row: u32) -> bool {
    (1..=5).contains(&row)
}

#[inline]
fn is_road_row(row: u32) -> bool {
    (7..=11).contains(&row)
}

#[inline]
fn dir_angle(dir: u32) -> f32 {
    match dir {
        DIR_UP => 0.0,
        DIR_DOWN => PI,
        DIR_LEFT => -PI * 0.5,
        _ => PI * 0.5,
    }
}

impl Frogger {
    fn is_rush(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn max_timer_frames(&self) -> f32 {
        if self.is_rush() {
            TIMER_MAX_RUSH
        } else {
            TIMER_MAX_NORMAL
        }
    }

    fn speed_scale(&self) -> f32 {
        let base = if self.is_rush() { 1.45 } else { 1.0 };
        let lv_bonus = ((self.s.level.saturating_sub(1)) as f32 * 0.12).min(0.95);
        base + lv_bonus
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn add_score(&mut self, pts: u32) {
        if pts == 0 {
            return;
        }
        let old_score = self.s.score;
        self.s.score = self.s.score.saturating_add(pts);
        if self.s.score > self.s.best {
            self.s.best = self.s.score;
        }
        // Authentic 10,000-point 1UP from `frame_3/DoAction.as::updateScore`
        if old_score / 10_000 < self.s.score / 10_000 && self.s.lives < 6 {
            self.s.lives += 1;
            self.popups.push("1UP!", FROG_START_X, 232.0, 14.0, C_HEDGE_LIGHT, 1100);
        }
    }

    fn spawn_frog(&mut self) {
        self.s.frog_state = STATE_IDLE;
        self.s.frog_dir = DIR_UP;
        self.s.frog_row = 12;
        self.s.max_row = 12;
        self.s.hop_from_row = 12;
        self.s.hop_to_row = 12;
        self.s.death_kind = DEATH_NONE;
        self.s.has_girl = 0;
        self.s.queued_dir = 0;
        self.s.frog_x = FROG_START_X;
        self.s.frog_y = FROG_BOTTOM;
        self.s.hop_t = 0.0;
        self.s.hop_start_x = FROG_START_X;
        self.s.hop_start_y = FROG_BOTTOM;
        self.s.hop_end_x = FROG_START_X;
        self.s.hop_end_y = FROG_BOTTOM;
        self.s.land_squash_ms = 0.0;
        self.s.death_timer_ms = 0.0;
        self.s.timer_frames = self.max_timer_frames();
    }

    fn build_level_lanes(&mut self) {
        self.s.entities = [LaneEntity::default(); MAX_ENTITIES];
        let mut slot = 0usize;
        let lv = self.s.level;
        let rush = self.is_rush();
        let sc = self.speed_scale();

        let push_lane = |entities: &mut [LaneEntity; MAX_ENTITIES],
                         slot: &mut usize,
                         row: u32,
                         kind: u32,
                         count: usize,
                         w: f32,
                         flash_dx: f32,
                         offset: f32,
                         dive_mask: u32| {
            let step = LANE_SPAN / count as f32;
            let speed = flash_dx * FLASH_FPS * sc;
            for i in 0..count {
                if *slot >= MAX_ENTITIES {
                    break;
                }
                let x = LANE_MIN_X + (offset + i as f32 * step).rem_euclid(LANE_SPAN);
                let dive_kind = u32::from((dive_mask & (1 << i)) != 0);
                let dive_timer = if dive_kind != 0 { (i as f32 * 1.45) % DIVE_CYCLE_S } else { 0.0 };
                entities[*slot] = LaneEntity { x, w, speed, dive_timer, row, kind, dive_kind, active: 1 };
                *slot += 1;
            }
        };

        // River Row 1: Medium logs (and Croc logs on Lv2+ from `frame_5..9/DoAction.as`)
        if lv == 1 && !rush {
            push_lane(&mut self.s.entities, &mut slot, 1, ENT_LOG, 4, 102.0, 2.75, 48.0, 0);
        } else if lv <= 3 {
            let step = LANE_SPAN / 4.0;
            let speed = 2.9 * FLASH_FPS * sc;
            for i in 0..4 {
                if slot >= MAX_ENTITIES {
                    break;
                }
                let kind = if i == 3 { ENT_CROC_LOG } else { ENT_LOG };
                let w = if kind == ENT_CROC_LOG { 108.0 } else { 98.0 };
                let x = LANE_MIN_X + (36.0 + i as f32 * step).rem_euclid(LANE_SPAN);
                self.s.entities[slot] = LaneEntity {
                    x,
                    w,
                    speed,
                    dive_timer: 0.4,
                    row: 1,
                    kind,
                    dive_kind: u32::from(kind == ENT_CROC_LOG),
                    active: 1,
                };
                slot += 1;
            }
        } else {
            let step = LANE_SPAN / 3.0;
            let speed = 3.2 * FLASH_FPS * sc;
            for i in 0..3 {
                if slot >= MAX_ENTITIES {
                    break;
                }
                let kind = if i >= 1 { ENT_CROC_LOG } else { ENT_LOG };
                let w = if kind == ENT_CROC_LOG { 108.0 } else { 98.0 };
                let x = LANE_MIN_X + (50.0 + i as f32 * step).rem_euclid(LANE_SPAN);
                self.s.entities[slot] = LaneEntity {
                    x,
                    w,
                    speed,
                    dive_timer: i as f32 * 1.1,
                    row: 1,
                    kind,
                    dive_kind: u32::from(kind == ENT_CROC_LOG),
                    active: 1,
                };
                slot += 1;
            }
        }

        // River Row 2: Turtle pairs (`turtleC`, moving left, 1-2 diving clusters)
        let dive_c = if lv >= 3 || rush { 0b0101 } else { 0b0001 };
        let speed_r2 = if lv >= 5 { -3.5 } else { -2.85 };
        push_lane(&mut self.s.entities, &mut slot, 2, ENT_TURTLE_PAIR, 4, 62.0, speed_r2, 82.0, dive_c);

        // River Row 3: Big logs (`logB`, moving right)
        let big_count = if lv == 1 && !rush { 3 } else { 2 };
        let big_w = if big_count == 3 { 150.0 } else { 164.0 };
        push_lane(&mut self.s.entities, &mut slot, 3, ENT_LOG, big_count, big_w, 3.6, 120.0, 0);

        // River Row 4: Short logs + Lady Frog carrier (`logS` / `logGirl`, moving right)
        let short_count = if lv >= 5 { 2 } else { 3 };
        let short_speed = if lv >= 5 { 2.7 } else { 2.0 };
        push_lane(&mut self.s.entities, &mut slot, 4, ENT_LOG, short_count, 88.0, short_speed, 64.0, 0b0010);
        self.s.girl_on_log = 1;

        // River Row 5: Turtle triples (`turtleT`, moving left, 1-2 diving clusters)
        let t_count = if lv >= 6 { 4 } else { 5 };
        let t_speed = match lv {
            1 => -2.75,
            2..=3 => -3.5,
            _ => -4.1,
        };
        let dive_t = if lv >= 3 || rush { 0b10010 } else { 0b10000 };
        push_lane(&mut self.s.entities, &mut slot, 5, ENT_TURTLE_TRIPLE, t_count, 86.0, t_speed, 40.0, dive_t);

        // Highway Row 7: Semi-Lorries (`lorry`, moving left)
        let lorry_count = if lv == 1 && !rush { 2 } else { 3 };
        push_lane(&mut self.s.entities, &mut slot, 7, ENT_LORRY, lorry_count, 72.0, -2.85, 76.0, 0);

        // Highway Row 8: Fast Racecars (`racerGrey`, moving right)
        let (rg_count, rg_speed) = if lv == 1 && !rush {
            (3, 2.3)
        } else if lv == 2 {
            (2, 6.2)
        } else if lv <= 4 {
            (3, 5.8)
        } else {
            (4, 6.0)
        };
        push_lane(&mut self.s.entities, &mut slot, 8, ENT_RACER_GREY, rg_count, 40.0, rg_speed, 54.0, 0);

        // Highway Row 9: Bubble Sedans (`carBub`, moving left)
        let sed_count = if lv == 1 && !rush {
            3
        } else if lv < 5 {
            4
        } else {
            5
        };
        let sed_speed = if lv >= 3 { -3.8 } else { -2.85 };
        push_lane(&mut self.s.entities, &mut slot, 9, ENT_SEDAN, sed_count, 36.0, sed_speed, 118.0, 0);

        // Highway Row 10: Bulldozers (`carTruck`, moving right)
        let doz_count = if lv == 1 && !rush { 3 } else { 4 };
        let doz_speed = match lv {
            1..=2 => 2.1,
            3 => 3.4,
            _ => 4.2,
        };
        push_lane(&mut self.s.entities, &mut slot, 10, ENT_BULLDOZER, doz_count, 42.0, doz_speed, 26.0, 0);

        // Highway Row 11: Yellow Sports Cars (`racerYel`, moving left)
        let (yel_count, yel_off) = if lv == 1 && !rush {
            (3, 222.0)
        } else if lv < 5 {
            (4, 222.0)
        } else {
            (5, 145.0)
        };
        let yel_speed = if lv >= 4 { -3.5 } else { -2.2 };
        push_lane(&mut self.s.entities, &mut slot, 11, ENT_RACER_YEL, yel_count, 36.0, yel_speed, yel_off, 0);

        // Level 3+ (`frame_6/DoAction.as`): median snake & river otter
        if lv >= 3 {
            self.s.snake_active = 1;
            self.s.snake_x = -40.0;
            self.s.snake_dx = 72.0 * sc;
            self.s.otter_active = 1;
            self.s.otter_row = 4;
            self.s.otter_x = -36.0;
            self.s.otter_dx = 108.0 * sc;
        } else {
            self.s.snake_active = 0;
            self.s.otter_active = 0;
        }
    }

    /// Returns `(dive_state, sink_t)` for diving turtles:
    /// 0 = surface (safe), 1 = warning ripples (safe), 2 = submerged (lethal!), 3 = surfacing (safe).
    fn turtle_dive_state(ent: &LaneEntity) -> (u32, f32) {
        if ent.dive_kind == 0 {
            return (0, 0.0);
        }
        let t = ent.dive_timer.rem_euclid(DIVE_CYCLE_S);
        if t < 2.3 {
            (0, 0.0)
        } else if t < 3.4 {
            (1, (t - 2.3) / 1.1)
        } else if t < 4.3 {
            (2, 1.0)
        } else {
            (3, 1.0 - (t - 4.3) / 0.3)
        }
    }

    /// Returns `(mouth_state, open_amt)` for `ENT_CROC_LOG`:
    /// 2 = jaws wide open (head lethal!).
    fn croc_log_mouth_state(ent: &LaneEntity) -> (u32, f32) {
        if ent.kind != ENT_CROC_LOG {
            return (0, 0.0);
        }
        let t = ent.dive_timer.rem_euclid(CROC_CYCLE_S);
        if t < 1.8 {
            (0, 0.0)
        } else if t < 2.25 {
            (1, (t - 1.8) / 0.45 * 0.35)
        } else if t < 3.35 {
            (2, 1.0)
        } else {
            (3, 1.0 - (t - 3.35) / 0.25)
        }
    }

    fn start_hop(&mut self, dir: u32) -> bool {
        if self.s.frog_state != STATE_IDLE {
            return false;
        }
        let (dx, dy): (i32, i32) = match dir {
            DIR_UP => (0, -1),
            DIR_DOWN => (0, 1),
            DIR_LEFT => (-1, 0),
            _ => (1, 0),
        };
        let target_row_i = self.s.frog_row as i32 + dy;
        if !(0..=12).contains(&target_row_i) {
            return false;
        }
        let target_row = target_row_i as u32;

        if dx < 0 && self.s.frog_x <= FROG_LEFT + 2.0 {
            return false;
        }
        if dx > 0 && self.s.frog_x >= FROG_RIGHT - 2.0 {
            return false;
        }
        let mut target_x = self.s.frog_x + dx as f32 * CELL;
        if !is_water_row(target_row) {
            target_x = target_x.clamp(FROG_LEFT, FROG_RIGHT);
        }

        self.s.frog_state = STATE_HOPPING;
        self.s.frog_dir = dir;
        self.s.hop_t = 0.0;
        self.s.hop_from_row = self.s.frog_row;
        self.s.hop_to_row = target_row;
        self.s.hop_start_x = self.s.frog_x;
        self.s.hop_start_y = self.s.frog_y;
        self.s.hop_end_x = target_x;
        self.s.hop_end_y = row_y(target_row);
        true
    }

    fn kill_frog(&mut self, kind: u32, reason: &str) -> u32 {
        if self.s.frog_state == STATE_DYING || self.s.frog_state == STATE_GAMEOVER {
            return 0;
        }
        self.s.lives = self.s.lives.saturating_sub(1);
        self.s.death_kind = kind;
        self.s.has_girl = 0;
        self.s.queued_dir = 0;
        self.s.best = self.s.best.max(self.s.score);

        let (fx, fy) = (self.s.frog_x, self.s.frog_y);
        if kind == DEATH_WATER {
            self.fx.burst(&mut self.s.rng, fx, fy, 18, 125.0, 4.2, 520, C_SPLASH, 50.0);
            self.fx.burst(&mut self.s.rng, fx, fy, 10, 85.0, 2.8, 420, C_FOAM, 25.0);
            self.fx.emit(fx, fy, 0.0, 0.0, 0.0, 0.0, 5.0, 30.0, C_FOAM, 0.9, 440, true);
            self.fx.emit(fx, fy, 0.0, 0.0, 0.0, 0.0, 3.0, 20.0, C_SPLASH, 0.85, 340, true);
            self.shake.trigger(4.5, 260);
            self.popups.push(reason, fx.clamp(48.0, STAGE_W - 48.0), (fy - 14.0).max(40.0), 12.0, C_FOAM, 780);
        } else {
            self.fx.burst(&mut self.s.rng, fx, fy, 20, 145.0, 4.6, 540, C_ORANGE, 75.0);
            self.fx.burst(&mut self.s.rng, fx, fy, 14, 105.0, 3.2, 420, C_FROG_LIGHT, 40.0);
            self.fx.emit(fx, fy, 0.0, 0.0, 0.0, 0.0, 4.0, 28.0, C_YELLOW, 0.9, 320, true);
            self.shake.trigger(6.5, 320);
            self.popups.push(reason, fx.clamp(48.0, STAGE_W - 48.0), (fy - 14.0).max(40.0), 12.0, C_GOLD, 780);
        }

        if self.s.lives == 0 {
            self.s.frog_state = STATE_GAMEOVER;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            0
        } else {
            self.s.frog_state = STATE_DYING;
            self.s.death_timer_ms = DEATH_PAUSE_MS;
            wg::EV_LOSE
        }
    }

    fn find_water_ride(&self, row: u32, x: f32) -> (Option<f32>, bool) {
        let mut ride_speed: Option<f32> = None;
        let mut croc_bite = false;
        for ent in &self.s.entities {
            if ent.active == 0 || ent.row != row {
                continue;
            }
            let half = ent.w * 0.5 + 3.0;
            if (x - ent.x).abs() <= half {
                match ent.kind {
                    ENT_TURTLE_PAIR | ENT_TURTLE_TRIPLE => {
                        let (dive_state, _) = Self::turtle_dive_state(ent);
                        if dive_state != 2 {
                            ride_speed = Some(ent.speed);
                        }
                    }
                    ENT_CROC_LOG => {
                        let (mouth_state, _) = Self::croc_log_mouth_state(ent);
                        let head_left = ent.x + ent.w * 0.5 - 26.0;
                        if mouth_state == 2 && x >= head_left {
                            croc_bite = true;
                        } else {
                            ride_speed = Some(ent.speed);
                        }
                    }
                    _ => {
                        ride_speed = Some(ent.speed);
                    }
                }
            }
        }
        (ride_speed, croc_bite)
    }

    fn check_road_or_hazard_hit(&self) -> Option<u32> {
        let fx = self.s.frog_x;
        let fy = self.s.frog_y;

        // Check highway traffic against frog position (including mid-hop crossings)
        for ent in &self.s.entities {
            if ent.active == 0 || !is_road_row(ent.row) {
                continue;
            }
            let ly = row_y(ent.row);
            if (fy - ly).abs() > 14.0 {
                continue;
            }
            let hit_half_w = ent.w * 0.5 + 6.5;
            if (fx - ent.x).abs() < hit_half_w {
                return Some(DEATH_LAND);
            }
        }

        // Median bank snake (row 6 on Level 3+)
        if self.s.snake_active != 0 && (fy - row_y(6)).abs() < 12.0 && (fx - self.s.snake_x).abs() < 16.0 {
            return Some(DEATH_LAND);
        }

        // Swimming otter (river on Level 3+)
        if self.s.otter_active != 0 && (fy - row_y(self.s.otter_row)).abs() < 12.0 && (fx - self.s.otter_x).abs() < 14.0
        {
            return Some(DEATH_WATER);
        }

        None
    }

    fn resolve_home_bay(&mut self) -> u32 {
        let fx = self.s.frog_x;
        let bay_idx = BAY_CX.iter().position(|&cx| (fx - cx).abs() <= BAY_HALF_W);
        let Some(idx) = bay_idx else {
            return self.kill_frog(DEATH_LAND, "MISSED!");
        };
        if self.s.home_filled[idx] != 0 {
            return self.kill_frog(DEATH_LAND, "OCCUPIED!");
        }
        if self.s.croc_bay == (idx as u32 + 1) && self.s.croc_lethal != 0 {
            return self.kill_frog(DEATH_LAND, "CHOMP!");
        }

        self.s.home_filled[idx] = 1;
        self.s.home_count += 1;
        self.s.crossings = self.s.crossings.saturating_add(1);

        // Authentic Flash scoring (`frame_3/DoAction.as::frogHome`)
        let t_bonus_units = ((self.s.timer_frames - 15.0) / 20.0).round().max(0.0) as u32;
        let time_pts = t_bonus_units * 10;
        let mut bonus_pts = time_pts;
        let bx = BAY_CX[idx];
        let by = row_y(0);

        if self.s.fly_bay == (idx as u32 + 1) {
            bonus_pts += 200;
            self.s.fly_bay = 0;
            self.s.fly_timer_ms = 4000.0 + self.s.rng.float() * 2000.0;
            self.popups.push("+200 FLY!", bx, by + 18.0, 11.0, C_YELLOW, 1000);
        }
        if self.s.has_girl != 0 {
            bonus_pts += 200;
            self.s.has_girl = 0;
            self.popups.push("+200 BONUS!", bx, by + 30.0, 11.0, C_GIRL_PINK, 1000);
        }

        self.fx.burst(&mut self.s.rng, bx, by, 16, 110.0, 3.6, 540, C_HEDGE_LIGHT, 30.0);
        self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 4.0, 26.0, C_GOLD, 0.85, 360, true);

        if self.s.home_count < HOME_TOTAL as u32 {
            let total = bonus_pts + 40;
            self.add_score(total);
            let msg = format!("+{}", total);
            self.popups.push(&msg, bx, by - 4.0, 12.0, C_GOLD, 900);
            self.spawn_frog();
            wg::EV_HIT
        } else {
            let total = bonus_pts + 1000;
            self.add_score(total);
            self.s.level = self.s.level.saturating_add(1);
            self.s.home_filled = [0; HOME_TOTAL];
            self.s.home_count = 0;
            self.s.fly_bay = 0;
            self.s.croc_bay = 0;
            self.s.croc_lethal = 0;
            self.s.fly_timer_ms = 3500.0;
            self.s.croc_timer_ms = 5500.0;

            for &cx in &BAY_CX {
                self.fx.burst(&mut self.s.rng, cx, by, 14, 130.0, 4.0, 680, C_GOLD, 40.0);
            }
            self.popups.push("LEVEL UP! +1000", STAGE_W * 0.5, 224.0, 15.0, C_HEDGE_LIGHT, 1300);
            self.build_level_lanes();
            self.spawn_frog();
            wg::EV_LEVEL
        }
    }

    fn finish_hop(&mut self) -> u32 {
        self.s.frog_x = self.s.hop_end_x;
        self.s.frog_y = self.s.hop_end_y;
        self.s.frog_row = self.s.hop_to_row;
        self.s.frog_state = STATE_IDLE;
        self.s.hop_t = 0.0;
        self.s.land_squash_ms = 110.0;

        if self.s.frog_row < self.s.max_row {
            self.s.max_row = self.s.frog_row;
            self.add_score(10);
        }

        // Check Lady Frog pickup on Row 4 (`logGirl_mc`)
        if self.s.frog_row == 4 && self.s.girl_on_log != 0 && self.s.has_girl == 0 {
            for ent in &self.s.entities {
                if ent.active != 0
                    && ent.row == 4
                    && ent.dive_kind != 0
                    && (self.s.frog_x - ent.x).abs() <= ent.w * 0.5 + 4.0
                {
                    self.s.girl_on_log = 0;
                    self.s.has_girl = 1;
                    self.popups.push("LADY FROG!", self.s.frog_x, self.s.frog_y - 14.0, 11.0, C_GIRL_PINK, 900);
                    break;
                }
            }
        }

        if self.s.frog_row == 0 {
            return self.resolve_home_bay();
        }

        if is_water_row(self.s.frog_row) {
            let (ride, croc_bite) = self.find_water_ride(self.s.frog_row, self.s.frog_x);
            if croc_bite || ride.is_none() || self.s.frog_x < 10.0 || self.s.frog_x > STAGE_W - 10.0 {
                return self.kill_frog(DEATH_WATER, "SPLASH!");
            }
        }

        if let Some(dk) = self.check_road_or_hazard_hit() {
            let msg = if dk == DEATH_WATER { "SPLASH!" } else { "SPLAT!" };
            return self.kill_frog(dk, msg);
        }

        0
    }

    fn step_world(&mut self, dt_ms: i32) -> u32 {
        let dt_s = dt_ms as f32 / 1000.0;
        let mut events = 0u32;

        self.s.river_scroll = (self.s.river_scroll + dt_s * 18.0) % 128.0;

        if self.s.land_squash_ms > 0.0 {
            self.s.land_squash_ms = (self.s.land_squash_ms - dt_ms as f32).max(0.0);
        }

        // Advance lane vehicles, logs, turtles
        let mut toggle_girl = false;
        for ent in &mut self.s.entities {
            if ent.active == 0 {
                continue;
            }
            ent.x += ent.speed * dt_s;
            if ent.speed < 0.0 && ent.x < LANE_MIN_X {
                ent.x += LANE_SPAN;
            } else if ent.speed > 0.0 && ent.x > LANE_MAX_X {
                ent.x -= LANE_SPAN;
                if ent.row == 4 && ent.dive_kind != 0 && self.s.has_girl == 0 {
                    toggle_girl = true;
                }
            }
            if ent.kind == ENT_TURTLE_PAIR || ent.kind == ENT_TURTLE_TRIPLE {
                if ent.dive_kind != 0 {
                    ent.dive_timer = (ent.dive_timer + dt_s) % DIVE_CYCLE_S;
                }
            } else if ent.kind == ENT_CROC_LOG {
                ent.dive_timer = (ent.dive_timer + dt_s) % CROC_CYCLE_S;
            }
        }
        if toggle_girl {
            self.s.girl_on_log = u32::from(self.s.girl_on_log == 0);
        }

        // Advance Level 3+ median snake & swimming river otter
        if self.s.snake_active != 0 {
            self.s.snake_x += self.s.snake_dx * dt_s;
            if self.s.snake_dx > 0.0 && self.s.snake_x > STAGE_W + 70.0 {
                self.s.snake_dx = -self.s.snake_dx;
            } else if self.s.snake_dx < 0.0 && self.s.snake_x < -70.0 {
                self.s.snake_dx = -self.s.snake_dx;
            }
        }
        if self.s.otter_active != 0 {
            self.s.otter_x += self.s.otter_dx * dt_s;
            let mut respawn = self.s.otter_x > STAGE_W + 40.0;
            if !respawn {
                for ent in &self.s.entities {
                    if ent.active != 0
                        && ent.row == self.s.otter_row
                        && (self.s.otter_x - ent.x).abs() <= ent.w * 0.5 + 10.0
                    {
                        respawn = true;
                        break;
                    }
                }
            }
            if respawn {
                let choices = [1u32, 3, 4];
                self.s.otter_row = choices[self.s.rng.below(3) as usize];
                self.s.otter_x = -40.0;
                self.s.otter_dx = (96.0 + self.s.rng.float() * 48.0) * self.speed_scale();
            }
        }

        // Bonus Fly timer in empty alcoves
        self.s.fly_timer_ms -= dt_ms as f32;
        if self.s.fly_timer_ms <= 0.0 {
            if self.s.fly_bay == 0 {
                let mut avail = [0u32; HOME_TOTAL];
                let mut n = 0usize;
                for i in 0..HOME_TOTAL {
                    if self.s.home_filled[i] == 0 && self.s.croc_bay != (i as u32 + 1) {
                        avail[n] = i as u32 + 1;
                        n += 1;
                    }
                }
                if n > 0 {
                    self.s.fly_bay = avail[self.s.rng.below(n as u32) as usize];
                    self.s.fly_timer_ms = 5000.0;
                } else {
                    self.s.fly_timer_ms = 3000.0;
                }
            } else {
                self.s.fly_bay = 0;
                self.s.fly_timer_ms = 4000.0 + self.s.rng.float() * 2000.0;
            }
        }

        // Home Crocodile hazard timer on Level 2+
        if self.s.level >= 2 {
            self.s.croc_timer_ms -= dt_ms as f32;
            if self.s.croc_bay == 0 {
                if self.s.croc_timer_ms <= 0.0 {
                    let mut avail = [0u32; HOME_TOTAL];
                    let mut n = 0usize;
                    for i in 0..HOME_TOTAL {
                        if self.s.home_filled[i] == 0 && self.s.fly_bay != (i as u32 + 1) {
                            avail[n] = i as u32 + 1;
                            n += 1;
                        }
                    }
                    if n > 0 {
                        self.s.croc_bay = avail[self.s.rng.below(n as u32) as usize];
                        self.s.croc_lethal = 0;
                        self.s.croc_timer_ms = 4200.0;
                    } else {
                        self.s.croc_timer_ms = 3500.0;
                    }
                }
            } else {
                if self.s.croc_timer_ms <= 3450.0 {
                    self.s.croc_lethal = 1;
                }
                if self.s.croc_timer_ms <= 0.0 {
                    self.s.croc_bay = 0;
                    self.s.croc_lethal = 0;
                    self.s.croc_timer_ms = 4000.0 + self.s.rng.float() * 2000.0;
                }
            }
        }

        // Handle Frog state
        match self.s.frog_state {
            STATE_DYING => {
                self.s.death_timer_ms -= dt_ms as f32;
                if self.s.death_timer_ms <= 0.0 {
                    self.spawn_frog();
                }
            }
            STATE_HOPPING => {
                // Countdown level timer
                self.s.timer_frames -= dt_s * FLASH_FPS;
                if self.s.timer_frames <= TIMER_MIN_FRAMES {
                    return events | self.kill_frog(DEATH_LAND, "TIME OVER!");
                }

                // Carry sideways river hops with current row platform so jumping sideways stays aligned
                if self.s.hop_from_row == self.s.hop_to_row && is_water_row(self.s.hop_to_row) {
                    let mid_x = tween::lerp(self.s.hop_start_x, self.s.hop_end_x, self.s.hop_t);
                    if let (Some(spd), _) = self.find_water_ride(self.s.hop_to_row, mid_x) {
                        self.s.hop_start_x += spd * dt_s;
                        self.s.hop_end_x += spd * dt_s;
                    }
                }

                self.s.hop_t = (self.s.hop_t + dt_ms as f32 / HOP_MS).min(1.0);
                let u = tween::out_quad(self.s.hop_t);
                self.s.frog_x = tween::lerp(self.s.hop_start_x, self.s.hop_end_x, u);
                self.s.frog_y = tween::lerp(self.s.hop_start_y, self.s.hop_end_y, u);

                if let Some(dk) = self.check_road_or_hazard_hit() {
                    let msg = if dk == DEATH_WATER { "SPLASH!" } else { "SPLAT!" };
                    return events | self.kill_frog(dk, msg);
                }

                if self.s.hop_t >= 1.0 {
                    events |= self.finish_hop();
                }
            }
            STATE_IDLE => {
                self.s.timer_frames -= dt_s * FLASH_FPS;
                if self.s.timer_frames <= TIMER_MIN_FRAMES {
                    return events | self.kill_frog(DEATH_LAND, "TIME OVER!");
                }

                if is_water_row(self.s.frog_row) {
                    let (ride, croc_bite) = self.find_water_ride(self.s.frog_row, self.s.frog_x);
                    if croc_bite {
                        return events | self.kill_frog(DEATH_WATER, "CHOMP!");
                    }
                    if let Some(spd) = ride {
                        self.s.frog_x += spd * dt_s;
                        if self.s.frog_x < 10.0 || self.s.frog_x > STAGE_W - 10.0 {
                            return events | self.kill_frog(DEATH_WATER, "SWEPT AWAY!");
                        }
                    } else {
                        return events | self.kill_frog(DEATH_WATER, "SPLASH!");
                    }
                }

                if let Some(dk) = self.check_road_or_hazard_hit() {
                    let msg = if dk == DEATH_WATER { "SPLASH!" } else { "SPLAT!" };
                    return events | self.kill_frog(dk, msg);
                }
            }
            _ => {}
        }

        events
    }

    fn queue_or_hop(&mut self, dir: u32) -> u32 {
        if self.s.frog_state == STATE_IDLE {
            if self.start_hop(dir) {
                return wg::EV_BLIP;
            }
        } else if self.s.frog_state == STATE_HOPPING {
            self.s.queued_dir = dir + 1;
        }
        0
    }

    fn draw_lily_pad(&self, s: &mut Screen, cx: f32, cy: f32, r: f32) {
        s.disc(cx, cy + 1.5, r, C_WATER_DEEP, 0.45);
        s.sector(cx, cy, r, 0.28, TAU - 0.28, C_HEDGE_MID, 1.0);
        s.sector(cx, cy, r * 0.78, 0.35, TAU - 0.35, C_HEDGE_LIGHT, 0.65);
        for k in 0..4 {
            let ang = -2.2 + k as f32 * 1.45;
            s.line(cx, cy, cx + ang.cos() * (r * 0.72), cy + ang.sin() * (r * 0.72), 0.55, C_HEDGE_HIGH, 0.45);
        }
    }

    fn draw_mini_frog(&self, s: &mut Screen, cx: f32, cy: f32, body_col: u32, hi_col: u32, scale: f32) {
        let xf = Transform::trs(cx, cy, 0.0, scale, scale);
        // Back legs
        s.ellipse(cx - 5.2 * scale, cy + 3.0 * scale, 2.5 * scale, 3.6 * scale, C_FROG_DARK, 1.0);
        s.ellipse(cx + 5.2 * scale, cy + 3.0 * scale, 2.5 * scale, 3.6 * scale, C_FROG_DARK, 1.0);
        // Front arms
        s.line(cx - 4.0 * scale, cy - 2.0 * scale, cx - 6.8 * scale, cy - 5.0 * scale, 1.2 * scale, body_col, 1.0);
        s.line(cx + 4.0 * scale, cy - 2.0 * scale, cx + 6.8 * scale, cy - 5.0 * scale, 1.2 * scale, body_col, 1.0);
        // Torso
        let body = [(0.0, -7.0), (5.2, -3.5), (4.6, 5.2), (0.0, 6.8), (-4.6, 5.2), (-5.2, -3.5)];
        s.fill_poly_xf(&body, &xf, body_col, 1.0);
        s.ellipse(cx, cy, 2.6 * scale, 3.8 * scale, hi_col, 0.85);
        // Eyes
        s.disc(cx - 3.2 * scale, cy - 5.0 * scale, 2.0 * scale, C_WHITE, 1.0);
        s.disc(cx + 3.2 * scale, cy - 5.0 * scale, 2.0 * scale, C_WHITE, 1.0);
        s.disc(cx - 3.2 * scale, cy - 5.3 * scale, 1.0 * scale, C_BG_OUTER, 1.0);
        s.disc(cx + 3.2 * scale, cy - 5.3 * scale, 1.0 * scale, C_BG_OUTER, 1.0);
    }

    fn draw_home_bays(&self, s: &mut Screen) {
        let by = row_y(0);
        let t = self.s.elapsed_ms as f32 * 0.006;

        for (i, &bx) in BAY_CX.iter().enumerate() {
            self.draw_lily_pad(s, bx, by, 13.5);

            if self.s.home_filled[i] != 0 {
                self.draw_mini_frog(s, bx, by, C_GOLD, C_HEDGE_HIGH, 1.02);
            } else if self.s.fly_bay == (i as u32 + 1) {
                let bob = (t * 2.2 + i as f32).sin() * 2.0;
                let wing_s = 0.6 + 0.4 * (t * 14.0).sin().abs();
                s.ring(bx, by + bob, 9.5 + (t * 3.0).sin() * 1.5, 0.8, C_YELLOW, 0.4);
                s.ellipse(bx - 4.2, by + bob - 1.5, 4.2 * wing_s, 2.6, C_WHITE, 0.88);
                s.ellipse(bx + 4.2, by + bob - 1.5, 4.2 * wing_s, 2.6, C_WHITE, 0.88);
                s.disc(bx, by + bob, 3.6, C_BG_OUTER, 1.0);
                s.disc(bx, by + bob + 0.8, 2.4, C_YELLOW, 0.95);
                s.disc(bx - 1.3, by + bob - 2.0, 1.1, C_ORANGE, 1.0);
                s.disc(bx + 1.3, by + bob - 2.0, 1.1, C_ORANGE, 1.0);
            } else if self.s.croc_bay == (i as u32 + 1) {
                // Alligator peeking out of bay (`crocNum`)
                if self.s.croc_lethal == 0 {
                    // Warning eyes peeking out of lagoon
                    s.ring(bx, by + 2.0, 11.0, 1.0, C_FOAM, 0.55);
                    s.ellipse(bx, by + 3.0, 9.0, 5.5, C_CROC_DARK, 0.95);
                    s.disc(bx - 4.0, by - 1.0, 2.2, C_YELLOW, 1.0);
                    s.disc(bx + 4.0, by - 1.0, 2.2, C_YELLOW, 1.0);
                    s.disc(bx - 4.0, by - 1.0, 1.0, C_BG_OUTER, 1.0);
                    s.disc(bx + 4.0, by - 1.0, 1.0, C_BG_OUTER, 1.0);
                } else {
                    // Snapping open jaws
                    s.ellipse(bx, by + 1.0, 13.5, 11.0, C_CROC_DARK, 1.0);
                    s.ellipse(bx, by + 2.0, 9.5, 6.5, C_CRIMSON, 1.0);
                    // Teeth
                    for k in -2..=2 {
                        let tx = bx + k as f32 * 3.6;
                        s.tri((tx - 1.4, by - 3.5), (tx + 1.4, by - 3.5), (tx, by - 0.2), C_WHITE, 0.95);
                        s.tri((tx - 1.2, by + 6.5), (tx + 1.2, by + 6.5), (tx, by + 3.4), C_WHITE, 0.95);
                    }
                    s.disc(bx - 5.0, by - 6.5, 2.4, C_YELLOW, 1.0);
                    s.disc(bx + 5.0, by - 6.5, 2.4, C_YELLOW, 1.0);
                    s.disc(bx - 5.0, by - 6.5, 1.1, C_BG_OUTER, 1.0);
                    s.disc(bx + 5.0, by - 6.5, 1.1, C_BG_OUTER, 1.0);
                }
            }
        }
    }

    fn draw_water_currents(&self, s: &mut Screen) {
        let (vx0, _, vx1, _) = s.visible();
        let scroll = self.s.river_scroll;
        for row in 1..=5 {
            let cy = row_y(row);
            let dir = if row % 2 == 1 { 1.0 } else { -1.0 };
            let phase = (scroll * dir * (0.7 + row as f32 * 0.12)).rem_euclid(128.0);
            let mut x = ((vx0 - 128.0) / 128.0).floor() * 128.0 + phase;
            while x <= vx1 + 64.0 {
                s.line(x, cy - 8.0, x + 28.0, cy - 8.0, 0.6, C_WATER_RIPPLE, 0.35);
                s.line(x + 48.0, cy + 7.0, x + 82.0, cy + 7.0, 0.6, C_WATER_RIPPLE, 0.28);
                x += 128.0;
            }
        }
    }

    fn draw_log(&self, s: &mut Screen, ent: &LaneEntity) {
        let cy = row_y(ent.row);
        let h = 22.0;
        let x0 = ent.x - ent.w * 0.5;
        let y0 = cy - h * 0.5;

        // Water shadow & wake
        s.shadow(x0 + 2.0, y0 + 4.0, ent.w, h, 8.0, 3.0, C_WATER_DEEP, 0.45);
        s.line(x0 - 8.0, cy - 4.0, x0 + 2.0, cy - 4.0, 0.8, C_FOAM, 0.32);
        s.line(x0 - 5.0, cy + 5.0, x0 + 4.0, cy + 5.0, 0.8, C_FOAM, 0.26);

        // Main bark cylinder
        s.rect_grad(x0, y0, ent.w, h, 9.0, C_LOG_LIGHT, C_LOG_DARK, 1.0);
        s.rect_outline(x0, y0, ent.w, h, 9.0, 0.85, C_LOG_DARK, 0.85);
        // Sunlit top grain
        s.rect(x0 + 10.0, y0 + 3.0, (ent.w - 20.0).max(4.0), 3.5, 1.5, C_LOG_END, 0.35);
        // Bark streaks
        let mut gx = x0 + 16.0;
        let mut idx = 0;
        while gx < x0 + ent.w - 18.0 {
            let gy = if idx % 2 == 0 { cy - 1.5 } else { cy + 3.5 };
            let gl = 14.0f32.min(x0 + ent.w - 12.0 - gx);
            if gl > 4.0 {
                s.line(gx, gy, gx + gl, gy, 0.85, C_LOG_DARK, 0.55);
            }
            gx += 22.0;
            idx += 1;
        }
        // Cut wood cross-section endcap
        s.ellipse(x0 + 7.5, cy, 5.0, h * 0.42, C_LOG_END, 0.95);
        s.ellipse(x0 + 7.5, cy, 2.5, h * 0.22, C_LOG_MID, 0.85);
        s.ellipse(x0 + ent.w - 7.5, cy, 5.0, h * 0.42, C_LOG_END, 0.92);
        s.ellipse(x0 + ent.w - 7.5, cy, 2.2, h * 0.2, C_LOG_DARK, 0.8);
    }

    fn draw_croc_log(&self, s: &mut Screen, ent: &LaneEntity) {
        let cy = row_y(ent.row);
        let h = 21.0;
        let x0 = ent.x - ent.w * 0.5;
        let (mouth_state, open_amt) = Self::croc_log_mouth_state(ent);

        s.shadow(x0 + 2.0, cy - h * 0.5 + 3.0, ent.w, h, 8.0, 3.0, C_WATER_DEEP, 0.45);

        // Tapered tail + ridged body (safe riding zone)
        let body_w = ent.w - 26.0;
        s.rect_grad(x0, cy - h * 0.5, body_w + 10.0, h, 8.0, C_CROC_LIGHT, C_CROC_DARK, 1.0);
        // Dorsal scutes
        let mut sx = x0 + 14.0;
        while sx < x0 + body_w - 4.0 {
            s.ellipse(sx, cy - 3.5, 4.0, 2.2, C_HEDGE_MID, 0.8);
            s.ellipse(sx, cy + 3.5, 4.0, 2.2, C_HEDGE_MID, 0.8);
            sx += 13.0;
        }
        // Tail spikes
        s.tri((x0 - 8.0, cy), (x0 + 6.0, cy - 5.0), (x0 + 6.0, cy + 5.0), C_CROC_DARK, 1.0);

        // Snout / jaws on the right end
        let hx = x0 + body_w + 2.0;
        let jaw_gap = open_amt * 7.5;
        if mouth_state >= 1 {
            s.rect(hx, cy - 5.5, 22.0, 11.0, 3.0, C_CRIMSON, 0.95);
        }
        // Upper & lower snout
        s.rect_grad(hx - 2.0, cy - 8.0 - jaw_gap * 0.5, 25.0, 7.5, 3.0, C_CROC_LIGHT, C_CROC_DARK, 1.0);
        s.rect_grad(hx - 2.0, cy + 0.5 + jaw_gap * 0.5, 25.0, 7.5, 3.0, C_CROC_DARK, C_CROC_LIGHT, 1.0);
        if mouth_state == 2 {
            for t in 0..3 {
                let tx = hx + 6.0 + t as f32 * 5.5;
                s.tri((tx - 1.5, cy - 3.0), (tx + 1.5, cy - 3.0), (tx, cy + 1.0), C_WHITE, 0.95);
                s.tri((tx - 1.5, cy + 3.0), (tx + 1.5, cy + 3.0), (tx, cy - 1.0), C_WHITE, 0.95);
            }
        }
        // Eyes on brow
        s.disc(hx + 4.0, cy - 6.0, 2.2, C_YELLOW, 1.0);
        s.disc(hx + 4.0, cy + 6.0, 2.2, C_YELLOW, 1.0);
        s.disc(hx + 4.3, cy - 6.0, 1.0, C_BG_OUTER, 1.0);
        s.disc(hx + 4.3, cy + 6.0, 1.0, C_BG_OUTER, 1.0);
    }

    fn draw_turtle_cluster(&self, s: &mut Screen, ent: &LaneEntity) {
        let count = if ent.kind == ENT_TURTLE_TRIPLE { 3 } else { 2 };
        let cy = row_y(ent.row);
        let spacing = 28.0;
        let start_x = ent.x - (count - 1) as f32 * spacing * 0.5;
        let (dive_state, sink_t) = Self::turtle_dive_state(ent);
        let swim_phase = self.s.elapsed_ms as f32 * 0.011 + ent.x * 0.05;

        let alpha = match dive_state {
            0 => 1.0,
            1 => 1.0 - sink_t * 0.38,
            2 => 0.22,
            _ => 0.55 + (1.0 - sink_t) * 0.45,
        };
        let scale = match dive_state {
            0 => 1.0,
            1 => 1.0 - sink_t * 0.16,
            2 => 0.78,
            _ => 0.85 + (1.0 - sink_t) * 0.15,
        };

        for idx in 0..count {
            let tx = start_x + idx as f32 * spacing;
            if dive_state == 1 {
                let r1 = 10.0 + ((sink_t * 2.5 + idx as f32 * 0.3) % 1.0) * 8.0;
                s.ring(tx, cy, r1, 1.0, C_FOAM, 0.65);
            } else if dive_state == 2 {
                let r1 = 6.0 + ((swim_phase * 0.3 + idx as f32 * 0.4) % 1.0) * 7.0;
                s.ring(tx, cy, r1, 0.8, C_SPLASH, 0.42);
            }

            let flap = (swim_phase + idx as f32 * 0.7).sin() * 2.5 * scale;
            let shell_col = if dive_state >= 1 {
                mix(C_SPLASH, C_TURTLE_SHELL, if dive_state == 2 { 0.68 } else { sink_t * 0.35 })
            } else {
                C_TURTLE_SHELL
            };
            let skin_col = if dive_state == 2 { mix(C_SPLASH, C_TURTLE_SKIN, 0.65) } else { C_TURTLE_SKIN };

            // Swimming flippers (facing left)
            s.ellipse(tx - 5.0 * scale, cy - 9.0 * scale + flap, 3.8 * scale, 2.2 * scale, skin_col, alpha);
            s.ellipse(tx - 5.0 * scale, cy + 9.0 * scale - flap, 3.8 * scale, 2.2 * scale, skin_col, alpha);
            s.ellipse(tx + 6.5 * scale, cy - 7.5 * scale - flap * 0.6, 3.2 * scale, 2.0 * scale, skin_col, alpha);
            s.ellipse(tx + 6.5 * scale, cy + 7.5 * scale + flap * 0.6, 3.2 * scale, 2.0 * scale, skin_col, alpha);
            // Head & tail (facing left)
            s.ellipse(tx - 11.2 * scale, cy, 4.0 * scale, 3.0 * scale, skin_col, alpha);
            s.tri(
                (tx + 9.0 * scale, cy - 2.0 * scale),
                (tx + 9.0 * scale, cy + 2.0 * scale),
                (tx + 14.0 * scale, cy),
                skin_col,
                alpha,
            );
            // Domed shell
            s.ellipse(tx, cy, 9.8 * scale, 8.2 * scale, C_TURTLE_RIM, alpha);
            s.ellipse(tx, cy - 0.6 * scale, 7.6 * scale, 6.2 * scale, shell_col, alpha);
            s.ellipse(tx - 1.5 * scale, cy - 1.8 * scale, 3.4 * scale, 2.6 * scale, C_GOLD, alpha * 0.35);
            if dive_state != 2 {
                s.disc(tx - 12.2 * scale, cy - 1.2 * scale, 0.9 * scale, C_BG_OUTER, alpha);
                s.disc(tx - 12.2 * scale, cy + 1.2 * scale, 0.9 * scale, C_BG_OUTER, alpha);
            }
        }
    }

    fn draw_vehicle(&self, s: &mut Screen, ent: &LaneEntity) {
        let cy = row_y(ent.row);
        let x0 = ent.x - ent.w * 0.5;
        let facing_right = ent.speed >= 0.0;

        // Ground shadow
        s.shadow(x0 + 1.5, cy - 9.0, ent.w, 20.0, 4.0, 2.5, C_BG_OUTER, 0.55);

        match ent.kind {
            ENT_LORRY => {
                // Left-moving semi truck: cab on left, cargo trailer on right
                // Tires
                for tx in [x0 + 8.0, x0 + 25.0, x0 + ent.w - 12.0] {
                    s.rect(tx - 4.0, cy - 12.0, 8.0, 24.0, 2.0, C_TIRE, 1.0);
                }
                // Cargo trailer
                let tx0 = x0 + 20.0;
                let tw = ent.w - 20.0;
                s.rect_grad(tx0, cy - 10.5, tw, 21.0, 2.5, C_WHITE, C_LORRY_BOX, 1.0);
                s.rect_outline(tx0, cy - 10.5, tw, 21.0, 2.5, 0.8, C_ROAD_LINE, 0.85);
                s.rect(tx0 + 2.0, cy - 2.0, tw - 4.0, 4.0, 1.0, C_LORRY_CAB, 0.9);
                // Cab
                s.rect_grad(x0, cy - 9.5, 19.0, 19.0, 3.5, C_ORANGE, C_LORRY_CAB, 1.0);
                s.rect(x0 + 2.5, cy - 7.0, 6.5, 14.0, 2.0, C_GLASS, 0.92);
                // Headlights on front left
                s.disc(x0 + 1.0, cy - 5.5, 2.0, C_YELLOW, 1.0);
                s.disc(x0 + 1.0, cy + 5.5, 2.0, C_YELLOW, 1.0);
                s.tri((x0, cy - 5.5), (x0 - 15.0, cy - 10.0), (x0 - 15.0, cy - 1.0), C_YELLOW, 0.16);
                s.tri((x0, cy + 5.5), (x0 - 15.0, cy + 1.0), (x0 - 15.0, cy + 10.0), C_YELLOW, 0.16);
            }
            ENT_RACER_GREY => {
                // Sleek right-moving Formula racecar
                for tx in [x0 + 7.0, x0 + ent.w - 9.0] {
                    s.rect(tx - 4.0, cy - 11.5, 8.0, 23.0, 2.0, C_TIRE, 1.0);
                }
                // Rear wing
                s.rect(x0, cy - 9.5, 5.5, 19.0, 1.5, C_LORRY_CAB, 1.0);
                // Tapered chassis
                let nose = [
                    (x0 + 4.0, cy - 8.0),
                    (x0 + ent.w - 9.0, cy - 6.0),
                    (x0 + ent.w, cy),
                    (x0 + ent.w - 9.0, cy + 6.0),
                    (x0 + 4.0, cy + 8.0),
                ];
                s.fill_poly(&nose, C_RACER_SILVER, 1.0);
                s.rect(x0 + 8.0, cy - 2.0, ent.w - 15.0, 4.0, 1.0, C_LORRY_CAB, 0.92);
                s.ellipse(x0 + ent.w * 0.45, cy, 6.0, 3.6, C_GLASS, 0.95);
                s.disc(x0 + ent.w - 1.5, cy - 3.5, 1.7, C_YELLOW, 1.0);
                s.disc(x0 + ent.w - 1.5, cy + 3.5, 1.7, C_YELLOW, 1.0);
            }
            ENT_SEDAN => {
                // Rounded bubble sedan
                for tx in [x0 + 7.5, x0 + ent.w - 7.5] {
                    s.rect(tx - 3.5, cy - 11.0, 7.0, 22.0, 2.0, C_TIRE, 1.0);
                }
                s.rect_grad(x0, cy - 9.0, ent.w, 18.0, 6.0, C_FOAM, C_SEDAN_BLUE, 1.0);
                s.rect_outline(x0, cy - 9.0, ent.w, 18.0, 6.0, 0.75, C_WATER_TOP, 0.7);
                let front_x = if facing_right { x0 + ent.w - 13.0 } else { x0 + 6.0 };
                s.rect(front_x, cy - 6.5, 7.5, 13.0, 2.5, C_GLASS, 0.92);
                s.rect(x0 + 14.0, cy - 5.5, 10.0, 11.0, 3.0, C_WHITE, 0.42);
                let hl_x = if facing_right { x0 + ent.w - 1.2 } else { x0 + 1.2 };
                s.disc(hl_x, cy - 5.0, 1.8, C_YELLOW, 1.0);
                s.disc(hl_x, cy + 5.0, 1.8, C_YELLOW, 1.0);
            }
            ENT_BULLDOZER => {
                // Heavy construction bulldozer moving right
                s.rect(x0 + 3.0, cy - 11.5, ent.w - 11.0, 23.0, 2.5, C_TIRE, 1.0);
                s.rect_grad(x0 + 4.0, cy - 9.0, ent.w - 13.0, 18.0, 3.0, C_RACER_GOLD, C_DOZER_ORANGE, 1.0);
                s.rect(x0 + 8.0, cy - 6.0, 11.0, 12.0, 2.0, C_GLASS, 0.9);
                // Front steel blade
                s.rect_grad(x0 + ent.w - 7.5, cy - 11.0, 6.5, 22.0, 2.0, C_WHITE, C_ROAD_DASH, 1.0);
                s.line(x0 + ent.w - 9.0, cy - 6.0, x0 + ent.w - 6.0, cy - 6.0, 1.3, C_TIRE, 1.0);
                s.line(x0 + ent.w - 9.0, cy + 6.0, x0 + ent.w - 6.0, cy + 6.0, 1.3, C_TIRE, 1.0);
                s.disc(x0 + 13.5, cy, 2.0, C_ORANGE, 0.95);
            }
            _ => {
                // Yellow sports coupe (`racerYel`, moving left)
                for tx in [x0 + 7.5, x0 + ent.w - 7.5] {
                    s.rect(tx - 3.5, cy - 11.0, 7.0, 22.0, 2.0, C_TIRE, 1.0);
                }
                s.rect_grad(x0, cy - 8.5, ent.w, 17.0, 5.5, C_YELLOW, C_DOZER_ORANGE, 1.0);
                s.rect(x0 + 5.0, cy - 1.8, ent.w - 10.0, 3.6, 1.0, C_WHITE, 0.65);
                s.rect(x0 + 6.0, cy - 6.0, 8.0, 12.0, 2.0, C_GLASS, 0.92);
                s.rect(x0 + ent.w - 4.0, cy - 7.5, 3.0, 15.0, 1.0, C_TIRE, 0.9);
                s.disc(x0 + 1.2, cy - 4.8, 1.8, C_WHITE, 1.0);
                s.disc(x0 + 1.2, cy + 4.8, 1.8, C_WHITE, 1.0);
            }
        }
    }

    fn draw_snake_and_otter(&self, s: &mut Screen) {
        if self.s.snake_active != 0 {
            let sy = row_y(6);
            let dir = if self.s.snake_dx >= 0.0 { 1.0 } else { -1.0 };
            let phase = self.s.elapsed_ms as f32 * 0.015;
            let mut pts = [(0.0f32, 0.0f32); 6];
            for (k, pt) in pts.iter_mut().enumerate() {
                let back = k as f32 * 5.0 * dir;
                let wiggle = (phase + k as f32 * 0.9).sin() * 3.5;
                *pt = (self.s.snake_x - back, sy + wiggle);
            }
            s.polyline(&pts, false, 2.8, C_FROG_DARK, 1.0);
            s.polyline(&pts, false, 1.6, C_SNAKE_BODY, 0.9);
            s.disc(self.s.snake_x, sy + phase.sin() * 3.5, 3.6, C_SNAKE_BODY, 1.0);
            s.line(
                self.s.snake_x,
                sy + phase.sin() * 3.5,
                self.s.snake_x + dir * 7.0,
                sy + phase.sin() * 3.5,
                0.7,
                C_RED,
                1.0,
            );
        }

        if self.s.otter_active != 0 {
            let oy = row_y(self.s.otter_row);
            let ox = self.s.otter_x;
            s.ring(ox - 6.0, oy, 7.0, 0.8, C_FOAM, 0.45);
            s.ellipse(ox - 5.0, oy, 8.5, 4.5, C_OTTER_FUR, 1.0);
            s.disc(ox + 5.0, oy, 4.6, C_OTTER_FUR, 1.0);
            s.disc(ox + 6.5, oy - 1.5, 1.0, C_BG_OUTER, 1.0);
            s.disc(ox + 6.5, oy + 1.5, 1.0, C_BG_OUTER, 1.0);
        }
    }

    fn draw_frog(&self, s: &mut Screen) {
        if self.s.frog_state == STATE_GAMEOVER {
            return;
        }
        if self.s.frog_state == STATE_DYING {
            let t = 1.0 - (self.s.death_timer_ms / DEATH_PAUSE_MS).clamp(0.0, 1.0);
            if self.s.death_kind == DEATH_WATER {
                let r = 6.0 + t * 18.0;
                s.ring(self.s.frog_x, self.s.frog_y, r, 1.8, C_FOAM, 1.0 - t);
                s.ring(self.s.frog_x, self.s.frog_y, r * 0.55, 1.4, C_SPLASH, 1.0 - t * 0.8);
            } else {
                let a = (1.0 - t * 0.7).max(0.2);
                s.ellipse(self.s.frog_x, self.s.frog_y, 12.0, 10.0, C_ORANGE, a * 0.85);
                s.line(
                    self.s.frog_x - 7.0,
                    self.s.frog_y - 7.0,
                    self.s.frog_x + 7.0,
                    self.s.frog_y + 7.0,
                    1.8,
                    C_WHITE,
                    a,
                );
                s.line(
                    self.s.frog_x + 7.0,
                    self.s.frog_y - 7.0,
                    self.s.frog_x - 7.0,
                    self.s.frog_y + 7.0,
                    1.8,
                    C_WHITE,
                    a,
                );
            }
            return;
        }

        let (jump_z, scale_wide, scale_long, leg_ext) = if self.s.frog_state == STATE_HOPPING {
            let arc = (self.s.hop_t * PI).sin();
            (arc * 9.5, 1.0 - 0.22 * arc, 1.0 + 0.34 * arc, arc)
        } else if self.s.land_squash_ms > 0.0 {
            let sq = (self.s.land_squash_ms / 110.0).clamp(0.0, 1.0);
            (0.0, 1.0 + 0.24 * sq, 1.0 - 0.18 * sq, 0.0)
        } else {
            (0.0, 1.0, 1.0, 0.0)
        };

        // Ground shadow beneath frog
        let sh_scale = (1.0 - jump_z * 0.032).clamp(0.6, 1.0);
        s.ellipse(self.s.frog_x, self.s.frog_y + 3.0, 10.5 * sh_scale, 8.5 * sh_scale, C_BG_OUTER, 0.42);

        let ang = dir_angle(self.s.frog_dir);
        let xf = Transform::trs(self.s.frog_x, self.s.frog_y - jump_z, ang, scale_wide, scale_long);

        // Articulated hind legs (extend backward during hop!)
        let foot_y = 9.0 + leg_ext * 6.5;
        let knee_x = 9.5 - leg_ext * 2.2;
        let knee_y = 3.2 + leg_ext * 2.2;
        let l_leg = [(-3.5, 3.0), (-knee_x, knee_y), (-8.5, foot_y), (-5.0, foot_y + 1.0), (-3.0, 5.2)];
        let r_leg = [(3.5, 3.0), (knee_x, knee_y), (8.5, foot_y), (5.0, foot_y + 1.0), (3.0, 5.2)];
        s.fill_poly_xf(&l_leg, &xf, C_FROG_DARK, 1.0);
        s.fill_poly_xf(&r_leg, &xf, C_FROG_DARK, 1.0);

        // Front arms & webbed toes
        let arm_fwd = -6.5 - leg_ext * 3.0;
        let (la0, la1) = (xf.apply(-5.0, -2.5), xf.apply(-9.5, arm_fwd));
        let (ra0, ra1) = (xf.apply(5.0, -2.5), xf.apply(9.5, arm_fwd));
        s.line(la0.0, la0.1, la1.0, la1.1, 1.9, C_FROG_BODY, 1.0);
        s.line(ra0.0, ra0.1, ra1.0, ra1.1, 1.9, C_FROG_BODY, 1.0);
        s.disc(la1.0, la1.1, 2.0, C_FROG_LIGHT, 1.0);
        s.disc(ra1.0, ra1.1, 2.0, C_FROG_LIGHT, 1.0);

        // Rounded torso
        let body =
            [(0.0, -10.0), (6.8, -6.5), (8.2, 0.5), (5.8, 7.5), (0.0, 9.2), (-5.8, 7.5), (-8.2, 0.5), (-6.8, -6.5)];
        s.fill_poly_xf(&body, &xf, C_FROG_BODY, 1.0);
        s.polyline_xf(&body, true, &xf, 0.65, C_FROG_DARK, 0.9);

        // Dorsal highlight & spots
        let spine = [(0.0, -7.2), (4.0, -2.5), (3.2, 4.5), (0.0, 6.2), (-3.2, 4.5), (-4.0, -2.5)];
        s.fill_poly_xf(&spine, &xf, C_FROG_LIGHT, 0.72);
        let chin = [(0.0, -9.8), (3.5, -7.8), (-3.5, -7.8)];
        s.fill_poly_xf(&chin, &xf, C_FROG_BELLY, 0.85);

        // Expressive golden-white eyes
        let le = xf.apply(-4.5, -6.2);
        let re = xf.apply(4.5, -6.2);
        s.disc(le.0, le.1, 3.0, C_WHITE, 1.0);
        s.disc(re.0, re.1, 3.0, C_WHITE, 1.0);
        let lp = xf.apply(-4.5, -6.8);
        let rp = xf.apply(4.5, -6.8);
        s.disc(lp.0, lp.1, 1.4, C_BG_OUTER, 1.0);
        s.disc(rp.0, rp.1, 1.4, C_BG_OUTER, 1.0);

        // Piggybacking Lady Frog if collected
        if self.s.has_girl != 0 {
            let gf = xf.apply(0.0, 1.5);
            s.disc(gf.0, gf.1, 4.2, C_GIRL_PINK, 1.0);
            s.disc(gf.0, gf.1 - 0.5, 2.4, C_GIRL_LIGHT, 0.85);
            let ge1 = xf.apply(-2.0, -0.5);
            let ge2 = xf.apply(2.0, -0.5);
            s.disc(ge1.0, ge1.1, 1.2, C_WHITE, 1.0);
            s.disc(ge2.0, ge2.1, 1.2, C_WHITE, 1.0);
        }
    }

    fn draw_side_portals(&self, s: &mut Screen) {
        let (vx0, _, vx1, _) = s.visible();
        if vx0 < -1.0 {
            let w = -vx0 + 2.0;
            s.rect(vx0, TOP_BAR_H, w, BOARD_BOTTOM - TOP_BAR_H, 0.0, C_BG_OUTER, 0.58);
            s.rect(vx0, row_y(6) - 16.0, w, 32.0, 0.0, C_BANK_DARK, 0.45);
            s.rect(vx0, row_y(12) - 16.0, w, 32.0, 0.0, C_BANK_DARK, 0.45);
            s.line(0.0, TOP_BAR_H, 0.0, BOARD_BOTTOM, 1.4, C_HUD_LINE, 0.9);
        }
        if vx1 > STAGE_W + 1.0 {
            let w = vx1 - STAGE_W + 2.0;
            s.rect(STAGE_W, TOP_BAR_H, w, BOARD_BOTTOM - TOP_BAR_H, 0.0, C_BG_OUTER, 0.58);
            s.rect(STAGE_W, row_y(6) - 16.0, w, 32.0, 0.0, C_BANK_DARK, 0.45);
            s.rect(STAGE_W, row_y(12) - 16.0, w, 32.0, 0.0, C_BANK_DARK, 0.45);
            s.line(STAGE_W, TOP_BAR_H, STAGE_W, BOARD_BOTTOM, 1.4, C_HUD_LINE, 0.9);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar
        s.rect(vx0, 0.0, vx1 - vx0, TOP_BAR_H, 0.0, C_HUD_BG, 0.95);
        s.line(vx0, TOP_BAR_H - 0.5, vx1, TOP_BAR_H - 0.5, 0.9, C_HUD_LINE, 0.9);

        let score_str = format!("SCORE {}", self.s.score);
        let level_str = format!("LV {}", self.s.level);
        let bay_str = format!("BAYS {}/{}", self.s.home_count, HOME_TOTAL);
        let mode_label = if self.is_rush() { "RUSH" } else { "NORMAL" };
        let mode_col = if self.is_rush() { C_ORANGE } else { C_HEDGE_LIGHT };

        s.text(&score_str, 10.0, 13.0, 11.0, C_WHITE, 1.0);
        s.text(&level_str, 128.0, 13.0, 11.0, C_GOLD, 1.0);
        s.text(&bay_str, 184.0, 13.0, 11.0, C_HEDGE_HIGH, 1.0);

        s.rect(282.0, 5.0, 62.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(282.0, 5.0, 62.0, 16.0, 4.0, 0.75, mode_col, 0.85);
        s.text_c(mode_label, 313.0, 13.0, 9.0, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom HUD bar (`442..484`)
        s.rect(vx0, BOARD_BOTTOM, vx1 - vx0, STAGE_H - BOARD_BOTTOM, 0.0, C_HUD_BG, 0.96);
        s.line(vx0, BOARD_BOTTOM + 0.5, vx1, BOARD_BOTTOM + 0.5, 0.9, C_HUD_LINE, 0.9);

        s.text("LIVES", 10.0, 456.0, 9.5, C_HUD_TEXT, 0.9);
        let shown_lives = self.s.lives.min(5);
        for i in 0..shown_lives {
            self.draw_mini_frog(s, 54.0 + i as f32 * 18.0, 456.0, C_FROG_BODY, C_FROG_LIGHT, 0.8);
        }
        let best_str = format!("BEST {}", self.best());
        let cross_str = format!("CROSSINGS {}", self.s.crossings);
        s.text(&best_str, 10.0, 474.0, 9.5, C_GOLD, 0.95);
        s.text(&cross_str, 120.0, 474.0, 9.5, C_HUD_TEXT, 0.9);

        // Classic depleting Timer Bar
        let timer_frac =
            ((self.s.timer_frames - TIMER_MIN_FRAMES) / (self.max_timer_frames() - TIMER_MIN_FRAMES)).clamp(0.0, 1.0);
        let warn = self.s.timer_frames <= TIMER_WARN_FRAMES;
        let bar_col = if warn {
            C_RED
        } else if timer_frac < 0.45 {
            C_YELLOW
        } else {
            C_HEDGE_LIGHT
        };
        let bar_x = 266.0;
        let bar_y = 450.0;
        let bar_w = 170.0;
        let bar_h = 14.0;
        s.text_r("TIME", bar_x - 8.0, bar_y + bar_h * 0.5, 9.5, if warn { C_RED } else { C_HUD_TEXT }, 0.95);
        s.rect(bar_x, bar_y, bar_w, bar_h, 4.0, C_BG_OUTER, 0.9);
        if timer_frac > 0.0 {
            let fill_w = (bar_w - 4.0) * timer_frac;
            s.rect(bar_x + 2.0 + (bar_w - 4.0 - fill_w), bar_y + 2.0, fill_w.max(2.0), bar_h - 4.0, 2.5, bar_col, 1.0);
        }
        s.rect_outline(bar_x, bar_y, bar_w, bar_h, 4.0, 0.85, if warn { C_ORANGE } else { C_HUD_LINE }, 0.9);

        if self.s.frog_state == STATE_GAMEOVER {
            s.rect(116.0, 214.0, 216.0, 32.0, 8.0, C_HUD_BG, 0.9);
            s.rect_outline(116.0, 214.0, 216.0, 32.0, 8.0, 1.1, C_ORANGE, 0.95);
            s.text_c("GAME OVER - PRESS R", STAGE_W * 0.5, 230.0, 11.0, C_GOLD, 1.0);
        }

        // Portrait extra framing when tall viewport leaves headroom above/below `448x484`
        if vy1 > STAGE_H + 36.0 {
            s.rect(vx0, STAGE_H, vx1 - vx0, vy1 - STAGE_H, 0.0, C_BG_OUTER, 1.0);
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_HEDGE_LIGHT, 0.45);
            s.rect(18.0, STAGE_H + 20.0, STAGE_W - 36.0, 48.0, 8.0, C_HUD_BG, 0.9);
            s.rect_outline(18.0, STAGE_H + 20.0, STAGE_W - 36.0, 48.0, 8.0, 0.9, C_HUD_LINE, 0.85);
            let time_str = format!("RUN TIME {}", wg::clock(self.s.elapsed_ms));
            s.text_c("SWIPE OR TAP AROUND FROG TO HOP", STAGE_W * 0.5, STAGE_H + 36.0, 10.0, C_WHITE, 0.95);
            s.text(&time_str, 30.0, STAGE_H + 54.0, 9.5, C_GOLD, 0.95);
            s.text_r(mode_label, STAGE_W - 30.0, STAGE_H + 54.0, 9.5, mode_col, 0.95);
        }
        if vy0 < -36.0 {
            s.rect(vx0, vy0, vx1 - vx0, -vy0, 0.0, C_BG_OUTER, 1.0);
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_HEDGE_LIGHT, 0.45);
            s.text_c("FROGGER ARCADE", STAGE_W * 0.5, -22.0, 13.5, C_HEDGE_LIGHT, 0.95);
        }
    }
}

impl Game for Frogger {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Frogger {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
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
        self.build_level_lanes();
        self.spawn_frog();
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

        if self.s.frog_state == STATE_GAMEOVER {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let mut events = 0u32;

        // Read discrete directional triggers (`DIRS` with KeyRepeat + `A` forward hop fallback)
        let dir_bits = self.s.key_repeat.dirs(input);
        let picked_dir = if (dir_bits & wg::UP) != 0 {
            Some(DIR_UP)
        } else if (dir_bits & wg::DOWN) != 0 {
            Some(DIR_DOWN)
        } else if (dir_bits & wg::LEFT) != 0 {
            Some(DIR_LEFT)
        } else if (dir_bits & wg::RIGHT) != 0 {
            Some(DIR_RIGHT)
        } else if (input.pressed & wg::A) != 0 && (input.held & wg::DIRS) == 0 {
            Some(DIR_UP)
        } else {
            None
        };

        if let Some(d) = picked_dir {
            events |= self.queue_or_hop(d);
        } else if self.s.frog_state == STATE_IDLE && self.s.queued_dir != 0 {
            let d = self.s.queued_dir - 1;
            self.s.queued_dir = 0;
            events |= self.queue_or_hop(d);
        }

        let substeps = ((dt_ms + 7) / 8).max(1);
        let sub_ms = (dt_ms / substeps).max(1);
        let mut rem_ms = dt_ms;
        for step in 0..substeps {
            let chunk = if step + 1 == substeps { rem_ms } else { sub_ms };
            rem_ms -= chunk;
            if chunk <= 0 {
                continue;
            }
            let ev = self.step_world(chunk);
            events |= ev;
            if (ev & wg::EV_GAMEOVER) != 0 || self.s.frog_state == STATE_GAMEOVER {
                return events;
            }
            if self.s.frog_state == STATE_IDLE && self.s.queued_dir != 0 {
                let d = self.s.queued_dir - 1;
                self.s.queued_dir = 0;
                events |= self.queue_or_hop(d);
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
            if p.inside && self.s.frog_state != STATE_GAMEOVER && self.s.frog_state != STATE_DYING {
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
                events |= self.queue_or_hop(dir);
                self.s.drag_swiped = 1;
            }
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            if self.s.drag_active != 0 && self.s.drag_swiped == 0 {
                // Tap-direction relative to frog's current screen position
                let dx = p.x - self.s.frog_x;
                let dy = p.y - self.s.frog_y;
                let dir = if dx.hypot(dy) < 6.0 {
                    DIR_UP
                } else if dy.abs() >= dx.abs() {
                    if dy > 0.0 {
                        DIR_DOWN
                    } else {
                        DIR_UP
                    }
                } else if dx > 0.0 {
                    DIR_RIGHT
                } else {
                    DIR_LEFT
                };
                events |= self.queue_or_hop(dir);
            }
            self.s.drag_active = 0;
            self.s.drag_swiped = 0;
        }

        events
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
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let full_w = bx1 - bx0;
            s.rect(bx0, by0, full_w, by1 - by0, 0.0, C_BG_OUTER, 1.0);

            // 1. River zone (`26..213`)
            s.rect_grad(bx0, TOP_BAR_H, full_w, 187.0, 0.0, C_WATER_DEEP, C_WATER_TOP, 1.0);

            // 2. Top bush/hedge bank & 5 carved alcove walls (`row 0: 26..58`)
            s.rect_grad(bx0, TOP_BAR_H, full_w, 10.0, 0.0, C_HEDGE_DARK, C_HEDGE_MID, 1.0);
            // Divider pillars between the 5 home bays
            let wall_spans = [
                (bx0, 10.0 - bx0),
                (54.0, 52.0),
                (150.0, 52.0),
                (246.0, 52.0),
                (342.0, 52.0),
                (438.0, (bx1 - 438.0).max(10.0)),
            ];
            for &(wx, ww) in &wall_spans {
                if ww <= 0.0 {
                    continue;
                }
                s.rect_grad(wx, TOP_BAR_H, ww, 30.0, 4.0, C_HEDGE_MID, C_HEDGE_DARK, 1.0);
                s.rect(wx + 2.0, TOP_BAR_H + 3.0, (ww - 4.0).max(2.0), 8.0, 3.0, C_HEDGE_LIGHT, 0.6);
                s.rect(wx + 5.0, TOP_BAR_H + 5.0, (ww - 10.0).max(2.0), 4.0, 2.0, C_HEDGE_HIGH, 0.45);
            }
            for &bx in &BAY_CX {
                s.rect(bx - 21.0, TOP_BAR_H + 3.0, 42.0, 5.0, 2.0, C_HEDGE_DARK, 0.85);
            }

            // 3. Purple safe median bank (`row 6: 213..245`)
            let bank6_y = row_y(6) - 16.0;
            s.rect_grad(bx0, bank6_y, full_w, 32.0, 0.0, C_BANK_MID, C_BANK_DARK, 1.0);
            s.line(bx0, bank6_y + 1.0, bx1, bank6_y + 1.0, 1.0, C_BANK_TRIM, 0.85);
            s.line(bx0, bank6_y + 31.0, bx1, bank6_y + 31.0, 1.0, C_BANK_TRIM, 0.75);
            let mut tx = (bx0 / 32.0).floor() * 32.0;
            while tx <= bx1 {
                s.rect(tx + 3.0, bank6_y + 5.0, 26.0, 22.0, 3.0, C_BANK_EDGE, 0.25);
                s.line(tx, bank6_y + 3.0, tx, bank6_y + 29.0, 0.65, C_BANK_DARK, 0.75);
                tx += 32.0;
            }

            // 4. 5-lane highway (`rows 7..=11: 245..405`)
            let road_y = row_y(7) - 16.0;
            s.rect_grad(bx0, road_y, full_w, 160.0, 0.0, C_ROAD_TOP, C_ROAD_BOT, 1.0);
            s.line(bx0, road_y + 2.0, bx1, road_y + 2.0, 1.1, C_GOLD, 0.72);
            s.line(bx0, road_y + 158.0, bx1, road_y + 158.0, 1.1, C_GOLD, 0.72);
            for lane in 1..5 {
                let ly = road_y + lane as f32 * CELL;
                let mut dx = (bx0 / 36.0).floor() * 36.0;
                while dx <= bx1 {
                    s.rect(dx + 4.0, ly - 1.0, 18.0, 2.0, 0.8, C_ROAD_DASH, 0.55);
                    dx += 36.0;
                }
            }

            // 5. Bottom safe start curb (`row 12: 405..437`)
            let bank12_y = row_y(12) - 16.0;
            s.rect_grad(bx0, bank12_y, full_w, 32.0, 0.0, C_BANK_MID, C_BANK_DARK, 1.0);
            s.line(bx0, bank12_y + 1.0, bx1, bank12_y + 1.0, 1.0, C_BANK_TRIM, 0.85);
            s.line(bx0, bank12_y + 31.0, bx1, bank12_y + 31.0, 1.0, C_BANK_EDGE, 0.8);
            let mut sx = (bx0 / 32.0).floor() * 32.0;
            while sx <= bx1 {
                s.rect(sx + 3.0, bank12_y + 5.0, 26.0, 22.0, 3.0, C_BANK_EDGE, 0.25);
                s.line(sx, bank12_y + 3.0, sx, bank12_y + 29.0, 0.65, C_BANK_DARK, 0.75);
                sx += 32.0;
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_water_currents(s);
            self.draw_home_bays(s);

            // Clip moving logs, turtles, and highway vehicles cleanly to the 448px playfield
            s.set_clip(0.0, TOP_BAR_H, STAGE_W, BOARD_BOTTOM - TOP_BAR_H);

            // River platforms first
            for ent in &self.s.entities {
                if ent.active == 0 || !is_water_row(ent.row) {
                    continue;
                }
                match ent.kind {
                    ENT_LOG => {
                        self.draw_log(s, ent);
                        if ent.row == 4 && ent.dive_kind != 0 && self.s.girl_on_log != 0 {
                            self.draw_mini_frog(s, ent.x, row_y(4), C_GIRL_PINK, C_GIRL_LIGHT, 0.82);
                        }
                    }
                    ENT_CROC_LOG => self.draw_croc_log(s, ent),
                    ENT_TURTLE_PAIR | ENT_TURTLE_TRIPLE => self.draw_turtle_cluster(s, ent),
                    _ => {}
                }
            }

            // Road vehicles
            for ent in &self.s.entities {
                if ent.active == 0 || !is_road_row(ent.row) {
                    continue;
                }
                self.draw_vehicle(s, ent);
            }

            self.draw_snake_and_otter(s);
            s.no_clip();

            self.draw_frog(s);
            self.draw_side_portals(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.frog_state != STATE_GAMEOVER || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        h = hash(h, &[hov, self.fx.busy() as u8, self.shake.busy() as u8, self.popups.busy() as u8]);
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
        self.s.frog_state == STATE_GAMEOVER
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.level as i32,
            1 => self.s.crossings as i32,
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
            || self.s.level == 0
            || self.s.level > 999
            || self.s.lives > 10
            || self.s.gameover_emitted > 1
            || self.s.frog_state > STATE_GAMEOVER
            || self.s.frog_dir > DIR_RIGHT
            || self.s.frog_row > 12
            || self.s.max_row > 12
            || self.s.hop_from_row > 12
            || self.s.hop_to_row > 12
            || self.s.death_kind > DEATH_WATER
            || self.s.has_girl > 1
            || self.s.girl_on_log > 1
            || self.s.queued_dir > 4
            || self.s.drag_active > 1
            || self.s.drag_swiped > 1
            || self.s.fly_bay > HOME_TOTAL as u32
            || self.s.croc_bay > HOME_TOTAL as u32
            || self.s.croc_lethal > 1
            || self.s.home_count > HOME_TOTAL as u32
            || self.s.snake_active > 1
            || self.s.otter_active > 1
            || self.s.otter_row > 5
        {
            return false;
        }
        let mut filled_sum = 0u32;
        for &f in &self.s.home_filled {
            if f > 1 {
                return false;
            }
            filled_sum += f;
        }
        if filled_sum != self.s.home_count {
            return false;
        }
        let scalars = [
            self.s.frog_x,
            self.s.frog_y,
            self.s.hop_t,
            self.s.hop_start_x,
            self.s.hop_start_y,
            self.s.hop_end_x,
            self.s.hop_end_y,
            self.s.land_squash_ms,
            self.s.death_timer_ms,
            self.s.timer_frames,
            self.s.fly_timer_ms,
            self.s.croc_timer_ms,
            self.s.river_scroll,
            self.s.drag_start_x,
            self.s.drag_start_y,
            self.s.snake_x,
            self.s.snake_dx,
            self.s.otter_x,
            self.s.otter_dx,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-64.0..=STAGE_W + 64.0).contains(&self.s.frog_x)
            || !(0.0..=STAGE_H + 40.0).contains(&self.s.frog_y)
            || !(0.0..=1.0).contains(&self.s.hop_t)
            || !(0.0..=2000.0).contains(&self.s.timer_frames)
            || !(0.0..=2000.0).contains(&self.s.death_timer_ms)
        {
            return false;
        }
        for ent in &self.s.entities {
            if ent.active > 1
                || ent.row > 12
                || ent.kind > ENT_RACER_YEL
                || ent.dive_kind > 1
                || !ent.x.is_finite()
                || !ent.w.is_finite()
                || !ent.speed.is_finite()
                || !ent.dive_timer.is_finite()
            {
                return false;
            }
            if ent.active != 0 && (ent.w <= 0.0 || ent.w > 300.0 || ent.x < -260.0 || ent.x > STAGE_W + 320.0) {
                return false;
            }
        }
        if (self.s.frog_state == STATE_GAMEOVER) != (self.s.lives == 0) {
            return false;
        }
        if self.s.gameover_emitted != 0 && self.s.frog_state != STATE_GAMEOVER {
            return false;
        }
        self.s.drag_active = 0;
        self.s.drag_swiped = 0;
        self.s.queued_dir = 0;
        self.s.key_repeat = KeyRepeat(0);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(Frogger);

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
    fn init_and_normal_vs_rush_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        wg_frame(0, 16);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 16);
        assert_eq!(wg_stat(3), -1);

        let normal_speed = WG_GAME.get().game.s.entities[0].speed.abs();
        let normal_timer = WG_GAME.get().game.s.timer_frames;

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        wg_frame(0, 16);
        let rush_speed = WG_GAME.get().game.s.entities[0].speed.abs();
        let rush_timer = WG_GAME.get().game.s.timer_frames;

        assert!(rush_speed > normal_speed, "Rush speed {rush_speed} must exceed Normal {normal_speed}");
        assert!(rush_timer < normal_timer, "Rush timer {rush_timer} must be tighter than Normal {normal_timer}");
    }

    #[test]
    fn hopping_forward_score_and_crossings() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Hop UP from row 12 to row 11
        let ev = wg_frame(wg::UP as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        for _ in 0..9 {
            wg_frame(0, 16);
        }
        assert!(wg_score() >= 10, "expected +10 forward hop score, got {}", wg_score());
        assert_eq!(WG_GAME.get().game.s.frog_row, 11);

        // Hop back DOWN and then UP again — no double forward points for row 11
        let score_after_r11 = wg_score();
        wg_frame(wg::DOWN as i32, 16);
        for _ in 0..9 {
            wg_frame(0, 16);
        }
        assert_eq!(WG_GAME.get().game.s.frog_row, 12);
        wg_frame(wg::UP as i32, 16);
        for _ in 0..9 {
            wg_frame(0, 16);
        }
        assert_eq!(wg_score(), score_after_r11);

        // Simulate landing in each of the 5 home bays to verify Crossings & Level Up!
        let mut level_events = 0;
        for (idx, &bx) in BAY_CX.iter().enumerate() {
            {
                let g = &mut WG_GAME.get().game;
                g.s.frog_state = STATE_HOPPING;
                g.s.hop_from_row = 1;
                g.s.hop_to_row = 0;
                g.s.hop_t = 0.96;
                g.s.hop_start_x = bx;
                g.s.hop_start_y = row_y(1);
                g.s.hop_end_x = bx;
                g.s.hop_end_y = row_y(0);
            }
            let ev = wg_frame(0, 16);
            assert_eq!(wg_stat(1), (idx + 1) as i32);
            if idx < 4 {
                assert_ne!(ev & wg::EV_HIT as i32, 0);
                assert_eq!(wg_stat(0), 1);
            } else {
                assert_ne!(ev & wg::EV_LEVEL as i32, 0);
                level_events += 1;
                assert_eq!(wg_stat(0), 2);
            }
        }
        assert_eq!(level_events, 1);
        assert!(wg_score() >= 1000, "expected level clear bonus in score {}", wg_score());
    }

    #[test]
    fn car_and_water_death_to_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(15);
        wg_resize(800, 600);

        // Death 1: place frog directly in path of a row-11 car
        {
            let g = &mut WG_GAME.get().game;
            let car_x = g.s.entities.iter().find(|e| e.active != 0 && e.row == 11).unwrap().x;
            g.s.frog_row = 11;
            g.s.frog_x = car_x;
            g.s.frog_y = row_y(11);
        }
        let ev1 = wg_frame(0, 16);
        assert_eq!(ev1 & wg::EV_LOSE as i32, wg::EV_LOSE as i32);
        assert_eq!(ev1 & wg::EV_GAMEOVER as i32, 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(WG_GAME.get().game.s.lives, 2);

        // Wait through respawn delay
        for _ in 0..45 {
            wg_frame(0, 16);
        }
        assert_eq!(WG_GAME.get().game.s.frog_state, STATE_IDLE);
        assert_eq!(WG_GAME.get().game.s.frog_row, 12);

        // Death 2: drop frog into open river water on row 3
        {
            let g = &mut WG_GAME.get().game;
            let mut open_x = 224.0;
            for probe in [20.0, 120.0, 224.0, 320.0, 410.0] {
                if g.find_water_ride(3, probe).0.is_none() {
                    open_x = probe;
                    break;
                }
            }
            g.s.frog_row = 3;
            g.s.frog_x = open_x;
            g.s.frog_y = row_y(3);
        }
        let ev2 = wg_frame(0, 16);
        assert_eq!(ev2 & wg::EV_LOSE as i32, wg::EV_LOSE as i32);
        assert_eq!(ev2 & wg::EV_GAMEOVER as i32, 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(WG_GAME.get().game.s.lives, 1);

        // Wait through respawn delay
        for _ in 0..45 {
            wg_frame(0, 16);
        }
        assert_eq!(WG_GAME.get().game.s.frog_state, STATE_IDLE);

        // Death 3: timeout loss -> must emit EV_GAMEOVER | EV_LOSE exactly once
        {
            let g = &mut WG_GAME.get().game;
            g.s.timer_frames = 12.1;
        }
        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let ev3 = wg_frame(0, 16);
        assert_eq!(ev3, expected_over);
        assert_eq!(wg_over(), 1);
        assert_eq!(WG_GAME.get().game.s.lives, 0);

        for _ in 0..30 {
            assert_eq!(wg_frame(wg::UP as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn river_log_riding_and_diving_turtle_submerge() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(88);
        wg_resize(800, 600);

        // Place frog on a big log on row 3 and confirm it rides smoothly right
        let log_x = {
            let g = &mut WG_GAME.get().game;
            let ent = g.s.entities.iter().find(|e| e.active != 0 && e.row == 3).unwrap();
            let lx = ent.x.clamp(80.0, 260.0);
            g.s.frog_row = 3;
            g.s.frog_x = lx;
            g.s.frog_y = row_y(3);
            lx
        };
        for _ in 0..10 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(WG_GAME.get().game.s.lives, 3);
        assert!(WG_GAME.get().game.s.frog_x > log_x + 8.0, "expected log carry right");

        // Place frog on a diving turtle cluster in warning phase, then let it submerge
        {
            let g = &mut WG_GAME.get().game;
            let idx = g.s.entities.iter().position(|e| e.active != 0 && e.row == 2 && e.dive_kind != 0).unwrap();
            g.s.entities[idx].x = 240.0;
            g.s.entities[idx].dive_timer = 3.2; // warning ripples (safe until 3.4s)
            g.s.frog_row = 2;
            g.s.frog_x = 240.0;
            g.s.frog_y = row_y(2);
        }
        assert_eq!(wg_frame(0, 16), 0);
        assert_eq!(WG_GAME.get().game.s.lives, 3);

        let mut drowned = false;
        for _ in 0..30 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_LOSE as i32) != 0 {
                drowned = true;
                break;
            }
        }
        assert!(drowned, "expected diving turtle submerge to lose a life");
        assert_eq!(WG_GAME.get().game.s.lives, 2);
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        wg_frame(wg::UP as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "unexpected Save size {sz}");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_level = wg_stat(0);
        let saved_crossings = wg_stat(1);
        let saved_time = wg_stat(2);
        assert!(saved_score >= 10);
        assert!(saved_time > 0);

        // Advance further
        for _ in 0..25 {
            wg_frame(0, 16);
        }
        assert!(wg_stat(2) > saved_time);

        // Restore valid save
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_level);
        assert_eq!(wg_stat(1), saved_crossings);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::UP as i32, 16);
        for _ in 0..10 {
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
    fn pointer_swipe_tap_restart_and_best() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(33);
        wg_resize(800, 600);
        wg_frame(0, 16);

        assert!(wg_best(450) >= 450);

        // Swipe UP anywhere on playfield (400, 420 -> 400, 360 in screen px)
        wg_mouse(400, 420, 1);
        wg_mouse(400, 360, 1);
        wg_mouse(400, 360, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert_eq!(WG_GAME.get().game.s.frog_row, 11);
        assert!(wg_score() >= 10);

        // Tap LEFT of frog to hop left
        let frog_px_x = {
            let s = &WG_GAME.get().screen;
            let (px, _) = s.px(WG_GAME.get().game.s.frog_x, WG_GAME.get().game.s.frog_y);
            px.round() as i32
        };
        let frog_px_y = {
            let s = &WG_GAME.get().screen;
            let (_, py) = s.px(WG_GAME.get().game.s.frog_x, WG_GAME.get().game.s.frog_y);
            py.round() as i32
        };
        let start_x = WG_GAME.get().game.s.frog_x;
        wg_mouse(frog_px_x - 80, frog_px_y, 1);
        wg_mouse(frog_px_x - 80, frog_px_y, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(WG_GAME.get().game.s.frog_x < start_x - 20.0);

        // Click top-right Restart button
        let (btn_px_x, btn_px_y) = {
            let s = &WG_GAME.get().screen;
            let btn = Frogger::controls_row()[0];
            let (px, py) = s.px(btn.x, btn.y);
            (px.round() as i32, py.round() as i32)
        };
        wg_mouse(btn_px_x, btn_px_y, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(btn_px_x, btn_px_y, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(WG_GAME.get().game.s.frog_row, 12);

        // Key 'r' restarts too
        wg_frame(wg::UP as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(wg_score() >= 10);
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_score(), 0);
    }
}
