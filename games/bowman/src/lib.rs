//! Bowman 2 — native `wasmgame-wg` port decoded from `bowman.swf`
//! (`flash/decoded/bowman/meta.json`, stage `400x300` @ 30 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `scripts/scripts/frame_1/DoAction.as`: ground line `y = 265`, initial wind
//!   range `Math.random() - 0.5` (`-0.5..=0.5`), HP & critical mode flags.
//! - `scripts/scripts/frame_4/PlaceObject2_167_29` & `PlaceObject2_167_55`:
//!   mouse drag aim `radian = Math.atan2(-ymo, -xmo)`, `power = dist / 10`
//!   clamped to `25.0`, launch velocity `power * 1.5` (`37.5` px/frame max),
//!   spawn offset `32` px along bow direction, enemy spacing `800 + rand * 1000..2000`,
//!   and CPU AI shot refinement (`maxpow = dist / 70`, `maxpow += hitresult / 200`,
//!   clamped to `24`).
//! - `scripts/scripts/DefineSprite_45_ya/frame_1/DoAction.as` & `frame_2..4`:
//!   `gravity = 0.5` per 30 fps frame, `divide = 6` sub-stepping, wind acceleration
//!   and post-impact wind drift (`wind += rand * 0.2 - 0.1` clamped to `-0.5..=0.5`),
//!   critical steep-arc check (`45..=135` deg), arrow rotation tangent to `(addx, addy)`,
//!   and camera tracking (`syori()`).
//! - `scripts/scripts/DefineSprite_176/frame_1/DoAction.as`: live aim readout
//!   (`kaku` angle in degrees, `powe = power * 4` percentage `0..100%`).
//! - `scripts/scripts/frame_2` & `DefineSprite_23_happa` & `DefineSprite_25_ti`:
//!   target practice range, wind-carried leaves, and ground/body blood droplets.

use core::f32::consts::PI;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{closest_on_seg, dist_to_seg};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4257_4D01;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 400.0;
const STAGE_H: f32 = 300.0;
const GROUND_Y: f32 = 265.0;

// Authentic Bowman 2 physics constants
const GRAVITY: f32 = 0.5;
const WIND_ACCEL_SCALE: f32 = 0.45;
const MAX_WIND: f32 = 0.5;
const MAX_POWER: f32 = 25.0;
const VEL_SCALE: f32 = 1.5;
const DRAG_SCALE: f32 = 6.0;
const BOW_LAUNCH_OFFSET: f32 = 28.0;

// Keyboard aim & draw constants
const AIM_DEG_PER_SEC: f32 = 54.0;
const KEY_POWER_PER_SEC: f32 = 18.0;

// Archer layout & anatomical hitboxes (feet on GROUND_Y = 265.0)
const PLAYER_X: f32 = 140.0;
const ARCHER_SHOULDER_Y: f32 = 217.0;
const ARCHER_HIP_Y: f32 = 244.0;
const ARCHER_HEAD_Y: f32 = 203.0;
const HEAD_R: f32 = 9.5;
const TORSO_HALF_W: f32 = 7.5;
const TORSO_TOP_Y: f32 = 213.0;
const TORSO_BOT_Y: f32 = 245.0;
const LIMB_R: f32 = 4.6;

// Damage & health rules
const MAX_HP: u32 = 100;
const DMG_HEADSHOT: u32 = 75;
const DMG_TORSO: u32 = 35;
const DMG_LIMB: u32 = 20;

// Practice mode constants
const PRACTICE_TARGETS: u32 = 5;
const PRACTICE_ARROWS: u32 = 15;
const TARGET_RX: f32 = 14.5;
const TARGET_RY: f32 = 22.5;

// Pool capacities
const MAX_STUCK: usize = 32;
const MAX_SPLATS: usize = 24;
const MAX_LEAVES: usize = 10;

// Turn / game phases
const PHASE_PLAYER_AIM: u32 = 0;
const PHASE_FLIGHT: u32 = 1;
const PHASE_IMPACT_PAUSE: u32 = 2;
const PHASE_CPU_PAN: u32 = 3;
const PHASE_CPU_AIM: u32 = 4;
const PHASE_GAMEOVER: u32 = 5;

const OWNER_PLAYER: u32 = 1;
const OWNER_CPU: u32 = 2;

const STUCK_GROUND: u32 = 0;
const STUCK_PLAYER: u32 = 1;
const STUCK_ENEMY: u32 = 2;

const ZONE_NONE: u32 = 0;
const ZONE_HEAD: u32 = 1;
const ZONE_TORSO: u32 = 2;
const ZONE_LIMB: u32 = 3;

const HUD_RIGHT: f32 = 392.0;
const HUD_BTN_Y: f32 = 20.0;

// Palette anchored to `flash/decoded/bowman/meta.json`
const C_SKY_TOP: u32 = hex(0x647bfd);
const C_SKY_MID: u32 = hex(0x89cafe);
const C_SKY_HORIZ: u32 = hex(0xdaf0ff);
const C_SUN: u32 = hex(0xfff4c2);
const C_CLOUD: u32 = hex(0xffffff);
const C_HILL_FAR: u32 = hex(0x6b8394);
const C_HILL_MESA: u32 = hex(0x9aba9b);
const C_HILL_MID: u32 = hex(0x669966);
const C_PINE: u32 = hex(0x28460f);
const C_GRASS_TOP: u32 = hex(0x669966);
const C_GRASS_EDGE: u32 = hex(0x006600);
const C_GRASS_DARK: u32 = hex(0x28460f);
const C_SAND_TOP: u32 = hex(0xaf9f7a);
const C_EARTH_MID: u32 = hex(0x443411);
const C_EARTH_DEEP: u32 = hex(0x2a1c0a);
const C_WOOD: u32 = hex(0x462d0f);
const C_WOOD_LIGHT: u32 = hex(0x8b6234);
const C_STEEL: u32 = hex(0xbfbfbf);
const C_WHITE: u32 = hex(0xffffff);
const C_INK: u32 = hex(0x010101);
const C_SKIN: u32 = hex(0xf2c89c);
const C_SKIN_SHADE: u32 = hex(0xd8a373);
const C_PLAYER_BLUE: u32 = hex(0x2563eb);
const C_PLAYER_LIGHT: u32 = hex(0x60a5fa);
const C_CPU_RED: u32 = hex(0xdc2626);
const C_CPU_LIGHT: u32 = hex(0xf87171);
const C_BLOOD: u32 = hex(0xff0000);
const C_BLOOD_DARK: u32 = hex(0x990000);
const C_GOLD: u32 = hex(0xffd166);
const C_OK_GREEN: u32 = hex(0x34d399);
const C_HUD_BG: u32 = hex(0x0d1526);
const C_HUD_LINE: u32 = hex(0x4b6a9b);
const C_LEAF: u32 = hex(0x686f3c);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct StuckArrow {
    pub x: f32,
    pub y: f32,
    pub rot: f32,
    pub target: u32,
    pub zone: u32,
    pub active: u32,
}
unsafe impl Plain for StuckArrow {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct GroundSplat {
    pub x: f32,
    pub r: f32,
    pub active: u32,
}
unsafe impl Plain for GroundSplat {}

#[derive(Clone, Copy, Default)]
struct LeafMote {
    x: f32,
    y: f32,
    rot: f32,
    phase: f32,
    life: f32,
    active: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub over: u32,
    pub won: u32,
    pub score: u32,
    pub hits: u32,
    pub shots: u32,
    pub phase: u32,
    pub turn_owner: u32,
    pub player_hp: u32,
    pub enemy_hp: u32,
    pub targets_cleared: u32,
    pub arrows_left: u32,
    pub wind: f32,
    pub enemy_x: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub target_base_x: f32,
    pub target_base_y: f32,
    pub target_amp_x: f32,
    pub target_amp_y: f32,
    pub target_phase: f32,
    pub aim_angle_deg: f32,
    pub aim_power: f32,
    pub last_angle_deg: f32,
    pub last_power_pct: f32,
    pub last_shot_valid: u32,
    pub dragging: u32,
    pub key_charging: u32,
    pub drag_start_x: f32,
    pub drag_start_y: f32,
    pub drag_cur_x: f32,
    pub drag_cur_y: f32,
    pub arrow_active: u32,
    pub arrow_owner: u32,
    pub arrow_x: f32,
    pub arrow_y: f32,
    pub arrow_vx: f32,
    pub arrow_vy: f32,
    pub arrow_rot: f32,
    pub arrow_flight_frames: f32,
    pub cpu_elev_deg: f32,
    pub cpu_power: f32,
    pub cpu_draw_t: f32,
    pub cpu_shots_taken: u32,
    pub cpu_last_miss_dx: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub phase_timer_s: f32,
    pub player_flinch: f32,
    pub enemy_flinch: f32,
    pub slump_t: f32,
    pub stuck_cursor: u32,
    pub splat_cursor: u32,
    pub stuck: [StuckArrow; MAX_STUCK],
    pub splats: [GroundSplat; MAX_SPLATS],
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
            over: 0,
            won: 0,
            score: 0,
            hits: 0,
            shots: 0,
            phase: PHASE_PLAYER_AIM,
            turn_owner: OWNER_PLAYER,
            player_hp: MAX_HP,
            enemy_hp: MAX_HP,
            targets_cleared: 0,
            arrows_left: PRACTICE_ARROWS,
            wind: 0.0,
            enemy_x: 920.0,
            target_x: 620.0,
            target_y: 215.0,
            target_base_x: 620.0,
            target_base_y: 215.0,
            target_amp_x: 0.0,
            target_amp_y: 0.0,
            target_phase: 0.0,
            aim_angle_deg: 36.0,
            aim_power: 14.0,
            last_angle_deg: 36.0,
            last_power_pct: 56.0,
            last_shot_valid: 0,
            dragging: 0,
            key_charging: 0,
            drag_start_x: 0.0,
            drag_start_y: 0.0,
            drag_cur_x: 0.0,
            drag_cur_y: 0.0,
            arrow_active: 0,
            arrow_owner: 0,
            arrow_x: PLAYER_X,
            arrow_y: ARCHER_SHOULDER_Y,
            arrow_vx: 0.0,
            arrow_vy: 0.0,
            arrow_rot: 0.0,
            arrow_flight_frames: 0.0,
            cpu_elev_deg: 44.0,
            cpu_power: 14.0,
            cpu_draw_t: 0.0,
            cpu_shots_taken: 0,
            cpu_last_miss_dx: 0.0,
            cam_x: PLAYER_X - 95.0,
            cam_y: 0.0,
            phase_timer_s: 0.0,
            player_flinch: 0.0,
            enemy_flinch: 0.0,
            slump_t: 0.0,
            stuck_cursor: 0,
            splat_cursor: 0,
            stuck: [StuckArrow::default(); MAX_STUCK],
            splats: [GroundSplat::default(); MAX_SPLATS],
        }
    }
}

pub struct Bowman {
    s: Save,
    trail: Trail<40>,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    leaves: [LeafMote; MAX_LEAVES],
    hover_icon: Option<Icon>,
    banner_phase: f32,
}

impl Default for Bowman {
    fn default() -> Self {
        Self::new()
    }
}

impl Bowman {
    fn is_practice(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn player_cam_x() -> f32 {
        PLAYER_X - 95.0
    }

    fn foe_x(&self) -> f32 {
        if self.is_practice() {
            self.s.target_x
        } else {
            self.s.enemy_x
        }
    }

    fn foe_cam_x(&self) -> f32 {
        (self.foe_x() - 305.0).max(Self::player_cam_x())
    }

    fn spawn_practice_target(&mut self, index: u32) {
        // Clear target-attached arrows from previous target while keeping ground arrows
        for a in &mut self.s.stuck {
            if a.active != 0 && a.target == STUCK_ENEMY {
                a.active = 0;
            }
        }
        let (min_d, max_d, amp_x, amp_y) = match index {
            0 => (420.0, 520.0, 0.0, 0.0),
            1 => (620.0, 760.0, 0.0, 0.0),
            2 => (560.0, 720.0, 0.0, 26.0),
            3 => (740.0, 940.0, 52.0, 0.0),
            _ => (880.0, 1100.0, 44.0, 22.0),
        };
        let dist = min_d + self.s.rng.float() * (max_d - min_d);
        self.s.target_base_x = PLAYER_X + dist;
        self.s.target_base_y = if amp_y > 0.0 { 196.0 } else { 214.0 };
        self.s.target_amp_x = amp_x;
        self.s.target_amp_y = amp_y;
        self.s.target_phase = self.s.rng.float() * core::f32::consts::TAU;
        self.s.target_x = self.s.target_base_x;
        self.s.target_y = self.s.target_base_y;
    }

    fn update_drag_from_pointer(&mut self) {
        let dx = self.s.drag_cur_x - self.s.drag_start_x;
        let dy = self.s.drag_cur_y - self.s.drag_start_y;
        let dist = dx.hypot(dy);
        if dist < 4.0 {
            return;
        }
        // Classic Bowman pull-back: pull down-left to fire up-right
        let rad = (-dy).atan2(-dx);
        self.s.aim_angle_deg = (-rad.to_degrees()).clamp(-45.0, 110.0);
        self.s.aim_power = (dist / DRAG_SCALE).clamp(0.0, MAX_POWER);
    }

    fn launch_arrow(&mut self, owner: u32, elev_deg: f32, power: f32) {
        let power = power.clamp(1.0, MAX_POWER);
        let (sx, sy, rad) = if owner == OWNER_PLAYER {
            let r = -elev_deg.to_radians();
            (PLAYER_X + 3.0, ARCHER_SHOULDER_Y + 2.0, r)
        } else {
            // CPU faces left (y-down): 0° = PI (left), +45° = PI + 45° (up-left)
            let r = PI + elev_deg.to_radians();
            (self.s.enemy_x - 3.0, ARCHER_SHOULDER_Y + 2.0, r)
        };
        let speed = power * VEL_SCALE;
        self.s.arrow_active = 1;
        self.s.arrow_owner = owner;
        self.s.arrow_x = sx + rad.cos() * BOW_LAUNCH_OFFSET;
        self.s.arrow_y = sy + rad.sin() * BOW_LAUNCH_OFFSET;
        self.s.arrow_vx = rad.cos() * speed;
        self.s.arrow_vy = rad.sin() * speed;
        self.s.arrow_rot = rad;
        self.s.arrow_flight_frames = 0.0;
        self.s.phase = PHASE_FLIGHT;
        self.trail.reset();
        self.trail.push(self.s.arrow_x, self.s.arrow_y, 0.0);

        if owner == OWNER_PLAYER {
            self.s.shots = self.s.shots.saturating_add(1);
            self.s.last_angle_deg = elev_deg;
            self.s.last_power_pct = (power * 4.0).clamp(0.0, 100.0);
            self.s.last_shot_valid = 1;
            if self.is_practice() {
                self.s.arrows_left = self.s.arrows_left.saturating_sub(1);
            }
        } else {
            self.s.cpu_shots_taken = self.s.cpu_shots_taken.saturating_add(1);
        }
    }

    fn push_stuck_arrow(&mut self, x: f32, y: f32, rot: f32, target: u32, zone: u32) {
        let idx = self.s.stuck_cursor as usize % MAX_STUCK;
        self.s.stuck_cursor = ((idx + 1) % MAX_STUCK) as u32;
        self.s.stuck[idx] = StuckArrow { x, y, rot, target, zone, active: 1 };
    }

    fn push_ground_splat(&mut self, x: f32, r: f32) {
        let idx = self.s.splat_cursor as usize % MAX_SPLATS;
        self.s.splat_cursor = ((idx + 1) % MAX_SPLATS) as u32;
        self.s.splats[idx] = GroundSplat { x, r, active: 1 };
    }

    fn shift_wind_after_shot(&mut self) {
        // Authentic Bowman 2 post-shot wind shift: wind += rand * 0.2 - 0.1
        if self.is_practice() {
            let delta = (self.s.rng.float() * 0.12) - 0.06;
            self.s.wind = (self.s.wind + delta).clamp(-0.28, 0.28);
        } else {
            let delta = (self.s.rng.float() * 0.20) - 0.10;
            self.s.wind = (self.s.wind + delta).clamp(-MAX_WIND, MAX_WIND);
        }
    }

    fn test_archer_hit(archer_x: f32, facing: f32, p0: Vec2, p1: Vec2) -> Option<(u32, Vec2)> {
        let head_c = Vec2::new(archer_x, ARCHER_HEAD_Y);
        let (_, q_head) = closest_on_seg(p0, p1, head_c);
        if q_head.dist(head_c) <= HEAD_R {
            return Some((ZONE_HEAD, q_head));
        }
        let torso_rect = Rect::new(archer_x - TORSO_HALF_W, TORSO_TOP_Y, TORSO_HALF_W * 2.0, TORSO_BOT_Y - TORSO_TOP_Y);
        for t in [0.0f32, 0.5, 1.0] {
            let pt = p0.lerp(p1, t);
            if torso_rect.contains_vec(pt) {
                return Some((ZONE_TORSO, pt));
            }
        }
        let limbs = [
            (Vec2::new(archer_x, ARCHER_HIP_Y), Vec2::new(archer_x - 7.5, GROUND_Y)),
            (Vec2::new(archer_x, ARCHER_HIP_Y), Vec2::new(archer_x + 7.5, GROUND_Y)),
            (
                Vec2::new(archer_x, ARCHER_SHOULDER_Y + 1.0),
                Vec2::new(archer_x + facing * 13.0, ARCHER_SHOULDER_Y + 3.0),
            ),
        ];
        for (la, lb) in limbs {
            for t in [0.0f32, 0.5, 1.0] {
                let pt = p0.lerp(p1, t);
                if dist_to_seg(la, lb, pt) <= LIMB_R {
                    return Some((ZONE_LIMB, pt));
                }
            }
        }
        None
    }

    fn apply_archer_damage(&mut self, victim_owner: u32, zone: u32, impact: Vec2) -> u32 {
        let (dmg, label, burst_n, col) = match zone {
            ZONE_HEAD => (DMG_HEADSHOT, "HEADSHOT!", 28usize, C_GOLD),
            ZONE_TORSO => (DMG_TORSO, "HIT -35", 16usize, C_BLOOD),
            _ => (DMG_LIMB, "LIMB -20", 10usize, C_CPU_LIGHT),
        };
        let shake_amp = if zone == ZONE_HEAD { 6.5 } else { 3.2 };
        let shake_ms = if zone == ZONE_HEAD { 320 } else { 180 };
        self.shake.trigger(shake_amp, shake_ms);
        self.fx.burst(&mut self.s.rng, impact.x, impact.y, burst_n, 145.0, 3.6, 520, C_BLOOD, 210.0);
        if zone == ZONE_HEAD {
            self.fx.burst(&mut self.s.rng, impact.x, impact.y, 14, 175.0, 3.0, 420, C_GOLD, 90.0);
        }
        self.popups.push(label, impact.x, impact.y - 16.0, if zone == ZONE_HEAD { 13.0 } else { 11.0 }, col, 950);

        let victim_x = if victim_owner == OWNER_PLAYER { PLAYER_X } else { self.s.enemy_x };
        let stuck_target = if victim_owner == OWNER_PLAYER { STUCK_PLAYER } else { STUCK_ENEMY };
        self.push_stuck_arrow(impact.x - victim_x, impact.y - GROUND_Y, self.s.arrow_rot, stuck_target, zone);
        let splat_x = victim_x + (self.s.rng.float() - 0.5) * 18.0;
        self.push_ground_splat(splat_x, if zone == ZONE_HEAD { 9.0 } else { 5.5 });

        if victim_owner == OWNER_PLAYER {
            self.s.player_hp = self.s.player_hp.saturating_sub(dmg);
            self.s.player_flinch = 1.0;
        } else {
            self.s.enemy_hp = self.s.enemy_hp.saturating_sub(dmg);
            self.s.enemy_flinch = 1.0;
            if self.s.arrow_owner == OWNER_PLAYER {
                self.s.hits = self.s.hits.saturating_add(1);
                let dist_bonus = ((self.s.enemy_x - PLAYER_X).max(0.0) / 14.0).round() as u32;
                let pts = match zone {
                    ZONE_HEAD => 250 + dist_bonus,
                    ZONE_TORSO => 120 + dist_bonus / 2,
                    _ => 60 + dist_bonus / 3,
                };
                self.s.score = self.s.score.saturating_add(pts);
                self.s.best = self.s.best.max(self.s.score);
            }
        }

        if self.s.arrow_owner == OWNER_CPU {
            self.s.cpu_last_miss_dx = 0.0;
        }

        if self.s.enemy_hp == 0 || self.s.player_hp == 0 {
            self.s.over = 1;
            self.s.won = if self.s.enemy_hp == 0 && self.s.player_hp > 0 { 1 } else { 0 };
            if self.s.won != 0 {
                let win_bonus = 300 + self.s.player_hp * 5;
                self.s.score = self.s.score.saturating_add(win_bonus);
                self.s.best = self.s.best.max(self.s.score);
            }
            self.s.phase = PHASE_GAMEOVER;
            self.s.slump_t = 0.0;
            return wg::EV_HIT;
        }
        wg::EV_HIT
    }

    fn step_arrow_substep(&mut self, sf: f32) -> (bool, u32) {
        let prev_x = self.s.arrow_x;
        let prev_y = self.s.arrow_y;
        let prev_tip = Vec2::new(prev_x + self.s.arrow_rot.cos() * 12.0, prev_y + self.s.arrow_rot.sin() * 12.0);

        let wind_ax = self.s.wind * WIND_ACCEL_SCALE;
        self.s.arrow_vx += wind_ax * sf;
        self.s.arrow_vy += GRAVITY * sf;
        self.s.arrow_x += self.s.arrow_vx * sf;
        self.s.arrow_y += self.s.arrow_vy * sf;
        self.s.arrow_flight_frames += sf;
        if self.s.arrow_vx.abs() > 1e-4 || self.s.arrow_vy.abs() > 1e-4 {
            self.s.arrow_rot = self.s.arrow_vy.atan2(self.s.arrow_vx);
        }

        let cur_tip =
            Vec2::new(self.s.arrow_x + self.s.arrow_rot.cos() * 12.0, self.s.arrow_y + self.s.arrow_rot.sin() * 12.0);

        // 1. Check enemy archer or practice target
        if self.is_practice() {
            let (tx, ty) = (self.s.target_x, self.s.target_y);
            for t in [0.0f32, 0.5, 1.0] {
                let pt = prev_tip.lerp(cur_tip, t);
                let ex = (pt.x - tx) / TARGET_RX;
                let ey = (pt.y - ty) / TARGET_RY;
                let norm_d = (ex * ex + ey * ey).sqrt();
                if norm_d <= 1.0 {
                    let bullseye = norm_d <= 0.38;
                    self.s.arrow_active = 0;
                    self.s.hits = self.s.hits.saturating_add(1);
                    self.s.targets_cleared = self.s.targets_cleared.saturating_add(1);
                    let dist_bonus = ((tx - PLAYER_X).max(0.0) / 14.0).round() as u32;
                    let pts = if bullseye { 250 + dist_bonus } else { 120 + dist_bonus / 2 };
                    self.s.score = self.s.score.saturating_add(pts);
                    self.s.best = self.s.best.max(self.s.score);
                    self.push_stuck_arrow(
                        pt.x - tx,
                        pt.y - ty,
                        self.s.arrow_rot,
                        STUCK_ENEMY,
                        if bullseye { ZONE_HEAD } else { ZONE_TORSO },
                    );
                    let pop_col = if bullseye { C_GOLD } else { C_OK_GREEN };
                    let pop_txt = if bullseye { "BULLSEYE!" } else { "TARGET HIT!" };
                    self.popups.push(pop_txt, pt.x, pt.y - 18.0, 12.5, pop_col, 900);
                    self.fx.burst(
                        &mut self.s.rng,
                        pt.x,
                        pt.y,
                        if bullseye { 24 } else { 14 },
                        140.0,
                        3.2,
                        460,
                        pop_col,
                        130.0,
                    );
                    self.shake.trigger(if bullseye { 5.0 } else { 2.5 }, 220);

                    if self.s.targets_cleared >= PRACTICE_TARGETS {
                        let arrow_bonus = 300 + self.s.arrows_left * 30;
                        self.s.score = self.s.score.saturating_add(arrow_bonus);
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.over = 1;
                        self.s.won = 1;
                        self.s.phase = PHASE_GAMEOVER;
                    } else {
                        self.s.phase = PHASE_IMPACT_PAUSE;
                        self.s.phase_timer_s = 0.85;
                    }
                    self.shift_wind_after_shot();
                    return (true, wg::EV_HIT);
                }
            }
        } else {
            // Opponent archer check
            if self.s.arrow_owner == OWNER_PLAYER || self.s.arrow_flight_frames >= 12.0 {
                if let Some((zone, pt)) = Self::test_archer_hit(self.s.enemy_x, -1.0, prev_tip, cur_tip) {
                    self.s.arrow_active = 0;
                    let ev = self.apply_archer_damage(OWNER_CPU, zone, pt);
                    if self.s.over == 0 {
                        self.s.phase = PHASE_IMPACT_PAUSE;
                        self.s.phase_timer_s = 0.85;
                    }
                    self.shift_wind_after_shot();
                    return (true, ev);
                }
            }
        }

        // Player archer check (CPU arrows, or self-hit after >= 12 frames)
        if self.s.arrow_owner == OWNER_CPU || self.s.arrow_flight_frames >= 12.0 {
            if let Some((zone, pt)) = Self::test_archer_hit(PLAYER_X, 1.0, prev_tip, cur_tip) {
                self.s.arrow_active = 0;
                let ev = self.apply_archer_damage(OWNER_PLAYER, zone, pt);
                if self.s.over == 0 {
                    self.s.phase = PHASE_IMPACT_PAUSE;
                    self.s.phase_timer_s = 0.85;
                }
                self.shift_wind_after_shot();
                return (true, ev);
            }
        }

        // 2. Ground collision (y = 265)
        if cur_tip.y >= GROUND_Y {
            let denom = cur_tip.y - prev_tip.y;
            let frac = if denom.abs() > 1e-5 { ((GROUND_Y - prev_tip.y) / denom).clamp(0.0, 1.0) } else { 1.0 };
            let land = prev_tip.lerp(cur_tip, frac);
            self.s.arrow_x = land.x - self.s.arrow_rot.cos() * 10.0;
            self.s.arrow_y = GROUND_Y - self.s.arrow_rot.sin() * 10.0;
            self.s.arrow_active = 0;
            self.push_stuck_arrow(land.x, GROUND_Y, self.s.arrow_rot, STUCK_GROUND, ZONE_NONE);
            self.fx.burst(&mut self.s.rng, land.x, GROUND_Y, 10, 72.0, 2.6, 360, C_SAND_TOP, 140.0);
            if self.s.arrow_owner == OWNER_CPU {
                self.s.cpu_last_miss_dx = land.x - PLAYER_X;
            }
            if self.is_practice() && self.s.arrows_left == 0 && self.s.targets_cleared < PRACTICE_TARGETS {
                self.popups.push("OUT OF ARROWS!", land.x, GROUND_Y - 22.0, 12.0, C_CPU_LIGHT, 950);
                self.s.over = 1;
                self.s.won = 0;
                self.s.phase = PHASE_GAMEOVER;
            } else {
                self.s.phase = PHASE_IMPACT_PAUSE;
                self.s.phase_timer_s = 0.60;
            }
            self.shift_wind_after_shot();
            return (true, 0);
        }

        // 3. Far out-of-bounds safety bound
        if self.s.arrow_x < -420.0 || self.s.arrow_x > 3600.0 {
            self.s.arrow_active = 0;
            if self.s.arrow_owner == OWNER_CPU {
                self.s.cpu_last_miss_dx = (self.s.arrow_x - PLAYER_X).clamp(-1200.0, 1200.0);
            }
            if self.is_practice() && self.s.arrows_left == 0 && self.s.targets_cleared < PRACTICE_TARGETS {
                self.s.over = 1;
                self.s.won = 0;
                self.s.phase = PHASE_GAMEOVER;
            } else {
                self.s.phase = PHASE_IMPACT_PAUSE;
                self.s.phase_timer_s = 0.45;
            }
            self.shift_wind_after_shot();
            return (true, 0);
        }

        (false, 0)
    }

    fn plan_cpu_shot(&mut self) {
        let dist = (self.s.enemy_x - PLAYER_X).max(200.0);
        if self.s.cpu_shots_taken == 0 {
            // Authentic Bowman 2 initial guess: maxpow = dist / 70, moderate arc
            let base_pow = (dist / 70.0).clamp(8.5, 22.5);
            let jitter = (self.s.rng.float() - 0.5) * 2.4;
            self.s.cpu_power = (base_pow + jitter).clamp(7.0, 24.0);
            self.s.cpu_elev_deg = 42.0 + (self.s.rng.float() - 0.5) * 10.0;
        } else {
            // Adaptive Bowman 2 refinement: adjust power from miss delta relative to player
            let miss = self.s.cpu_last_miss_dx;
            // Positive miss = landed right of player (short) -> add power
            let adj = (miss / 160.0).clamp(-4.5, 4.5);
            self.s.cpu_power = (self.s.cpu_power + adj).clamp(6.5, 24.5);
            if self.s.cpu_power >= 24.0 && miss > 20.0 {
                self.s.cpu_elev_deg = (self.s.cpu_elev_deg + 4.0).clamp(24.0, 62.0);
            }
            let tighten = if self.s.cpu_shots_taken > 2 { 0.65 } else { 1.0 };
            self.s.cpu_power = (self.s.cpu_power + (self.s.rng.float() - 0.5) * 0.9 * tighten).clamp(6.5, 24.5);
            self.s.cpu_elev_deg = (self.s.cpu_elev_deg + (self.s.rng.float() - 0.5) * 3.4 * tighten).clamp(24.0, 62.0);
        }
        self.s.cpu_draw_t = 0.0;
    }

    fn tick_leaves(&mut self, dt_s: f32) {
        let w = self.s.wind;
        if w.abs() > 0.04 && self.s.rng.float() < dt_s * (1.8 + w.abs() * 5.0) {
            if let Some(slot) = self.leaves.iter_mut().find(|l| !l.active) {
                let view_left = self.s.cam_x - 20.0;
                *slot = LeafMote {
                    x: if w > 0.0 { view_left } else { view_left + STAGE_W + 40.0 },
                    y: 70.0 + self.s.rng.float() * 185.0,
                    rot: self.s.rng.float() * core::f32::consts::TAU,
                    phase: self.s.rng.float() * core::f32::consts::TAU,
                    life: 2.2 + self.s.rng.float() * 1.4,
                    active: true,
                };
            }
        }
        for l in &mut self.leaves {
            if !l.active {
                continue;
            }
            l.life -= dt_s;
            if l.life <= 0.0 {
                l.active = false;
                continue;
            }
            l.phase += dt_s * 4.5;
            l.x += w * 220.0 * dt_s;
            l.y += (l.phase.sin() * 18.0 + 6.0) * dt_s;
            l.rot += w * 7.5 * dt_s;
        }
    }

    fn draw_world_scenery(&self, s: &mut Screen, vx0: f32, vx1: f32) {
        let world_left = vx0 + self.s.cam_x - 40.0;
        let world_right = vx1 + self.s.cam_x + 40.0;

        // Parallax clouds (0.22x camera scroll)
        let cloud_cam = self.s.cam_x * 0.22;
        let first_cloud = ((vx0 + cloud_cam - 160.0) / 170.0).floor() as i32;
        let last_cloud = ((vx1 + cloud_cam + 160.0) / 170.0).ceil() as i32;
        for ci in first_cloud..=last_cloud {
            let h = hash(0xC10D, &ci.to_le_bytes());
            let cx = ci as f32 * 170.0 + ((h & 63) as f32) + self.s.cam_x * 0.78;
            let cy = 44.0 + ((h >> 6) & 63) as f32 * 0.85;
            let scale = 0.8 + ((h >> 12) & 15) as f32 * 0.03;
            s.ellipse(cx, cy, 24.0 * scale, 10.0 * scale, C_CLOUD, 0.72);
            s.ellipse(cx - 14.0 * scale, cy + 3.0 * scale, 15.0 * scale, 7.5 * scale, C_CLOUD, 0.65);
            s.ellipse(cx + 15.0 * scale, cy + 3.5 * scale, 14.0 * scale, 7.0 * scale, C_CLOUD, 0.65);
        }

        // Far rolling mesas & ridges (0.35x scroll)
        let hill_step = 110.0;
        let h_start = ((world_left * 0.35) / hill_step).floor() as i32 - 2;
        let h_end = ((world_right * 0.35) / hill_step).ceil() as i32 + 2;
        for hi in h_start..=h_end {
            let h = hash(0x4111, &hi.to_le_bytes());
            let wx = hi as f32 * hill_step + self.s.cam_x * 0.65;
            let peak_h = 34.0 + ((h & 31) as f32) * 1.4;
            let rx = 74.0 + ((h >> 5) & 15) as f32 * 2.2;
            s.ellipse(wx, GROUND_Y + 4.0, rx, peak_h, C_HILL_FAR, 0.55);
            if h & 1 != 0 {
                s.ellipse(wx + 24.0, GROUND_Y + 5.0, rx * 0.75, peak_h * 0.72, C_HILL_MESA, 0.42);
            }
        }

        // Mid-ground sage hills & silhouettes (0.68x scroll)
        let mid_step = 95.0;
        let m_start = ((world_left * 0.68) / mid_step).floor() as i32 - 2;
        let m_end = ((world_right * 0.68) / mid_step).ceil() as i32 + 2;
        for mi in m_start..=m_end {
            let h = hash(0x7331, &mi.to_le_bytes());
            let wx = mi as f32 * mid_step + self.s.cam_x * 0.32;
            let peak_h = 18.0 + ((h & 15) as f32) * 1.2;
            s.ellipse(wx, GROUND_Y + 3.0, 62.0, peak_h, C_HILL_MID, 0.78);
            if h & 3 == 0 {
                let tx = wx + 18.0;
                let ty = GROUND_Y - peak_h * 0.45;
                s.line(tx, ty + 6.0, tx, ty - 11.0, 1.2, C_WOOD, 0.75);
                s.tri((tx - 8.0, ty - 3.0), (tx, ty - 21.0), (tx + 8.0, ty - 3.0), C_PINE, 0.85);
            }
        }

        // Ground meadow + earth strata
        let gw = (world_right - world_left).max(500.0);
        s.rect_grad(world_left, GROUND_Y, gw, 12.0, 0.0, C_GRASS_TOP, C_GRASS_DARK, 1.0);
        s.rect_grad(world_left, GROUND_Y + 11.0, gw, 26.0, 0.0, C_SAND_TOP, C_EARTH_MID, 1.0);
        s.rect_grad(world_left, GROUND_Y + 36.0, gw, 240.0, 0.0, C_EARTH_MID, C_EARTH_DEEP, 1.0);
        s.line(world_left, GROUND_Y, world_right, GROUND_Y, 1.0, C_GRASS_EDGE, 0.95);

        // Grass tufts & range distance markers
        let m_first = ((world_left - PLAYER_X) / 100.0).floor() as i32;
        let m_last = ((world_right - PLAYER_X) / 100.0).ceil() as i32;
        for step in m_first..=m_last {
            let mx = PLAYER_X + step as f32 * 100.0;
            // Small grass blades
            for k in -1..=1 {
                let gx = mx + k as f32 * 14.0;
                s.line(gx, GROUND_Y, gx - 2.0, GROUND_Y - 4.0, 0.7, C_GRASS_TOP, 0.9);
                s.line(gx + 3.0, GROUND_Y, gx + 5.0, GROUND_Y - 3.5, 0.7, C_GRASS_EDGE, 0.85);
            }
            // Distance posts every 200 px ahead of player
            if step > 0 && step % 2 == 0 {
                s.line(mx, GROUND_Y, mx, GROUND_Y - 12.0, 1.1, C_WOOD, 0.85);
                s.rect(mx - 11.0, GROUND_Y - 19.0, 22.0, 9.0, 2.0, C_SAND_TOP, 0.92);
                s.rect_outline(mx - 11.0, GROUND_Y - 19.0, 22.0, 9.0, 2.0, 0.5, C_WOOD, 0.8);
                let label = format!("{}m", step * 10);
                s.text_c(&label, mx, GROUND_Y - 14.5, 6.8, C_WOOD, 0.95);
            }
        }

        // Ground blood spatters
        for sp in &self.s.splats {
            if sp.active != 0 {
                s.ellipse(sp.x, GROUND_Y + 2.0, sp.r, sp.r * 0.35, C_BLOOD_DARK, 0.82);
            }
        }
    }

    fn draw_arrow_shape(&self, s: &mut Screen, x: f32, y: f32, rot: f32, alpha: f32) {
        let xf = Transform::trs(x, y, rot, 1.0, 1.0);
        // Shaft
        let (a, b) = (xf.apply(-13.0, 0.0), xf.apply(10.0, 0.0));
        s.line(a.0, a.1, b.0, b.1, 1.0, C_WOOD_LIGHT, alpha);
        // Broadhead steel tip
        let tip0 = xf.apply(15.0, 0.0);
        let tip1 = xf.apply(8.5, -2.5);
        let tip2 = xf.apply(8.5, 2.5);
        s.tri(tip0, tip1, tip2, C_STEEL, alpha);
        // Fletching feathers
        let f_top = [xf.apply(-10.0, 0.0), xf.apply(-15.5, -3.2), xf.apply(-13.0, 0.0)];
        let f_bot = [xf.apply(-10.0, 0.0), xf.apply(-15.5, 3.2), xf.apply(-13.0, 0.0)];
        s.tri(f_top[0], f_top[1], f_top[2], C_BLOOD, alpha);
        s.tri(f_bot[0], f_bot[1], f_bot[2], C_WHITE, alpha);
    }

    fn draw_stuck_arrows(&self, s: &mut Screen) {
        for a in &self.s.stuck {
            if a.active == 0 {
                continue;
            }
            match a.target {
                STUCK_GROUND => {
                    // Draw embedded with tip at (a.x, GROUND_Y)
                    let cx = a.x - a.rot.cos() * 10.0;
                    let cy = a.y - a.rot.sin() * 10.0;
                    self.draw_arrow_shape(s, cx, cy, a.rot, 0.96);
                }
                STUCK_PLAYER => {
                    let xf = self.archer_slump_xf(PLAYER_X, 1.0, self.s.player_hp == 0, self.s.player_flinch);
                    let p = xf.apply(a.x, a.y);
                    let cx = p.0 - a.rot.cos() * 8.0;
                    let cy = p.1 - a.rot.sin() * 8.0;
                    self.draw_arrow_shape(s, cx, cy, a.rot, 0.98);
                }
                STUCK_ENEMY => {
                    if self.is_practice() {
                        let cx = self.s.target_x + a.x - a.rot.cos() * 9.0;
                        let cy = self.s.target_y + a.y - a.rot.sin() * 9.0;
                        self.draw_arrow_shape(s, cx, cy, a.rot, 0.98);
                    } else {
                        let xf = self.archer_slump_xf(self.s.enemy_x, -1.0, self.s.enemy_hp == 0, self.s.enemy_flinch);
                        let p = xf.apply(a.x, a.y);
                        let cx = p.0 - a.rot.cos() * 8.0;
                        let cy = p.1 - a.rot.sin() * 8.0;
                        self.draw_arrow_shape(s, cx, cy, a.rot, 0.98);
                    }
                }
                _ => {}
            }
        }
    }

    fn archer_slump_xf(&self, base_x: f32, facing: f32, dead: bool, flinch: f32) -> Transform {
        if dead {
            let ang = -facing * 1.38 * tween::out_bounce(self.s.slump_t);
            Transform::trs(base_x, GROUND_Y, ang, 1.0, 1.0)
        } else {
            let ang = -facing * 0.14 * flinch;
            Transform::trs(base_x - facing * 3.0 * flinch, GROUND_Y, ang, 1.0, 1.0)
        }
    }

    fn draw_archer(
        &self,
        s: &mut Screen,
        base_x: f32,
        facing: f32,
        team_col: u32,
        team_hi: u32,
        hp: u32,
        flinch: f32,
        aim_rad: f32,
        draw_frac: f32,
        show_nocked: bool,
    ) {
        let dead = hp == 0;
        let xf = self.archer_slump_xf(base_x, facing, dead, flinch);

        // Ground shadow
        s.ellipse(base_x, GROUND_Y + 1.5, if dead { 22.0 } else { 14.0 }, 3.8, C_INK, 0.30);

        // Quiver strapped behind shoulder
        let q_top = xf.apply(-facing * 8.0, ARCHER_SHOULDER_Y - GROUND_Y - 1.0);
        let q_bot = xf.apply(-facing * 2.0, ARCHER_HIP_Y - GROUND_Y - 4.0);
        s.line(q_top.0, q_top.1, q_bot.0, q_bot.1, 2.8, C_WOOD, 1.0);
        for k in 0..3 {
            let f0 = xf.apply(-facing * (9.5 + k as f32 * 1.4), ARCHER_SHOULDER_Y - GROUND_Y - 5.5 + k as f32 * 1.2);
            s.disc(f0.0, f0.1, 1.4, C_BLOOD, 0.95);
        }

        // Legs & boots
        let hip = xf.apply(0.0, ARCHER_HIP_Y - GROUND_Y);
        let foot_l = xf.apply(-7.0, 0.0);
        let foot_r = xf.apply(7.0, 0.0);
        s.line(hip.0, hip.1, foot_l.0, foot_l.1, 2.3, C_EARTH_MID, 1.0);
        s.line(hip.0, hip.1, foot_r.0, foot_r.1, 2.3, C_EARTH_MID, 1.0);
        s.disc(foot_l.0, foot_l.1, 2.4, C_INK, 0.95);
        s.disc(foot_r.0, foot_r.1, 2.4, C_INK, 0.95);

        // Torso tunic & belt
        let torso_poly = [
            (-5.8, ARCHER_SHOULDER_Y - GROUND_Y - 3.0),
            (5.8, ARCHER_SHOULDER_Y - GROUND_Y - 3.0),
            (6.5, ARCHER_HIP_Y - GROUND_Y),
            (-6.5, ARCHER_HIP_Y - GROUND_Y),
        ];
        s.fill_poly_xf(&torso_poly, &xf, team_col, 1.0);
        s.polyline_xf(&torso_poly, true, &xf, 0.55, C_INK, 0.75);
        let belt_a = xf.apply(-6.2, ARCHER_HIP_Y - GROUND_Y - 3.0);
        let belt_b = xf.apply(6.2, ARCHER_HIP_Y - GROUND_Y - 3.0);
        s.line(belt_a.0, belt_a.1, belt_b.0, belt_b.1, 1.4, C_WOOD, 1.0);
        let buckle = xf.apply(facing * 1.5, ARCHER_HIP_Y - GROUND_Y - 3.0);
        s.disc(buckle.0, buckle.1, 1.6, C_GOLD, 1.0);

        // Head + headband + wind-fluttering ribbon tails
        let head = xf.apply(0.0, ARCHER_HEAD_Y - GROUND_Y);
        s.disc(head.0, head.1, HEAD_R, C_SKIN, 1.0);
        s.ring(head.0, head.1, HEAD_R, 0.85, C_INK, 0.75);
        // Headband across forehead
        let hb_a = xf.apply(-HEAD_R + 0.8, ARCHER_HEAD_Y - GROUND_Y - 3.2);
        let hb_b = xf.apply(HEAD_R - 0.8, ARCHER_HEAD_Y - GROUND_Y - 3.2);
        s.line(hb_a.0, hb_a.1, hb_b.0, hb_b.1, 2.0, team_col, 1.0);
        // Wind-fluttering headband tails
        let tail_base = xf.apply(-facing * (HEAD_R - 1.0), ARCHER_HEAD_Y - GROUND_Y - 3.2);
        let wind_bias = self.s.wind * 26.0 - facing * 9.0;
        let flutter = (self.banner_phase * (1.2 + self.s.wind.abs() * 3.0)).sin() * 2.5;
        s.line(tail_base.0, tail_base.1, tail_base.0 + wind_bias, tail_base.1 + 3.0 + flutter, 1.1, team_hi, 0.9);

        // Eyes
        let eye = xf.apply(facing * 4.5, ARCHER_HEAD_Y - GROUND_Y + 0.2);
        if dead {
            s.line(eye.0 - 1.6, eye.1 - 1.6, eye.0 + 1.6, eye.1 + 1.6, 0.65, C_INK, 1.0);
            s.line(eye.0 - 1.6, eye.1 + 1.6, eye.0 + 1.6, eye.1 - 1.6, 0.65, C_INK, 1.0);
        } else {
            s.disc(eye.0, eye.1, 1.5, C_INK, 1.0);
        }

        // Bow & arms
        let shoulder = xf.apply(facing * 2.0, ARCHER_SHOULDER_Y - GROUND_Y + 1.0);
        let bow_rot = if dead { aim_rad + facing * 0.4 } else { aim_rad };
        let bow_xf = Transform::trs(shoulder.0, shoulder.1, bow_rot, 1.0, 1.0);

        let pull = draw_frac.clamp(0.0, 1.0) * 10.5;
        let bow_grip = bow_xf.apply(12.0, 0.0);
        let tip_top = bow_xf.apply(5.5 - pull * 0.12, -16.5);
        let tip_bot = bow_xf.apply(5.5 - pull * 0.12, 16.5);
        let ctrl_bow = bow_xf.apply(17.5, 0.0);
        let nock = bow_xf.apply(5.0 - pull, 0.0);

        // Bow arm reaching to grip
        s.line(shoulder.0, shoulder.1, bow_grip.0, bow_grip.1, 1.9, C_SKIN_SHADE, 1.0);
        // Drawing arm pulling bowstring
        s.line(shoulder.0, shoulder.1 + 1.0, nock.0, nock.1, 1.8, C_SKIN, 1.0);

        // Bowstring
        s.line(tip_top.0, tip_top.1, nock.0, nock.1, 0.55, C_WHITE, 0.9);
        s.line(nock.0, nock.1, tip_bot.0, tip_bot.1, 0.55, C_WHITE, 0.9);

        // Recurve wooden bow arc
        s.quad_bezier(tip_top, ctrl_bow, tip_bot, 1.45, C_WOOD, 1.0);
        s.quad_bezier(tip_top, ctrl_bow, tip_bot, 0.65, C_WOOD_LIGHT, 0.75);

        // Nocked arrow during aim/draw
        if show_nocked && !dead {
            let arrow_c = bow_xf.apply(14.5 - pull, 0.0);
            self.draw_arrow_shape(s, arrow_c.0, arrow_c.1, bow_rot, 1.0);
        }
    }

    fn draw_practice_target(&self, s: &mut Screen) {
        let (tx, ty) = (self.s.target_x, self.s.target_y);
        // Shadow on ground
        s.ellipse(tx, GROUND_Y + 2.0, 18.0, 4.5, C_INK, 0.28);

        if self.s.target_amp_x == 0.0 && self.s.target_amp_y == 0.0 {
            // Classic wooden tripod stand
            s.line(tx - 6.0, ty + 10.0, tx - 16.0, GROUND_Y, 1.8, C_WOOD, 1.0);
            s.line(tx + 4.0, ty + 10.0, tx + 15.0, GROUND_Y, 1.8, C_WOOD, 1.0);
            s.line(tx + 8.0, ty + 14.0, tx + 22.0, GROUND_Y, 1.4, C_WOOD_LIGHT, 0.9);
        } else {
            // Overhead gantry / trolley wire for moving range targets
            let rail_y = 128.0;
            s.line(self.s.target_base_x - 85.0, rail_y, self.s.target_base_x + 85.0, rail_y, 1.1, C_STEEL, 0.75);
            s.line(self.s.target_base_x - 85.0, rail_y, self.s.target_base_x - 85.0, GROUND_Y, 1.5, C_WOOD, 0.85);
            s.line(self.s.target_base_x + 85.0, rail_y, self.s.target_base_x + 85.0, GROUND_Y, 1.5, C_WOOD, 0.85);
            s.line(tx, rail_y, tx, ty - TARGET_RY + 2.0, 0.8, C_STEEL, 0.85);
            s.rect(tx - 5.0, rail_y - 3.0, 10.0, 6.0, 2.0, C_WOOD, 1.0);
        }

        // Target backing thickness & concentric bullseye rings
        s.ellipse(tx + 3.0, ty, TARGET_RX, TARGET_RY, C_WOOD, 1.0);
        s.ellipse(tx, ty, TARGET_RX, TARGET_RY, C_WHITE, 1.0);
        s.ellipse(tx, ty, TARGET_RX * 0.82, TARGET_RY * 0.82, C_INK, 0.92);
        s.ellipse(tx, ty, TARGET_RX * 0.64, TARGET_RY * 0.64, C_PLAYER_BLUE, 1.0);
        s.ellipse(tx, ty, TARGET_RX * 0.45, TARGET_RY * 0.45, C_BLOOD, 1.0);
        s.ellipse(tx, ty, TARGET_RX * 0.24, TARGET_RY * 0.24, C_GOLD, 1.0);
    }

    fn draw_aim_guide_world(&self, s: &mut Screen) {
        if self.s.phase != PHASE_PLAYER_AIM || self.s.over != 0 {
            return;
        }
        let rad = -self.s.aim_angle_deg.to_radians();
        let shoulder_x = PLAYER_X + 3.0;
        let shoulder_y = ARCHER_SHOULDER_Y + 2.0;

        // Subtle memory ghost ray for last shot angle
        if self.s.last_shot_valid != 0 {
            let lrad = -self.s.last_angle_deg.to_radians();
            for step in 1..=5 {
                let d = 26.0 + step as f32 * 14.0;
                s.disc(shoulder_x + lrad.cos() * d, shoulder_y + lrad.sin() * d, 1.3, C_GOLD, 0.42);
            }
        }

        if self.s.dragging != 0 || self.s.key_charging != 0 {
            let pow_frac = (self.s.aim_power / MAX_POWER).clamp(0.0, 1.0);
            let guide_len = 28.0 + pow_frac * 58.0;
            for step in 1..=6 {
                let d = 24.0 + (guide_len - 24.0) * (step as f32 / 6.0);
                let a = (0.9 - step as f32 * 0.11).clamp(0.18, 0.9);
                s.disc(shoulder_x + rad.cos() * d, shoulder_y + rad.sin() * d, 1.8, C_WHITE, a);
            }
        }
    }

    fn draw_drag_overlay(&self, s: &mut Screen) {
        if self.s.phase != PHASE_PLAYER_AIM || self.s.over != 0 {
            return;
        }
        let show_readout = self.s.dragging != 0 || self.s.key_charging != 0;
        if !show_readout {
            return;
        }

        let (vx0, vy0, vx1, vy1) = s.visible();
        let pow_pct = (self.s.aim_power * 4.0).round().clamp(0.0, 100.0) as i32;
        let ang_disp = self.s.aim_angle_deg.round() as i32;

        let (rx, ry) = if self.s.dragging != 0 {
            let ax = self.s.drag_start_x;
            let ay = self.s.drag_start_y;
            let cx = self.s.drag_cur_x;
            let cy = self.s.drag_cur_y;
            s.ring(ax, ay, 7.0, 1.2, C_WHITE, 0.78);
            s.disc(ax, ay, 2.2, C_GOLD, 0.9);
            s.line(ax, ay, cx, cy, 1.15, C_GOLD, 0.85);
            s.disc(cx, cy, 3.2, C_WHITE, 0.9);
            (cx, cy - 22.0)
        } else {
            // Beside bow when charging with SPACE / A
            (PLAYER_X - self.s.cam_x + 48.0, ARCHER_SHOULDER_Y - self.s.cam_y - 34.0)
        };

        let box_w = 88.0;
        let box_h = 30.0;
        let bx = (rx - box_w * 0.5).clamp(vx0 + 6.0, vx1 - box_w - 6.0);
        let by = (ry - box_h * 0.5).clamp(vy0 + 58.0, vy1 - box_h - 6.0);
        s.rect(bx, by, box_w, box_h, 5.0, C_HUD_BG, 0.86);
        s.rect_outline(bx, by, box_w, box_h, 5.0, 0.75, C_GOLD, 0.85);
        let ang_s = format!("Angle: {ang_disp}");
        let pow_s = format!("Power: {pow_pct}%");
        let aw = s.text_width(&ang_s, 8.2);
        let ax_txt = bx + (box_w - 3.5) * 0.5;
        s.text_c(&ang_s, ax_txt, by + 9.5, 8.2, C_WHITE, 1.0);
        s.ring(ax_txt + aw * 0.5 + 2.2, by + 6.7, 1.45, 0.52, C_WHITE, 1.0);
        s.text_c(&pow_s, bx + box_w * 0.5, by + 21.0, 8.2, C_GOLD, 1.0);
    }

    fn draw_wind_indicator(&self, s: &mut Screen, x: f32, y: f32, w: f32, h: f32) {
        s.rect(x, y, w, h, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(x, y, w, h, 6.0, 0.85, C_HUD_LINE, 0.85);
        let cx = x + w * 0.5;
        let w_abs = self.s.wind.abs();
        let wind_mph = (w_abs * 100.0).round() as i32;
        if wind_mph < 2 {
            s.text_c("WIND CALM", cx, y + h * 0.5, 8.6, C_OK_GREEN, 1.0);
            return;
        }
        let label = format!("WIND {wind_mph}");
        s.text_c(&label, cx, y + 8.5, 7.6, C_WHITE, 0.95);

        let dir = self.s.wind.signum();
        let len = (10.0 + (w_abs / MAX_WIND) * 24.0) * dir;
        let ay = y + 21.0;
        let ax0 = cx - len * 0.5;
        let ax1 = cx + len * 0.5;
        let col = if w_abs > 0.32 { C_GOLD } else { C_SKY_MID };
        s.line(ax0, ay, ax1, ay, 1.35, col, 1.0);
        s.tri((ax1 + dir * 4.5, ay), (ax1 - dir * 1.5, ay - 3.6), (ax1 - dir * 1.5, ay + 3.6), col, 1.0);
    }

    fn draw_hp_pill(&self, s: &mut Screen, x: f32, y: f32, w: f32, h: f32, label: &str, hp: u32, col: u32) {
        s.rect(x, y, w, h, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(x, y, w, h, 6.0, 0.85, C_HUD_LINE, 0.85);
        s.text(label, x + 7.0, y + 9.0, 7.8, C_WHITE, 0.95);
        let hp_str = format!("{hp}");
        s.text_r(&hp_str, x + w - 7.0, y + 9.0, 8.2, col, 1.0);

        let bx = x + 7.0;
        let by = y + 17.0;
        let bw = w - 14.0;
        let bh = 7.5;
        s.rect(bx, by, bw, bh, 3.0, C_INK, 0.72);
        let frac = (hp as f32 / MAX_HP as f32).clamp(0.0, 1.0);
        if frac > 0.0 {
            let fill_w = (bw * frac).max(3.0);
            s.rect_grad_h(bx, by, fill_w, bh, 3.0, col, mix(C_WHITE, col, 0.25), 1.0);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top-left Player HP
        let p_col = if self.s.player_hp > 50 {
            C_OK_GREEN
        } else if self.s.player_hp > 25 {
            C_GOLD
        } else {
            C_CPU_LIGHT
        };
        self.draw_hp_pill(s, 8.0, 6.0, 120.0, 29.0, "YOU", self.s.player_hp, p_col);

        // Top-center Wind indicator
        self.draw_wind_indicator(s, 134.0, 6.0, 102.0, 29.0);

        // Top-right Enemy HP or Practice target progress
        if self.is_practice() {
            s.rect(242.0, 6.0, 118.0, 29.0, 6.0, C_HUD_BG, 0.84);
            s.rect_outline(242.0, 6.0, 118.0, 29.0, 6.0, 0.85, C_HUD_LINE, 0.85);
            let tgt_s = format!("TGT {}/{}", self.s.targets_cleared, PRACTICE_TARGETS);
            let arr_s = format!("ARR {}", self.s.arrows_left);
            s.text(&tgt_s, 250.0, 14.5, 8.0, C_GOLD, 1.0);
            s.text_r(&arr_s, 352.0, 14.5, 8.0, C_WHITE, 1.0);
            let frac = (self.s.targets_cleared as f32 / PRACTICE_TARGETS as f32).clamp(0.0, 1.0);
            s.rect(250.0, 22.0, 102.0, 6.5, 3.0, C_INK, 0.72);
            if frac > 0.0 {
                s.rect(250.0, 22.0, (102.0 * frac).max(3.0), 6.5, 3.0, C_OK_GREEN, 1.0);
            }
        } else {
            self.draw_hp_pill(s, 242.0, 6.0, 118.0, 29.0, "CPU", self.s.enemy_hp, C_CPU_LIGHT);
        }

        // Top-right Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Secondary telemetry bar: Distance, Last Shot memory, Hits/Shots, Turn badge
        let dist_m = ((self.foe_x() - PLAYER_X).max(0.0) / 10.0).round() as i32;
        s.rect(8.0, 39.0, 286.0, 18.0, 4.5, C_HUD_BG, 0.76);
        s.rect_outline(8.0, 39.0, 286.0, 18.0, 4.5, 0.65, C_HUD_LINE, 0.65);

        let dist_s = format!("DIST {dist_m}m");
        s.text(&dist_s, 15.0, 48.0, 7.8, C_SKY_MID, 1.0);
        if self.s.last_shot_valid != 0 {
            let la = self.s.last_angle_deg.round() as i32;
            let lp = self.s.last_power_pct.round() as i32;
            let last_s = format!("LAST {la}d {lp}%");
            s.text(&last_s, 84.0, 48.0, 7.8, C_GOLD, 1.0);
        } else {
            let ang_s = format!("AIM {}d", self.s.aim_angle_deg.round() as i32);
            s.text(&ang_s, 84.0, 48.0, 7.8, C_GOLD, 0.95);
        }
        let stat_s = format!("HITS {}/{}", self.s.hits, self.s.shots);
        s.text_r(&stat_s, 286.0, 48.0, 7.8, C_WHITE, 0.95);

        let (turn_txt, turn_col) = if self.s.over != 0 {
            if self.s.won != 0 {
                ("VICTORY!", C_GOLD)
            } else {
                ("DEFEATED", C_CPU_LIGHT)
            }
        } else if self.s.phase == PHASE_CPU_PAN
            || self.s.phase == PHASE_CPU_AIM
            || (self.s.phase == PHASE_FLIGHT && self.s.arrow_owner == OWNER_CPU)
        {
            ("CPU TURN", C_CPU_LIGHT)
        } else if self.s.phase == PHASE_FLIGHT {
            ("IN FLIGHT", C_SKY_MID)
        } else if self.is_practice() {
            ("PRACTICE", C_OK_GREEN)
        } else {
            ("YOUR TURN", C_OK_GREEN)
        };
        s.rect(299.0, 39.0, 93.0, 18.0, 4.5, C_HUD_BG, 0.78);
        s.rect_outline(299.0, 39.0, 93.0, 18.0, 4.5, 0.7, turn_col, 0.8);
        s.text_c(turn_txt, 345.5, 48.0, 7.8, turn_col, 1.0);

        // Earth-footer prompt before player takes their first shot
        if self.s.shots == 0 && self.s.over == 0 && self.s.phase == PHASE_PLAYER_AIM {
            s.rect(34.0, 272.0, 332.0, 22.0, 6.0, C_HUD_BG, 0.84);
            s.rect_outline(34.0, 272.0, 332.0, 22.0, 6.0, 0.75, C_GOLD, 0.8);
            s.text_c("DRAG ANYWHERE TO AIM + SHOOT  /  UP/DOWN + SPACE", 200.0, 283.0, 7.8, C_WHITE, 0.98);
        }

        // Portrait extra vertical framing
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_SAND_TOP, 0.45);
            s.rect(18.0, STAGE_H + 20.0, STAGE_W - 36.0, 46.0, 8.0, C_HUD_BG, 0.82);
            s.rect_outline(18.0, STAGE_H + 20.0, STAGE_W - 36.0, 46.0, 8.0, 0.85, C_HUD_LINE, 0.75);
            let mode_lbl = if self.is_practice() { "PRACTICE RANGE" } else { "DUEL VS CPU" };
            let acc = (self.s.hits * 100) / self.s.shots.max(1);
            let bot_s = format!("SCORE {}   ACC {}%   TIME {}", self.s.score, acc, wg::clock(self.s.elapsed_ms));
            s.text_c("PULL BACK ANYWHERE TO DRAW BOW + RELEASE", STAGE_W * 0.5, STAGE_H + 34.0, 8.8, C_GOLD, 0.98);
            s.text_c(&bot_s, STAGE_W * 0.5, STAGE_H + 51.0, 8.4, C_WHITE, 0.95);
            s.text_r(mode_lbl, STAGE_W - 26.0, STAGE_H + 78.0, 7.5, C_SKY_MID, 0.8);
        }
        if vy0 < -40.0 {
            s.text_c("BOWMAN 2", STAGE_W * 0.5, -24.0, 14.0, C_WHITE, 0.9);
        }
    }
}

impl Game for Bowman {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Bowman {
            s: Save::default(),
            trail: Trail::new(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            leaves: [LeafMote::default(); MAX_LEAVES],
            hover_icon: None,
            banner_phase: 0.0,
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
        let practice = opt[0] == 1;
        let wind = if practice {
            (rng.float() - 0.5) * 0.30
        } else {
            // Authentic Bowman 2 wind range [-0.5, +0.5]
            rng.float() - 0.5
        };
        let enemy_x = 760.0 + rng.float() * 680.0;

        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng,
            best,
            wind,
            enemy_x,
            cam_x: Self::player_cam_x(),
            ..Save::default()
        };
        if practice {
            self.spawn_practice_target(0);
        }
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.leaves = [LeafMote::default(); MAX_LEAVES];
        self.hover_icon = None;
        self.banner_phase = 0.0;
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
        self.banner_phase = (self.banner_phase + dt_s * 5.2) % core::f32::consts::TAU;
        self.tick_leaves(dt_s);

        if self.s.player_flinch > 0.0 {
            self.s.player_flinch = (self.s.player_flinch - dt_s * 3.8).max(0.0);
        }
        if self.s.enemy_flinch > 0.0 {
            self.s.enemy_flinch = (self.s.enemy_flinch - dt_s * 3.8).max(0.0);
        }

        if self.s.over != 0 {
            self.s.slump_t = (self.s.slump_t + dt_s * 1.9).min(1.0);
            self.s.dragging = 0;
            self.s.key_charging = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        // Animate moving practice targets on rounds 3..5
        if self.is_practice() && (self.s.target_amp_x > 0.0 || self.s.target_amp_y > 0.0) {
            self.s.target_phase = (self.s.target_phase + dt_s * 1.85) % core::f32::consts::TAU;
            self.s.target_x = self.s.target_base_x + self.s.target_phase.cos() * self.s.target_amp_x;
            self.s.target_y = self.s.target_base_y + (self.s.target_phase * 1.3).sin() * self.s.target_amp_y;
        }

        let mut events = 0u32;

        match self.s.phase {
            PHASE_PLAYER_AIM => {
                self.s.cam_x = tween::damp(self.s.cam_x, Self::player_cam_x(), 8.5, dt_ms);
                self.s.cam_y = tween::damp(self.s.cam_y, 0.0, 8.5, dt_ms);

                if self.s.dragging == 0 {
                    if input.held & wg::UP != 0 {
                        self.s.aim_angle_deg = (self.s.aim_angle_deg + AIM_DEG_PER_SEC * dt_s).clamp(-25.0, 88.0);
                    }
                    if input.held & wg::DOWN != 0 {
                        self.s.aim_angle_deg = (self.s.aim_angle_deg - AIM_DEG_PER_SEC * dt_s).clamp(-25.0, 88.0);
                    }
                    if input.held & wg::LEFT != 0 && self.s.key_charging == 0 {
                        self.s.aim_power = (self.s.aim_power - KEY_POWER_PER_SEC * 0.7 * dt_s).clamp(2.5, MAX_POWER);
                    }
                    if input.held & wg::RIGHT != 0 && self.s.key_charging == 0 {
                        self.s.aim_power = (self.s.aim_power + KEY_POWER_PER_SEC * 0.7 * dt_s).clamp(2.5, MAX_POWER);
                    }

                    if input.held & wg::A != 0 {
                        if self.s.key_charging == 0 {
                            self.s.key_charging = 1;
                            self.s.aim_power = 2.5;
                        } else {
                            self.s.aim_power = (self.s.aim_power + KEY_POWER_PER_SEC * dt_s).min(MAX_POWER);
                        }
                    } else if self.s.key_charging != 0 {
                        self.s.key_charging = 0;
                        self.launch_arrow(OWNER_PLAYER, self.s.aim_angle_deg, self.s.aim_power);
                        events |= wg::EV_BLIP;
                    }
                }
            }
            PHASE_FLIGHT => {
                if self.s.arrow_active != 0 {
                    let total_f = (dt_ms as f32 / 1000.0) * FLASH_FPS;
                    let substeps = ((dt_ms + 2) / 3).max(4);
                    let sf = total_f / substeps as f32;
                    for _ in 0..substeps {
                        let (hit, ev) = self.step_arrow_substep(sf);
                        events |= ev;
                        self.trail.push(self.s.arrow_x, self.s.arrow_y, 3.5);
                        if hit {
                            break;
                        }
                    }
                    if self.s.arrow_active != 0 {
                        let target_cx =
                            (self.s.arrow_x - STAGE_W * 0.5).clamp(Self::player_cam_x(), self.foe_cam_x() + 120.0);
                        let target_cy = (self.s.arrow_y - 95.0).min(0.0) * 0.85;
                        self.s.cam_x = tween::damp(self.s.cam_x, target_cx, 12.0, dt_ms);
                        self.s.cam_y = tween::damp(self.s.cam_y, target_cy, 10.0, dt_ms);
                    }
                }
            }
            PHASE_IMPACT_PAUSE => {
                self.s.cam_y = tween::damp(self.s.cam_y, 0.0, 9.0, dt_ms);
                self.s.phase_timer_s -= dt_s;
                if self.s.phase_timer_s <= 0.0 {
                    if self.is_practice() {
                        // Advance to next practice target if current target has a hit arrow stuck in it
                        let cleared_just_now = self.s.stuck.iter().any(|a| a.active != 0 && a.target == STUCK_ENEMY);
                        if cleared_just_now {
                            let idx = self.s.targets_cleared;
                            self.spawn_practice_target(idx);
                        }
                        self.s.turn_owner = OWNER_PLAYER;
                        self.s.phase = PHASE_PLAYER_AIM;
                    } else if self.s.arrow_owner == OWNER_PLAYER {
                        self.s.turn_owner = OWNER_CPU;
                        self.s.phase = PHASE_CPU_PAN;
                        self.s.phase_timer_s = 0.55;
                        self.plan_cpu_shot();
                    } else {
                        self.s.turn_owner = OWNER_PLAYER;
                        self.s.phase = PHASE_PLAYER_AIM;
                    }
                }
            }
            PHASE_CPU_PAN => {
                self.s.cam_x = tween::damp(self.s.cam_x, self.foe_cam_x(), 8.5, dt_ms);
                self.s.cam_y = tween::damp(self.s.cam_y, 0.0, 8.5, dt_ms);
                self.s.phase_timer_s -= dt_s;
                if self.s.phase_timer_s <= 0.0 || (self.s.cam_x - self.foe_cam_x()).abs() < 12.0 {
                    self.s.phase = PHASE_CPU_AIM;
                    self.s.cpu_draw_t = 0.0;
                }
            }
            PHASE_CPU_AIM => {
                self.s.cam_x = tween::damp(self.s.cam_x, self.foe_cam_x(), 10.0, dt_ms);
                self.s.cpu_draw_t = (self.s.cpu_draw_t + dt_s / 0.85).min(1.0);
                if self.s.cpu_draw_t >= 1.0 {
                    self.launch_arrow(OWNER_CPU, self.s.cpu_elev_deg, self.s.cpu_power);
                    events |= wg::EV_BLIP;
                }
            }
            _ => {}
        }

        if self.s.over != 0 && self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            events |= wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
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
            if self.s.over == 0 && self.s.phase == PHASE_PLAYER_AIM && self.s.key_charging == 0 {
                self.s.dragging = 1;
                self.s.drag_start_x = p.x;
                self.s.drag_start_y = p.y;
                self.s.drag_cur_x = p.x;
                self.s.drag_cur_y = p.y;
            }
        }

        if self.s.dragging != 0 {
            if p.inside {
                self.s.drag_cur_x = p.x;
                self.s.drag_cur_y = p.y;
                self.update_drag_from_pointer();
            }
            if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
                self.s.dragging = 0;
                let dist = (self.s.drag_cur_x - self.s.drag_start_x).hypot(self.s.drag_cur_y - self.s.drag_start_y);
                if dist >= 4.0 && self.s.over == 0 && self.s.phase == PHASE_PLAYER_AIM && self.s.aim_power >= 1.0 {
                    self.launch_arrow(OWNER_PLAYER, self.s.aim_angle_deg, self.s.aim_power);
                    return wg::EV_BLIP;
                }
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
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let bw = bx1 - bx0;
            // Sky gradient & lower earth fill
            let sky_top = if self.is_practice() { hex(0x5280f5) } else { C_SKY_TOP };
            let sky_h = (GROUND_Y - by0).max(20.0);
            s.rect_grad(bx0, by0, bw, sky_h, 0.0, sky_top, C_SKY_HORIZ, 1.0);
            if by1 > GROUND_Y {
                s.rect_grad(bx0, GROUND_Y, bw, by1 - GROUND_Y, 0.0, C_EARTH_MID, C_EARTH_DEEP, 1.0);
            }
            // Warm sun disk
            let sun_x = STAGE_W * 0.66;
            let sun_y = 66.0;
            s.disc_grad(sun_x, sun_y, 38.0, C_SUN, C_SKY_MID, 0.65, 0.0);
            s.disc(sun_x, sun_y, 17.0, C_SUN, 0.92);
        });

        let (sox, soy) = self.shake.offset();
        let (vx0, _, vx1, _) = s.visible();

        s.with_offset(-self.s.cam_x + sox, -self.s.cam_y + soy, |s| {
            self.draw_world_scenery(s, vx0, vx1);

            // Player archer
            let player_draw = if self.s.phase == PHASE_PLAYER_AIM && (self.s.dragging != 0 || self.s.key_charging != 0)
            {
                (self.s.aim_power / MAX_POWER).clamp(0.0, 1.0)
            } else {
                0.08
            };
            let player_show_nock = self.s.phase == PHASE_PLAYER_AIM;
            self.draw_archer(
                s,
                PLAYER_X,
                1.0,
                C_PLAYER_BLUE,
                C_PLAYER_LIGHT,
                self.s.player_hp,
                self.s.player_flinch,
                -self.s.aim_angle_deg.to_radians(),
                player_draw,
                player_show_nock,
            );

            // Opponent (CPU archer or Practice target)
            if self.is_practice() {
                self.draw_practice_target(s);
            } else {
                let cpu_draw = if self.s.phase == PHASE_CPU_AIM {
                    self.s.cpu_draw_t * (self.s.cpu_power / MAX_POWER)
                } else {
                    0.08
                };
                let cpu_rad = PI + self.s.cpu_elev_deg.to_radians();
                self.draw_archer(
                    s,
                    self.s.enemy_x,
                    -1.0,
                    C_CPU_RED,
                    C_CPU_LIGHT,
                    self.s.enemy_hp,
                    self.s.enemy_flinch,
                    cpu_rad,
                    cpu_draw,
                    self.s.phase == PHASE_CPU_AIM,
                );
            }

            // Stuck arrows on ground, archers, or targets
            self.draw_stuck_arrows(s);

            // Wind-carried leaves
            for l in &self.leaves {
                if l.active {
                    let xf = Transform::trs(l.x, l.y, l.rot, 1.0, 1.0);
                    let pts = [(-3.0, 0.0), (0.0, -1.6), (3.0, 0.0), (0.0, 1.6)];
                    s.fill_poly_xf(&pts, &xf, C_LEAF, (l.life / 1.5).clamp(0.0, 0.85));
                }
            }

            // Aim ray dots
            self.draw_aim_guide_world(s);

            // Flying arrow + motion trail
            if self.s.arrow_active != 0 {
                self.trail.draw(s, 2.2, C_WHITE, 0.55);
                self.draw_arrow_shape(s, self.s.arrow_x, self.s.arrow_y, self.s.arrow_rot, 1.0);
            }

            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_drag_overlay(s);
        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase != PHASE_PLAYER_AIM
            || self.s.dragging != 0
            || self.s.key_charging != 0
            || self.s.player_flinch > 0.0
            || self.s.enemy_flinch > 0.0
            || (self.s.over != 0 && self.s.slump_t < 1.0)
            || (self.is_practice() && (self.s.target_amp_x > 0.0 || self.s.target_amp_y > 0.0))
            || self.s.wind.abs() > 0.04
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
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

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.hits as i32,
            1 => self.s.shots as i32,
            2 => ((self.s.hits * 100) / self.s.shots.max(1)) as i32,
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
            || self.s.over > 1
            || self.s.won > 1
            || self.s.phase > PHASE_GAMEOVER
            || self.s.turn_owner > OWNER_CPU
            || self.s.player_hp > MAX_HP
            || self.s.enemy_hp > MAX_HP
            || self.s.targets_cleared > PRACTICE_TARGETS
            || self.s.arrows_left > PRACTICE_ARROWS
            || self.s.hits > self.s.shots
            || self.s.last_shot_valid > 1
            || self.s.dragging > 1
            || self.s.key_charging > 1
            || self.s.arrow_active > 1
            || self.s.arrow_owner > OWNER_CPU
            || (self.s.stuck_cursor as usize) >= MAX_STUCK
            || (self.s.splat_cursor as usize) >= MAX_SPLATS
        {
            return false;
        }
        let scalars = [
            self.s.wind,
            self.s.enemy_x,
            self.s.target_x,
            self.s.target_y,
            self.s.target_base_x,
            self.s.target_base_y,
            self.s.target_amp_x,
            self.s.target_amp_y,
            self.s.target_phase,
            self.s.aim_angle_deg,
            self.s.aim_power,
            self.s.last_angle_deg,
            self.s.last_power_pct,
            self.s.drag_start_x,
            self.s.drag_start_y,
            self.s.drag_cur_x,
            self.s.drag_cur_y,
            self.s.arrow_x,
            self.s.arrow_y,
            self.s.arrow_vx,
            self.s.arrow_vy,
            self.s.arrow_rot,
            self.s.arrow_flight_frames,
            self.s.cpu_elev_deg,
            self.s.cpu_power,
            self.s.cpu_draw_t,
            self.s.cpu_last_miss_dx,
            self.s.cam_x,
            self.s.cam_y,
            self.s.phase_timer_s,
            self.s.player_flinch,
            self.s.enemy_flinch,
            self.s.slump_t,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-0.55..=0.55).contains(&self.s.wind)
            || !(400.0..=3200.0).contains(&self.s.enemy_x)
            || !(300.0..=3200.0).contains(&self.s.target_x)
            || !(40.0..=280.0).contains(&self.s.target_y)
            || !(0.0..=MAX_POWER).contains(&self.s.aim_power)
            || !(0.0..=MAX_POWER).contains(&self.s.cpu_power)
            || !(-90.0..=180.0).contains(&self.s.aim_angle_deg)
            || !(-600.0..=3800.0).contains(&self.s.cam_x)
            || !(-2000.0..=400.0).contains(&self.s.cam_y)
        {
            return false;
        }
        for a in &self.s.stuck {
            if a.active > 1
                || a.target > STUCK_ENEMY
                || a.zone > ZONE_LIMB
                || !a.x.is_finite()
                || !a.y.is_finite()
                || !a.rot.is_finite()
            {
                return false;
            }
        }
        for sp in &self.s.splats {
            if sp.active > 1 || !sp.x.is_finite() || !sp.r.is_finite() || sp.r < 0.0 || sp.r > 40.0 {
                return false;
            }
        }
        self.s.dragging = 0;
        self.s.key_charging = 0;
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.leaves = [LeafMote::default(); MAX_LEAVES];
        self.hover_icon = None;
        true
    }
}

wg::game!(Bowman);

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

    /// Computes exact ballistic power to hit `(tx, ty)` using the game's discrete substep physics.
    fn solve_shot(owner: u32, ex: f32, tx: f32, ty: f32, wind: f32, elev_deg: f32) -> f32 {
        let (sx, sy, rad) = if owner == OWNER_PLAYER {
            (PLAYER_X + 3.0, ARCHER_SHOULDER_Y + 2.0, -elev_deg.to_radians())
        } else {
            (ex - 3.0, ARCHER_SHOULDER_Y + 2.0, PI + elev_deg.to_radians())
        };
        let dt_ms = 33i32;
        let total_f = (dt_ms as f32 / 1000.0) * FLASH_FPS;
        let substeps = ((dt_ms + 2) / 3).max(4);
        let sf = total_f / substeps as f32;
        let wind_ax = wind * WIND_ACCEL_SCALE;
        let mut lo = 3.0f32;
        let mut hi = MAX_POWER;
        for _ in 0..26 {
            let pow = 0.5 * (lo + hi);
            let spd = pow * VEL_SCALE;
            let mut x = sx + rad.cos() * BOW_LAUNCH_OFFSET;
            let mut y = sy + rad.sin() * BOW_LAUNCH_OFFSET;
            let mut vx = rad.cos() * spd;
            let mut vy = rad.sin() * spd;
            let mut rot = rad;
            let mut y_at_tx = GROUND_Y + 50.0;
            for _ in 0..(250 * substeps) {
                let prev_tip_x = x + rot.cos() * 12.0;
                let prev_tip_y = y + rot.sin() * 12.0;
                vx += wind_ax * sf;
                vy += GRAVITY * sf;
                x += vx * sf;
                y += vy * sf;
                rot = vy.atan2(vx);
                let cur_tip_x = x + rot.cos() * 12.0;
                let cur_tip_y = y + rot.sin() * 12.0;
                let crossed = if owner == OWNER_PLAYER {
                    prev_tip_x <= tx && cur_tip_x >= tx
                } else {
                    prev_tip_x >= tx && cur_tip_x <= tx
                };
                if crossed {
                    let t = ((tx - prev_tip_x) / (cur_tip_x - prev_tip_x)).clamp(0.0, 1.0);
                    y_at_tx = prev_tip_y + (cur_tip_y - prev_tip_y) * t;
                    break;
                }
                if cur_tip_y > GROUND_Y + 20.0 {
                    break;
                }
            }
            if y_at_tx > ty {
                lo = pow;
            } else {
                hi = pow;
            }
        }
        0.5 * (lo + hi)
    }

    fn solve_player_shot(tx: f32, ty: f32, wind: f32, elev_deg: f32) -> f32 {
        solve_shot(OWNER_PLAYER, 0.0, tx, ty, wind, elev_deg)
    }

    fn solve_cpu_shot(ex: f32, tx: f32, ty: f32, wind: f32, elev_deg: f32) -> f32 {
        solve_shot(OWNER_CPU, ex, tx, ty, wind, elev_deg)
    }

    #[test]
    fn init_and_mode_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        assert_eq!(wg_option(1, 0), -1);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        // Switch to Practice mode
        assert_eq!(wg_option(0, 1), 1);
        assert_eq!(wg_option(0, 99), 1);
        wg_init(42);
        wg_frame(0, 16);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
    }

    #[test]
    fn drag_and_key_aim_flight_and_stats() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(17);
        wg_resize(800, 600);
        wg_frame(0, 16);

        // 1. Mouse drag aim & release (on 800x600, plan is 400x300 so pixel = 2x plan)
        wg_mouse(420, 340, 1);
        wg_frame(0, 16);
        wg_mouse(280, 440, 1); // Pull back down-left -> aims up-right
        wg_frame(0, 16);
        wg_mouse(280, 440, 0); // Release -> shoots!
        let ev = wg_frame(0, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0, "expected blip on arrow release");
        assert_eq!(wg_stat(1), 1, "player shots should increment to 1");

        // Advance until arrow lands and CPU completes turn back to player
        for _ in 0..450 {
            wg_frame(0, 33);
            if WG_GAME.get().game.s.phase == PHASE_PLAYER_AIM || wg_over() != 0 {
                break;
            }
        }
        assert!(wg_stat(1) == 1);

        if wg_over() == 0 {
            // 2. Keyboard UP + hold/release A charge
            for _ in 0..10 {
                wg_frame(wg::UP as i32, 25);
            }
            for _ in 0..18 {
                wg_frame(wg::A as i32, 25);
            }
            let ev2 = wg_frame(0, 25); // release A
            assert_ne!(ev2 & wg::EV_BLIP as i32, 0, "expected blip on key release shoot");
            assert_eq!(wg_stat(1), 2, "player shots should increment to 2");
        }
    }

    #[test]
    fn victory_and_defeat_emit_gameover_once() {
        let _g = lock_wg();
        // Test Victory in vs CPU by landing headshots using exact trajectory solver
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);
        wg_frame(0, 16);

        let mut gameover_events = 0;
        let expected_win = (wg::EV_GAMEOVER | wg::EV_WIN) as i32;

        for _attempt in 0..5 {
            if wg_over() != 0 {
                break;
            }
            // Wait until player's aim phase
            for _ in 0..350 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    gameover_events += 1;
                }
                if WG_GAME.get().game.s.phase == PHASE_PLAYER_AIM || wg_over() != 0 {
                    break;
                }
            }
            if wg_over() != 0 {
                break;
            }
            let (ex, wind) = {
                let g = &WG_GAME.get().game;
                (g.s.enemy_x, g.s.wind)
            };
            let elev = 42.0;
            let pow = solve_player_shot(ex, ARCHER_HEAD_Y, wind, elev);
            {
                let g = &mut WG_GAME.get().game;
                g.launch_arrow(OWNER_PLAYER, elev, pow);
            }
            for _ in 0..300 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_win, expected_win);
                    gameover_events += 1;
                }
                if WG_GAME.get().game.s.phase != PHASE_FLIGHT {
                    break;
                }
            }
        }
        assert_eq!(gameover_events, 1, "victory gameover must fire exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert!(wg_stat(0) >= 2, "expected at least 2 hits to defeat CPU");
        assert!(wg_stat(2) > 0, "expected positive accuracy%");
        assert!(wg_score() > 0);
        assert!(wg_best(0) >= wg_score() as i32);

        // Subsequent frames must never re-emit EV_GAMEOVER
        for _ in 0..30 {
            assert_eq!(wg_frame(wg::A as i32, 33), 0);
            assert_eq!(wg_over(), 1);
            assert_eq!(wg_won(), 1);
        }

        // Test Defeat in vs CPU when player HP reaches 0
        assert_eq!(wg_option(0, 0), 0);
        wg_init(88);
        let mut cpu_lose_events = 0;
        let expected_lose = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..4 {
            if wg_over() != 0 {
                break;
            }
            let (ex, wind) = {
                let g = &WG_GAME.get().game;
                (g.s.enemy_x, g.s.wind)
            };
            let pow = solve_cpu_shot(ex, PLAYER_X, ARCHER_HEAD_Y, wind, 40.0);
            {
                let g = &mut WG_GAME.get().game;
                g.launch_arrow(OWNER_CPU, 40.0, pow);
            }
            for _ in 0..300 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_lose, expected_lose);
                    cpu_lose_events += 1;
                }
                if WG_GAME.get().game.s.phase != PHASE_FLIGHT {
                    break;
                }
            }
        }
        assert_eq!(cpu_lose_events, 1, "vs CPU defeat gameover must fire once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // Test Defeat in Practice mode by firing harmlessly short until arrows run out
        assert_eq!(wg_option(0, 1), 1);
        wg_init(19);
        let mut lose_events = 0;
        for _ in 0..PRACTICE_ARROWS {
            for _ in 0..300 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_lose, expected_lose);
                    lose_events += 1;
                }
                if WG_GAME.get().game.s.phase == PHASE_PLAYER_AIM || wg_over() != 0 {
                    break;
                }
            }
            if wg_over() != 0 {
                break;
            }
            {
                let g = &mut WG_GAME.get().game;
                g.launch_arrow(OWNER_PLAYER, 10.0, 4.0);
            }
            for _ in 0..120 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_eq!(ev & expected_lose, expected_lose);
                    lose_events += 1;
                }
                if WG_GAME.get().game.s.phase != PHASE_FLIGHT {
                    break;
                }
            }
        }
        assert_eq!(lose_events, 1, "defeat gameover must fire exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(1), PRACTICE_ARROWS as i32);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(2), 0);
    }

    #[test]
    fn practice_mode_clears_targets_and_wins() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(303);
        wg_resize(800, 600);
        wg_frame(0, 16);

        let mut wins = 0;
        for _ in 0..8 {
            if wg_over() != 0 {
                break;
            }
            for _ in 0..200 {
                wg_frame(0, 33);
                if WG_GAME.get().game.s.phase == PHASE_PLAYER_AIM || wg_over() != 0 {
                    break;
                }
            }
            if wg_over() != 0 {
                break;
            }
            let (bx, by, ax, ay, ph, wind) = {
                let g = &WG_GAME.get().game;
                (g.s.target_base_x, g.s.target_base_y, g.s.target_amp_x, g.s.target_amp_y, g.s.target_phase, g.s.wind)
            };
            // Predict moving target position after approximate flight time
            let mut pred_x = bx + ph.cos() * ax;
            let mut pred_y = by + (ph * 1.3).sin() * ay;
            for _ in 0..3 {
                let pow = solve_player_shot(pred_x, pred_y, wind, 38.0);
                let vy0 = pow * VEL_SCALE * (-38.0f32.to_radians()).sin();
                let dy = pred_y - (ARCHER_SHOULDER_Y + 2.0);
                let t_frames = (-vy0 + (vy0 * vy0 + 2.0 * GRAVITY * dy).max(0.0).sqrt()) / GRAVITY;
                let lead_ph = ph + (t_frames / FLASH_FPS) * 1.85;
                pred_x = bx + lead_ph.cos() * ax;
                pred_y = by + (lead_ph * 1.3).sin() * ay;
            }
            let pow = solve_player_shot(pred_x, pred_y, wind, 38.0);
            {
                let g = &mut WG_GAME.get().game;
                g.launch_arrow(OWNER_PLAYER, 38.0, pow);
            }
            for _ in 0..250 {
                let ev = wg_frame(0, 33);
                if (ev & wg::EV_GAMEOVER as i32) != 0 {
                    assert_ne!(ev & wg::EV_WIN as i32, 0);
                    wins += 1;
                }
                if WG_GAME.get().game.s.phase != PHASE_FLIGHT {
                    break;
                }
            }
        }
        assert_eq!(wins, 1);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), PRACTICE_TARGETS as i32);
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);
        wg_frame(0, 16);

        // Shoot once and advance a bit
        wg_mouse(400, 340, 1);
        wg_frame(0, 16);
        wg_mouse(280, 420, 1);
        wg_frame(0, 16);
        wg_mouse(280, 420, 0);
        for _ in 0..45 {
            wg_frame(0, 20);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "Save size {sz} must be < 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_shots = wg_stat(1);
        let saved_score = wg_score();
        let saved_over = wg_over();
        assert_eq!(saved_shots, 1);

        for _ in 0..80 {
            wg_frame(0, 25);
        }

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(1), saved_shots);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_over(), saved_over);

        // NaN float in valid-version save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        WG_GAME.get().game.s.wind = f32::NAN;
        assert_eq!(wg_state_loaded(), 0);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(1), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(1), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_mouse(400, 340, 1);
        wg_frame(0, 16);
        wg_mouse(260, 430, 1);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        wg_mouse(260, 430, 0);
        wg_frame(0, 16);
        for _ in 0..10 {
            wg_frame(0, 25);
        }

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");

        // Switch back to landscape and test Restart button (plan 379, 20 -> 758, 40)
        wg_resize(800, 600);
        wg_frame(0, 16);
        assert_eq!(wg_stat(1), 1);
        wg_mouse(758, 40, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(758, 40, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_over(), 0);

        // Test 'r' restart key
        wg_frame(wg::A as i32, 20);
        for _ in 0..10 {
            wg_frame(wg::A as i32, 20);
        }
        wg_frame(0, 20);
        assert_eq!(wg_stat(1), 1);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(1), 0);
    }
}
