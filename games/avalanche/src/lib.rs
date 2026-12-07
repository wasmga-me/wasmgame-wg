//! Avalanche — native `wasmgame-wg` port decoded from `avalanche.swf`
//! (`flash/decoded/avalanche/meta.json`, stage `550x400` @ 45 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `flash/decoded/avalanche/meta.json`: stage `550x400`, `45.0` fps, base sky `#00ccff`,
//!   altitude markers `"100ft"`, `"100ft!"`, palette `#ffffff`, `#cc0000`, `#ff9900`, `#63719c`.
//! - `scripts/frame_5/PlaceObject3_143_43/CLIPACTIONRECORD onClipEvent(load).as` & `enterFrame.as`:
//!   - Horizontal speed `speed = 8` px/frame (`hmov += 2.25`, `hmov *= 0.8`), wrap at `0 <-> 550`,
//!     tilt `+-10` deg while running.
//!   - Gravity `1.5` px/frame, terminal velocity `termv = 15` px/frame, jump impulse `jump = 19.5`
//!     px/frame (`DefineSprite_133/frame_7/DoAction.as`).
//!   - Wall-slide (`wallj = true`, `vmov *= 0.5`) and wall-jump (`hmov = 10 * wjdir`,
//!     `vmov = -19.5`, `DefineSprite_142/frame_7/DoAction.as`).
//!   - Height calculation `climb = int((-y + 306.9) / 10)` (`10` px = `1` ft), tracking
//!     `highest` as score; camera follow `vcam._y = char._y - 25`.
//!   - Block drop intervals by difficulty `0..=3`: `dbase = 30 / 21 / 12 / 7`, `drand = 20 / 20 / 20 / 15`,
//!     falling block speed `blspeed = 5` (`+-1`), small (`block`) & large (`blockbig`) crates.
//! - `scripts/DefineSprite_12_block/.../enterFrame.as` & `DefineSprite_24_blockbig/.../enterFrame.as`:
//!   - Falling blocks stack onto floor/settled blocks, push airborne player downward (`vmov = dspeed + 1`),
//!     and crush grounded players pinned beneath (`deadly == true && airborne == false`).
//! - `scripts/frame_5/PlaceObject2_122_33/CLIPACTIONRECORD onClipEvent(enterFrame).as`:
//!   - Rising lava speeds `0.5 / 0.7 / 1.2 / 1.5` px/frame across difficulties `0..=3` with
//!     catch-up cap below the player/stack and instant lethal contact (`char._y + char._height / 4`).
//! - `scripts/frame_5/PlaceObject2_114_22..28/CLIPACTIONRECORD onClipEvent(enterFrame).as`:
//!   - Progressive high-altitude sky darkening above `200ft`, `400ft`, `600ft`, `800ft`.

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4156_4101;
const FLASH_FPS: f32 = 45.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const SHAFT_MARGIN: f32 = 16.0;
const PLAY_LEFT: f32 = SHAFT_MARGIN;
const PLAY_RIGHT: f32 = STAGE_W - SHAFT_MARGIN;

const GROUND_Y: f32 = 340.0;
const LAVA_START_Y: f32 = 445.0;

const PLAYER_HALF_W: f32 = 12.0;
const PLAYER_HALF_H: f32 = 14.0;
const PLAYER_START_X: f32 = STAGE_W * 0.5;
const PLAYER_START_Y: f32 = GROUND_Y - PLAYER_HALF_H;
const CAM_LEAD_Y: f32 = 255.0;

// Authentic 45 fps physics constants from `frame_5/PlaceObject3_143_43`
const GRAVITY: f32 = 1.5;
const TERM_V: f32 = 15.0;
const JUMP_VEL: f32 = 19.5;
const WALL_KICK_VX: f32 = 10.0;
const RUN_ACCEL: f32 = 2.25;
const RUN_DAMP: f32 = 0.8;
const MAX_RUN_SPEED: f32 = 8.0;
const MAX_KICK_SPEED: f32 = 10.5;
const PX_PER_FT: f32 = 10.0;

const MAX_BLOCKS: usize = 192;

const HUD_RIGHT: f32 = 536.0;
const HUD_BTN_Y: f32 = 20.0;

// Block states
const BLK_EMPTY: u32 = 0;
const BLK_WARN: u32 = 1;
const BLK_FALLING: u32 = 2;
const BLK_SETTLED: u32 = 3;

// Palette anchored to `flash/decoded/avalanche/meta.json`
const C_SKY_LOW_TOP: u32 = hex(0x00a8f3);
const C_SKY_LOW_BOT: u32 = hex(0x74e8ff);
const C_SKY_DUSK_TOP: u32 = hex(0x4758a8);
const C_SKY_DUSK_BOT: u32 = hex(0xff9966);
const C_SKY_HIGH_TOP: u32 = hex(0x161f47);
const C_SKY_HIGH_BOT: u32 = hex(0x63719c);
const C_SKY_SPACE_TOP: u32 = hex(0x070b18);
const C_SKY_SPACE_BOT: u32 = hex(0x1e254c);

const C_CLOUD: u32 = hex(0xffffff);
const C_PEAK_FAR: u32 = hex(0x528db8);
const C_PEAK_NEAR: u32 = hex(0x3a648a);
const C_WALL_DARK: u32 = hex(0x222938);
const C_WALL_MID: u32 = hex(0x333c4f);
const C_WALL_EDGE: u32 = hex(0x667490);
const C_RULER_TICK: u32 = hex(0x9fb2d1);

const C_FLOOR_TOP: u32 = hex(0x5d677a);
const C_FLOOR_DARK: u32 = hex(0x282e3b);
const C_FLOOR_LIP: u32 = hex(0x96a3ba);

const C_LAVA_CORE: u32 = hex(0x8a0800);
const C_LAVA_RED: u32 = hex(0xcc0000);
const C_LAVA_ORANGE: u32 = hex(0xff6600);
const C_LAVA_GOLD: u32 = hex(0xffbb22);
const C_LAVA_WHITE: u32 = hex(0xfff3a8);

const C_CHAR_BODY: u32 = hex(0xffffff);
const C_CHAR_SHADE: u32 = hex(0xd5dfef);
const C_CHAR_OUTLINE: u32 = hex(0x181d29);
const C_CHAR_CHEEK: u32 = hex(0xff7d99);
const C_CHAR_FEET: u32 = hex(0xff9900);

const C_HUD_BG: u32 = hex(0x0b101d);
const C_HUD_LINE: u32 = hex(0x4b638a);
const C_WHITE: u32 = hex(0xffffff);
const C_GOLD: u32 = hex(0xffd166);
const C_CYAN: u32 = hex(0x5be3ff);
const C_GREEN: u32 = hex(0x33ff66);
const C_ORANGE: u32 = hex(0xff9900);
const C_RED: u32 = hex(0xff3b3b);
const C_WARN: u32 = hex(0xff4422);

const CRATE_COLORS: [u32; 8] = [
    hex(0xd97a38), // warm timber
    hex(0xc9443d), // crimson crate
    hex(0x2ea663), // emerald crate
    hex(0x3b82d6), // cobalt crate
    hex(0xd6a62b), // ochre gold
    hex(0x8e56c9), // royal plum
    hex(0x2da6a8), // seafoam steel
    hex(0xe06297), // berry pop
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Block {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub vy: f32,
    pub warn_rem: f32,
    pub color: u32,
    pub state: u32,
    pub kind: u32,
    pub deadly: u32,
    pub seq: u32,
}
unsafe impl Plain for Block {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub max_height: u32,
    pub cur_height: u32,
    pub crates: u32,
    pub elapsed_ms: i32,
    pub dead: u32,
    pub gameover_emitted: u32,
    pub airborne: u32,
    pub wall_slide: u32,
    pub dir: i32,
    pub wj_dir: i32,
    pub ptr_held: u32,
    pub ptr_jump: u32,
    pub ptr_steer: i32,
    pub next_seq: u32,
    pub last_milestone: u32,
    pub player_x: f32,
    pub player_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub vmovb: f32,
    pub wall_coyote: f32,
    pub cam_y: f32,
    pub lava_y: f32,
    pub lava_grace_frames: f32,
    pub stack_top_y: f32,
    pub drop_timer: f32,
    pub drop_target: f32,
    pub ptr_x: f32,
    pub ptr_y: f32,
    pub blocks: [Block; MAX_BLOCKS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [1; 1], // Normal default, overridden by wg_option / host
            rng: Rng::new(1),
            best: 0,
            max_height: 0,
            cur_height: 0,
            crates: 0,
            elapsed_ms: 0,
            dead: 0,
            gameover_emitted: 0,
            airborne: 0,
            wall_slide: 0,
            dir: 1,
            wj_dir: 0,
            ptr_held: 0,
            ptr_jump: 0,
            ptr_steer: 0,
            next_seq: 1,
            last_milestone: 0,
            player_x: PLAYER_START_X,
            player_y: PLAYER_START_Y,
            vx: 0.0,
            vy: 0.0,
            vmovb: 0.0,
            wall_coyote: 0.0,
            cam_y: PLAYER_START_Y - CAM_LEAD_Y,
            lava_y: LAVA_START_Y,
            lava_grace_frames: 0.0,
            stack_top_y: GROUND_Y,
            drop_timer: 0.0,
            drop_target: 18.0,
            ptr_x: 0.0,
            ptr_y: 0.0,
            blocks: [Block::default(); MAX_BLOCKS],
        }
    }
}

pub struct Avalanche {
    s: Save,
    fx: Particles<128>,
    popups: Popups<6>,
    shake: Shake,
    run_phase: f32,
    lava_phase: f32,
    lava_bubble_accum: f32,
    squash: f32,
    blink_timer: f32,
    hover_icon: Option<Icon>,
}

impl Default for Avalanche {
    fn default() -> Self {
        Self::new()
    }
}

impl Avalanche {
    fn difficulty(&self) -> i32 {
        self.s.opt[0].clamp(0, 3)
    }

    fn diff_label(&self) -> (&'static str, u32) {
        match self.difficulty() {
            0 => ("EASY", C_GREEN),
            1 => ("NORMAL", C_CYAN),
            2 => ("HARD", C_ORANGE),
            _ => ("INSANE", C_RED),
        }
    }

    fn drop_params(&self) -> (f32, f32, f32, f32) {
        // (dbase_frames, drand_frames, fall_speed_px_per_frame, warn_secs)
        match self.difficulty() {
            0 => (30.0, 20.0, 4.4, 0.48),
            1 => (21.0, 18.0, 5.0, 0.40),
            2 => (13.0, 14.0, 5.8, 0.34),
            _ => (7.0, 12.0, 6.6, 0.28),
        }
    }

    fn lava_params(&self) -> (f32, f32, f32) {
        // (rise_speed_px_per_frame, grace_frames, max_lag_px)
        match self.difficulty() {
            0 => (0.5, 0.0, 720.0),
            1 => (0.7, 65.0, 560.0),
            2 => (1.2, 48.0, 480.0),
            _ => (1.5, 32.0, 430.0),
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn next_drop_delay(&mut self) -> f32 {
        let (dbase, drand, _, _) = self.drop_params();
        dbase + self.s.rng.float() * drand
    }

    fn alloc_block_slot(&mut self) -> Option<usize> {
        if let Some(idx) = self.s.blocks.iter().position(|b| b.state == BLK_EMPTY) {
            return Some(idx);
        }
        // Recycle the lowest settled crate already submerged well beneath the lava surface.
        let mut best_idx = None;
        let mut lowest_y = self.s.lava_y + 36.0;
        for (i, b) in self.s.blocks.iter().enumerate() {
            if b.state == BLK_SETTLED && b.y > lowest_y {
                lowest_y = b.y;
                best_idx = Some(i);
            }
        }
        best_idx
    }

    fn spawn_block_warning(&mut self) {
        let Some(slot) = self.alloc_block_slot() else {
            return;
        };
        let (_, _, base_speed, warn_secs) = self.drop_params();
        let big = if self.difficulty() == 3 { self.s.rng.below(10) == 0 } else { self.s.rng.below(10) < 4 };
        let (w, h, kind) = if big {
            let bw = 76.0 + self.s.rng.below(15) as f32;
            let bh = 66.0 + self.s.rng.below(11) as f32;
            (bw, bh, 1)
        } else {
            let bw = 46.0 + self.s.rng.below(9) as f32;
            let bh = 44.0 + self.s.rng.below(7) as f32;
            (bw, bh, 0)
        };

        let span = (PLAY_RIGHT - PLAY_LEFT - w).max(1.0);
        let mut x = PLAY_LEFT + self.s.rng.float() * span;
        // Nudge away from any currently warning crate to avoid overlapping drop shadows
        for _ in 0..3 {
            let overlaps_warn =
                self.s.blocks.iter().any(|b| b.state == BLK_WARN && x < b.x + b.w - 4.0 && x + w > b.x + 4.0);
            if !overlaps_warn {
                break;
            }
            x = PLAY_LEFT + self.s.rng.float() * span;
        }

        let spawn_y = (self.s.cam_y - h - 8.0).min(self.s.stack_top_y - h - 220.0);
        let speed_jitter = (self.s.rng.float() * 2.0 - 1.0) * 0.8;
        let color = CRATE_COLORS[self.s.rng.below(CRATE_COLORS.len() as u32) as usize];
        let seq = self.s.next_seq;
        self.s.next_seq = self.s.next_seq.saturating_add(1).max(1);

        self.s.blocks[slot] = Block {
            x,
            y: spawn_y,
            w,
            h,
            vy: (base_speed + speed_jitter).max(3.2),
            warn_rem: warn_secs,
            color,
            state: BLK_WARN,
            kind,
            deadly: 0,
            seq,
        };
    }

    fn trigger_death(&mut self, crushed: bool) {
        if self.s.dead != 0 {
            return;
        }
        self.s.dead = 1;
        self.s.ptr_held = 0;
        self.s.ptr_jump = 0;
        self.s.ptr_steer = 0;
        self.s.vx = 0.0;
        self.s.vy = 0.0;
        self.s.vmovb = 0.0;
        self.s.best = self.s.best.max(self.s.max_height);

        let (px, py) = (self.s.player_x, self.s.player_y);
        if crushed {
            self.fx.burst(&mut self.s.rng, px, py, 26, 175.0, 5.2, 640, C_CHAR_BODY, 280.0);
            self.fx.burst(&mut self.s.rng, px, py, 16, 140.0, 3.8, 520, C_ORANGE, 220.0);
            self.fx.burst(&mut self.s.rng, px, py, 10, 110.0, 3.2, 460, C_CHAR_CHEEK, 200.0);
            self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 4.0, 42.0, C_WHITE, 0.9, 340, true);
            self.popups.push("CRUSHED!", px, (py - 22.0).min(self.s.cam_y + STAGE_H - 40.0), 14.0, C_ORANGE, 950);
        } else {
            self.fx.burst(&mut self.s.rng, px, py, 24, 185.0, 5.5, 680, C_LAVA_ORANGE, 260.0);
            self.fx.burst(&mut self.s.rng, px, py, 18, 155.0, 4.2, 560, C_LAVA_GOLD, 180.0);
            self.fx.burst(&mut self.s.rng, px, py, 14, 110.0, 5.0, 740, C_CHAR_BODY, 140.0);
            self.fx.emit(px, self.s.lava_y, 0.0, 0.0, 0.0, 0.0, 5.0, 48.0, C_LAVA_GOLD, 0.92, 380, true);
            self.popups.push("MELTED!", px, self.s.lava_y - 26.0, 14.0, C_LAVA_GOLD, 950);
        }
        self.shake.trigger(8.5, 450);
    }

    fn has_support_under(&self, left: f32, right: f32, y_probe: f32, ignore_idx: usize) -> bool {
        if y_probe >= GROUND_Y - 1.0 {
            return true;
        }
        for (i, b) in self.s.blocks.iter().enumerate() {
            if i == ignore_idx || b.state != BLK_SETTLED {
                continue;
            }
            if right > b.x + 2.0 && left < b.x + b.w - 2.0 && y_probe >= b.y - 1.5 && y_probe <= b.y + b.h {
                return true;
            }
        }
        false
    }

    fn step_physics(&mut self, f: f32, step_ms: i32, move_dir: i32, want_jump: bool) -> (bool, u32) {
        let mut events = 0u32;

        // 1. Spawn crate warnings on Flash cadence
        self.s.drop_timer += f;
        if self.s.drop_timer >= self.s.drop_target {
            self.s.drop_timer -= self.s.drop_target;
            self.s.drop_target = self.next_drop_delay();
            self.spawn_block_warning();
        }

        // 2. Tick warnings and move falling blocks (lowest bottom first)
        let mut falling_indices = [0usize; MAX_BLOCKS];
        let mut falling_count = 0usize;
        let dt_s = f / FLASH_FPS;
        for (i, b) in self.s.blocks.iter_mut().enumerate() {
            if b.state == BLK_WARN {
                b.y = (self.s.cam_y - b.h - 6.0).min(self.s.stack_top_y - b.h - 200.0);
                b.warn_rem -= dt_s;
                if b.warn_rem <= 0.0 {
                    b.warn_rem = 0.0;
                    b.state = BLK_FALLING;
                    b.y = self.s.cam_y - b.h - 2.0;
                }
            }
            if b.state == BLK_FALLING {
                falling_indices[falling_count] = i;
                falling_count += 1;
            }
        }

        falling_indices[..falling_count].sort_unstable_by(|&a, &b| {
            let ba = self.s.blocks[a].y + self.s.blocks[a].h;
            let bb = self.s.blocks[b].y + self.s.blocks[b].h;
            bb.total_cmp(&ba)
        });

        for &idx in &falling_indices[..falling_count] {
            let b = self.s.blocks[idx];
            let old_bot = b.y + b.h;
            let next_y = b.y + b.vy * f;
            let mut support_y = GROUND_Y;
            let mut support_solid = true;
            let mut support_vy = 0.0f32;

            for (j, other) in self.s.blocks.iter().enumerate() {
                if j == idx || (other.state != BLK_SETTLED && other.state != BLK_FALLING) {
                    continue;
                }
                if b.x + b.w - 1.0 <= other.x || b.x + 1.0 >= other.x + other.w {
                    continue;
                }
                if other.y >= old_bot - 3.0 && other.y < support_y {
                    support_y = other.y;
                    support_solid = other.state == BLK_SETTLED;
                    support_vy = other.vy;
                }
            }

            let deadly = if support_y - (next_y + b.h) <= 40.0 { 1 } else { 0 };
            self.s.blocks[idx].deadly = deadly;

            if next_y + b.h >= support_y {
                if support_solid {
                    self.s.blocks[idx].y = support_y - b.h;
                    self.s.blocks[idx].vy = 0.0;
                    self.s.blocks[idx].state = BLK_SETTLED;
                    self.s.blocks[idx].deadly = 0;
                    self.s.crates = self.s.crates.saturating_add(1);
                    self.s.stack_top_y = self.s.stack_top_y.min(self.s.blocks[idx].y);
                    let lx = self.s.blocks[idx].x;
                    let lw = self.s.blocks[idx].w;
                    self.fx.burst(&mut self.s.rng, lx + 4.0, support_y, 3, 45.0, 2.5, 260, C_WHITE, 120.0);
                    self.fx.burst(&mut self.s.rng, lx + lw - 4.0, support_y, 3, 45.0, 2.5, 260, C_WHITE, 120.0);
                    if self.s.blocks[idx].kind == 1 {
                        self.shake.trigger(1.4, 75);
                    }
                } else {
                    self.s.blocks[idx].y = support_y - b.h;
                    self.s.blocks[idx].vy = self.s.blocks[idx].vy.min(support_vy);
                }
            } else {
                self.s.blocks[idx].y = next_y;
            }
        }

        // 3. Player horizontal input & jump / wall-jump
        if move_dir != 0 {
            self.s.dir = move_dir;
        }
        let damp = RUN_DAMP.powf(f);
        self.s.vx = self.s.vx * damp + (move_dir as f32) * RUN_ACCEL * f;
        if move_dir != 0 {
            let cap = if self.s.vx.abs() > MAX_RUN_SPEED && self.s.vx.signum() as i32 != move_dir {
                MAX_KICK_SPEED
            } else if self.s.vx.abs() > MAX_RUN_SPEED && self.s.wall_coyote > 0.0 {
                MAX_KICK_SPEED
            } else {
                MAX_RUN_SPEED
            };
            self.s.vx = self.s.vx.clamp(-cap, cap);
        } else {
            self.s.vx = self.s.vx.clamp(-MAX_KICK_SPEED, MAX_KICK_SPEED);
            if self.s.vx.abs() < 0.04 {
                self.s.vx = 0.0;
            }
        }

        if want_jump {
            if self.s.airborne == 0 {
                self.s.vy = -JUMP_VEL;
                self.s.vx *= 0.5;
                self.s.airborne = 1;
                self.s.wall_slide = 0;
                self.squash = 0.34;
                events |= wg::EV_BLIP;
                self.fx.burst(
                    &mut self.s.rng,
                    self.s.player_x,
                    self.s.player_y + PLAYER_HALF_H,
                    6,
                    65.0,
                    2.6,
                    240,
                    C_WHITE,
                    140.0,
                );
            } else if (self.s.wall_slide != 0 || self.s.wall_coyote > 0.0) && self.s.wj_dir != 0 {
                self.s.vx = WALL_KICK_VX * (self.s.wj_dir as f32);
                self.s.vy = -JUMP_VEL;
                self.s.dir = self.s.wj_dir;
                self.s.wall_slide = 0;
                self.s.wall_coyote = 0.0;
                self.squash = 0.36;
                events |= wg::EV_BLIP;
                let wall_x = self.s.player_x - (self.s.wj_dir as f32) * PLAYER_HALF_W;
                self.fx.burst(&mut self.s.rng, wall_x, self.s.player_y, 7, 75.0, 2.5, 260, C_GOLD, 120.0);
            }
        }

        // 4. Gravity & wall-slide vertical damping
        if self.s.airborne != 0 {
            self.s.vy = (self.s.vy + GRAVITY * f).min(TERM_V);
        }
        if self.s.wall_slide != 0 && self.s.vy > 0.0 {
            self.s.vy *= 0.5f32.powf(f);
        }

        // 5. Integrate horizontal position & wrap edges (0 <-> 550)
        self.s.player_x += self.s.vx * f;
        if self.s.player_x < 0.0 {
            self.s.player_x += STAGE_W;
        } else if self.s.player_x > STAGE_W {
            self.s.player_x -= STAGE_W;
        }

        // Resolve horizontal overlaps against solid/falling crates
        let py_top = self.s.player_y - PLAYER_HALF_H + 3.0;
        let py_bot = self.s.player_y + PLAYER_HALF_H - 3.0;
        for b in &self.s.blocks {
            if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                continue;
            }
            if py_bot <= b.y || py_top >= b.y + b.h {
                continue;
            }
            let pl = self.s.player_x - PLAYER_HALF_W;
            let pr = self.s.player_x + PLAYER_HALF_W;
            if pr > b.x && pl < b.x + b.w {
                let pen_l = pr - b.x;
                let pen_r = (b.x + b.w) - pl;
                if pen_l <= pen_r {
                    self.s.player_x = b.x - PLAYER_HALF_W;
                    if self.s.vx > 0.0 {
                        self.s.vx = 0.0;
                    }
                } else {
                    self.s.player_x = b.x + b.w + PLAYER_HALF_W;
                    if self.s.vx < 0.0 {
                        self.s.vx = 0.0;
                    }
                }
            }
        }

        // 6. Integrate vertical position, check crushes & landings
        let prev_airborne = self.s.airborne;
        self.s.player_y += (self.s.vy + self.s.vmovb) * f;
        self.s.vmovb *= 0.9f32.powf(f);
        if self.s.vmovb.abs() < 0.04 {
            self.s.vmovb = 0.0;
        }

        let pl_foot = self.s.player_x - PLAYER_HALF_W + 4.0;
        let pr_foot = self.s.player_x + PLAYER_HALF_W - 4.0;

        // Ceiling / falling-block crush check
        for i in 0..MAX_BLOCKS {
            let b = self.s.blocks[i];
            if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                continue;
            }
            if pr_foot <= b.x || pl_foot >= b.x + b.w {
                continue;
            }
            let p_top = self.s.player_y - PLAYER_HALF_H;
            let p_bot = self.s.player_y + PLAYER_HALF_H;
            if p_top < b.y + b.h && p_bot > b.y + b.h - 2.0 && self.s.player_y >= b.y + b.h * 0.35 {
                let new_y = b.y + b.h + PLAYER_HALF_H;
                let new_bot = new_y + PLAYER_HALF_H;
                if b.state == BLK_FALLING {
                    let grounded_or_pinned = prev_airborne == 0 || self.has_support_under(pl_foot, pr_foot, new_bot, i);
                    if grounded_or_pinned {
                        self.s.player_y = new_y;
                        self.trigger_death(true);
                        return (true, events);
                    }
                    self.s.player_y = new_y;
                    self.s.vy = b.vy + 1.0;
                } else if self.s.vy < 0.0 {
                    self.s.player_y = new_y;
                    self.s.vy = 1.0;
                }
            }
        }

        // Floor landing
        if self.s.player_y + PLAYER_HALF_H >= GROUND_Y {
            self.s.player_y = GROUND_Y - PLAYER_HALF_H;
            if self.s.vy > 0.0 {
                self.s.vy = 0.0;
            }
        }

        // Block top landing
        for b in &self.s.blocks {
            if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                continue;
            }
            if pr_foot <= b.x || pl_foot >= b.x + b.w {
                continue;
            }
            let p_bot = self.s.player_y + PLAYER_HALF_H;
            let p_top = self.s.player_y - PLAYER_HALF_H;
            if p_bot >= b.y && p_top < b.y && p_bot <= b.y + 18.0 && (self.s.vy + self.s.vmovb) >= -0.5 {
                self.s.player_y = b.y - PLAYER_HALF_H;
                if b.state == BLK_SETTLED {
                    if self.s.vy > 0.0 {
                        self.s.vy = 0.0;
                    }
                } else {
                    self.s.vy = b.vy + 0.5;
                }
            }
        }

        // Grounded probe (`airborne == 0` when standing on floor or block top)
        let mut on_ground = self.s.player_y + PLAYER_HALF_H >= GROUND_Y - 2.5;
        if !on_ground {
            let probe_y = self.s.player_y + PLAYER_HALF_H;
            for b in &self.s.blocks {
                if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                    continue;
                }
                if pr_foot <= b.x || pl_foot >= b.x + b.w {
                    continue;
                }
                let slack = if b.state == BLK_FALLING { b.vy + 4.5 } else { 3.5 };
                if probe_y >= b.y - 1.5 && probe_y <= b.y + slack {
                    on_ground = true;
                    break;
                }
            }
        }
        self.s.airborne = if on_ground { 0 } else { 1 };
        if prev_airborne != 0 && self.s.airborne == 0 {
            self.squash = -0.26;
        }

        // 7. Wall-slide / wall-hang detection against crate sides
        let mut touch_left_falling = 0.0f32;
        let mut touch_right_falling = 0.0f32;
        let mut touch_left = false;
        let mut touch_right = false;
        let side_y0 = self.s.player_y - 6.0;
        let side_y1 = self.s.player_y + 6.0;
        for b in &self.s.blocks {
            if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                continue;
            }
            if side_y1 <= b.y || side_y0 >= b.y + b.h {
                continue;
            }
            let dist_right = (b.x - (self.s.player_x + PLAYER_HALF_W)).abs();
            let dist_left = ((self.s.player_x - PLAYER_HALF_W) - (b.x + b.w)).abs();
            if dist_right <= 2.5 {
                touch_right = true;
                if b.state == BLK_FALLING {
                    touch_right_falling = touch_right_falling.max(b.vy);
                }
            }
            if dist_left <= 2.5 {
                touch_left = true;
                if b.state == BLK_FALLING {
                    touch_left_falling = touch_left_falling.max(b.vy);
                }
            }
        }

        if self.s.airborne != 0 {
            if touch_right && (move_dir > 0 || (self.s.wall_slide != 0 && self.s.wj_dir == -1)) && self.s.vy > 0.0 {
                self.s.wall_slide = 1;
                self.s.wj_dir = -1;
                self.s.wall_coyote = 0.14;
                if touch_right_falling > 0.0 && self.s.vmovb < touch_right_falling {
                    self.s.vmovb = (self.s.vmovb + 1.0 * f).min(touch_right_falling);
                }
            } else if touch_left && (move_dir < 0 || (self.s.wall_slide != 0 && self.s.wj_dir == 1)) && self.s.vy > 0.0
            {
                self.s.wall_slide = 1;
                self.s.wj_dir = 1;
                self.s.wall_coyote = 0.14;
                if touch_left_falling > 0.0 && self.s.vmovb < touch_left_falling {
                    self.s.vmovb = (self.s.vmovb + 1.0 * f).min(touch_left_falling);
                }
            } else {
                self.s.wall_slide = 0;
                if touch_right {
                    self.s.wj_dir = -1;
                    self.s.wall_coyote = 0.12;
                } else if touch_left {
                    self.s.wj_dir = 1;
                    self.s.wall_coyote = 0.12;
                } else {
                    self.s.wall_coyote = (self.s.wall_coyote - dt_s).max(0.0);
                    if self.s.wall_coyote <= 0.0 {
                        self.s.wj_dir = 0;
                    }
                }
            }
        } else {
            self.s.wall_slide = 0;
            self.s.wall_coyote = 0.0;
            self.s.wj_dir = 0;
        }

        // 8. Height tracking & milestones (`10` px = `1` ft)
        let climb = ((GROUND_Y - PLAYER_HALF_H - self.s.player_y + 2.0) / PX_PER_FT).floor().max(0.0) as u32;
        self.s.cur_height = climb;
        if climb > self.s.max_height {
            self.s.max_height = climb;
            self.s.best = self.s.best.max(climb);
            let mile = (climb / 50) * 50;
            if mile >= 50 && mile > self.s.last_milestone {
                self.s.last_milestone = mile;
                let msg = format!("{mile}ft!");
                self.popups.push(&msg, self.s.player_x, self.s.player_y - 26.0, 13.0, C_GOLD, 900);
                events |= wg::EV_BLIP;
            }
        }

        // 9. Rising lava update & contact kill
        let (lava_speed, grace_frames, max_lag) = self.lava_params();
        if self.s.lava_grace_frames < grace_frames {
            self.s.lava_grace_frames += f;
            self.s.lava_y -= 0.4 * f;
        } else if self.s.lava_y > self.s.player_y - 50.0 {
            self.s.lava_y -= lava_speed * f;
        }
        let lag_ref = self.s.player_y.max(self.s.stack_top_y);
        if self.s.lava_grace_frames >= grace_frames && self.s.lava_y > lag_ref + max_lag {
            self.s.lava_y = lag_ref + max_lag;
        }

        if self.s.player_y + PLAYER_HALF_H * 0.5 >= self.s.lava_y {
            self.trigger_death(false);
            return (true, events);
        }

        // 10. Smooth camera tracking
        let target_cam = self.s.player_y - CAM_LEAD_Y;
        self.s.cam_y = tween::damp(self.s.cam_y, target_cam, 10.0, step_ms.max(1));

        (false, events)
    }

    fn sky_colors(height_ft: f32) -> (u32, u32, f32) {
        if height_ft < 180.0 {
            let t = (height_ft / 180.0).clamp(0.0, 1.0);
            (mix(C_SKY_DUSK_TOP, C_SKY_LOW_TOP, t), mix(C_SKY_DUSK_BOT, C_SKY_LOW_BOT, t), 0.0)
        } else if height_ft < 420.0 {
            let t = ((height_ft - 180.0) / 240.0).clamp(0.0, 1.0);
            (mix(C_SKY_HIGH_TOP, C_SKY_DUSK_TOP, t), mix(C_SKY_HIGH_BOT, C_SKY_DUSK_BOT, t), t * 0.6)
        } else {
            let t = ((height_ft - 420.0) / 360.0).clamp(0.0, 1.0);
            (mix(C_SKY_SPACE_TOP, C_SKY_HIGH_TOP, t), mix(C_SKY_SPACE_BOT, C_SKY_HIGH_BOT, t), 0.6 + 0.4 * t)
        }
    }

    fn draw_sky_background(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let cam_ft = ((GROUND_Y - PLAYER_HALF_H - (self.s.cam_y + CAM_LEAD_Y)) / PX_PER_FT).max(0.0);
        let (top_c, bot_c, star_alpha) = Self::sky_colors(cam_ft);
        s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, top_c, bot_c, 1.0);

        // Twinkling high-altitude stars
        if star_alpha > 0.02 {
            for i in 0..34u32 {
                let h = hash(0x51A4_0001, &i.to_le_bytes());
                let sx = bx0 + ((h & 0xffff) as f32 / 65535.0) * (bx1 - bx0);
                let sy = by0 + (((h >> 16) & 0xffff) as f32 / 65535.0) * (by1 - by0);
                let r = 0.7 + ((i % 3) as f32) * 0.45;
                s.disc(sx, sy, r, C_WHITE, star_alpha * (0.45 + 0.45 * ((i % 4) as f32 / 3.0)));
            }
        }

        // Distant mountain silhouette grounded along the bottom of the skyline
        let ridge_y = by1 - 85.0 + (cam_ft * 0.25).min(110.0);
        if ridge_y < by1 + 60.0 {
            let peaks_far = [
                (bx0 - 20.0, by1 + 20.0),
                (bx0 - 20.0, ridge_y + 22.0),
                (85.0, ridge_y - 34.0),
                (195.0, ridge_y + 18.0),
                (310.0, ridge_y - 46.0),
                (440.0, ridge_y + 12.0),
                (bx1 + 20.0, ridge_y - 24.0),
                (bx1 + 20.0, by1 + 20.0),
            ];
            s.fill_poly(&peaks_far, mix(C_PEAK_FAR, top_c, 0.25), 0.72);
            let peaks_near = [
                (bx0 - 20.0, by1 + 20.0),
                (bx0 - 20.0, ridge_y + 36.0),
                (130.0, ridge_y - 12.0),
                (260.0, ridge_y + 30.0),
                (385.0, ridge_y - 18.0),
                (500.0, ridge_y + 28.0),
                (bx1 + 20.0, ridge_y + 16.0),
                (bx1 + 20.0, by1 + 20.0),
            ];
            s.fill_poly(&peaks_near, mix(C_PEAK_NEAR, bot_c, 0.18), 0.85);
        }
    }

    fn draw_clouds(&self, s: &mut Screen, wx0: f32, wy0: f32, wx1: f32, wy1: f32) {
        let band0 = (wy0 / 160.0).floor() as i32 - 1;
        let band1 = (wy1 / 160.0).ceil() as i32 + 1;
        for band in band0..=band1 {
            let h_ft = ((GROUND_Y - band as f32 * 160.0) / PX_PER_FT).max(0.0);
            if h_ft > 520.0 {
                continue;
            }
            let cloud_a = (1.0 - (h_ft / 520.0)).clamp(0.0, 1.0) * 0.36;
            let h = hash(0xC10D_1234, &band.to_le_bytes());
            let cx = 65.0 + ((h & 0xff) as f32 / 255.0) * (STAGE_W - 130.0);
            let cy = band as f32 * 160.0 + (((h >> 8) & 0xff) as f32 / 255.0) * 80.0;
            if cx + 60.0 < wx0 || cx - 60.0 > wx1 || cy + 30.0 < wy0 || cy - 30.0 > wy1 {
                continue;
            }
            let w = 44.0 + (((h >> 16) & 0x1f) as f32);
            s.ellipse(cx, cy, w, 13.0, C_CLOUD, cloud_a);
            s.ellipse(cx - w * 0.42, cy + 4.0, w * 0.55, 10.0, C_CLOUD, cloud_a * 0.9);
            s.ellipse(cx + w * 0.42, cy + 4.0, w * 0.52, 9.5, C_CLOUD, cloud_a * 0.9);
        }
    }

    fn draw_side_walls_and_rulers(&self, s: &mut Screen, wx0: f32, wy0: f32, wx1: f32, wy1: f32) {
        let wall_h = wy1 - wy0 + 40.0;
        let top_y = wy0 - 20.0;
        // Left & right shaft border columns (extend off-screen on wide aspect ratios)
        let left_w = (PLAY_LEFT - wx0).max(0.0);
        if left_w > 0.0 {
            s.rect_grad_h(wx0, top_y, left_w, wall_h, 0.0, C_WALL_DARK, C_WALL_MID, 0.94);
            s.line(PLAY_LEFT - 0.8, top_y, PLAY_LEFT - 0.8, top_y + wall_h, 0.9, C_WALL_EDGE, 0.85);
        }
        let right_w = (wx1 - PLAY_RIGHT).max(0.0);
        if right_w > 0.0 {
            s.rect_grad_h(PLAY_RIGHT, top_y, right_w, wall_h, 0.0, C_WALL_MID, C_WALL_DARK, 0.94);
            s.line(PLAY_RIGHT + 0.8, top_y, PLAY_RIGHT + 0.8, top_y + wall_h, 0.9, C_WALL_EDGE, 0.85);
        }

        // Height ruler ticks every 10ft (`100px`) and bold plaques every 50ft (`500px`)
        let min_ft = (((GROUND_Y - PLAYER_HALF_H - wy1) / PX_PER_FT).floor() as i32).max(0);
        let max_ft = (((GROUND_Y - PLAYER_HALF_H - wy0) / PX_PER_FT).ceil() as i32).max(0);
        let first_tick = (min_ft / 10) * 10;
        let mut ft = first_tick;
        while ft <= max_ft {
            let y = GROUND_Y - PLAYER_HALF_H - (ft as f32) * PX_PER_FT;
            if ft % 50 == 0 {
                s.line(PLAY_LEFT - 12.0, y, PLAY_LEFT, y, 1.1, C_GOLD, 0.9);
                s.line(PLAY_RIGHT, y, PLAY_RIGHT + 12.0, y, 1.1, C_GOLD, 0.9);
                if ft > 0 {
                    let label = format!("{ft}ft");
                    s.rect(PLAY_LEFT + 3.0, y - 8.5, 36.0, 17.0, 4.0, C_HUD_BG, 0.65);
                    s.rect_outline(PLAY_LEFT + 3.0, y - 8.5, 36.0, 17.0, 4.0, 0.6, C_GOLD, 0.55);
                    s.text(&label, PLAY_LEFT + 6.5, y, 8.5, C_GOLD, 0.95);

                    s.rect(PLAY_RIGHT - 39.0, y - 8.5, 36.0, 17.0, 4.0, C_HUD_BG, 0.65);
                    s.rect_outline(PLAY_RIGHT - 39.0, y - 8.5, 36.0, 17.0, 4.0, 0.6, C_GOLD, 0.55);
                    s.text_r(&label, PLAY_RIGHT - 6.5, y, 8.5, C_GOLD, 0.95);
                }
            } else {
                s.line(PLAY_LEFT - 7.0, y, PLAY_LEFT, y, 0.7, C_RULER_TICK, 0.65);
                s.line(PLAY_RIGHT, y, PLAY_RIGHT + 7.0, y, 0.7, C_RULER_TICK, 0.65);
            }
            ft += 10;
        }
    }

    fn draw_ground(&self, s: &mut Screen, wx0: f32, wx1: f32, wy1: f32) {
        if GROUND_Y > wy1 + 10.0 {
            return;
        }
        let gw = wx1 - wx0 + 20.0;
        let gh = (self.s.lava_y - GROUND_Y + 40.0).max(75.0).min(140.0);
        s.rect_grad(wx0 - 10.0, GROUND_Y, gw, gh, 0.0, C_FLOOR_TOP, C_FLOOR_DARK, 1.0);
        s.rect(wx0 - 10.0, GROUND_Y, gw, 5.5, 0.0, C_FLOOR_LIP, 0.95);
        s.line(wx0 - 10.0, GROUND_Y + 0.8, wx1 + 10.0, GROUND_Y + 0.8, 0.9, C_WHITE, 0.45);
        // Subtle stone brick seams
        let mut bx = ((PLAY_LEFT) / 48.0).floor() * 48.0;
        while bx < PLAY_RIGHT {
            s.line(bx, GROUND_Y + 6.0, bx, GROUND_Y + 26.0, 0.65, C_FLOOR_DARK, 0.6);
            s.line(bx + 24.0, GROUND_Y + 26.0, bx + 24.0, GROUND_Y + 48.0, 0.65, C_FLOOR_DARK, 0.55);
            bx += 48.0;
        }
        s.line(PLAY_LEFT, GROUND_Y + 26.0, PLAY_RIGHT, GROUND_Y + 26.0, 0.65, C_FLOOR_DARK, 0.5);
    }

    fn draw_warnings(&self, s: &mut Screen, wy0: f32) {
        let pulse = 0.55 + 0.45 * (self.lava_phase * 2.8).sin().abs();
        for b in &self.s.blocks {
            if b.state != BLK_WARN {
                continue;
            }
            let alpha = (0.12 + 0.14 * pulse) * (1.0 - (b.warn_rem * 0.4).clamp(0.0, 0.4));
            let col_h = (self.s.stack_top_y - wy0).clamp(100.0, 360.0);
            s.rect_grad(b.x, wy0, b.w, col_h, 0.0, C_WARN, b.color, alpha);
            let bar_y = wy0 + 36.0;
            s.rect(b.x, bar_y, b.w, 6.0, 2.5, b.color, 0.85 * pulse);
            s.rect_outline(b.x, bar_y, b.w, 6.0, 2.5, 0.8, C_WHITE, 0.8 * pulse);
            let cx = b.x + b.w * 0.5;
            s.tri((cx - 7.0, bar_y + 10.0), (cx + 7.0, bar_y + 10.0), (cx, bar_y + 19.0), C_WARN, 0.9 * pulse);
        }
    }

    fn draw_crates(&self, s: &mut Screen, wy0: f32, wy1: f32) {
        for b in &self.s.blocks {
            if b.state != BLK_FALLING && b.state != BLK_SETTLED {
                continue;
            }
            if b.y + b.h < wy0 - 16.0 || b.y > wy1 + 16.0 {
                continue;
            }
            let top_c = mix(C_WHITE, b.color, 0.24);
            let bot_c = mix(C_CHAR_OUTLINE, b.color, 0.32);
            let inner_c = mix(C_CHAR_OUTLINE, b.color, 0.14);
            let edge_c = mix(C_CHAR_OUTLINE, b.color, 0.62);

            if b.state == BLK_FALLING {
                s.shadow(b.x, b.y, b.w, b.h, 3.0, 4.5, b.color, 0.22);
            }
            s.rect_grad(b.x, b.y, b.w, b.h, 3.0, top_c, bot_c, 1.0);
            let pad = if b.kind == 1 { 7.0 } else { 5.0 };
            s.rect_grad(b.x + pad, b.y + pad, b.w - 2.0 * pad, b.h - 2.0 * pad, 1.5, b.color, inner_c, 0.92);
            // Cross-bracing plank & rivets
            s.line(b.x + pad + 1.5, b.y + pad + 1.5, b.x + b.w - pad - 1.5, b.y + b.h - pad - 1.5, 1.1, edge_c, 0.55);
            s.line(b.x + b.w - pad - 1.5, b.y + pad + 1.5, b.x + pad + 1.5, b.y + b.h - pad - 1.5, 1.1, edge_c, 0.55);
            let r_off = 3.2;
            for (rx, ry) in [
                (b.x + r_off, b.y + r_off),
                (b.x + b.w - r_off, b.y + r_off),
                (b.x + r_off, b.y + b.h - r_off),
                (b.x + b.w - r_off, b.y + b.h - r_off),
            ] {
                s.disc(rx, ry, 1.3, C_WHITE, 0.45);
            }
            s.line(b.x + 3.0, b.y + 1.3, b.x + b.w - 3.0, b.y + 1.3, 0.9, C_WHITE, 0.45);
            let outline = if b.state == BLK_FALLING && b.deadly != 0 { C_WARN } else { C_CHAR_OUTLINE };
            s.rect_outline(b.x, b.y, b.w, b.h, 3.0, 1.15, outline, 0.95);
        }
    }

    fn draw_player_at(&self, s: &mut Screen, px: f32, py: f32) {
        let tilt = if self.s.wall_slide != 0 {
            0.0
        } else if self.s.vx.abs() > 0.8 {
            (self.s.vx / MAX_RUN_SPEED).clamp(-1.0, 1.0) * 10.0f32.to_radians()
        } else {
            0.0
        };
        let sx = 1.0 - self.squash * 0.28;
        let sy = 1.0 + self.squash * 0.34;
        let xf = Transform::trs(px, py, tilt, sx, sy);

        let running = self.s.airborne == 0 && self.s.vx.abs() > 0.7;
        let stride = if running { self.run_phase.sin() * 4.5 } else { 0.0 };
        let lift_l = if running {
            (-self.run_phase.cos()).max(0.0) * 3.0
        } else if self.s.airborne != 0 {
            2.5
        } else {
            0.0
        };
        let lift_r = if running {
            (self.run_phase.cos()).max(0.0) * 3.0
        } else if self.s.airborne != 0 {
            2.5
        } else {
            0.0
        };

        // Feet
        let fl = xf.apply(-5.0 + stride, 11.5 - lift_l);
        let fr = xf.apply(5.0 - stride, 11.5 - lift_r);
        s.ellipse(fl.0, fl.1, 4.2, 2.8, C_CHAR_FEET, 1.0);
        s.ellipse(fr.0, fr.1, 4.2, 2.8, C_CHAR_FEET, 1.0);

        // Articulated arms
        let arm_swing = if running { self.run_phase.cos() * 4.0 } else { 0.0 };
        let (la_a, la_b) = if self.s.wall_slide != 0 && self.s.wj_dir == 1 {
            (xf.apply(-9.5, -1.0), xf.apply(-13.5, -5.0))
        } else if self.s.airborne != 0 {
            (xf.apply(-9.5, -1.0), xf.apply(-14.0, -7.0))
        } else {
            (xf.apply(-9.5, 0.0), xf.apply(-13.0, 4.0 + arm_swing))
        };
        let (ra_a, ra_b) = if self.s.wall_slide != 0 && self.s.wj_dir == -1 {
            (xf.apply(9.5, -1.0), xf.apply(13.5, -5.0))
        } else if self.s.airborne != 0 {
            (xf.apply(9.5, -1.0), xf.apply(14.0, -7.0))
        } else {
            (xf.apply(9.5, 0.0), xf.apply(13.0, 4.0 - arm_swing))
        };
        s.line(la_a.0, la_a.1, la_b.0, la_b.1, 2.3, C_CHAR_OUTLINE, 1.0);
        s.line(la_a.0, la_a.1, la_b.0, la_b.1, 1.4, C_CHAR_BODY, 1.0);
        s.line(ra_a.0, ra_a.1, ra_b.0, ra_b.1, 2.3, C_CHAR_OUTLINE, 1.0);
        s.line(ra_a.0, ra_a.1, ra_b.0, ra_b.1, 1.4, C_CHAR_BODY, 1.0);

        // Marshmallow blob torso
        let c_mid = xf.apply(0.0, 0.0);
        let c_shade = xf.apply(0.0, 2.2);
        s.ellipse(c_mid.0, c_mid.1, 12.2 * sx, 12.6 * sy, C_CHAR_OUTLINE, 1.0);
        s.ellipse(c_shade.0, c_shade.1, 10.7 * sx, 10.6 * sy, C_CHAR_SHADE, 1.0);
        let c_hi = xf.apply(-1.2, -1.4);
        s.ellipse(c_hi.0, c_hi.1, 9.2 * sx, 9.2 * sy, C_CHAR_BODY, 1.0);

        // Face looking in movement / wall-slide direction
        let look = (self.s.dir as f32) * 2.4;
        let cl = xf.apply(-5.2 + look, 1.8);
        let cr = xf.apply(5.2 + look, 1.8);
        s.disc(cl.0, cl.1, 2.1, C_CHAR_CHEEK, 0.65);
        s.disc(cr.0, cr.1, 2.1, C_CHAR_CHEEK, 0.65);

        let blinking = self.blink_timer > 3.15 && self.blink_timer < 3.28;
        let el = xf.apply(-3.3 + look, -2.5);
        let er = xf.apply(3.3 + look, -2.5);
        if blinking {
            s.line(el.0 - 1.5, el.1, el.0 + 1.5, el.1, 0.85, C_CHAR_OUTLINE, 1.0);
            s.line(er.0 - 1.5, er.1, er.0 + 1.5, er.1, 0.85, C_CHAR_OUTLINE, 1.0);
        } else {
            s.disc(el.0, el.1, 1.9, C_CHAR_OUTLINE, 1.0);
            s.disc(er.0, er.1, 1.9, C_CHAR_OUTLINE, 1.0);
            s.disc(el.0 - 0.5, el.1 - 0.6, 0.65, C_WHITE, 1.0);
            s.disc(er.0 - 0.5, er.1 - 0.6, 0.65, C_WHITE, 1.0);
        }

        let mouth = xf.apply(look, 2.2);
        if self.s.vy > 8.5 {
            s.disc(mouth.0, mouth.1, 1.6, C_CHAR_OUTLINE, 1.0);
        } else {
            s.arc(mouth.0, mouth.1 - 0.6, 2.1, 0.25, core::f32::consts::PI - 0.25, 0.75, C_CHAR_OUTLINE, 1.0);
        }
    }

    fn draw_player(&self, s: &mut Screen) {
        if self.s.dead != 0 {
            return;
        }
        self.draw_player_at(s, self.s.player_x, self.s.player_y);
        // Seamless wrap duplicate if straddling the 0 <-> 550 boundary
        if self.s.player_x < PLAYER_HALF_W + 4.0 {
            self.draw_player_at(s, self.s.player_x + STAGE_W, self.s.player_y);
        } else if self.s.player_x > STAGE_W - PLAYER_HALF_W - 4.0 {
            self.draw_player_at(s, self.s.player_x - STAGE_W, self.s.player_y);
        }
    }

    fn draw_lava(&self, s: &mut Screen, wx0: f32, wx1: f32, wy1: f32) {
        let ly = self.s.lava_y;
        if ly > wy1 + 48.0 {
            return;
        }
        let w = wx1 - wx0 + 20.0;
        let x0 = wx0 - 10.0;
        // Heat glow aura above lava surface
        s.rect_grad(x0, ly - 42.0, w, 44.0, 0.0, C_LAVA_ORANGE, C_LAVA_ORANGE, 0.26);
        // Deep molten magma body down to bottom of visible viewport
        let body_h = (wy1 - ly + 40.0).max(40.0);
        s.rect_grad(x0, ly + 8.0, w, body_h, 0.0, C_LAVA_RED, C_LAVA_CORE, 0.96);

        // Animated glowing crust wave bands
        let step = 18.0;
        let mut x = (x0 / step).floor() * step;
        while x <= wx1 + step {
            let wave1 = (x * 0.042 + self.lava_phase * 2.2).sin() * 3.8;
            let wave2 = (x * 0.075 - self.lava_phase * 3.1).cos() * 2.2;
            let cy = ly + wave1 + wave2;
            s.rect_grad(x, cy, step + 1.5, 16.0, 0.0, C_LAVA_GOLD, C_LAVA_RED, 0.96);
            s.rect(x, cy, step + 1.5, 4.2, 1.5, C_LAVA_WHITE, 0.78);
            x += step;
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let best = self.best();
        let (diff_name, diff_col) = self.diff_label();

        s.rect(10.0, 8.0, 352.0, 25.0, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(10.0, 8.0, 352.0, 25.0, 6.0, 0.9, C_HUD_LINE, 0.85);

        let h_str = format!("HEIGHT {}ft", self.s.max_height);
        let b_str = format!("BEST {}ft", best);
        let c_str = format!("CRATES {}", self.s.crates);
        s.text(&h_str, 18.0, 20.5, 10.5, C_WHITE, 1.0);
        s.text(&b_str, 122.0, 20.5, 10.5, C_GOLD, 1.0);
        s.text(&c_str, 212.0, 20.5, 10.5, C_CYAN, 1.0);

        s.rect(294.0, 12.0, 62.0, 17.0, 4.0, diff_col, 0.22);
        s.rect_outline(294.0, 12.0, 62.0, 17.0, 4.0, 0.7, diff_col, 0.85);
        s.text_c(diff_name, 325.0, 20.5, 8.8, diff_col, 1.0);

        Self::controls_row().draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        if self.s.elapsed_ms < 2600 && self.s.dead == 0 {
            s.rect(115.0, 40.0, 320.0, 24.0, 6.0, C_HUD_BG, 0.78);
            s.rect_outline(115.0, 40.0, 320.0, 24.0, 6.0, 0.8, C_CYAN, 0.7);
            s.text_c("LEFT/RIGHT TO RUN • UP/A TO JUMP & WALL-JUMP", STAGE_W * 0.5, 52.0, 9.2, C_WHITE, 0.96);
        } else if self.s.dead != 0 {
            s.rect(180.0, 44.0, 190.0, 26.0, 6.0, C_HUD_BG, 0.88);
            s.rect_outline(180.0, 44.0, 190.0, 26.0, 6.0, 1.0, C_ORANGE, 0.9);
            s.text_c("GAME OVER! PRESS R", STAGE_W * 0.5, 57.0, 11.0, C_GOLD, 1.0);
        }

        // Portrait framing & dedicated touch controls when viewport has vertical headroom
        if vy1 > STAGE_H + 50.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_ORANGE, 0.55);
            s.rect(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 94.0, 10.0, C_HUD_BG, 0.85);
            s.rect_outline(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 94.0, 10.0, 0.9, C_HUD_LINE, 0.8);

            let btn_y = STAGE_H + 30.0;
            let btn_h = 48.0;
            let buttons = [
                (28.0, 148.0, "LEFT", C_CYAN, self.s.ptr_steer < 0),
                (190.0, 170.0, "JUMP", C_GOLD, self.s.ptr_jump != 0 || self.s.airborne != 0),
                (374.0, 148.0, "RIGHT", C_CYAN, self.s.ptr_steer > 0),
            ];
            for (bx, bw, label, col, active) in buttons {
                let a = if active { 0.34 } else { 0.16 };
                s.rect(bx, btn_y, bw, btn_h, 8.0, col, a);
                s.rect_outline(bx, btn_y, bw, btn_h, 8.0, 1.0, col, 0.85);
                s.text_c(label, bx + bw * 0.5, btn_y + btn_h * 0.5, 13.0, C_WHITE, 0.95);
            }
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text(&time_str, 30.0, STAGE_H + 94.0, 10.0, C_GOLD, 0.95);
            s.text_r(diff_name, STAGE_W - 30.0, STAGE_H + 94.0, 10.0, diff_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_CYAN, 0.45);
            s.text_c("AVALANCHE CLIMB", STAGE_W * 0.5, -22.0, 14.0, C_GOLD, 0.9);
        }
    }
}

impl Game for Avalanche {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[4];

    fn new() -> Self {
        let mut g = Avalanche {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            run_phase: 0.0,
            lava_phase: 0.0,
            lava_bubble_accum: 0.0,
            squash: 0.0,
            blink_timer: 0.0,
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
        self.s.drop_target = match self.difficulty() {
            0 => 22.0,
            1 => 16.0,
            2 => 10.0,
            _ => 6.0,
        };
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.run_phase = 0.0;
        self.lava_phase = 0.0;
        self.lava_bubble_accum = 0.0;
        self.squash = 0.0;
        self.blink_timer = 0.0;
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
        self.lava_phase = (self.lava_phase + dt_s * 3.8) % TAU;
        self.squash = tween::damp(self.squash, 0.0, 14.0, dt_ms);
        self.blink_timer = (self.blink_timer + dt_s) % 3.6;
        if self.s.airborne == 0 && self.s.vx.abs() > 0.7 {
            self.run_phase = (self.run_phase + dt_s * 22.0) % TAU;
        }

        // Ambient rising magma bubbles & sparks along the molten crust
        self.lava_bubble_accum += dt_s;
        if self.lava_bubble_accum >= 0.09 {
            self.lava_bubble_accum -= 0.09;
            let bx = PLAY_LEFT + self.s.rng.float() * (PLAY_RIGHT - PLAY_LEFT);
            let col = if self.s.rng.below(2) == 0 { C_LAVA_GOLD } else { C_LAVA_ORANGE };
            self.fx.emit(
                bx,
                self.s.lava_y + 2.0,
                (self.s.rng.float() - 0.5) * 18.0,
                -35.0 - self.s.rng.float() * 45.0,
                48.0,
                1.2,
                2.8,
                0.4,
                col,
                0.9,
                460,
                false,
            );
        }

        if self.s.dead != 0 {
            self.s.ptr_jump = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let key_left = (input.held & wg::LEFT) != 0;
        let key_right = (input.held & wg::RIGHT) != 0;
        let move_dir = match (key_left, key_right) {
            (true, false) => -1,
            (false, true) => 1,
            (false, false) => self.s.ptr_steer.clamp(-1, 1),
            (true, true) => 0,
        };
        let mut want_jump = (input.pressed & (wg::UP | wg::A)) != 0 || self.s.ptr_jump != 0;
        self.s.ptr_jump = 0;

        let mut events = 0u32;
        let substeps = ((dt_ms + 11) / 12).max(1);
        let sub_ms = (dt_ms / substeps).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);

        for _ in 0..substeps {
            let (died, ev) = self.step_physics(sub_f, sub_ms, move_dir, want_jump);
            want_jump = false;
            events |= ev;
            if died {
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return events | wg::EV_GAMEOVER | wg::EV_LOSE;
                }
                return events;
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
            if self.s.dead == 0 {
                self.s.ptr_held = 1;
                self.s.ptr_x = p.x;
                self.s.ptr_y = p.y;
                if p.y > STAGE_H + 18.0 {
                    if p.x < 185.0 {
                        self.s.ptr_steer = -1;
                    } else if p.x > 365.0 {
                        self.s.ptr_steer = 1;
                    } else {
                        self.s.ptr_steer = 0;
                        self.s.ptr_jump = 1;
                    }
                } else {
                    let player_screen_y = self.s.player_y - self.s.cam_y;
                    if p.y < player_screen_y - 18.0 || (p.x - self.s.player_x).abs() < 42.0 {
                        self.s.ptr_jump = 1;
                    }
                    self.s.ptr_steer = if p.x < self.s.player_x - 16.0 {
                        -1
                    } else if p.x > self.s.player_x + 16.0 {
                        1
                    } else {
                        0
                    };
                }
            }
        } else if self.s.ptr_held != 0 && (p.held & wg::M_LEFT) != 0 {
            self.s.ptr_x = p.x;
            self.s.ptr_y = p.y;
            if p.y > STAGE_H + 18.0 {
                self.s.ptr_steer = if p.x < 185.0 {
                    -1
                } else if p.x > 365.0 {
                    1
                } else {
                    0
                };
            } else {
                self.s.ptr_steer = if p.x < self.s.player_x - 16.0 {
                    -1
                } else if p.x > self.s.player_x + 16.0 {
                    1
                } else {
                    0
                };
            }
        }
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.ptr_held = 0;
            self.s.ptr_steer = 0;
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
        let cam_band = (self.s.cam_y / 14.0).round() as i32;
        let bg_key = hash((self.difficulty() as u32) + 1, &cam_band.to_le_bytes());
        s.background(bg_key, |s| {
            self.draw_sky_background(s);
        });

        let (sx, sy) = self.shake.offset();
        s.with_offset(sx, sy - self.s.cam_y, |s| {
            let (wx0, wy0, wx1, wy1) = s.visible();
            self.draw_clouds(s, wx0, wy0, wx1, wy1);
            self.draw_side_walls_and_rulers(s, wx0, wy0, wx1, wy1);
            self.draw_ground(s, wx0, wx1, wy1);
            self.draw_warnings(s, wy0);
            self.draw_crates(s, wy0, wy1);
            self.draw_player(s);
            self.draw_lava(s, wx0, wx1, wy1);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.dead == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.max_height
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.max_height)
    }

    fn over(&self) -> bool {
        self.s.dead != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.max_height as i32,
            1 => self.s.crates as i32,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..=3).contains(&self.s.opt[0]) {
            return false;
        }
        if self.s.dead > 1
            || self.s.gameover_emitted > 1
            || self.s.airborne > 1
            || self.s.wall_slide > 1
            || self.s.ptr_held > 1
            || self.s.ptr_jump > 1
            || self.s.elapsed_ms < 0
            || self.s.next_seq == 0
        {
            return false;
        }
        if (self.s.dir != -1 && self.s.dir != 1)
            || !(-1..=1).contains(&self.s.wj_dir)
            || !(-1..=1).contains(&self.s.ptr_steer)
        {
            return false;
        }
        let scalars = [
            self.s.player_x,
            self.s.player_y,
            self.s.vx,
            self.s.vy,
            self.s.vmovb,
            self.s.wall_coyote,
            self.s.cam_y,
            self.s.lava_y,
            self.s.lava_grace_frames,
            self.s.stack_top_y,
            self.s.drop_timer,
            self.s.drop_target,
            self.s.ptr_x,
            self.s.ptr_y,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=STAGE_W).contains(&self.s.player_x)
            || !(-500_000.0..=1000.0).contains(&self.s.player_y)
            || self.s.vx.abs() > 40.0
            || self.s.vy.abs() > 60.0
            || self.s.vmovb.abs() > 40.0
            || !(0.0..=5.0).contains(&self.s.wall_coyote)
            || !(-500_000.0..=1000.0).contains(&self.s.cam_y)
            || !(-500_000.0..=2000.0).contains(&self.s.lava_y)
            || !(0.0..=1000.0).contains(&self.s.lava_grace_frames)
            || !(-500_000.0..=(GROUND_Y + 1.0)).contains(&self.s.stack_top_y)
            || !(0.0..=1000.0).contains(&self.s.drop_timer)
            || !(1.0..=500.0).contains(&self.s.drop_target)
            || self.s.ptr_x.abs() > 5000.0
            || self.s.ptr_y.abs() > 5000.0
        {
            return false;
        }
        for b in &self.s.blocks {
            if b.state > BLK_SETTLED || b.kind > 1 || b.deadly > 1 {
                return false;
            }
            if !b.x.is_finite()
                || !b.y.is_finite()
                || !b.w.is_finite()
                || !b.h.is_finite()
                || !b.vy.is_finite()
                || !b.warn_rem.is_finite()
            {
                return false;
            }
            if b.state != BLK_EMPTY
                && (!(10.0..=200.0).contains(&b.w)
                    || !(10.0..=200.0).contains(&b.h)
                    || !(-50.0..=STAGE_W).contains(&b.x)
                    || !(-500_000.0..=2000.0).contains(&b.y)
                    || !(0.0..=40.0).contains(&b.vy)
                    || !(0.0..=5.0).contains(&b.warn_rem))
            {
                return false;
            }
        }
        self.s.ptr_held = 0;
        self.s.ptr_jump = 0;
        self.s.ptr_steer = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(Avalanche);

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
    fn init_and_four_difficulties() {
        let _g = lock_wg();
        let mut lava_y_by_diff = [0.0f32; 4];

        for diff in 0..4 {
            assert_eq!(wg_option(0, diff), diff);
            wg_init(42);
            wg_resize(800, 600);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), 0);
            assert_eq!(wg_stat(1), 0);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);

            for _ in 0..90 {
                wg_frame(0, 22);
            }
            assert!(wg_stat(2) > 0);
            let s = unsafe { &*(wg_state() as *const Save) };
            lava_y_by_diff[diff as usize] = s.lava_y;
        }
        // Out-of-range option leaves value unchanged
        assert_eq!(wg_option(0, 99), 3);

        // Insane lava rises significantly higher (smaller Y) than Easy over identical elapsed time
        assert!(
            lava_y_by_diff[3] < lava_y_by_diff[0],
            "expected Insane lava ({}) higher than Easy lava ({})",
            lava_y_by_diff[3],
            lava_y_by_diff[0]
        );
    }

    #[test]
    fn jump_climb_walljump_and_crate_counting() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2); // Hard drops crates quickly
        wg_init(101);
        wg_resize(800, 600);

        // Jump with UP and verify height increases cleanly
        let ev = wg_frame(wg::UP as i32, 22);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        let mut peak_score = wg_score();
        for i in 0..16 {
            let btn = if i < 6 { wg::RIGHT as i32 } else { 0 };
            wg_frame(btn, 22);
            peak_score = peak_score.max(wg_score());
        }
        assert!(peak_score >= 10, "expected jump height >= 10ft, got {peak_score}");
        assert_eq!(wg_stat(0), wg_score() as i32);

        // Keep playing long enough for crates to warn, drop, and settle onto the floor
        for i in 0..160 {
            let btn = match i % 24 {
                0 => (wg::A | wg::LEFT) as i32,
                1..=10 => wg::LEFT as i32,
                12 => (wg::UP | wg::RIGHT) as i32,
                13..=22 => wg::RIGHT as i32,
                _ => 0,
            };
            if wg_over() != 0 {
                break;
            }
            wg_frame(btn, 22);
        }
        assert!(wg_stat(1) > 0, "expected landed crates > 0, got {}", wg_stat(1));

        // Verify wall-slide & wall-jump kick against a settled crate side
        let mut g = Avalanche::new();
        g.start(5);
        g.s.blocks[0] = Block {
            x: 200.0,
            y: GROUND_Y - 120.0,
            w: 50.0,
            h: 120.0,
            vy: 0.0,
            warn_rem: 0.0,
            color: CRATE_COLORS[0],
            state: BLK_SETTLED,
            kind: 1,
            deadly: 0,
            seq: 1,
        };
        g.s.player_x = 200.0 + 50.0 + PLAYER_HALF_W + 0.5;
        g.s.player_y = GROUND_Y - 70.0;
        g.s.airborne = 1;
        g.s.vy = 4.0;
        // Hold LEFT into the crate side while falling -> wall-slide slows fall
        g.update(&Input { held: wg::LEFT, pressed: 0, dt: 22 });
        assert_eq!(g.s.wall_slide, 1);
        assert_eq!(g.s.wj_dir, 1);
        assert!(g.s.vy < 4.0, "wall slide should damp downward speed, got {}", g.s.vy);
        // Press UP -> wall-jump kicks rightward (+X) and upward (-Y)
        let wj_ev = g.update(&Input { held: wg::LEFT | wg::UP, pressed: wg::UP, dt: 22 });
        assert_ne!(wj_ev & wg::EV_BLIP, 0);
        assert!(g.s.vx > 5.0 && g.s.vy < -10.0);
    }

    #[test]
    fn lava_and_crush_gameover_emitted_once() {
        let _g = lock_wg();
        // 1. Lava gameover via public wg_* ABI
        assert_eq!(wg_option(0, 3), 3); // Insane
        wg_init(77);
        wg_resize(800, 600);

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let mut hits = 0;
        for _ in 0..220 {
            let ev = wg_frame(0, 22);
            if (ev & expected) == expected {
                assert_eq!(ev, expected);
                hits += 1;
            }
        }
        assert_eq!(hits, 1, "expected exactly one lava EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::UP as i32, 22), 0);
            assert_eq!(wg_over(), 1);
        }

        // 2. Crush gameover when a falling crate pins a grounded player
        wg_option(0, 0);
        wg_init(88);
        wg_resize(800, 600);
        let sz = wg_state_size() as usize;
        let mut snap = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let s = unsafe { &mut *(snap.as_mut_ptr() as *mut Save) };
        s.blocks[0] = Block {
            x: s.player_x - 24.0,
            y: s.player_y - PLAYER_HALF_H - 48.0,
            w: 48.0,
            h: 48.0,
            vy: 6.0,
            warn_rem: 0.0,
            color: CRATE_COLORS[1],
            state: BLK_FALLING,
            kind: 0,
            deadly: 1,
            seq: 1,
        };
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&snap);
        assert_eq!(wg_state_loaded(), 1);

        let mut crush_hits = 0;
        for _ in 0..15 {
            let ev = wg_frame(0, 22);
            if (ev & expected) == expected {
                crush_hits += 1;
            }
        }
        assert_eq!(crush_hits, 1, "expected exactly one crush EV_GAMEOVER | EV_LOSE");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_frame(0, 22), 0);
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(99);
        wg_resize(800, 600);

        for i in 0..100 {
            let btn = match i % 20 {
                0 => (wg::UP | wg::RIGHT) as i32,
                1..=8 => wg::RIGHT as i32,
                10 => (wg::A | wg::LEFT) as i32,
                11..=18 => wg::LEFT as i32,
                _ => 0,
            };
            wg_frame(btn, 22);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024, "save size {sz} must be < 256 KiB");
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_crates = wg_stat(1);
        let saved_time = wg_stat(2);
        let saved_over = wg_over();
        assert!(saved_score > 0);
        assert!(saved_time > 0);

        for _ in 0..45 {
            wg_frame(0, 22);
        }
        assert!(wg_stat(2) != saved_time || wg_over() != saved_over);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_crates);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_over(), saved_over);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        // NaN field inside otherwise valid save must be rejected
        let mut bad_nan = saved.clone();
        let bad_save = unsafe { &mut *(bad_nan.as_mut_ptr() as *mut Save) };
        bad_save.player_y = f32::NAN;
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&bad_nan);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 2), 2);
        wg_init(123);

        wg_resize(800, 600);
        for i in 0..80 {
            let btn = if i % 18 == 0 { wg::UP as i32 } else { 0 };
            wg_frame(btn, 22);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 22);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_controls_restart_and_best_score() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(250) >= 250);

        // Tap above player to jump via pointer/touch
        wg_mouse(400, 150, 1);
        wg_frame(0, 22);
        wg_mouse(400, 150, 0);
        for _ in 0..8 {
            wg_frame(0, 22);
        }
        assert!(wg_score() > 0, "pointer jump should gain height");

        // Click top-right Restart icon (plan 523, 20 -> ~761, 38 on 800x600)
        wg_mouse(761, 38, 1);
        let ev = wg_frame(0, 22);
        wg_mouse(761, 38, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // Press R restart key
        wg_frame(wg::UP as i32, 22);
        wg_frame(0, 22);
        assert!(wg_score() > 0);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_score(), 0);
    }
}
