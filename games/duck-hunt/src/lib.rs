//! Duck Hunt — native `wasmgame-wg` port decoded from `duck-hunt.swf`
//! (`flash/decoded/duck-hunt/meta.json`, stage `550x400` @ 12 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `flash/decoded/duck-hunt/meta.json`: `stage_width = 550.0`, `stage_height = 400.0`,
//!   `fps = 12.0`, `frame_count = 355`, `bg_color = "#000000"`, core palette
//!   (`#ff9900`, `#000000`, `#ffffff`, `#666666`, `#ffcc00`, `#ffff00`, `#0099cc`).
//! - `scripts/scripts/frame_1/DoAction.as`, `frame_1/PlaceObject2_10_4/CLIPACTIONRECORD onClipEvent(load).as`,
//!   and `frame_2/DoAction.as`: preloader loop (`ifFrameLoaded(355) { gotoAndStop(3); }`).
//! - `scripts/scripts/frame_3/DoAction.as`, `frame_73/DoAction.as`, `frame_355/DoAction.as`,
//!   `PlaceObject2_20_10`, and `PlaceObject2_20_18` (`CLIPACTIONRECORD onClipEvent(mouseMove)`):
//!   `Mouse.hide(); _root.updateCursor();` syncing custom crosshair `_root.cursor` to `(_xmouse, _ymouse)`.
//! - `scripts/scripts/frame_73/PlaceObject2_42_61/CLIPACTIONRECORD onClipEvent(mouseDown).as`:
//!   mouse click gunshot discharge (`gotoAndPlay(5);`).
//! - `scripts/scripts/DefineButton2_18/BUTTONCONDACTION on(press).as` & `on(release).as`:
//!   score reset (`score = 0`) and play launch (`stopAllSounds(); gotoAndPlay(4);`).
//! - `scripts/scripts/DefineButton2_16/BUTTONCONDACTION on(release).as`:
//!   mode/rules view (`gotoAndStop(355);`).
//! - `scripts/scripts/DefineButton2_31/BUTTONCONDACTION on(release).as` & `_2.as`:
//!   target hit trigger (`_root.score++; gotoAndPlay(5);`).
//! - `scripts/scripts/DefineSprite_35/frame_1..21/DoAction.as`:
//!   4-frame duck wing-flap cycle (`gotoAndPlay(1)` on frame 4) and hit/fall sequence (`stop()` on frame 21).
//! - `scripts/scripts/DefineSprite_42/frame_1..2/DoAction.as` & `DefineSprite_20/frame_1/DoAction.as`:
//!   gunshot muzzle flash sprite and crosshair cursor sprite.
//! - `scripts/scripts/frame_353/DoAction.as`: round-end / game-over hold (`stop();`).
//! - Classic Duck Hunt arcade rules: 2 modes (`Ducks` & `Clay Skeet`), 3 shells per wave,
//!   5 waves x 2 targets = 10 targets per round, pass quota scaling (`6/10` in Round 1 up to
//!   `10/10` in Round 6+), color scoring (`Black 500`, `Blue 1000`, `Red 1500`), `PERFECT +10000`
//!   bonus for 10/10 clears, ~7s fly-away timer, and hunting dog sniff/fetch/laugh sequences.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4448_4E54;
const FLASH_FPS: f32 = 12.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const GRASS_TOP_Y: f32 = 276.0;
const SOIL_TOP_Y: f32 = 316.0;
const HUD_TOP_Y: f32 = 334.0;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 20.0;

const WAVES_PER_ROUND: u32 = 5;
const TARGETS_PER_WAVE: usize = 2;
const TARGETS_PER_ROUND: usize = 10;
const MAX_SHELLS: u32 = 3;

const FLY_AWAY_MS: i32 = 7_000;
const HIT_FREEZE_MS: i32 = 280;
const DOG_INTRO_MS: i32 = 950;
const WAVE_INTERMISSION_MS: i32 = 1_050;
const CLAY_INTERMISSION_MS: i32 = 550;
const ROUND_CLEAR_MS: i32 = 1_300;
const SHOT_FLASH_MS: i32 = 95;
const SKY_FLASH_MS: i32 = 65;

const CROSSHAIR_SPEED: f32 = 330.0;
const DUCK_HIT_RX: f32 = 25.0;
const DUCK_HIT_RY: f32 = 21.0;
const CLAY_GRAVITY: f32 = 205.0;

const PERFECT_BONUS: u32 = 10_000;

// Game phases (u32 for Plain safety)
const PHASE_DOG_INTRO: u32 = 0;
const PHASE_WAVE_ACTIVE: u32 = 1;
const PHASE_WAVE_INTERMISSION: u32 = 2;
const PHASE_ROUND_CLEAR: u32 = 3;
const PHASE_GAMEOVER: u32 = 4;

// Target kinds
const KIND_DUCK: u32 = 0;
const KIND_CLAY: u32 = 1;

// Duck color variants
const COLOR_BLACK: u32 = 0;
const COLOR_BLUE: u32 = 1;
const COLOR_RED: u32 = 2;

// Target states
const TARGET_WAITING: u32 = 0;
const TARGET_ACTIVE: u32 = 1;
const TARGET_HIT_FREEZE: u32 = 2;
const TARGET_FALLING: u32 = 3;
const TARGET_DONE: u32 = 4;

// Round target pip states
const PIP_PENDING: u32 = 0;
const PIP_HIT: u32 = 1;
const PIP_MISS: u32 = 2;

// Dog animation modes
const DOG_NONE: u32 = 0;
const DOG_SNIFF: u32 = 1;
const DOG_HOLD_ONE: u32 = 2;
const DOG_HOLD_TWO: u32 = 3;
const DOG_LAUGH: u32 = 4;
const DOG_CELEBRATE: u32 = 5;

// Palette anchored to `flash/decoded/duck-hunt/meta.json` + classic meadow & Duck Hunt art
const C_SKY_TOP: u32 = hex(0x0099cc);
const C_SKY_MID: u32 = hex(0x3ec0ea);
const C_SKY_HORIZ: u32 = hex(0x9be8ff);
const C_SKEET_TOP: u32 = hex(0x0088bb);
const C_SKEET_HORIZ: u32 = hex(0xcdefff);
const C_FLY_SKY: u32 = hex(0xf2a6b2);
const C_WHITE: u32 = hex(0xffffff);
const C_CLOUD_SHADE: u32 = hex(0xd2eefc);
const C_BLACK: u32 = hex(0x000000);
const C_DARK_GREY: u32 = hex(0x666666);
const C_ORANGE: u32 = hex(0xff9900);
const C_ORANGE_DEEP: u32 = hex(0xe05500);
const C_GOLD: u32 = hex(0xffcc00);
const C_YELLOW: u32 = hex(0xffff00);

const C_HILL_FAR: u32 = hex(0x69c75a);
const C_HILL_MID: u32 = hex(0x47a83c);
const C_GRASS_BRIGHT: u32 = hex(0x6ce336);
const C_GRASS_MID: u32 = hex(0x3cb324);
const C_GRASS_DARK: u32 = hex(0x1f6e15);
const C_TRUNK_MID: u32 = hex(0x7c461f);
const C_TRUNK_DARK: u32 = hex(0x522a0f);
const C_FENCE_LT: u32 = hex(0xc4894d);
const C_FENCE_DK: u32 = hex(0x875628);
const C_SOIL_TOP: u32 = hex(0x8f5224);
const C_SOIL_BOT: u32 = hex(0x572d10);
const C_TRAP_WALL: u32 = hex(0x4d5e3b);
const C_TRAP_ROOF: u32 = hex(0x6f8255);

// Duck plumages
const C_MALLARD_HEAD: u32 = hex(0x147a47);
const C_MALLARD_HEAD_HI: u32 = hex(0x22b36a);
const C_MALLARD_CHEST: u32 = hex(0x8f4320);
const C_MALLARD_WING: u32 = hex(0x282d38);
const C_MALLARD_WING_LT: u32 = hex(0x4b5566);

const C_BLUE_HEAD: u32 = hex(0x14337a);
const C_BLUE_BODY: u32 = hex(0x2468e6);
const C_BLUE_WING_LT: u32 = hex(0x6bb0ff);
const C_BLUE_CHEST: u32 = hex(0xdbeafe);

const C_RED_HEAD: u32 = hex(0xc81e1e);
const C_RED_BODY: u32 = hex(0xf04438);
const C_RED_BACK: u32 = hex(0x7a1212);
const C_RED_CHEST: u32 = hex(0xf5cfa0);

// Dog colors
const C_DOG_FUR: u32 = hex(0xd98434);
const C_DOG_FUR_LT: u32 = hex(0xf5cfa0);
const C_DOG_EAR: u32 = hex(0x854114);
const C_DOG_COLLAR: u32 = hex(0xd92626);

// HUD colors
const C_HUD_BG: u32 = hex(0x0b1017);
const C_HUD_BOX: u32 = hex(0x121924);
const C_HUD_BORDER: u32 = hex(0x58aa3a);
const C_HUD_CYAN: u32 = hex(0x68c4ff);
const C_SHELL_RED: u32 = hex(0xde2821);
const C_PIP_HIT: u32 = hex(0xff2e2e);
const C_PIP_MISS: u32 = hex(0x4a5260);
const C_PIP_WAIT: u32 = hex(0xf0f4f8);
const C_QUOTA_OK: u32 = hex(0x36d658);
const C_RETICLE_RED: u32 = hex(0xff2828);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Target {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub scale: f32,
    pub depth: f32,
    pub spin: f32,
    pub flap_phase: f32,
    pub kind: u32,
    pub color: u32,
    pub state: u32,
    pub pip_idx: u32,
    pub facing: u32,
    pub state_ms: i32,
    pub flap_ms: i32,
    pub turn_ms: i32,
}
unsafe impl Plain for Target {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub round: u32,
    pub wave: u32,
    pub shells: u32,
    pub total_hits: u32,
    pub shots_fired: u32,
    pub wave_hits: u32,
    pub phase: u32,
    pub over: u32,
    pub gameover_emitted: u32,
    pub fly_away: u32,
    pub dog_mode: u32,
    pub perfect_awarded: u32,
    pub elapsed_ms: i32,
    pub phase_ms: i32,
    pub wave_ms: i32,
    pub shot_flash_ms: i32,
    pub sky_flash_ms: i32,
    pub crosshair_x: f32,
    pub crosshair_y: f32,
    pub flash_x: f32,
    pub flash_y: f32,
    pub dog_x: f32,
    pub dog_y: f32,
    pub round_pips: [u32; TARGETS_PER_ROUND],
    pub targets: [Target; TARGETS_PER_WAVE],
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
            round: 1,
            wave: 0,
            shells: MAX_SHELLS,
            total_hits: 0,
            shots_fired: 0,
            wave_hits: 0,
            phase: PHASE_DOG_INTRO,
            over: 0,
            gameover_emitted: 0,
            fly_away: 0,
            dog_mode: DOG_SNIFF,
            perfect_awarded: 0,
            elapsed_ms: 0,
            phase_ms: 0,
            wave_ms: 0,
            shot_flash_ms: 0,
            sky_flash_ms: 0,
            crosshair_x: STAGE_W * 0.5,
            crosshair_y: 158.0,
            flash_x: STAGE_W * 0.5,
            flash_y: 158.0,
            dog_x: 275.0,
            dog_y: 296.0,
            round_pips: [PIP_PENDING; TARGETS_PER_ROUND],
            targets: [Target::default(); TARGETS_PER_WAVE],
        }
    }
}

pub struct DuckHunt {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    hover_icon: Option<Icon>,
}

impl Default for DuckHunt {
    fn default() -> Self {
        Self::new()
    }
}

impl DuckHunt {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn is_skeet(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn round_quota(round: u32) -> u32 {
        match round {
            0 | 1 => 6,
            2 => 7,
            3 => 8,
            4 | 5 => 9,
            _ => 10,
        }
    }

    fn duck_points(color: u32) -> u32 {
        match color {
            COLOR_BLUE => 1_000,
            COLOR_RED => 1_500,
            _ => 500,
        }
    }

    fn duck_speed_mul(color: u32) -> f32 {
        match color {
            COLOR_BLUE => 1.15,
            COLOR_RED => 1.30,
            _ => 1.0,
        }
    }

    fn accuracy_pct(&self) -> i32 {
        let denom = self.s.shots_fired.max(1);
        ((self.s.total_hits.saturating_mul(100)) / denom).min(100) as i32
    }

    fn roll_duck_color(&mut self) -> u32 {
        let r = self.s.rng.float();
        match self.s.round {
            1 => {
                if r < 0.68 {
                    COLOR_BLACK
                } else if r < 0.90 {
                    COLOR_BLUE
                } else {
                    COLOR_RED
                }
            }
            2 | 3 => {
                if r < 0.45 {
                    COLOR_BLACK
                } else if r < 0.80 {
                    COLOR_BLUE
                } else {
                    COLOR_RED
                }
            }
            _ => {
                if r < 0.25 {
                    COLOR_BLACK
                } else if r < 0.65 {
                    COLOR_BLUE
                } else {
                    COLOR_RED
                }
            }
        }
    }

    fn pick_duck_velocity(&mut self, color: u32, initial_launch: bool) -> (f32, f32) {
        let round_mul = 1.0 + 0.11 * (self.s.round.saturating_sub(1).min(12) as f32);
        let base_spd = 138.0 * round_mul * Self::duck_speed_mul(color) * (0.92 + 0.22 * self.s.rng.float());
        let dir_x = if self.s.rng.below(2) == 0 { 1.0 } else { -1.0 };
        let ang = if initial_launch {
            -(0.38 + self.s.rng.float() * 0.72)
        } else {
            let sign_y = if self.s.rng.below(2) == 0 { -1.0 } else { 1.0 };
            sign_y * (0.24 + self.s.rng.float() * 0.64)
        };
        let vx = dir_x * base_spd * ang.cos();
        let vy = base_spd * ang.sin();
        (vx, vy)
    }

    fn launch_wave(&mut self) {
        self.s.phase = PHASE_WAVE_ACTIVE;
        self.s.phase_ms = 0;
        self.s.wave_ms = 0;
        self.s.shells = MAX_SHELLS;
        self.s.wave_hits = 0;
        self.s.fly_away = 0;
        self.s.dog_mode = DOG_NONE;

        let base_pip = self.s.wave * TARGETS_PER_WAVE as u32;
        if self.is_skeet() {
            let round_mul = 1.0 + 0.09 * (self.s.round.saturating_sub(1).min(12) as f32);
            let left_first = self.s.rng.below(2) == 0;
            for i in 0..TARGETS_PER_WAVE {
                let from_left = if i == 0 { left_first } else { !left_first };
                let x = if from_left { 38.0 } else { STAGE_W - 38.0 };
                let y = GRASS_TOP_Y - 14.0;
                let h_dir = if from_left { 1.0 } else { -1.0 };
                let vx = h_dir * (175.0 + self.s.rng.float() * 58.0) * round_mul;
                let vy = -(242.0 + self.s.rng.float() * 42.0) * round_mul.sqrt();
                let delay_ms = if i == 0 { 0 } else { 320 };
                self.s.targets[i] = Target {
                    x,
                    y,
                    vx,
                    vy,
                    scale: 1.15,
                    depth: 0.0,
                    spin: self.s.rng.float() * TAU,
                    flap_phase: 0.0,
                    kind: KIND_CLAY,
                    color: COLOR_RED,
                    state: if delay_ms == 0 { TARGET_ACTIVE } else { TARGET_WAITING },
                    pip_idx: base_pip + i as u32,
                    facing: if from_left { 1 } else { 0 },
                    state_ms: delay_ms,
                    flap_ms: 0,
                    turn_ms: 0,
                };
            }
            if self.s.wave == 0 {
                let label = format!("ROUND {} - PULL!", self.s.round);
                self.popups.push(&label, STAGE_W * 0.5, 108.0, 14.0, C_GOLD, 950);
            }
        } else {
            let swap = self.s.rng.below(2) == 1;
            for i in 0..TARGETS_PER_WAVE {
                let left_side = (i == 0) ^ swap;
                let x = if left_side { 85.0 + self.s.rng.float() * 145.0 } else { 320.0 + self.s.rng.float() * 145.0 };
                let y = GRASS_TOP_Y - 4.0;
                let color = self.roll_duck_color();
                let (vx, vy) = self.pick_duck_velocity(color, true);
                let turn_ms = 480 + self.s.rng.below(620) as i32;
                self.s.targets[i] = Target {
                    x,
                    y,
                    vx,
                    vy,
                    scale: 1.0,
                    depth: 0.0,
                    spin: 0.0,
                    flap_phase: (i as f32) * 1.4,
                    kind: KIND_DUCK,
                    color,
                    state: TARGET_ACTIVE,
                    pip_idx: base_pip + i as u32,
                    facing: if vx >= 0.0 { 1 } else { 0 },
                    state_ms: 0,
                    flap_ms: (i as i32) * 90,
                    turn_ms,
                };
            }
            if self.s.wave == 0 && self.s.round > 1 {
                let label = format!("ROUND {}", self.s.round);
                self.popups.push(&label, STAGE_W * 0.5, 108.0, 15.0, C_GOLD, 900);
            }
        }
    }

    fn begin_round_one(&mut self) {
        self.s.round = 1;
        self.s.wave = 0;
        self.s.perfect_awarded = 0;
        self.s.round_pips = [PIP_PENDING; TARGETS_PER_ROUND];
        if self.is_skeet() {
            self.launch_wave();
        } else {
            self.s.phase = PHASE_DOG_INTRO;
            self.s.phase_ms = 0;
            self.s.shells = MAX_SHELLS;
            self.s.dog_mode = DOG_SNIFF;
            self.s.dog_x = 74.0;
            self.s.dog_y = 296.0;
            self.s.targets = [Target::default(); TARGETS_PER_WAVE];
        }
    }

    fn spawn_duck_feathers(&mut self, x: f32, y: f32, color: u32) {
        let (c1, c2) = match color {
            COLOR_BLUE => (C_BLUE_BODY, C_BLUE_CHEST),
            COLOR_RED => (C_RED_BODY, C_GOLD),
            _ => (C_MALLARD_HEAD_HI, C_MALLARD_CHEST),
        };
        self.fx.burst(&mut self.s.rng, x, y, 14, 130.0, 3.6, 540, c1, 160.0);
        self.fx.burst(&mut self.s.rng, x, y, 10, 110.0, 2.8, 480, c2, 130.0);
        self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 4.0, 28.0, C_WHITE, 0.9, 240, true);
    }

    fn spawn_clay_shatter(&mut self, x: f32, y: f32, scale: f32) {
        let r = 3.2 * scale.clamp(0.6, 1.2);
        self.fx.burst(&mut self.s.rng, x, y, 16, 185.0, r, 520, C_ORANGE, 240.0);
        self.fx.burst(&mut self.s.rng, x, y, 10, 140.0, r * 0.75, 420, C_GOLD, 210.0);
        self.fx.emit(x, y, 0.0, 0.0, 0.0, 0.0, 3.0, 24.0 * scale, C_WHITE, 0.85, 210, true);
    }

    fn target_hit_test(t: &Target, px: f32, py: f32) -> bool {
        if t.state != TARGET_ACTIVE {
            return false;
        }
        if t.kind == KIND_CLAY {
            let r_vis = 14.5 * t.scale;
            let hit_r = (r_vis + 8.5).max(14.5);
            let dx = px - t.x;
            let dy = py - t.y;
            dx * dx + dy * dy <= hit_r * hit_r
        } else {
            let dx = (px - t.x) / DUCK_HIT_RX;
            let dy = (py - t.y) / DUCK_HIT_RY;
            dx * dx + dy * dy <= 1.0
        }
    }

    fn fire_shot(&mut self) -> u32 {
        if self.s.over != 0 {
            return 0;
        }
        if self.s.phase == PHASE_DOG_INTRO {
            self.launch_wave();
            return wg::EV_BLIP;
        }
        if self.s.phase != PHASE_WAVE_ACTIVE || self.s.shells == 0 {
            return 0;
        }

        self.s.shells -= 1;
        self.s.shots_fired = self.s.shots_fired.saturating_add(1);
        self.s.shot_flash_ms = SHOT_FLASH_MS;
        self.s.sky_flash_ms = SKY_FLASH_MS;
        self.s.flash_x = self.s.crosshair_x;
        self.s.flash_y = self.s.crosshair_y;
        self.shake.trigger(3.2, 110);

        let mut best_idx = None;
        let mut best_d2 = f32::MAX;
        for (i, t) in self.s.targets.iter().enumerate() {
            if Self::target_hit_test(t, self.s.crosshair_x, self.s.crosshair_y) {
                let d2 = (self.s.crosshair_x - t.x).powi(2) + (self.s.crosshair_y - t.y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_idx = Some(i);
                }
            }
        }

        if let Some(idx) = best_idx {
            let t = self.s.targets[idx];
            let pip = t.pip_idx as usize;
            if pip < TARGETS_PER_ROUND {
                self.s.round_pips[pip] = PIP_HIT;
            }
            self.s.total_hits = self.s.total_hits.saturating_add(1);
            self.s.wave_hits = self.s.wave_hits.saturating_add(1);

            let pts = if t.kind == KIND_CLAY {
                if t.scale <= 0.72 {
                    1_500
                } else {
                    1_000
                }
            } else {
                Self::duck_points(t.color)
            };
            self.s.score = self.s.score.saturating_add(pts);
            self.s.best = self.s.best.max(self.s.score);

            let label = format!("+{pts}");
            let pop_col = match pts {
                1_500 => C_YELLOW,
                1_000 => C_GOLD,
                _ => C_WHITE,
            };
            self.popups.push(&label, t.x, (t.y - 20.0).max(28.0), 13.5, pop_col, 780);
            self.shake.trigger(5.2, 180);

            if t.kind == KIND_CLAY {
                self.s.targets[idx].state = TARGET_DONE;
                self.spawn_clay_shatter(t.x, t.y, t.scale);
            } else {
                self.s.targets[idx].state = TARGET_HIT_FREEZE;
                self.s.targets[idx].state_ms = HIT_FREEZE_MS;
                self.s.targets[idx].vx = 0.0;
                self.s.targets[idx].vy = 0.0;
                self.spawn_duck_feathers(t.x, t.y, t.color);
            }
            return wg::EV_HIT;
        }

        // Missed shot feedback
        self.fx.emit(self.s.crosshair_x, self.s.crosshair_y, 0.0, 0.0, 0.0, 0.0, 2.0, 13.0, C_WHITE, 0.65, 140, true);
        if self.s.shells == 0 && !self.is_skeet() {
            self.trigger_fly_away();
        }
        wg::EV_BLIP
    }

    fn trigger_fly_away(&mut self) {
        if self.s.fly_away != 0 {
            return;
        }
        let any_active = self.s.targets.iter().any(|t| t.state == TARGET_ACTIVE);
        if !any_active {
            return;
        }
        self.s.fly_away = 1;
        self.popups.push("FLY AWAY!", STAGE_W * 0.5, 92.0, 15.0, C_WHITE, 1_100);
        for t in &mut self.s.targets {
            if t.state == TARGET_ACTIVE {
                t.vx *= 0.32;
                t.vy = -275.0 - self.s.rng.float() * 40.0;
            }
        }
    }

    fn step_targets(&mut self, dt_ms: i32) {
        let dt = dt_ms as f32 / 1000.0;
        let round_mul = 1.0 + 0.11 * (self.s.round.saturating_sub(1).min(12) as f32);

        if !self.is_skeet() && self.s.fly_away == 0 && self.s.wave_ms >= FLY_AWAY_MS {
            self.trigger_fly_away();
        }

        for i in 0..TARGETS_PER_WAVE {
            let kind = self.s.targets[i].kind;
            let state = self.s.targets[i].state;

            match state {
                TARGET_WAITING => {
                    self.s.targets[i].state_ms -= dt_ms;
                    if self.s.targets[i].state_ms <= 0 {
                        self.s.targets[i].state = TARGET_ACTIVE;
                        self.s.targets[i].state_ms = 0;
                    }
                }
                TARGET_ACTIVE => {
                    if kind == KIND_CLAY {
                        let g = CLAY_GRAVITY * round_mul;
                        self.s.targets[i].vy += g * dt;
                        self.s.targets[i].x += self.s.targets[i].vx * dt;
                        self.s.targets[i].y += self.s.targets[i].vy * dt;
                        self.s.targets[i].depth += 0.58 * dt;
                        self.s.targets[i].scale = (1.15 / (1.0 + self.s.targets[i].depth * 0.72)).clamp(0.42, 1.2);
                        self.s.targets[i].spin = (self.s.targets[i].spin + dt * 14.0) % TAU;

                        let t = self.s.targets[i];
                        if t.y > GRASS_TOP_Y + 24.0 || t.x < -28.0 || t.x > STAGE_W + 28.0 {
                            self.s.targets[i].state = TARGET_DONE;
                            let pip = t.pip_idx as usize;
                            if pip < TARGETS_PER_ROUND {
                                self.s.round_pips[pip] = PIP_MISS;
                            }
                            if t.y > GRASS_TOP_Y + 18.0 && t.x > 10.0 && t.x < STAGE_W - 10.0 {
                                self.fx.burst(
                                    &mut self.s.rng,
                                    t.x,
                                    GRASS_TOP_Y + 10.0,
                                    5,
                                    65.0,
                                    2.5,
                                    320,
                                    C_GRASS_MID,
                                    160.0,
                                );
                            }
                        }
                    } else {
                        self.s.targets[i].flap_ms = (self.s.targets[i].flap_ms + dt_ms) % 333;
                        self.s.targets[i].flap_phase = (self.s.targets[i].flap_phase + dt * FLASH_FPS * 1.4) % TAU;

                        if self.s.fly_away != 0 {
                            self.s.targets[i].vy = (self.s.targets[i].vy - 180.0 * dt).clamp(-390.0, -200.0);
                            self.s.targets[i].x += self.s.targets[i].vx * dt;
                            self.s.targets[i].y += self.s.targets[i].vy * dt;
                            if self.s.targets[i].y < -30.0 {
                                self.s.targets[i].state = TARGET_DONE;
                                let pip = self.s.targets[i].pip_idx as usize;
                                if pip < TARGETS_PER_ROUND {
                                    self.s.round_pips[pip] = PIP_MISS;
                                }
                            }
                        } else {
                            self.s.targets[i].x += self.s.targets[i].vx * dt;
                            self.s.targets[i].y += self.s.targets[i].vy * dt;

                            if self.s.targets[i].x < 28.0 {
                                self.s.targets[i].x = 28.0;
                                self.s.targets[i].vx = self.s.targets[i].vx.abs();
                            } else if self.s.targets[i].x > STAGE_W - 28.0 {
                                self.s.targets[i].x = STAGE_W - 28.0;
                                self.s.targets[i].vx = -self.s.targets[i].vx.abs();
                            }
                            if self.s.targets[i].y < 34.0 {
                                self.s.targets[i].y = 34.0;
                                self.s.targets[i].vy = self.s.targets[i].vy.abs().max(48.0);
                            } else if self.s.wave_ms > 320 && self.s.targets[i].y > GRASS_TOP_Y - 26.0 {
                                self.s.targets[i].y = GRASS_TOP_Y - 26.0;
                                self.s.targets[i].vy = -self.s.targets[i].vy.abs().max(58.0);
                            }
                            self.s.targets[i].facing = if self.s.targets[i].vx >= 0.0 { 1 } else { 0 };

                            self.s.targets[i].turn_ms -= dt_ms;
                            if self.s.targets[i].turn_ms <= 0 {
                                let color = self.s.targets[i].color;
                                let (nvx, nvy) = self.pick_duck_velocity(color, false);
                                self.s.targets[i].vx = nvx;
                                self.s.targets[i].vy = nvy;
                                self.s.targets[i].facing = if nvx >= 0.0 { 1 } else { 0 };
                                self.s.targets[i].turn_ms = 460 + self.s.rng.below(640) as i32;
                            }
                        }
                    }
                }
                TARGET_HIT_FREEZE => {
                    self.s.targets[i].state_ms -= dt_ms;
                    if self.s.targets[i].state_ms <= 0 {
                        self.s.targets[i].state = TARGET_FALLING;
                        self.s.targets[i].state_ms = 0;
                        self.s.targets[i].vy = 115.0;
                        self.s.targets[i].vx = 0.0;
                        self.s.targets[i].spin = 0.0;
                    }
                }
                TARGET_FALLING => {
                    self.s.targets[i].vy = (self.s.targets[i].vy + 520.0 * dt).min(365.0);
                    self.s.targets[i].y += self.s.targets[i].vy * dt;
                    self.s.targets[i].spin = (self.s.targets[i].spin + dt * 15.0) % TAU;
                    self.s.targets[i].x = (self.s.targets[i].x + (self.s.targets[i].spin * 0.5).sin() * 14.0 * dt)
                        .clamp(24.0, STAGE_W - 24.0);
                    if self.s.targets[i].y > GRASS_TOP_Y + 34.0 {
                        self.s.targets[i].state = TARGET_DONE;
                        let gx = self.s.targets[i].x;
                        self.fx.burst(&mut self.s.rng, gx, GRASS_TOP_Y + 4.0, 6, 75.0, 2.8, 360, C_GRASS_BRIGHT, 200.0);
                    }
                }
                _ => {}
            }
        }
    }

    fn finish_wave_intermission(&mut self) -> u32 {
        if self.s.wave + 1 < WAVES_PER_ROUND {
            self.s.wave += 1;
            self.launch_wave();
            return 0;
        }

        let round_hits = self.s.round_pips.iter().filter(|&&p| p == PIP_HIT).count() as u32;
        let quota = Self::round_quota(self.s.round);
        if round_hits >= quota {
            if round_hits == TARGETS_PER_ROUND as u32 {
                self.s.perfect_awarded = 1;
                self.s.score = self.s.score.saturating_add(PERFECT_BONUS);
                self.s.best = self.s.best.max(self.s.score);
                self.popups.push("PERFECT +10000", STAGE_W * 0.5, 114.0, 16.0, C_GOLD, 1_500);
            } else {
                self.s.perfect_awarded = 0;
            }
            self.s.phase = PHASE_ROUND_CLEAR;
            self.s.phase_ms = 0;
            self.s.dog_mode = DOG_CELEBRATE;
            self.s.dog_x = STAGE_W * 0.5;
            self.s.dog_y = GRASS_TOP_Y + 12.0;
            return wg::EV_LEVEL;
        }

        self.s.phase = PHASE_GAMEOVER;
        self.s.phase_ms = 0;
        self.s.over = 1;
        self.s.dog_mode = DOG_LAUGH;
        self.s.dog_x = STAGE_W * 0.5;
        self.s.dog_y = GRASS_TOP_Y + 8.0;
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }
        0
    }

    // ---------- Rendering ----------

    fn draw_background_scene(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let (sky_top, sky_horiz) =
            if self.is_skeet() { (C_SKEET_TOP, C_SKEET_HORIZ) } else { (C_SKY_TOP, C_SKY_HORIZ) };

        // Full-bleed sky & lower meadow soil
        let mid_y = 148.0f32;
        if by0 < mid_y {
            s.rect_grad(bx0, by0, bx1 - bx0, mid_y - by0, 0.0, sky_top, C_SKY_MID, 1.0);
        }
        s.rect_grad(bx0, mid_y, bx1 - bx0, (GRASS_TOP_Y - mid_y).max(1.0), 0.0, C_SKY_MID, sky_horiz, 1.0);
        s.rect(bx0, GRASS_TOP_Y - 4.0, bx1 - bx0, (HUD_TOP_Y - GRASS_TOP_Y + 8.0).max(1.0), 0.0, C_GRASS_MID, 1.0);
        s.rect(bx0, HUD_TOP_Y, bx1 - bx0, (by1 - HUD_TOP_Y).max(1.0), 0.0, C_HUD_BG, 1.0);

        // Soft upper clouds in portrait extra sky
        if by0 < -20.0 {
            for &(cx, cy, r) in &[(130.0, -75.0, 26.0), (410.0, -105.0, 30.0), (260.0, -145.0, 24.0)] {
                if cy + r > by0 - 20.0 {
                    Self::draw_cloud(s, cx, cy, r);
                }
            }
        }

        // Classic stage clouds
        Self::draw_cloud(s, 175.0, 62.0, 22.0);
        Self::draw_cloud(s, 365.0, 48.0, 25.0);
        Self::draw_cloud(s, 478.0, 82.0, 18.0);

        // Distant rolling hills behind meadow
        s.ellipse(150.0, 286.0, 195.0, 56.0, C_HILL_FAR, 1.0);
        s.ellipse(415.0, 288.0, 210.0, 62.0, C_HILL_FAR, 1.0);
        s.ellipse(275.0, 290.0, 240.0, 46.0, C_HILL_MID, 1.0);

        // Classic left-side Duck Hunt oak tree
        s.rect(72.0, 154.0, 28.0, 130.0, 4.0, C_TRUNK_DARK, 1.0);
        s.rect(76.0, 158.0, 18.0, 124.0, 3.0, C_TRUNK_MID, 1.0);
        s.line(86.0, 194.0, 114.0, 160.0, 5.5, C_TRUNK_MID, 1.0);
        s.line(78.0, 188.0, 54.0, 156.0, 4.5, C_TRUNK_DARK, 1.0);
        for &(cx, cy, rx, ry, col) in &[
            (54.0, 138.0, 34.0, 28.0, C_GRASS_DARK),
            (114.0, 134.0, 36.0, 30.0, C_GRASS_DARK),
            (84.0, 108.0, 46.0, 36.0, C_GRASS_MID),
            (62.0, 122.0, 30.0, 24.0, C_GRASS_MID),
            (108.0, 120.0, 32.0, 25.0, C_GRASS_BRIGHT),
            (84.0, 96.0, 32.0, 22.0, C_GRASS_BRIGHT),
        ] {
            s.ellipse(cx, cy, rx, ry, col, 1.0);
        }

        // Right-side scalloped meadow bush
        for &(cx, cy, r, col) in &[
            (436.0, 260.0, 22.0, C_GRASS_DARK),
            (464.0, 252.0, 27.0, C_GRASS_MID),
            (492.0, 261.0, 21.0, C_GRASS_DARK),
            (464.0, 246.0, 20.0, C_GRASS_BRIGHT),
        ] {
            s.disc(cx, cy, r, col, 1.0);
        }

        // Rustic wooden fence across background
        s.rect(112.0, 252.0, 316.0, 5.0, 1.5, C_FENCE_DK, 1.0);
        s.rect(112.0, 265.0, 316.0, 5.0, 1.5, C_FENCE_DK, 1.0);
        s.rect(112.0, 252.5, 316.0, 2.5, 1.0, C_FENCE_LT, 0.9);
        s.rect(112.0, 265.5, 316.0, 2.5, 1.0, C_FENCE_LT, 0.9);
        let mut fx = 128.0;
        while fx <= 416.0 {
            s.rect(fx - 3.5, 244.0, 7.0, 34.0, 1.5, C_FENCE_DK, 1.0);
            s.rect(fx - 2.0, 245.0, 4.0, 32.0, 1.0, C_FENCE_LT, 0.9);
            fx += 36.0;
        }

        // Clay Skeet launcher trap houses at left & right meadow margins
        if self.is_skeet() {
            for &(tx, dir) in &[(32.0, 1.0f32), (STAGE_W - 32.0, -1.0f32)] {
                let roof = [
                    (tx - 20.0, GRASS_TOP_Y - 14.0),
                    (tx + 20.0, GRASS_TOP_Y - 14.0),
                    (tx + 14.0 * dir, GRASS_TOP_Y - 26.0),
                    (tx - 16.0 * dir, GRASS_TOP_Y - 22.0),
                ];
                s.rect(tx - 18.0, GRASS_TOP_Y - 14.0, 36.0, 24.0, 2.0, C_TRAP_WALL, 1.0);
                s.fill_poly(&roof, C_TRAP_ROOF, 1.0);
                s.line(tx + 4.0 * dir, GRASS_TOP_Y - 10.0, tx + 19.0 * dir, GRASS_TOP_Y - 21.0, 2.2, C_BLACK, 0.9);
            }
        }
    }

    fn draw_cloud(s: &mut Screen, cx: f32, cy: f32, r: f32) {
        s.ellipse(cx, cy + r * 0.28, r * 1.45, r * 0.56, C_CLOUD_SHADE, 0.92);
        s.disc(cx - r * 0.68, cy + r * 0.08, r * 0.62, C_WHITE, 0.95);
        s.disc(cx + r * 0.66, cy + r * 0.1, r * 0.58, C_WHITE, 0.95);
        s.disc(cx, cy - r * 0.1, r * 0.78, C_WHITE, 0.98);
        s.ellipse(cx, cy + r * 0.12, r * 1.25, r * 0.48, C_WHITE, 0.98);
    }

    fn draw_foreground_grass(&self, s: &mut Screen) {
        let (bx0, _, bx1, _) = s.visible();
        let start_x = (bx0 / 16.0).floor() * 16.0 - 16.0;
        let end_x = bx1 + 16.0;

        // Serrated bright and dark grass tufts that conceal falling ducks and the popping dog
        let mut gx = start_x;
        let mut idx = 0i32;
        while gx <= end_x {
            let h1 = 16.0 + ((idx.wrapping_mul(37) & 7) as f32) * 1.8;
            let h2 = 12.0 + ((idx.wrapping_mul(53) & 5) as f32) * 1.7;
            s.tri(
                (gx - 8.0, GRASS_TOP_Y + 8.0),
                (gx + 8.0, GRASS_TOP_Y + 8.0),
                (gx - 1.0, GRASS_TOP_Y - h1),
                C_GRASS_DARK,
                1.0,
            );
            s.tri(
                (gx - 2.0, GRASS_TOP_Y + 8.0),
                (gx + 14.0, GRASS_TOP_Y + 8.0),
                (gx + 7.0, GRASS_TOP_Y - h2),
                C_GRASS_BRIGHT,
                1.0,
            );
            gx += 16.0;
            idx += 1;
        }

        s.rect_grad(bx0, GRASS_TOP_Y + 2.0, bx1 - bx0, SOIL_TOP_Y - GRASS_TOP_Y, 0.0, C_GRASS_MID, C_GRASS_DARK, 1.0);
        s.rect_grad(bx0, SOIL_TOP_Y, bx1 - bx0, HUD_TOP_Y - SOIL_TOP_Y + 2.0, 0.0, C_SOIL_TOP, C_SOIL_BOT, 1.0);
        s.line(bx0, SOIL_TOP_Y, bx1, SOIL_TOP_Y, 1.2, C_GRASS_BRIGHT, 0.45);

        // Soil speckles across foreground bank
        let mut px = ((bx0 / 28.0).floor() * 28.0).max(-100.0);
        let mut p_idx = 0i32;
        while px <= bx1 {
            let py = SOIL_TOP_Y + 6.0 + ((p_idx * 17) % 9) as f32;
            s.disc(px + 6.0, py, 1.6, C_FENCE_LT, 0.55);
            s.disc(px + 18.0, py + 2.5, 1.3, C_TRUNK_DARK, 0.7);
            px += 28.0;
            p_idx += 1;
        }
    }

    fn draw_duck(&self, s: &mut Screen, t: &Target) {
        if t.state == TARGET_DONE || t.state == TARGET_WAITING {
            return;
        }
        let (head_c, head_hi, body_c, wing_c, wing_lt, chest_c) = match t.color {
            COLOR_BLUE => (C_BLUE_HEAD, C_BLUE_BODY, C_BLUE_BODY, C_BLUE_HEAD, C_BLUE_WING_LT, C_BLUE_CHEST),
            COLOR_RED => (C_RED_HEAD, C_RED_BODY, C_RED_BODY, C_RED_BACK, C_GOLD, C_RED_CHEST),
            _ => {
                (C_MALLARD_HEAD, C_MALLARD_HEAD_HI, C_MALLARD_WING, C_MALLARD_WING, C_MALLARD_WING_LT, C_MALLARD_CHEST)
            }
        };

        let flip_x = if t.facing != 0 { 1.0 } else { -1.0 };
        let rot = match t.state {
            TARGET_HIT_FREEZE => 0.0,
            TARGET_FALLING => 0.0,
            _ => {
                let speed = t.vx.hypot(t.vy).max(1.0);
                (t.vy / speed).clamp(-0.6, 0.6) * 0.45 * flip_x
            }
        };

        if t.state == TARGET_FALLING {
            let spin_x = (0.38 + 0.62 * t.spin.cos().abs()) * flip_x;
            let xf = Transform::trs(t.x, t.y, 0.0, spin_x, 1.0);

            // Nose-down tumbling duck
            let body = [(-7.0, -12.0), (7.0, -12.0), (9.0, 2.0), (4.0, 12.0), (-4.0, 12.0), (-9.0, 2.0)];
            s.fill_poly_xf(&body, &xf, body_c, 1.0);
            let chest = [(-5.0, -4.0), (5.0, -4.0), (6.0, 5.0), (-6.0, 5.0)];
            s.fill_poly_xf(&chest, &xf, chest_c, 1.0);
            let wing_l = [(-6.0, -4.0), (-15.0, -11.0), (-13.0, 3.0), (-5.0, 4.0)];
            let wing_r = [(6.0, -4.0), (15.0, -11.0), (13.0, 3.0), (5.0, 4.0)];
            s.fill_poly_xf(&wing_l, &xf, wing_lt, 1.0);
            s.fill_poly_xf(&wing_r, &xf, wing_lt, 1.0);
            let head_pt = xf.apply(0.0, 12.0);
            s.disc(head_pt.0, head_pt.1, 6.2, head_c, 1.0);
            let beak = [(-2.5, 16.0), (2.5, 16.0), (0.0, 22.0)];
            s.fill_poly_xf(&beak, &xf, C_ORANGE, 1.0);
            return;
        }

        let xf = Transform::trs(t.x, t.y, rot, flip_x, 1.0);
        // Tail feathers
        let tail = [(-14.0, 2.0), (-23.0, -4.0), (-21.0, 1.0), (-24.0, 5.0), (-13.0, 6.0)];
        s.fill_poly_xf(&tail, &xf, wing_c, 1.0);

        // Main oval torso + warm chest + white neck ring
        let torso = [(-14.0, -2.0), (-4.0, -7.0), (8.0, -6.0), (13.0, 1.0), (7.0, 8.0), (-9.0, 8.0)];
        s.fill_poly_xf(&torso, &xf, body_c, 1.0);
        let chest = [(1.0, -3.0), (11.5, 0.5), (8.5, 7.5), (-3.0, 7.5)];
        s.fill_poly_xf(&chest, &xf, chest_c, 1.0);
        let collar = [(5.0, -6.2), (11.2, -4.2), (9.8, -1.8), (4.2, -3.8)];
        s.fill_poly_xf(&collar, &xf, C_WHITE, 0.95);

        // Animated 4-frame wing cycle (or splayed hit freeze)
        let wing_pose = if t.state == TARGET_HIT_FREEZE { 0 } else { (t.flap_ms / 83) % 4 };
        let wing_pts: [(f32, f32); 4] = match wing_pose {
            0 => [(-4.0, -3.0), (-10.0, -19.0), (3.0, -17.0), (4.0, -2.0)],
            1 => [(-5.0, -2.0), (-15.0, -11.0), (-2.0, -10.0), (4.0, -1.0)],
            2 => [(-4.0, 1.0), (-12.0, 14.0), (1.0, 12.0), (5.0, 2.0)],
            _ => [(-6.0, -1.0), (-16.0, -3.0), (-6.0, 4.0), (3.0, 2.0)],
        };
        s.fill_poly_xf(&wing_pts, &xf, wing_lt, 1.0);
        s.polyline_xf(&wing_pts, true, &xf, 0.65, wing_c, 0.9);

        // Head, eye, and yellow-orange bill
        let head = xf.apply(10.5, -8.2);
        s.disc(head.0, head.1, 6.4, head_c, 1.0);
        let crown = xf.apply(9.5, -10.2);
        s.disc(crown.0, crown.1, 3.6, head_hi, 0.8);

        let beak = [(15.2, -9.8), (24.0, -7.8), (23.0, -5.5), (15.0, -6.0)];
        s.fill_poly_xf(&beak, &xf, C_GOLD, 1.0);
        let beak_line_a = xf.apply(15.5, -7.6);
        let beak_line_b = xf.apply(22.5, -7.0);
        s.line(beak_line_a.0, beak_line_a.1, beak_line_b.0, beak_line_b.1, 0.55, C_ORANGE_DEEP, 0.9);

        let eye = xf.apply(12.2, -9.4);
        if t.state == TARGET_HIT_FREEZE {
            s.disc(eye.0, eye.1, 2.8, C_WHITE, 1.0);
            s.disc(eye.0, eye.1, 1.1, C_BLACK, 1.0);
            s.ring(t.x, t.y, 20.0, 1.8, C_WHITE, 0.85);
        } else {
            s.disc(eye.0, eye.1, 2.1, C_WHITE, 1.0);
            let pupil = xf.apply(12.6, -9.4);
            s.disc(pupil.0, pupil.1, 1.05, C_BLACK, 1.0);
        }
    }

    fn draw_clay_disc(&self, s: &mut Screen, t: &Target) {
        if t.state != TARGET_ACTIVE {
            return;
        }
        let rx = 14.5 * t.scale;
        let ry = (6.2 + 2.0 * t.spin.sin().abs()) * t.scale;
        s.ellipse(t.x, t.y + 1.8 * t.scale, rx, ry, C_TRUNK_DARK, 0.78);
        s.ellipse(t.x, t.y, rx, ry, C_ORANGE_DEEP, 1.0);
        s.ellipse(t.x, t.y - 0.8 * t.scale, rx * 0.86, ry * 0.78, C_ORANGE, 1.0);
        s.ellipse(t.x - 1.5 * t.scale, t.y - 1.5 * t.scale, rx * 0.52, ry * 0.44, C_GOLD, 0.9);
    }

    fn draw_dog(&self, s: &mut Screen, behind_grass_only: bool) {
        if self.s.dog_mode == DOG_NONE {
            return;
        }

        if self.s.dog_mode == DOG_SNIFF {
            let t = (self.s.phase_ms as f32 / DOG_INTRO_MS as f32).clamp(0.0, 1.0);
            let leaping_behind = t > 0.78;
            if behind_grass_only != leaping_behind {
                return;
            }
            let (dx, dy, bob) = if t < 0.65 {
                let walk = t / 0.65;
                (74.0 + walk * 166.0, 294.0, (walk * 22.0).sin().abs() * 3.0)
            } else if t < 0.78 {
                (240.0, 292.0, 0.0)
            } else {
                let j = (t - 0.78) / 0.22;
                let arc = 4.0 * j * (1.0 - j);
                (240.0 + j * 35.0, 292.0 - arc * 74.0 + j * 6.0, 0.0)
            };

            // Ground shadow when walking in front of grass
            if !leaping_behind {
                s.ellipse(dx, dy + 16.0, 22.0, 5.5, C_BLACK, 0.25);
            }
            // Legs
            let stride = if t < 0.65 { (t * 28.0).sin() * 5.0 } else { 0.0 };
            s.line(dx - 13.0, dy + 6.0, dx - 15.0 + stride, dy + 16.0, 3.0, C_DOG_FUR, 1.0);
            s.line(dx - 7.0, dy + 6.0, dx - 6.0 - stride, dy + 16.0, 3.0, C_DOG_FUR_LT, 1.0);
            s.line(dx + 8.0, dy + 6.0, dx + 10.0 - stride, dy + 16.0, 3.0, C_DOG_FUR, 1.0);
            s.line(dx + 14.0, dy + 6.0, dx + 13.0 + stride, dy + 16.0, 3.0, C_DOG_FUR_LT, 1.0);

            // Body + tail + collar
            s.ellipse(dx, dy - bob, 19.0, 10.5, C_DOG_FUR, 1.0);
            s.line(dx - 18.0, dy - 3.0 - bob, dx - 25.0, dy - 10.0 - bob, 2.5, C_DOG_FUR, 1.0);
            s.line(dx + 11.0, dy - 6.0 - bob, dx + 17.0, dy + 3.0 - bob, 2.4, C_DOG_COLLAR, 1.0);

            // Head angled down sniffing until alert
            let head_drop = if t < 0.65 { 4.5 + (t * 24.0).sin() * 1.5 } else { -2.0 };
            let hx = dx + 18.0;
            let hy = dy - 7.0 - bob + head_drop;
            s.disc(hx, hy, 9.2, C_DOG_FUR, 1.0);
            s.ellipse(hx + 7.5, hy + 2.2, 6.2, 4.2, C_DOG_FUR_LT, 1.0);
            s.disc(hx + 12.2, hy + 1.0, 2.5, C_BLACK, 1.0);
            s.ellipse(hx - 4.0, hy + 2.0, 4.0, 7.2, C_DOG_EAR, 1.0);
            s.disc(hx + 3.0, hy - 3.2, 2.2, C_WHITE, 1.0);
            s.disc(hx + 3.5, hy - 3.2, 1.1, C_BLACK, 1.0);

            if (0.65..0.82).contains(&t) {
                s.rect(hx + 8.0, hy - 28.0, 16.0, 16.0, 4.0, C_WHITE, 0.95);
                s.text_c("!", hx + 16.0, hy - 20.0, 12.0, C_BLACK, 1.0);
            }
            return;
        }

        if !behind_grass_only {
            return;
        }

        // Pop-up dog behind grass (wave intermission / round clear / game over laugh)
        let pop_t = tween::out_back((self.s.phase_ms as f32 / 260.0).clamp(0.0, 1.0));
        let drop_t = if self.s.phase == PHASE_WAVE_INTERMISSION {
            let total = if self.is_skeet() { CLAY_INTERMISSION_MS } else { WAVE_INTERMISSION_MS };
            let rem = (total - self.s.phase_ms).max(0) as f32;
            (rem / 180.0).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let lift = pop_t * drop_t;
        let laugh_bob =
            if self.s.dog_mode == DOG_LAUGH { ((self.s.phase_ms as f32 * 0.022).sin()).abs() * 4.5 } else { 0.0 };
        let cx = self.s.dog_x;
        let cy = GRASS_TOP_Y + 34.0 - lift * 42.0 + laugh_bob;

        // Torso + collar
        s.ellipse(cx, cy + 16.0, 18.0, 20.0, C_DOG_FUR, 1.0);
        s.ellipse(cx, cy + 16.0, 10.0, 14.0, C_DOG_FUR_LT, 0.95);
        s.rect(cx - 12.0, cy + 2.0, 24.0, 4.5, 2.0, C_DOG_COLLAR, 1.0);

        // Head & floppy ears
        s.ellipse(cx - 14.0, cy - 5.0, 5.5, 11.0, C_DOG_EAR, 1.0);
        s.ellipse(cx + 14.0, cy - 5.0, 5.5, 11.0, C_DOG_EAR, 1.0);
        s.disc(cx, cy - 9.0, 13.5, C_DOG_FUR, 1.0);
        s.ellipse(cx, cy - 4.0, 9.5, 6.2, C_DOG_FUR_LT, 1.0);
        s.disc(cx, cy - 6.5, 3.2, C_BLACK, 1.0);

        if self.s.dog_mode == DOG_LAUGH {
            // Squinted laughing eyes & chuckling mouth
            s.arc(cx - 5.2, cy - 11.0, 3.2, PI, TAU, 1.1, C_BLACK, 1.0);
            s.arc(cx + 5.2, cy - 11.0, 3.2, PI, TAU, 1.1, C_BLACK, 1.0);
            s.ellipse(cx, cy + 0.5, 5.0, 3.2, C_DOG_COLLAR, 1.0);
            // Paws raised near muzzle
            s.disc(cx - 11.0, cy + 2.0, 4.5, C_DOG_FUR_LT, 1.0);
            s.disc(cx + 11.0, cy + 2.0, 4.5, C_DOG_FUR_LT, 1.0);
        } else {
            // Happy eyes
            s.disc(cx - 5.0, cy - 12.0, 2.8, C_WHITE, 1.0);
            s.disc(cx + 5.0, cy - 12.0, 2.8, C_WHITE, 1.0);
            s.disc(cx - 4.5, cy - 12.0, 1.3, C_BLACK, 1.0);
            s.disc(cx + 4.5, cy - 12.0, 1.3, C_BLACK, 1.0);

            // Held trophy duck(s) or clay skeet disc
            if self.s.dog_mode == DOG_HOLD_ONE || self.s.dog_mode == DOG_HOLD_TWO {
                if self.is_skeet() {
                    s.ellipse(cx + 15.0, cy + 4.0, 9.0, 4.5, C_ORANGE, 1.0);
                    s.disc(cx + 12.0, cy + 6.0, 4.5, C_DOG_FUR_LT, 1.0);
                } else {
                    s.ellipse(cx - 16.0, cy + 5.0, 7.5, 11.0, C_MALLARD_WING, 1.0);
                    s.disc(cx - 16.0, cy - 5.0, 4.5, C_MALLARD_HEAD, 1.0);
                    s.disc(cx - 12.0, cy + 6.0, 4.5, C_DOG_FUR_LT, 1.0);
                    if self.s.dog_mode == DOG_HOLD_TWO {
                        s.ellipse(cx + 16.0, cy + 5.0, 7.5, 11.0, C_BLUE_BODY, 1.0);
                        s.disc(cx + 16.0, cy - 5.0, 4.5, C_BLUE_HEAD, 1.0);
                        s.disc(cx + 12.0, cy + 6.0, 4.5, C_DOG_FUR_LT, 1.0);
                    }
                }
            }
        }
    }

    fn draw_bottom_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        s.line(vx0, HUD_TOP_Y, vx1, HUD_TOP_Y, 1.4, C_HUD_BORDER, 0.9);

        // Left SHOT panel (3 shells)
        s.rect(12.0, HUD_TOP_Y + 6.0, 96.0, 54.0, 6.0, C_HUD_BOX, 1.0);
        s.rect_outline(12.0, HUD_TOP_Y + 6.0, 96.0, 54.0, 6.0, 1.1, C_HUD_BORDER, 0.9);
        for i in 0..MAX_SHELLS {
            let sx = 27.0 + (i as f32) * 26.0;
            let sy = HUD_TOP_Y + 14.0;
            if i < self.s.shells {
                s.rect(sx, sy, 12.0, 17.0, 2.5, C_SHELL_RED, 1.0);
                s.rect(sx + 2.0, sy + 2.0, 3.0, 11.0, 1.0, C_WHITE, 0.35);
                s.rect(sx - 0.5, sy + 16.0, 13.0, 6.0, 1.0, C_GOLD, 1.0);
            } else {
                s.rect_outline(sx, sy, 12.0, 22.0, 2.5, 0.9, C_DARK_GREY, 0.65);
            }
        }
        s.text_c("SHOT", 60.0, HUD_TOP_Y + 48.0, 10.0, C_HUD_CYAN, 1.0);

        // Center HIT & Pass-Quota panel (10 pips + quota threshold bar)
        s.rect(116.0, HUD_TOP_Y + 6.0, 298.0, 54.0, 6.0, C_HUD_BOX, 1.0);
        s.rect_outline(116.0, HUD_TOP_Y + 6.0, 298.0, 54.0, 6.0, 1.1, C_HUD_BORDER, 0.9);
        s.text("HIT", 126.0, HUD_TOP_Y + 23.0, 10.5, C_QUOTA_OK, 1.0);

        let quota = Self::round_quota(self.s.round);
        let round_hits = self.s.round_pips.iter().filter(|&&p| p == PIP_HIT).count() as u32;
        let active_start = self.s.wave * TARGETS_PER_WAVE as u32;

        for i in 0..TARGETS_PER_ROUND {
            let px = 171.0 + (i as f32) * 24.0;
            let py = HUD_TOP_Y + 22.0;
            let pip = self.s.round_pips[i];
            let is_wave_slot = self.s.phase == PHASE_WAVE_ACTIVE
                && (i as u32) >= active_start
                && (i as u32) < active_start + TARGETS_PER_WAVE as u32;

            let col = match pip {
                PIP_HIT => C_PIP_HIT,
                PIP_MISS => C_PIP_MISS,
                _ => C_PIP_WAIT,
            };

            if is_wave_slot && pip == PIP_PENDING {
                s.rect_outline(px - 9.0, py - 8.5, 18.0, 17.0, 3.0, 0.85, C_GOLD, 0.85);
            }

            if self.is_skeet() {
                s.ellipse(px, py, 7.2, 4.2, col, 1.0);
                if pip == PIP_HIT {
                    s.ellipse(px - 1.0, py - 0.8, 3.5, 2.0, C_GOLD, 0.9);
                }
            } else {
                // Mini duck silhouette pip
                s.ellipse(px - 1.0, py + 1.5, 6.0, 4.2, col, 1.0);
                s.disc(px + 3.5, py - 2.5, 3.1, col, 1.0);
                s.tri(
                    (px + 6.0, py - 3.5),
                    (px + 9.0, py - 2.2),
                    (px + 6.0, py - 1.0),
                    C_ORANGE,
                    if pip == PIP_MISS { 0.4 } else { 1.0 },
                );
            }

            // Quota bar segment directly beneath each pip
            let seg_x = px - 9.5;
            let seg_y = HUD_TOP_Y + 37.0;
            let in_quota = (i as u32) < quota;
            let seg_col = if (i as u32) < round_hits {
                C_QUOTA_OK
            } else if in_quota {
                C_DARK_GREY
            } else {
                C_HUD_BG
            };
            s.rect(seg_x, seg_y, 19.0, 6.0, 1.5, seg_col, 1.0);
            if in_quota {
                s.rect_outline(seg_x, seg_y, 19.0, 6.0, 1.5, 0.7, C_GOLD, 0.75);
            }
        }

        // Pass quota text caption
        let quota_col = if round_hits >= quota { C_QUOTA_OK } else { C_GOLD };
        let quota_str = format!("PASS {round_hits}/{quota}   R{}", self.s.round);
        s.text(&quota_str, 126.0, HUD_TOP_Y + 51.0, 8.8, quota_col, 0.95);

        // Right SCORE panel
        s.rect(422.0, HUD_TOP_Y + 6.0, 116.0, 54.0, 6.0, C_HUD_BOX, 1.0);
        s.rect_outline(422.0, HUD_TOP_Y + 6.0, 116.0, 54.0, 6.0, 1.1, C_HUD_BORDER, 0.9);
        let score_str = format!("{:06}", self.s.score);
        s.text_r(&score_str, 528.0, HUD_TOP_Y + 21.0, 13.0, C_WHITE, 1.0);
        s.text("SCORE", 431.0, HUD_TOP_Y + 38.0, 8.5, C_HUD_CYAN, 0.95);
        let best_str = format!("BEST {}", self.best());
        s.text_r(&best_str, 528.0, HUD_TOP_Y + 49.0, 8.2, C_GOLD, 0.9);

        // Top-left subtle arcade badge
        let mode_name = if self.is_skeet() { "CLAY SKEET" } else { "DUCKS" };
        let top_str = format!("R{}  {}  ACC {}%", self.s.round, mode_name, self.accuracy_pct());
        s.rect(10.0, 8.0, 186.0, 22.0, 6.0, C_HUD_BG, 0.72);
        s.rect_outline(10.0, 8.0, 186.0, 22.0, 6.0, 0.8, C_HUD_BORDER, 0.7);
        s.text(&top_str, 18.0, 19.0, 9.2, C_WHITE, 0.98);

        // Top-right standard Restart control icon
        Self::controls_row().draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Center stage banners for Round Clear & Game Over
        if self.s.phase == PHASE_ROUND_CLEAR {
            s.rect(155.0, 116.0, 240.0, 66.0, 9.0, C_HUD_BG, 0.88);
            s.rect_outline(155.0, 116.0, 240.0, 66.0, 9.0, 1.4, C_QUOTA_OK, 0.95);
            let title = format!("ROUND {} CLEAR!", self.s.round);
            s.text_c(&title, STAGE_W * 0.5, 138.0, 15.0, C_GOLD, 1.0);
            let sub = if self.s.perfect_awarded != 0 {
                "PERFECT 10/10  +10000!".to_string()
            } else {
                format!("HITS {round_hits}/10  NEXT ROUND")
            };
            s.text_c(&sub, STAGE_W * 0.5, 162.0, 10.5, C_WHITE, 1.0);
        } else if self.s.over != 0 {
            s.rect(150.0, 108.0, 250.0, 74.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(150.0, 108.0, 250.0, 74.0, 9.0, 1.4, C_PIP_HIT, 0.95);
            s.text_c("GAME OVER", STAGE_W * 0.5, 132.0, 17.0, C_PIP_HIT, 1.0);
            let msg = format!("NEEDED {quota}/10  -  PRESS R");
            s.text_c(&msg, STAGE_W * 0.5, 158.0, 10.0, C_GOLD, 1.0);
        }

        // Portrait extra framing (above 0 and below STAGE_H)
        if vy0 < -40.0 {
            let banner = if self.is_skeet() { "DUCK HUNT - CLAY SKEET" } else { "DUCK HUNT" };
            s.rect(135.0, -36.0, 280.0, 26.0, 7.0, C_HUD_BG, 0.72);
            s.text_c(banner, STAGE_W * 0.5, -23.0, 12.0, C_GOLD, 0.95);
        }
        if vy1 > STAGE_H + 40.0 {
            s.rect(24.0, STAGE_H + 18.0, STAGE_W - 48.0, 56.0, 8.0, C_HUD_BOX, 0.9);
            s.rect_outline(24.0, STAGE_H + 18.0, STAGE_W - 48.0, 56.0, 8.0, 1.0, C_HUD_BORDER, 0.85);
            s.text_c("TAP OR CLICK TARGETS TO FIRE", STAGE_W * 0.5, STAGE_H + 36.0, 10.5, C_WHITE, 0.98);
            let stats_line = format!(
                "ROUND {}   HITS {}   ACC {}%   TIME {}",
                self.s.round,
                self.s.total_hits,
                self.accuracy_pct(),
                wg::clock(self.s.elapsed_ms)
            );
            s.text_c(&stats_line, STAGE_W * 0.5, STAGE_H + 56.0, 9.5, C_GOLD, 0.95);
        }
    }

    fn draw_crosshair(&self, s: &mut Screen) {
        let cx = self.s.crosshair_x;
        let cy = self.s.crosshair_y;

        if self.s.shot_flash_ms > 0 {
            let t = self.s.shot_flash_ms as f32 / SHOT_FLASH_MS as f32;
            s.disc_grad(self.s.flash_x, self.s.flash_y, 18.0 * t + 4.0, C_YELLOW, C_ORANGE, 0.8 * t, 0.0);
        }

        s.ring(cx, cy, 13.8, 1.6, C_BLACK, 0.5);
        s.ring(cx, cy, 12.5, 1.3, C_WHITE, 0.95);
        s.ring(cx, cy, 8.2, 0.85, C_RETICLE_RED, 0.85);

        // Crosshair ticks
        s.line(cx - 16.5, cy, cx - 5.5, cy, 1.1, C_WHITE, 0.95);
        s.line(cx + 5.5, cy, cx + 16.5, cy, 1.1, C_WHITE, 0.95);
        s.line(cx, cy - 16.5, cx, cy - 5.5, 1.1, C_WHITE, 0.95);
        s.line(cx, cy + 5.5, cx, cy + 16.5, 1.1, C_WHITE, 0.95);

        s.line(cx - 12.0, cy, cx - 5.5, cy, 0.65, C_RETICLE_RED, 0.95);
        s.line(cx + 5.5, cy, cx + 12.0, cy, 0.65, C_RETICLE_RED, 0.95);
        s.line(cx, cy - 12.0, cx, cy - 5.5, 0.65, C_RETICLE_RED, 0.95);
        s.line(cx, cy + 5.5, cx, cy + 12.0, 0.65, C_RETICLE_RED, 0.95);

        s.disc(cx, cy, 1.8, C_RETICLE_RED, 1.0);
    }
}

impl Game for DuckHunt {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = DuckHunt {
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
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.begin_round_one();
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let dt_ms = input.dt;
        let dt = dt_ms as f32 / 1000.0;

        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);
        self.s.shot_flash_ms = (self.s.shot_flash_ms - dt_ms).max(0);
        self.s.sky_flash_ms = (self.s.sky_flash_ms - dt_ms).max(0);

        if self.s.over != 0 {
            self.s.phase_ms = (self.s.phase_ms + dt_ms).min(10_000);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        // Keyboard aiming (DIRS)
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        if input.held & wg::LEFT != 0 {
            dx -= 1.0;
        }
        if input.held & wg::RIGHT != 0 {
            dx += 1.0;
        }
        if input.held & wg::UP != 0 {
            dy -= 1.0;
        }
        if input.held & wg::DOWN != 0 {
            dy += 1.0;
        }
        if dx != 0.0 || dy != 0.0 {
            let len = dx.hypot(dy);
            self.s.crosshair_x = (self.s.crosshair_x + (dx / len) * CROSSHAIR_SPEED * dt).clamp(8.0, STAGE_W - 8.0);
            self.s.crosshair_y =
                (self.s.crosshair_y + (dy / len) * CROSSHAIR_SPEED * dt).clamp(8.0, GRASS_TOP_Y + 24.0);
        }

        let mut events = 0u32;
        if input.pressed & wg::A != 0 {
            events |= self.fire_shot();
        }

        self.s.phase_ms = self.s.phase_ms.saturating_add(dt_ms);
        match self.s.phase {
            PHASE_DOG_INTRO => {
                if self.s.phase_ms >= DOG_INTRO_MS {
                    self.launch_wave();
                }
            }
            PHASE_WAVE_ACTIVE => {
                self.s.wave_ms = self.s.wave_ms.saturating_add(dt_ms);
                self.step_targets(dt_ms);
                let all_done = self.s.targets.iter().all(|t| t.state == TARGET_DONE);
                if all_done {
                    self.s.phase = PHASE_WAVE_INTERMISSION;
                    self.s.phase_ms = 0;
                    self.s.fly_away = 0;
                    self.s.dog_mode = match self.s.wave_hits {
                        0 => DOG_LAUGH,
                        1 => DOG_HOLD_ONE,
                        _ => DOG_HOLD_TWO,
                    };
                    let avg_x = 0.5 * (self.s.targets[0].x + self.s.targets[1].x);
                    self.s.dog_x = avg_x.clamp(120.0, STAGE_W - 120.0);
                    self.s.dog_y = GRASS_TOP_Y + 8.0;
                }
            }
            PHASE_WAVE_INTERMISSION => {
                let dur = if self.is_skeet() { CLAY_INTERMISSION_MS } else { WAVE_INTERMISSION_MS };
                if self.s.phase_ms >= dur {
                    events |= self.finish_wave_intermission();
                }
            }
            PHASE_ROUND_CLEAR if self.s.phase_ms >= ROUND_CLEAR_MS => {
                self.s.round = self.s.round.saturating_add(1);
                self.s.wave = 0;
                self.s.perfect_awarded = 0;
                self.s.round_pips = [PIP_PENDING; TARGETS_PER_ROUND];
                self.launch_wave();
            }
            _ => {}
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        if p.inside {
            if p.pressed & wg::M_LEFT != 0 && self.hover_icon == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            self.s.crosshair_x = p.x.clamp(4.0, STAGE_W - 4.0);
            self.s.crosshair_y = p.y.clamp(4.0, STAGE_H - 4.0);
            if p.pressed & wg::M_LEFT != 0 {
                return self.fire_shot();
            }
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
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| self.draw_background_scene(s));

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            let (bx0, by0, bx1, _) = s.visible();
            if self.s.fly_away != 0 {
                s.rect(bx0, by0, bx1 - bx0, GRASS_TOP_Y - by0, 0.0, C_FLY_SKY, 0.36);
            }
            if self.s.sky_flash_ms > 0 {
                let a = (self.s.sky_flash_ms as f32 / SKY_FLASH_MS as f32) * 0.65;
                s.rect(bx0, by0, bx1 - bx0, GRASS_TOP_Y - by0, 0.0, C_WHITE, a);
            }

            // Behind-grass targets & popping/diving dog
            self.draw_dog(s, true);
            for t in &self.s.targets {
                if t.kind == KIND_CLAY {
                    self.draw_clay_disc(s, t);
                } else {
                    self.draw_duck(s, t);
                }
            }

            // Foreground tall grass masks falling ducks & rising dog
            self.draw_foreground_grass(s);

            // Front-of-grass sniffing dog during intro
            self.draw_dog(s, false);

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_bottom_hud(s);
        self.draw_crosshair(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.s.phase_ms < 2_500 || self.fx.busy() || self.popups.busy() || self.shake.busy()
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

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.round as i32,
            1 => self.s.total_hits as i32,
            2 => self.accuracy_pct(),
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION || self.s.rng.0 == 0 {
            return false;
        }
        if !(0..=1).contains(&self.s.opt[0]) {
            return false;
        }
        if self.s.round == 0
            || self.s.round > 9999
            || self.s.wave >= WAVES_PER_ROUND
            || self.s.shells > MAX_SHELLS
            || self.s.wave_hits > TARGETS_PER_WAVE as u32
            || self.s.total_hits > 100_000
            || self.s.shots_fired > 300_000
            || self.s.phase > PHASE_GAMEOVER
            || self.s.over > 1
            || self.s.gameover_emitted > 1
            || self.s.fly_away > 1
            || self.s.dog_mode > DOG_CELEBRATE
            || self.s.perfect_awarded > 1
            || self.s.elapsed_ms < 0
            || self.s.phase_ms < 0
            || self.s.wave_ms < 0
            || self.s.shot_flash_ms < 0
            || self.s.sky_flash_ms < 0
        {
            return false;
        }
        if self.s.round_pips.iter().any(|&p| p > PIP_MISS) {
            return false;
        }
        let scalars =
            [self.s.crosshair_x, self.s.crosshair_y, self.s.flash_x, self.s.flash_y, self.s.dog_x, self.s.dog_y];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=STAGE_W).contains(&self.s.crosshair_x) || !(0.0..=STAGE_H).contains(&self.s.crosshair_y) {
            return false;
        }
        for t in &self.s.targets {
            if t.kind > KIND_CLAY
                || t.color > COLOR_RED
                || t.state > TARGET_DONE
                || t.pip_idx >= TARGETS_PER_ROUND as u32
                || t.facing > 1
                || t.state_ms < 0
                || t.flap_ms < 0
                || t.turn_ms < 0
            {
                return false;
            }
            let floats = [t.x, t.y, t.vx, t.vy, t.scale, t.depth, t.spin, t.flap_phase];
            if floats.iter().any(|v| !v.is_finite()) {
                return false;
            }
            if !(0.0..=3.0).contains(&t.scale)
                || !(-200.0..=STAGE_W + 200.0).contains(&t.x)
                || !(-200.0..=STAGE_H + 200.0).contains(&t.y)
            {
                return false;
            }
        }
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(DuckHunt);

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
    fn init_and_ducks_vs_clay_skeet_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        assert_eq!(wg_option(0, 99), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // Advance past dog intro to launch ducks
        for _ in 0..65 {
            wg_frame(0, 16);
        }
        {
            let g = &WG_GAME.get().game;
            assert_eq!(g.s.phase, PHASE_WAVE_ACTIVE);
            assert_eq!(g.s.shells, MAX_SHELLS);
            assert_eq!(g.s.targets[0].kind, KIND_DUCK);
            assert_eq!(g.s.targets[1].kind, KIND_DUCK);
        }

        // Switch to Clay Skeet mode
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        wg_frame(0, 16);
        let g = &WG_GAME.get().game;
        assert_eq!(g.s.phase, PHASE_WAVE_ACTIVE);
        assert_eq!(g.s.targets[0].kind, KIND_CLAY);
        assert_eq!(g.s.targets[1].kind, KIND_CLAY);
    }

    #[test]
    fn crosshair_aiming_firing_duck_hit_and_accuracy_stats() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(800, 600);

        // Skip dog intro via A button
        let skip_ev = wg_frame(wg::A as i32, 16);
        assert_ne!(skip_ev & wg::EV_BLIP as i32, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }

        // Keyboard DIRS moves crosshair
        let cx0 = WG_GAME.get().game.s.crosshair_x;
        let cy0 = WG_GAME.get().game.s.crosshair_y;
        wg_frame((wg::RIGHT | wg::UP) as i32, 50);
        assert!(WG_GAME.get().game.s.crosshair_x > cx0);
        assert!(WG_GAME.get().game.s.crosshair_y < cy0);

        // Aim pointer at Duck 0 and fire via pointer click
        let (d0x, d0y, d0_pts) = {
            let t = WG_GAME.get().game.s.targets[0];
            (t.x, t.y, DuckHunt::duck_points(t.color))
        };
        let (px0, py0) = WG_GAME.get().screen.px(d0x, d0y);
        wg_mouse(px0.round() as i32, py0.round() as i32, 1);
        let ev_hit0 = wg_frame(0, 16);
        wg_mouse(px0.round() as i32, py0.round() as i32, 0);
        assert_ne!(ev_hit0 & wg::EV_HIT as i32, 0);
        assert_eq!(wg_score(), d0_pts);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_stat(2), 100);
        assert_eq!(WG_GAME.get().game.s.shells, 2);

        // Deliberate miss on open sky -> accuracy drops to 50% (1/2)
        let (mx, my) = WG_GAME.get().screen.px(12.0, 12.0);
        wg_mouse(mx.round() as i32, my.round() as i32, 1);
        let ev_miss = wg_frame(0, 16);
        wg_mouse(mx.round() as i32, my.round() as i32, 0);
        assert_ne!(ev_miss & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_stat(2), 50);

        // Aim directly onto Duck 1 and fire with A button -> 2/3 = 66%
        {
            let g = &mut WG_GAME.get().game;
            g.s.crosshair_x = g.s.targets[1].x;
            g.s.crosshair_y = g.s.targets[1].y;
        }
        let d1_pts = DuckHunt::duck_points(WG_GAME.get().game.s.targets[1].color);
        let ev_hit1 = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_hit1 & wg::EV_HIT as i32, 0);
        assert_eq!(wg_score(), d0_pts + d1_pts);
        assert_eq!(wg_stat(1), 2);
        assert_eq!(wg_stat(2), 66);
        assert_eq!(WG_GAME.get().game.s.shells, 0);
    }

    #[test]
    fn clay_skeet_parabolic_gravity_shrink_and_hit() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(77);
        wg_resize(800, 600);

        let scale_start = WG_GAME.get().game.s.targets[0].scale;
        let vy_start = WG_GAME.get().game.s.targets[0].vy;
        for _ in 0..20 {
            wg_frame(0, 16);
        }
        let (tx, ty, scale_mid, vy_mid) = {
            let t = WG_GAME.get().game.s.targets[0];
            (t.x, t.y, t.scale, t.vy)
        };
        assert!(vy_mid > vy_start, "gravity should increase downward vy");
        assert!(scale_mid < scale_start, "clay disc should shrink as distance grows");
        assert_eq!(WG_GAME.get().game.s.targets[1].state, TARGET_ACTIVE);

        let (px, py) = WG_GAME.get().screen.px(tx, ty);
        wg_mouse(px.round() as i32, py.round() as i32, 1);
        let hit_ev = wg_frame(0, 16);
        wg_mouse(px.round() as i32, py.round() as i32, 0);
        assert_ne!(hit_ev & wg::EV_HIT as i32, 0);
        assert!(wg_score() >= 1_000);
        assert_eq!(wg_stat(1), 1);
    }

    #[test]
    fn ducks_fly_away_after_seven_seconds_without_hit() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);

        // Run ~7.5s without firing -> ducks fly away -> laughing dog intermission -> wave 2
        for _ in 0..85 {
            wg_frame(0, 100);
        }
        let g = &WG_GAME.get().game;
        assert_eq!(g.s.round_pips[0], PIP_MISS);
        assert_eq!(g.s.round_pips[1], PIP_MISS);
        assert!(g.s.wave >= 1 || g.s.phase == PHASE_WAVE_INTERMISSION);
    }

    #[test]
    fn round_pass_perfect_bonus_and_quota_miss_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(19);
        wg_resize(800, 600);

        // Set up end of Wave 5 with 10/10 hits in Round 1
        {
            let g = &mut WG_GAME.get().game;
            g.s.round = 1;
            g.s.wave = WAVES_PER_ROUND - 1;
            g.s.phase = PHASE_WAVE_INTERMISSION;
            g.s.phase_ms = WAVE_INTERMISSION_MS - 10;
            g.s.round_pips = [PIP_HIT; TARGETS_PER_ROUND];
            g.s.score = 6_000;
            g.s.total_hits = 10;
            g.s.shots_fired = 10;
        }
        let pass_ev = wg_frame(0, 20);
        assert_ne!(pass_ev & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_score(), 6_000 + PERFECT_BONUS);
        assert_eq!(wg_over(), 0);

        // Advance past round clear banner into Round 2
        for _ in 0..20 {
            wg_frame(0, 80);
        }
        assert_eq!(wg_stat(0), 2);
        assert_eq!(DuckHunt::round_quota(1), 6);
        assert_eq!(DuckHunt::round_quota(6), 10);

        // Now set up missed quota (5/10 in Round 2 where quota is 7/10)
        {
            let g = &mut WG_GAME.get().game;
            g.s.wave = WAVES_PER_ROUND - 1;
            g.s.phase = PHASE_WAVE_INTERMISSION;
            g.s.phase_ms = WAVE_INTERMISSION_MS - 10;
            g.s.round_pips =
                [PIP_HIT, PIP_HIT, PIP_HIT, PIP_HIT, PIP_HIT, PIP_MISS, PIP_MISS, PIP_MISS, PIP_MISS, PIP_MISS];
        }
        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let fail_ev = wg_frame(0, 20);
        assert_eq!(fail_ev, expected_over);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(WG_GAME.get().game.s.dog_mode, DOG_LAUGH);

        // Verify EV_GAMEOVER | EV_LOSE is never emitted again
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(88);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }

        // Hit one duck before saving
        {
            let g = &mut WG_GAME.get().game;
            g.s.crosshair_x = g.s.targets[0].x;
            g.s.crosshair_y = g.s.targets[0].y;
        }
        wg_frame(wg::A as i32, 16);

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_round = wg_stat(0);
        let saved_hits = wg_stat(1);
        let saved_acc = wg_stat(2);
        assert!(saved_score >= 500 && saved_hits == 1);

        // Mutate state by releasing and firing again
        for i in 0..10 {
            let btn = if i % 2 == 1 { wg::A as i32 } else { 0 };
            wg_frame(btn, 16);
        }
        assert!(WG_GAME.get().game.s.shots_fired > 1);

        // Restore saved bytes
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_round);
        assert_eq!(wg_stat(1), saved_hits);
        assert_eq!(wg_stat(2), saved_acc);

        // 0xFF corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_restart_controls() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..8 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        // Restart icon click & 'r' key in 800x600
        wg_resize(800, 600);
        wg_frame(0, 16);
        assert!(wg_best(2_500) >= 2_500);
        WG_GAME.get().game.s.score = 1_500;
        let btn = DuckHunt::controls_row()[0];
        let (rx, ry) = WG_GAME.get().screen.px(btn.x, btn.y);
        wg_mouse(rx.round() as i32, ry.round() as i32, 1);
        let rst_ev = wg_frame(0, 16);
        wg_mouse(rx.round() as i32, ry.round() as i32, 0);
        assert_ne!(rst_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
        assert!(wg_best(-1) >= 2_500);

        WG_GAME.get().game.s.score = 1_000;
        assert_ne!(wg_key('r' as i32), 0);
        assert_eq!(wg_score(), 0);
    }
}
