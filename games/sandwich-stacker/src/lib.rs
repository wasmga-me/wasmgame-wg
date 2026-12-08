//! 625 Sandwich Stacker — native `wasmgame-wg` port decoded from `sandwich-stacker.swf`
//! (`flash/decoded/sandwich-stacker/meta.json`, stage `580x320` @ 24 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `flash/decoded/sandwich-stacker/meta.json`: `stage_width = 580`, `stage_height = 320`,
//!   `fps = 24.0`, frame labels `init`, `game`, `pause`, `nextlevel`, `gameover`,
//!   and cartoon kitchen/Experiment 625 palette (`#d7bc09`, `#eef0a7`, `#934500`,
//!   `#f7e891`, `#d35656`, `#27b382`, `#badde3`, `#ad4334`, `#fefa47`, `#f2d579`,
//!   `#cadac2`, `#fdf9df`, `#cccccc`).
//! - `scripts/scripts/frame_39/PlaceObject2_381_331/CLIPACTIONRECORD onClipEvent(load).as`:
//!   `stageWidth = 580`, `speedDown = 7` px/frame (`168` px/s @ 24 fps), `intervalFall = 1100` ms,
//!   `PlateSpeed = 9` px/frame, `lifeScale = 3`, `nbrLife = 3`, `bonusLife = 1000`,
//!   `breadSlice = 17`, `RandomBread = random(4) + 9`, `distBetweenFallObj = 270`.
//! - `scripts/scripts/frame_40/PlaceObject2_394_328/CLIPACTIONRECORD onClipEvent(enterFrame).as` & `load.as`:
//!   horizontal plate steering (`Key.isDown(37/39)` + pointer/touch horizontal follow),
//!   `FiniSandwiche()` sandwich banking & bonus life restoration, `food28` max stack guard.
//! - `scripts/scripts/frame_50/PlaceObject2_443_59/CLIPACTIONRECORD onClipEvent(load).as`:
//!   level speed escalation (`speedDown += 1%`, `intervalFall -= 4%` down to `700` ms,
//!   `PlateSpeed += 1%`, `distBetweenFallObj -= 1%`).
//! - `scripts/scripts/DefineSprite_277/frame_10/PlaceObject2_276_1/CLIPACTIONRECORD onClipEvent(load).as`:
//!   stack sway physics proportional to horizontal motion (`_x += 2 * positionNum / 100 * move`,
//!   damped rebound `* -0.7`, per-layer tilt `_rotation`), triangular `5 * positionNum`
//!   sandwich banking bonus (`decompte`), and alternating layer flip (`folowObjOrient *= -1`).
//! - `scripts/scripts/DefineSprite_374/frame_10/DoAction.as` & `PlaceObject2_373_1`:
//!   top-layer catch checks, wholesome ingredients (`2..=11`), golden Top Bread Bun
//!   (`breadSlice = 17` launched from the counter toaster), and rotten hazards (`12..=16`)
//!   triggering `YARK` reaction and `nbrLife--`.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x5357_5301;
const FLASH_FPS: f32 = 24.0;

const STAGE_W: f32 = 580.0;
const STAGE_H: f32 = 320.0;

const PLAY_MIN_X: f32 = 46.0;
const PLAY_MAX_X: f32 = 534.0;
const COUNTER_Y: f32 = 286.0;
const PLATE_Y: f32 = 246.0;

const BOTTOM_BUN_H: f32 = 9.0;
const LAYER_H: f32 = 10.5;
const MAX_STACK: usize = 28;
const MAX_FALLING: usize = 16;
const MAX_LIVES: u32 = 3;

const HUD_RIGHT: f32 = 570.0;
const HUD_BTN_Y: f32 = 19.0;

// Ingredient & hazard kind IDs (stored as u32 in Plain Save)
const KIND_BOTTOM_BUN: u32 = 0;
const KIND_PATTY: u32 = 1;
const KIND_CHEESE: u32 = 2;
const KIND_LETTUCE: u32 = 3;
const KIND_TOMATO: u32 = 4;
const KIND_BACON: u32 = 5;
const KIND_EGG: u32 = 6;
const KIND_ONION: u32 = 7;
const KIND_PICKLE: u32 = 8;
const KIND_AVOCADO: u32 = 9;
const KIND_TOP_BUN: u32 = 10;
const KIND_FISHBONE: u32 = 11;
const KIND_APPLE_CORE: u32 = 12;
const KIND_OLD_BOOT: u32 = 13;
const KIND_TOXIC_SLOP: u32 = 14;

// Authentic 625 Sandwich Stacker palette anchored to `flash/decoded/sandwich-stacker/meta.json`
const C_WALL_CREAM: u32 = hex(0xfdf9df);
const C_WALL_WARM: u32 = hex(0xeef0a7);
const C_TILE_ALT: u32 = hex(0xbadde3);
const C_TILE_GROUT: u32 = hex(0xdbe8d8);
const C_SKY_WINDOW: u32 = hex(0x88cde8);
const C_WOOD_DARK: u32 = hex(0x934500);
const C_WOOD_MID: u32 = hex(0xc26e24);
const C_WOOD_LIGHT: u32 = hex(0xf2d579);
const C_TEAL: u32 = hex(0x27b382);
const C_TEAL_DARK: u32 = hex(0x167a57);
const C_TEAL_LIGHT: u32 = hex(0x63d9ad);

const C_FUR_BASE: u32 = hex(0xf2d579);
const C_FUR_SHADE: u32 = hex(0xd7bc09);
const C_FUR_LIGHT: u32 = hex(0xf7e891);
const C_MOUTH_RED: u32 = hex(0xd35656);
const C_CHEF_WHITE: u32 = hex(0xfffcf2);
const C_PLATE_SILVER: u32 = hex(0xcccccc);
const C_PLATE_SHINE: u32 = hex(0xffffff);
const C_PLATE_RIM: u32 = hex(0x8ea6b0);

const C_BUN_CRUST: u32 = hex(0xd88824);
const C_BUN_DARK: u32 = hex(0x934500);
const C_BUN_CRUMB: u32 = hex(0xf7e891);
const C_BUN_SESAME: u32 = hex(0xfdf9df);
const C_PATTY: u32 = hex(0x7c361a);
const C_PATTY_SEAR: u32 = hex(0x401809);
const C_PATTY_JUICE: u32 = hex(0xad4334);
const C_CHEESE: u32 = hex(0xfefa47);
const C_CHEESE_SHADE: u32 = hex(0xe0a10d);
const C_LETTUCE: u32 = hex(0x3dc456);
const C_LETTUCE_EDGE: u32 = hex(0xcadac2);
const C_LETTUCE_DARK: u32 = hex(0x1b7a34);
const C_TOMATO_SKIN: u32 = hex(0xad2a2a);
const C_TOMATO_FLESH: u32 = hex(0xe84d4d);
const C_BACON_MEAT: u32 = hex(0xad4334);
const C_BACON_FAT: u32 = hex(0xfee5e5);
const C_EGG_WHITE: u32 = hex(0xfffdf5);
const C_EGG_YOLK: u32 = hex(0xffb41a);
const C_ONION_OUTER: u32 = hex(0xa95ec4);
const C_ONION_INNER: u32 = hex(0xf2d6ff);
const C_PICKLE_RIND: u32 = hex(0x1f6e2d);
const C_PICKLE_CORE: u32 = hex(0x7ce063);
const C_AVOCADO_PEEL: u32 = hex(0x285c22);
const C_AVOCADO_MEAT: u32 = hex(0x9be356);
const C_AVOCADO_CORE: u32 = hex(0xe7f5a8);

const C_ROT_GREEN: u32 = hex(0x7ad629);
const C_ROT_PURPLE: u32 = hex(0x703994);
const C_ROT_SLUDGE: u32 = hex(0x4b5c3b);
const C_BONE_GREY: u32 = hex(0xbec7b4);
const C_BONE_DARK: u32 = hex(0x6d7866);
const C_BOOT_BROWN: u32 = hex(0x5b4630);
const C_BOOT_SOLE: u32 = hex(0x29241e);
const C_APPLE_BRUISE: u32 = hex(0x7a3c4c);
const C_APPLE_CORE: u32 = hex(0xb89a67);

const C_HUD_BG: u32 = hex(0x1a1410);
const C_HUD_LINE: u32 = hex(0xd7bc09);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x1b1714);
const C_GOLD: u32 = hex(0xfefa47);
const C_HEART_RED: u32 = hex(0xe63c4b);
const C_HEART_EMPTY: u32 = hex(0x453a35);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct StackLayer {
    pub kind: u32,
    pub flip: i32,
    pub base_dx: f32,
    pub sway_x: f32,
    pub sway_vx: f32,
    pub rot: f32,
    pub squish: f32,
}
unsafe impl Plain for StackLayer {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FallingItem {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub rot: f32,
    pub rot_vel: f32,
    pub kind: u32,
    pub flip: i32,
    pub active: u32,
}
unsafe impl Plain for FallingItem {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub lives: u32,
    pub level: u32,
    pub sandwiches_made: u32,
    pub ingredients_caught: u32,
    pub stack_len: u32,
    pub max_stack: u32,
    pub next_bonus_life: u32,
    pub elapsed_ms: i32,
    pub game_over: u32,
    pub gameover_emitted: u32,
    pub ptr_active: u32,
    pub ptr_down: u32,
    pub ptr_seen: u32,
    pub last_good_kind: u32,
    pub next_flip: i32,
    pub spawns_since_bread: u32,
    pub bread_threshold: u32,
    pub spawns_total: u32,
    pub player_x: f32,
    pub player_vx: f32,
    pub prev_vx: f32,
    pub smooth_vx: f32,
    pub ptr_target_x: f32,
    pub last_ptr_x: f32,
    pub last_spawn_x: f32,
    pub cam_y: f32,
    pub fall_speed: f32,
    pub plate_speed: f32,
    pub spawn_timer: f32,
    pub spawn_interval: f32,
    pub swallow_timer: f32,
    pub yark_timer: f32,
    pub toaster_timer: f32,
    pub hurt_flash: f32,
    pub stack: [StackLayer; MAX_STACK],
    pub falling: [FallingItem; MAX_FALLING],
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
            lives: MAX_LIVES,
            level: 1,
            sandwiches_made: 0,
            ingredients_caught: 0,
            stack_len: 0,
            max_stack: 0,
            next_bonus_life: 1000,
            elapsed_ms: 0,
            game_over: 0,
            gameover_emitted: 0,
            ptr_active: 0,
            ptr_down: 0,
            ptr_seen: 0,
            last_good_kind: 0,
            next_flip: 1,
            spawns_since_bread: 0,
            bread_threshold: 7,
            spawns_total: 0,
            player_x: STAGE_W * 0.5,
            player_vx: 0.0,
            prev_vx: 0.0,
            smooth_vx: 0.0,
            ptr_target_x: STAGE_W * 0.5,
            last_ptr_x: 0.0,
            last_spawn_x: STAGE_W * 0.5,
            cam_y: 0.0,
            fall_speed: 7.0 * FLASH_FPS,
            plate_speed: 11.5 * FLASH_FPS,
            spawn_timer: 0.16,
            spawn_interval: 1.02,
            swallow_timer: 0.0,
            yark_timer: 0.0,
            toaster_timer: 0.0,
            hurt_flash: 0.0,
            stack: [StackLayer::default(); MAX_STACK],
            falling: [FallingItem::default(); MAX_FALLING],
        }
    }
}

pub struct SandwichStacker {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    anim_phase: f32,
    hover_icon: Option<Icon>,
}

impl Default for SandwichStacker {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn is_rotten(kind: u32) -> bool {
    kind >= KIND_FISHBONE
}

#[inline]
fn is_good_filling(kind: u32) -> bool {
    (KIND_PATTY..=KIND_AVOCADO).contains(&kind)
}

fn ingredient_color(kind: u32) -> u32 {
    match kind {
        KIND_PATTY => C_PATTY,
        KIND_CHEESE => C_CHEESE,
        KIND_LETTUCE => C_LETTUCE,
        KIND_TOMATO => C_TOMATO_FLESH,
        KIND_BACON => C_BACON_MEAT,
        KIND_EGG => C_EGG_YOLK,
        KIND_ONION => C_ONION_OUTER,
        KIND_PICKLE => C_PICKLE_CORE,
        KIND_AVOCADO => C_AVOCADO_MEAT,
        KIND_TOP_BUN | KIND_BOTTOM_BUN => C_BUN_CRUST,
        _ => C_ROT_GREEN,
    }
}

fn ingredient_points(kind: u32) -> u32 {
    match kind {
        KIND_PATTY => 50,
        KIND_CHEESE => 40,
        KIND_LETTUCE => 35,
        KIND_TOMATO => 40,
        KIND_BACON => 55,
        KIND_EGG => 50,
        KIND_ONION => 35,
        KIND_PICKLE => 35,
        KIND_AVOCADO => 45,
        _ => 25,
    }
}

fn ingredient_callout(kind: u32) -> &'static str {
    match kind {
        KIND_PATTY => "SIZZLING!",
        KIND_CHEESE => "CHEEZY!",
        KIND_LETTUCE => "CRISP!",
        KIND_TOMATO => "JUICY!",
        KIND_BACON => "CRISPY!",
        KIND_EGG => "SUNNY!",
        KIND_ONION => "ZINGY!",
        KIND_PICKLE => "CRUNCH!",
        KIND_AVOCADO => "CREAMY!",
        _ => "DELICIOUS!",
    }
}

impl SandwichStacker {
    fn is_rush(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn top_world_y(&self) -> f32 {
        PLATE_Y - BOTTOM_BUN_H - (self.s.stack_len as f32) * LAYER_H
    }

    fn top_world_x(&self) -> f32 {
        if self.s.stack_len == 0 {
            self.s.player_x
        } else {
            let top = &self.s.stack[self.s.stack_len as usize - 1];
            self.s.player_x + top.base_dx + top.sway_x
        }
    }

    fn spawn_item(&mut self) {
        let Some(slot) = self.s.falling.iter().position(|f| f.active == 0) else {
            return;
        };

        let rush = self.is_rush();
        let need_bread = self.s.stack_len >= 4
            && (self.s.spawns_since_bread >= self.s.bread_threshold || self.s.stack_len >= (MAX_STACK as u32 - 3));

        let kind = if need_bread {
            self.s.spawns_since_bread = 0;
            self.s.bread_threshold =
                if self.s.stack_len >= (MAX_STACK as u32 - 6) { 3 } else { self.s.rng.range(5, 8) as u32 };
            self.s.toaster_timer = 0.65;
            KIND_TOP_BUN
        } else {
            self.s.spawns_since_bread = self.s.spawns_since_bread.saturating_add(1);
            let hazard_p = if self.s.spawns_total < 2 {
                0.0
            } else if rush {
                (0.34 + (self.s.level.saturating_sub(1) as f32) * 0.018).min(0.46)
            } else {
                (0.26 + (self.s.level.saturating_sub(1) as f32) * 0.015).min(0.38)
            };

            if self.s.rng.float() < hazard_p {
                self.s.rng.range(KIND_FISHBONE as i32, KIND_TOXIC_SLOP as i32) as u32
            } else {
                let mut k = self.s.rng.range(KIND_PATTY as i32, KIND_AVOCADO as i32) as u32;
                if k == self.s.last_good_kind {
                    k = KIND_PATTY + ((k - KIND_PATTY + self.s.rng.range(1, 8) as u32) % 9);
                }
                self.s.last_good_kind = k;
                k
            }
        };

        self.s.spawns_total = self.s.spawns_total.saturating_add(1);
        self.s.next_flip = -self.s.next_flip;
        let flip = if self.s.next_flip >= 0 { 1 } else { -1 };

        // Authentic Flash `distBetweenFallObj` placement around `last_spawn_x`
        let spread = if rush {
            (240.0 - (self.s.level.saturating_sub(1) as f32) * 3.0).max(150.0)
        } else {
            (270.0 - (self.s.level.saturating_sub(1) as f32) * 3.0).max(165.0)
        };
        let lo = PLAY_MIN_X + 12.0;
        let hi = PLAY_MAX_X - 12.0;
        let mut sx = if self.s.spawns_total <= 1 {
            210.0 + self.s.rng.float() * 160.0
        } else {
            let delta = (self.s.rng.float() * 2.0 - 1.0) * spread;
            let raw = self.s.last_spawn_x + delta;
            if raw < lo {
                lo + (lo - raw).min(hi - lo)
            } else if raw > hi {
                hi - (raw - hi).min(hi - lo)
            } else {
                raw
            }
        };

        let spawn_y = -self.s.cam_y - if kind == KIND_TOP_BUN { 24.0 } else { 16.0 };
        // Nudge horizontally if another item just spawned very close at the top
        for other in &self.s.falling {
            if other.active != 0 && (other.y - spawn_y).abs() < 42.0 && (other.x - sx).abs() < 36.0 {
                let shift = if sx < STAGE_W * 0.5 { 44.0 } else { -44.0 };
                sx = (sx + shift).clamp(lo, hi);
            }
        }
        self.s.last_spawn_x = sx;

        let speed_jitter = if kind == KIND_TOP_BUN {
            0.96
        } else if is_rotten(kind) && rush {
            1.04 + self.s.rng.float() * 0.14
        } else {
            0.92 + self.s.rng.float() * 0.16
        };
        let vy = self.s.fall_speed * speed_jitter;
        let rot_vel = if kind == KIND_TOP_BUN { 0.0 } else { (self.s.rng.float() - 0.5) * 1.4 };

        self.s.falling[slot] = FallingItem {
            x: sx,
            y: spawn_y,
            vy,
            rot: (self.s.rng.float() - 0.5) * 0.25,
            rot_vel,
            kind,
            flip,
            active: 1,
        };

        if kind == KIND_TOP_BUN {
            self.fx.burst(&mut self.s.rng, 72.0, COUNTER_Y - 24.0, 10, 85.0, 3.2, 420, C_GOLD, 60.0);
            self.popups.push("TOP BUN!", sx.clamp(90.0, STAGE_W - 90.0), spawn_y + 34.0, 11.5, C_GOLD, 750);
        }
    }

    fn award_score(&mut self, pts: u32) {
        self.s.score = self.s.score.saturating_add(pts);
        if self.s.score > self.s.best {
            self.s.best = self.s.score;
        }
        // Authentic Flash `bonusLife` check every 1000+ pts
        while self.s.score >= self.s.next_bonus_life {
            if self.s.lives < MAX_LIVES {
                self.s.lives += 1;
                self.fx.burst(&mut self.s.rng, self.s.player_x, PLATE_Y - 12.0, 14, 110.0, 4.0, 520, C_HEART_RED, 50.0);
                self.popups.push("+1 LIFE!", self.s.player_x, PLATE_Y - 26.0, 13.0, C_HEART_RED, 950);
            }
            self.s.next_bonus_life = self.s.next_bonus_life.saturating_add(1200);
        }
    }

    fn catch_good_filling(&mut self, item: FallingItem, catch_x: f32, catch_y: f32) -> u32 {
        let n = self.s.stack_len as usize;
        if n >= MAX_STACK {
            // Stack exceeded authentic 28-layer Flash limit without Top Bun -> topples!
            self.s.lives = 0;
            self.s.game_over = 1;
            self.s.gameover_emitted = 1;
            self.shake.trigger(9.0, 460);
            self.fx.burst(&mut self.s.rng, catch_x, catch_y, 26, 170.0, 5.0, 620, C_BUN_CRUST, 140.0);
            self.popups.push(
                "TOO TALL! TOPPLED!",
                catch_x.clamp(110.0, STAGE_W - 110.0),
                catch_y - 16.0,
                13.5,
                C_HEART_RED,
                1100,
            );
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }

        let below_sway = if n == 0 { 0.0 } else { self.s.stack[n - 1].sway_x };
        let rel_dx = (item.x - catch_x).clamp(-6.5, 6.5);
        let below_base = if n == 0 { 0.0 } else { self.s.stack[n - 1].base_dx };
        let base_dx = (below_base + rel_dx * 0.45).clamp(-10.0, 10.0);

        self.s.stack[n] = StackLayer {
            kind: item.kind,
            flip: item.flip,
            base_dx,
            sway_x: below_sway,
            sway_vx: self.s.smooth_vx * 0.06,
            rot: 0.0,
            squish: 1.0,
        };
        self.s.stack_len += 1;
        self.s.ingredients_caught = self.s.ingredients_caught.saturating_add(1);
        if self.s.stack_len > self.s.max_stack {
            self.s.max_stack = self.s.stack_len;
        }

        let rush_mult = if self.is_rush() { 3 } else { 2 };
        let pts = ((ingredient_points(item.kind) + self.s.stack_len * 10) * rush_mult) / 2;
        self.award_score(pts);

        let col = ingredient_color(item.kind);
        self.fx.burst(&mut self.s.rng, item.x, catch_y, 12, 95.0, 3.6, 380, col, 130.0);
        let label = format!("+{} {}", pts, ingredient_callout(item.kind));
        self.popups.push(&label, catch_x.clamp(80.0, STAGE_W - 80.0), catch_y - 14.0, 11.0, C_WHITE, 720);

        if self.s.stack_len == MAX_STACK as u32 {
            // Reached exact 28th layer without Top Bun -> Flash `food28` topple!
            self.s.lives = 0;
            self.s.game_over = 1;
            self.s.gameover_emitted = 1;
            self.shake.trigger(9.0, 460);
            self.fx.burst(&mut self.s.rng, catch_x, catch_y, 26, 170.0, 5.0, 620, C_BUN_CRUST, 140.0);
            self.popups.push(
                "STACK TOPPLED!",
                catch_x.clamp(110.0, STAGE_W - 110.0),
                catch_y - 30.0,
                13.5,
                C_HEART_RED,
                1100,
            );
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }

        wg::EV_HIT
    }

    fn catch_top_bun(&mut self, catch_x: f32, catch_y: f32) -> u32 {
        let layers = self.s.stack_len + 1;
        self.s.ingredients_caught = self.s.ingredients_caught.saturating_add(1);
        if layers > self.s.max_stack {
            self.s.max_stack = layers;
        }

        // Triangular Flash `decompte` bonus: 25 * N * (N + 1) / 2 (boosted in Rush)
        let tri = layers * (layers + 1) / 2;
        let rush_mult = if self.is_rush() { 3 } else { 2 };
        let bonus = (25 * tri * rush_mult) / 2;
        self.award_score(bonus);

        // Bank & clear current sandwich stack, escalate level speeds (`frame_50` constants)
        self.s.stack_len = 0;
        self.s.sandwiches_made = self.s.sandwiches_made.saturating_add(1);
        self.s.level = self.s.level.saturating_add(1);
        self.s.spawns_since_bread = 0;
        self.s.bread_threshold = self.s.rng.range(6, 9) as u32;
        self.s.swallow_timer = 0.65;

        let max_fall = if self.is_rush() { 380.0 } else { 315.0 };
        self.s.fall_speed = (self.s.fall_speed * 1.035).min(max_fall);
        let min_int = if self.is_rush() { 0.38 } else { 0.56 };
        self.s.spawn_interval = (self.s.spawn_interval * 0.96).max(min_int);
        self.s.plate_speed = (self.s.plate_speed * 1.015).min(420.0);

        self.fx.burst(&mut self.s.rng, catch_x, catch_y, 24, 150.0, 4.6, 560, C_GOLD, 120.0);
        self.fx.burst(&mut self.s.rng, catch_x, catch_y - 6.0, 14, 120.0, 3.8, 480, C_WHITE, 90.0);
        self.fx.emit(catch_x, catch_y, 0.0, 0.0, 0.0, 0.0, 6.0, 42.0, C_GOLD, 0.9, 320, true);
        self.shake.trigger(3.8, 220);

        let label = format!("+STACK x {}! +{}", layers, bonus);
        self.popups.push(&label, catch_x.clamp(100.0, STAGE_W - 100.0), catch_y - 22.0, 14.0, C_GOLD, 1050);

        wg::EV_LEVEL
    }

    fn catch_rotten(&mut self, item: FallingItem, catch_y: f32) -> u32 {
        if self.s.lives > 0 {
            self.s.lives -= 1;
        }
        self.s.yark_timer = 0.72;
        self.s.hurt_flash = 0.45;
        self.shake.trigger(7.0, 340);

        self.fx.burst(&mut self.s.rng, item.x, catch_y, 18, 130.0, 5.2, 540, C_ROT_GREEN, -25.0);
        self.fx.burst(&mut self.s.rng, item.x, catch_y, 12, 95.0, 4.4, 480, C_ROT_PURPLE, -15.0);
        self.fx.emit(item.x, catch_y, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_ROT_GREEN, 0.85, 280, true);

        if self.s.lives == 0 {
            self.s.game_over = 1;
            self.s.gameover_emitted = 1;
            self.popups.push(
                "YARK! GAME OVER!",
                item.x.clamp(100.0, STAGE_W - 100.0),
                catch_y - 20.0,
                13.5,
                C_HEART_RED,
                1100,
            );
            wg::EV_GAMEOVER | wg::EV_LOSE
        } else {
            self.popups.push(
                "YARK! -1 LIFE",
                item.x.clamp(90.0, STAGE_W - 90.0),
                catch_y - 18.0,
                12.5,
                C_ROT_GREEN,
                850,
            );
            wg::EV_LOSE
        }
    }

    fn step_physics(&mut self, sub_ms: i32, move_dir: f32) -> u32 {
        let dt_s = sub_ms as f32 / 1000.0;
        let prev_x = self.s.player_x;

        if move_dir != 0.0 {
            self.s.player_x = (self.s.player_x + move_dir * self.s.plate_speed * dt_s).clamp(PLAY_MIN_X, PLAY_MAX_X);
        } else if self.s.ptr_active != 0 {
            let max_step = self.s.plate_speed * 1.95 * dt_s;
            self.s.player_x =
                tween::approach(self.s.player_x, self.s.ptr_target_x, max_step).clamp(PLAY_MIN_X, PLAY_MAX_X);
            if (self.s.player_x - self.s.ptr_target_x).abs() < 0.25 && self.s.ptr_down == 0 {
                self.s.ptr_active = 0;
            }
        }

        let vx = (self.s.player_x - prev_x) / dt_s.max(0.0005);
        let accel_x = ((vx - self.s.prev_vx) / dt_s.max(0.0005)).clamp(-3600.0, 3600.0);
        self.s.prev_vx = vx;
        self.s.player_vx = vx;
        self.s.smooth_vx = tween::damp(self.s.smooth_vx, vx, 18.0, sub_ms);

        // Harmonic stack sway physics via `tween::damp` proportional to horizontal acceleration
        let len = self.s.stack_len as usize;
        for i in 0..len {
            let below_sway = if i == 0 { 0.0 } else { self.s.stack[i - 1].sway_x };
            let h_factor = (i + 1) as f32;
            let layer = &mut self.s.stack[i];

            let air_drag_target = below_sway - self.s.smooth_vx * (0.0045 * h_factor).min(0.11);
            let spring_k = 46.0;
            layer.sway_vx += (air_drag_target - layer.sway_x) * spring_k * dt_s;
            layer.sway_vx -= accel_x * (0.016 + 0.0045 * h_factor) * dt_s;
            layer.sway_vx = tween::damp(layer.sway_vx, 0.0, 5.2, sub_ms).clamp(-420.0, 420.0);

            layer.sway_x += layer.sway_vx * dt_s;
            let max_step = 3.8;
            layer.sway_x = layer.sway_x.clamp(below_sway - max_step, below_sway + max_step).clamp(-40.0, 40.0);
            layer.rot = ((layer.sway_x - below_sway) * 0.055).clamp(-0.26, 0.26);
            layer.squish = tween::damp(layer.squish, 0.0, 14.0, sub_ms);
        }

        // Smooth camera scroll upward when stack grows tall (`Screen::with_offset`)
        let top_y = self.top_world_y();
        let target_cam_y = (166.0 - top_y).max(0.0);
        self.s.cam_y = tween::damp(self.s.cam_y, target_cam_y, 7.5, sub_ms);

        // Spawn falling ingredients/hazards
        self.s.spawn_timer -= dt_s;
        if self.s.spawn_timer <= 0.0 {
            self.spawn_item();
            let jitter = 0.85 + self.s.rng.float() * 0.30;
            self.s.spawn_timer = (self.s.spawn_interval * jitter).max(0.28);
        }

        let mut events = 0u32;
        for idx in 0..MAX_FALLING {
            if self.s.falling[idx].active == 0 {
                continue;
            }
            let prev_y = self.s.falling[idx].y;
            self.s.falling[idx].y += self.s.falling[idx].vy * dt_s;
            self.s.falling[idx].rot += self.s.falling[idx].rot_vel * dt_s;
            let item = self.s.falling[idx];

            let catch_y = self.top_world_y();
            let catch_x = self.top_world_x();
            let hit_half_w = if is_rotten(item.kind) { 24.0 } else { 31.5 };

            if item.y >= catch_y - 6.0 && prev_y <= catch_y + 12.0 && (item.x - catch_x).abs() <= hit_half_w {
                self.s.falling[idx].active = 0;
                if item.kind == KIND_TOP_BUN {
                    events |= self.catch_top_bun(catch_x, catch_y);
                } else if is_rotten(item.kind) {
                    events |= self.catch_rotten(item, catch_y);
                    if self.s.game_over != 0 {
                        return events;
                    }
                } else {
                    events |= self.catch_good_filling(item, catch_x, catch_y);
                    if self.s.game_over != 0 {
                        return events;
                    }
                }
            } else if item.y > COUNTER_Y + 46.0 {
                self.s.falling[idx].active = 0;
            }
        }

        events
    }

    fn draw_kitchen_backdrop(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let cam_y = self.s.cam_y;
        let world_top = vy0 - cam_y - 40.0;
        let world_bot = vy1 - cam_y + 40.0;

        // Checkered cartoon kitchen wall tiles above the counter
        let tile_sz = 36.0;
        let tile_bot = COUNTER_Y.min(world_bot);
        if tile_bot > world_top {
            let ix0 = (vx0 / tile_sz).floor() as i32 - 1;
            let ix1 = (vx1 / tile_sz).ceil() as i32 + 1;
            let iy0 = (world_top / tile_sz).floor() as i32 - 1;
            let iy1 = (tile_bot / tile_sz).ceil() as i32;
            for iy in iy0..=iy1 {
                let ty = iy as f32 * tile_sz;
                let th = (tile_bot - ty).min(tile_sz);
                if th <= 0.0 {
                    continue;
                }
                for ix in ix0..=ix1 {
                    let tx = ix as f32 * tile_sz;
                    let alt = (ix + iy).rem_euclid(2) == 0;
                    let c = if ty < 0.0 {
                        if alt {
                            C_WALL_WARM
                        } else {
                            C_WALL_CREAM
                        }
                    } else if alt {
                        C_WALL_CREAM
                    } else {
                        mix(C_TILE_ALT, C_WALL_CREAM, 0.34)
                    };
                    s.rect(tx + 0.6, ty + 0.6, tile_sz - 1.2, th - 1.2, 1.5, c, 0.92);
                }
            }
        }

        // Kitchen window on back wall
        let win_x = 205.0;
        let win_y = 54.0;
        let win_w = 170.0;
        let win_h = 98.0;
        if win_y + win_h >= world_top && win_y <= world_bot {
            s.rect(win_x - 5.0, win_y - 5.0, win_w + 10.0, win_h + 10.0, 6.0, C_WOOD_DARK, 1.0);
            s.rect_grad(win_x, win_y, win_w, win_h, 3.0, C_SKY_WINDOW, C_TILE_ALT, 1.0);
            // Fluffy cartoon clouds in window
            s.disc(win_x + 40.0, win_y + 38.0, 14.0, C_WHITE, 0.85);
            s.disc(win_x + 54.0, win_y + 34.0, 17.0, C_WHITE, 0.85);
            s.disc(win_x + 69.0, win_y + 40.0, 13.0, C_WHITE, 0.85);
            s.disc(win_x + 124.0, win_y + 52.0, 12.0, C_WHITE, 0.78);
            s.disc(win_x + 137.0, win_y + 49.0, 15.0, C_WHITE, 0.78);
            // Warm sun corner
            s.disc(win_x + 148.0, win_y + 22.0, 12.0, C_GOLD, 0.9);
            // Window mullions
            s.rect(win_x + win_w * 0.5 - 2.5, win_y, 5.0, win_h, 0.0, C_CHEF_WHITE, 1.0);
            s.rect(win_x, win_y + win_h * 0.5 - 2.5, win_w, 5.0, 0.0, C_CHEF_WHITE, 1.0);
            s.rect_outline(win_x, win_y, win_w, win_h, 3.0, 2.5, C_CHEF_WHITE, 1.0);
            // Curtains
            s.poly(
                &[(win_x, win_y), (win_x + 24.0, win_y), (win_x + 12.0, win_y + 52.0), (win_x, win_y + win_h)],
                C_MOUTH_RED,
                0.85,
            );
            s.poly(
                &[
                    (win_x + win_w - 24.0, win_y),
                    (win_x + win_w, win_y),
                    (win_x + win_w, win_y + win_h),
                    (win_x + win_w - 12.0, win_y + 52.0),
                ],
                C_MOUTH_RED,
                0.85,
            );
            // Windowsill
            s.rect(win_x - 10.0, win_y + win_h + 2.0, win_w + 20.0, 7.0, 2.5, C_WOOD_MID, 1.0);
        }

        // Left & right kitchen shelves / hanging utensils
        if 76.0 >= world_top && 46.0 <= world_bot {
            s.rect(24.0, 74.0, 118.0, 8.0, 2.0, C_WOOD_DARK, 1.0);
            s.rect(28.0, 72.0, 110.0, 4.0, 1.0, C_WOOD_MID, 1.0);
            // Condiment jars on shelf
            s.rect(38.0, 52.0, 14.0, 20.0, 3.0, C_TOMATO_FLESH, 1.0);
            s.rect(40.0, 48.0, 10.0, 4.0, 1.0, C_GOLD, 1.0);
            s.rect(60.0, 50.0, 14.0, 22.0, 3.0, C_GOLD, 1.0);
            s.rect(62.0, 46.0, 10.0, 4.0, 1.0, C_TOMATO_SKIN, 1.0);
            s.rect(84.0, 55.0, 18.0, 17.0, 3.0, C_TEAL, 1.0);

            // Right wall hanging menu sign & pans
            s.rect(442.0, 52.0, 112.0, 44.0, 5.0, C_WOOD_DARK, 1.0);
            s.rect(446.0, 56.0, 104.0, 36.0, 3.0, C_TEAL_DARK, 1.0);
            s.text_c("625 DELI", 498.0, 67.0, 10.0, C_GOLD, 1.0);
            let lvl_lbl = format!("ORDER #{}", self.s.level);
            s.text_c(&lvl_lbl, 498.0, 81.0, 9.5, C_WALL_CREAM, 1.0);
        }

        // Upper altitude height markers when camera scrolls high!
        if world_top < 0.0 {
            for mark in [10u32, 15, 20, 25] {
                let my = PLATE_Y - BOTTOM_BUN_H - (mark as f32) * LAYER_H;
                if my >= world_top && my <= world_bot {
                    s.line(vx0 + 12.0, my, vx1 - 12.0, my, 0.7, C_TEAL_DARK, 0.22);
                    let tag = format!("{}x", mark);
                    s.rect(14.0, my - 9.0, 32.0, 18.0, 4.0, C_TEAL_DARK, 0.8);
                    s.text_c(&tag, 30.0, my, 9.5, C_GOLD, 1.0);
                    s.rect(STAGE_W - 46.0, my - 9.0, 32.0, 18.0, 4.0, C_TEAL_DARK, 0.8);
                    s.text_c(&tag, STAGE_W - 30.0, my, 9.5, C_GOLD, 1.0);
                }
            }
            // Decorative kitchen bunting/pennants up high
            let bun_y = -62.0;
            if bun_y >= world_top - 20.0 && bun_y <= world_bot {
                s.line(vx0, bun_y, vx1, bun_y, 1.2, C_WOOD_DARK, 0.75);
                let mut px = 18.0;
                let mut idx = 0;
                while px < STAGE_W - 18.0 {
                    let col = match idx % 3 {
                        0 => C_MOUTH_RED,
                        1 => C_GOLD,
                        _ => C_TEAL,
                    };
                    s.tri((px, bun_y), (px + 22.0, bun_y), (px + 11.0, bun_y + 18.0), col, 0.9);
                    px += 26.0;
                    idx += 1;
                }
            }
        }

        // Kitchen countertop + backsplash molding + cabinets
        if world_bot >= COUNTER_Y - 36.0 {
            let full_w = vx1 - vx0 + 4.0;
            // Teal backsplash molding strip
            s.rect(vx0 - 2.0, COUNTER_Y - 10.0, full_w, 10.0, 0.0, C_TEAL, 1.0);
            s.line(vx0 - 2.0, COUNTER_Y - 10.0, vx1 + 2.0, COUNTER_Y - 10.0, 1.0, C_TEAL_LIGHT, 0.8);
            // Warm wooden counter surface
            s.rect_grad(vx0 - 2.0, COUNTER_Y, full_w, 14.0, 0.0, C_WOOD_LIGHT, C_WOOD_MID, 1.0);
            s.rect(vx0 - 2.0, COUNTER_Y + 14.0, full_w, 6.0, 0.0, C_WOOD_DARK, 1.0);
            // Counter cabinets below
            let cab_h = (world_bot - (COUNTER_Y + 20.0)).max(50.0);
            s.rect_grad(vx0 - 2.0, COUNTER_Y + 20.0, full_w, cab_h, 0.0, C_TEAL_DARK, hex(0x0f543c), 1.0);
            // Subtle cabinet door panels
            let mut cx = 24.0;
            while cx < STAGE_W - 60.0 {
                s.rect_outline(cx, COUNTER_Y + 26.0, 86.0, 56.0, 4.0, 1.4, C_TEAL, 0.55);
                s.disc(cx + 76.0, COUNTER_Y + 46.0, 2.8, C_GOLD, 0.85);
                cx += 110.0;
            }

            // Counter Toaster on far left (pops when Top Bun spawns, matching Flash `toaster.play()`)
            let pop =
                if self.s.toaster_timer > 0.0 { (self.s.toaster_timer * 14.0).sin().abs() * 5.0 + 3.0 } else { 0.0 };
            let tx = 14.0;
            let ty = COUNTER_Y - 26.0;
            // Golden toast peeking out
            s.rect(tx + 7.0, ty - 6.0 - pop, 12.0, 10.0, 2.5, C_BUN_CRUST, 1.0);
            s.rect(tx + 21.0, ty - 6.0 - pop, 12.0, 10.0, 2.5, C_BUN_CRUST, 1.0);
            // Toaster chrome body
            s.rect_grad_h(tx, ty, 40.0, 26.0, 5.0, C_PLATE_RIM, C_PLATE_SILVER, 1.0);
            s.rect(tx + 5.0, ty + 4.0, 5.0, 18.0, 2.0, C_PLATE_SHINE, 0.65);
            let glow = if self.s.toaster_timer > 0.0 { C_GOLD } else { C_MOUTH_RED };
            s.disc(tx + 33.0, ty + 18.0, 2.5, glow, 1.0);
        }
    }

    fn draw_player_625(&self, s: &mut Screen) {
        let px = self.s.player_x;
        let py = COUNTER_Y;
        let speed_ratio = (self.s.smooth_vx / 260.0).clamp(-1.0, 1.0);
        let run_bob = if self.s.smooth_vx.abs() > 14.0 {
            (self.anim_phase * 2.2).sin().abs() * 2.6
        } else {
            (self.anim_phase * 0.6).sin() * 0.8
        };
        let stride = if self.s.smooth_vx.abs() > 14.0 { (self.anim_phase * 2.2).sin() * 6.0 } else { 0.0 };

        // Ground shadow on counter
        s.ellipse(px, py + 2.0, 26.0, 4.5, C_BLACK, 0.25);

        let yark_t = (self.s.yark_timer / 0.72).clamp(0.0, 1.0);
        let fur = mix(C_ROT_GREEN, C_FUR_BASE, yark_t * 0.45);
        let fur_dark = mix(C_ROT_SLUDGE, C_FUR_SHADE, yark_t * 0.45);
        let tilt = speed_ratio * 0.08;
        let xf = Transform::trs(px, py - 24.0 - run_bob, tilt, 1.0, 1.0);

        // Little feet pattering on counter
        let (fl, fr) = (xf.apply(-9.0 - stride * 0.6, 22.0), xf.apply(9.0 + stride * 0.6, 22.0));
        s.ellipse(fl.0, fl.1, 7.0, 3.6, fur_dark, 1.0);
        s.ellipse(fr.0, fr.1, 7.0, 3.6, fur_dark, 1.0);

        // Chubby Experiment 625 torso + white/teal chef apron
        let tc = xf.apply(0.0, 10.0);
        s.ellipse(tc.0, tc.1, 17.0, 14.0, fur, 1.0);
        let belly = xf.apply(0.0, 12.0);
        s.ellipse(belly.0, belly.1, 11.5, 10.5, C_FUR_LIGHT, 0.9);
        // Teal chef neckerchief
        let neck = [(-10.0, 1.0), (10.0, 1.0), (4.0, 7.0), (-4.0, 7.0)];
        s.fill_poly_xf(&neck, &xf, C_TEAL, 1.0);

        // Floppy koala-like alien ears
        let ear_l = [(-13.0, -7.0), (-26.0, -10.0), (-27.0, -1.0), (-15.0, 1.0)];
        let ear_r = [(13.0, -7.0), (26.0, -10.0), (27.0, -1.0), (15.0, 1.0)];
        s.fill_poly_xf(&ear_l, &xf, fur_dark, 1.0);
        s.fill_poly_xf(&ear_r, &xf, fur_dark, 1.0);
        let ear_li = [(-15.0, -5.0), (-23.0, -7.5), (-23.5, -2.0), (-16.0, -0.5)];
        let ear_ri = [(15.0, -5.0), (23.0, -7.5), (23.5, -2.0), (16.0, -0.5)];
        s.fill_poly_xf(&ear_li, &xf, C_MOUTH_RED, 0.55);
        s.fill_poly_xf(&ear_ri, &xf, C_MOUTH_RED, 0.55);

        // Round head
        let hc = xf.apply(0.0, -4.0);
        s.ellipse(hc.0, hc.1, 16.5, 13.0, fur, 1.0);

        // Eyes & expressions
        let (el, er) = (xf.apply(-6.5, -7.0), xf.apply(6.5, -7.0));
        if self.s.game_over != 0 || self.s.yark_timer > 0.0 {
            // Squint/X eyes for YARK or Game Over
            s.line(el.0 - 2.5, el.1 - 2.0, el.0 + 2.5, el.1 + 2.0, 1.0, C_BLACK, 1.0);
            s.line(el.0 - 2.5, el.1 + 2.0, el.0 + 2.5, el.1 - 2.0, 1.0, C_BLACK, 1.0);
            s.line(er.0 - 2.5, er.1 - 2.0, er.0 + 2.5, er.1 + 2.0, 1.0, C_BLACK, 1.0);
            s.line(er.0 - 2.5, er.1 + 2.0, er.0 + 2.5, er.1 - 2.0, 1.0, C_BLACK, 1.0);
        } else if self.s.swallow_timer > 0.0 {
            // Happy crescent eyes while swallowing
            s.arc(el.0, el.1 + 1.5, 3.2, PI * 1.15, PI * 1.85, 1.0, C_BLACK, 1.0);
            s.arc(er.0, er.1 + 1.5, 3.2, PI * 1.15, PI * 1.85, 1.0, C_BLACK, 1.0);
        } else {
            s.disc(el.0, el.1, 3.4, C_WHITE, 1.0);
            s.disc(er.0, er.1, 3.4, C_WHITE, 1.0);
            let look = speed_ratio * 1.1;
            s.disc(el.0 + look, el.1 - 0.5, 1.9, C_BLACK, 1.0);
            s.disc(er.0 + look, er.1 - 0.5, 1.9, C_BLACK, 1.0);
            s.disc(el.0 + look - 0.6, el.1 - 1.1, 0.7, C_WHITE, 1.0);
            s.disc(er.0 + look - 0.6, er.1 - 1.1, 0.7, C_WHITE, 1.0);
        }

        // Mouth: Yark grimace / Happy Swallow / Grin
        let mc = xf.apply(0.0, 1.2);
        if self.s.yark_timer > 0.0 {
            s.ellipse(mc.0, mc.1 + 1.0, 6.0, 3.2, C_ROT_PURPLE, 1.0);
            s.ellipse(mc.0 + 2.0, mc.1 + 4.5, 3.2, 4.0, C_ROT_GREEN, 1.0);
        } else if self.s.swallow_timer > 0.0 {
            s.ellipse(mc.0, mc.1, 8.5, 5.2, C_MOUTH_RED, 1.0);
            s.disc(mc.0 - 9.0, mc.1 - 2.0, 3.0, C_MOUTH_RED, 0.45);
            s.disc(mc.0 + 9.0, mc.1 - 2.0, 3.0, C_MOUTH_RED, 0.45);
        } else {
            s.arc(mc.0, mc.1 - 2.0, 6.5, 0.25, PI - 0.25, 0.9, C_WOOD_DARK, 1.0);
        }

        // Experiment 625's signature big teal alien nose
        let nose = xf.apply(0.0, -3.5);
        s.ellipse(nose.0, nose.1, 5.2, 3.6, C_TEAL, 1.0);
        s.disc(nose.0 - 1.5, nose.1 - 1.2, 1.2, C_TEAL_LIGHT, 0.85);

        // Raised arms holding up the serving platter at PLATE_Y
        let plate_y = PLATE_Y;
        let (sl, sr) = (xf.apply(-14.0, 3.0), xf.apply(14.0, 3.0));
        s.line(sl.0, sl.1, px - 20.0, plate_y + 3.0, 3.2, fur, 1.0);
        s.line(sr.0, sr.1, px + 20.0, plate_y + 3.0, 3.2, fur, 1.0);
        s.disc(px - 20.0, plate_y + 3.0, 3.4, fur_dark, 1.0);
        s.disc(px + 20.0, plate_y + 3.0, 3.4, fur_dark, 1.0);

        // Serving platter (silver tray)
        s.ellipse(px, plate_y + 1.5, 35.0, 5.2, C_PLATE_RIM, 1.0);
        s.ellipse(px, plate_y, 34.0, 4.6, C_PLATE_SILVER, 1.0);
        s.ellipse(px, plate_y - 0.8, 26.0, 2.4, C_PLATE_SHINE, 0.75);

        // Dizzy stars on Game Over
        if self.s.game_over != 0 {
            for k in 0..3 {
                let ang = self.anim_phase * 2.8 + k as f32 * (TAU / 3.0);
                let sx = px + ang.cos() * 20.0;
                let sy = py - 50.0 + ang.sin() * 5.0;
                s.disc(sx, sy, 2.8, C_GOLD, 0.95);
            }
        }
    }

    fn draw_ingredient(&self, s: &mut Screen, kind: u32, x: f32, y: f32, rot: f32, flip: i32, squish: f32) {
        let sx = (flip as f32) * (1.0 + squish * 0.16);
        let sy = 1.0 - squish * 0.22;
        let xf = Transform::trs(x, y, rot, sx, sy);

        match kind {
            KIND_BOTTOM_BUN => {
                let c0 = xf.apply(0.0, 0.0);
                s.ellipse(c0.0, c0.1 + 1.0, 29.0, 6.2, C_BUN_DARK, 1.0);
                let body = [(-27.0, -4.0), (27.0, -4.0), (25.0, 3.0), (-25.0, 3.0)];
                s.fill_poly_xf(&body, &xf, C_BUN_CRUST, 1.0);
                let top = xf.apply(0.0, -3.5);
                s.ellipse(top.0, top.1, 26.5, 3.2, C_BUN_CRUMB, 1.0);
            }
            KIND_TOP_BUN => {
                // Lush golden sesame-seed dome bun
                let base = xf.apply(0.0, 1.5);
                s.ellipse(base.0, base.1, 30.0, 5.2, C_BUN_DARK, 1.0);
                let dome = [
                    (-29.0, 1.5),
                    (-26.0, -6.5),
                    (-15.0, -12.0),
                    (0.0, -13.5),
                    (15.0, -12.0),
                    (26.0, -6.5),
                    (29.0, 1.5),
                ];
                s.fill_poly_xf(&dome, &xf, C_BUN_CRUST, 1.0);
                let hl = [(-19.0, -5.0), (-9.0, -10.5), (9.0, -10.5), (19.0, -5.0), (0.0, -4.0)];
                s.fill_poly_xf(&hl, &xf, C_BUN_CRUMB, 0.55);
                s.polyline_xf(&dome, true, &xf, 0.65, C_BUN_DARK, 0.85);
                // Crisp sesame seeds
                for &(lx, ly) in &[(-14.0, -6.5), (-5.0, -9.5), (4.5, -9.2), (14.0, -6.0), (-9.0, -4.5), (9.0, -4.2)] {
                    let pt = xf.apply(lx, ly);
                    s.ellipse(pt.0, pt.1, 2.2, 1.1, C_BUN_SESAME, 0.96);
                }
            }
            KIND_PATTY => {
                let rim = xf.apply(0.0, 1.0);
                s.ellipse(rim.0, rim.1, 28.0, 6.2, C_PATTY_SEAR, 1.0);
                let core = xf.apply(0.0, -0.5);
                s.ellipse(core.0, core.1, 27.0, 5.4, C_PATTY, 1.0);
                // Sear grill marks
                for dx in [-14.0, -4.0, 6.0, 16.0] {
                    let a = xf.apply(dx - 3.0, -3.5);
                    let b = xf.apply(dx + 3.0, 2.0);
                    s.line(a.0, a.1, b.0, b.1, 1.0, C_PATTY_SEAR, 0.8);
                }
                let ju = xf.apply(-8.0, -2.5);
                s.ellipse(ju.0, ju.1, 9.0, 1.4, C_PATTY_JUICE, 0.5);
            }
            KIND_CHEESE => {
                let slice = [(-27.0, -3.5), (27.0, -3.5), (29.0, 1.5), (-29.0, 1.5)];
                s.fill_poly_xf(&slice, &xf, C_CHEESE_SHADE, 1.0);
                let top = [(-26.0, -4.0), (26.0, -4.0), (27.0, 0.0), (-27.0, 0.0)];
                s.fill_poly_xf(&top, &xf, C_CHEESE, 1.0);
                // Melted corner cheddar drips hanging downward!
                let drip1 = [(-17.0, 0.5), (-7.0, 0.5), (-11.5, 9.0)];
                let drip2 = [(8.0, 0.5), (20.0, 0.5), (14.5, 10.5)];
                let drip3 = [(-2.0, 0.5), (5.0, 0.5), (1.5, 6.5)];
                s.fill_poly_xf(&drip1, &xf, C_CHEESE, 1.0);
                s.fill_poly_xf(&drip2, &xf, C_CHEESE, 1.0);
                s.fill_poly_xf(&drip3, &xf, C_CHEESE_SHADE, 1.0);
                let d1 = xf.apply(-11.5, 8.5);
                let d2 = xf.apply(14.5, 9.8);
                s.disc(d1.0, d1.1, 2.0, C_CHEESE, 1.0);
                s.disc(d2.0, d2.1, 2.2, C_CHEESE, 1.0);
            }
            KIND_LETTUCE => {
                // Ruffled scalloped lettuce lobes
                for &(lx, ly, r) in
                    &[(-22.0, 0.0, 6.5), (-11.0, -1.5, 7.2), (0.0, 0.5, 7.5), (11.0, -1.5, 7.2), (22.0, 0.0, 6.5)]
                {
                    let pt = xf.apply(lx, ly);
                    s.disc(pt.0, pt.1, r, C_LETTUCE_DARK, 1.0);
                    s.disc(pt.0, pt.1 - 0.8, r * 0.82, C_LETTUCE, 1.0);
                }
                let rib = xf.apply(0.0, -1.5);
                s.ellipse(rib.0, rib.1, 21.0, 2.2, C_LETTUCE_EDGE, 0.72);
            }
            KIND_TOMATO => {
                // Two overlapping juicy tomato slices
                for dx in [-11.5, 11.5] {
                    let c = xf.apply(dx, 0.0);
                    s.ellipse(c.0, c.1 + 1.0, 15.5, 5.2, C_TOMATO_SKIN, 1.0);
                    s.ellipse(c.0, c.1 - 0.4, 14.2, 4.4, C_TOMATO_FLESH, 1.0);
                    for sdx in [-6.0, -2.0, 2.5, 6.5] {
                        let sp = xf.apply(dx + sdx, -0.5);
                        s.disc(sp.0, sp.1, 0.95, C_BUN_CRUMB, 0.9);
                    }
                }
            }
            KIND_BACON => {
                // Wavy marbled crispy bacon strip
                let strip = [
                    (-27.0, -2.0),
                    (-15.0, -5.0),
                    (0.0, -1.5),
                    (15.0, -5.0),
                    (27.0, -1.5),
                    (27.0, 3.0),
                    (15.0, -0.2),
                    (0.0, 3.5),
                    (-15.0, -0.2),
                    (-27.0, 2.8),
                ];
                s.fill_poly_xf(&strip, &xf, C_BACON_MEAT, 1.0);
                let fat = [(-24.0, -0.5), (-15.0, -3.2), (0.0, 0.5), (15.0, -3.0), (24.0, 0.2)];
                s.polyline_xf(&fat, false, &xf, 1.1, C_BACON_FAT, 0.88);
                s.polyline_xf(&strip, true, &xf, 0.55, C_PATTY_SEAR, 0.75);
            }
            KIND_EGG => {
                // Sunny-side-up fried egg
                for &(lx, ly, r) in
                    &[(-15.0, 1.0, 7.5), (0.0, 0.5, 11.0), (16.0, 1.2, 7.0), (-6.0, -1.0, 8.0), (8.0, -0.8, 8.2)]
                {
                    let p = xf.apply(lx, ly);
                    s.ellipse(p.0, p.1, r * 1.4, r * 0.48, C_EGG_WHITE, 1.0);
                }
                let yk = xf.apply(1.0, -3.2);
                s.ellipse(yk.0, yk.1, 9.2, 5.8, C_EGG_YOLK, 1.0);
                let sh = xf.apply(-2.0, -5.0);
                s.disc(sh.0, sh.1, 1.8, C_WHITE, 0.85);
            }
            KIND_ONION => {
                // Crisp purple onion rings
                for dx in [-11.0, 11.0] {
                    let c = xf.apply(dx, 0.0);
                    s.ellipse(c.0, c.1 + 0.5, 14.0, 4.8, C_ONION_OUTER, 1.0);
                    s.ellipse(c.0, c.1 - 0.3, 12.2, 3.8, C_ONION_INNER, 1.0);
                    s.ellipse(c.0, c.1 - 0.3, 7.2, 2.0, C_ONION_OUTER, 0.65);
                }
            }
            KIND_PICKLE => {
                // Crunchy dill pickle rounds
                for dx in [-12.0, 0.0, 12.0] {
                    let c = xf.apply(dx, if dx == 0.0 { -1.0 } else { 0.8 });
                    s.ellipse(c.0, c.1 + 0.8, 10.8, 4.2, C_PICKLE_RIND, 1.0);
                    s.ellipse(c.0, c.1 - 0.2, 9.4, 3.4, C_PICKLE_CORE, 1.0);
                    let s1 = xf.apply(dx - 3.0, -0.3);
                    let s2 = xf.apply(dx + 3.0, -0.3);
                    s.disc(s1.0, s1.1, 0.8, C_BUN_SESAME, 0.85);
                    s.disc(s2.0, s2.1, 0.8, C_BUN_SESAME, 0.85);
                }
            }
            KIND_AVOCADO => {
                // Creamy avocado slices
                for dx in [-10.0, 10.0] {
                    let c = xf.apply(dx, 0.0);
                    s.ellipse(c.0, c.1 + 0.8, 15.0, 4.8, C_AVOCADO_PEEL, 1.0);
                    s.ellipse(c.0, c.1 - 0.2, 13.8, 4.0, C_AVOCADO_MEAT, 1.0);
                    s.ellipse(c.0, c.1 - 0.4, 7.5, 2.2, C_AVOCADO_CORE, 0.9);
                }
            }
            KIND_FISHBONE => {
                // Moldy Fishbone hazard + stink + buzzing flies
                self.draw_rotten_aura(s, x, y);
                let spine = [(-18.0, 0.0), (14.0, 0.0)];
                s.polyline_xf(&spine, false, &xf, 1.6, C_BONE_GREY, 1.0);
                for rx in [-6.0, 0.0, 6.0] {
                    let a = xf.apply(rx, -7.0);
                    let b = xf.apply(rx, 7.0);
                    s.line(a.0, a.1, b.0, b.1, 1.1, C_BONE_GREY, 1.0);
                }
                let head = xf.apply(-16.0, 0.0);
                s.ellipse(head.0, head.1, 7.0, 6.0, C_BONE_GREY, 1.0);
                s.disc(head.0 - 2.0, head.1 - 1.5, 1.4, C_ROT_PURPLE, 1.0);
                let tail = [(13.0, 0.0), (23.0, -7.0), (20.0, 0.0), (23.0, 7.0)];
                s.fill_poly_xf(&tail, &xf, C_BONE_DARK, 1.0);
                // Green mold splat
                let m = xf.apply(2.0, -2.0);
                s.disc(m.0, m.1, 3.2, C_ROT_GREEN, 0.85);
            }
            KIND_APPLE_CORE => {
                // Rotten chewed Apple Core + mold
                self.draw_rotten_aura(s, x, y);
                let core = [(-6.0, -7.0), (6.0, -7.0), (3.5, 0.0), (6.0, 7.0), (-6.0, 7.0), (-3.5, 0.0)];
                s.fill_poly_xf(&core, &xf, C_APPLE_CORE, 1.0);
                let top = xf.apply(0.0, -8.5);
                let bot = xf.apply(0.0, 8.5);
                s.ellipse(top.0, top.1, 11.0, 4.2, C_APPLE_BRUISE, 1.0);
                s.ellipse(bot.0, bot.1, 10.5, 4.0, C_APPLE_BRUISE, 1.0);
                let stem_a = xf.apply(0.0, -11.5);
                let stem_b = xf.apply(3.5, -16.0);
                s.line(stem_a.0, stem_a.1, stem_b.0, stem_b.1, 1.1, C_WOOD_DARK, 1.0);
                let m = xf.apply(-4.0, -8.0);
                s.disc(m.0, m.1, 3.2, C_ROT_GREEN, 0.9);
            }
            KIND_OLD_BOOT => {
                // Soggy tattered Old Boot + mud/slime
                self.draw_rotten_aura(s, x, y);
                let boot = [(-10.0, -13.0), (2.0, -13.0), (3.0, 1.0), (16.0, 3.0), (16.0, 9.0), (-11.0, 9.0)];
                s.fill_poly_xf(&boot, &xf, C_BOOT_BROWN, 1.0);
                let sole = [(-12.0, 9.0), (16.0, 9.0), (18.0, 13.0), (6.0, 11.5), (-12.0, 12.5)];
                s.fill_poly_xf(&sole, &xf, C_BOOT_SOLE, 1.0);
                let m = xf.apply(4.0, 5.0);
                s.disc(m.0, m.1, 3.5, C_ROT_GREEN, 0.8);
            }
            KIND_TOXIC_SLOP => {
                // Bubbling purple-green toxic slop glob
                self.draw_rotten_aura(s, x, y);
                let c = xf.apply(0.0, 1.0);
                s.ellipse(c.0, c.1, 18.0, 8.5, C_ROT_PURPLE, 1.0);
                s.ellipse(c.0 - 5.0, c.1 - 3.0, 9.5, 5.5, C_ROT_GREEN, 0.92);
                s.ellipse(c.0 + 7.0, c.1 - 1.5, 7.5, 4.5, C_ROT_GREEN, 0.85);
                let b1 = xf.apply(-6.0, -7.0);
                let b2 = xf.apply(5.0, -8.5);
                s.disc(b1.0, b1.1, 3.0, C_ROT_GREEN, 0.95);
                s.disc(b2.0, b2.1, 2.2, C_GOLD, 0.85);
            }
            _ => {}
        }
    }

    fn draw_rotten_aura(&self, s: &mut Screen, x: f32, y: f32) {
        // Distinct pulsing toxic aura + rising moldy stink clouds + buzzing flies!
        let pulse = 0.22 + 0.10 * (self.anim_phase * 5.0).sin().abs();
        s.disc_grad(x, y, 24.0, C_ROT_GREEN, C_ROT_PURPLE, pulse, 0.0);

        for i in 0..3 {
            let phase = (self.anim_phase * 1.4 + i as f32 * 0.33).fract();
            let puff_x = x + ((i as f32 - 1.0) * 9.0) + (phase * TAU).sin() * 3.5;
            let puff_y = y - 10.0 - phase * 22.0;
            let col = if i % 2 == 0 { C_ROT_GREEN } else { C_ROT_PURPLE };
            s.disc(puff_x, puff_y, 3.8 + phase * 2.5, col, (1.0 - phase) * 0.55);
        }

        // Two orbiting buzzing flies
        for f in 0..2 {
            let ang = self.anim_phase * 6.5 * if f == 0 { 1.0 } else { -1.2 } + f as f32 * 2.4;
            let fx = x + ang.cos() * 21.0;
            let fy = y - 4.0 + (ang * 1.7).sin() * 9.0;
            s.disc(fx - 1.5, fy - 1.5, 1.3, C_WHITE, 0.72);
            s.disc(fx + 1.5, fy - 1.5, 1.3, C_WHITE, 0.72);
            s.disc(fx, fy, 1.4, C_BLACK, 0.95);
        }
    }

    fn draw_sandwich_stack(&self, s: &mut Screen) {
        // Base bottom bread bun locked on plate
        self.draw_ingredient(s, KIND_BOTTOM_BUN, self.s.player_x, PLATE_Y - 4.0, 0.0, 1, 0.0);

        // Stacked fillings from bottom to top
        let len = self.s.stack_len as usize;
        for i in 0..len {
            let layer = &self.s.stack[i];
            let lx = self.s.player_x + layer.base_dx + layer.sway_x;
            let ly = PLATE_Y - BOTTOM_BUN_H - (i as f32 + 0.5) * LAYER_H;
            self.draw_ingredient(s, layer.kind, lx, ly, layer.rot, layer.flip, layer.squish);
        }
    }

    fn draw_heart(&self, s: &mut Screen, cx: f32, cy: f32, r: f32, col: u32) {
        s.disc(cx - r * 0.45, cy - r * 0.2, r * 0.55, col, 1.0);
        s.disc(cx + r * 0.45, cy - r * 0.2, r * 0.55, col, 1.0);
        s.tri((cx - r * 0.96, cy - r * 0.05), (cx + r * 0.96, cy - r * 0.05), (cx, cy + r * 0.95), col, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_rush() { "RUSH" } else { "NORMAL" };
        let mode_col = if self.is_rush() { C_MOUTH_RED } else { C_TEAL_LIGHT };

        // Top HUD bar
        s.rect(8.0, 6.0, 526.0, 26.0, 7.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 6.0, 526.0, 26.0, 7.0, 0.9, C_HUD_LINE, 0.8);

        let score_str = format!("SCORE {}", self.s.score);
        let ht_str = format!("HT {}", self.s.stack_len);
        let ingr_str = format!("INGR {}", self.s.ingredients_caught);
        s.text(&score_str, 18.0, 19.0, 11.5, C_GOLD, 1.0);
        s.text(&ht_str, 124.0, 19.0, 11.0, C_WHITE, 1.0);
        s.text(&ingr_str, 186.0, 19.0, 11.0, C_TILE_ALT, 1.0);

        // Mode pill
        s.rect(268.0, 10.0, 64.0, 18.0, 4.0, mode_col, 0.22);
        s.rect_outline(268.0, 10.0, 64.0, 18.0, 4.0, 0.75, mode_col, 0.85);
        s.text_c(mode_label, 300.0, 19.0, 9.5, mode_col, 1.0);

        // Best score
        let best_str = format!("BEST {}", self.best());
        s.text(&best_str, 344.0, 19.0, 10.5, C_WALL_CREAM, 0.95);

        // Hearts for remaining lives
        for i in 0..MAX_LIVES {
            let hx = 468.0 + i as f32 * 22.0;
            let col = if i < self.s.lives { C_HEART_RED } else { C_HEART_EMPTY };
            self.draw_heart(s, hx, 19.0, 7.0, col);
            if i < self.s.lives {
                s.disc(hx - 2.6, 16.5, 1.4, C_WHITE, 0.75);
            }
        }

        // Standard Restart button top-right
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Subtle opening prompt
        if self.s.elapsed_ms < 2800 && self.s.ingredients_caught == 0 && self.s.game_over == 0 {
            s.rect(128.0, 40.0, 324.0, 36.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(128.0, 40.0, 324.0, 36.0, 8.0, 1.0, C_GOLD, 0.75);
            s.text_c("MOVE: LEFT / RIGHT OR MOUSE / TOUCH", 290.0, 52.0, 10.0, C_WHITE, 1.0);
            s.text_c("STACK FOOD, CATCH TOP BUN TO BANK, DODGE ROT!", 290.0, 66.0, 8.5, C_GOLD, 0.95);
        } else if self.s.stack_len >= 22 && self.s.game_over == 0 {
            let warn = format!("CAP WITH TOP BUN! ({}/{})", self.s.stack_len, MAX_STACK);
            s.rect(175.0, 38.0, 230.0, 22.0, 6.0, C_HUD_BG, 0.86);
            s.rect_outline(175.0, 38.0, 230.0, 22.0, 6.0, 1.0, C_GOLD, 0.9);
            s.text_c(&warn, 290.0, 49.0, 10.0, C_GOLD, 1.0);
        }

        if self.s.game_over != 0 {
            s.rect(182.0, 44.0, 216.0, 28.0, 7.0, C_HUD_BG, 0.9);
            s.rect_outline(182.0, 44.0, 216.0, 28.0, 7.0, 1.1, C_HEART_RED, 0.95);
            s.text_c("GAME OVER! PRESS R", 290.0, 58.0, 11.5, C_GOLD, 1.0);
        }

        // Hurt screen edge flash
        if self.s.hurt_flash > 0.0 {
            let a = (self.s.hurt_flash / 0.45) * 0.25;
            s.rect_outline(vx0 + 2.0, vy0 + 2.0, vx1 - vx0 - 4.0, vy1 - vy0 - 4.0, 0.0, 6.0, C_ROT_GREEN, a);
        }

        // Portrait framing & controls legend when screen is taller than 580x320
        if vy0 < -40.0 {
            s.rect(vx0, vy0, vx1 - vx0, -vy0, 0.0, C_WALL_WARM, 0.25);
            s.rect(40.0, -52.0, STAGE_W - 80.0, 34.0, 8.0, C_HUD_BG, 0.85);
            s.rect_outline(40.0, -52.0, STAGE_W - 80.0, 34.0, 8.0, 1.0, C_GOLD, 0.8);
            s.text_c("625 SANDWICH STACKER", STAGE_W * 0.5, -35.0, 13.5, C_GOLD, 1.0);
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_WOOD_DARK, 0.7);
            s.rect(24.0, STAGE_H + 20.0, STAGE_W - 48.0, 54.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(24.0, STAGE_H + 20.0, STAGE_W - 48.0, 54.0, 8.0, 1.0, C_TEAL, 0.85);
            s.text("DRAG OR TAP TO STEER PLATE", 38.0, STAGE_H + 38.0, 10.5, C_WHITE, 1.0);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            let stat_str = format!("SANDWICHES {}  MAX HT {}", self.s.sandwiches_made, self.s.max_stack);
            s.text(&time_str, 38.0, STAGE_H + 56.0, 9.5, C_GOLD, 0.95);
            s.text_r(&stat_str, STAGE_W - 38.0, STAGE_H + 56.0, 9.5, C_TEAL_LIGHT, 0.95);
        }
    }
}

impl Game for SandwichStacker {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = SandwichStacker {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_phase: 0.0,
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
        let mut rng = Rng::new(seed);
        let rush = opt[0] == 1;
        let bread_threshold = rng.range(6, 9) as u32;

        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng,
            best,
            bread_threshold,
            fall_speed: if rush { 9.2 * FLASH_FPS } else { 7.0 * FLASH_FPS },
            plate_speed: if rush { 13.8 * FLASH_FPS } else { 11.5 * FLASH_FPS },
            spawn_interval: if rush { 0.66 } else { 1.02 },
            spawn_timer: if rush { 0.12 } else { 0.18 },
            ..Save::default()
        };

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_phase = 0.0;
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
        self.anim_phase = (self.anim_phase + dt_s * 6.0) % (TAU * 100.0);

        if self.s.game_over != 0 {
            self.s.ptr_down = 0;
            self.s.ptr_active = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.swallow_timer = (self.s.swallow_timer - dt_s).max(0.0);
        self.s.yark_timer = (self.s.yark_timer - dt_s).max(0.0);
        self.s.toaster_timer = (self.s.toaster_timer - dt_s).max(0.0);
        self.s.hurt_flash = (self.s.hurt_flash - dt_s).max(0.0);

        let left = (input.held & wg::LEFT) != 0;
        let right = (input.held & wg::RIGHT) != 0;
        let move_dir = match (left, right) {
            (true, false) => -1.0,
            (false, true) => 1.0,
            _ => 0.0,
        };
        if move_dir != 0.0 {
            self.s.ptr_active = 0;
        }

        let substeps = ((dt_ms + 15) / 16).max(1);
        let base_sub_ms = dt_ms / substeps;
        let rem_ms = dt_ms % substeps;
        let mut events = 0u32;
        for step in 0..substeps {
            let sub_ms = base_sub_ms + if step < rem_ms { 1 } else { 0 };
            events |= self.step_physics(sub_ms.max(1), move_dir);
            if self.s.game_over != 0 {
                break;
            }
        }
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        if p.pressed & wg::M_LEFT != 0 && Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if p.pressed & wg::M_LEFT != 0 && self.s.game_over == 0 {
            self.s.ptr_down = 1;
            if p.inside {
                self.s.ptr_target_x = p.x.clamp(PLAY_MIN_X, PLAY_MAX_X);
                self.s.ptr_active = 1;
                self.s.last_ptr_x = p.x;
                self.s.ptr_seen = 1;
            }
        } else if p.inside && self.s.game_over == 0 {
            if self.s.ptr_down != 0 && (p.held & wg::M_LEFT) != 0 {
                self.s.ptr_target_x = p.x.clamp(PLAY_MIN_X, PLAY_MAX_X);
                self.s.ptr_active = 1;
                self.s.last_ptr_x = p.x;
                self.s.ptr_seen = 1;
            } else if self.s.ptr_seen == 0 {
                self.s.last_ptr_x = p.x;
                self.s.ptr_seen = 1;
            } else if (p.x - self.s.last_ptr_x).abs() > 1.0 && p.y > 32.0 {
                self.s.ptr_target_x = p.x.clamp(PLAY_MIN_X, PLAY_MAX_X);
                self.s.ptr_active = 1;
                self.s.last_ptr_x = p.x;
            }
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.ptr_down = 0;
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
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let top_col = if self.is_rush() { hex(0xfbe8d0) } else { C_WALL_CREAM };
            let bot_col = if self.is_rush() { hex(0xe8c4a0) } else { C_TILE_GROUT };
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, top_col, bot_col, 1.0);
        });

        let (sx, sy) = self.shake.offset();
        s.with_offset(sx, sy + self.s.cam_y, |s| {
            self.draw_kitchen_backdrop(s);
            self.draw_player_625(s);
            self.draw_sandwich_stack(s);

            for item in &self.s.falling {
                if item.active != 0 {
                    self.draw_ingredient(s, item.kind, item.x, item.y, item.rot, item.flip, 0.0);
                }
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.game_over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.game_over != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.max_stack as i32,
            1 => self.s.ingredients_caught as i32,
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
        if self.s.lives > MAX_LIVES
            || self.s.level == 0
            || self.s.level > 10_000
            || self.s.stack_len > MAX_STACK as u32
            || self.s.max_stack > 100_000
            || self.s.elapsed_ms < 0
            || self.s.game_over > 1
            || self.s.gameover_emitted > 1
            || self.s.ptr_active > 1
            || self.s.ptr_down > 1
            || self.s.ptr_seen > 1
            || self.s.last_good_kind > KIND_TOP_BUN
            || self.s.spawns_since_bread > 1000
            || self.s.bread_threshold > 1000
            || (self.s.next_flip != -1 && self.s.next_flip != 1)
        {
            return false;
        }

        let scalars = [
            self.s.player_x,
            self.s.player_vx,
            self.s.prev_vx,
            self.s.smooth_vx,
            self.s.ptr_target_x,
            self.s.last_ptr_x,
            self.s.last_spawn_x,
            self.s.cam_y,
            self.s.fall_speed,
            self.s.plate_speed,
            self.s.spawn_timer,
            self.s.spawn_interval,
            self.s.swallow_timer,
            self.s.yark_timer,
            self.s.toaster_timer,
            self.s.hurt_flash,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(PLAY_MIN_X - 20.0..=PLAY_MAX_X + 20.0).contains(&self.s.player_x)
            || self.s.player_vx.abs() > 3000.0
            || self.s.prev_vx.abs() > 3000.0
            || self.s.smooth_vx.abs() > 3000.0
            || !(0.0..=STAGE_W).contains(&self.s.ptr_target_x)
            || self.s.last_ptr_x.abs() > 2000.0
            || !(0.0..=STAGE_W).contains(&self.s.last_spawn_x)
            || !(-50.0..=800.0).contains(&self.s.cam_y)
            || !(40.0..=1500.0).contains(&self.s.fall_speed)
            || !(50.0..=1500.0).contains(&self.s.plate_speed)
            || !(-2.0..=10.0).contains(&self.s.spawn_timer)
            || !(0.05..=5.0).contains(&self.s.spawn_interval)
            || !(0.0..=5.0).contains(&self.s.swallow_timer)
            || !(0.0..=5.0).contains(&self.s.yark_timer)
            || !(0.0..=5.0).contains(&self.s.toaster_timer)
            || !(0.0..=5.0).contains(&self.s.hurt_flash)
        {
            return false;
        }

        for (i, layer) in self.s.stack.iter().enumerate() {
            if layer.kind > KIND_TOP_BUN || ![-1, 0, 1].contains(&layer.flip) {
                return false;
            }
            if i < self.s.stack_len as usize && (!is_good_filling(layer.kind) || layer.flip == 0) {
                return false;
            }
            if !layer.base_dx.is_finite()
                || !layer.sway_x.is_finite()
                || !layer.sway_vx.is_finite()
                || !layer.rot.is_finite()
                || !layer.squish.is_finite()
                || layer.base_dx.abs() > 40.0
                || layer.sway_x.abs() > 100.0
                || layer.sway_vx.abs() > 2000.0
                || layer.rot.abs() > 2.0
                || !(0.0..=2.0).contains(&layer.squish)
            {
                return false;
            }
        }

        for item in &self.s.falling {
            if item.active > 1 || item.kind > KIND_TOXIC_SLOP || ![-1, 0, 1].contains(&item.flip) {
                return false;
            }
            if !item.x.is_finite()
                || !item.y.is_finite()
                || !item.vy.is_finite()
                || !item.rot.is_finite()
                || !item.rot_vel.is_finite()
                || !(-100.0..=700.0).contains(&item.x)
                || !(-1200.0..=600.0).contains(&item.y)
                || !(0.0..=2000.0).contains(&item.vy)
                || item.rot.abs() > 100.0
                || item.rot_vel.abs() > 100.0
            {
                return false;
            }
        }

        self.s.ptr_down = 0;
        self.s.ptr_active = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(SandwichStacker);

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
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), MAX_LIVES as i32);
        assert_eq!(wg_stat(3), -1);

        let normal_fall = WG_GAME.get().game.s.fall_speed;
        let normal_interval = WG_GAME.get().game.s.spawn_interval;

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let rush_fall = WG_GAME.get().game.s.fall_speed;
        let rush_interval = WG_GAME.get().game.s.spawn_interval;
        assert!(rush_fall > normal_fall, "rush fall {rush_fall} should exceed normal {normal_fall}");
        assert!(
            rush_interval < normal_interval,
            "rush interval {rush_interval} should be tighter than normal {normal_interval}"
        );
        assert_eq!(wg_option(0, 99), 1);
        assert_eq!(wg_option(1, 0), -1);
    }

    #[test]
    fn move_catch_ingredients_sway_and_top_bun_banking() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Move right then left with keyboard and verify clamping + sway readiness
        let start_x = WG_GAME.get().game.s.player_x;
        for _ in 0..10 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        assert!(WG_GAME.get().game.s.player_x > start_x);

        // Drop 10 wholesome fillings onto top of stack so height grows, sway & camera scroll engage
        let mut hit_count = 0u32;
        for k in 0..10u32 {
            let kind = KIND_PATTY + (k % 9);
            {
                let g = &mut WG_GAME.get().game;
                let tx = g.top_world_x();
                let ty = g.top_world_y() - 20.0;
                g.s.falling = [FallingItem::default(); MAX_FALLING];
                g.s.falling[0] =
                    FallingItem { x: tx, y: ty, vy: 200.0, rot: 0.0, rot_vel: 0.0, kind, flip: 1, active: 1 };
            }
            let mut caught = false;
            for step in 0..20 {
                let btn = if step % 2 == 0 { wg::LEFT as i32 } else { wg::RIGHT as i32 };
                let ev = wg_frame(btn, 16);
                if (ev as u32 & wg::EV_HIT) != 0 {
                    caught = true;
                    hit_count += 1;
                    break;
                }
            }
            assert!(caught, "expected wholesome layer {k} to be caught");
        }

        assert!(wg_stat(0) >= 10, "expected max height >= 10, got {}", wg_stat(0));
        assert_eq!(wg_stat(1), hit_count as i32);
        assert!(wg_score() > 0);
        {
            let g = &WG_GAME.get().game;
            assert!(g.s.cam_y > 0.0, "expected camera scroll upward at stack height 10");
            assert!(
                g.s.stack[9].sway_x.abs() > 0.01 || g.s.stack[9].sway_vx.abs() > 0.01,
                "expected horizontal sway on tall stack"
            );
        }

        // Now catch a golden Top Bread Bun to bank the stack!
        let score_before_bank = wg_score();
        {
            let g = &mut WG_GAME.get().game;
            let tx = g.top_world_x();
            let ty = g.top_world_y() - 18.0;
            g.s.falling = [FallingItem::default(); MAX_FALLING];
            g.s.falling[0] =
                FallingItem { x: tx, y: ty, vy: 200.0, rot: 0.0, rot_vel: 0.0, kind: KIND_TOP_BUN, flip: 1, active: 1 };
        }
        let mut leveled = false;
        for _ in 0..20 {
            let ev = wg_frame(0, 16);
            if (ev as u32 & wg::EV_LEVEL) != 0 {
                leveled = true;
                break;
            }
        }
        assert!(leveled, "expected EV_LEVEL on Top Bun banking");
        assert!(wg_score() > score_before_bank + 500, "expected big stack bank bonus");
        assert_eq!(WG_GAME.get().game.s.stack_len, 0);
        assert_eq!(WG_GAME.get().game.s.level, 2);
        assert_eq!(wg_stat(0), 11);
        assert_eq!(wg_stat(1), 11);
    }

    #[test]
    fn rotten_hazard_loses_lives_and_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(13);
        wg_resize(800, 600);

        let mut gameover_hits = 0u32;
        for life_hit in 0..MAX_LIVES {
            let hazard = KIND_FISHBONE + (life_hit % 4);
            {
                let g = &mut WG_GAME.get().game;
                let tx = g.top_world_x();
                let ty = g.top_world_y() - 16.0;
                g.s.falling = [FallingItem::default(); MAX_FALLING];
                g.s.falling[0] =
                    FallingItem { x: tx, y: ty, vy: 220.0, rot: 0.0, rot_vel: 0.0, kind: hazard, flip: 1, active: 1 };
            }
            let mut hit_ev = 0u32;
            for _ in 0..20 {
                let ev = wg_frame(0, 16) as u32;
                if ev != 0 {
                    hit_ev = ev;
                    break;
                }
            }
            if life_hit < MAX_LIVES - 1 {
                assert_eq!(hit_ev, wg::EV_LOSE);
                assert_eq!(wg_over(), 0);
                assert_eq!(wg_stat(2), (MAX_LIVES - 1 - life_hit) as i32);
            } else {
                assert_eq!(hit_ev, wg::EV_GAMEOVER | wg::EV_LOSE);
                gameover_hits += 1;
                assert_eq!(wg_over(), 1);
                assert_eq!(wg_stat(2), 0);
            }
        }

        assert_eq!(gameover_hits, 1);
        for _ in 0..30 {
            assert_eq!(wg_frame(wg::LEFT as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        // Catch two items so score/stack/elapsed_ms are non-zero
        for k in 0..2 {
            {
                let g = &mut WG_GAME.get().game;
                let tx = g.top_world_x();
                let ty = g.top_world_y() - 14.0;
                g.s.falling[0] = FallingItem {
                    x: tx,
                    y: ty,
                    vy: 220.0,
                    rot: 0.0,
                    rot_vel: 0.0,
                    kind: KIND_PATTY + k,
                    flip: 1,
                    active: 1,
                };
            }
            for _ in 0..15 {
                wg_frame(0, 16);
            }
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_ht = wg_stat(0);
        let saved_ingr = wg_stat(1);
        let saved_lives = wg_stat(2);
        assert!(saved_score > 0);

        for _ in 0..30 {
            wg_frame(wg::RIGHT as i32, 16);
        }

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_ht);
        assert_eq!(wg_stat(1), saved_ingr);
        assert_eq!(wg_stat(2), saved_lives);

        // 0xFF corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        // Add one falling item & one stacked item for rich palette coverage
        {
            let g = &mut WG_GAME.get().game;
            g.s.stack[0] = StackLayer {
                kind: KIND_CHEESE,
                flip: 1,
                base_dx: 0.0,
                sway_x: 0.0,
                sway_vx: 0.0,
                rot: 0.0,
                squish: 0.0,
            };
            g.s.stack_len = 1;
            g.s.falling[0] = FallingItem {
                x: 240.0,
                y: 120.0,
                vy: 168.0,
                rot: 0.1,
                rot_vel: 0.0,
                kind: KIND_FISHBONE,
                flip: 1,
                active: 1,
            };
        }

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_steering_restart_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(450) >= 450);

        // Steer left via pointer press on left half of playfield (800x600 -> x=160 px -> plan ~116)
        wg_mouse(160, 320, 1);
        for _ in 0..25 {
            wg_frame(0, 16);
        }
        wg_mouse(160, 320, 0);
        assert!(WG_GAME.get().game.s.player_x < 220.0, "expected pointer steer left");

        // Click top-right Restart button (plan 557, 19 on 800x600: k = 800/580, oy = (600 - 320*k)/2)
        let k = 800.0f32 / STAGE_W;
        let oy = (600.0f32 - STAGE_H * k) * 0.5;
        let rx = (557.0 * k).round() as i32;
        let ry = (oy + 19.0 * k).round() as i32;
        wg_mouse(rx, ry, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(rx, ry, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), MAX_LIVES as i32);

        // Key 'r' triggers restart
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_key('z' as i32), 0);
    }
}
