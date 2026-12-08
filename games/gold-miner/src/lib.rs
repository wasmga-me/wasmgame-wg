//! Gold Miner — native `wasmgame-wg` port decoded from `gold_miner.swf`
//! (`flash/decoded/gold-miner/meta.json`, stage `550x400` @ 18 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `flash/decoded/gold-miner/meta.json`: `stage_width = 550.0`, `stage_height = 400.0`,
//!   `fps = 18.0`, frame labels `"L1_1"`..`"L10_3"`, earthy subterranean & gold palette
//!   (`#ffffcc`, `#8f7001`, `#ffff00`, `#febe01`, `#eeb301`, `#ab8601`, `#ffcc99`,
//!   `#17255e`, `#666666`, `#cccccc`, `#999999`, `#9e6036`, `#d6883a`, `#764629`).
//! - `scripts/DefineButton2_35/BUTTONCONDACTION on(release).as`, `frame_15/DoAction.as`,
//!   `frame_52/DoAction.as`, `frame_90/DoAction.as`, `frame_130/DoAction.as`:
//!   `minerStrength = 10`, `total = 10` stages, `time = 60` s (`45` s in Rush mode),
//!   stage quota scaling (`$650`, `$1,195`, `$2,010`, `$3,095`, `$4,450`, `$6,075`,
//!   `$7,970`, `$10,135`, `$12,570`, `$15,275`), and per-stage shop buff resets.
//! - `scripts/DefineSprite_298` (`frame_1`, `frame_2..42`, `frame_44/PlaceObject2_297_34`):
//!   pendulum claw sweep across `[-72°, +72°]`, `Down` key / click cast, and authentic
//!   weight-dependent reel formula (`minerStrength - weight`, super-fast empty/dynamite/power
//!   retract when `stickBonus == 1 || strength == 1`).
//! - `scripts/DefineSprite_204..331`: item classes & weights — small gold (`$50`, w=3),
//!   medium gold (`$100`, w=7), large gold (`$250`, w=8), giant gold (`$500`, w=9),
//!   small/large rocks (`$11` w=8, `$20` w=9), diamonds (`$600`, w=2), bones/skulls
//!   (`$1`/`$7`/`$20`, w=2..3), scuttling moles & diamond moles (`$2` w=3, `$602` w=5),
//!   mystery `?` grab bags (`$100..$800`, Strength boost, or free Dynamite), and
//!   explosive TNT barrels (`DefineSprite_263`, chain-reaction blast on contact).
//! - `scripts/DefineButton2_294`, `DefineSprite_265`, `DefineButton2_89..110`:
//!   dynamite blast while reeling (`Up`/`B`/click cart dynamite), plus Prospector Shop
//!   upgrades (`Dynamite`, `Strength Drink`, `Lucky Clover`, `Rock Book`, `Diamond Polish`).

use core::f32::consts::{PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::circle_vs_seg;
use wg::tween;
use wg::{bytes_of, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Transform, Vec2};

const SAVE_VERSION: u32 = 0x474D_4E31;
const FLASH_FPS: f32 = 18.0;

const STAGE_W: f32 = 550.0;
const STAGE_H: f32 = 400.0;

const GROUND_Y: f32 = 72.0;
const WINCH_X: f32 = 275.0;
const WINCH_Y: f32 = 60.0;
const MIN_ROPE_LEN: f32 = 22.0;
const MAX_ROPE_LEN: f32 = 430.0;
const MAX_SWING_RAD: f32 = 72.0 * PI / 180.0;
const CLAW_HIT_R: f32 = 7.5;
const TNT_BLAST_R: f32 = 94.0;

const EXTEND_SPEED_CLASSIC: f32 = 19.0 * FLASH_FPS;
const EXTEND_SPEED_RUSH: f32 = 22.5 * FLASH_FPS;
const SWING_RATE_CLASSIC: f32 = 1.62;
const SWING_RATE_RUSH: f32 = 1.92;
const FAST_REEL_SPEED: f32 = 24.5 * FLASH_FPS;

const TIME_CLASSIC_MS: i32 = 60_000;
const TIME_RUSH_MS: i32 = 45_000;
const MAX_STAGES: u32 = 10;
const BASE_MINER_STRENGTH: i32 = 10;
const MAX_DYNAMITE: u32 = 5;
const MAX_ITEMS: usize = 32;

const HUD_RIGHT: f32 = STAGE_W - 10.0;
const HUD_BTN_Y: f32 = 24.0;

// Game phases (u32 for Plain safety)
const PHASE_PLAY: u32 = 0;
const PHASE_SHOP: u32 = 1;
const PHASE_OVER: u32 = 2;

// Claw states (u32 for Plain safety)
const CLAW_SWING: u32 = 0;
const CLAW_EXTEND: u32 = 1;
const CLAW_REEL_EMPTY: u32 = 2;
const CLAW_REEL_ITEM: u32 = 3;
const CLAW_BANK: u32 = 4;

// Item kinds (u32 for Plain safety)
const KIND_NONE: u32 = 0;
const KIND_GOLD_SMALL: u32 = 1;
const KIND_GOLD_MED: u32 = 2;
const KIND_GOLD_LARGE: u32 = 3;
const KIND_GOLD_GIANT: u32 = 4;
const KIND_ROCK_SMALL: u32 = 5;
const KIND_ROCK_LARGE: u32 = 6;
const KIND_DIAMOND: u32 = 7;
const KIND_BONE: u32 = 8;
const KIND_SKULL: u32 = 9;
const KIND_MYSTERY_BAG: u32 = 10;
const KIND_MOLE: u32 = 11;
const KIND_MOLE_DIAMOND: u32 = 12;
const KIND_TNT: u32 = 13;

// Shop slots
const SHOP_DYNAMITE: usize = 0;
const SHOP_STRENGTH: usize = 1;
const SHOP_CLOVER: usize = 2;
const SHOP_ROCK_BOOK: usize = 3;
const SHOP_DIAMOND_POLISH: usize = 4;
const SHOP_ITEMS: usize = 5;
const SHOP_NEXT: u32 = 5;

// Authentic Gold Miner palette anchored to `flash/decoded/gold-miner/meta.json`
const C_CREAM: u32 = hex(0xffffcc);
const C_GOLD_DARK: u32 = hex(0x8f7001);
const C_GOLD_YELLOW: u32 = hex(0xffff00);
const C_GOLD_BRIGHT: u32 = hex(0xfebe01);
const C_GOLD_WARM: u32 = hex(0xeeb301);
const C_GOLD_AMBER: u32 = hex(0xab8601);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x000000);
const C_SKIN: u32 = hex(0xffcc99);
const C_NAVY: u32 = hex(0x17255e);
const C_ROCK_DARK: u32 = hex(0x666666);
const C_ROCK_LIGHT: u32 = hex(0xcccccc);
const C_ROCK_MID: u32 = hex(0x999999);
const C_EARTH_MID: u32 = hex(0x9e6036);
const C_EARTH_OCHRE: u32 = hex(0xd6883a);
const C_EARTH_DARK: u32 = hex(0x764629);

// Complementary sky, gem, hazard, and UI colors
const C_SKY_TOP: u32 = hex(0xd88824);
const C_SKY_BOT: u32 = hex(0xfae39c);
const C_MESA: u32 = hex(0xb66d32);
const C_EARTH_DEEP: u32 = hex(0x4b2917);
const C_EARTH_ABYSS: u32 = hex(0x2a150b);
const C_TIMBER_LIGHT: u32 = hex(0xc27b3c);
const C_TIMBER_DARK: u32 = hex(0x5b3218);
const C_DIAMOND_CORE: u32 = hex(0xb8f8ff);
const C_DIAMOND_MID: u32 = hex(0x3ad7ec);
const C_DIAMOND_DARK: u32 = hex(0x0d7fa8);
const C_DYN_RED: u32 = hex(0xd93025);
const C_DYN_DARK: u32 = hex(0x8f1710);
const C_ORANGE: u32 = hex(0xff8c1a);
const C_SHIRT_RED: u32 = hex(0xc93b2b);
const C_CLOVER_GREEN: u32 = hex(0x32c24d);
const C_CLOVER_DARK: u32 = hex(0x18732a);
const C_MOLE_FUR: u32 = hex(0x523421);
const C_MOLE_LIGHT: u32 = hex(0x875c40);
const C_HUD_BG: u32 = hex(0x1b120b);
const C_HUD_BORDER: u32 = hex(0xd6883a);
const C_GREEN_GO: u32 = hex(0x46e06a);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct MineItem {
    pub active: u32,
    pub kind: u32,
    pub price: u32,
    pub weight: i32,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub vx: f32,
    pub home_x: f32,
    pub patrol_half: f32,
    pub phase: f32,
}
unsafe impl Plain for MineItem {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub cash: u32,
    pub stage_earned: u32,
    pub goal: u32,
    pub goal_addon: u32,
    pub stage: u32,
    pub phase: u32,
    pub won: u32,
    pub lost: u32,
    pub gameover_emitted: u32,
    pub last_cleared_stage: i32,
    pub last_stage_score: u32,
    pub elapsed_ms: i32,
    pub stage_time_ms: i32,
    pub dynamite: u32,
    pub miner_strength: i32,
    pub strength_active: u32,
    pub clover_bonus: u32,
    pub rock_bonus: u32,
    pub diamond_bonus: u32,
    pub claw_state: u32,
    pub swing_phase: f32,
    pub claw_angle: f32,
    pub rope_len: f32,
    pub winch_spin: f32,
    pub bank_timer: f32,
    pub blast_flash: f32,
    pub grabbed_kind: u32,
    pub grabbed_price: u32,
    pub grabbed_weight: i32,
    pub grabbed_radius: f32,
    pub shop_cursor: u32,
    pub shop_prices: [u32; SHOP_ITEMS],
    pub shop_bought: [u32; SHOP_ITEMS],
    pub items: [MineItem; MAX_ITEMS],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            cash: 0,
            stage_earned: 0,
            goal: 650,
            goal_addon: 275,
            stage: 0,
            phase: PHASE_PLAY,
            won: 0,
            lost: 0,
            gameover_emitted: 0,
            last_cleared_stage: -1,
            last_stage_score: 0,
            elapsed_ms: 0,
            stage_time_ms: TIME_CLASSIC_MS,
            dynamite: 0,
            miner_strength: BASE_MINER_STRENGTH,
            strength_active: 0,
            clover_bonus: 0,
            rock_bonus: 0,
            diamond_bonus: 0,
            claw_state: CLAW_SWING,
            swing_phase: 0.0,
            claw_angle: 0.0,
            rope_len: MIN_ROPE_LEN,
            winch_spin: 0.0,
            bank_timer: 0.0,
            blast_flash: 0.0,
            grabbed_kind: KIND_NONE,
            grabbed_price: 0,
            grabbed_weight: 0,
            grabbed_radius: 0.0,
            shop_cursor: SHOP_NEXT,
            shop_prices: [150, 180, 90, 75, 280],
            shop_bought: [0; SHOP_ITEMS],
            items: [MineItem::default(); MAX_ITEMS],
        }
    }
}

pub struct GoldMiner {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    anim_phase: f32,
    hover_icon: Option<Icon>,
    hover_shop: Option<usize>,
    hover_next: bool,
    hover_dyn: bool,
}

impl Default for GoldMiner {
    fn default() -> Self {
        Self::new()
    }
}

impl GoldMiner {
    fn is_rush(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn stage_duration_ms(&self) -> i32 {
        if self.is_rush() {
            TIME_RUSH_MS
        } else {
            TIME_CLASSIC_MS
        }
    }

    fn extend_speed(&self) -> f32 {
        if self.is_rush() {
            EXTEND_SPEED_RUSH
        } else {
            EXTEND_SPEED_CLASSIC
        }
    }

    fn swing_rate(&self) -> f32 {
        if self.is_rush() {
            SWING_RATE_RUSH
        } else {
            SWING_RATE_CLASSIC
        }
    }

    fn controls_row(phase: u32) -> controls::Row {
        if phase == PHASE_SHOP {
            controls::row(&[Icon::Go, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
        } else {
            controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
        }
    }

    fn dynamite_rect() -> wg::Rect {
        wg::Rect::new(304.0, 26.0, 40.0, 38.0)
    }

    fn shop_card_rect(idx: usize) -> wg::Rect {
        let w = 96.0;
        let gap = 8.0;
        let x0 = 19.0 + idx as f32 * (w + gap);
        wg::Rect::new(x0, 140.0, w, 146.0)
    }

    fn shop_next_rect() -> wg::Rect {
        wg::Rect::new(396.0, 336.0, 132.0, 38.0)
    }

    fn claw_tip_at(angle: f32, rope_len: f32) -> Vec2 {
        Vec2::new(WINCH_X + angle.sin() * rope_len, WINCH_Y + angle.cos() * rope_len)
    }

    fn claw_tip(&self) -> Vec2 {
        Self::claw_tip_at(self.s.claw_angle, self.s.rope_len)
    }

    fn item_spec(kind: u32) -> (u32, i32, f32) {
        match kind {
            KIND_GOLD_SMALL => (50, 3, 10.0),
            KIND_GOLD_MED => (100, 7, 15.5),
            KIND_GOLD_LARGE => (250, 8, 21.0),
            KIND_GOLD_GIANT => (500, 9, 26.5),
            KIND_ROCK_SMALL => (11, 8, 13.5),
            KIND_ROCK_LARGE => (20, 9, 19.5),
            KIND_DIAMOND => (600, 2, 10.0),
            KIND_BONE => (7, 3, 10.5),
            KIND_SKULL => (20, 2, 11.5),
            KIND_MYSTERY_BAG => (0, 4, 13.5),
            KIND_MOLE => (2, 3, 12.5),
            KIND_MOLE_DIAMOND => (602, 5, 13.5),
            KIND_TNT => (1, 0, 15.0),
            _ => (0, 0, 10.0),
        }
    }

    fn stage_blueprint(stage: u32) -> &'static [(u32, usize)] {
        match stage {
            0 => &[
                (KIND_GOLD_GIANT, 2),
                (KIND_GOLD_LARGE, 1),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 4),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 1),
                (KIND_BONE, 1),
            ],
            1 => &[
                (KIND_DIAMOND, 1),
                (KIND_GOLD_GIANT, 2),
                (KIND_GOLD_LARGE, 1),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 4),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_SKULL, 1),
            ],
            2 => &[
                (KIND_DIAMOND, 2),
                (KIND_MOLE_DIAMOND, 1),
                (KIND_TNT, 1),
                (KIND_GOLD_GIANT, 2),
                (KIND_GOLD_LARGE, 1),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 3),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 1),
                (KIND_MOLE, 1),
            ],
            3 => &[
                (KIND_DIAMOND, 2),
                (KIND_MOLE_DIAMOND, 2),
                (KIND_TNT, 1),
                (KIND_GOLD_GIANT, 2),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 2),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 1),
                (KIND_SKULL, 1),
            ],
            4 => &[
                (KIND_DIAMOND, 3),
                (KIND_MOLE_DIAMOND, 2),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 2),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 2),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_MOLE, 1),
            ],
            5 => &[
                (KIND_DIAMOND, 3),
                (KIND_MOLE_DIAMOND, 2),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 3),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_GOLD_SMALL, 2),
                (KIND_ROCK_LARGE, 3),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_BONE, 1),
            ],
            6 => &[
                (KIND_DIAMOND, 4),
                (KIND_MOLE_DIAMOND, 2),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 3),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_ROCK_LARGE, 3),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_MOLE, 1),
                (KIND_SKULL, 1),
            ],
            7 => &[
                (KIND_DIAMOND, 4),
                (KIND_MOLE_DIAMOND, 3),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 3),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_ROCK_LARGE, 2),
                (KIND_ROCK_SMALL, 3),
                (KIND_MYSTERY_BAG, 2),
                (KIND_BONE, 1),
            ],
            8 => &[
                (KIND_DIAMOND, 5),
                (KIND_MOLE_DIAMOND, 3),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 3),
                (KIND_GOLD_LARGE, 2),
                (KIND_GOLD_MED, 2),
                (KIND_ROCK_LARGE, 3),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_MOLE, 1),
            ],
            _ => &[
                (KIND_DIAMOND, 5),
                (KIND_MOLE_DIAMOND, 3),
                (KIND_TNT, 2),
                (KIND_GOLD_GIANT, 3),
                (KIND_GOLD_LARGE, 3),
                (KIND_GOLD_MED, 2),
                (KIND_ROCK_LARGE, 3),
                (KIND_ROCK_SMALL, 2),
                (KIND_MYSTERY_BAG, 2),
                (KIND_SKULL, 1),
            ],
        }
    }

    fn populate_stage(&mut self) {
        self.s.items = [MineItem::default(); MAX_ITEMS];
        self.s.stage_time_ms = self.stage_duration_ms();
        self.s.stage_earned = 0;
        self.s.claw_state = CLAW_SWING;
        self.s.swing_phase = 0.0;
        self.s.claw_angle = 0.0;
        self.s.rope_len = MIN_ROPE_LEN;
        self.s.bank_timer = 0.0;
        self.s.blast_flash = 0.0;
        self.s.grabbed_kind = KIND_NONE;
        self.s.grabbed_price = 0;
        self.s.grabbed_weight = 0;
        self.s.grabbed_radius = 0.0;

        let blueprint = Self::stage_blueprint(self.s.stage);
        let mut slot = 0usize;

        for &(kind, count) in blueprint {
            for _ in 0..count {
                if slot >= MAX_ITEMS {
                    break;
                }
                let (mut price, mut weight, radius) = Self::item_spec(kind);
                if kind == KIND_MYSTERY_BAG {
                    // Authentic mystery bag weight variation (DefineSprite_214)
                    let roll = self.s.rng.range(0, 4);
                    weight = match roll {
                        0 => self.s.rng.range(2, 7),
                        1 => 1,
                        2 => 8,
                        _ => 3,
                    };
                    price = 0;
                }
                let is_mole = kind == KIND_MOLE || kind == KIND_MOLE_DIAMOND;
                let mut placed = None;
                for attempt in 0..160 {
                    let y_min = if kind == KIND_GOLD_GIANT || kind == KIND_DIAMOND {
                        168.0
                    } else if kind == KIND_ROCK_LARGE || kind == KIND_GOLD_LARGE {
                        146.0
                    } else {
                        118.0
                    };
                    let y_max = 368.0 - radius;
                    let y = y_min + self.s.rng.float() * (y_max - y_min).max(12.0);
                    let cone_dx = ((y - WINCH_Y) * 2.35).min(WINCH_X - 34.0 - radius);
                    let x_lo = (WINCH_X - cone_dx).max(34.0 + radius);
                    let x_hi = (WINCH_X + cone_dx).min(STAGE_W - 34.0 - radius);
                    if x_hi <= x_lo {
                        continue;
                    }
                    let x = x_lo + self.s.rng.float() * (x_hi - x_lo);

                    // Keep clear of winch launch area
                    if (x - WINCH_X).hypot(y - WINCH_Y) < 68.0 + radius {
                        continue;
                    }

                    let patrol = if is_mole {
                        let max_p = (x - x_lo).min(x_hi - x).min(68.0);
                        if max_p < 28.0 && attempt < 110 {
                            continue;
                        }
                        max_p.max(24.0)
                    } else {
                        0.0
                    };

                    let pad = if attempt < 110 { 8.0 } else { 3.5 };
                    let mut overlaps = false;
                    for existing in &self.s.items[..slot] {
                        if existing.active == 0 {
                            continue;
                        }
                        let ex_is_mole = existing.kind == KIND_MOLE || existing.kind == KIND_MOLE_DIAMOND;
                        if is_mole || ex_is_mole {
                            let dy = (y - existing.y).abs();
                            if dy < radius + existing.radius + 5.0 {
                                let lo_a = x - patrol - radius;
                                let hi_a = x + patrol + radius;
                                let lo_b = existing.home_x - existing.patrol_half - existing.radius;
                                let hi_b = existing.home_x + existing.patrol_half + existing.radius;
                                if hi_a + pad > lo_b && hi_b + pad > lo_a {
                                    overlaps = true;
                                    break;
                                }
                            }
                        } else if (x - existing.x).hypot(y - existing.y) < radius + existing.radius + pad {
                            overlaps = true;
                            break;
                        }
                    }
                    if overlaps {
                        continue;
                    }

                    // Place TNT near rocks/other targets when possible for satisfying blasts
                    if kind == KIND_TNT && attempt < 70 {
                        let has_neighbor = self.s.items[..slot]
                            .iter()
                            .any(|it| it.active != 0 && (x - it.x).hypot(y - it.y) <= TNT_BLAST_R - 10.0);
                        if !has_neighbor {
                            continue;
                        }
                    }

                    placed = Some((x, y, patrol));
                    break;
                }

                if let Some((x, y, patrol)) = placed {
                    let vx = if is_mole {
                        let spd = 44.0 + self.s.rng.float() * 18.0;
                        if self.s.rng.range(0, 2) == 0 {
                            spd
                        } else {
                            -spd
                        }
                    } else {
                        0.0
                    };
                    let phase = self.s.rng.float() * TAU;
                    self.s.items[slot] = MineItem {
                        active: 1,
                        kind,
                        price,
                        weight,
                        x,
                        y,
                        radius,
                        vx,
                        home_x: x,
                        patrol_half: patrol,
                        phase,
                    };
                    slot += 1;
                }
            }
        }
    }

    fn enter_shop(&mut self) {
        self.s.phase = PHASE_SHOP;
        // Per-stage buffs expire when entering the shop (`frame_130/DoAction.as`)
        self.s.miner_strength = BASE_MINER_STRENGTH;
        self.s.strength_active = 0;
        self.s.clover_bonus = 0;
        self.s.rock_bonus = 0;
        self.s.diamond_bonus = 0;

        let st = self.s.stage;
        self.s.shop_prices = [
            110 + self.s.rng.range(0, 130) as u32 + st * 12,
            135 + self.s.rng.range(0, 140) as u32 + st * 10,
            60 + self.s.rng.range(0, 95) as u32 + st * 6,
            35 + self.s.rng.range(0, 85) as u32,
            210 + self.s.rng.range(0, 160) as u32 + st * 15,
        ];
        self.s.shop_bought = [0; SHOP_ITEMS];
        self.s.shop_cursor = SHOP_NEXT;
        self.hover_shop = None;
        self.hover_next = false;
    }

    fn advance_from_shop(&mut self) {
        if self.s.phase != PHASE_SHOP {
            return;
        }
        // Authentic quota scaling (`frame_52/DoAction.as`): stage 1..9 add +270 to goal_addon
        if self.s.stage < 9 {
            self.s.goal_addon += 270;
        }
        self.s.goal = self.s.goal.saturating_add(self.s.goal_addon);
        self.s.stage += 1;
        self.s.phase = PHASE_PLAY;
        self.populate_stage();
        self.popups.push(
            &format!("STAGE {} - GOAL ${}", self.s.stage + 1, self.s.goal),
            STAGE_W * 0.5,
            106.0,
            12.0,
            C_GOLD_YELLOW,
            1100,
        );
    }

    fn buy_shop_item(&mut self, idx: usize) -> bool {
        if self.s.phase != PHASE_SHOP || idx >= SHOP_ITEMS {
            return false;
        }
        if self.s.shop_bought[idx] != 0 {
            return false;
        }
        if idx == SHOP_DYNAMITE && self.s.dynamite >= MAX_DYNAMITE {
            self.popups.push("DYNAMITE FULL", Self::shop_card_rect(idx).center().x, 128.0, 9.5, C_ORANGE, 750);
            return false;
        }
        let price = self.s.shop_prices[idx];
        if self.s.cash < price {
            self.popups.push("NEED MORE GOLD$", Self::shop_card_rect(idx).center().x, 128.0, 9.5, C_DYN_RED, 750);
            return false;
        }
        self.s.cash -= price;
        self.s.shop_bought[idx] = 1;
        match idx {
            SHOP_DYNAMITE => {
                self.s.dynamite = (self.s.dynamite + 1).min(MAX_DYNAMITE);
            }
            SHOP_STRENGTH => {
                self.s.miner_strength += 3;
                self.s.strength_active = 1;
            }
            SHOP_CLOVER => {
                self.s.clover_bonus = 1;
            }
            SHOP_ROCK_BOOK => {
                self.s.rock_bonus = 1;
            }
            SHOP_DIAMOND_POLISH => {
                self.s.diamond_bonus = 1;
            }
            _ => {}
        }
        let c = Self::shop_card_rect(idx).center();
        self.fx.burst(&mut self.s.rng, c.x, c.y, 14, 110.0, 3.8, 420, C_GOLD_YELLOW, 30.0);
        self.popups.push("BOUGHT!", c.x, c.y - 26.0, 11.0, C_GREEN_GO, 700);
        true
    }

    fn cast_claw(&mut self) -> bool {
        if self.s.phase != PHASE_PLAY || self.s.claw_state != CLAW_SWING {
            return false;
        }
        self.s.claw_state = CLAW_EXTEND;
        self.s.grabbed_kind = KIND_NONE;
        self.s.grabbed_price = 0;
        self.s.grabbed_weight = 0;
        true
    }

    fn throw_dynamite(&mut self) -> bool {
        if self.s.phase != PHASE_PLAY || self.s.claw_state != CLAW_REEL_ITEM || self.s.dynamite == 0 {
            return false;
        }
        self.s.dynamite -= 1;
        let tip = self.claw_tip();
        // Trail sparks down cable + big blast at hooked item
        for step in 1..=5 {
            let t = step as f32 / 5.0;
            let sx = WINCH_X + (tip.x - WINCH_X) * t;
            let sy = WINCH_Y + (tip.y - WINCH_Y) * t;
            self.fx.emit(sx, sy, 0.0, -15.0, 0.0, 2.0, 3.2, 0.4, C_GOLD_YELLOW, 0.9, 220, false);
        }
        self.fx.burst(&mut self.s.rng, tip.x, tip.y, 26, 175.0, 5.5, 520, C_ORANGE, 90.0);
        self.fx.burst(&mut self.s.rng, tip.x, tip.y, 18, 130.0, 4.2, 420, C_GOLD_YELLOW, 50.0);
        self.fx.burst(&mut self.s.rng, tip.x, tip.y, 14, 90.0, 6.0, 650, C_ROCK_DARK, -20.0);
        self.fx.emit(tip.x, tip.y, 0.0, 0.0, 0.0, 0.0, 5.0, 36.0, C_WHITE, 0.95, 300, true);
        self.shake.trigger(6.5, 320);
        self.popups.push("BLAST!", tip.x.clamp(45.0, STAGE_W - 45.0), (tip.y - 16.0).max(88.0), 13.0, C_ORANGE, 750);

        self.s.grabbed_kind = KIND_NONE;
        self.s.grabbed_price = 0;
        self.s.grabbed_weight = -1;
        self.s.grabbed_radius = 0.0;
        self.s.blast_flash = 0.25;
        self.s.claw_state = CLAW_REEL_EMPTY;
        true
    }

    fn trigger_tnt(&mut self, start_idx: usize) {
        let mut queue = [usize::MAX; MAX_ITEMS];
        let mut head = 0usize;
        let mut tail = 0usize;
        queue[tail] = start_idx;
        tail += 1;
        self.s.items[start_idx].active = 0;

        while head < tail {
            let idx = queue[head];
            head += 1;
            let cx = self.s.items[idx].x;
            let cy = self.s.items[idx].y;

            self.fx.burst(&mut self.s.rng, cx, cy, 30, 210.0, 6.0, 620, C_ORANGE, 110.0);
            self.fx.burst(&mut self.s.rng, cx, cy, 20, 155.0, 4.5, 480, C_GOLD_YELLOW, 60.0);
            self.fx.burst(&mut self.s.rng, cx, cy, 16, 110.0, 7.0, 780, C_ROCK_MID, -25.0);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 8.0, TNT_BLAST_R * 0.85, C_GOLD_YELLOW, 0.85, 360, true);
            self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 4.0, 56.0, C_WHITE, 0.9, 260, true);

            for i in 0..MAX_ITEMS {
                if self.s.items[i].active == 0 {
                    continue;
                }
                let dist = (self.s.items[i].x - cx).hypot(self.s.items[i].y - cy);
                if dist <= TNT_BLAST_R + self.s.items[i].radius * 0.4 {
                    if self.s.items[i].kind == KIND_TNT {
                        self.s.items[i].active = 0;
                        if tail < MAX_ITEMS {
                            queue[tail] = i;
                            tail += 1;
                        }
                    } else {
                        let ix = self.s.items[i].x;
                        let iy = self.s.items[i].y;
                        let col = match self.s.items[i].kind {
                            KIND_DIAMOND | KIND_MOLE_DIAMOND => C_DIAMOND_MID,
                            KIND_GOLD_SMALL | KIND_GOLD_MED | KIND_GOLD_LARGE | KIND_GOLD_GIANT => C_GOLD_BRIGHT,
                            _ => C_ROCK_LIGHT,
                        };
                        self.fx.burst(&mut self.s.rng, ix, iy, 10, 130.0, 3.8, 420, col, 130.0);
                        self.s.items[i].active = 0;
                    }
                }
            }
        }

        let origin = self.s.items[start_idx];
        self.shake.trigger(9.0, 420);
        self.s.blast_flash = 0.35;
        self.popups.push(
            "BOOM!",
            origin.x.clamp(45.0, STAGE_W - 45.0),
            (origin.y - 18.0).max(88.0),
            14.5,
            C_ORANGE,
            850,
        );
        self.s.grabbed_kind = KIND_NONE;
        self.s.grabbed_price = 0;
        self.s.grabbed_weight = -1;
        self.s.grabbed_radius = 0.0;
        self.s.claw_state = CLAW_REEL_EMPTY;
    }

    fn bank_grabbed_item(&mut self) -> u32 {
        let kind = self.s.grabbed_kind;
        let base_price = self.s.grabbed_price;
        self.s.grabbed_kind = KIND_NONE;
        self.s.grabbed_price = 0;
        self.s.grabbed_weight = 0;
        self.s.grabbed_radius = 0.0;

        let mut gained_cash = 0u32;
        let mut label = String::new();
        let mut pop_col = C_GOLD_YELLOW;

        match kind {
            KIND_ROCK_SMALL | KIND_ROCK_LARGE => {
                gained_cash = if self.s.rock_bonus != 0 { base_price * 3 } else { base_price };
                label = format!("+${}", gained_cash);
                pop_col = C_ROCK_LIGHT;
            }
            KIND_DIAMOND | KIND_MOLE_DIAMOND => {
                gained_cash = base_price + if self.s.diamond_bonus != 0 { 300 } else { 0 };
                label = format!("+${}", gained_cash);
                pop_col = C_DIAMOND_CORE;
                self.fx.burst(&mut self.s.rng, WINCH_X, WINCH_Y - 12.0, 18, 135.0, 3.5, 480, C_DIAMOND_CORE, 60.0);
            }
            KIND_MYSTERY_BAG => {
                // Lucky Clover boosts high-value outcomes (`DefineButton2_101` / `DefineSprite_214`)
                let roll = self.s.rng.range(0, 100);
                if self.s.clover_bonus != 0 {
                    if roll < 50 {
                        gained_cash = 450 + self.s.rng.range(0, 351) as u32;
                        label = format!("+${}!", gained_cash);
                    } else if roll < 78 {
                        self.s.strength_active = 1;
                        label = "POWER UP!".to_string();
                        pop_col = C_GREEN_GO;
                    } else if self.s.dynamite < MAX_DYNAMITE {
                        self.s.dynamite += 1;
                        label = "+1 DYNAMITE!".to_string();
                        pop_col = C_ORANGE;
                    } else {
                        gained_cash = 350;
                        label = "+$350".to_string();
                    }
                } else if roll < 58 {
                    gained_cash = 100 + self.s.rng.range(0, 551) as u32;
                    label = format!("+${}", gained_cash);
                } else if roll < 70 {
                    gained_cash = 650 + self.s.rng.range(0, 151) as u32;
                    label = format!("+${}!", gained_cash);
                } else if roll < 86 {
                    self.s.strength_active = 1;
                    label = "POWER UP!".to_string();
                    pop_col = C_GREEN_GO;
                } else if self.s.dynamite < MAX_DYNAMITE {
                    self.s.dynamite += 1;
                    label = "+1 DYNAMITE!".to_string();
                    pop_col = C_ORANGE;
                } else {
                    gained_cash = 200;
                    label = "+$200".to_string();
                }
                self.fx.burst(&mut self.s.rng, WINCH_X, WINCH_Y - 12.0, 16, 125.0, 4.0, 460, C_GOLD_YELLOW, 50.0);
            }
            KIND_NONE => {}
            _ => {
                gained_cash = base_price;
                label = format!("+${}", gained_cash);
                if gained_cash >= 250 {
                    self.fx.burst(&mut self.s.rng, WINCH_X, WINCH_Y - 12.0, 16, 120.0, 3.8, 450, C_GOLD_YELLOW, 70.0);
                }
            }
        }

        if gained_cash > 0 {
            self.s.cash = self.s.cash.saturating_add(gained_cash);
            self.s.stage_earned = self.s.stage_earned.saturating_add(gained_cash);
            self.s.best = self.s.best.max(self.s.cash);
        }
        if !label.is_empty() {
            self.popups.push(&label, WINCH_X, 38.0, 13.0, pop_col, 850);
        }

        self.s.bank_timer = 0.28;
        self.s.claw_state = CLAW_BANK;
        wg::EV_BLIP
    }

    fn step_sub(&mut self, sub_s: f32) -> u32 {
        let mut ev = 0u32;

        // Move scuttling moles underground
        for item in &mut self.s.items {
            if item.active == 0 {
                continue;
            }
            item.phase = (item.phase + sub_s * 5.0) % TAU;
            if item.kind == KIND_MOLE || item.kind == KIND_MOLE_DIAMOND {
                item.x += item.vx * sub_s;
                let lo = (item.home_x - item.patrol_half).max(34.0 + item.radius);
                let hi = (item.home_x + item.patrol_half).min(STAGE_W - 34.0 - item.radius);
                if item.x <= lo {
                    item.x = lo;
                    item.vx = item.vx.abs();
                } else if item.x >= hi {
                    item.x = hi;
                    item.vx = -item.vx.abs();
                }
            }
        }

        match self.s.claw_state {
            CLAW_SWING => {
                self.s.swing_phase = (self.s.swing_phase + sub_s * self.swing_rate()) % TAU;
                self.s.claw_angle = MAX_SWING_RAD * self.s.swing_phase.sin();
                self.s.rope_len = MIN_ROPE_LEN;
            }
            CLAW_EXTEND => {
                let prev_tip = self.claw_tip();
                self.s.rope_len += self.extend_speed() * sub_s;
                self.s.winch_spin = (self.s.winch_spin + sub_s * 12.0) % TAU;
                let cur_tip = self.claw_tip();

                // Swept collision against all active underground items, picking nearest to winch
                let mut best_hit: Option<(usize, f32)> = None;
                for (i, item) in self.s.items.iter().enumerate() {
                    if item.active == 0 {
                        continue;
                    }
                    let hit_r = item.radius + CLAW_HIT_R;
                    if circle_vs_seg(Vec2::new(item.x, item.y), hit_r, prev_tip, cur_tip).is_some() {
                        let d = (item.x - WINCH_X).hypot(item.y - WINCH_Y);
                        if best_hit.is_none_or(|(_, bd)| d < bd) {
                            best_hit = Some((i, d));
                        }
                    }
                }

                if let Some((idx, _)) = best_hit {
                    let item = self.s.items[idx];
                    if item.kind == KIND_TNT {
                        self.trigger_tnt(idx);
                        ev |= wg::EV_HIT;
                    } else {
                        self.s.items[idx].active = 0;
                        self.s.grabbed_kind = item.kind;
                        self.s.grabbed_price = item.price;
                        self.s.grabbed_weight = item.weight;
                        self.s.grabbed_radius = item.radius;
                        self.s.rope_len = ((item.x - WINCH_X).hypot(item.y - WINCH_Y) - item.radius * 0.45)
                            .clamp(MIN_ROPE_LEN, MAX_ROPE_LEN);
                        self.s.claw_state = CLAW_REEL_ITEM;
                        ev |= wg::EV_BLIP;
                    }
                } else if cur_tip.x <= 14.0
                    || cur_tip.x >= STAGE_W - 14.0
                    || cur_tip.y >= STAGE_H - 12.0
                    || self.s.rope_len >= MAX_ROPE_LEN
                {
                    self.s.claw_state = CLAW_REEL_EMPTY;
                }
            }
            CLAW_REEL_EMPTY => {
                self.s.rope_len -= FAST_REEL_SPEED * sub_s;
                self.s.winch_spin = (self.s.winch_spin - sub_s * 16.0).rem_euclid(TAU);
                if self.s.rope_len <= MIN_ROPE_LEN {
                    self.s.rope_len = MIN_ROPE_LEN;
                    self.s.claw_state = CLAW_SWING;
                }
            }
            CLAW_REEL_ITEM => {
                // Authentic ActionScript formula (`DefineSprite_298/frame_44`):
                // strength == 1 -> fast retract; otherwise proportional to (minerStrength - weight)
                let reel_speed = if self.s.strength_active != 0 {
                    390.0
                } else {
                    let pull = (self.s.miner_strength - self.s.grabbed_weight).max(1) as f32;
                    let base = (pull * 34.0).max(38.0);
                    if self.is_rush() {
                        base * 1.15
                    } else {
                        base
                    }
                };
                self.s.rope_len -= reel_speed * sub_s;
                self.s.winch_spin = (self.s.winch_spin - sub_s * (reel_speed * 0.045)).rem_euclid(TAU);
                if self.s.rope_len <= MIN_ROPE_LEN {
                    self.s.rope_len = MIN_ROPE_LEN;
                    ev |= self.bank_grabbed_item();
                }
            }
            CLAW_BANK => {
                self.s.bank_timer = (self.s.bank_timer - sub_s).max(0.0);
                if self.s.bank_timer <= 0.0 {
                    self.s.claw_state = CLAW_SWING;
                }
            }
            _ => {
                self.s.claw_state = CLAW_SWING;
            }
        }

        ev
    }

    fn finish_stage(&mut self) -> u32 {
        if self.s.cash >= self.s.goal {
            self.s.last_cleared_stage = self.s.stage as i32;
            self.s.last_stage_score = self.s.stage_earned;
            self.s.best = self.s.best.max(self.s.cash);

            if self.s.stage + 1 >= MAX_STAGES {
                self.s.won = 1;
                self.s.phase = PHASE_OVER;
                self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, 160.0, 42, 220.0, 4.8, 820, C_GOLD_YELLOW, 90.0);
                self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, 160.0, 26, 180.0, 4.0, 740, C_DIAMOND_CORE, 70.0);
                self.popups.push("GOLD RUSH CHAMPION!", STAGE_W * 0.5, 130.0, 16.0, C_GOLD_YELLOW, 1500);
                if self.s.gameover_emitted == 0 {
                    self.s.gameover_emitted = 1;
                    return wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER;
                }
                return 0;
            }

            self.enter_shop();
            return wg::EV_LEVEL;
        }

        self.s.lost = 1;
        self.s.phase = PHASE_OVER;
        self.s.best = self.s.best.max(self.s.cash);
        self.shake.trigger(5.0, 280);
        self.popups.push("QUOTA MISSED!", STAGE_W * 0.5, 150.0, 15.0, C_DYN_RED, 1400);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }
        0
    }

    fn draw_background_strata(&self, s: &mut Screen) {
        let (bx0, by0, bx1, by1) = s.visible();
        let bw = (bx1 - bx0).max(1.0);

        // Golden desert sky above ground line
        let sky_top = by0.min(-10.0);
        s.rect_grad(bx0, sky_top, bw, GROUND_Y - sky_top, 0.0, C_SKY_TOP, C_SKY_BOT, 1.0);

        // Distant mesa silhouettes along the horizon
        let mesas = [
            [(bx0, GROUND_Y), (40.0, 44.0), (112.0, 44.0), (146.0, GROUND_Y)],
            [(140.0, GROUND_Y), (168.0, 52.0), (222.0, 52.0), (256.0, GROUND_Y)],
            [(345.0, GROUND_Y), (380.0, 47.0), (458.0, 47.0), (496.0, GROUND_Y)],
            [(482.0, GROUND_Y), (506.0, 54.0), (bx1, 54.0), (bx1, GROUND_Y)],
        ];
        for m in &mesas {
            s.fill_poly(m, C_MESA, 0.45);
        }

        // Layered subterranean earth strata
        let bot_ext = by1.max(STAGE_H + 10.0);
        s.rect_grad(bx0, GROUND_Y, bw, 118.0, 0.0, C_EARTH_OCHRE, C_EARTH_MID, 1.0);
        s.rect_grad(bx0, GROUND_Y + 118.0, bw, 120.0, 0.0, C_EARTH_MID, C_EARTH_DARK, 1.0);
        s.rect_grad(
            bx0,
            GROUND_Y + 238.0,
            bw,
            (bot_ext - (GROUND_Y + 238.0)).max(20.0),
            0.0,
            C_EARTH_DARK,
            C_EARTH_ABYSS,
            1.0,
        );

        // Wavy geological strata veins
        let bands = [
            (132.0, C_EARTH_DARK, 0.24),
            (194.0, C_EARTH_DEEP, 0.28),
            (258.0, C_EARTH_ABYSS, 0.32),
            (328.0, C_EARTH_ABYSS, 0.40),
        ];
        for (base_y, col, alpha) in bands {
            let mut prev = (bx0, base_y);
            let mut x = bx0 + 34.0;
            let mut step = 0usize;
            while x <= bx1 + 34.0 {
                let wave = ((x * 0.028 + base_y * 0.1).sin() * 6.5) + ((step % 3) as f32 - 1.0) * 2.2;
                let cur = (x, base_y + wave);
                s.line(prev.0, prev.1, cur.0, cur.1, 1.6, col, alpha);
                prev = cur;
                x += 34.0;
                step += 1;
            }
        }

        // Subtle deterministic mineral speckles & bedrock stones
        let mut r = Rng::new(0x601D_57AA ^ (self.s.stage + 1));
        for _ in 0..48 {
            let sx = 24.0 + r.float() * (STAGE_W - 48.0);
            let sy = GROUND_Y + 18.0 + r.float() * (STAGE_H - GROUND_Y - 28.0);
            let sr = 1.6 + r.float() * 3.2;
            let col = match r.range(0, 4) {
                0 => C_EARTH_DEEP,
                1 => C_ROCK_DARK,
                2 => C_GOLD_DARK,
                _ => C_EARTH_OCHRE,
            };
            s.disc(sx, sy, sr, col, 0.35);
        }

        // Mine shaft wooden side beams & surface rail sleepers
        s.rect_grad_h(0.0, GROUND_Y, 15.0, bot_ext - GROUND_Y, 0.0, C_TIMBER_DARK, C_TIMBER_LIGHT, 0.92);
        s.rect_grad_h(STAGE_W - 15.0, GROUND_Y, 15.0, bot_ext - GROUND_Y, 0.0, C_TIMBER_LIGHT, C_TIMBER_DARK, 0.92);
        let mut ty = GROUND_Y + 26.0;
        while ty < STAGE_H {
            s.rect(2.0, ty, 11.0, 5.0, 1.0, C_TIMBER_DARK, 0.75);
            s.rect(STAGE_W - 13.0, ty, 11.0, 5.0, 1.0, C_TIMBER_DARK, 0.75);
            ty += 52.0;
        }

        // Timber track platform across surface
        s.rect_grad(bx0, GROUND_Y - 4.0, bw, 9.0, 0.0, C_TIMBER_LIGHT, C_TIMBER_DARK, 1.0);
        s.line(bx0, GROUND_Y - 4.5, bx1, GROUND_Y - 4.5, 1.0, C_CREAM, 0.35);
        s.line(bx0, GROUND_Y + 5.0, bx1, GROUND_Y + 5.0, 1.2, C_BLACK, 0.4);

        // Warm shaft glow directly beneath winch opening
        s.disc_grad(WINCH_X, GROUND_Y + 28.0, 88.0, C_CREAM, C_EARTH_OCHRE, 0.16, 0.0);
    }

    fn draw_cart_and_miner(&self, s: &mut Screen) {
        // Strength drink / Mystery power golden aura around miner
        if self.s.strength_active != 0 {
            let pulse = 0.25 + 0.12 * (self.anim_phase * 2.0).sin().abs();
            s.disc_grad(WINCH_X, 34.0, 34.0, C_GOLD_YELLOW, C_ORANGE, pulse, 0.0);
        }

        // Mine cart shadow & iron wheels on rail
        s.shadow(245.0, 44.0, 60.0, 18.0, 4.0, 4.0, C_BLACK, 0.28);
        for wx in [255.0, 295.0] {
            s.disc(wx, 63.0, 6.0, C_ROCK_DARK, 1.0);
            s.ring(wx, 63.0, 5.8, 1.2, C_ROCK_LIGHT, 0.9);
            s.disc(wx, 63.0, 2.0, C_ROCK_LIGHT, 1.0);
        }

        // Cart body
        let cart = [(245.0, 43.0), (305.0, 43.0), (299.0, 60.0), (251.0, 60.0)];
        s.fill_poly(&cart, C_TIMBER_DARK, 1.0);
        let cart_trim = [(243.0, 41.0), (307.0, 41.0), (305.0, 46.0), (245.0, 46.0)];
        s.fill_poly(&cart_trim, C_TIMBER_LIGHT, 1.0);
        s.polyline(&cart, true, 0.8, C_BLACK, 0.55);

        // Bearded prospector miner inside/above cart
        let strain = if self.s.claw_state == CLAW_REEL_ITEM && self.s.grabbed_weight >= 7 && self.s.strength_active == 0
        {
            (self.anim_phase * 4.5).sin() * 1.4
        } else {
            0.0
        };
        let mx = WINCH_X - 3.0 + strain;
        let my = 31.0;

        // Torso (red flannel + navy overalls)
        s.rect(mx - 10.0, my - 2.0, 20.0, 15.0, 4.0, C_SHIRT_RED, 1.0);
        s.rect(mx - 7.5, my + 2.0, 15.0, 11.0, 2.5, C_NAVY, 1.0);
        s.rect(mx - 6.0, my - 1.0, 3.0, 5.0, 1.0, C_NAVY, 1.0);
        s.rect(mx + 3.0, my - 1.0, 3.0, 5.0, 1.0, C_NAVY, 1.0);

        // Animated arm & winch crank
        let crank_ang = self.s.winch_spin;
        let handle_x = WINCH_X + 12.0 + crank_ang.cos() * 5.0;
        let handle_y = 49.0 + crank_ang.sin() * 5.0;
        s.line(mx + 8.0, my + 3.0, handle_x, handle_y, 2.2, C_SHIRT_RED, 1.0);
        s.disc(handle_x, handle_y, 2.4, C_SKIN, 1.0);

        // Winch drum & spool
        s.disc(WINCH_X + 12.0, 49.0, 6.2, C_ROCK_MID, 1.0);
        s.ring(WINCH_X + 12.0, 49.0, 6.0, 1.1, C_BLACK, 0.7);
        s.line(WINCH_X + 12.0, 49.0, handle_x, handle_y, 1.2, C_ROCK_LIGHT, 1.0);

        // Head, nose, eyes, bushy white beard
        s.disc(mx, my - 9.0, 7.2, C_SKIN, 1.0);
        s.disc(mx + 2.0, my - 8.5, 2.0, C_ORANGE, 0.35);
        s.disc(mx - 2.5, my - 10.5, 1.2, C_BLACK, 1.0);
        s.disc(mx + 2.5, my - 10.5, 1.2, C_BLACK, 1.0);
        let beard =
            [(mx - 7.0, my - 7.0), (mx + 7.0, my - 7.0), (mx + 5.0, my + 2.5), (mx, my + 5.0), (mx - 5.0, my + 2.5)];
        s.fill_poly(&beard, C_WHITE, 0.96);
        // Prospector brimmed hat
        s.rect(mx - 12.0, my - 15.0, 24.0, 3.5, 1.8, C_GOLD_DARK, 1.0);
        s.rect(mx - 7.5, my - 21.0, 15.0, 7.5, 3.0, C_GOLD_AMBER, 1.0);
        s.line(mx - 7.0, my - 15.5, mx + 7.0, my - 15.5, 1.0, C_GOLD_YELLOW, 0.85);

        // Winch pulley bracket at bottom center of cart
        s.disc(WINCH_X, WINCH_Y, 4.8, C_ROCK_MID, 1.0);
        s.ring(WINCH_X, WINCH_Y, 4.8, 0.9, C_BLACK, 0.75);
        s.disc(WINCH_X, WINCH_Y, 1.8, C_GOLD_YELLOW, 1.0);

        // Dynamite stick holder on right side of cart (clickable during reeling!)
        let dr = Self::dynamite_rect();
        let can_blast = self.s.phase == PHASE_PLAY && self.s.claw_state == CLAW_REEL_ITEM && self.s.dynamite > 0;
        let bg_a = if self.hover_dyn && can_blast { 0.92 } else { 0.78 };
        s.rect(dr.x, dr.y, dr.w, dr.h, 5.0, C_HUD_BG, bg_a);
        s.rect_outline(
            dr.x,
            dr.y,
            dr.w,
            dr.h,
            5.0,
            if can_blast { 1.2 } else { 0.8 },
            if can_blast { C_GOLD_YELLOW } else { C_HUD_BORDER },
            if self.s.dynamite > 0 { 0.9 } else { 0.45 },
        );
        // Mini dynamite bundle graphic
        let sticks = self.s.dynamite.min(3);
        if sticks == 0 {
            s.text_c("NO", dr.x + dr.w * 0.5, dr.y + 13.0, 8.0, C_ROCK_MID, 0.75);
            s.text_c("DYN", dr.x + dr.w * 0.5, dr.y + 25.0, 8.0, C_ROCK_MID, 0.75);
        } else {
            for k in 0..sticks {
                let sx = dr.x + 8.0 + k as f32 * 5.0;
                s.rect(sx, dr.y + 8.0, 4.2, 16.0, 1.2, C_DYN_RED, 1.0);
                s.rect(sx, dr.y + 13.0, 4.2, 3.0, 0.0, C_BLACK, 0.65);
                s.line(sx + 2.1, dr.y + 8.0, sx + 3.5, dr.y + 4.5, 0.7, C_CREAM, 0.9);
            }
            if can_blast {
                let spark = 2.0 + 1.1 * (self.anim_phase * 5.0).sin().abs();
                s.disc(dr.x + 12.0, dr.y + 4.5, spark, C_GOLD_YELLOW, 0.95);
            }
            let cnt = format!("x{}", self.s.dynamite);
            s.text_r(&cnt, dr.x + dr.w - 4.0, dr.y + dr.h - 9.0, 9.5, C_CREAM, 1.0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_item_visual(&self, s: &mut Screen, kind: u32, x: f32, y: f32, radius: f32, vx: f32, phase: f32) {
        match kind {
            KIND_GOLD_SMALL | KIND_GOLD_MED | KIND_GOLD_LARGE | KIND_GOLD_GIANT => {
                let r = radius;
                let pts = [
                    (x - r * 0.88, y - r * 0.18),
                    (x - r * 0.52, y - r * 0.78),
                    (x + r * 0.25, y - r * 0.88),
                    (x + r * 0.86, y - r * 0.40),
                    (x + r * 0.92, y + r * 0.34),
                    (x + r * 0.38, y + r * 0.84),
                    (x - r * 0.48, y + r * 0.78),
                    (x - r * 0.90, y + r * 0.25),
                ];
                s.fill_poly(&pts, C_GOLD_DARK, 1.0);
                let mid_facet = [
                    (x - r * 0.76, y - r * 0.16),
                    (x - r * 0.44, y - r * 0.68),
                    (x + r * 0.22, y - r * 0.76),
                    (x + r * 0.76, y - r * 0.34),
                    (x + r * 0.78, y + r * 0.30),
                    (x + r * 0.30, y + r * 0.68),
                    (x - r * 0.42, y + r * 0.64),
                ];
                s.fill_poly(&mid_facet, C_GOLD_WARM, 1.0);
                let inner = [
                    (x - r * 0.56, y - r * 0.14),
                    (x - r * 0.32, y - r * 0.50),
                    (x + r * 0.18, y - r * 0.58),
                    (x + r * 0.58, y - r * 0.24),
                    (x + r * 0.54, y + r * 0.20),
                    (x + r * 0.18, y + r * 0.46),
                    (x - r * 0.32, y + r * 0.42),
                ];
                s.fill_poly(&inner, C_GOLD_BRIGHT, 1.0);
                s.tri(
                    (x - r * 0.42, y - r * 0.45),
                    (x + r * 0.15, y - r * 0.55),
                    (x - r * 0.10, y - r * 0.08),
                    C_CREAM,
                    0.85,
                );
                s.polyline(&pts, true, 0.75, C_BLACK, 0.45);
                // Specular glint pulse
                let glint = (self.anim_phase * 2.2 + phase).sin();
                if glint > 0.75 {
                    let g = (glint - 0.75) * 4.0;
                    s.disc(x - r * 0.24, y - r * 0.32, 2.4 * g + 0.8, C_WHITE, 0.9);
                }
            }
            KIND_ROCK_SMALL | KIND_ROCK_LARGE => {
                let r = radius;
                let pts = [
                    (x - r * 0.92, y + r * 0.10),
                    (x - r * 0.64, y - r * 0.70),
                    (x + r * 0.08, y - r * 0.88),
                    (x + r * 0.82, y - r * 0.48),
                    (x + r * 0.92, y + r * 0.36),
                    (x + r * 0.28, y + r * 0.85),
                    (x - r * 0.54, y + r * 0.74),
                ];
                s.fill_poly(&pts, C_ROCK_DARK, 1.0);
                let facet = [
                    (x - r * 0.62, y - r * 0.12),
                    (x - r * 0.40, y - r * 0.60),
                    (x + r * 0.14, y - r * 0.72),
                    (x + r * 0.60, y - r * 0.32),
                    (x + r * 0.18, y + r * 0.18),
                ];
                s.fill_poly(&facet, C_ROCK_MID, 1.0);
                s.tri(
                    (x - r * 0.34, y - r * 0.50),
                    (x + r * 0.12, y - r * 0.62),
                    (x - r * 0.06, y - r * 0.18),
                    C_ROCK_LIGHT,
                    0.75,
                );
                s.line(x - r * 0.2, y + r * 0.05, x + r * 0.35, y + r * 0.45, 0.8, C_BLACK, 0.45);
                s.polyline(&pts, true, 0.75, C_BLACK, 0.55);
            }
            KIND_DIAMOND => {
                let r = radius;
                let outer = [
                    (x - r * 0.56, y - r * 0.64),
                    (x + r * 0.56, y - r * 0.64),
                    (x + r * 0.96, y - r * 0.12),
                    (x, y + r * 0.96),
                    (x - r * 0.96, y - r * 0.12),
                ];
                s.fill_poly(&outer, C_DIAMOND_DARK, 1.0);
                s.tri(
                    (x - r * 0.50, y - r * 0.58),
                    (x + r * 0.50, y - r * 0.58),
                    (x, y + r * 0.78),
                    C_DIAMOND_MID,
                    1.0,
                );
                s.tri(
                    (x - r * 0.42, y - r * 0.52),
                    (x + r * 0.12, y - r * 0.52),
                    (x - r * 0.15, y - r * 0.05),
                    C_DIAMOND_CORE,
                    0.95,
                );
                s.polyline(&outer, true, 0.75, C_WHITE, 0.85);
                let sp = 1.6 + 1.5 * (self.anim_phase * 3.8 + phase).sin().abs();
                s.line(x - sp, y - r * 0.45, x + sp, y - r * 0.45, 0.7, C_WHITE, 0.95);
                s.line(x, y - r * 0.45 - sp, x, y - r * 0.45 + sp, 0.7, C_WHITE, 0.95);
            }
            KIND_BONE => {
                s.line(x - 7.5, y - 2.5, x + 7.5, y + 2.5, 2.4, C_CREAM, 1.0);
                for (kx, ky) in [(-8.0, -4.5), (-6.5, -0.5), (7.5, 0.5), (6.5, 4.5)] {
                    s.disc(x + kx, y + ky, 2.7, C_CREAM, 1.0);
                    s.ring(x + kx, y + ky, 2.7, 0.5, C_ROCK_MID, 0.65);
                }
            }
            KIND_SKULL => {
                s.disc(x, y - 1.5, 7.6, C_CREAM, 1.0);
                s.rect(x - 4.5, y + 3.0, 9.0, 5.0, 1.5, C_CREAM, 1.0);
                s.ring(x, y - 1.5, 7.6, 0.7, C_ROCK_MID, 0.7);
                s.disc(x - 2.8, y - 1.5, 2.0, C_BLACK, 0.9);
                s.disc(x + 2.8, y - 1.5, 2.0, C_BLACK, 0.9);
                s.line(x - 2.0, y + 5.5, x + 2.0, y + 5.5, 0.7, C_BLACK, 0.7);
            }
            KIND_MYSTERY_BAG => {
                let sack = [
                    (x - 5.5, y - 8.5),
                    (x + 5.5, y - 8.5),
                    (x + 11.0, y + 2.0),
                    (x + 8.5, y + 11.0),
                    (x - 8.5, y + 11.0),
                    (x - 11.0, y + 2.0),
                ];
                s.fill_poly(&sack, C_EARTH_OCHRE, 1.0);
                s.polyline(&sack, true, 0.85, C_EARTH_DARK, 0.9);
                // Tied top ruffle + gold rope
                s.tri((x - 7.0, y - 12.0), (x + 7.0, y - 12.0), (x, y - 6.0), C_EARTH_MID, 1.0);
                s.line(x - 5.5, y - 7.2, x + 5.5, y - 7.2, 1.4, C_GOLD_YELLOW, 1.0);
                s.text_c("?", x, y + 3.0, 13.0, C_GOLD_YELLOW, 1.0);
            }
            KIND_MOLE | KIND_MOLE_DIAMOND => {
                let dir = if vx >= 0.0 { 1.0 } else { -1.0 };
                // Subtle burrow track shadow behind mole
                s.rect(x - 18.0, y + 5.0, 36.0, 5.0, 2.5, C_EARTH_ABYSS, 0.45);
                // Mole body
                s.ellipse(x, y + 1.0, 11.5, 8.0, C_MOLE_FUR, 1.0);
                s.ellipse(x + dir * 2.0, y + 2.0, 7.5, 5.0, C_MOLE_LIGHT, 0.75);
                // Snout & nose
                s.disc(x + dir * 10.5, y + 1.0, 3.6, C_SKIN, 1.0);
                s.disc(x + dir * 13.2, y + 0.5, 1.6, C_DYN_RED, 0.9);
                // Animated digging claws
                let paw_off = phase.sin() * 2.6;
                s.disc(x + dir * 7.0 + paw_off, y + 7.0, 2.4, C_SKIN, 1.0);
                s.disc(x - dir * 4.0 - paw_off, y + 7.5, 2.4, C_SKIN, 1.0);
                // Miner helmet
                s.sector(x + dir * 2.0, y - 4.0, 7.0, PI, TAU, C_GOLD_BRIGHT, 1.0);
                s.disc(x + dir * 7.5, y - 6.0, 2.0, C_WHITE, 0.95);
                // Diamond carried on diamond mole
                if kind == KIND_MOLE_DIAMOND {
                    self.draw_item_visual(s, KIND_DIAMOND, x - dir * 4.0, y - 9.0, 6.8, 0.0, phase);
                }
            }
            KIND_TNT => {
                let r = radius;
                s.rect(x - r * 0.76, y - r * 0.86, r * 1.52, r * 1.72, 3.5, C_DYN_RED, 1.0);
                s.rect(x - r * 0.76, y - r * 0.58, r * 1.52, 3.0, 0.0, C_ROCK_DARK, 0.95);
                s.rect(x - r * 0.76, y + r * 0.36, r * 1.52, 3.0, 0.0, C_ROCK_DARK, 0.95);
                s.rect_outline(x - r * 0.76, y - r * 0.86, r * 1.52, r * 1.72, 3.5, 0.9, C_BLACK, 0.75);
                s.rect(x - r * 0.60, y - 5.5, r * 1.20, 11.0, 2.0, C_CREAM, 0.92);
                s.text_c("TNT", x, y, 8.2, C_DYN_DARK, 1.0);
                // Glowing fuse spark
                s.line(x, y - r * 0.86, x + 4.0, y - r * 1.15, 0.9, C_BLACK, 0.9);
                let sp = 2.0 + 1.2 * (self.anim_phase * 7.0 + phase).sin().abs();
                s.disc(x + 4.5, y - r * 1.18, sp, C_GOLD_YELLOW, 0.95);
            }
            _ => {}
        }
    }

    fn draw_claw_and_cable(&self, s: &mut Screen) {
        let tip = self.claw_tip();
        // Cable shadow + metallic line
        s.line(WINCH_X + 1.0, WINCH_Y + 1.0, tip.x + 1.0, tip.y + 1.0, 1.2, C_BLACK, 0.35);
        s.line(WINCH_X, WINCH_Y, tip.x, tip.y, 1.0, C_ROCK_LIGHT, 0.96);

        // If reeling an item, render item clamped right in the jaws
        if self.s.claw_state == CLAW_REEL_ITEM && self.s.grabbed_kind != KIND_NONE {
            let item_cx = tip.x + self.s.claw_angle.sin() * (self.s.grabbed_radius * 0.65 + 4.0);
            let item_cy = tip.y + self.s.claw_angle.cos() * (self.s.grabbed_radius * 0.65 + 4.0);
            self.draw_item_visual(
                s,
                self.s.grabbed_kind,
                item_cx,
                item_cy,
                self.s.grabbed_radius,
                0.0,
                self.anim_phase,
            );
        }

        // Articulated grappling claw jaws oriented along rope angle
        let xf = Transform::trs(tip.x, tip.y, -self.s.claw_angle, 1.0, 1.0);
        let spread = match self.s.claw_state {
            CLAW_REEL_EMPTY => 0.25,
            CLAW_REEL_ITEM => 0.72,
            _ => 1.0,
        };
        let sx = 9.0 * spread + 2.5;
        let left_jaw = [(0.0, 0.0), (-sx, 6.0), (-sx * 0.75, 13.0), (-2.0 * spread, 15.0)];
        let right_jaw = [(0.0, 0.0), (sx, 6.0), (sx * 0.75, 13.0), (2.0 * spread, 15.0)];
        s.polyline_xf(&left_jaw, false, &xf, 1.5, C_ROCK_DARK, 1.0);
        s.polyline_xf(&right_jaw, false, &xf, 1.5, C_ROCK_DARK, 1.0);
        s.polyline_xf(&left_jaw, false, &xf, 0.7, C_ROCK_LIGHT, 0.9);
        s.polyline_xf(&right_jaw, false, &xf, 0.7, C_ROCK_LIGHT, 0.9);
        s.disc(tip.x, tip.y, 3.6, C_ROCK_MID, 1.0);
        s.ring(tip.x, tip.y, 3.6, 0.7, C_BLACK, 0.75);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Left HUD card: CASH & GOAL
        s.rect(8.0, 5.0, 182.0, 42.0, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(8.0, 5.0, 182.0, 42.0, 6.0, 0.9, C_HUD_BORDER, 0.85);
        let met_goal = self.s.cash >= self.s.goal;
        let cash_col = if met_goal { C_GREEN_GO } else { C_GOLD_YELLOW };
        s.text(&format!("CASH ${}", self.s.cash), 16.0, 17.0, 11.5, cash_col, 1.0);
        s.text(&format!("GOAL ${}", self.s.goal), 16.0, 32.5, 10.0, C_CREAM, 0.95);

        let pct = if self.s.goal > 0 { (self.s.cash as f32 / self.s.goal as f32).clamp(0.0, 1.0) } else { 1.0 };
        s.rect(16.0, 40.0, 166.0, 3.5, 1.5, C_EARTH_ABYSS, 0.9);
        if pct > 0.0 {
            s.rect(16.0, 40.0, (166.0 * pct).max(4.0), 3.5, 1.5, cash_col, 1.0);
        }

        // Right-center HUD card: TIME, STAGE, MODE
        s.rect(350.0, 5.0, 108.0, 42.0, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(350.0, 5.0, 108.0, 42.0, 6.0, 0.9, C_HUD_BORDER, 0.85);

        let secs = (self.s.stage_time_ms + 999) / 1000;
        let time_col = if secs <= 10 && self.s.phase == PHASE_PLAY { C_DYN_RED } else { C_WHITE };
        s.text(&format!("TIME {}", secs), 358.0, 17.0, 11.0, time_col, 1.0);

        let mode_lbl = if self.is_rush() { "RUSH" } else { "CLS" };
        let mode_col = if self.is_rush() { C_ORANGE } else { C_DIAMOND_MID };
        s.rect(418.0, 10.0, 34.0, 14.0, 3.5, mode_col, 0.24);
        s.rect_outline(418.0, 10.0, 34.0, 14.0, 3.5, 0.65, mode_col, 0.85);
        s.text_c(mode_lbl, 435.0, 17.0, 7.8, mode_col, 1.0);

        s.text(&format!("STAGE {}/{}", self.s.stage + 1, MAX_STAGES), 358.0, 34.0, 9.8, C_CREAM, 0.95);

        // Top-right standard icon controls row
        let row = Self::controls_row(self.s.phase);
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Active buff pills directly below left HUD card when active during play
        if self.s.phase == PHASE_PLAY {
            let mut bx = 10.0f32;
            if self.s.strength_active != 0 {
                s.rect(bx, 50.0, 56.0, 14.0, 4.0, C_CLOVER_DARK, 0.88);
                s.text_c("STRONG", bx + 28.0, 57.0, 7.6, C_GREEN_GO, 1.0);
                bx += 60.0;
            }
            if self.s.clover_bonus != 0 {
                s.rect(bx, 50.0, 54.0, 14.0, 4.0, C_CLOVER_DARK, 0.88);
                s.text_c("CLOVER", bx + 27.0, 57.0, 7.6, C_CREAM, 1.0);
                bx += 58.0;
            }
            if self.s.rock_bonus != 0 {
                s.rect(bx, 50.0, 56.0, 14.0, 4.0, C_ROCK_DARK, 0.88);
                s.text_c("ROCK 3X", bx + 28.0, 57.0, 7.6, C_WHITE, 1.0);
                bx += 60.0;
            }
            if self.s.diamond_bonus != 0 {
                s.rect(bx, 50.0, 62.0, 14.0, 4.0, C_DIAMOND_DARK, 0.88);
                s.text_c("GEM +$300", bx + 31.0, 57.0, 7.4, C_DIAMOND_CORE, 1.0);
            }
        }

        // Portrait responsive framing panels
        if vy1 > STAGE_H + 36.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_GOLD_BRIGHT, 0.5);
            s.rect(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 56.0, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(18.0, STAGE_H + 18.0, STAGE_W - 36.0, 56.0, 8.0, 0.9, C_HUD_BORDER, 0.8);
            let tip = if self.s.phase == PHASE_SHOP {
                "TAP AN UPGRADE CARD TO BUY • TAP NEXT STAGE TO MINE"
            } else {
                "TAP PLAYFIELD OR DOWN TO CAST • UP / DYNAMITE TO BLAST"
            };
            s.text_c(tip, STAGE_W * 0.5, STAGE_H + 36.0, 10.0, C_WHITE, 0.95);
            s.text(&format!("BEST ${}", self.best()), 32.0, STAGE_H + 56.0, 9.5, C_GOLD_YELLOW, 0.95);
            s.text_r(
                &format!("TIME {}", wg::clock(self.s.elapsed_ms)),
                STAGE_W - 32.0,
                STAGE_H + 56.0,
                9.5,
                C_CREAM,
                0.95,
            );
        }
        if vy0 < -36.0 {
            s.text_c("GOLD MINER", STAGE_W * 0.5, -20.0, 14.0, C_GOLD_YELLOW, 0.95);
        }
    }

    fn draw_shop_item_icon(&self, s: &mut Screen, idx: usize, cx: f32, cy: f32) {
        match idx {
            SHOP_DYNAMITE => {
                for off in [-6.0, 0.0, 6.0] {
                    s.rect(cx + off - 2.5, cy - 12.0, 5.0, 22.0, 1.5, C_DYN_RED, 1.0);
                    s.rect(cx + off - 2.5, cy - 4.0, 5.0, 3.0, 0.0, C_BLACK, 0.7);
                }
                s.line(cx, cy - 12.0, cx + 4.0, cy - 18.0, 1.0, C_CREAM, 1.0);
                s.disc(cx + 4.5, cy - 19.0, 2.5, C_GOLD_YELLOW, 1.0);
            }
            SHOP_STRENGTH => {
                s.rect(cx - 8.0, cy - 4.0, 16.0, 16.0, 4.0, C_CLOVER_GREEN, 1.0);
                s.rect(cx - 4.0, cy - 12.0, 8.0, 9.0, 2.0, C_CLOVER_DARK, 1.0);
                s.rect(cx - 5.0, cy - 14.0, 10.0, 3.0, 1.0, C_TIMBER_LIGHT, 1.0);
                s.text_c("+", cx, cy + 4.0, 12.0, C_WHITE, 1.0);
            }
            SHOP_CLOVER => {
                for (dx, dy) in [(-5.0, -5.0), (5.0, -5.0), (-5.0, 4.0), (5.0, 4.0)] {
                    s.disc(cx + dx, cy + dy, 5.2, C_CLOVER_GREEN, 1.0);
                }
                s.disc(cx, cy, 2.8, C_CLOVER_DARK, 1.0);
                s.line(cx, cy + 3.0, cx - 2.0, cy + 14.0, 1.2, C_CLOVER_DARK, 1.0);
            }
            SHOP_ROCK_BOOK => {
                s.rect(cx - 10.0, cy - 12.0, 20.0, 24.0, 2.5, C_NAVY, 1.0);
                s.rect_outline(cx - 10.0, cy - 12.0, 20.0, 24.0, 2.5, 0.9, C_GOLD_YELLOW, 0.9);
                s.rect(cx - 6.0, cy - 7.0, 12.0, 8.0, 1.5, C_ROCK_MID, 1.0);
                s.text_c("3X", cx, cy + 6.0, 8.5, C_GOLD_YELLOW, 1.0);
            }
            SHOP_DIAMOND_POLISH => {
                s.rect(cx - 8.0, cy - 6.0, 16.0, 18.0, 4.0, C_DIAMOND_MID, 1.0);
                s.rect(cx - 4.0, cy - 13.0, 8.0, 8.0, 1.5, C_WHITE, 0.9);
                self.draw_item_visual(s, KIND_DIAMOND, cx, cy + 3.0, 5.5, 0.0, 0.0);
            }
            _ => {}
        }
    }

    fn draw_shop_overlay(&self, s: &mut Screen) {
        s.rect(0.0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, 0.0, C_BLACK, 0.65);
        s.rect(10.0, 78.0, STAGE_W - 20.0, 308.0, 10.0, C_TIMBER_DARK, 0.96);
        s.rect_outline(10.0, 78.0, STAGE_W - 20.0, 308.0, 10.0, 1.6, C_GOLD_BRIGHT, 0.95);

        s.text_c(
            &format!("STAGE {} CLEARED! PROSPECTOR SHOP", self.s.stage + 1),
            STAGE_W * 0.5,
            96.0,
            13.5,
            C_GOLD_YELLOW,
            1.0,
        );
        let next_goal = self.s.goal + if self.s.stage < 9 { self.s.goal_addon + 270 } else { self.s.goal_addon };
        s.text_c(
            &format!("YOUR CASH: ${}   |   NEXT GOAL: ${}", self.s.cash, next_goal),
            STAGE_W * 0.5,
            116.0,
            10.0,
            C_CREAM,
            0.95,
        );

        let names = ["DYNAMITE", "STRENGTH", "CLOVER", "ROCK BOOK", "GEM POLISH"];
        let descs = [
            "Dynamite: Press UP/B while reeling to blast unwanted rocks (+1 stick).",
            "Strength Drink: Reel up heavy nuggets and rocks faster next stage.",
            "Lucky Clover: Better odds for high cash & power-ups in '?' grab bags.",
            "Rock Collectors Book: Rocks sell for 3x cash on the next stage.",
            "Diamond Polish: Diamonds & diamond moles pay +$300 extra next stage.",
        ];

        let mut active_desc_idx = (self.s.shop_cursor as usize).min(SHOP_ITEMS - 1);
        if let Some(hi) = self.hover_shop {
            active_desc_idx = hi;
        }

        for i in 0..SHOP_ITEMS {
            let r = Self::shop_card_rect(i);
            let bought = self.s.shop_bought[i] != 0;
            let price = self.s.shop_prices[i];
            let afford = self.s.cash >= price && !(i == SHOP_DYNAMITE && self.s.dynamite >= MAX_DYNAMITE);
            let focused = self.hover_shop == Some(i) || self.s.shop_cursor == i as u32;

            let bg = if bought {
                C_EARTH_ABYSS
            } else if focused {
                mix(C_HUD_BG, C_EARTH_OCHRE, 0.35)
            } else {
                C_HUD_BG
            };
            let border = if focused {
                C_GOLD_YELLOW
            } else if afford && !bought {
                C_HUD_BORDER
            } else {
                C_ROCK_DARK
            };
            s.rect(r.x, r.y, r.w, r.h, 7.0, bg, 0.94);
            s.rect_outline(r.x, r.y, r.w, r.h, 7.0, if focused { 1.6 } else { 0.9 }, border, 0.95);

            s.text_c(names[i], r.x + r.w * 0.5, r.y + 18.0, 9.2, C_CREAM, 1.0);
            self.draw_shop_item_icon(s, i, r.x + r.w * 0.5, r.y + 62.0);

            if bought {
                s.text_c("OWNED", r.x + r.w * 0.5, r.y + 116.0, 10.5, C_GREEN_GO, 1.0);
            } else {
                let pcol = if afford { C_GOLD_YELLOW } else { C_DYN_RED };
                s.text_c(&format!("${}", price), r.x + r.w * 0.5, r.y + 112.0, 12.0, pcol, 1.0);
                let hint = if afford { "BUY" } else { "SHORT" };
                s.text_c(hint, r.x + r.w * 0.5, r.y + 130.0, 8.2, pcol, 0.85);
            }
        }

        // Description box on bottom left
        s.rect(19.0, 300.0, 368.0, 74.0, 7.0, C_HUD_BG, 0.9);
        s.rect_outline(19.0, 300.0, 368.0, 74.0, 7.0, 0.9, C_HUD_BORDER, 0.75);
        let desc = descs[active_desc_idx];
        let sz = s.fit_size(desc, 9.8, 350.0);
        s.text_c(desc, 203.0, 326.0, sz, C_CREAM, 0.98);
        s.text_c("LEFT/RIGHT: SELECT  |  A/CLICK: BUY  |  GO/B: NEXT STAGE", 203.0, 352.0, 8.2, C_GOLD_BRIGHT, 0.9);

        // Prominent Next Stage button on bottom right
        let nr = Self::shop_next_rect();
        let next_focus = self.hover_next || self.s.shop_cursor == SHOP_NEXT;
        let nbg = if next_focus { C_GOLD_YELLOW } else { C_GOLD_BRIGHT };
        s.rect(nr.x, nr.y, nr.w, nr.h, 8.0, nbg, 1.0);
        s.rect_outline(nr.x, nr.y, nr.w, nr.h, 8.0, 1.5, C_WHITE, if next_focus { 0.95 } else { 0.5 });
        s.text_c("NEXT STAGE >", nr.x + nr.w * 0.5, nr.y + nr.h * 0.5, 11.5, C_HUD_BG, 1.0);
    }

    fn draw_over_banner(&self, s: &mut Screen) {
        s.rect(92.0, 134.0, 366.0, 132.0, 10.0, C_HUD_BG, 0.92);
        let border = if self.s.won != 0 { C_GOLD_YELLOW } else { C_DYN_RED };
        s.rect_outline(92.0, 134.0, 366.0, 132.0, 10.0, 1.8, border, 0.95);
        let title = if self.s.won != 0 { "ALL 10 STAGES CLEARED!" } else { "QUOTA NOT MET!" };
        s.text_c(title, STAGE_W * 0.5, 162.0, 16.0, border, 1.0);
        s.text_c(
            &format!("FINAL GOLD: ${}   |   GOAL: ${}", self.s.cash, self.s.goal),
            STAGE_W * 0.5,
            194.0,
            11.0,
            C_CREAM,
            1.0,
        );
        s.text_c(
            &format!("BEST SCORE: ${}   |   STAGE {}/{}", self.best(), self.s.stage + 1, MAX_STAGES),
            STAGE_W * 0.5,
            218.0,
            10.0,
            C_GOLD_BRIGHT,
            0.95,
        );
        s.text_c("PRESS R OR RESTART TO DIG AGAIN", STAGE_W * 0.5, 244.0, 9.8, C_WHITE, 0.9);
    }
}

impl Game for GoldMiner {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = GoldMiner {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            anim_phase: 0.0,
            hover_icon: None,
            hover_shop: None,
            hover_next: false,
            hover_dyn: false,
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
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng: Rng::new(seed),
            best,
            goal: 650,
            goal_addon: 275,
            stage: 0,
            phase: PHASE_PLAY,
            miner_strength: BASE_MINER_STRENGTH,
            ..Save::default()
        };
        self.populate_stage();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.anim_phase = 0.0;
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_next = false;
        self.hover_dyn = false;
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
        self.anim_phase = (self.anim_phase + dt_s * 3.2) % TAU;
        self.s.blast_flash = (self.s.blast_flash - dt_s).max(0.0);

        if self.over() {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return if self.s.won != 0 { wg::EV_WIN | wg::EV_GAMEOVER } else { wg::EV_GAMEOVER | wg::EV_LOSE };
            }
            return 0;
        }

        if self.s.phase == PHASE_SHOP {
            let mut ev = 0u32;
            if input.pressed & wg::LEFT != 0 {
                self.s.shop_cursor = (self.s.shop_cursor + SHOP_NEXT) % (SHOP_NEXT + 1);
                ev |= wg::EV_BLIP;
            }
            if input.pressed & wg::RIGHT != 0 {
                self.s.shop_cursor = (self.s.shop_cursor + 1) % (SHOP_NEXT + 1);
                ev |= wg::EV_BLIP;
            }
            if input.pressed & (wg::UP | wg::DOWN) != 0 {
                self.s.shop_cursor = if self.s.shop_cursor == SHOP_NEXT { 0 } else { SHOP_NEXT };
                ev |= wg::EV_BLIP;
            }
            if input.pressed & wg::B != 0 {
                self.advance_from_shop();
                return ev | wg::EV_BLIP;
            }
            if input.pressed & wg::A != 0 {
                if self.s.shop_cursor == SHOP_NEXT {
                    self.advance_from_shop();
                    return ev | wg::EV_BLIP;
                } else if self.buy_shop_item(self.s.shop_cursor as usize) {
                    return ev | wg::EV_BLIP;
                }
            }
            return ev;
        }

        let mut ev = 0u32;
        if input.pressed & (wg::DOWN | wg::A) != 0 && self.cast_claw() {
            ev |= wg::EV_BLIP;
        }
        if input.pressed & (wg::UP | wg::B) != 0 && self.throw_dynamite() {
            ev |= wg::EV_HIT;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        self.s.stage_time_ms = (self.s.stage_time_ms - dt_ms).max(0);

        let substeps = ((dt_ms + 13) / 14).max(1);
        let sub_s = dt_s / substeps as f32;
        for _ in 0..substeps {
            ev |= self.step_sub(sub_s);
        }

        // Authentic `DefineSprite_197` rule: finish banking animation before concluding stage
        if self.s.stage_time_ms == 0 && self.s.claw_state != CLAW_BANK {
            ev |= self.finish_stage();
        }

        ev
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        let row = Self::controls_row(self.s.phase);
        self.hover_icon = if p.inside { row.hit(p.x, p.y) } else { None };
        self.hover_dyn = p.inside
            && self.s.phase == PHASE_PLAY
            && self.s.claw_state == CLAW_REEL_ITEM
            && self.s.dynamite > 0
            && Self::dynamite_rect().contains(p.x, p.y);
        self.hover_shop = if p.inside && self.s.phase == PHASE_SHOP {
            (0..SHOP_ITEMS).find(|&i| Self::shop_card_rect(i).contains(p.x, p.y))
        } else {
            None
        };
        self.hover_next = p.inside && self.s.phase == PHASE_SHOP && Self::shop_next_rect().contains(p.x, p.y);

        if p.pressed & wg::M_LEFT == 0 {
            return 0;
        }

        if let Some(icon) = row.hit(p.x, p.y) {
            match icon {
                Icon::Restart => {
                    let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
                    self.start(next_seed);
                    return wg::EV_BLIP;
                }
                Icon::Go if self.s.phase == PHASE_SHOP => {
                    self.advance_from_shop();
                    return wg::EV_BLIP;
                }
                _ => {}
            }
        }

        if self.over() {
            return 0;
        }

        if self.s.phase == PHASE_SHOP {
            if let Some(idx) = (0..SHOP_ITEMS).find(|&i| Self::shop_card_rect(i).contains(p.x, p.y)) {
                self.s.shop_cursor = idx as u32;
                if self.buy_shop_item(idx) {
                    return wg::EV_BLIP;
                }
                return 0;
            }
            if Self::shop_next_rect().contains(p.x, p.y) {
                self.advance_from_shop();
                return wg::EV_BLIP;
            }
            return 0;
        }

        if Self::dynamite_rect().contains(p.x, p.y) && self.throw_dynamite() {
            return wg::EV_HIT;
        }

        if self.cast_claw() {
            return wg::EV_BLIP;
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
        let bg_key = (self.s.stage + 1) | ((self.s.opt[0] as u32) << 8);
        s.background(bg_key, |s| {
            self.draw_background_strata(s);
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Swing guide dots near winch when aiming
            if self.s.phase == PHASE_PLAY && self.s.claw_state == CLAW_SWING {
                for step in 1..=3 {
                    let p = Self::claw_tip_at(self.s.claw_angle, MIN_ROPE_LEN + step as f32 * 20.0);
                    s.disc(p.x, p.y, 1.3, C_CREAM, 0.42 - step as f32 * 0.08);
                }
            }

            // Underground items
            for item in &self.s.items {
                if item.active == 0 {
                    continue;
                }
                self.draw_item_visual(s, item.kind, item.x, item.y, item.radius, item.vx, item.phase);
            }

            self.draw_cart_and_miner(s);
            self.draw_claw_and_cable(s);
            self.fx.draw(s);
            self.popups.draw(s);

            if self.s.blast_flash > 0.0 {
                let (vx0, vy0, vx1, vy1) = s.visible();
                s.rect(vx0, vy0, vx1 - vx0, vy1 - vy0, 0.0, C_CREAM, self.s.blast_flash * 0.35);
            }
        });

        if self.s.phase == PHASE_SHOP {
            self.draw_shop_overlay(s);
        } else if self.s.phase == PHASE_OVER {
            self.draw_over_banner(s);
        }

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase == PHASE_PLAY || self.fx.busy() || self.popups.busy() || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_i = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            Some(Icon::Go) => 2u8,
            _ => 0u8,
        };
        let hov_s = self.hover_shop.map_or(255u8, |v| v as u8);
        let flags = u8::from(self.hover_next) | (u8::from(self.hover_dyn) << 1);
        h = hash(h, &[hov_i, hov_s, flags]);
        h
    }

    fn score(&self) -> u32 {
        self.s.cash
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.s.cash)
    }

    fn over(&self) -> bool {
        self.s.lost != 0 || self.s.won != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn cleared(&self) -> Option<(i32, u32)> {
        if self.s.last_cleared_stage >= 0 {
            Some((self.s.last_cleared_stage, self.s.last_stage_score))
        } else {
            None
        }
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => (self.s.stage + 1) as i32,
            1 => self.s.cash as i32,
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
        if self.s.phase > PHASE_OVER
            || self.s.won > 1
            || self.s.lost > 1
            || self.s.gameover_emitted > 1
            || (self.s.won != 0 && self.s.lost != 0)
            || self.s.goal == 0
            || self.s.stage >= MAX_STAGES
            || self.s.last_cleared_stage < -1
            || self.s.last_cleared_stage >= MAX_STAGES as i32
            || self.s.elapsed_ms < 0
            || self.s.stage_time_ms < 0
            || self.s.stage_time_ms > 120_000
            || self.s.dynamite > 20
            || !(5..=30).contains(&self.s.miner_strength)
            || self.s.strength_active > 1
            || self.s.clover_bonus > 1
            || self.s.rock_bonus > 1
            || self.s.diamond_bonus > 1
            || self.s.claw_state > CLAW_BANK
            || self.s.grabbed_kind > KIND_TNT
            || self.s.shop_cursor > SHOP_NEXT
        {
            return false;
        }
        if self.s.claw_state == CLAW_REEL_ITEM && self.s.grabbed_kind == KIND_NONE {
            return false;
        }
        let scalars = [
            self.s.swing_phase,
            self.s.claw_angle,
            self.s.rope_len,
            self.s.winch_spin,
            self.s.bank_timer,
            self.s.blast_flash,
            self.s.grabbed_radius,
        ];
        if scalars.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if self.s.claw_angle.abs() > PI
            || !(0.0..=MAX_ROPE_LEN + 80.0).contains(&self.s.rope_len)
            || !(0.0..=5.0).contains(&self.s.bank_timer)
            || !(0.0..=5.0).contains(&self.s.blast_flash)
            || !(0.0..=60.0).contains(&self.s.grabbed_radius)
        {
            return false;
        }
        for i in 0..SHOP_ITEMS {
            if self.s.shop_bought[i] > 1 || self.s.shop_prices[i] > 20_000 {
                return false;
            }
        }
        for item in &self.s.items {
            if item.active > 1 || item.kind > KIND_TNT || item.price > 20_000 || !(-5..=20).contains(&item.weight) {
                return false;
            }
            if !item.x.is_finite()
                || !item.y.is_finite()
                || !item.radius.is_finite()
                || !item.vx.is_finite()
                || !item.home_x.is_finite()
                || !item.patrol_half.is_finite()
                || !item.phase.is_finite()
            {
                return false;
            }
            if !(-50.0..=STAGE_W + 50.0).contains(&item.x)
                || !(0.0..=STAGE_H + 50.0).contains(&item.y)
                || !(0.0..=60.0).contains(&item.radius)
                || !(0.0..=200.0).contains(&item.patrol_half)
                || item.vx.abs() > 400.0
            {
                return false;
            }
        }
        let _ = tween::linear(0.0);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_shop = None;
        self.hover_next = false;
        self.hover_dyn = false;
        true
    }
}

wg::game!(GoldMiner);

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
    fn init_classic_and_rush_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(800, 600);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(wg_stat(1), 0);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);

        {
            let rt = WG_GAME.get();
            assert_eq!(rt.game.s.stage_time_ms, TIME_CLASSIC_MS);
            assert_eq!(rt.game.s.goal, 650);
            assert!(rt.game.s.items.iter().filter(|i| i.active != 0).count() >= 12);
        }

        // Pendulum swings across [-72, +72] degrees smoothly
        let mut min_ang = 0.0f32;
        let mut max_ang = 0.0f32;
        for _ in 0..80 {
            wg_frame(0, 50);
            let ang = WG_GAME.get().game.s.claw_angle;
            min_ang = min_ang.min(ang);
            max_ang = max_ang.max(ang);
        }
        assert!(min_ang < -1.1 && max_ang > 1.1, "expected full swing, got {min_ang}..{max_ang}");

        // Rush mode uses 45s stage timer and faster swing
        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        {
            let rt = WG_GAME.get();
            assert_eq!(rt.game.s.stage_time_ms, TIME_RUSH_MS);
            assert!(rt.game.swing_rate() > SWING_RATE_CLASSIC);
        }
    }

    #[test]
    fn claw_cast_grab_gold_and_diamond_weight_speed() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);

        // Place a Giant Gold ($500, w=9) directly beneath the center and cast DOWN
        {
            let g = &mut WG_GAME.get().game;
            g.s.items = [MineItem::default(); MAX_ITEMS];
            g.s.items[0] = MineItem {
                active: 1,
                kind: KIND_GOLD_GIANT,
                price: 500,
                weight: 9,
                x: WINCH_X,
                y: 220.0,
                radius: 26.5,
                ..MineItem::default()
            };
            g.s.claw_angle = 0.0;
            g.s.swing_phase = 0.0;
        }

        let ev = wg_frame(wg::DOWN as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.claw_state, CLAW_EXTEND);

        let mut heavy_frames = 0;
        for _ in 0..450 {
            wg_frame(0, 16);
            heavy_frames += 1;
            if wg_score() >= 500 {
                break;
            }
        }
        assert_eq!(wg_score(), 500);
        assert_eq!(wg_stat(1), 500);

        // Now place a Diamond ($600, w=2) at the exact same depth and verify faster reel
        {
            let g = &mut WG_GAME.get().game;
            g.s.claw_state = CLAW_SWING;
            g.s.claw_angle = 0.0;
            g.s.swing_phase = 0.0;
            g.s.rope_len = MIN_ROPE_LEN;
            g.s.items[1] = MineItem {
                active: 1,
                kind: KIND_DIAMOND,
                price: 600,
                weight: 2,
                x: WINCH_X,
                y: 220.0,
                radius: 10.0,
                ..MineItem::default()
            };
        }
        wg_frame(wg::A as i32, 16);
        let mut light_frames = 0;
        for _ in 0..450 {
            wg_frame(0, 16);
            light_frames += 1;
            if wg_score() >= 1100 {
                break;
            }
        }
        assert_eq!(wg_score(), 1100);
        assert!(
            light_frames < heavy_frames,
            "diamond ({light_frames}f) should reel much faster than giant gold ({heavy_frames}f)"
        );
    }

    #[test]
    fn dynamite_blast_and_tnt_chain_reaction() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(15);
        wg_resize(800, 600);

        // Part A: Hook a heavy rock and blast it with UP + 1 Dynamite
        {
            let g = &mut WG_GAME.get().game;
            g.s.dynamite = 2;
            g.s.items = [MineItem::default(); MAX_ITEMS];
            g.s.items[0] = MineItem {
                active: 1,
                kind: KIND_ROCK_LARGE,
                price: 20,
                weight: 9,
                x: WINCH_X,
                y: 240.0,
                radius: 19.5,
                ..MineItem::default()
            };
            g.s.claw_angle = 0.0;
            g.s.swing_phase = 0.0;
        }
        wg_frame(wg::DOWN as i32, 16);
        for _ in 0..60 {
            wg_frame(0, 16);
            if WG_GAME.get().game.s.claw_state == CLAW_REEL_ITEM {
                break;
            }
        }
        assert_eq!(WG_GAME.get().game.s.claw_state, CLAW_REEL_ITEM);

        let blast_ev = wg_frame(wg::UP as i32, 16);
        assert_ne!(blast_ev & wg::EV_HIT as i32, 0);
        {
            let g = &WG_GAME.get().game;
            assert_eq!(g.s.dynamite, 1);
            assert_eq!(g.s.claw_state, CLAW_REEL_EMPTY);
            assert_eq!(g.s.grabbed_kind, KIND_NONE);
        }
        for _ in 0..60 {
            wg_frame(0, 16);
        }
        assert_eq!(wg_score(), 0);

        // Part B: Hit a TNT barrel chaining into a nearby TNT barrel and nearby Rock
        {
            let g = &mut WG_GAME.get().game;
            g.s.claw_state = CLAW_SWING;
            g.s.claw_angle = 0.0;
            g.s.swing_phase = 0.0;
            g.s.rope_len = MIN_ROPE_LEN;
            g.s.items = [MineItem::default(); MAX_ITEMS];
            g.s.items[0] = MineItem {
                active: 1,
                kind: KIND_TNT,
                price: 1,
                weight: 0,
                x: WINCH_X,
                y: 200.0,
                radius: 15.0,
                ..MineItem::default()
            };
            g.s.items[1] = MineItem {
                active: 1,
                kind: KIND_TNT,
                price: 1,
                weight: 0,
                x: WINCH_X + 60.0,
                y: 200.0,
                radius: 15.0,
                ..MineItem::default()
            };
            g.s.items[2] = MineItem {
                active: 1,
                kind: KIND_ROCK_LARGE,
                price: 20,
                weight: 9,
                x: WINCH_X + 120.0,
                y: 200.0,
                radius: 19.5,
                ..MineItem::default()
            };
        }
        wg_frame(wg::DOWN as i32, 16);
        let mut saw_hit = false;
        for _ in 0..45 {
            if (wg_frame(0, 16) & wg::EV_HIT as i32) != 0 {
                saw_hit = true;
                break;
            }
        }
        assert!(saw_hit, "TNT collision should emit EV_HIT");
        let g = &WG_GAME.get().game;
        assert_eq!(g.s.claw_state, CLAW_REEL_EMPTY);
        assert_eq!(g.s.items[0].active, 0);
        assert_eq!(g.s.items[1].active, 0);
        assert_eq!(g.s.items[2].active, 0);
    }

    #[test]
    fn stage_quota_pass_shop_next_stage_and_stage10_win() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        // Give enough cash to pass Stage 1 quota ($650) and let timer reach zero
        {
            let g = &mut WG_GAME.get().game;
            g.s.cash = 800;
            g.s.stage_earned = 800;
            g.s.stage_time_ms = 50;
        }

        let ev = wg_frame(0, 80);
        assert_ne!(ev & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_cleared(), 0);
        assert_eq!(wg_level_score(), 800);
        assert_eq!(wg_over(), 0);
        assert_eq!(WG_GAME.get().game.s.phase, PHASE_SHOP);

        // Buy Dynamite in shop via keyboard and check randomized price deduction
        let dyn_price = WG_GAME.get().game.s.shop_prices[SHOP_DYNAMITE];
        assert!(dyn_price >= 110 && dyn_price <= 240);
        WG_GAME.get().game.s.shop_cursor = 0;
        let buy_ev = wg_frame(wg::A as i32, 16);
        assert_ne!(buy_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.cash, 800 - dyn_price);
        assert_eq!(WG_GAME.get().game.s.dynamite, 1);

        // Also test buying Strength Drink via pointer click in 800x600 viewport
        let str_card = GoldMiner::shop_card_rect(SHOP_STRENGTH).center();
        let (sx, sy) = WG_GAME.get().screen.px(str_card.x, str_card.y);
        let str_price = WG_GAME.get().game.s.shop_prices[SHOP_STRENGTH];
        let cash_before_str = WG_GAME.get().game.s.cash;
        wg_mouse(sx.round() as i32, sy.round() as i32, 1);
        let buy_str_ev = wg_frame(0, 16);
        wg_mouse(sx.round() as i32, sy.round() as i32, 0);
        assert_ne!(buy_str_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.cash, cash_before_str - str_price);
        assert_eq!(WG_GAME.get().game.s.strength_active, 1);

        // Advance to Stage 2 with B button
        let next_ev = wg_frame(wg::B as i32, 16);
        assert_ne!(next_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.phase, PHASE_PLAY);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(WG_GAME.get().game.s.goal, 1195);

        // Test Stage 10 completion -> EV_LEVEL | EV_WIN | EV_GAMEOVER emitted once
        {
            let g = &mut WG_GAME.get().game;
            g.s.stage = MAX_STAGES - 1;
            g.s.goal = 15_275;
            g.s.cash = 16_000;
            g.s.stage_earned = 3_000;
            g.s.stage_time_ms = 40;
            g.s.claw_state = CLAW_SWING;
        }
        let win_ev = wg_frame(0, 60);
        let expected_win = (wg::EV_LEVEL | wg::EV_WIN | wg::EV_GAMEOVER) as i32;
        assert_eq!(win_ev, expected_win);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), 10);

        for _ in 0..10 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
        }
    }

    #[test]
    fn missed_quota_emits_gameover_lose_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(12);
        wg_resize(800, 600);

        {
            let g = &mut WG_GAME.get().game;
            g.s.cash = 200;
            g.s.stage_time_ms = 50;
            g.s.claw_state = CLAW_SWING;
        }

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        let ev = wg_frame(0, 80);
        assert_eq!(ev, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);

        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
            assert_eq!(wg_won(), 0);
        }
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(88);
        wg_resize(800, 600);

        {
            let g = &mut WG_GAME.get().game;
            g.s.cash = 925;
            g.s.dynamite = 2;
            g.s.stage = 1;
            g.s.goal = 1195;
        }
        wg_frame(wg::DOWN as i32, 16);
        for _ in 0..10 {
            wg_frame(0, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_cash = wg_score();
        let saved_stage = wg_stat(0);
        let saved_time = wg_stat(2);

        for _ in 0..15 {
            wg_frame(0, 16);
        }
        assert!(wg_stat(2) > saved_time);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_cash);
        assert_eq!(wg_stat(0), saved_stage);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(WG_GAME.get().game.s.dynamite, 2);

        // 0xFF corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        // 0x00 corrupt save rejected cleanly
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_score(), 0);
    }

    #[test]
    fn fb_colors_landscape_portrait_pointer_cast_and_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(123);

        wg_resize(800, 600);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");

        // Test pointer cast on playfield and Restart icon click in 800x600
        wg_resize(800, 600);
        wg_frame(0, 16);
        let (px, py) = WG_GAME.get().screen.px(275.0, 260.0);
        wg_mouse(px.round() as i32, py.round() as i32, 1);
        let cast_ev = wg_frame(0, 16);
        wg_mouse(px.round() as i32, py.round() as i32, 0);
        assert_ne!(cast_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(WG_GAME.get().game.s.claw_state, CLAW_EXTEND);

        // Best score tracking and Restart button click + 'r' key
        assert!(wg_best(1400) >= 1400);
        WG_GAME.get().game.s.cash = 500;
        let restart_btn = GoldMiner::controls_row(PHASE_PLAY)[0];
        let (rx, ry) = WG_GAME.get().screen.px(restart_btn.x, restart_btn.y);
        wg_mouse(rx.round() as i32, ry.round() as i32, 1);
        let rst_ev = wg_frame(0, 16);
        wg_mouse(rx.round() as i32, ry.round() as i32, 0);
        assert_ne!(rst_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_over(), 0);

        WG_GAME.get().game.s.cash = 350;
        assert!(wg_key('r' as i32) != 0);
        assert_eq!(wg_score(), 0);
    }

    #[test]
    fn mole_mystery_bag_and_shop_bonuses() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(303);
        wg_resize(800, 600);

        // Diamond Mole scuttles underground and pays $602 + $300 with Diamond Polish
        {
            let g = &mut WG_GAME.get().game;
            g.s.diamond_bonus = 1;
            g.s.rock_bonus = 1;
            g.s.items = [MineItem::default(); MAX_ITEMS];
            g.s.items[0] = MineItem {
                active: 1,
                kind: KIND_MOLE_DIAMOND,
                price: 602,
                weight: 5,
                x: WINCH_X - 10.0,
                y: 200.0,
                radius: 13.5,
                vx: 50.0,
                home_x: WINCH_X,
                patrol_half: 60.0,
                phase: 0.0,
            };
        }
        let start_x = WG_GAME.get().game.s.items[0].x;
        wg_frame(0, 50);
        assert!(WG_GAME.get().game.s.items[0].x > start_x, "mole should scuttle horizontally");

        // Grab Diamond Mole directly and bank it
        {
            let g = &mut WG_GAME.get().game;
            g.s.claw_state = CLAW_REEL_ITEM;
            g.s.grabbed_kind = KIND_MOLE_DIAMOND;
            g.s.grabbed_price = 602;
            g.s.grabbed_weight = 5;
            g.s.grabbed_radius = 13.5;
            g.s.rope_len = MIN_ROPE_LEN + 2.0;
        }
        wg_frame(0, 20);
        assert_eq!(wg_score(), 902);

        // Rock Collectors Book gives 3x on Large Rock ($20 * 3 = $60)
        {
            let g = &mut WG_GAME.get().game;
            g.s.claw_state = CLAW_REEL_ITEM;
            g.s.grabbed_kind = KIND_ROCK_LARGE;
            g.s.grabbed_price = 20;
            g.s.grabbed_weight = 9;
            g.s.grabbed_radius = 19.5;
            g.s.rope_len = MIN_ROPE_LEN + 1.0;
        }
        wg_frame(0, 50);
        assert_eq!(wg_score(), 962);

        // Mystery Bag awards cash ($100..$800), strength boost, or +1 dynamite
        {
            let g = &mut WG_GAME.get().game;
            g.s.clover_bonus = 1;
            g.s.claw_state = CLAW_REEL_ITEM;
            g.s.grabbed_kind = KIND_MYSTERY_BAG;
            g.s.grabbed_price = 0;
            g.s.grabbed_weight = 3;
            g.s.grabbed_radius = 13.5;
            g.s.rope_len = MIN_ROPE_LEN + 1.0;
        }
        let prev_cash = wg_score();
        let prev_dyn = WG_GAME.get().game.s.dynamite;
        let prev_str = WG_GAME.get().game.s.strength_active;
        wg_frame(0, 20);
        let g = &WG_GAME.get().game;
        assert!(
            g.s.cash > prev_cash || g.s.dynamite > prev_dyn || g.s.strength_active > prev_str,
            "mystery bag must grant cash, dynamite, or strength boost"
        );
    }
}
