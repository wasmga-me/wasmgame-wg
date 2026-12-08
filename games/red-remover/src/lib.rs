//! Red Remover — native `wasmgame-wg` port decoded from `red-remover.swf`
//! (`flash/decoded/red-remover/meta.json`, stage `640x480` @ 40 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/scripts/Main.as`:
//!   - `[SWF(width="640",height="480",frameRate="40")]`; 640x480 stage, 40 fps update cadence.
//! - `scripts/scripts/PlayLevel.as`:
//!   - Box2D pixel-to-meter scale `30.0` px/m (`position = x / 30`, `SetAsBox(w / 60, h / 60)`,
//!     `radius = w / 60`), `density = 1`, `friction = 0.5`, `restitution = 0.2`,
//!     `m_iterations = 15`, `m_timeStep = 0.8 / 30`.
//!   - Per-body multi-gravity vectors (`s.d`): `0` static (`PutToSleep` / zero inv-mass),
//!     `1` down `(0, +10)`, `2` left `(-10, 0)`, `3` up `(0, -10)`, `4` right `(+10, 0)`.
//!   - Face orientation `icon.rotation = d * 90 - 90` and 4 velocity-driven expression states
//!     (`|vx| + |vy|` thresholds `0.2`, `1`, `4`, `20` m/s).
//!   - Click rules (`MouseDown`): `"kill"` (Red) & `"neutral"` (Blue) are clickable (`DestroyMe`
//!     + `pop_mc`); `"save"` (Green) & `"hardkill"` (dark-bordered Red) cannot be clicked directly.
//!   - Win / fail check (`Update` & `OutOfBounds`): all `"kill"` + `"hardkill"` removed while all
//!     `"save"` stay safely settled on-screen (`allStable` settle check before `lvlComplete`).
//! - `scripts/scripts/Levels.as`:
//!   - Authentic first 12 levels (`Tutorial: Red Shapes`, `Tutorial: Dark Red Shapes`,
//!     `Tutorial: Green Shapes`, `Tiimmbbeerr!`, `Move Over`, `Tutorial: Blue Shapes`,
//!     `Together now`, `Rollin'`, `Level 9`, `Ti.`, `Okay what?`, `Tutorial: Gravity`)
//!     with exact shape coordinates, angles, dimensions, types, and par click counts.
//! - `scripts/scripts/Box2D/Common/b2Settings.as` & `Box2D/Dynamics/Contacts/b2ContactSolver.as`:
//!   - `b2_linearSlop = 0.005`, `b2_velocityThreshold = 1.0`, `b2_maxLinearCorrection = 0.2`,
//!     `b2_contactBaumgarte = 0.2` iterative impulse & position stabilization.

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::{circle_vs_circle, circle_vs_rect, obb_vs_obb};
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x5245_4401;
const STAGE_W: f32 = 640.0;
const STAGE_H: f32 = 480.0;
const NUM_LEVELS: i32 = 12;
const MAX_BODIES: usize = 32;
const MAX_UNDO: usize = 8;
const MAX_CONTACTS: usize = 96;

// Authentic Flash Box2D physics scaled to 640x480 plan units (30 px = 1 m, 10 m/s^2 @ ~1.07x)
const GRAVITY_ACCEL: f32 = 340.0;
const FRICTION: f32 = 0.50;
const RESTITUTION: f32 = 0.20;
const VEL_THRESHOLD: f32 = 30.0;
const LINEAR_SLOP: f32 = 0.15;
const MAX_LINEAR_CORR: f32 = 6.0;
const BAUMGARTE: f32 = 0.22;
const LINEAR_DAMP: f32 = 0.08;
const ANGULAR_DAMP: f32 = 0.14;
const VEL_ITERS: usize = 14;
const POS_ITERS: usize = 4;

const SETTLE_SPEED: f32 = 7.5;
const SETTLE_OMEGA: f32 = 0.22;
const SETTLE_DURATION_MS: i32 = 1200;
const SETTLE_TIMEOUT_MS: i32 = 3600;
const SETTLE_MIN_LEVEL_MS: i32 = 400;
const CLEAR_DURATION_MS: i32 = 900;
const FAIL_DURATION_MS: i32 = 850;
const CURSOR_SPEED: f32 = 280.0;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 20.0;

// Shape kinds
const SHAPE_BOX: u32 = 0;
const SHAPE_CIRCLE: u32 = 1;

// Color / rule kinds
const KIND_RED: u32 = 0;
const KIND_GREEN: u32 = 1;
const KIND_BLUE: u32 = 2;
const KIND_GREY: u32 = 3;

// Gravity direction enum values stored as u32 in Save
const GRAV_STATIC: u32 = 0;
const GRAV_DOWN: u32 = 1;
const GRAV_LEFT: u32 = 2;
const GRAV_UP: u32 = 3;
const GRAV_RIGHT: u32 = 4;

// Game phases
const PHASE_PLAY: u32 = 0;
const PHASE_CLEAR: u32 = 1;
const PHASE_FAILED: u32 = 2;
const PHASE_WON: u32 = 3;

// Palette anchored to `flash/decoded/red-remover/meta.json`
const C_BG_OUTER_TOP: u32 = hex(0xe3daf0);
const C_BG_OUTER_BOT: u32 = hex(0xd5cae8);
const C_BG_STAGE_TOP: u32 = hex(0xfbfafd);
const C_BG_STAGE_BOT: u32 = hex(0xf1edf8);
const C_GRID: u32 = hex(0xe0d8ee);
const C_STAGE_BORDER: u32 = hex(0xb36fd7);
const C_BG_SHAPE: u32 = hex(0xe9d6f3);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x16141d);

const C_RED_FILL: u32 = hex(0xf02c26);
const C_RED_LIGHT: u32 = hex(0xf57a7a);
const C_RED_DARK: u32 = hex(0x9e161b);
const C_DARK_RED_FILL: u32 = hex(0xd4353a);
const C_DARK_RED_LIGHT: u32 = hex(0xd96c70);
const C_DARK_BORDER: u32 = hex(0x23171b);

const C_GREEN_FILL: u32 = hex(0x4ed64a);
const C_GREEN_LIGHT: u32 = hex(0x81f57a);
const C_GREEN_DARK: u32 = hex(0x1d7021);

const C_BLUE_FILL: u32 = hex(0x618bfc);
const C_BLUE_LIGHT: u32 = hex(0x8faeff);
const C_BLUE_DARK: u32 = hex(0x27408b);

const C_GREY_FILL: u32 = hex(0x999999);
const C_GREY_LIGHT: u32 = hex(0xcccccc);
const C_GREY_DARK: u32 = hex(0x555555);

const C_HUD_BG: u32 = hex(0x1d1b2b);
const C_HUD_LINE: u32 = hex(0x7c6aa8);
const C_GOLD: u32 = hex(0xffd166);
const C_CHEEK: u32 = hex(0xff9aa2);
const C_CURSOR: u32 = hex(0xffc928);

#[derive(Clone, Copy)]
struct ShapeDef {
    shape: u32,
    kind: u32,
    clickable: u32,
    grav: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    angle_deg: f32,
}

#[derive(Clone, Copy)]
struct LevelDef {
    title: &'static str,
    par: u32,
    bg_style: u32,
    shapes: &'static [ShapeDef],
}

// Authentic first 12 levels from `flash/decoded/red-remover/scripts/scripts/Levels.as`
const LEVELS: [LevelDef; 12] = [
    // Level 1: Tutorial: Red Shapes (bg=tut1, par=3)
    LevelDef {
        title: "Tutorial: Red Shapes",
        par: 3,
        bg_style: 0,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 532.0,
                y: 340.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 86.0,
                y: 346.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 374.0,
                y: 365.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 269.0,
                y: 362.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 322.0,
                y: 364.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 352.0,
                y: 313.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 300.0,
                y: 313.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 328.0,
                y: 264.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 319.0,
                y: 403.0,
                w: 100.0,
                h: 25.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 2: Tutorial: Dark Red Shapes (bg=tut2, par=3)
    LevelDef {
        title: "Tutorial: Dark Red Shapes",
        par: 3,
        bg_style: 1,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 320.0,
                y: 430.0,
                w: 100.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 487.0,
                y: 391.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 464.0,
                y: 340.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 439.0,
                y: 288.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 346.0,
                y: 390.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 370.0,
                y: 340.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 388.0,
                y: 288.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 416.0,
                y: 238.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 298.0,
                y: 385.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 271.0,
                y: 336.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 151.0,
                y: 389.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 170.0,
                y: 338.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 196.0,
                y: 288.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 223.0,
                y: 238.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 244.0,
                y: 288.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 149.0,
                y: 428.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 487.0,
                y: 428.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 3: Tutorial: Green Shapes (bg=tut3, par=3)
    LevelDef {
        title: "Tutorial: Green Shapes",
        par: 3,
        bg_style: 2,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 0,
                x: 319.0,
                y: 394.0,
                w: 220.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 320.0,
                y: 355.0,
                w: 75.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 421.0,
                y: 354.0,
                w: 75.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 220.0,
                y: 354.0,
                w: 75.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 268.0,
                y: 304.0,
                w: 75.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 373.0,
                y: 305.0,
                w: 75.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 4: Tiimmbbeerr! (bg=n, par=2)
    LevelDef {
        title: "Tiimmbbeerr!",
        par: 2,
        bg_style: 3,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 0,
                x: 400.0,
                y: 439.0,
                w: 100.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 0,
                x: 464.0,
                y: 378.0,
                w: 100.0,
                h: 25.0,
                angle_deg: 90.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 151.0,
                y: 443.0,
                w: 100.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 186.0,
                y: 404.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 116.0,
                y: 403.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 150.0,
                y: 354.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 151.0,
                y: 304.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 152.0,
                y: 252.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 152.0,
                y: 202.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 152.0,
                y: 149.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 5: Move Over (bg=e, par=5)
    LevelDef {
        title: "Move Over",
        par: 5,
        bg_style: 4,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 0,
                x: 502.0,
                y: 379.0,
                w: 150.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 394.0,
                y: 379.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 395.0,
                y: 340.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 395.0,
                y: 288.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 395.0,
                y: 236.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 272.0,
                y: 198.0,
                w: 300.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 146.0,
                y: 236.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 146.0,
                y: 287.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 146.0,
                y: 338.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 146.0,
                y: 378.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 0,
                x: 272.0,
                y: 128.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 272.0,
                y: 89.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 6: Tutorial: Blue Shapes (bg=tut4, par=1)
    LevelDef {
        title: "Tutorial: Blue Shapes",
        par: 1,
        bg_style: 5,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 320.0,
                y: 415.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 419.0,
                y: 376.0,
                w: 200.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 220.0,
                y: 378.0,
                w: 200.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 262.0,
                y: 326.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 178.0,
                y: 326.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 218.0,
                y: 278.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 458.0,
                y: 323.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 379.0,
                y: 323.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 421.0,
                y: 270.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 130.0,
                y: 416.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 506.0,
                y: 415.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 7: Together now (bg=f, par=3)
    LevelDef {
        title: "Together now",
        par: 3,
        bg_style: 6,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 120.0,
                y: 396.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 235.0,
                y: 395.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 368.0,
                y: 391.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 516.0,
                y: 390.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 448.0,
                y: 365.0,
                w: 150.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 178.0,
                y: 367.0,
                w: 150.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 308.0,
                y: 338.0,
                w: 150.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 178.0,
                y: 328.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 1,
                grav: 1,
                x: 463.0,
                y: 326.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 180.0,
                y: 276.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 463.0,
                y: 275.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 284.0,
                y: 299.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 335.0,
                y: 299.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 308.0,
                y: 241.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 8: Rollin' (bg=g, par=1)
    LevelDef {
        title: "Rollin'",
        par: 1,
        bg_style: 7,
        shapes: &[
            ShapeDef {
                shape: SHAPE_CIRCLE,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 38.0,
                y: 172.0,
                w: 25.0,
                h: 25.0,
                angle_deg: 10.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 209.0,
                y: 221.0,
                w: 125.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 84.0,
                y: 205.0,
                w: 125.0,
                h: 25.0,
                angle_deg: 10.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 335.0,
                y: 226.0,
                w: 125.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 461.0,
                y: 230.0,
                w: 125.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 467.0,
                y: 116.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 467.0,
                y: 152.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 9: Level 9 (bg=h, par=2)
    LevelDef {
        title: "Level 9",
        par: 2,
        bg_style: 8,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 450.0,
                y: 412.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 156.0,
                y: 412.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 156.0,
                y: 373.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 451.0,
                y: 373.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 304.0,
                y: 334.0,
                w: 350.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 450.0,
                y: 296.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 156.0,
                y: 295.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 304.0,
                y: 295.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 156.0,
                y: 220.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 450.0,
                y: 222.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 302.0,
                y: 154.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 301.0,
                y: 192.0,
                w: 50.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 419.0,
                y: 259.0,
                w: 235.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 185.0,
                y: 260.0,
                w: 235.0,
                h: 25.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 10: Ti. (bg=i, par=2)
    LevelDef {
        title: "Ti.",
        par: 2,
        bg_style: 9,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 104.0,
                y: 336.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 253.0,
                y: 299.0,
                w: 350.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 170.0,
                y: 260.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 547.0,
                y: 416.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 344.0,
                y: 419.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 398.0,
                y: 342.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 444.0,
                y: 380.0,
                w: 250.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 344.0,
                y: 262.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 104.0,
                y: 259.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 462.0,
                y: 341.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 1,
                x: 106.0,
                y: 221.0,
                w: 150.0,
                h: 25.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 55.0,
                y: 184.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 154.0,
                y: 180.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 1,
                x: 107.0,
                y: 178.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 11: Okay what? (bg=n, par=1)
    LevelDef {
        title: "Okay what?",
        par: 1,
        bg_style: 10,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 304.0,
                y: 248.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 304.0,
                y: 199.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 304.0,
                y: 148.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 304.0,
                y: 96.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 2,
                x: 356.0,
                y: 250.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 2,
                x: 407.0,
                y: 250.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 2,
                x: 461.0,
                y: 251.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 3,
                x: 304.0,
                y: 300.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 3,
                x: 302.0,
                y: 350.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 3,
                x: 301.0,
                y: 401.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 254.0,
                y: 248.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 202.0,
                y: 247.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 145.0,
                y: 247.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 304.0,
                y: 44.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 2,
                x: 511.0,
                y: 251.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 3,
                x: 298.0,
                y: 446.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 94.0,
                y: 246.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
    // Level 12: Tutorial: Gravity (bg=tutgrav2, par=2)
    LevelDef {
        title: "Tutorial: Gravity",
        par: 2,
        bg_style: 11,
        shapes: &[
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 318.0,
                y: 232.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 368.0,
                y: 287.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 265.0,
                y: 287.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_BLUE,
                clickable: 1,
                grav: 0,
                x: 317.0,
                y: 342.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_GREEN,
                clickable: 0,
                grav: 2,
                x: 318.0,
                y: 287.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 266.0,
                y: 233.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 4,
                x: 264.0,
                y: 341.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 3,
                x: 370.0,
                y: 341.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
            ShapeDef {
                shape: SHAPE_BOX,
                kind: KIND_RED,
                clickable: 0,
                grav: 1,
                x: 368.0,
                y: 233.0,
                w: 50.0,
                h: 50.0,
                angle_deg: 0.0,
            },
        ],
    },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub omega: f32,
    pub hw: f32,
    pub hh: f32,
    pub gx: f32,
    pub gy: f32,
    pub inv_mass: f32,
    pub inv_inertia: f32,
    pub active: u32,
    pub shape: u32,
    pub kind: u32,
    pub clickable: u32,
    pub grav_dir: u32,
    pub is_static: u32,
}
unsafe impl Plain for Body {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UndoSnap {
    pub bodies: [Body; MAX_BODIES],
    pub body_count: u32,
    pub level_removed: u32,
    pub level_clicks: u32,
}
unsafe impl Plain for UndoSnap {}

impl Default for UndoSnap {
    fn default() -> Self {
        Self { bodies: [Body::default(); MAX_BODIES], body_count: 0, level_removed: 0, level_clicks: 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub total_removed: u32,
    pub level_removed: u32,
    pub level_red_total: u32,
    pub level_clicks: u32,
    pub level_fails: u32,
    pub total_fails: u32,
    pub elapsed_ms: i32,
    pub level_ms: i32,
    pub settle_ms: i32,
    pub green_settle_ms: i32,
    pub phase_ms: i32,
    pub level: i32,
    pub reached: i32,
    pub last_cleared: i32,
    pub last_level_score: u32,
    pub phase: u32,
    pub over: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub body_count: u32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub cursor_visible: u32,
    pub undo_head: u32,
    pub undo_len: u32,
    pub bodies: [Body; MAX_BODIES],
    pub undo: [UndoSnap; MAX_UNDO],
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
            total_removed: 0,
            level_removed: 0,
            level_red_total: 0,
            level_clicks: 0,
            level_fails: 0,
            total_fails: 0,
            elapsed_ms: 0,
            level_ms: 0,
            settle_ms: 0,
            green_settle_ms: 0,
            phase_ms: 0,
            level: 0,
            reached: 0,
            last_cleared: -1,
            last_level_score: 0,
            phase: PHASE_PLAY,
            over: 0,
            won: 0,
            gameover_emitted: 0,
            body_count: 0,
            cursor_x: STAGE_W * 0.5,
            cursor_y: STAGE_H * 0.5,
            cursor_visible: 0,
            undo_head: 0,
            undo_len: 0,
            bodies: [Body::default(); MAX_BODIES],
            undo: [UndoSnap::default(); MAX_UNDO],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ContactPoint {
    local_a: Vec2,
    local_b: Vec2,
    r_a: Vec2,
    r_b: Vec2,
    k_n: f32,
    k_t: f32,
    vel_bias: f32,
    jn: f32,
    jt: f32,
}

#[derive(Clone, Copy, Default)]
struct Contact {
    a: usize,
    b: usize,
    n: Vec2,
    npts: usize,
    pts: [ContactPoint; 2],
}

pub struct RedRemover {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    blink_phase: f32,
    hover_icon: Option<Icon>,
    hover_body: Option<usize>,
    ptr_x: f32,
    ptr_y: f32,
    ptr_inside: bool,
}

impl Default for RedRemover {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn wrap_angle(a: f32) -> f32 {
    let mut r = a % TAU;
    if r > PI {
        r -= TAU;
    } else if r < -PI {
        r += TAU;
    }
    r
}

#[inline]
fn grav_vec(dir: u32) -> (f32, f32) {
    match dir {
        GRAV_DOWN => (0.0, 1.0),
        GRAV_LEFT => (-1.0, 0.0),
        GRAV_UP => (0.0, -1.0),
        GRAV_RIGHT => (1.0, 0.0),
        _ => (0.0, 0.0),
    }
}

#[inline]
fn grav_face_angle(dir: u32) -> f32 {
    match dir {
        GRAV_DOWN => 0.0,
        GRAV_LEFT => FRAC_PI_2,
        GRAV_UP => PI,
        GRAV_RIGHT => -FRAC_PI_2,
        _ => 0.0,
    }
}

fn body_from_def(d: &ShapeDef) -> Body {
    let (hw, hh) = if d.shape == SHAPE_CIRCLE {
        let r = d.w * 0.5;
        (r, r)
    } else {
        (d.w * 0.5, d.h * 0.5)
    };
    let (gx, gy) = grav_vec(d.grav);
    let is_static = if d.grav == GRAV_STATIC { 1 } else { 0 };
    let (inv_mass, inv_inertia) = if is_static != 0 {
        (0.0, 0.0)
    } else if d.shape == SHAPE_CIRCLE {
        let mass = (PI * hw * hw / 2500.0).max(0.15);
        let inertia = (0.5 * mass * hw * hw).max(10.0);
        (1.0 / mass, 1.0 / inertia)
    } else {
        let mass = (4.0 * hw * hh / 2500.0).max(0.15);
        let inertia = (mass * (hw * hw + hh * hh) / 3.0).max(10.0);
        (1.0 / mass, 1.0 / inertia)
    };
    Body {
        x: d.x,
        y: d.y,
        vx: 0.0,
        vy: 0.0,
        angle: wrap_angle(d.angle_deg.to_radians()),
        omega: 0.0,
        hw,
        hh,
        gx,
        gy,
        inv_mass,
        inv_inertia,
        active: 1,
        shape: d.shape,
        kind: d.kind,
        clickable: d.clickable,
        grav_dir: d.grav,
        is_static,
    }
}

fn clip_seg_plane(p0: Vec2, p1: Vec2, origin: Vec2, axis: Vec2, limit: f32) -> Option<(Vec2, Vec2)> {
    let d0 = (p0 - origin).dot(axis) - limit;
    let d1 = (p1 - origin).dot(axis) - limit;
    match (d0 <= 0.0, d1 <= 0.0) {
        (true, true) => Some((p0, p1)),
        (true, false) => {
            let denom = d0 - d1;
            let t = if denom.abs() > 1e-6 { (d0 / denom).clamp(0.0, 1.0) } else { 0.0 };
            Some((p0, p0 + (p1 - p0) * t))
        }
        (false, true) => {
            let denom = d0 - d1;
            let t = if denom.abs() > 1e-6 { (d0 / denom).clamp(0.0, 1.0) } else { 0.0 };
            Some((p0 + (p1 - p0) * t, p1))
        }
        (false, false) => None,
    }
}

fn best_face_for_normal(c: Vec2, hw: f32, hh: f32, angle: f32, target_n: Vec2) -> (Vec2, Vec2, Vec2, f32, Vec2, Vec2) {
    let u = Vec2::from_angle(angle);
    let v = u.perp();
    let candidates = [(u, c + u * hw, v, hh), (-u, c - u * hw, v, hh), (v, c + v * hh, u, hw), (-v, c - v * hh, u, hw)];
    let mut best = candidates[0];
    let mut best_dot = candidates[0].0.dot(target_n);
    for &cand in &candidates[1..] {
        let d = cand.0.dot(target_n);
        if d > best_dot {
            best_dot = d;
            best = cand;
        }
    }
    let (fnorm, fc, ftang, fhalf) = best;
    (fnorm, fc, ftang, fhalf, fc - ftang * fhalf, fc + ftang * fhalf)
}

fn build_obb_obb_points(a: &Body, b: &Body, n: Vec2, depth: f32) -> (usize, [(Vec2, f32); 2]) {
    let ca = Vec2::new(a.x, a.y);
    let cb = Vec2::new(b.x, b.y);
    // n points from B to A; face on A facing B aligns with -n, face on B facing A aligns with +n
    let (n_a, c_a, t_a, e_a, a0, a1) = best_face_for_normal(ca, a.hw, a.hh, a.angle, -n);
    let (n_b, c_b, t_b, e_b, b0, b1) = best_face_for_normal(cb, b.hw, b.hh, b.angle, n);

    let align_a = n_a.dot(-n);
    let align_b = n_b.dot(n);
    let prefer_b =
        align_b > align_a + 1e-4 || (a.is_static == 0 && b.is_static != 0 && (align_a - align_b).abs() <= 1e-4);

    let (ref_c, ref_n, ref_t, ref_e, inc0, inc1, ref_is_b) =
        if prefer_b { (c_b, n_b, t_b, e_b, a0, a1, true) } else { (c_a, n_a, t_a, e_a, b0, b1, false) };

    let mut out = [(Vec2::ZERO, 0.0); 2];
    let mut count = 0usize;

    if let Some((q0, q1)) = clip_seg_plane(inc0, inc1, ref_c, ref_t, ref_e)
        .and_then(|(p0, p1)| clip_seg_plane(p0, p1, ref_c, -ref_t, ref_e))
    {
        for p in [q0, q1] {
            let pen = -(p - ref_c).dot(ref_n);
            if pen >= -0.35 && count < 2 {
                let contact_pt = if ref_is_b { p } else { p + n * pen.max(0.0) };
                out[count] = (contact_pt, pen.max(0.0));
                count += 1;
            }
        }
    }

    if count == 0 {
        let support = |body: &Body, dir: Vec2| -> Vec2 {
            let u = Vec2::from_angle(body.angle);
            let v = u.perp();
            let sx = if u.dot(dir) >= 0.0 { body.hw } else { -body.hw };
            let sy = if v.dot(dir) >= 0.0 { body.hh } else { -body.hh };
            Vec2::new(body.x, body.y) + u * sx + v * sy
        };
        let pa = support(a, -n);
        let pb = support(b, n);
        let mid = if (pa - ca).dot(-n) > (pb - cb).dot(n) { pa } else { pb };
        out[0] = (mid, depth);
        count = 1;
    }

    (count, out)
}

fn detect_contact(idx_a: usize, a: &Body, idx_b: usize, b: &Body) -> Option<Contact> {
    let ca = Vec2::new(a.x, a.y);
    let cb = Vec2::new(b.x, b.y);
    match (a.shape, b.shape) {
        (SHAPE_CIRCLE, SHAPE_CIRCLE) => {
            let (n, depth) = circle_vs_circle(ca, a.hw, cb, b.hw)?;
            let pt = cb + n * (b.hw - 0.5 * depth);
            Some(make_contact(idx_a, a, idx_b, b, n, 1, [(pt, depth), (Vec2::ZERO, 0.0)]))
        }
        (SHAPE_CIRCLE, SHAPE_BOX) => {
            let local_c = (ca - cb).rotate(-b.angle);
            let local_rect = Rect::from_center(0.0, 0.0, b.hw * 2.0, b.hh * 2.0);
            let (local_n, depth) = circle_vs_rect(local_c, a.hw, local_rect)?;
            let n = local_n.rotate(b.angle);
            let pt = ca - n * (a.hw - 0.5 * depth);
            Some(make_contact(idx_a, a, idx_b, b, n, 1, [(pt, depth), (Vec2::ZERO, 0.0)]))
        }
        (SHAPE_BOX, SHAPE_CIRCLE) => {
            let local_c = (cb - ca).rotate(-a.angle);
            let local_rect = Rect::from_center(0.0, 0.0, a.hw * 2.0, a.hh * 2.0);
            let (local_n, depth) = circle_vs_rect(local_c, b.hw, local_rect)?;
            let n = -local_n.rotate(a.angle);
            let pt = cb + n * (b.hw - 0.5 * depth);
            Some(make_contact(idx_a, a, idx_b, b, n, 1, [(pt, depth), (Vec2::ZERO, 0.0)]))
        }
        _ => {
            let (n, depth) = obb_vs_obb(ca, Vec2::new(a.hw, a.hh), a.angle, cb, Vec2::new(b.hw, b.hh), b.angle)?;
            let (npts, raw_pts) = build_obb_obb_points(a, b, n, depth);
            Some(make_contact(idx_a, a, idx_b, b, n, npts, raw_pts))
        }
    }
}

fn make_contact(
    idx_a: usize,
    a: &Body,
    idx_b: usize,
    b: &Body,
    n: Vec2,
    npts: usize,
    raw_pts: [(Vec2, f32); 2],
) -> Contact {
    let ca = Vec2::new(a.x, a.y);
    let cb = Vec2::new(b.x, b.y);
    let t = n.perp();
    let mut c = Contact { a: idx_a, b: idx_b, n, npts, pts: [ContactPoint::default(); 2] };

    for k in 0..npts {
        let (pt, pen) = raw_pts[k];
        let r_a = pt - ca;
        let r_b = pt - cb;
        let p_b_surf = pt + n * pen;
        let local_a = (pt - ca).rotate(-a.angle);
        let local_b = (p_b_surf - cb).rotate(-b.angle);

        let rn_a = r_a.cross(n);
        let rn_b = r_b.cross(n);
        let kn_den = a.inv_mass + b.inv_mass + rn_a * rn_a * a.inv_inertia + rn_b * rn_b * b.inv_inertia;
        let k_n = if kn_den > 1e-8 { 1.0 / kn_den } else { 0.0 };

        let rt_a = r_a.cross(t);
        let rt_b = r_b.cross(t);
        let kt_den = a.inv_mass + b.inv_mass + rt_a * rt_a * a.inv_inertia + rt_b * rt_b * b.inv_inertia;
        let k_t = if kt_den > 1e-8 { 1.0 / kt_den } else { 0.0 };

        let va = Vec2::new(a.vx - a.omega * r_a.y, a.vy + a.omega * r_a.x);
        let vb = Vec2::new(b.vx - b.omega * r_b.y, b.vy + b.omega * r_b.x);
        let vn = (va - vb).dot(n);
        let vel_bias = if vn < -VEL_THRESHOLD { -RESTITUTION * vn } else { 0.0 };

        c.pts[k] = ContactPoint { local_a, local_b, r_a, r_b, k_n, k_t, vel_bias, jn: 0.0, jt: 0.0 };
    }
    c
}

fn body_contains_point(b: &Body, px: f32, py: f32, slack: f32) -> bool {
    if b.active == 0 {
        return false;
    }
    let d = Vec2::new(px - b.x, py - b.y);
    if b.shape == SHAPE_CIRCLE {
        d.len2() <= (b.hw + slack) * (b.hw + slack)
    } else {
        let local = d.rotate(-b.angle);
        local.x.abs() <= b.hw + slack && local.y.abs() <= b.hh + slack
    }
}

fn body_palette(kind: u32, clickable: u32, is_static: u32) -> (u32, u32, u32) {
    match kind {
        KIND_RED => {
            if clickable != 0 {
                (C_RED_FILL, C_RED_LIGHT, if is_static != 0 { C_DARK_BORDER } else { C_RED_DARK })
            } else {
                (C_DARK_RED_FILL, C_DARK_RED_LIGHT, C_DARK_BORDER)
            }
        }
        KIND_GREEN => (C_GREEN_FILL, C_GREEN_LIGHT, if is_static != 0 { C_DARK_BORDER } else { C_GREEN_DARK }),
        KIND_BLUE => (C_BLUE_FILL, C_BLUE_LIGHT, if is_static != 0 { C_DARK_BORDER } else { C_BLUE_DARK }),
        _ => (C_GREY_FILL, C_GREY_LIGHT, C_GREY_DARK),
    }
}

impl RedRemover {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Undo, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn load_level(&mut self, lvl: i32) {
        let lvl = lvl.clamp(0, NUM_LEVELS - 1);
        let def = &LEVELS[lvl as usize];
        self.s.level = lvl;
        self.s.phase = PHASE_PLAY;
        self.s.phase_ms = 0;
        self.s.level_ms = 0;
        self.s.settle_ms = 0;
        self.s.green_settle_ms = 0;
        self.s.level_removed = 0;
        self.s.level_clicks = 0;
        self.s.undo_head = 0;
        self.s.undo_len = 0;

        self.s.bodies = [Body::default(); MAX_BODIES];
        let count = def.shapes.len().min(MAX_BODIES);
        self.s.body_count = count as u32;
        let mut red_total = 0u32;
        let mut first_click: Option<(f32, f32)> = None;
        for (i, sdef) in def.shapes.iter().take(count).enumerate() {
            let b = body_from_def(sdef);
            if b.kind == KIND_RED {
                red_total += 1;
            }
            if b.clickable != 0 && first_click.is_none() {
                first_click = Some((b.x, b.y));
            }
            self.s.bodies[i] = b;
        }
        self.s.level_red_total = red_total;
        if let Some((cx, cy)) = first_click {
            self.s.cursor_x = cx.clamp(16.0, STAGE_W - 16.0);
            self.s.cursor_y = cy.clamp(44.0, STAGE_H - 16.0);
        } else {
            self.s.cursor_x = STAGE_W * 0.5;
            self.s.cursor_y = STAGE_H * 0.5;
        }
        self.hover_body = None;
    }

    fn push_undo(&mut self) {
        let idx = self.s.undo_head as usize % MAX_UNDO;
        self.s.undo[idx] = UndoSnap {
            bodies: self.s.bodies,
            body_count: self.s.body_count,
            level_removed: self.s.level_removed,
            level_clicks: self.s.level_clicks,
        };
        self.s.undo_head = ((idx + 1) % MAX_UNDO) as u32;
        self.s.undo_len = (self.s.undo_len + 1).min(MAX_UNDO as u32);
    }

    fn undo(&mut self) -> bool {
        if self.s.over != 0 || self.s.phase != PHASE_PLAY || self.s.undo_len == 0 {
            return false;
        }
        let idx = (self.s.undo_head as usize + MAX_UNDO - 1) % MAX_UNDO;
        let snap = self.s.undo[idx];
        self.s.undo_head = idx as u32;
        self.s.undo_len -= 1;
        self.s.bodies = snap.bodies;
        self.s.body_count = snap.body_count;
        self.s.level_removed = snap.level_removed;
        self.s.level_clicks = snap.level_clicks;
        self.s.settle_ms = 0;
        self.s.green_settle_ms = 0;
        self.hover_body = None;
        self.popups.push("UNDO", STAGE_W * 0.5, 62.0, 11.0, C_BLUE_FILL, 550);
        true
    }

    fn restart_action(&mut self) -> u32 {
        let start_lvl = self.s.opt[0].clamp(0, NUM_LEVELS - 1);
        if self.s.over != 0 || self.s.level == start_lvl {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
        } else {
            let lvl = self.s.level;
            self.s.level_fails = 0;
            self.load_level(lvl);
            self.fx.reset();
            self.popups.reset();
            self.shake.reset();
        }
        wg::EV_BLIP
    }

    fn hit_body_at(&self, px: f32, py: f32, touch: bool) -> Option<usize> {
        let count = (self.s.body_count as usize).min(MAX_BODIES);
        // Prefer exact hit first (dynamic before static, topmost drawn last -> reverse scan)
        for i in (0..count).rev() {
            if body_contains_point(&self.s.bodies[i], px, py, 0.0) {
                return Some(i);
            }
        }
        let slack = if touch { 6.0 } else { 2.0 };
        for i in (0..count).rev() {
            if body_contains_point(&self.s.bodies[i], px, py, slack) {
                return Some(i);
            }
        }
        None
    }

    fn try_click_at(&mut self, px: f32, py: f32, touch: bool) -> u32 {
        if self.s.phase != PHASE_PLAY || self.s.over != 0 {
            return 0;
        }
        let Some(idx) = self.hit_body_at(px, py, touch) else {
            return 0;
        };
        let b = self.s.bodies[idx];
        if b.clickable == 0 {
            self.shake.trigger(2.0, 120);
            let msg = if b.kind == KIND_GREEN { "KEEP GREEN!" } else { "KNOCK IT OFF!" };
            let col = if b.kind == KIND_GREEN { C_GREEN_DARK } else { C_DARK_RED_FILL };
            self.popups.push(msg, b.x.clamp(70.0, STAGE_W - 70.0), (b.y - 26.0).max(52.0), 10.5, col, 650);
            return wg::EV_HIT;
        }

        self.push_undo();
        self.s.bodies[idx].active = 0;
        self.s.level_clicks = self.s.level_clicks.saturating_add(1);
        if b.kind == KIND_RED {
            self.s.level_removed = self.s.level_removed.saturating_add(1);
        }
        self.s.settle_ms = 0;
        self.s.green_settle_ms = 0;

        let (fill, light, _) = body_palette(b.kind, b.clickable, b.is_static);
        self.fx.burst(&mut self.s.rng, b.x, b.y, 16, 140.0, 4.2, 420, fill, 60.0);
        self.fx.burst(&mut self.s.rng, b.x, b.y, 8, 95.0, 3.0, 340, light, 20.0);
        self.fx.emit(b.x, b.y, 0.0, 0.0, 0.0, 0.0, 4.0, b.hw.max(b.hh) + 12.0, fill, 0.85, 240, true);
        if b.kind == KIND_RED {
            self.popups.push("POP!", b.x.clamp(40.0, STAGE_W - 40.0), (b.y - 16.0).max(52.0), 11.5, C_RED_FILL, 520);
        }
        wg::EV_BLIP
    }

    fn step_physics(&mut self, dt_ms: i32) -> (bool, f32, f32) {
        let dt_s = dt_ms as f32 / 1000.0;
        let substeps = ((dt_ms + 7) / 8).clamp(1, 14);
        let h = dt_s / substeps as f32;
        let count = (self.s.body_count as usize).min(MAX_BODIES);

        let mut contacts = [Contact::default(); MAX_CONTACTS];

        for _ in 0..substeps {
            // 1. Per-body multi-gravity & damping
            let lin_d = (1.0 - LINEAR_DAMP * h).max(0.0);
            let ang_d = (1.0 - ANGULAR_DAMP * h).max(0.0);
            for b in &mut self.s.bodies[..count] {
                if b.active == 0 || b.is_static != 0 {
                    continue;
                }
                b.vx += b.gx * GRAVITY_ACCEL * h;
                b.vy += b.gy * GRAVITY_ACCEL * h;
                b.vx = (b.vx * lin_d).clamp(-2400.0, 2400.0);
                b.vy = (b.vy * lin_d).clamp(-2400.0, 2400.0);
                b.omega = (b.omega * ang_d).clamp(-35.0, 35.0);
            }

            // 2. Contact detection
            let mut n_contacts = 0usize;
            for i in 0..count {
                let bi = self.s.bodies[i];
                if bi.active == 0 {
                    continue;
                }
                let ri = if bi.shape == SHAPE_CIRCLE { bi.hw } else { bi.hw.hypot(bi.hh) };
                for j in (i + 1)..count {
                    let bj = self.s.bodies[j];
                    if bj.active == 0 || (bi.is_static != 0 && bj.is_static != 0) {
                        continue;
                    }
                    let rj = if bj.shape == SHAPE_CIRCLE { bj.hw } else { bj.hw.hypot(bj.hh) };
                    if (bi.x - bj.x).abs() > ri + rj + 2.0 || (bi.y - bj.y).abs() > ri + rj + 2.0 {
                        continue;
                    }
                    if let Some(c) = detect_contact(i, &bi, j, &bj) {
                        if n_contacts < MAX_CONTACTS {
                            contacts[n_contacts] = c;
                            n_contacts += 1;
                        }
                    }
                }
            }

            // 3. Iterative sequential impulse solver (normal + Coulomb friction + torque)
            for _ in 0..VEL_ITERS {
                for c in &mut contacts[..n_contacts] {
                    let n = c.n;
                    let t = n.perp();
                    let (ia, ib) = (c.a, c.b);
                    let inv_ma = self.s.bodies[ia].inv_mass;
                    let inv_ia = self.s.bodies[ia].inv_inertia;
                    let inv_mb = self.s.bodies[ib].inv_mass;
                    let inv_ib = self.s.bodies[ib].inv_inertia;

                    let mut va = Vec2::new(self.s.bodies[ia].vx, self.s.bodies[ia].vy);
                    let mut wa = self.s.bodies[ia].omega;
                    let mut vb = Vec2::new(self.s.bodies[ib].vx, self.s.bodies[ib].vy);
                    let mut wb = self.s.bodies[ib].omega;

                    for p in &mut c.pts[..c.npts] {
                        let vel_a = Vec2::new(va.x - wa * p.r_a.y, va.y + wa * p.r_a.x);
                        let vel_b = Vec2::new(vb.x - wb * p.r_b.y, vb.y + wb * p.r_b.x);
                        let rv = vel_a - vel_b;

                        let vn = rv.dot(n);
                        let d_jn = (p.vel_bias - vn) * p.k_n;
                        let old_jn = p.jn;
                        p.jn = (old_jn + d_jn).max(0.0);
                        let app_jn = p.jn - old_jn;
                        let imp_n = n * app_jn;

                        va += imp_n * inv_ma;
                        wa += p.r_a.cross(imp_n) * inv_ia;
                        vb -= imp_n * inv_mb;
                        wb -= p.r_b.cross(imp_n) * inv_ib;

                        let vel_a2 = Vec2::new(va.x - wa * p.r_a.y, va.y + wa * p.r_a.x);
                        let vel_b2 = Vec2::new(vb.x - wb * p.r_b.y, vb.y + wb * p.r_b.x);
                        let rv2 = vel_a2 - vel_b2;

                        let vt = rv2.dot(t);
                        let d_jt = -vt * p.k_t;
                        let max_jt = FRICTION * p.jn;
                        let old_jt = p.jt;
                        p.jt = (old_jt + d_jt).clamp(-max_jt, max_jt);
                        let app_jt = p.jt - old_jt;
                        let imp_t = t * app_jt;

                        va += imp_t * inv_ma;
                        wa += p.r_a.cross(imp_t) * inv_ia;
                        vb -= imp_t * inv_mb;
                        wb -= p.r_b.cross(imp_t) * inv_ib;
                    }

                    self.s.bodies[ia].vx = va.x;
                    self.s.bodies[ia].vy = va.y;
                    self.s.bodies[ia].omega = wa;
                    self.s.bodies[ib].vx = vb.x;
                    self.s.bodies[ib].vy = vb.y;
                    self.s.bodies[ib].omega = wb;
                }
            }

            // 4. Integrate positions & angles
            for b in &mut self.s.bodies[..count] {
                if b.active == 0 || b.is_static != 0 {
                    continue;
                }
                b.x += b.vx * h;
                b.y += b.vy * h;
                b.angle = wrap_angle(b.angle + b.omega * h);
            }

            // 5. Baumgarte position correction without injecting velocity
            for _ in 0..POS_ITERS {
                for c in &contacts[..n_contacts] {
                    let n = c.n;
                    let (ia, ib) = (c.a, c.b);
                    let inv_ma = self.s.bodies[ia].inv_mass;
                    let inv_ia = self.s.bodies[ia].inv_inertia;
                    let inv_mb = self.s.bodies[ib].inv_mass;
                    let inv_ib = self.s.bodies[ib].inv_inertia;

                    for p in &c.pts[..c.npts] {
                        let r_a = p.local_a.rotate(self.s.bodies[ia].angle);
                        let r_b = p.local_b.rotate(self.s.bodies[ib].angle);
                        let p_a = Vec2::new(self.s.bodies[ia].x, self.s.bodies[ia].y) + r_a;
                        let p_b = Vec2::new(self.s.bodies[ib].x, self.s.bodies[ib].y) + r_b;
                        let sep = (p_a - p_b).dot(n);
                        if sep >= -LINEAR_SLOP {
                            continue;
                        }
                        let corr = (sep + LINEAR_SLOP).clamp(-MAX_LINEAR_CORR, 0.0) * BAUMGARTE;
                        let rn_a = r_a.cross(n);
                        let rn_b = r_b.cross(n);
                        let k_pos = inv_ma + inv_mb + rn_a * rn_a * inv_ia + rn_b * rn_b * inv_ib;
                        if k_pos <= 1e-8 {
                            continue;
                        }
                        let dp = -corr / k_pos;
                        let push = n * dp;
                        self.s.bodies[ia].x += push.x * inv_ma;
                        self.s.bodies[ia].y += push.y * inv_ma;
                        self.s.bodies[ia].angle = wrap_angle(self.s.bodies[ia].angle + dp * inv_ia * rn_a);
                        self.s.bodies[ib].x -= push.x * inv_mb;
                        self.s.bodies[ib].y -= push.y * inv_mb;
                        self.s.bodies[ib].angle = wrap_angle(self.s.bodies[ib].angle - dp * inv_ib * rn_b);
                    }
                }
            }
        }

        // 6. Out-of-bounds removal & green-fell check
        for i in 0..count {
            let b = self.s.bodies[i];
            if b.active == 0 {
                continue;
            }
            let (ex, ey) = if b.shape == SHAPE_CIRCLE {
                (b.hw, b.hw)
            } else {
                let (cs, sn) = (b.angle.cos().abs(), b.angle.sin().abs());
                (b.hw * cs + b.hh * sn, b.hw * sn + b.hh * cs)
            };
            let margin = 18.0;
            let offscreen =
                b.x + ex < -margin || b.x - ex > STAGE_W + margin || b.y + ey < -margin || b.y - ey > STAGE_H + margin;
            if offscreen {
                self.s.bodies[i].active = 0;
                if b.kind == KIND_GREEN {
                    let fx_x = b.x.clamp(28.0, STAGE_W - 28.0);
                    let fx_y = b.y.clamp(48.0, STAGE_H - 28.0);
                    return (true, fx_x, fx_y);
                }
                if b.kind == KIND_RED {
                    self.s.level_removed = self.s.level_removed.saturating_add(1);
                    let fx_x = b.x.clamp(24.0, STAGE_W - 24.0);
                    let fx_y = b.y.clamp(48.0, STAGE_H - 24.0);
                    self.fx.burst(&mut self.s.rng, fx_x, fx_y, 12, 110.0, 3.4, 380, C_RED_FILL, 0.0);
                }
            }
        }
        (false, 0.0, 0.0)
    }

    fn complete_level(&mut self) -> u32 {
        let lvl = self.s.level.clamp(0, NUM_LEVELS - 1);
        let par = LEVELS[lvl as usize].par;
        let base_pts = self.s.level_red_total * 50 + 200 + (lvl as u32) * 40;
        let par_bonus =
            if self.s.level_clicks <= par { 150 } else { 150u32.saturating_sub((self.s.level_clicks - par) * 30) };
        let no_fail_bonus = if self.s.level_fails == 0 { 100 } else { 0 };
        let lvl_score = base_pts + par_bonus + no_fail_bonus;

        self.s.total_removed = self.s.total_removed.saturating_add(self.s.level_removed);
        self.s.level_removed = 0;
        self.s.score = self.s.score.saturating_add(lvl_score);
        self.s.best = self.s.best.max(self.s.score);
        self.s.last_cleared = lvl;
        self.s.last_level_score = lvl_score;
        self.s.level_fails = 0;
        self.s.undo_len = 0;
        self.s.undo_head = 0;

        self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, STAGE_H * 0.45, 24, 180.0, 4.5, 700, C_GREEN_LIGHT, 80.0);
        self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, STAGE_H * 0.45, 18, 150.0, 3.8, 620, C_GOLD, 60.0);

        if lvl + 1 >= NUM_LEVELS {
            self.s.over = 1;
            self.s.won = 1;
            self.s.phase = PHASE_WON;
            self.s.phase_ms = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                self.popups.push("ALL RED REMOVED! YOU WIN!", STAGE_W * 0.5, 210.0, 16.0, C_GREEN_DARK, 1500);
                return wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
            }
            return wg::EV_LEVEL | wg::EV_WIN;
        }

        self.s.reached = self.s.reached.max(lvl + 1);
        self.s.phase = PHASE_CLEAR;
        self.s.phase_ms = CLEAR_DURATION_MS;
        let msg = format!("LEVEL {} CLEAR! +{}", lvl + 1, lvl_score);
        self.popups.push(&msg, STAGE_W * 0.5, 190.0, 15.0, C_GREEN_DARK, 900);
        wg::EV_LEVEL
    }

    fn red_remaining(&self) -> u32 {
        let count = (self.s.body_count as usize).min(MAX_BODIES);
        self.s.bodies[..count].iter().filter(|b| b.active != 0 && b.kind == KIND_RED).count() as u32
    }

    fn draw_background(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        s.rect_grad(vx0, vy0, vx1 - vx0, vy1 - vy0, 0.0, C_BG_OUTER_TOP, C_BG_OUTER_BOT, 1.0);
        s.rect_grad(0.0, 0.0, STAGE_W, STAGE_H, 0.0, C_BG_STAGE_TOP, C_BG_STAGE_BOT, 1.0);

        // Drafting grid inside 640x480 stage
        let mut gx = 40.0;
        while gx < STAGE_W {
            s.line(gx, 0.0, gx, STAGE_H, 0.35, C_GRID, 0.75);
            gx += 40.0;
        }
        let mut gy = 40.0;
        while gy < STAGE_H {
            s.line(0.0, gy, STAGE_W, gy, 0.35, C_GRID, 0.75);
            gy += 40.0;
        }

        // Subtle decorative background shapes anchored to `bg_style` (from `bg_mc.as` & `#e9d6f3`)
        let style = LEVELS[self.s.level.clamp(0, NUM_LEVELS - 1) as usize].bg_style;
        let shift = (style as f32) * 37.0;
        s.disc(110.0 + (shift % 80.0), 120.0, 48.0, C_BG_SHAPE, 0.45);
        s.disc(530.0 - (shift % 70.0), 370.0, 62.0, C_BG_SHAPE, 0.40);
        s.rect_turned(515.0, 130.0, 74.0, 74.0, 8.0, 0.25 + style as f32 * 0.14, C_BG_SHAPE, 0.38);
        s.rect_turned(120.0, 385.0, 82.0, 40.0, 6.0, -0.18 - style as f32 * 0.09, C_BG_SHAPE, 0.35);

        // Soft stage boundary outline so off-screen drop zone is obvious in wide/portrait views
        s.rect_outline(0.5, 0.5, STAGE_W - 1.0, STAGE_H - 1.0, 0.0, 1.25, C_STAGE_BORDER, 0.45);
    }

    fn draw_body(&self, s: &mut Screen, idx: usize, hovered: bool) {
        let b = self.s.bodies[idx];
        if b.active == 0 {
            return;
        }
        let (fill, light, border) = body_palette(b.kind, b.clickable, b.is_static);
        let fill_c = if hovered && b.clickable != 0 { mix(C_WHITE, fill, 0.20) } else { fill };
        let thick_border = b.clickable == 0 && b.kind == KIND_RED;
        let bw = if thick_border {
            4.2
        } else if b.is_static != 0 {
            3.0
        } else {
            2.2
        };

        if b.shape == SHAPE_CIRCLE {
            let r = b.hw;
            if hovered {
                let halo_c = if b.clickable != 0 { C_CURSOR } else { C_DARK_BORDER };
                s.ring(b.x, b.y, r + 4.5, 2.2, halo_c, 0.85);
            }
            s.disc(b.x + 1.5, b.y + 2.5, r, C_BLACK, 0.14);
            s.disc(b.x, b.y, r, border, 1.0);
            s.disc(b.x, b.y, (r - bw).max(1.0), fill_c, 1.0);
            let xf = Transform::trs(b.x, b.y, b.angle, 1.0, 1.0);
            let glint = xf.apply(-r * 0.28, -r * 0.30);
            s.disc(glint.0, glint.1, (r * 0.26).max(2.0), light, 0.55);
        } else {
            let w = b.hw * 2.0;
            let h = b.hh * 2.0;
            let rad = (w.min(h) * 0.14).clamp(2.5, 6.0);
            if hovered {
                let halo_c = if b.clickable != 0 { C_CURSOR } else { C_DARK_BORDER };
                s.rect_turned(b.x, b.y, w + 7.0, h + 7.0, rad + 2.0, b.angle, halo_c, 0.65);
            }
            s.rect_turned(b.x + 1.8, b.y + 2.8, w, h, rad, b.angle, C_BLACK, 0.14);
            s.rect_turned(b.x, b.y, w, h, rad, b.angle, border, 1.0);
            s.rect_turned(
                b.x,
                b.y,
                (w - bw * 2.0).max(2.0),
                (h - bw * 2.0).max(2.0),
                (rad - bw * 0.6).max(1.0),
                b.angle,
                fill_c,
                1.0,
            );
            // Inner bevel strip
            let xf = Transform::trs(b.x, b.y, b.angle, 1.0, 1.0);
            let ihw = (b.hw - bw - 2.0).max(1.0);
            let top_y = -(b.hh - bw - 1.0);
            let strip_h = ((b.hh - bw) * 0.38).clamp(1.5, 7.0);
            let strip = [(-ihw, top_y), (ihw, top_y), (ihw, top_y + strip_h), (-ihw, top_y + strip_h)];
            s.fill_poly_xf(&strip, &xf, light, 0.45);

            // Corner rivets for static/unclickable iron blocks
            if b.is_static != 0 || thick_border {
                let rx = (b.hw - bw - 3.5).max(0.0);
                let ry = (b.hh - bw - 3.5).max(0.0);
                if rx >= 3.0 && ry >= 3.0 {
                    for (sx, sy) in [(-rx, -ry), (rx, -ry), (rx, ry), (-rx, ry)] {
                        let p = xf.apply(sx, sy);
                        s.disc(p.0, p.1, 1.4, border, 0.65);
                    }
                }
            }
        }

        // Dynamic shapes wear expressive faces oriented with gravity (`PlayLevel.as` icon rotation)
        if b.is_static == 0 {
            self.draw_face(s, &b);
            if b.grav_dir != GRAV_DOWN {
                self.draw_gravity_pip(s, &b);
            }
        }
    }

    fn draw_gravity_pip(&self, s: &mut Screen, b: &Body) {
        let g = Vec2::new(b.gx, b.gy);
        let t = g.perp();
        let dist = if b.shape == SHAPE_CIRCLE {
            b.hw - 5.5
        } else {
            let local_g = g.rotate(-b.angle);
            let ext = local_g.x.abs() * b.hw + local_g.y.abs() * b.hh;
            (ext - 5.5).max(4.0)
        };
        let tip = Vec2::new(b.x, b.y) + g * dist;
        let back = tip - g * 4.5;
        s.tri(
            (tip.x, tip.y),
            (back.x + t.x * 3.8, back.y + t.y * 3.8),
            (back.x - t.x * 3.8, back.y - t.y * 3.8),
            C_WHITE,
            0.78,
        );
    }

    fn draw_face(&self, s: &mut Screen, b: &Body) {
        let min_dim = b.hw.min(b.hh);
        let scale = (min_dim / 25.0).clamp(0.45, 1.35);
        let face_ang = b.angle + grav_face_angle(b.grav_dir);
        let xf = Transform::trs(b.x, b.y, face_ang, scale, scale);
        let speed = b.vx.hypot(b.vy);
        let panicked = speed > 120.0 || self.s.phase == PHASE_FAILED;
        let alert = speed > 30.0;
        let blink = ((self.blink_phase + (b.x + b.y) * 0.03).sin() > 0.965) && !panicked;

        let eye_r = if panicked { 5.2 } else { 4.3 };
        let (lx, ly) = xf.apply(-7.5, -3.5);
        let (rx, ry) = xf.apply(7.5, -3.5);

        if blink {
            let l0 = xf.apply(-11.0, -3.5);
            let l1 = xf.apply(-4.0, -3.5);
            let r0 = xf.apply(4.0, -3.5);
            let r1 = xf.apply(11.0, -3.5);
            s.line(l0.0, l0.1, l1.0, l1.1, 1.1 * scale, C_BLACK, 1.0);
            s.line(r0.0, r0.1, r1.0, r1.1, 1.1 * scale, C_BLACK, 1.0);
        } else {
            s.disc(lx, ly, eye_r * scale, C_WHITE, 1.0);
            s.disc(rx, ry, eye_r * scale, C_WHITE, 1.0);
            s.ring(lx, ly, eye_r * scale, 0.75 * scale, C_BLACK, 0.9);
            s.ring(rx, ry, eye_r * scale, 0.75 * scale, C_BLACK, 0.9);

            let look_x = (b.vx / 260.0).clamp(-1.4, 1.4);
            let look_y = (b.vy / 260.0).clamp(-1.4, 1.4);
            let p_r = if panicked { 1.7 } else { 2.1 };
            let pl = xf.apply(-7.5 + look_x, -3.5 + look_y);
            let pr = xf.apply(7.5 + look_x, -3.5 + look_y);
            s.disc(pl.0, pl.1, p_r * scale, C_BLACK, 1.0);
            s.disc(pr.0, pr.1, p_r * scale, C_BLACK, 1.0);
        }

        match b.kind {
            KIND_RED => {
                // Angry scowling eyebrows (`face_angry.as` / thick unibrow on non-clickable)
                let brow_w = if b.clickable == 0 { 1.9 } else { 1.3 };
                let l0 = xf.apply(-12.0, -9.5);
                let l1 = xf.apply(-2.5, -6.0);
                let r0 = xf.apply(2.5, -6.0);
                let r1 = xf.apply(12.0, -9.5);
                s.line(l0.0, l0.1, l1.0, l1.1, brow_w * scale, C_BLACK, 1.0);
                s.line(r0.0, r0.1, r1.0, r1.1, brow_w * scale, C_BLACK, 1.0);

                if panicked {
                    let mc = xf.apply(0.0, 8.0);
                    s.ellipse(mc.0, mc.1, 4.2 * scale, 5.2 * scale, C_BLACK, 1.0);
                } else {
                    let m0 = xf.apply(-7.0, 9.5);
                    let m1 = xf.apply(-2.5, 6.5);
                    let m2 = xf.apply(2.5, 6.5);
                    let m3 = xf.apply(7.0, 9.5);
                    s.polyline(&[m0, m1, m2, m3], false, 1.2 * scale, C_BLACK, 1.0);
                }
            }
            KIND_GREEN => {
                // Rosy cheeks
                let cl = xf.apply(-12.5, 3.0);
                let cr = xf.apply(12.5, 3.0);
                s.disc(cl.0, cl.1, 2.5 * scale, C_CHEEK, 0.7);
                s.disc(cr.0, cr.1, 2.5 * scale, C_CHEEK, 0.7);

                if self.s.phase == PHASE_FAILED {
                    // Sad/panicked face when a green block falls
                    let m0 = xf.apply(-6.5, 10.0);
                    let m1 = xf.apply(0.0, 6.5);
                    let m2 = xf.apply(6.5, 10.0);
                    s.polyline(&[m0, m1, m2], false, 1.2 * scale, C_BLACK, 1.0);
                } else if panicked {
                    // Worried 'O' mouth while falling fast
                    let mc = xf.apply(0.0, 7.5);
                    s.ellipse(mc.0, mc.1, 3.8 * scale, 4.8 * scale, C_BLACK, 1.0);
                } else if self.s.phase == PHASE_CLEAR || self.s.phase == PHASE_WON {
                    // Big celebratory grin
                    let pts = [xf.apply(-8.5, 4.0), xf.apply(8.5, 4.0), xf.apply(5.0, 10.5), xf.apply(-5.0, 10.5)];
                    s.poly(&pts, C_BLACK, 1.0);
                } else {
                    // Happy smile (`face.as`)
                    let m0 = xf.apply(-7.5, 5.0);
                    let m1 = xf.apply(-3.5, 8.8);
                    let m2 = xf.apply(3.5, 8.8);
                    let m3 = xf.apply(7.5, 5.0);
                    s.polyline(&[m0, m1, m2, m3], false, 1.2 * scale, C_BLACK, 1.0);
                }
            }
            _ => {
                // Cool / stoic Blue face
                let l0 = xf.apply(-11.5, -8.5);
                let l1 = xf.apply(-3.5, -8.5);
                let r0 = xf.apply(3.5, -8.5);
                let r1 = xf.apply(11.5, -8.5);
                s.line(l0.0, l0.1, l1.0, l1.1, 1.1 * scale, C_BLACK, 0.9);
                s.line(r0.0, r0.1, r1.0, r1.1, 1.1 * scale, C_BLACK, 0.9);

                if alert {
                    let mc = xf.apply(0.0, 7.2);
                    s.disc(mc.0, mc.1, 2.8 * scale, C_BLACK, 1.0);
                } else {
                    let m0 = xf.apply(-5.5, 7.0);
                    let m1 = xf.apply(5.5, 7.0);
                    s.line(m0.0, m0.1, m1.0, m1.1, 1.15 * scale, C_BLACK, 1.0);
                }
            }
        }
    }

    fn draw_cursor(&self, s: &mut Screen) {
        if self.s.cursor_visible == 0 || self.s.phase != PHASE_PLAY || self.s.over != 0 {
            return;
        }
        let (cx, cy) = (self.s.cursor_x, self.s.cursor_y);
        s.ring(cx, cy, 10.0, 1.6, C_CURSOR, 0.92);
        s.ring(cx, cy, 11.4, 0.7, C_BLACK, 0.55);
        s.line(cx - 14.0, cy, cx - 6.0, cy, 1.2, C_BLACK, 0.75);
        s.line(cx + 6.0, cy, cx + 14.0, cy, 1.2, C_BLACK, 0.75);
        s.line(cx, cy - 14.0, cx, cy - 6.0, 1.2, C_BLACK, 0.75);
        s.line(cx, cy + 6.0, cx, cy + 14.0, 1.2, C_BLACK, 0.75);
        s.disc(cx, cy, 2.0, C_CURSOR, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let def = &LEVELS[self.s.level.clamp(0, NUM_LEVELS - 1) as usize];
        let red_left = self.red_remaining();
        let removed_total = self.s.total_removed + self.s.level_removed;

        // Top HUD bar
        s.rect(8.0, 6.0, 536.0, 28.0, 7.0, C_HUD_BG, 0.90);
        s.rect_outline(8.0, 6.0, 536.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.9);

        let lvl_str = format!("LEVEL {}/{}", self.s.level + 1, NUM_LEVELS);
        let red_str = format!("RED LEFT {}", red_left);
        let rem_str = format!("REMOVED {}", removed_total);
        let par_str = format!("CLICKS {}/{}", self.s.level_clicks, def.par);

        s.text(&lvl_str, 18.0, 20.0, 11.0, C_WHITE, 1.0);
        s.text(&red_str, 118.0, 20.0, 10.5, C_RED_LIGHT, 1.0);
        s.text(&rem_str, 226.0, 20.0, 10.5, C_GREEN_LIGHT, 1.0);
        s.text(&par_str, 342.0, 20.0, 10.0, C_GOLD, 1.0);
        s.text_r(def.title, 534.0, 20.0, 9.5, C_BG_SHAPE, 0.95);

        let row = Self::controls_row();
        row.draw(
            s,
            self.hover_icon,
            |ic| ic != Icon::Undo || (self.s.phase == PHASE_PLAY && self.s.undo_len > 0),
            HUD_RIGHT,
        );

        // Settle check bar (`checking_mc` in bottom-left when all red blocks are gone)
        if self.s.phase == PHASE_PLAY && red_left == 0 && self.s.settle_ms > 0 {
            let prog = (self.s.settle_ms as f32 / SETTLE_DURATION_MS as f32).clamp(0.0, 1.0);
            s.rect(12.0, STAGE_H - 36.0, 168.0, 24.0, 6.0, C_HUD_BG, 0.88);
            s.rect_outline(12.0, STAGE_H - 36.0, 168.0, 24.0, 6.0, 0.8, C_GREEN_FILL, 0.85);
            s.text("CHECKING...", 22.0, STAGE_H - 24.0, 9.5, C_GREEN_LIGHT, 1.0);
            s.rect(104.0, STAGE_H - 28.0, 66.0, 8.0, 3.0, C_BLACK, 0.6);
            if prog > 0.02 {
                s.rect(104.0, STAGE_H - 28.0, 66.0 * prog, 8.0, 3.0, C_GREEN_LIGHT, 0.95);
            }
        }

        // Phase banners
        match self.s.phase {
            PHASE_FAILED => {
                s.rect(190.0, 44.0, 260.0, 34.0, 8.0, C_HUD_BG, 0.92);
                s.rect_outline(190.0, 44.0, 260.0, 34.0, 8.0, 1.2, C_RED_FILL, 0.95);
                s.text_c("GREEN FELL! TRY AGAIN", 320.0, 61.0, 12.0, C_RED_LIGHT, 1.0);
            }
            PHASE_CLEAR => {
                s.rect(190.0, 44.0, 260.0, 34.0, 8.0, C_HUD_BG, 0.92);
                s.rect_outline(190.0, 44.0, 260.0, 34.0, 8.0, 1.2, C_GREEN_LIGHT, 0.95);
                s.text_c("LEVEL CLEARED!", 320.0, 61.0, 12.5, C_GREEN_LIGHT, 1.0);
            }
            PHASE_WON => {
                s.rect(155.0, 44.0, 330.0, 38.0, 8.0, C_HUD_BG, 0.92);
                s.rect_outline(155.0, 44.0, 330.0, 38.0, 8.0, 1.2, C_GOLD, 0.95);
                s.text_c("ALL 12 LEVELS CLEARED!", 320.0, 63.0, 13.0, C_GOLD, 1.0);
            }
            _ => {}
        }

        // Portrait headroom framing & legend on tall screens
        if vy1 > STAGE_H + 36.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_STAGE_BORDER, 0.55);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 68.0, 9.0, C_HUD_BG, 0.90);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 68.0, 9.0, 0.9, C_HUD_LINE, 0.85);
            s.text_c(
                "TAP RED OR BLUE TO POP  •  KEEP GREEN ON SCREEN",
                STAGE_W * 0.5,
                STAGE_H + 38.0,
                10.5,
                C_WHITE,
                0.95,
            );
            let sub =
                format!("DARK RED: PUSH OFF   •   SCORE {}   •   TIME {}", self.s.score, wg::clock(self.s.elapsed_ms));
            s.text_c(&sub, STAGE_W * 0.5, STAGE_H + 62.0, 9.5, C_GOLD, 0.95);
        }
        if vy0 < -36.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_STAGE_BORDER, 0.55);
            s.text_c("RED REMOVER", STAGE_W * 0.5, -20.0, 14.0, C_RED_FILL, 0.95);
        }
    }
}

impl Game for RedRemover {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[NUM_LEVELS];

    fn new() -> Self {
        let mut g = RedRemover {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            blink_phase: 0.0,
            hover_icon: None,
            hover_body: None,
            ptr_x: STAGE_W * 0.5,
            ptr_y: STAGE_H * 0.5,
            ptr_inside: false,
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
        let start_lvl = self.s.opt[0].clamp(0, NUM_LEVELS - 1);
        let best = self.s.best;
        self.s = Save {
            version: SAVE_VERSION,
            opt: [start_lvl],
            rng: Rng::new(seed),
            best,
            level: start_lvl,
            reached: start_lvl,
            ..Save::default()
        };
        self.load_level(start_lvl);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.blink_phase = 0.0;
        self.hover_icon = None;
        self.hover_body = None;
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
        self.blink_phase = (self.blink_phase + dt_s * 2.4) % TAU;

        if self.s.over != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 {
                    wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER
                } else {
                    wg::EV_GAMEOVER | wg::EV_LOSE
                };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        match self.s.phase {
            PHASE_CLEAR => {
                self.s.phase_ms -= dt_ms;
                if self.s.phase_ms <= 0 || (input.pressed & wg::A) != 0 {
                    let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                    self.load_level(next_lvl);
                    return wg::EV_BLIP;
                }
                return 0;
            }
            PHASE_FAILED => {
                self.s.phase_ms -= dt_ms;
                if self.s.phase_ms <= 0 || (input.pressed & wg::A) != 0 {
                    let cur = self.s.level;
                    self.load_level(cur);
                }
                return 0;
            }
            PHASE_WON => return 0,
            _ => {}
        }

        let mut events = 0u32;

        // Undo via pad B
        if (input.pressed & wg::B) != 0 && self.undo() {
            events |= wg::EV_BLIP;
        }

        // Cursor movement via DIRS + click via A
        let dirs = input.held & wg::DIRS;
        if dirs != 0 {
            self.s.cursor_visible = 1;
            let mut dx = 0.0f32;
            let mut dy = 0.0f32;
            if (dirs & wg::LEFT) != 0 {
                dx -= 1.0;
            }
            if (dirs & wg::RIGHT) != 0 {
                dx += 1.0;
            }
            if (dirs & wg::UP) != 0 {
                dy -= 1.0;
            }
            if (dirs & wg::DOWN) != 0 {
                dy += 1.0;
            }
            let len = dx.hypot(dy).max(1.0);
            self.s.cursor_x = (self.s.cursor_x + (dx / len) * CURSOR_SPEED * dt_s).clamp(12.0, STAGE_W - 12.0);
            self.s.cursor_y = (self.s.cursor_y + (dy / len) * CURSOR_SPEED * dt_s).clamp(40.0, STAGE_H - 12.0);
        }

        if (input.pressed & wg::A) != 0 {
            self.s.cursor_visible = 1;
            events |= self.try_click_at(self.s.cursor_x, self.s.cursor_y, false);
        }

        self.s.level_ms = self.s.level_ms.saturating_add(dt_ms);

        // Physics simulation
        let (green_fell, gx, gy) = self.step_physics(dt_ms);
        if green_fell {
            self.s.level_fails = self.s.level_fails.saturating_add(1);
            self.s.total_fails = self.s.total_fails.saturating_add(1);
            self.s.phase = PHASE_FAILED;
            self.s.phase_ms = FAIL_DURATION_MS;
            self.s.settle_ms = 0;
            self.s.green_settle_ms = 0;
            self.shake.trigger(8.0, 380);
            self.fx.burst(&mut self.s.rng, gx, gy, 20, 150.0, 4.4, 520, C_GREEN_FILL, 80.0);
            self.fx.emit(gx, gy, 0.0, 0.0, 0.0, 0.0, 4.0, 34.0, C_RED_FILL, 0.9, 300, true);
            self.popups.push(
                "GREEN FELL!",
                gx.clamp(80.0, STAGE_W - 80.0),
                (gy - 22.0).max(60.0),
                14.0,
                C_RED_FILL,
                900,
            );
            return events | wg::EV_LOSE;
        }

        // Refresh pointer hover after physics step
        if self.ptr_inside && self.hover_icon.is_none() {
            self.hover_body = self.hit_body_at(self.ptr_x, self.ptr_y, false);
        } else {
            self.hover_body = None;
        }

        // Win settle check when ALL Red (and Dark Red) shapes are gone
        if self.red_remaining() == 0 {
            let count = (self.s.body_count as usize).min(MAX_BODIES);
            let mut all_stable = true;
            let mut greens_stable = true;
            for b in &self.s.bodies[..count] {
                if b.active == 0 || b.is_static != 0 {
                    continue;
                }
                let spd = b.vx.hypot(b.vy);
                if spd >= SETTLE_SPEED || b.omega.abs() >= SETTLE_OMEGA {
                    all_stable = false;
                    if b.kind == KIND_GREEN {
                        greens_stable = false;
                    }
                }
            }
            if self.s.level_ms >= SETTLE_MIN_LEVEL_MS {
                if all_stable {
                    self.s.settle_ms = self.s.settle_ms.saturating_add(dt_ms);
                } else {
                    self.s.settle_ms = 0;
                }
                if greens_stable {
                    self.s.green_settle_ms = self.s.green_settle_ms.saturating_add(dt_ms);
                } else {
                    self.s.green_settle_ms = 0;
                }
                if self.s.settle_ms >= SETTLE_DURATION_MS || self.s.green_settle_ms >= SETTLE_TIMEOUT_MS {
                    events |= self.complete_level();
                }
            }
        } else {
            self.s.settle_ms = 0;
            self.s.green_settle_ms = 0;
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.ptr_inside = p.inside;
        if p.inside {
            self.ptr_x = p.x;
            self.ptr_y = p.y;
        }
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_body = if p.inside && self.hover_icon.is_none() && self.s.phase == PHASE_PLAY {
            self.hit_body_at(p.x, p.y, p.touch)
        } else {
            None
        };

        if (p.pressed & wg::M_LEFT) == 0 {
            return 0;
        }

        if let Some(icon) = self.hover_icon {
            return match icon {
                Icon::Restart => self.restart_action(),
                Icon::Undo => {
                    if self.undo() {
                        wg::EV_BLIP
                    } else {
                        0
                    }
                }
                _ => 0,
            };
        }

        if self.s.over != 0 {
            return 0;
        }

        match self.s.phase {
            PHASE_CLEAR => {
                let next_lvl = (self.s.level + 1).clamp(0, NUM_LEVELS - 1);
                self.load_level(next_lvl);
                wg::EV_BLIP
            }
            PHASE_FAILED => {
                let cur = self.s.level;
                self.load_level(cur);
                wg::EV_BLIP
            }
            PHASE_PLAY if p.inside => {
                self.s.cursor_visible = 0;
                self.s.cursor_x = p.x.clamp(12.0, STAGE_W - 12.0);
                self.s.cursor_y = p.y.clamp(40.0, STAGE_H - 12.0);
                self.try_click_at(p.x, p.y, p.touch)
            }
            _ => 0,
        }
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart_action();
            return true;
        }
        if matches!(code, 8 | 127) || matches!(char::from_u32(code as u32), Some('u' | 'U' | 'z' | 'Z')) {
            return self.undo();
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.level.clamp(0, NUM_LEVELS - 1) as u32) + 1;
        s.background(bg_key, |s| {
            self.draw_background(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            let count = (self.s.body_count as usize).min(MAX_BODIES);
            // Draw static terrain first, then dynamic bodies on top
            for pass in 0..2 {
                for i in 0..count {
                    let b = self.s.bodies[i];
                    if b.active == 0 {
                        continue;
                    }
                    if (pass == 0) == (b.is_static != 0) {
                        let hovered = self.hover_body == Some(i)
                            || (self.s.cursor_visible != 0
                                && self.hover_body.is_none()
                                && body_contains_point(&b, self.s.cursor_x, self.s.cursor_y, 0.0));
                        self.draw_body(s, i, hovered);
                    }
                }
            }
            self.draw_cursor(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.over == 0 || self.fx.busy() || self.shake.busy() || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_ic = match self.hover_icon {
            Some(Icon::Undo) => 1u8,
            Some(Icon::Restart) => 2u8,
            _ => 0u8,
        };
        let hov_b = self.hover_body.map_or(255u8, |v| v as u8);
        h = hash(h, &[hov_ic, hov_b]);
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

    fn reached(&self) -> i32 {
        self.s.reached.clamp(0, NUM_LEVELS - 1)
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared >= 0 && self.s.last_cleared < NUM_LEVELS {
            Some((self.s.last_cleared, self.s.last_level_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => (self.s.total_removed + self.s.level_removed) as i32,
            1 => self.s.level + 1,
            2 => self.s.elapsed_ms,
            _ => -1,
        }
    }

    fn loaded(&mut self) -> bool {
        if self.s.version != SAVE_VERSION {
            return false;
        }
        if !(0..NUM_LEVELS).contains(&self.s.opt[0])
            || !(0..NUM_LEVELS).contains(&self.s.level)
            || !(self.s.level..NUM_LEVELS).contains(&self.s.reached)
            || !(-1..NUM_LEVELS).contains(&self.s.last_cleared)
        {
            return false;
        }
        if self.s.phase > PHASE_WON
            || self.s.over > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.over == 0)
            || self.s.elapsed_ms < 0
            || self.s.level_ms < 0
            || self.s.settle_ms < 0
            || self.s.settle_ms > 20_000
            || self.s.green_settle_ms < 0
            || self.s.green_settle_ms > 20_000
            || self.s.phase_ms < 0
            || self.s.phase_ms > 5_000
            || self.s.body_count as usize > MAX_BODIES
            || self.s.cursor_visible > 1
            || self.s.undo_head as usize >= MAX_UNDO
            || self.s.undo_len as usize > MAX_UNDO
        {
            return false;
        }
        if !self.s.cursor_x.is_finite()
            || !self.s.cursor_y.is_finite()
            || !(-50.0..=STAGE_W + 50.0).contains(&self.s.cursor_x)
            || !(-50.0..=STAGE_H + 50.0).contains(&self.s.cursor_y)
        {
            return false;
        }

        let validate_body = |b: &Body| -> bool {
            let floats = [b.x, b.y, b.vx, b.vy, b.angle, b.omega, b.hw, b.hh, b.gx, b.gy, b.inv_mass, b.inv_inertia];
            if floats.iter().any(|v| !v.is_finite()) {
                return false;
            }
            if b.active > 1
                || b.shape > SHAPE_CIRCLE
                || b.kind > KIND_GREY
                || b.clickable > 1
                || b.grav_dir > GRAV_RIGHT
                || b.is_static > 1
            {
                return false;
            }
            if b.active != 0 {
                if !(2.0..=400.0).contains(&b.hw)
                    || !(2.0..=400.0).contains(&b.hh)
                    || !(-400.0..=STAGE_W + 400.0).contains(&b.x)
                    || !(-400.0..=STAGE_H + 400.0).contains(&b.y)
                    || b.inv_mass < 0.0
                    || b.inv_inertia < 0.0
                {
                    return false;
                }
            }
            true
        };

        for b in &self.s.bodies[..self.s.body_count as usize] {
            if !validate_body(b) {
                return false;
            }
        }
        for i in 0..self.s.undo_len as usize {
            let idx = (self.s.undo_head as usize + MAX_UNDO - 1 - i) % MAX_UNDO;
            let snap = &self.s.undo[idx];
            if snap.body_count as usize > MAX_BODIES {
                return false;
            }
            for b in &snap.bodies[..snap.body_count as usize] {
                if !validate_body(b) {
                    return false;
                }
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_body = None;
        self.ptr_inside = false;
        true
    }
}

wg::game!(RedRemover);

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

    fn plan_to_screen(px: f32, py: f32) -> (i32, i32) {
        let sc = &WG_GAME.get().screen;
        ((sc.ox + px * sc.k).round() as i32, (sc.oy + py * sc.k).round() as i32)
    }

    fn click_plan(px: f32, py: f32) -> i32 {
        let (sx, sy) = plan_to_screen(px, py);
        wg_mouse(sx, sy, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(sx, sy, 0);
        ev
    }

    #[test]
    fn init_and_twelve_level_picker() {
        let _g = lock_wg();
        assert!(core::mem::size_of::<Save>() < 256 * 1024);

        for lvl in 0..NUM_LEVELS {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(10 + lvl as u32);
            wg_resize(800, 600);
            assert_eq!(wg_reached(), lvl);
            assert_eq!(wg_cleared(), -1);
            assert_eq!(wg_level_score(), 0);
            assert_eq!(wg_over(), 0);
            assert_eq!(wg_won(), 0);
            assert_eq!(wg_score(), 0);
            assert_eq!(wg_stat(0), 0);
            assert_eq!(wg_stat(1), lvl + 1);
            assert_eq!(wg_stat(2), 0);
            assert_eq!(wg_stat(3), -1);
        }
    }

    #[test]
    fn level1_click_and_rigid_body_settling() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);

        // Let Level 1 rest for 0.5s with no clicks; all 9 red blocks should stay on screen
        for _ in 0..10 {
            assert_eq!(wg_frame(0, 50), 0);
        }
        assert_eq!(WG_GAME.get().game.red_remaining(), 9);
        assert_eq!(wg_stat(0), 0);

        // Click the 2 floating red squares + the bottom red platform (par=3)
        let ev1 = click_plan(532.0, 340.0);
        assert_ne!(ev1 & wg::EV_BLIP as i32, 0);
        let ev2 = click_plan(86.0, 346.0);
        assert_ne!(ev2 & wg::EV_BLIP as i32, 0);
        let ev3 = click_plan(319.0, 403.0);
        assert_ne!(ev3 & wg::EV_BLIP as i32, 0);

        // The 6 stacked red blocks fall off-screen and Level 1 clears with EV_LEVEL
        let mut clear_ev = 0;
        for _ in 0..120 {
            let ev = wg_frame(0, 50);
            if ev != 0 {
                clear_ev = ev;
                break;
            }
        }
        assert_eq!(clear_ev, wg::EV_LEVEL as i32);
        assert_eq!(wg_cleared(), 0);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_stat(0), 9);
        assert_eq!(wg_reached(), 1);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Advance past celebration into Level 2
        for _ in 0..25 {
            wg_frame(0, 50);
        }
        assert_eq!(wg_stat(1), 2);
    }

    #[test]
    fn green_fall_emits_lose_and_auto_retries() {
        let _g = lock_wg();
        // Level 3 (`Tutorial: Green Shapes`): clicking green must NOT remove it,
        // and clicking the green support isn't allowed; on Level 5 (`Move Over`),
        // clicking the top support (272, 128) & beam (272, 198) drops Green off-screen!
        assert_eq!(wg_option(0, 4), 4);
        wg_init(7);
        wg_resize(800, 600);

        // Clicking Green block (272, 89) must emit EV_HIT, NOT remove it
        let ev_hit = click_plan(272.0, 89.0);
        assert_ne!(ev_hit & wg::EV_HIT as i32, 0);
        assert_eq!(WG_GAME.get().game.s.bodies[11].active, 1);

        // Click the small platform under Green (272, 128) AND the beam (272, 198) so Green falls off-screen
        click_plan(272.0, 128.0);
        click_plan(272.0, 198.0);

        let mut lose_hits = 0;
        for _ in 0..120 {
            let ev = wg_frame(0, 50);
            if (ev & wg::EV_LOSE as i32) != 0 {
                lose_hits += 1;
                assert_eq!(ev & wg::EV_GAMEOVER as i32, 0);
            }
        }
        assert_eq!(lose_hits, 1, "expected exactly one EV_LOSE when Green fell");
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        // After auto-retry duration, Level 5 is reset and playable again
        assert_eq!(WG_GAME.get().game.s.phase, PHASE_PLAY);
        assert_eq!(WG_GAME.get().game.s.bodies[11].active, 1);
    }

    #[test]
    fn multi_gravity_levels_and_level12_win_once() {
        let _g = lock_wg();

        // Level 8 (`Rollin'`): circle rolls down 10-deg ramp; click (467, 152) stopper platform to catch it!
        assert_eq!(wg_option(0, 7), 7);
        wg_init(11);
        wg_resize(800, 600);
        click_plan(467.0, 152.0);
        let mut l8_ev = 0;
        for _ in 0..220 {
            let ev = wg_frame(0, 50);
            if ev != 0 {
                l8_ev = ev;
                break;
            }
        }
        assert_eq!(l8_ev, wg::EV_LEVEL as i32, "Level 8 Rollin' should clear when stopper catches green ball");

        // Level 11 (`Okay what?`): 4-way multi-gravity blocks around center (304, 248)
        assert_eq!(wg_option(0, 10), 10);
        wg_init(12);
        wg_resize(800, 600);
        click_plan(304.0, 248.0);
        let mut l11_ev = 0;
        for _ in 0..200 {
            let ev = wg_frame(0, 50);
            if ev != 0 {
                l11_ev = ev;
                break;
            }
        }
        assert_eq!(l11_ev, wg::EV_LEVEL as i32, "Level 11 Okay what? should clear on 1 click");

        // Level 12 (`Tutorial: Gravity`): click top (318, 232) & bottom (317, 342) blue supports
        assert_eq!(wg_option(0, 11), 11);
        wg_init(13);
        wg_resize(800, 600);
        click_plan(318.0, 232.0);
        click_plan(317.0, 342.0);

        let mut win_hits = 0;
        let expected_win = (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        for _ in 0..220 {
            let ev = wg_frame(0, 50);
            if ev != 0 {
                assert_eq!(ev, expected_win);
                win_hits += 1;
            }
        }
        assert_eq!(win_hits, 1, "Level 12 must emit EV_LEVEL | EV_WIN | EV_GAMEOVER once");
        assert_eq!(wg_cleared(), 11);
        assert!(wg_level_score() > 0);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);

        // Subsequent inputs must NOT re-emit gameover
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 50), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        click_plan(532.0, 340.0);
        for _ in 0..10 {
            wg_frame(0, 50);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_removed = wg_stat(0);
        let saved_lvl = wg_stat(1);
        let saved_time = wg_stat(2);
        assert_eq!(saved_removed, 1);
        assert_eq!(saved_lvl, 1);
        assert!(saved_time > 0);

        click_plan(86.0, 346.0);
        for _ in 0..10 {
            wg_frame(0, 50);
        }
        assert_ne!(wg_stat(0), saved_removed);
        assert_ne!(wg_stat(2), saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(0), saved_removed);
        assert_eq!(wg_stat(1), saved_lvl);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_cursor_undo_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 11), 11);
        wg_init(55);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Switch to Level 1 to test DIRS + A cursor click, Undo, Restart icon & R key
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Cursor starts on first clickable block (532, 340); pressing A pops it
        let ev_a = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_a & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 1);

        // Undo via B restores the removed block
        let ev_b = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_b & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 0);

        // Move cursor with DIRS, click via A, then restart with 'r' key
        wg_frame(wg::LEFT as i32, 50);
        assert!(WG_GAME.get().game.s.cursor_x < 532.0);
        click_plan(532.0, 340.0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_key('r' as i32), 1);
        wg_frame(0, 16);
        assert_eq!(wg_stat(0), 0);

        // Best score roundtrip & Restart icon click
        assert!(wg_best(500) >= 500);
        click_plan(532.0, 340.0);
        assert_eq!(wg_stat(0), 1);
        let ev_rst = click_plan(HUD_RIGHT - controls::R, HUD_BTN_Y);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 0);
        assert!(wg_best(-1) >= 500);
    }

    #[test]
    fn all_twelve_levels_stay_stable_at_rest() {
        let _g = lock_wg();
        // Levels 1..=7 and 9..=12 start balanced with no Green blocks falling on their own
        for lvl in 0..NUM_LEVELS {
            if lvl == 7 {
                continue; // Level 8 Rollin' intentionally starts rolling down the ramp immediately
            }
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(100 + lvl as u32);
            wg_resize(800, 600);
            for _ in 0..40 {
                let ev = wg_frame(0, 50);
                assert_eq!(ev & wg::EV_LOSE as i32, 0, "Level {} lost unexpectedly at rest", lvl + 1);
                assert_eq!(ev & wg::EV_LEVEL as i32, 0, "Level {} cleared without input", lvl + 1);
            }
        }
    }

    #[test]
    fn remaining_levels_solve_with_authentic_physics() {
        let _g = lock_wg();

        let solve_clicks = |lvl: i32, clicks: &[(f32, f32)]| -> i32 {
            assert_eq!(wg_option(0, lvl), lvl);
            wg_init(200 + lvl as u32);
            wg_resize(800, 600);
            for &(x, y) in clicks {
                click_plan(x, y);
            }
            for _ in 0..240 {
                let ev = wg_frame(0, 50);
                assert_eq!(ev & wg::EV_LOSE as i32, 0, "Level {} failed unexpectedly", lvl + 1);
                if (ev & wg::EV_LEVEL as i32) != 0 {
                    return ev;
                }
            }
            0
        };

        // L2: Tutorial: Dark Red Shapes (3 red platforms)
        assert_ne!(solve_clicks(1, &[(320.0, 430.0), (149.0, 428.0), (487.0, 428.0)]) & wg::EV_LEVEL as i32, 0);
        // L3: Tutorial: Green Shapes (3 red blocks)
        assert_ne!(solve_clicks(2, &[(320.0, 355.0), (421.0, 354.0), (220.0, 354.0)]) & wg::EV_LEVEL as i32, 0);
        // L6: Tutorial: Blue Shapes (1 left blue support dumps dark reds)
        assert_ne!(solve_clicks(5, &[(130.0, 416.0)]) & wg::EV_LEVEL as i32, 0);
        // L7: Together now (2 red blocks + middle blue beam)
        assert_ne!(solve_clicks(6, &[(178.0, 328.0), (463.0, 326.0), (308.0, 338.0)]) & wg::EV_LEVEL as i32, 0);
        // L9: Level 9 (click lower beam 304,334 so Greens land on pillars & middle opens, then top 301,192)
        assert_ne!(solve_clicks(8, &[(304.0, 334.0), (301.0, 192.0)]) & wg::EV_LEVEL as i32, 0);
        // L10: Ti. (click upper beam 253,299 and lower beam 444,380; Greens land on static pedestals)
        assert_ne!(solve_clicks(9, &[(253.0, 299.0), (444.0, 380.0)]) & wg::EV_LEVEL as i32, 0);

        // L4: Tiimmbbeerr! (click right support to tip tower onto green catcher, then clear remaining reds)
        assert_eq!(wg_option(0, 3), 3);
        wg_init(203);
        wg_resize(800, 600);
        click_plan(186.0, 404.0);
        for _ in 0..45 {
            assert_eq!(wg_frame(0, 50) & wg::EV_LOSE as i32, 0, "L4 Green fell during timber!");
        }
        let rem_l4: Vec<(f32, f32)> = {
            let g = &WG_GAME.get().game;
            g.s.bodies[..g.s.body_count as usize]
                .iter()
                .filter(|b| b.active != 0 && b.kind == KIND_RED && b.clickable != 0)
                .map(|b| (b.x, b.y))
                .collect()
        };
        for (rx, ry) in rem_l4 {
            click_plan(rx, ry);
        }
        let mut l4_ev = 0;
        for _ in 0..120 {
            let ev = wg_frame(0, 50);
            assert_eq!(ev & wg::EV_LOSE as i32, 0);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                l4_ev = ev;
                break;
            }
        }
        assert_ne!(l4_ev & wg::EV_LEVEL as i32, 0, "Level 4 Tiimmbbeerr! should clear");

        // L5: Move Over (remove right leg so beam tilts right onto catcher, drop Green, wait for Green to land, clear reds)
        assert_eq!(wg_option(0, 4), 4);
        wg_init(204);
        wg_resize(800, 600);
        click_plan(395.0, 236.0);
        click_plan(395.0, 288.0);
        click_plan(395.0, 340.0);
        for _ in 0..24 {
            assert_eq!(wg_frame(0, 50) & wg::EV_LOSE as i32, 0);
        }
        click_plan(272.0, 128.0);
        for _ in 0..60 {
            let ev = wg_frame(0, 50);
            assert_eq!(ev & wg::EV_LOSE as i32, 0, "L5 Green fell off ramp!");
        }
        let rem_l5: Vec<(f32, f32)> = {
            let g = &WG_GAME.get().game;
            g.s.bodies[..g.s.body_count as usize]
                .iter()
                .filter(|b| b.active != 0 && b.kind == KIND_RED && b.clickable != 0)
                .map(|b| (b.x, b.y))
                .collect()
        };
        for (rx, ry) in rem_l5 {
            click_plan(rx, ry);
        }
        let mut l5_ev = 0;
        for _ in 0..120 {
            let ev = wg_frame(0, 50);
            assert_eq!(ev & wg::EV_LOSE as i32, 0);
            if (ev & wg::EV_LEVEL as i32) != 0 {
                l5_ev = ev;
                break;
            }
        }
        assert_ne!(l5_ev & wg::EV_LEVEL as i32, 0, "Level 5 Move Over should clear");
    }
}
