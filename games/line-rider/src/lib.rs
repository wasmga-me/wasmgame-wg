//! Line Rider — native `wasmgame-wg` port decoded from `Line_Rider_2.swf`
//! (`flash/decoded/line-rider/meta.json`, stage `800x600` @ 40 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `scripts/scripts/__Packages/Point.as` & `PointAirFri.as`: Verlet integration
//!   (`dx = x - vx + a.x; dy = y - vy + a.y; vx = x; vy = y; x += dx; y += dy`),
//!   per-node surface friction `[0.8, 0, 0, 0, 0.8, 0.8, 0.1, 0.1, 0, 0]`, and
//!   scarf `AIR_FRICTION = 0.9` with velocity-proportional flutter.
//! - `scripts/scripts/__Packages/Stick.as`, `BindStick.as`, `RepellStick.as`, `Shal.as`:
//!   10-node sled & rider rig, 6 rigid sled sticks, 5 rider limb sticks,
//!   8 breakable `BindStick` bindings (`ENDURANCE = 0.057`), 2 `RepellStick` leg
//!   minimum-distance braces (`restLength * 0.5`), and 6 one-way `Shal` scarf links.
//! - `scripts/scripts/__Packages/FloorBase.as`, `Floor.as`, `FloorAcc.as`, `FloorScenery.as`:
//!   directional normal collision inside `FloorBase.zone = 20 * SCALEDOWN`,
//!   concave joint limit extension `LIM = min(0.25, zone / dst)`,
//!   Blue normal (`type = 0`, `#0066FF`), Red booster (`type = 1`, `#CC0000`, `ACC = 0.1`
//!   tangent impulse with directional chevron), and Green scenery (`type = 2`, `#00CC00`).
//! - `scripts/scripts/frame_2/DoAction.as`: `ITERATE = 6`, `SCALEDOWN = 0.5`,
//!   `GRAVITY = 0.35 * SCALEDOWN`, initial horizontal velocity `0.8 * SCALEDOWN`,
//!   `SNAP_DISTANCE = 14`, `ERASER_SIZE = 5`, sled/rider inversion crash checks,
//!   and scarf colors `#FFFFFF` / `#D20102`.

use core::f32::consts::{FRAC_PI_2, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{closest_on_seg, dist_to_seg};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Vec2};

const SAVE_VERSION: u32 = 0x4C52_0002;
const FLASH_FPS: f32 = 40.0;
// Fixed 80 Hz Verlet step (2x Flash 40 fps) preserves exact Flash parabolic arc
// (`a_half = a_40 / 4`) while keeping max displacement below `COLLISION_ZONE` (no tunneling).
const PHYS_SUB_HZ: f32 = FLASH_FPS * 2.0;
const PHYS_TICK_MS: f32 = 1000.0 / PHYS_SUB_HZ;

const STAGE_W: f32 = 800.0;
const STAGE_H: f32 = 600.0;

// World scale = 2x Flash `SCALEDOWN = 0.5` (matches Flash `INVSCALE = 200` display size at zoom 1.0)
const GRAVITY_40: f32 = 0.35;
const GRAVITY_TICK: f32 = GRAVITY_40 * 0.25;
const INIT_VX_TICK: f32 = 0.8 * 0.5;
const BOOST_ACC_TICK: f32 = 0.14;
const COLLISION_ZONE: f32 = 20.0;
const ITERATE: usize = 6;
const ENDURANCE: f32 = 0.057;
const SCARF_AIR_FRICTION: f32 = 0.9486833; // sqrt(0.9) for 80 Hz substeps
const MAX_TICK_SPEED: f32 = 16.0;

const SNAP_DIST_PX: f32 = 14.0;
const ERASER_RAD_PX: f32 = 11.0;
const MIN_SEG_LEN_PX: f32 = 6.0;
const CHAIN_SEG_LEN_PX: f32 = 18.0;
const MAX_SEG_LEN: f32 = 180.0;

const ZOOM_MIN: f32 = 0.35;
const ZOOM_MAX: f32 = 2.2;

const MAX_LINES: usize = 320;
const NUM_NODES: usize = 10;
const NUM_SCARF: usize = 6;

const LINE_BLUE: u32 = 0;
const LINE_RED: u32 = 1;
const LINE_GREEN: u32 = 2;

const FLAG_INV: u32 = 1;
const FLAG_EXT_PREV: u32 = 2;
const FLAG_EXT_NEXT: u32 = 4;

const TOOL_BLUE: u32 = 0;
const TOOL_RED: u32 = 1;
const TOOL_GREEN: u32 = 2;
const TOOL_ERASER: u32 = 3;
const TOOL_PAN: u32 = 4;

const SIM_EDIT: u32 = 0;
const SIM_PLAY: u32 = 1;
const SIM_PAUSE: u32 = 2;
const SIM_CRASH: u32 = 3;

const HUD_RIGHT: f32 = STAGE_W - 14.0;
const HUD_BTN_Y: f32 = 27.0;
const DOCK_Y: f32 = STAGE_H - 44.0;

const HIT_ZOOM_OUT: u32 = 10;
const HIT_ZOOM_RESET: u32 = 11;
const HIT_ZOOM_IN: u32 = 12;

// Classic Line Rider 2 sketchbook palette anchored to `flash/decoded/line-rider/meta.json`
const C_PAPER_TOP: u32 = hex(0xf6f8fc);
const C_PAPER_BOT: u32 = hex(0xffffff);
const C_GRID_MINOR: u32 = hex(0xe7edf6);
const C_GRID_MAJOR: u32 = hex(0xd1dbe8);
const C_INK: u32 = hex(0x141820);
const C_CHARCOAL: u32 = hex(0x2d2d2d);
const C_GRAY: u32 = hex(0x848484);
const C_BLUE: u32 = hex(0x0055ff);
const C_RED: u32 = hex(0xcc0000);
const C_SCARF_RED: u32 = hex(0xd20102);
const C_GREEN: u32 = hex(0x00cc33);
const C_GREEN_DARK: u32 = hex(0x008822);
const C_GOLD: u32 = hex(0xffb828);
const C_ORANGE: u32 = hex(0xff6b1a);
const C_SKIN: u32 = hex(0xffe0c4);
const C_SKIN_BLUSH: u32 = hex(0xf4948a);
const C_SLED_DECK: u32 = hex(0x2b6cb0);
const C_PARKA: u32 = hex(0xffffff);
const C_TRAIL: u32 = hex(0x66a3ff);
const C_HUD_BG: u32 = hex(0x1b2432);
const C_HUD_LINE: u32 = hex(0x4f6d92);
const C_WHITE: u32 = hex(0xffffff);
const C_ERASER_PINK: u32 = hex(0xf06478);

// Authentic Line Rider 10-node rider/sled layout (2x Flash SCALEDOWN=0.5)
const NODE_POS: [(f32, f32); NUM_NODES] = [
    (0.0, 0.0),    // 0: sled back-top
    (0.0, 10.0),   // 1: sled back-runner
    (30.0, 10.0),  // 2: sled front-runner
    (35.0, 0.0),   // 3: sled nose-tip
    (10.0, 0.0),   // 4: rider hip
    (10.0, -11.0), // 5: rider shoulder/neck
    (23.0, -10.0), // 6: left hand
    (23.0, -10.0), // 7: right hand
    (20.0, 10.0),  // 8: left foot
    (20.0, 10.0),  // 9: right foot
];

const NODE_FRICTION: [f32; NUM_NODES] = [0.8, 0.0, 0.0, 0.0, 0.8, 0.8, 0.1, 0.1, 0.0, 0.0];

const SCARF_POS: [(f32, f32); NUM_SCARF] =
    [(7.0, -10.0), (3.0, -10.0), (0.0, -10.0), (-4.0, -10.0), (-7.0, -10.0), (-11.0, -10.0)];

// Rigid structural sticks (6 sled + 5 rider limbs)
const RIGID_STICKS: [(usize, usize); 11] =
    [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (3, 1), (5, 4), (5, 6), (5, 7), (4, 8), (4, 9)];

// Breakable BindSticks binding rider to sled
const BIND_STICKS: [(usize, usize); 8] = [(0, 4), (1, 4), (2, 4), (5, 0), (3, 6), (3, 7), (8, 2), (9, 2)];

// Minimum-distance RepellSticks (shoulder to feet)
const REPELL_STICKS: [(usize, usize); 2] = [(5, 8), (5, 9)];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TrackLine {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub kind: u32,
    pub flags: u32,
}
unsafe impl Plain for TrackLine {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct VerletNode {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dx: f32,
    pub dy: f32,
}
unsafe impl Plain for VerletNode {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub elapsed_ms: i32,
    pub gameover_emitted: u32,
    pub sim_state: u32,
    pub tool: u32,
    pub crashed: u32,
    pub line_count: u32,
    pub max_dist: u32,
    pub top_speed: u32,
    pub start_x: f32,
    pub start_y: f32,
    pub accum_ms: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub cam_zoom: f32,
    pub rider_dist_total: f32,
    pub cur_speed: f32,
    pub nodes: [VerletNode; NUM_NODES],
    pub scarf: [VerletNode; NUM_SCARF],
    pub lines: [TrackLine; MAX_LINES],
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
            sim_state: SIM_EDIT,
            tool: TOOL_BLUE,
            crashed: 0,
            line_count: 0,
            max_dist: 0,
            top_speed: 0,
            start_x: 110.0,
            start_y: 190.0,
            accum_ms: 0.0,
            cam_x: 400.0,
            cam_y: 300.0,
            cam_zoom: 1.0,
            rider_dist_total: 0.0,
            cur_speed: 0.0,
            nodes: [VerletNode::default(); NUM_NODES],
            scarf: [VerletNode::default(); NUM_SCARF],
            lines: [TrackLine::default(); MAX_LINES],
        }
    }
}

pub struct LineRider {
    s: Save,
    trail: Trail<40>,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_tool: Option<u32>,
    last_ptr: Option<(f32, f32)>,
    cursor_world: Option<(f32, f32)>,
    draw_active: bool,
    draw_x1: f32,
    draw_y1: f32,
    pan_active: bool,
    pan_last: (f32, f32),
    erase_active: bool,
    restart_armed: bool,
    pinch_last: Option<f32>,
    rigid_rest: [f32; 11],
    bind_rest: [f32; 8],
    repell_rest: [f32; 2],
    scarf_rest: [f32; NUM_SCARF],
}

impl Default for LineRider {
    fn default() -> Self {
        Self::new()
    }
}

impl LineRider {
    fn compute_rest_lengths() -> ([f32; 11], [f32; 8], [f32; 2], [f32; NUM_SCARF]) {
        let dist = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let mut rigid = [0.0f32; 11];
        for (i, &(a, b)) in RIGID_STICKS.iter().enumerate() {
            rigid[i] = dist(NODE_POS[a], NODE_POS[b]);
        }
        let mut bind = [0.0f32; 8];
        for (i, &(a, b)) in BIND_STICKS.iter().enumerate() {
            bind[i] = dist(NODE_POS[a], NODE_POS[b]);
        }
        let mut repell = [0.0f32; 2];
        for (i, &(a, b)) in REPELL_STICKS.iter().enumerate() {
            repell[i] = dist(NODE_POS[a], NODE_POS[b]) * 0.5;
        }
        let mut scarf = [0.0f32; NUM_SCARF];
        scarf[0] = dist(NODE_POS[5], SCARF_POS[0]);
        for i in 1..NUM_SCARF {
            scarf[i] = dist(SCARF_POS[i - 1], SCARF_POS[i]);
        }
        (rigid, bind, repell, scarf)
    }

    fn controls_row(&self) -> controls::Row {
        let play_icon = if self.s.sim_state == SIM_PLAY { Icon::Pause } else { Icon::Go };
        controls::row(&[play_icon, Icon::Undo, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn tool_rect(idx: usize) -> Rect {
        Rect::new(12.0 + idx as f32 * 70.0, DOCK_Y, 64.0, 32.0)
    }

    fn zoom_rects() -> (Rect, Rect, Rect) {
        (
            Rect::new(368.0, DOCK_Y, 28.0, 32.0),
            Rect::new(400.0, DOCK_Y, 52.0, 32.0),
            Rect::new(456.0, DOCK_Y, 28.0, 32.0),
        )
    }

    fn hit_toolbar(px: f32, py: f32) -> Option<u32> {
        for i in 0..5 {
            if Self::tool_rect(i).contains(px, py) {
                return Some(i as u32);
            }
        }
        let (r_out, r_rst, r_in) = Self::zoom_rects();
        if r_out.contains(px, py) {
            return Some(HIT_ZOOM_OUT);
        }
        if r_rst.contains(px, py) {
            return Some(HIT_ZOOM_RESET);
        }
        if r_in.contains(px, py) {
            return Some(HIT_ZOOM_IN);
        }
        None
    }

    fn on_hud(&self, px: f32, py: f32) -> bool {
        if self.controls_row().hit(px, py).is_some() {
            return true;
        }
        if Self::hit_toolbar(px, py).is_some() {
            return true;
        }
        // Top HUD card or bottom dock strip
        let top_bar = Rect::new(10.0, 8.0, 456.0, 38.0);
        let dock_bar = Rect::new(8.0, DOCK_Y - 4.0, 480.0, 40.0);
        top_bar.contains(px, py) || dock_bar.contains(px, py)
    }

    fn plan_to_world(&self, px: f32, py: f32) -> (f32, f32) {
        let z = self.s.cam_zoom.max(ZOOM_MIN);
        (self.s.cam_x + (px - STAGE_W * 0.5) / z, self.s.cam_y + (py - STAGE_H * 0.5) / z)
    }

    fn reset_rider_to_start(&mut self) {
        self.s.crashed = 0;
        self.s.accum_ms = 0.0;
        self.s.rider_dist_total = 0.0;
        self.s.cur_speed = 0.0;
        self.s.max_dist = 0;
        self.s.top_speed = 0;
        self.s.elapsed_ms = 0;
        for (i, &(nx, ny)) in NODE_POS.iter().enumerate() {
            let x = self.s.start_x + nx;
            let y = self.s.start_y + ny;
            self.s.nodes[i] = VerletNode { x, y, vx: x - INIT_VX_TICK, vy: y, dx: INIT_VX_TICK, dy: 0.0 };
        }
        for (i, &(sx, sy)) in SCARF_POS.iter().enumerate() {
            let x = self.s.start_x + sx;
            let y = self.s.start_y + sy;
            self.s.scarf[i] = VerletNode { x, y, vx: x - INIT_VX_TICK, vy: y, dx: INIT_VX_TICK, dy: 0.0 };
        }
        self.trail.reset();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
    }

    fn center_camera_for_preset(&mut self) {
        match self.s.opt[0] {
            1 => {
                // Frame start drop-in and vertical loop-the-loop
                self.s.cam_x = 435.0;
                self.s.cam_y = 310.0;
                self.s.cam_zoom = 0.85;
            }
            2 => {
                self.s.cam_x = 400.0;
                self.s.cam_y = 300.0;
                self.s.cam_zoom = 1.0;
            }
            _ => {
                // Frame Hill starter ski jump & valley
                self.s.cam_x = 410.0;
                self.s.cam_y = 315.0;
                self.s.cam_zoom = 1.0;
            }
        }
    }

    fn push_line_raw(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, kind: u32, inv: bool) -> bool {
        let n = self.s.line_count as usize;
        if n >= MAX_LINES {
            return false;
        }
        if (x2 - x1).hypot(y2 - y1) < 1.0 {
            return false;
        }
        self.s.lines[n] =
            TrackLine { x1, y1, x2, y2, kind: kind.min(LINE_GREEN), flags: if inv { FLAG_INV } else { 0 } };
        self.s.line_count = (n + 1) as u32;
        true
    }

    fn push_chain(&mut self, pts: &[(f32, f32)], kind: u32) {
        for w in pts.windows(2) {
            self.push_line_raw(w[0].0, w[0].1, w[1].0, w[1].1, kind, false);
        }
    }

    fn recompute_joints(&mut self) {
        let n = (self.s.line_count as usize).min(MAX_LINES);
        for i in 0..n {
            self.s.lines[i].flags &= FLAG_INV;
        }
        for i in 0..n {
            if self.s.lines[i].kind == LINE_GREEN {
                continue;
            }
            let li = self.s.lines[i];
            let d1 = Vec2::new(li.x2 - li.x1, li.y2 - li.y1);
            let l1 = d1.len();
            if l1 < 1e-4 {
                continue;
            }
            let inv_i = (li.flags & FLAG_INV) != 0;
            for j in 0..n {
                if i == j || self.s.lines[j].kind == LINE_GREEN {
                    continue;
                }
                let lj = self.s.lines[j];
                let inv_j = (lj.flags & FLAG_INV) != 0;
                if inv_i != inv_j {
                    continue;
                }
                if (li.x2 - lj.x1).hypot(li.y2 - lj.y1) > 1.0 {
                    continue;
                }
                let d2 = Vec2::new(lj.x2 - lj.x1, lj.y2 - lj.y1);
                let l2 = d2.len();
                if l2 < 1e-4 {
                    continue;
                }
                // Concave joint check: `d1.cross(d2) <= 0` when `inv=false` (curves up into valley/loop)
                let cross = d1.cross(d2);
                let concave = if !inv_i { cross <= 1e-3 } else { cross >= -1e-3 };
                let cos_a = (d1.dot(d2) / (l1 * l2)).clamp(-1.0, 1.0);
                if concave && cos_a > -0.25 {
                    self.s.lines[i].flags |= FLAG_EXT_NEXT;
                    self.s.lines[j].flags |= FLAG_EXT_PREV;
                }
            }
        }
    }

    fn build_preset(&mut self, mode: i32) {
        self.s.line_count = 0;
        self.s.lines = [TrackLine::default(); MAX_LINES];
        match mode {
            1 => {
                // Loop preset: high-speed red booster drop-in into a smooth 28-segment spiral loop-the-loop
                self.s.start_x = 105.0;
                self.s.start_y = 98.0;

                // Starter pad + smooth concave drop-in ramp
                let drop_in = [(65.0, 120.0), (155.0, 132.0), (205.0, 158.0), (250.0, 202.0)];
                self.push_chain(&drop_in, LINE_BLUE);

                // Smooth concave Red booster chute leveling flat at (490, 470) -> (520, 470)
                let boost_drop = [
                    (250.0, 202.0),
                    (298.0, 268.0),
                    (348.0, 338.0),
                    (395.0, 398.0),
                    (435.0, 444.0),
                    (465.0, 463.0),
                    (490.0, 470.0),
                    (520.0, 470.0),
                ];
                self.push_chain(&boost_drop, LINE_RED);
                // Horizontal Green scenery portal across the exit crossing (x=520..615; descending loop crosses at x~568)
                self.push_chain(&[(520.0, 470.0), (615.0, 475.0)], LINE_GREEN);
                // High-speed catch runway into the loop bottom
                self.push_chain(&[(615.0, 475.0), (685.0, 475.0)], LINE_RED);

                // Unbroken 28-segment outward-spiral loop-the-loop:
                // Climbs from (685, 475), loops over top (685, 240), descends left through the Green portal (x~568),
                // and exits smoothly at (685, 544) 69px below the entry track!
                let cx = 685.0f32;
                let top_y = 240.0f32;
                let r_start = 117.5f32;
                let r_end = 152.0f32;
                const LOOP_SEGS: usize = 28;
                let mut loop_pts = [(0.0f32, 0.0f32); LOOP_SEGS + 1];
                for (k, pt) in loop_pts.iter_mut().enumerate() {
                    let t = k as f32 / LOOP_SEGS as f32;
                    let ang = FRAC_PI_2 - t * TAU;
                    let r = r_start + (r_end - r_start) * t;
                    let cy = top_y + r;
                    *pt = (cx + r * ang.cos(), cy + r * ang.sin());
                }
                loop_pts[0] = (685.0, 475.0);
                let exit_y = loop_pts[LOOP_SEGS].1; // 240 + 2*152 = 544.0
                self.push_chain(&loop_pts[..=7], LINE_RED);
                self.push_chain(&loop_pts[7..], LINE_BLUE);

                // Smooth exit runway + mild ski jump + broad landing slope
                let exit_run = [
                    (685.0, exit_y),
                    (845.0, exit_y),
                    (965.0, exit_y - 8.0),
                    (1075.0, exit_y - 24.0),
                    (1170.0, exit_y - 46.0),
                ];
                self.push_chain(&exit_run, LINE_BLUE);

                let landing = [
                    (1280.0, 520.0),
                    (1420.0, 572.0),
                    (1575.0, 618.0),
                    (1745.0, 648.0),
                    (1935.0, 658.0),
                    (2135.0, 650.0),
                    (2335.0, 624.0),
                    (2505.0, 582.0),
                ];
                self.push_chain(&landing, LINE_BLUE);

                // Green scenery accents (flagpole & crest markers)
                self.push_chain(&[(82.0, 120.0), (82.0, 80.0), (98.0, 88.0), (82.0, 96.0)], LINE_GREEN);
                self.push_chain(&[(685.0, 240.0), (685.0, 216.0)], LINE_GREEN);
                self.push_chain(&[(1280.0, 520.0), (1266.0, 528.0), (1280.0, 536.0)], LINE_GREEN);
            }
            2 => {
                // Blank preset: short starter launch pad leaving open space for custom sketching
                self.s.start_x = 110.0;
                self.s.start_y = 220.0;
                self.push_chain(&[(70.0, 242.0), (225.0, 254.0)], LINE_BLUE);
                self.push_chain(&[(86.0, 242.0), (86.0, 206.0), (102.0, 214.0), (86.0, 222.0)], LINE_GREEN);
            }
            _ => {
                // Hill preset: sweeping starter ski slope, roller valley, booster strip, and ski jump
                self.s.start_x = 110.0;
                self.s.start_y = 190.0;

                let slope1 = [
                    (70.0, 212.0),
                    (165.0, 220.0),
                    (225.0, 242.0),
                    (285.0, 282.0),
                    (350.0, 336.0),
                    (420.0, 392.0),
                    (490.0, 434.0),
                    (565.0, 452.0),
                    (640.0, 446.0),
                    (710.0, 424.0),
                    (780.0, 412.0),
                    (850.0, 424.0),
                    (925.0, 448.0),
                ];
                self.push_chain(&slope1, LINE_BLUE);

                // Red booster launch ramp
                let ramp = [(925.0, 448.0), (1005.0, 456.0), (1080.0, 444.0), (1150.0, 412.0), (1215.0, 366.0)];
                self.push_chain(&ramp, LINE_RED);

                // Landing hill across jump gap
                let landing = [
                    (1345.0, 385.0),
                    (1435.0, 438.0),
                    (1540.0, 492.0),
                    (1655.0, 528.0),
                    (1785.0, 540.0),
                    (1920.0, 528.0),
                    (2045.0, 492.0),
                    (2160.0, 435.0),
                ];
                self.push_chain(&landing, LINE_BLUE);

                // Green scenery evergreens & finish flag silhouette
                self.push_chain(&[(86.0, 212.0), (86.0, 174.0), (102.0, 182.0), (86.0, 190.0)], LINE_GREEN);
                self.push_chain(
                    &[(770.0, 412.0), (770.0, 388.0), (758.0, 394.0), (770.0, 376.0), (782.0, 394.0), (770.0, 388.0)],
                    LINE_GREEN,
                );
                self.push_chain(&[(1785.0, 540.0), (1785.0, 496.0), (1806.0, 504.0), (1785.0, 512.0)], LINE_GREEN);
            }
        }
        self.recompute_joints();
    }

    fn snap_point(&self, wx: f32, wy: f32, inv: bool, for_end: bool) -> (f32, f32, bool) {
        let thresh = SNAP_DIST_PX / self.s.cam_zoom.clamp(0.4, 2.0);
        let mut best_d2 = thresh * thresh;
        let mut out = (wx, wy);
        let mut snapped = false;
        let n = (self.s.line_count as usize).min(MAX_LINES);
        for l in &self.s.lines[..n] {
            if l.kind == LINE_GREEN || ((l.flags & FLAG_INV) != 0) != inv {
                continue;
            }
            if !for_end {
                let d2 = (wx - l.x2).powi(2) + (wy - l.y2).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    out = (l.x2, l.y2);
                    snapped = true;
                }
                let d1 = (wx - l.x1).powi(2) + (wy - l.y1).powi(2);
                if d1 < best_d2 {
                    best_d2 = d1;
                    out = (l.x1, l.y1);
                    snapped = true;
                }
            } else {
                let d1 = (wx - l.x1).powi(2) + (wy - l.y1).powi(2);
                if d1 < best_d2 {
                    best_d2 = d1;
                    out = (l.x1, l.y1);
                    snapped = true;
                }
            }
        }
        (out.0, out.1, snapped)
    }

    fn add_drawn_segment(&mut self, x1: f32, y1: f32, x2: f32, y2: f32) -> bool {
        let kind = self.s.tool.min(LINE_GREEN);
        if self.push_line_raw(x1, y1, x2, y2, kind, false) {
            self.recompute_joints();
            self.restart_armed = false;
            return true;
        }
        false
    }

    fn erase_at(&mut self, wx: f32, wy: f32) -> bool {
        let rad = ERASER_RAD_PX / self.s.cam_zoom.clamp(0.4, 2.0);
        let p = Vec2::new(wx, wy);
        let n = (self.s.line_count as usize).min(MAX_LINES);
        let mut write = 0usize;
        let mut removed = false;
        for read in 0..n {
            let l = self.s.lines[read];
            let a = Vec2::new(l.x1, l.y1);
            let b = Vec2::new(l.x2, l.y2);
            if dist_to_seg(a, b, p) <= rad {
                removed = true;
            } else {
                self.s.lines[write] = l;
                write += 1;
            }
        }
        if removed {
            for k in write..n {
                self.s.lines[k] = TrackLine::default();
            }
            self.s.line_count = write as u32;
            self.recompute_joints();
            self.restart_armed = false;
        }
        removed
    }

    fn undo_last_line(&mut self) -> bool {
        let n = (self.s.line_count as usize).min(MAX_LINES);
        if n == 0 {
            return false;
        }
        self.s.lines[n - 1] = TrackLine::default();
        self.s.line_count = (n - 1) as u32;
        self.recompute_joints();
        self.restart_armed = false;
        true
    }

    fn adjust_zoom(&mut self, factor: f32, anchor_plan: Option<(f32, f32)>) {
        let z0 = self.s.cam_zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        let z1 = (z0 * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        if (z1 - z0).abs() < 1e-5 {
            return;
        }
        if self.s.sim_state != SIM_PLAY {
            if let Some((px, py)) = anchor_plan {
                let wx = self.s.cam_x + (px - STAGE_W * 0.5) / z0;
                let wy = self.s.cam_y + (py - STAGE_H * 0.5) / z0;
                self.s.cam_x = (wx - (px - STAGE_W * 0.5) / z1).clamp(-20000.0, 20000.0);
                self.s.cam_y = (wy - (py - STAGE_H * 0.5) / z1).clamp(-20000.0, 20000.0);
            }
        }
        self.s.cam_zoom = z1;
    }

    fn toggle_play_pause(&mut self) -> u32 {
        self.restart_armed = false;
        match self.s.sim_state {
            SIM_EDIT | SIM_CRASH => {
                self.reset_rider_to_start();
                self.s.sim_state = SIM_PLAY;
                // Prime accumulator so the very first frame executes a physics tick
                self.s.accum_ms = PHYS_TICK_MS;
                wg::EV_BLIP
            }
            SIM_PLAY => {
                self.s.sim_state = SIM_PAUSE;
                wg::EV_BLIP
            }
            SIM_PAUSE => {
                self.s.sim_state = SIM_PLAY;
                wg::EV_BLIP
            }
            _ => 0,
        }
    }

    fn handle_restart(&mut self) -> u32 {
        if self.s.sim_state == SIM_EDIT && self.s.elapsed_ms == 0 && self.restart_armed {
            let mode = self.s.opt[0];
            self.build_preset(mode);
            self.reset_rider_to_start();
            self.center_camera_for_preset();
            self.restart_armed = false;
            self.popups.push("TRACK RESET", self.s.start_x + 40.0, self.s.start_y - 26.0, 11.0, C_BLUE, 750);
        } else {
            self.reset_rider_to_start();
            self.s.sim_state = SIM_EDIT;
            self.center_camera_for_preset();
            self.restart_armed = true;
            self.popups.push(
                "PRESS R AGAIN TO CLEAR",
                self.s.start_x + 48.0,
                self.s.start_y - 26.0,
                10.0,
                C_CHARCOAL,
                700,
            );
        }
        wg::EV_BLIP
    }

    fn trigger_wipeout(&mut self) -> u32 {
        if self.s.crashed != 0 {
            return 0;
        }
        self.s.crashed = 1;
        // Slightly separate twin hand/foot nodes so ragdoll arms & legs splay naturally
        self.s.nodes[7].vx += 0.6;
        self.s.nodes[7].vy -= 0.5;
        self.s.nodes[9].vx -= 0.5;
        self.s.nodes[9].vy += 0.4;
        let hx = self.s.nodes[5].x;
        let hy = self.s.nodes[5].y;
        self.fx.burst(&mut self.s.rng, hx, hy, 16, 120.0, 4.2, 460, C_ORANGE, 140.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 10, 90.0, 3.0, 380, C_GOLD, 120.0);
        self.shake.trigger(4.8, 260);
        self.popups.push("WIPEOUT!", hx, hy - 18.0, 12.5, C_RED, 950);
        wg::EV_HIT
    }

    fn step_physics_tick(&mut self) -> u32 {
        let mut events = 0u32;
        let pre_hip = Vec2::new(self.s.nodes[4].x, self.s.nodes[4].y);

        // 1. Verlet integration for rider/sled nodes
        for node in &mut self.s.nodes {
            let mut dx = node.x - node.vx;
            let mut dy = node.y - node.vy + GRAVITY_TICK;
            let spd = dx.hypot(dy);
            if spd > MAX_TICK_SPEED {
                let s = MAX_TICK_SPEED / spd;
                dx *= s;
                dy *= s;
            }
            node.dx = dx;
            node.dy = dy;
            node.vx = node.x;
            node.vy = node.y;
            node.x += dx;
            node.y += dy;
        }

        // 2. Scarf flutter + PointAirFri Verlet integration (frame_2/DoAction.as lines 1140-1142)
        let shoulder_dx = self.s.nodes[5].dx.min(60.0);
        let shoulder_dy = self.s.nodes[5].dy.min(60.0);
        self.s.scarf[1].x += self.s.rng.float() * 0.28 * (-shoulder_dx);
        self.s.scarf[1].y += self.s.rng.float() * 0.28 * (-shoulder_dy);
        for sn in &mut self.s.scarf {
            let dx = (sn.x - sn.vx) * SCARF_AIR_FRICTION;
            let dy = (sn.y - sn.vy) * SCARF_AIR_FRICTION + GRAVITY_TICK;
            sn.dx = dx;
            sn.dy = dy;
            sn.vx = sn.x;
            sn.vy = sn.y;
            sn.x += dx;
            sn.y += dy;
        }

        // 3. Iterative constraint + track boundary projection (ITERATE = 6)
        let line_n = (self.s.line_count as usize).min(MAX_LINES);
        let mut boosted = false;
        let mut head_hit = false;

        for _ in 0..ITERATE {
            // Rigid sled & rider sticks
            for (idx, &(ia, ib)) in RIGID_STICKS.iter().enumerate() {
                let rest = self.rigid_rest[idx];
                let dx = self.s.nodes[ia].x - self.s.nodes[ib].x;
                let dy = self.s.nodes[ia].y - self.s.nodes[ib].y;
                let d = dx.hypot(dy);
                if d > 1e-5 {
                    let k = (d - rest) / d * 0.5;
                    let ox = dx * k;
                    let oy = dy * k;
                    self.s.nodes[ia].x -= ox;
                    self.s.nodes[ia].y -= oy;
                    self.s.nodes[ib].x += ox;
                    self.s.nodes[ib].y += oy;
                }
            }

            // Breakable BindSticks (if intact)
            if self.s.crashed == 0 {
                for (idx, &(ia, ib)) in BIND_STICKS.iter().enumerate() {
                    let rest = self.bind_rest[idx];
                    let dx = self.s.nodes[ia].x - self.s.nodes[ib].x;
                    let dy = self.s.nodes[ia].y - self.s.nodes[ib].y;
                    let d = dx.hypot(dy);
                    if d > 1e-5 {
                        let k = (d - rest) / d * 0.5;
                        // Flash BindStick: `endurance = ENDURANCE * (rest * SCALEDOWN) * 0.5`
                        let threshold = ENDURANCE * (rest * 0.5) * 0.5;
                        if k > threshold {
                            events |= self.trigger_wipeout();
                            break;
                        }
                        let ox = dx * k;
                        let oy = dy * k;
                        self.s.nodes[ia].x -= ox;
                        self.s.nodes[ia].y -= oy;
                        self.s.nodes[ib].x += ox;
                        self.s.nodes[ib].y += oy;
                    }
                }
            }

            // RepellSticks (always active so limbs stay natural)
            for (idx, &(ia, ib)) in REPELL_STICKS.iter().enumerate() {
                let rest = self.repell_rest[idx];
                let dx = self.s.nodes[ia].x - self.s.nodes[ib].x;
                let dy = self.s.nodes[ia].y - self.s.nodes[ib].y;
                let d = dx.hypot(dy);
                if d > 1e-5 && d < rest {
                    let k = (d - rest) / d * 0.5;
                    let ox = dx * k;
                    let oy = dy * k;
                    self.s.nodes[ia].x -= ox;
                    self.s.nodes[ia].y -= oy;
                    self.s.nodes[ib].x += ox;
                    self.s.nodes[ib].y += oy;
                }
            }

            // Track segment collisions (Floor & FloorAcc)
            for li in 0..line_n {
                let line = self.s.lines[li];
                if line.kind == LINE_GREEN {
                    continue;
                }
                let dx = line.x2 - line.x1;
                let dy = line.y2 - line.y1;
                let sqr = dx * dx + dy * dy;
                if sqr < 1e-4 {
                    continue;
                }
                let inv_sqr = 1.0 / sqr;
                let dst = sqr.sqrt();
                let inv_dst = 1.0 / dst;
                let inv = (line.flags & FLAG_INV) != 0;
                let nx = dy * inv_dst * if !inv { -1.0 } else { 1.0 };
                let ny = dx * inv_dst * if !inv { 1.0 } else { -1.0 };
                let lim_ext = (COLLISION_ZONE * inv_dst).min(0.25);
                let lim1 = if (line.flags & FLAG_EXT_PREV) != 0 { -lim_ext } else { 0.0 };
                let lim2 = if (line.flags & FLAG_EXT_NEXT) != 0 { 1.0 + lim_ext } else { 1.0 };
                let tx = dx * inv_dst;
                let ty = dy * inv_dst;

                for (ni, node) in self.s.nodes.iter_mut().enumerate() {
                    if node.dx * nx + node.dy * ny <= 0.0 {
                        continue;
                    }
                    let px = node.x - line.x1;
                    let py = node.y - line.y1;
                    let proj_n = nx * px + ny * py;
                    if proj_n <= 0.0 || proj_n >= COLLISION_ZONE {
                        continue;
                    }
                    let t = (px * dx + py * dy) * inv_sqr;
                    if t < lim1 || t > lim2 {
                        continue;
                    }

                    node.x -= proj_n * nx;
                    node.y -= proj_n * ny;

                    let fr = NODE_FRICTION[ni];
                    if fr > 0.0 {
                        let vt = (node.x - node.vx) * tx + (node.y - node.vy) * ty;
                        let drop = (fr * proj_n).min(vt.abs()) * vt.signum();
                        node.vx += tx * drop;
                        node.vy += ty * drop;
                    }

                    if line.kind == LINE_RED {
                        node.vx -= tx * BOOST_ACC_TICK;
                        node.vy -= ty * BOOST_ACC_TICK;
                        // Keep node velocity bounded so we never tunnel past COLLISION_ZONE
                        let nvx = node.x - node.vx;
                        let nvy = node.y - node.vy;
                        let spd = nvx.hypot(nvy);
                        if spd > MAX_TICK_SPEED {
                            let s = MAX_TICK_SPEED / spd;
                            node.vx = node.x - nvx * s;
                            node.vy = node.y - nvy * s;
                        }
                        boosted = true;
                    }

                    if ni == 5 && self.s.crashed == 0 {
                        head_hit = true;
                    }
                }
            }
        }

        // 4. Scarf constraints (Shal: only moves child node b)
        {
            let a = (self.s.nodes[5].x, self.s.nodes[5].y);
            let b = &mut self.s.scarf[0];
            let dx = a.0 - b.x;
            let dy = a.1 - b.y;
            let d = dx.hypot(dy);
            if d > 1e-5 {
                let k = (d - self.scarf_rest[0]) / d;
                b.x += dx * k;
                b.y += dy * k;
            }
        }
        for i in 1..NUM_SCARF {
            let (ax, ay) = (self.s.scarf[i - 1].x, self.s.scarf[i - 1].y);
            let b = &mut self.s.scarf[i];
            let dx = ax - b.x;
            let dy = ay - b.y;
            let d = dx.hypot(dy);
            if d > 1e-5 {
                let k = (d - self.scarf_rest[i]) / d;
                b.x += dx * k;
                b.y += dy * k;
            }
        }

        // 5. Check sled/rider inversion & head impact crash (frame_2/DoAction.as lines 1409-1425)
        if self.s.crashed == 0 {
            let sx = self.s.nodes[3].x - self.s.nodes[0].x;
            let sy = self.s.nodes[3].y - self.s.nodes[0].y;
            let sled_inv =
                sx * (self.s.nodes[1].y - self.s.nodes[0].y) - sy * (self.s.nodes[1].x - self.s.nodes[0].x) < 0.0;
            let rider_inv =
                sx * (self.s.nodes[5].y - self.s.nodes[4].y) - sy * (self.s.nodes[5].x - self.s.nodes[4].x) > 0.0;
            if sled_inv || rider_inv || head_hit {
                events |= self.trigger_wipeout();
            }
        }

        // 6. Booster sparks & metrics
        if boosted && self.s.rng.float() < 0.45 {
            let rx = (self.s.nodes[1].x + self.s.nodes[2].x) * 0.5;
            let ry = (self.s.nodes[1].y + self.s.nodes[2].y) * 0.5;
            self.fx.emit(
                rx,
                ry,
                (self.s.rng.float() - 0.5) * 45.0,
                -20.0 - self.s.rng.float() * 35.0,
                160.0,
                1.5,
                2.5,
                0.3,
                C_ORANGE,
                0.95,
                280,
                false,
            );
        }

        let post_hip = Vec2::new(self.s.nodes[4].x, self.s.nodes[4].y);
        let step_dist = post_hip.dist(pre_hip);
        let speed_px_s = step_dist * PHYS_SUB_HZ;
        self.s.cur_speed = speed_px_s / 6.0;

        if self.s.crashed == 0 {
            self.s.rider_dist_total += step_dist;
            let dist_score = (self.s.rider_dist_total / 5.0).round() as u32;
            if dist_score > self.s.max_dist {
                self.s.max_dist = dist_score;
                if self.s.max_dist > self.s.best {
                    self.s.best = self.s.max_dist;
                }
            }
            let spd_u = self.s.cur_speed.round() as u32;
            if spd_u > self.s.top_speed {
                self.s.top_speed = spd_u;
            }
            let sled_mid =
                ((self.s.nodes[1].x + self.s.nodes[2].x) * 0.5, (self.s.nodes[1].y + self.s.nodes[2].y) * 0.5);
            self.trail.push(sled_mid.0, sled_mid.1, 4.5);
        }

        // Stop gracefully if rider plunges into abyss far below any drawn track
        let mut lowest_track_y = self.s.start_y + 400.0;
        for l in &self.s.lines[..line_n] {
            lowest_track_y = lowest_track_y.max(l.y1).max(l.y2);
        }
        let max_abyss_y = (lowest_track_y + 700.0).min(12000.0);
        if self.s.nodes[4].y > max_abyss_y || self.s.nodes[4].x.abs() > 30000.0 {
            events |= self.trigger_wipeout();
            self.s.sim_state = SIM_CRASH;
        }

        events
    }

    fn update_follow_camera(&mut self, dt_ms: i32) {
        if self.s.sim_state != SIM_PLAY {
            return;
        }
        let vx = (self.s.nodes[4].x - self.s.nodes[4].vx) * 28.0;
        let vy = (self.s.nodes[4].y - self.s.nodes[4].vy) * 18.0;
        let lead = Vec2::new(vx, vy).clamp_len(110.0);
        let target_x = (self.s.nodes[4].x + lead.x).clamp(-20000.0, 20000.0);
        let target_y = (self.s.nodes[4].y + lead.y).clamp(-20000.0, 20000.0);
        self.s.cam_x = tween::damp(self.s.cam_x, target_x, 8.0, dt_ms);
        self.s.cam_y = tween::damp(self.s.cam_y, target_y, 8.0, dt_ms);
    }

    fn draw_paper_bg(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        s.rect_grad(vx0, vy0, vx1 - vx0, vy1 - vy0, 0.0, C_PAPER_TOP, C_PAPER_BOT, 1.0);
    }

    fn draw_world_grid(&self, s: &mut Screen) {
        let (wx0, wy0, wx1, wy1) = s.visible();
        let step = 60.0f32;
        let major = 240.0f32;
        let hair = s.hair().max(0.35);

        let gx0 = (wx0 / step).floor() as i32;
        let gx1 = (wx1 / step).ceil() as i32;
        if gx1 - gx0 < 120 {
            for ix in gx0..=gx1 {
                let x = ix as f32 * step;
                let is_maj = (x / major).round() * major == x;
                let (r, col, a) =
                    if is_maj { (hair * 0.85, C_GRID_MAJOR, 0.85) } else { (hair * 0.5, C_GRID_MINOR, 0.75) };
                s.line(x, wy0, x, wy1, r, col, a);
            }
        }

        let gy0 = (wy0 / step).floor() as i32;
        let gy1 = (wy1 / step).ceil() as i32;
        if gy1 - gy0 < 120 {
            for iy in gy0..=gy1 {
                let y = iy as f32 * step;
                let is_maj = (y / major).round() * major == y;
                let (r, col, a) =
                    if is_maj { (hair * 0.85, C_GRID_MAJOR, 0.85) } else { (hair * 0.5, C_GRID_MINOR, 0.75) };
                s.line(wx0, y, wx1, y, r, col, a);
            }
        }

        // Subtle distance flags along baseline
        let m_step = 250.0f32;
        let mx0 = ((wx0 - self.s.start_x) / m_step).floor() as i32;
        let mx1 = ((wx1 - self.s.start_x) / m_step).ceil() as i32;
        if mx1 - mx0 < 30 {
            for mi in mx0.max(1)..=mx1 {
                let mx = self.s.start_x + mi as f32 * m_step;
                let lbl = format!("{}m", (mi as f32 * m_step / 5.0).round() as i32);
                s.text_c(&lbl, mx, self.s.start_y + 28.0, 9.0, C_GRAY, 0.65);
            }
        }
    }

    fn draw_start_flag(&self, s: &mut Screen) {
        let sx = self.s.start_x;
        let sy = self.s.start_y + 10.0;
        s.line(sx - 6.0, sy, sx - 6.0, sy - 34.0, 1.1, C_CHARCOAL, 0.8);
        s.tri((sx - 5.5, sy - 34.0), (sx + 10.0, sy - 27.0), (sx - 5.5, sy - 20.0), C_GREEN, 0.9);
        if self.s.sim_state == SIM_EDIT {
            s.text_c("START", sx + 10.0, sy - 42.0, 8.5, C_GREEN_DARK, 0.9);
        }
    }

    fn draw_track_lines(&self, s: &mut Screen) {
        let (wx0, wy0, wx1, wy1) = s.visible();
        let n = (self.s.line_count as usize).min(MAX_LINES);
        let pad = 24.0;

        // Pass 1: Green scenery lines behind everything
        for l in &self.s.lines[..n] {
            if l.kind != LINE_GREEN {
                continue;
            }
            if l.x1.max(l.x2) < wx0 - pad
                || l.x1.min(l.x2) > wx1 + pad
                || l.y1.max(l.y2) < wy0 - pad
                || l.y1.min(l.y2) > wy1 + pad
            {
                continue;
            }
            s.line(l.x1, l.y1, l.x2, l.y2, 1.9, C_GREEN, 0.95);
        }

        // Pass 2: Solid Blue & Red lines (underside colored stripe + directional boost arrow + black ink top)
        for l in &self.s.lines[..n] {
            if l.kind == LINE_GREEN {
                continue;
            }
            if l.x1.max(l.x2) < wx0 - pad
                || l.x1.min(l.x2) > wx1 + pad
                || l.y1.max(l.y2) < wy0 - pad
                || l.y1.min(l.y2) > wy1 + pad
            {
                continue;
            }
            let dx = l.x2 - l.x1;
            let dy = l.y2 - l.y1;
            let dst = dx.hypot(dy);
            if dst < 1e-4 {
                continue;
            }
            let inv_dst = 1.0 / dst;
            let inv = (l.flags & FLAG_INV) != 0;
            let nx = dy * inv_dst * if !inv { -1.0 } else { 1.0 };
            let ny = dx * inv_dst * if !inv { 1.0 } else { -1.0 };

            let stripe_col = if l.kind == LINE_RED { C_RED } else { C_BLUE };
            let off = 2.0;
            s.line(l.x1 + nx * off, l.y1 + ny * off, l.x2 + nx * off, l.y2 + ny * off, 2.0, stripe_col, 1.0);

            // Red booster directional chevron arrow
            if l.kind == LINE_RED {
                let tx = dx * inv_dst;
                let ty = dy * inv_dst;
                let mut arrow_at = |frac: f32| {
                    let tip = (l.x1 + dx * frac + nx * 2.0, l.y1 + dy * frac + ny * 2.0);
                    let wing_a = (tip.0 - tx * 6.5 + nx * 4.5, tip.1 - ty * 6.5 + ny * 4.5);
                    let wing_b = (tip.0 - tx * 6.5, tip.1 - ty * 6.5);
                    s.tri(tip, wing_a, wing_b, C_RED, 0.95);
                };
                arrow_at(0.95);
                if dst > 45.0 {
                    arrow_at(0.5);
                }
            }

            s.line(l.x1, l.y1, l.x2, l.y2, 2.0, C_INK, 1.0);
        }

        // Active drawing preview / snap hint / eraser cursor
        if self.draw_active {
            if let Some((cx, cy)) = self.cursor_world {
                let col = match self.s.tool {
                    TOOL_RED => C_RED,
                    TOOL_GREEN => C_GREEN,
                    _ => C_BLUE,
                };
                s.line(self.draw_x1, self.draw_y1, cx, cy, 1.8, col, 0.65);
                s.disc(self.draw_x1, self.draw_y1, 2.8, col, 0.85);
            }
        } else if let Some((cx, cy)) = self.cursor_world {
            if self.s.tool == TOOL_ERASER || self.erase_active {
                let rad = ERASER_RAD_PX / self.s.cam_zoom.clamp(0.4, 2.0);
                let cp = Vec2::new(cx, cy);
                for l in &self.s.lines[..n] {
                    let (_, closest) = closest_on_seg(Vec2::new(l.x1, l.y1), Vec2::new(l.x2, l.y2), cp);
                    if closest.dist(cp) <= rad {
                        s.line(l.x1, l.y1, l.x2, l.y2, 3.0, C_ERASER_PINK, 0.55);
                    }
                }
                s.ring(cx, cy, rad, 1.1 / self.s.cam_zoom.max(0.5), C_ERASER_PINK, 0.85);
            } else if self.s.tool <= TOOL_GREEN {
                let (sx, sy, snapped) = self.snap_point(cx, cy, false, false);
                if snapped {
                    let col = match self.s.tool {
                        TOOL_RED => C_RED,
                        TOOL_GREEN => C_GREEN,
                        _ => C_BLUE,
                    };
                    s.ring(sx, sy, 6.0 / self.s.cam_zoom.clamp(0.5, 1.8), 1.2, col, 0.85);
                }
            }
        }
    }

    fn interp_node(&self, n: VerletNode, alpha: f32) -> (f32, f32) {
        if self.s.sim_state == SIM_PLAY {
            (n.vx + (n.x - n.vx) * alpha, n.vy + (n.y - n.vy) * alpha)
        } else {
            (n.x, n.y)
        }
    }

    fn draw_rider(&self, s: &mut Screen) {
        let alpha = (self.s.accum_ms / PHYS_TICK_MS).clamp(0.0, 1.0);
        let mut pts = [(0.0f32, 0.0f32); NUM_NODES];
        for i in 0..NUM_NODES {
            pts[i] = self.interp_node(self.s.nodes[i], alpha);
        }
        let mut sc_pts = [(0.0f32, 0.0f32); NUM_SCARF];
        for i in 0..NUM_SCARF {
            sc_pts[i] = self.interp_node(self.s.scarf[i], alpha);
        }

        // 1. Trailing striped scarf (`#FFFFFF` & `#D20102`)
        let mut prev = pts[5];
        for (i, &cur) in sc_pts.iter().enumerate() {
            let col = if i % 2 == 0 { C_WHITE } else { C_SCARF_RED };
            s.line(prev.0, prev.1, cur.0, cur.1, 2.1, col, 1.0);
            prev = cur;
        }
        // Dark crisp scarf outline dots on ends
        s.disc(sc_pts[NUM_SCARF - 1].0, sc_pts[NUM_SCARF - 1].1, 1.6, C_SCARF_RED, 1.0);

        // 2. Sled (`n0, n1, n2, n3`)
        let (n0, n1, n2, n3) = (pts[0], pts[1], pts[2], pts[3]);
        // Sled deck & vertical seat struts
        s.line(n0.0, n0.1, n1.0, n1.1, 1.3, C_CHARCOAL, 1.0);
        let mid_deck = (n0.0 + (n3.0 - n0.0) * 0.72, n0.1 + (n3.1 - n0.1) * 0.72);
        let mid_run = (n1.0 + (n2.0 - n1.0) * 0.78, n1.1 + (n2.1 - n1.1) * 0.78);
        s.line(mid_deck.0, mid_deck.1, mid_run.0, mid_run.1, 1.1, C_CHARCOAL, 1.0);
        s.line(n0.0, n0.1, n3.0, n3.1, 1.6, C_SLED_DECK, 1.0);
        // Curved sled runner & curled tip
        s.line(n1.0, n1.1, n2.0, n2.1, 1.7, C_INK, 1.0);
        s.line(n2.0, n2.1, n3.0, n3.1, 1.6, C_INK, 1.0);
        s.disc(n3.0, n3.1, 1.9, C_INK, 1.0);

        // Sled string reins when attached
        if self.s.crashed == 0 {
            s.line(n3.0, n3.1, pts[6].0, pts[6].1, 0.75, C_CHARCOAL, 0.85);
        }

        // 3. Back leg & arm
        let (hip, sh) = (pts[4], pts[5]);
        s.line(hip.0, hip.1, pts[9].0, pts[9].1, 2.0, C_CHARCOAL, 1.0);
        s.disc(pts[9].0, pts[9].1, 2.2, C_INK, 1.0);
        s.line(sh.0, sh.1, pts[7].0, pts[7].1, 1.7, C_CHARCOAL, 1.0);
        s.disc(pts[7].0, pts[7].1, 2.0, C_SCARF_RED, 1.0);

        // 4. Rider torso parka
        let torso_dir = Vec2::new(sh.0 - hip.0, sh.1 - hip.1).norm();
        let torso_perp = torso_dir.perp();
        let p_a = (hip.0 - torso_perp.x * 3.8, hip.1 - torso_perp.y * 3.8);
        let p_b = (hip.0 + torso_perp.x * 3.8, hip.1 + torso_perp.y * 3.8);
        let p_c = (sh.0 + torso_perp.x * 3.2, sh.1 + torso_perp.y * 3.2);
        let p_d = (sh.0 - torso_perp.x * 3.2, sh.1 - torso_perp.y * 3.2);
        s.quad(p_a, p_b, p_c, p_d, C_PARKA, 1.0);
        s.polyline(&[p_a, p_b, p_c, p_d], true, 0.75, C_INK, 0.95);

        // 5. Head & winter beanie above shoulder
        let sled_dir = Vec2::new(n3.0 - n0.0, n3.1 - n0.1).norm();
        let head_c = (sh.0 + torso_dir.x * 6.2 + sled_dir.x * 1.2, sh.1 + torso_dir.y * 6.2 + sled_dir.y * 1.2);
        s.disc(head_c.0, head_c.1, 5.4, C_SKIN, 1.0);
        s.ring(head_c.0, head_c.1, 5.4, 0.75, C_INK, 0.95);

        // Beanie cap + red brim + pom-pom
        let hat_base = (head_c.0 + torso_dir.x * 2.2, head_c.1 + torso_dir.y * 2.2);
        let hat_top =
            (head_c.0 + torso_dir.x * 6.6 - sled_dir.x * 1.6, head_c.1 + torso_dir.y * 6.6 - sled_dir.y * 1.6);
        s.line(
            hat_base.0 - sled_dir.x * 4.5,
            hat_base.1 - sled_dir.y * 4.5,
            hat_base.0 + sled_dir.x * 4.5,
            hat_base.1 + sled_dir.y * 4.5,
            2.1,
            C_SCARF_RED,
            1.0,
        );
        s.tri(
            (hat_base.0 - sled_dir.x * 4.4, hat_base.1 - sled_dir.y * 4.4),
            hat_top,
            (hat_base.0 + sled_dir.x * 4.4, hat_base.1 + sled_dir.y * 4.4),
            C_CHARCOAL,
            1.0,
        );
        s.disc(hat_top.0, hat_top.1, 2.0, C_WHITE, 1.0);
        s.ring(hat_top.0, hat_top.1, 2.0, 0.6, C_INK, 0.8);

        // Expressive eyes & cheek
        let eye = (head_c.0 + sled_dir.x * 2.6 + torso_dir.x * 0.4, head_c.1 + sled_dir.y * 2.6 + torso_dir.y * 0.4);
        if self.s.crashed != 0 {
            s.line(eye.0 - 1.2, eye.1 - 1.2, eye.0 + 1.2, eye.1 + 1.2, 0.55, C_INK, 1.0);
            s.line(eye.0 - 1.2, eye.1 + 1.2, eye.0 + 1.2, eye.1 - 1.2, 0.55, C_INK, 1.0);
        } else {
            s.disc(eye.0, eye.1, 0.95, C_INK, 1.0);
            s.disc(
                eye.0 - sled_dir.x * 0.6 - torso_dir.x * 1.5,
                eye.1 - sled_dir.y * 0.6 - torso_dir.y * 1.5,
                1.1,
                C_SKIN_BLUSH,
                0.7,
            );
        }

        // 6. Front leg & front arm holding sled
        s.line(hip.0, hip.1, pts[8].0, pts[8].1, 2.1, C_INK, 1.0);
        s.disc(pts[8].0, pts[8].1, 2.3, C_CHARCOAL, 1.0);
        s.line(sh.0, sh.1, pts[6].0, pts[6].1, 1.8, C_PARKA, 1.0);
        s.line(sh.0, sh.1, pts[6].0, pts[6].1, 0.6, C_INK, 0.5);
        s.disc(pts[6].0, pts[6].1, 2.1, C_SCARF_RED, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top-left telemetry bar
        s.rect(12.0, 10.0, 452.0, 34.0, 8.0, C_HUD_BG, 0.88);
        s.rect_outline(12.0, 10.0, 452.0, 34.0, 8.0, 0.9, C_HUD_LINE, 0.85);

        let dist_str = format!("DIST {}m", self.s.max_dist);
        let spd_val = if self.s.sim_state == SIM_PLAY { self.s.cur_speed.round() as u32 } else { self.s.top_speed };
        let spd_str = format!("SPD {spd_val}");
        let best_str = format!("BEST {}m", self.best());
        let lines_str = format!("{} LINES", self.s.line_count);
        s.text(&dist_str, 22.0, 27.0, 11.5, C_WHITE, 1.0);
        s.text(&spd_str, 118.0, 27.0, 11.5, C_GOLD, 1.0);
        s.text(&best_str, 198.0, 27.0, 11.5, C_GREEN, 1.0);
        s.text(&lines_str, 304.0, 27.0, 11.0, C_TRAIL, 1.0);

        let (preset_lbl, preset_col) = match self.s.opt[0] {
            1 => ("LOOP", C_ORANGE),
            2 => ("BLANK", C_GREEN),
            _ => ("HILL", C_TRAIL),
        };
        s.rect(392.0, 17.0, 62.0, 20.0, 5.0, preset_col, 0.22);
        s.rect_outline(392.0, 17.0, 62.0, 20.0, 5.0, 0.8, preset_col, 0.85);
        s.text_c(preset_lbl, 423.0, 27.0, 9.5, preset_col, 1.0);

        // Top-right Go/Pause, Undo, Restart control icons
        let row = self.controls_row();
        row.draw(
            s,
            self.hover_icon,
            |ic| match ic {
                Icon::Undo => self.s.line_count > 0,
                _ => true,
            },
            HUD_RIGHT,
        );

        // Bottom-left tool dock
        s.rect(8.0, DOCK_Y - 4.0, 480.0, 40.0, 9.0, C_HUD_BG, 0.88);
        s.rect_outline(8.0, DOCK_Y - 4.0, 480.0, 40.0, 9.0, 0.9, C_HUD_LINE, 0.82);

        let tools = [("BLUE", C_BLUE), ("BOOST", C_RED), ("ART", C_GREEN), ("ERASE", C_ERASER_PINK), ("PAN", C_GOLD)];
        for (i, &(label, col)) in tools.iter().enumerate() {
            let r = Self::tool_rect(i);
            let active = self.s.tool == i as u32;
            let hovered = self.hover_tool == Some(i as u32);
            let bg = if active {
                mix(col, C_HUD_BG, 0.36)
            } else if hovered {
                mix(C_WHITE, C_HUD_BG, 0.16)
            } else {
                mix(C_HUD_LINE, C_HUD_BG, 0.15)
            };
            s.rect(r.x, r.y, r.w, r.h, 6.0, bg, 0.95);
            s.rect_outline(
                r.x,
                r.y,
                r.w,
                r.h,
                6.0,
                if active { 1.5 } else { 0.7 },
                if active { col } else { C_HUD_LINE },
                if active { 1.0 } else { 0.6 },
            );
            // Compact tool swatch icon on left of label
            let ix = r.x + 12.0;
            let iy = r.y + r.h * 0.5;
            match i as u32 {
                TOOL_BLUE => {
                    s.line(ix - 5.0, iy + 3.0, ix + 5.0, iy - 1.0, 1.7, C_BLUE, 1.0);
                    s.line(ix - 5.0, iy + 1.0, ix + 5.0, iy - 3.0, 1.5, C_WHITE, 0.95);
                }
                TOOL_RED => {
                    s.line(ix - 5.0, iy + 2.0, ix + 4.0, iy - 2.0, 1.8, C_RED, 1.0);
                    s.tri((ix + 6.0, iy - 2.5), (ix + 1.0, iy - 5.0), (ix + 2.0, iy + 1.0), C_GOLD, 1.0);
                }
                TOOL_GREEN => {
                    s.line(ix - 5.0, iy + 3.0, ix + 5.0, iy - 3.0, 1.9, C_GREEN, 1.0);
                }
                TOOL_ERASER => {
                    s.ring(ix, iy, 5.2, 1.3, C_ERASER_PINK, 1.0);
                    s.line(ix - 3.0, iy - 3.0, ix + 3.0, iy + 3.0, 1.0, C_ERASER_PINK, 0.9);
                }
                _ => {
                    s.line(ix - 5.0, iy, ix + 5.0, iy, 1.1, C_GOLD, 1.0);
                    s.line(ix, iy - 5.0, ix, iy + 5.0, 1.1, C_GOLD, 1.0);
                }
            }
            s.text(label, r.x + 21.0, iy, 8.6, C_WHITE, 0.96);
        }

        // Zoom controls (- / 100% / +)
        let (r_out, r_rst, r_in) = Self::zoom_rects();
        let zoom_pct = format!("{}%", (self.s.cam_zoom * 100.0).round() as i32);
        for (rect, txt, hit_id) in
            [(r_out, "-", HIT_ZOOM_OUT), (r_rst, zoom_pct.as_str(), HIT_ZOOM_RESET), (r_in, "+", HIT_ZOOM_IN)]
        {
            let hov = self.hover_tool == Some(hit_id);
            let bg = if hov { mix(C_WHITE, C_HUD_BG, 0.18) } else { mix(C_HUD_LINE, C_HUD_BG, 0.14) };
            s.rect(rect.x, rect.y, rect.w, rect.h, 6.0, bg, 0.92);
            s.rect_outline(rect.x, rect.y, rect.w, rect.h, 6.0, 0.75, C_HUD_LINE, 0.65);
            s.text_c(txt, rect.x + rect.w * 0.5, rect.y + rect.h * 0.5, 10.0, C_WHITE, 0.95);
        }

        // Bottom-right contextual prompt pill
        s.rect(496.0, DOCK_Y - 1.0, 292.0, 34.0, 8.0, C_HUD_BG, 0.82);
        s.rect_outline(496.0, DOCK_Y - 1.0, 292.0, 34.0, 8.0, 0.8, C_HUD_LINE, 0.7);
        let hint = if self.s.crashed != 0 {
            "WIPEOUT! PRESS GO OR R TO RETRY"
        } else if self.s.sim_state == SIM_PLAY {
            "RIDING • SPACE PAUSE • R RESET"
        } else if self.s.sim_state == SIM_PAUSE {
            "PAUSED • SPACE RESUME • R RESET"
        } else {
            "DRAG DRAW • R-CLICK ERASE • SPACE RIDE"
        };
        let hint_col = if self.s.crashed != 0 { C_ORANGE } else { C_WHITE };
        s.text_c(hint, 642.0, DOCK_Y + 16.0, 9.2, hint_col, 0.95);

        // Status banner on Wipeout or Pause
        if self.s.crashed != 0 {
            s.rect(STAGE_W * 0.5 - 128.0, 52.0, 256.0, 28.0, 7.0, C_HUD_BG, 0.88);
            s.rect_outline(STAGE_W * 0.5 - 128.0, 52.0, 256.0, 28.0, 7.0, 1.0, C_RED, 0.9);
            s.text_c("WIPEOUT! PRESS GO OR R", STAGE_W * 0.5, 66.0, 11.0, C_GOLD, 1.0);
        } else if self.s.sim_state == SIM_PAUSE {
            s.rect(STAGE_W * 0.5 - 94.0, 52.0, 188.0, 26.0, 7.0, C_HUD_BG, 0.85);
            s.rect_outline(STAGE_W * 0.5 - 94.0, 52.0, 188.0, 26.0, 7.0, 0.9, C_GOLD, 0.85);
            s.text_c("PAUSED • EDIT OR GO", STAGE_W * 0.5, 65.0, 10.5, C_GOLD, 1.0);
        }

        // Portrait vertical margin framing (`390x844` etc.)
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.5, C_BLUE, 0.45);
            s.rect(180.0, -74.0, 440.0, 50.0, 10.0, C_HUD_BG, 0.88);
            s.rect_outline(180.0, -74.0, 440.0, 50.0, 10.0, 1.0, C_HUD_LINE, 0.8);
            s.text_c("LINE RIDER", STAGE_W * 0.5, -56.0, 18.0, C_WHITE, 1.0);
            s.text_c(
                "SKETCH TRACKS  •  BLUE NORMAL  •  RED BOOST  •  GREEN ART",
                STAGE_W * 0.5,
                -35.0,
                9.5,
                C_GOLD,
                0.95,
            );
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.5, C_RED, 0.45);
            s.rect(28.0, STAGE_H + 22.0, STAGE_W - 56.0, 70.0, 10.0, C_HUD_BG, 0.88);
            s.rect_outline(28.0, STAGE_H + 22.0, STAGE_W - 56.0, 70.0, 10.0, 1.0, C_HUD_LINE, 0.82);
            let time_str = format!("TIME {}   •   TOP SPEED {}", wg::clock(self.s.elapsed_ms), self.s.top_speed);
            s.text_c(
                "TAP & DRAG TO DRAW TRACK  •  PINCH OR +/- TO ZOOM",
                STAGE_W * 0.5,
                STAGE_H + 43.0,
                11.5,
                C_WHITE,
                0.96,
            );
            s.text_c(&time_str, STAGE_W * 0.5, STAGE_H + 68.0, 11.0, C_GOLD, 0.95);
        }
    }
}

impl Game for LineRider {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[3];

    fn new() -> Self {
        let (rigid_rest, bind_rest, repell_rest, scarf_rest) = Self::compute_rest_lengths();
        let mut g = LineRider {
            s: Save::default(),
            trail: Trail::new(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_tool: None,
            last_ptr: None,
            cursor_world: None,
            draw_active: false,
            draw_x1: 0.0,
            draw_y1: 0.0,
            pan_active: false,
            pan_last: (0.0, 0.0),
            erase_active: false,
            restart_armed: false,
            pinch_last: None,
            rigid_rest,
            bind_rest,
            repell_rest,
            scarf_rest,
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
        self.build_preset(self.s.opt[0]);
        self.reset_rider_to_start();
        self.center_camera_for_preset();
        self.hover_icon = None;
        self.hover_tool = None;
        self.last_ptr = None;
        self.cursor_world = None;
        self.draw_active = false;
        self.pan_active = false;
        self.erase_active = false;
        self.restart_armed = false;
        self.pinch_last = None;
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

        let mut events = 0u32;

        if (input.pressed & wg::A) != 0 {
            events |= self.toggle_play_pause();
        }
        if (input.pressed & wg::B) != 0 && self.undo_last_line() {
            events |= wg::EV_BLIP;
        }

        // Keyboard D-pad camera panning in edit/pause/crash modes
        if self.s.sim_state != SIM_PLAY {
            let pan_spd = 420.0 * dt_s / self.s.cam_zoom.max(0.4);
            if (input.held & wg::LEFT) != 0 {
                self.s.cam_x = (self.s.cam_x - pan_spd).clamp(-20000.0, 20000.0);
            }
            if (input.held & wg::RIGHT) != 0 {
                self.s.cam_x = (self.s.cam_x + pan_spd).clamp(-20000.0, 20000.0);
            }
            if (input.held & wg::UP) != 0 {
                self.s.cam_y = (self.s.cam_y - pan_spd).clamp(-20000.0, 20000.0);
            }
            if (input.held & wg::DOWN) != 0 {
                self.s.cam_y = (self.s.cam_y + pan_spd).clamp(-20000.0, 20000.0);
            }
        }

        if self.s.sim_state == SIM_PLAY {
            self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
            self.s.accum_ms += dt_ms as f32;
            let mut steps = 0;
            while self.s.accum_ms >= PHYS_TICK_MS && steps < 12 && self.s.sim_state == SIM_PLAY {
                self.s.accum_ms -= PHYS_TICK_MS;
                events |= self.step_physics_tick();
                steps += 1;
            }
            self.update_follow_camera(dt_ms);
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        if !p.inside {
            self.hover_icon = None;
            self.hover_tool = None;
            self.last_ptr = None;
            self.cursor_world = None;
            self.draw_active = false;
            self.pan_active = false;
            self.erase_active = false;
            return 0;
        }

        self.last_ptr = Some((p.x, p.y));
        self.hover_icon = self.controls_row().hit(p.x, p.y);
        self.hover_tool = Self::hit_toolbar(p.x, p.y);

        let (wx, wy) = self.plan_to_world(p.x, p.y);
        self.cursor_world = if self.on_hud(p.x, p.y) { None } else { Some((wx, wy)) };

        // Top-right Go/Pause, Undo, Restart icons
        if (p.pressed & wg::M_LEFT) != 0 {
            if let Some(icon) = self.controls_row().hit(p.x, p.y) {
                return match icon {
                    Icon::Go | Icon::Pause => self.toggle_play_pause(),
                    Icon::Undo => {
                        if self.undo_last_line() {
                            wg::EV_BLIP
                        } else {
                            0
                        }
                    }
                    Icon::Restart => self.handle_restart(),
                    _ => 0,
                };
            }
            if let Some(hit) = Self::hit_toolbar(p.x, p.y) {
                match hit {
                    0..=4 => self.s.tool = hit,
                    HIT_ZOOM_OUT => self.adjust_zoom(1.0 / 1.2, None),
                    HIT_ZOOM_IN => self.adjust_zoom(1.2, None),
                    HIT_ZOOM_RESET => {
                        self.s.cam_zoom = 1.0;
                        if self.s.sim_state == SIM_EDIT {
                            self.center_camera_for_preset();
                        } else {
                            self.s.cam_x = self.s.nodes[4].x;
                            self.s.cam_y = self.s.nodes[4].y;
                        }
                    }
                    _ => {}
                }
                return wg::EV_BLIP;
            }
        }

        // Right-click erase anytime outside HUD
        if (p.pressed & wg::M_RIGHT) != 0 && !self.on_hud(p.x, p.y) {
            self.erase_active = true;
            self.erase_at(wx, wy);
        } else if (p.held & wg::M_RIGHT) != 0 && self.erase_active {
            self.erase_at(wx, wy);
        }
        if (p.released & wg::M_RIGHT) != 0 || (p.held & wg::M_RIGHT) == 0 {
            self.erase_active = false;
        }

        // Middle-click pan anytime outside HUD
        if (p.pressed & wg::M_MIDDLE) != 0 && !self.on_hud(p.x, p.y) {
            self.pan_active = true;
            self.pan_last = (p.x, p.y);
        }

        // Left-click tool action outside HUD
        if (p.pressed & wg::M_LEFT) != 0 && !self.on_hud(p.x, p.y) {
            match self.s.tool {
                TOOL_BLUE | TOOL_RED | TOOL_GREEN => {
                    let (sx, sy, _) = self.snap_point(wx, wy, false, false);
                    self.draw_active = true;
                    self.draw_x1 = sx;
                    self.draw_y1 = sy;
                }
                TOOL_ERASER => {
                    self.erase_active = true;
                    self.erase_at(wx, wy);
                }
                TOOL_PAN => {
                    self.pan_active = true;
                    self.pan_last = (p.x, p.y);
                }
                _ => {}
            }
        }

        if self.pan_active && ((p.held & wg::M_MIDDLE) != 0 || (self.s.tool == TOOL_PAN && (p.held & wg::M_LEFT) != 0))
        {
            let z = self.s.cam_zoom.max(ZOOM_MIN);
            let dpx = p.x - self.pan_last.0;
            let dpy = p.y - self.pan_last.1;
            self.s.cam_x = (self.s.cam_x - dpx / z).clamp(-20000.0, 20000.0);
            self.s.cam_y = (self.s.cam_y - dpy / z).clamp(-20000.0, 20000.0);
            self.pan_last = (p.x, p.y);
        } else if (p.held & (wg::M_LEFT | wg::M_MIDDLE)) == 0 {
            self.pan_active = false;
        }

        if self.draw_active && (p.held & wg::M_LEFT) != 0 {
            let chain_len = CHAIN_SEG_LEN_PX / self.s.cam_zoom.clamp(0.5, 1.5);
            let mut rem_x = wx - self.draw_x1;
            let mut rem_y = wy - self.draw_y1;
            let mut dist = rem_x.hypot(rem_y);
            while dist >= chain_len && (self.s.line_count as usize) < MAX_LINES {
                let step = dist.min(MAX_SEG_LEN);
                let nx = self.draw_x1 + rem_x * (step / dist);
                let ny = self.draw_y1 + rem_y * (step / dist);
                if self.add_drawn_segment(self.draw_x1, self.draw_y1, nx, ny) {
                    self.draw_x1 = nx;
                    self.draw_y1 = ny;
                    rem_x = wx - self.draw_x1;
                    rem_y = wy - self.draw_y1;
                    dist = rem_x.hypot(rem_y);
                } else {
                    break;
                }
            }
        }

        if self.erase_active && self.s.tool == TOOL_ERASER && (p.held & wg::M_LEFT) != 0 {
            self.erase_at(wx, wy);
        }

        if (p.released & wg::M_LEFT) != 0 || (p.held & wg::M_LEFT) == 0 {
            if self.draw_active {
                let min_len = MIN_SEG_LEN_PX / self.s.cam_zoom.clamp(0.5, 1.5);
                let (ex, ey, _) = self.snap_point(wx, wy, false, true);
                if (ex - self.draw_x1).hypot(ey - self.draw_y1) >= min_len {
                    self.add_drawn_segment(self.draw_x1, self.draw_y1, ex, ey);
                }
                self.draw_active = false;
            }
            if (p.held & wg::M_RIGHT) == 0 {
                self.erase_active = false;
            }
        }

        0
    }

    fn wheel(&mut self, lines: f32) -> u32 {
        if lines.abs() < 1e-4 {
            return 0;
        }
        let factor = 0.9f32.powf(lines);
        self.adjust_zoom(factor, self.last_ptr);
        0
    }

    fn pinch(&mut self, x: f32, y: f32, spread: f32) -> u32 {
        if spread <= 0.0 {
            self.pinch_last = None;
            return 0;
        }
        if let Some(prev) = self.pinch_last {
            if prev > 1.0 {
                self.adjust_zoom(spread / prev, Some((x, y)));
            }
        }
        self.pinch_last = Some(spread);
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.handle_restart();
            return true;
        }
        match code {
            32 => {
                // Spacebar toggles Ride / Pause
                self.toggle_play_pause();
                true
            }
            8 | 127 => {
                // Backspace / Delete undoes last segment
                self.undo_last_line()
            }
            _ => match char::from_u32(code as u32) {
                Some('1') => {
                    self.s.tool = TOOL_BLUE;
                    true
                }
                Some('2') => {
                    self.s.tool = TOOL_RED;
                    true
                }
                Some('3') => {
                    self.s.tool = TOOL_GREEN;
                    true
                }
                Some('e' | 'E') => {
                    self.s.tool = TOOL_ERASER;
                    true
                }
                Some('h' | 'H' | 't' | 'T') => {
                    self.s.tool = TOOL_PAN;
                    true
                }
                Some('+' | '=' | 'z' | 'Z') => {
                    self.adjust_zoom(1.15, None);
                    true
                }
                Some('-' | '_' | 'x' | 'X') => {
                    self.adjust_zoom(1.0 / 1.15, None);
                    true
                }
                Some('c' | 'C' | 'f' | 'F') => {
                    if self.s.sim_state == SIM_EDIT {
                        self.center_camera_for_preset();
                    } else {
                        self.s.cam_x = self.s.nodes[4].x;
                        self.s.cam_y = self.s.nodes[4].y;
                    }
                    true
                }
                _ => false,
            },
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        s.background(1, |s| self.draw_paper_bg(s));

        let (ox, oy) = self.shake.offset();
        let inv_z = 1.0 / self.s.cam_zoom.max(ZOOM_MIN);
        s.with_view(self.s.cam_x, self.s.cam_y, self.s.cam_zoom, |s| {
            s.with_offset(ox * inv_z, oy * inv_z, |s| {
                self.draw_world_grid(s);
                self.draw_start_flag(s);
                self.draw_track_lines(s);
                if self.s.sim_state != SIM_EDIT {
                    self.trail.draw(s, 2.2, C_TRAIL, 0.45);
                }
                self.draw_rider(s);
                self.fx.draw(s);
                self.popups.draw(s);
            });
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.sim_state == SIM_PLAY || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_i = match self.hover_icon {
            Some(Icon::Go) => 1u8,
            Some(Icon::Pause) => 2u8,
            Some(Icon::Undo) => 3u8,
            Some(Icon::Restart) => 4u8,
            _ => 0u8,
        };
        let hov_t = self.hover_tool.unwrap_or(255) as u8;
        let active_d = self.draw_active as u8;
        h = hash(h, &[hov_i, hov_t, active_d]);
        if let Some((cx, cy)) = self.cursor_world {
            h = hash(h, &cx.to_bits().to_le_bytes());
            h = hash(h, &cy.to_bits().to_le_bytes());
        }
        h
    }

    fn score(&self) -> u32 {
        self.s.max_dist
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.max_dist)
    }

    fn over(&self) -> bool {
        false
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.max_dist as i32,
            1 => self.s.top_speed as i32,
            2 => self.s.line_count as i32,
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
        if self.s.sim_state > SIM_CRASH
            || self.s.tool > TOOL_PAN
            || self.s.crashed > 1
            || self.s.gameover_emitted > 1
            || self.s.elapsed_ms < 0
            || self.s.line_count > MAX_LINES as u32
        {
            return false;
        }
        let scalars = [
            self.s.start_x,
            self.s.start_y,
            self.s.accum_ms,
            self.s.cam_x,
            self.s.cam_y,
            self.s.cam_zoom,
            self.s.rider_dist_total,
            self.s.cur_speed,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=50.0).contains(&self.s.accum_ms)
            || !(ZOOM_MIN..=ZOOM_MAX).contains(&self.s.cam_zoom)
            || self.s.cam_x.abs() > 50000.0
            || self.s.cam_y.abs() > 50000.0
            || self.s.start_x.abs() > 50000.0
            || self.s.start_y.abs() > 50000.0
            || self.s.rider_dist_total < 0.0
            || self.s.cur_speed < 0.0
        {
            return false;
        }
        for node in self.s.nodes.iter().chain(self.s.scarf.iter()) {
            let vals = [node.x, node.y, node.vx, node.vy, node.dx, node.dy];
            if vals.iter().any(|v| !v.is_finite() || v.abs() > 100000.0) {
                return false;
            }
        }
        let n = self.s.line_count as usize;
        for l in &self.s.lines[..n] {
            if l.kind > LINE_GREEN || l.flags > 7 {
                return false;
            }
            let vals = [l.x1, l.y1, l.x2, l.y2];
            if vals.iter().any(|v| !v.is_finite() || v.abs() > 50000.0) {
                return false;
            }
            if (l.x2 - l.x1).hypot(l.y2 - l.y1) < 0.5 {
                return false;
            }
        }
        self.recompute_joints();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.hover_icon = None;
        self.hover_tool = None;
        self.last_ptr = None;
        self.cursor_world = None;
        self.draw_active = false;
        self.pan_active = false;
        self.erase_active = false;
        self.restart_armed = false;
        self.pinch_last = None;
        true
    }
}

wg::game!(LineRider);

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
    fn init_and_three_track_presets() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 16 * 1024);

        // Preset 0: Hill
        assert_eq!(wg_option(0, 0), 0);
        wg_init(1);
        wg_resize(800, 600);
        wg_frame(0, 16);
        let hill_lines = wg_stat(2);
        assert!(hill_lines >= 20, "Hill preset should populate track lines, got {hill_lines}");
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(3), -1);

        // Preset 1: Loop
        assert_eq!(wg_option(0, 1), 1);
        wg_init(1);
        wg_frame(0, 16);
        let loop_lines = wg_stat(2);
        assert!(loop_lines >= 30, "Loop preset should populate loop & ramp, got {loop_lines}");

        // Preset 2: Blank
        assert_eq!(wg_option(0, 2), 2);
        wg_init(1);
        wg_frame(0, 16);
        let blank_lines = wg_stat(2);
        assert!(blank_lines > 0 && blank_lines < 10, "Blank preset should have short starter pad, got {blank_lines}");
    }

    #[test]
    fn hill_and_loop_verlet_physics_progression() {
        let _g = lock_wg();
        // Simulate Hill preset across ski jump & landing hill
        assert_eq!(wg_option(0, 0), 0);
        wg_init(7);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        let mut crashed_on_hill = false;
        for _ in 0..320 {
            wg_frame(0, 16);
            if WG_GAME.get().game.s.crashed != 0 {
                crashed_on_hill = true;
            }
        }
        assert!(!crashed_on_hill, "Hill preset ride should not crash on starter slope/jump");
        let hill_dist = wg_score();
        let hill_speed = wg_stat(1);
        assert!(hill_dist > 250, "Hill ride distance {hill_dist} too low");
        assert!(hill_speed > 50, "Hill top speed {hill_speed} too low");
        assert!(WG_GAME.get().game.s.nodes[4].x > 1350.0, "Hill rider should clear jump onto landing hill");

        // Simulate Loop preset: rider drops in, completes vertical loop without crashing, and exits right
        assert_eq!(wg_option(0, 1), 1);
        wg_init(7);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        let mut saw_loop_top = false;
        let mut crash_info: Option<(usize, f32, f32, f32, f32)> = None;
        let mut trace_pts: Vec<(usize, i32, i32)> = Vec::new();
        for f in 0..380 {
            wg_frame(0, 16);
            let g = &WG_GAME.get().game;
            if f % 30 == 0 {
                trace_pts.push((f, g.s.nodes[4].x.round() as i32, g.s.nodes[4].y.round() as i32));
            }
            if g.s.crashed != 0 && crash_info.is_none() {
                crash_info = Some((
                    f,
                    g.s.nodes[4].x,
                    g.s.nodes[4].y,
                    g.s.nodes[4].dx * PHYS_SUB_HZ,
                    g.s.nodes[4].dy * PHYS_SUB_HZ,
                ));
            }
            if g.s.nodes[4].y < 290.0 && g.s.nodes[4].x > 550.0 {
                saw_loop_top = true;
            }
        }
        assert!(crash_info.is_none(), "rider crashed on Loop preset at {:?}, trace={:?}", crash_info, trace_pts);
        assert!(saw_loop_top, "rider should reach upper half of loop-the-loop, trace={:?}", trace_pts);
        let loop_dist = wg_score();
        let loop_speed = wg_stat(1);
        assert!(loop_dist > 250, "Loop ride distance {loop_dist} too low");
        assert!(loop_speed > 60, "Loop top speed {loop_speed} too low");
        assert!(
            WG_GAME.get().game.s.nodes[4].x > 900.0,
            "Loop rider should exit loop cleanly onto exit ramp, got ({:.1}, {:.1}) trace={:?}",
            WG_GAME.get().game.s.nodes[4].x,
            WG_GAME.get().game.s.nodes[4].y,
            trace_pts
        );
    }

    #[test]
    fn pointer_drawing_undo_eraser_and_wheel_zoom() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2); // Blank preset
        wg_init(15);
        wg_resize(800, 600);
        wg_frame(0, 16);
        let base_lines = wg_stat(2);

        // Draw chained track segments with pointer
        wg_mouse(220, 260, 1);
        wg_frame(0, 16);
        wg_mouse(260, 275, 1);
        wg_frame(0, 16);
        wg_mouse(320, 295, 1);
        wg_frame(0, 16);
        wg_mouse(320, 295, 0);
        wg_frame(0, 16);

        let after_draw = wg_stat(2);
        assert!(after_draw > base_lines, "expected drawn lines > {base_lines}, got {after_draw}");

        // Undo removes last segment via B button
        wg_frame(wg::B as i32, 16);
        assert_eq!(wg_stat(2), after_draw - 1);

        // Right-click erase near first drawn segment deletes it
        wg_mouse(235, 265, 2);
        wg_frame(0, 16);
        wg_mouse(235, 265, 0);
        assert!(wg_stat(2) < after_draw - 1);

        // Wheel & pinch adjust zoom cleanly within 0.35..=2.2
        let z0 = WG_GAME.get().game.s.cam_zoom;
        wg_wheel(-200); // zoom in
        let z1 = WG_GAME.get().game.s.cam_zoom;
        assert!(z1 > z0 && z1 <= ZOOM_MAX);

        wg_pinch(400, 300, 100);
        wg_pinch(400, 300, 60); // pinch inward -> zoom out
        wg_pinch(400, 300, 0);
        let z2 = WG_GAME.get().game.s.cam_zoom;
        assert!(z2 < z1 && z2 >= ZOOM_MIN);
    }

    #[test]
    fn crash_wipeout_and_recovery() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2); // Blank
        wg_init(21);
        wg_resize(800, 600);
        wg_frame(0, 16);

        // Build a Red booster strip directly from start pad into a vertical wall to force wipeout
        {
            let g = &mut WG_GAME.get().game;
            g.push_chain(&[(135.0, 246.0), (225.0, 254.0), (315.0, 290.0)], LINE_RED);
            g.push_chain(&[(325.0, 315.0), (325.0, 180.0)], LINE_BLUE);
            g.recompute_joints();
        }
        wg_frame(wg::A as i32, 16);
        let mut hit_ev = false;
        for _ in 0..220 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                hit_ev = true;
            }
            if WG_GAME.get().game.s.crashed != 0 {
                break;
            }
        }
        assert!(hit_ev, "expected EV_HIT on wipeout impact");
        assert_eq!(WG_GAME.get().game.s.crashed, 1);

        // Restart once resets rider back to start while keeping drawn custom walls
        let lines_before_restart = wg_stat(2);
        wg_key('r' as i32);
        wg_frame(0, 16);
        assert_eq!(WG_GAME.get().game.s.crashed, 0);
        assert_eq!(WG_GAME.get().game.s.sim_state, SIM_EDIT);
        assert_eq!(wg_stat(2), lines_before_restart);
    }

    #[test]
    fn hud_toolbar_and_controls_clicks() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2);
        wg_init(88);
        wg_resize(800, 600);
        wg_frame(0, 16);

        // Click Red booster button in dock (idx 1: x = 12 + 70 = 82..146, y = 556..588)
        wg_mouse(110, 572, 1);
        wg_frame(0, 16);
        wg_mouse(110, 572, 0);
        assert_eq!(WG_GAME.get().game.s.tool, TOOL_RED);

        // Draw a red line on canvas
        let before = wg_stat(2);
        wg_mouse(260, 260, 1);
        wg_frame(0, 16);
        wg_mouse(320, 280, 1);
        wg_frame(0, 16);
        wg_mouse(320, 280, 0);
        assert!(wg_stat(2) > before);
        assert_eq!(WG_GAME.get().game.s.lines[before as usize].kind, LINE_RED);

        // Click Pan tool (idx 4: x = 12 + 280 = 292..356, y = 556..588) and drag canvas
        wg_mouse(320, 572, 1);
        wg_frame(0, 16);
        wg_mouse(320, 572, 0);
        assert_eq!(WG_GAME.get().game.s.tool, TOOL_PAN);
        let cx0 = WG_GAME.get().game.s.cam_x;
        wg_mouse(400, 300, 1);
        wg_frame(0, 16);
        wg_mouse(340, 300, 1);
        wg_frame(0, 16);
        wg_mouse(340, 300, 0);
        assert!(WG_GAME.get().game.s.cam_x > cx0);

        // Click top-right Go icon (controls_row at right=786, cy=27 -> Go center ~700, 27)
        wg_mouse(700, 27, 1);
        let ev_go = wg_frame(0, 16);
        wg_mouse(700, 27, 0);
        assert_ne!(ev_go & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.sim_state, SIM_PLAY);
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..45 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_speed = wg_stat(1);
        let saved_lines = wg_stat(2);
        assert!(saved_score > 0);

        for _ in 0..40 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > saved_score);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_speed);
        assert_eq!(wg_stat(2), saved_lines);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..20 {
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
    fn controls_go_pause_restart_and_best_score() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(33);
        wg_resize(800, 600);
        assert!(wg_best(300) >= 300);

        // Spacebar starts riding, then toggles Pause
        assert_eq!(wg_key(32), 1);
        for _ in 0..24 {
            wg_frame(0, 16);
        }
        let mid_score = wg_score();
        assert!(mid_score > 0);
        assert_eq!(WG_GAME.get().game.s.sim_state, SIM_PLAY);

        // Pause
        assert_eq!(wg_key(32), 1);
        assert_eq!(WG_GAME.get().game.s.sim_state, SIM_PAUSE);
        wg_frame(0, 16);
        assert_eq!(wg_score(), mid_score);

        // R key resets rider cleanly back to start
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(WG_GAME.get().game.s.sim_state, SIM_EDIT);
        assert_eq!(wg_score(), 0);
        assert!(wg_best(-1) >= 300);
    }
}
