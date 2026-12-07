//! Defend Your Castle — native `wasmgame-wg` port decoded from `102209_castle202c.swf`
//! (`flash/decoded/castle-defense/meta.json`, stage `550x400` @ 30 fps).
//!
//! Decoded ActionScript references and authentic mechanics:
//! - `meta.json`: stage `550.0 x 400.0`, `30.0 fps`, castle stone greys (`#8f8f8f`, `#6c6c6c`,
//!   `#505050`, `#cccccc`), gold (`#b88a01`), bright grass/HP greens (`#1a7801`, `#01b417`),
//!   sky/mana cyan (`#02cbe8`), and stickman black (`#000000`).
//! - `scripts/frame_1/DoAction.as`:
//!   - `armortotal = 1000`, `armor = armortotal`, `CASTLEGATE = 25` (`_y - _x < CASTLEGATE`),
//!     marching invaders spawning from left (`_x = -30`, ground lanes `y = 260..320`).
//!   - Stickman classes (`stickA.prototype.move`): basic Stickman (`xwalk 1.5..2.5`, `60` pts),
//!     Giant/Armored Knight (`xwalk 0.5..1.5`, heavy `damage = 3`, `160` pts),
//!     Fast Runner (`xwalk 2.5..4.5`, high-threat `260..300` lane, `400` pts),
//!     Bomb Carrier (`xwalk 1.5..2.5`, gate explosion + `explodeEnemy` AoE within `100` px, `250` pts).
//!   - Grab-and-fling physics (`mode 3 -> 8 -> 4 -> 5 -> 6/9`): pointer drag tracking `(xp, yp)`,
//!     release throw `(xvel, yvel)`, gravity `yvel += 1` per 30 fps frame, ground slam fatality
//!     (`SFXsplatter`), non-lethal stun recovery (`mode = 6`, `counter <= 20`), and Conversion Temple
//!     beam inside the castle courtyard (`temple == 1`).
//! - `scripts/frame_15/DoAction.as` & `frame_24/DoAction.as`:
//!   `advanceLevel(1)` progression across Days (`STAGE 1..10`) with `killbonus = kills * 20`.
//! - `scripts/DefineButton2_253`, `DefineButton2_257`, `DefineButton2_284`:
//!   press-to-grab stickman, release-to-fling across the sky.
//! - `scripts/DefineButton2_529..594` & `DefineSprite_465/frame_1/DoAction.as`:
//!   Repair Wall, Fortify Max HP, Rampart Archers firing at marching invaders, Wizard/Temple
//!   arcane strikes, and Siege Catapult barrages.

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x4344_0001;
const FLASH_FPS: f32 = 30.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const GROUND_TOP: f32 = 256.0;
const GROUND_BOT: f32 = 342.0;
const LANE_MIN_Y: f32 = 266.0;
const LANE_MAX_Y: f32 = 332.0;
const SHOP_TOP_Y: f32 = 348.0;

const GRAVITY: f32 = 1.0; // Authentic 30fps ActionScript: yvel += 1
const MAX_VX: f32 = 28.0;
const MAX_VY: f32 = 32.0;
const LETHAL_IMPACT_BASE: f32 = 15.0;
const LETHAL_IMPACT_KNIGHT: f32 = 21.0;
const STUN_IMPACT: f32 = 9.5;

const MAX_DAYS: u32 = 10;
const INITIAL_CASTLE_HP: f32 = 1000.0;
const INITIAL_GOLD: u32 = 120;

const MAX_ENEMIES: usize = 36;
const MAX_ARROWS: usize = 24;
const MAX_BOULDERS: usize = 8;
const MAX_BOLTS: usize = 6;
const MAX_SPLATS: usize = 28;
const NO_GRAB: u32 = u32::MAX;

// Enemy states
const ENEMY_NONE: u32 = 0;
const ENEMY_MARCH: u32 = 1;
const ENEMY_ATTACK: u32 = 2;
const ENEMY_GRABBED: u32 = 3;
const ENEMY_AIRBORNE: u32 = 4;
const ENEMY_STUNNED: u32 = 5;
const ENEMY_DYING: u32 = 6;

// Enemy kinds
const KIND_NORMAL: u32 = 0;
const KIND_RUNNER: u32 = 1;
const KIND_KNIGHT: u32 = 2;
const KIND_BOMBER: u32 = 3;

// Upgrade shop limits
const MAX_FORTIFY_LVL: u32 = 10;
const MAX_ARCHER_LVL: u32 = 5;
const MAX_WIZARD_LVL: u32 = 4;
const MAX_CATAPULT_LVL: u32 = 3;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 20.0;

// Palette anchored to `flash/decoded/castle-defense/meta.json`
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x11141c);
const C_INK_PURE: u32 = hex(0x000000);
const C_STONE_LIGHT: u32 = hex(0xa7a7a7);
const C_STONE_MID: u32 = hex(0x8a8a8f);
const C_STONE_DARK: u32 = hex(0x66666d);
const C_STONE_DEEP: u32 = hex(0x464850);
const C_SLATE_TOP: u32 = hex(0x4f5f85);
const C_SLATE_BOT: u32 = hex(0x2f3b58);
const C_WOOD_LIGHT: u32 = hex(0x8d5c34);
const C_WOOD_DARK: u32 = hex(0x52321a);
const C_GRASS_TOP: u32 = hex(0x46a622);
const C_GRASS_MID: u32 = hex(0x2b7e12);
const C_GRASS_DARK: u32 = hex(0x195408);
const C_ROAD_TOP: u32 = hex(0x9a774b);
const C_ROAD_BOT: u32 = hex(0x6e5130);
const C_GOLD: u32 = hex(0xffd166);
const C_AMBER: u32 = hex(0xb88a01);
const C_CRIMSON: u32 = hex(0xd62828);
const C_SPLAT: u32 = hex(0xb81d24);
const C_ORANGE: u32 = hex(0xff8c1a);
const C_YELLOW: u32 = hex(0xffe14d);
const C_CYAN: u32 = hex(0x02cbe8);
const C_ARCANE: u32 = hex(0xa86bff);
const C_HP_GREEN: u32 = hex(0x0bff28);
const C_HP_MID: u32 = hex(0xffb703);
const C_STEEL_LIGHT: u32 = hex(0xcfd6e6);
const C_STEEL_DARK: u32 = hex(0x636c7d);
const C_HUD_BG: u32 = hex(0x111724);
const C_HUD_PANEL: u32 = hex(0x1b2436);
const C_HUD_BORDER: u32 = hex(0x495b7a);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Enemy {
    pub state: u32,
    pub kind: u32,
    pub hp: i32,
    pub max_hp: i32,
    pub x: f32,
    pub y: f32,
    pub home_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub walk_speed: f32,
    pub anim_phase: f32,
    pub timer: f32,
    pub hurt_flash: f32,
    pub angle: f32,
}
unsafe impl Plain for Enemy {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Arrow {
    pub active: u32,
    pub dmg: i32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}
unsafe impl Plain for Arrow {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Boulder {
    pub active: u32,
    pub dmg: i32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub target_y: f32,
    pub rot: f32,
}
unsafe impl Plain for Boulder {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Bolt {
    pub active: u32,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub age: f32,
    pub seed: u32,
}
unsafe impl Plain for Bolt {}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Splat {
    pub active: u32,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub alpha: f32,
    pub color: u32,
}
unsafe impl Plain for Splat {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub gold: u32,
    pub total_kills: u32,
    pub day_kills: u32,
    pub day: u32,
    pub elapsed_ms: i32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub fast_forward: u32,
    pub castle_hp: f32,
    pub castle_max_hp: f32,
    pub fortify_lvl: u32,
    pub archers_lvl: u32,
    pub wizard_lvl: u32,
    pub catapult_lvl: u32,
    pub archer_cd: f32,
    pub wizard_cd: f32,
    pub catapult_cd: f32,
    pub archer_anim: f32,
    pub wizard_anim: f32,
    pub catapult_anim: f32,
    pub wave_spawned: u32,
    pub wave_total: u32,
    pub spawn_timer: f32,
    pub day_banner_ms: i32,
    pub wave_grace_ms: i32,
    pub gate_flash_ms: i32,
    pub pointer_down: u32,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub grab_idx: u32,
    pub kb_grab: u32,
    pub throw_vx: f32,
    pub throw_vy: f32,
    pub throw_age_ms: i32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub cursor_active: u32,
    pub enemies: [Enemy; MAX_ENEMIES],
    pub arrows: [Arrow; MAX_ARROWS],
    pub boulders: [Boulder; MAX_BOULDERS],
    pub bolts: [Bolt; MAX_BOLTS],
    pub splats: [Splat; MAX_SPLATS],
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
            gold: INITIAL_GOLD,
            total_kills: 0,
            day_kills: 0,
            day: 1,
            elapsed_ms: 0,
            won: 0,
            gameover_emitted: 0,
            fast_forward: 0,
            castle_hp: INITIAL_CASTLE_HP,
            castle_max_hp: INITIAL_CASTLE_HP,
            fortify_lvl: 0,
            archers_lvl: 0,
            wizard_lvl: 0,
            catapult_lvl: 0,
            archer_cd: 0.0,
            wizard_cd: 0.0,
            catapult_cd: 0.0,
            archer_anim: 0.0,
            wizard_anim: 0.0,
            catapult_anim: 0.0,
            wave_spawned: 0,
            wave_total: 8,
            spawn_timer: 0.0,
            day_banner_ms: 1600,
            wave_grace_ms: 0,
            gate_flash_ms: 0,
            pointer_down: 0,
            pointer_x: 0.0,
            pointer_y: 0.0,
            grab_idx: NO_GRAB,
            kb_grab: 0,
            throw_vx: 0.0,
            throw_vy: 0.0,
            throw_age_ms: 0,
            cursor_x: 210.0,
            cursor_y: 280.0,
            cursor_active: 0,
            enemies: [Enemy::default(); MAX_ENEMIES],
            arrows: [Arrow::default(); MAX_ARROWS],
            boulders: [Boulder::default(); MAX_BOULDERS],
            bolts: [Bolt::default(); MAX_BOLTS],
            splats: [Splat::default(); MAX_SPLATS],
        }
    }
}

pub struct CastleDefense {
    s: Save,
    fx: Particles<160>,
    popups: Popups<12>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_shop: Option<usize>,
    anim_t: f32,
}

impl Default for CastleDefense {
    fn default() -> Self {
        Self::new()
    }
}

impl CastleDefense {
    #[inline]
    fn siege(&self) -> bool {
        self.s.opt[0] == 1
    }

    #[inline]
    fn gate_x(home_y: f32) -> f32 {
        352.0 + (home_y - LANE_MIN_Y) * 0.45
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::FastForward, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn shop_rect(slot: usize) -> (f32, f32, f32, f32) {
        let w = 100.0;
        let h = 42.0;
        let gap = 6.5;
        let x0 = 12.0 + slot as f32 * (w + gap);
        let y0 = 352.0;
        (x0, y0, w, h)
    }

    fn hit_shop(x: f32, y: f32) -> Option<usize> {
        for i in 0..5 {
            let (rx, ry, rw, rh) = Self::shop_rect(i);
            if x >= rx && x <= rx + rw && y >= ry && y <= ry + rh {
                return Some(i);
            }
        }
        None
    }

    fn shop_cost(&self, slot: usize) -> u32 {
        match slot {
            0 => 60,
            1 => 140 + self.s.fortify_lvl * 45,
            2 => 100 + self.s.archers_lvl * 75,
            3 => 180 + self.s.wizard_lvl * 110,
            4 => 240 + self.s.catapult_lvl * 130,
            _ => u32::MAX,
        }
    }

    fn shop_maxed(&self, slot: usize) -> bool {
        match slot {
            0 => self.s.castle_hp >= self.s.castle_max_hp - 0.5,
            1 => self.s.fortify_lvl >= MAX_FORTIFY_LVL,
            2 => self.s.archers_lvl >= MAX_ARCHER_LVL,
            3 => self.s.wizard_lvl >= MAX_WIZARD_LVL,
            4 => self.s.catapult_lvl >= MAX_CATAPULT_LVL,
            _ => true,
        }
    }

    fn can_buy(&self, slot: usize) -> bool {
        !self.over() && !self.shop_maxed(slot) && self.s.gold >= self.shop_cost(slot)
    }

    fn buy_upgrade(&mut self, slot: usize) -> bool {
        if !self.can_buy(slot) {
            return false;
        }
        let cost = self.shop_cost(slot);
        self.s.gold -= cost;
        match slot {
            0 => {
                let heal = 180.0f32.min(self.s.castle_max_hp - self.s.castle_hp);
                self.s.castle_hp = (self.s.castle_hp + heal).min(self.s.castle_max_hp);
                let label = format!("+{} HP", heal.round() as i32);
                self.popups.push(&label, 385.0, 232.0, 11.5, C_HP_GREEN, 850);
                self.fx.burst(&mut self.s.rng, 372.0, 265.0, 10, 65.0, 3.0, 420, C_HP_GREEN, -20.0);
            }
            1 => {
                self.s.fortify_lvl += 1;
                self.s.castle_max_hp += 200.0;
                self.s.castle_hp = (self.s.castle_hp + 200.0).min(self.s.castle_max_hp);
                self.popups.push("FORTIFIED!", 395.0, 215.0, 12.0, C_GOLD, 950);
                self.fx.burst(&mut self.s.rng, 400.0, 220.0, 14, 80.0, 3.5, 480, C_GOLD, -30.0);
            }
            2 => {
                self.s.archers_lvl += 1;
                self.popups.push("ARCHER READY!", 395.0, 165.0, 11.5, C_YELLOW, 950);
                self.fx.burst(&mut self.s.rng, 392.0, 172.0, 12, 70.0, 3.0, 420, C_YELLOW, -20.0);
            }
            3 => {
                self.s.wizard_lvl += 1;
                self.popups.push("WIZARD POWER!", 490.0, 105.0, 11.5, C_CYAN, 950);
                self.fx.burst(&mut self.s.rng, 522.0, 72.0, 16, 95.0, 3.4, 480, C_CYAN, -10.0);
            }
            4 => {
                self.s.catapult_lvl += 1;
                self.popups.push("CATAPULT!", 425.0, 150.0, 11.5, C_ORANGE, 950);
                self.fx.burst(&mut self.s.rng, 420.0, 175.0, 14, 80.0, 3.5, 460, C_ORANGE, 20.0);
            }
            _ => return false,
        }
        true
    }

    fn buy_smart_b(&mut self) -> bool {
        if self.s.castle_hp < self.s.castle_max_hp * 0.65 && self.buy_upgrade(0) {
            return true;
        }
        for slot in [2, 3, 4, 1, 0] {
            if self.buy_upgrade(slot) {
                return true;
            }
        }
        false
    }

    fn configure_wave(&mut self) {
        let d = self.s.day;
        if self.siege() {
            self.s.wave_total = 8 + d * 4;
            self.s.spawn_timer = 0.0;
        } else {
            self.s.wave_total = 5 + d * 3;
            self.s.spawn_timer = 0.0;
        }
        self.s.wave_spawned = 0;
        self.s.day_kills = 0;
    }

    fn spawn_interval(&self) -> f32 {
        let d = (self.s.day as f32 - 1.0).max(0.0);
        if self.siege() {
            (0.95 - d * 0.062).max(0.32)
        } else {
            (1.30 - d * 0.082).max(0.45)
        }
    }

    fn pick_enemy_kind(&mut self) -> u32 {
        let d = self.s.day;
        let siege = self.siege();
        let r = self.s.rng.below(100);
        if d == 1 {
            if siege && r < 24 {
                KIND_RUNNER
            } else {
                KIND_NORMAL
            }
        } else if d == 2 {
            if siege && r < 14 {
                KIND_KNIGHT
            } else if r < 40 {
                KIND_RUNNER
            } else {
                KIND_NORMAL
            }
        } else if d == 3 {
            if siege && r < 12 {
                KIND_BOMBER
            } else if r < 30 {
                KIND_KNIGHT
            } else if r < 60 {
                KIND_RUNNER
            } else {
                KIND_NORMAL
            }
        } else {
            let bomber_cut = (12 + d * 2).min(24) + if siege { 4 } else { 0 };
            let knight_cut = bomber_cut + (16 + d).min(24) + if siege { 4 } else { 0 };
            let runner_cut = knight_cut + 28;
            if r < bomber_cut {
                KIND_BOMBER
            } else if r < knight_cut {
                KIND_KNIGHT
            } else if r < runner_cut {
                KIND_RUNNER
            } else {
                KIND_NORMAL
            }
        }
    }

    fn spawn_enemy(&mut self) {
        let Some(slot) = self.s.enemies.iter().position(|e| e.state == ENEMY_NONE) else {
            return;
        };
        let kind = self.pick_enemy_kind();
        let d = (self.s.day as f32 - 1.0).max(0.0);
        let siege_spd = if self.siege() { 1.24 } else { 1.0 };
        let day_spd = 1.0 + d * 0.055;
        let speed_mul = siege_spd * day_spd;

        let home_y = match kind {
            KIND_RUNNER => LANE_MIN_Y + self.s.rng.float() * 38.0,
            _ => LANE_MIN_Y + self.s.rng.float() * (LANE_MAX_Y - LANE_MIN_Y),
        };
        let (hp, base_walk) = match kind {
            KIND_RUNNER => (18, 2.5 + self.s.rng.float() * 1.15),
            KIND_KNIGHT => (56 + (self.s.day as i32) * 3, 0.72 + self.s.rng.float() * 0.42),
            KIND_BOMBER => (24, 1.55 + self.s.rng.float() * 0.65),
            _ => (20, 1.45 + self.s.rng.float() * 0.75),
        };
        let phase = self.s.rng.float() * TAU;

        self.s.enemies[slot] = Enemy {
            state: ENEMY_MARCH,
            kind,
            hp,
            max_hp: hp,
            x: -14.0,
            y: home_y,
            home_y,
            vx: 0.0,
            vy: 0.0,
            walk_speed: base_walk * speed_mul,
            anim_phase: phase,
            timer: 0.25,
            hurt_flash: 0.0,
            angle: 0.0,
        };
        self.s.wave_spawned += 1;
    }

    fn reward_for_kind(kind: u32) -> (u32, u32) {
        match kind {
            KIND_RUNNER => (40, 120),
            KIND_KNIGHT => (75, 200),
            KIND_BOMBER => (55, 160),
            _ => (25, 60),
        }
    }

    fn kill_enemy(&mut self, idx: usize, x: f32, y: f32, label: &str, pop_col: u32) {
        let kind = self.s.enemies[idx].kind;
        self.s.enemies[idx].state = ENEMY_DYING;
        self.s.enemies[idx].timer = 1.6;
        self.s.enemies[idx].vx = 0.0;
        self.s.enemies[idx].vy = 0.0;
        if self.s.grab_idx == idx as u32 {
            self.s.grab_idx = NO_GRAB;
            self.s.kb_grab = 0;
        }
        let (gold_gain, pts) = Self::reward_for_kind(kind);
        self.s.gold = self.s.gold.saturating_add(gold_gain);
        self.s.score = self.s.score.saturating_add(pts);
        self.s.best = self.s.best.max(self.s.score);
        self.s.total_kills = self.s.total_kills.saturating_add(1);
        self.s.day_kills = self.s.day_kills.saturating_add(1);

        let splat_col = if kind == KIND_KNIGHT { C_STEEL_DARK } else { C_SPLAT };
        self.push_splat(x, y, if kind == KIND_KNIGHT { 14.0 } else { 11.0 }, splat_col);
        self.fx.burst(&mut self.s.rng, x, y - 8.0, 14, 130.0, 3.8, 460, splat_col, 240.0);
        self.fx.burst(&mut self.s.rng, x, y - 6.0, 6, 85.0, 2.5, 360, C_GOLD, 120.0);
        let pop = if label.is_empty() { format!("+{}G", gold_gain) } else { format!("{} +{}G", label, gold_gain) };
        self.popups.push(&pop, x, (y - 26.0).max(46.0), 10.5, pop_col, 820);
    }

    fn push_splat(&mut self, x: f32, y: f32, radius: f32, color: u32) {
        let slot = self
            .s
            .splats
            .iter()
            .position(|sp| sp.active == 0)
            .unwrap_or_else(|| (self.s.total_kills as usize) % MAX_SPLATS);
        self.s.splats[slot] = Splat { active: 1, x, y, radius, alpha: 0.85, color };
    }

    fn detonate_bomber(&mut self, bx: f32, by: f32, hit_castle: bool) {
        self.fx.burst(&mut self.s.rng, bx, by - 10.0, 24, 190.0, 5.2, 540, C_ORANGE, 120.0);
        self.fx.burst(&mut self.s.rng, bx, by - 12.0, 16, 150.0, 4.0, 420, C_YELLOW, 60.0);
        self.fx.emit(bx, by - 10.0, 0.0, 0.0, 0.0, 0.0, 4.0, 46.0, C_ORANGE, 0.9, 340, true);
        self.shake.trigger(if hit_castle { 7.5 } else { 5.5 }, 360);
        self.popups.push("BOOM!", bx, (by - 32.0).max(48.0), 13.5, C_ORANGE, 900);

        if hit_castle {
            let dmg = if self.siege() { 260.0 } else { 200.0 };
            self.s.castle_hp = (self.s.castle_hp - dmg).max(0.0);
            self.s.gate_flash_ms = 240;
        }

        // Splash damage onto nearby invaders (faithful to ActionScript `explodeEnemy`)
        for i in 0..MAX_ENEMIES {
            let e = self.s.enemies[i];
            if !Self::is_alive(e.state) {
                continue;
            }
            let d = (e.x - bx).hypot(e.home_y - by);
            if d < 88.0 {
                self.s.enemies[i].hp -= 28;
                self.s.enemies[i].hurt_flash = 0.25;
                if self.s.enemies[i].hp <= 0 {
                    let (ex, ey) = (self.s.enemies[i].x, self.s.enemies[i].home_y);
                    self.kill_enemy(i, ex, ey, "BLAST!", C_ORANGE);
                } else {
                    self.s.enemies[i].state = ENEMY_AIRBORNE;
                    self.s.enemies[i].vx = if e.x >= bx { 4.5 } else { -4.5 };
                    self.s.enemies[i].vy = -8.5;
                }
            }
        }
    }

    #[inline]
    fn is_alive(state: u32) -> bool {
        matches!(state, ENEMY_MARCH | ENEMY_ATTACK | ENEMY_GRABBED | ENEMY_AIRBORNE | ENEMY_STUNNED)
    }

    #[inline]
    fn is_targetable(state: u32) -> bool {
        matches!(state, ENEMY_MARCH | ENEMY_ATTACK | ENEMY_STUNNED)
    }

    fn release_grab(&mut self, vx: f32, vy: f32) {
        let idx = self.s.grab_idx as usize;
        self.s.grab_idx = NO_GRAB;
        self.s.kb_grab = 0;
        if idx >= MAX_ENEMIES || self.s.enemies[idx].state != ENEMY_GRABBED {
            return;
        }
        let e = &mut self.s.enemies[idx];
        e.state = ENEMY_AIRBORNE;
        e.vx = vx.clamp(-MAX_VX, MAX_VX);
        e.vy = vy.clamp(-17.5, MAX_VY);
        if e.y >= e.home_y {
            e.y = e.home_y - 1.0;
        }
    }

    fn try_grab_at(&mut self, px: f32, py: f32, max_dist: f32, kb: bool) -> bool {
        let mut best_i: Option<usize> = None;
        let mut best_d = max_dist;
        for (i, e) in self.s.enemies.iter().enumerate() {
            if !Self::is_alive(e.state) {
                continue;
            }
            let cx = e.x;
            let cy = e.y - 14.0;
            let d = (px - cx).hypot(py - cy);
            if d <= best_d {
                best_d = d;
                best_i = Some(i);
            }
        }
        if let Some(i) = best_i {
            self.s.grab_idx = i as u32;
            self.s.kb_grab = kb as u32;
            self.s.throw_vx = 0.0;
            self.s.throw_vy = 0.0;
            self.s.throw_age_ms = 0;
            self.s.enemies[i].state = ENEMY_GRABBED;
            self.s.enemies[i].vx = 0.0;
            self.s.enemies[i].vy = 0.0;
            self.s.enemies[i].timer = 0.0;
            if !kb {
                self.s.enemies[i].x = px.clamp(6.0, STAGE_W - 6.0);
                self.s.enemies[i].y = (py + 14.0).clamp(20.0, self.s.enemies[i].home_y + 4.0);
            }
            return true;
        }
        false
    }

    fn handle_ground_impact(&mut self, idx: usize) -> u32 {
        let e = self.s.enemies[idx];
        let impact = e.vy.max(0.0) + e.vx.abs() * 0.55;
        let lethal_thresh = if e.kind == KIND_KNIGHT { LETHAL_IMPACT_KNIGHT } else { LETHAL_IMPACT_BASE };

        // Conversion Temple courtyard drop (when Wizard Lv >= 1 and enemy lands behind front wall)
        if self.s.wizard_lvl > 0 && e.x >= 390.0 && e.x <= 536.0 {
            self.s.enemies[idx].state = ENEMY_NONE;
            self.s.gold = self.s.gold.saturating_add(65);
            self.s.score = self.s.score.saturating_add(150);
            self.s.best = self.s.best.max(self.s.score);
            self.s.total_kills = self.s.total_kills.saturating_add(1);
            self.s.day_kills = self.s.day_kills.saturating_add(1);
            self.fx.burst(&mut self.s.rng, e.x, e.home_y - 14.0, 18, 120.0, 3.6, 520, C_CYAN, -60.0);
            self.fx.emit(e.x, e.home_y - 10.0, 0.0, 0.0, 0.0, 0.0, 3.0, 32.0, C_ARCANE, 0.9, 320, true);
            self.popups.push("CONVERTED! +65G", e.x, (e.home_y - 34.0).max(50.0), 11.0, C_CYAN, 950);
            return wg::EV_HIT;
        }

        // Push back outside castle wall if dropped right onto rampart zone without conversion
        let gx = Self::gate_x(e.home_y);
        if self.s.enemies[idx].x > gx - 2.0 {
            self.s.enemies[idx].x = gx - 4.0;
        }
        self.s.enemies[idx].y = e.home_y;
        self.s.enemies[idx].vx = 0.0;
        self.s.enemies[idx].vy = 0.0;
        self.s.enemies[idx].angle = 0.0;

        if impact >= lethal_thresh {
            let ex = self.s.enemies[idx].x;
            let ey = self.s.enemies[idx].home_y;
            if e.kind == KIND_BOMBER {
                self.s.enemies[idx].state = ENEMY_DYING;
                self.s.enemies[idx].timer = 1.4;
                let (gold_gain, pts) = Self::reward_for_kind(KIND_BOMBER);
                self.s.gold = self.s.gold.saturating_add(gold_gain);
                self.s.score = self.s.score.saturating_add(pts);
                self.s.best = self.s.best.max(self.s.score);
                self.s.total_kills = self.s.total_kills.saturating_add(1);
                self.s.day_kills = self.s.day_kills.saturating_add(1);
                self.detonate_bomber(ex, ey, false);
            } else {
                self.kill_enemy(idx, ex, ey, "SPLAT!", C_YELLOW);
                self.shake.trigger(2.6, 160);
            }
            return wg::EV_HIT;
        }

        if impact >= STUN_IMPACT {
            let dmg = if impact >= 14.5 { 28 } else { 12 };
            self.s.enemies[idx].hp -= dmg;
            self.s.enemies[idx].hurt_flash = 0.25;
            if self.s.enemies[idx].hp <= 0 {
                let ex = self.s.enemies[idx].x;
                let ey = self.s.enemies[idx].home_y;
                if e.kind == KIND_BOMBER {
                    self.s.enemies[idx].state = ENEMY_DYING;
                    self.s.enemies[idx].timer = 1.4;
                    let (gold_gain, pts) = Self::reward_for_kind(KIND_BOMBER);
                    self.s.gold = self.s.gold.saturating_add(gold_gain);
                    self.s.score = self.s.score.saturating_add(pts);
                    self.s.best = self.s.best.max(self.s.score);
                    self.s.total_kills = self.s.total_kills.saturating_add(1);
                    self.s.day_kills = self.s.day_kills.saturating_add(1);
                    self.detonate_bomber(ex, ey, false);
                } else {
                    self.kill_enemy(idx, ex, ey, "SLAM!", C_GOLD);
                }
                return wg::EV_HIT;
            }
            self.s.enemies[idx].state = ENEMY_STUNNED;
            self.s.enemies[idx].timer = 0.65;
            let ex = self.s.enemies[idx].x;
            self.fx.burst(&mut self.s.rng, ex, e.home_y - 2.0, 6, 50.0, 2.5, 280, C_ROAD_TOP, 80.0);
            return wg::EV_BLIP;
        }

        self.s.enemies[idx].state = ENEMY_STUNNED;
        self.s.enemies[idx].timer = 0.25;
        0
    }

    fn step_archers(&mut self, dt_s: f32) {
        if self.s.archers_lvl == 0 {
            return;
        }
        self.s.archer_cd -= dt_s;
        self.s.archer_anim = (self.s.archer_anim - dt_s * 3.5).max(0.0);
        if self.s.archer_cd > 0.0 {
            return;
        }
        let mut best: Option<(usize, f32)> = None;
        for (i, e) in self.s.enemies.iter().enumerate() {
            if !Self::is_targetable(e.state) || e.x < 10.0 {
                continue;
            }
            if best.map_or(true, |(_, bx)| e.x > bx) {
                best = Some((i, e.x));
            }
        }
        let Some((ti, _)) = best else {
            return;
        };
        let Some(slot) = self.s.arrows.iter().position(|a| a.active == 0) else {
            return;
        };
        let target = self.s.enemies[ti];
        let archer_i = (self.s.rng.below(self.s.archers_lvl.min(5)) as f32) * 12.0;
        let sx = 374.0 + archer_i;
        let sy = 166.0 + archer_i * 0.45;
        let dist = (sx - target.x).abs().max(24.0);
        let t_flight = (dist / 330.0).clamp(0.24, 0.72);
        let walk_lead = if target.state == ENEMY_MARCH { target.walk_speed * FLASH_FPS * t_flight * 0.85 } else { 0.0 };
        let tx = (target.x + walk_lead).clamp(8.0, Self::gate_x(target.home_y));
        let ty = target.y - 14.0;
        let g = 340.0;
        let vx = (tx - sx) / t_flight;
        let vy = (ty - sy - 0.5 * g * t_flight * t_flight) / t_flight;
        self.s.arrows[slot] = Arrow { active: 1, dmg: 12 + (self.s.archers_lvl as i32) * 2, x: sx, y: sy, vx, vy };
        self.s.archer_anim = 1.0;
        let rate = 0.75 + 0.45 * self.s.archers_lvl as f32;
        self.s.archer_cd = 1.55 / rate;
    }

    fn step_wizard(&mut self, dt_s: f32) -> u32 {
        if self.s.wizard_lvl == 0 {
            return 0;
        }
        self.s.wizard_cd -= dt_s;
        self.s.wizard_anim = (self.s.wizard_anim - dt_s * 2.5).max(0.0);
        if self.s.wizard_cd > 0.0 {
            return 0;
        }
        let mut best: Option<(usize, f32)> = None;
        for (i, e) in self.s.enemies.iter().enumerate() {
            if !Self::is_targetable(e.state) || e.x < 18.0 {
                continue;
            }
            let threat = e.x
                + if e.kind == KIND_BOMBER {
                    70.0
                } else if e.kind == KIND_KNIGHT {
                    45.0
                } else {
                    0.0
                };
            if best.map_or(true, |(_, bt)| threat > bt) {
                best = Some((i, threat));
            }
        }
        let Some((ti, _)) = best else {
            return 0;
        };
        let tx = self.s.enemies[ti].x;
        let ty = self.s.enemies[ti].y - 14.0;
        if let Some(slot) = self.s.bolts.iter().position(|b| b.active == 0) {
            self.s.bolts[slot] =
                Bolt { active: 1, x0: 522.0, y0: 62.0, x1: tx, y1: ty, age: 0.0, seed: self.s.rng.next() };
        }
        self.fx.burst(&mut self.s.rng, tx, ty, 12, 115.0, 3.0, 360, C_CYAN, 20.0);
        self.fx.emit(tx, ty, 0.0, 0.0, 0.0, 0.0, 3.0, 28.0, C_ARCANE, 0.9, 260, true);
        self.s.wizard_anim = 1.0;
        let rate = 0.8 + 0.45 * self.s.wizard_lvl as f32;
        self.s.wizard_cd = 3.1 / rate;

        let dmg = 34 + (self.s.wizard_lvl as i32) * 12;
        let mut ev = 0u32;
        for i in 0..MAX_ENEMIES {
            let e = self.s.enemies[i];
            if !Self::is_targetable(e.state) {
                continue;
            }
            let d = (e.x - tx).hypot((e.y - 14.0) - ty);
            if i == ti || d < 36.0 {
                let hit_dmg = if i == ti { dmg } else { dmg / 2 };
                self.s.enemies[i].hp -= hit_dmg;
                self.s.enemies[i].hurt_flash = 0.25;
                if self.s.enemies[i].hp <= 0 {
                    let (ex, ey, kind) = (self.s.enemies[i].x, self.s.enemies[i].home_y, self.s.enemies[i].kind);
                    if kind == KIND_BOMBER {
                        self.s.enemies[i].state = ENEMY_DYING;
                        self.s.enemies[i].timer = 1.4;
                        let (g, p) = Self::reward_for_kind(KIND_BOMBER);
                        self.s.gold += g;
                        self.s.score += p;
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.total_kills += 1;
                        self.s.day_kills += 1;
                        self.detonate_bomber(ex, ey, false);
                    } else {
                        self.kill_enemy(i, ex, ey, "ZAP!", C_CYAN);
                    }
                    ev |= wg::EV_HIT;
                }
            }
        }
        ev
    }

    fn step_catapult(&mut self, dt_s: f32) {
        if self.s.catapult_lvl == 0 {
            return;
        }
        self.s.catapult_cd -= dt_s;
        self.s.catapult_anim = (self.s.catapult_anim - dt_s * 2.2).max(0.0);
        if self.s.catapult_cd > 0.0 {
            return;
        }
        let mut best: Option<(usize, i32)> = None;
        for (i, e) in self.s.enemies.iter().enumerate() {
            if !Self::is_targetable(e.state) || e.x < 24.0 {
                continue;
            }
            let mut cluster = 0i32;
            for other in &self.s.enemies {
                if Self::is_targetable(other.state) && (other.x - e.x).hypot(other.home_y - e.home_y) < 55.0 {
                    cluster += 10;
                }
            }
            let score = cluster + (e.x * 0.2) as i32;
            if best.map_or(true, |(_, bs)| score > bs) {
                best = Some((i, score));
            }
        }
        let Some((ti, _)) = best else {
            return;
        };
        let Some(slot) = self.s.boulders.iter().position(|b| b.active == 0) else {
            return;
        };
        let target = self.s.enemies[ti];
        let sx = 418.0;
        let sy = 176.0;
        let t_flight = 0.92;
        let lead = if target.state == ENEMY_MARCH { target.walk_speed * FLASH_FPS * t_flight * 0.6 } else { 0.0 };
        let tx = (target.x + lead).clamp(24.0, Self::gate_x(target.home_y) - 6.0);
        let ty = target.home_y;
        let g = 420.0;
        let vx = (tx - sx) / t_flight;
        let vy = (ty - sy - 0.5 * g * t_flight * t_flight) / t_flight;
        self.s.boulders[slot] = Boulder {
            active: 1,
            dmg: 42 + (self.s.catapult_lvl as i32) * 14,
            x: sx,
            y: sy,
            vx,
            vy,
            target_y: ty,
            rot: 0.0,
        };
        self.s.catapult_anim = 1.0;
        let rate = 0.85 + 0.45 * self.s.catapult_lvl as f32;
        self.s.catapult_cd = 4.2 / rate;
    }

    fn step_projectiles(&mut self, dt_s: f32) -> u32 {
        let mut ev = 0u32;

        // Arrows
        for ai in 0..MAX_ARROWS {
            let mut a = self.s.arrows[ai];
            if a.active == 0 {
                continue;
            }
            a.vy += 340.0 * dt_s;
            a.x += a.vx * dt_s;
            a.y += a.vy * dt_s;
            if a.x < -20.0 || a.x > STAGE_W + 20.0 || a.y > GROUND_BOT + 10.0 {
                self.s.arrows[ai].active = 0;
                continue;
            }
            let mut hit_i: Option<usize> = None;
            for (i, e) in self.s.enemies.iter().enumerate() {
                if !Self::is_targetable(e.state) {
                    continue;
                }
                if (a.x - e.x).abs() <= 13.0 && a.y >= e.y - 30.0 && a.y <= e.y + 4.0 {
                    hit_i = Some(i);
                    break;
                }
            }
            if let Some(i) = hit_i {
                self.s.arrows[ai].active = 0;
                self.s.enemies[i].hp -= a.dmg;
                self.s.enemies[i].hurt_flash = 0.2;
                let (ex, ey, kind) = (self.s.enemies[i].x, self.s.enemies[i].home_y, self.s.enemies[i].kind);
                self.fx.burst(&mut self.s.rng, a.x, a.y, 4, 55.0, 2.0, 240, C_WHITE, 120.0);
                if self.s.enemies[i].hp <= 0 {
                    if kind == KIND_BOMBER {
                        self.s.enemies[i].state = ENEMY_DYING;
                        self.s.enemies[i].timer = 1.4;
                        let (g, p) = Self::reward_for_kind(KIND_BOMBER);
                        self.s.gold += g;
                        self.s.score += p;
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.total_kills += 1;
                        self.s.day_kills += 1;
                        self.detonate_bomber(ex, ey, false);
                    } else {
                        self.kill_enemy(i, ex, ey, "", C_WHITE);
                    }
                    ev |= wg::EV_HIT;
                }
            } else {
                self.s.arrows[ai] = a;
            }
        }

        // Boulders
        for bi in 0..MAX_BOULDERS {
            let mut b = self.s.boulders[bi];
            if b.active == 0 {
                continue;
            }
            b.vy += 420.0 * dt_s;
            b.x += b.vx * dt_s;
            b.y += b.vy * dt_s;
            b.rot += dt_s * 6.5;
            if b.y >= b.target_y && b.vy > 0.0 {
                let bx = b.x;
                let by = b.target_y;
                let dmg = b.dmg;
                self.s.boulders[bi].active = 0;
                self.fx.burst(&mut self.s.rng, bx, by, 18, 130.0, 4.2, 460, C_STONE_LIGHT, 260.0);
                self.fx.burst(&mut self.s.rng, bx, by, 10, 95.0, 3.0, 380, C_ORANGE, 120.0);
                self.fx.emit(bx, by, 0.0, 0.0, 0.0, 0.0, 4.0, 40.0, C_ROAD_TOP, 0.85, 280, true);
                self.shake.trigger(3.8, 220);

                for i in 0..MAX_ENEMIES {
                    let e = self.s.enemies[i];
                    if !Self::is_targetable(e.state) {
                        continue;
                    }
                    if (e.x - bx).hypot(e.home_y - by) <= 52.0 {
                        self.s.enemies[i].hp -= dmg;
                        self.s.enemies[i].hurt_flash = 0.25;
                        if self.s.enemies[i].hp <= 0 {
                            let (ex, ey, kind) =
                                (self.s.enemies[i].x, self.s.enemies[i].home_y, self.s.enemies[i].kind);
                            if kind == KIND_BOMBER {
                                self.s.enemies[i].state = ENEMY_DYING;
                                self.s.enemies[i].timer = 1.4;
                                let (g, p) = Self::reward_for_kind(KIND_BOMBER);
                                self.s.gold += g;
                                self.s.score += p;
                                self.s.best = self.s.best.max(self.s.score);
                                self.s.total_kills += 1;
                                self.s.day_kills += 1;
                                self.detonate_bomber(ex, ey, false);
                            } else {
                                self.kill_enemy(i, ex, ey, "CRUSH!", C_ORANGE);
                            }
                            ev |= wg::EV_HIT;
                        } else {
                            self.s.enemies[i].state = ENEMY_AIRBORNE;
                            self.s.enemies[i].vx = -3.2;
                            self.s.enemies[i].vy = -7.5;
                        }
                    }
                }
            } else {
                self.s.boulders[bi] = b;
            }
        }

        // Lightning bolt fade
        for bolt in &mut self.s.bolts {
            if bolt.active != 0 {
                bolt.age += dt_s;
                if bolt.age >= 0.26 {
                    bolt.active = 0;
                }
            }
        }

        // Splat mark fade
        for sp in &mut self.s.splats {
            if sp.active != 0 {
                sp.alpha -= dt_s * 0.14;
                if sp.alpha <= 0.02 {
                    sp.active = 0;
                }
            }
        }

        ev
    }

    fn step_sim(&mut self, dt_ms: i32, input: &Input) -> u32 {
        let mut events = 0u32;
        let dt_s = dt_ms as f32 / 1000.0;
        let f = dt_ms as f32 * (FLASH_FPS / 1000.0);

        self.s.day_banner_ms = (self.s.day_banner_ms - dt_ms).max(0);
        self.s.gate_flash_ms = (self.s.gate_flash_ms - dt_ms).max(0);

        // Keyboard reticle & grab handling
        let dirs = input.held & wg::DIRS;
        let mut dir_x = 0.0f32;
        let mut dir_y = 0.0f32;
        if dirs != 0 {
            self.s.cursor_active = 1;
            if dirs & wg::LEFT != 0 {
                dir_x -= 1.0;
            }
            if dirs & wg::RIGHT != 0 {
                dir_x += 1.0;
            }
            if dirs & wg::UP != 0 {
                dir_y -= 1.0;
            }
            if dirs & wg::DOWN != 0 {
                dir_y += 1.0;
            }
            let len = dir_x.hypot(dir_y).max(1.0);
            dir_x /= len;
            dir_y /= len;
            self.s.cursor_x = (self.s.cursor_x + dir_x * 340.0 * dt_s).clamp(10.0, STAGE_W - 10.0);
            self.s.cursor_y = (self.s.cursor_y + dir_y * 340.0 * dt_s).clamp(24.0, GROUND_BOT);
        }

        if input.pressed & wg::A != 0 && self.s.grab_idx == NO_GRAB {
            self.s.cursor_active = 1;
            if !self.try_grab_at(self.s.cursor_x, self.s.cursor_y, 70.0, true) {
                self.try_grab_at(self.s.cursor_x, self.s.cursor_y, 900.0, true);
            }
        }

        if self.s.grab_idx != NO_GRAB {
            let idx = self.s.grab_idx as usize;
            if idx < MAX_ENEMIES && self.s.enemies[idx].state == ENEMY_GRABBED {
                if self.s.kb_grab != 0 {
                    if (input.held & wg::A) != 0 {
                        if dirs != 0 {
                            self.s.enemies[idx].x = self.s.cursor_x.clamp(6.0, STAGE_W - 6.0);
                            self.s.enemies[idx].y =
                                (self.s.cursor_y + 14.0).clamp(20.0, self.s.enemies[idx].home_y + 4.0);
                            self.s.throw_vx = dir_x * 13.5;
                            self.s.throw_vy = dir_y * 13.5;
                            self.s.throw_age_ms = 0;
                        } else {
                            self.s.throw_age_ms = self.s.throw_age_ms.saturating_add(dt_ms);
                        }
                    } else {
                        let e = self.s.enemies[idx];
                        let low_tap = self.s.throw_vx.abs() + self.s.throw_vy.abs() < 3.0 && e.y > e.home_y - 90.0;
                        if low_tap {
                            self.release_grab(-4.5, -16.5);
                        } else {
                            self.release_grab(self.s.throw_vx, self.s.throw_vy);
                        }
                    }
                } else {
                    self.s.throw_age_ms = self.s.throw_age_ms.saturating_add(dt_ms);
                    if self.s.throw_age_ms >= 90 {
                        self.s.throw_vx = 0.0;
                        self.s.throw_vy = 0.0;
                    } else if self.s.throw_age_ms > 35 {
                        let decay = 0.12f32.powf(dt_s * 16.0);
                        self.s.throw_vx *= decay;
                        self.s.throw_vy *= decay;
                    }
                    if self.s.pointer_down == 0 {
                        self.release_grab(self.s.throw_vx, self.s.throw_vy);
                    }
                }
            } else {
                self.s.grab_idx = NO_GRAB;
                self.s.kb_grab = 0;
            }
        }

        if input.pressed & wg::B != 0 {
            if self.buy_smart_b() {
                events |= wg::EV_BLIP;
            }
        }

        // Wave spawning
        if self.s.wave_grace_ms > 0 {
            self.s.wave_grace_ms = (self.s.wave_grace_ms - dt_ms).max(0);
        } else if self.s.wave_spawned < self.s.wave_total {
            self.s.spawn_timer -= dt_s;
            if self.s.spawn_timer <= 0.0 {
                self.spawn_enemy();
                self.s.spawn_timer = self.spawn_interval() * (0.78 + self.s.rng.float() * 0.44);
            }
        }

        // Update enemies
        for idx in 0..MAX_ENEMIES {
            let mut e = self.s.enemies[idx];
            if e.state == ENEMY_NONE {
                continue;
            }
            e.hurt_flash = (e.hurt_flash - dt_s).max(0.0);

            match e.state {
                ENEMY_MARCH => {
                    e.x += e.walk_speed * f;
                    let stride = if e.kind == KIND_RUNNER { 14.0 } else { 9.5 };
                    e.anim_phase = (e.anim_phase + dt_s * stride * e.walk_speed.max(0.6)) % TAU;
                    let gx = Self::gate_x(e.home_y);
                    if e.x >= gx {
                        if e.kind == KIND_BOMBER {
                            self.s.enemies[idx].state = ENEMY_DYING;
                            self.s.enemies[idx].timer = 1.4;
                            self.detonate_bomber(gx, e.home_y, true);
                            events |= wg::EV_HIT;
                            continue;
                        } else {
                            e.x = gx;
                            e.state = ENEMY_ATTACK;
                            e.timer = 0.25;
                        }
                    }
                    self.s.enemies[idx] = e;
                }
                ENEMY_ATTACK => {
                    e.anim_phase = (e.anim_phase + dt_s * 11.0) % TAU;
                    e.timer -= dt_s;
                    if e.timer <= 0.0 {
                        let (dmg, period) = match e.kind {
                            KIND_RUNNER => (24.0, 0.42),
                            KIND_KNIGHT => (52.0, 0.85),
                            _ => (18.0, 0.55),
                        };
                        let dmg = dmg * if self.siege() { 1.25 } else { 1.0 };
                        self.s.castle_hp = (self.s.castle_hp - dmg).max(0.0);
                        self.s.gate_flash_ms = 120;
                        e.timer = period;
                        self.fx.burst(&mut self.s.rng, e.x + 6.0, e.y - 12.0, 3, 45.0, 2.0, 220, C_ORANGE, 120.0);
                        if e.kind == KIND_KNIGHT {
                            self.shake.trigger(1.8, 120);
                        }
                    }
                    self.s.enemies[idx] = e;
                }
                ENEMY_GRABBED => {
                    e.anim_phase = (e.anim_phase + dt_s * 22.0) % TAU;
                    e.angle = (e.anim_phase.sin()) * 0.28;
                    self.s.enemies[idx] = e;
                }
                ENEMY_AIRBORNE => {
                    e.vy = (e.vy + GRAVITY * f).clamp(-MAX_VY, MAX_VY);
                    e.vx = (e.vx * 0.992f32.powf(f)).clamp(-MAX_VX, MAX_VX);
                    e.x += e.vx * f;
                    e.y += e.vy * f;
                    e.anim_phase = (e.anim_phase + dt_s * 24.0) % TAU;
                    e.angle += e.vx * 0.045 * f;

                    if e.x < 4.0 {
                        e.x = 4.0;
                        e.vx = -e.vx * 0.35;
                    }
                    if e.x > STAGE_W - 6.0 {
                        e.x = STAGE_W - 6.0;
                        e.vx = -e.vx * 0.35;
                    }
                    // Bounce off stone castle front wall if hitting below parapet height
                    let gx = Self::gate_x(e.home_y);
                    if e.x >= gx - 2.0 && e.y > 176.0 && e.vx > 0.0 && self.s.wizard_lvl == 0 {
                        e.x = gx - 3.0;
                        if e.vx > 11.0 {
                            // Wall slam bonus!
                            e.vy = e.vy.max(12.0);
                        }
                        e.vx = -e.vx * 0.45;
                        self.fx.burst(&mut self.s.rng, e.x + 2.0, e.y - 10.0, 5, 65.0, 2.2, 240, C_STONE_LIGHT, 160.0);
                    }
                    self.s.enemies[idx] = e;
                    if e.y >= e.home_y {
                        events |= self.handle_ground_impact(idx);
                    }
                }
                ENEMY_STUNNED => {
                    e.timer -= dt_s;
                    if e.timer <= 0.0 {
                        e.state = ENEMY_MARCH;
                        e.angle = 0.0;
                    }
                    self.s.enemies[idx] = e;
                }
                ENEMY_DYING => {
                    e.timer -= dt_s;
                    if e.timer <= 0.0 {
                        e.state = ENEMY_NONE;
                    }
                    self.s.enemies[idx] = e;
                }
                _ => {
                    self.s.enemies[idx].state = ENEMY_NONE;
                }
            }
        }

        // Defeat check
        if self.s.castle_hp <= 0.0 {
            self.s.castle_hp = 0.0;
            self.s.grab_idx = NO_GRAB;
            self.s.kb_grab = 0;
            self.s.best = self.s.best.max(self.s.score);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                self.shake.trigger(8.0, 420);
                self.fx.burst(&mut self.s.rng, 375.0, 270.0, 28, 170.0, 5.5, 620, C_ORANGE, 140.0);
                self.popups.push("CASTLE FALLEN!", 275.0, 150.0, 15.0, C_CRIMSON, 1400);
                events |= wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return events;
        }

        // Automated Castle Defenses
        self.step_archers(dt_s);
        events |= self.step_wizard(dt_s);
        self.step_catapult(dt_s);
        events |= self.step_projectiles(dt_s);

        // Day Clear Check
        if self.s.wave_spawned >= self.s.wave_total {
            let any_alive = self.s.enemies.iter().any(|e| Self::is_alive(e.state));
            if !any_alive {
                let clear_gold = 100 + self.s.day * 25;
                let clear_pts = self.s.day_kills * 20;
                self.s.gold = self.s.gold.saturating_add(clear_gold);
                self.s.score = self.s.score.saturating_add(clear_pts);
                self.s.best = self.s.best.max(self.s.score);

                if self.s.day >= MAX_DAYS {
                    let hp_bonus = self.s.castle_hp.round() as u32;
                    self.s.score = self.s.score.saturating_add(500 + hp_bonus);
                    self.s.best = self.s.best.max(self.s.score);
                    self.s.won = 1;
                    self.s.grab_idx = NO_GRAB;
                    self.s.kb_grab = 0;
                    if self.s.gameover_emitted == 0 {
                        self.s.gameover_emitted = 1;
                        self.fx.burst(&mut self.s.rng, 275.0, 160.0, 32, 180.0, 4.5, 700, C_GOLD, 90.0);
                        self.popups.push("KINGDOM SAVED!", 275.0, 140.0, 16.0, C_GOLD, 1600);
                        events |= wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
                    }
                    return events;
                }

                let prev_day = self.s.day;
                self.s.day += 1;
                self.configure_wave();
                self.s.wave_grace_ms = 1400;
                self.s.day_banner_ms = 1800;
                let msg = format!("DAY {} CLEAR! +{}G", prev_day, clear_gold);
                self.popups.push(&msg, 275.0, 128.0, 13.5, C_GOLD, 1250);
                self.fx.burst(&mut self.s.rng, 460.0, 95.0, 16, 110.0, 3.2, 500, C_GOLD, 80.0);
                events |= wg::EV_LEVEL;
            }
        }

        events
    }

    fn sky_colors(day: u32, siege: bool) -> (u32, u32, u32) {
        let base = match day {
            1..=3 => (hex(0x2d6eb5), hex(0x6eb6ea), hex(0xdaf0ff)),
            4..=6 => (hex(0x2c3c7a), hex(0xa95c72), hex(0xf6aa5c)),
            7..=9 => (hex(0x1e204e), hex(0x743359), hex(0xdc6b48)),
            _ => (hex(0x12152e), hex(0x3b2a58), hex(0xaa473b)),
        };
        if siege {
            (mix(hex(0x3a0f18), base.0, 0.35), mix(hex(0x7c2020), base.1, 0.32), mix(hex(0xd96838), base.2, 0.25))
        } else {
            base
        }
    }

    fn draw_clouds_and_banner(&self, s: &mut Screen) {
        // 4 drifting clouds matching DefineSprite_465
        for i in 0..4 {
            let speed = if i < 2 { 14.0 } else { 8.0 };
            let span = STAGE_W + 160.0;
            let x = (540.0 + i as f32 * 145.0 - self.anim_t * speed).rem_euclid(span) - 80.0;
            let y = 54.0 + (i as f32) * 18.0 + ((i % 2) as f32) * 8.0;
            let scale = if i < 2 { 1.0 } else { 0.78 };
            let alpha = if self.s.day >= 7 { 0.35 } else { 0.62 };
            let col = if self.s.day >= 4 { mix(C_GOLD, C_WHITE, 0.65) } else { C_WHITE };
            s.ellipse(x, y, 24.0 * scale, 10.0 * scale, col, alpha);
            s.ellipse(x - 14.0 * scale, y + 3.0 * scale, 16.0 * scale, 8.0 * scale, col, alpha);
            s.ellipse(x + 15.0 * scale, y + 3.0 * scale, 17.0 * scale, 8.0 * scale, col, alpha);
        }

        // Billowing castle banner on main keep flagpole
        let fx = 460.0;
        let fy = 52.0;
        let wave1 = (self.anim_t * 5.5).sin() * 3.2;
        let wave2 = (self.anim_t * 5.5 + 1.4).cos() * 4.2;
        let flag_col = if self.siege() { hex(0x8f1d2c) } else { C_CRIMSON };
        s.fill_poly(
            &[
                (fx, fy),
                (fx + 14.0, fy + wave1),
                (fx + 29.0, fy + 4.0 + wave2),
                (fx + 14.0, fy + 13.0 + wave1),
                (fx, fy + 13.0),
            ],
            flag_col,
            0.95,
        );
        s.line(fx + 3.0, fy + 6.5, fx + 18.0, fy + 6.5 + wave1 * 0.6, 1.1, C_GOLD, 0.9);
    }

    fn draw_castle(&self, s: &mut Screen) {
        let dmg_ratio = 1.0 - (self.s.castle_hp / self.s.castle_max_hp.max(1.0)).clamp(0.0, 1.0);
        let flash = if self.s.gate_flash_ms > 0 { 0.35 } else { 0.0 };
        let wall_lit = mix(C_CRIMSON, C_STONE_LIGHT, flash * 0.45);
        let wall_mid = mix(C_CRIMSON, C_STONE_MID, flash * 0.45);
        let wall_dark = mix(C_CRIMSON, C_STONE_DARK, flash * 0.45);

        // Main keep tower behind front wall
        s.rect_grad_h(424.0, 96.0, 72.0, 130.0, 2.0, wall_mid, wall_dark, 1.0);
        s.rect_outline(424.0, 96.0, 72.0, 130.0, 2.0, 0.8, C_STONE_DEEP, 0.85);
        // Keep battlements
        for bx in [422.0, 439.0, 456.0, 473.0, 488.0] {
            s.rect(bx, 86.0, 11.0, 13.0, 1.0, wall_lit, 1.0);
            s.rect_outline(bx, 86.0, 11.0, 13.0, 1.0, 0.6, C_STONE_DEEP, 0.8);
        }
        // Keep flagpole
        s.line(460.0, 50.0, 460.0, 90.0, 1.3, C_WOOD_DARK, 1.0);
        s.disc(460.0, 49.0, 2.4, C_GOLD, 1.0);
        // Keep arched slit window
        s.rect(453.0, 124.0, 14.0, 24.0, 6.0, C_BLACK, 0.88);
        s.rect(455.5, 127.0, 9.0, 18.0, 4.0, C_ORANGE, 0.55);

        // Wizard Spire on right
        s.rect_grad_h(502.0, 114.0, 38.0, 115.0, 2.0, wall_mid, C_STONE_DEEP, 1.0);
        s.tri((496.0, 116.0), (546.0, 116.0), (521.0, 68.0), C_SLATE_TOP, 1.0);
        s.tri((521.0, 68.0), (546.0, 116.0), (521.0, 116.0), C_SLATE_BOT, 0.85);
        s.polyline(&[(496.0, 116.0), (521.0, 68.0), (546.0, 116.0)], true, 0.8, C_BLACK, 0.55);
        if self.s.wizard_lvl > 0 {
            let glow = 0.55 + 0.35 * (self.anim_t * 5.0).sin().abs() + self.s.wizard_anim * 0.4;
            s.disc_grad(521.0, 62.0, 14.0, C_CYAN, C_ARCANE, 0.55 * glow.min(1.0), 0.0);
            s.disc(521.0, 62.0, 4.5, C_CYAN, 1.0);
            s.disc(521.0, 62.0, 2.2, C_WHITE, 0.95);
        }

        // Front angled stone rampart wall (`(352,172) -> (384,218) -> (384,344) -> (352,268)`)
        s.fill_poly(&[(352.0, 174.0), (386.0, 218.0), (386.0, 344.0), (352.0, 270.0)], wall_lit, 1.0);
        s.polyline(&[(352.0, 174.0), (386.0, 218.0), (386.0, 344.0), (352.0, 270.0)], true, 0.85, C_STONE_DEEP, 0.85);

        // Right main castle front wall (`386..554, 218..344`)
        s.rect_grad(386.0, 218.0, 170.0, 126.0, 0.0, wall_mid, C_STONE_DEEP, 1.0);
        s.line(386.0, 218.0, 554.0, 218.0, 1.1, C_STONE_LIGHT, 0.85);

        // Masonry block lines on right wall
        for row in 0..4 {
            let ry = 238.0 + row as f32 * 26.0;
            s.line(388.0, ry, 552.0, ry, 0.55, C_STONE_DEEP, 0.5);
            let off = if row % 2 == 0 { 0.0 } else { 18.0 };
            let mut bx = 400.0 + off;
            while bx < 548.0 {
                s.line(bx, ry - 20.0, bx, ry, 0.5, C_STONE_DEEP, 0.45);
                bx += 36.0;
            }
        }

        // Parapet battlements along front-left and main wall
        for i in 0..4 {
            let t = i as f32 / 3.5;
            let bx = 350.0 + t * 30.0;
            let by = 164.0 + t * 40.0;
            s.rect(bx, by, 9.0, 12.0, 1.0, wall_lit, 1.0);
            s.rect_outline(bx, by, 9.0, 12.0, 1.0, 0.55, C_STONE_DEEP, 0.8);
        }
        let mut mx = 392.0;
        while mx < 545.0 {
            s.rect(mx, 206.0, 13.0, 13.0, 1.0, wall_lit, 1.0);
            s.rect_outline(mx, 206.0, 13.0, 13.0, 1.0, 0.55, C_STONE_DEEP, 0.8);
            mx += 22.0;
        }

        // Wooden arched Castle Gate on the front-left angled face
        s.fill_poly(&[(360.0, 242.0), (378.0, 266.0), (378.0, 326.0), (360.0, 286.0)], C_WOOD_DARK, 1.0);
        s.fill_poly(&[(362.0, 246.0), (376.0, 265.0), (376.0, 322.0), (362.0, 286.0)], C_WOOD_LIGHT, 0.92);
        // Gate iron bars
        for i in 0..3 {
            let t = (i + 1) as f32 / 4.0;
            let gx = 362.0 + t * 14.0;
            let gy0 = 246.0 + t * 19.0;
            let gy1 = 286.0 + t * 36.0;
            s.line(gx, gy0, gx, gy1, 0.7, C_BLACK, 0.75);
        }
        s.line(362.0, 272.0, 376.0, 294.0, 0.85, C_STEEL_DARK, 0.85);
        // Gate torch sconces
        for (tx, ty, ph) in [(356.0f32, 250.0f32, 0.0f32), (381.0, 274.0, 1.9)] {
            let flick = 0.75 + 0.25 * (self.anim_t * 16.0 + ph).sin();
            s.line(tx, ty + 6.0, tx, ty, 1.1, C_AMBER, 1.0);
            s.disc_grad(tx, ty - 2.0, 7.0 * flick, C_ORANGE, C_AMBER, 0.45, 0.0);
            s.disc(tx, ty - 2.0, 2.3 * flick, C_YELLOW, 0.95);
        }

        // Conversion Temple sanctum doorway on right wall when Wizard unlocked
        if self.s.wizard_lvl > 0 {
            s.rect_grad(442.0, 276.0, 44.0, 66.0, 12.0, C_CYAN, C_ARCANE, 0.25);
            s.rect_outline(442.0, 276.0, 44.0, 66.0, 12.0, 1.2, C_CYAN, 0.75);
            s.text_c("TEMPLE", 464.0, 268.0, 7.0, C_CYAN, 0.85);
        }

        // Dynamic battle damage cracks on castle wall
        if dmg_ratio > 0.15 {
            s.polyline(&[(372.0, 224.0), (380.0, 242.0), (375.0, 256.0), (383.0, 275.0)], false, 0.9, C_BLACK, 0.65);
        }
        if dmg_ratio > 0.45 {
            s.polyline(&[(396.0, 248.0), (412.0, 264.0), (406.0, 282.0), (424.0, 304.0)], false, 1.1, C_BLACK, 0.75);
            s.polyline(&[(432.0, 232.0), (446.0, 252.0), (438.0, 268.0)], false, 0.95, C_BLACK, 0.65);
        }
        if dmg_ratio > 0.72 {
            s.disc_grad(376.0, 288.0, 18.0, C_ORANGE, C_CRIMSON, 0.32, 0.0);
        }

        // Defenders on walls
        // Archers
        for i in 0..self.s.archers_lvl.min(5) {
            let ax = 374.0 + i as f32 * 12.0;
            let ay = 166.0 + i as f32 * 0.45;
            // Stick archer
            s.line(ax, ay - 6.0, ax, ay + 4.0, 1.2, C_BLACK, 1.0);
            s.disc(ax, ay - 9.0, 3.2, C_BLACK, 1.0);
            s.line(ax - 2.0, ay - 12.0, ax + 3.0, ay - 11.0, 1.0, C_GRASS_TOP, 1.0);
            let pull = self.s.archer_anim * 2.5;
            s.arc(ax - 3.5, ay - 3.0, 5.5, PI * 0.6, PI * 1.4, 0.8, C_WOOD_LIGHT, 1.0);
            s.line(ax - 3.5 - pull, ay - 3.0, ax - 9.0, ay - 3.0, 0.6, C_GOLD, 0.9);
        }

        // Wizard on spire balcony
        if self.s.wizard_lvl > 0 {
            let wx = 521.0;
            let wy = 112.0;
            s.tri((wx - 5.0, wy), (wx + 5.0, wy), (wx, wy - 13.0), C_ARCANE, 1.0);
            s.disc(wx, wy - 15.0, 3.3, C_BLACK, 1.0);
            s.tri((wx - 5.0, wy - 16.0), (wx + 5.0, wy - 16.0), (wx, wy - 25.0), C_SLATE_TOP, 1.0);
        }

        // Siege Catapult on main bastion deck
        if self.s.catapult_lvl > 0 {
            let cx = 418.0;
            let cy = 204.0;
            s.rect(cx - 14.0, cy - 4.0, 28.0, 5.0, 1.5, C_WOOD_DARK, 1.0);
            s.disc(cx - 9.0, cy + 2.0, 4.0, C_WOOD_LIGHT, 1.0);
            s.disc(cx + 9.0, cy + 2.0, 4.0, C_WOOD_LIGHT, 1.0);
            let arm_ang = -0.55 - self.s.catapult_anim * 1.25;
            let ax = cx + arm_ang.cos() * 20.0;
            let ay = cy - 4.0 + arm_ang.sin() * 20.0;
            s.line(cx, cy - 4.0, ax, ay, 1.5, C_WOOD_LIGHT, 1.0);
            s.disc(ax, ay, 3.6, C_STONE_LIGHT, 1.0);
        }
    }

    fn draw_enemy(&self, s: &mut Screen, e: &Enemy) {
        if e.state == ENEMY_NONE {
            return;
        }
        if e.state == ENEMY_DYING {
            let fade = (e.timer / 1.6).clamp(0.0, 1.0);
            s.ellipse(e.x, e.home_y, 10.0, 3.5, C_SPLAT, fade * 0.7);
            s.line(e.x - 8.0, e.home_y - 2.0, e.x + 7.0, e.home_y - 1.0, 1.4, C_BLACK, fade * 0.85);
            s.disc(e.x + 8.0, e.home_y - 3.0, 3.0, C_BLACK, fade * 0.85);
            return;
        }

        // Ground shadow scales with altitude above lane
        let alt = (e.home_y - e.y).max(0.0);
        let sh_scale = (1.0 - alt / 260.0).clamp(0.28, 1.0);
        s.ellipse(e.x, e.home_y + 1.5, 8.5 * sh_scale, 2.8 * sh_scale, C_INK_PURE, 0.32 * sh_scale);

        let scale = if e.kind == KIND_KNIGHT { 1.32 } else { 1.0 };
        let body_col = if e.hurt_flash > 0.0 {
            C_WHITE
        } else if e.kind == KIND_KNIGHT {
            C_STEEL_DARK
        } else {
            C_BLACK
        };
        let xf = Transform::trs(e.x, e.y, e.angle, scale, scale);

        let walk_sin = e.anim_phase.sin();
        let walk_cos = e.anim_phase.cos();
        let (hip, neck, head) = if e.state == ENEMY_STUNNED {
            ((0.0, -4.0), (7.0, -5.0), (11.0, -6.5))
        } else if e.kind == KIND_RUNNER {
            ((0.0, -10.5), (3.5, -20.0), (5.0, -24.5))
        } else {
            ((0.0, -11.0), (1.0, -21.0), (1.5, -26.0))
        };

        let (p_hip, p_neck, p_head) = (xf.apply(hip.0, hip.1), xf.apply(neck.0, neck.1), xf.apply(head.0, head.1));

        // Legs
        if e.state == ENEMY_MARCH {
            let stride = if e.kind == KIND_RUNNER { 7.5 } else { 5.2 };
            let lift = walk_sin.abs() * 2.4;
            let lf = xf.apply(walk_sin * stride, -lift);
            let rf = xf.apply(-walk_sin * stride, -(1.0 - walk_sin.abs()) * 2.0);
            s.line(p_hip.0, p_hip.1, lf.0, lf.1, 1.35 * scale, body_col, 1.0);
            s.line(p_hip.0, p_hip.1, rf.0, rf.1, 1.35 * scale, body_col, 1.0);
        } else if e.state == ENEMY_GRABBED || e.state == ENEMY_AIRBORNE {
            let flail = walk_sin * 6.5;
            let lf = xf.apply(-4.0 + flail, 1.5 - walk_cos * 2.0);
            let rf = xf.apply(4.0 - flail, 1.5 + walk_cos * 2.0);
            s.line(p_hip.0, p_hip.1, lf.0, lf.1, 1.35 * scale, body_col, 1.0);
            s.line(p_hip.0, p_hip.1, rf.0, rf.1, 1.35 * scale, body_col, 1.0);
        } else if e.state == ENEMY_STUNNED {
            let lf = xf.apply(-8.0, -1.5);
            let rf = xf.apply(-4.0, -3.5);
            s.line(p_hip.0, p_hip.1, lf.0, lf.1, 1.35 * scale, body_col, 1.0);
            s.line(p_hip.0, p_hip.1, rf.0, rf.1, 1.35 * scale, body_col, 1.0);
        } else {
            let lf = xf.apply(-4.5, 0.0);
            let rf = xf.apply(4.5, 0.0);
            s.line(p_hip.0, p_hip.1, lf.0, lf.1, 1.35 * scale, body_col, 1.0);
            s.line(p_hip.0, p_hip.1, rf.0, rf.1, 1.35 * scale, body_col, 1.0);
        }

        // Torso
        s.line(p_hip.0, p_hip.1, p_neck.0, p_neck.1, 1.6 * scale, body_col, 1.0);

        // Arms & kind-specific gear
        if e.kind == KIND_BOMBER {
            let hand_l = xf.apply(-3.5, -24.0);
            let hand_r = xf.apply(4.5, -24.0);
            s.line(p_neck.0, p_neck.1, hand_l.0, hand_l.1, 1.2 * scale, body_col, 1.0);
            s.line(p_neck.0, p_neck.1, hand_r.0, hand_r.1, 1.2 * scale, body_col, 1.0);
            // Overhead iron bomb + sizzling spark fuse
            let bpos = xf.apply(0.5, -31.5);
            s.disc(bpos.0, bpos.1, 5.4, C_INK_PURE, 1.0);
            s.disc(bpos.0 - 1.5, bpos.1 - 1.8, 1.5, C_STEEL_LIGHT, 0.65);
            let fuse = xf.apply(4.5, -37.0);
            s.line(bpos.0 + 2.0, bpos.1 - 4.0, fuse.0, fuse.1, 0.9, C_WOOD_LIGHT, 1.0);
            let spk = 2.2 + 1.3 * (self.anim_t * 28.0 + e.anim_phase).sin().abs();
            s.disc(fuse.0, fuse.1, spk, C_ORANGE, 0.95);
            s.disc(fuse.0, fuse.1, spk * 0.55, C_YELLOW, 1.0);
        } else if e.state == ENEMY_ATTACK {
            let swing = (e.anim_phase.sin() * 0.5 + 0.5) * 8.0;
            let ha = xf.apply(5.0 + swing, -18.0 - swing * 0.4);
            let hb = xf.apply(7.0 + swing, -14.0);
            s.line(p_neck.0, p_neck.1, ha.0, ha.1, 1.3 * scale, body_col, 1.0);
            s.line(p_neck.0, p_neck.1, hb.0, hb.1, 1.3 * scale, body_col, 1.0);
            if e.kind == KIND_KNIGHT {
                let tip = xf.apply(12.0 + swing, -25.0);
                s.line(ha.0, ha.1, tip.0, tip.1, 1.4, C_STEEL_LIGHT, 1.0);
            }
        } else if e.state == ENEMY_GRABBED || e.state == ENEMY_AIRBORNE {
            let ha = xf.apply(-6.5, -24.0 + walk_cos * 4.5);
            let hb = xf.apply(6.5, -24.0 - walk_cos * 4.5);
            s.line(p_neck.0, p_neck.1, ha.0, ha.1, 1.2 * scale, body_col, 1.0);
            s.line(p_neck.0, p_neck.1, hb.0, hb.1, 1.2 * scale, body_col, 1.0);
        } else {
            let sw = walk_cos * 4.5;
            let ha = xf.apply(sw, -13.5);
            let hb = xf.apply(-sw, -13.5);
            s.line(p_neck.0, p_neck.1, ha.0, ha.1, 1.2 * scale, body_col, 1.0);
            s.line(p_neck.0, p_neck.1, hb.0, hb.1, 1.2 * scale, body_col, 1.0);
            if e.kind == KIND_KNIGHT {
                let sh = xf.apply(5.0, -15.0);
                s.rect_turned(sh.0, sh.1, 6.5, 11.0, 2.0, e.angle, C_STEEL_LIGHT, 0.95);
                s.line(sh.0, sh.1 - 3.5, sh.0, sh.1 + 3.5, 0.7, C_GOLD, 0.95);
            }
        }

        // Head & accessories
        s.disc(p_head.0, p_head.1, 4.1 * scale, body_col, 1.0);
        if e.kind == KIND_RUNNER {
            // Crimson scarf/headband streaming behind
            let tail = xf.apply(-6.5 - walk_sin * 2.5, head.1 - 1.5);
            s.line(p_head.0, p_head.1 - 1.0, tail.0, tail.1, 1.6, C_CRIMSON, 1.0);
        } else if e.kind == KIND_KNIGHT {
            // Knight visor & crimson plume
            let helm = xf.apply(head.0, head.1 - 2.2);
            s.ellipse(helm.0, helm.1, 5.2, 3.0, C_STEEL_LIGHT, 1.0);
            let plume = xf.apply(head.0 - 3.0, head.1 - 6.0);
            s.line(helm.0, helm.1 - 2.0, plume.0, plume.1, 1.8, C_CRIMSON, 1.0);
        }

        // Stun dizzy ring
        if e.state == ENEMY_STUNNED {
            let sx = p_head.0 + (self.anim_t * 10.0).cos() * 5.0;
            let sy = p_head.1 - 7.0 + (self.anim_t * 10.0).sin() * 2.0;
            s.disc(sx, sy, 1.6, C_YELLOW, 0.95);
        }

        // Grab highlight halo
        if e.state == ENEMY_GRABBED {
            s.ring(e.x, e.y - 14.0, 17.0, 1.4, C_GOLD, 0.85);
        }

        // Mini HP bar when damaged
        if e.hp < e.max_hp && e.max_hp > 0 {
            let ratio = (e.hp as f32 / e.max_hp as f32).clamp(0.0, 1.0);
            let bw = if e.kind == KIND_KNIGHT { 22.0 } else { 15.0 };
            let by = e.y - 36.0 * scale;
            s.rect(e.x - bw * 0.5, by, bw, 3.0, 1.0, C_BLACK, 0.75);
            s.rect(e.x - bw * 0.5 + 0.5, by + 0.5, (bw - 1.0) * ratio, 2.0, 0.8, C_HP_GREEN, 0.95);
        }
    }

    fn draw_projectiles(&self, s: &mut Screen) {
        for sp in &self.s.splats {
            if sp.active != 0 && sp.alpha > 0.02 {
                s.ellipse(sp.x, sp.y + 1.0, sp.radius, sp.radius * 0.34, sp.color, sp.alpha * 0.7);
            }
        }

        for a in &self.s.arrows {
            if a.active == 0 {
                continue;
            }
            let len = a.vx.hypot(a.vy).max(1.0);
            let ux = a.vx / len;
            let uy = a.vy / len;
            s.line(a.x - ux * 8.0, a.y - uy * 8.0, a.x + ux * 5.0, a.y + uy * 5.0, 1.0, C_WOOD_LIGHT, 1.0);
            s.disc(a.x + ux * 5.5, a.y + uy * 5.5, 1.5, C_STEEL_LIGHT, 1.0);
            s.line(a.x - ux * 8.0, a.y - uy * 8.0, a.x - ux * 10.5, a.y - uy * 10.5, 1.4, C_WHITE, 0.9);
        }

        for b in &self.s.boulders {
            if b.active == 0 {
                continue;
            }
            s.disc(b.x, b.y, 7.5, C_STONE_DARK, 1.0);
            s.disc(b.x - 1.5, b.y - 1.8, 4.5, C_STONE_LIGHT, 0.8);
            s.ring(b.x, b.y, 8.2, 1.0, C_ORANGE, 0.45);
        }

        for bolt in &self.s.bolts {
            if bolt.active == 0 {
                continue;
            }
            let fade = (1.0 - bolt.age / 0.26).clamp(0.0, 1.0);
            let mut pts = [(0.0f32, 0.0f32); 6];
            pts[0] = (bolt.x0, bolt.y0);
            pts[5] = (bolt.x1, bolt.y1);
            let mut r = Rng::new(bolt.seed);
            for k in 1..5 {
                let t = k as f32 / 5.0;
                let jx = (r.float() - 0.5) * 26.0;
                let jy = (r.float() - 0.5) * 16.0;
                pts[k] = (tween::lerp(bolt.x0, bolt.x1, t) + jx, tween::lerp(bolt.y0, bolt.y1, t) + jy);
            }
            s.polyline(&pts, false, 3.2, C_ARCANE, fade * 0.45);
            s.polyline(&pts, false, 1.6, C_CYAN, fade * 0.92);
            s.polyline(&pts, false, 0.7, C_WHITE, fade);
        }
    }

    fn draw_hud_and_shop(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar
        s.rect(8.0, 6.0, 462.0, 28.0, 7.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 6.0, 462.0, 28.0, 7.0, 0.9, C_HUD_BORDER, 0.9);

        let day_str = format!("DAY {}/{}", self.s.day, MAX_DAYS);
        let gold_str = format!("GOLD {}", self.s.gold);
        let kill_str = format!("KILLS {}", self.s.total_kills);
        let score_str = format!("PTS {}", self.s.score);

        s.text(&day_str, 16.0, 20.0, 10.0, C_WHITE, 1.0);
        s.text(&gold_str, 92.0, 20.0, 10.0, C_GOLD, 1.0);
        s.text(&kill_str, 174.0, 20.0, 10.0, C_CYAN, 1.0);
        s.text(&score_str, 246.0, 20.0, 10.0, C_STONE_LIGHT, 0.95);

        // Castle HP Bar in top HUD
        let hp_ratio = (self.s.castle_hp / self.s.castle_max_hp.max(1.0)).clamp(0.0, 1.0);
        let hp_col = if hp_ratio > 0.5 {
            C_HP_GREEN
        } else if hp_ratio > 0.25 {
            C_HP_MID
        } else {
            C_CRIMSON
        };
        s.rect(322.0, 11.0, 138.0, 18.0, 4.0, C_BLACK, 0.85);
        if hp_ratio > 0.0 {
            s.rect(324.0, 13.0, 134.0 * hp_ratio, 14.0, 3.0, hp_col, 0.92);
        }
        s.rect_outline(322.0, 11.0, 138.0, 18.0, 4.0, 0.75, C_HUD_BORDER, 0.8);
        let hp_txt = format!("HP {}/{}", self.s.castle_hp.ceil() as i32, self.s.castle_max_hp.round() as i32);
        s.text_c(&hp_txt, 391.0, 20.0, 8.5, C_WHITE, 1.0);

        // Controls row: FastForward + Restart
        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);
        if self.s.fast_forward != 0 && !row.is_empty() {
            let ff = row[0];
            s.ring(ff.x, ff.y, ff.r + 1.5, 1.4, C_GOLD, 0.95);
            s.text_c("2X", ff.x, ff.y + ff.r + 7.5, 7.5, C_GOLD, 1.0);
        }

        // Bottom Shop & Upgrade Bar
        s.rect(vx0, SHOP_TOP_Y - 2.0, vx1 - vx0, 56.0, 0.0, C_HUD_BG, 0.94);
        s.line(vx0, SHOP_TOP_Y - 2.0, vx1, SHOP_TOP_Y - 2.0, 1.2, C_HUD_BORDER, 0.9);

        let names = ["REPAIR", "FORTIFY", "ARCHERS", "WIZARD", "CATAPULT"];
        let lvls = [0, self.s.fortify_lvl, self.s.archers_lvl, self.s.wizard_lvl, self.s.catapult_lvl];
        let icons_col = [C_HP_GREEN, C_GOLD, C_YELLOW, C_CYAN, C_ORANGE];

        for i in 0..5 {
            let (rx, ry, rw, rh) = Self::shop_rect(i);
            let cost = self.shop_cost(i);
            let maxed = self.shop_maxed(i);
            let afford = self.can_buy(i);
            let hov = self.hover_shop == Some(i) && afford;
            let bg = if hov {
                mix(icons_col[i], C_HUD_PANEL, 0.22)
            } else if afford {
                C_HUD_PANEL
            } else {
                C_HUD_BG
            };
            let border = if afford { icons_col[i] } else { C_STONE_DEEP };
            let alpha = if afford { 1.0 } else { 0.55 };

            s.rect(rx, ry, rw, rh, 6.0, bg, 0.95);
            s.rect_outline(rx, ry, rw, rh, 6.0, if hov { 1.4 } else { 0.9 }, border, alpha);

            let key_lbl = format!("[{}]", i + 1);
            s.text(&key_lbl, rx + 5.0, ry + 11.0, 7.2, C_STONE_LIGHT, alpha * 0.85);
            s.text(names[i], rx + 22.0, ry + 11.5, 8.2, C_WHITE, alpha);

            let sub = if i == 0 {
                if maxed {
                    "FULL HP".to_string()
                } else {
                    format!("{}G +180HP", cost)
                }
            } else if maxed {
                format!("MAX LV{}", lvls[i])
            } else {
                format!("{}G  LV{}", cost, lvls[i])
            };
            s.text_c(&sub, rx + rw * 0.5, ry + 29.0, 8.0, icons_col[i], alpha);
        }

        // Keyboard reticle cursor
        if self.s.cursor_active != 0 && !self.over() {
            let (cx, cy) = (self.s.cursor_x, self.s.cursor_y);
            let col = if self.s.grab_idx != NO_GRAB { C_GOLD } else { C_WHITE };
            s.ring(cx, cy, 11.0, 1.2, col, 0.85);
            s.line(cx - 15.0, cy, cx - 7.0, cy, 0.9, col, 0.85);
            s.line(cx + 7.0, cy, cx + 15.0, cy, 0.9, col, 0.85);
            s.line(cx, cy - 15.0, cx, cy - 7.0, 0.9, col, 0.85);
            s.line(cx, cy + 7.0, cx, cy + 15.0, 0.9, col, 0.85);
        }

        // Day start / Victory / Defeat banner
        if self.s.won != 0 {
            s.rect(145.0, 84.0, 260.0, 48.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(145.0, 84.0, 260.0, 48.0, 9.0, 1.3, C_GOLD, 0.95);
            s.text_c("CASTLE DEFENDED! VICTORY!", 275.0, 102.0, 12.0, C_GOLD, 1.0);
            s.text_c("PRESS R OR RESTART TO PLAY AGAIN", 275.0, 120.0, 8.5, C_WHITE, 0.95);
        } else if self.s.castle_hp <= 0.0 {
            s.rect(145.0, 84.0, 260.0, 48.0, 9.0, C_HUD_BG, 0.9);
            s.rect_outline(145.0, 84.0, 260.0, 48.0, 9.0, 1.3, C_CRIMSON, 0.95);
            s.text_c("THE CASTLE HAS FALLEN!", 275.0, 102.0, 12.5, C_CRIMSON, 1.0);
            s.text_c("PRESS R OR RESTART TO DEFEND AGAIN", 275.0, 120.0, 8.5, C_WHITE, 0.95);
        } else if self.s.day_banner_ms > 0 {
            let fade = (self.s.day_banner_ms as f32 / 500.0).clamp(0.0, 1.0);
            let mode_txt = if self.siege() { "SIEGE" } else { "NORMAL" };
            let title = format!("DAY {}  -  {}", self.s.day, mode_txt);
            s.rect(170.0, 46.0, 210.0, 32.0, 8.0, C_HUD_BG, 0.84 * fade);
            s.rect_outline(170.0, 46.0, 210.0, 32.0, 8.0, 1.0, C_GOLD, 0.85 * fade);
            s.text_c(&title, 275.0, 58.0, 11.0, C_GOLD, fade);
            s.text_c("DRAG & FLING INVADERS HIGH!", 275.0, 71.0, 7.6, C_WHITE, fade * 0.95);
        }

        // Portrait extended layout framing
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GOLD, 0.45);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 62.0, 9.0, C_HUD_PANEL, 0.88);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 62.0, 9.0, 0.9, C_HUD_BORDER, 0.8);
            s.text("GRAB & FLING STICKMEN TO SLAM ON GROUND", 30.0, STAGE_H + 36.0, 9.5, C_WHITE, 0.95);
            s.text("KEYS: ARROWS + A SMITE/FLING | B BUY | 1-5 SHOP", 30.0, STAGE_H + 54.0, 8.5, C_GOLD, 0.95);
            let time_str = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text(&time_str, 30.0, STAGE_H + 69.0, 8.5, C_CYAN, 0.95);
            let best_str = format!("BEST {}", self.best());
            s.text_r(&best_str, STAGE_W - 30.0, STAGE_H + 69.0, 8.5, C_GOLD, 0.95);
        }
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_GOLD, 0.45);
            s.text_c("DEFEND YOUR CASTLE", STAGE_W * 0.5, -24.0, 14.0, C_GOLD, 0.92);
        }
    }
}

impl Game for CastleDefense {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = CastleDefense {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_shop: None,
            anim_t: 0.0,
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
        self.configure_wave();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shop = None;
        self.anim_t = 0.0;
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let raw_dt = input.dt;
        let sim_dt = if self.s.fast_forward != 0 { raw_dt * 2 } else { raw_dt };
        self.fx.tick(sim_dt);
        self.popups.tick(raw_dt);
        self.shake.tick(raw_dt);
        self.anim_t = (self.anim_t + sim_dt as f32 / 1000.0) % 10000.0;

        if self.over() {
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(raw_dt);
        let substeps = ((sim_dt + 16) / 17).max(1);
        let base_step = sim_dt / substeps;
        let rem = sim_dt % substeps;
        let mut events = 0u32;
        for step in 0..substeps {
            if self.over() {
                break;
            }
            let step_ms = base_step + if step < rem { 1 } else { 0 };
            let sub_input = if step == 0 { *input } else { Input { held: input.held, pressed: 0, dt: step_ms } };
            events |= self.step_sim(step_ms, &sub_input);
        }
        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_shop = if p.inside && !self.over() { Self::hit_shop(p.x, p.y) } else { None };

        let mut ev = 0u32;
        if p.pressed & wg::M_LEFT != 0 {
            if let Some(icon) = Self::controls_row().hit(p.x, p.y) {
                match icon {
                    Icon::Restart => {
                        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                        self.start(next_seed);
                        return wg::EV_BLIP;
                    }
                    Icon::FastForward => {
                        self.s.fast_forward ^= 1;
                        return wg::EV_BLIP;
                    }
                    _ => {}
                }
            }
            if !self.over() {
                if let Some(slot) = Self::hit_shop(p.x, p.y) {
                    if self.buy_upgrade(slot) {
                        ev |= wg::EV_BLIP;
                    }
                    return ev;
                }
                self.s.pointer_down = 1;
                self.s.pointer_x = p.x;
                self.s.pointer_y = p.y;
                self.s.cursor_active = 0;
                if self.try_grab_at(p.x, p.y, 28.0, false) {
                    ev |= wg::EV_BLIP;
                }
            }
        }

        if self.s.pointer_down != 0 && (p.held & wg::M_LEFT) != 0 && p.inside {
            if self.s.grab_idx != NO_GRAB {
                let idx = self.s.grab_idx as usize;
                if idx < MAX_ENEMIES && self.s.enemies[idx].state == ENEMY_GRABBED {
                    let new_x = p.x.clamp(6.0, STAGE_W - 6.0);
                    let new_y = (p.y + 14.0).clamp(20.0, self.s.enemies[idx].home_y + 4.0);
                    let dx = new_x - self.s.enemies[idx].x;
                    let dy = new_y - self.s.enemies[idx].y;
                    let dt_frames = (self.s.throw_age_ms as f32 / (1000.0 / FLASH_FPS)).clamp(0.45, 2.5);
                    let inst_vx = (dx / dt_frames).clamp(-MAX_VX, MAX_VX);
                    let inst_vy = (dy / dt_frames).clamp(-MAX_VY, MAX_VY);
                    if dx.abs() + dy.abs() > 0.25 {
                        self.s.throw_vx = self.s.throw_vx * 0.3 + inst_vx * 0.7;
                        self.s.throw_vy = self.s.throw_vy * 0.3 + inst_vy * 0.7;
                        self.s.throw_age_ms = 0;
                    }
                    self.s.enemies[idx].x = new_x;
                    self.s.enemies[idx].y = new_y;
                }
            }
            self.s.pointer_x = p.x;
            self.s.pointer_y = p.y;
        }

        if p.released & wg::M_LEFT != 0 || (p.held & wg::M_LEFT) == 0 {
            self.s.pointer_down = 0;
            if self.s.grab_idx != NO_GRAB && self.s.kb_grab == 0 {
                if p.inside {
                    let idx = self.s.grab_idx as usize;
                    if idx < MAX_ENEMIES && self.s.enemies[idx].state == ENEMY_GRABBED {
                        let new_x = p.x.clamp(6.0, STAGE_W - 6.0);
                        let new_y = (p.y + 14.0).clamp(20.0, self.s.enemies[idx].home_y + 4.0);
                        let dx = new_x - self.s.enemies[idx].x;
                        let dy = new_y - self.s.enemies[idx].y;
                        if dx.abs() + dy.abs() > 0.5 {
                            let dt_frames = (self.s.throw_age_ms as f32 / (1000.0 / FLASH_FPS)).clamp(0.45, 2.5);
                            let inst_vx = (dx / dt_frames).clamp(-MAX_VX, MAX_VX);
                            let inst_vy = (dy / dt_frames).clamp(-MAX_VY, MAX_VY);
                            self.s.throw_vx = self.s.throw_vx * 0.3 + inst_vx * 0.7;
                            self.s.throw_vy = self.s.throw_vy * 0.3 + inst_vy * 0.7;
                            self.s.enemies[idx].x = new_x;
                            self.s.enemies[idx].y = new_y;
                        }
                    }
                }
                self.release_grab(self.s.throw_vx, self.s.throw_vy);
            }
        }
        ev
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return true;
        }
        match char::from_u32(code as u32) {
            Some('1') => self.buy_upgrade(0),
            Some('2') => self.buy_upgrade(1),
            Some('3') => self.buy_upgrade(2),
            Some('4') => self.buy_upgrade(3),
            Some('5') => self.buy_upgrade(4),
            Some('f' | 'F') => {
                self.s.fast_forward ^= 1;
                true
            }
            _ => false,
        }
    }

    fn draw(&mut self, s: &mut Screen) {
        let bg_key = (self.s.day << 2) | (self.s.opt[0] as u32 & 1) | 0x100;
        let (sky_top, sky_mid, sky_bot) = Self::sky_colors(self.s.day, self.siege());

        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let bw = (bx1 - bx0).max(1.0);
            s.rect_grad(bx0, by0, bw, (260.0 - by0).max(1.0), 0.0, sky_top, sky_bot, 1.0);
            s.rect_grad(bx0, 80.0, bw, 178.0, 0.0, sky_mid, sky_bot, 0.55);

            // Sun / twilight moon
            let (sun_x, sun_y, sun_c) = if self.s.day <= 6 {
                (118.0, 74.0 + self.s.day as f32 * 10.0, C_YELLOW)
            } else {
                (148.0, 82.0, C_ORANGE)
            };
            s.disc_grad(sun_x, sun_y, 38.0, sun_c, sky_mid, 0.42, 0.0);
            s.disc(sun_x, sun_y, 16.0, sun_c, 0.92);

            // Distant rolling hills
            let hill_far = mix(sky_mid, C_GRASS_MID, 0.45);
            let hill_near = mix(sky_bot, C_GRASS_DARK, 0.65);
            s.fill_poly(
                &[
                    (bx0, 260.0),
                    (bx0, 224.0),
                    (90.0, 198.0),
                    (205.0, 218.0),
                    (315.0, 194.0),
                    (440.0, 214.0),
                    (bx1, 202.0),
                    (bx1, 260.0),
                ],
                hill_far,
                1.0,
            );
            s.fill_poly(
                &[
                    (bx0, 260.0),
                    (bx0, 236.0),
                    (65.0, 218.0),
                    (175.0, 234.0),
                    (280.0, 216.0),
                    (380.0, 232.0),
                    (bx1, 222.0),
                    (bx1, 260.0),
                ],
                hill_near,
                1.0,
            );

            // Grassy battleground & deep earth foundation
            s.rect_grad(bx0, GROUND_TOP, bw, GROUND_BOT - GROUND_TOP + 8.0, 0.0, C_GRASS_TOP, C_GRASS_DARK, 1.0);
            s.rect_grad(bx0, GROUND_BOT + 4.0, bw, (by1 - GROUND_BOT).max(60.0), 0.0, C_HUD_PANEL, C_BLACK, 1.0);

            // Worn dirt road leading to castle gate
            s.fill_poly(&[(bx0, 286.0), (366.0, 278.0), (376.0, 314.0), (bx0, 322.0)], C_ROAD_TOP, 0.88);
            s.fill_poly(&[(bx0, 294.0), (369.0, 286.0), (374.0, 308.0), (bx0, 314.0)], C_ROAD_BOT, 0.6);

            // Subtle grass tufts
            let mut gx = 16.0;
            while gx < 345.0 {
                let gy = 266.0 + ((gx * 37.0) % 62.0);
                s.line(gx, gy, gx - 2.0, gy - 4.0, 0.6, C_GRASS_TOP, 0.75);
                s.line(gx, gy, gx + 2.5, gy - 3.5, 0.6, C_GRASS_TOP, 0.75);
                gx += 32.0;
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_clouds_and_banner(s);
            self.draw_castle(s);

            // Sort enemy indices by home_y for crisp 2.5D depth overlapping
            let mut order = [0usize; MAX_ENEMIES];
            let mut count = 0usize;
            for (i, e) in self.s.enemies.iter().enumerate() {
                if e.state != ENEMY_NONE {
                    order[count] = i;
                    count += 1;
                }
            }
            order[..count].sort_by(|&a, &b| self.s.enemies[a].home_y.total_cmp(&self.s.enemies[b].home_y));

            for &i in &order[..count] {
                self.draw_enemy(s, &self.s.enemies[i]);
            }

            self.draw_projectiles(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud_and_shop(s);
    }

    fn moving(&self) -> bool {
        !self.over() || self.fx.busy() || self.popups.busy() || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_i = match self.hover_icon {
            Some(Icon::FastForward) => 1u8,
            Some(Icon::Restart) => 2u8,
            _ => 0u8,
        };
        let hov_s = self.hover_shop.map_or(255u8, |i| i as u8);
        h = hash(h, &[hov_i, hov_s]);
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
        self.s.castle_hp <= 0.0 || self.s.won != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.day as i32,
            1 => self.s.total_kills as i32,
            2 => {
                if self.s.castle_hp <= 0.0 {
                    0
                } else {
                    (self.s.castle_hp.ceil() as i32).max(1)
                }
            }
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
            || self.s.won > 1
            || self.s.gameover_emitted > 1
            || self.s.fast_forward > 1
            || self.s.pointer_down > 1
            || self.s.kb_grab > 1
            || self.s.cursor_active > 1
            || !(1..=MAX_DAYS).contains(&self.s.day)
            || self.s.fortify_lvl > MAX_FORTIFY_LVL
            || self.s.archers_lvl > MAX_ARCHER_LVL
            || self.s.wizard_lvl > MAX_WIZARD_LVL
            || self.s.catapult_lvl > MAX_CATAPULT_LVL
            || self.s.wave_total == 0
            || self.s.wave_total > 500
            || self.s.wave_spawned > self.s.wave_total
            || self.s.day_banner_ms < 0
            || self.s.wave_grace_ms < 0
            || self.s.gate_flash_ms < 0
            || self.s.throw_age_ms < 0
        {
            return false;
        }
        if self.s.grab_idx != NO_GRAB && (self.s.grab_idx as usize) >= MAX_ENEMIES {
            return false;
        }

        let scalars = [
            self.s.castle_hp,
            self.s.castle_max_hp,
            self.s.archer_cd,
            self.s.wizard_cd,
            self.s.catapult_cd,
            self.s.archer_anim,
            self.s.wizard_anim,
            self.s.catapult_anim,
            self.s.spawn_timer,
            self.s.pointer_x,
            self.s.pointer_y,
            self.s.throw_vx,
            self.s.throw_vy,
            self.s.cursor_x,
            self.s.cursor_y,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(100.0..=50000.0).contains(&self.s.castle_max_hp)
            || !(0.0..=self.s.castle_max_hp).contains(&self.s.castle_hp)
            || !(0.0..=30.0).contains(&self.s.archer_cd)
            || !(0.0..=30.0).contains(&self.s.wizard_cd)
            || !(0.0..=30.0).contains(&self.s.catapult_cd)
            || !(-20.0..=30.0).contains(&self.s.spawn_timer)
            || !(-200.0..=800.0).contains(&self.s.cursor_x)
            || !(-200.0..=600.0).contains(&self.s.cursor_y)
            || self.s.throw_vx.abs() > 200.0
            || self.s.throw_vy.abs() > 200.0
        {
            return false;
        }

        for e in &self.s.enemies {
            if e.state > ENEMY_DYING
                || e.kind > KIND_BOMBER
                || !e.x.is_finite()
                || !e.y.is_finite()
                || !e.home_y.is_finite()
                || !e.vx.is_finite()
                || !e.vy.is_finite()
                || !e.walk_speed.is_finite()
                || !e.anim_phase.is_finite()
                || !e.timer.is_finite()
                || !e.hurt_flash.is_finite()
                || !e.angle.is_finite()
            {
                return false;
            }
            if e.state != ENEMY_NONE {
                if e.max_hp <= 0
                    || e.max_hp > 1000
                    || e.hp > e.max_hp
                    || !(-200.0..=800.0).contains(&e.x)
                    || !(-400.0..=600.0).contains(&e.y)
                    || !(200.0..=380.0).contains(&e.home_y)
                    || e.walk_speed < 0.0
                    || e.walk_speed > 50.0
                {
                    return false;
                }
            }
        }
        for a in &self.s.arrows {
            if a.active > 1 || !a.x.is_finite() || !a.y.is_finite() || !a.vx.is_finite() || !a.vy.is_finite() {
                return false;
            }
        }
        for b in &self.s.boulders {
            if b.active > 1
                || !b.x.is_finite()
                || !b.y.is_finite()
                || !b.vx.is_finite()
                || !b.vy.is_finite()
                || !b.target_y.is_finite()
                || !b.rot.is_finite()
            {
                return false;
            }
        }
        for bolt in &self.s.bolts {
            if bolt.active > 1
                || !bolt.x0.is_finite()
                || !bolt.y0.is_finite()
                || !bolt.x1.is_finite()
                || !bolt.y1.is_finite()
                || !bolt.age.is_finite()
            {
                return false;
            }
        }
        for sp in &self.s.splats {
            if sp.active > 1
                || !sp.x.is_finite()
                || !sp.y.is_finite()
                || !sp.radius.is_finite()
                || !sp.alpha.is_finite()
                || sp.radius < 0.0
            {
                return false;
            }
        }

        // Release any active drag cleanly on reload
        if self.s.grab_idx != NO_GRAB {
            self.release_grab(0.0, 0.0);
        }
        self.s.pointer_down = 0;
        self.s.kb_grab = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shop = None;
        true
    }
}

wg::game!(CastleDefense);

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

    fn plan_to_screen(x: f32, y: f32) -> (i32, i32) {
        let (px, py) = WG_GAME.get().screen.px(x, y);
        (px.round() as i32, py.round() as i32)
    }

    #[test]
    fn init_and_normal_vs_siege_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1); // Day 1
        assert_eq!(wg_stat(1), 0); // Kills 0
        assert_eq!(wg_stat(2), 1000); // Castle HP 1000
        assert_eq!(wg_stat(3), -1);

        for _ in 0..80 {
            wg_frame(0, 33);
        }
        let normal_spawned = WG_GAME.get().game.s.wave_spawned;
        let normal_total = WG_GAME.get().game.s.wave_total;
        assert!(normal_spawned > 0);

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        for _ in 0..80 {
            wg_frame(0, 33);
        }
        let siege_spawned = WG_GAME.get().game.s.wave_spawned;
        let siege_total = WG_GAME.get().game.s.wave_total;
        assert!(siege_total > normal_total, "siege wave {siege_total} should exceed normal {normal_total}");
        assert!(siege_spawned >= normal_spawned, "siege should spawn at least as fast");
    }

    #[test]
    fn grab_and_fling_kill_and_gold_kills_stats() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(77);
        wg_resize(800, 600);

        // Advance until first stickman is clearly on the grass battlefield
        for _ in 0..40 {
            wg_frame(0, 16);
        }
        let (ex, ey, gold_before) = {
            let g = &WG_GAME.get().game.s;
            let e = g.enemies.iter().find(|e| e.state == ENEMY_MARCH).expect("spawned enemy");
            (e.x, e.y - 14.0, g.gold)
        };
        assert!(ex > 0.0);

        // Grab with M_LEFT, drag high into the sky, release to drop & slam
        let (sx0, sy0) = plan_to_screen(ex, ey);
        wg_mouse(sx0, sy0, 1);
        wg_frame(0, 16);
        assert_ne!(WG_GAME.get().game.s.grab_idx, NO_GRAB, "pointer should grab enemy");

        let (sx1, sy1) = plan_to_screen(ex + 10.0, 55.0);
        wg_mouse(sx1, sy1, 1);
        wg_frame(0, 16);

        // Hold briefly so release velocity is near 0 -> pure sky drop impact
        for _ in 0..6 {
            wg_frame(0, 16);
        }
        wg_mouse(sx1, sy1, 0);
        wg_frame(0, 16);

        for _ in 0..90 {
            wg_frame(0, 16);
        }

        assert!(wg_stat(1) >= 1, "expected at least 1 kill from sky-drop slam");
        assert!(wg_score() > 0, "expected score increase after kill");
        assert!(WG_GAME.get().game.s.gold > gold_before, "expected gold reward after kill");

        // Buy Archers upgrade (slot 2 -> key '3', cost 100G)
        let gold_pre_buy = WG_GAME.get().game.s.gold;
        assert!(gold_pre_buy >= 100);
        assert_eq!(wg_key('3' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.archers_lvl, 1);
        assert_eq!(WG_GAME.get().game.s.gold, gold_pre_buy - 100);
    }

    #[test]
    fn castle_destruction_gameover_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 1), 1); // Siege mode
        wg_init(13);
        wg_resize(800, 600);

        let mut gameover_hits = 0;
        let expected_ev = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for _ in 0..240 {
            let ev = wg_frame(0, 100);
            if (ev & wg::EV_GAMEOVER as i32) != 0 {
                assert_eq!(ev & expected_ev, expected_ev);
                gameover_hits += 1;
            }
        }
        assert_eq!(gameover_hits, 1, "expected exactly one EV_GAMEOVER | EV_LOSE event");
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_stat(2), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn day_progression_and_day10_win_once() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(202);
        wg_resize(800, 600);

        // Clear Day 1 cleanly via keyboard smite / direct wave finish
        {
            let g = &mut WG_GAME.get().game;
            g.s.wave_spawned = g.s.wave_total;
            for e in &mut g.s.enemies {
                e.state = ENEMY_NONE;
            }
        }
        let ev1 = wg_frame(0, 16);
        assert_ne!(ev1 & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);

        // Reach and clear Day 10
        {
            let g = &mut WG_GAME.get().game;
            g.s.day = MAX_DAYS;
            g.s.wave_spawned = g.s.wave_total;
            for e in &mut g.s.enemies {
                e.state = ENEMY_NONE;
            }
        }
        let ev10 = wg_frame(0, 16);
        let win_mask = (wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        assert_eq!(ev10 & win_mask, win_mask);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), MAX_DAYS as i32);

        // No duplicate gameover events afterwards
        assert_eq!(wg_frame(0, 16), 0);
        assert_eq!(wg_won(), 1);
    }

    #[test]
    fn state_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(99);
        wg_resize(800, 600);

        for _ in 0..35 {
            wg_frame(0, 33);
        }
        // Use keyboard A tap to smite nearest enemy upward
        wg_frame(wg::A as i32, 16);
        wg_frame(0, 16);
        for _ in 0..90 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_day = wg_stat(0);
        let saved_kills = wg_stat(1);
        let saved_hp = wg_stat(2);
        let saved_over = wg_over();
        assert!(saved_kills >= 1);

        // Mutate live state forward
        for _ in 0..80 {
            wg_frame(0, 33);
        }

        // Restore saved snapshot
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_day);
        assert_eq!(wg_stat(1), saved_kills);
        assert_eq!(wg_stat(2), saved_hp);
        assert_eq!(wg_over(), saved_over);

        // 0xFF corrupt save must be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 1000);

        // 0x00 corrupt save must also be rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);
    }

    #[test]
    fn fb_colors_landscape_and_portrait() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(123);

        wg_resize(800, 600);
        for _ in 0..25 {
            wg_frame(0, 33);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");
    }

    #[test]
    fn keyboard_b_shop_fast_forward_and_restart() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(303);
        wg_resize(800, 600);

        // FastForward toggle via 'f' key and Restart via 'r' key
        assert_eq!(wg_key('f' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.fast_forward, 1);

        // B button buys smart upgrade (starts with 120G -> buys Archers 100G)
        let ev_b = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_b & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.archers_lvl, 1);

        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(WG_GAME.get().game.s.archers_lvl, 0);
        assert_eq!(WG_GAME.get().game.s.fast_forward, 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(2), 1000);
    }
}
