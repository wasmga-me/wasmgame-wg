//! Asteroids — native `wasmgame-wg` port decoded from `asteroids.swf`
//! (`flash/decoded/asteroids/meta.json`, stage `500x375` @ `30 fps`, SWF v6 AVM1).
//!
//! Decoded ActionScript references and authentic gameplay constants:
//! - `scripts/scripts/frame_2/DoAction.as`:
//!   - `xMax = 500`, `yMax = 375` stage dimensions;
//!   - `MovieClip.prototype.wrapPos` toroidal stage wrap for ship, missiles, and asteroids,
//!     and vertical wrap with horizontal exit (`hideSaucer`) for UFO saucers;
//!   - `introAsteroids` scale tiers `100` (Large), `50` (Medium), `25` (Small).
//! - `scripts/scripts/frame_3/DoAction.as`:
//!   - Ship starts at `(250, 190)` facing up (`_rotation = 0`, `vx = sin(rot)`, `vy = -cos(rot)`);
//!   - `LEFT` / `RIGHT` rotate `10 deg` per 30 fps frame (`300 deg/s`);
//!   - `UP` thrusts `dx += vx / 4`, `dy += vy / 4` with `friction = 0.98` per 30 fps frame;
//!   - `SPACE` (`A`) fires up to `4` player missiles (`missile0..3_mc`) at speed `10` + ship velocity
//!     with `fuse = 24` frames; `SHIFT` (`B`) engages Hyperspace teleport with zeroed velocity;
//!   - `newGame` spawns `level >= 7 ? 10 : level + 3` Large asteroids (`speed = 1.5`) outside
//!     `safeArea_mc`, with heartbeat tempo `beatCount = level >= 7 ? 400 : 1100 - level * 100`;
//!   - `asteroidMover` splits Large (`100`, `+20`) -> `2` Medium (`50`, `+50`) -> `2` Small
//!     (`25`, `+100`) and clears wave when `asteroidCount == 0 && !saucer_mc._visible`;
//!   - `saucerMover` spawns Large erratic UFO (`+200`, random fire) and Small sniper UFO
//!     (`+1000`, aimed fire toward ship with jitter), firing `missile4_mc` (`speed = 8`);
//!   - `3` starting lives (`lives = 3`), extra life every `10_000` points (`int(score / 10000)`).

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{circle_vs_circle, point_in_poly};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x4153_5401;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 500.0;
const STAGE_H: f32 = 375.0;
const SHIP_SPAWN_X: f32 = 250.0;
const SHIP_SPAWN_Y: f32 = 190.0;

// Authentic Flash physics & scoring constants (`frame_3/DoAction.as`)
const FRICTION: f32 = 0.98;
const ROT_STEP_RAD: f32 = 10.0 * PI / 180.0;
const THRUST_CLASSIC: f32 = 0.25;
const THRUST_HYPER: f32 = 0.30;
const PLAYER_SHOT_SPEED: f32 = 10.0;
const PLAYER_SHOT_FUSE: f32 = 26.0;
const UFO_SHOT_SPEED: f32 = 8.0;
const UFO_SHOT_FUSE: f32 = 26.0;
const AST_BASE_SPEED: f32 = 1.5;

const R_SHIP: f32 = 11.0;
const R_LARGE: f32 = 27.0;
const R_MED: f32 = 16.0;
const R_SMALL: f32 = 9.5;
const R_UFO_LARGE: f32 = 17.5;
const R_UFO_SMALL: f32 = 10.5;
const R_BOLT: f32 = 2.5;
const SAFE_SPAWN_R: f32 = 96.0;

const SCORE_LARGE: u32 = 20;
const SCORE_MED: u32 = 50;
const SCORE_SMALL: u32 = 100;
const SCORE_UFO_LARGE: u32 = 200;
const SCORE_UFO_SMALL: u32 = 1000;
const EXTRA_LIFE_STEP: u32 = 10_000;

const TIER_NONE: u32 = 0;
const TIER_LARGE: u32 = 1;
const TIER_MED: u32 = 2;
const TIER_SMALL: u32 = 3;

const AST_VERTS: usize = 11;
const MAX_ASTEROIDS: usize = 64;
const MAX_PLAYER_SHOTS: usize = 4;
const MAX_UFO_SHOTS: usize = 2;

const START_LIVES: u32 = 3;
const RESPAWN_DELAY_MS: i32 = 850;
const INVULN_DURATION_MS: i32 = 1800;
const HYPER_VANISH_MS: i32 = 420;
const HYPER_COOLDOWN_MS: i32 = 1000;
const FIRE_HOLD_CD_MS: i32 = 210;
const WAVE_CLEAR_DELAY_MS: i32 = 900;

const HUD_RIGHT: f32 = 490.0;
const HUD_BTN_Y: f32 = 20.0;

// Deep-space arcade CRT vector palette anchored to `flash/decoded/asteroids/meta.json`
const C_BG_TOP: u32 = hex(0x03060f);
const C_BG_MID: u32 = hex(0x081124);
const C_BG_BOT: u32 = hex(0x040712);
const C_NEBULA_A: u32 = hex(0x13244a);
const C_NEBULA_B: u32 = hex(0x23143d);
const C_GRID: u32 = hex(0x10203d);
const C_BORDER: u32 = hex(0x2e558f);

const C_STAR_WHITE: u32 = hex(0xffffff);
const C_STAR_CYAN: u32 = hex(0x9be6ff);
const C_STAR_GOLD: u32 = hex(0xffe082);

const C_SHIP_FILL: u32 = hex(0x132846);
const C_SHIP_CANOPY: u32 = hex(0x66e6ff);
const C_SHIP_EDGE: u32 = hex(0xf4fbff);
const C_SHIP_GLOW: u32 = hex(0x38bdf8);
const C_SHIELD: u32 = hex(0x52f2ff);
const C_FLAME_OUTER: u32 = hex(0xff7b00);
const C_FLAME_INNER: u32 = hex(0xffe94d);
const C_TRAIL: u32 = hex(0x38bdf8);

const C_ROCK_L_FILL: u32 = hex(0x141e32);
const C_ROCK_L_SHADE: u32 = hex(0x243454);
const C_ROCK_L_EDGE: u32 = hex(0xe8f4ff);
const C_ROCK_L_GLOW: u32 = hex(0x64b5f6);

const C_ROCK_M_FILL: u32 = hex(0x162235);
const C_ROCK_M_SHADE: u32 = hex(0x283c59);
const C_ROCK_M_EDGE: u32 = hex(0xd2f5ff);
const C_ROCK_M_GLOW: u32 = hex(0x4dd0e1);

const C_ROCK_S_FILL: u32 = hex(0x202438);
const C_ROCK_S_SHADE: u32 = hex(0x373c5c);
const C_ROCK_S_EDGE: u32 = hex(0xfff0d4);
const C_ROCK_S_GLOW: u32 = hex(0xffb74d);

const C_UFO_BIG_DOME: u32 = hex(0x7ef2c8);
const C_UFO_BIG_HULL: u32 = hex(0x361848);
const C_UFO_BIG_SHADE: u32 = hex(0x602880);
const C_UFO_BIG_EDGE: u32 = hex(0xf472b6);
const C_UFO_BIG_BEACON: u32 = hex(0xffb4e1);

const C_UFO_SM_DOME: u32 = hex(0xffe066);
const C_UFO_SM_HULL: u32 = hex(0x481322);
const C_UFO_SM_SHADE: u32 = hex(0x7c1f37);
const C_UFO_SM_EDGE: u32 = hex(0xff5252);
const C_UFO_SM_BEACON: u32 = hex(0xffca3a);

const C_BOLT_CORE: u32 = hex(0xffffff);
const C_BOLT_GLOW: u32 = hex(0x38e8ff);
const C_UFO_BOLT_CORE: u32 = hex(0xfff3a1);
const C_UFO_BOLT_GLOW: u32 = hex(0xff4d6d);

const C_HUD_BG: u32 = hex(0x060b16);
const C_HUD_LINE: u32 = hex(0x2c4b7a);
const C_GOLD: u32 = hex(0xffd166);
const C_CYAN: u32 = hex(0x5eead4);
const C_HYPER: u32 = hex(0xc084fc);
const C_ORANGE: u32 = hex(0xff9838);
const C_WHITE: u32 = hex(0xffffff);

const SHIP_POLY: [(f32, f32); 5] = [(0.0, -12.5), (9.0, 9.5), (3.6, 6.2), (-3.6, 6.2), (-9.0, 9.5)];

const SHIP_CANOPY: [(f32, f32); 4] = [(0.0, -7.2), (2.6, -1.0), (0.0, 1.8), (-2.6, -1.0)];

const SHIP_HIT_SAMPLES: [(f32, f32); 6] =
    [(0.0, -11.5), (8.0, 8.5), (-8.0, 8.5), (4.5, -1.0), (-4.5, -1.0), (0.0, 1.5)];

const SHIP_TRI: [(f32, f32); 3] = [(0.0, -12.0), (8.5, 9.0), (-8.5, 9.0)];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Asteroid {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub rot: f32,
    pub rot_vel: f32,
    pub tier: u32,
    pub shape_seed: u32,
}
unsafe impl Plain for Asteroid {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life_frames: f32,
    pub active: u32,
    pub from_ufo: u32,
    pub pad: u32,
}
unsafe impl Plain for Shot {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Saucer {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub active: u32,
    pub small: u32,
    pub fire_cd_ms: i32,
    pub dir_cd_ms: i32,
}
unsafe impl Plain for Saucer {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub extra_life_tier: u32,
    pub wave: u32,
    pub rocks_destroyed: u32,
    pub lives: u32,
    pub elapsed_ms: i32,
    pub over: u32,
    pub gameover_emitted: u32,
    pub wave_clear_ms: i32,
    pub respawn_ms: i32,
    pub invuln_ms: i32,
    pub hyper_ms: i32,
    pub hyper_cd_ms: i32,
    pub fire_cd_ms: i32,
    pub saucer_spawn_ms: i32,
    pub beat_ms: i32,
    pub beat_timer_ms: i32,
    pub ship_x: f32,
    pub ship_y: f32,
    pub ship_vx: f32,
    pub ship_vy: f32,
    pub ship_rot: f32,
    pub thrusting: u32,
    pub pointer_down: u32,
    pub pointer_pulse: u32,
    pub pointer_hyper: u32,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub saucer: Saucer,
    pub asteroids: [Asteroid; MAX_ASTEROIDS],
    pub player_shots: [Shot; MAX_PLAYER_SHOTS],
    pub ufo_shots: [Shot; MAX_UFO_SHOTS],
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
            extra_life_tier: 0,
            wave: 1,
            rocks_destroyed: 0,
            lives: START_LIVES,
            elapsed_ms: 0,
            over: 0,
            gameover_emitted: 0,
            wave_clear_ms: 0,
            respawn_ms: 0,
            invuln_ms: INVULN_DURATION_MS,
            hyper_ms: 0,
            hyper_cd_ms: 0,
            fire_cd_ms: 0,
            saucer_spawn_ms: 8500,
            beat_ms: 1000,
            beat_timer_ms: 1000,
            ship_x: SHIP_SPAWN_X,
            ship_y: SHIP_SPAWN_Y,
            ship_vx: 0.0,
            ship_vy: 0.0,
            ship_rot: 0.0,
            thrusting: 0,
            pointer_down: 0,
            pointer_pulse: 0,
            pointer_hyper: 0,
            pointer_x: SHIP_SPAWN_X,
            pointer_y: SHIP_SPAWN_Y,
            saucer: Saucer::default(),
            asteroids: [Asteroid::default(); MAX_ASTEROIDS],
            player_shots: [Shot::default(); MAX_PLAYER_SHOTS],
            ufo_shots: [Shot::default(); MAX_UFO_SHOTS],
        }
    }
}

pub struct Asteroids {
    s: Save,
    fx: Particles<160>,
    popups: Popups<8>,
    shake: Shake,
    trail: Trail<28>,
    anim_phase: f32,
    hover_icon: Option<Icon>,
    hover_hyper: bool,
    portrait: bool,
}

impl Default for Asteroids {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn wrap_coord(v: f32, max: f32) -> f32 {
    v.rem_euclid(max)
}

#[inline]
fn wrap_delta(d: f32, span: f32) -> f32 {
    (d + span * 0.5).rem_euclid(span) - span * 0.5
}

#[inline]
fn normalize_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[inline]
fn tier_radius(tier: u32) -> f32 {
    match tier {
        TIER_LARGE => R_LARGE,
        TIER_MED => R_MED,
        TIER_SMALL => R_SMALL,
        _ => 0.0,
    }
}

#[inline]
fn tier_score(tier: u32) -> u32 {
    match tier {
        TIER_LARGE => SCORE_LARGE,
        TIER_MED => SCORE_MED,
        TIER_SMALL => SCORE_SMALL,
        _ => 0,
    }
}

fn wrap_positions(x: f32, y: f32, margin: f32) -> ([(f32, f32); 4], usize) {
    let mut xs = [x, 0.0];
    let mut nx = 1;
    if x < margin {
        xs[nx] = x + STAGE_W;
        nx += 1;
    } else if x > STAGE_W - margin {
        xs[nx] = x - STAGE_W;
        nx += 1;
    }

    let mut ys = [y, 0.0];
    let mut ny = 1;
    if y < margin {
        ys[ny] = y + STAGE_H;
        ny += 1;
    } else if y > STAGE_H - margin {
        ys[ny] = y - STAGE_H;
        ny += 1;
    }

    let mut out = [(0.0, 0.0); 4];
    let mut count = 0;
    for &px in &xs[..nx] {
        for &py in &ys[..ny] {
            out[count] = (px, py);
            count += 1;
        }
    }
    (out, count)
}

fn asteroid_local_poly(seed: u32) -> [(f32, f32); AST_VERTS] {
    let mut pts = [(0.0, 0.0); AST_VERTS];
    for (i, pt) in pts.iter_mut().enumerate() {
        let h1 = hash(seed ^ 0xA51E_0001, &[i as u8]);
        let h2 = hash(seed ^ 0x5EED_0002, &[i as u8, (i.wrapping_mul(7)) as u8]);
        let u1 = (h1 & 0xffff) as f32 / 65535.0;
        let u2 = (h2 & 0xffff) as f32 / 65535.0;
        let ang = (i as f32 + (u1 - 0.5) * 0.34) * (TAU / AST_VERTS as f32);
        let rad = 0.72 + u2 * 0.42;
        *pt = (ang.cos() * rad, ang.sin() * rad);
    }
    pts
}

fn asteroid_facet_poly(local: &[(f32, f32); AST_VERTS]) -> [(f32, f32); 5] {
    let s = 0.66;
    [
        (local[0].0 * s, local[0].1 * s),
        (local[2].0 * s, local[2].1 * s),
        (local[4].0 * s, local[4].1 * s),
        (local[6].0 * s, local[6].1 * s),
        (0.06, 0.08),
    ]
}

fn asteroid_world_poly(a: &Asteroid, rel_x: f32, rel_y: f32) -> [(f32, f32); AST_VERTS] {
    let r = tier_radius(a.tier);
    let local = asteroid_local_poly(a.shape_seed);
    let xf = Transform::trs(rel_x, rel_y, a.rot, r, r);
    let mut out = [(0.0, 0.0); AST_VERTS];
    for i in 0..AST_VERTS {
        out[i] = xf.apply(local[i].0, local[i].1);
    }
    out
}

fn circle_hits_asteroid(cx: f32, cy: f32, cr: f32, a: &Asteroid) -> bool {
    if a.tier == TIER_NONE {
        return false;
    }
    let dx = wrap_delta(cx - a.x, STAGE_W);
    let dy = wrap_delta(cy - a.y, STAGE_H);
    let r = tier_radius(a.tier);
    if circle_vs_circle(Vec2::new(dx, dy), cr, Vec2::ZERO, r * 1.18).is_none() {
        return false;
    }
    let poly = asteroid_world_poly(a, 0.0, 0.0);
    if point_in_poly(Vec2::new(dx, dy), &poly) {
        return true;
    }
    if cr > 0.5 {
        let probes = [Vec2::new(dx + cr, dy), Vec2::new(dx - cr, dy), Vec2::new(dx, dy + cr), Vec2::new(dx, dy - cr)];
        for p in probes {
            if point_in_poly(p, &poly) {
                return true;
            }
        }
    }
    false
}

fn ship_hits_asteroid(sx: f32, sy: f32, srot: f32, a: &Asteroid) -> bool {
    if a.tier == TIER_NONE {
        return false;
    }
    let dx = wrap_delta(sx - a.x, STAGE_W);
    let dy = wrap_delta(sy - a.y, STAGE_H);
    let r = tier_radius(a.tier);
    if circle_vs_circle(Vec2::new(dx, dy), R_SHIP, Vec2::ZERO, r * 1.18).is_none() {
        return false;
    }
    let ast_poly = asteroid_world_poly(a, 0.0, 0.0);
    let ship_xf = Transform::trs(dx, dy, srot, 1.0, 1.0);
    for &(lx, ly) in &SHIP_HIT_SAMPLES {
        let p = ship_xf.apply_vec(Vec2::new(lx, ly));
        if point_in_poly(p, &ast_poly) {
            return true;
        }
    }
    let ship_tri_world = [
        ship_xf.apply(SHIP_TRI[0].0, SHIP_TRI[0].1),
        ship_xf.apply(SHIP_TRI[1].0, SHIP_TRI[1].1),
        ship_xf.apply(SHIP_TRI[2].0, SHIP_TRI[2].1),
    ];
    for &(ax, ay) in &ast_poly {
        if point_in_poly(Vec2::new(ax, ay), &ship_tri_world) {
            return true;
        }
    }
    false
}

impl Asteroids {
    fn is_hyper(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn thrust_power(&self) -> f32 {
        if self.is_hyper() {
            THRUST_HYPER
        } else {
            THRUST_CLASSIC
        }
    }

    fn rot_rate(&self) -> f32 {
        if self.is_hyper() {
            ROT_STEP_RAD * 1.12
        } else {
            ROT_STEP_RAD
        }
    }

    fn speed_mult(&self) -> f32 {
        let mode = if self.is_hyper() { 1.28 } else { 1.0 };
        let wave_scale = 1.0 + (self.s.wave.saturating_sub(1).min(8) as f32) * 0.035;
        mode * wave_scale
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn hyper_btn_rect() -> Rect {
        Rect::new(STAGE_W - 144.0, STAGE_H + 22.0, 126.0, 44.0)
    }

    fn ship_alive(&self) -> bool {
        self.s.over == 0 && self.s.respawn_ms == 0 && self.s.hyper_ms == 0
    }

    fn active_asteroid_count(&self) -> usize {
        self.s.asteroids.iter().filter(|a| a.tier != TIER_NONE).count()
    }

    fn spawn_wave(&mut self, wave: u32) {
        for a in &mut self.s.asteroids {
            *a = Asteroid::default();
        }
        self.s.saucer = Saucer::default();
        for sh in &mut self.s.ufo_shots {
            *sh = Shot::default();
        }

        let base_count = if wave >= 7 { 10 } else { (wave + 3) as usize };
        let count = base_count.min(MAX_ASTEROIDS / 4);
        let mult = self.speed_mult();

        for i in 0..count {
            let mut ax = self.s.rng.float() * STAGE_W;
            let mut ay = self.s.rng.float() * STAGE_H;
            for _ in 0..24 {
                let dx = wrap_delta(ax - self.s.ship_x, STAGE_W);
                let dy = wrap_delta(ay - self.s.ship_y, STAGE_H);
                if dx * dx + dy * dy >= SAFE_SPAWN_R * SAFE_SPAWN_R {
                    break;
                }
                ax = self.s.rng.float() * STAGE_W;
                ay = self.s.rng.float() * STAGE_H;
            }
            let ang = self.s.rng.float() * TAU;
            let spd = AST_BASE_SPEED * mult * (0.85 + 0.35 * self.s.rng.float());
            let rot_vel = (self.s.rng.float() - 0.5) * 0.065;
            let seed = self.s.rng.next() ^ ((i as u32).wrapping_mul(0x9E37_79B9));
            self.s.asteroids[i] = Asteroid {
                x: wrap_coord(ax, STAGE_W),
                y: wrap_coord(ay, STAGE_H),
                vx: ang.sin() * spd,
                vy: ang.cos() * spd,
                rot: self.s.rng.float() * TAU,
                rot_vel,
                tier: TIER_LARGE,
                shape_seed: seed | 1,
            };
        }

        let w = wave as i32;
        self.s.beat_ms = if w >= 7 { 400 } else { (1100 - w * 100).max(400) };
        self.s.beat_timer_ms = self.s.beat_ms;
        self.s.saucer_spawn_ms = if self.is_hyper() {
            (4200 - (w - 1).min(5) * 300).max(2400)
        } else {
            (8500 - (w - 1).min(6) * 550).max(4200)
        };
    }

    fn add_score(&mut self, pts: u32, px: f32, py: f32, color: u32) -> u32 {
        let mut ev = 0u32;
        self.s.score = self.s.score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);
        self.popups.push(&format!("+{}", pts), px, py - 8.0, 11.0, color, 680);

        let new_tier = self.s.score / EXTRA_LIFE_STEP;
        if new_tier > self.s.extra_life_tier {
            let gained = new_tier - self.s.extra_life_tier;
            self.s.extra_life_tier = new_tier;
            self.s.lives = self.s.lives.saturating_add(gained);
            self.popups.push("1UP!", self.s.ship_x, (self.s.ship_y - 22.0).max(32.0), 13.0, C_GOLD, 1100);
            self.fx.burst(&mut self.s.rng, self.s.ship_x, self.s.ship_y, 16, 130.0, 3.6, 520, C_GOLD, 0.0);
            self.fx.emit(self.s.ship_x, self.s.ship_y, 0.0, 0.0, 0.0, 0.0, 5.0, 32.0, C_GOLD, 0.9, 420, true);
            ev |= wg::EV_LEVEL;
        }
        ev
    }

    fn split_asteroid(&mut self, idx: usize, by_player_shot: bool) -> u32 {
        let a = self.s.asteroids[idx];
        if a.tier == TIER_NONE {
            return 0;
        }

        let mut ev = 0u32;
        let pts = tier_score(a.tier);
        if by_player_shot {
            self.s.rocks_destroyed = self.s.rocks_destroyed.saturating_add(1);
            let pcol = match a.tier {
                TIER_LARGE => C_ROCK_L_EDGE,
                TIER_MED => C_CYAN,
                _ => C_GOLD,
            };
            ev |= self.add_score(pts, a.x, a.y, pcol);
        }

        let (burst_col, burst_n, shake_amp, ring_r) = match a.tier {
            TIER_LARGE => (C_ROCK_L_GLOW, 16, 4.2, 34.0),
            TIER_MED => (C_ROCK_M_GLOW, 12, 2.8, 22.0),
            _ => (C_ROCK_S_GLOW, 10, 1.8, 15.0),
        };
        self.fx.burst(&mut self.s.rng, a.x, a.y, burst_n, 115.0, 3.4, 440, burst_col, 0.0);
        self.fx.burst(&mut self.s.rng, a.x, a.y, 6, 80.0, 2.2, 320, C_WHITE, 0.0);
        self.fx.emit(a.x, a.y, 0.0, 0.0, 0.0, 0.0, 3.0, ring_r, burst_col, 0.85, 280, true);
        self.shake.trigger(shake_amp, 210);

        let next_tier = match a.tier {
            TIER_LARGE => TIER_MED,
            TIER_MED => TIER_SMALL,
            _ => TIER_NONE,
        };

        if next_tier == TIER_NONE {
            self.s.asteroids[idx] = Asteroid::default();
        } else {
            let kick_ang = self.s.rng.float() * TAU;
            let kick_spd = (0.75 + 0.55 * self.s.rng.float()) * self.speed_mult();
            let offset_ang = kick_ang + PI * 0.5;
            let sep = 4.5;

            self.s.asteroids[idx] = Asteroid {
                x: wrap_coord(a.x + offset_ang.cos() * sep, STAGE_W),
                y: wrap_coord(a.y + offset_ang.sin() * sep, STAGE_H),
                vx: (a.vx + kick_ang.sin() * kick_spd).clamp(-6.0, 6.0),
                vy: (a.vy + kick_ang.cos() * kick_spd).clamp(-6.0, 6.0),
                rot: self.s.rng.float() * TAU,
                rot_vel: (self.s.rng.float() - 0.5) * 0.11,
                tier: next_tier,
                shape_seed: (self.s.rng.next() ^ 0x4C11_AA33) | 1,
            };

            if let Some(slot) = self.s.asteroids.iter().position(|o| o.tier == TIER_NONE) {
                let opp_ang = kick_ang + PI + (self.s.rng.float() - 0.5) * 0.65;
                let opp_spd = (0.85 + 0.55 * self.s.rng.float()) * self.speed_mult();
                self.s.asteroids[slot] = Asteroid {
                    x: wrap_coord(a.x - offset_ang.cos() * sep, STAGE_W),
                    y: wrap_coord(a.y - offset_ang.sin() * sep, STAGE_H),
                    vx: (a.vx + opp_ang.sin() * opp_spd).clamp(-6.0, 6.0),
                    vy: (a.vy + opp_ang.cos() * opp_spd).clamp(-6.0, 6.0),
                    rot: self.s.rng.float() * TAU,
                    rot_vel: (self.s.rng.float() - 0.5) * 0.12,
                    tier: next_tier,
                    shape_seed: (self.s.rng.next() ^ 0x91D3_5709) | 1,
                };
            }
        }
        ev | wg::EV_HIT
    }

    fn destroy_saucer(&mut self, by_player: bool) -> u32 {
        if self.s.saucer.active == 0 {
            return 0;
        }
        let u = self.s.saucer;
        self.s.saucer.active = 0;

        let mut ev = wg::EV_HIT;
        let (col, ring_r, pts) =
            if u.small != 0 { (C_UFO_SM_EDGE, 30.0, SCORE_UFO_SMALL) } else { (C_UFO_BIG_EDGE, 38.0, SCORE_UFO_LARGE) };
        self.fx.burst(&mut self.s.rng, u.x, u.y, 20, 155.0, 4.2, 520, col, 0.0);
        self.fx.burst(&mut self.s.rng, u.x, u.y, 12, 110.0, 2.8, 400, C_GOLD, 0.0);
        self.fx.emit(u.x, u.y, 0.0, 0.0, 0.0, 0.0, 4.0, ring_r, col, 0.9, 340, true);
        self.shake.trigger(5.5, 300);

        if by_player {
            ev |= self.add_score(pts, u.x, u.y, C_GOLD);
        }
        self.reset_saucer_timer();
        ev
    }

    fn reset_saucer_timer(&mut self) {
        let base = if self.is_hyper() { 4400 } else { 7600 };
        let jitter = self.s.rng.range(0, 3200);
        self.s.saucer_spawn_ms = (base + jitter - (self.s.wave as i32 - 1).min(5) * 450).max(2600);
    }

    fn spawn_saucer(&mut self) {
        if self.s.saucer.active != 0 || self.s.wave_clear_ms > 0 {
            return;
        }
        let small = if self.is_hyper() {
            let p = if self.s.wave >= 2 { 0.65 } else { 0.45 };
            u32::from(self.s.rng.float() < p)
        } else {
            let allow = self.s.wave >= 3 || self.s.score >= 4000 || self.s.beat_ms <= 520;
            u32::from(allow && self.s.rng.float() < 0.45)
        };

        let from_right = self.s.rng.float() < 0.5;
        let speed = if small != 0 { 2.5 } else { 2.0 } * if self.is_hyper() { 1.18 } else { 1.0 };
        let (x, vx) = if from_right { (STAGE_W + 20.0, -speed) } else { (-20.0, speed) };
        let y = 40.0 + self.s.rng.float() * (STAGE_H - 80.0);
        self.s.saucer = Saucer {
            x,
            y,
            vx,
            vy: 0.0,
            active: 1,
            small,
            fire_cd_ms: if self.is_hyper() { 550 } else { 780 },
            dir_cd_ms: 850,
        };
    }

    fn kill_ship(&mut self) -> u32 {
        if !self.ship_alive() || self.s.invuln_ms > 0 {
            return 0;
        }
        let (sx, sy) = (self.s.ship_x, self.s.ship_y);
        self.s.thrusting = 0;
        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.trail.reset();

        self.fx.burst(&mut self.s.rng, sx, sy, 26, 175.0, 4.5, 620, C_ORANGE, 0.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 18, 130.0, 3.2, 480, C_SHIP_GLOW, 0.0);
        self.fx.burst(&mut self.s.rng, sx, sy, 12, 95.0, 2.5, 540, C_WHITE, 0.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 4.0, 42.0, C_ORANGE, 0.95, 380, true);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 2.0, 26.0, C_WHITE, 0.9, 260, true);
        self.shake.trigger(8.0, 440);

        if self.s.lives > 1 {
            self.s.lives -= 1;
            self.s.respawn_ms = RESPAWN_DELAY_MS;
            self.popups.push("SHIP LOST!", sx, (sy - 16.0).max(36.0), 12.0, C_ORANGE, 900);
            wg::EV_HIT | wg::EV_LOSE
        } else {
            self.s.lives = 0;
            self.s.over = 1;
            self.s.best = self.s.best.max(self.s.score);
            self.popups.push("GAME OVER", sx, (sy - 18.0).max(36.0), 14.0, C_ORANGE, 1100);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                wg::EV_GAMEOVER | wg::EV_LOSE
            } else {
                0
            }
        }
    }

    fn fire_player_shot(&mut self) -> bool {
        if !self.ship_alive() {
            return false;
        }
        let Some(slot) = self.s.player_shots.iter().position(|sh| sh.active == 0) else {
            return false;
        };
        let fx = self.s.ship_rot.sin();
        let fy = -self.s.ship_rot.cos();
        self.s.player_shots[slot] = Shot {
            x: wrap_coord(self.s.ship_x + fx * 11.5, STAGE_W),
            y: wrap_coord(self.s.ship_y + fy * 11.5, STAGE_H),
            vx: fx * PLAYER_SHOT_SPEED + self.s.ship_vx,
            vy: fy * PLAYER_SHOT_SPEED + self.s.ship_vy,
            life_frames: PLAYER_SHOT_FUSE,
            active: 1,
            from_ufo: 0,
            pad: 0,
        };
        self.s.fire_cd_ms = FIRE_HOLD_CD_MS;
        let muzzle_x = wrap_coord(self.s.ship_x + fx * 12.5, STAGE_W);
        let muzzle_y = wrap_coord(self.s.ship_y + fy * 12.5, STAGE_H);
        self.fx.emit(muzzle_x, muzzle_y, fx * 40.0, fy * 40.0, 0.0, 4.0, 3.0, 0.4, C_BOLT_GLOW, 0.85, 130, false);
        true
    }

    fn trigger_hyperspace(&mut self) -> bool {
        if !self.ship_alive() || self.s.hyper_cd_ms > 0 {
            return false;
        }
        let (sx, sy) = (self.s.ship_x, self.s.ship_y);
        self.fx.burst(&mut self.s.rng, sx, sy, 14, 120.0, 3.0, 340, C_HYPER, 0.0);
        self.fx.emit(sx, sy, 0.0, 0.0, 0.0, 0.0, 3.0, 28.0, C_HYPER, 0.9, 280, true);
        self.popups.push("HYPER!", sx, (sy - 14.0).max(36.0), 11.0, C_HYPER, 520);
        self.s.ship_vx = 0.0;
        self.s.ship_vy = 0.0;
        self.s.thrusting = 0;
        self.s.hyper_ms = HYPER_VANISH_MS;
        self.s.hyper_cd_ms = HYPER_COOLDOWN_MS;
        self.trail.reset();
        true
    }

    fn step_substep(&mut self, sub_f: f32, sub_ms: i32, input: &Input, steer_only: bool) -> u32 {
        let mut ev = 0u32;

        // Timers
        if self.s.invuln_ms > 0 {
            self.s.invuln_ms = (self.s.invuln_ms - sub_ms).max(0);
        }
        if self.s.hyper_cd_ms > 0 {
            self.s.hyper_cd_ms = (self.s.hyper_cd_ms - sub_ms).max(0);
        }
        if self.s.fire_cd_ms > 0 {
            self.s.fire_cd_ms = (self.s.fire_cd_ms - sub_ms).max(0);
        }

        if self.s.hyper_ms > 0 {
            self.s.hyper_ms = (self.s.hyper_ms - sub_ms).max(0);
            if self.s.hyper_ms == 0 {
                let nx = 38.0 + self.s.rng.float() * (STAGE_W - 76.0);
                let ny = 48.0 + self.s.rng.float() * (STAGE_H - 86.0);
                self.s.ship_x = nx;
                self.s.ship_y = ny;
                self.s.ship_vx = 0.0;
                self.s.ship_vy = 0.0;
                self.s.invuln_ms = self.s.invuln_ms.max(320);
                self.trail.reset();
                self.trail.push(nx, ny, 1.0);
                self.fx.burst(&mut self.s.rng, nx, ny, 14, 110.0, 2.8, 320, C_SHIP_GLOW, 0.0);
                self.fx.emit(nx, ny, 0.0, 0.0, 0.0, 0.0, 26.0, 4.0, C_HYPER, 0.9, 260, true);
                ev |= wg::EV_BLIP;
            }
        } else if self.s.respawn_ms > 0 {
            self.s.respawn_ms = (self.s.respawn_ms - sub_ms).max(0);
            if self.s.respawn_ms == 0 && self.s.over == 0 {
                self.s.ship_x = SHIP_SPAWN_X;
                self.s.ship_y = SHIP_SPAWN_Y;
                self.s.ship_vx = 0.0;
                self.s.ship_vy = 0.0;
                self.s.ship_rot = 0.0;
                self.s.invuln_ms = INVULN_DURATION_MS;
                self.trail.reset();
                self.trail.push(SHIP_SPAWN_X, SHIP_SPAWN_Y, 1.0);
                self.fx.emit(SHIP_SPAWN_X, SHIP_SPAWN_Y, 0.0, 0.0, 0.0, 0.0, 6.0, 28.0, C_SHIELD, 0.85, 340, true);
            }
        }

        // Ship control & Newtonian physics
        if self.ship_alive() {
            let key_left = (input.held & wg::LEFT) != 0;
            let key_right = (input.held & wg::RIGHT) != 0;
            let key_thrust = (input.held & wg::UP) != 0;
            let ptr_active = self.s.pointer_down != 0;

            let rot_rate = self.rot_rate();
            if key_left {
                self.s.ship_rot -= rot_rate * sub_f;
            }
            if key_right {
                self.s.ship_rot += rot_rate * sub_f;
            }

            let mut ptr_thrust = false;
            if ptr_active && !key_left && !key_right {
                let dx = self.s.pointer_x - self.s.ship_x;
                let dy = self.s.pointer_y - self.s.ship_y;
                let dist = dx.hypot(dy);
                if dist > 6.0 {
                    let target_rot = dx.atan2(-dy);
                    self.s.ship_rot = tween::angle_approach(self.s.ship_rot, target_rot, rot_rate * 1.28 * sub_f);
                }
                if dist > 18.0 {
                    ptr_thrust = true;
                }
            }
            self.s.ship_rot = normalize_angle(self.s.ship_rot);

            let thrust = key_thrust || ptr_thrust;
            self.s.thrusting = u32::from(thrust);

            let fx = self.s.ship_rot.sin();
            let fy = -self.s.ship_rot.cos();
            let accel = if thrust { self.thrust_power() } else { 0.0 };
            let v_eq_x = fx * accel * FRICTION / (1.0 - FRICTION);
            let v_eq_y = fy * accel * FRICTION / (1.0 - FRICTION);
            let damp = FRICTION.powf(sub_f);
            self.s.ship_vx = v_eq_x + (self.s.ship_vx - v_eq_x) * damp;
            self.s.ship_vy = v_eq_y + (self.s.ship_vy - v_eq_y) * damp;

            let raw_x = self.s.ship_x + self.s.ship_vx * sub_f;
            let raw_y = self.s.ship_y + self.s.ship_vy * sub_f;
            let wrapped_x = wrap_coord(raw_x, STAGE_W);
            let wrapped_y = wrap_coord(raw_y, STAGE_H);
            let wrapped = (raw_x - wrapped_x).abs() > 1.0 || (raw_y - wrapped_y).abs() > 1.0;
            self.s.ship_x = wrapped_x;
            self.s.ship_y = wrapped_y;

            let tail_x = wrap_coord(self.s.ship_x - fx * 9.5, STAGE_W);
            let tail_y = wrap_coord(self.s.ship_y - fy * 9.5, STAGE_H);
            if wrapped {
                self.trail.reset();
            }
            if thrust || (self.s.ship_vx * self.s.ship_vx + self.s.ship_vy * self.s.ship_vy) > 0.35 {
                self.trail.push(tail_x, tail_y, 2.5);
            }
            if thrust && !steer_only && self.s.rng.float() < 0.55 {
                let jitter = (self.s.rng.float() - 0.5) * 0.55;
                let ang = self.s.ship_rot + PI + jitter;
                let spd = 65.0 + self.s.rng.float() * 55.0;
                let col = if self.s.rng.float() < 0.55 { C_FLAME_OUTER } else { C_FLAME_INNER };
                self.fx.emit(
                    tail_x,
                    tail_y,
                    ang.sin() * spd,
                    -ang.cos() * spd,
                    0.0,
                    2.4,
                    2.3,
                    0.3,
                    col,
                    0.9,
                    170,
                    false,
                );
            }

            // Hold-to-fire auto repeat when A or pointer is held
            if ((input.held & wg::A) != 0 || ptr_active) && self.s.fire_cd_ms == 0 && self.fire_player_shot() {
                ev |= wg::EV_BLIP;
            }
        } else {
            self.s.thrusting = 0;
        }

        // Update player bolts
        for sh in &mut self.s.player_shots {
            if sh.active == 0 {
                continue;
            }
            sh.x = wrap_coord(sh.x + sh.vx * sub_f, STAGE_W);
            sh.y = wrap_coord(sh.y + sh.vy * sub_f, STAGE_H);
            sh.life_frames -= sub_f;
            if sh.life_frames <= 0.0 {
                sh.active = 0;
            }
        }

        // Update UFO bolts
        for sh in &mut self.s.ufo_shots {
            if sh.active == 0 {
                continue;
            }
            sh.x = wrap_coord(sh.x + sh.vx * sub_f, STAGE_W);
            sh.y = wrap_coord(sh.y + sh.vy * sub_f, STAGE_H);
            sh.life_frames -= sub_f;
            if sh.life_frames <= 0.0 {
                sh.active = 0;
            }
        }

        // Update asteroids
        for a in &mut self.s.asteroids {
            if a.tier == TIER_NONE {
                continue;
            }
            a.x = wrap_coord(a.x + a.vx * sub_f, STAGE_W);
            a.y = wrap_coord(a.y + a.vy * sub_f, STAGE_H);
            a.rot = normalize_angle(a.rot + a.rot_vel * sub_f);
        }

        // Heartbeat & UFO saucer spawn
        self.s.beat_timer_ms -= sub_ms;
        if self.s.beat_timer_ms <= 0 {
            self.s.beat_ms = (self.s.beat_ms - 10).max(300);
            self.s.beat_timer_ms = self.s.beat_ms;
        }

        if self.s.saucer.active == 0 && self.s.wave_clear_ms == 0 && self.active_asteroid_count() > 0 {
            self.s.saucer_spawn_ms = (self.s.saucer_spawn_ms - sub_ms).max(0);
            if self.s.saucer_spawn_ms == 0 {
                self.spawn_saucer();
            }
        }

        // Update UFO saucer
        if self.s.saucer.active != 0 {
            self.s.saucer.x += self.s.saucer.vx * sub_f;
            self.s.saucer.y = wrap_coord(self.s.saucer.y + self.s.saucer.vy * sub_f, STAGE_H);
            self.s.saucer.dir_cd_ms -= sub_ms;
            if self.s.saucer.dir_cd_ms <= 0 {
                self.s.saucer.dir_cd_ms = self.s.rng.range(700, 1450);
                let dir = self.s.rng.range(-1, 1) as f32;
                self.s.saucer.vy = dir * 1.8;
            }
            self.s.saucer.fire_cd_ms -= sub_ms;
            if self.s.saucer.fire_cd_ms <= 0 && self.ship_alive() {
                if let Some(slot) = self.s.ufo_shots.iter().position(|sh| sh.active == 0) {
                    let ang = if self.s.saucer.small != 0 {
                        let dx = wrap_delta(self.s.ship_x - self.s.saucer.x, STAGE_W);
                        let dy = wrap_delta(self.s.ship_y - self.s.saucer.y, STAGE_H);
                        let jitter_amp = if self.is_hyper() || self.s.wave >= 4 { 0.11 } else { 0.19 };
                        let jitter = (self.s.rng.float() - 0.5) * 2.0 * jitter_amp;
                        dx.atan2(-dy) + jitter
                    } else {
                        self.s.rng.float() * TAU
                    };
                    let vx = ang.sin() * UFO_SHOT_SPEED;
                    let vy = -ang.cos() * UFO_SHOT_SPEED;
                    self.s.ufo_shots[slot] = Shot {
                        x: wrap_coord(self.s.saucer.x + vx * 1.2, STAGE_W),
                        y: wrap_coord(self.s.saucer.y + vy * 1.2, STAGE_H),
                        vx,
                        vy,
                        life_frames: UFO_SHOT_FUSE,
                        active: 1,
                        from_ufo: 1,
                        pad: 0,
                    };
                    self.s.saucer.fire_cd_ms = if self.is_hyper() {
                        720
                    } else if self.s.saucer.small != 0 {
                        880
                    } else {
                        1150
                    };
                }
            }
            if self.s.saucer.x < -28.0 || self.s.saucer.x > STAGE_W + 28.0 {
                self.s.saucer.active = 0;
                self.reset_saucer_timer();
            }
        }

        // Collisions: Player bolts vs Saucer & Asteroids
        for s_idx in 0..MAX_PLAYER_SHOTS {
            if self.s.player_shots[s_idx].active == 0 {
                continue;
            }
            let (bx, by) = (self.s.player_shots[s_idx].x, self.s.player_shots[s_idx].y);
            if self.s.saucer.active != 0 {
                let u_r = if self.s.saucer.small != 0 { R_UFO_SMALL } else { R_UFO_LARGE };
                let dx = bx - self.s.saucer.x;
                let dy = wrap_delta(by - self.s.saucer.y, STAGE_H);
                if circle_vs_circle(Vec2::new(dx, dy), R_BOLT, Vec2::ZERO, u_r).is_some() {
                    self.s.player_shots[s_idx].active = 0;
                    ev |= self.destroy_saucer(true);
                    continue;
                }
            }
            for a_idx in 0..MAX_ASTEROIDS {
                if self.s.asteroids[a_idx].tier == TIER_NONE {
                    continue;
                }
                if circle_hits_asteroid(bx, by, R_BOLT, &self.s.asteroids[a_idx]) {
                    self.s.player_shots[s_idx].active = 0;
                    ev |= self.split_asteroid(a_idx, true);
                    break;
                }
            }
        }

        // Collisions: UFO bolts vs Asteroids & Ship
        for s_idx in 0..MAX_UFO_SHOTS {
            if self.s.ufo_shots[s_idx].active == 0 {
                continue;
            }
            let (bx, by) = (self.s.ufo_shots[s_idx].x, self.s.ufo_shots[s_idx].y);
            let mut consumed = false;
            for a_idx in 0..MAX_ASTEROIDS {
                if self.s.asteroids[a_idx].tier == TIER_NONE {
                    continue;
                }
                if circle_hits_asteroid(bx, by, R_BOLT, &self.s.asteroids[a_idx]) {
                    self.s.ufo_shots[s_idx].active = 0;
                    ev |= self.split_asteroid(a_idx, false);
                    consumed = true;
                    break;
                }
            }
            if !consumed && self.ship_alive() && self.s.invuln_ms == 0 {
                let dx = wrap_delta(bx - self.s.ship_x, STAGE_W);
                let dy = wrap_delta(by - self.s.ship_y, STAGE_H);
                if circle_vs_circle(Vec2::new(dx, dy), R_BOLT, Vec2::ZERO, R_SHIP * 0.88).is_some() {
                    self.s.ufo_shots[s_idx].active = 0;
                    ev |= self.kill_ship();
                    if self.s.over != 0 {
                        return ev;
                    }
                }
            }
        }

        // Collisions: Saucer vs Asteroids & Ship
        if self.s.saucer.active != 0 {
            let u_r = if self.s.saucer.small != 0 { R_UFO_SMALL } else { R_UFO_LARGE };
            for a_idx in 0..MAX_ASTEROIDS {
                if self.s.asteroids[a_idx].tier == TIER_NONE {
                    continue;
                }
                if circle_hits_asteroid(self.s.saucer.x, self.s.saucer.y, u_r * 0.9, &self.s.asteroids[a_idx]) {
                    ev |= self.split_asteroid(a_idx, false);
                    ev |= self.destroy_saucer(false);
                    break;
                }
            }
            if self.s.saucer.active != 0 && self.ship_alive() && self.s.invuln_ms == 0 {
                let dx = self.s.ship_x - self.s.saucer.x;
                let dy = wrap_delta(self.s.ship_y - self.s.saucer.y, STAGE_H);
                if circle_vs_circle(Vec2::new(dx, dy), R_SHIP * 0.9, Vec2::ZERO, u_r * 0.9).is_some() {
                    ev |= self.destroy_saucer(false);
                    ev |= self.kill_ship();
                    if self.s.over != 0 {
                        return ev;
                    }
                }
            }
        }

        // Collisions: Ship vs Asteroids
        if self.ship_alive() && self.s.invuln_ms == 0 {
            for a_idx in 0..MAX_ASTEROIDS {
                if self.s.asteroids[a_idx].tier == TIER_NONE {
                    continue;
                }
                if ship_hits_asteroid(self.s.ship_x, self.s.ship_y, self.s.ship_rot, &self.s.asteroids[a_idx]) {
                    ev |= self.split_asteroid(a_idx, false);
                    ev |= self.kill_ship();
                    break;
                }
            }
        }

        // Wave progression
        if self.s.over == 0 {
            if self.s.wave_clear_ms > 0 {
                self.s.wave_clear_ms = (self.s.wave_clear_ms - sub_ms).max(0);
                if self.s.wave_clear_ms == 0 {
                    let next_w = self.s.wave;
                    self.spawn_wave(next_w);
                    self.s.invuln_ms = self.s.invuln_ms.max(1200);
                }
            } else if self.active_asteroid_count() == 0 && self.s.saucer.active == 0 {
                self.s.wave = self.s.wave.saturating_add(1);
                self.s.wave_clear_ms = WAVE_CLEAR_DELAY_MS;
                self.popups.push(&format!("WAVE {}", self.s.wave), STAGE_W * 0.5, STAGE_H * 0.42, 16.0, C_CYAN, 950);
                ev |= wg::EV_LEVEL;
            }
        }

        ev
    }

    fn draw_asteroid_at(&self, s: &mut Screen, a: &Asteroid, gx: f32, gy: f32) {
        let r = tier_radius(a.tier);
        let local = asteroid_local_poly(a.shape_seed);
        let facet = asteroid_facet_poly(&local);
        let xf = Transform::trs(gx, gy, a.rot, r, r);

        let (fill, shade, edge, glow) = match a.tier {
            TIER_LARGE => (C_ROCK_L_FILL, C_ROCK_L_SHADE, C_ROCK_L_EDGE, C_ROCK_L_GLOW),
            TIER_MED => (C_ROCK_M_FILL, C_ROCK_M_SHADE, C_ROCK_M_EDGE, C_ROCK_M_GLOW),
            _ => (C_ROCK_S_FILL, C_ROCK_S_SHADE, C_ROCK_S_EDGE, C_ROCK_S_GLOW),
        };

        s.fill_poly_xf(&local, &xf, fill, 0.92);
        s.fill_poly_xf(&facet, &xf, shade, 0.52);
        s.polyline_xf(&local, true, &xf, 1.9, glow, 0.22);
        s.polyline_xf(&local, true, &xf, 0.85, edge, 0.96);
    }

    fn draw_asteroids(&self, s: &mut Screen) {
        for a in &self.s.asteroids {
            if a.tier == TIER_NONE {
                continue;
            }
            let margin = tier_radius(a.tier) * 1.2 + 4.0;
            let (positions, count) = wrap_positions(a.x, a.y, margin);
            for &(gx, gy) in &positions[..count] {
                self.draw_asteroid_at(s, a, gx, gy);
            }
        }
    }

    fn draw_saucer_at(&self, s: &mut Screen, u: &Saucer, gx: f32, gy: f32) {
        let sc = if u.small != 0 { 0.62 } else { 1.0 };
        let tilt = (u.vy * 0.045).clamp(-0.14, 0.14);
        let xf = Transform::trs(gx, gy, tilt, sc, sc);
        let (dome_c, hull_c, shade_c, edge_c, beacon_c) = if u.small != 0 {
            (C_UFO_SM_DOME, C_UFO_SM_HULL, C_UFO_SM_SHADE, C_UFO_SM_EDGE, C_UFO_SM_BEACON)
        } else {
            (C_UFO_BIG_DOME, C_UFO_BIG_HULL, C_UFO_BIG_SHADE, C_UFO_BIG_EDGE, C_UFO_BIG_BEACON)
        };

        let dome = [(-7.5, -3.0), (-5.0, -9.5), (5.0, -9.5), (7.5, -3.0)];
        let hull = [(-17.5, 0.5), (-9.0, -3.5), (9.0, -3.5), (17.5, 0.5), (10.5, 6.2), (-10.5, 6.2)];
        let deck = [(-13.5, 0.5), (13.5, 0.5), (9.5, 4.8), (-9.5, 4.8)];

        s.fill_poly_xf(&dome, &xf, dome_c, 0.85);
        s.polyline_xf(&dome, false, &xf, 0.75, C_WHITE, 0.8);
        s.fill_poly_xf(&hull, &xf, hull_c, 0.96);
        s.fill_poly_xf(&deck, &xf, shade_c, 0.72);
        s.polyline_xf(&hull, true, &xf, 1.8, edge_c, 0.25);
        s.polyline_xf(&hull, true, &xf, 0.85, edge_c, 0.96);

        let mid_l = xf.apply(-16.5, 0.5);
        let mid_r = xf.apply(16.5, 0.5);
        s.line(mid_l.0, mid_l.1, mid_r.0, mid_r.1, 0.65, C_WHITE, 0.7);

        for (i, lx) in [-9.0f32, -3.0, 3.0, 9.0].iter().enumerate() {
            let p = xf.apply(*lx, 2.2);
            let pulse = 0.45 + 0.55 * (self.anim_phase * 2.2 + i as f32 * 1.4).sin().abs();
            s.disc(p.0, p.1, 1.5 * sc, beacon_c, pulse);
        }
    }

    fn draw_saucer(&self, s: &mut Screen) {
        let u = &self.s.saucer;
        if u.active == 0 {
            return;
        }
        let margin = 12.0;
        let mut ys = [u.y, 0.0];
        let mut ny = 1;
        if u.y < margin {
            ys[ny] = u.y + STAGE_H;
            ny += 1;
        } else if u.y > STAGE_H - margin {
            ys[ny] = u.y - STAGE_H;
            ny += 1;
        }
        for &gy in &ys[..ny] {
            self.draw_saucer_at(s, u, u.x, gy);
        }
    }

    fn draw_shots(&self, s: &mut Screen) {
        for sh in &self.s.player_shots {
            if sh.active == 0 {
                continue;
            }
            let (positions, count) = wrap_positions(sh.x, sh.y, 8.0);
            let spd = sh.vx.hypot(sh.vy).max(1.0);
            let tx = -sh.vx / spd * 6.5;
            let ty = -sh.vy / spd * 6.5;
            for &(gx, gy) in &positions[..count] {
                s.line(gx, gy, gx + tx, gy + ty, 1.2, C_BOLT_GLOW, 0.42);
                s.disc_grad(gx, gy, 4.6, C_BOLT_GLOW, C_BOLT_GLOW, 0.55, 0.0);
                s.disc(gx, gy, 2.0, C_BOLT_CORE, 1.0);
            }
        }
        for sh in &self.s.ufo_shots {
            if sh.active == 0 {
                continue;
            }
            let (positions, count) = wrap_positions(sh.x, sh.y, 8.0);
            for &(gx, gy) in &positions[..count] {
                s.disc_grad(gx, gy, 5.4, C_UFO_BOLT_GLOW, C_UFO_BOLT_GLOW, 0.65, 0.0);
                s.disc(gx, gy, 2.3, C_UFO_BOLT_CORE, 1.0);
            }
        }
    }

    fn draw_ship_at(&self, s: &mut Screen, gx: f32, gy: f32, alpha: f32) {
        let xf = Transform::trs(gx, gy, self.s.ship_rot, 1.0, 1.0);

        if self.s.thrusting != 0 {
            let flick = 0.72 + 0.32 * (self.anim_phase * 14.0).sin().abs();
            let f1 = xf.apply(-3.4, 6.8);
            let f2 = xf.apply(3.4, 6.8);
            let f3 = xf.apply(0.0, 13.5 + 6.0 * flick);
            s.tri(f1, f2, f3, C_FLAME_OUTER, 0.92 * alpha);

            let c1 = xf.apply(-1.8, 6.8);
            let c2 = xf.apply(1.8, 6.8);
            let c3 = xf.apply(0.0, 10.5 + 3.2 * flick);
            s.tri(c1, c2, c3, C_FLAME_INNER, 0.96 * alpha);
        }

        s.fill_poly_xf(&SHIP_POLY, &xf, C_SHIP_FILL, 0.95 * alpha);
        s.fill_poly_xf(&SHIP_CANOPY, &xf, C_SHIP_CANOPY, 0.85 * alpha);
        s.polyline_xf(&SHIP_POLY, true, &xf, 1.9, C_SHIP_GLOW, 0.28 * alpha);
        s.polyline_xf(&SHIP_POLY, true, &xf, 0.85, C_SHIP_EDGE, 0.98 * alpha);

        if self.s.invuln_ms > 0 {
            let pulse = 0.35 + 0.35 * (self.anim_phase * 7.5).sin().abs();
            s.ring(gx, gy, 15.5, 1.3, C_SHIELD, pulse);
        }
    }

    fn draw_ship(&self, s: &mut Screen) {
        if !self.ship_alive() {
            return;
        }
        let alpha = if self.s.invuln_ms > 0 {
            if (self.s.invuln_ms / 80) % 2 == 0 {
                0.42
            } else {
                0.98
            }
        } else {
            1.0
        };
        let (positions, count) = wrap_positions(self.s.ship_x, self.s.ship_y, 18.0);
        for &(gx, gy) in &positions[..count] {
            self.draw_ship_at(s, gx, gy, alpha);
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let mode_label = if self.is_hyper() { "HYPER" } else { "CLASSIC" };
        let mode_col = if self.is_hyper() { C_HYPER } else { C_SHIP_GLOW };

        // Top HUD bar left of top-right Restart button
        s.rect(8.0, 6.0, 444.0, 26.0, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(8.0, 6.0, 444.0, 26.0, 6.0, 0.85, C_HUD_LINE, 0.85);

        let score_str = format!("SCORE {:06}", self.s.score);
        let wave_str = format!("W{}", self.s.wave);
        let rocks_str = format!("ROCKS {}", self.s.rocks_destroyed);
        s.text(&score_str, 16.0, 19.0, 11.0, C_WHITE, 1.0);
        s.text(&wave_str, 132.0, 19.0, 10.5, C_CYAN, 1.0);
        s.text(&rocks_str, 174.0, 19.0, 10.5, C_GOLD, 1.0);

        // Mini ship life icons
        let max_icons = self.s.lives.min(4);
        for i in 0..max_icons {
            let lx = 276.0 + i as f32 * 16.0;
            let ly = 19.5;
            let xf = Transform::trs(lx, ly, 0.0, 0.56, 0.56);
            s.fill_poly_xf(&SHIP_POLY, &xf, C_SHIP_FILL, 0.95);
            s.polyline_xf(&SHIP_POLY, true, &xf, 0.65, C_SHIP_EDGE, 0.95);
        }
        if self.s.lives > 4 {
            s.text(&format!("+{}", self.s.lives - 4), 342.0, 19.0, 9.5, C_CYAN, 1.0);
        }

        // Mode badge
        s.rect(384.0, 11.0, 60.0, 16.0, 4.0, mode_col, 0.22);
        s.rect_outline(384.0, 11.0, 60.0, 16.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 414.0, 19.0, 8.5, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        if self.s.over != 0 {
            s.rect(146.0, 168.0, 208.0, 42.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(146.0, 168.0, 208.0, 42.0, 8.0, 1.1, C_ORANGE, 0.92);
            s.text_c("GAME OVER", 250.0, 182.0, 13.0, C_GOLD, 1.0);
            s.text_c("PRESS R OR CLICK RESTART", 250.0, 198.0, 8.8, C_WHITE, 0.92);
        } else if self.s.elapsed_ms < 2600 {
            s.rect(108.0, 326.0, 284.0, 34.0, 7.0, C_HUD_BG, 0.78);
            s.rect_outline(108.0, 326.0, 284.0, 34.0, 7.0, 0.8, C_HUD_LINE, 0.75);
            s.text_c("ARROWS TURN & THRUST  ·  SPACE FIRE  ·  SHIFT HYPER", 250.0, 337.0, 8.2, C_WHITE, 0.96);
            s.text_c("TOUCH / HOLD PLAYFIELD TO AIM, THRUST & SHOOT", 250.0, 350.0, 7.8, C_CYAN, 0.9);
        }

        // Portrait telemetry & Hyperspace touch button when tall aspect adds space below 375
        if vy1 > STAGE_H + 36.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_BORDER, 0.65);
            s.rect(16.0, STAGE_H + 22.0, STAGE_W - 172.0, 44.0, 8.0, C_HUD_BG, 0.85);
            s.rect_outline(16.0, STAGE_H + 22.0, STAGE_W - 172.0, 44.0, 8.0, 0.9, C_HUD_LINE, 0.8);
            let time_str = format!("TIME {}   BEST {}", wg::clock(self.s.elapsed_ms), self.best());
            s.text("HOLD ARENA TO AIM & FIRE", 28.0, STAGE_H + 36.0, 9.5, C_WHITE, 0.96);
            s.text(&time_str, 28.0, STAGE_H + 52.0, 9.0, C_GOLD, 0.96);

            let hb = Self::hyper_btn_rect();
            let ready = self.s.hyper_cd_ms == 0 && self.ship_alive();
            let fill_a = if !ready {
                0.14
            } else if self.hover_hyper {
                0.42
            } else {
                0.28
            };
            let btn_col = if ready { C_HYPER } else { C_HUD_LINE };
            s.rect(hb.x, hb.y, hb.w, hb.h, 8.0, btn_col, fill_a);
            s.rect_outline(hb.x, hb.y, hb.w, hb.h, 8.0, 1.1, btn_col, if ready { 0.95 } else { 0.5 });
            s.text_c("HYPERSPACE", hb.x + hb.w * 0.5, hb.y + hb.h * 0.5, 10.5, C_WHITE, if ready { 1.0 } else { 0.55 });
        }

        if vy0 < -36.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_BORDER, 0.65);
            s.text_c("ASTEROIDS", STAGE_W * 0.5, -22.0, 14.0, C_CYAN, 0.95);
        }

        // Wide desktop side rails outside 0..500
        if vx0 < -42.0 {
            s.line(-1.0, 0.0, -1.0, STAGE_H, 1.1, C_BORDER, 0.55);
            s.rect(vx0 + 10.0, 44.0, (-vx0 - 22.0).max(24.0), 116.0, 8.0, C_HUD_BG, 0.72);
            s.rect_outline(vx0 + 10.0, 44.0, (-vx0 - 22.0).max(24.0), 116.0, 8.0, 0.8, C_HUD_LINE, 0.6);
            let lx = (vx0 + (-12.0)) * 0.5;
            s.text_c("BEST", lx, 68.0, 9.0, C_CYAN, 0.95);
            s.text_c(&format!("{}", self.best()), lx, 86.0, 11.5, C_GOLD, 1.0);
            s.text_c("TIME", lx, 114.0, 9.0, C_CYAN, 0.95);
            s.text_c(&wg::clock(self.s.elapsed_ms), lx, 132.0, 11.0, C_WHITE, 0.95);
        }
        if vx1 > STAGE_W + 42.0 {
            s.line(STAGE_W + 1.0, 0.0, STAGE_W + 1.0, STAGE_H, 1.1, C_BORDER, 0.55);
            s.rect(STAGE_W + 12.0, 44.0, (vx1 - STAGE_W - 22.0).max(24.0), 116.0, 8.0, C_HUD_BG, 0.72);
            s.rect_outline(STAGE_W + 12.0, 44.0, (vx1 - STAGE_W - 22.0).max(24.0), 116.0, 8.0, 0.8, C_HUD_LINE, 0.6);
            let rx = (STAGE_W + 10.0 + vx1 - 10.0) * 0.5;
            s.text_c("FIRE", rx, 68.0, 9.0, C_SHIP_GLOW, 0.95);
            s.text_c("SPACE / A", rx, 86.0, 9.5, C_WHITE, 0.95);
            s.text_c("WARP", rx, 114.0, 9.0, C_HYPER, 0.95);
            s.text_c("SHIFT / B", rx, 132.0, 9.5, C_WHITE, 0.95);
        }
    }
}

impl Game for Asteroids {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Asteroids {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
            anim_phase: 0.0,
            hover_icon: None,
            hover_hyper: false,
            portrait: false,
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
        self.spawn_wave(1);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        self.trail.push(self.s.ship_x, self.s.ship_y, 1.0);
        self.anim_phase = 0.0;
        self.hover_icon = None;
        self.hover_hyper = false;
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
        self.anim_phase = (self.anim_phase + dt_s * 6.0) % TAU;

        if self.s.over != 0 {
            self.s.pointer_pulse = 0;
            self.s.pointer_hyper = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        let mut events = 0u32;

        // One-shot button presses handled once per frame before substeps
        if ((input.pressed & wg::B) != 0 || self.s.pointer_hyper != 0) && self.trigger_hyperspace() {
            events |= wg::EV_BLIP;
        }
        self.s.pointer_hyper = 0;

        let fire_pressed = (input.pressed & wg::A) != 0 || self.s.pointer_pulse != 0;
        self.s.pointer_pulse = 0;
        if fire_pressed && self.fire_player_shot() {
            events |= wg::EV_BLIP;
        }

        let substeps = ((dt_ms + 16) / 17).max(1);
        let sub_f = (dt_ms as f32 / substeps as f32) * (FLASH_FPS / 1000.0);
        let base_sub_ms = dt_ms / substeps;
        let rem_ms = dt_ms - base_sub_ms * substeps;

        for step in 0..substeps {
            let sub_ms = base_sub_ms + i32::from(step < rem_ms);
            events |= self.step_substep(sub_f, sub_ms, input, step > 0);
            if self.s.over != 0 {
                break;
            }
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_hyper = p.inside && self.portrait && Self::hyper_btn_rect().contains(p.x, p.y);

        if p.pressed & wg::M_LEFT != 0 {
            if self.hover_icon == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }
            if self.hover_hyper && self.s.over == 0 {
                self.s.pointer_hyper = 1;
                return 0;
            }
            if self.s.over == 0 {
                self.s.pointer_down = 1;
                self.s.pointer_pulse = 1;
                self.s.pointer_x = p.x;
                self.s.pointer_y = p.y;
            }
        }

        if p.pressed & wg::M_RIGHT != 0 && self.s.over == 0 {
            self.s.pointer_hyper = 1;
        }

        if p.inside && (p.held & wg::M_LEFT) != 0 && !self.hover_hyper && self.hover_icon.is_none() {
            self.s.pointer_x = p.x;
            self.s.pointer_y = p.y;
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
        let (_, _, _, vy1) = s.visible();
        self.portrait = vy1 > STAGE_H + 36.0;

        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
            s.rect_grad(bx0, 18.0, bx1 - bx0, STAGE_H - 36.0, 0.0, C_BG_MID, C_BG_BOT, 0.55);

            // Soft deep-space nebula glow
            s.disc_grad(135.0, 115.0, 165.0, C_NEBULA_A, C_BG_BOT, 0.32, 0.0);
            s.disc_grad(370.0, 265.0, 155.0, C_NEBULA_B, C_BG_BOT, 0.28, 0.0);

            // Subtle vector coordinate grid
            let mut gx = (bx0 / 50.0).floor() * 50.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.32, C_GRID, 0.24);
                gx += 50.0;
            }
            let mut gy = (by0 / 50.0).floor() * 50.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.32, C_GRID, 0.22);
                gy += 50.0;
            }

            // Deterministic parallax-feel deep starfield across full visible bounds
            let mut star_rng = Rng::new(0x5741_5253 ^ bg_key);
            let span_w = (bx1 - bx0).max(STAGE_W);
            let span_h = (by1 - by0).max(STAGE_H);
            for i in 0..110 {
                let sx = bx0 + star_rng.float() * span_w;
                let sy = by0 + star_rng.float() * span_h;
                let sr = 0.45 + star_rng.float() * 1.15;
                let col = match i % 5 {
                    0 => C_STAR_CYAN,
                    3 => C_STAR_GOLD,
                    _ => C_STAR_WHITE,
                };
                let sa = 0.28 + star_rng.float() * 0.55;
                s.disc(sx, sy, sr, col, sa);
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            s.line(0.0, 0.0, STAGE_W, 0.0, 0.7, C_BORDER, 0.65);
            s.line(STAGE_W, 0.0, STAGE_W, STAGE_H, 0.7, C_BORDER, 0.65);
            s.line(STAGE_W, STAGE_H, 0.0, STAGE_H, 0.7, C_BORDER, 0.65);
            s.line(0.0, STAGE_H, 0.0, 0.0, 0.7, C_BORDER, 0.65);
            s.set_clip(0.0, 0.0, STAGE_W, STAGE_H);

            self.trail.draw(s, 2.6, mix(C_TRAIL, C_FLAME_OUTER, 0.25), 0.72);
            self.draw_asteroids(s);
            self.draw_saucer(s);
            self.draw_shots(s);
            self.draw_ship(s);
            self.fx.draw(s);

            s.no_clip();
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let flags = [
            match self.hover_icon {
                Some(Icon::Restart) => 1u8,
                _ => 0u8,
            },
            u8::from(self.hover_hyper),
            u8::from(self.portrait),
        ];
        h = hash(h, &flags);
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
            0 => self.s.wave as i32,
            1 => self.s.rocks_destroyed as i32,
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
        if self.s.wave == 0
            || self.s.wave > 10_000
            || self.s.lives > 99
            || self.s.elapsed_ms < 0
            || self.s.over > 1
            || self.s.gameover_emitted > 1
            || (self.s.over != 0 && self.s.lives != 0)
            || self.s.thrusting > 1
            || self.s.pointer_down > 1
            || self.s.pointer_pulse > 1
            || self.s.pointer_hyper > 1
            || self.s.extra_life_tier > 100_000
        {
            return false;
        }
        if !(0..=5000).contains(&self.s.wave_clear_ms)
            || !(0..=5000).contains(&self.s.respawn_ms)
            || !(0..=10_000).contains(&self.s.invuln_ms)
            || !(0..=5000).contains(&self.s.hyper_ms)
            || !(0..=10_000).contains(&self.s.hyper_cd_ms)
            || !(0..=5000).contains(&self.s.fire_cd_ms)
            || !(0..=60_000).contains(&self.s.saucer_spawn_ms)
            || !(100..=2000).contains(&self.s.beat_ms)
            || !(0..=2000).contains(&self.s.beat_timer_ms)
        {
            return false;
        }

        let ship_scalars = [
            self.s.ship_x,
            self.s.ship_y,
            self.s.ship_vx,
            self.s.ship_vy,
            self.s.ship_rot,
            self.s.pointer_x,
            self.s.pointer_y,
        ];
        if ship_scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(-50.0..=STAGE_W + 50.0).contains(&self.s.ship_x)
            || !(-50.0..=STAGE_H + 50.0).contains(&self.s.ship_y)
            || self.s.ship_vx.abs() > 100.0
            || self.s.ship_vy.abs() > 100.0
            || self.s.ship_rot.abs() > 100.0
            || !(-2500.0..=3000.0).contains(&self.s.pointer_x)
            || !(-2500.0..=3000.0).contains(&self.s.pointer_y)
        {
            return false;
        }

        let u = &self.s.saucer;
        if u.active > 1
            || u.small > 1
            || !(0..=20_000).contains(&u.fire_cd_ms)
            || !(0..=20_000).contains(&u.dir_cd_ms)
            || !u.x.is_finite()
            || !u.y.is_finite()
            || !u.vx.is_finite()
            || !u.vy.is_finite()
        {
            return false;
        }
        if u.active != 0
            && (!(-120.0..=STAGE_W + 120.0).contains(&u.x)
                || !(-60.0..=STAGE_H + 60.0).contains(&u.y)
                || u.vx.abs() > 50.0
                || u.vy.abs() > 50.0)
        {
            return false;
        }

        for a in &self.s.asteroids {
            if a.tier > TIER_SMALL
                || !a.x.is_finite()
                || !a.y.is_finite()
                || !a.vx.is_finite()
                || !a.vy.is_finite()
                || !a.rot.is_finite()
                || !a.rot_vel.is_finite()
            {
                return false;
            }
            if a.tier != TIER_NONE
                && (!(-60.0..=STAGE_W + 60.0).contains(&a.x)
                    || !(-60.0..=STAGE_H + 60.0).contains(&a.y)
                    || a.vx.abs() > 50.0
                    || a.vy.abs() > 50.0
                    || a.rot_vel.abs() > 20.0)
            {
                return false;
            }
        }

        for sh in self.s.player_shots.iter().chain(self.s.ufo_shots.iter()) {
            if sh.active > 1
                || sh.from_ufo > 1
                || !sh.x.is_finite()
                || !sh.y.is_finite()
                || !sh.vx.is_finite()
                || !sh.vy.is_finite()
                || !sh.life_frames.is_finite()
            {
                return false;
            }
            if sh.active != 0
                && (!(0.0..=120.0).contains(&sh.life_frames)
                    || !(-60.0..=STAGE_W + 60.0).contains(&sh.x)
                    || !(-60.0..=STAGE_H + 60.0).contains(&sh.y)
                    || sh.vx.abs() > 100.0
                    || sh.vy.abs() > 100.0)
            {
                return false;
            }
        }

        self.s.pointer_down = 0;
        self.s.pointer_pulse = 0;
        self.s.pointer_hyper = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.trail.reset();
        if self.ship_alive() {
            self.trail.push(self.s.ship_x, self.s.ship_y, 1.0);
        }
        self.hover_icon = None;
        self.hover_hyper = false;
        true
    }
}

wg::game!(Asteroids);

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
    fn init_and_classic_hyper_options() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for mode in 0..2 {
            assert_eq!(wg_option(0, mode), mode);
            wg_init(42 + mode as u32);
            wg_resize(800, 600);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), 1);
            assert_eq!(wg_stat(1), 0);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);
            assert_eq!(WG_GAME.get().game.s.lives, START_LIVES);
            assert_eq!(WG_GAME.get().game.active_asteroid_count(), 4);
        }
        assert_eq!(wg_option(1, 0), -1);
    }

    #[test]
    fn thrust_shoot_split_asteroid_and_hyperspace() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Rotate right and thrust: angle, velocity, and wrapped position respond
        let rot0 = WG_GAME.get().game.s.ship_rot;
        for _ in 0..10 {
            wg_frame((wg::RIGHT | wg::UP) as i32, 16);
        }
        {
            let s = &WG_GAME.get().game.s;
            assert!(s.ship_rot > rot0 + 0.2);
            assert!(s.ship_vx > 0.05);
            assert!(s.ship_x > SHIP_SPAWN_X);
        }

        // Aim directly at asteroid #0 and fire to split Large -> 2 Medium
        {
            let g = &mut WG_GAME.get().game;
            let a = g.s.asteroids[0];
            assert_eq!(a.tier, TIER_LARGE);
            g.s.ship_x = wrap_coord(a.x, STAGE_W);
            g.s.ship_y = wrap_coord(a.y + 48.0, STAGE_H);
            g.s.ship_vx = 0.0;
            g.s.ship_vy = 0.0;
            g.s.ship_rot = 0.0;
            g.s.fire_cd_ms = 0;
            g.s.invuln_ms = 2000;
        }
        let ev_shot = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_shot & wg::EV_BLIP as i32, 0);

        let mut hit_seen = (ev_shot & wg::EV_HIT as i32) != 0;
        for _ in 0..20 {
            if hit_seen {
                break;
            }
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                hit_seen = true;
                break;
            }
        }
        assert!(hit_seen, "expected bolt to hit & split Large asteroid");
        assert!(wg_score() >= SCORE_LARGE);
        assert!(wg_stat(1) >= 1, "Rocks destroyed stat must increment on split");
        assert!(WG_GAME.get().game.active_asteroid_count() >= 5, "Large rock must split into 2 Mediums");

        // Trigger Hyperspace via B button
        let before_pos = (WG_GAME.get().game.s.ship_x, WG_GAME.get().game.s.ship_y);
        let ev_hyper = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_hyper & wg::EV_BLIP as i32, 0);
        assert!(WG_GAME.get().game.s.hyper_ms > 0);
        for _ in 0..32 {
            wg_frame(0, 16);
        }
        let after_pos = (WG_GAME.get().game.s.ship_x, WG_GAME.get().game.s.ship_y);
        assert_eq!(WG_GAME.get().game.s.hyper_ms, 0);
        assert_ne!(before_pos, after_pos);
    }

    #[test]
    fn collision_loss_of_lives_and_wave_clear() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(99);
        wg_resize(800, 600);

        // Lose all 3 lives by colliding with an asteroid
        let mut gameover_events = 0;
        let expected_go = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..3 {
            {
                let g = &mut WG_GAME.get().game;
                g.s.respawn_ms = 0;
                g.s.invuln_ms = 0;
                let rock = g.s.asteroids.iter().find(|a| a.tier != TIER_NONE).copied().unwrap();
                g.s.ship_x = rock.x;
                g.s.ship_y = rock.y;
                g.s.ship_vx = 0.0;
                g.s.ship_vy = 0.0;
            }
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev & expected_go, expected_go);
                gameover_events += 1;
            }
        }
        assert_eq!(gameover_events, 1, "EV_GAMEOVER | EV_LOSE must emit exactly once");
        assert_eq!(wg_over(), 1);
        assert_eq!(WG_GAME.get().game.s.lives, 0);

        for _ in 0..10 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }

        // Verify wave clear emits EV_LEVEL and advances stat(0)
        wg_init(105);
        {
            let g = &mut WG_GAME.get().game;
            for i in 1..MAX_ASTEROIDS {
                g.s.asteroids[i] = Asteroid::default();
            }
            g.s.asteroids[0] = Asteroid {
                x: 250.0,
                y: 120.0,
                vx: 0.0,
                vy: 0.0,
                rot: 0.0,
                rot_vel: 0.0,
                tier: TIER_SMALL,
                shape_seed: 3,
            };
            g.s.ship_x = 250.0;
            g.s.ship_y = 160.0;
            g.s.ship_vx = 0.0;
            g.s.ship_vy = 0.0;
            g.s.ship_rot = 0.0;
        }
        let ev0 = wg_frame(wg::A as i32, 16);
        let mut level_hits = i32::from((ev0 & wg::EV_LEVEL as i32) != 0);
        for _ in 0..25 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                level_hits += 1;
            }
        }
        assert_eq!(level_hits, 1);
        assert_eq!(wg_stat(0), 2);
    }

    #[test]
    fn ufo_saucer_extra_life_wrap_and_restart_key() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1);
        wg_init(512);
        wg_resize(800, 600);

        // Screen wrap around right and top edges
        {
            let g = &mut WG_GAME.get().game;
            g.s.ship_x = STAGE_W - 1.0;
            g.s.ship_y = 1.0;
            g.s.ship_vx = 4.0;
            g.s.ship_vy = -4.0;
            g.s.invuln_ms = 1000;
        }
        wg_frame(0, 32);
        {
            let s = &WG_GAME.get().game.s;
            assert!(s.ship_x < 10.0, "ship must wrap horizontally across STAGE_W");
            assert!(s.ship_y > STAGE_H - 10.0, "ship must wrap vertically across 0..STAGE_H");
        }

        // Small sniper UFO fires bolt and grants +1000 + extra life past 10_000 pts
        {
            let g = &mut WG_GAME.get().game;
            g.s.score = 9_500;
            g.s.extra_life_tier = 0;
            g.s.lives = 3;
            g.s.saucer =
                Saucer { x: 250.0, y: 120.0, vx: 0.0, vy: 0.0, active: 1, small: 1, fire_cd_ms: 10, dir_cd_ms: 900 };
            g.s.ship_x = 250.0;
            g.s.ship_y = 180.0;
            g.s.ship_vx = 0.0;
            g.s.ship_vy = 0.0;
            g.s.ship_rot = 0.0;
            g.s.fire_cd_ms = 0;
            g.s.invuln_ms = 1500;
        }
        let ev0 = wg_frame(wg::A as i32, 16);
        let mut got_level = (ev0 & wg::EV_LEVEL as i32) != 0;
        for _ in 0..20 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                got_level = true;
            }
            if WG_GAME.get().game.s.saucer.active == 0 {
                break;
            }
        }
        assert_eq!(WG_GAME.get().game.s.saucer.active, 0);
        assert!(wg_score() >= 10_500);
        assert!(got_level, "crossing 10_000 pts must emit extra life EV_LEVEL");
        assert_eq!(WG_GAME.get().game.s.lives, 4);

        // Restart key 'r' resets run cleanly
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(WG_GAME.get().game.s.lives, START_LIVES);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(303);
        wg_resize(800, 600);

        for i in 0..16 {
            let btn = if i % 4 == 0 { wg::UP | wg::RIGHT | wg::A } else { wg::UP };
            wg_frame(btn as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_time = wg_stat(2);
        let saved_wave = wg_stat(0);
        let saved_x = WG_GAME.get().game.s.ship_x;
        assert!(saved_time > 0);

        for _ in 0..12 {
            wg_frame(wg::LEFT as i32, 16);
        }
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(wg_stat(0), saved_wave);
        assert!((WG_GAME.get().game.s.ship_x - saved_x).abs() < 1e-5);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_and_pointer_controls() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        for _ in 0..4 {
            wg_frame((wg::UP | wg::A) as i32, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(wg::UP as i32, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        // Pointer aim/thrust/fire & Restart button in landscape
        wg_resize(800, 600);
        wg_init(202);
        wg_frame(0, 0);
        assert!(wg_best(500) >= 500);

        // Hold pointer to the right-bottom of the ship -> rotates toward pointer, thrusts & fires
        wg_mouse(620, 420, 1);
        let ev_ptr = wg_frame(0, 16);
        assert_ne!(ev_ptr & wg::EV_BLIP as i32, 0);
        for _ in 0..8 {
            wg_frame(0, 16);
        }
        wg_mouse(620, 420, 0);
        assert!(WG_GAME.get().game.s.ship_rot > 0.2);
        assert!(WG_GAME.get().game.s.ship_vx > 0.05);

        // Click Restart button (plan ~(477, 20) -> screen ~(763, 32) on 800x600)
        wg_mouse(763, 32, 1);
        let ev_restart = wg_frame(0, 0);
        wg_mouse(763, 32, 0);
        assert_ne!(ev_restart & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(2), 0);
        assert!(wg_best(-1) >= 500);
    }
}
