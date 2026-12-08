//! Helicopter Game — native `wasmgame-wg` port decoded from `helicoptergame.swf`
//! (`flash/decoded/helicopter/meta.json`, stage `400x300` @ 30 fps).
//!
//! Decoded ActionScript references and authentic physics constants:
//! - `frame_5/DoAction.as`: `scrollSpeed = 8`, `movieWidth = 400`, `movieHeight = 300`.
//! - `frame_5/PlaceObject2_50_19/CLIPACTIONRECORD onClipEvent(load).as` & `enterFrame`:
//!   `gravity = 0` on hover launch (`scrollStart = false`), activating `gravity = 1.25`
//!   and `scrollStart = true` on first thrust; thrust `-2.0` per 30 fps frame;
//!   `friction = 0.9` (`yspeed = (yspeed + accel) * 0.9`, interpolated smoothly across `dt`);
//!   `maxScrollSpeed = 30`; nose tilt `-5` deg while thrusting, `+1`..`+2` deg while gliding.
//! - `frame_5/PlaceObject2_29_11` (`blockController`): undulating cavern gap narrowing at
//!   `shrinkSpeed = 0.08` per 30 fps frame down to `180` units.
//! - `frame_5/PlaceObject2_53_41` & `PlaceObject2_28_9` (`wallBlock`): continuous ceiling and
//!   floor cavern columns scrolling left at `scrollSpeed`.
//! - `frame_5/PlaceObject2_54_43` & `PlaceObject2_30_13` (`obstacle`): glowing green pillar
//!   obstacles scrolling across the corridor every `~200` units.
//! - `frame_5/PlaceObject2_51_39` (`trail`): smoke trail emitted from tail on `scrollStart`.
//! - `frame_5/PlaceObject2_60_48`: `distance += 1` per 30 fps frame; updates `_root.best`.

use core::f32::consts::TAU;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::circle_vs_rect;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4845_0001;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 400.0;
const STAGE_H: f32 = 300.0;

const HELI_X: f32 = 96.0;
const HELI_START_Y: f32 = 150.0;

const GRAVITY: f32 = 1.25;
const THRUST: f32 = 2.0;
const FRICTION: f32 = 0.9;
const SCROLL_SPEED_CLASSIC: f32 = 8.0;
const SCROLL_SPEED_TURBO: f32 = 11.5;
const SHRINK_SPEED: f32 = 0.08;
const INITIAL_GAP_H: f32 = 248.0;
const MIN_GAP_CLASSIC: f32 = 180.0;
const MIN_GAP_TURBO: f32 = 166.0;

const COL_W: f32 = 16.0;
const LEFT_EDGE: f32 = -140.0;
const OBS_SPAWN_X: f32 = 540.0;
const MAX_COLS: usize = 48;
const MAX_OBS: usize = 8;
const MAX_SMOKE: usize = 48;

const HUD_RIGHT: f32 = 390.0;
const HUD_BTN_Y: f32 = 18.0;

// Classic Helicopter palette anchored to `flash/decoded/helicopter/meta.json`
const C_SKY_TOP: u32 = hex(0x040712);
const C_SKY_MID: u32 = hex(0x0a1328);
const C_SKY_BOT: u32 = hex(0x060b18);
const C_STRATA: u32 = hex(0x132242);
const C_ROCK_DEEP: u32 = hex(0x082212);
const C_ROCK_MID: u32 = hex(0x134723);
const C_WALL_BODY: u32 = hex(0x28b84c);
const C_WALL_GLOW: u32 = hex(0x66ff66);
const C_WALL_HIGH: u32 = hex(0xb8ffb4);
const C_PILLAR_DARK: u32 = hex(0x1a7834);
const C_PILLAR_BRIGHT: u32 = hex(0x52f262);
const C_HELI_BLUE: u32 = hex(0x3366cc);
const C_HELI_LIGHT: u32 = hex(0x3399ff);
const C_HELI_DARK: u32 = hex(0x003366);
const C_GLASS: u32 = hex(0x9be6ff);
const C_WHITE: u32 = hex(0xffffff);
const C_METAL: u32 = hex(0x9999cc);
const C_SMOKE: u32 = hex(0xa09cd0);
const C_ORANGE: u32 = hex(0xff9900);
const C_YELLOW: u32 = hex(0xffff00);
const C_GOLD: u32 = hex(0xffd166);
const C_HUD_BG: u32 = hex(0x070d1a);
const C_HUD_LINE: u32 = hex(0x336699);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CaveCol {
    pub x: f32,
    pub top_y: f32,
    pub bot_y: f32,
}
unsafe impl Plain for CaveCol {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Obstacle {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub active: u32,
}
unsafe impl Plain for Obstacle {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SmokePuff {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub alpha: f32,
    pub active: u32,
}
unsafe impl Plain for SmokePuff {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub distance: u32,
    pub dist_accum: f32,
    pub elapsed_ms: i32,
    pub scroll_start: u32,
    pub broken: u32,
    pub gameover_emitted: u32,
    pub pointer_down: u32,
    pub pointer_pulse: u32,
    pub heli_x: f32,
    pub heli_y: f32,
    pub yspeed: f32,
    pub gravity: f32,
    pub heli_rot: f32,
    pub gap_center: f32,
    pub gap_height: f32,
    pub target_y: f32,
    pub cave_yspeed: f32,
    pub cave_frames_rem: f32,
    pub scroll_x: f32,
    pub next_obs_dist: f32,
    pub smoke_accum: f32,
    pub cols: [CaveCol; MAX_COLS],
    pub obs: [Obstacle; MAX_OBS],
    pub smoke: [SmokePuff; MAX_SMOKE],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            distance: 0,
            dist_accum: 0.0,
            elapsed_ms: 0,
            scroll_start: 0,
            broken: 0,
            gameover_emitted: 0,
            pointer_down: 0,
            pointer_pulse: 0,
            heli_x: HELI_X,
            heli_y: HELI_START_Y,
            yspeed: 0.0,
            gravity: 0.0,
            heli_rot: 0.0,
            gap_center: STAGE_H * 0.5,
            gap_height: INITIAL_GAP_H,
            target_y: STAGE_H * 0.5,
            cave_yspeed: 0.0,
            cave_frames_rem: 30.0,
            scroll_x: 0.0,
            next_obs_dist: 40.0,
            smoke_accum: 0.0,
            cols: [CaveCol::default(); MAX_COLS],
            obs: [Obstacle::default(); MAX_OBS],
            smoke: [SmokePuff::default(); MAX_SMOKE],
        }
    }
}

pub struct Helicopter {
    s: Save,
    fx: Particles<96>,
    popups: Popups<4>,
    shake: Shake,
    rotor_phase: f32,
    hover_phase: f32,
    flame_phase: f32,
    hover_icon: Option<Icon>,
}

impl Default for Helicopter {
    fn default() -> Self {
        Self::new()
    }
}

impl Helicopter {
    fn scroll_speed(&self) -> f32 {
        if self.s.opt[0] == 1 {
            SCROLL_SPEED_TURBO
        } else {
            SCROLL_SPEED_CLASSIC
        }
    }

    fn min_gap(&self) -> f32 {
        if self.s.opt[0] == 1 {
            MIN_GAP_TURBO
        } else {
            MIN_GAP_CLASSIC
        }
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn gen_next_col(&mut self, x: f32, flat: bool) -> CaveCol {
        if flat {
            let half = self.s.gap_height * 0.5;
            return CaveCol { x, top_y: self.s.gap_center - half, bot_y: self.s.gap_center + half };
        }
        let col_frames = COL_W / self.scroll_speed();
        let min_gap = self.min_gap();
        if self.s.gap_height > min_gap {
            self.s.gap_height = (self.s.gap_height - SHRINK_SPEED * col_frames).max(min_gap);
        }
        let half = self.s.gap_height * 0.5;
        let y_min = half + 6.0;
        let y_max = (STAGE_H - half - 6.0).max(y_min);
        let near_target = (self.s.gap_center - self.s.target_y).abs() <= 5.0;
        if near_target || self.s.cave_frames_rem <= 0.0 {
            let span = (y_max - y_min).max(1.0);
            self.s.target_y = y_min + self.s.rng.float() * span;
            let frames = self.s.rng.range(24, 58) as f32;
            self.s.cave_frames_rem = frames;
            self.s.cave_yspeed = ((self.s.target_y - self.s.gap_center) / frames).clamp(-3.2, 3.2);
        }
        self.s.gap_center = (self.s.gap_center + self.s.cave_yspeed * col_frames).clamp(y_min, y_max);
        self.s.cave_frames_rem = (self.s.cave_frames_rem - col_frames).max(0.0);
        CaveCol { x, top_y: self.s.gap_center - half, bot_y: self.s.gap_center + half }
    }

    fn spawn_obstacle(&mut self) {
        let Some(slot) = self.s.obs.iter().position(|o| o.active == 0) else {
            return;
        };
        let obs_w = 22.0;
        let mut top_y = 26.0f32;
        let mut bot_y = 274.0f32;
        for c in &self.s.cols {
            if c.x + COL_W >= OBS_SPAWN_X - 4.0 && c.x <= OBS_SPAWN_X + obs_w + 4.0 {
                top_y = top_y.max(c.top_y);
                bot_y = bot_y.min(c.bot_y);
            }
        }
        let avail = (bot_y - top_y).max(100.0);
        let obs_h = (56.0 + self.s.rng.float() * 16.0).min((avail - 74.0).max(32.0));
        let lo = top_y + 10.0;
        let hi = (bot_y - obs_h - 10.0).max(lo);
        let mut obs_y = lo + self.s.rng.float() * (hi - lo);
        let clear_above = obs_y - top_y;
        let clear_below = bot_y - (obs_y + obs_h);
        if clear_above.max(clear_below) < 62.0 {
            obs_y = if clear_above >= clear_below { (bot_y - obs_h - 10.0).max(lo) } else { lo };
        }
        self.s.obs[slot] = Obstacle { x: OBS_SPAWN_X, y: obs_y, w: obs_w, h: obs_h, active: 1 };
    }

    fn emit_smoke(&mut self) {
        let xf = Transform::trs(self.s.heli_x, self.s.heli_y, self.s.heli_rot, 1.0, 1.0);
        let (sx, sy) = xf.apply(-23.0, -1.0);
        let slot = self.s.smoke.iter().position(|p| p.active == 0).unwrap_or(0);
        self.s.smoke[slot] = SmokePuff {
            x: sx,
            y: sy + (self.s.rng.float() - 0.5) * 3.0,
            radius: 3.4 + self.s.rng.float() * 1.4,
            alpha: 0.72,
            active: 1,
        };
    }

    fn check_collision(&self) -> bool {
        let xf = Transform::trs(self.s.heli_x, self.s.heli_y, self.s.heli_rot, 1.0, 1.0);
        let circles =
            [(7.5f32, 0.5f32, 6.6f32), (-2.5, 0.0, 6.8), (-14.5, -1.0, 3.6), (3.0, 7.5, 3.0), (1.0, -7.8, 2.8)];
        for (lx, ly, r) in circles {
            let (cx, cy) = xf.apply(lx, ly);
            if cy - r <= 0.0 || cy + r >= STAGE_H {
                return true;
            }
            let c = Vec2::new(cx, cy);
            for col in &self.s.cols {
                if cx + r < col.x || cx - r > col.x + COL_W {
                    continue;
                }
                let top_rect = Rect::new(col.x, -120.0, COL_W, col.top_y + 120.0);
                let bot_rect = Rect::new(col.x, col.bot_y, COL_W, STAGE_H + 120.0 - col.bot_y);
                if circle_vs_rect(c, r, top_rect).is_some() || circle_vs_rect(c, r, bot_rect).is_some() {
                    return true;
                }
            }
            for o in &self.s.obs {
                if o.active == 0 {
                    continue;
                }
                let rect = Rect::new(o.x, o.y, o.w, o.h);
                if circle_vs_rect(c, r, rect).is_some() {
                    return true;
                }
            }
        }
        false
    }

    fn trigger_crash(&mut self) {
        self.s.broken = 1;
        self.s.yspeed = 0.0;
        self.s.gravity = 0.0;
        self.s.scroll_start = 0;
        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.s.best = self.s.best.max(self.s.distance);
        let (hx, hy) = (self.s.heli_x, self.s.heli_y);
        self.fx.burst(&mut self.s.rng, hx, hy, 22, 165.0, 5.5, 580, C_ORANGE, 90.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 16, 130.0, 4.0, 460, C_YELLOW, 50.0);
        self.fx.burst(&mut self.s.rng, hx, hy, 14, 95.0, 6.5, 760, C_SMOKE, -25.0);
        self.fx.emit(hx, hy, 0.0, 0.0, 0.0, 0.0, 4.0, 38.0, C_WHITE, 0.9, 360, true);
        self.fx.emit(hx, hy, 0.0, 0.0, 0.0, 0.0, 2.0, 26.0, C_ORANGE, 0.85, 280, true);
        self.shake.trigger(7.5, 420);
        self.popups.push("CRASH!", hx + 6.0, (hy - 18.0).max(40.0), 14.0, C_ORANGE, 900);
    }

    fn step_physics(&mut self, f: f32, flying: bool) -> bool {
        let accel = if flying { GRAVITY - THRUST } else { GRAVITY };
        let v_eq = accel * FRICTION / (1.0 - FRICTION);
        let damp = FRICTION.powf(f);
        self.s.yspeed = v_eq + (self.s.yspeed - v_eq) * damp;
        self.s.heli_y += self.s.yspeed * f;

        let target_rot = if flying { -5.0f32.to_radians() } else { 2.0f32.to_radians() };
        let step_ms = ((f / FLASH_FPS) * 1000.0).round() as i32;
        self.s.heli_rot = tween::damp(self.s.heli_rot, target_rot, 16.0, step_ms.max(1));

        let speed = self.scroll_speed();
        let dx = speed * f;
        self.s.scroll_x += dx;

        let dist_scale = speed / SCROLL_SPEED_CLASSIC;
        self.s.dist_accum += f * dist_scale;
        while self.s.dist_accum >= 1.0 {
            self.s.dist_accum -= 1.0;
            self.s.distance = self.s.distance.saturating_add(1);
            if self.s.distance > self.s.best {
                self.s.best = self.s.distance;
            }
        }

        for col in &mut self.s.cols {
            col.x -= dx;
        }
        for _ in 0..MAX_COLS {
            if self.s.cols[0].x + COL_W < LEFT_EDGE {
                self.s.cols.copy_within(1.., 0);
                let next_x = self.s.cols[MAX_COLS - 2].x + COL_W;
                self.s.cols[MAX_COLS - 1] = self.gen_next_col(next_x, false);
            } else {
                break;
            }
        }

        for o in &mut self.s.obs {
            if o.active != 0 {
                o.x -= dx;
                if o.x + o.w < LEFT_EDGE - 20.0 {
                    o.active = 0;
                }
            }
        }
        self.s.next_obs_dist -= dx;
        if self.s.next_obs_dist <= 0.0 {
            self.spawn_obstacle();
            let base = if self.s.opt[0] == 1 { 188.0 } else { 196.0 };
            self.s.next_obs_dist = base + (self.s.rng.float() - 0.5) * 28.0;
        }

        for p in &mut self.s.smoke {
            if p.active != 0 {
                p.x -= dx;
                p.y -= 0.12 * f;
                p.radius += 0.14 * f;
                p.alpha -= 0.028 * f;
                if p.alpha <= 0.02 || p.x < LEFT_EDGE - 20.0 {
                    p.active = 0;
                }
            }
        }
        self.s.smoke_accum += f;
        if self.s.smoke_accum >= 1.0 {
            self.s.smoke_accum -= 1.0;
            self.emit_smoke();
        }

        if self.check_collision() {
            self.trigger_crash();
            return true;
        }
        false
    }

    fn draw_cavern_walls(&self, s: &mut Screen, vx0: f32, vy0: f32, vx1: f32, vy1: f32) {
        let top_ext = (vy0 - 30.0).min(-40.0);
        let bot_ext = (vy1 + 30.0).max(STAGE_H + 40.0);
        let first = self.s.cols[0];
        let last = self.s.cols[MAX_COLS - 1];
        if vx0 - 20.0 < first.x {
            let w = first.x - (vx0 - 20.0) + 1.0;
            self.draw_col_pair(s, vx0 - 20.0, w, first.top_y, first.bot_y, top_ext, bot_ext);
        }
        for col in &self.s.cols {
            if col.x + COL_W < vx0 - 20.0 || col.x > vx1 + 20.0 {
                continue;
            }
            self.draw_col_pair(s, col.x, COL_W + 0.4, col.top_y, col.bot_y, top_ext, bot_ext);
        }
        let last_r = last.x + COL_W;
        if last_r < vx1 + 20.0 {
            let w = vx1 + 20.0 - last_r + 1.0;
            self.draw_col_pair(s, last_r, w, last.top_y, last.bot_y, top_ext, bot_ext);
        }
    }

    fn draw_col_pair(&self, s: &mut Screen, x: f32, w: f32, top_y: f32, bot_y: f32, top_ext: f32, bot_ext: f32) {
        let top_h = (top_y - top_ext).max(0.0);
        if top_h > 0.0 {
            s.rect_grad(x, top_ext, w, top_h, 0.0, C_ROCK_DEEP, C_ROCK_MID, 1.0);
            let lip_h = 11.0f32.min(top_h);
            s.rect_grad(x, top_y - lip_h, w, lip_h, 0.0, C_WALL_BODY, C_WALL_GLOW, 1.0);
            s.line(x, top_y - 0.8, x + w, top_y - 0.8, 1.1, C_WALL_HIGH, 0.9);
            s.line(x, top_y - lip_h, x, top_y - 1.0, 0.45, C_ROCK_DEEP, 0.45);
        }
        let bot_h = (bot_ext - bot_y).max(0.0);
        if bot_h > 0.0 {
            s.rect_grad(x, bot_y, w, bot_h, 0.0, C_ROCK_MID, C_ROCK_DEEP, 1.0);
            let lip_h = 11.0f32.min(bot_h);
            s.rect_grad(x, bot_y, w, lip_h, 0.0, C_WALL_GLOW, C_WALL_BODY, 1.0);
            s.line(x, bot_y + 0.8, x + w, bot_y + 0.8, 1.1, C_WALL_HIGH, 0.9);
            s.line(x, bot_y + 1.0, x, bot_y + lip_h, 0.45, C_ROCK_DEEP, 0.45);
        }
    }

    fn draw_obstacles(&self, s: &mut Screen) {
        for o in &self.s.obs {
            if o.active == 0 {
                continue;
            }
            s.shadow(o.x, o.y, o.w, o.h, 4.0, 6.5, C_WALL_GLOW, 0.24);
            s.rect_grad_h(o.x, o.y, o.w, o.h, 3.5, C_PILLAR_DARK, C_PILLAR_BRIGHT, 1.0);
            s.rect_grad_h(o.x + 3.5, o.y + 4.0, o.w - 7.0, o.h - 8.0, 2.0, C_WALL_GLOW, C_WALL_HIGH, 0.65);
            s.rect_outline(o.x, o.y, o.w, o.h, 3.5, 1.2, C_WALL_HIGH, 0.9);
            s.rect(o.x + 4.5, o.y + 6.0, 2.5, (o.h - 12.0).max(2.0), 1.0, C_WHITE, 0.45);
        }
    }

    fn draw_smoke(&self, s: &mut Screen) {
        for p in &self.s.smoke {
            if p.active == 0 || p.alpha <= 0.01 {
                continue;
            }
            let c = mix(C_WHITE, C_SMOKE, (p.alpha / 0.72).clamp(0.0, 1.0));
            s.disc_grad(p.x, p.y, p.radius, c, C_SMOKE, p.alpha * 0.85, 0.0);
        }
    }

    fn draw_helicopter(&self, s: &mut Screen, flying: bool) {
        let bob = if self.s.scroll_start == 0 && self.s.broken == 0 { self.hover_phase.sin() * 2.4 } else { 0.0 };
        let rot = if self.s.broken != 0 { 0.22 } else { self.s.heli_rot };
        let xf = Transform::trs(self.s.heli_x, self.s.heli_y + bob, rot, 1.0, 1.0);

        if self.s.broken == 0 && flying {
            let flick = 0.7 + 0.3 * self.flame_phase.sin().abs();
            let f1 = xf.apply(-22.0, -2.5);
            let f2 = xf.apply(-22.0, 1.5);
            let f3 = xf.apply(-31.0 - 5.0 * flick, -0.5);
            s.tri(f1, f2, f3, C_ORANGE, 0.92);
            let c1 = xf.apply(-22.0, -1.2);
            let c2 = xf.apply(-22.0, 0.6);
            let c3 = xf.apply(-27.0 - 2.5 * flick, -0.3);
            s.tri(c1, c2, c3, C_YELLOW, 0.95);
        }

        // Landing skids
        let (st1a, st1b) = (xf.apply(-2.0, 5.0), xf.apply(-3.5, 9.8));
        let (st2a, st2b) = (xf.apply(7.5, 5.0), xf.apply(8.5, 9.8));
        let (ska, skb) = (xf.apply(-7.5, 10.0), xf.apply(13.0, 10.0));
        let (sk_tip, sk_top) = (xf.apply(13.0, 10.0), xf.apply(15.2, 8.2));
        s.line(st1a.0, st1a.1, st1b.0, st1b.1, 0.9, C_METAL, 1.0);
        s.line(st2a.0, st2a.1, st2b.0, st2b.1, 0.9, C_METAL, 1.0);
        s.line(ska.0, ska.1, skb.0, skb.1, 1.05, C_METAL, 1.0);
        s.line(sk_tip.0, sk_tip.1, sk_top.0, sk_top.1, 1.0, C_WHITE, 0.9);

        // Tail boom & vertical stabilizer
        let tail_boom = [(-4.0, -2.6), (-21.0, -1.6), (-21.0, 1.0), (-4.0, 3.0)];
        s.fill_poly_xf(&tail_boom, &xf, C_HELI_DARK, 1.0);
        let tail_stripe = [(-5.0, -1.5), (-19.0, -0.9), (-19.0, 0.4), (-5.0, 1.2)];
        s.fill_poly_xf(&tail_stripe, &xf, C_HELI_BLUE, 1.0);
        let tail_fin = [(-17.5, -1.0), (-22.0, -6.5), (-23.8, -6.5), (-21.5, 0.2)];
        s.fill_poly_xf(&tail_fin, &xf, C_ORANGE, 1.0);

        // Spinning tail rotor
        let tr = 4.2 * (0.35 + 0.65 * (self.rotor_phase * 1.4).sin().abs());
        let tr_c = xf.apply(-21.8, -1.5);
        let (tra, trb) = (xf.apply(-21.8, -1.5 - tr), xf.apply(-21.8, -1.5 + tr));
        s.line(tra.0, tra.1, trb.0, trb.1, 0.85, C_WHITE, 0.9);
        s.disc(tr_c.0, tr_c.1, 1.2, C_ORANGE, 1.0);

        // Main fuselage hull + underbelly + stripe
        let body = [(-5.0, -6.2), (6.5, -7.2), (15.5, -4.0), (18.8, 1.0), (15.2, 6.2), (2.0, 7.2), (-6.5, 4.6)];
        s.fill_poly_xf(&body, &xf, C_HELI_BLUE, 1.0);
        let belly = [(-6.0, 2.2), (16.5, 2.2), (14.5, 6.2), (2.0, 7.1), (-6.3, 4.5)];
        s.fill_poly_xf(&belly, &xf, C_HELI_DARK, 0.9);
        let stripe = [(-4.8, 0.5), (17.2, 0.5), (16.8, 2.2), (-5.2, 2.2)];
        s.fill_poly_xf(&stripe, &xf, C_ORANGE, 0.95);
        s.polyline_xf(&body, true, &xf, 0.65, C_HELI_LIGHT, 0.85);

        // Glass cockpit canopy & glint
        let glass = [(5.0, -5.6), (13.8, -3.4), (16.8, 0.6), (5.0, 0.8)];
        s.fill_poly_xf(&glass, &xf, C_GLASS, 0.95);
        let glint = [(7.0, -4.3), (12.6, -2.8), (13.6, -1.5), (7.5, -2.5)];
        s.fill_poly_xf(&glint, &xf, C_WHITE, 0.65);

        // Top rotor mast & spinning rotor blades
        let (ma, mb) = (xf.apply(1.5, -6.5), xf.apply(1.5, -11.2));
        s.line(ma.0, ma.1, mb.0, mb.1, 1.25, C_METAL, 1.0);
        let hub = xf.apply(1.5, -11.4);
        let blade_half = if self.s.broken != 0 { 14.0 } else { 6.5 + 18.0 * self.rotor_phase.cos().abs() };
        let (ba, bb) = (xf.apply(1.5 - blade_half, -11.6), xf.apply(1.5 + blade_half, -11.6));
        s.line(ba.0, ba.1, bb.0, bb.1, 1.15, C_WHITE, 0.95);
        if self.s.broken == 0 {
            let (da, db) = (xf.apply(-23.0, -11.6), xf.apply(26.0, -11.6));
            s.line(da.0, da.1, db.0, db.1, 0.7, C_METAL, 0.28);
        }
        s.disc(hub.0, hub.1, 1.8, C_GOLD, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let best = self.best();
        let mode_label = if self.s.opt[0] == 1 { "TURBO" } else { "CLASSIC" };
        let mode_col = if self.s.opt[0] == 1 { C_ORANGE } else { C_HELI_LIGHT };

        s.rect(8.0, 6.0, 266.0, 24.0, 6.0, C_HUD_BG, 0.82);
        s.rect_outline(8.0, 6.0, 266.0, 24.0, 6.0, 0.85, C_HUD_LINE, 0.85);

        let dist_str = format!("DIST {}", self.s.distance);
        let best_str = format!("BEST {}", best);
        s.text(&dist_str, 16.0, 18.0, 11.5, C_WHITE, 1.0);
        s.text(&best_str, 102.0, 18.0, 11.5, C_WALL_GLOW, 1.0);

        s.rect(198.0, 10.0, 68.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(198.0, 10.0, 68.0, 16.0, 4.0, 0.7, mode_col, 0.8);
        s.text_c(mode_label, 232.0, 18.0, 9.5, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        if self.s.scroll_start == 0 && self.s.broken == 0 {
            s.rect(112.0, 212.0, 232.0, 42.0, 8.0, C_HUD_BG, 0.85);
            s.rect_outline(112.0, 212.0, 232.0, 42.0, 8.0, 1.0, C_WALL_GLOW, 0.75);
            s.text_c("HOLD CLICK / SPACE / UP TO FLY", 228.0, 226.0, 10.5, C_WHITE, 1.0);
            s.text_c("DODGE CAVERN WALLS & GREEN PILLARS", 228.0, 242.0, 8.5, C_WALL_GLOW, 0.95);
        } else if self.s.broken != 0 {
            s.rect(136.0, 42.0, 128.0, 24.0, 6.0, C_HUD_BG, 0.85);
            s.rect_outline(136.0, 42.0, 128.0, 24.0, 6.0, 1.0, C_ORANGE, 0.9);
            s.text_c("CRASHED! PRESS R", 200.0, 54.0, 10.5, C_GOLD, 1.0);
        }

        // Portrait telemetry framing when tall aspect ratio leaves extra vertical headroom
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_WALL_GLOW, 0.45);
            s.rect(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 46.0, 8.0, C_HUD_BG, 0.82);
            s.rect_outline(18.0, STAGE_H + 22.0, STAGE_W - 36.0, 46.0, 8.0, 0.9, C_HUD_LINE, 0.75);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text("TOUCH & HOLD ANYWHERE TO CLIMB", 30.0, STAGE_H + 38.0, 10.0, C_WHITE, 0.95);
            s.text(&time_str, 30.0, STAGE_H + 54.0, 9.5, C_GOLD, 0.95);
            s.text_r(mode_label, STAGE_W - 30.0, STAGE_H + 54.0, 9.5, mode_col, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_WALL_GLOW, 0.45);
            s.text_c("HELICOPTER CAVE RUN", STAGE_W * 0.5, -24.0, 13.0, C_WALL_GLOW, 0.9);
        }
    }
}

impl Game for Helicopter {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Helicopter {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            rotor_phase: 0.0,
            hover_phase: 0.0,
            flame_phase: 0.0,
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
        for i in 0..MAX_COLS {
            let x = LEFT_EDGE + i as f32 * COL_W;
            let flat = x <= 240.0;
            self.s.cols[i] = self.gen_next_col(x, flat);
        }
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.rotor_phase = 0.0;
        self.hover_phase = 0.0;
        self.flame_phase = 0.0;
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
        self.rotor_phase = (self.rotor_phase + dt_s * 34.0) % TAU;
        self.hover_phase = (self.hover_phase + dt_s * 4.2) % TAU;
        self.flame_phase = (self.flame_phase + dt_s * 45.0) % TAU;

        if self.s.broken != 0 {
            self.s.pointer_pulse = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        let thrust_key = (input.held & (wg::A | wg::UP)) != 0 || (input.pressed & (wg::A | wg::UP)) != 0;
        let thrust_ptr = self.s.pointer_down != 0 || self.s.pointer_pulse != 0;
        let flying = thrust_key || thrust_ptr;
        self.s.pointer_pulse = 0;

        let mut events = 0u32;
        if self.s.scroll_start == 0 {
            if !flying {
                return 0;
            }
            self.s.scroll_start = 1;
            self.s.gravity = GRAVITY;
            events |= wg::EV_BLIP;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let substeps = ((dt_ms + 16) / 17).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);
        for _ in 0..substeps {
            if self.step_physics(sub_f, flying) {
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return wg::EV_GAMEOVER | wg::EV_LOSE;
                }
                return 0;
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
            if self.s.broken == 0 {
                self.s.pointer_down = 1;
                self.s.pointer_pulse = 1;
            }
        }
        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.pointer_down = 0;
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
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_SKY_TOP, C_SKY_BOT, 1.0);
            s.rect_grad(bx0, 20.0, bx1 - bx0, STAGE_H - 40.0, 0.0, C_SKY_MID, C_SKY_BOT, 0.55);
            // Subtle cave grid lines
            let mut gx = (bx0 / 40.0).floor() * 40.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.35, C_STRATA, 0.28);
                gx += 40.0;
            }
            let mut gy = (by0 / 40.0).floor() * 40.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.35, C_STRATA, 0.25);
                gy += 40.0;
            }
        });

        let (ox, oy) = self.shake.offset();
        let (vx0, vy0, vx1, vy1) = s.visible();
        let flying = self.s.pointer_down != 0 || self.s.heli_rot < -0.02;

        s.with_offset(ox, oy, |s| {
            // Slow parallax cavern pillars in background
            let para = (self.s.scroll_x * 0.25) % 90.0;
            let mut px = ((vx0 - 90.0) / 90.0).floor() * 90.0 - para;
            while px <= vx1 + 90.0 {
                s.rect_grad(px, 16.0, 14.0, STAGE_H - 32.0, 2.0, C_STRATA, C_SKY_BOT, 0.22);
                px += 90.0;
            }

            self.draw_cavern_walls(s, vx0, vy0, vx1, vy1);
            self.draw_obstacles(s);
            self.draw_smoke(s);
            self.draw_helicopter(s, flying);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.broken == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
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
        self.s.distance
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.distance)
    }

    fn over(&self) -> bool {
        self.s.broken != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.distance as i32,
            1 => self.best() as i32,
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
        if self.s.scroll_start > 1
            || self.s.broken > 1
            || self.s.gameover_emitted > 1
            || self.s.pointer_down > 1
            || self.s.pointer_pulse > 1
            || self.s.elapsed_ms < 0
        {
            return false;
        }
        let scalars = [
            self.s.dist_accum,
            self.s.heli_x,
            self.s.heli_y,
            self.s.yspeed,
            self.s.gravity,
            self.s.heli_rot,
            self.s.gap_center,
            self.s.gap_height,
            self.s.target_y,
            self.s.cave_yspeed,
            self.s.cave_frames_rem,
            self.s.scroll_x,
            self.s.next_obs_dist,
            self.s.smoke_accum,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(20.0..=380.0).contains(&self.s.heli_x)
            || !(-50.0..=350.0).contains(&self.s.heli_y)
            || self.s.yspeed.abs() > 100.0
            || !(0.0..=10.0).contains(&self.s.gravity)
            || self.s.heli_rot.abs() > 2.0
            || !(20.0..=280.0).contains(&self.s.gap_center)
            || !(80.0..=290.0).contains(&self.s.gap_height)
            || !(0.0..=200.0).contains(&self.s.cave_frames_rem)
            || !(0.0..=10.0).contains(&self.s.dist_accum)
            || !(-50.0..=600.0).contains(&self.s.next_obs_dist)
            || !(0.0..=10.0).contains(&self.s.smoke_accum)
        {
            return false;
        }
        for (i, col) in self.s.cols.iter().enumerate() {
            if !col.x.is_finite() || !col.top_y.is_finite() || !col.bot_y.is_finite() {
                return false;
            }
            if col.x < -300.0 || col.x > 900.0 || col.top_y < -20.0 || col.bot_y > 320.0 || col.bot_y - col.top_y < 40.0
            {
                return false;
            }
            if i > 0 && (col.x - self.s.cols[i - 1].x - COL_W).abs() > 0.25 {
                return false;
            }
        }
        for o in &self.s.obs {
            if o.active > 1
                || !o.x.is_finite()
                || !o.y.is_finite()
                || !o.w.is_finite()
                || !o.h.is_finite()
                || o.w < 0.0
                || o.h < 0.0
            {
                return false;
            }
        }
        for p in &self.s.smoke {
            if p.active > 1
                || !p.x.is_finite()
                || !p.y.is_finite()
                || !p.radius.is_finite()
                || !p.alpha.is_finite()
                || p.radius < 0.0
            {
                return false;
            }
        }
        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        true
    }
}

wg::game!(Helicopter);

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
    fn wg_init_hover_and_launch() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_over(), 0);

        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);
        assert!(wg_stat(2) > 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn score_progression_classic_and_turbo() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(800, 600);
        wg_frame(wg::UP as i32, 16);
        for i in 0..36 {
            let btn = if i % 3 == 0 { wg::UP as i32 } else { 0 };
            wg_frame(btn, 16);
        }
        let classic_score = wg_score();
        assert!(classic_score > 0);
        assert_eq!(wg_stat(0), classic_score as i32);
        assert!(wg_stat(1) >= classic_score as i32);
        assert!(wg_stat(2) > 0);
        assert_eq!(wg_stat(3), -1);

        wg_option(0, 1);
        wg_init(101);
        wg_frame(wg::UP as i32, 16);
        for i in 0..36 {
            let btn = if i % 3 == 0 { wg::UP as i32 } else { 0 };
            wg_frame(btn, 16);
        }
        let turbo_score = wg_score();
        assert!(turbo_score > classic_score, "turbo {turbo_score} should outscore classic {classic_score}");
    }

    #[test]
    fn crash_emits_gameover_and_lose_only_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);

        let mut gameover_hits = 0;
        let expected_ev = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..120 {
            let ev = wg_frame(0, 16);
            if ev != 0 {
                assert_eq!(ev, expected_ev);
                gameover_hits += 1;
            }
        }
        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);

        for _ in 0..25 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for i in 0..30 {
            let btn = if i % 2 == 0 { wg::A as i32 } else { 0 };
            wg_frame(btn, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 1024 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_over = wg_over();
        let saved_time = wg_stat(2);
        assert!(saved_score > 0);

        for _ in 0..30 {
            wg_frame(0, 16);
        }
        assert!(wg_score() != saved_score || wg_over() != saved_over);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_over(), saved_over);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save must be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save must also be rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..18 {
            wg_frame(wg::A as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_restart_and_best_score() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);

        assert!(wg_best(250) >= 250);
        // Click playfield to launch
        wg_mouse(200, 300, 1);
        wg_frame(0, 16);
        wg_mouse(200, 300, 0);
        for _ in 0..15 {
            wg_frame(0, 16);
        }
        assert!(wg_score() > 0);

        // Click top-right Restart icon button (plan ~377, 18 -> 754, 36 on 800x600)
        wg_mouse(754, 36, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(754, 36, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        let mut h = Helicopter::new();
        h.set_best(420);
        assert_eq!(h.best(), 420);
    }
}
