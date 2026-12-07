//! Kitten Cannon — native `wasmgame-wg` port decoded from `cannon-launch.swf`
//! (`flash/decoded/cannon-launch/meta.json`, stage `650x400` @ 45 fps).
//!
//! Decoded ActionScript references and authentic gameplay constants:
//! - `scripts/scripts/frame_369/DoAction.as`: `kittenLaunch(coords, rot, power)`,
//!   `endStick(dist)` converting pixel travel to feet (`Math.round(dist / 30)`).
//! - `scripts/scripts/DefineSprite_398/frame_1/PlaceObject2_379_3`: cannon aim
//!   starting at `-28` deg (`prevAng = -28`), clamped `-60`..`-10` deg, `rsp = 0.5`
//!   deg per 45 fps frame; `PlaceObject2_397_29` counter-rotating carriage wheel.
//! - `scripts/scripts/DefineSprite_395/frame_1/PlaceObject2_391_3`: oscillating
//!   power meter `power = 10 + meter._xscale / 2` (`10.0`..`60.0` px/frame).
//! - `scripts/scripts/DefineSprite_175_kitty/frame_1/DoAction.as`: projectile
//!   `g = 1.0` per 45 fps frame, `bounce = 0.72` ground restitution, ground line
//!   at `y = 355`, stops when `ysp < 2` on ground contact, spin `_rotation += xsp / 4`.
//! - `scripts/scripts/DefineSprite_404/frame_1/DoAction.as`: streaming prop pool
//!   (`trampoline`, `explosives`, `spikes`, `venus`, `balloon`) along `y = 370`
//!   with spacing `450 +/- 200` px and grass/splat impact marks (`DefineSprite_255_blood`).
//! - `scripts/scripts/DefineSprite_198_explosives`: TNT blast
//!   `ysp = -28 - abs(ysp)`, `xsp = 2 + speed * 1.2`.
//! - `scripts/scripts/DefineSprite_192_balloon`: aerial floating balloons at
//!   random heights (`-0..-250`) bobbing (`sp = +/-0.6`, `rsp = +/-0.16`),
//!   launching `ysp = -28 - abs(ysp)`, `xsp = 5 + speed * 1.2`.
//! - `scripts/scripts/DefineSprite_251_trampoline`: elastic bounce `ysp *= -1.4`.
//! - `scripts/scripts/DefineSprite_242_spikes` & `DefineSprite_228_venus`:
//!   spike pit & venus flytrap immediate trap/stop (`setZeroes()`).
//! - `scripts/scripts/DefineSprite_402/frame_1/DoAction.as`: altitude gauge
//!   `height_text = Math.round(height / 30) + " ft"`.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::circle_vs_rect;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4B43_0001;
const FLASH_FPS: f32 = 45.0;

const STAGE_W: f32 = 650.0;
const STAGE_H: f32 = 400.0;
const GROUND_LINE: f32 = 355.0;
const KITTY_R: f32 = 13.0;
const KITTY_GROUND_Y: f32 = GROUND_LINE - KITTY_R * 0.72;
const PX_PER_FT: f32 = 30.0;

const CANNON_PIVOT_X: f32 = 78.0;
const CANNON_PIVOT_Y: f32 = 330.0;
const BARREL_LEN: f32 = 38.0;

const MIN_ANGLE_DEG: f32 = 10.0;
const MAX_ANGLE_DEG: f32 = 60.0;
const DEFAULT_ANGLE_DEG: f32 = 28.0;
const AIM_DEG_PER_SEC: f32 = 28.0; // Flash rsp=0.5 @ 45fps = 22.5 deg/s, crisp 28 deg/s
const METER_SPEED_PER_SEC: f32 = 175.0; // 0..100..0 cycle

const GRAVITY: f32 = 1.0;
const BOUNCE_STANDARD: f32 = 0.72;
const BOUNCE_HEAVY: f32 = 0.76;
const DRAG_X_STANDARD: f32 = 0.9978;
const DRAG_Y_STANDARD: f32 = 0.9992;
const DRAG_X_HEAVY: f32 = 0.9993;
const DRAG_Y_HEAVY: f32 = 0.9997;
const HEAVY_POWER_MUL: f32 = 1.24;

const MAX_VX: f32 = 128.0;
const MAX_VY: f32 = 96.0;

const PHASE_AIM: u32 = 0;
const PHASE_FLIGHT: u32 = 1;
const PHASE_ENDED: u32 = 2;

const PROP_TNT: u32 = 1;
const PROP_TRAMPOLINE: u32 = 2;
const PROP_BALLOON: u32 = 3;
const PROP_SPIKES: u32 = 4;
const PROP_VENUS: u32 = 5;

const END_NONE: u32 = 0;
const END_GRASS: u32 = 1;
const END_SPIKES: u32 = 2;
const END_VENUS: u32 = 3;

const MAX_PROPS: usize = 24;
const MAX_MARKS: usize = 32;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 22.0;

// Classic Kitten Cannon palette anchored to `flash/decoded/cannon-launch/meta.json`
const C_SKY_TOP: u32 = hex(0x3a8be8);
const C_SKY_MID: u32 = hex(0x8bd3ff);
const C_SKY_BOT: u32 = hex(0xdaf4ff);
const C_STRATO: u32 = hex(0x0b163d);
const C_SUN: u32 = hex(0xfff6b8);
const C_SUN_GLOW: u32 = hex(0xffd697);
const C_CLOUD: u32 = hex(0xf7f7f7);
const C_HILL_FAR: u32 = hex(0x7fb85c);
const C_HILL_NEAR: u32 = hex(0x5c9c33);
const C_GRASS_TOP: u32 = hex(0x78c414);
const C_GRASS_MID: u32 = hex(0x669900);
const C_GRASS_DARK: u32 = hex(0x3d6b00);
const C_SOIL_TOP: u32 = hex(0x785334);
const C_SOIL_BOT: u32 = hex(0x4a311d);
const C_CANNON_DARK: u32 = hex(0x2d2d2d);
const C_CANNON_MID: u32 = hex(0x555860);
const C_CANNON_LITE: u32 = hex(0x999999);
const C_WOOD: u32 = hex(0x8c5228);
const C_WOOD_DARK: u32 = hex(0x543016);
const C_BRASS: u32 = hex(0xffb830);
const C_KITTY_CREAM: u32 = hex(0xfff1d6);
const C_KITTY_STRIPE: u32 = hex(0xff9933);
const C_KITTY_PINK: u32 = hex(0xff88a8);
const C_KITTY_SCARF: u32 = hex(0xcc0000);
const C_TNT_RED: u32 = hex(0xcc0000);
const C_TNT_WOOD: u32 = hex(0xb36b32);
const C_ORANGE: u32 = hex(0xff9900);
const C_YELLOW: u32 = hex(0xffe033);
const C_TRAMP_BLUE: u32 = hex(0x1f75d8);
const C_TRAMP_STEEL: u32 = hex(0xcccccc);
const C_VENUS_GREEN: u32 = hex(0x009900);
const C_VENUS_LIME: u32 = hex(0x66cc33);
const C_VENUS_MAW: u32 = hex(0xcc1122);
const C_SPIKE_STEEL: u32 = hex(0xd4dce4);
const C_SPIKE_SHADE: u32 = hex(0x667280);
const C_BLOOD: u32 = hex(0xaa1111);
const C_HUD_BG: u32 = hex(0x131d33);
const C_HUD_LINE: u32 = hex(0x5ea8ff);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x000000);
const C_GREEN_OK: u32 = hex(0x38e05c);

const BALLOON_COLORS: [u32; 4] = [
    hex(0xff2a2a), // crimson
    hex(0x2890ff), // sky blue
    hex(0xffcc1a), // sunny yellow
    hex(0x26d052), // emerald
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Prop {
    pub x: f32,
    pub y: f32,
    pub anim: f32,
    pub bob_phase: f32,
    pub kind: u32,
    pub variant: u32,
    pub triggered: u32,
    pub active: u32,
}
unsafe impl Plain for Prop {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GroundMark {
    pub x: f32,
    pub r: f32,
    pub variant: u32,
    pub active: u32,
}
unsafe impl Plain for GroundMark {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub phase: u32,
    pub won: u32,
    pub end_reason: u32,
    pub distance_ft: u32,
    pub peak_alt_ft: u32,
    pub bounces: u32,
    pub boosts_hit: u32,
    pub angle_deg: f32,
    pub meter_pos: f32,
    pub power_pct: f32,
    pub cannon_recoil: f32,
    pub px: f32,
    pub py: f32,
    pub launch_x: f32,
    pub vx: f32,
    pub vy: f32,
    pub kitty_rot: f32,
    pub xdist: f32,
    pub peak_alt_px: f32,
    pub boost_glow: f32,
    pub cam_cx: f32,
    pub cam_cy: f32,
    pub cam_zoom: f32,
    pub next_prop_x: f32,
    pub next_balloon_x: f32,
    pub props: [Prop; MAX_PROPS],
    pub marks: [GroundMark; MAX_MARKS],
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
            phase: PHASE_AIM,
            won: 0,
            end_reason: END_NONE,
            distance_ft: 0,
            peak_alt_ft: 0,
            bounces: 0,
            boosts_hit: 0,
            angle_deg: DEFAULT_ANGLE_DEG,
            meter_pos: 60.0,
            power_pct: 60.0,
            cannon_recoil: 0.0,
            px: CANNON_PIVOT_X,
            py: CANNON_PIVOT_Y,
            launch_x: CANNON_PIVOT_X,
            vx: 0.0,
            vy: 0.0,
            kitty_rot: 0.0,
            xdist: 0.0,
            peak_alt_px: 0.0,
            boost_glow: 0.0,
            cam_cx: STAGE_W * 0.5,
            cam_cy: STAGE_H * 0.5,
            cam_zoom: 1.0,
            next_prop_x: 460.0,
            next_balloon_x: 560.0,
            props: [Prop::default(); MAX_PROPS],
            marks: [GroundMark::default(); MAX_MARKS],
        }
    }
}

pub struct CannonLaunch {
    s: Save,
    trail: Trail<36>,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    hover_icon: Option<Icon>,
    last_ptr: Option<(f32, f32)>,
}

impl Default for CannonLaunch {
    fn default() -> Self {
        Self::new()
    }
}

impl CannonLaunch {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn is_heavy(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn bounce_restitution(&self) -> f32 {
        if self.is_heavy() {
            BOUNCE_HEAVY
        } else {
            BOUNCE_STANDARD
        }
    }

    fn air_drag(&self) -> (f32, f32) {
        if self.is_heavy() {
            (DRAG_X_HEAVY, DRAG_Y_HEAVY)
        } else {
            (DRAG_X_STANDARD, DRAG_Y_STANDARD)
        }
    }

    fn muzzle_pos(&self) -> (f32, f32) {
        let rad = -self.s.angle_deg.to_radians();
        let recoil = self.s.cannon_recoil * 9.0;
        let len = (BARREL_LEN - recoil).max(16.0);
        (CANNON_PIVOT_X + rad.cos() * len, CANNON_PIVOT_Y + rad.sin() * len)
    }

    fn muzzle_power(&self) -> f32 {
        let base = 10.0 + self.s.power_pct * 0.5;
        if self.is_heavy() {
            base * HEAVY_POWER_MUL
        } else {
            base
        }
    }

    fn fire_cannon(&mut self) -> u32 {
        if self.s.phase != PHASE_AIM {
            return 0;
        }
        let (mx, my) = self.muzzle_pos();
        let rad = -self.s.angle_deg.to_radians();
        let power = self.muzzle_power();
        self.s.phase = PHASE_FLIGHT;
        self.s.px = mx;
        self.s.py = my;
        self.s.launch_x = mx;
        self.s.vx = power * rad.cos();
        self.s.vy = power * rad.sin();
        self.s.kitty_rot = rad;
        self.s.cannon_recoil = 1.0;
        self.s.xdist = 0.0;
        self.s.distance_ft = 0;
        let init_alt = (KITTY_GROUND_Y - my).max(0.0);
        self.s.peak_alt_px = init_alt;
        self.s.peak_alt_ft = (init_alt / PX_PER_FT).round() as u32;
        self.s.boost_glow = 0.6;

        self.trail.reset();
        self.trail.push(mx, my, 0.0);

        // Blast smoke, sparks, and shockwave ring at muzzle
        let dir_x = rad.cos();
        let dir_y = rad.sin();
        for _ in 0..18 {
            let spread = (self.s.rng.float() - 0.5) * 0.75;
            let spd = 65.0 + self.s.rng.float() * 145.0;
            let a = rad + spread;
            let c = if self.s.rng.float() < 0.55 { C_ORANGE } else { C_YELLOW };
            self.fx.emit(mx, my, a.cos() * spd, a.sin() * spd, 120.0, 2.2, 4.5, 0.4, c, 0.95, 360, false);
        }
        for _ in 0..14 {
            let spread = (self.s.rng.float() - 0.5) * 1.1;
            let spd = 30.0 + self.s.rng.float() * 75.0;
            let a = rad + spread;
            self.fx.emit(
                mx - dir_x * 4.0,
                my - dir_y * 4.0,
                a.cos() * spd,
                a.sin() * spd,
                -22.0,
                1.8,
                5.5,
                13.0,
                C_CLOUD,
                0.72,
                620,
                false,
            );
        }
        self.fx.emit(mx, my, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_WHITE, 0.85, 240, true);
        self.shake.trigger(if self.is_heavy() { 7.5 } else { 5.5 }, 260);
        self.popups.push("FIRE!", mx + 12.0, my - 18.0, 13.0, C_YELLOW, 550);

        self.spawn_ahead();
        wg::EV_HIT
    }

    fn spawn_ahead(&mut self) {
        let horizon = self.s.px + 1850.0;
        while self.s.next_prop_x <= horizon {
            let x = self.s.next_prop_x;
            // Authentic weights from DefineSprite_404: trampoline(2), explosives(2), spikes(2), venus(1), balloon(1)
            let kind = match self.s.rng.below(8) {
                0 | 1 => PROP_TRAMPOLINE,
                2 | 3 => PROP_TNT,
                4 | 5 => PROP_SPIKES,
                6 => PROP_VENUS,
                _ => PROP_BALLOON,
            };
            let y = if kind == PROP_BALLOON { GROUND_LINE - 65.0 - self.s.rng.float() * 225.0 } else { GROUND_LINE };
            let variant = self.s.rng.below(4);
            let bob_phase = self.s.rng.float() * TAU;
            if let Some(slot) = self.s.props.iter().position(|p| p.active == 0) {
                self.s.props[slot] = Prop { x, y, anim: 0.0, bob_phase, kind, variant, triggered: 0, active: 1 };
            }
            // Flash spacing = 450 + random(400) - 200 -> 250..650
            self.s.next_prop_x += 250.0 + self.s.rng.float() * 360.0;
        }

        // Occasional extra aerial balloons at higher sky lanes
        while self.s.next_balloon_x <= horizon {
            let x = self.s.next_balloon_x;
            let y = GROUND_LINE - 120.0 - self.s.rng.float() * 320.0;
            let variant = self.s.rng.below(4);
            let bob_phase = self.s.rng.float() * TAU;
            if let Some(slot) = self.s.props.iter().position(|p| p.active == 0) {
                self.s.props[slot] =
                    Prop { x, y, anim: 0.0, bob_phase, kind: PROP_BALLOON, variant, triggered: 0, active: 1 };
            }
            self.s.next_balloon_x += 380.0 + self.s.rng.float() * 420.0;
        }
    }

    fn recycle_behind(&mut self) {
        let cutoff = self.s.cam_cx - 1100.0;
        for p in &mut self.s.props {
            if p.active != 0 && p.x < cutoff {
                p.active = 0;
            }
        }
        for m in &mut self.s.marks {
            if m.active != 0 && m.x < cutoff {
                m.active = 0;
            }
        }
    }

    fn add_ground_mark(&mut self, x: f32, r: f32) {
        let slot = self.s.marks.iter().position(|m| m.active == 0).unwrap_or_else(|| {
            // Evict leftmost mark
            self.s.marks.iter().enumerate().min_by(|a, b| a.1.x.total_cmp(&b.1.x)).map(|(i, _)| i).unwrap_or(0)
        });
        self.s.marks[slot] = GroundMark { x, r, variant: self.s.rng.below(3), active: 1 };
    }

    fn finish_run(&mut self, reason: u32) -> u32 {
        self.s.phase = PHASE_ENDED;
        self.s.end_reason = reason;
        self.s.vx = 0.0;
        self.s.vy = 0.0;
        self.s.won = u32::from(self.s.distance_ft > 0);
        self.s.best = self.s.best.max(self.s.distance_ft);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            let outcome = if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            return wg::EV_GAMEOVER | outcome;
        }
        0
    }

    fn step_substep(&mut self, sub_f: f32) -> (u32, bool) {
        let mut ev = 0u32;
        let (drag_x, drag_y) = self.air_drag();
        let dx_drag = drag_x.powf(sub_f);
        let dy_drag = drag_y.powf(sub_f);

        self.s.vx = (self.s.vx * dx_drag).clamp(0.0, MAX_VX);
        self.s.vy = (self.s.vy * dy_drag + GRAVITY * sub_f).clamp(-MAX_VY, MAX_VY);
        self.s.px += self.s.vx * sub_f;
        self.s.py += self.s.vy * sub_f;
        self.s.kitty_rot = (self.s.kitty_rot + (self.s.vx * 0.042 + 0.03) * sub_f) % TAU;

        self.s.xdist = (self.s.px - self.s.launch_x).max(0.0);
        self.s.distance_ft = (self.s.xdist / PX_PER_FT).round() as u32;
        if self.s.distance_ft > self.s.best {
            self.s.best = self.s.distance_ft;
        }
        let alt_px = (KITTY_GROUND_Y - self.s.py).max(0.0);
        if alt_px > self.s.peak_alt_px {
            self.s.peak_alt_px = alt_px;
            self.s.peak_alt_ft = (alt_px / PX_PER_FT).round() as u32;
        }

        let kc = Vec2::new(self.s.px, self.s.py);
        // Check prop interactions before ground bounce so landing on TNT/trampoline/spikes triggers cleanly
        for i in 0..MAX_PROPS {
            let p = self.s.props[i];
            if p.active == 0 || p.triggered != 0 {
                continue;
            }
            match p.kind {
                PROP_TNT => {
                    let rect = Rect::new(p.x - 21.0, GROUND_LINE - 36.0, 42.0, 38.0);
                    if self.s.vy > -4.0 && circle_vs_rect(kc, KITTY_R, rect).is_some() {
                        self.s.props[i].triggered = 1;
                        self.s.props[i].anim = 1.0;
                        self.s.vy = (-28.0 - self.s.vy.abs() * 0.55).max(-64.0);
                        self.s.vx = (2.0 + self.s.vx * 1.2).clamp(16.0, MAX_VX);
                        self.s.boosts_hit = self.s.boosts_hit.saturating_add(1);
                        self.s.boost_glow = 1.0;
                        self.fx.burst(&mut self.s.rng, p.x, GROUND_LINE - 18.0, 26, 210.0, 6.5, 580, C_ORANGE, 120.0);
                        self.fx.burst(&mut self.s.rng, p.x, GROUND_LINE - 20.0, 18, 165.0, 4.5, 450, C_YELLOW, 70.0);
                        self.fx.burst(
                            &mut self.s.rng,
                            p.x,
                            GROUND_LINE - 22.0,
                            14,
                            100.0,
                            7.5,
                            760,
                            C_CANNON_MID,
                            -30.0,
                        );
                        self.fx.emit(p.x, GROUND_LINE - 18.0, 0.0, 0.0, 0.0, 0.0, 6.0, 54.0, C_WHITE, 0.9, 340, true);
                        self.shake.trigger(8.5, 360);
                        self.popups.push("+BOOST", p.x, GROUND_LINE - 44.0, 14.0, C_YELLOW, 820);
                        ev |= wg::EV_HIT;
                    }
                }
                PROP_TRAMPOLINE => {
                    let rect = Rect::new(p.x - 27.0, GROUND_LINE - 22.0, 54.0, 24.0);
                    if self.s.vy > 0.0 && circle_vs_rect(kc, KITTY_R, rect).is_some() {
                        self.s.props[i].triggered = 1;
                        self.s.props[i].anim = 1.0;
                        self.s.vy = (-self.s.vy * 1.4).clamp(-60.0, -15.0);
                        self.s.vx = (self.s.vx * 0.98).max(5.0);
                        self.s.boosts_hit = self.s.boosts_hit.saturating_add(1);
                        self.s.boost_glow = 0.75;
                        self.fx.burst(&mut self.s.rng, p.x, GROUND_LINE - 12.0, 12, 110.0, 3.6, 360, C_SKY_MID, 140.0);
                        self.fx.emit(p.x, GROUND_LINE - 12.0, 0.0, 0.0, 0.0, 0.0, 4.0, 28.0, C_WHITE, 0.8, 220, true);
                        self.shake.trigger(3.2, 160);
                        self.popups.push("BOING!", p.x, GROUND_LINE - 36.0, 13.0, C_SKY_MID, 700);
                        ev |= wg::EV_BLIP;
                    }
                }
                PROP_BALLOON => {
                    let by = p.y + p.bob_phase.sin() * 7.0;
                    let dist2 = (self.s.px - p.x).powi(2) + (self.s.py - by).powi(2);
                    let rsum = KITTY_R + 22.0;
                    if dist2 <= rsum * rsum {
                        self.s.props[i].triggered = 1;
                        self.s.props[i].anim = 1.0;
                        self.s.vy = (-28.0 - self.s.vy.abs() * 0.5).max(-58.0);
                        self.s.vx = (5.0 + self.s.vx * 1.2).clamp(18.0, MAX_VX);
                        self.s.boosts_hit = self.s.boosts_hit.saturating_add(1);
                        self.s.boost_glow = 1.0;
                        let col = BALLOON_COLORS[(p.variant as usize) % BALLOON_COLORS.len()];
                        self.fx.burst(&mut self.s.rng, p.x, by, 20, 155.0, 4.5, 480, col, 90.0);
                        self.fx.burst(&mut self.s.rng, p.x, by, 10, 120.0, 3.5, 380, C_WHITE, 60.0);
                        self.fx.emit(p.x, by, 0.0, 0.0, 0.0, 0.0, 6.0, 38.0, col, 0.9, 260, true);
                        self.shake.trigger(5.5, 220);
                        self.popups.push("+BOOST", p.x, by - 22.0, 14.0, C_YELLOW, 760);
                        ev |= wg::EV_HIT;
                    }
                }
                PROP_SPIKES => {
                    let rect = Rect::new(p.x - 23.0, GROUND_LINE - 22.0, 46.0, 24.0);
                    if self.s.vy > 0.0 && circle_vs_rect(kc, KITTY_R, rect).is_some() {
                        self.s.props[i].triggered = 1;
                        self.s.props[i].anim = 1.0;
                        self.s.py = GROUND_LINE - 12.0;
                        self.add_ground_mark(p.x, 12.0);
                        self.fx.burst(&mut self.s.rng, self.s.px, self.s.py, 22, 145.0, 4.2, 520, C_BLOOD, 260.0);
                        self.fx.burst(&mut self.s.rng, self.s.px, self.s.py, 10, 110.0, 3.0, 360, C_SPIKE_STEEL, 220.0);
                        self.shake.trigger(7.0, 320);
                        self.popups.push("SPIKED!", p.x, GROUND_LINE - 38.0, 14.0, C_TNT_RED, 950);
                        let fin = self.finish_run(END_SPIKES);
                        return (ev | fin, true);
                    }
                }
                PROP_VENUS => {
                    let rect = Rect::new(p.x - 22.0, GROUND_LINE - 40.0, 44.0, 42.0);
                    if circle_vs_rect(kc, KITTY_R, rect).is_some() {
                        self.s.props[i].triggered = 1;
                        self.s.props[i].anim = 1.0;
                        self.s.px = p.x;
                        self.s.py = GROUND_LINE - 22.0;
                        self.fx.burst(
                            &mut self.s.rng,
                            p.x,
                            GROUND_LINE - 26.0,
                            18,
                            130.0,
                            4.4,
                            480,
                            C_VENUS_LIME,
                            200.0,
                        );
                        self.fx.burst(&mut self.s.rng, p.x, GROUND_LINE - 26.0, 12, 105.0, 3.8, 420, C_BLOOD, 240.0);
                        self.shake.trigger(7.5, 340);
                        self.popups.push("CHOMP!", p.x, GROUND_LINE - 52.0, 14.0, C_ORANGE, 950);
                        let fin = self.finish_run(END_VENUS);
                        return (ev | fin, true);
                    }
                }
                _ => {}
            }
        }

        // Ground bounce / landing (DefineSprite_175_kitty: stops when ysp < 2 on ground)
        if self.s.py >= KITTY_GROUND_Y {
            self.s.py = KITTY_GROUND_Y;
            if self.s.vy > 0.0 {
                if self.s.vy < 2.0 || self.s.vx < 0.45 {
                    self.add_ground_mark(self.s.px, 7.5);
                    self.fx.burst(&mut self.s.rng, self.s.px, GROUND_LINE, 8, 55.0, 3.5, 380, C_GRASS_TOP, 140.0);
                    let label = format!("{} FT", self.s.distance_ft);
                    self.popups.push(&label, self.s.px, self.s.py - 26.0, 14.0, C_WHITE, 1000);
                    let fin = self.finish_run(END_GRASS);
                    return (ev | fin, true);
                }
                let bounce = self.bounce_restitution();
                let impact = self.s.vy;
                self.s.vx *= bounce;
                self.s.vy = -self.s.vy * bounce;
                self.s.bounces = self.s.bounces.saturating_add(1);
                self.add_ground_mark(self.s.px, (impact * 0.35).clamp(4.0, 11.0));
                self.fx.burst(
                    &mut self.s.rng,
                    self.s.px,
                    GROUND_LINE - 2.0,
                    10,
                    (impact * 5.0).clamp(50.0, 140.0),
                    3.4,
                    340,
                    C_GRASS_TOP,
                    220.0,
                );
                self.fx.burst(&mut self.s.rng, self.s.px, GROUND_LINE - 2.0, 5, 70.0, 2.8, 300, C_SOIL_TOP, 260.0);
                if impact > 8.0 {
                    self.shake.trigger((impact * 0.14).clamp(1.5, 4.5), 140);
                }
                ev |= wg::EV_BLIP;
            }
        }

        (ev, false)
    }

    fn update_camera(&mut self, dt_ms: i32) {
        let alt = (GROUND_LINE - self.s.py).max(0.0);
        let ideal_zoom = if alt <= 220.0 { 1.0 } else { (STAGE_H / (alt + 115.0)).clamp(0.42, 1.0) };
        self.s.cam_zoom = tween::damp(self.s.cam_zoom, ideal_zoom, 9.0, dt_ms).clamp(0.42, 1.0);

        let view_half_h = (STAGE_H * 0.5) / self.s.cam_zoom;
        let view_half_w = (STAGE_W * 0.5) / self.s.cam_zoom;
        let ground_bottom_cy = (GROUND_LINE + 45.0) - view_half_h;

        let target_cy = if self.s.cam_zoom >= 0.995 {
            STAGE_H * 0.5
        } else if (self.s.py - 70.0) < (ground_bottom_cy - view_half_h) {
            (self.s.py + view_half_h * 0.38).min(ground_bottom_cy)
        } else {
            ground_bottom_cy
        };

        let target_cx = (self.s.px + view_half_w * 0.38).max(STAGE_W * 0.5);

        self.s.cam_cx = tween::damp(self.s.cam_cx, target_cx, 16.0, dt_ms);
        self.s.cam_cy = tween::damp(self.s.cam_cy, target_cy, 12.0, dt_ms);

        // Keep projectile safely inside visible window even during sudden TNT spikes
        let min_cx = self.s.px - view_half_w * 0.48;
        let max_cx = self.s.px + view_half_w * 0.72;
        self.s.cam_cx = self.s.cam_cx.clamp(min_cx.max(STAGE_W * 0.5), max_cx.max(STAGE_W * 0.5));
        let min_cy = self.s.py - view_half_h * 0.65;
        let max_cy = self.s.py + view_half_h * 0.65;
        self.s.cam_cy = self.s.cam_cy.clamp(min_cy, max_cy.max(STAGE_H * 0.5));
    }

    fn draw_sky_bg(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let w = bx1 - bx0;
        let top_h = (STAGE_H * 0.68 - by0).max(1.0);
        s.rect_grad(bx0, by0, w, top_h, 0.0, C_SKY_TOP, C_SKY_MID, 1.0);
        let bot_y = STAGE_H * 0.68;
        let bot_h = (by1 - bot_y).max(1.0);
        s.rect_grad(bx0, bot_y, w, bot_h, 0.0, C_SKY_MID, C_SKY_BOT, 1.0);
    }

    fn draw_world(&self, s: &mut Screen) {
        let (wx0, wy0, wx1, wy1) = s.visible();

        // High-altitude atmospheric tint
        let alt_factor = ((GROUND_LINE - self.s.cam_cy - 180.0) / 700.0).clamp(0.0, 0.78);
        if alt_factor > 0.01 {
            s.rect_grad(wx0, wy0, wx1 - wx0, (wy1 - wy0).max(1.0), 0.0, C_STRATO, C_SKY_TOP, alt_factor);
        }

        // Sun with warm radial glow
        let sun_x = self.s.cam_cx * 0.88 + 210.0;
        let sun_y = 68.0;
        if sun_x + 60.0 >= wx0 && sun_x - 60.0 <= wx1 && sun_y + 60.0 >= wy0 && sun_y - 60.0 <= wy1 {
            s.disc_grad(sun_x, sun_y, 46.0, C_SUN_GLOW, C_SKY_MID, 0.48, 0.0);
            s.disc(sun_x, sun_y, 24.0, C_SUN, 0.94);
        }

        // Parallax clouds
        let cloud_span = 220.0;
        let parallax_x = self.s.cam_cx * 0.55;
        let first_c = ((wx0 - parallax_x) / cloud_span).floor() as i32 - 1;
        let last_c = ((wx1 - parallax_x) / cloud_span).ceil() as i32 + 1;
        for idx in first_c..=last_c {
            let h = hash(idx as u32 ^ 0x51A7, &[]);
            let cx = idx as f32 * cloud_span + parallax_x + ((h & 0xff) as f32 * 0.45);
            let cy = 60.0 + (((h >> 8) & 0xff) as f32 * 0.58) - (((h >> 16) & 0x7f) as f32 * 1.4);
            let sc = 0.75 + (((h >> 24) & 0x3f) as f32 / 64.0) * 0.65;
            if cy + 40.0 * sc < wy0 || cy - 40.0 * sc > wy1 || cy > GROUND_LINE - 80.0 {
                continue;
            }
            s.ellipse(cx, cy, 34.0 * sc, 15.0 * sc, C_CLOUD, 0.85);
            s.ellipse(cx - 18.0 * sc, cy + 4.0 * sc, 20.0 * sc, 12.0 * sc, C_CLOUD, 0.82);
            s.ellipse(cx + 18.0 * sc, cy + 5.0 * sc, 22.0 * sc, 12.0 * sc, C_CLOUD, 0.82);
        }

        // Parallax rolling hills
        if GROUND_LINE + 40.0 >= wy0 && GROUND_LINE - 120.0 <= wy1 {
            let far_span = 240.0;
            let far_shift = self.s.cam_cx * 0.70;
            let f0 = ((wx0 - far_shift) / far_span).floor() as i32 - 1;
            let f1 = ((wx1 - far_shift) / far_span).ceil() as i32 + 1;
            for idx in f0..=f1 {
                let h = hash(idx as u32 ^ 0x9103, &[]);
                let hx = idx as f32 * far_span + far_shift;
                let rx = 140.0 + (h & 0x3f) as f32;
                let ry = 46.0 + ((h >> 8) & 0x1f) as f32;
                s.ellipse(hx, GROUND_LINE + 8.0, rx, ry, C_HILL_FAR, 0.75);
            }

            let near_span = 190.0;
            let near_shift = self.s.cam_cx * 0.45;
            let n0 = ((wx0 - near_shift) / near_span).floor() as i32 - 1;
            let n1 = ((wx1 - near_shift) / near_span).ceil() as i32 + 1;
            for idx in n0..=n1 {
                let h = hash(idx as u32 ^ 0x44C1, &[]);
                let hx = idx as f32 * near_span + near_shift;
                let rx = 105.0 + (h & 0x2f) as f32;
                let ry = 28.0 + ((h >> 8) & 0x17) as f32;
                s.ellipse(hx, GROUND_LINE + 6.0, rx, ry, C_HILL_NEAR, 0.88);
            }
        }

        // Continuous grassy plains & soil
        if wy1 > GROUND_LINE - 6.0 {
            let gw = (wx1 - wx0).max(1.0);
            let soil_y = GROUND_LINE + 15.0;
            if wy1 > soil_y {
                s.rect_grad(wx0, soil_y, gw, (wy1 - soil_y).max(1.0), 0.0, C_SOIL_TOP, C_SOIL_BOT, 1.0);
            }
            s.rect_grad(wx0, GROUND_LINE, gw, 16.0, 0.0, C_GRASS_MID, C_GRASS_DARK, 1.0);
            s.rect(wx0, GROUND_LINE - 2.0, gw, 5.0, 0.0, C_GRASS_TOP, 1.0);

            // Grass tufts & yardage posts every 50 ft (1500 px)
            let tuft_step = 48.0;
            let t0 = (wx0 / tuft_step).floor() as i32;
            let t1 = (wx1 / tuft_step).ceil() as i32;
            for ti in t0..=t1 {
                let tx = ti as f32 * tuft_step;
                let h = hash(ti as u32 ^ 0x2277, &[]);
                let blade_h = 4.0 + (h & 3) as f32 * 1.4;
                s.tri((tx - 3.0, GROUND_LINE), (tx, GROUND_LINE - blade_h), (tx + 3.0, GROUND_LINE), C_GRASS_TOP, 0.9);
            }

            let mark_step_ft = 50;
            let step_px = mark_step_ft as f32 * PX_PER_FT;
            let m0 = ((wx0 - self.s.launch_x) / step_px).floor() as i32;
            let m1 = ((wx1 - self.s.launch_x) / step_px).ceil() as i32;
            for mi in m0.max(1)..=m1 {
                let mx = self.s.launch_x + mi as f32 * step_px;
                let ft = mi * mark_step_ft;
                s.rect(mx - 1.5, GROUND_LINE - 22.0, 3.0, 22.0, 0.5, C_WOOD_DARK, 0.95);
                s.rect(mx - 20.0, GROUND_LINE - 34.0, 40.0, 14.0, 3.0, C_WOOD, 0.96);
                s.rect_outline(mx - 20.0, GROUND_LINE - 34.0, 40.0, 14.0, 3.0, 0.8, C_SUN_GLOW, 0.7);
                let lbl = format!("{ft}ft");
                s.text_c(&lbl, mx, GROUND_LINE - 27.0, 7.5, C_WHITE, 1.0);
            }
        }

        // Ground bounce scuff/splat marks (DefineSprite_255_blood)
        for m in &self.s.marks {
            if m.active == 0 || m.x + 20.0 < wx0 || m.x - 20.0 > wx1 {
                continue;
            }
            let col = if m.variant == 0 { C_BLOOD } else { C_SOIL_BOT };
            s.ellipse(m.x, GROUND_LINE + 3.5, m.r * 1.35, m.r * 0.48, col, 0.72);
            s.ellipse(m.x + m.r * 0.9, GROUND_LINE + 5.0, m.r * 0.55, m.r * 0.28, col, 0.65);
        }

        // Cannon & carriage
        if wx0 <= 180.0 && wx1 >= 10.0 {
            self.draw_cannon(s);
        }

        // Field props & hazards
        for p in &self.s.props {
            if p.active == 0 || p.x + 70.0 < wx0 || p.x - 70.0 > wx1 {
                continue;
            }
            self.draw_prop(s, p);
        }

        // Trajectory trail
        if self.s.phase != PHASE_AIM {
            let trail_col = if self.s.boost_glow > 0.15 {
                mix(C_ORANGE, C_WHITE, self.s.boost_glow.clamp(0.0, 1.0))
            } else {
                C_WHITE
            };
            self.trail.draw(s, 4.8, trail_col, 0.68);
        }

        // Kitten projectile (hidden inside venus jaws if chomped)
        if self.s.phase != PHASE_ENDED || self.s.end_reason != END_VENUS {
            self.draw_kitty(s);
        }

        self.fx.draw(s);
        self.popups.draw(s);
    }

    fn draw_cannon(&self, s: &mut Screen) {
        let ang_rad = -self.s.angle_deg.to_radians();
        let recoil = self.s.cannon_recoil * 9.0;

        // Launch pad mound under cannon
        s.ellipse(CANNON_PIVOT_X, GROUND_LINE + 4.0, 48.0, 8.0, C_GRASS_DARK, 0.5);

        // Barrel (rotated around CANNON_PIVOT_X, CANNON_PIVOT_Y)
        let barrel_xf = Transform::trs(
            CANNON_PIVOT_X - ang_rad.cos() * recoil,
            CANNON_PIVOT_Y - ang_rad.sin() * recoil,
            ang_rad,
            1.0,
            1.0,
        );
        let barrel_hull = [(-14.0, -13.0), (36.0, -8.5), (36.0, 8.5), (-14.0, 13.0)];
        let barrel_col = if self.is_heavy() { hex(0x283244) } else { C_CANNON_DARK };
        s.fill_poly_xf(&barrel_hull, &barrel_xf, barrel_col, 1.0);
        let barrel_hi = [(-10.0, -8.5), (34.0, -5.5), (34.0, -1.5), (-10.0, -3.5)];
        s.fill_poly_xf(&barrel_hi, &barrel_xf, C_CANNON_LITE, 0.45);
        // Breech knob
        let breech = barrel_xf.apply(-16.0, 0.0);
        s.disc(breech.0, breech.1, 6.0, barrel_col, 1.0);
        // Brass/amber muzzle & reinforcing bands
        let ring1 = [(-2.0, -12.0), (2.5, -11.5), (2.5, 11.5), (-2.0, 12.0)];
        let ring2 = [(31.0, -9.5), (37.5, -9.5), (37.5, 9.5), (31.0, 9.5)];
        let accent = if self.is_heavy() { C_ORANGE } else { C_BRASS };
        s.fill_poly_xf(&ring1, &barrel_xf, accent, 0.95);
        s.fill_poly_xf(&ring2, &barrel_xf, accent, 1.0);

        // Aim preview arc dots during PHASE_AIM
        if self.s.phase == PHASE_AIM {
            let (mx, my) = self.muzzle_pos();
            let p_preview = self.muzzle_power();
            let vx0 = p_preview * ang_rad.cos();
            let vy0 = p_preview * ang_rad.sin();
            for step in 1..=7 {
                let t = step as f32 * 1.65;
                let ax = mx + vx0 * t;
                let ay = my + vy0 * t + 0.5 * GRAVITY * t * t;
                let alpha = (1.0 - step as f32 * 0.11).clamp(0.15, 0.9);
                s.disc(ax, ay, 2.3, C_WHITE, alpha);
            }
        }

        // Wooden carriage & counter-rotating wheel
        let carriage = [
            (CANNON_PIVOT_X - 24.0, GROUND_LINE),
            (CANNON_PIVOT_X - 10.0, CANNON_PIVOT_Y + 2.0),
            (CANNON_PIVOT_X + 12.0, CANNON_PIVOT_Y + 4.0),
            (CANNON_PIVOT_X + 18.0, GROUND_LINE),
        ];
        s.fill_poly(&carriage, C_WOOD, 1.0);
        s.polyline_xf(&carriage, true, &Transform::IDENTITY, 0.9, C_WOOD_DARK, 0.95);

        let wx = CANNON_PIVOT_X + 2.0;
        let wy = GROUND_LINE - 14.0;
        s.disc(wx, wy, 14.5, C_WOOD_DARK, 1.0);
        s.disc(wx, wy, 12.0, C_WOOD, 1.0);
        s.ring(wx, wy, 14.5, 2.5, C_CANNON_DARK, 1.0);
        let wheel_rot = self.s.angle_deg.to_radians();
        for k in 0..4 {
            let a = wheel_rot + (k as f32) * (PI * 0.25);
            s.line(
                wx - a.cos() * 11.0,
                wy - a.sin() * 11.0,
                wx + a.cos() * 11.0,
                wy + a.sin() * 11.0,
                1.3,
                C_WOOD_DARK,
                0.95,
            );
        }
        s.disc(wx, wy, 4.2, accent, 1.0);
    }

    fn draw_kitty(&self, s: &mut Screen) {
        let (kx, ky, rot) = if self.s.phase == PHASE_AIM {
            let (mx, my) = self.muzzle_pos();
            let rad = -self.s.angle_deg.to_radians();
            // Peek cute kitten ears/head slightly out of the cannon muzzle!
            (mx - rad.cos() * 12.0, my - rad.sin() * 12.0, rad)
        } else {
            (self.s.px, self.s.py, self.s.kitty_rot)
        };
        let xf = Transform::trs(kx, ky, rot, 1.0, 1.0);

        // Tail
        let tail = [(-9.0, 2.0), (-18.5, -2.5), (-19.5, 0.5), (-10.0, 5.0)];
        s.fill_poly_xf(&tail, &xf, C_KITTY_STRIPE, 1.0);

        // Red flying cape / bandana
        let scarf = [(-4.0, -3.0), (-16.5, -6.5), (-15.0, -1.5), (-4.0, 1.0)];
        s.fill_poly_xf(&scarf, &xf, C_KITTY_SCARF, 0.95);

        // Paws
        let p1 = xf.apply(8.0, 7.5);
        let p2 = xf.apply(-6.0, 8.0);
        s.disc(p1.0, p1.1, 3.3, C_KITTY_CREAM, 1.0);
        s.disc(p2.0, p2.1, 3.3, C_KITTY_CREAM, 1.0);

        // Ears (outer + pink inner)
        let ear_l = [(-5.0, -7.5), (-8.5, -16.5), (0.5, -10.5)];
        let ear_r = [(2.5, -9.5), (6.5, -17.5), (9.5, -8.0)];
        s.fill_poly_xf(&ear_l, &xf, C_KITTY_STRIPE, 1.0);
        s.fill_poly_xf(&ear_r, &xf, C_KITTY_STRIPE, 1.0);
        let in_l = [(-4.5, -9.0), (-7.0, -14.2), (-1.2, -10.5)];
        let in_r = [(3.8, -9.8), (6.2, -14.8), (8.2, -8.8)];
        s.fill_poly_xf(&in_l, &xf, C_KITTY_PINK, 0.95);
        s.fill_poly_xf(&in_r, &xf, C_KITTY_PINK, 0.95);

        // Round body & head
        let c_body = xf.apply(-2.5, 1.5);
        let c_head = xf.apply(3.5, -1.5);
        s.disc(c_body.0, c_body.1, 9.2, C_KITTY_CREAM, 1.0);
        s.disc(c_head.0, c_head.1, 9.8, C_KITTY_CREAM, 1.0);
        // Tabby forehead stripes
        let st1 = xf.apply(1.0, -9.5);
        let st2 = xf.apply(3.5, -6.0);
        s.line(st1.0, st1.1, st2.0, st2.1, 1.1, C_KITTY_STRIPE, 0.9);

        // Eyes & nose
        let eye_l = xf.apply(2.5, -2.8);
        let eye_r = xf.apply(8.2, -2.5);
        if self.s.end_reason == END_SPIKES || self.s.end_reason == END_GRASS {
            // Dizzy X eyes
            for eye in [eye_l, eye_r] {
                s.line(eye.0 - 1.8, eye.1 - 1.8, eye.0 + 1.8, eye.1 + 1.8, 0.75, C_BLACK, 1.0);
                s.line(eye.0 - 1.8, eye.1 + 1.8, eye.0 + 1.8, eye.1 - 1.8, 0.75, C_BLACK, 1.0);
            }
        } else {
            s.disc(eye_l.0, eye_l.1, 2.3, C_WHITE, 1.0);
            s.disc(eye_r.0, eye_r.1, 2.3, C_WHITE, 1.0);
            s.disc(eye_l.0 + 0.6, eye_l.1, 1.2, C_BLACK, 1.0);
            s.disc(eye_r.0 + 0.6, eye_r.1, 1.2, C_BLACK, 1.0);
        }
        let nose = xf.apply(6.5, 0.6);
        s.disc(nose.0, nose.1, 1.4, C_KITTY_PINK, 1.0);

        // Outline ring around head
        s.ring(c_head.0, c_head.1, 9.8, 0.85, C_WOOD_DARK, 0.55);
    }

    fn draw_prop(&self, s: &mut Screen, p: &Prop) {
        match p.kind {
            PROP_TNT => {
                if p.triggered != 0 {
                    // Scorched blast crater
                    s.ellipse(p.x, GROUND_LINE + 1.5, 22.0, 5.0, C_BLACK, 0.65);
                    return;
                }
                let x = p.x - 19.0;
                let y = GROUND_LINE - 36.0;
                // Crate body + wooden slats + TNT band
                s.rect_grad(x, y, 38.0, 36.0, 3.0, C_TNT_WOOD, C_WOOD_DARK, 1.0);
                s.rect(x + 2.0, y + 11.0, 34.0, 14.0, 1.5, C_TNT_RED, 1.0);
                s.rect_outline(x, y, 38.0, 36.0, 3.0, 1.4, C_BLACK, 0.85);
                s.text_c("TNT", p.x, y + 18.0, 9.5, C_WHITE, 1.0);
                // Fuse & spark
                s.line(p.x, y, p.x + 5.0, y - 9.0, 1.2, C_CANNON_DARK, 1.0);
                let spark_r = 2.8 + 1.2 * (p.bob_phase * 3.0).sin().abs();
                s.disc(p.x + 5.5, y - 10.0, spark_r, C_YELLOW, 0.95);
                s.disc(p.x + 5.5, y - 10.0, spark_r * 0.55, C_ORANGE, 1.0);
            }
            PROP_TRAMPOLINE => {
                let comp = if p.triggered != 0 { (p.anim * PI).sin() * 6.0 } else { 0.0 };
                let top_y = GROUND_LINE - 20.0 + comp;
                // Legs & springs
                s.line(p.x - 22.0, GROUND_LINE, p.x - 17.0, top_y + 4.0, 1.6, C_TRAMP_STEEL, 1.0);
                s.line(p.x + 22.0, GROUND_LINE, p.x + 17.0, top_y + 4.0, 1.6, C_TRAMP_STEEL, 1.0);
                s.line(p.x - 10.0, GROUND_LINE - 2.0, p.x - 10.0, top_y + 4.0, 1.2, C_CANNON_LITE, 0.9);
                s.line(p.x + 10.0, GROUND_LINE - 2.0, p.x + 10.0, top_y + 4.0, 1.2, C_CANNON_LITE, 0.9);
                // Bounce pad
                s.rect_grad(p.x - 26.0, top_y, 52.0, 8.0, 3.5, C_TRAMP_BLUE, C_CANNON_DARK, 1.0);
                s.rect(p.x - 16.0, top_y + 1.5, 32.0, 3.0, 1.5, C_ORANGE, 0.95);
            }
            PROP_BALLOON => {
                if p.triggered != 0 {
                    return;
                }
                let by = p.y + p.bob_phase.sin() * 7.0;
                let sway = (p.bob_phase * 0.8).cos() * 0.14;
                let col = BALLOON_COLORS[(p.variant as usize) % BALLOON_COLORS.len()];
                let xf = Transform::trs(p.x, by, sway, 1.0, 1.0);
                let tail_a = xf.apply(0.0, 22.0);
                let tail_b = xf.apply(-4.0, 38.0);
                let tail_c = xf.apply(3.0, 50.0);
                s.line(tail_a.0, tail_a.1, tail_b.0, tail_b.1, 0.8, C_WHITE, 0.85);
                s.line(tail_b.0, tail_b.1, tail_c.0, tail_c.1, 0.8, C_WHITE, 0.75);
                s.ellipse(p.x, by, 19.5, 22.0, col, 1.0);
                s.disc_grad(p.x - 5.5, by - 6.5, 8.5, C_WHITE, col, 0.65, 0.0);
                let knot = xf.apply(0.0, 22.0);
                s.disc(knot.0, knot.1, 2.5, col, 1.0);
            }
            PROP_SPIKES => {
                // Dark pit base + 5 sharp metallic spikes
                s.rect(p.x - 25.0, GROUND_LINE - 4.0, 50.0, 9.0, 2.5, C_BLACK, 0.92);
                for k in 0..5 {
                    let sx = p.x - 18.0 + k as f32 * 9.0;
                    s.tri(
                        (sx - 4.5, GROUND_LINE - 1.0),
                        (sx, GROUND_LINE - 24.0),
                        (sx + 4.5, GROUND_LINE - 1.0),
                        C_SPIKE_STEEL,
                        1.0,
                    );
                    s.tri(
                        (sx, GROUND_LINE - 1.0),
                        (sx, GROUND_LINE - 24.0),
                        (sx + 4.5, GROUND_LINE - 1.0),
                        C_SPIKE_SHADE,
                        0.75,
                    );
                    if p.triggered != 0 {
                        s.disc(sx, GROUND_LINE - 18.0, 2.2, C_BLOOD, 0.95);
                    }
                }
            }
            PROP_VENUS => {
                // Stem & base leaves
                s.line(p.x, GROUND_LINE, p.x, GROUND_LINE - 24.0, 3.2, C_VENUS_GREEN, 1.0);
                s.ellipse(p.x - 12.0, GROUND_LINE - 4.0, 12.0, 4.5, C_VENUS_LIME, 0.95);
                s.ellipse(p.x + 12.0, GROUND_LINE - 4.0, 12.0, 4.5, C_VENUS_LIME, 0.95);
                let jaw_open = if p.triggered != 0 { 0.12 } else { 0.45 + 0.14 * (p.bob_phase * 2.0).sin().abs() };
                // Upper & lower hinged trap jaws
                s.rect_turned(p.x - 6.0, GROUND_LINE - 31.0, 26.0, 12.0, 5.0, -jaw_open, C_VENUS_GREEN, 1.0);
                s.rect_turned(p.x + 6.0, GROUND_LINE - 31.0, 26.0, 12.0, 5.0, jaw_open, C_VENUS_LIME, 1.0);
                s.ellipse(p.x, GROUND_LINE - 29.0, 12.0, if p.triggered != 0 { 4.0 } else { 8.0 }, C_VENUS_MAW, 0.95);
                // Teeth spikes along trap edge
                if p.triggered == 0 {
                    for t in -1..=1 {
                        let tx = p.x + t as f32 * 6.5;
                        s.tri(
                            (tx - 2.0, GROUND_LINE - 35.0),
                            (tx, GROUND_LINE - 29.0),
                            (tx + 2.0, GROUND_LINE - 35.0),
                            C_WHITE,
                            0.95,
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_heavy() { "HEAVY" } else { "STANDARD" };
        let mode_col = if self.is_heavy() { C_ORANGE } else { C_SKY_MID };

        // Top telemetry pill
        s.rect(10.0, 8.0, 444.0, 28.0, 7.0, C_HUD_BG, 0.84);
        s.rect_outline(10.0, 8.0, 444.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.85);

        let dist_str = format!("DIST {} ft", self.s.distance_ft);
        let alt_str = format!("ALT {} ft", self.s.peak_alt_ft);
        let speed_val = self.s.vx.hypot(self.s.vy).round() as u32;
        let third_str =
            if self.s.phase == PHASE_FLIGHT { format!("SPD {speed_val}") } else { format!("BEST {} ft", self.best()) };
        s.text(&dist_str, 20.0, 22.0, 12.0, C_WHITE, 1.0);
        s.text(&alt_str, 134.0, 22.0, 12.0, C_YELLOW, 1.0);
        s.text(&third_str, 242.0, 22.0, 12.0, C_GREEN_OK, 1.0);

        s.rect(364.0, 13.0, 80.0, 18.0, 4.5, mode_col, 0.22);
        s.rect_outline(364.0, 13.0, 80.0, 18.0, 4.5, 0.75, mode_col, 0.85);
        s.text_c(mode_label, 404.0, 22.0, 10.0, mode_col, 1.0);

        // Top-right Restart control button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Phase 1 Aim & Power HUD panel
        if self.s.phase == PHASE_AIM {
            s.rect(18.0, 48.0, 202.0, 70.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(18.0, 48.0, 202.0, 70.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            let ang_str = format!("ANGLE {:.1} deg", self.s.angle_deg);
            let pow_str = format!("POWER {}%", self.s.power_pct.round() as i32);
            s.text(&ang_str, 28.0, 62.0, 11.0, C_WHITE, 1.0);
            s.text(&pow_str, 28.0, 80.0, 11.0, C_YELLOW, 1.0);

            // Power meter bar
            let bar_x = 28.0;
            let bar_y = 92.0;
            let bar_w = 180.0;
            let bar_h = 14.0;
            s.rect(bar_x, bar_y, bar_w, bar_h, 4.0, C_BLACK, 0.75);
            let fill_w = (bar_w * (self.s.power_pct / 100.0)).clamp(2.0, bar_w);
            s.rect_grad_h(bar_x, bar_y, fill_w, bar_h, 4.0, C_GREEN_OK, C_TNT_RED, 1.0);
            s.rect_outline(bar_x, bar_y, bar_w, bar_h, 4.0, 0.9, C_WHITE, 0.7);

            // Compact instructions badge
            s.rect(240.0, 48.0, 272.0, 38.0, 7.0, C_HUD_BG, 0.78);
            s.rect_outline(240.0, 48.0, 272.0, 38.0, 7.0, 0.8, C_HUD_LINE, 0.65);
            s.text_c("UP / DOWN OR MOUSE TO AIM", 376.0, 60.0, 10.0, C_WHITE, 1.0);
            s.text_c("CLICK OR SPACE TO LAUNCH!", 376.0, 74.0, 10.0, C_YELLOW, 1.0);
        }

        // High-altitude indicator strip when zoomed/panned high above ground
        if self.s.phase == PHASE_FLIGHT {
            let cur_alt_ft = ((KITTY_GROUND_Y - self.s.py).max(0.0) / PX_PER_FT).round() as i32;
            if self.s.cam_zoom < 0.96 || cur_alt_ft >= 8 {
                s.rect(STAGE_W - 118.0, 46.0, 108.0, 28.0, 6.0, C_HUD_BG, 0.82);
                s.rect_outline(STAGE_W - 118.0, 46.0, 108.0, 28.0, 6.0, 0.8, C_YELLOW, 0.8);
                let h_str = format!("HEIGHT {cur_alt_ft} ft");
                s.text_c(&h_str, STAGE_W - 64.0, 60.0, 10.5, C_YELLOW, 1.0);
            }
            let view_bottom_world = self.s.cam_cy + (STAGE_H * 0.5) / self.s.cam_zoom;
            if view_bottom_world < GROUND_LINE - 10.0 {
                s.rect(STAGE_W * 0.5 - 92.0, STAGE_H - 30.0, 184.0, 22.0, 6.0, C_HUD_BG, 0.82);
                s.rect_outline(STAGE_W * 0.5 - 92.0, STAGE_H - 30.0, 184.0, 22.0, 6.0, 0.8, C_GRASS_TOP, 0.85);
                let g_str = format!("GROUND {cur_alt_ft} ft BELOW");
                s.text_c(&g_str, STAGE_W * 0.5, STAGE_H - 19.0, 9.5, C_GRASS_TOP, 1.0);
            }
        }

        // Gameover banner
        if self.s.phase == PHASE_ENDED {
            let reason_txt = match self.s.end_reason {
                END_SPIKES => "IMPALED ON SPIKES!",
                END_VENUS => "EATEN BY FLYTRAP!",
                _ => "LANDED ON PLAINS!",
            };
            s.rect(STAGE_W * 0.5 - 155.0, 52.0, 310.0, 46.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(STAGE_W * 0.5 - 155.0, 52.0, 310.0, 46.0, 8.0, 1.1, C_ORANGE, 0.92);
            s.text_c(reason_txt, STAGE_W * 0.5, 66.0, 12.5, C_YELLOW, 1.0);
            let sub = format!("{} FT  •  BEST {} FT  •  PRESS R", self.s.distance_ft, self.best());
            s.text_c(&sub, STAGE_W * 0.5, 84.0, 10.0, C_WHITE, 0.95);
        }

        // Portrait framing panels when tall aspect ratio leaves extra vertical headroom
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GRASS_TOP, 0.55);
            s.rect(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 54.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 54.0, 8.0, 0.9, C_HUD_LINE, 0.78);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text("TAP TO AIM & LAUNCH  •  CHAIN TNT & BALLOONS", 30.0, STAGE_H + 39.0, 10.5, C_WHITE, 0.95);
            s.text(&time_str, 30.0, STAGE_H + 58.0, 10.5, C_YELLOW, 0.95);
            s.text_r(mode_label, STAGE_W - 30.0, STAGE_H + 58.0, 10.5, mode_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_HUD_LINE, 0.5);
            s.text_c("KITTEN CANNON", STAGE_W * 0.5, -24.0, 15.0, C_WHITE, 0.95);
        }
    }
}

impl Game for CannonLaunch {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = CannonLaunch {
            s: Save::default(),
            trail: Trail::new(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            last_ptr: None,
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
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.last_ptr = None;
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
        self.s.cannon_recoil = tween::approach(self.s.cannon_recoil, 0.0, dt_s * 3.0);
        self.s.boost_glow = tween::approach(self.s.boost_glow, 0.0, dt_s * 1.4);

        for p in &mut self.s.props {
            if p.active != 0 {
                p.bob_phase = (p.bob_phase + dt_s * 3.6) % TAU;
                if p.anim > 0.0 {
                    p.anim = tween::approach(p.anim, 0.0, dt_s * 3.8);
                }
            }
        }

        match self.s.phase {
            PHASE_AIM => {
                if (input.held & wg::UP) != 0 {
                    self.s.angle_deg = (self.s.angle_deg + AIM_DEG_PER_SEC * dt_s).clamp(MIN_ANGLE_DEG, MAX_ANGLE_DEG);
                } else if (input.held & wg::DOWN) != 0 {
                    self.s.angle_deg = (self.s.angle_deg - AIM_DEG_PER_SEC * dt_s).clamp(MIN_ANGLE_DEG, MAX_ANGLE_DEG);
                }
                self.s.meter_pos = (self.s.meter_pos + METER_SPEED_PER_SEC * dt_s) % 200.0;
                self.s.power_pct = if self.s.meter_pos <= 100.0 { self.s.meter_pos } else { 200.0 - self.s.meter_pos };
                if (input.pressed & wg::A) != 0 {
                    return self.fire_cannon();
                }
                0
            }
            PHASE_FLIGHT => {
                self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
                let frame_f = dt_ms as f32 * (FLASH_FPS / 1000.0);
                let speed_px = self.s.vx.hypot(self.s.vy);
                let travel_steps = ((speed_px * frame_f) / 10.0).ceil() as i32;
                let substeps = ((dt_ms + 10) / 11).max(travel_steps).clamp(1, 24);
                let sub_f = frame_f / substeps as f32;

                let mut events = 0u32;
                for _ in 0..substeps {
                    let (step_ev, ended) = self.step_substep(sub_f);
                    events |= step_ev;
                    if ended {
                        self.update_camera(dt_ms);
                        return events;
                    }
                }
                self.trail.push(self.s.px, self.s.py, 5.5);
                self.spawn_ahead();
                self.recycle_behind();
                self.update_camera(dt_ms);
                events
            }
            _ => {
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    let outcome = if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
                    return wg::EV_GAMEOVER | outcome;
                }
                0
            }
        }
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        let on_controls = p.inside && Self::controls_row().hit(p.x, p.y).is_some();

        if p.pressed & wg::M_LEFT != 0 && Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if self.s.phase == PHASE_AIM && p.inside && !on_controls {
            let moved = match self.last_ptr {
                Some((lx, ly)) => (p.x - lx).abs() > 0.5 || (p.y - ly).abs() > 0.5,
                None => true,
            };
            self.last_ptr = Some((p.x, p.y));
            if moved && (p.x > CANNON_PIVOT_X + 6.0 || p.y < CANNON_PIVOT_Y - 6.0) {
                let dx = (p.x - CANNON_PIVOT_X).max(8.0);
                let dy = (CANNON_PIVOT_Y - p.y).max(1.0);
                self.s.angle_deg = dy.atan2(dx).to_degrees().clamp(MIN_ANGLE_DEG, MAX_ANGLE_DEG);
            }
            if p.pressed & wg::M_LEFT != 0 {
                return self.fire_cannon();
            }
        } else if !p.inside {
            self.last_ptr = None;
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
        s.background(bg_key, |s| self.draw_sky_bg(s));

        let (ox, oy) = self.shake.offset();
        let cx = self.s.cam_cx + ox;
        let cy = self.s.cam_cy + oy;
        let zoom = self.s.cam_zoom;
        s.with_view(cx, cy, zoom, |s| self.draw_world(s));

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase != PHASE_ENDED
            || self.fx.busy()
            || self.shake.busy()
            || self.popups.busy()
            || self.s.cannon_recoil > 0.01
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
        self.s.distance_ft
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.distance_ft)
    }

    fn over(&self) -> bool {
        self.s.phase == PHASE_ENDED
    }

    fn won(&self) -> bool {
        self.s.phase == PHASE_ENDED && self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.distance_ft as i32,
            1 => self.s.peak_alt_ft as i32,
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
        if self.s.phase > PHASE_ENDED
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || self.s.end_reason > END_VENUS
            || self.s.elapsed_ms < 0
        {
            return false;
        }
        let scalars = [
            self.s.angle_deg,
            self.s.meter_pos,
            self.s.power_pct,
            self.s.cannon_recoil,
            self.s.px,
            self.s.py,
            self.s.launch_x,
            self.s.vx,
            self.s.vy,
            self.s.kitty_rot,
            self.s.xdist,
            self.s.peak_alt_px,
            self.s.boost_glow,
            self.s.cam_cx,
            self.s.cam_cy,
            self.s.cam_zoom,
            self.s.next_prop_x,
            self.s.next_balloon_x,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(MIN_ANGLE_DEG..=MAX_ANGLE_DEG).contains(&self.s.angle_deg)
            || !(0.0..=200.0).contains(&self.s.meter_pos)
            || !(0.0..=100.0).contains(&self.s.power_pct)
            || !(0.0..=1.5).contains(&self.s.cannon_recoil)
            || !(0.2..=2.0).contains(&self.s.cam_zoom)
            || self.s.vx < -5.0
            || self.s.vx > MAX_VX + 10.0
            || self.s.vy.abs() > MAX_VY + 10.0
            || self.s.xdist < 0.0
            || self.s.peak_alt_px < 0.0
            || self.s.px < 0.0
            || self.s.cam_cx < 0.0
            || self.s.cam_cy > STAGE_H * 2.0
            || self.s.launch_x < 0.0
            || self.s.launch_x > STAGE_W
        {
            return false;
        }
        for p in &self.s.props {
            if p.active > 1
                || p.triggered > 1
                || p.kind > PROP_VENUS
                || p.variant > 4
                || !p.x.is_finite()
                || !p.y.is_finite()
                || !p.anim.is_finite()
                || !p.bob_phase.is_finite()
                || p.anim < 0.0
            {
                return false;
            }
        }
        for m in &self.s.marks {
            if m.active > 1 || m.variant > 3 || !m.x.is_finite() || !m.r.is_finite() || m.r < 0.0 {
                return false;
            }
        }
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        if self.s.phase == PHASE_FLIGHT {
            self.trail.push(self.s.px, self.s.py, 0.0);
        }
        self.hover_icon = None;
        self.last_ptr = None;
        true
    }
}

wg::game!(CannonLaunch);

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
    fn init_and_cannon_options() {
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

        // Oscillating power meter in aiming phase does not score or advance flight timer
        for _ in 0..15 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);

        // Standard cannon launch
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_HIT as i32, 0);
        for _ in 0..35 {
            wg_frame(0, 16);
        }
        let std_dist = wg_score();
        let std_alt = wg_stat(1);
        assert!(std_dist > 0);
        assert!(std_alt > 0);

        // Heavy cannon option yields higher muzzle velocity & momentum
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        for _ in 0..15 {
            wg_frame(0, 16);
        }
        wg_frame(wg::A as i32, 16);
        for _ in 0..35 {
            wg_frame(0, 16);
        }
        let heavy_dist = wg_score();
        let heavy_alt = wg_stat(1);
        assert!(heavy_dist > std_dist, "heavy {heavy_dist} should outdistance standard {std_dist}");
        assert!(heavy_alt >= std_alt, "heavy alt {heavy_alt} should be >= standard alt {std_alt}");
    }

    #[test]
    fn aim_launch_and_distance_altitude_tracking() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(101);
        wg_resize(800, 600);

        // Aim up for 25 frames (~39 deg elevation, ~70% oscillating power)
        for _ in 0..25 {
            wg_frame(wg::UP as i32, 16);
        }
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_HIT as i32, 0);

        let mut max_alt = 0;
        for _ in 0..50 {
            wg_frame(0, 16);
            max_alt = max_alt.max(wg_stat(1));
        }
        assert!(wg_score() > 0);
        assert_eq!(wg_stat(0), wg_score() as i32);
        assert!(max_alt >= 8, "expected steep launch altitude >= 8 ft, got {max_alt}");
        assert!(wg_stat(1) >= max_alt);
        assert!(wg_stat(2) > 0);
    }

    #[test]
    fn landing_emits_gameover_and_win_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(7);
        wg_resize(800, 600);

        // Aim lower so projectile lands promptly
        for _ in 0..40 {
            wg_frame(wg::DOWN as i32, 16);
        }
        wg_frame(wg::A as i32, 16);

        let mut gameover_hits = 0;
        let mut last_gameover_ev = 0;
        for _ in 0..1200 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                gameover_hits += 1;
                last_gameover_ev = ev;
                break;
            }
        }
        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER event");
        assert_ne!(last_gameover_ev & wg::EV_WIN as i32, 0);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert!(wg_score() > 0);

        // Subsequent frames must not re-emit gameover
        for _ in 0..25 {
            let ev = wg_frame(wg::A as i32, 16);
            assert_eq!(ev & wg::EV_GAMEOVER as i32, 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn props_tnt_boost_and_trap_stop() {
        let _g = lock_wg();
        // Verify TNT booster increases velocity & distance and Spike pit ends run cleanly
        let mut g = CannonLaunch::new();
        g.start(5);
        g.fire_cannon();
        g.s.props = [Prop::default(); MAX_PROPS];
        g.s.props[0] = Prop {
            x: g.s.px + 20.0,
            y: GROUND_LINE,
            anim: 0.0,
            bob_phase: 0.0,
            kind: PROP_TNT,
            variant: 0,
            triggered: 0,
            active: 1,
        };
        g.s.px = g.s.props[0].x;
        g.s.py = GROUND_LINE - 20.0;
        g.s.vx = 18.0;
        g.s.vy = 10.0;
        let (ev, ended) = g.step_substep(0.5);
        assert!(!ended);
        assert_ne!(ev & wg::EV_HIT, 0);
        assert!(g.s.vx > 20.0);
        assert!(g.s.vy < -20.0);
        assert_eq!(g.s.props[0].triggered, 1);

        // Place spike trap directly under descending projectile
        g.s.props[1] = Prop {
            x: g.s.px + 5.0,
            y: GROUND_LINE,
            anim: 0.0,
            bob_phase: 0.0,
            kind: PROP_SPIKES,
            variant: 0,
            triggered: 0,
            active: 1,
        };
        g.s.px = g.s.props[1].x;
        g.s.py = GROUND_LINE - 14.0;
        g.s.vy = 12.0;
        let (ev2, ended2) = g.step_substep(0.2);
        assert!(ended2);
        assert_ne!(ev2 & wg::EV_GAMEOVER, 0);
        assert!(g.over());
    }

    #[test]
    fn save_restore_midflight_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(99);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..24 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_alt = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_over = wg_over();
        assert!(saved_score > 0);
        assert_eq!(saved_over, 0);

        for _ in 0..30 {
            wg_frame(0, 16);
        }
        assert!(wg_score() != saved_score || wg_stat(2) != saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_alt);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_over(), saved_over);

        // 0xFF corrupt save must fail validation
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also fail validation
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..16 {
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
    fn pointer_restart_and_best_score() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(420) >= 420);
        // Click playfield to aim & fire
        wg_mouse(350, 220, 1);
        let ev_launch = wg_frame(0, 16);
        wg_mouse(350, 220, 0);
        assert_ne!(ev_launch & wg::EV_HIT as i32, 0);

        for _ in 0..20 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);

        // Click top-right Restart icon button (plan ~627, 22 -> ~772, 81 on 800x600)
        wg_mouse(772, 81, 1);
        let ev_rst = wg_frame(0, 16);
        wg_mouse(772, 81, 0);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
        assert!(wg_best(-1) >= 420);

        // R key restart check
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_score(), 0);
    }
}
