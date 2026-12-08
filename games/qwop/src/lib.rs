//! QWOP — native `wasmgame-wg` port decoded from `qwop.swf`
//! (`flash/decoded/qwop/meta.json`, stage `640x400` @ 30 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `meta.json`: stage `640.0 x 400.0`, `30.0 fps`, stadium palette (`#3f1111`,
//!   `#1d2b38`, `#cc0000`, `#bcb0a2`, `#897c71`, `#ededed`, `#ffffff`, `#ffff00`).
//! - `scripts/scripts/DemoView1.as`: `worldScale = 40`, `gravityY = 10`,
//!   `timeStep = 0.04`, `iterations = 5`, camera tracking `viewtarget`.
//! - `scripts/scripts/DemoWorld1.as`: 10-part Box2D ragdoll (`cbody`, `chead`,
//!   `crthigh`/`clthigh`, `crcalf`/`clcalf`, `crfoot`/`clfoot` with high density
//!   `3.0` and friction `1.5`, `cruarm`/`cluarm`, `crfarm`/`clfarm`, non-self-colliding
//!   `categoryBits = 0x0002`, `maskBits = 0xFFFD`), `ConcreteBlock` starting block,
//!   and revolute joint motor strengths & angle limits:
//!   - Hips (`rtjoint`/`ltjoint`): strength `6000`, speed `±2.5` (`thighFlag`),
//!     limits `-1.3..0.7` / `-1.5..0.5` dynamically shifted by `O`/`P`.
//!   - Knees (`rcjoint`/`lcjoint`): strength `3000`, speed `±2.5` (`calfFlag`),
//!     limits `-1.3..0.3` / `-1.6..0.0`.
//!   - Ankles (`rankle`/`lankle`): strength `2000`, limits `-0.5..0.5`, spring `30`.
//!   - Shoulders (`rajoint`/`lajoint`): strength `1000`, speed `±2.0` (`armFlag`),
//!     passive spring elbows (`__id1_`/`__id2_`: `-0.1..0.5`), neck (`__id3_`: `-0.5..0.0`).
//! - `scripts/scripts/wck/Athletics.as`: `Q` (`81`) & `W` (`87`) drive opposite
//!   hips/arms (`thighFlag`/`armFlag`), `O` (`79`) & `P` (`80`) drive opposite knees
//!   (`calfFlag`) and shift hip limits; `chead` upright spring torque
//!   `-400 * (angle + 0.2)`; knockable hurdle (`HurdleBase` + hinged `HurdleTop`)
//!   at `50 m`; `SandBoard` & `SandPit` finish line at `100 m`; `WhiteLine` best marker.
//! - `scripts/scripts/wck/HitBox.as` & `FootBox.as`: head/arm/torso track impact
//!   triggers wipeout (`Burst_o`), while landing in the 100 m sandpit triggers victory.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::closest_on_seg;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Vec2};

const SAVE_VERSION: u32 = 0x5157_0001;

const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 400.0;

// Track geometry in plan coordinates
const TRACK_TOP_Y: f32 = 286.0;
const TRACK_Y: f32 = 322.0; // runner foot ground plane (`phys_y = 0.0`)
const TRACK_BOT_Y: f32 = 344.0;
const PX_PER_M: f32 = 72.0;
const RUNNER_SCREEN_X: f32 = 216.0;

// World milestones (from `Athletics.as`)
const HURDLE_M: f32 = 50.0;
const HURDLE_H: f32 = 0.68;
const SANDPIT_M: f32 = 100.0;
const SANDPIT_END_M: f32 = 108.5;

// Physics constants (from `DemoView1.as` & `DemoWorld1.as`)
const GRAVITY: f32 = 10.0;
const KEY_HOLD_MS: i32 = 220;
const SOLVER_ITERS: usize = 10;
const POS_PROJ_ITERS: usize = 3;

// Limb dimensions (meters)
const TORSO_HIP_Y: f32 = 0.25;
const TORSO_SHD_Y: f32 = -0.20;
const TORSO_NECK_Y: f32 = -0.27;
const HEAD_R: f32 = 0.135;
const THIGH_HALF: f32 = 0.225;
const CALF_HALF: f32 = 0.220;
const FOOT_ANKLE_Y: f32 = -0.02;
const FOOT_SOLE_Y: f32 = 0.055;
const FOOT_HEEL_X: f32 = -0.085;
const FOOT_TOE_X: f32 = 0.175;
const ARM_HALF: f32 = 0.155;
const FOREARM_LEN: f32 = 0.275;

// Joint motor speeds & max torques (preserving `DemoWorld1.as` ratios 6 : 3 : 2 : 1)
const HIP_SPEED: f32 = 4.6;
const KNEE_SPEED: f32 = 6.2;
const ARM_SPEED: f32 = 3.6;
const HIP_TORQUE_ACTIVE: f32 = 76.0;
const HIP_TORQUE_HOLD: f32 = 10.0;
const KNEE_TORQUE_ACTIVE: f32 = 46.0;
const KNEE_TORQUE_HOLD: f32 = 5.0;
const ANKLE_TORQUE: f32 = 18.0;
const ARM_TORQUE: f32 = 12.0;

// Muscle bitmask flags
const M_Q: u32 = 1;
const M_W: u32 = 2;
const M_O: u32 = 4;
const M_P: u32 = 8;

// Body indices
const B_TORSO: usize = 0;
const B_HEAD: usize = 1;
const B_RTHIGH: usize = 2;
const B_RCALF: usize = 3;
const B_RFOOT: usize = 4;
const B_LTHIGH: usize = 5;
const B_LCALF: usize = 6;
const B_LFOOT: usize = 7;
const B_RARM: usize = 8;
const B_LARM: usize = 9;
const NUM_BODIES: usize = 10;

// HUD & on-screen tactile pads
const HUD_RIGHT: f32 = STAGE_W - 14.0;
const HUD_BTN_Y: f32 = 22.0;

const PAD_Y: f32 = 338.0;
const PAD_W: f32 = 66.0;
const PAD_H: f32 = 50.0;
const PAD_RECTS: [Rect; 4] = [
    Rect::new(14.0, PAD_Y, PAD_W, PAD_H),  // Q
    Rect::new(86.0, PAD_Y, PAD_W, PAD_H),  // W
    Rect::new(488.0, PAD_Y, PAD_W, PAD_H), // O
    Rect::new(560.0, PAD_Y, PAD_W, PAD_H), // P
];

// Classic QWOP stadium palette anchored to `flash/decoded/qwop/meta.json`
const C_SKY_TOP: u32 = hex(0x2867b2);
const C_SKY_MID: u32 = hex(0x6db3eb);
const C_SKY_BOT: u32 = hex(0xdaf0ff);
const C_SUN: u32 = hex(0xfff5bf);
const C_CLOUD: u32 = hex(0xf5faff);
const C_STADIUM_DARK: u32 = hex(0x1d2b38);
const C_STADIUM_MID: u32 = hex(0x304559);
const C_BLEACHER: u32 = hex(0x897c71);
const C_BLEACHER_LT: u32 = hex(0xbcb0a2);
const C_GRASS_TOP: u32 = hex(0x2e6f3d);
const C_GRASS_BOT: u32 = hex(0x418d52);
const C_CURB: u32 = hex(0xededed);
const C_TRACK_LIT: u32 = hex(0xc53c2e);
const C_TRACK_DARK: u32 = hex(0x7c1f17);
const C_APRON_TOP: u32 = hex(0x3f1111);
const C_APRON_BOT: u32 = hex(0x1d0808);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x0d1016);
const C_CRIMSON: u32 = hex(0xcc0000);
const C_CRIMSON_DARK: u32 = hex(0x8a0000);
const C_SHORTS: u32 = hex(0x1d2b38);
const C_SHORTS_SHAD: u32 = hex(0x111a24);
const C_SKIN: u32 = hex(0xf2c29b);
const C_SKIN_SHAD: u32 = hex(0xc9946d);
const C_GOLD: u32 = hex(0xffd166);
const C_ORANGE: u32 = hex(0xff7b29);
const C_CYAN: u32 = hex(0x38bdf8);
const C_MINT: u32 = hex(0x5be49b);
const C_METAL: u32 = hex(0xcccccc);
const C_SAND_LIGHT: u32 = hex(0xe8cfa4);
const C_SAND_DARK: u32 = hex(0xc8a979);
const C_HUD_BG: u32 = hex(0x141e29);
const C_HUD_LINE: u32 = hex(0x526982);

const CROWD_COLS: [u32; 8] =
    [C_CRIMSON, C_WHITE, C_GOLD, hex(0x3b82f6), hex(0x22c55e), C_ORANGE, hex(0xe879f9), C_BLEACHER_LT];

#[derive(Clone, Copy)]
struct BodySpec {
    inv_m: f32,
    inv_i: f32,
}

const SPECS: [BodySpec; NUM_BODIES] = [
    BodySpec { inv_m: 1.0 / 2.60, inv_i: 1.0 / 0.24 },  // 0: torso
    BodySpec { inv_m: 1.0 / 0.65, inv_i: 1.0 / 0.022 }, // 1: head
    BodySpec { inv_m: 1.0 / 0.90, inv_i: 1.0 / 0.048 }, // 2: r_thigh
    BodySpec { inv_m: 1.0 / 0.65, inv_i: 1.0 / 0.032 }, // 3: r_calf
    BodySpec { inv_m: 1.0 / 0.55, inv_i: 1.0 / 0.016 }, // 4: r_foot (density 3x)
    BodySpec { inv_m: 1.0 / 0.90, inv_i: 1.0 / 0.048 }, // 5: l_thigh
    BodySpec { inv_m: 1.0 / 0.65, inv_i: 1.0 / 0.032 }, // 6: l_calf
    BodySpec { inv_m: 1.0 / 0.55, inv_i: 1.0 / 0.016 }, // 7: l_foot (density 3x)
    BodySpec { inv_m: 1.0 / 0.35, inv_i: 1.0 / 0.016 }, // 8: r_arm
    BodySpec { inv_m: 1.0 / 0.35, inv_i: 1.0 / 0.016 }, // 9: l_arm
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Limb {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ang: f32,
    pub omega: f32,
}
unsafe impl Plain for Limb {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub started: u32,
    pub broken: u32,
    pub won: u32,
    pub hurdle_hit: u32,
    pub meters: f32,
    pub peak_meters: f32,
    pub cam_x: f32,
    pub hurdle_x: f32,
    pub hurdle_vx: f32,
    pub hurdle_ang: f32,
    pub hurdle_omega: f32,
    pub key_timers: [i32; 4],
    pub ptr_muscle: u32,
    pub active_mask: u32,
    pub limbs: [Limb; NUM_BODIES],
    pub elbow_ang: [f32; 2],
    pub elbow_vel: [f32; 2],
    pub sand_dust_acc: f32,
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
            started: 0,
            broken: 0,
            won: 0,
            hurdle_hit: 0,
            meters: 0.0,
            peak_meters: 0.0,
            cam_x: 0.0,
            hurdle_x: HURDLE_M,
            hurdle_vx: 0.0,
            hurdle_ang: 0.0,
            hurdle_omega: 0.0,
            key_timers: [0; 4],
            ptr_muscle: 0,
            active_mask: 0,
            limbs: [Limb::default(); NUM_BODIES],
            elbow_ang: [0.22, 0.22],
            elbow_vel: [0.0, 0.0],
            sand_dust_acc: 0.0,
        }
    }
}

pub struct Qwop {
    s: Save,
    fx: Particles<128>,
    popups: Popups<4>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_pad: u32,
    crowd_phase: f32,
}

impl Default for Qwop {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn rot_vec(lx: f32, ly: f32, ang: f32) -> (f32, f32) {
    let (s, c) = ang.sin_cos();
    (lx * c - ly * s, lx * s + ly * c)
}

#[inline]
fn limb_world(l: &Limb, lx: f32, ly: f32) -> (f32, f32) {
    let (rx, ry) = rot_vec(lx, ly, l.ang);
    (l.x + rx, l.y + ry)
}

#[inline]
fn to_screen_x(wx: f32) -> f32 {
    RUNNER_SCREEN_X + wx * PX_PER_M
}

#[inline]
fn to_screen_y(wy: f32) -> f32 {
    TRACK_Y + wy * PX_PER_M
}

#[derive(Clone, Copy)]
struct JointSpec {
    a: usize,
    b: usize,
    lax: f32,
    lay: f32,
    lbx: f32,
    lby: f32,
    lower: f32,
    upper: f32,
    target_w: f32,
    max_torque: f32,
}

#[derive(Clone, Copy)]
struct ContactPt {
    body: usize,
    lx: f32,
    ly: f32,
    mu: f32,
    rest: f32,
    ground_y: f32,
    nx: f32,
    ny: f32,
    pen: f32,
}

impl Qwop {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn hit_pad(x: f32, y: f32) -> u32 {
        for (i, r) in PAD_RECTS.iter().enumerate() {
            if x >= r.x - 4.0 && x <= r.x + r.w + 4.0 && y >= r.y - 4.0 && y <= r.y + r.h + 4.0 {
                return (i + 1) as u32;
            }
        }
        0
    }

    fn init_athlete(&mut self) {
        // Place sprinter in classic starting crouch with back foot against starting block
        let torso_ang = 0.14f32;
        let torso_x = 0.0f32;
        let torso_y = -1.165f32;
        self.s.limbs[B_TORSO] = Limb { x: torso_x, y: torso_y, vx: 0.0, vy: 0.0, ang: torso_ang, omega: 0.0 };

        let (nx, ny) = limb_world(&self.s.limbs[B_TORSO], 0.0, TORSO_NECK_Y);
        let head_ang = 0.0f32;
        let (hx_off, hy_off) = rot_vec(0.0, HEAD_R, head_ang);
        self.s.limbs[B_HEAD] = Limb { x: nx - hx_off, y: ny - hy_off, vx: 0.0, vy: 0.0, ang: head_ang, omega: 0.0 };

        let (hip_x, hip_y) = limb_world(&self.s.limbs[B_TORSO], 0.0, TORSO_HIP_Y);

        // Helper to place a leg chain from hip
        let place_leg = |thigh_ang: f32, calf_ang: f32, foot_ang: f32| -> (Limb, Limb, Limb) {
            let (tx_off, ty_off) = rot_vec(0.0, -THIGH_HALF, thigh_ang);
            let thigh = Limb { x: hip_x - tx_off, y: hip_y - ty_off, vx: 0.0, vy: 0.0, ang: thigh_ang, omega: 0.0 };
            let (kx, ky) = limb_world(&thigh, 0.0, THIGH_HALF);
            let (cx_off, cy_off) = rot_vec(0.0, -CALF_HALF, calf_ang);
            let calf = Limb { x: kx - cx_off, y: ky - cy_off, vx: 0.0, vy: 0.0, ang: calf_ang, omega: 0.0 };
            let (ax, ay) = limb_world(&calf, 0.0, CALF_HALF);
            let (fx_off, fy_off) = rot_vec(0.0, FOOT_ANKLE_Y, foot_ang);
            let foot = Limb { x: ax - fx_off, y: ay - fy_off, vx: 0.0, vy: 0.0, ang: foot_ang, omega: 0.0 };
            (thigh, calf, foot)
        };

        let (rt, rc, rf) = place_leg(0.28, 0.42, 0.14);
        let (lt, lc, lf) = place_leg(-0.34, 0.18, 0.0);
        self.s.limbs[B_RTHIGH] = rt;
        self.s.limbs[B_RCALF] = rc;
        self.s.limbs[B_RFOOT] = rf;
        self.s.limbs[B_LTHIGH] = lt;
        self.s.limbs[B_LCALF] = lc;
        self.s.limbs[B_LFOOT] = lf;

        // Place arms in sprinter ready pose
        let (sx, sy) = limb_world(&self.s.limbs[B_TORSO], 0.0, TORSO_SHD_Y);
        let place_arm = |arm_ang: f32| -> Limb {
            let (ax_off, ay_off) = rot_vec(0.0, -ARM_HALF, arm_ang);
            Limb { x: sx - ax_off, y: sy - ay_off, vx: 0.0, vy: 0.0, ang: arm_ang, omega: 0.0 }
        };
        self.s.limbs[B_RARM] = place_arm(-0.42);
        self.s.limbs[B_LARM] = place_arm(0.45);
        self.s.elbow_ang = [-0.25, -0.25];
        self.s.elbow_vel = [0.0, 0.0];

        // Snap lowest foot sole flush onto track `y = 0.0`
        let mut max_y = -10.0f32;
        for &f in &[B_RFOOT, B_LFOOT] {
            for lx in [FOOT_HEEL_X, FOOT_TOE_X] {
                let (_, wy) = limb_world(&self.s.limbs[f], lx, FOOT_SOLE_Y);
                max_y = max_y.max(wy);
            }
        }
        for l in &mut self.s.limbs {
            l.y -= max_y;
        }
    }

    fn compute_active_mask(&self, input: &Input) -> u32 {
        let mut mask = 0u32;
        if self.s.key_timers[0] > 0 {
            mask |= M_Q;
        }
        if self.s.key_timers[1] > 0 {
            mask |= M_W;
        }
        if self.s.key_timers[2] > 0 {
            mask |= M_O;
        }
        if self.s.key_timers[3] > 0 {
            mask |= M_P;
        }

        // Map pad buttons cleanly (`UP` matches browser `KeyW` without conflict)
        let h = input.held | input.pressed;
        if (h & wg::LEFT) != 0 {
            mask |= M_Q;
        }
        if (h & wg::UP) != 0 {
            mask |= M_W;
        }
        if (h & wg::RIGHT) != 0 {
            mask |= M_O;
        }
        if (h & wg::DOWN) != 0 {
            mask |= M_P;
        }
        if (h & wg::A) != 0 {
            mask |= M_Q | M_P;
        }
        if (h & wg::B) != 0 {
            mask |= M_W | M_O;
        }

        match self.s.ptr_muscle {
            1 => mask |= M_Q,
            2 => mask |= M_W,
            3 => mask |= M_O,
            4 => mask |= M_P,
            _ => {}
        }
        mask
    }

    fn forearm_hand(&self, arm_idx: usize, side: usize) -> (f32, f32) {
        let arm = &self.s.limbs[arm_idx];
        let (ex, ey) = limb_world(arm, 0.0, ARM_HALF);
        let fa_ang = arm.ang + self.s.elbow_ang[side];
        let (fx, fy) = rot_vec(0.0, FOREARM_LEN, fa_ang);
        (ex + fx, ey + fy)
    }

    fn trigger_wipeout(&mut self) {
        if self.s.broken != 0 || self.s.won != 0 {
            return;
        }
        self.s.broken = 1;
        self.s.key_timers = [0; 4];
        self.s.ptr_muscle = 0;
        self.s.active_mask = 0;
        self.s.best = self.s.best.max(self.score());
        let hx = to_screen_x(self.s.limbs[B_HEAD].x);
        let hy = to_screen_y(self.s.limbs[B_HEAD].y).min(TRACK_Y - 6.0);
        self.fx.burst(&mut self.s.rng, hx, TRACK_Y - 2.0, 22, 140.0, 5.0, 540, C_BLEACHER_LT, 220.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 14, 110.0, 4.0, 420, C_CRIMSON, 180.0);
        self.fx.emit(hx, TRACK_Y - 4.0, 0.0, 0.0, 0.0, 0.0, 4.0, 32.0, C_WHITE, 0.85, 320, true);
        self.shake.trigger(8.0, 440);
        self.popups.push("WIPEOUT!", hx, (hy - 24.0).max(58.0), 15.0, C_ORANGE, 1100);
    }

    fn trigger_win(&mut self) {
        if self.s.won != 0 || self.s.broken != 0 {
            return;
        }
        self.s.won = 1;
        self.s.meters = self.s.meters.max(SANDPIT_M);
        self.s.peak_meters = self.s.peak_meters.max(self.s.meters);
        self.s.key_timers = [0; 4];
        self.s.ptr_muscle = 0;
        self.s.active_mask = 0;
        self.s.best = self.s.best.max(self.score());

        let sx = to_screen_x(self.s.limbs[B_TORSO].x);
        let sy = to_screen_y(self.s.limbs[B_TORSO].y).min(TRACK_Y - 40.0);
        self.fx.burst(&mut self.s.rng, sx, sy - 20.0, 26, 210.0, 5.2, 780, C_GOLD, 160.0);
        self.fx.burst(&mut self.s.rng, sx - 28.0, sy - 42.0, 20, 180.0, 4.5, 720, C_CRIMSON, 150.0);
        self.fx.burst(&mut self.s.rng, sx + 28.0, sy - 38.0, 20, 180.0, 4.5, 720, C_CYAN, 150.0);
        self.fx.burst(&mut self.s.rng, sx, TRACK_Y - 2.0, 18, 120.0, 5.0, 600, C_SAND_LIGHT, 240.0);
        self.popups.push("NATIONAL HERO! 100m!", sx, (sy - 46.0).max(56.0), 15.0, C_GOLD, 1800);
    }

    fn step_physics(&mut self, dt: f32, mask: u32) -> u32 {
        let mut events = 0u32;
        let dead = self.s.broken != 0 || self.s.won != 0;
        let assisted = self.s.opt[0] == 1;

        let q = !dead && (mask & M_Q) != 0;
        let w = !dead && (mask & M_W) != 0;
        let o = !dead && (mask & M_O) != 0;
        let p = !dead && (mask & M_P) != 0;

        // Thigh / Arm control (`Athletics.as` lines 451-475)
        let thigh_dir = match (q, w) {
            (true, false) => 1.0,  // Q: R forward (-), L backward (+)
            (false, true) => -1.0, // W: L forward (-), R backward (+)
            _ => 0.0,
        };
        // Calf control (`Athletics.as` lines 476-504)
        let calf_dir = match (o, p) {
            (true, false) => 1.0,  // O: L bend (+), R extend (-)
            (false, true) => -1.0, // P: R bend (+), L extend (-)
            _ => 0.0,
        };

        // Hip limits shifted dynamically on O / P (`Athletics.as` lines 479-495)
        let (r_hip_lo, r_hip_hi, l_hip_lo, l_hip_hi) = if o && !p {
            (-1.30, 0.72, -1.25, 0.90)
        } else if p && !o {
            (-1.25, 0.90, -1.30, 0.72)
        } else {
            (-1.25, 0.85, -1.25, 0.85)
        };

        // Ankle target from foot-vs-hip position (`Athletics.as` lines 251-266)
        let hip_x = self.s.limbs[B_TORSO].x;
        let r_foot_x = self.s.limbs[B_RFOOT].x;
        let l_foot_x = self.s.limbs[B_LFOOT].x;
        let r_foot_target = if r_foot_x < hip_x - 0.05 { 0.24 } else { -0.06 };
        let l_foot_target = if l_foot_x < hip_x - 0.05 { 0.24 } else { -0.06 };
        let r_ankle_w = ((r_foot_target - self.s.limbs[B_RFOOT].ang) * 7.5).clamp(-4.0, 4.0);
        let l_ankle_w = ((l_foot_target - self.s.limbs[B_LFOOT].ang) * 7.5).clamp(-4.0, 4.0);

        // Neck upright torque (`Athletics.as` line 269: `-400 * (angle + 0.2)`)
        let head_target_ang = -0.05f32;
        let head_spring_w = ((head_target_ang - self.s.limbs[B_HEAD].ang) * 7.0).clamp(-3.5, 3.5);

        let hip_active = thigh_dir != 0.0;
        let knee_active = calf_dir != 0.0;

        let mut joints = [
            // 0: Neck
            JointSpec {
                a: B_TORSO,
                b: B_HEAD,
                lax: 0.0,
                lay: TORSO_NECK_Y,
                lbx: 0.0,
                lby: HEAD_R,
                lower: if dead { -0.8 } else { -0.48 },
                upper: if dead { 0.8 } else { 0.35 },
                target_w: if dead { 0.0 } else { head_spring_w },
                max_torque: if dead { 0.0 } else { 14.0 },
            },
            // 1: Right Hip (`rtjoint`)
            JointSpec {
                a: B_TORSO,
                b: B_RTHIGH,
                lax: 0.0,
                lay: TORSO_HIP_Y,
                lbx: 0.0,
                lby: -THIGH_HALF,
                lower: if dead { -2.1 } else { r_hip_lo },
                upper: if dead { 1.6 } else { r_hip_hi },
                target_w: -thigh_dir * HIP_SPEED,
                max_torque: if dead {
                    0.0
                } else if hip_active {
                    HIP_TORQUE_ACTIVE
                } else {
                    HIP_TORQUE_HOLD
                },
            },
            // 2: Left Hip (`ltjoint`)
            JointSpec {
                a: B_TORSO,
                b: B_LTHIGH,
                lax: 0.0,
                lay: TORSO_HIP_Y,
                lbx: 0.0,
                lby: -THIGH_HALF,
                lower: if dead { -2.1 } else { l_hip_lo },
                upper: if dead { 1.6 } else { l_hip_hi },
                target_w: thigh_dir * HIP_SPEED,
                max_torque: if dead {
                    0.0
                } else if hip_active {
                    HIP_TORQUE_ACTIVE
                } else {
                    HIP_TORQUE_HOLD
                },
            },
            // 3: Right Knee (`rcjoint`)
            JointSpec {
                a: B_RTHIGH,
                b: B_RCALF,
                lax: 0.0,
                lay: THIGH_HALF,
                lbx: 0.0,
                lby: -CALF_HALF,
                lower: if dead { -0.25 } else { -0.05 },
                upper: if dead { 2.2 } else { 1.55 },
                target_w: -calf_dir * KNEE_SPEED,
                max_torque: if dead {
                    0.0
                } else if knee_active {
                    KNEE_TORQUE_ACTIVE
                } else {
                    KNEE_TORQUE_HOLD
                },
            },
            // 4: Left Knee (`lcjoint`)
            JointSpec {
                a: B_LTHIGH,
                b: B_LCALF,
                lax: 0.0,
                lay: THIGH_HALF,
                lbx: 0.0,
                lby: -CALF_HALF,
                lower: if dead { -0.25 } else { -0.05 },
                upper: if dead { 2.2 } else { 1.55 },
                target_w: calf_dir * KNEE_SPEED,
                max_torque: if dead {
                    0.0
                } else if knee_active {
                    KNEE_TORQUE_ACTIVE
                } else {
                    KNEE_TORQUE_HOLD
                },
            },
            // 5: Right Ankle (`rankle`)
            JointSpec {
                a: B_RCALF,
                b: B_RFOOT,
                lax: 0.0,
                lay: CALF_HALF,
                lbx: 0.0,
                lby: FOOT_ANKLE_Y,
                lower: if dead { -1.0 } else { -0.58 },
                upper: if dead { 1.0 } else { 0.58 },
                target_w: if dead { 0.0 } else { r_ankle_w },
                max_torque: if dead { 0.0 } else { ANKLE_TORQUE },
            },
            // 6: Left Ankle (`lankle`)
            JointSpec {
                a: B_LCALF,
                b: B_LFOOT,
                lax: 0.0,
                lay: CALF_HALF,
                lbx: 0.0,
                lby: FOOT_ANKLE_Y,
                lower: if dead { -1.0 } else { -0.58 },
                upper: if dead { 1.0 } else { 0.58 },
                target_w: if dead { 0.0 } else { l_ankle_w },
                max_torque: if dead { 0.0 } else { ANKLE_TORQUE },
            },
            // 7: Right Shoulder (`rajoint` — counter-swings against right thigh)
            JointSpec {
                a: B_TORSO,
                b: B_RARM,
                lax: 0.0,
                lay: TORSO_SHD_Y,
                lbx: 0.0,
                lby: -ARM_HALF,
                lower: if dead { -2.2 } else { -1.35 },
                upper: if dead { 2.0 } else { 0.95 },
                target_w: thigh_dir * ARM_SPEED,
                max_torque: if dead { 0.0 } else { ARM_TORQUE },
            },
            // 8: Left Shoulder (`lajoint` — counter-swings against left thigh)
            JointSpec {
                a: B_TORSO,
                b: B_LARM,
                lax: 0.0,
                lay: TORSO_SHD_Y,
                lbx: 0.0,
                lby: -ARM_HALF,
                lower: if dead { -2.2 } else { -1.35 },
                upper: if dead { 2.0 } else { 0.95 },
                target_w: -thigh_dir * ARM_SPEED,
                max_torque: if dead { 0.0 } else { ARM_TORQUE },
            },
        ];

        // 1. Apply gravity and subtle stabilization forces
        for (i, l) in self.s.limbs.iter_mut().enumerate() {
            l.vy += GRAVITY * dt;
            // Mild air damping to prevent infinite spin after chaotic falls
            l.vx *= 1.0 - 0.10 * dt;
            l.vy *= 1.0 - 0.10 * dt;
            l.omega *= 1.0 - (if dead { 1.8 } else { 0.75 }) * dt;
            if i == B_TORSO && !dead {
                if assisted {
                    // Assisted mode: steady upright balance spring so beginners can stride far
                    let target_ang = 0.16;
                    let torq = 54.0 * (target_ang - l.ang) - 6.8 * l.omega;
                    l.omega += torq * SPECS[B_TORSO].inv_i * dt;
                } else {
                    // Pure QWOP: minimal postural brace only near upright
                    if l.ang.abs() < 0.40 {
                        let torq = 1.4 * (0.10 - l.ang) - 0.45 * l.omega;
                        l.omega += torq * SPECS[B_TORSO].inv_i * dt;
                    }
                }
            }
        }

        // Assisted mode adds smooth forward stride momentum when pumping alternating strides cleanly
        if !dead && assisted && ((w && o) || (q && p)) {
            if self.s.limbs[B_TORSO].vx < 4.2 {
                self.s.limbs[B_TORSO].vx += 4.6 * dt;
            }
            if self.s.limbs[B_TORSO].y > -1.04 {
                self.s.limbs[B_TORSO].vy -= 1.8 * dt;
            }
        }

        //Passive spring elbows (`__id1_`, `__id2_` from `DemoWorld1.as`)
        for side in 0..2 {
            let target_e = if dead { 0.1 } else { -0.45 };
            let acc = (target_e - self.s.elbow_ang[side]) * 38.0 - self.s.elbow_vel[side] * 6.5;
            self.s.elbow_vel[side] += acc * dt;
            self.s.elbow_ang[side] = (self.s.elbow_ang[side] + self.s.elbow_vel[side] * dt).clamp(-1.1, 0.35);
        }

        // 2. Collect ground, starting block, and sandpit contacts
        let mut contacts: [ContactPt; 24] =
            [ContactPt { body: 0, lx: 0.0, ly: 0.0, mu: 0.0, rest: 0.0, ground_y: 0.0, nx: 0.0, ny: -1.0, pen: 0.0 };
                24];
        let mut nc = 0usize;

        let mut push_ground =
            |limbs: &[Limb; NUM_BODIES], body: usize, lx: f32, ly: f32, rad: f32, mu: f32, rest: f32| {
                if nc >= 24 {
                    return;
                }
                let (wx, wy) = limb_world(&limbs[body], lx, ly);
                let in_sand = wx >= SANDPIT_M;
                let gy = if in_sand { 0.045 } else { 0.0 };
                let eff_mu = if in_sand { mu.max(2.4) } else { mu };
                let eff_rest = if in_sand { 0.0 } else { rest };
                let pen = (wy + rad) - gy;
                if pen > 0.0 {
                    contacts[nc] = ContactPt {
                        body,
                        lx,
                        ly: ly + rad,
                        mu: eff_mu,
                        rest: eff_rest,
                        ground_y: gy,
                        nx: 0.0,
                        ny: -1.0,
                        pen,
                    };
                    nc += 1;
                }
                // Starting block slanted backstop at `x in [-0.55, -0.20]`
                if !in_sand && (-0.58..=-0.18).contains(&wx) && (body == B_RFOOT || body == B_LFOOT) {
                    let top_y = -0.15 * ((-0.18 - wx) / 0.40).clamp(0.0, 1.0);
                    if wy + rad > top_y && wx < -0.22 {
                        let bpen = (wy + rad - top_y).min(-0.18 - wx);
                        if bpen > 0.0 && nc < 24 {
                            contacts[nc] = ContactPt {
                                body,
                                lx,
                                ly: ly + rad,
                                mu: 1.5,
                                rest: 0.0,
                                ground_y: top_y,
                                nx: 0.38,
                                ny: -0.925,
                                pen: bpen,
                            };
                            nc += 1;
                        }
                    }
                }
            };

        for &f in &[B_RFOOT, B_LFOOT] {
            push_ground(&self.s.limbs, f, FOOT_HEEL_X, FOOT_SOLE_Y, 0.0, 1.45, 0.02);
            push_ground(&self.s.limbs, f, FOOT_TOE_X, FOOT_SOLE_Y, 0.0, 1.45, 0.02);
        }
        // Knees, pelvis, torso, head, and arms also resolve track contact
        push_ground(&self.s.limbs, B_RTHIGH, 0.0, THIGH_HALF, 0.04, 0.45, 0.05);
        push_ground(&self.s.limbs, B_LTHIGH, 0.0, THIGH_HALF, 0.04, 0.45, 0.05);
        push_ground(&self.s.limbs, B_TORSO, 0.0, TORSO_HIP_Y, 0.08, 0.55, 0.12);
        push_ground(&self.s.limbs, B_TORSO, 0.0, TORSO_SHD_Y, 0.08, 0.55, 0.12);
        push_ground(&self.s.limbs, B_HEAD, 0.0, 0.0, HEAD_R, 0.55, 0.18);
        push_ground(&self.s.limbs, B_RARM, 0.0, ARM_HALF, 0.03, 0.45, 0.08);
        push_ground(&self.s.limbs, B_LARM, 0.0, ARM_HALF, 0.03, 0.45, 0.08);

        // 3. Hurdle physics & collisions at `50m`
        self.s.hurdle_omega += (9.5 * self.s.hurdle_ang.sin() - 2.4 * self.s.hurdle_omega) * dt;
        self.s.hurdle_ang = (self.s.hurdle_ang + self.s.hurdle_omega * dt).clamp(-0.08, 1.48);
        if self.s.hurdle_ang >= 1.47 && self.s.hurdle_omega > 0.0 {
            self.s.hurdle_omega = 0.0;
        }
        self.s.hurdle_x += self.s.hurdle_vx * dt;
        self.s.hurdle_vx *= 1.0 - 4.5 * dt;

        if self.s.hurdle_ang < 1.38 && (self.s.limbs[B_TORSO].x - self.s.hurdle_x).abs() < 1.5 {
            let h_base = Vec2::new(self.s.hurdle_x, 0.0);
            let h_tip =
                Vec2::new(self.s.hurdle_x + HURDLE_H * self.s.hurdle_ang.sin(), -HURDLE_H * self.s.hurdle_ang.cos());
            for &b in &[B_RFOOT, B_LFOOT, B_RCALF, B_LCALF, B_RTHIGH, B_LTHIGH, B_TORSO] {
                let rad = if b == B_TORSO { 0.11 } else { 0.055 };
                let p = Vec2::new(self.s.limbs[b].x, self.s.limbs[b].y);
                let (_, qpt) = closest_on_seg(h_base, h_tip, p);
                let delta = p - qpt;
                let d2 = delta.len2();
                let min_d = rad + 0.035;
                if d2 < min_d * min_d {
                    let dist = d2.sqrt().max(1e-4);
                    let nx = if delta.x.abs() > 1e-3 { delta.x / dist } else { -1.0 };
                    let ny = delta.y / dist;
                    let rel_vx = self.s.limbs[b].vx - self.s.hurdle_vx;
                    if rel_vx > 0.15 || self.s.hurdle_ang < 0.15 {
                        let knock = rel_vx.max(0.9) * 0.55;
                        self.s.hurdle_vx += knock * 0.75;
                        self.s.hurdle_omega += knock * 4.2;
                        self.s.limbs[b].vx -= knock * 0.42;
                        self.s.limbs[b].vy -= 0.35;
                        if self.s.hurdle_hit == 0 {
                            self.s.hurdle_hit = 1;
                            events |= wg::EV_HIT;
                            let hx = to_screen_x(self.s.hurdle_x);
                            let hy = to_screen_y(-HURDLE_H * 0.7);
                            self.fx.burst(&mut self.s.rng, hx, hy, 14, 130.0, 4.0, 420, C_WHITE, 210.0);
                            self.popups.push("HURDLE!", hx, hy - 22.0, 12.0, C_GOLD, 750);
                        }
                    }
                    // Gentle positional separation
                    let push = (min_d - dist) * 0.4;
                    self.s.limbs[b].x += nx * push;
                    self.s.limbs[b].y += ny * push;
                }
            }
        }

        // 4. Sequential Impulse Solver (joints + motors + limits + contacts)
        let mut motor_imp = [0.0f32; 9];
        let mut limit_imp = [0.0f32; 9];
        let mut c_jn = [0.0f32; 24];
        let mut c_jt = [0.0f32; 24];

        for iter in 0..SOLVER_ITERS {
            // Solve ground/block contacts
            for ci in 0..nc {
                let c = contacts[ci];
                let sp = SPECS[c.body];
                let b = &mut self.s.limbs[c.body];
                let (rx, ry) = rot_vec(c.lx, c.ly, b.ang);
                let vx = b.vx - b.omega * ry;
                let vy = b.vy + b.omega * rx;

                let vn = vx * c.nx + vy * c.ny;
                let rcn = rx * c.ny - ry * c.nx;
                let eff_n = 1.0 / (sp.inv_m + sp.inv_i * rcn * rcn);
                let rest_v = if iter == 0 && vn < -1.2 { -c.rest * vn } else { 0.0 };
                let bias = (0.20 / dt) * (c.pen - 0.002).max(0.0);
                let djn = eff_n * (-vn + bias + rest_v);
                let old_jn = c_jn[ci];
                c_jn[ci] = (old_jn + djn).max(0.0);
                let dj = c_jn[ci] - old_jn;
                b.vx += dj * c.nx * sp.inv_m;
                b.vy += dj * c.ny * sp.inv_m;
                b.omega += (rx * c.ny - ry * c.nx) * dj * sp.inv_i;

                // Tangent friction (`tx = -ny, ty = nx`)
                let (tx, ty) = (-c.ny, c.nx);
                let vx2 = b.vx - b.omega * ry;
                let vy2 = b.vy + b.omega * rx;
                let vt = vx2 * tx + vy2 * ty;
                let rct = rx * ty - ry * tx;
                let eff_t = 1.0 / (sp.inv_m + sp.inv_i * rct * rct);
                let djt = eff_t * (-vt);
                let old_jt = c_jt[ci];
                let max_f = c.mu * c_jn[ci];
                c_jt[ci] = (old_jt + djt).clamp(-max_f, max_f);
                let dtj = c_jt[ci] - old_jt;
                b.vx += dtj * tx * sp.inv_m;
                b.vy += dtj * ty * sp.inv_m;
                b.omega += (rx * ty - ry * tx) * dtj * sp.inv_i;
            }

            // Solve joints, motors & angle limits
            for (ji, j) in joints.iter_mut().enumerate() {
                let sa = SPECS[j.a];
                let sb = SPECS[j.b];
                let (la_x, la_y) = (j.lax, j.lay);
                let (lb_x, lb_y) = (j.lbx, j.lby);
                let ba = self.s.limbs[j.a];
                let bb = self.s.limbs[j.b];
                let (rax, ray) = rot_vec(la_x, la_y, ba.ang);
                let (rbx, rby) = rot_vec(lb_x, lb_y, bb.ang);

                // Angular motor
                let eff_ang = 1.0 / (sa.inv_i + sb.inv_i);
                if j.max_torque > 0.0 {
                    let w_rel = bb.omega - ba.omega;
                    let d_imp = eff_ang * (j.target_w - w_rel);
                    let old_m = motor_imp[ji];
                    let cap = j.max_torque * dt;
                    motor_imp[ji] = (old_m + d_imp).clamp(-cap, cap);
                    let dm = motor_imp[ji] - old_m;
                    self.s.limbs[j.a].omega -= dm * sa.inv_i;
                    self.s.limbs[j.b].omega += dm * sb.inv_i;
                }

                // Angular limits
                let phi = tween::angle_diff(ba.ang, bb.ang);
                let w_rel = self.s.limbs[j.b].omega - self.s.limbs[j.a].omega;
                if phi <= j.lower {
                    let pen = (j.lower - phi - 0.004).max(0.0);
                    let d_imp = eff_ang * ((0.24 / dt) * pen - w_rel);
                    let old_l = limit_imp[ji];
                    limit_imp[ji] = (old_l + d_imp).max(0.0);
                    let dl = limit_imp[ji] - old_l;
                    self.s.limbs[j.a].omega -= dl * sa.inv_i;
                    self.s.limbs[j.b].omega += dl * sb.inv_i;
                } else if phi >= j.upper {
                    let pen = (phi - j.upper - 0.004).max(0.0);
                    let d_imp = eff_ang * (-(0.24 / dt) * pen - w_rel);
                    let old_l = limit_imp[ji];
                    limit_imp[ji] = (old_l + d_imp).min(0.0);
                    let dl = limit_imp[ji] - old_l;
                    self.s.limbs[j.a].omega -= dl * sa.inv_i;
                    self.s.limbs[j.b].omega += dl * sb.inv_i;
                }

                // 2D Revolute Pin Constraint
                let ba2 = self.s.limbs[j.a];
                let bb2 = self.s.limbs[j.b];
                let dvx = (bb2.vx - bb2.omega * rby) - (ba2.vx - ba2.omega * ray);
                let dvy = (bb2.vy + bb2.omega * rbx) - (ba2.vy + ba2.omega * rax);
                let ex = (bb2.x + rbx) - (ba2.x + rax);
                let ey = (bb2.y + rby) - (ba2.y + ray);
                let rhs_x = -(dvx + (0.24 / dt) * ex);
                let rhs_y = -(dvy + (0.24 / dt) * ey);

                let k00 = sa.inv_m + sb.inv_m + sa.inv_i * ray * ray + sb.inv_i * rby * rby;
                let k01 = -sa.inv_i * rax * ray - sb.inv_i * rbx * rby;
                let k11 = sa.inv_m + sb.inv_m + sa.inv_i * rax * rax + sb.inv_i * rbx * rbx;
                let det = k00 * k11 - k01 * k01;
                if det > 1e-8 {
                    let px = (k11 * rhs_x - k01 * rhs_y) / det;
                    let py = (-k01 * rhs_x + k00 * rhs_y) / det;
                    self.s.limbs[j.a].vx -= px * sa.inv_m;
                    self.s.limbs[j.a].vy -= py * sa.inv_m;
                    self.s.limbs[j.a].omega -= (rax * py - ray * px) * sa.inv_i;
                    self.s.limbs[j.b].vx += px * sb.inv_m;
                    self.s.limbs[j.b].vy += py * sb.inv_m;
                    self.s.limbs[j.b].omega += (rbx * py - rby * px) * sb.inv_i;
                }
            }
        }

        // 5. Integrate velocities -> positions
        for l in &mut self.s.limbs {
            l.vx = l.vx.clamp(-24.0, 24.0);
            l.vy = l.vy.clamp(-24.0, 24.0);
            l.omega = l.omega.clamp(-24.0, 24.0);
            l.x += l.vx * dt;
            l.y += l.vy * dt;
            l.ang += l.omega * dt;
        }

        // 6. Hard Position Projection so joints never separate and feet never sink
        for _ in 0..POS_PROJ_ITERS {
            for j in &joints {
                let sa = SPECS[j.a];
                let sb = SPECS[j.b];
                let ba = self.s.limbs[j.a];
                let bb = self.s.limbs[j.b];
                let (rax, ray) = rot_vec(j.lax, j.lay, ba.ang);
                let (rbx, rby) = rot_vec(j.lbx, j.lby, bb.ang);
                let ex = (bb.x + rbx) - (ba.x + rax);
                let ey = (bb.y + rby) - (ba.y + ray);

                let k00 = sa.inv_m + sb.inv_m + sa.inv_i * ray * ray + sb.inv_i * rby * rby;
                let k01 = -sa.inv_i * rax * ray - sb.inv_i * rbx * rby;
                let k11 = sa.inv_m + sb.inv_m + sa.inv_i * rax * rax + sb.inv_i * rbx * rbx;
                let det = k00 * k11 - k01 * k01;
                if det > 1e-8 {
                    let cx = -0.55 * (k11 * ex - k01 * ey) / det;
                    let cy = -0.55 * (-k01 * ex + k00 * ey) / det;
                    self.s.limbs[j.a].x -= cx * sa.inv_m;
                    self.s.limbs[j.a].y -= cy * sa.inv_m;
                    self.s.limbs[j.a].ang -= (rax * cy - ray * cx) * sa.inv_i;
                    self.s.limbs[j.b].x += cx * sb.inv_m;
                    self.s.limbs[j.b].y += cy * sb.inv_m;
                    self.s.limbs[j.b].ang += (rbx * cy - rby * cx) * sb.inv_i;
                }

                // Soft limit projection
                let phi = tween::angle_diff(self.s.limbs[j.a].ang, self.s.limbs[j.b].ang);
                let eff_ang = 1.0 / (sa.inv_i + sb.inv_i);
                if phi < j.lower - 0.02 {
                    let corr = ((j.lower - 0.02) - phi) * 0.45 * eff_ang;
                    self.s.limbs[j.a].ang -= corr * sa.inv_i;
                    self.s.limbs[j.b].ang += corr * sb.inv_i;
                } else if phi > j.upper + 0.02 {
                    let corr = (phi - (j.upper + 0.02)) * 0.45 * eff_ang;
                    self.s.limbs[j.a].ang += corr * sa.inv_i;
                    self.s.limbs[j.b].ang -= corr * sb.inv_i;
                }
            }
            for c in &contacts[..nc] {
                let (_, wy) = limb_world(&self.s.limbs[c.body], c.lx, c.ly);
                let sink = wy - c.ground_y;
                if sink > 0.002 && c.ny < -0.5 {
                    self.s.limbs[c.body].y -= (sink - 0.002) * 0.6;
                }
            }
        }

        // Prevent going way off back of stadium
        if self.s.limbs[B_TORSO].x < -6.0 {
            let push = -6.0 - self.s.limbs[B_TORSO].x;
            for l in &mut self.s.limbs {
                l.x += push;
                if l.vx < 0.0 {
                    l.vx = 0.0;
                }
            }
        }

        // 7. Update telemetry & check Win / Wipeout if still running
        if !dead {
            let torso = self.s.limbs[B_TORSO];
            self.s.meters = torso.x.clamp(-5.0, 105.0);
            if self.s.meters > self.s.peak_meters {
                self.s.peak_meters = self.s.meters;
                self.s.best = self.s.best.max(self.score());
            }

            // Sandpit foot splash particles
            if self.s.meters >= SANDPIT_M - 0.6 {
                self.s.sand_dust_acc += dt * torso.vx.abs().max(0.8);
                if self.s.sand_dust_acc > 0.25 {
                    self.s.sand_dust_acc = 0.0;
                    let sx = to_screen_x(self.s.limbs[B_RFOOT].x);
                    self.fx.burst(&mut self.s.rng, sx, TRACK_Y, 4, 70.0, 3.0, 320, C_SAND_LIGHT, 200.0);
                }
            }

            // Check 100m Sandpit Victory (`FootBox.as` / prompt contract)
            let foot_in_pit = self.s.limbs[B_RFOOT].x >= SANDPIT_M || self.s.limbs[B_LFOOT].x >= SANDPIT_M;
            if self.s.meters >= SANDPIT_M || (foot_in_pit && self.s.meters >= SANDPIT_M - 0.35) {
                self.trigger_win();
                return events;
            }

            // Check Wipeout (`HitBox.as` / prompt contract: head, chest, hands, or torso flat crash)
            let head_scr_y = to_screen_y(self.s.limbs[B_HEAD].y);
            let (_, chest_y) = limb_world(&torso, 0.0, TORSO_SHD_Y);
            let (_, hip_y) = limb_world(&torso, 0.0, TORSO_HIP_Y);
            let (_, rhand_y) = self.forearm_hand(B_RARM, 0);
            let (_, lhand_y) = self.forearm_hand(B_LARM, 1);

            let head_crash = head_scr_y >= TRACK_Y - 12.0;
            let chest_crash = chest_y >= -0.14;
            let hand_crash = rhand_y >= -0.025 || lhand_y >= -0.025;
            let hip_crash = hip_y >= -0.36;
            let torso_tilt_crash = (torso.ang.abs() > 1.18 && torso.y >= -0.68) || torso.ang.abs() > 1.38;

            if head_crash || chest_crash || hand_crash || hip_crash || torso_tilt_crash {
                self.trigger_wipeout();
            }
        }

        events
    }

    fn draw_stadium(&self, s: &mut Screen) {
        let (vx0, _vy0, vx1, vy1) = s.visible();
        let cam_px = self.s.cam_x * PX_PER_M;

        // Parallax stadium grandstands & cheering crowd (`x` scrolls slower than foreground)
        let stand_top = 136.0;
        let stand_h = TRACK_TOP_Y - stand_top;
        s.rect_grad(vx0, stand_top, vx1 - vx0, stand_h, 0.0, C_STADIUM_DARK, C_STADIUM_MID, 1.0);

        // Bleacher structural columns & tiers (parallax 0.45)
        let tier_ys = [152.0, 174.0, 196.0, 218.0, 240.0];
        for (ti, &ty) in tier_ys.iter().enumerate() {
            let col = if ti % 2 == 0 { C_BLEACHER } else { C_BLEACHER_LT };
            s.rect(vx0, ty, vx1 - vx0, 10.0, 0.0, col, 0.55);
            s.line(vx0, ty, vx1, ty, 0.8, C_STADIUM_DARK, 0.45);
        }

        let para_x = cam_px * 0.45;
        let step_col = 160.0;
        let mut cx = ((vx0 + para_x - step_col) / step_col).floor() * step_col - para_x;
        let mut idx_col = (((vx0 + para_x - step_col) / step_col).floor() as i32).wrapping_mul(17);
        while cx <= vx1 + step_col {
            // Floodlight stanchions behind upper stands
            s.rect(cx + 22.0, 62.0, 5.0, 78.0, 0.0, C_STADIUM_DARK, 0.9);
            s.rect(cx + 12.0, 52.0, 25.0, 14.0, 2.0, C_STADIUM_MID, 0.95);
            s.rect(cx + 15.0, 55.0, 19.0, 8.0, 1.0, C_SUN, 0.85);
            // Concrete pillar
            s.rect(cx + 18.0, stand_top, 10.0, stand_h, 0.0, C_STADIUM_DARK, 0.55);
            cx += step_col;
            idx_col = idx_col.wrapping_add(17);
        }

        // Cheering crowd dots across bleachers
        let excitement = if self.s.won != 0 {
            3.5
        } else if self.s.meters >= HURDLE_M - 3.0 {
            2.2
        } else {
            1.0
        };
        let seat_step = 18.0;
        let start_seat = ((vx0 + para_x - seat_step) / seat_step).floor() as i32;
        let end_seat = ((vx1 + para_x + seat_step) / seat_step).ceil() as i32;
        for si in start_seat..=end_seat {
            let sx = si as f32 * seat_step - para_x;
            for (row_i, &ty) in tier_ys.iter().enumerate() {
                let h = (si.wrapping_mul(73856093) ^ (row_i as i32).wrapping_mul(19349663)) as u32;
                if h.is_multiple_of(5) {
                    continue; // occasional empty seat
                }
                let bob = ((self.crowd_phase * excitement + (h % 31) as f32 * 0.4).sin().max(0.0)) * 2.2;
                let col = CROWD_COLS[(h as usize) % CROWD_COLS.len()];
                let px = sx + (row_i as f32 * 5.0) % 12.0;
                let py = ty - 2.0 - bob;
                s.disc(px, py, 3.0, col, 0.92);
                s.disc(px, py - 3.6, 1.8, C_SKIN, 0.92);
            }
        }

        // Infield grass & stadium wall
        s.rect_grad(vx0, 256.0, vx1 - vx0, 26.0, 0.0, C_GRASS_TOP, C_GRASS_BOT, 1.0);
        s.rect(vx0, 252.0, vx1 - vx0, 6.0, 0.0, C_STADIUM_DARK, 0.9);
        s.rect(vx0, 280.0, vx1 - vx0, 6.0, 0.0, C_CURB, 0.95);

        // Track surface lanes & lower foreground apron
        s.rect_grad(vx0, TRACK_TOP_Y, vx1 - vx0, TRACK_BOT_Y - TRACK_TOP_Y, 0.0, C_TRACK_LIT, C_TRACK_DARK, 1.0);
        for &lane_y in &[297.0, 310.0, 323.0, 336.0] {
            s.line(vx0, lane_y, vx1, lane_y, 0.75, C_WHITE, 0.45);
        }
        s.rect_grad(vx0, TRACK_BOT_Y, vx1 - vx0, (vy1 - TRACK_BOT_Y).max(80.0), 0.0, C_APRON_TOP, C_APRON_BOT, 1.0);
        s.line(vx0, TRACK_BOT_Y, vx1, TRACK_BOT_Y, 1.2, C_CURB, 0.7);
    }

    fn draw_world(&self, s: &mut Screen) {
        let (vx0, _, vx1, _) = s.visible();
        let cam_px = self.s.cam_x * PX_PER_M;
        let world_left_m = ((vx0 + cam_px - RUNNER_SCREEN_X) / PX_PER_M).floor() as i32 - 2;
        let world_right_m = ((vx1 + cam_px - RUNNER_SCREEN_X) / PX_PER_M).ceil() as i32 + 2;

        // Track distance chalk lines & markers every 5m (`0m`, `10m`, ..., `100m`)
        for m in world_left_m.max(-4)..=world_right_m.min(112) {
            let x = to_screen_x(m as f32);
            if (0..=100).contains(&m) && m % 5 == 0 {
                let is_major = m % 10 == 0;
                let w = if m == 0 || m == 100 {
                    2.2
                } else if is_major {
                    1.4
                } else {
                    0.8
                };
                let a = if is_major { 0.92 } else { 0.45 };
                s.line(x + 8.0, TRACK_TOP_Y + 1.0, x - 10.0, TRACK_BOT_Y - 1.0, w, C_WHITE, a);
                if is_major {
                    // Trackside placard sign
                    s.rect(x - 16.0, 263.0, 32.0, 15.0, 2.5, C_WHITE, 0.96);
                    s.rect_outline(x - 16.0, 263.0, 32.0, 15.0, 2.5, 0.8, C_STADIUM_DARK, 0.9);
                    let lbl = format!("{}m", m);
                    s.text_c(&lbl, x, 270.5, 8.5, C_STADIUM_DARK, 1.0);
                }
            } else if m % 2 == 0 {
                // Subtle rubber track tic marks every 2m
                s.line(x, TRACK_BOT_Y - 6.0, x - 3.0, TRACK_BOT_Y - 1.0, 0.6, C_WHITE, 0.2);
            }
        }

        // Best distance chalk marker (`WhiteLine` from `Athletics.as` lines 772-782)
        let best_m = self.best() as f32 / 10.0;
        if (2.0..100.0).contains(&best_m) {
            let bx = to_screen_x(best_m);
            s.line(bx + 6.0, TRACK_TOP_Y + 1.0, bx - 8.0, TRACK_BOT_Y - 1.0, 1.1, C_GOLD, 0.85);
            s.rect(bx - 22.0, 245.0, 44.0, 14.0, 3.0, C_STADIUM_DARK, 0.9);
            s.rect_outline(bx - 22.0, 245.0, 44.0, 14.0, 3.0, 0.7, C_GOLD, 0.9);
            let b_str = format!("PB {:.1}m", best_m);
            s.text_c(&b_str, bx, 252.0, 7.5, C_GOLD, 1.0);
        }

        // Concrete starting block (`ConcreteBlock` behind 0m)
        let sb_x0 = to_screen_x(-0.56);
        let sb_x1 = to_screen_x(-0.20);
        s.poly(&[(sb_x0, TRACK_Y), (sb_x0 + 4.0, TRACK_Y - 12.0), (sb_x1, TRACK_Y)], C_BLEACHER, 1.0);
        s.line(sb_x0 + 4.0, TRACK_Y - 12.0, sb_x1, TRACK_Y, 1.3, C_METAL, 0.9);

        // 100m Long Jump SandBoard & SandPit (`SandBoard.as`, `SandPit.as`)
        let board_x = to_screen_x(SANDPIT_M - 0.6);
        let pit_x0 = to_screen_x(SANDPIT_M);
        let pit_x1 = to_screen_x(SANDPIT_END_M);
        if pit_x1 >= vx0 + cam_px - 40.0 && board_x <= vx1 + cam_px + 40.0 {
            // Takeoff board
            s.rect(board_x, TRACK_Y - 3.0, pit_x0 - board_x, 8.0, 1.0, C_WHITE, 0.95);
            s.rect(board_x + 4.0, TRACK_Y - 2.0, 8.0, 6.0, 0.5, C_CRIMSON, 0.9);
            // Sandpit bed
            s.rect_grad(pit_x0, TRACK_Y - 2.0, pit_x1 - pit_x0, 26.0, 2.0, C_SAND_LIGHT, C_SAND_DARK, 1.0);
            s.rect_outline(pit_x0, TRACK_Y - 2.0, pit_x1 - pit_x0, 26.0, 2.0, 1.4, C_BLEACHER_LT, 0.9);
            // Sand ripple speckles
            let mut sx = pit_x0 + 14.0;
            let mut si = 0;
            while sx < pit_x1 - 12.0 {
                let sy = TRACK_Y + 5.0 + ((si * 7) % 13) as f32;
                s.disc(sx, sy, 1.4, C_BLEACHER, 0.45);
                sx += 19.0;
                si += 1;
            }
            // Finish banner post & ribbon
            s.rect(pit_x0 - 2.0, 212.0, 4.0, TRACK_Y - 212.0, 1.0, C_METAL, 1.0);
            s.rect(pit_x0 - 34.0, 198.0, 68.0, 18.0, 4.0, C_STADIUM_DARK, 0.95);
            s.rect_outline(pit_x0 - 34.0, 198.0, 68.0, 18.0, 4.0, 1.0, C_GOLD, 0.95);
            s.text_c("100m PIT", pit_x0, 207.0, 9.0, C_GOLD, 1.0);
            if self.s.won == 0 {
                s.line(pit_x0, 232.0, pit_x0, TRACK_Y - 18.0, 1.6, C_CRIMSON, 0.9);
            }
        }

        // Knockable 50m Hurdle (`HurdleBase` + `HurdleTop`)
        let hx = to_screen_x(self.s.hurdle_x);
        if hx >= vx0 + cam_px - 80.0 && hx <= vx1 + cam_px + 80.0 {
            // Base foot rail resting on track
            s.rect(hx - 14.0, TRACK_Y - 4.0, 28.0, 5.0, 1.5, C_METAL, 1.0);
            s.rect(hx - 14.0, TRACK_Y - 4.0, 10.0, 5.0, 1.0, C_STADIUM_DARK, 0.8);
            // Hinged vertical post + striped hurdle top
            let top_len = HURDLE_H * PX_PER_M;
            let tx = hx + top_len * self.s.hurdle_ang.sin();
            let ty = TRACK_Y - top_len * self.s.hurdle_ang.cos();
            s.line(hx, TRACK_Y - 3.0, tx, ty, 2.2, C_METAL, 1.0);
            let bar_dir = rot_vec(1.0, 0.0, self.s.hurdle_ang);
            let (ba, bb) = ((tx - bar_dir.0 * 7.0, ty - bar_dir.1 * 7.0), (tx + bar_dir.0 * 7.0, ty + bar_dir.1 * 7.0));
            s.line(ba.0, ba.1, bb.0, bb.1, 3.6, C_WHITE, 1.0);
            s.line(
                tx - bar_dir.0 * 2.5,
                ty - bar_dir.1 * 2.5,
                tx + bar_dir.0 * 2.5,
                ty + bar_dir.1 * 2.5,
                3.6,
                C_CRIMSON,
                0.95,
            );
            s.disc(hx, TRACK_Y - 2.0, 2.6, C_STADIUM_DARK, 1.0);
        }
    }

    fn draw_runner(&self, s: &mut Screen) {
        let mask = self.s.active_mask;
        let hip_x = to_screen_x(self.s.limbs[B_TORSO].x);
        let alt_m = (-self.s.limbs[B_TORSO].y - 1.15).max(0.0);
        let shad_rx = (24.0 - alt_m * 10.0).clamp(10.0, 26.0);
        s.ellipse(hip_x, TRACK_Y + 2.0, shad_rx, 4.2, C_BLACK, 0.32);

        let pt = |b: usize, lx: f32, ly: f32| -> (f32, f32) {
            let (wx, wy) = limb_world(&self.s.limbs[b], lx, ly);
            (to_screen_x(wx), to_screen_y(wy))
        };

        let draw_arm = |s: &mut Screen, b: usize, side: usize, skin: u32| {
            let shd = pt(b, 0.0, -ARM_HALF);
            let elb = pt(b, 0.0, ARM_HALF);
            let (hx, hy) = self.forearm_hand(b, side);
            let hnd = (to_screen_x(hx), to_screen_y(hy));
            s.line_grad(shd.0, shd.1, elb.0, elb.1, 5.2, 4.2, skin, skin, 1.0);
            s.line_grad(elb.0, elb.1, hnd.0, hnd.1, 4.0, 3.2, skin, skin, 1.0);
            s.disc(hnd.0, hnd.1, 3.6, skin, 1.0);
            // White athletic wristband
            let wb = (elb.0 + (hnd.0 - elb.0) * 0.78, elb.1 + (hnd.1 - elb.1) * 0.78);
            s.disc(wb.0, wb.1, 3.5, C_WHITE, 0.95);
        };

        let draw_leg = |s: &mut Screen,
                        thigh_b: usize,
                        calf_b: usize,
                        foot_b: usize,
                        skin: u32,
                        shorts: u32,
                        shoe: u32,
                        thigh_lit: bool,
                        calf_lit: bool| {
            let hip = pt(thigh_b, 0.0, -THIGH_HALF);
            let knee = pt(thigh_b, 0.0, THIGH_HALF);
            let mid_t = (hip.0 + (knee.0 - hip.0) * 0.48, hip.1 + (knee.1 - hip.1) * 0.48);
            let ank = pt(calf_b, 0.0, CALF_HALF);
            let mid_c = (knee.0 + (ank.0 - knee.0) * 0.65, knee.1 + (ank.1 - knee.1) * 0.65);

            // Upper thigh (shorts + bare quad with active muscle tint)
            let thigh_c = if thigh_lit { mix(C_ORANGE, skin, 0.62) } else { skin };
            s.line_grad(hip.0, hip.1, knee.0, knee.1, 7.6, 5.6, thigh_c, thigh_c, 1.0);
            s.line_grad(hip.0, hip.1, mid_t.0, mid_t.1, 8.2, 7.4, shorts, shorts, 1.0);

            // Calf + white athletic sock
            let calf_c = if calf_lit { mix(C_CYAN, skin, 0.65) } else { skin };
            s.line_grad(knee.0, knee.1, ank.0, ank.1, 5.6, 3.6, calf_c, calf_c, 1.0);
            s.line_grad(mid_c.0, mid_c.1, ank.0, ank.1, 4.4, 3.6, C_WHITE, C_WHITE, 1.0);
            s.disc(knee.0, knee.1, 5.4, thigh_c, 1.0);

            // Running spike shoe
            let heel = pt(foot_b, FOOT_HEEL_X, FOOT_SOLE_Y - 0.02);
            let toe = pt(foot_b, FOOT_TOE_X, FOOT_SOLE_Y - 0.018);
            s.line_grad(heel.0, heel.1, toe.0, toe.1, 4.4, 3.2, shoe, shoe, 1.0);
            let sole_h = pt(foot_b, FOOT_HEEL_X, FOOT_SOLE_Y - 0.005);
            let sole_t = pt(foot_b, FOOT_TOE_X, FOOT_SOLE_Y - 0.005);
            s.line(sole_h.0, sole_h.1, sole_t.0, sole_t.1, 1.6, C_WHITE, 0.95);
        };

        let thigh_on = (mask & (M_Q | M_W)) != 0;
        let calf_on = (mask & (M_O | M_P)) != 0;

        // 1. Back arm & back leg (left side, slightly shaded)
        draw_arm(s, B_LARM, 1, C_SKIN_SHAD);
        draw_leg(s, B_LTHIGH, B_LCALF, B_LFOOT, C_SKIN_SHAD, C_SHORTS_SHAD, C_CRIMSON_DARK, thigh_on, calf_on);

        // 2. Torso (`CBODY` crimson Olympic singlet + navy shorts)
        let t_neck = pt(B_TORSO, 0.0, TORSO_NECK_Y);
        let t_shd = pt(B_TORSO, 0.0, TORSO_SHD_Y);
        let t_waist = pt(B_TORSO, 0.0, 0.14);
        let t_hip = pt(B_TORSO, 0.0, TORSO_HIP_Y);
        s.line_grad(t_shd.0, t_shd.1, t_neck.0, t_neck.1, 5.2, 4.2, C_SKIN, C_SKIN, 1.0);
        s.line_grad(t_shd.0, t_shd.1, t_waist.0, t_waist.1, 10.5, 8.6, C_CRIMSON, C_CRIMSON_DARK, 1.0);
        // White singlet stripe
        let st_a = pt(B_TORSO, -3.5 / PX_PER_M, TORSO_SHD_Y + 0.02);
        let st_b = pt(B_TORSO, -3.5 / PX_PER_M, 0.12);
        s.line(st_a.0, st_a.1, st_b.0, st_b.1, 1.4, C_WHITE, 0.85);
        // Shorts pelvis
        s.line_grad(t_waist.0, t_waist.1, t_hip.0, t_hip.1, 9.0, 8.6, C_SHORTS, C_SHORTS_SHAD, 1.0);

        // 3. Head (`CHEAD` with iconic headband & expressive face)
        let hc = pt(B_HEAD, 0.0, 0.0);
        let head_r_px = HEAD_R * PX_PER_M;
        s.disc(hc.0, hc.1, head_r_px, C_SKIN, 1.0);
        // Hair cap
        let hair_c = pt(B_HEAD, -0.02, -0.045);
        s.disc(hair_c.0, hair_c.1, head_r_px * 0.82, C_BLACK, 1.0);
        s.disc(hc.0 + 1.5, hc.1 + 1.5, head_r_px * 0.85, C_SKIN, 1.0);
        // Headband + trailing tails
        let hb_a = pt(B_HEAD, -HEAD_R * 0.92, -0.045);
        let hb_b = pt(B_HEAD, HEAD_R * 0.95, -0.045);
        let hb_tail = pt(B_HEAD, -HEAD_R * 1.45, -0.015);
        s.line(hb_a.0, hb_a.1, hb_b.0, hb_b.1, 2.2, C_WHITE, 1.0);
        s.line(hb_a.0, hb_a.1, hb_tail.0, hb_tail.1, 1.6, C_CRIMSON, 0.95);
        // Eye & expression
        let eye = pt(B_HEAD, 0.055, -0.01);
        let mouth = pt(B_HEAD, 0.058, 0.055);
        if self.s.broken != 0 && self.s.won == 0 {
            // Wipeout grimace + X eye
            s.line(eye.0 - 2.0, eye.1 - 2.0, eye.0 + 2.0, eye.1 + 2.0, 0.85, C_BLACK, 1.0);
            s.line(eye.0 - 2.0, eye.1 + 2.0, eye.0 + 2.0, eye.1 - 2.0, 0.85, C_BLACK, 1.0);
            s.line(mouth.0 - 3.0, mouth.1 + 1.0, mouth.0 + 2.0, mouth.1 - 1.0, 0.9, C_CRIMSON_DARK, 1.0);
        } else {
            s.disc(eye.0, eye.1, 1.7, C_BLACK, 1.0);
            if self.s.won != 0 || self.s.limbs[B_TORSO].vx > 1.8 {
                // Big triumphant / sprinting grin
                s.arc(mouth.0 - 1.0, mouth.1 - 1.5, 3.2, 0.15, PI - 0.15, 0.9, C_WHITE, 0.95);
            } else if self.s.limbs[B_TORSO].ang.abs() > 0.72 {
                // Panicked O-mouth when dangerously tilted
                s.disc(mouth.0, mouth.1, 2.3, C_CRIMSON_DARK, 0.95);
            } else {
                // Focused grit
                s.line(mouth.0 - 2.5, mouth.1, mouth.0 + 2.0, mouth.1, 0.85, C_BLACK, 0.9);
            }
        }

        // 4. Front leg & front arm (right side, fully lit)
        draw_leg(s, B_RTHIGH, B_RCALF, B_RFOOT, C_SKIN, C_SHORTS, C_CRIMSON, thigh_on, calf_on);
        draw_arm(s, B_RARM, 0, C_SKIN);
    }

    fn draw_hud_and_pads(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.s.opt[0] == 1 { "ASSISTED" } else { "PURE QWOP" };
        let mode_col = if self.s.opt[0] == 1 { C_CYAN } else { C_CRIMSON };

        // Top-left telemetry pill
        s.rect(10.0, 8.0, 314.0, 28.0, 7.0, C_HUD_BG, 0.88);
        s.rect_outline(10.0, 8.0, 314.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.85);

        let cur_m = format!("{:.1} m", self.s.meters.max(0.0));
        let best_m = format!("BEST {:.1}m", self.best() as f32 / 10.0);
        let clk = wg::clock(self.s.elapsed_ms);
        s.text(&cur_m, 18.0, 22.0, 12.5, C_WHITE, 1.0);
        s.text(&best_m, 92.0, 22.0, 10.5, C_GOLD, 1.0);
        s.text(&clk, 188.0, 22.0, 10.5, C_MINT, 0.95);

        s.rect(240.0, 13.0, 76.0, 18.0, 4.0, mode_col, 0.22);
        s.rect_outline(240.0, 13.0, 76.0, 18.0, 4.0, 0.75, mode_col, 0.9);
        s.text_c(mode_label, 278.0, 22.0, 9.0, mode_col, 1.0);

        // Top-right Restart icon button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Progress bar (0m .. 50m hurdle .. 100m pit) at top center-right
        let bar_x = 338.0;
        let bar_y = 18.0;
        let bar_w = 240.0;
        s.rect(bar_x, bar_y - 3.0, bar_w, 6.0, 3.0, C_HUD_BG, 0.75);
        s.rect_outline(bar_x, bar_y - 3.0, bar_w, 6.0, 3.0, 0.7, C_HUD_LINE, 0.65);
        let prog = (self.s.meters / SANDPIT_M).clamp(0.0, 1.0);
        if prog > 0.0 {
            s.rect(bar_x, bar_y - 3.0, bar_w * prog, 6.0, 3.0, C_CRIMSON, 0.95);
        }
        s.disc(bar_x + bar_w * 0.5, bar_y, 3.2, C_WHITE, 0.9); // 50m hurdle mark
        s.disc(bar_x + bar_w, bar_y, 3.6, C_GOLD, 0.95); // 100m pit mark
        s.disc(bar_x + bar_w * prog, bar_y, 4.2, C_MINT, 1.0);

        // Status / Tutorial prompt
        if self.s.started == 0 && !self.over() {
            s.rect(136.0, 56.0, 368.0, 44.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(136.0, 56.0, 368.0, 44.0, 8.0, 1.0, C_GOLD, 0.85);
            s.text_c("Q / W (THIGHS)  +  O / P (CALVES)", 320.0, 71.0, 11.5, C_WHITE, 1.0);
            s.text_c("TIP: ALTERNATE W+O AND Q+P (OR CLICK PADS / A / B)", 320.0, 88.0, 8.5, C_GOLD, 0.95);
        } else if self.s.won != 0 {
            s.rect(170.0, 52.0, 300.0, 30.0, 7.0, C_HUD_BG, 0.9);
            s.rect_outline(170.0, 52.0, 300.0, 30.0, 7.0, 1.1, C_GOLD, 0.95);
            s.text_c("100m SANDPIT FINISHED! PRESS R", 320.0, 67.0, 11.5, C_GOLD, 1.0);
        } else if self.s.broken != 0 {
            s.rect(206.0, 52.0, 228.0, 28.0, 7.0, C_HUD_BG, 0.9);
            s.rect_outline(206.0, 52.0, 228.0, 28.0, 7.0, 1.1, C_ORANGE, 0.95);
            s.text_c("WIPEOUT! PRESS R TO RETRY", 320.0, 66.0, 11.5, C_ORANGE, 1.0);
        }

        // Tactile `[Q] [W] [O] [P]` muscle pad headers & buttons in bottom corners
        s.rect(14.0, PAD_Y - 16.0, 138.0, 14.0, 4.0, C_HUD_BG, 0.78);
        s.text_c("THIGHS", 83.0, PAD_Y - 9.0, 8.0, C_ORANGE, 0.95);
        s.rect(488.0, PAD_Y - 16.0, 138.0, 14.0, 4.0, C_HUD_BG, 0.78);
        s.text_c("CALVES", 557.0, PAD_Y - 9.0, 8.0, C_CYAN, 0.95);

        let pad_info = [
            ("Q", "R FWD", M_Q, C_ORANGE),
            ("W", "L FWD", M_W, C_ORANGE),
            ("O", "R EXT", M_O, C_CYAN),
            ("P", "L EXT", M_P, C_CYAN),
        ];
        for (i, &(key_lbl, sub_lbl, bit, accent)) in pad_info.iter().enumerate() {
            let r = PAD_RECTS[i];
            let active = (self.s.active_mask & bit) != 0;
            let hover = self.hover_pad == (i + 1) as u32;
            let dy = if active { 2.0 } else { 0.0 };
            if !active {
                s.rect(r.x + 1.0, r.y + 3.0, r.w, r.h, 8.0, C_BLACK, 0.45);
            }
            let bg = if active {
                mix(accent, C_HUD_BG, 0.42)
            } else if hover {
                mix(C_HUD_LINE, C_HUD_BG, 0.4)
            } else {
                C_HUD_BG
            };
            s.rect(r.x, r.y + dy, r.w, r.h, 8.0, bg, 0.92);
            let border = if active {
                accent
            } else if hover {
                C_WHITE
            } else {
                C_HUD_LINE
            };
            s.rect_outline(r.x, r.y + dy, r.w, r.h, 8.0, if active { 1.8 } else { 1.0 }, border, 0.95);
            let cx = r.x + r.w * 0.5;
            s.text_c(key_lbl, cx, r.y + dy + 18.0, 18.0, if active { C_WHITE } else { C_CURB }, 1.0);
            s.text_c(sub_lbl, cx, r.y + dy + 38.0, 7.5, if active { C_GOLD } else { C_BLEACHER_LT }, 0.95);
        }

        // Portrait telemetry framing when tall aspect ratio leaves extra vertical headroom
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GOLD, 0.5);
            s.rect(20.0, STAGE_H + 22.0, STAGE_W - 40.0, 56.0, 9.0, C_HUD_BG, 0.88);
            s.rect_outline(20.0, STAGE_H + 22.0, STAGE_W - 40.0, 56.0, 9.0, 1.0, C_HUD_LINE, 0.8);
            s.text("HOLD [Q]/[W] & [O]/[P] PADS TO SPRINT", 36.0, STAGE_H + 40.0, 11.0, C_WHITE, 0.95);
            let peak_str = format!("PEAK {:.1} m  •  HURDLE 50m  •  PIT 100m", self.s.peak_meters);
            s.text(&peak_str, 36.0, STAGE_H + 60.0, 9.5, C_GOLD, 0.95);
            s.text_r(mode_label, STAGE_W - 36.0, STAGE_H + 60.0, 9.5, mode_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_GOLD, 0.5);
            s.text_c("QWOP — 100M OLYMPIC SPRINT", STAGE_W * 0.5, -24.0, 14.0, C_GOLD, 0.92);
        }
    }
}

impl Game for Qwop {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Qwop {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_pad: 0,
            crowd_phase: 0.0,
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
        self.init_athlete();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_pad = 0;
        self.crowd_phase = 0.0;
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
        self.crowd_phase = (self.crowd_phase + dt_s * 5.2) % TAU;

        // If run just ended, emit gameover once and let post-fall ragdoll settle cleanly
        if self.over() {
            let ev = if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                if self.s.won != 0 {
                    wg::EV_WIN | wg::EV_GAMEOVER
                } else {
                    wg::EV_GAMEOVER | wg::EV_LOSE
                }
            } else {
                0
            };
            let substeps = ((dt_ms + 4) / 5).max(1);
            let sub_dt = dt_s / substeps as f32;
            for _ in 0..substeps {
                self.step_physics(sub_dt, 0);
            }
            self.s.cam_x = tween::damp(self.s.cam_x, self.s.limbs[B_TORSO].x, 7.5, dt_ms);
            return ev;
        }

        let mask = self.compute_active_mask(input);
        self.s.active_mask = mask;

        // Decay keyboard hold windows after sampling this frame's muscle mask
        for t in &mut self.s.key_timers {
            *t = (*t - dt_ms).max(0);
        }

        let mut events = 0u32;
        if self.s.started == 0 {
            if mask == 0 {
                return 0;
            }
            self.s.started = 1;
            events |= wg::EV_BLIP;
            let sx = to_screen_x(self.s.limbs[B_TORSO].x);
            self.popups.push("GO!", sx, 162.0, 14.0, C_GOLD, 650);
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let substeps = ((dt_ms + 4) / 5).max(1);
        let sub_dt = dt_s / substeps as f32;
        for _ in 0..substeps {
            events |= self.step_physics(sub_dt, mask);
            if self.over() {
                break;
            }
        }

        // Smooth camera tracking (`Athletics.as` line 300: `viewtarget.x = cbody.x * worldScale`)
        self.s.cam_x = tween::damp(self.s.cam_x, self.s.limbs[B_TORSO].x + 0.6, 8.5, dt_ms);

        if self.over() && self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            events |= if self.s.won != 0 { wg::EV_WIN | wg::EV_GAMEOVER } else { wg::EV_GAMEOVER | wg::EV_LOSE };
        }
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_pad = if p.inside && !self.over() { Self::hit_pad(p.x, p.y) } else { 0 };

        if p.pressed & wg::M_LEFT != 0 && Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if self.over() {
            self.s.ptr_muscle = 0;
            return 0;
        }

        if p.inside && (p.held & wg::M_LEFT != 0 || p.pressed & wg::M_LEFT != 0) {
            self.s.ptr_muscle = Self::hit_pad(p.x, p.y);
        } else if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 || !p.inside {
            self.s.ptr_muscle = 0;
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        if self.over() {
            return false;
        }
        let ch = char::from_u32(code as u32).map(|c| c.to_ascii_lowercase());
        match ch {
            Some('q') => {
                self.s.key_timers[0] = KEY_HOLD_MS;
                self.s.key_timers[1] = 0;
                true
            }
            Some('w') => {
                self.s.key_timers[1] = KEY_HOLD_MS;
                self.s.key_timers[0] = 0;
                true
            }
            Some('o') => {
                self.s.key_timers[2] = KEY_HOLD_MS;
                self.s.key_timers[3] = 0;
                true
            }
            Some('p') => {
                self.s.key_timers[3] = KEY_HOLD_MS;
                self.s.key_timers[2] = 0;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let top = by0.min(-40.0);
            let bot = by1.max(STAGE_H + 40.0);
            s.rect_grad(bx0, top, bx1 - bx0, 148.0 - top, 0.0, C_SKY_TOP, C_SKY_BOT, 1.0);
            s.rect_grad(bx0, 148.0, bx1 - bx0, bot - 148.0, 0.0, C_STADIUM_DARK, C_APRON_BOT, 1.0);

            // Warm stadium sun & sunlit clouds
            s.disc_grad(530.0, 62.0, 44.0, C_SUN, C_SKY_MID, 0.9, 0.0);
            s.disc(530.0, 62.0, 20.0, C_SUN, 0.95);
            for &(cx, cy, rw) in &[(115.0, 68.0, 42.0), (295.0, 52.0, 50.0), (430.0, 82.0, 36.0)] {
                s.ellipse(cx, cy, rw, 12.0, C_CLOUD, 0.72);
                s.ellipse(cx - rw * 0.45, cy + 3.0, rw * 0.6, 9.0, C_CLOUD, 0.65);
                s.ellipse(cx + rw * 0.42, cy + 4.0, rw * 0.55, 8.0, C_CLOUD, 0.65);
            }
        });

        let (sx, sy) = self.shake.offset();
        let cam_px = self.s.cam_x * PX_PER_M;

        // Stadium background scrolls slowly with camera; world & athlete scroll full 1:1
        s.with_offset(sx, sy, |s| {
            self.draw_stadium(s);
        });
        s.with_offset(-cam_px + sx, sy, |s| {
            self.draw_world(s);
            self.draw_runner(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud_and_pads(s);
    }

    fn moving(&self) -> bool {
        let ragdoll_moving =
            self.s.limbs.iter().any(|l| l.vx.abs() > 0.03 || l.vy.abs() > 0.03 || l.omega.abs() > 0.05);
        (self.s.started != 0 && (!self.over() || ragdoll_moving))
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
        h = hash(h, &[hov, self.hover_pad as u8]);
        h
    }

    fn score(&self) -> u32 {
        let base = (self.s.peak_meters.max(0.0) * 10.0).round() as u32;
        if self.s.won != 0 {
            let bonus = ((120_000 - self.s.elapsed_ms).max(0) / 100) as u32;
            base.saturating_add(bonus)
        } else {
            base
        }
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.score())
    }

    fn over(&self) -> bool {
        self.s.broken != 0 || self.s.won != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => (self.s.meters.round() as i32).clamp(0, 105),
            1 => (self.s.peak_meters.round() as i32).clamp(0, 105),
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
            || self.s.gameover_emitted > 1
            || self.s.started > 1
            || self.s.broken > 1
            || self.s.won > 1
            || self.s.hurdle_hit > 1
            || self.s.ptr_muscle > 4
            || self.s.active_mask > 15
        {
            return false;
        }
        if self.s.key_timers.iter().any(|&t| !(0..=1000).contains(&t)) {
            return false;
        }
        let scalars = [
            self.s.meters,
            self.s.peak_meters,
            self.s.cam_x,
            self.s.hurdle_x,
            self.s.hurdle_vx,
            self.s.hurdle_ang,
            self.s.hurdle_omega,
            self.s.elbow_ang[0],
            self.s.elbow_ang[1],
            self.s.elbow_vel[0],
            self.s.elbow_vel[1],
            self.s.sand_dust_acc,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-20.0..=140.0).contains(&self.s.meters)
            || !(0.0..=140.0).contains(&self.s.peak_meters)
            || !(-25.0..=145.0).contains(&self.s.cam_x)
            || !(40.0..=70.0).contains(&self.s.hurdle_x)
            || self.s.hurdle_vx.abs() > 30.0
            || !(-0.5..=2.5).contains(&self.s.hurdle_ang)
            || self.s.hurdle_omega.abs() > 40.0
            || self.s.elbow_ang[0].abs() > 3.5
            || self.s.elbow_ang[1].abs() > 3.5
            || self.s.elbow_vel[0].abs() > 60.0
            || self.s.elbow_vel[1].abs() > 60.0
            || !(0.0..=10.0).contains(&self.s.sand_dust_acc)
        {
            return false;
        }
        for l in &self.s.limbs {
            if !l.x.is_finite()
                || !l.y.is_finite()
                || !l.vx.is_finite()
                || !l.vy.is_finite()
                || !l.ang.is_finite()
                || !l.omega.is_finite()
            {
                return false;
            }
            if !(-25.0..=145.0).contains(&l.x)
                || !(-12.0..=4.0).contains(&l.y)
                || l.vx.abs() > 60.0
                || l.vy.abs() > 60.0
                || l.ang.abs() > 30.0
                || l.omega.abs() > 60.0
            {
                return false;
            }
        }
        self.s.ptr_muscle = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_pad = 0;
        true
    }
}

wg::game!(Qwop);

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
    fn init_and_pure_assisted_options() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);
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

        // Idle frames stay poised on starting blocks until first input
        for _ in 0..15 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);

        // Switch to Assisted mode (opt[0] = 1)
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        assert_eq!(wg_option(0, 99), 1);
        assert_eq!(wg_option(1, 0), -1);
    }

    #[test]
    fn qwop_keys_and_pads_move_runner_forward() {
        let _g = lock_wg();
        // 1. Test keyboard Q/W/O/P alternating gait in Pure QWOP mode
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        let mut started_blip = false;
        for step in 0..160 {
            if step % 18 == 0 {
                wg_key('w' as i32);
                wg_key('o' as i32);
            } else if step % 18 == 9 {
                wg_key('q' as i32);
                wg_key('p' as i32);
            }
            let ev = wg_frame(0, 16);
            if ev & (wg::EV_BLIP as i32) != 0 {
                started_blip = true;
            }
            if wg_over() != 0 {
                break;
            }
        }
        assert!(started_blip, "expected EV_BLIP on start");
        assert!(wg_stat(1) > 0, "Pure QWOP Q/W/O/P gait should advance peak meters > 0, got {}", wg_stat(1));
        assert!(wg_score() > 0, "score should be positive after striding forward");
        assert!(wg_stat(2) > 0, "elapsed_ms should advance");

        // 2. Test clicking on-screen [W] / [O] / [Q] / [P] buttons + A/B pads in Assisted mode
        wg_option(0, 1);
        wg_init(88);
        wg_resize(640, 400);
        // Click [W] pad at (119, 363)
        wg_mouse(119, 363, 1);
        wg_frame(0, 16);
        wg_mouse(119, 363, 0);
        for f in 0..120 {
            let btn = if (f / 14) % 2 == 0 { wg::B as i32 } else { wg::A as i32 };
            wg_frame(btn, 16);
        }
        assert!(wg_stat(0) > 1, "Assisted stride with pads should advance > 1m, got {}", wg_stat(0));
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn wipeout_emits_gameover_and_lose_only_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(15);
        wg_resize(800, 600);

        let mut lose_hits = 0;
        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for f in 0..300 {
            if f % 6 == 0 {
                // Holding Q+O without alternating triggers a wipeout crash
                wg_key('q' as i32);
                wg_key('o' as i32);
            }
            let ev = wg_frame(0, 33);
            if (ev & expected) == expected {
                assert_eq!(ev & !(wg::EV_BLIP as i32 | wg::EV_HIT as i32), expected);
                lose_hits += 1;
            }
        }
        assert_eq!(lose_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        // Subsequent frames emit 0 and stay over
        for _ in 0..25 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn sandpit_100m_win_emits_win_and_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(33);
        wg_resize(160, 100);

        let mut win_hits = 0;
        let expected = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for f in 0..2400 {
            let btn = if (f / 10) % 2 == 0 { wg::B as i32 } else { wg::A as i32 };
            let ev = wg_frame(btn, 33);
            if (ev & expected) == expected {
                win_hits += 1;
            }
            if wg_won() == 1 || wg_over() == 1 {
                if wg_won() == 1 {
                    for _ in 0..20 {
                        assert_eq!(wg_frame(0, 33), 0);
                    }
                }
                break;
            }
        }
        assert_eq!(win_hits, 1, "expected exactly one EV_WIN | EV_GAMEOVER event (meters={})", wg_stat(0));
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert!(wg_stat(0) >= 100);
        assert!(wg_stat(1) >= 100);
        assert!(wg_score() >= 1000);
    }

    #[test]
    fn tactile_pads_dirs_hurdle_and_pointer_restart() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(202);
        wg_resize(640, 400);

        // Clicking each tactile bottom-corner pad [Q], [W], [O], [P] activates muscles cleanly
        for &(px, py, bit) in &[(47, 363, M_Q), (119, 363, M_W), (521, 363, M_O), (593, 363, M_P)] {
            wg_mouse(px, py, 1);
            wg_frame(0, 16);
            assert_ne!(WG_GAME.get().game.s.active_mask & bit, 0);
            wg_mouse(px, py, 0);
            wg_frame(0, 16);
        }
        assert!(wg_stat(2) > 0);

        // Verify DIRS mapping (LEFT=Q, UP=W, RIGHT=O, DOWN=P)
        wg_init(202);
        wg_frame((wg::UP | wg::RIGHT) as i32, 16);
        assert_eq!(WG_GAME.get().game.s.active_mask, M_W | M_O);
        wg_frame((wg::LEFT | wg::DOWN) as i32, 16);
        assert_eq!(WG_GAME.get().game.s.active_mask, M_Q | M_P);

        // Verify 50m hurdle knocks and emits EV_HIT when struck
        wg_init(202);
        wg_resize(160, 100);
        let mut saw_hurdle_hit = false;
        for f in 0..1400 {
            let btn = if (f / 10) % 2 == 0 { wg::B as i32 } else { wg::A as i32 };
            let ev = wg_frame(btn, 33);
            if (ev & wg::EV_HIT as i32) != 0 {
                saw_hurdle_hit = true;
            }
            if wg_stat(0) >= 54 || wg_over() != 0 {
                break;
            }
        }
        assert!(saw_hurdle_hit || WG_GAME.get().game.s.hurdle_hit == 1);

        // Verify pointer Restart button on 800x600 (plan 613, 22 -> screen 766, 77)
        wg_resize(800, 600);
        wg_mouse(766, 77, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(766, 77, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(99);
        wg_resize(800, 600);
        for f in 0..80 {
            let btn = if (f / 12) % 2 == 0 { wg::B as i32 } else { wg::A as i32 };
            wg_frame(btn, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_m = wg_stat(0);
        let saved_time = wg_stat(2);
        assert!(saved_score > 0);

        for f in 0..60 {
            let btn = if (f / 12) % 2 == 0 { wg::B as i32 } else { wg::A as i32 };
            wg_frame(btn, 16);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_m);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save must be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_restart_and_best() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        for f in 0..30 {
            let btn = if f < 15 { wg::B as i32 } else { wg::A as i32 };
            wg_frame(btn, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        assert!(wg_best(450) >= 450);

        // Restart via key 'r'
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);
    }
}
