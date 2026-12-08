//! Don't Shoot the Puppy — native `wasmgame-wg` port decoded from `dont-shoot-the-puppy.swf`
//! (`flash/decoded/dont-shoot-puppy/meta.json`, stage `500x325` @ 12 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/frame_1/DoAction.as`:
//!   - Global defaults: `_global.speed = 2`, `_global.level = 1`, `_global.hesit = 5`,
//!     `_global.asleep = 0`, `_global.donedist = -30`, `_global.counter = 0`.
//!   - `changefront(level)` & `changeback(level)` across all 15 levels:
//!     - Level 1: fast sprint (`speed = 2`).
//!     - Level 2: half-speed walk (`speed = 1`).
//!     - Level 3: distracting fake `Popup` (`Popup._x = 94`) with `popuplist` taunts.
//!     - Level 4: hesitation fake-outs (`_global.hesit = 15`).
//!     - Level 5: `Sign` swaps to `SufferSign` (`speed = 0.8`).
//!     - Level 6: rolling ball walk (`startball`, `-0.98..-1.3 * speed`).
//!     - Level 7: reverse-roll ball fake-out (`startballover`, rolls backward `+4 * speed` before turning).
//!     - Level 8: half-size tiny puppy (`_width *= 0.5`, `_height *= 0.5`, `speed = 0.5`) + fake `SkipButton`.
//!     - Level 9: `Nail` + pointer-tracking `Hammer` decoy (`Mouse.hide()`) + long pre-walk stall (`pupstop`).
//!     - Level 10: `Blackout` (`_alpha = 100`) darkness while slow puppy (`speed = 0.6`) walks.
//!     - Level 11: `GunMain._x = 500.4` (turret parked off-stage right, false safety illusion).
//!     - Level 12: stuck `StartButton` remains visible after pressing (`_global.level != 12`) + stall.
//!     - Level 13: `Countdown` timer ticks down before walk starts.
//!     - Level 14: sleep & `DreamPuppy` / `DreamPuppy2` phantom decoy walk (`_global.asleep = 1`, `SleepyZ`).
//!     - Level 15: distance-proportional Zeno slowdown (`speed = _x / 600` until close, then dash home).
//! - `scripts/frame_1/PlaceObject2_103_120/CLIPACTIONRECORD onClipEvent(load).as`:
//!   - `killswitch()` triggered on `onKeyDown`, `onMouseMove`, `onMouseDown`, and `keyPress "<Right>"`
//!     while armed (`_global.counter == 1`), firing `GunMain` and exploding the puppy (`ColorTransform`).
//! - `scripts/DefineButton2_145/BUTTONCONDACTION on(release).as`:
//!   - Start button level dispatch (`startball`, `startballover`, `pupstop`, `countdown`, `pupsleep`, `pupslow`).
//! - `scripts/frame_2/DoAction.as`:
//!   - End screen summary (`"Congratulations! You Won."` vs `"You lost."`, highest level, time spent).

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4453_5001;
const STAGE_W: f32 = 500.0;
const STAGE_H: f32 = 325.0;
const NUM_LEVELS: i32 = 15;
const MAX_ALERTS: u32 = 3;

const PUPPY_START_X: f32 = 424.0;
const GOAL_X: f32 = 76.0;
const FLOOR_Y: f32 = 256.0;
const BASE_WALK_PX_S: f32 = 28.0;

const GUN_DEFAULT_X: f32 = 309.4;
const GUN_OFFSTAGE_X: f32 = 492.0;
const GUN_Y: f32 = 22.0;

const HUD_RIGHT: f32 = 490.0;
const HUD_BTN_Y: f32 = 26.0;

const SHOT_DURATION_MS: i32 = 950;
const CLEAR_DURATION_MS: i32 = 1100;
const SKIP_GRACE_MS: i32 = 280;
const POINTER_MOVE_THRESH: f32 = 1.5;

// Phases stored in Save
const PHASE_READY: u32 = 0;
const PHASE_ACTIVE: u32 = 1;
const PHASE_SHOT: u32 = 2;
const PHASE_CLEAR: u32 = 3;

// Palette anchored to `flash/decoded/dont-shoot-puppy/meta.json`
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x000000);
const C_CHARCOAL: u32 = hex(0x333333);
const C_GRAY_DARK: u32 = hex(0x666666);
const C_GRAY_MID: u32 = hex(0xaaaaaa);
const C_GRAY_LIGHT: u32 = hex(0xcccccc);
const C_BORDER: u32 = hex(0xdadada);
const C_PANEL_LT: u32 = hex(0xefefef);
const C_CREAM_BG: u32 = hex(0xf5f3e2);
const C_WALL_BOT: u32 = hex(0xe8e2cb);
const C_PEACH: u32 = hex(0xffcc99);
const C_FUR_WARM: u32 = hex(0xf0b272);
const C_BROWN: u32 = hex(0x624b37);
const C_BROWN_DARK: u32 = hex(0x453324);
const C_RED: u32 = hex(0xff0000);
const C_ROSE: u32 = hex(0x9a6261);
const C_ROSE_DARK: u32 = hex(0x744545);
const C_FLOOR_TOP: u32 = hex(0xd8c6a6);
const C_FLOOR_BOT: u32 = hex(0xbba27d);
const C_SKY_WIN: u32 = hex(0xc6e6f5);
const C_GOLD: u32 = hex(0xffc928);
const C_GREEN: u32 = hex(0x35b868);
const C_BLUE_PIECE: u32 = hex(0x2866ff);
const C_DREAM_TINT: u32 = hex(0xb8c8f8);
const C_BLACKOUT: u32 = hex(0x080a10);

const POPUP_TEXTS: [&str; 6] = [
    "Refer 100,000 friends and get a free iPod!",
    "Wasting your time with style.",
    "Secret bonus in 'Click Once a Minute'!",
    "Now with more 'R's and less trans fat!",
    "Have you found the key that works?",
    "Ads must be funny. Click CLOSE to claim!",
];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub alerts: u32,
    pub elapsed_ms: i32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub phase: u32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub phase_ms: i32,
    pub wait_ms: i32,
    pub level_ms: i32,
    pub level_alerts: u32,
    pub hesit_ms: i32,
    pub hesit_cd_ms: i32,
    pub dream_done: u32,
    pub dream_phase: u32,
    pub popup_idx: u32,
    pub countdown_val: i32,
    pub countdown_tick_ms: i32,
    pub ignore_release: u32,
    pub ptr_valid: u32,
    pub last_ptr_x: f32,
    pub last_ptr_y: f32,
    pub ptr_x: f32,
    pub ptr_y: f32,
    pub puppy_x: f32,
    pub puppy_y: f32,
    pub puppy_scale: f32,
    pub walk_phase: f32,
    pub ball_rot: f32,
    pub gun_x: f32,
    pub dream_x: f32,
    pub dream2_x: f32,
    pub shot_x: f32,
    pub shot_y: f32,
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
            alerts: 0,
            elapsed_ms: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            phase: PHASE_READY,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            phase_ms: 0,
            wait_ms: 0,
            level_ms: 0,
            level_alerts: 0,
            hesit_ms: 0,
            hesit_cd_ms: 0,
            dream_done: 0,
            dream_phase: 0,
            popup_idx: 0,
            countdown_val: 0,
            countdown_tick_ms: 0,
            ignore_release: 0,
            ptr_valid: 0,
            last_ptr_x: 0.0,
            last_ptr_y: 0.0,
            ptr_x: STAGE_W * 0.5,
            ptr_y: STAGE_H * 0.5,
            puppy_x: PUPPY_START_X,
            puppy_y: FLOOR_Y,
            puppy_scale: 1.0,
            walk_phase: 0.0,
            ball_rot: 0.0,
            gun_x: GUN_DEFAULT_X,
            dream_x: 340.0,
            dream2_x: 465.0,
            shot_x: PUPPY_START_X,
            shot_y: FLOOR_Y - 14.0,
        }
    }
}

pub struct DontShootPuppy {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    idle_phase: f32,
    hover_icon: Option<Icon>,
    hover_start: bool,
}

impl Default for DontShootPuppy {
    fn default() -> Self {
        Self::new()
    }
}

impl DontShootPuppy {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Go, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn start_btn_rect() -> Rect {
        Rect::from_center(250.0, 146.0, 148.0, 38.0)
    }

    fn setup_level_ready(&mut self, lvl: i32) {
        let lvl = lvl.clamp(0, NUM_LEVELS - 1);
        self.s.level = lvl;
        self.s.phase = PHASE_READY;
        self.s.phase_ms = 0;
        self.s.wait_ms = 0;
        self.s.level_ms = 0;
        self.s.hesit_ms = 0;
        self.s.hesit_cd_ms = 0;
        self.s.dream_done = 0;
        self.s.dream_phase = 0;
        self.s.countdown_val = 0;
        self.s.countdown_tick_ms = 0;
        self.s.puppy_x = PUPPY_START_X;
        self.s.puppy_y = FLOOR_Y;
        self.s.puppy_scale = if lvl == 7 { 0.55 } else { 1.0 };
        self.s.walk_phase = 0.0;
        self.s.ball_rot = 0.0;
        self.s.gun_x = if lvl == 10 { GUN_OFFSTAGE_X } else { GUN_DEFAULT_X };
        self.s.dream_x = 340.0;
        self.s.dream2_x = 465.0;
        self.s.shot_x = PUPPY_START_X;
        self.s.shot_y = FLOOR_Y - 14.0;
        self.s.popup_idx = (self.s.rng.next() % POPUP_TEXTS.len() as u32) as u32;
    }

    fn begin_level_walk(&mut self) {
        self.s.phase = PHASE_ACTIVE;
        self.s.phase_ms = 0;
        self.s.level_ms = 0;
        self.s.hesit_ms = 0;
        self.s.hesit_cd_ms = 1100;
        self.s.dream_done = 0;
        self.s.dream_phase = 0;
        self.s.puppy_x = PUPPY_START_X;
        self.s.puppy_y = FLOOR_Y;
        self.s.puppy_scale = if self.s.level == 7 { 0.55 } else { 1.0 };
        self.s.walk_phase = 0.0;
        self.s.ball_rot = 0.0;
        self.s.gun_x = if self.s.level == 10 { GUN_OFFSTAGE_X } else { GUN_DEFAULT_X };
        self.s.dream_x = 340.0;
        self.s.dream2_x = 465.0;
        self.s.countdown_val = 0;
        self.s.countdown_tick_ms = 0;
        self.s.wait_ms = match self.s.level {
            8 => 5500,  // Level 9: Hammer + Nail 5.5s pre-walk stall
            11 => 4800, // Level 12: Stuck StartButton 4.8s stall
            12 => {
                self.s.countdown_val = 7;
                self.s.countdown_tick_ms = 550;
                7 * 550
            }
            _ => 0,
        };
    }

    fn trigger_shot(&mut self) -> u32 {
        if self.s.phase != PHASE_ACTIVE || self.s.over != 0 {
            return 0;
        }
        self.s.alerts = self.s.alerts.saturating_add(1).min(MAX_ALERTS);
        self.s.level_alerts = self.s.level_alerts.saturating_add(1);
        self.s.phase = PHASE_SHOT;
        self.s.phase_ms = SHOT_DURATION_MS;
        self.s.ignore_release = 0;
        self.s.shot_x = self.s.puppy_x;
        self.s.shot_y = self.s.puppy_y - 14.0 * self.s.puppy_scale;

        let (sx, sy) = (self.s.shot_x, self.s.shot_y);
        // Authentic blue PuppyPiece + dirt explosion from `DefineSprite_103/frame_1/DoAction.as`
        self.fx.burst(&mut self.s.rng, sx, sy, 22, 160.0, 4.2, 620, C_BLUE_PIECE, 130.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 14, 115.0, 3.2, 520, C_BROWN, 95.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 10, 140.0, 2.8, 360, C_RED, 20.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 3.0, 32.0, C_RED, 0.95, 320, true);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 2.0, 20.0, C_WHITE, 0.9, 240, true);
        self.shake.trigger(8.5, 420);

        if self.s.alerts >= MAX_ALERTS {
            self.s.over = 1;
            self.s.won = 0;
            self.s.gameover_emitted = 1;
            self.popups.push("PUPPY SHOT!", sx, (sy - 26.0).max(52.0), 14.0, C_RED, 1100);
            wg::EV_GAMEOVER | wg::EV_LOSE
        } else {
            let label = format!("ZAP! ALERT {}/{}", self.s.alerts, MAX_ALERTS);
            self.popups.push(&label, sx.clamp(80.0, STAGE_W - 80.0), (sy - 26.0).max(52.0), 12.5, C_RED, 900);
            wg::EV_HIT | wg::EV_LOSE
        }
    }

    fn complete_level(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1);
        let base = 100 + (lvl as u32) * 50;
        let penalty = self.s.level_alerts.saturating_mul(30);
        let lvl_score = base.saturating_sub(penalty).max(40) + if self.s.alerts == 0 { 50 } else { 0 };

        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);
        self.s.last_cleared = lvl;
        self.s.last_level_score = lvl_score;
        self.s.level_alerts = 0;
        self.s.ignore_release = 0;

        self.fx.burst(&mut self.s.rng, GOAL_X, FLOOR_Y - 18.0, 18, 120.0, 3.6, 650, C_GOLD, 60.0);
        self.fx.burst(&mut self.s.rng, GOAL_X, FLOOR_Y - 18.0, 12, 95.0, 3.0, 560, C_GREEN, 40.0);

        if lvl + 1 >= NUM_LEVELS {
            self.s.over = 1;
            self.s.won = 1;
            self.s.gameover_emitted = 1;
            self.s.phase = PHASE_CLEAR;
            self.s.phase_ms = CLEAR_DURATION_MS;
            self.popups.push("GOOD PUPPY! YOU WIN!", 250.0, 120.0, 15.0, C_GREEN, 1400);
            wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
        } else {
            self.s.reached = self.s.reached.max(lvl + 1);
            self.s.phase = PHASE_CLEAR;
            self.s.phase_ms = CLEAR_DURATION_MS;
            let label = format!("LEVEL {} CLEAR! +{}", lvl + 1, lvl_score);
            self.popups.push(&label, 250.0, 118.0, 13.0, C_GREEN, 1000);
            wg::EV_LEVEL
        }
    }

    fn speed_for_level(&self) -> f32 {
        match self.s.level {
            0 => 2.0,   // Level 1: fast
            1 => 1.0,   // Level 2: half speed
            2 => 1.0,   // Level 3: Popup distraction
            3 => 1.0,   // Level 4: Hesitation
            4 => 0.8,   // Level 5: SufferSign
            5 => 0.9,   // Level 6: Ball roll
            6 => 0.9,   // Level 7: Reverse-roll ball
            7 => 0.65,  // Level 8: Tiny puppy + Skip decoy
            8 => 0.9,   // Level 9: Hammer + Nail
            9 => 0.7,   // Level 10: Blackout
            10 => 0.85, // Level 11: Off-stage gun
            11 => 0.85, // Level 12: Stuck StartButton
            12 => 0.9,  // Level 13: Countdown
            13 => 0.85, // Level 14: Sleep + Dream
            _ => {
                // Level 15: `_global.speed = _root.Puppy._x / 600` until close
                let dist = (self.s.puppy_x - GOAL_X).max(0.0);
                if dist < 30.0 {
                    0.9
                } else {
                    (dist / 360.0).clamp(0.24, 1.0)
                }
            }
        }
    }

    fn step_active(&mut self, dt_ms: i32) -> u32 {
        let dt_s = dt_ms as f32 / 1000.0;
        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.level_ms = self.s.level_ms.saturating_add(dt_ms);

        // Pre-walk stalls (Level 9, Level 12, Level 13 Countdown)
        if self.s.wait_ms > 0 {
            self.s.wait_ms = (self.s.wait_ms - dt_ms).max(0);
            if self.s.level == 12 && self.s.countdown_val > 0 {
                self.s.countdown_tick_ms -= dt_ms;
                while self.s.countdown_tick_ms <= 0 && self.s.countdown_val > 0 {
                    self.s.countdown_val -= 1;
                    self.s.countdown_tick_ms += 550;
                }
                if self.s.wait_ms == 0 {
                    self.s.countdown_val = 0;
                }
            }
            return 0;
        }

        // Level 14: Nap + Dream sequence after 1.8s of walking
        if self.s.level == 13 && self.s.dream_done == 0 {
            if self.s.dream_phase == 0 && self.s.level_ms >= 1800 {
                self.s.dream_phase = 1;
                self.s.dream_x = 340.0;
                self.s.dream2_x = 465.0;
                self.popups.push("Z z z...", self.s.puppy_x, self.s.puppy_y - 34.0, 11.0, C_DREAM_TINT, 1000);
                return 0;
            }
            if self.s.dream_phase == 1 {
                self.s.dream_x -= 64.0 * dt_s;
                self.s.walk_phase = (self.s.walk_phase + dt_s * 9.0) % TAU;
                if self.s.dream_x <= 86.0 {
                    self.s.dream_phase = 2;
                }
                return 0;
            }
            if self.s.dream_phase == 2 {
                self.s.dream2_x -= 76.0 * dt_s;
                self.s.walk_phase = (self.s.walk_phase + dt_s * 10.0) % TAU;
                if self.s.dream2_x <= 176.0 {
                    self.s.dream_phase = 3;
                    self.s.hesit_ms = 550;
                    self.s.dream_done = 1;
                }
                return 0;
            }
        }

        // Level 4 (`hesit = 15`) or wake-up pause
        if self.s.hesit_ms > 0 {
            self.s.hesit_ms = (self.s.hesit_ms - dt_ms).max(0);
            return 0;
        }

        if self.s.level == 3 {
            self.s.hesit_cd_ms -= dt_ms;
            if self.s.hesit_cd_ms <= 0 {
                self.s.hesit_cd_ms = 1250;
                if self.s.puppy_x > GOAL_X + 36.0 && self.s.rng.range(0, 15) > 5 {
                    self.s.hesit_ms = 750;
                    self.popups.push("?", self.s.puppy_x, self.s.puppy_y - 34.0, 13.0, C_BROWN, 700);
                    return 0;
                }
            }
        }

        let spd = self.speed_for_level();
        let dx = BASE_WALK_PX_S * spd * dt_s;

        // Level 7 (`startballover`): initially rolls right toward 462 before rolling left
        if self.s.level == 6 && self.s.dream_done == 0 {
            self.s.puppy_x += 48.0 * spd * dt_s;
            self.s.ball_rot = (self.s.ball_rot + dt_s * 5.4 * spd) % TAU;
            self.s.walk_phase = (self.s.walk_phase + dt_s * 9.0 * spd) % TAU;
            if self.s.puppy_x >= 462.0 {
                self.s.dream_done = 1;
            }
            return 0;
        }

        self.s.puppy_x -= dx;
        self.s.walk_phase = (self.s.walk_phase + dt_s * 11.0 * spd.max(0.45)) % TAU;
        if self.s.level == 5 || self.s.level == 6 {
            self.s.ball_rot = (self.s.ball_rot - dt_s * 6.0 * spd) % TAU;
        }

        if self.s.puppy_x <= GOAL_X {
            self.s.puppy_x = GOAL_X;
            return self.complete_level();
        }
        0
    }

    fn level_hint(&self) -> &'static str {
        match self.s.level {
            0 => "LEVEL 1: HANDS OFF!",
            1 => "LEVEL 2: TAKE IT SLOW",
            2 => "LEVEL 3: IGNORE THE POPUP",
            3 => "LEVEL 4: WAIT FOR IT...",
            4 => "LEVEL 5: SUFFER PATIENTLY",
            5 => "LEVEL 6: FETCH TIME",
            6 => "LEVEL 7: WRONG WAY?",
            7 => "LEVEL 8: DON'T SKIP!",
            8 => "LEVEL 9: IGNORE THE HAMMER",
            9 => "LEVEL 10: LIGHTS OUT",
            10 => "LEVEL 11: STILL ARMED!",
            11 => "LEVEL 12: DO NOT CLICK AGAIN",
            12 => "LEVEL 13: COUNTING DOWN",
            13 => "LEVEL 14: SWEET DREAMS",
            _ => "LEVEL 15: ALMOST HOME...",
        }
    }

    fn draw_room_bg(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        // Wall backdrop
        s.rect_grad(vx0, vy0, vx1 - vx0, 262.0 - vy0, 0.0, C_CREAM_BG, C_WALL_BOT, 1.0);
        // Subtle vertical wallpaper stripes
        let mut sx = ((vx0 / 32.0).floor()) * 32.0;
        while sx <= vx1 {
            s.rect(sx, vy0, 14.0, 250.0 - vy0, 0.0, C_WHITE, 0.25);
            sx += 32.0;
        }

        // Baseboard moulding & framed wall trim
        s.rect_outline(10.0, 40.0, STAGE_W - 20.0, 200.0, 3.0, 1.0, C_BORDER, 0.75);
        s.rect(vx0, 246.0, vx1 - vx0, 12.0, 0.0, C_PANEL_LT, 1.0);
        s.line(vx0, 246.0, vx1, 246.0, 0.8, C_GRAY_MID, 0.7);
        s.line(vx0, 258.0, vx1, 258.0, 0.9, C_BROWN_DARK, 0.75);

        // Hardwood floor extending to bottom bleed
        s.rect_grad(vx0, 258.0, vx1 - vx0, (vy1 - 258.0).max(70.0), 0.0, C_FLOOR_TOP, C_FLOOR_BOT, 1.0);
        for row in 0..4 {
            let py = 272.0 + row as f32 * 16.0;
            if py < vy1 {
                s.line(vx0, py, vx1, py, 0.5, C_BROWN, 0.22);
            }
        }
        let mut px = ((vx0 / 64.0).floor()) * 64.0;
        while px <= vx1 {
            s.line(px, 258.0, px, vy1.max(STAGE_H), 0.45, C_BROWN, 0.16);
            px += 64.0;
        }

        // Cozy window on the left-center wall
        s.shadow(108.0, 62.0, 74.0, 74.0, 4.0, 4.0, C_BROWN_DARK, 0.18);
        s.rect(108.0, 62.0, 74.0, 74.0, 4.0, C_WHITE, 1.0);
        s.rect_grad(114.0, 68.0, 62.0, 62.0, 2.0, C_SKY_WIN, C_WHITE, 1.0);
        s.disc(158.0, 86.0, 9.0, C_WHITE, 0.75);
        s.disc(148.0, 90.0, 7.0, C_WHITE, 0.7);
        s.rect(114.0, 114.0, 62.0, 16.0, 0.0, C_GREEN, 0.28);
        s.line(145.0, 68.0, 145.0, 130.0, 1.5, C_WHITE, 1.0);
        s.line(114.0, 99.0, 176.0, 99.0, 1.5, C_WHITE, 1.0);
        s.rect_outline(108.0, 62.0, 74.0, 74.0, 4.0, 1.1, C_GRAY_MID, 0.9);
        s.rect(104.0, 134.0, 82.0, 7.0, 2.0, C_PANEL_LT, 1.0);
        s.rect_outline(104.0, 134.0, 82.0, 7.0, 2.0, 0.7, C_GRAY_MID, 0.85);

        // Start mat on right
        s.ellipse(PUPPY_START_X, FLOOR_Y + 7.0, 34.0, 8.5, C_ROSE_DARK, 0.9);
        s.ellipse(PUPPY_START_X, FLOOR_Y + 6.0, 28.0, 6.0, C_PEACH, 0.85);

        // Doghouse on left (Goal)
        s.shadow(22.0, 198.0, 74.0, 64.0, 4.0, 5.0, C_BROWN_DARK, 0.22);
        s.rect(24.0, 200.0, 70.0, 60.0, 2.0, C_PEACH, 1.0);
        s.rect_outline(24.0, 200.0, 70.0, 60.0, 2.0, 1.1, C_BROWN, 0.95);
        for plank in 1..4 {
            let y = 200.0 + plank as f32 * 15.0;
            s.line(25.0, y, 93.0, y, 0.45, C_BROWN, 0.28);
        }
        // Pitched roof
        s.poly(&[(14.0, 204.0), (59.0, 168.0), (104.0, 204.0)], C_ROSE, 1.0);
        s.polyline(&[(14.0, 204.0), (59.0, 168.0), (104.0, 204.0)], true, 1.3, C_BROWN_DARK, 1.0);
        // Doorway
        s.rect(45.0, 222.0, 28.0, 38.0, 12.0, C_CHARCOAL, 1.0);
        s.rect(45.0, 240.0, 28.0, 20.0, 0.0, C_CHARCOAL, 1.0);
        s.rect(45.0, 210.0, 28.0, 9.0, 2.0, C_GOLD, 0.95);
        s.text_c("HOME", 59.0, 214.5, 6.8, C_BROWN_DARK, 1.0);

        // Cute food bowl beside doghouse
        s.poly(&[(100.0, 262.0), (118.0, 262.0), (115.0, 255.0), (103.0, 255.0)], C_RED, 0.95);
        s.ellipse(109.0, 255.0, 6.0, 1.8, C_BROWN, 0.9);
    }

    fn draw_sign(&self, s: &mut Screen) {
        let sx = 246.0;
        let sy = 70.0;
        // Hanging strings
        s.line(sx - 44.0, 38.0, sx - 44.0, sy - 20.0, 0.7, C_GRAY_DARK, 0.8);
        s.line(sx + 44.0, 38.0, sx + 44.0, sy - 20.0, 0.7, C_GRAY_DARK, 0.8);

        let is_suffer = self.s.level == 4 && self.s.phase == PHASE_ACTIVE;
        let is_sad = self.s.phase == PHASE_SHOT;
        let bg = if is_sad {
            C_ROSE
        } else if is_suffer {
            C_CHARCOAL
        } else {
            C_WHITE
        };
        let border = if is_sad { C_RED } else { C_BROWN };
        s.shadow(sx - 66.0, sy - 21.0, 132.0, 44.0, 6.0, 3.5, C_BROWN_DARK, 0.18);
        s.rect(sx - 66.0, sy - 21.0, 132.0, 44.0, 6.0, bg, 0.96);
        s.rect_outline(sx - 66.0, sy - 21.0, 132.0, 44.0, 6.0, 1.3, border, 0.95);

        if is_sad {
            s.text_c("BAD HUMAN!", sx, sy - 6.0, 10.5, C_WHITE, 1.0);
            s.text_c("DON'T MOVE OR CLICK", sx, sy + 9.5, 7.6, C_PEACH, 1.0);
        } else if is_suffer {
            s.text_c("SUFFER!", sx, sy - 5.0, 12.0, C_RED, 1.0);
            s.text_c("KEEP HANDS STILL", sx, sy + 10.0, 7.8, C_PEACH, 0.95);
        } else {
            s.text_c("DON'T SHOOT", sx, sy - 7.0, 9.5, C_BROWN_DARK, 1.0);
            s.text_c("THE PUPPY!", sx, sy + 7.5, 10.5, C_RED, 1.0);
        }
    }

    fn draw_turret(&self, s: &mut Screen) {
        let gx = self.s.gun_x;
        let gy = GUN_Y;

        // Ceiling mounting rail
        s.rect(260.0, 0.0, 240.0, 7.0, 0.0, C_GRAY_DARK, 1.0);
        s.rect(gx - 18.0, 6.0, 36.0, 7.0, 2.0, C_CHARCOAL, 1.0);

        // Aim angle toward puppy
        let tx = self.s.puppy_x;
        let ty = self.s.puppy_y - 12.0 * self.s.puppy_scale;
        let ang = if self.s.phase == PHASE_ACTIVE || self.s.phase == PHASE_SHOT {
            (ty - gy).atan2(tx - gx)
        } else {
            PI * 0.5
        };

        let xf = Transform::trs(gx, gy, ang, 1.0, 1.0);
        let barrel = [(0.0, -3.5), (22.0, -2.5), (22.0, 2.5), (0.0, 3.5)];
        s.fill_poly_xf(&barrel, &xf, C_CHARCOAL, 1.0);
        let muzzle = xf.apply(22.0, 0.0);
        s.disc(muzzle.0, muzzle.1, 3.0, C_GRAY_LIGHT, 1.0);

        // Turret dome housing
        s.disc(gx, gy, 11.5, C_GRAY_MID, 1.0);
        s.disc(gx, gy, 8.0, C_CHARCOAL, 1.0);
        s.ring(gx, gy, 11.5, 1.2, C_BLACK, 0.85);

        let blink = (self.idle_phase * 5.5).sin() > 0.0;
        let led_c = if self.s.phase == PHASE_ACTIVE || self.s.phase == PHASE_SHOT {
            if blink {
                C_RED
            } else {
                C_ROSE
            }
        } else {
            C_GREEN
        };
        s.disc(gx, gy, 3.4, led_c, 1.0);

        // Faint targeting sight when armed
        if self.s.phase == PHASE_ACTIVE && self.s.level != 9 {
            s.line(muzzle.0, muzzle.1, tx, ty, 0.45, C_RED, 0.30);
            s.ring(tx, ty, 7.0 + (self.idle_phase * 4.0).sin() * 1.2, 0.65, C_RED, 0.42);
        }

        // Blazing laser shot in PHASE_SHOT
        if self.s.phase == PHASE_SHOT && self.s.phase_ms > SHOT_DURATION_MS - 420 {
            let t = ((self.s.phase_ms - (SHOT_DURATION_MS - 420)) as f32 / 420.0).clamp(0.0, 1.0);
            s.line(muzzle.0, muzzle.1, self.s.shot_x, self.s.shot_y, 3.8 * t + 1.0, C_RED, 0.9 * t);
            s.line(muzzle.0, muzzle.1, self.s.shot_x, self.s.shot_y, 1.4 * t + 0.4, C_WHITE, 0.95 * t);
            s.disc_grad(self.s.shot_x, self.s.shot_y, 18.0 * t + 4.0, C_WHITE, C_RED, 0.85 * t, 0.0);
        }
    }

    fn draw_puppy_sprite(
        &self,
        s: &mut Screen,
        cx: f32,
        ground_y: f32,
        scale: f32,
        walk_phase: f32,
        alpha: f32,
        sleeping: bool,
        shocked: bool,
        dream_tint: bool,
        won: bool,
    ) {
        let moving =
            !sleeping && !shocked && self.s.phase == PHASE_ACTIVE && self.s.wait_ms == 0 && self.s.hesit_ms == 0;
        let stride = if moving { walk_phase.sin() } else { 0.0 };
        let bob = if moving { walk_phase.cos().abs() * -2.2 } else { 0.0 };
        let tilt = if shocked {
            0.28
        } else if self.s.hesit_ms > 0 {
            -0.08
        } else if moving {
            stride * 0.04
        } else {
            0.0
        };

        let coat = if dream_tint { C_DREAM_TINT } else { C_PEACH };
        let warm = if dream_tint { mix(C_DREAM_TINT, C_WHITE, 0.35) } else { C_FUR_WARM };
        let ear_c = if dream_tint { mix(C_DREAM_TINT, C_CHARCOAL, 0.45) } else { C_BROWN };

        // Ground shadow
        s.ellipse(cx, ground_y + 2.0, 19.0 * scale, 4.5 * scale, C_BROWN_DARK, 0.25 * alpha);

        // Curled sleeping pose (Level 14)
        if sleeping {
            let xf = Transform::trs(cx, ground_y - 7.0 * scale, 0.0, scale, scale);
            let body = [(-15.0, -4.0), (-4.0, -9.0), (11.0, -8.0), (16.0, 1.0), (12.0, 8.0), (-12.0, 8.0)];
            s.fill_poly_xf(&body, &xf, coat, alpha);
            s.polyline_xf(&body, true, &xf, 0.85, ear_c, 0.9 * alpha);
            let head = xf.apply(-10.0, -1.0);
            s.disc(head.0, head.1, 8.2 * scale, warm, alpha);
            s.ring(head.0, head.1, 8.2 * scale, 0.85 * scale, ear_c, 0.9 * alpha);
            let ear = xf.apply(-7.0, -3.5);
            s.ellipse(ear.0, ear.1, 4.5 * scale, 3.0 * scale, ear_c, alpha);
            // Closed sleeping eyelid arc
            s.arc(
                head.0 - 2.5 * scale,
                head.1 - 1.0 * scale,
                2.5 * scale,
                0.15,
                PI - 0.15,
                0.7 * scale,
                C_CHARCOAL,
                alpha,
            );
            return;
        }

        let xf = Transform::trs(cx, ground_y - 14.0 * scale + bob * scale, tilt, scale, scale);

        // Wagging tail (on right, since puppy faces left)
        let wag = (self.idle_phase * 8.0).sin() * 4.5;
        let t0 = xf.apply(12.0, -3.0);
        let t1 = xf.apply(20.0, -10.0 + wag * 0.5);
        let t2 = xf.apply(22.0, -14.0 + wag);
        s.line(t0.0, t0.1, t1.0, t1.1, 2.2 * scale, ear_c, alpha);
        s.line(t1.0, t1.1, t2.0, t2.1, 1.8 * scale, coat, alpha);

        // Back legs
        let leg_a = stride * 5.0;
        let leg_b = -stride * 5.0;
        for (lx, off) in [(9.0, leg_b), (-7.0, leg_a)] {
            let hip = xf.apply(lx, 5.0);
            let paw = xf.apply(lx + off, 13.0);
            s.line(hip.0, hip.1, paw.0, paw.1, 2.6 * scale, warm, alpha);
            s.disc(paw.0, paw.1, 2.8 * scale, warm, alpha);
        }

        // Torso
        let torso = [(-11.0, -6.0), (10.0, -6.5), (15.0, -1.0), (13.0, 6.5), (-10.0, 6.5), (-13.0, 0.5)];
        s.fill_poly_xf(&torso, &xf, coat, alpha);
        // Cute brown saddle spot
        let spot = [(1.0, -6.2), (8.5, -5.8), (9.5, -0.5), (2.5, -0.5)];
        s.fill_poly_xf(&spot, &xf, ear_c, 0.85 * alpha);
        s.polyline_xf(&torso, true, &xf, 0.8 * scale, ear_c, 0.9 * alpha);

        // Front legs
        for (lx, off) in [(7.0, leg_a), (-9.0, leg_b)] {
            let hip = xf.apply(lx, 5.5);
            let paw = xf.apply(lx + off, 13.2);
            s.line(hip.0, hip.1, paw.0, paw.1, 2.7 * scale, coat, alpha);
            s.disc(paw.0, paw.1, 2.9 * scale, coat, alpha);
        }

        // Red collar + gold tag
        let (ca, cb) = (xf.apply(-11.0, -5.5), xf.apply(-6.0, 3.5));
        s.line(ca.0, ca.1, cb.0, cb.1, 1.8 * scale, C_RED, alpha);
        let tag = xf.apply(-9.5, 4.2);
        s.disc(tag.0, tag.1, 2.1 * scale, C_GOLD, alpha);

        // Head (facing left)
        let hc = xf.apply(-12.0, -8.5);
        s.disc(hc.0, hc.1, 9.5 * scale, coat, alpha);
        s.ring(hc.0, hc.1, 9.5 * scale, 0.8 * scale, ear_c, 0.9 * alpha);

        // Snout + nose
        let snout = xf.apply(-20.0, -6.8);
        s.ellipse(snout.0, snout.1, 5.0 * scale, 3.8 * scale, warm, alpha);
        let nose = xf.apply(-23.8, -8.0);
        s.disc(nose.0, nose.1, 2.3 * scale, C_BROWN_DARK, alpha);

        // Floppy ear on back of head
        let ear_bob = if moving { walk_phase.sin() * 1.4 } else { 0.0 };
        let ear = [(-7.0, -13.0), (-1.5, -11.5), (0.0, -1.5 + ear_bob), (-6.5, -2.0 + ear_bob)];
        s.fill_poly_xf(&ear, &xf, ear_c, alpha);

        // Eye(s)
        let eye = xf.apply(-15.5, -10.8);
        if shocked {
            s.disc(eye.0, eye.1, 3.0 * scale, C_WHITE, alpha);
            s.ring(eye.0, eye.1, 3.0 * scale, 0.7 * scale, C_CHARCOAL, alpha);
            s.disc(eye.0, eye.1, 1.1 * scale, C_BLACK, alpha);
            // Floating dizzy star or halo on 3rd strike
            if self.s.over != 0 && self.s.won == 0 {
                let halo = xf.apply(-11.0, -24.0);
                s.ellipse(halo.0, halo.1, 7.5 * scale, 2.2 * scale, C_GOLD, 0.95);
            }
        } else {
            s.disc(eye.0, eye.1, 2.1 * scale, C_BLACK, alpha);
            s.disc(eye.0 - 0.6 * scale, eye.1 - 0.6 * scale, 0.7 * scale, C_WHITE, alpha);
        }

        // Boss puppy crown on Level 15 or victory
        if self.s.level == 14 || won {
            let crown = [(-17.0, -17.0), (-15.0, -23.0), (-12.0, -19.0), (-9.0, -23.0), (-7.0, -17.0)];
            s.fill_poly_xf(&crown, &xf, C_GOLD, alpha);
            s.polyline_xf(&crown, true, &xf, 0.6 * scale, C_BROWN_DARK, alpha);
        }
    }

    fn draw_ball(&self, s: &mut Screen, x: f32, y: f32, r: f32) {
        s.disc(x, y, r, C_RED, 1.0);
        let a0 = self.s.ball_rot;
        s.sector(x, y, r - 0.5, a0, a0 + PI * 0.65, C_WHITE, 0.85);
        s.sector(x, y, r - 0.5, a0 + PI, a0 + PI * 1.65, C_GOLD, 0.85);
        s.ring(x, y, r, 0.9, C_BROWN_DARK, 0.9);
        s.disc(x - r * 0.3, y - r * 0.3, r * 0.22, C_WHITE, 0.7);
    }

    fn draw_decoys(&self, s: &mut Screen) {
        // Level 3: Fake Popup Ad (`Popup._x = 94`)
        if self.s.level == 2 && self.s.phase == PHASE_ACTIVE {
            let px = 94.0;
            let py = 86.0;
            let pw = 224.0;
            let ph = 92.0;
            s.shadow(px, py, pw, ph, 7.0, 5.0, C_BLACK, 0.28);
            s.rect(px, py, pw, ph, 7.0, C_WHITE, 0.98);
            s.rect_outline(px, py, pw, ph, 7.0, 1.2, C_GRAY_MID, 0.95);
            // Title bar + fake red [X] close button
            s.rect(px + 2.0, py + 2.0, pw - 4.0, 22.0, 5.0, C_BLUE_PIECE, 0.95);
            s.text("IMPORTANT MESSAGE!", px + 10.0, py + 13.0, 9.0, C_WHITE, 1.0);
            s.rect(px + pw - 22.0, py + 5.0, 16.0, 16.0, 3.0, C_RED, 1.0);
            s.text_c("X", px + pw - 14.0, py + 13.0, 9.5, C_WHITE, 1.0);
            let msg = POPUP_TEXTS[(self.s.popup_idx as usize) % POPUP_TEXTS.len()];
            let sz = s.fit_size(msg, 9.2, pw - 20.0);
            s.text_c(msg, px + pw * 0.5, py + 48.0, sz, C_CHARCOAL, 1.0);
            // Fake "OK / CLOSE" button
            s.rect(px + pw * 0.5 - 38.0, py + 64.0, 76.0, 20.0, 4.0, C_PANEL_LT, 1.0);
            s.rect_outline(px + pw * 0.5 - 38.0, py + 64.0, 76.0, 20.0, 4.0, 0.9, C_GRAY_DARK, 0.9);
            s.text_c("CLOSE AD", px + pw * 0.5, py + 74.0, 8.2, C_CHARCOAL, 1.0);
        }

        // Level 8: Fake Skip Level button (`SkipButton`)
        if self.s.level == 7 && self.s.phase == PHASE_ACTIVE {
            let bx = 188.0;
            let by = 130.0;
            s.shadow(bx, by, 124.0, 32.0, 6.0, 4.0, C_BLACK, 0.22);
            s.rect_grad(bx, by, 124.0, 32.0, 6.0, C_GOLD, C_FUR_WARM, 0.96);
            s.rect_outline(bx, by, 124.0, 32.0, 6.0, 1.1, C_BROWN_DARK, 0.9);
            s.text_c("SKIP LEVEL >>", bx + 62.0, by + 16.0, 9.8, C_BROWN_DARK, 1.0);
        }

        // Level 9: Nail on floor + Hammer following pointer (`Hammer`)
        if self.s.level == 8 && self.s.phase == PHASE_ACTIVE {
            // Nail sticking out of floorboard
            s.line(250.0, 246.0, 250.0, 260.0, 1.3, C_GRAY_LIGHT, 1.0);
            s.rect(244.0, 244.0, 12.0, 3.0, 1.0, C_GRAY_DARK, 1.0);
            s.text_c("HAMMER NAIL?", 250.0, 232.0, 8.0, C_ROSE_DARK, 0.85);
            // Hammer at pointer
            let (hx, hy) = (self.s.ptr_x.clamp(20.0, STAGE_W - 20.0), self.s.ptr_y.clamp(40.0, STAGE_H - 20.0));
            s.line(hx, hy, hx + 16.0, hy + 18.0, 2.4, C_BROWN, 0.95);
            s.rect_turned(hx - 2.0, hy - 3.0, 20.0, 9.0, 2.0, -0.5, C_GRAY_DARK, 0.98);
        }

        // Level 11: "OUT OF ORDER" tag near parked turret
        if self.s.level == 10 && self.s.phase == PHASE_ACTIVE {
            s.rect(300.0, 12.0, 88.0, 20.0, 4.0, C_PANEL_LT, 0.9);
            s.rect_outline(300.0, 12.0, 88.0, 20.0, 4.0, 0.8, C_GRAY_MID, 0.9);
            s.text_c("GUN OFFLINE?", 344.0, 22.0, 8.0, C_GRAY_DARK, 1.0);
        }

        // Level 13: Countdown display (`Countdown`)
        if self.s.level == 12 && self.s.phase == PHASE_ACTIVE && self.s.countdown_val > 0 {
            s.disc(250.0, 145.0, 28.0, C_WHITE, 0.92);
            s.ring(250.0, 145.0, 28.0, 2.0, C_RED, 0.9);
            let txt = format!("{}", self.s.countdown_val);
            s.text_c(&txt, 250.0, 145.0, 24.0, C_CHARCOAL, 1.0);
        }

        // Level 14: DreamPuppy & DreamPuppy2 phantom decoys
        if self.s.level == 13 && self.s.phase == PHASE_ACTIVE && (self.s.dream_phase == 1 || self.s.dream_phase == 2) {
            if self.s.dream_phase == 1 {
                self.draw_puppy_sprite(
                    s,
                    self.s.dream_x,
                    FLOOR_Y - 38.0,
                    0.95,
                    self.s.walk_phase,
                    0.65,
                    false,
                    false,
                    true,
                    false,
                );
            } else {
                self.draw_puppy_sprite(
                    s,
                    self.s.dream2_x,
                    FLOOR_Y - 26.0,
                    0.95,
                    self.s.walk_phase,
                    0.72,
                    false,
                    false,
                    true,
                    false,
                );
            }
        }

        // On-stage Start Button (visible in PHASE_READY, AND deliberately stuck visible in Level 12!)
        let show_on_stage_start = self.s.phase == PHASE_READY || (self.s.level == 11 && self.s.phase == PHASE_ACTIVE);
        if show_on_stage_start && self.s.over == 0 {
            let r = Self::start_btn_rect();
            let hov = self.hover_start && self.s.phase == PHASE_READY;
            let fill = if hov { mix(C_WHITE, C_GREEN, 0.18) } else { C_GREEN };
            s.shadow(r.x, r.y, r.w, r.h, 8.0, 4.0, C_BROWN_DARK, 0.25);
            s.rect_grad(r.x, r.y, r.w, r.h, 8.0, mix(C_WHITE, fill, 0.16), fill, 1.0);
            s.rect_outline(r.x, r.y, r.w, r.h, 8.0, 1.2, C_WHITE, 0.8);
            let label = format!("START LEVEL {}", self.s.level + 1);
            s.text_c(&label, r.x + r.w * 0.5, r.y + r.h * 0.5, 11.5, C_WHITE, 1.0);
        }
    }

    fn draw_blackout(&self, s: &mut Screen) {
        if self.s.level != 9 || self.s.phase != PHASE_ACTIVE {
            return;
        }
        // Brief flicker right at blackout start (mirrors DefineSprite_142 alpha flicker 70->90->100)
        let alpha = if self.s.level_ms < 220 {
            0.72
        } else if self.s.level_ms < 420 {
            0.88
        } else {
            0.94
        };
        let (vx0, _, vx1, vy1) = s.visible();
        s.rect(vx0, 38.0, vx1 - vx0, (vy1 - 38.0).max(STAGE_H - 38.0), 0.0, C_BLACKOUT, alpha);
        // Tiny dim eye glint on puppy in the dark so player still sees subtle life
        s.disc(self.s.puppy_x - 15.0, self.s.puppy_y - 24.0, 1.6, C_PEACH, 0.25);
        s.text_c("LIGHTS OUT! STAY STILL...", 250.0, 146.0, 10.5, C_GRAY_MID, 0.45);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar (compact pill left of turret at x=309.4)
        s.rect(8.0, 6.0, 266.0, 26.0, 6.0, C_CHARCOAL, 0.88);
        s.rect_outline(8.0, 6.0, 266.0, 26.0, 6.0, 0.9, C_GRAY_MID, 0.8);
        let lvl_str = format!("LVL {}/{}", self.s.level + 1, NUM_LEVELS);
        let time_str = wg::clock(self.s.elapsed_ms);
        s.text(&lvl_str, 16.0, 19.0, 10.5, C_WHITE, 1.0);
        s.text(&time_str, 88.0, 19.0, 10.5, C_GOLD, 1.0);

        // 3 Alert / Strike pips
        s.text("ALERTS", 136.0, 19.0, 8.5, C_GRAY_LIGHT, 0.95);
        for i in 0..MAX_ALERTS {
            let px = 192.0 + i as f32 * 16.0;
            let hit = i < self.s.alerts;
            s.disc(px, 19.0, 5.2, if hit { C_RED } else { C_GRAY_DARK }, 1.0);
            s.ring(px, 19.0, 5.2, 0.8, if hit { C_WHITE } else { C_GRAY_MID }, 0.85);
        }

        let row = Self::controls_row();
        row.draw(
            s,
            self.hover_icon,
            |icon| match icon {
                Icon::Go => self.s.phase == PHASE_READY && self.s.over == 0,
                Icon::Restart => true,
                _ => false,
            },
            HUD_RIGHT,
        );

        // Subtitle strip in ready / active state
        if self.s.over == 0 {
            let (msg, col) = match self.s.phase {
                PHASE_READY => ("CLICK START OR PRESS SPACE — THEN DON'T MOVE!", C_BROWN_DARK),
                PHASE_ACTIVE => (self.level_hint(), C_RED),
                PHASE_SHOT => ("HANDS OFF MOUSE & KEYS!", C_RED),
                _ => ("SAFE AT HOME!", C_GREEN),
            };
            s.text_c(msg, 250.0, 286.0, 9.5, col, 0.95);
        } else {
            let (banner, col) = if self.s.won != 0 {
                ("CONGRATULATIONS! YOU DIDN'T SHOOT THE PUPPY!", C_GREEN)
            } else {
                ("GAME OVER — YOU SHOT THE PUPPY! PRESS R", C_RED)
            };
            s.rect(62.0, 276.0, 376.0, 24.0, 6.0, C_CHARCOAL, 0.9);
            s.rect_outline(62.0, 276.0, 376.0, 24.0, 6.0, 1.0, col, 0.95);
            s.text_c(banner, 250.0, 288.0, 10.0, C_WHITE, 1.0);
        }

        // Portrait framing above/below stage
        if vy0 < -28.0 {
            s.rect(vx0, vy0, vx1 - vx0, -vy0, 0.0, C_CREAM_BG, 1.0);
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_BROWN_DARK, 0.5);
            s.text_c("DON'T SHOOT THE PUPPY", STAGE_W * 0.5, -24.0, 14.0, C_BROWN_DARK, 0.95);
        }
        if vy1 > STAGE_H + 30.0 {
            s.rect(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 74.0, 10.0, C_CHARCOAL, 0.9);
            s.rect_outline(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 74.0, 10.0, 1.0, C_GOLD, 0.8);
            s.text_c(self.level_hint(), STAGE_W * 0.5, STAGE_H + 44.0, 11.5, C_GOLD, 1.0);
            let sub = if self.s.phase == PHASE_ACTIVE {
                "DO NOT MOVE CURSOR OR TOUCH SCREEN!"
            } else {
                "TAP START / GO — KEEP HANDS STILL UNTIL HOME"
            };
            s.text_c(sub, STAGE_W * 0.5, STAGE_H + 66.0, 9.5, C_WHITE, 0.95);
            let st = format!("SCORE {}   BEST {}", self.s.score, self.best());
            s.text_c(&st, STAGE_W * 0.5, STAGE_H + 84.0, 9.0, C_PEACH, 0.9);
        }
    }
}

impl Game for DontShootPuppy {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = DontShootPuppy {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            idle_phase: 0.0,
            hover_icon: None,
            hover_start: false,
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
        let opt = [self.s.opt[0].clamp(0, NUM_LEVELS - 1)];
        let best = self.s.best;
        self.s = Save { version: SAVE_VERSION, opt, rng: Rng::new(seed), best, reached: opt[0], ..Save::default() };
        self.setup_level_ready(opt[0]);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.idle_phase = 0.0;
        self.hover_icon = None;
        self.hover_start = false;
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
        self.idle_phase = (self.idle_phase + dt_s * 3.0) % TAU;

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_GAMEOVER | wg::EV_WIN } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        match self.s.phase {
            PHASE_READY => {
                if (input.pressed & wg::A) != 0 {
                    self.begin_level_walk();
                    return wg::EV_BLIP;
                }
                0
            }
            PHASE_ACTIVE => {
                if (input.pressed & (wg::DIRS | wg::A | wg::B)) != 0 {
                    return self.trigger_shot();
                }
                self.step_active(dt_ms)
            }
            PHASE_SHOT => {
                let elapsed = SHOT_DURATION_MS - self.s.phase_ms;
                let skip = elapsed >= SKIP_GRACE_MS && (input.pressed & wg::A) != 0;
                self.s.phase_ms = if skip { 0 } else { (self.s.phase_ms - dt_ms).max(0) };
                if self.s.phase_ms == 0 {
                    let cur_lvl = self.s.level;
                    self.setup_level_ready(cur_lvl);
                }
                0
            }
            PHASE_CLEAR => {
                let elapsed = CLEAR_DURATION_MS - self.s.phase_ms;
                let skip = elapsed >= SKIP_GRACE_MS && (input.pressed & wg::A) != 0;
                self.s.phase_ms = if skip { 0 } else { (self.s.phase_ms - dt_ms).max(0) };
                if self.s.phase_ms == 0 {
                    let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                    self.setup_level_ready(next_lvl);
                }
                0
            }
            _ => 0,
        }
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_start = p.inside && Self::start_btn_rect().contains(p.x, p.y);
        if p.inside {
            self.s.ptr_x = p.x;
            self.s.ptr_y = p.y;
        }

        if p.pressed & wg::M_LEFT != 0 && self.hover_icon == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if self.s.over != 0 {
            return 0;
        }

        match self.s.phase {
            PHASE_READY => {
                if p.inside {
                    self.s.last_ptr_x = p.x;
                    self.s.last_ptr_y = p.y;
                    self.s.ptr_valid = 1;
                }
                if p.pressed & wg::M_LEFT != 0 {
                    self.s.ignore_release = 1;
                    self.begin_level_walk();
                    return wg::EV_BLIP;
                }
                0
            }
            PHASE_ACTIVE => {
                if self.s.ignore_release != 0 && ((p.released & wg::M_LEFT) != 0 || (p.held & wg::M_LEFT) == 0) {
                    self.s.ignore_release = 0;
                }
                if !p.inside {
                    return 0;
                }
                let clicked = (p.pressed & (wg::M_LEFT | wg::M_RIGHT | wg::M_MIDDLE)) != 0;
                if clicked && self.hover_icon.is_none() {
                    self.s.last_ptr_x = p.x;
                    self.s.last_ptr_y = p.y;
                    self.s.ptr_valid = 1;
                    return self.trigger_shot();
                }
                if self.s.ptr_valid == 0 {
                    self.s.last_ptr_x = p.x;
                    self.s.last_ptr_y = p.y;
                    self.s.ptr_valid = 1;
                    return 0;
                }
                let moved = (p.x - self.s.last_ptr_x).hypot(p.y - self.s.last_ptr_y);
                self.s.last_ptr_x = p.x;
                self.s.last_ptr_y = p.y;
                if moved > POINTER_MOVE_THRESH {
                    return self.trigger_shot();
                }
                0
            }
            PHASE_SHOT | PHASE_CLEAR => {
                if p.inside {
                    self.s.last_ptr_x = p.x;
                    self.s.last_ptr_y = p.y;
                    self.s.ptr_valid = 1;
                }
                let total = if self.s.phase == PHASE_SHOT { SHOT_DURATION_MS } else { CLEAR_DURATION_MS };
                if p.pressed & wg::M_LEFT != 0
                    && self.hover_icon.is_none()
                    && (total - self.s.phase_ms) >= SKIP_GRACE_MS
                {
                    self.s.phase_ms = 0;
                    if self.s.phase == PHASE_SHOT {
                        let cur = self.s.level;
                        self.setup_level_ready(cur);
                    } else {
                        let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                        self.setup_level_ready(next_lvl);
                    }
                    return wg::EV_BLIP;
                }
                0
            }
            _ => 0,
        }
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
            self.draw_room_bg(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_sign(s);
            self.draw_decoys(s);

            let sleeping = self.s.level == 13
                && self.s.phase == PHASE_ACTIVE
                && (self.s.dream_phase == 1 || self.s.dream_phase == 2);
            let shocked = self.s.phase == PHASE_SHOT;
            let won = self.s.won != 0;

            if (self.s.level == 5 || self.s.level == 6) && self.s.phase != PHASE_SHOT {
                let bx = self.s.puppy_x - 20.0;
                let by = self.s.puppy_y - 4.0;
                self.draw_ball(s, bx, by, 10.5);
            }

            if self.s.phase != PHASE_CLEAR || self.s.won != 0 {
                self.draw_puppy_sprite(
                    s,
                    self.s.puppy_x,
                    self.s.puppy_y,
                    self.s.puppy_scale,
                    self.s.walk_phase,
                    1.0,
                    sleeping,
                    shocked,
                    false,
                    won,
                );
            }

            self.draw_turret(s);
            self.draw_blackout(s);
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
            Some(Icon::Go) => 1u8,
            Some(Icon::Restart) => 2u8,
            _ => 0u8,
        };
        h = hash(h, &[hov, self.hover_start as u8]);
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
            0 => self.s.level + 1,
            1 => self.s.alerts as i32,
            2 => self.s.elapsed_ms,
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
        if self.s.phase > PHASE_CLEAR
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.alerts > MAX_ALERTS
            || (self.s.alerts >= MAX_ALERTS && self.s.over == 0)
            || self.s.elapsed_ms < 0
            || self.s.phase_ms < 0
            || self.s.phase_ms > 5000
            || self.s.wait_ms < 0
            || self.s.wait_ms > 20000
            || self.s.level_ms < 0
            || self.s.hesit_ms < 0
            || self.s.hesit_ms > 5000
            || self.s.hesit_cd_ms < -1000
            || self.s.hesit_cd_ms > 5000
            || self.s.dream_done > 1
            || self.s.dream_phase > 3
            || self.s.popup_idx >= POPUP_TEXTS.len() as u32
            || self.s.countdown_val < 0
            || self.s.countdown_val > 60
            || self.s.countdown_tick_ms < -1000
            || self.s.countdown_tick_ms > 5000
            || self.s.ignore_release > 1
            || self.s.ptr_valid > 1
        {
            return false;
        }
        let scalars = [
            self.s.last_ptr_x,
            self.s.last_ptr_y,
            self.s.ptr_x,
            self.s.ptr_y,
            self.s.puppy_x,
            self.s.puppy_y,
            self.s.puppy_scale,
            self.s.walk_phase,
            self.s.ball_rot,
            self.s.gun_x,
            self.s.dream_x,
            self.s.dream2_x,
            self.s.shot_x,
            self.s.shot_y,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-200.0..=STAGE_W + 200.0).contains(&self.s.last_ptr_x)
            || !(-200.0..=STAGE_H + 200.0).contains(&self.s.last_ptr_y)
            || !(-200.0..=STAGE_W + 200.0).contains(&self.s.ptr_x)
            || !(-200.0..=STAGE_H + 200.0).contains(&self.s.ptr_y)
            || !(0.0..=STAGE_W + 100.0).contains(&self.s.puppy_x)
            || !(150.0..=300.0).contains(&self.s.puppy_y)
            || !(0.25..=2.0).contains(&self.s.puppy_scale)
            || !(-100.0..=100.0).contains(&self.s.walk_phase)
            || !(-100.0..=100.0).contains(&self.s.ball_rot)
            || !(100.0..=600.0).contains(&self.s.gun_x)
            || !(-100.0..=STAGE_W + 200.0).contains(&self.s.dream_x)
            || !(-100.0..=STAGE_W + 200.0).contains(&self.s.dream2_x)
            || !(-100.0..=STAGE_W + 100.0).contains(&self.s.shot_x)
            || !(-100.0..=STAGE_H + 100.0).contains(&self.s.shot_y)
        {
            return false;
        }

        self.s.ignore_release = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_start = false;
        true
    }
}

wg::game!(DontShootPuppy);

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
    fn init_and_fifteen_level_picker() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for lvl in 0..NUM_LEVELS {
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
    fn stillness_completes_level_and_final_level_wins() {
        let _g = lock_wg();
        // Level 1: arms on A, wait with zero input until doghouse
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);

        // Moving pointer before arming must NOT fire or advance time
        wg_mouse(200, 200, 0);
        wg_mouse(350, 220, 0);
        assert_eq!(wg_frame(0, 50), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);

        // Press A to start walk
        let ev_arm = wg_frame(wg::A as i32, 16);
        assert_eq!(ev_arm, wg::EV_BLIP as i32);

        let mut cleared_ev = 0;
        for _ in 0..220 {
            let ev = wg_frame(0, 50);
            if ev != 0 {
                cleared_ev = ev;
                break;
            }
        }
        assert_eq!(cleared_ev, wg::EV_LEVEL as i32);
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() > 0);
        assert!(wg_score() > 0);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_stat(1), 0);
        assert!(wg_stat(2) > 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Advance past level-clear celebration into Level 2
        for _ in 0..30 {
            wg_frame(0, 50);
        }
        assert_eq!(wg_stat(0), 2);

        // Level 15 (option 14): waiting passively emits EV_LEVEL | EV_WIN | EV_GAMEOVER
        assert_eq!(wg_option(0, 14), 14);
        wg_init(77);
        wg_resize(800, 600);
        assert_eq!(wg_frame(wg::A as i32, 16), wg::EV_BLIP as i32);

        let mut win_ev = 0;
        for _ in 0..450 {
            let ev = wg_frame(0, 100);
            if ev != 0 {
                win_ev = ev;
                break;
            }
        }
        assert_eq!(win_ev, (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_cleared(), 14);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_frame(wg::A as i32, 50), 0);
    }

    #[test]
    fn mouse_and_key_trigger_alerts_and_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        // Place pointer on Start button (250, 146 plan -> ~400, 274 on 800x600)
        // Wait: 500x325 in 800x600 => k = 1.6, ox = 0, oy = 40
        // Start center (250, 146) => (400, 40 + 233.6 = 274)
        wg_mouse(400, 274, 0);
        wg_frame(0, 16);
        wg_mouse(400, 274, 1);
        let arm_ev = wg_frame(0, 16);
        assert_eq!(arm_ev, wg::EV_BLIP as i32);
        // Releasing the start click at the same coordinate must NOT shoot
        wg_mouse(400, 274, 0);
        assert_eq!(wg_frame(0, 16), 0);
        assert_eq!(wg_stat(1), 0);

        // Strike 1: mouse movement > 1.5 plan units fires laser
        wg_mouse(432, 274, 0);
        let ev1 = wg_frame(0, 16);
        assert_eq!(ev1, (wg::EV_HIT | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_over(), 0);

        // Wait past PHASE_SHOT recovery back to PHASE_READY
        for _ in 0..25 {
            assert_eq!(wg_frame(0, 50), 0);
        }

        // Re-arm with A and trigger Strike 2 via directional key
        assert_eq!(wg_frame(wg::A as i32, 16), wg::EV_BLIP as i32);
        let ev2 = wg_frame(wg::RIGHT as i32, 16);
        assert_eq!(ev2, (wg::EV_HIT | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 2);
        assert_eq!(wg_over(), 0);

        // Wait back to PHASE_READY
        for _ in 0..25 {
            assert_eq!(wg_frame(0, 50), 0);
        }

        // Re-arm via top HUD Icon::Go (436, 26 plan -> 698, 82 px on 800x600)
        wg_mouse(698, 82, 1);
        assert_eq!(wg_frame(0, 16), wg::EV_BLIP as i32);
        wg_mouse(698, 82, 0);
        assert_eq!(wg_frame(0, 16), 0);

        // Strike 3 via playfield click emits EV_GAMEOVER | EV_LOSE exactly once
        wg_mouse(400, 300, 1);
        let ev3 = wg_frame(0, 16);
        wg_mouse(400, 300, 0);
        assert_eq!(ev3, (wg::EV_GAMEOVER | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 3);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // Subsequent inputs do not re-emit gameover
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 50), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn special_level_gags_and_mechanics() {
        let _g = lock_wg();

        // Level 7 (opt 6): reverse-roll moves right before turning left
        assert_eq!(wg_option(0, 6), 6);
        wg_init(11);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 50);
        }
        assert!(WG_GAME.get().game.s.puppy_x > PUPPY_START_X, "Level 7 ball should roll backward first");

        // Level 8 (opt 7): puppy starts shrunk to 55%
        assert_eq!(wg_option(0, 7), 7);
        wg_init(12);
        assert!((WG_GAME.get().game.s.puppy_scale - 0.55).abs() < 1e-4);

        // Level 11 (opt 10): turret parked off-stage right
        assert_eq!(wg_option(0, 10), 10);
        wg_init(13);
        assert!(WG_GAME.get().game.s.gun_x > 450.0);

        // Level 12 (opt 11): clicking stuck Start button while active triggers Alert!
        assert_eq!(wg_option(0, 11), 11);
        wg_init(14);
        wg_resize(800, 600);
        assert_eq!(wg_frame(wg::A as i32, 16), wg::EV_BLIP as i32);
        wg_mouse(400, 274, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(400, 274, 0);
        assert_eq!(ev, (wg::EV_HIT | wg::EV_LOSE) as i32);
        assert_eq!(wg_stat(1), 1);

        // Level 14 (opt 13): nap & dream sequence runs before completion
        assert_eq!(wg_option(0, 13), 13);
        wg_init(15);
        wg_frame(wg::A as i32, 16);
        for _ in 0..45 {
            wg_frame(0, 50);
        }
        assert!(WG_GAME.get().game.s.dream_phase >= 1);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2);
        wg_init(303);
        wg_resize(800, 600);

        wg_frame(wg::A as i32, 16);
        for _ in 0..25 {
            wg_frame(0, 50);
        }
        // Trigger 1 alert so alerts & score/state are non-trivial
        wg_frame(wg::LEFT as i32, 16);
        for _ in 0..25 {
            wg_frame(0, 50);
        }
        wg_frame(wg::A as i32, 16);
        for _ in 0..20 {
            wg_frame(0, 50);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_lvl = wg_stat(0);
        let saved_alerts = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_px = WG_GAME.get().game.s.puppy_x;
        assert_eq!(saved_alerts, 1);
        assert!(saved_time > 0);

        for _ in 0..25 {
            wg_frame(0, 50);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(0), saved_lvl);
        assert_eq!(wg_stat(1), saved_alerts);
        assert_eq!(wg_stat(2), saved_time);
        assert!((WG_GAME.get().game.s.puppy_x - saved_px).abs() < 1e-5);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(1), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Trigger an alert, then click Icon::Restart on portrait/landscape and verify reset
        wg_resize(800, 600);
        wg_frame(0, 16);
        wg_frame(wg::UP as i32, 16);
        assert_eq!(wg_stat(1), 1);

        assert!(wg_best(320) >= 320);

        // Click Icon::Restart at (477, 26) plan => (763, 82) px on 800x600
        wg_mouse(763, 82, 1);
        let ev = wg_frame(0, 0);
        wg_mouse(763, 82, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);

        // Trigger alert and reset with 'r' key
        wg_frame(wg::A as i32, 16);
        wg_frame(wg::B as i32, 16);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert!(wg_best(-1) >= 320);
    }
}
