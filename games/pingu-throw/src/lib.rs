//! Yeti Sports: Pingu Throw — native `wasmgame-wg` port decoded from `pingu-throw.swf`
//! (`flash/decoded/pingu-throw/meta.json`, stage `650x400` @ 33 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `meta.json`: stage `650.0 x 400.0`, `33.0 fps`, arctic palette (`#336699`, `#358ab7`,
//!   `#c0dbed`, `#c5e0f6`, `#d9ecff`, `#ffffff`, `#ffcc00`, `#666666`, `#000000`).
//! - `DefineSprite_264/frame_1/PlaceObject2_119_39/CLIPACTIONRECORD onClipEvent(mouseUp).as`:
//!   first input starts penguin (`ball`) off the cliff and cocks Yeti (`gotoAndPlay(2)` -> `frame_6`);
//!   second input during `act == "fall"` swings the Yeti's club forward (`play()` -> `frame_9`).
//! - `DefineSprite_257/frame_25/DoAction.as` & `frame_27/DoAction.as`:
//!   cliff jump-off sets `bereit = true` and initial upward hop `yspeed = -3` (with `random(50)/40`
//!   load jitter from `PlaceObject2_257_45/CLIPACTIONRECORD onClipEvent(load).as`).
//! - `DefineSprite_119/frame_9/DoAction.as`:
//!   club contact checks `pby = yeti._y - ball._y + (random(16) - 8)`; valid hit window launches
//!   leftward with Flash law `xspeed = -(145 - pby) / 3`, `yspeed = -45 - xspeed` (mapped across
//!   `-5` to `-65` deg elevation) and records `schlagx` for distance measurement.
//! - `DefineSprite_264/frame_1/PlaceObject2_257_45/CLIPACTIONRECORD onClipEvent(enterFrame).as`:
//!   gravity `yspeed += 0.5` per 33 fps frame; rotation `_rotation = yspeed * -4`; snow impact at
//!   `yeti._y` skips when `yspeed < 17` (`yspeed *= -0.5`, `xspeed *= 0.8`, dropping `spur` snow
//!   marks) or plugs head-first (`"steck"`) when `yspeed >= 17`; distance `int(schlagx - _X) / 10`
//!   (`10 px = 1 m`); camera pans horizontally when `_X < anchor`.
//! - `DefineSprite_264/frame_1/PlaceObject2_124_43`: ground shadow tracks `ball._x` at `yeti._y`,
//!   fading with altitude `100 - int((yeti._y - ball._y) / 5)`.
//! - `DefineSprite_264/frame_1/PlaceObject2_263_47` (`weitenmessung`): falling distance flag/sign
//!   drops from `-10` with `yspeed += 3` and plants beside the stopped penguin.
//! - `DefineSprite_264/frame_1/PlaceObject2_56_19..35`: distance signposts at `100`, `150`, `200`,
//!   `250`, `300` (`1000..3000` px from `yeti._x`).

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x5049_0001;
const FLASH_FPS: f32 = 33.0;

const STAGE_W: f32 = 650.0;
const STAGE_H: f32 = 400.0;

const GROUND_Y: f32 = 338.0;
const CLIFF_EDGE_X: f32 = 536.0;
const CLIFF_TOP_Y: f32 = 84.0;
const CLIFF_PINGU_X: f32 = 538.0;
const CLIFF_PINGU_Y: f32 = CLIFF_TOP_Y - 12.0;

const YETI_X: f32 = 556.0;
const YETI_HIT_X: f32 = 520.0;
const CAM_ANCHOR_X: f32 = 220.0;

const MAX_THROWS: usize = 5;
const MAX_SPURS: usize = 16;

// Authentic Flash 33fps physics constants
const FALL_GRAVITY: f32 = 0.5;
const GRAVITY_CLASSIC: f32 = 0.5;
const GRAVITY_LOW_G: f32 = 0.27;
const CLIFF_HOP_VX: f32 = -0.45;
const CLIFF_HOP_VY: f32 = -3.0;

const SWING_CONTACT_FRAME: f32 = 1.5;
const SWING_FOLLOW_FRAMES: f32 = 7.0;
const HIT_MIN_PBY: f32 = 6.0;
const HIT_MAX_PBY: f32 = 92.0;

const PLUG_VY_THRESHOLD: f32 = 17.0;
const SKIP_MIN_VY: f32 = 1.4;
const BOUNCE_RESTITUTION: f32 = 0.5;
const BOUNCE_VX_KEEP: f32 = 0.8;
const SLIDE_FRICTION: f32 = 0.87;
const STOP_VX_THRESHOLD: f32 = 0.12;

const RESULT_AUTO_NEXT_MS: i32 = 1600;
const SERIES_END_SETTLE_MS: i32 = 550;

// Phases
const PHASE_READY: u32 = 0;
const PHASE_FALLING: u32 = 1;
const PHASE_FLY: u32 = 2;
const PHASE_RESULT: u32 = 3;

// Yeti animation states
const YETI_IDLE: u32 = 0;
const YETI_WINDUP: u32 = 1;
const YETI_SWING: u32 = 2;
const YETI_WATCH: u32 = 3;

// Landing outcome
const LAND_NONE: u32 = 0;
const LAND_SLIDE: u32 = 1;
const LAND_PLUG: u32 = 2;

// Distance sign (`weitenmessung`) state
const SIGN_NONE: u32 = 0;
const SIGN_FALL: u32 = 1;
const SIGN_PLANTED: u32 = 2;

const HUD_RIGHT: f32 = STAGE_W - 14.0;
const HUD_BTN_Y: f32 = 22.0;

// Arctic palette anchored to `flash/decoded/pingu-throw/meta.json`
const C_WHITE: u32 = hex(0xffffff);
const C_SKY_TOP_C: u32 = hex(0x2a669a);
const C_SKY_MID_C: u32 = hex(0x63a6d6);
const C_SKY_BOT_C: u32 = hex(0xd9ecff);
const C_SKY_TOP_LG: u32 = hex(0x132645);
const C_SKY_MID_LG: u32 = hex(0x2c5a8a);
const C_SKY_BOT_LG: u32 = hex(0x9bc7e8);
const C_SUN: u32 = hex(0xfff5cc);
const C_AURORA: u32 = hex(0x74f2ce);
const C_MTN_LIT: u32 = hex(0xeef6ff);
const C_MTN_SHAD: u32 = hex(0x5b8ab5);
const C_MTN_DEEP: u32 = hex(0x336699);
const C_HILL_BODY: u32 = hex(0xc5e0f6);
const C_HILL_TOP: u32 = hex(0xf6fbff);
const C_PINE_DARK: u32 = hex(0x1c4a3a);
const C_PINE_MID: u32 = hex(0x2b6b53);
const C_PINE_TRUNK: u32 = hex(0x523722);
const C_SNOW_TOP: u32 = hex(0xffffff);
const C_SNOW_MID: u32 = hex(0xd9ecff);
const C_SNOW_BOT: u32 = hex(0x9cc3e4);
const C_SNOW_TRACK: u32 = hex(0x8cb8db);
const C_ICE_LIGHT: u32 = hex(0xc0dbed);
const C_ICE_MID: u32 = hex(0x7fb5db);
const C_ICE_DARK: u32 = hex(0x358ab7);
const C_ICE_DEEP: u32 = hex(0x21557a);
const C_YETI_FUR: u32 = hex(0xf4f8fc);
const C_YETI_SHAD: u32 = hex(0xc0dbed);
const C_YETI_SKIN: u32 = hex(0x91b4cf);
const C_CLUB_DARK: u32 = hex(0x5e3a1a);
const C_CLUB_LIGHT: u32 = hex(0x9c6533);
const C_WOOD_SIGN: u32 = hex(0x7a4b24);
const C_SIGN_FACE: u32 = hex(0xf5e6cc);
const C_SIGN_RED: u32 = hex(0xd64045);
const C_PINGU_BLACK: u32 = hex(0x141923);
const C_PINGU_INK: u32 = hex(0x000000);
const C_PINGU_GOLD: u32 = hex(0xffcc00);
const C_PINGU_ORANGE: u32 = hex(0xff8800);
const C_TRAIL: u32 = hex(0xb3e5ff);
const C_HUD_BG: u32 = hex(0x0e223b);
const C_HUD_LINE: u32 = hex(0x5da4d6);
const C_CORAL: u32 = hex(0xff6b6b);
const C_MINT: u32 = hex(0x5be49b);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SnowMark {
    pub x: f32,
    pub width: f32,
    pub active: u32,
}
unsafe impl Plain for SnowMark {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub best_throw: u32,
    pub total_dist: u32,
    pub throws_done: u32,
    pub throw_dists: [u32; MAX_THROWS],
    pub elapsed_ms: i32,
    pub phase: u32,
    pub series_over: u32,
    pub gameover_emitted: u32,
    pub pointer_tap: u32,
    pub pingu_x: f32,
    pub pingu_y: f32,
    pub pingu_vx: f32,
    pub pingu_vy: f32,
    pub pingu_rot: f32,
    pub hit_x: f32,
    pub last_throw_tenths: u32,
    pub land_mode: u32,
    pub sliding: u32,
    pub bounces: u32,
    pub launch_deg: f32,
    pub yeti_state: u32,
    pub yeti_timer: f32,
    pub swing_checked: u32,
    pub sign_active: u32,
    pub sign_x: f32,
    pub sign_y: f32,
    pub sign_vy: f32,
    pub result_ms: i32,
    pub cam_x: f32,
    pub spur_count: u32,
    pub spurs: [SnowMark; MAX_SPURS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            best_throw: 0,
            total_dist: 0,
            throws_done: 0,
            throw_dists: [0; MAX_THROWS],
            elapsed_ms: 0,
            phase: PHASE_READY,
            series_over: 0,
            gameover_emitted: 0,
            pointer_tap: 0,
            pingu_x: CLIFF_PINGU_X,
            pingu_y: CLIFF_PINGU_Y,
            pingu_vx: 0.0,
            pingu_vy: 0.0,
            pingu_rot: 0.0,
            hit_x: YETI_HIT_X,
            last_throw_tenths: 0,
            land_mode: LAND_NONE,
            sliding: 0,
            bounces: 0,
            launch_deg: 0.0,
            yeti_state: YETI_IDLE,
            yeti_timer: 0.0,
            swing_checked: 0,
            sign_active: SIGN_NONE,
            sign_x: 0.0,
            sign_y: -14.0,
            sign_vy: 0.0,
            result_ms: 0,
            cam_x: 0.0,
            spur_count: 0,
            spurs: [SnowMark::default(); MAX_SPURS],
        }
    }
}

pub struct PinguThrow {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    trail: Trail<64>,
    idle_phase: f32,
    hover_icon: Option<Icon>,
}

impl Default for PinguThrow {
    fn default() -> Self {
        Self::new()
    }
}

impl PinguThrow {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn flight_gravity(&self) -> f32 {
        if self.s.opt[0] == 1 {
            GRAVITY_LOW_G
        } else {
            GRAVITY_CLASSIC
        }
    }

    fn begin_throw(&mut self) {
        self.s.phase = PHASE_READY;
        self.s.pingu_x = CLIFF_PINGU_X;
        self.s.pingu_y = CLIFF_PINGU_Y;
        self.s.pingu_vx = 0.0;
        self.s.pingu_vy = 0.0;
        self.s.pingu_rot = 0.0;
        self.s.hit_x = YETI_HIT_X;
        self.s.last_throw_tenths = 0;
        self.s.land_mode = LAND_NONE;
        self.s.sliding = 0;
        self.s.bounces = 0;
        self.s.launch_deg = 0.0;
        self.s.yeti_state = YETI_IDLE;
        self.s.yeti_timer = 0.0;
        self.s.swing_checked = 0;
        self.s.sign_active = SIGN_NONE;
        self.s.sign_x = 0.0;
        self.s.sign_y = -14.0;
        self.s.sign_vy = 0.0;
        self.s.result_ms = 0;
        self.s.cam_x = 0.0;
        self.s.spur_count = 0;
        self.s.spurs = [SnowMark::default(); MAX_SPURS];
        self.trail.reset();
    }

    fn push_spur(&mut self, x: f32, width: f32) {
        let idx = (self.s.spur_count as usize) % MAX_SPURS;
        self.s.spurs[idx] = SnowMark { x, width: width.clamp(8.0, 42.0), active: 1 };
        if (self.s.spur_count as usize) < MAX_SPURS {
            self.s.spur_count += 1;
        }
    }

    fn complete_throw(&mut self) {
        let dist_px = (self.s.hit_x - self.s.pingu_x).max(0.0);
        let tenths = if self.s.phase == PHASE_FALLING { 0 } else { dist_px.round() as u32 };
        let meters = (tenths + 5) / 10;
        let idx = (self.s.throws_done as usize).min(MAX_THROWS - 1);
        self.s.throw_dists[idx] = tenths;
        self.s.last_throw_tenths = tenths;
        self.s.total_dist = self.s.total_dist.saturating_add(meters);
        self.s.best_throw = self.s.best_throw.max(tenths);
        self.s.best = self.s.best.max(self.s.total_dist);
        self.s.throws_done = (self.s.throws_done + 1).min(MAX_THROWS as u32);
        self.s.phase = PHASE_RESULT;
        self.s.result_ms = 0;
        self.s.yeti_state = YETI_WATCH;
        self.s.sign_active = SIGN_FALL;
        self.s.sign_x = self.s.pingu_x + 34.0;
        self.s.sign_y = -14.0;
        self.s.sign_vy = 2.0;
    }

    fn try_club_contact(&mut self) -> u32 {
        let jitter = (self.s.rng.float() - 0.5) * 12.0;
        let pby = GROUND_Y - self.s.pingu_y + jitter;
        if (HIT_MIN_PBY..=HIT_MAX_PBY).contains(&pby) {
            let t = ((pby - HIT_MIN_PBY) / (HIT_MAX_PBY - HIT_MIN_PBY)).clamp(0.0, 1.0);
            // Authentic Flash formula mapped over -5 to -65 deg elevation
            let pby_eff = 20.8 + t * (102.0 - 20.8);
            let vx = -(145.0 - pby_eff) / 3.0;
            let vy = -45.0 - vx;
            self.s.pingu_vx = vx;
            self.s.pingu_vy = vy;
            self.s.launch_deg = vy.atan2(-vx).to_degrees();
            self.s.hit_x = self.s.pingu_x;
            self.s.phase = PHASE_FLY;
            self.s.yeti_state = YETI_WATCH;
            self.trail.reset();
            self.trail.push(self.s.pingu_x, self.s.pingu_y, 0.0);

            self.fx.burst(&mut self.s.rng, self.s.pingu_x, self.s.pingu_y, 16, 175.0, 4.4, 420, C_WHITE, 80.0);
            self.fx.emit(self.s.pingu_x, self.s.pingu_y, 0.0, 0.0, 0.0, 0.0, 4.0, 34.0, C_PINGU_GOLD, 0.9, 260, true);
            self.shake.trigger(4.6, 170);

            let label = if (0.33..=0.47).contains(&t) {
                "SWEET!"
            } else if t > 0.65 {
                "HIGH!"
            } else {
                "SMACK!"
            };
            self.popups.push(label, self.s.pingu_x - 24.0, self.s.pingu_y - 24.0, 14.0, C_PINGU_GOLD, 720);
            wg::EV_HIT
        } else {
            self.popups.push("MISS!", YETI_X - 38.0, GROUND_Y - 76.0, 12.0, C_CORAL, 650);
            wg::EV_BLIP
        }
    }

    fn step_sub(&mut self, f: f32) -> u32 {
        let mut events = 0u32;

        // Yeti swing timer progression
        match self.s.yeti_state {
            YETI_WINDUP => {
                self.s.yeti_timer = (self.s.yeti_timer + f).min(3.5);
            }
            YETI_SWING => {
                self.s.yeti_timer += f;
                if self.s.swing_checked == 0 && self.s.yeti_timer >= SWING_CONTACT_FRAME {
                    self.s.swing_checked = 1;
                    events |= self.try_club_contact();
                }
                if self.s.phase == PHASE_FALLING && self.s.yeti_timer >= SWING_FOLLOW_FRAMES {
                    self.s.yeti_state = YETI_WATCH;
                }
            }
            _ => {}
        }

        match self.s.phase {
            PHASE_FALLING => {
                self.s.pingu_vy += FALL_GRAVITY * f;
                self.s.pingu_x += self.s.pingu_vx * f;
                self.s.pingu_y += self.s.pingu_vy * f;
                self.s.pingu_rot = (self.s.pingu_vy * 0.045).clamp(-0.35, 0.55);

                if self.s.pingu_y >= GROUND_Y {
                    self.s.pingu_y = GROUND_Y;
                    self.s.pingu_vx = 0.0;
                    self.s.pingu_vy = 0.0;
                    self.s.pingu_rot = 0.0;
                    self.s.hit_x = self.s.pingu_x;
                    self.s.land_mode = LAND_PLUG;
                    self.fx.burst(&mut self.s.rng, self.s.pingu_x, GROUND_Y - 4.0, 18, 125.0, 4.0, 460, C_WHITE, 140.0);
                    self.shake.trigger(5.2, 230);
                    self.popups.push("0.0m!", self.s.pingu_x, GROUND_Y - 44.0, 14.0, C_CORAL, 900);
                    self.complete_throw();
                    events |= wg::EV_BLIP;
                }
            }
            PHASE_FLY => {
                let g = self.flight_gravity();
                if self.s.sliding == 0 {
                    self.s.pingu_vy += g * f;
                    self.s.pingu_x += self.s.pingu_vx * f;
                    self.s.pingu_y += self.s.pingu_vy * f;
                    self.s.pingu_rot = (self.s.pingu_vy * -4.0).clamp(-85.0, 75.0).to_radians();

                    if self.s.pingu_y >= GROUND_Y {
                        self.s.pingu_y = GROUND_Y;
                        let impact_vy = self.s.pingu_vy;
                        if impact_vy >= PLUG_VY_THRESHOLD {
                            self.s.pingu_vx = 0.0;
                            self.s.pingu_vy = 0.0;
                            self.s.pingu_rot = 0.0;
                            self.s.land_mode = LAND_PLUG;
                            self.fx.burst(
                                &mut self.s.rng,
                                self.s.pingu_x,
                                GROUND_Y - 5.0,
                                24,
                                155.0,
                                4.8,
                                520,
                                C_WHITE,
                                180.0,
                            );
                            self.fx.burst(
                                &mut self.s.rng,
                                self.s.pingu_x,
                                GROUND_Y - 3.0,
                                10,
                                110.0,
                                3.6,
                                420,
                                C_SNOW_MID,
                                140.0,
                            );
                            self.shake.trigger(7.2, 300);
                            self.popups.push("THWUMP!", self.s.pingu_x, GROUND_Y - 52.0, 13.0, C_WHITE, 780);
                            self.complete_throw();
                            events |= wg::EV_HIT;
                        } else if impact_vy >= SKIP_MIN_VY {
                            self.s.pingu_vy = -impact_vy * BOUNCE_RESTITUTION;
                            self.s.pingu_vx *= BOUNCE_VX_KEEP;
                            self.s.bounces = self.s.bounces.saturating_add(1);
                            self.push_spur(self.s.pingu_x, 12.0 + impact_vy * 1.4);
                            for _ in 0..10 {
                                let vx = 35.0 + self.s.rng.float() * 115.0;
                                let vy = -(40.0 + self.s.rng.float() * 105.0);
                                let r = 2.4 + self.s.rng.float() * 2.2;
                                self.fx.emit(
                                    self.s.pingu_x,
                                    GROUND_Y - 2.0,
                                    vx,
                                    vy,
                                    220.0,
                                    1.5,
                                    r,
                                    0.3,
                                    C_WHITE,
                                    0.92,
                                    380,
                                    false,
                                );
                            }
                            self.shake.trigger((impact_vy * 0.28).clamp(1.2, 4.5), 140);
                            if self.s.bounces == 1 {
                                self.popups.push("SKIP!", self.s.pingu_x, GROUND_Y - 34.0, 12.0, C_MINT, 620);
                            }
                            events |= wg::EV_BLIP;
                        } else {
                            self.s.pingu_vy = 0.0;
                            self.s.pingu_vx *= BOUNCE_VX_KEEP;
                            self.s.sliding = 1;
                            self.push_spur(self.s.pingu_x, 16.0);
                        }
                    }
                } else {
                    self.s.pingu_x += self.s.pingu_vx * f;
                    self.s.pingu_vx *= SLIDE_FRICTION.powf(f);
                    let step_ms = ((f / FLASH_FPS) * 1000.0).round() as i32;
                    self.s.pingu_rot = tween::damp(self.s.pingu_rot, 0.0, 18.0, step_ms.max(1));

                    if self.s.pingu_vx.abs() > 3.0 && self.s.rng.float() < 0.45 * f {
                        let vx = 25.0 + self.s.rng.float() * 60.0;
                        let vy = -(20.0 + self.s.rng.float() * 45.0);
                        self.fx.emit(
                            self.s.pingu_x + 8.0,
                            GROUND_Y - 2.0,
                            vx,
                            vy,
                            180.0,
                            2.0,
                            2.5,
                            0.4,
                            C_WHITE,
                            0.85,
                            280,
                            false,
                        );
                    }
                    if self.s.pingu_vx.abs() < STOP_VX_THRESHOLD {
                        self.s.pingu_vx = 0.0;
                        self.s.pingu_vy = 0.0;
                        self.s.pingu_rot = 0.0;
                        self.s.land_mode = LAND_SLIDE;
                        self.complete_throw();
                        events |= wg::EV_BLIP;
                    }
                }
            }
            PHASE_RESULT => {
                if self.s.sign_active == SIGN_FALL {
                    self.s.sign_vy += 3.0 * f;
                    self.s.sign_y += self.s.sign_vy * f;
                    if self.s.sign_y >= GROUND_Y {
                        self.s.sign_y = GROUND_Y;
                        self.s.sign_vy = 0.0;
                        self.s.sign_active = SIGN_PLANTED;
                        self.fx.burst(
                            &mut self.s.rng,
                            self.s.sign_x,
                            GROUND_Y - 2.0,
                            10,
                            85.0,
                            3.0,
                            320,
                            C_WHITE,
                            140.0,
                        );
                        self.shake.trigger(2.6, 120);
                        let lbl = format!("{}.{}m", self.s.last_throw_tenths / 10, self.s.last_throw_tenths % 10);
                        self.popups.push(&lbl, self.s.sign_x, GROUND_Y - 76.0, 14.0, C_PINGU_GOLD, 1100);
                        events |= wg::EV_BLIP;
                    }
                }
            }
            _ => {}
        }

        events
    }

    fn draw_parallax_mountains(&self, s: &mut Screen) {
        let (wx0, _wy0, wx1, _wy1) = s.visible();
        let stride = 220.0;
        let start_idx = ((wx0 - stride) / stride).floor() as i32;
        let end_idx = ((wx1 + stride) / stride).ceil() as i32;
        for idx in start_idx..=end_idx {
            let h = hash(0x414C_5000, &idx.to_le_bytes());
            let cx = idx as f32 * stride + ((h & 0xff) as f32 / 255.0 - 0.5) * 36.0;
            let peak_h = 115.0 + (((h >> 8) & 0xff) as f32 / 255.0) * 78.0;
            let half_w = 138.0 + (((h >> 16) & 0xff) as f32 / 255.0) * 44.0;
            let base_y = GROUND_Y + 6.0;
            let top_y = base_y - peak_h;
            let cap_y = top_y + peak_h * 0.38;
            let cap_w = half_w * 0.38;

            s.tri((cx - half_w, base_y), (cx, top_y), (cx + half_w * 0.14, base_y), C_MTN_SHAD, 0.92);
            s.tri((cx, top_y), (cx + half_w, base_y), (cx + half_w * 0.12, base_y), C_MTN_DEEP, 0.92);
            s.tri((cx, top_y), (cx - cap_w, cap_y), (cx + cap_w * 0.18, cap_y + 7.0), C_MTN_LIT, 0.95);
            s.tri(
                (cx, top_y),
                (cx + cap_w * 0.18, cap_y + 7.0),
                (cx + cap_w, cap_y),
                mix(C_ICE_LIGHT, C_MTN_LIT, 0.6),
                0.95,
            );
        }
    }

    fn draw_parallax_hills_and_pines(&self, s: &mut Screen) {
        let (wx0, _wy0, wx1, _wy1) = s.visible();
        let stride = 190.0;
        let start_idx = ((wx0 - stride) / stride).floor() as i32;
        let end_idx = ((wx1 + stride) / stride).ceil() as i32;
        for idx in start_idx..=end_idx {
            let h = hash(0x4849_4C4C, &idx.to_le_bytes());
            let hx = idx as f32 * stride;
            let hill_h = 34.0 + ((h & 0xff) as f32 / 255.0) * 24.0;
            s.ellipse(hx + 60.0, GROUND_Y + 10.0, 128.0, hill_h + 12.0, C_HILL_BODY, 0.96);
            s.ellipse(hx + 52.0, GROUND_Y + 12.0, 118.0, hill_h + 6.0, C_HILL_TOP, 0.6);

            // 1 to 2 snowy pine trees per hill segment (skip directly behind cliff)
            let tree_count = if (h >> 24) & 1 == 0 { 2 } else { 1 };
            for t in 0..tree_count {
                let th = hash(h, &[t as u8]);
                let tx = hx + 22.0 + ((th & 0xff) as f32 / 255.0) * 125.0;
                let scale = 0.72 + (((th >> 8) & 0xff) as f32 / 255.0) * 0.48;
                let base = GROUND_Y - 12.0 - (((th >> 16) & 0x1f) as f32) * 0.45;
                self.draw_pine(s, tx, base, scale);
            }
        }
    }

    fn draw_pine(&self, s: &mut Screen, x: f32, base_y: f32, sc: f32) {
        let trunk_w = 4.2 * sc;
        let trunk_h = 11.0 * sc;
        s.rect(x - trunk_w * 0.5, base_y - trunk_h, trunk_w, trunk_h + 4.0, 1.0, C_PINE_TRUNK, 1.0);

        for tier in 0..3 {
            let ty = base_y - trunk_h - tier as f32 * 10.0 * sc;
            let hw = (14.5 - tier as f32 * 3.0) * sc;
            let th = (15.5 - tier as f32 * 1.4) * sc;
            s.tri((x - hw, ty), (x, ty - th), (x + hw, ty), C_PINE_DARK, 1.0);
            s.tri((x - hw * 0.75, ty), (x, ty - th), (x + hw * 0.15, ty), C_PINE_MID, 0.85);
            // Snow cap on boughs
            s.tri((x - hw * 0.52, ty - th * 0.42), (x, ty - th), (x + hw * 0.48, ty - th * 0.46), C_WHITE, 0.92);
        }
    }

    fn draw_snow_ground(&self, s: &mut Screen) {
        let (wx0, _wy0, wx1, wy1) = s.visible();
        let w = (wx1 - wx0).max(1.0);
        let h = (wy1 - GROUND_Y + 8.0).max(24.0);
        s.rect_grad(wx0, GROUND_Y, w, h, 0.0, C_SNOW_MID, C_SNOW_BOT, 1.0);
        s.rect(wx0, GROUND_Y - 2.0, w, 10.0, 0.0, C_SNOW_TOP, 0.96);
        s.line(wx0, GROUND_Y, wx1, GROUND_Y, 1.2, C_ICE_LIGHT, 0.9);

        // Subtle repeating snowdrift contour curves
        let stride = 160.0;
        let s_idx = ((wx0 - stride) / stride).floor() as i32;
        let e_idx = ((wx1 + stride) / stride).ceil() as i32;
        for idx in s_idx..=e_idx {
            let dx = idx as f32 * stride;
            s.ellipse(dx + 75.0, GROUND_Y + 26.0, 62.0, 6.0, C_SNOW_TOP, 0.35);
            s.ellipse(dx + 20.0, GROUND_Y + 42.0, 44.0, 4.5, C_ICE_LIGHT, 0.3);
        }
    }

    fn draw_signposts(&self, s: &mut Screen) {
        let (wx0, _wy0, wx1, _wy1) = s.visible();
        // Distance markers every 50 meters (`500 px`), matching Flash `wert = 100, 150, 200, 250, 300...`
        let max_m = (((self.s.hit_x - (wx0 - 80.0)) / 10.0).ceil() as i32).max(50);
        let min_m = (((self.s.hit_x - (wx1 + 80.0)) / 10.0).floor() as i32).max(50);
        let first_m = ((min_m + 49) / 50).max(1) * 50;
        let last_m = (max_m / 50) * 50;
        let mut m = first_m;
        while m <= last_m {
            let sx = self.s.hit_x - (m as f32) * 10.0;
            let major = m % 100 == 0;
            let post_h = if major { 54.0 } else { 44.0 };
            let board_w = if major { 44.0 } else { 36.0 };
            let board_h = if major { 22.0 } else { 18.0 };

            // Snow mound around post base
            s.ellipse(sx, GROUND_Y + 1.5, 11.0, 4.2, C_ICE_LIGHT, 0.9);
            s.ellipse(sx, GROUND_Y, 9.0, 3.0, C_WHITE, 0.95);
            // Wooden post
            s.rect(sx - 2.4, GROUND_Y - post_h, 4.8, post_h, 1.0, C_WOOD_SIGN, 1.0);
            s.rect(sx - 1.2, GROUND_Y - post_h, 1.6, post_h, 0.5, C_CLUB_LIGHT, 0.65);

            // Board plaque
            let bx = sx - board_w * 0.5;
            let by = GROUND_Y - post_h - board_h * 0.45;
            s.rect(bx + 2.0, by + 2.5, board_w, board_h, 3.0, C_ICE_DEEP, 0.22);
            s.rect(bx, by, board_w, board_h, 3.0, C_SIGN_FACE, 1.0);
            s.rect_outline(bx, by, board_w, board_h, 3.0, 1.1, C_WOOD_SIGN, 1.0);
            if major {
                s.rect(bx + 1.5, by + 1.5, board_w - 3.0, 4.5, 1.5, C_SIGN_RED, 0.9);
            }
            // Snow cap on signpost
            s.ellipse(sx, by - 0.5, board_w * 0.45, 2.8, C_WHITE, 0.95);

            let label = format!("{m}");
            s.text_c(&label, sx, by + board_h * 0.58, if major { 11.5 } else { 10.0 }, C_CLUB_DARK, 1.0);
            m += 50;
        }
    }

    fn draw_cliff(&self, s: &mut Screen) {
        let (_wx0, _wy0, wx1, _wy1) = s.visible();
        let right = wx1.max(STAGE_W + 40.0);
        if CLIFF_EDGE_X > right {
            return;
        }
        let body_x = CLIFF_EDGE_X + 12.0;
        let body_w = (right - body_x + 20.0).max(20.0);

        // Main icy cliff rock mass
        s.rect_grad_h(
            body_x,
            CLIFF_TOP_Y + 4.0,
            body_w,
            GROUND_Y - CLIFF_TOP_Y + 4.0,
            0.0,
            C_ICE_DARK,
            C_ICE_DEEP,
            1.0,
        );
        // Sculpted ice ledge overhang
        let cliff_face = [
            (CLIFF_EDGE_X - 8.0, CLIFF_TOP_Y),
            (body_x + 30.0, CLIFF_TOP_Y),
            (body_x + 30.0, GROUND_Y + 4.0),
            (body_x + 12.0, GROUND_Y + 4.0),
            (body_x + 4.0, GROUND_Y - 68.0),
            (body_x + 10.0, CLIFF_TOP_Y + 95.0),
            (CLIFF_EDGE_X + 2.0, CLIFF_TOP_Y + 26.0),
        ];
        s.fill_poly(&cliff_face, C_ICE_MID, 1.0);

        // Glacial facets
        s.tri(
            (CLIFF_EDGE_X + 4.0, CLIFF_TOP_Y + 14.0),
            (body_x + 16.0, CLIFF_TOP_Y + 22.0),
            (body_x + 6.0, CLIFF_TOP_Y + 110.0),
            C_ICE_LIGHT,
            0.7,
        );
        s.tri(
            (body_x + 18.0, CLIFF_TOP_Y + 60.0),
            (body_x + 42.0, CLIFF_TOP_Y + 130.0),
            (body_x + 12.0, GROUND_Y - 18.0),
            C_ICE_DARK,
            0.65,
        );

        // Icicles hanging under ledge
        for i in 0..4 {
            let ix = CLIFF_EDGE_X - 2.0 + i as f32 * 7.5;
            let ilen = 12.0 + ((i * 5) % 3) as f32 * 5.0;
            s.tri(
                (ix - 3.0, CLIFF_TOP_Y + 12.0),
                (ix + 3.0, CLIFF_TOP_Y + 12.0),
                (ix, CLIFF_TOP_Y + 12.0 + ilen),
                C_SKY_BOT_C,
                0.92,
            );
        }

        // Snow cap on cliff top
        s.rect(CLIFF_EDGE_X - 10.0, CLIFF_TOP_Y - 4.0, right - CLIFF_EDGE_X + 30.0, 14.0, 6.0, C_WHITE, 1.0);
        s.line(CLIFF_EDGE_X - 6.0, CLIFF_TOP_Y + 8.0, right + 10.0, CLIFF_TOP_Y + 8.0, 1.2, C_ICE_LIGHT, 0.85);
    }

    fn draw_spurs(&self, s: &mut Screen) {
        for sp in &self.s.spurs {
            if sp.active == 0 {
                continue;
            }
            s.ellipse(sp.x, GROUND_Y + 1.5, sp.width * 0.55, 3.2, C_SNOW_TRACK, 0.85);
            s.ellipse(sp.x + sp.width * 0.2, GROUND_Y - 1.0, sp.width * 0.35, 2.2, C_WHITE, 0.95);
        }
    }

    fn draw_shadow(&self, s: &mut Screen) {
        if self.s.phase == PHASE_READY {
            s.ellipse(self.s.pingu_x, CLIFF_TOP_Y + 1.0, 10.0, 2.8, C_ICE_DARK, 0.35);
            return;
        }
        let alt = (GROUND_Y - self.s.pingu_y).max(0.0);
        let alpha = (0.45 * (1.0 - alt / 520.0)).clamp(0.05, 0.45);
        let rx = (12.0 - alt * 0.012).clamp(4.5, 12.0);
        s.ellipse(self.s.pingu_x, GROUND_Y + 2.0, rx, 3.0, C_MTN_DEEP, alpha);
    }

    fn draw_yeti(&self, s: &mut Screen) {
        let (wx0, _wy0, wx1, _wy1) = s.visible();
        let x = YETI_X;
        if x + 80.0 < wx0 || x - 80.0 > wx1 {
            return;
        }
        let y = GROUND_Y;
        let breath = (self.idle_phase * 2.2).sin() * 1.4;

        // Club arm rotation & lean based on yeti_state
        let (lean, club_ang) = match self.s.yeti_state {
            YETI_IDLE => (0.04, 0.95 + (self.idle_phase * 1.8).sin() * 0.04),
            YETI_WINDUP => {
                let t = (self.s.yeti_timer / 3.0).clamp(0.0, 1.0);
                let ease = tween::out_quad(t);
                (tween::lerp(0.04, 0.22, ease), tween::lerp(0.95, 2.15, ease))
            }
            YETI_SWING => {
                let t = (self.s.yeti_timer / SWING_CONTACT_FRAME).clamp(0.0, 2.4);
                if t <= 1.0 {
                    let e = tween::in_quad(t);
                    (tween::lerp(0.22, -0.22, e), tween::lerp(2.15, -0.15, e))
                } else {
                    let e = ((t - 1.0) / 1.4).clamp(0.0, 1.0);
                    (tween::lerp(-0.22, -0.10, e), tween::lerp(-0.15, -1.35, tween::out_quad(e)))
                }
            }
            _ => (-0.08, -1.25),
        };

        // Ground shadow under Yeti
        s.ellipse(x - 2.0, y + 2.0, 22.0, 5.0, C_MTN_DEEP, 0.35);

        // Sturdy feet & legs
        s.ellipse(x - 10.0, y - 3.0, 9.0, 4.5, C_YETI_SHAD, 1.0);
        s.ellipse(x + 9.0, y - 3.0, 9.0, 4.5, C_YETI_SHAD, 1.0);
        s.rect(x - 15.0, y - 20.0, 11.0, 18.0, 4.0, C_YETI_SHAD, 1.0);
        s.rect(x + 3.0, y - 20.0, 11.0, 18.0, 4.0, C_YETI_FUR, 1.0);

        let body_xf = Transform::trs(x, y - 38.0 + breath, lean, 1.0, 1.0);

        // Big shaggy torso
        let torso =
            [(-20.0, 18.0), (-23.0, -4.0), (-16.0, -24.0), (0.0, -28.0), (17.0, -23.0), (22.0, -2.0), (18.0, 18.0)];
        s.fill_poly_xf(&torso, &body_xf, C_YETI_FUR, 1.0);
        let belly_shad = [(-18.0, 16.0), (-20.0, 0.0), (-8.0, -14.0), (14.0, 16.0)];
        s.fill_poly_xf(&belly_shad, &body_xf, C_YETI_SHAD, 0.55);
        s.polyline_xf(&torso, true, &body_xf, 0.9, C_ICE_DARK, 0.75);

        // Yeti face & head
        let head_c = body_xf.apply(-3.0, -26.0);
        s.disc(head_c.0, head_c.1, 15.0, C_YETI_FUR, 1.0);
        s.ring(head_c.0, head_c.1, 15.0, 1.1, C_ICE_DARK, 0.6);
        let face_c = body_xf.apply(-6.5, -24.5);
        s.ellipse(face_c.0, face_c.1, 9.5, 8.0, C_YETI_SKIN, 1.0);
        // Eyes looking left toward Pingu
        let e1 = body_xf.apply(-10.5, -27.5);
        let e2 = body_xf.apply(-4.5, -27.5);
        s.disc(e1.0, e1.1, 2.2, C_WHITE, 1.0);
        s.disc(e2.0, e2.1, 2.2, C_WHITE, 1.0);
        s.disc(e1.0 - 0.8, e1.1, 1.1, C_PINGU_INK, 1.0);
        s.disc(e2.0 - 0.8, e2.1, 1.1, C_PINGU_INK, 1.0);
        // Friendly grin
        let m1 = body_xf.apply(-11.0, -20.5);
        let m2 = body_xf.apply(-3.0, -20.0);
        s.line(m1.0, m1.1, m2.0, m2.1, 1.0, C_ICE_DEEP, 0.9);

        // Swinging arm & wooden club anchored at shoulder
        let shoulder = body_xf.apply(-6.0, -10.0);
        let club_xf = Transform::trs(shoulder.0, shoulder.1, club_ang, 1.0, 1.0);

        // Wooden club extending leftward (`-x` in local club frame)
        let club_poly = [(-16.0, -2.5), (-42.0, -5.8), (-46.0, -2.5), (-46.0, 3.5), (-41.0, 6.2), (-16.0, 2.5)];
        s.fill_poly_xf(&club_poly, &club_xf, C_CLUB_LIGHT, 1.0);
        s.polyline_xf(&club_poly, true, &club_xf, 0.85, C_CLUB_DARK, 0.95);
        // Wood grain & knot on club head
        let g1 = club_xf.apply(-36.0, -2.0);
        let g2 = club_xf.apply(-24.0, -1.0);
        s.line(g1.0, g1.1, g2.0, g2.1, 0.7, C_CLUB_DARK, 0.7);

        // Yeti furry arm & hand gripping club handle
        let elbow = club_xf.apply(-9.0, 0.0);
        let hand = club_xf.apply(-18.0, 0.0);
        s.line(shoulder.0, shoulder.1, elbow.0, elbow.1, 5.2, C_YETI_FUR, 1.0);
        s.line(elbow.0, elbow.1, hand.0, hand.1, 4.4, C_YETI_FUR, 1.0);
        s.disc(hand.0, hand.1, 4.2, C_YETI_SKIN, 1.0);
    }

    fn draw_penguin(&self, s: &mut Screen) {
        let px = self.s.pingu_x;
        let py = self.s.pingu_y;

        // Plugged head-first into snow (`steck`)!
        if self.s.land_mode == LAND_PLUG && self.s.phase == PHASE_RESULT {
            let wiggle = (self.idle_phase * 9.0).sin() * 0.14;
            let xf = Transform::trs(px, py - 4.0, wiggle, 1.0, 1.0);

            // Displaced snow mound at entry hole
            s.ellipse(px, py + 1.0, 16.0, 6.0, C_ICE_LIGHT, 0.95);
            s.ellipse(px, py - 1.0, 13.0, 4.2, C_WHITE, 1.0);

            // Upside-down chubby torso sticking out of the snow
            let body =
                [(-7.5, 0.0), (-9.5, -14.0), (-6.5, -24.0), (0.0, -27.0), (6.5, -24.0), (9.5, -14.0), (7.5, 0.0)];
            s.fill_poly_xf(&body, &xf, C_PINGU_BLACK, 1.0);
            let belly = [(-4.8, -1.0), (-5.8, -15.0), (0.0, -22.0), (5.8, -15.0), (4.8, -1.0)];
            s.fill_poly_xf(&belly, &xf, C_WHITE, 1.0);
            // Dangling tail tuft + fluttering webbed feet on top!
            let tail = [(-2.0, -25.0), (0.0, -32.0), (2.5, -25.0)];
            s.fill_poly_xf(&tail, &xf, C_PINGU_BLACK, 1.0);
            let f1 = xf.apply(-5.0, -26.0);
            let f2 = xf.apply(5.0, -26.0);
            let f1t = xf.apply(-10.0, -32.0 + wiggle * 16.0);
            let f2t = xf.apply(10.0, -32.0 - wiggle * 16.0);
            s.line(f1.0, f1.1, f1t.0, f1t.1, 2.2, C_PINGU_ORANGE, 1.0);
            s.line(f2.0, f2.1, f2t.0, f2t.1, 2.2, C_PINGU_ORANGE, 1.0);
            s.disc(f1t.0, f1t.1, 2.6, C_PINGU_GOLD, 1.0);
            s.disc(f2t.0, f2t.1, 2.6, C_PINGU_GOLD, 1.0);
            return;
        }

        // Landed upright / dazed on snow (`landok`)
        if self.s.land_mode == LAND_SLIDE && self.s.phase == PHASE_RESULT {
            let bob = (self.idle_phase * 4.5).sin() * 1.2;
            let xf = Transform::trs(px, py - 10.0 + bob, 0.0, 1.0, 1.0);
            self.draw_standing_penguin(s, &xf, true);
            // Tiny spinning stars over head for classic cartoon impact
            for k in 0..3 {
                let a = self.idle_phase * 3.8 + k as f32 * (TAU / 3.0);
                s.disc(px + a.cos() * 11.0, py - 29.0 + a.sin() * 3.5, 1.8, C_PINGU_GOLD, 0.95);
            }
            return;
        }

        // Standing on cliff (`PHASE_READY`)
        if self.s.phase == PHASE_READY {
            let bob = (self.idle_phase * 3.2).sin() * 1.0;
            let xf = Transform::trs(px, py + bob, 0.0, 1.0, 1.0);
            self.draw_standing_penguin(s, &xf, false);
            return;
        }

        // Falling or Flying (horizontal torpedo orientation facing LEFT, rotated by `pingu_rot`)
        let flap = (self.idle_phase * 22.0).sin() * 4.0;
        let xf = Transform::trs(px, py - 5.0, self.s.pingu_rot, 1.0, 1.0);

        // Beak pointing left (`-x`)
        let b1 = xf.apply(-12.0, -3.5);
        let b2 = xf.apply(-12.0, 1.5);
        let b3 = xf.apply(-20.0, -0.5);
        s.tri(b1, b2, b3, C_PINGU_GOLD, 1.0);

        // Trailing feet at right (`+x`)
        let ft1 = xf.apply(12.0, 1.5);
        let ft2 = xf.apply(18.0, 4.0);
        let ft3 = xf.apply(18.0, -1.0);
        s.line(ft1.0, ft1.1, ft2.0, ft2.1, 2.0, C_PINGU_ORANGE, 1.0);
        s.line(ft1.0, ft1.1, ft3.0, ft3.1, 2.0, C_PINGU_ORANGE, 1.0);

        // Torso & head facing left
        let body = [
            (-14.0, -1.0),
            (-11.0, -7.0),
            (-2.0, -8.5),
            (10.0, -6.5),
            (14.5, 0.0),
            (10.0, 6.5),
            (-3.0, 7.5),
            (-12.5, 4.5),
        ];
        s.fill_poly_xf(&body, &xf, C_PINGU_BLACK, 1.0);

        // White belly on lower side (`+y`)
        let belly = [(-9.5, 0.5), (9.5, 0.5), (12.0, 3.8), (8.0, 6.2), (-3.0, 7.0), (-10.5, 4.2)];
        s.fill_poly_xf(&belly, &xf, C_WHITE, 1.0);

        // Flapping flipper
        let wing = [(-2.0, -1.5), (4.5, -1.0), (6.5, -7.5 + flap), (-1.0, -5.0 + flap * 0.5)];
        s.fill_poly_xf(&wing, &xf, C_PINGU_BLACK, 1.0);
        s.polyline_xf(&wing, true, &xf, 0.6, C_ICE_LIGHT, 0.45);

        // Expressive eye
        let eye = xf.apply(-8.5, -3.2);
        s.disc(eye.0, eye.1, 2.4, C_WHITE, 1.0);
        s.disc(eye.0 - 0.7, eye.1, 1.2, C_PINGU_INK, 1.0);
    }

    fn draw_standing_penguin(&self, s: &mut Screen, xf: &Transform, wavy: bool) {
        // Feet
        let fl = xf.apply(-4.5, 10.5);
        let fr = xf.apply(3.5, 10.5);
        s.ellipse(fl.0, fl.1, 4.5, 2.2, C_PINGU_ORANGE, 1.0);
        s.ellipse(fr.0, fr.1, 4.5, 2.2, C_PINGU_GOLD, 1.0);

        // Upright chubby body facing left
        let body = [(-7.5, 9.5), (-9.0, 0.0), (-6.5, -10.5), (0.0, -13.0), (6.5, -10.0), (8.5, 1.0), (7.0, 9.5)];
        s.fill_poly_xf(&body, xf, C_PINGU_BLACK, 1.0);
        let belly = [(-6.8, 8.2), (-7.2, -2.0), (-2.5, -6.5), (3.0, -2.0), (2.8, 8.2)];
        s.fill_poly_xf(&belly, xf, C_WHITE, 1.0);

        // Beak pointing left
        let b1 = xf.apply(-6.5, -8.0);
        let b2 = xf.apply(-6.5, -4.5);
        let b3 = xf.apply(-13.5, -6.0);
        s.tri(b1, b2, b3, C_PINGU_GOLD, 1.0);

        // Flipper
        let flap = if wavy { (self.idle_phase * 12.0).sin() * 4.5 } else { (self.idle_phase * 3.2).sin() * 1.5 };
        let wing = [(0.5, -3.0), (5.5, -2.0), (8.5, 4.5 + flap), (1.0, 5.5)];
        s.fill_poly_xf(&wing, xf, C_PINGU_BLACK, 1.0);
        s.polyline_xf(&wing, true, xf, 0.5, C_ICE_LIGHT, 0.45);

        // Eye
        let eye = xf.apply(-4.2, -8.2);
        s.disc(eye.0, eye.1, 2.2, C_WHITE, 1.0);
        s.disc(eye.0 - 0.6, eye.1, 1.1, C_PINGU_INK, 1.0);
    }

    fn draw_distance_sign(&self, s: &mut Screen) {
        if self.s.sign_active == SIGN_NONE {
            return;
        }
        let sx = self.s.sign_x;
        let sy = self.s.sign_y;
        let pole_h = 68.0;
        let bw = 54.0;
        let bh = 26.0;

        if self.s.sign_active == SIGN_PLANTED {
            s.ellipse(sx, sy + 1.0, 12.0, 4.0, C_ICE_LIGHT, 0.9);
            s.ellipse(sx, sy - 0.5, 9.0, 2.8, C_WHITE, 0.95);
        }

        s.rect(sx - 2.6, sy - pole_h, 5.2, pole_h, 1.2, C_WOOD_SIGN, 1.0);
        let bx = sx - bw * 0.5;
        let by = sy - pole_h - bh * 0.5;
        s.shadow(bx, by, bw, bh, 4.0, 4.0, C_ICE_DEEP, 0.22);
        s.rect(bx, by, bw, bh, 4.0, C_WHITE, 1.0);
        s.rect(bx + 2.0, by + 2.0, bw - 4.0, 7.0, 2.0, C_SIGN_RED, 1.0);
        s.rect_outline(bx, by, bw, bh, 4.0, 1.2, C_WOOD_SIGN, 1.0);

        let dist_str = format!("{}.{}m", self.s.last_throw_tenths / 10, self.s.last_throw_tenths % 10);
        s.text_c(&dist_str, sx, by + 17.5, 11.5, C_PINGU_BLACK, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let throw_num =
            if self.s.throws_done >= MAX_THROWS as u32 { MAX_THROWS as u32 } else { self.s.throws_done + 1 };
        let best_m = (self.s.best_throw + 5) / 10;
        let mode_label = if self.s.opt[0] == 1 { "LOW-G" } else { "CLASSIC" };
        let mode_col = if self.s.opt[0] == 1 { C_AURORA } else { C_PINGU_GOLD };

        // Top-left primary telemetry bar
        s.rect(10.0, 8.0, 392.0, 28.0, 7.0, C_HUD_BG, 0.84);
        s.rect_outline(10.0, 8.0, 392.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.85);

        let thr_str = format!("THROW {throw_num}/{MAX_THROWS}");
        let tot_str = format!("TOTAL {}m", self.s.total_dist);
        let bst_str = format!("BEST {best_m}m");
        s.text(&thr_str, 20.0, 22.0, 12.0, C_PINGU_GOLD, 1.0);
        s.text(&tot_str, 118.0, 22.0, 12.0, C_WHITE, 1.0);
        s.text(&bst_str, 222.0, 22.0, 12.0, C_MINT, 1.0);

        s.rect(318.0, 12.5, 74.0, 19.0, 5.0, mode_col, 0.22);
        s.rect_outline(318.0, 12.5, 74.0, 19.0, 5.0, 0.8, mode_col, 0.82);
        s.text_c(mode_label, 355.0, 22.0, 10.0, mode_col, 1.0);

        // Compact 5-throw scorecard chips underneath top bar
        for i in 0..MAX_THROWS {
            let cx = 10.0 + i as f32 * 58.0;
            let done = (i as u32) < self.s.throws_done;
            let active = (i as u32) == self.s.throws_done && self.s.series_over == 0;
            let bg = if active { C_ICE_DARK } else { C_HUD_BG };
            let border = if active {
                C_PINGU_GOLD
            } else if done {
                C_MINT
            } else {
                C_HUD_LINE
            };
            s.rect(cx, 41.0, 53.0, 17.0, 4.0, bg, 0.78);
            s.rect_outline(cx, 41.0, 53.0, 17.0, 4.0, 0.7, border, 0.85);
            if done {
                let d = self.s.throw_dists[i];
                let lbl = format!("{}.{}", d / 10, d % 10);
                s.text_c(&lbl, cx + 26.5, 49.5, 9.5, C_WHITE, 1.0);
            } else if active && self.s.phase == PHASE_FLY {
                let live = ((self.s.hit_x - self.s.pingu_x).max(0.0) / 10.0).round() as u32;
                let lbl = format!("{live}m");
                s.text_c(&lbl, cx + 26.5, 49.5, 9.5, C_PINGU_GOLD, 1.0);
            } else {
                let lbl = format!("#{}", i + 1);
                s.text_c(&lbl, cx + 26.5, 49.5, 9.0, C_ICE_LIGHT, 0.8);
            }
        }

        // Top-right Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // High-altitude callout when Pingu climbs above top of visible sky
        if self.s.phase == PHASE_FLY && self.s.pingu_y < vy0 + 18.0 {
            let alt_m = ((GROUND_Y - self.s.pingu_y) / 10.0).round().max(0.0) as u32;
            let ax = (self.s.pingu_x + self.s.cam_x).clamp(60.0, STAGE_W - 60.0);
            let ay = (vy0 + 26.0).max(52.0);
            s.rect(ax - 32.0, ay - 11.0, 64.0, 22.0, 6.0, C_HUD_BG, 0.86);
            s.rect_outline(ax - 32.0, ay - 11.0, 64.0, 22.0, 6.0, 0.9, C_PINGU_GOLD, 0.9);
            let txt = format!("^ {alt_m}m");
            s.text_c(&txt, ax, ay, 10.5, C_PINGU_GOLD, 1.0);
        }

        // Contextual phase banners
        if self.s.series_over != 0 {
            s.rect(175.0, 74.0, 300.0, 44.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(175.0, 74.0, 300.0, 44.0, 8.0, 1.1, C_PINGU_GOLD, 0.92);
            let title = format!("SERIES COMPLETE! TOTAL {}m", self.s.total_dist);
            let sub =
                format!("BEST THROW: {}.{}m  |  PRESS R TO REPLAY", self.s.best_throw / 10, self.s.best_throw % 10);
            s.text_c(&title, STAGE_W * 0.5, 89.0, 13.0, C_PINGU_GOLD, 1.0);
            s.text_c(&sub, STAGE_W * 0.5, 106.0, 9.5, C_WHITE, 0.95);
        } else if self.s.phase == PHASE_READY {
            s.rect(146.0, 128.0, 290.0, 46.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(146.0, 128.0, 290.0, 46.0, 8.0, 1.0, C_HUD_LINE, 0.88);
            s.text_c("CLICK / SPACE / UP TO JUMP OFF CLIFF", 291.0, 144.0, 11.5, C_WHITE, 1.0);
            s.text_c("SECOND CLICK / SPACE SWINGS YETI'S CLUB!", 291.0, 161.0, 9.5, C_PINGU_GOLD, 0.95);
        } else if self.s.phase == PHASE_FALLING && self.s.yeti_state == YETI_WINDUP {
            let pby = GROUND_Y - self.s.pingu_y;
            if (0.0..=140.0).contains(&pby) {
                s.rect(368.0, 246.0, 122.0, 24.0, 6.0, C_HUD_BG, 0.82);
                s.rect_outline(368.0, 246.0, 122.0, 24.0, 6.0, 0.9, C_PINGU_GOLD, 0.9);
                s.text_c("SWING NOW!", 429.0, 258.0, 11.0, C_PINGU_GOLD, 1.0);
            }
        } else if self.s.phase == PHASE_RESULT && self.s.throws_done < MAX_THROWS as u32 {
            s.rect(185.0, 74.0, 280.0, 30.0, 7.0, C_HUD_BG, 0.84);
            s.rect_outline(185.0, 74.0, 280.0, 30.0, 7.0, 0.9, C_MINT, 0.88);
            let msg = format!(
                "THROW {}/{}: {}.{}m  (TAP / SPACE FOR NEXT)",
                self.s.throws_done,
                MAX_THROWS,
                self.s.last_throw_tenths / 10,
                self.s.last_throw_tenths % 10
            );
            s.text_c(&msg, STAGE_W * 0.5, 89.0, 10.5, C_WHITE, 1.0);
        }

        // Portrait telemetry framing when tall aspect ratio leaves extra vertical space
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 2.0, vx1, STAGE_H + 2.0, 1.2, C_HUD_LINE, 0.5);
            s.rect(24.0, STAGE_H + 26.0, STAGE_W - 48.0, 72.0, 9.0, C_HUD_BG, 0.86);
            s.rect_outline(24.0, STAGE_H + 26.0, STAGE_W - 48.0, 72.0, 9.0, 1.0, C_HUD_LINE, 0.82);
            s.text("TAP TO DROP  ->  TAP AGAIN TO BAT PINGU!", 40.0, STAGE_H + 46.0, 12.0, C_WHITE, 0.96);
            let sub = format!("THROWS COMPLETED: {}/{MAX_THROWS}   |   MODE: {mode_label}", self.s.throws_done);
            s.text(&sub, 40.0, STAGE_H + 74.0, 11.5, mode_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -2.0, vx1, -2.0, 1.2, C_HUD_LINE, 0.45);
            s.text_c("YETI SPORTS: PINGU THROW", STAGE_W * 0.5, -26.0, 15.0, C_WHITE, 0.92);
        }
    }
}

impl Game for PinguThrow {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = PinguThrow {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
            idle_phase: 0.0,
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
        self.begin_throw();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.idle_phase = 0.0;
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
        self.idle_phase = (self.idle_phase + dt_s * 3.0) % TAU;

        if self.s.series_over != 0 {
            self.s.pointer_tap = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_WIN;
            }
            return 0;
        }

        let tap = self.s.pointer_tap != 0;
        self.s.pointer_tap = 0;
        let jump_press = tap || (input.pressed & (wg::A | wg::UP)) != 0;
        let swing_press = tap || (input.pressed & wg::A) != 0;

        let mut events = 0u32;

        if self.s.phase != PHASE_READY {
            self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        }

        match self.s.phase {
            PHASE_READY => {
                if jump_press {
                    self.s.phase = PHASE_FALLING;
                    self.s.pingu_vx = CLIFF_HOP_VX;
                    self.s.pingu_vy = CLIFF_HOP_VY + (self.s.rng.float() - 0.5) * 0.4;
                    self.s.yeti_state = YETI_WINDUP;
                    self.s.yeti_timer = 0.0;
                    self.s.swing_checked = 0;
                    self.fx.burst(&mut self.s.rng, CLIFF_PINGU_X, CLIFF_TOP_Y, 8, 70.0, 2.8, 300, C_WHITE, 110.0);
                    events |= wg::EV_BLIP;
                }
            }
            PHASE_FALLING => {
                if swing_press && self.s.yeti_state == YETI_WINDUP {
                    self.s.yeti_state = YETI_SWING;
                    self.s.yeti_timer = 0.0;
                    self.s.swing_checked = 0;
                }
            }
            PHASE_RESULT => {
                self.s.result_ms = self.s.result_ms.saturating_add(dt_ms);
            }
            _ => {}
        }

        // Frame-rate-independent substeps (~8ms max) at 33fps Flash time scale
        if self.s.phase == PHASE_FALLING || self.s.phase == PHASE_FLY || self.s.phase == PHASE_RESULT {
            let substeps = ((dt_ms + 7) / 8).max(1);
            let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);
            for _ in 0..substeps {
                let prev_phase = self.s.phase;
                events |= self.step_sub(sub_f);
                if prev_phase != self.s.phase && self.s.phase == PHASE_RESULT {
                    break;
                }
            }
        }

        if self.s.phase == PHASE_FLY {
            self.trail.push(self.s.pingu_x, self.s.pingu_y - 5.0, 5.0);
            self.s.cam_x = (CAM_ANCHOR_X - self.s.pingu_x).max(0.0);
        } else if self.s.phase == PHASE_RESULT {
            self.s.cam_x = (CAM_ANCHOR_X - self.s.pingu_x).max(0.0);
            if self.s.throws_done < MAX_THROWS as u32 {
                let skip_ready = self.s.sign_active == SIGN_PLANTED && jump_press;
                if skip_ready || self.s.result_ms >= RESULT_AUTO_NEXT_MS {
                    self.begin_throw();
                }
            } else {
                let finish_early = jump_press;
                let settled = self.s.sign_active == SIGN_PLANTED && self.s.result_ms >= SERIES_END_SETTLE_MS;
                if finish_early || settled || self.s.result_ms >= 1000 {
                    if self.s.sign_active == SIGN_FALL {
                        self.s.sign_y = GROUND_Y;
                        self.s.sign_vy = 0.0;
                        self.s.sign_active = SIGN_PLANTED;
                    }
                    self.s.series_over = 1;
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        return events | wg::EV_GAMEOVER | wg::EV_WIN;
                    }
                }
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.s.series_over == 0 {
                self.s.pointer_tap = 1;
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
        let low_g = self.s.opt[0] == 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let w = (bx1 - bx0).max(1.0);
            let h = (by1 - by0).max(1.0);
            let (top_c, mid_c, bot_c) = if low_g {
                (C_SKY_TOP_LG, C_SKY_MID_LG, C_SKY_BOT_LG)
            } else {
                (C_SKY_TOP_C, C_SKY_MID_C, C_SKY_BOT_C)
            };
            s.rect_grad(bx0, by0, w, h, 0.0, top_c, bot_c, 1.0);
            s.rect_grad(bx0, 12.0, w, GROUND_Y - 12.0, 0.0, mid_c, bot_c, 0.55);

            if low_g {
                // High-altitude stars and subtle aurora band
                for idx in 0..26u32 {
                    let sh = hash(0x5354_4152, &idx.to_le_bytes());
                    let sx = bx0 + ((sh & 0xffff) as f32 / 65535.0) * w;
                    let sy = by0 + (((sh >> 16) & 0xffff) as f32 / 65535.0) * (GROUND_Y - by0) * 0.65;
                    let r = 0.8 + ((sh >> 4) & 3) as f32 * 0.35;
                    s.disc(sx, sy, r, C_WHITE, 0.72);
                }
                s.cubic_bezier(
                    (bx0 - 20.0, 82.0),
                    (bx0 + w * 0.32, 34.0),
                    (bx0 + w * 0.68, 124.0),
                    (bx1 + 20.0, 62.0),
                    14.0,
                    C_AURORA,
                    0.16,
                );
                s.disc_grad(118.0, 74.0, 42.0, C_WHITE, C_SKY_MID_LG, 0.25, 0.0);
                s.disc(118.0, 74.0, 16.0, C_MTN_LIT, 0.92);
            } else {
                // Crisp winter sun and drifting soft clouds
                s.disc_grad(114.0, 76.0, 52.0, C_SUN, C_SKY_MID_C, 0.35, 0.0);
                s.disc(114.0, 76.0, 19.0, C_SUN, 0.95);
                let clouds = [(195.0, 78.0, 44.0), (355.0, 56.0, 54.0), (505.0, 92.0, 38.0)];
                for (cx, cy, cr) in clouds {
                    s.ellipse(cx, cy, cr, cr * 0.34, C_WHITE, 0.84);
                    s.ellipse(cx - cr * 0.42, cy + 3.0, cr * 0.56, cr * 0.26, C_SKY_BOT_C, 0.88);
                    s.ellipse(cx + cr * 0.44, cy + 2.0, cr * 0.52, cr * 0.25, C_WHITE, 0.86);
                }
            }
        });

        let (sx, sy) = self.shake.offset();
        let cam = self.s.cam_x;

        // Far parallax alpine peaks
        s.with_offset(cam * 0.14 + sx * 0.3, sy * 0.3, |s| {
            self.draw_parallax_mountains(s);
        });

        // Mid-ground snow hills & pine trees
        s.with_offset(cam * 0.40 + sx * 0.6, sy * 0.6, |s| {
            self.draw_parallax_hills_and_pines(s);
        });

        // Foreground world plane
        s.with_offset(cam + sx, sy, |s| {
            self.draw_snow_ground(s);
            self.draw_signposts(s);
            self.draw_cliff(s);
            self.draw_spurs(s);
            self.draw_shadow(s);
            self.draw_yeti(s);
            self.trail.draw(s, 3.8, mix(C_WHITE, C_TRAIL, 0.55), 0.6);
            self.draw_penguin(s);
            self.draw_distance_sign(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.series_over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.total_dist
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.total_dist)
    }

    fn over(&self) -> bool {
        self.s.series_over != 0
    }

    fn won(&self) -> bool {
        self.s.series_over != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.total_dist as i32,
            1 => ((self.s.best_throw + 5) / 10) as i32,
            2 => self.s.throws_done as i32,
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
        if self.s.phase > PHASE_RESULT
            || self.s.throws_done > MAX_THROWS as u32
            || self.s.series_over > 1
            || self.s.gameover_emitted > 1
            || self.s.pointer_tap > 1
            || self.s.land_mode > LAND_PLUG
            || self.s.sliding > 1
            || self.s.bounces > 200
            || self.s.yeti_state > YETI_WATCH
            || self.s.swing_checked > 1
            || self.s.sign_active > SIGN_PLANTED
            || self.s.spur_count > MAX_SPURS as u32
            || self.s.elapsed_ms < 0
            || self.s.result_ms < 0
            || self.s.result_ms > 60_000
            || self.s.best_throw > 50_000
            || self.s.total_dist > 25_000
            || self.s.last_throw_tenths > 50_000
        {
            return false;
        }
        if self.s.throw_dists.iter().any(|&d| d > 50_000) {
            return false;
        }
        if self.s.series_over != 0 && (self.s.throws_done != MAX_THROWS as u32 || self.s.phase != PHASE_RESULT) {
            return false;
        }
        if self.s.gameover_emitted != 0 && self.s.series_over == 0 {
            return false;
        }

        let scalars = [
            self.s.pingu_x,
            self.s.pingu_y,
            self.s.pingu_vx,
            self.s.pingu_vy,
            self.s.pingu_rot,
            self.s.hit_x,
            self.s.launch_deg,
            self.s.yeti_timer,
            self.s.sign_x,
            self.s.sign_y,
            self.s.sign_vy,
            self.s.cam_x,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-20_000.0..=1000.0).contains(&self.s.pingu_x)
            || !(-10_000.0..=600.0).contains(&self.s.pingu_y)
            || self.s.pingu_vx.abs() > 200.0
            || self.s.pingu_vy.abs() > 200.0
            || self.s.pingu_rot.abs() > 10.0
            || !(300.0..=700.0).contains(&self.s.hit_x)
            || self.s.launch_deg.abs() > 90.0
            || !(0.0..=1000.0).contains(&self.s.yeti_timer)
            || !(-20_000.0..=1000.0).contains(&self.s.sign_x)
            || !(-200.0..=500.0).contains(&self.s.sign_y)
            || self.s.sign_vy.abs() > 200.0
            || !(0.0..=20_000.0).contains(&self.s.cam_x)
        {
            return false;
        }
        for sp in &self.s.spurs {
            if sp.active > 1
                || !sp.x.is_finite()
                || !sp.width.is_finite()
                || sp.width < 0.0
                || sp.width > 200.0
                || !(-20_000.0..=1000.0).contains(&sp.x)
            {
                return false;
            }
        }

        self.s.pointer_tap = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        if self.s.phase == PHASE_FLY {
            self.trail.push(self.s.pingu_x, self.s.pingu_y - 5.0, 0.0);
        }
        self.idle_phase = 0.0;
        self.hover_icon = None;
        true
    }
}

wg::game!(PinguThrow);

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

    /// Executes one full timed throw via the public wg ABI and returns events seen.
    fn perform_timed_throw(drop_btn: i32, wait_frames_before_swing: usize, dt: i32) -> Vec<i32> {
        let mut evs = Vec::new();
        // Drop penguin from cliff
        let ev0 = wg_frame(drop_btn, dt);
        if ev0 != 0 {
            evs.push(ev0);
        }
        // Wait until penguin enters Yeti strike zone
        for _ in 0..wait_frames_before_swing {
            let ev = wg_frame(0, dt);
            if ev != 0 {
                evs.push(ev);
            }
        }
        // Swing club
        let ev1 = wg_frame(wg::A as i32, dt);
        if ev1 != 0 {
            evs.push(ev1);
        }
        // Wait for flight, bounces/plug, and result settle until ready for next throw or series over
        for _ in 0..360 {
            let btn = if WG_GAME.get().game.s.phase == PHASE_RESULT
                && WG_GAME.get().game.s.sign_active == SIGN_PLANTED
                && WG_GAME.get().game.s.throws_done < MAX_THROWS as u32
            {
                wg::A as i32
            } else {
                0
            };
            let ev = wg_frame(btn, dt);
            if ev != 0 {
                evs.push(ev);
            }
            if wg_over() == 1 || WG_GAME.get().game.s.phase == PHASE_READY {
                if btn != 0 {
                    let ev_rel = wg_frame(0, dt);
                    if ev_rel != 0 {
                        evs.push(ev_rel);
                    }
                }
                break;
            }
        }
        evs
    }

    #[test]
    fn init_and_mode_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // Idle frames on cliff do not advance throws or score
        for _ in 0..20 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);

        // Low-G mode should soar further than Classic with identical timing
        perform_timed_throw(wg::UP as i32, 31, 33);
        let classic_dist = wg_score();
        assert!(classic_dist > 80, "classic throw distance too short: {classic_dist}");

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        perform_timed_throw(wg::UP as i32, 31, 33);
        let lowg_dist = wg_score();
        assert!(lowg_dist > classic_dist, "low-g {lowg_dist} should outfly classic {classic_dist}");
    }

    #[test]
    fn cliff_drop_swing_and_miss_zero() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Timed sweet-spot hit at 60Hz (16ms) scores positive distance and updates stats
        let evs = perform_timed_throw(wg::A as i32, 66, 16);
        assert!(evs.iter().any(|&e| (e & wg::EV_HIT as i32) != 0));
        let d1 = wg_score();
        assert!(d1 >= 100, "expected >= 100m timed throw, got {d1}");
        assert_eq!(wg_stat(0), d1 as i32);
        assert_eq!(wg_stat(1), d1 as i32);
        assert_eq!(wg_stat(2), 1);

        // Missed swing (never pressing A in Falling) plunges for 0m
        wg_frame(wg::A as i32, 16);
        for _ in 0..220 {
            let btn = if WG_GAME.get().game.s.phase == PHASE_RESULT && WG_GAME.get().game.s.sign_active == SIGN_PLANTED
            {
                wg::A as i32
            } else {
                0
            };
            wg_frame(btn, 16);
            if WG_GAME.get().game.s.phase == PHASE_READY {
                break;
            }
        }
        assert_eq!(wg_stat(2), 2);
        assert_eq!(wg_score(), d1);
        assert_eq!(wg_stat(1), d1 as i32);
    }

    #[test]
    fn five_throw_series_emits_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(650, 400);

        let mut gameover_hits = 0;
        let expected_ev = (wg::EV_GAMEOVER | wg::EV_WIN) as i32;
        for t in 0..MAX_THROWS {
            let evs = perform_timed_throw(wg::A as i32, 30 + (t % 3), 33);
            for ev in evs {
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_ev, expected_ev);
                    gameover_hits += 1;
                }
            }
        }
        // Ensure final settle completes if still in throw 5 sign fall
        for _ in 0..40 {
            let ev = wg_frame(0, 33);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev & expected_ev, expected_ev);
                gameover_hits += 1;
            }
        }

        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER | EV_WIN event");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(2), 5);
        assert!(wg_score() > 400);

        // Subsequent frames must not re-emit EV_GAMEOVER or change score
        let final_score = wg_score();
        for _ in 0..30 {
            assert_eq!(wg_frame(wg::A as i32, 33), 0);
            assert_eq!(wg_over(), 1);
            assert_eq!(wg_score(), final_score);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        // Complete 1 throw, then launch throw 2 mid-air
        perform_timed_throw(wg::A as i32, 31, 33);
        wg_frame(wg::A as i32, 16);
        for _ in 0..66 {
            wg_frame(0, 16);
        }
        wg_frame(wg::A as i32, 16);
        for _ in 0..20 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_throws = wg_stat(2);
        let saved_best = wg_stat(1);
        assert!(saved_score > 0 && saved_throws == 1);

        // Advance until throw 2 lands
        for _ in 0..400 {
            wg_frame(0, 16);
            if wg_stat(2) > saved_throws {
                break;
            }
        }
        assert!(wg_stat(2) > saved_throws);

        // Restore valid snapshot
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_best);
        assert_eq!(wg_stat(2), saved_throws);
        assert_eq!(wg_over(), 0);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..66 {
            wg_frame(0, 16);
        }
        wg_frame(wg::A as i32, 16);
        for _ in 0..12 {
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
    fn pointer_click_restart_and_best() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(450) >= 450);

        // Click playfield to drop penguin, wait, click to swing
        wg_mouse(300, 300, 1);
        let ev_drop = wg_frame(0, 16);
        wg_mouse(300, 300, 0);
        assert_ne!(ev_drop & wg::EV_BLIP as i32, 0);

        for _ in 0..66 {
            wg_frame(0, 16);
        }
        wg_mouse(300, 300, 1);
        wg_frame(0, 16);
        wg_mouse(300, 300, 0);
        for _ in 0..350 {
            wg_frame(0, 16);
            if wg_stat(2) >= 1 {
                break;
            }
        }
        assert_eq!(wg_stat(2), 1);
        assert!(wg_score() > 50);

        // Click top-right Restart icon button (plan ~623, 22 -> screen on 800x600: k=800/650=1.2308, oy=53.85)
        // x_px = 623 * 1.2308 = 767, y_px = 53.85 + 22 * 1.2308 = 81
        wg_mouse(767, 81, 1);
        let ev_rst = wg_frame(0, 16);
        wg_mouse(767, 81, 0);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);
    }
}
