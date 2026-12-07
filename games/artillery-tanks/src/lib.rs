//! Tanks — native `wasmgame-wg` artillery port decoded from `tanks.swf`
//! (`flash/decoded/artillery-tanks/meta.json`, stage `550x400` @ 25 fps).
//!
//! Decoded ActionScript references and authentic gameplay constants:
//! - `meta.json`: stage `550.0 x 400.0` at `25.0` fps, bg `#000099`, frame labels
//!   `vytv_ter` & `hra`.
//! - `scripts/scripts/frame_2/DoAction.as`: weapon arsenal (`bmissile` Small
//!   missile, `bnuke`/`nuke` Atom bomb, `mirv` Shower split, `broller`/`roller`
//!   Rolling ball), base `energy = 100`, `fuel = 500`, `power = 50`.
//! - `scripts/scripts/frame_4/PlaceObject2_401_10/CLIPACTIONRECORD onClipEvent(load).as`
//!   & `enterFrame.as`: three landscapes (`krajina = 1..=3` Snowy Peaks, Green
//!   Hills, Desert Dunes), sinusoidal heightmaps (`Math.sin(PI / n3 * i) *
//!   Math.cos(PI / n4 * i)`), wind strengths & `vitrchange` (`16`, `12`, `6`).
//! - `scripts/scripts/frame_5/DoAction.as`: tank spacing across `550` px width,
//!   `nextplayer()` wind shift (`vitr += -random(vitrchange) + vitrchange / 2`).
//! - `scripts/scripts/DefineSprite_31_tank/frame_1/DoAction.as` & `frame_2/DoAction.as`:
//!   turret `rotace` (`0..=180` deg), `power` (`1..=100`), fuel-limited driving,
//!   hill climbing & gravity settling, `damage()` scoring (`damag * 100`, kill `+5000`).
//! - `scripts/scripts/DefineSprite_69_bmissile_g` & `DefineSprite_68`, `DefineSprite_37`
//!   (`nuke`), `DefineSprite_44`/`45_mirv_g`, `DefineSprite_61`/`63_broller_g`:
//!   ballistic kinematics (`g = 9.81`, `t += 0.1` @ 25 fps, `vox += vitr / 600`),
//!   cosine/parabolic crater carving `bum()`, splash falloff, mid-air MIRV split,
//!   and downhill terrain-rolling ball detonation.
//! - `scripts/scripts/DefineSprite_22_ai_normal` & `DefineSprite_25_ai_hard`:
//!   progressive shot refinement and difficulty-scaled accuracy.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rect, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4154_4B01;
const FLASH_FPS: f32 = 25.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const TERRAIN_N: usize = 140;
const DX: f32 = STAGE_W / (TERRAIN_N - 1) as f32;
const TERRAIN_MIN_Y: f32 = 122.0;
const TERRAIN_MAX_Y: f32 = 388.0;

const MAX_ROUNDS: u32 = 3;
const NUM_WEAPONS: usize = 4;
const MAX_PROJS: usize = 4;
const MAX_CRATERS: usize = 24;
const MAX_PROPS: usize = 10;

const PHASE_PLAYER_AIM: u32 = 0;
const PHASE_PROJECTILE_FLIGHT: u32 = 1;
const PHASE_SETTLE: u32 = 2;
const PHASE_CPU_THINK: u32 = 3;
const PHASE_ROUND_CLEAR: u32 = 4;
const PHASE_ENDED: u32 = 5;

const WEAPON_SHELL: u32 = 0;
const WEAPON_BERTHA: u32 = 1;
const WEAPON_SPLIT: u32 = 2;
const WEAPON_ROLLER: u32 = 3;

const PROJ_BALLISTIC: u32 = 0;
const PROJ_ROLLING: u32 = 1;

const DRAG_NONE: u32 = 0;
const DRAG_ANGLE: u32 = 1;
const DRAG_POWER: u32 = 2;
const DRAG_AIM: u32 = 3;

const GRAVITY_FLASH: f32 = 9.81;
const TANK_GRAVITY: f32 = 280.0;
const TURN_FUEL: f32 = 100.0;
const DRIVE_SPEED: f32 = 54.0;
const FUEL_BURN_RATE: f32 = 26.0;
const AIM_DEG_PER_SEC: f32 = 62.0;
const ROLL_SPEED: f32 = 108.0;
const TANK_HIT_R: f32 = 11.5;

const HUD_RIGHT: f32 = STAGE_W - 8.0;
const HUD_BTN_Y: f32 = 17.5;
const HUD_BOTTOM: f32 = 63.0;

// HUD layout rectangles (plan units)
const ANG_DEC_RECT: (f32, f32, f32, f32) = (8.0, 34.0, 18.0, 24.0);
const ANG_TRACK_RECT: (f32, f32, f32, f32) = (28.0, 34.0, 96.0, 24.0);
const ANG_INC_RECT: (f32, f32, f32, f32) = (126.0, 34.0, 18.0, 24.0);

const PWR_DEC_RECT: (f32, f32, f32, f32) = (150.0, 34.0, 18.0, 24.0);
const PWR_TRACK_RECT: (f32, f32, f32, f32) = (170.0, 34.0, 102.0, 24.0);
const PWR_INC_RECT: (f32, f32, f32, f32) = (274.0, 34.0, 18.0, 24.0);

const WEP_X0: f32 = 298.0;
const WEP_Y: f32 = 34.0;
const WEP_W: f32 = 40.0;
const WEP_GAP: f32 = 2.0;
const WEP_H: f32 = 24.0;

const FIRE_BTN_RECT: (f32, f32, f32, f32) = (470.0, 34.0, 72.0, 24.0);

// Palette anchored to `flash/decoded/artillery-tanks/meta.json`
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x000000);
const C_YELLOW: u32 = hex(0xffff00);
const C_GOLD: u32 = hex(0xffcc00);
const C_ORANGE: u32 = hex(0xff8818);
const C_RED: u32 = hex(0xff2a2a);
const C_CYAN: u32 = hex(0x46e4ff);
const C_HUD_BG: u32 = hex(0x0c1324);
const C_HUD_PANEL: u32 = hex(0x16223c);
const C_HUD_BORDER: u32 = hex(0x3a5a8c);
const C_HUD_ACTIVE: u32 = hex(0x6eb8ff);

const C_PLAYER_MAIN: u32 = hex(0x3578d4);
const C_PLAYER_DARK: u32 = hex(0x1e447d);
const C_PLAYER_LITE: u32 = hex(0x8bc8ff);
const C_CPU_MAIN: u32 = hex(0xd43838);
const C_CPU_DARK: u32 = hex(0x781b1b);
const C_CPU_LITE: u32 = hex(0xff9494);
const C_TREAD: u32 = hex(0x232730);
const C_TREAD_RIM: u32 = hex(0x6e788a);
const C_GUNMETAL: u32 = hex(0x474f5e);
const C_SMOKE: u32 = hex(0xb8c2d4);
const C_CHAR: u32 = hex(0x1e1814);

struct WeaponSpec {
    short: &'static str,
    name: &'static str,
    blast_r: f32,
    crater_depth: f32,
    max_dmg: i32,
    color: u32,
}

const WEAPONS: [WeaponSpec; NUM_WEAPONS] = [
    WeaponSpec { short: "SHL", name: "Shell", blast_r: 22.0, crater_depth: 15.0, max_dmg: 28, color: hex(0xffe066) },
    WeaponSpec {
        short: "BRT",
        name: "Big Bertha",
        blast_r: 42.0,
        crater_depth: 29.0,
        max_dmg: 52,
        color: hex(0xff4422),
    },
    WeaponSpec {
        short: "SPL",
        name: "Triple Split",
        blast_r: 18.0,
        crater_depth: 13.0,
        max_dmg: 21,
        color: hex(0x44e0ff),
    },
    WeaponSpec { short: "ROL", name: "Roller", blast_r: 28.0, crater_depth: 22.0, max_dmg: 35, color: hex(0xffaa33) },
];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct TankState {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub tilt: f32,
    pub angle_deg: f32,
    pub power: f32,
    pub fuel: f32,
    pub recoil: f32,
    pub wheel_phase: f32,
    pub hit_flash: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: u32,
    pub on_ground: u32,
}
unsafe impl Plain for TankState {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProjectileState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub roll_dist: f32,
    pub prev_y: f32,
    pub active: u32,
    pub mode: u32,
    pub weapon: u32,
    pub owner: u32,
    pub left_owner: u32,
    pub split_done: u32,
    pub roll_dir: i32,
}
unsafe impl Plain for ProjectileState {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CraterMark {
    pub x: f32,
    pub r: f32,
    pub active: u32,
}
unsafe impl Plain for CraterMark {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SceneryProp {
    pub x: f32,
    pub scale: f32,
    pub kind: u32,
    pub active: u32,
}
unsafe impl Plain for SceneryProp {}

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
    pub round: u32,
    pub theme: u32,
    pub turn: u32,
    pub total_damage: u32,
    pub shots_fired: u32,
    pub wins: u32,
    pub score: u32,
    pub weapon_idx: u32,
    pub cpu_weapon_idx: u32,
    pub cpu_shots_this_round: u32,
    pub wind: f32,
    pub wind_change: f32,
    pub max_wind: f32,
    pub phase_timer: f32,
    pub cpu_think_timer: f32,
    pub cpu_target_angle: f32,
    pub cpu_target_power: f32,
    pub cpu_target_x: f32,
    pub last_shot_x: f32,
    pub last_shot_y: f32,
    pub cloud_phase: f32,
    pub ammo: [u32; NUM_WEAPONS],
    pub cpu_ammo: [u32; NUM_WEAPONS],
    pub player: TankState,
    pub cpu: TankState,
    pub terrain: [f32; TERRAIN_N],
    pub craters: [CraterMark; MAX_CRATERS],
    pub props: [SceneryProp; MAX_PROPS],
    pub projs: [ProjectileState; MAX_PROPS_ALIGN],
}

const MAX_PROPS_ALIGN: usize = MAX_PROJS;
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
            phase: PHASE_PLAYER_AIM,
            won: 0,
            round: 1,
            theme: 0,
            turn: 0,
            total_damage: 0,
            shots_fired: 0,
            wins: 0,
            score: 0,
            weapon_idx: WEAPON_SHELL,
            cpu_weapon_idx: WEAPON_SHELL,
            cpu_shots_this_round: 0,
            wind: 0.0,
            wind_change: 12.0,
            max_wind: 40.0,
            phase_timer: 0.0,
            cpu_think_timer: 0.0,
            cpu_target_angle: 45.0,
            cpu_target_power: 50.0,
            cpu_target_x: 450.0,
            last_shot_x: 0.0,
            last_shot_y: 0.0,
            cloud_phase: 0.0,
            ammo: [999, 2, 3, 3],
            cpu_ammo: [999, 1, 2, 1],
            player: TankState::default(),
            cpu: TankState::default(),
            terrain: [300.0; TERRAIN_N],
            craters: [CraterMark::default(); MAX_CRATERS],
            props: [SceneryProp::default(); MAX_PROPS],
            projs: [ProjectileState::default(); MAX_PROJS],
        }
    }
}

pub struct ArtilleryTanks {
    s: Save,
    trails: [Trail<32>; MAX_PROJS],
    fx: Particles<160>,
    popups: Popups<10>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_weapon: Option<usize>,
    hover_fire: bool,
    drag_mode: u32,
    turn_pulse: f32,
}

impl Default for ArtilleryTanks {
    fn default() -> Self {
        Self::new()
    }
}

fn terrain_x(i: usize) -> f32 {
    i as f32 * DX
}

fn hit_rect(px: f32, py: f32, r: (f32, f32, f32, f32)) -> bool {
    Rect::new(r.0, r.1, r.2, r.3).contains(px, py)
}

fn barrel_dir(angle_deg: f32) -> (f32, f32) {
    let uhel = (180.0 - angle_deg).to_radians();
    (uhel.cos(), -uhel.sin())
}

impl ArtilleryTanks {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn weapon_rect(idx: usize) -> (f32, f32, f32, f32) {
        (WEP_X0 + idx as f32 * (WEP_W + WEP_GAP), WEP_Y, WEP_W, WEP_H)
    }

    fn is_hard(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn terrain_y_at(terrain: &[f32; TERRAIN_N], x: f32) -> f32 {
        let clamped = x.clamp(0.0, STAGE_W);
        let f = clamped / DX;
        let i0 = (f.floor() as usize).min(TERRAIN_N - 2);
        let t = (f - i0 as f32).clamp(0.0, 1.0);
        terrain[i0] + (terrain[i0 + 1] - terrain[i0]) * t
    }

    fn terrain_y(&self, x: f32) -> f32 {
        Self::terrain_y_at(&self.s.terrain, x)
    }

    fn terrain_slope(&self, x: f32) -> f32 {
        let yl = self.terrain_y(x - 10.0);
        let yr = self.terrain_y(x + 10.0);
        ((yr - yl) / 20.0).atan().clamp(-0.68, 0.68)
    }

    fn setup_round(&mut self, round: u32, heal_player: bool) {
        self.s.round = round.clamp(1, MAX_ROUNDS);
        self.s.theme = (self.s.round - 1) % 3;
        self.s.turn = 0;
        self.s.phase = PHASE_PLAYER_AIM;
        self.s.cpu_shots_this_round = 0;
        self.s.cpu_weapon_idx = WEAPON_SHELL;
        self.s.projs = [ProjectileState::default(); MAX_PROJS];
        self.s.craters = [CraterMark::default(); MAX_CRATERS];
        for tr in &mut self.trails {
            tr.reset();
        }
        self.drag_mode = DRAG_NONE;

        // Wind & terrain parameters anchored to Flash frame_4 krajina 1..3
        match self.s.theme {
            0 => {
                // Green Hills (krajina 2)
                self.s.wind_change = 12.0;
                self.s.max_wind = 42.0;
                let sign = if self.s.rng.range(0, 2) == 0 { -1.0 } else { 1.0 };
                self.s.wind = sign * (12.0 + self.s.rng.float() * 24.0);
            }
            1 => {
                // Desert Dunes (krajina 3)
                self.s.wind_change = 8.0;
                self.s.max_wind = 30.0;
                let sign = if self.s.rng.range(0, 2) == 0 { -1.0 } else { 1.0 };
                self.s.wind = sign * (6.0 + self.s.rng.float() * 18.0);
            }
            _ => {
                // Snowy Peaks (krajina 1)
                self.s.wind_change = 16.0;
                self.s.max_wind = 56.0;
                let sign = if self.s.rng.range(0, 2) == 0 { -1.0 } else { 1.0 };
                self.s.wind = sign * (18.0 + self.s.rng.float() * 32.0);
            }
        }

        // Generate sinusoidal terrain heightmap (`terrain: [f32; 140]`)
        let p1 = self.s.rng.float() * TAU;
        let p2 = self.s.rng.float() * TAU;
        let n3 = 130.0 + self.s.rng.float() * 160.0;
        let n4 = 110.0 + self.s.rng.float() * 150.0;
        let ridge_amp = match self.s.theme {
            0 => 48.0 + self.s.rng.float() * 18.0,
            1 => 40.0 + self.s.rng.float() * 22.0,
            _ => 68.0 + self.s.rng.float() * 22.0,
        };
        let base_y = match self.s.theme {
            0 => 282.0,
            1 => 288.0,
            _ => 272.0,
        };

        for i in 0..TERRAIN_N {
            let x = terrain_x(i);
            let u = x / STAGE_W;
            let wave1 = (PI * x / n3 + p1).sin() * (PI * x / n4 + p2).cos();
            let wave2 = (u * PI * 3.0 + p2 * 0.7).sin() * 0.35;
            // Central mountain hump in round 3, gentle mid-map contour otherwise
            let center_hump = (-(u - 0.52).powi(2) * 18.0).exp() * if self.s.theme == 2 { 58.0 } else { 24.0 };
            let mut y = base_y - wave1 * ridge_amp - wave2 * 22.0 - center_hump;
            if self.s.theme == 1 {
                y += ((u * 8.5 + p1).sin()) * 9.0;
            }
            self.s.terrain[i] = y.clamp(155.0, 348.0);
        }

        // Place tanks on opposite halves with minimum separation & smooth spawn pad
        let px = 68.0 + self.s.rng.float() * 68.0;
        let cx = 414.0 + self.s.rng.float() * 68.0;
        self.flatten_pad(px, 24.0);
        self.flatten_pad(cx, 24.0);

        let py = self.terrain_y(px);
        let cy = self.terrain_y(cx);

        let prev_hp = if heal_player && self.s.player.hp > 0 { (self.s.player.hp + 50).min(100) } else { 100 };
        self.s.player = TankState {
            x: px,
            y: py,
            vy: 0.0,
            tilt: self.terrain_slope(px),
            angle_deg: 135.0,
            power: 52.0,
            fuel: TURN_FUEL,
            recoil: 0.0,
            wheel_phase: 0.0,
            hit_flash: 0.0,
            hp: prev_hp,
            max_hp: 100,
            alive: 1,
            on_ground: 1,
        };

        let cpu_hp = match (self.s.round, self.is_hard()) {
            (1, false) => 80,
            (2, false) => 100,
            (_, false) => 120,
            (1, true) => 100,
            (2, true) => 115,
            (_, true) => 135,
        };
        self.s.cpu = TankState {
            x: cx,
            y: cy,
            vy: 0.0,
            tilt: self.terrain_slope(cx),
            angle_deg: 45.0,
            power: 52.0,
            fuel: TURN_FUEL,
            recoil: 0.0,
            wheel_phase: 0.0,
            hit_flash: 0.0,
            hp: cpu_hp,
            max_hp: cpu_hp,
            alive: 1,
            on_ground: 1,
        };

        self.s.cpu_ammo = if self.is_hard() { [999, 2, 2, 2] } else { [999, 1, 1, 1] };
        self.s.cpu_target_angle = 45.0;
        self.s.cpu_target_power = 52.0;
        self.s.cpu_target_x = cx;
        self.s.last_shot_x = cx;
        self.s.last_shot_y = cy;

        // Place scenery props (trees / cacti / boulders) away from tanks
        self.s.props = [SceneryProp::default(); MAX_PROPS];
        let mut count = 0usize;
        for _ in 0..24 {
            if count >= MAX_PROPS {
                break;
            }
            let x = 22.0 + self.s.rng.float() * (STAGE_W - 44.0);
            if (x - px).abs() < 34.0 || (x - cx).abs() < 34.0 {
                continue;
            }
            if self.s.props[..count].iter().any(|p| (p.x - x).abs() < 26.0) {
                continue;
            }
            self.s.props[count] =
                SceneryProp { x, scale: 0.78 + self.s.rng.float() * 0.48, kind: self.s.theme, active: 1 };
            count += 1;
        }

        if heal_player {
            // Reward +1 of each special weapon on round victory
            self.s.ammo[WEAPON_BERTHA as usize] = (self.s.ammo[WEAPON_BERTHA as usize] + 1).min(9);
            self.s.ammo[WEAPON_SPLIT as usize] = (self.s.ammo[WEAPON_SPLIT as usize] + 1).min(9);
            self.s.ammo[WEAPON_ROLLER as usize] = (self.s.ammo[WEAPON_ROLLER as usize] + 1).min(9);
        }
        if self.s.ammo[self.s.weapon_idx as usize] == 0 {
            self.s.weapon_idx = WEAPON_SHELL;
        }
    }

    fn flatten_pad(&mut self, cx: f32, half_w: f32) {
        let target_y = self.terrain_y(cx);
        for i in 0..TERRAIN_N {
            let x = terrain_x(i);
            let d = (x - cx).abs();
            if d < half_w {
                let w = 1.0 - (d / half_w);
                let blend_w = w * w * (3.0 - 2.0 * w);
                self.s.terrain[i] = self.s.terrain[i] + (target_y - self.s.terrain[i]) * blend_w * 0.85;
            }
        }
    }

    fn turret_pivot(t: &TankState) -> (f32, f32) {
        let up_x = t.tilt.sin();
        let up_y = -t.tilt.cos();
        (t.x + up_x * 9.0, t.y + up_y * 9.0)
    }

    fn muzzle_pos(t: &TankState) -> (f32, f32) {
        let (px, py) = Self::turret_pivot(t);
        let (dx, dy) = barrel_dir(t.angle_deg);
        let len = 17.5 - t.recoil * 4.5;
        (px + dx * len, py + dy * len)
    }

    fn cycle_weapon(&mut self, dir: i32) {
        let mut idx = self.s.weapon_idx as i32;
        for _ in 0..NUM_WEAPONS {
            idx = (idx + dir).rem_euclid(NUM_WEAPONS as i32);
            if self.s.ammo[idx as usize] > 0 {
                self.s.weapon_idx = idx as u32;
                return;
            }
        }
        self.s.weapon_idx = WEAPON_SHELL;
    }

    fn select_weapon(&mut self, idx: usize) -> bool {
        if idx < NUM_WEAPONS && self.s.ammo[idx] > 0 {
            self.s.weapon_idx = idx as u32;
            return true;
        }
        false
    }

    fn fire_tank(&mut self, owner: u32) -> u32 {
        let (weapon, angle_deg, power, mx, my) = if owner == 0 {
            let w = self.s.weapon_idx;
            if w != WEAPON_SHELL {
                if self.s.ammo[w as usize] > 0 {
                    self.s.ammo[w as usize] -= 1;
                } else {
                    self.s.weapon_idx = WEAPON_SHELL;
                }
            }
            let (mx, my) = Self::muzzle_pos(&self.s.player);
            self.s.player.recoil = 1.0;
            self.s.shots_fired = self.s.shots_fired.saturating_add(1);
            (w, self.s.player.angle_deg, self.s.player.power, mx, my)
        } else {
            let w = self.s.cpu_weapon_idx;
            if w != WEAPON_SHELL && self.s.cpu_ammo[w as usize] > 0 {
                self.s.cpu_ammo[w as usize] -= 1;
            }
            let (mx, my) = Self::muzzle_pos(&self.s.cpu);
            self.s.cpu.recoil = 1.0;
            self.s.cpu_shots_this_round = self.s.cpu_shots_this_round.saturating_add(1);
            (w, self.s.cpu.angle_deg, self.s.cpu.power, mx, my)
        };

        let (dx, dy) = barrel_dir(angle_deg);
        let vx = dx * power;
        let vy = dy * power;

        self.s.projs = [ProjectileState::default(); MAX_PROJS];
        for tr in &mut self.trails {
            tr.reset();
        }
        self.s.projs[0] = ProjectileState {
            x: mx,
            y: my,
            vx,
            vy,
            age: 0.0,
            roll_dist: 0.0,
            prev_y: my,
            active: 1,
            mode: PROJ_BALLISTIC,
            weapon,
            owner,
            left_owner: 0,
            split_done: 0,
            roll_dir: if vx >= 0.0 { 1 } else { -1 },
        };
        self.trails[0].push(mx, my, 0.0);

        // Muzzle blast particles
        self.fx.burst(&mut self.s.rng, mx, my, 10, 85.0, 3.2, 260, C_GOLD, 20.0);
        self.fx.emit(mx, my, dx * 20.0, dy * 20.0, -12.0, 2.2, 3.0, 9.0, C_SMOKE, 0.7, 340, false);
        self.shake.trigger(2.2, 140);
        self.s.phase = PHASE_PROJECTILE_FLIGHT;
        self.drag_mode = DRAG_NONE;
        wg::EV_BLIP
    }

    fn fire_player(&mut self) -> u32 {
        if self.s.phase != PHASE_PLAYER_AIM {
            return 0;
        }
        let ev = self.fire_tank(0);
        if self.s.ammo[self.s.weapon_idx as usize] == 0 {
            self.s.weapon_idx = WEAPON_SHELL;
        }
        ev
    }

    fn try_split_active(&mut self) -> bool {
        if self.s.phase != PHASE_PROJECTILE_FLIGHT {
            return false;
        }
        let Some(p0_idx) = self
            .s
            .projs
            .iter()
            .position(|p| p.active != 0 && p.weapon == WEAPON_SPLIT && p.split_done == 0 && p.age >= 0.10)
        else {
            return false;
        };

        let p0 = self.s.projs[p0_idx];
        self.s.projs[p0_idx].split_done = 1;
        let offsets = [-10.0f32, 10.0f32];
        for &dvx in &offsets {
            if let Some(slot) = self.s.projs.iter().position(|p| p.active == 0) {
                self.s.projs[slot] = ProjectileState {
                    x: p0.x,
                    y: p0.y,
                    vx: p0.vx + dvx,
                    vy: p0.vy - 1.5,
                    age: p0.age,
                    roll_dist: 0.0,
                    prev_y: p0.y,
                    active: 1,
                    mode: PROJ_BALLISTIC,
                    weapon: WEAPON_SPLIT,
                    owner: p0.owner,
                    left_owner: p0.left_owner,
                    split_done: 1,
                    roll_dir: if p0.vx + dvx >= 0.0 { 1 } else { -1 },
                };
                self.trails[slot].reset();
                self.trails[slot].push(p0.x, p0.y, 0.0);
            }
        }
        self.fx.burst(&mut self.s.rng, p0.x, p0.y, 14, 95.0, 3.0, 320, C_CYAN, 30.0);
        self.fx.emit(p0.x, p0.y, 0.0, 0.0, 0.0, 0.0, 2.5, 16.0, C_CYAN, 0.85, 220, true);
        self.popups.push("SPLIT!", p0.x, p0.y - 12.0, 10.5, C_CYAN, 650);
        true
    }

    fn carve_crater(&mut self, ex: f32, ey: f32, blast_r: f32, crater_depth: f32) {
        for i in 0..TERRAIN_N {
            let x = terrain_x(i);
            let dx = (x - ex).abs();
            if dx < blast_r {
                let u = dx / blast_r;
                let bowl = 1.0 - u * u;
                let dy_top = ey - blast_r * bowl;
                let dy_bot = ey + crater_depth * bowl;
                if self.s.terrain[i] < dy_bot {
                    let drop = (dy_bot - self.s.terrain[i].max(dy_top)).max(0.0);
                    self.s.terrain[i] = (self.s.terrain[i] + drop).clamp(TERRAIN_MIN_Y, TERRAIN_MAX_Y);
                }
            }
        }
        // Record scorch mark for crater rim shading
        let slot = self.s.craters.iter().position(|c| c.active == 0).unwrap_or_else(|| {
            self.s.craters.copy_within(1.., 0);
            MAX_CRATERS - 1
        });
        self.s.craters[slot] = CraterMark { x: ex, r: blast_r, active: 1 };
    }

    fn detonate(&mut self, ex: f32, ey: f32, weapon: u32, owner: u32) -> u32 {
        let spec = &WEAPONS[(weapon as usize).min(NUM_WEAPONS - 1)];
        let blast_r = spec.blast_r;
        self.carve_crater(ex, ey, blast_r, spec.crater_depth);

        if owner == 1 {
            self.s.last_shot_x = ex;
            self.s.last_shot_y = ey;
        }

        // Visual explosion FX
        let spark_count = if weapon == WEAPON_BERTHA { 38 } else { 20 };
        self.fx.burst(&mut self.s.rng, ex, ey, spark_count, blast_r * 4.4, 4.2, 540, C_ORANGE, 95.0);
        self.fx.burst(&mut self.s.rng, ex, ey, spark_count / 2, blast_r * 3.0, 3.2, 420, C_YELLOW, 60.0);
        self.fx.burst(&mut self.s.rng, ex, ey, 10, blast_r * 2.2, 5.2, 680, C_SMOKE, -28.0);
        self.fx.emit(ex, ey, 0.0, 0.0, 0.0, 0.0, 4.0, blast_r * 1.15, spec.color, 0.9, 320, true);
        self.fx.emit(ex, ey, 0.0, 0.0, 0.0, 0.0, 2.0, blast_r * 0.72, C_WHITE, 0.95, 220, true);
        self.shake.trigger((blast_r * 0.24).clamp(3.0, 10.5), 320);

        let hit_r = blast_r + TANK_HIT_R;
        // Apply splash damage to both tanks
        for target_idx in 0..2u32 {
            let (tx, ty, alive) = if target_idx == 0 {
                (self.s.player.x, self.s.player.y - 6.0, self.s.player.alive != 0)
            } else {
                (self.s.cpu.x, self.s.cpu.y - 6.0, self.s.cpu.alive != 0)
            };
            if !alive {
                continue;
            }
            let dist = (ex - tx).hypot(ey - ty);
            if dist <= hit_r {
                let falloff = if dist <= 7.0 { 1.0 } else { (1.0 - (dist / hit_r).powf(1.25)).clamp(0.08, 1.0) };
                let dmg = ((spec.max_dmg as f32) * falloff).round().max(3.0) as i32;
                let t = if target_idx == 0 { &mut self.s.player } else { &mut self.s.cpu };
                let actual = dmg.min(t.hp.max(0));
                t.hp = (t.hp - actual).max(0);
                t.hit_flash = 1.0;
                if t.hp == 0 {
                    t.alive = 0;
                }
                if target_idx == 1 && owner == 0 && actual > 0 {
                    self.s.total_damage = self.s.total_damage.saturating_add(actual as u32);
                    self.s.score = self.s.score.saturating_add(actual as u32 * 100);
                    self.s.best = self.s.best.max(self.s.score);
                }
                let pop_col = if target_idx == 1 { C_GOLD } else { C_RED };
                let lbl = format!("-{}", actual);
                self.popups.push(&lbl, tx, ty - 18.0, 12.5, pop_col, 850);
                if dist <= 10.0 && actual >= 20 {
                    self.popups.push("DIRECT!", tx, ty - 32.0, 10.0, C_WHITE, 750);
                }
            }
        }
        wg::EV_HIT
    }

    fn plan_cpu_turn(&mut self) {
        self.s.phase = PHASE_CPU_THINK;
        self.s.cpu_think_timer = 0.72;
        self.s.cpu.fuel = TURN_FUEL;

        // Solve ballistic trajectories across candidate angles & powers
        let cx = self.s.cpu.x;
        let cy = self.s.cpu.y - 8.0;
        let px = self.s.player.x;
        let py = self.s.player.y - 6.0;
        let to_right = px > cx;

        let mut best_dist = f32::MAX;
        let mut best_ang = if to_right { 135.0 } else { 45.0 };
        let mut best_pwr = 55.0;

        let ang_range: [f32; 11] = if to_right {
            [110.0, 118.0, 125.0, 132.0, 138.0, 144.0, 150.0, 156.0, 162.0, 102.0, 168.0]
        } else {
            [70.0, 62.0, 55.0, 48.0, 42.0, 36.0, 30.0, 24.0, 18.0, 78.0, 12.0]
        };

        for &ang in &ang_range {
            let (dx, dy) = barrel_dir(ang);
            let sx = cx + dx * 17.5;
            let sy = cy + dy * 17.5;
            for p_step in 0..17 {
                let pwr = 18.0 + p_step as f32 * 5.0;
                let mut vx = dx * pwr;
                let mut vy = dy * pwr;
                let mut x = sx;
                let mut y = sy;
                let mut hit_d = f32::MAX;
                for _ in 0..180 {
                    let dt_t = 0.08;
                    vx += (self.s.wind / 30.0) * dt_t;
                    vy += GRAVITY_FLASH * dt_t;
                    x += vx * dt_t;
                    y += vy * dt_t;
                    let d_tank = (x - px).hypot(y - py);
                    if d_tank < hit_d {
                        hit_d = d_tank;
                    }
                    if x < -10.0 || x > STAGE_W + 10.0 || y > STAGE_H {
                        break;
                    }
                    if y >= Self::terrain_y_at(&self.s.terrain, x) {
                        hit_d = hit_d.min((x - px).hypot(y - py));
                        break;
                    }
                }
                if hit_d < best_dist {
                    best_dist = hit_d;
                    best_ang = ang;
                    best_pwr = pwr;
                }
            }
        }

        // Fine local search around best candidate
        let coarse_ang = best_ang;
        let coarse_pwr = best_pwr;
        for da in -4..=4 {
            let ang = (coarse_ang + da as f32 * 1.5).clamp(8.0, 172.0);
            let (dx, dy) = barrel_dir(ang);
            let sx = cx + dx * 17.5;
            let sy = cy + dy * 17.5;
            for dp in -4..=4 {
                let pwr = (coarse_pwr + dp as f32 * 1.2).clamp(10.0, 100.0);
                let mut vx = dx * pwr;
                let mut vy = dy * pwr;
                let mut x = sx;
                let mut y = sy;
                for _ in 0..190 {
                    let dt_t = 0.07;
                    vx += (self.s.wind / 30.0) * dt_t;
                    vy += GRAVITY_FLASH * dt_t;
                    x += vx * dt_t;
                    y += vy * dt_t;
                    let d = (x - px).hypot(y - py);
                    if d < best_dist {
                        best_dist = d;
                        best_ang = ang;
                        best_pwr = pwr;
                    }
                    if x < -10.0 || x > STAGE_W + 10.0 || y > STAGE_H || y >= Self::terrain_y_at(&self.s.terrain, x) {
                        break;
                    }
                }
            }
        }

        // Apply difficulty-scaled progressive walk-in error (like Flash ai_normal vs ai_hard)
        let shots = self.s.cpu_shots_this_round as f32;
        let (ang_err, pwr_err) = if self.is_hard() {
            ((4.2 * 0.56f32.powf(shots)).max(0.8), (5.5 * 0.56f32.powf(shots)).max(1.2))
        } else {
            ((11.5 * 0.68f32.powf(shots)).max(2.6), (15.0 * 0.68f32.powf(shots)).max(3.6))
        };
        let r1 = (self.s.rng.float() - 0.5) * 2.0;
        let r2 = (self.s.rng.float() - 0.5) * 2.0;
        self.s.cpu_target_angle = (best_ang + r1 * ang_err).clamp(8.0, 172.0);
        self.s.cpu_target_power = (best_pwr + r2 * pwr_err).clamp(12.0, 100.0);

        // Occasional repositioning on Hard or if stuck
        let move_amt =
            if self.is_hard() || self.s.rng.float() < 0.35 { (self.s.rng.float() - 0.5) * 38.0 } else { 0.0 };
        self.s.cpu_target_x = (self.s.cpu.x + move_amt).clamp(24.0, STAGE_W - 24.0);
        if (self.s.cpu_target_x - self.s.player.x).abs() < 34.0 {
            self.s.cpu_target_x = self.s.cpu.x;
        }

        // Weapon choice
        self.s.cpu_weapon_idx = WEAPON_SHELL;
        let roll = self.s.rng.float();
        if self.s.cpu_shots_this_round >= 1 && (self.is_hard() || self.s.round >= 2) {
            if roll < 0.25 && self.s.cpu_ammo[WEAPON_BERTHA as usize] > 0 {
                self.s.cpu_weapon_idx = WEAPON_BERTHA;
            } else if roll < 0.52 && self.s.cpu_ammo[WEAPON_SPLIT as usize] > 0 {
                self.s.cpu_weapon_idx = WEAPON_SPLIT;
            } else if roll < 0.72 && self.s.cpu_ammo[WEAPON_ROLLER as usize] > 0 {
                self.s.cpu_weapon_idx = WEAPON_ROLLER;
            }
        }
    }

    fn step_tanks_settle(&mut self, dt_s: f32, dt_ms: i32) -> bool {
        let mut any_falling = false;
        let terrain = self.s.terrain;
        let mut dust: [Option<(f32, f32)>; 2] = [None, None];
        for idx in 0..2 {
            let t = if idx == 0 { &mut self.s.player } else { &mut self.s.cpu };
            t.recoil = tween::damp(t.recoil, 0.0, 12.0, dt_ms);
            t.hit_flash = tween::damp(t.hit_flash, 0.0, 10.0, dt_ms);
            if t.alive == 0 {
                continue;
            }
            let gy = Self::terrain_y_at(&terrain, t.x);
            if t.y < gy - 0.4 {
                t.vy += TANK_GRAVITY * dt_s;
                t.y += t.vy * dt_s;
                t.on_ground = 0;
                any_falling = true;
                if t.y >= gy {
                    if t.vy > 70.0 {
                        dust[idx] = Some((t.x, gy));
                    }
                    t.y = gy;
                    t.vy = 0.0;
                    t.on_ground = 1;
                }
            } else {
                t.y = gy;
                t.vy = 0.0;
                t.on_ground = 1;
            }
            let yl = Self::terrain_y_at(&terrain, t.x - 10.0);
            let yr = Self::terrain_y_at(&terrain, t.x + 10.0);
            let target_tilt = ((yr - yl) / 20.0).atan().clamp(-0.68, 0.68);
            t.tilt = tween::damp(t.tilt, target_tilt, 14.0, dt_ms);
        }
        for d in dust.into_iter().flatten() {
            self.fx.burst(&mut self.s.rng, d.0, d.1, 6, 42.0, 2.6, 260, C_SMOKE, 30.0);
        }
        any_falling
    }

    fn step_projectiles(&mut self, dt_s: f32) -> u32 {
        let mut events = 0u32;
        let substeps = ((dt_s * 1000.0 + 7.0) / 8.0).ceil().clamp(1.0, 16.0) as usize;
        let sub_dt = dt_s / substeps as f32;
        let dt_t = sub_dt * (FLASH_FPS * 0.1); // 2.5 t-units/sec matches Flash t += 0.1 @ 25fps

        for _ in 0..substeps {
            let mut det_queue: [(f32, f32, u32, u32); MAX_PROJS] = [(0.0, 0.0, 0, 0); MAX_PROJS];
            let mut det_n = 0usize;
            let mut split_idx: Option<usize> = None;

            for i in 0..MAX_PROJS {
                let p = &mut self.s.projs[i];
                if p.active == 0 {
                    continue;
                }
                p.age += sub_dt;

                if p.mode == PROJ_BALLISTIC {
                    p.vx += (self.s.wind / 30.0) * dt_t;
                    p.vy += GRAVITY_FLASH * dt_t;
                    p.x += p.vx * dt_t;
                    p.y += p.vy * dt_t;

                    // Track trail
                    self.trails[i].push(p.x, p.y, 4.5);

                    // Auto-split Triple Split near apex
                    if p.weapon == WEAPON_SPLIT
                        && p.split_done == 0
                        && ((p.vy >= -1.2 && p.age >= 0.22) || p.age >= 0.72)
                        && split_idx.is_none()
                    {
                        split_idx = Some(i);
                    }

                    // Check owner clearance
                    if p.left_owner == 0 {
                        let (ox, oy) = if p.owner == 0 {
                            (self.s.player.x, self.s.player.y - 6.0)
                        } else {
                            (self.s.cpu.x, self.s.cpu.y - 6.0)
                        };
                        if (p.x - ox).hypot(p.y - oy) > 17.5 || p.age >= 0.16 {
                            p.left_owner = 1;
                        }
                    }

                    // Out of bounds (allow y < 0 for high-angle lobs!)
                    if p.x < -14.0 || p.x > STAGE_W + 14.0 || p.y > STAGE_H + 12.0 {
                        if p.owner == 1 {
                            self.s.last_shot_x = p.x.clamp(0.0, STAGE_W);
                            self.s.last_shot_y = p.y.clamp(0.0, STAGE_H);
                        }
                        p.active = 0;
                        continue;
                    }

                    // Direct tank collision
                    let mut hit_tank = false;
                    for target_idx in 0..2u32 {
                        let (tx, ty, alive) = if target_idx == 0 {
                            (self.s.player.x, self.s.player.y - 6.0, self.s.player.alive != 0)
                        } else {
                            (self.s.cpu.x, self.s.cpu.y - 6.0, self.s.cpu.alive != 0)
                        };
                        if !alive {
                            continue;
                        }
                        if target_idx == p.owner && p.left_owner == 0 {
                            continue;
                        }
                        if (p.x - tx).hypot(p.y - ty) <= TANK_HIT_R {
                            hit_tank = true;
                            break;
                        }
                    }
                    if hit_tank {
                        det_queue[det_n] = (p.x, p.y, p.weapon, p.owner);
                        det_n += 1;
                        p.active = 0;
                        continue;
                    }

                    // Terrain impact
                    let gy = Self::terrain_y_at(&self.s.terrain, p.x);
                    if p.y >= gy {
                        if p.weapon == WEAPON_ROLLER {
                            p.mode = PROJ_ROLLING;
                            p.y = gy;
                            p.prev_y = gy;
                            p.roll_dist = 0.0;
                            let yl = Self::terrain_y_at(&self.s.terrain, p.x - 4.0);
                            let yr = Self::terrain_y_at(&self.s.terrain, p.x + 4.0);
                            if yr > gy + 0.08 && yr >= yl {
                                p.roll_dir = 1;
                            } else if yl > gy + 0.08 {
                                p.roll_dir = -1;
                            } else {
                                p.roll_dir = if p.vx >= 0.0 { 1 } else { -1 };
                            }
                        } else {
                            det_queue[det_n] = (p.x, gy, p.weapon, p.owner);
                            det_n += 1;
                            p.active = 0;
                        }
                    }
                } else {
                    // PROJ_ROLLING along terrain slope (matches Flash broller_g)
                    let step = p.roll_dir as f32 * ROLL_SPEED * sub_dt;
                    let nx = p.x + step;
                    if nx <= 6.0 || nx >= STAGE_W - 6.0 {
                        det_queue[det_n] = (p.x.clamp(6.0, STAGE_W - 6.0), p.y, p.weapon, p.owner);
                        det_n += 1;
                        p.active = 0;
                        continue;
                    }
                    let ny = Self::terrain_y_at(&self.s.terrain, nx);
                    p.roll_dist += step.abs();

                    // Hit tank while rolling
                    let mut hit_tank = false;
                    for target_idx in 0..2u32 {
                        let (tx, ty, alive) = if target_idx == 0 {
                            (self.s.player.x, self.s.player.y - 6.0, self.s.player.alive != 0)
                        } else {
                            (self.s.cpu.x, self.s.cpu.y - 6.0, self.s.cpu.alive != 0)
                        };
                        if !alive || (target_idx == p.owner && p.roll_dist < 22.0) {
                            continue;
                        }
                        if (nx - tx).hypot(ny - ty) <= TANK_HIT_R + 2.5 {
                            hit_tank = true;
                            break;
                        }
                    }
                    if hit_tank {
                        det_queue[det_n] = (nx, ny, p.weapon, p.owner);
                        det_n += 1;
                        p.active = 0;
                        continue;
                    }

                    // Detonate when reaching uphill wall / valley after rolling >= 8 px, or max roll dist
                    let uphill = ny < p.y - 0.35 * step.abs();
                    if (p.roll_dist >= 8.0 && uphill) || p.roll_dist >= 195.0 {
                        det_queue[det_n] = (nx, ny, p.weapon, p.owner);
                        det_n += 1;
                        p.active = 0;
                        continue;
                    }
                    p.prev_y = p.y;
                    p.x = nx;
                    p.y = ny;
                    self.trails[i].push(p.x, p.y - 2.0, 4.0);
                }
            }

            if let Some(_si) = split_idx {
                if self.try_split_active() {
                    events |= wg::EV_BLIP;
                }
            }

            for k in 0..det_n {
                let (ex, ey, w, o) = det_queue[k];
                events |= self.detonate(ex, ey, w, o);
            }
        }

        // Check if all projectiles finished
        if self.s.projs.iter().all(|p| p.active == 0) {
            self.s.phase = PHASE_SETTLE;
            self.s.phase_timer = 0.25;
        }
        events
    }

    fn shift_wind(&mut self) {
        let delta = (self.s.rng.float() - 0.5) * self.s.wind_change;
        self.s.wind = (self.s.wind + delta).clamp(-self.s.max_wind, self.s.max_wind);
    }

    fn aim_from_point(&mut self, px: f32, py: f32) {
        let (tx, ty) = Self::turret_pivot(&self.s.player);
        let dx = px - tx;
        let dy = (ty - py).max(0.0);
        if dx.abs() > 0.5 || dy > 0.5 {
            let uhel = dy.atan2(dx).to_degrees();
            self.s.player.angle_deg = (180.0 - uhel).clamp(0.0, 180.0);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= 12.0 {
                let pwr = 10.0 + ((dist - 12.0) / 190.0) * 90.0;
                self.s.player.power = pwr.clamp(5.0, 100.0);
            }
        }
    }

    // ---------- Rendering ----------

    fn draw_biome_bg(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let vw = vx1 - vx0;
        let vh = vy1 - vy0;
        match self.s.theme {
            0 => {
                // Green Hills sky & layered distant ridges
                s.rect_grad(vx0, vy0, vw, vh, 0.0, hex(0x164694), hex(0x9bd7ff), 1.0);
                s.rect_grad(vx0, 190.0, vw, (vy1 - 190.0).max(10.0), 0.0, hex(0x9bd7ff), hex(0xdaf3ff), 0.7);
                // Sun glow
                s.disc_grad(468.0, 96.0, 44.0, hex(0xfff5b8), hex(0xffdf88), 0.55, 0.0);
                s.disc(468.0, 96.0, 16.0, hex(0xfffbe0), 0.95);
                // Distant mountains silhouette
                let far = [
                    (vx0, 360.0),
                    (vx0, 240.0),
                    (85.0, 195.0),
                    (195.0, 232.0),
                    (315.0, 178.0),
                    (440.0, 226.0),
                    (vx1, 192.0),
                    (vx1, 360.0),
                ];
                s.fill_poly(&far, hex(0x5288ba), 0.45);
                let mid = [
                    (vx0, 380.0),
                    (vx0, 268.0),
                    (125.0, 225.0),
                    (255.0, 255.0),
                    (380.0, 218.0),
                    (500.0, 248.0),
                    (vx1, 235.0),
                    (vx1, 380.0),
                ];
                s.fill_poly(&mid, hex(0x3f7858), 0.42);
            }
            1 => {
                // Desert Canyon sunset sky & mesas
                s.rect_grad(vx0, vy0, vw, vh, 0.0, hex(0x221b54), hex(0xf0924e), 1.0);
                s.rect_grad(vx0, 185.0, vw, (vy1 - 185.0).max(10.0), 0.0, hex(0xf0924e), hex(0xffe19c), 0.75);
                s.disc_grad(132.0, 108.0, 52.0, hex(0xfff2a8), hex(0xff9844), 0.6, 0.0);
                s.disc(132.0, 108.0, 21.0, hex(0xfff6c4), 0.96);
                let mesa_far = [
                    (vx0, 360.0),
                    (vx0, 255.0),
                    (70.0, 220.0),
                    (155.0, 220.0),
                    (188.0, 255.0),
                    (310.0, 255.0),
                    (345.0, 210.0),
                    (450.0, 210.0),
                    (486.0, 252.0),
                    (vx1, 244.0),
                    (vx1, 360.0),
                ];
                s.fill_poly(&mesa_far, hex(0x9a4b36), 0.48);
            }
            _ => {
                // Alpine Peaks midnight navy (#000099 heritage) & snow peaks
                s.rect_grad(vx0, vy0, vw, vh, 0.0, hex(0x040b42), hex(0x1c56b8), 1.0);
                s.rect_grad(vx0, 180.0, vw, (vy1 - 180.0).max(10.0), 0.0, hex(0x1c56b8), hex(0x8ec8ff), 0.72);
                // Crisp moon & alpine stars
                s.disc_grad(442.0, 92.0, 34.0, hex(0xe2f0ff), hex(0x5292e6), 0.45, 0.0);
                s.disc(442.0, 92.0, 13.0, hex(0xf0f8ff), 0.95);
                for i in 0..18 {
                    let sx = ((i * 97 + 31) % 520) as f32 + 15.0;
                    let sy = ((i * 53 + 19) % 95) as f32 + 68.0;
                    s.disc(sx, sy, if i % 3 == 0 { 1.3 } else { 0.85 }, C_WHITE, 0.68);
                }
                let peaks = [
                    (vx0, 380.0),
                    (vx0, 245.0),
                    (92.0, 168.0),
                    (192.0, 238.0),
                    (298.0, 154.0),
                    (408.0, 232.0),
                    (492.0, 178.0),
                    (vx1, 235.0),
                    (vx1, 380.0),
                ];
                s.fill_poly(&peaks, hex(0x284c88), 0.55);
            }
        }
    }

    fn draw_clouds(&self, s: &mut Screen) {
        let cloud_col = match self.s.theme {
            0 => hex(0xffffff),
            1 => hex(0xffdfba),
            _ => hex(0xbcd8ff),
        };
        let cloud_alpha = if self.s.theme == 2 { 0.38 } else { 0.72 };
        let wind_dir = if self.s.wind.abs() > 1.0 { self.s.wind.signum() } else { 1.0 };
        for i in 0..4 {
            let base = i as f32 * 155.0;
            let cx =
                (base + self.s.cloud_phase * wind_dir * (0.7 + i as f32 * 0.15)).rem_euclid(STAGE_W + 120.0) - 60.0;
            let cy = 84.0 + (i % 3) as f32 * 22.0;
            s.ellipse(cx, cy, 24.0, 9.0, cloud_col, cloud_alpha);
            s.ellipse(cx - 14.0, cy + 2.5, 14.0, 7.0, cloud_col, cloud_alpha * 0.9);
            s.ellipse(cx + 15.0, cy + 2.0, 16.0, 7.5, cloud_col, cloud_alpha * 0.9);
        }
    }

    fn draw_terrain(&self, s: &mut Screen) {
        let (vx0, _, vx1, vy1) = s.visible();
        let bottom = vy1.max(STAGE_H) + 32.0;

        let (crust_col, rim_col, sub_col, deep_col) = match self.s.theme {
            0 => (hex(0x3ba826), hex(0x88f048), hex(0x6e4828), hex(0x3b2514)),
            1 => (hex(0xdcae52), hex(0xfff0a4), hex(0xb37134), hex(0x633a18)),
            _ => (hex(0xdce8f7), hex(0xffffff), hex(0x52647a), hex(0x293342)),
        };

        let max_y_deep = (self.s.terrain.iter().copied().fold(0.0f32, f32::max) + 24.0).min(bottom);
        let mut poly_deep = Vec::with_capacity(TERRAIN_N + 4);
        poly_deep.push((vx0 - 4.0, self.s.terrain[0] + 12.0));
        for i in 0..TERRAIN_N {
            poly_deep.push((terrain_x(i), self.s.terrain[i] + 12.0));
        }
        poly_deep.push((vx1 + 4.0, self.s.terrain[TERRAIN_N - 1] + 12.0));
        poly_deep.push((vx1 + 4.0, max_y_deep + 2.0));
        poly_deep.push((vx0 - 4.0, max_y_deep + 2.0));
        s.fill_poly(&poly_deep, deep_col, 1.0);
        if bottom > max_y_deep {
            s.rect(vx0 - 4.0, max_y_deep, (vx1 - vx0) + 8.0, bottom - max_y_deep, 0.0, deep_col, 1.0);
        }

        // Seamless subsoil, topsoil crust, and grass/sand/snow rim highlights
        let draw_band = |s: &mut Screen, y_off: f32, half_r: f32, col: u32| {
            if vx0 - 4.0 < 0.0 {
                s.line(vx0 - 4.0, self.s.terrain[0] + y_off, 0.0, self.s.terrain[0] + y_off, half_r, col, 1.0);
            }
            for i in 0..TERRAIN_N - 1 {
                s.line(
                    terrain_x(i),
                    self.s.terrain[i] + y_off,
                    terrain_x(i + 1),
                    self.s.terrain[i + 1] + y_off,
                    half_r,
                    col,
                    1.0,
                );
            }
            if vx1 + 4.0 > STAGE_W {
                let last = self.s.terrain[TERRAIN_N - 1];
                s.line(STAGE_W, last + y_off, vx1 + 4.0, last + y_off, half_r, col, 1.0);
            }
        };
        draw_band(s, 14.0, 8.0, sub_col);
        draw_band(s, 3.8, 4.2, crust_col);
        draw_band(s, -0.4, 1.15, rim_col);

        // Subtle charred crater soot marks along blasted terrain rims
        for c in &self.s.craters {
            if c.active == 0 {
                continue;
            }
            let steps = 7usize;
            for k in 0..steps {
                let t = (k as f32 / (steps - 1) as f32) * 2.0 - 1.0;
                let px = (c.x + t * c.r * 0.86).clamp(0.0, STAGE_W);
                let py = self.terrain_y(px);
                let pr = (c.r * 0.14 * (1.0 - t.abs() * 0.45)).max(2.0);
                s.disc(px, py + 2.5, pr, C_CHAR, 0.42);
            }
        }

        // Environmental scenery props (trees, cacti, alpine rocks)
        for p in &self.s.props {
            if p.active == 0 {
                continue;
            }
            let py = self.terrain_y(p.x);
            let k = p.scale;
            match p.kind {
                0 => {
                    // Pine tree
                    s.rect(p.x - 1.8 * k, py - 8.0 * k, 3.6 * k, 9.0 * k, 0.5, hex(0x52341c), 1.0);
                    s.tri(
                        (p.x, py - 24.0 * k),
                        (p.x - 8.0 * k, py - 7.0 * k),
                        (p.x + 8.0 * k, py - 7.0 * k),
                        hex(0x1f6e26),
                        1.0,
                    );
                    s.tri(
                        (p.x, py - 28.0 * k),
                        (p.x - 6.0 * k, py - 14.0 * k),
                        (p.x + 6.0 * k, py - 14.0 * k),
                        hex(0x329834),
                        1.0,
                    );
                }
                1 => {
                    // Desert saguaro cactus
                    s.rect(p.x - 2.0 * k, py - 18.0 * k, 4.0 * k, 19.0 * k, 2.0 * k, hex(0x3e8834), 1.0);
                    s.line(p.x - 2.0 * k, py - 10.0 * k, p.x - 6.0 * k, py - 10.0 * k, 1.5 * k, hex(0x3e8834), 1.0);
                    s.line(p.x - 6.0 * k, py - 10.0 * k, p.x - 6.0 * k, py - 15.0 * k, 1.5 * k, hex(0x3e8834), 1.0);
                    s.line(p.x + 2.0 * k, py - 12.0 * k, p.x + 6.0 * k, py - 12.0 * k, 1.5 * k, hex(0x4ba03f), 1.0);
                    s.line(p.x + 6.0 * k, py - 12.0 * k, p.x + 6.0 * k, py - 17.0 * k, 1.5 * k, hex(0x4ba03f), 1.0);
                }
                _ => {
                    // Alpine snow-capped boulder
                    s.tri(
                        (p.x - 7.0 * k, py + 1.0),
                        (p.x - 1.5 * k, py - 9.0 * k),
                        (p.x + 7.5 * k, py + 1.0),
                        hex(0x4d5e73),
                        1.0,
                    );
                    s.tri(
                        (p.x - 3.5 * k, py - 4.0 * k),
                        (p.x - 1.5 * k, py - 9.0 * k),
                        (p.x + 2.8 * k, py - 4.0 * k),
                        hex(0xf0f6ff),
                        0.92,
                    );
                }
            }
        }
    }

    fn draw_tank(&self, s: &mut Screen, t: &TankState, is_cpu: bool, active_turn: bool) {
        if t.alive == 0 {
            return;
        }
        let (main_col, dark_col, lite_col) =
            if is_cpu { (C_CPU_MAIN, C_CPU_DARK, C_CPU_LITE) } else { (C_PLAYER_MAIN, C_PLAYER_DARK, C_PLAYER_LITE) };
        let flash = t.hit_flash.clamp(0.0, 1.0);
        let c_main = mix(C_WHITE, main_col, flash * 0.7);
        let c_dark = mix(C_WHITE, dark_col, flash * 0.5);
        let c_lite = mix(C_WHITE, lite_col, flash * 0.7);

        let xf = Transform::trs(t.x, t.y, t.tilt, 1.0, 1.0);

        // Ground shadow
        s.ellipse(t.x, t.y + 1.5, 13.0, 3.0, C_BLACK, 0.28);

        // Barrel (world-space angle_deg 0..=180 from turret pivot)
        let (piv_x, piv_y) = Self::turret_pivot(t);
        let (dx, dy) = barrel_dir(t.angle_deg);
        let kick = t.recoil * 4.5;
        let tip_x = piv_x + dx * (17.5 - kick);
        let tip_y = piv_y + dy * (17.5 - kick);
        s.line(piv_x, piv_y, tip_x, tip_y, 2.3, C_GUNMETAL, 1.0);
        s.line(piv_x, piv_y, tip_x - dx * 1.5, tip_y - dy * 1.5, 1.1, C_TREAD_RIM, 0.85);
        s.disc(tip_x, tip_y, 2.2, c_dark, 1.0);

        // Turret dome
        let dome = [(-6.5, -6.0), (-4.2, -12.5), (4.2, -12.5), (6.5, -6.0)];
        s.fill_poly_xf(&dome, &xf, c_dark, 1.0);
        let dome_top = [(-4.8, -7.2), (-3.0, -11.6), (3.0, -11.6), (4.8, -7.2)];
        s.fill_poly_xf(&dome_top, &xf, c_main, 1.0);

        // Armored hull
        let hull = [(-12.5, -3.0), (-9.0, -7.5), (9.0, -7.5), (12.5, -3.0), (10.5, -1.0), (-10.5, -1.0)];
        s.fill_poly_xf(&hull, &xf, c_main, 1.0);
        let stripe = [(-9.5, -5.6), (9.5, -5.6), (10.8, -3.8), (-10.8, -3.8)];
        s.fill_poly_xf(&stripe, &xf, c_lite, 0.72);
        s.polyline_xf(&hull, true, &xf, 0.6, c_dark, 0.9);

        // Treads & bogie wheels
        let treads = [(-12.2, -3.2), (12.2, -3.2), (10.6, 1.2), (-10.6, 1.2)];
        s.fill_poly_xf(&treads, &xf, C_TREAD, 1.0);
        s.polyline_xf(&treads, true, &xf, 0.5, C_TREAD_RIM, 0.85);
        for w in 0..4 {
            let lx = -8.4 + w as f32 * 5.6;
            let (wx, wy) = xf.apply(lx, -1.0);
            s.disc(wx, wy, 1.75, C_TREAD_RIM, 0.92);
            let spin = t.wheel_phase + w as f32 * 0.8;
            s.disc(wx + spin.cos() * 0.65, wy + spin.sin() * 0.65, 0.65, C_TREAD, 0.95);
        }

        // Player subtle barrel aim reticle dots on player turn
        if !is_cpu && self.s.phase == PHASE_PLAYER_AIM {
            let p_scale = 0.4 + 0.6 * (t.power / 100.0);
            for k in 1..=4 {
                let d = 19.0 + k as f32 * (7.0 + 7.5 * p_scale);
                let ax = piv_x + dx * d;
                let ay = piv_y + dy * d + (k as f32 * k as f32) * 0.55;
                let alpha = (0.75 - k as f32 * 0.14).max(0.15);
                s.disc(ax, ay, 1.4, C_GOLD, alpha);
            }
        }

        // Mini HP bar & active turn marker above tank
        let bar_w = 26.0;
        let hp_frac = (t.hp.max(0) as f32 / t.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let bx = t.x - bar_w * 0.5;
        let by = t.y - 25.0;
        s.rect(bx - 1.0, by - 1.0, bar_w + 2.0, 5.0, 1.5, C_BLACK, 0.65);
        s.rect(bx, by, bar_w * hp_frac, 3.0, 1.0, if is_cpu { C_RED } else { hex(0x42e068) }, 0.95);

        if active_turn {
            let bob = self.turn_pulse.sin() * 2.5;
            let ay = by - 9.0 + bob;
            s.tri((t.x - 4.0, ay - 5.0), (t.x + 4.0, ay - 5.0), (t.x, ay), C_GOLD, 0.95);
        }
    }

    fn draw_projectiles(&self, s: &mut Screen) {
        for i in 0..MAX_PROJS {
            let p = &self.s.projs[i];
            if p.active == 0 {
                continue;
            }
            let spec = &WEAPONS[(p.weapon as usize).min(NUM_WEAPONS - 1)];
            self.trails[i].draw(s, if p.weapon == WEAPON_BERTHA { 2.8 } else { 2.0 }, spec.color, 0.72);

            if p.y < 6.0 {
                // High-altitude offscreen arrow indicator
                let ix = p.x.clamp(16.0, STAGE_W - 16.0);
                s.tri(
                    (ix, HUD_BOTTOM + 4.0),
                    (ix - 4.5, HUD_BOTTOM + 12.0),
                    (ix + 4.5, HUD_BOTTOM + 12.0),
                    spec.color,
                    0.92,
                );
                continue;
            }

            if p.weapon == WEAPON_ROLLER {
                let r = 4.2;
                s.disc(p.x, p.y - 2.0, r, C_ORANGE, 1.0);
                s.ring(p.x, p.y - 2.0, r, 1.1, C_WHITE, 0.8);
                let ang = p.roll_dist * 0.28 * p.roll_dir as f32;
                s.disc(p.x + ang.cos() * 1.8, p.y - 2.0 + ang.sin() * 1.8, 1.2, C_GOLD, 0.95);
            } else if p.weapon == WEAPON_BERTHA {
                s.disc_grad(p.x, p.y, 7.5, C_ORANGE, C_RED, 0.65, 0.0);
                s.disc(p.x, p.y, 4.4, C_RED, 1.0);
                s.disc(p.x - 1.0, p.y - 1.0, 2.0, C_GOLD, 0.95);
            } else if p.weapon == WEAPON_SPLIT {
                s.disc_grad(p.x, p.y, 6.0, C_CYAN, C_WHITE, 0.55, 0.0);
                s.disc(p.x, p.y, 3.1, C_CYAN, 1.0);
                s.disc(p.x, p.y, 1.4, C_WHITE, 0.95);
            } else {
                s.disc(p.x, p.y, 3.0, C_WHITE, 1.0);
                s.ring(p.x, p.y, 3.2, 0.9, C_GOLD, 0.85);
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top console backing strip
        s.rect(vx0, vy0.min(0.0), vx1 - vx0, (HUD_BOTTOM - vy0.min(0.0)).max(HUD_BOTTOM), 0.0, C_HUD_BG, 0.84);
        s.line(vx0, HUD_BOTTOM, vx1, HUD_BOTTOM, 1.0, C_HUD_BORDER, 0.85);

        // Row 1: Player HP + Fuel | Round/Score | Wind | CPU HP | Restart button
        // Player HP + Fuel
        s.rect(8.0, 5.0, 138.0, 25.0, 4.0, C_HUD_PANEL, 0.92);
        s.rect_outline(8.0, 5.0, 138.0, 25.0, 4.0, 0.75, C_PLAYER_MAIN, 0.85);
        let p_hp_str = format!("YOU {}", self.s.player.hp.max(0));
        s.text(&p_hp_str, 13.0, 13.0, 8.8, C_WHITE, 1.0);
        let p_hp_frac = (self.s.player.hp.max(0) as f32 / self.s.player.max_hp.max(1) as f32).clamp(0.0, 1.0);
        s.rect(62.0, 9.0, 78.0, 7.0, 2.0, C_BLACK, 0.7);
        s.rect(63.0, 10.0, 76.0 * p_hp_frac, 5.0, 1.5, hex(0x42e068), 0.95);

        let fuel_frac = (self.s.player.fuel / TURN_FUEL).clamp(0.0, 1.0);
        s.text("FUEL", 13.0, 23.5, 7.2, C_GOLD, 0.92);
        s.rect(42.0, 20.5, 98.0, 5.5, 1.5, C_BLACK, 0.65);
        s.rect(43.0, 21.3, 96.0 * fuel_frac, 3.8, 1.2, C_GOLD, 0.95);

        // Round, difficulty & score
        s.rect(150.0, 5.0, 102.0, 25.0, 4.0, C_HUD_PANEL, 0.92);
        s.rect_outline(150.0, 5.0, 102.0, 25.0, 4.0, 0.75, C_HUD_BORDER, 0.8);
        let mode_lbl = if self.is_hard() { "HARD" } else { "NORM" };
        let rnd_str = format!("RND {}/{} {}", self.s.round, MAX_ROUNDS, mode_lbl);
        s.text_c(&rnd_str, 201.0, 13.0, 8.0, C_HUD_ACTIVE, 1.0);
        let scr_str = format!("PTS {}", self.s.score);
        s.text_c(&scr_str, 201.0, 23.5, 8.2, C_WHITE, 0.95);

        // Wind gauge
        s.rect(256.0, 5.0, 104.0, 25.0, 4.0, C_HUD_PANEL, 0.92);
        s.rect_outline(256.0, 5.0, 104.0, 25.0, 4.0, 0.75, C_HUD_BORDER, 0.8);
        let w_abs = self.s.wind.abs().round() as i32;
        let wind_str = if self.s.wind > 0.6 {
            format!("WIND {} >", w_abs)
        } else if self.s.wind < -0.6 {
            format!("< WIND {}", w_abs)
        } else {
            "WIND 0".to_string()
        };
        s.text_c(&wind_str, 308.0, 12.5, 8.0, C_CYAN, 1.0);
        s.rect(264.0, 20.0, 88.0, 5.5, 2.0, C_BLACK, 0.7);
        s.line(308.0, 19.0, 308.0, 26.5, 0.7, C_WHITE, 0.55);
        let w_frac = (self.s.wind / 56.0).clamp(-1.0, 1.0);
        if w_frac >= 0.0 {
            s.rect(308.0, 20.8, 42.0 * w_frac, 4.0, 1.0, C_CYAN, 0.95);
        } else {
            let bw = 42.0 * (-w_frac);
            s.rect(308.0 - bw, 20.8, bw, 4.0, 1.0, C_CYAN, 0.95);
        }

        // CPU HP
        s.rect(364.0, 5.0, 140.0, 25.0, 4.0, C_HUD_PANEL, 0.92);
        s.rect_outline(364.0, 5.0, 140.0, 25.0, 4.0, 0.75, C_CPU_MAIN, 0.85);
        let cpu_hp_str = format!("CPU {}", self.s.cpu.hp.max(0));
        s.text(&cpu_hp_str, 370.0, 13.0, 8.8, C_WHITE, 1.0);
        let c_hp_frac = (self.s.cpu.hp.max(0) as f32 / self.s.cpu.max_hp.max(1) as f32).clamp(0.0, 1.0);
        s.rect(418.0, 9.0, 80.0, 7.0, 2.0, C_BLACK, 0.7);
        s.rect(419.0, 10.0, 78.0 * c_hp_frac, 5.0, 1.5, C_RED, 0.95);
        let rank_lbl = match self.s.round {
            1 => "SCOUT",
            2 => "IRONCLAD",
            _ => "COMMANDER",
        };
        s.text_c(rank_lbl, 434.0, 23.5, 7.2, C_CPU_LITE, 0.9);

        // Top-right Restart button
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Row 2: Angle, Power, Weapons, FIRE
        let player_turn = self.s.phase == PHASE_PLAYER_AIM;
        let console_alpha = if player_turn { 1.0 } else { 0.62 };

        // Angle stepper + slider
        s.rect(ANG_DEC_RECT.0, ANG_DEC_RECT.1, ANG_DEC_RECT.2, ANG_DEC_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            ANG_DEC_RECT.0,
            ANG_DEC_RECT.1,
            ANG_DEC_RECT.2,
            ANG_DEC_RECT.3,
            4.0,
            0.65,
            C_HUD_BORDER,
            console_alpha,
        );
        s.text_c("-", ANG_DEC_RECT.0 + 9.0, ANG_DEC_RECT.1 + 12.0, 11.0, C_WHITE, console_alpha);

        s.rect(ANG_TRACK_RECT.0, ANG_TRACK_RECT.1, ANG_TRACK_RECT.2, ANG_TRACK_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            ANG_TRACK_RECT.0,
            ANG_TRACK_RECT.1,
            ANG_TRACK_RECT.2,
            ANG_TRACK_RECT.3,
            4.0,
            0.65,
            C_HUD_ACTIVE,
            console_alpha * 0.85,
        );
        let ang_frac = (self.s.player.angle_deg / 180.0).clamp(0.0, 1.0);
        s.rect(ANG_TRACK_RECT.0 + 3.0, ANG_TRACK_RECT.1 + 16.0, ANG_TRACK_RECT.2 - 6.0, 4.0, 1.5, C_BLACK, 0.7);
        s.rect(
            ANG_TRACK_RECT.0 + 3.0,
            ANG_TRACK_RECT.1 + 16.0,
            (ANG_TRACK_RECT.2 - 6.0) * ang_frac,
            4.0,
            1.5,
            C_HUD_ACTIVE,
            console_alpha,
        );
        let ang_knob = ANG_TRACK_RECT.0 + 3.0 + (ANG_TRACK_RECT.2 - 6.0) * ang_frac;
        s.disc(ang_knob, ANG_TRACK_RECT.1 + 18.0, 3.5, C_WHITE, console_alpha);
        let ang_str = format!("ANG {}deg", self.s.player.angle_deg.round() as i32);
        s.text_c(
            &ang_str,
            ANG_TRACK_RECT.0 + ANG_TRACK_RECT.2 * 0.5,
            ANG_TRACK_RECT.1 + 8.5,
            8.2,
            C_WHITE,
            console_alpha,
        );

        s.rect(ANG_INC_RECT.0, ANG_INC_RECT.1, ANG_INC_RECT.2, ANG_INC_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            ANG_INC_RECT.0,
            ANG_INC_RECT.1,
            ANG_INC_RECT.2,
            ANG_INC_RECT.3,
            4.0,
            0.65,
            C_HUD_BORDER,
            console_alpha,
        );
        s.text_c("+", ANG_INC_RECT.0 + 9.0, ANG_INC_RECT.1 + 12.0, 11.0, C_WHITE, console_alpha);

        // Power stepper + slider
        s.rect(PWR_DEC_RECT.0, PWR_DEC_RECT.1, PWR_DEC_RECT.2, PWR_DEC_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            PWR_DEC_RECT.0,
            PWR_DEC_RECT.1,
            PWR_DEC_RECT.2,
            PWR_DEC_RECT.3,
            4.0,
            0.65,
            C_HUD_BORDER,
            console_alpha,
        );
        s.text_c("-", PWR_DEC_RECT.0 + 9.0, PWR_DEC_RECT.1 + 12.0, 11.0, C_WHITE, console_alpha);

        s.rect(PWR_TRACK_RECT.0, PWR_TRACK_RECT.1, PWR_TRACK_RECT.2, PWR_TRACK_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            PWR_TRACK_RECT.0,
            PWR_TRACK_RECT.1,
            PWR_TRACK_RECT.2,
            PWR_TRACK_RECT.3,
            4.0,
            0.65,
            C_ORANGE,
            console_alpha * 0.85,
        );
        let pwr_frac = ((self.s.player.power - 5.0) / 95.0).clamp(0.0, 1.0);
        s.rect(PWR_TRACK_RECT.0 + 3.0, PWR_TRACK_RECT.1 + 16.0, PWR_TRACK_RECT.2 - 6.0, 4.0, 1.5, C_BLACK, 0.7);
        s.rect(
            PWR_TRACK_RECT.0 + 3.0,
            PWR_TRACK_RECT.1 + 16.0,
            (PWR_TRACK_RECT.2 - 6.0) * pwr_frac,
            4.0,
            1.5,
            C_ORANGE,
            console_alpha,
        );
        let pwr_knob = PWR_TRACK_RECT.0 + 3.0 + (PWR_TRACK_RECT.2 - 6.0) * pwr_frac;
        s.disc(pwr_knob, PWR_TRACK_RECT.1 + 18.0, 3.5, C_WHITE, console_alpha);
        let pwr_str = format!("PWR {}", self.s.player.power.round() as i32);
        s.text_c(
            &pwr_str,
            PWR_TRACK_RECT.0 + PWR_TRACK_RECT.2 * 0.5,
            PWR_TRACK_RECT.1 + 8.5,
            8.2,
            C_WHITE,
            console_alpha,
        );

        s.rect(PWR_INC_RECT.0, PWR_INC_RECT.1, PWR_INC_RECT.2, PWR_INC_RECT.3, 4.0, C_HUD_PANEL, console_alpha);
        s.rect_outline(
            PWR_INC_RECT.0,
            PWR_INC_RECT.1,
            PWR_INC_RECT.2,
            PWR_INC_RECT.3,
            4.0,
            0.65,
            C_HUD_BORDER,
            console_alpha,
        );
        s.text_c("+", PWR_INC_RECT.0 + 9.0, PWR_INC_RECT.1 + 12.0, 11.0, C_WHITE, console_alpha);

        // 4 Weapon selector pills
        for i in 0..NUM_WEAPONS {
            let wr = Self::weapon_rect(i);
            let sel = self.s.weapon_idx as usize == i;
            let hov = self.hover_weapon == Some(i);
            let has_ammo = self.s.ammo[i] > 0;
            let fill = if sel {
                mix(WEAPONS[i].color, C_HUD_PANEL, 0.72)
            } else if hov && has_ammo {
                mix(C_WHITE, C_HUD_PANEL, 0.85)
            } else {
                C_HUD_PANEL
            };
            let border = if sel { WEAPONS[i].color } else { C_HUD_BORDER };
            let a = if has_ammo { console_alpha } else { 0.35 };
            s.rect(wr.0, wr.1, wr.2, wr.3, 4.0, fill, a);
            s.rect_outline(wr.0, wr.1, wr.2, wr.3, 4.0, if sel { 1.1 } else { 0.65 }, border, a);
            s.text_c(WEAPONS[i].short, wr.0 + wr.2 * 0.5, wr.1 + 8.0, 7.4, WEAPONS[i].color, a);
            let ammo_str = if i == 0 { "INF".to_string() } else { format!("x{}", self.s.ammo[i]) };
            s.text_c(&ammo_str, wr.0 + wr.2 * 0.5, wr.1 + 17.5, 7.4, C_WHITE, a);
        }

        // FIRE / SPLIT / STATUS button
        let can_split = self.s.phase == PHASE_PROJECTILE_FLIGHT
            && self
                .s
                .projs
                .iter()
                .any(|p| p.active != 0 && p.weapon == WEAPON_SPLIT && p.split_done == 0 && p.age >= 0.10);
        let (fire_lbl, fire_col) = if can_split {
            ("SPLIT!", C_CYAN)
        } else if player_turn {
            ("FIRE!", C_ORANGE)
        } else if self.s.phase == PHASE_CPU_THINK {
            ("CPU...", C_CPU_MAIN)
        } else {
            ("...", C_HUD_BORDER)
        };
        let fire_bg = if player_turn || can_split {
            if self.hover_fire {
                mix(C_WHITE, fire_col, 0.82)
            } else {
                mix(C_BLACK, fire_col, 0.78)
            }
        } else {
            C_HUD_PANEL
        };
        s.rect(FIRE_BTN_RECT.0, FIRE_BTN_RECT.1, FIRE_BTN_RECT.2, FIRE_BTN_RECT.3, 5.0, fire_bg, 0.95);
        s.rect_outline(FIRE_BTN_RECT.0, FIRE_BTN_RECT.1, FIRE_BTN_RECT.2, FIRE_BTN_RECT.3, 5.0, 1.0, fire_col, 0.95);
        s.text_c(
            fire_lbl,
            FIRE_BTN_RECT.0 + FIRE_BTN_RECT.2 * 0.5,
            FIRE_BTN_RECT.1 + FIRE_BTN_RECT.3 * 0.5,
            10.2,
            C_WHITE,
            1.0,
        );

        // Status banners
        if self.s.phase == PHASE_ROUND_CLEAR {
            s.rect(165.0, 148.0, 220.0, 48.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(165.0, 148.0, 220.0, 48.0, 8.0, 1.2, C_GOLD, 0.95);
            s.text_c("TANK DESTROYED!", 275.0, 165.0, 13.0, C_GOLD, 1.0);
            let next_str = format!("ADVANCING TO ROUND {}", (self.s.round + 1).min(MAX_ROUNDS));
            s.text_c(&next_str, 275.0, 183.0, 9.2, C_WHITE, 0.95);
        } else if self.s.phase == PHASE_ENDED {
            s.rect(155.0, 142.0, 240.0, 56.0, 8.0, C_HUD_BG, 0.90);
            let col = if self.s.won != 0 { C_GOLD } else { C_RED };
            s.rect_outline(155.0, 142.0, 240.0, 56.0, 8.0, 1.2, col, 0.95);
            let title = if self.s.won != 0 { "CAMPAIGN VICTORY!" } else { "TANK DESTROYED!" };
            s.text_c(title, 275.0, 162.0, 13.5, col, 1.0);
            let sub = format!("WINS {}  DMG {}  PRESS R", self.s.wins, self.s.total_damage);
            s.text_c(&sub, 275.0, 182.0, 9.0, C_WHITE, 0.95);
        }

        // Portrait extra headroom & footer telemetry framing
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_HUD_ACTIVE, 0.45);
            s.rect(14.0, STAGE_H + 18.0, STAGE_W - 28.0, 60.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(14.0, STAGE_H + 18.0, STAGE_W - 28.0, 60.0, 8.0, 0.9, C_HUD_BORDER, 0.8);
            let wep_name = WEAPONS[self.s.weapon_idx as usize].name;
            let info = format!("WEAPON: {}   |   LEFT/RIGHT: DRIVE   UP/DOWN: AIM   B: CYCLE", wep_name.to_uppercase());
            s.text_c(&info, STAGE_W * 0.5, STAGE_H + 37.0, 9.0, C_WHITE, 0.95);
            let sub = format!(
                "DRAG SKY TO AIM & SET POWER  |  SPACE / FIRE TO SHOOT  |  TIME {}",
                wg::clock(self.s.elapsed_ms)
            );
            s.text_c(&sub, STAGE_W * 0.5, STAGE_H + 58.0, 8.4, C_GOLD, 0.92);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_HUD_ACTIVE, 0.4);
            s.text_c("TANKS ARTILLERY", STAGE_W * 0.5, -22.0, 13.5, C_GOLD, 0.9);
        }
    }
}

impl Game for ArtilleryTanks {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = ArtilleryTanks {
            s: Save::default(),
            trails: [Trail::new(), Trail::new(), Trail::new(), Trail::new()],
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_weapon: None,
            hover_fire: false,
            drag_mode: DRAG_NONE,
            turn_pulse: 0.0,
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
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_weapon = None;
        self.hover_fire = false;
        self.drag_mode = DRAG_NONE;
        self.turn_pulse = 0.0;
        self.setup_round(1, false);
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
        self.s.cloud_phase += dt_s * 12.0;
        self.turn_pulse = (self.turn_pulse + dt_s * 5.0) % TAU;

        if self.s.phase == PHASE_ENDED {
            self.step_tanks_settle(dt_s, dt_ms);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        let mut events = 0u32;

        match self.s.phase {
            PHASE_PLAYER_AIM => {
                // Drive tank left/right with fuel
                let dir_x = ((input.held & wg::RIGHT != 0) as i32) - ((input.held & wg::LEFT != 0) as i32);
                if dir_x != 0 && self.s.player.fuel > 0.0 && self.s.player.on_ground != 0 {
                    let nx = (self.s.player.x + dir_x as f32 * DRIVE_SPEED * dt_s).clamp(16.0, STAGE_W - 16.0);
                    let sep_ok = (nx - self.s.cpu.x).abs() >= 25.0 || self.s.cpu.alive == 0;
                    let ny = self.terrain_y(nx);
                    let dx = (nx - self.s.player.x).abs().max(0.001);
                    let climb_slope = (self.s.player.y - ny) / dx;
                    if sep_ok && climb_slope <= 1.8 {
                        self.s.player.x = nx;
                        self.s.player.y = ny;
                        self.s.player.fuel = (self.s.player.fuel - FUEL_BURN_RATE * dt_s).max(0.0);
                        self.s.player.wheel_phase = (self.s.player.wheel_phase + dir_x as f32 * dt_s * 9.0) % TAU;
                    }
                }

                // Adjust turret angle 0..=180
                let aim_dir = ((input.held & wg::UP != 0) as i32) - ((input.held & wg::DOWN != 0) as i32);
                if aim_dir != 0 {
                    self.s.player.angle_deg =
                        (self.s.player.angle_deg + aim_dir as f32 * AIM_DEG_PER_SEC * dt_s).clamp(0.0, 180.0);
                }

                // Cycle weapons with B
                if input.pressed & wg::B != 0 {
                    self.cycle_weapon(1);
                    events |= wg::EV_BLIP;
                }

                // Settle & tilt update
                self.step_tanks_settle(dt_s, dt_ms);

                // Fire with A / Space
                if input.pressed & wg::A != 0 {
                    events |= self.fire_player();
                }
            }
            PHASE_PROJECTILE_FLIGHT => {
                if input.pressed & wg::A != 0 && self.try_split_active() {
                    events |= wg::EV_BLIP;
                }
                events |= self.step_projectiles(dt_s);
                self.step_tanks_settle(dt_s, dt_ms);
            }
            PHASE_SETTLE => {
                let falling = self.step_tanks_settle(dt_s, dt_ms);
                self.s.phase_timer -= dt_s;
                if !falling && self.s.phase_timer <= 0.0 {
                    if self.s.player.hp <= 0 || self.s.player.alive == 0 {
                        self.s.player.alive = 0;
                        self.s.phase = PHASE_ENDED;
                        self.s.won = 0;
                        let (px, py) = (self.s.player.x, self.s.player.y - 8.0);
                        self.fx.burst(&mut self.s.rng, px, py, 32, 160.0, 5.0, 720, C_ORANGE, 85.0);
                        self.fx.burst(&mut self.s.rng, px, py, 16, 110.0, 4.0, 560, C_YELLOW, 50.0);
                        self.shake.trigger(8.5, 420);
                        self.popups.push("DEFEATED!", px, py - 24.0, 13.0, C_RED, 1100);
                        if self.s.gameover_emitted == 0 {
                            self.s.gameover_emitted = 1;
                            return events | wg::EV_GAMEOVER | wg::EV_LOSE;
                        }
                    } else if self.s.cpu.hp <= 0 || self.s.cpu.alive == 0 {
                        self.s.cpu.alive = 0;
                        self.s.wins = self.s.wins.saturating_add(1);
                        self.s.score = self.s.score.saturating_add(5000);
                        self.s.best = self.s.best.max(self.s.score);
                        let (cx, cy) = (self.s.cpu.x, self.s.cpu.y - 8.0);
                        self.fx.burst(&mut self.s.rng, cx, cy, 36, 175.0, 5.2, 750, C_ORANGE, 85.0);
                        self.fx.burst(&mut self.s.rng, cx, cy, 20, 125.0, 4.0, 580, C_GOLD, 50.0);
                        self.shake.trigger(9.0, 450);

                        if self.s.round >= MAX_ROUNDS {
                            self.s.phase = PHASE_ENDED;
                            self.s.won = 1;
                            self.popups.push("VICTORY!", cx, cy - 26.0, 14.0, C_GOLD, 1200);
                            if self.s.gameover_emitted == 0 {
                                self.s.gameover_emitted = 1;
                                return events | wg::EV_GAMEOVER | wg::EV_WIN;
                            }
                        } else {
                            self.s.phase = PHASE_ROUND_CLEAR;
                            self.s.phase_timer = 1.35;
                            self.popups.push("+5000 KILL!", cx, cy - 24.0, 12.5, C_GOLD, 1000);
                        }
                    } else {
                        // Next turn
                        self.s.turn = 1 - self.s.turn;
                        self.shift_wind();
                        if self.s.turn == 0 {
                            self.s.player.fuel = TURN_FUEL;
                            self.s.phase = PHASE_PLAYER_AIM;
                        } else {
                            self.plan_cpu_turn();
                        }
                    }
                }
            }
            PHASE_CPU_THINK => {
                self.step_tanks_settle(dt_s, dt_ms);
                self.s.cpu_think_timer -= dt_s;

                // Slew CPU barrel & power smoothly
                let step_ang = 110.0 * dt_s;
                self.s.cpu.angle_deg = tween::approach(self.s.cpu.angle_deg, self.s.cpu_target_angle, step_ang);
                self.s.cpu.power = tween::approach(self.s.cpu.power, self.s.cpu_target_power, 85.0 * dt_s);
                if (self.s.cpu.x - self.s.cpu_target_x).abs() > 1.0 && self.s.cpu.fuel > 0.0 {
                    let dir = (self.s.cpu_target_x - self.s.cpu.x).signum();
                    let nx = (self.s.cpu.x + dir * DRIVE_SPEED * dt_s).clamp(18.0, STAGE_W - 18.0);
                    if (nx - self.s.player.x).abs() >= 25.0 {
                        let ny = self.terrain_y(nx);
                        let dx = (nx - self.s.cpu.x).abs().max(0.001);
                        if (self.s.cpu.y - ny) / dx <= 1.6 {
                            self.s.cpu.x = nx;
                            self.s.cpu.y = ny;
                            self.s.cpu.fuel = (self.s.cpu.fuel - FUEL_BURN_RATE * dt_s).max(0.0);
                            self.s.cpu.wheel_phase = (self.s.cpu.wheel_phase + dir * dt_s * 9.0) % TAU;
                        }
                    }
                }

                if self.s.cpu_think_timer <= 0.0
                    && (self.s.cpu.angle_deg - self.s.cpu_target_angle).abs() < 0.8
                    && (self.s.cpu.power - self.s.cpu_target_power).abs() < 0.8
                {
                    events |= self.fire_tank(1);
                }
            }
            PHASE_ROUND_CLEAR => {
                self.step_tanks_settle(dt_s, dt_ms);
                self.s.phase_timer -= dt_s;
                if self.s.phase_timer <= 0.0 {
                    let next_r = self.s.round + 1;
                    self.setup_round(next_r, true);
                    events |= wg::EV_BLIP;
                }
            }
            _ => {}
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_weapon = None;
        self.hover_fire = false;
        if p.inside {
            for i in 0..NUM_WEAPONS {
                if hit_rect(p.x, p.y, Self::weapon_rect(i)) {
                    self.hover_weapon = Some(i);
                    break;
                }
            }
            self.hover_fire = hit_rect(p.x, p.y, FIRE_BTN_RECT);
        }

        if p.pressed & wg::M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                self.start(next_seed);
                return wg::EV_BLIP;
            }

            if self.s.phase == PHASE_PROJECTILE_FLIGHT {
                if (hit_rect(p.x, p.y, FIRE_BTN_RECT) || p.y > HUD_BOTTOM) && self.try_split_active() {
                    return wg::EV_BLIP;
                }
                return 0;
            }

            if self.s.phase == PHASE_PLAYER_AIM && p.inside {
                if hit_rect(p.x, p.y, ANG_DEC_RECT) {
                    self.s.player.angle_deg = (self.s.player.angle_deg - 2.0).clamp(0.0, 180.0);
                    return wg::EV_BLIP;
                }
                if hit_rect(p.x, p.y, ANG_INC_RECT) {
                    self.s.player.angle_deg = (self.s.player.angle_deg + 2.0).clamp(0.0, 180.0);
                    return wg::EV_BLIP;
                }
                if hit_rect(p.x, p.y, ANG_TRACK_RECT) {
                    self.drag_mode = DRAG_ANGLE;
                    let t = ((p.x - (ANG_TRACK_RECT.0 + 3.0)) / (ANG_TRACK_RECT.2 - 6.0)).clamp(0.0, 1.0);
                    self.s.player.angle_deg = (t * 180.0).clamp(0.0, 180.0);
                    return 0;
                }
                if hit_rect(p.x, p.y, PWR_DEC_RECT) {
                    self.s.player.power = (self.s.player.power - 3.0).clamp(5.0, 100.0);
                    return wg::EV_BLIP;
                }
                if hit_rect(p.x, p.y, PWR_INC_RECT) {
                    self.s.player.power = (self.s.player.power + 3.0).clamp(5.0, 100.0);
                    return wg::EV_BLIP;
                }
                if hit_rect(p.x, p.y, PWR_TRACK_RECT) {
                    self.drag_mode = DRAG_POWER;
                    let t = ((p.x - (PWR_TRACK_RECT.0 + 3.0)) / (PWR_TRACK_RECT.2 - 6.0)).clamp(0.0, 1.0);
                    self.s.player.power = (5.0 + t * 95.0).clamp(5.0, 100.0);
                    return 0;
                }
                for i in 0..NUM_WEAPONS {
                    if hit_rect(p.x, p.y, Self::weapon_rect(i)) {
                        if self.select_weapon(i) {
                            return wg::EV_BLIP;
                        }
                        return 0;
                    }
                }
                if hit_rect(p.x, p.y, FIRE_BTN_RECT) {
                    return self.fire_player();
                }
                if p.y > HUD_BOTTOM {
                    self.drag_mode = DRAG_AIM;
                    self.aim_from_point(p.x, p.y);
                    return 0;
                }
            }
        }

        if p.held & wg::M_LEFT != 0 && self.s.phase == PHASE_PLAYER_AIM {
            match self.drag_mode {
                DRAG_ANGLE => {
                    let t = ((p.x - (ANG_TRACK_RECT.0 + 3.0)) / (ANG_TRACK_RECT.2 - 6.0)).clamp(0.0, 1.0);
                    self.s.player.angle_deg = (t * 180.0).clamp(0.0, 180.0);
                }
                DRAG_POWER => {
                    let t = ((p.x - (PWR_TRACK_RECT.0 + 3.0)) / (PWR_TRACK_RECT.2 - 6.0)).clamp(0.0, 1.0);
                    self.s.player.power = (5.0 + t * 95.0).clamp(5.0, 100.0);
                }
                DRAG_AIM => {
                    self.aim_from_point(p.x, p.y);
                }
                _ => {}
            }
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.drag_mode = DRAG_NONE;
        }
        0
    }

    fn wheel(&mut self, lines: f32) -> u32 {
        if self.s.phase == PHASE_PLAYER_AIM && lines.abs() > 0.01 {
            self.s.player.power = (self.s.player.power - lines * 4.0).clamp(5.0, 100.0);
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        if self.s.phase != PHASE_PLAYER_AIM {
            return false;
        }
        match char::from_u32(code as u32) {
            Some('1') => self.select_weapon(0),
            Some('2') => self.select_weapon(1),
            Some('3') => self.select_weapon(2),
            Some('4') => self.select_weapon(3),
            Some('q' | '[') => {
                self.cycle_weapon(-1);
                true
            }
            Some('e' | ']') => {
                self.cycle_weapon(1);
                true
            }
            Some('+' | '=' | '.') => {
                self.s.player.power = (self.s.player.power + 3.0).clamp(5.0, 100.0);
                true
            }
            Some('-' | '_' | ',') => {
                self.s.player.power = (self.s.player.power - 3.0).clamp(5.0, 100.0);
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = self.s.theme + 1;
        s.background(bg_key, |s| self.draw_biome_bg(s));

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_clouds(s);
            self.draw_terrain(s);
            self.draw_tank(s, &self.s.player, false, self.s.phase == PHASE_PLAYER_AIM);
            self.draw_tank(s, &self.s.cpu, true, self.s.phase == PHASE_CPU_THINK);
            self.draw_projectiles(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase == PHASE_PROJECTILE_FLIGHT
            || self.s.phase == PHASE_SETTLE
            || self.s.phase == PHASE_CPU_THINK
            || self.s.phase == PHASE_ROUND_CLEAR
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
            || self.s.player.recoil > 0.01
            || self.s.cpu.recoil > 0.01
            || self.s.player.hit_flash > 0.01
            || self.s.cpu.hit_flash > 0.01
    }

    fn picture(&mut self) -> u32 {
        let h = hash(0, bytes_of(&self.s));
        let ui_flags = [
            self.hover_icon.map_or(0u8, |_| 1u8),
            self.hover_weapon.map_or(255u8, |w| w as u8),
            self.hover_fire as u8,
            self.drag_mode as u8,
        ];
        hash(h, &ui_flags)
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
        self.s.phase == PHASE_ENDED
    }

    fn won(&self) -> bool {
        self.s.phase == PHASE_ENDED && self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.total_damage as i32,
            1 => self.s.shots_fired as i32,
            2 => self.s.wins as i32,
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
            || self.s.won > 1
            || self.s.phase > PHASE_ENDED
            || self.s.round == 0
            || self.s.round > MAX_ROUNDS
            || self.s.theme > 2
            || self.s.turn > 1
            || self.s.wins > MAX_ROUNDS
            || self.s.weapon_idx as usize >= NUM_WEAPONS
            || self.s.cpu_weapon_idx as usize >= NUM_WEAPONS
        {
            return false;
        }

        let scalars = [
            self.s.wind,
            self.s.wind_change,
            self.s.max_wind,
            self.s.phase_timer,
            self.s.cpu_think_timer,
            self.s.cpu_target_angle,
            self.s.cpu_target_power,
            self.s.cpu_target_x,
            self.s.last_shot_x,
            self.s.last_shot_y,
            self.s.cloud_phase,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.wind.abs() > 100.0
            || self.s.max_wind <= 0.0
            || self.s.max_wind > 100.0
            || !(0.0..=180.0).contains(&self.s.cpu_target_angle)
            || !(1.0..=100.0).contains(&self.s.cpu_target_power)
        {
            return false;
        }

        for &y in &self.s.terrain {
            if !y.is_finite() || !(TERRAIN_MIN_Y - 10.0..=STAGE_H + 20.0).contains(&y) {
                return false;
            }
        }

        for t in [&self.s.player, &self.s.cpu] {
            let tf = [t.x, t.y, t.vy, t.tilt, t.angle_deg, t.power, t.fuel, t.recoil, t.wheel_phase, t.hit_flash];
            if tf.iter().any(|v| !v.is_finite()) {
                return false;
            }
            if !(0.0..=STAGE_W).contains(&t.x)
                || !(0.0..=STAGE_H + 40.0).contains(&t.y)
                || t.vy.abs() > 800.0
                || t.tilt.abs() > 1.5
                || !(0.0..=180.0).contains(&t.angle_deg)
                || !(1.0..=100.0).contains(&t.power)
                || !(0.0..=TURN_FUEL).contains(&t.fuel)
                || !(0..=200).contains(&t.hp)
                || !(1..=200).contains(&t.max_hp)
                || t.alive > 1
                || t.on_ground > 1
            {
                return false;
            }
        }

        for c in &self.s.craters {
            if c.active > 1 || !c.x.is_finite() || !c.r.is_finite() || c.r < 0.0 {
                return false;
            }
        }
        for pr in &self.s.props {
            if pr.active > 1 || pr.kind > 3 || !pr.x.is_finite() || !pr.scale.is_finite() || pr.scale < 0.0 {
                return false;
            }
        }
        for p in &self.s.projs {
            if p.active > 1
                || p.mode > PROJ_ROLLING
                || p.weapon as usize >= NUM_WEAPONS
                || p.owner > 1
                || p.left_owner > 1
                || p.split_done > 1
                || (p.roll_dir != -1 && p.roll_dir != 0 && p.roll_dir != 1)
                || ![p.x, p.y, p.vx, p.vy, p.age, p.roll_dist, p.prev_y].iter().all(|v| v.is_finite())
            {
                return false;
            }
        }

        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        for (idx, tr) in self.trails.iter_mut().enumerate() {
            tr.reset();
            if self.s.projs[idx].active != 0 {
                tr.push(self.s.projs[idx].x, self.s.projs[idx].y, 0.0);
            }
        }
        self.hover_icon = None;
        self.hover_weapon = None;
        self.hover_fire = false;
        self.drag_mode = DRAG_NONE;
        true
    }
}

wg::game!(ArtilleryTanks);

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
    fn init_and_difficulty_option() {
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

        // Idle frames stay in aiming phase with zero score or gameover
        for _ in 0..10 {
            assert_eq!(wg_frame(0, 16), 0);
        }
        assert_eq!(wg_over(), 0);

        let norm_cpu_hp = WG_GAME.get().game.s.cpu.max_hp;
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let hard_cpu_hp = WG_GAME.get().game.s.cpu.max_hp;
        assert!(hard_cpu_hp > norm_cpu_hp, "Hard CPU HP {hard_cpu_hp} should exceed Normal {norm_cpu_hp}");
    }

    #[test]
    fn drive_aim_fire_cratering_and_damage_stats() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(101);
        wg_resize(800, 600);

        let start_x = WG_GAME.get().game.s.player.x;
        let start_fuel = WG_GAME.get().game.s.player.fuel;
        let start_ang = WG_GAME.get().game.s.player.angle_deg;

        // Drive right & adjust turret angle
        for _ in 0..12 {
            wg_frame((wg::RIGHT | wg::UP) as i32, 16);
        }
        {
            let g = &WG_GAME.get().game;
            assert!(g.s.player.x > start_x);
            assert!(g.s.player.fuel < start_fuel);
            assert!(g.s.player.angle_deg > start_ang);
        }

        // Cycle weapon with B
        let ev_wep = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_wep & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.weapon_idx, WEAPON_BERTHA);

        // Aim direct trajectory straight into CPU tank to guarantee hit + cratering
        let (dx, dy) = {
            let g = &mut WG_GAME.get().game;
            g.s.wind = 0.0;
            g.s.player.angle_deg = 135.0;
            g.s.player.power = 65.0;
            (g.s.cpu.x, g.s.cpu.y)
        };
        let terrain_before = WG_GAME.get().game.s.terrain;

        // Fire Big Bertha (weapon 1) with A
        let ev_fire = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_fire & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(1), 1);

        // Place shell right next to CPU to test crater carving & splash damage deterministically
        {
            let g = &mut WG_GAME.get().game;
            g.s.projs[0].x = dx;
            g.s.projs[0].y = dy - 3.0;
            g.s.projs[0].vx = 0.0;
            g.s.projs[0].vy = 20.0;
        }
        let mut saw_hit = false;
        for _ in 0..25 {
            let ev = wg_frame(0, 16);
            if (ev & wg::EV_HIT as i32) != 0 {
                saw_hit = true;
                break;
            }
        }
        assert!(saw_hit, "expected EV_HIT on projectile detonation");
        assert!(wg_stat(0) > 0, "expected positive Damage stat");
        assert!(wg_score() > 0, "expected positive score after hitting CPU");

        {
            let g = &WG_GAME.get().game;
            let idx = ((dx / DX).round() as usize).min(TERRAIN_N - 1);
            assert!(g.s.terrain[idx] > terrain_before[idx], "expected crater carved into terrain at impact");
        }
        // Let CPU tank settle smoothly into the newly carved crater
        for _ in 0..30 {
            wg_frame(0, 16);
        }
        let g = &WG_GAME.get().game;
        assert!(g.s.cpu.y > dy, "expected CPU tank to settle down into crater (was {dy}, now {})", g.s.cpu.y);
    }

    #[test]
    fn triple_split_and_roller_mechanics() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Select Triple Split (index 2) and fire
        assert!(WG_GAME.get().game.select_weapon(WEAPON_SPLIT as usize));
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        // Trigger manual mid-air split with A
        let ev_split = wg_frame(wg::A as i32, 16);
        assert_ne!(ev_split & wg::EV_BLIP as i32, 0);
        let active_bomblets = WG_GAME.get().game.s.projs.iter().filter(|p| p.active != 0).count();
        assert_eq!(active_bomblets, 3, "Triple Split must produce 3 active bomblets");

        // Test Roller rolling downhill before detonating
        wg_init(88);
        let (rx, ry) = {
            let g = &mut WG_GAME.get().game;
            g.select_weapon(WEAPON_ROLLER as usize);
            // Create a local slope downhill to the right around x=220..260 and valley at x=265
            for i in 50..80 {
                let x = terrain_x(i);
                g.s.terrain[i] = if x < 260.0 { 220.0 + (x - 200.0) * 0.6 } else { 256.0 - (x - 260.0) * 0.8 };
            }
            g.fire_player();
            g.s.projs[0].x = 220.0;
            g.s.projs[0].y = g.terrain_y(220.0) - 0.5;
            g.s.projs[0].vx = 15.0;
            g.s.projs[0].vy = 32.0;
            (220.0f32, g.terrain_y(220.0))
        };
        wg_frame(0, 16);
        assert_eq!(WG_GAME.get().game.s.projs[0].mode, PROJ_ROLLING);
        let mut rolled_x = rx;
        let mut detonated = false;
        for _ in 0..80 {
            let ev = wg_frame(0, 16);
            if WG_GAME.get().game.s.projs[0].active != 0 {
                rolled_x = WG_GAME.get().game.s.projs[0].x;
            }
            if (ev & wg::EV_HIT as i32) != 0 {
                detonated = true;
                break;
            }
        }
        assert!(rolled_x > rx + 5.0, "Roller should have rolled downhill from {rx}, reached {rolled_x}");
        assert!(detonated, "Roller must detonate when reaching uphill valley");
        let _ = ry;
    }

    #[test]
    fn win_and_lose_gameover_emitted_once() {
        let _g = lock_wg();
        wg_option(0, 0);

        // Lose case: player HP drops to 0 -> EV_GAMEOVER | EV_LOSE once
        wg_init(12);
        wg_resize(800, 600);
        {
            let g = &mut WG_GAME.get().game;
            g.s.player.hp = 0;
            g.s.player.alive = 0;
            g.s.phase = PHASE_SETTLE;
            g.s.phase_timer = 0.0;
        }
        let ev_lose = wg_frame(0, 16);
        assert_eq!(ev_lose, (wg::EV_GAMEOVER | wg::EV_LOSE) as i32);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }

        // Win case: defeat 3 CPU tanks -> wins == 3, EV_GAMEOVER | EV_WIN once
        wg_init(13);
        for round_idx in 1..=3u32 {
            assert_eq!(WG_GAME.get().game.s.round, round_idx);
            {
                let g = &mut WG_GAME.get().game;
                g.s.cpu.hp = 0;
                g.s.cpu.alive = 0;
                g.s.phase = PHASE_SETTLE;
                g.s.phase_timer = 0.0;
            }
            let ev = wg_frame(0, 16);
            if round_idx < 3 {
                assert_eq!(ev & wg::EV_GAMEOVER as i32, 0);
                assert_eq!(wg_over(), 0);
                // Advance past round-clear banner
                for _ in 0..95 {
                    wg_frame(0, 16);
                }
            } else {
                assert_eq!(ev, (wg::EV_GAMEOVER | wg::EV_WIN) as i32);
                assert_eq!(wg_over(), 1);
                assert_eq!(wg_won(), 1);
                assert_eq!(wg_stat(2), 3);
            }
        }
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
            assert_eq!(wg_won(), 1);
        }
    }

    #[test]
    fn save_restore_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(99);
        wg_resize(800, 600);
        wg_frame(wg::RIGHT as i32, 16);
        wg_frame(wg::A as i32, 16);
        for _ in 0..12 {
            wg_frame(0, 16);
        }
        // Carve a crater and score some damage
        WG_GAME.get().game.detonate(300.0, 260.0, WEAPON_BERTHA, 0);
        WG_GAME.get().game.s.total_damage = 42;
        WG_GAME.get().game.s.score = 4200;

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_terrain = WG_GAME.get().game.s.terrain;
        let saved_shots = wg_stat(1);

        // Mutate state
        wg_init(222);
        assert_eq!(wg_score(), 0);

        // Restore saved state
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), 4200);
        assert_eq!(wg_stat(0), 42);
        assert_eq!(wg_stat(1), saved_shots);
        assert_eq!(WG_GAME.get().game.s.terrain, saved_terrain);

        // 0xFF corrupt buffer must fail cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt buffer must also fail cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(55);
        wg_resize(800, 600);
        wg_frame(wg::A as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Test HUD restart key ('r') & pointer restart button
        WG_GAME.get().game.s.score = 1234;
        assert!(wg_key('r' as i32) != 0);
        assert_eq!(wg_score(), 0);

        // Test pointer click on top-right Restart button in 800x600
        wg_resize(800, 600);
        WG_GAME.get().game.s.score = 999;
        let (rx, ry) = restart_btn_px();
        wg_mouse(rx, ry, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(rx, ry, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
    }

    fn restart_btn_px() -> (i32, i32) {
        let rt = WG_GAME.get();
        let row = ArtilleryTanks::controls_row();
        let b = row[0];
        let (px, py) = rt.screen.px(b.x, b.y);
        (px.round() as i32, py.round() as i32)
    }
}
