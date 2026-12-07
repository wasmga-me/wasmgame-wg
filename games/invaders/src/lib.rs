//! Space Invaders — native `wasmgame-wg` port decoded from `invaders.swf`
//! (`flash/decoded/invaders/meta.json`, stage `500x410` @ 25 fps).
//!
//! Decoded ActionScript references and authentic constants:
//! - `meta.json`: stage `500x410` @ 25 fps, palette `#33ff00`, `#ffffff`, `#444444`, `#000000`, `#ff0000`.
//! - `scripts/frame_1/DoAction.as` & `frame_2/DoAction.as`: preloader, score formatting, pause/quit flow.
//! - `scripts/frame_3/DoAction.as`: `playMin = 20`, `playMax = 480`, `playTop = 64`, `downSpeed = 14`,
//!   `playBtm = 64 + downSpeed * 8` (`176`); 5 rows × 11 columns (`makeAlien`), col step `30`,
//!   row step `30`, col origin `playMin + 83`; player cannon `base_mc` clamped `[20, 480]` at `6` px/frame
//!   (`150` px/s @ 25 fps); single active `laser_mc` moving `-12` px/frame (`300` px/s @ 25 fps);
//!   initial `lives = 3` (Neave Flash used `40/20/10`, while this port uses authentic arcade `30/20/10`
//!   row values: Squid top `30`, Crab mid `20`, Octopus bot `10`).
//! - `scripts/frame_9/DoAction.as`: mystery UFO saucer spawning from `250 - dir * 300`, moving `dir * 3`
//!   px/frame (`75` px/s @ 25 fps) across top lane.
//! - `scripts/DefineSprite_77/frame_1..2/DoAction.as`: UFO destruction bonus (`50/100/150/300` popups).
//! - `scripts/frame_23/DoAction.as`: dynamic march interval `rate` accelerating as aliens are eliminated
//!   and on edge reversals (`dir *= -1`, `moveDown` by `downSpeed`), up to 4 enemy fire bolts
//!   (`fire1..fire4`) dropping at `6` px/frame (`150` px/s) from bottom-most living aliens,
//!   4 destructible shields (`barracks_mc`), wave clear (`+1000`), and invasion defeat baseline.
//! - `scripts/DefineSprite_4_alien1`, `DefineSprite_8_alien2`, `DefineSprite_12_alien3`: two-frame
//!   animated alien poses toggled every march step.
//! - `scripts/DefineSprite_44`, `DefineSprite_62`: cannon respawn sequence and zig-zag enemy bolts.

use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::geom::Rect;
use wg::{bytes_of, clock, hash, hex, mix, Game, Input, Plain, Pointer, Rng, Screen, Sprite};

const SAVE_VERSION: u32 = 0x494E_5601;
const FLASH_FPS: f32 = 25.0;

const STAGE_W: f32 = 500.0;
const STAGE_H: f32 = 410.0;

const PLAY_MIN: f32 = 20.0;
const PLAY_MAX: f32 = 480.0;
const HUD_H: f32 = 38.0;
const HUD_RIGHT: f32 = 490.0;
const HUD_BTN_Y: f32 = 19.0;

const ROWS: usize = 5;
const COLS: usize = 11;
const ALIEN_COUNT: usize = ROWS * COLS;
const ALIENS_PAD: usize = 56; // 4-byte aligned so Save has zero padding bytes

const ALIEN_START_OFFSET_X: f32 = 80.0; // PLAY_MIN + 80 = 100..400 across 11 cols
const COL_STEP: f32 = 30.0;
const ROW_STEP: f32 = 28.0;
const START_TOP_Y: f32 = 70.0;
const DOWN_SPEED: f32 = 14.0;
const MAX_START_TOP_Y: f32 = 168.0;
const MARCH_STEP_X: f32 = 4.0;

const ALIEN_HALF_W: f32 = 11.5;
const ALIEN_HALF_H: f32 = 8.5;

const UFO_Y: f32 = 48.0;
const UFO_W: f32 = 34.0;
const UFO_H: f32 = 14.0;
const UFO_SPEED: f32 = 3.0 * FLASH_FPS; // 75 px/s

const BUNKER_COUNT: usize = 4;
const BUNKER_COLS: usize = 16;
const BUNKER_ROWS: usize = 12;
const BUNKER_CELLS: usize = BUNKER_COLS * BUNKER_ROWS;
const BUNKER_TOTAL: usize = BUNKER_COUNT * BUNKER_CELLS; // 768 bytes (divisible by 4)
const BUNKER_CELL_W: f32 = 3.0;
const BUNKER_CELL_H: f32 = 2.5;
const BUNKER_Y: f32 = 294.0;
const BUNKER_CENTERS: [f32; BUNKER_COUNT] = [92.0, 197.0, 303.0, 408.0];

const CANNON_START_X: f32 = 250.0;
const CANNON_Y: f32 = 356.0;
const CANNON_HALF_W: f32 = 14.0;
const CANNON_HALF_H: f32 = 8.0;
const CANNON_SPEED: f32 = 6.0 * FLASH_FPS; // 150 px/s
const POINTER_TRACK_SPEED: f32 = 290.0;
const GROUND_Y: f32 = 374.0;
const INVASION_Y: f32 = 344.0;

const LASER_SPEED: f32 = 13.0 * FLASH_FPS; // 325 px/s
const LASER_HALF_W: f32 = 1.8;
const LASER_HALF_H: f32 = 7.0;
const LASER_TOP_Y: f32 = 42.0;

const MAX_BOMBS: usize = 4;
const BOMB_HALF_W: f32 = 3.2;
const BOMB_HALF_H: f32 = 6.0;
const RESPAWN_MS: i32 = 900;
const WAVE_BONUS: u32 = 1000;

// Authentic Space Invaders + Flash palette
const C_SPACE_TOP: u32 = hex(0x02040b);
const C_SPACE_MID: u32 = hex(0x060d1c);
const C_SPACE_BOT: u32 = hex(0x040914);
const C_HARD_MID: u32 = hex(0x160712);
const C_GRID: u32 = hex(0x142642);
const C_PHOSPHOR: u32 = hex(0x33ff00);
const C_PHOSPHOR_LITE: u32 = hex(0xa8ff88);
const C_PHOSPHOR_DARK: u32 = hex(0x146e1e);
const C_SQUID: u32 = hex(0x38f8ff);
const C_SQUID_LITE: u32 = hex(0xb8ffff);
const C_CRAB: u32 = hex(0x33ff00);
const C_CRAB_LITE: u32 = hex(0xb0ff9a);
const C_OCTOPUS: u32 = hex(0xffd166);
const C_OCTOPUS_LITE: u32 = hex(0xfff0aa);
const C_UFO: u32 = hex(0xff2e4c);
const C_UFO_GLOW: u32 = hex(0xff7a90);
const C_BOMB_A: u32 = hex(0xff4455);
const C_BOMB_B: u32 = hex(0xffcc33);
const C_LASER: u32 = hex(0x66ffbb);
const C_WHITE: u32 = hex(0xffffff);
const C_CYAN: u32 = hex(0x5ce6ff);
const C_ORANGE: u32 = hex(0xff9922);
const C_HUD_BG: u32 = hex(0x070d1b);
const C_HUD_LINE: u32 = hex(0x285678);

// 2-frame pixel art bitmaps (rows top-to-bottom, MSB = leftmost pixel)
const SQUID_MASK: [[u16; 8]; 2] = [
    [0b00011000, 0b00111100, 0b01111110, 0b11011011, 0b11111111, 0b00100100, 0b01011010, 0b10100101],
    [0b00011000, 0b00111100, 0b01111110, 0b11011011, 0b11111111, 0b01011010, 0b10000001, 0b01000010],
];

const CRAB_MASK: [[u16; 8]; 2] = [
    [
        0b00100000100,
        0b00010001000,
        0b00111111100,
        0b01101110110,
        0b11111111111,
        0b10111111101,
        0b10100000101,
        0b00011011000,
    ],
    [
        0b00100000100,
        0b10010001001,
        0b10111111101,
        0b11101110111,
        0b11111111111,
        0b01111111110,
        0b00100000100,
        0b01000000010,
    ],
];

const OCTOPUS_MASK: [[u16; 8]; 2] = [
    [
        0b000011110000,
        0b011111111110,
        0b111111111111,
        0b111001100111,
        0b111111111111,
        0b000110011000,
        0b001101101100,
        0b110000000011,
    ],
    [
        0b000011110000,
        0b011111111110,
        0b111111111111,
        0b111001100111,
        0b111111111111,
        0b001110011100,
        0b011001100110,
        0b001100001100,
    ],
];

const UFO_SCORES: [u32; 15] = [100, 50, 50, 100, 150, 100, 100, 50, 300, 100, 100, 100, 50, 150, 100];

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct EnemyBomb {
    pub x: f32,
    pub y: f32,
    pub active: u32,
    pub kind: u32,
    pub phase_ms: i32,
}
unsafe impl Plain for EnemyBomb {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub wave: u32,
    pub lives: u32,
    pub kills: u32,
    pub shots_fired: u32,
    pub elapsed_ms: i32,
    pub game_over: u32,
    pub gameover_emitted: u32,
    pub respawn_ms: i32,
    pub cannon_x: f32,
    pub pointer_active: u32,
    pub pointer_x: f32,
    pub pointer_dir: i32,
    pub pointer_fire: u32,
    pub pointer_held: u32,
    pub laser_active: u32,
    pub laser_x: f32,
    pub laser_y: f32,
    pub formation_x: f32,
    pub formation_y: f32,
    pub march_dir: i32,
    pub march_frame: u32,
    pub march_timer_ms: i32,
    pub march_bounces: u32,
    pub march_tone: u32,
    pub bomb_cooldown_ms: i32,
    pub ufo_active: u32,
    pub ufo_x: f32,
    pub ufo_dir: i32,
    pub ufo_timer_ms: i32,
    pub bombs: [EnemyBomb; MAX_BOMBS],
    pub aliens: [u8; ALIENS_PAD],
    pub bunkers: [u8; BUNKER_TOTAL],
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
            wave: 1,
            lives: 3,
            kills: 0,
            shots_fired: 0,
            elapsed_ms: 0,
            game_over: 0,
            gameover_emitted: 0,
            respawn_ms: 0,
            cannon_x: CANNON_START_X,
            pointer_active: 0,
            pointer_x: CANNON_START_X,
            pointer_dir: 0,
            pointer_fire: 0,
            pointer_held: 0,
            laser_active: 0,
            laser_x: CANNON_START_X,
            laser_y: CANNON_Y - 10.0,
            formation_x: PLAY_MIN + ALIEN_START_OFFSET_X,
            formation_y: START_TOP_Y,
            march_dir: 1,
            march_frame: 0,
            march_timer_ms: 0,
            march_bounces: 0,
            march_tone: 0,
            bomb_cooldown_ms: 850,
            ufo_active: 0,
            ufo_x: -50.0,
            ufo_dir: 1,
            ufo_timer_ms: 11_000,
            bombs: [EnemyBomb::default(); MAX_BOMBS],
            aliens: [0; ALIENS_PAD],
            bunkers: [0; BUNKER_TOTAL],
        }
    }
}

pub struct Invaders {
    s: Save,
    fx: Particles<128>,
    popups: Popups<8>,
    shake: Shake,
    alien_sprites: [Sprite; 6],
    hover_icon: Option<Icon>,
    last_ptr_x: f32,
}

impl Default for Invaders {
    fn default() -> Self {
        Self::new()
    }
}

impl Invaders {
    #[inline]
    fn is_hard(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    #[inline]
    fn alien_idx(row: usize, col: usize) -> usize {
        row * COLS + col
    }

    fn row_points(row: usize) -> u32 {
        match row {
            0 => 30,
            1 | 2 => 20,
            _ => 10,
        }
    }

    fn row_color(row: usize) -> u32 {
        match row {
            0 => C_SQUID,
            1 | 2 => C_CRAB,
            _ => C_OCTOPUS,
        }
    }

    fn alien_pos(&self, row: usize, col: usize) -> (f32, f32) {
        (self.s.formation_x + col as f32 * COL_STEP, self.s.formation_y + row as f32 * ROW_STEP)
    }

    fn alive_count(&self) -> usize {
        self.s.aliens[..ALIEN_COUNT].iter().filter(|&&a| a != 0).count()
    }

    fn reset_bunkers(&mut self) {
        self.s.bunkers.fill(0);
        for b in 0..BUNKER_COUNT {
            let base = b * BUNKER_CELLS;
            for r in 0..BUNKER_ROWS {
                for c in 0..BUNKER_COLS {
                    let chamfer = (r == 0 && !(3..=12).contains(&c))
                        || (r == 1 && !(2..=13).contains(&c))
                        || (r == 2 && !(1..=14).contains(&c));
                    let arch = (r >= 9 && (4..=11).contains(&c)) || (r == 8 && (5..=10).contains(&c));
                    if !chamfer && !arch {
                        self.s.bunkers[base + r * BUNKER_COLS + c] = 1;
                    }
                }
            }
        }
    }

    fn setup_wave(&mut self, wave: u32) {
        self.s.wave = wave;
        let wave_drop = ((wave.saturating_sub(1)) as f32 * DOWN_SPEED).min(MAX_START_TOP_Y - START_TOP_Y);
        self.s.formation_x = PLAY_MIN + ALIEN_START_OFFSET_X;
        self.s.formation_y = START_TOP_Y + wave_drop;
        self.s.march_dir = 1;
        self.s.march_frame = 0;
        self.s.march_timer_ms = 0;
        self.s.march_bounces = 0;
        self.s.march_tone = 0;
        self.s.laser_active = 0;
        self.s.bombs = [EnemyBomb::default(); MAX_BOMBS];
        self.s.ufo_active = 0;
        self.s.ufo_timer_ms = if self.is_hard() { 7_500 } else { 10_500 } + self.s.rng.range(0, 4_500);
        self.s.bomb_cooldown_ms = if self.is_hard() { 450 } else { 750 };
        self.s.aliens.fill(0);
        self.s.aliens[..ALIEN_COUNT].fill(1);
        self.reset_bunkers();
    }

    fn march_interval_ms(&self) -> i32 {
        let alive = self.alive_count();
        if alive <= 1 {
            return if self.is_hard() { 34 } else { 42 };
        }
        let base = if self.is_hard() { 500.0 } else { 620.0 };
        let wave_red = ((self.s.wave.saturating_sub(1)).min(8) as f32) * 32.0;
        let bounce_red = (self.s.march_bounces.min(12) as f32) * 14.0;
        let frac = alive as f32 / ALIEN_COUNT as f32;
        let scaled = (base - wave_red - bounce_red).max(160.0) * (0.08 + 0.92 * frac.powf(1.35));
        let floor = if self.is_hard() { 48 } else { 58 };
        (scaled.round() as i32).max(floor)
    }

    fn bomb_speed(&self) -> f32 {
        let wave_bonus = (self.s.wave.saturating_sub(1)).min(8) as f32;
        if self.is_hard() {
            195.0 + wave_bonus * 16.0
        } else {
            150.0 + wave_bonus * 14.0
        }
    }

    fn next_bomb_cooldown(&mut self) -> i32 {
        let alive_ratio = self.alive_count() as f32 / ALIEN_COUNT as f32;
        let wave_red = ((self.s.wave.saturating_sub(1)).min(8) as i32) * 38;
        if self.is_hard() {
            let lo = (210 - wave_red / 2).max(130);
            let hi = (480 + (alive_ratio * 240.0) as i32 - wave_red).max(lo + 80);
            self.s.rng.range(lo, hi)
        } else {
            let lo = (340 - wave_red / 2).max(190);
            let hi = (720 + (alive_ratio * 380.0) as i32 - wave_red).max(lo + 120);
            self.s.rng.range(lo, hi)
        }
    }

    fn fire_player_laser(&mut self) -> u32 {
        if self.s.laser_active != 0 || self.s.game_over != 0 || self.s.respawn_ms > 0 {
            return 0;
        }
        self.s.laser_active = 1;
        self.s.laser_x = self.s.cannon_x;
        self.s.laser_y = CANNON_Y - 12.0;
        self.s.shots_fired = self.s.shots_fired.saturating_add(1);
        self.fx.emit(self.s.laser_x, CANNON_Y - 13.0, 0.0, -40.0, 0.0, 4.0, 3.0, 0.4, C_LASER, 0.9, 140, false);
        wg::EV_BLIP
    }

    fn erode_bunker_at(&mut self, bx: f32, by: f32, bw: f32, bh: f32, blast_r: f32) -> bool {
        let mut hit = false;
        let mut hit_r = 0isize;
        let mut hit_c = 0isize;
        let mut hit_b = 0usize;
        let shot_rect = Rect::new(bx - bw, by - bh, bw * 2.0, bh * 2.0);

        'outer: for (b, &cx) in BUNKER_CENTERS.iter().enumerate() {
            let left = cx - (BUNKER_COLS as f32 * BUNKER_CELL_W) * 0.5;
            let bunker_rect =
                Rect::new(left, BUNKER_Y, BUNKER_COLS as f32 * BUNKER_CELL_W, BUNKER_ROWS as f32 * BUNKER_CELL_H);
            if !shot_rect.intersects(&bunker_rect) {
                continue;
            }
            let base = b * BUNKER_CELLS;
            for r in 0..BUNKER_ROWS {
                let cy = BUNKER_Y + r as f32 * BUNKER_CELL_H;
                for c in 0..BUNKER_COLS {
                    if self.s.bunkers[base + r * BUNKER_COLS + c] == 0 {
                        continue;
                    }
                    let cell_rect = Rect::new(left + c as f32 * BUNKER_CELL_W, cy, BUNKER_CELL_W, BUNKER_CELL_H);
                    if shot_rect.intersects(&cell_rect) {
                        hit = true;
                        hit_b = b;
                        hit_r = r as isize;
                        hit_c = c as isize;
                        break 'outer;
                    }
                }
            }
        }

        if !hit {
            return false;
        }

        let base = hit_b * BUNKER_CELLS;
        let left = BUNKER_CENTERS[hit_b] - (BUNKER_COLS as f32 * BUNKER_CELL_W) * 0.5;
        for dr in -2isize..=2 {
            let rr = hit_r + dr;
            if !(0..BUNKER_ROWS as isize).contains(&rr) {
                continue;
            }
            for dc in -2isize..=2 {
                let cc = hit_c + dc;
                if !(0..BUNKER_COLS as isize).contains(&cc) {
                    continue;
                }
                let dist = ((dr * dr + dc * dc) as f32).sqrt();
                if dist <= blast_r || (dist <= blast_r + 0.55 && self.s.rng.below(100) < 48) {
                    self.s.bunkers[base + rr as usize * BUNKER_COLS + cc as usize] = 0;
                }
            }
        }

        let px = left + (hit_c as f32 + 0.5) * BUNKER_CELL_W;
        let py = BUNKER_Y + (hit_r as f32 + 0.5) * BUNKER_CELL_H;
        self.fx.burst(&mut self.s.rng, px, py, 6, 75.0, 2.2, 220, C_PHOSPHOR, 120.0);
        true
    }

    fn erode_bunkers_by_aliens(&mut self) {
        let total_h = BUNKER_ROWS as f32 * BUNKER_CELL_H;
        let total_w = BUNKER_COLS as f32 * BUNKER_CELL_W;
        for row in 0..ROWS {
            for col in 0..COLS {
                if self.s.aliens[Self::alien_idx(row, col)] == 0 {
                    continue;
                }
                let (ax, ay) = self.alien_pos(row, col);
                if ay + ALIEN_HALF_H < BUNKER_Y || ay - ALIEN_HALF_H > BUNKER_Y + total_h {
                    continue;
                }
                let alien_rect = Rect::from_center(ax, ay, ALIEN_HALF_W * 2.0, ALIEN_HALF_H * 2.0);
                for (b, &cx) in BUNKER_CENTERS.iter().enumerate() {
                    let left = cx - total_w * 0.5;
                    let b_rect = Rect::new(left, BUNKER_Y, total_w, total_h);
                    if !alien_rect.intersects(&b_rect) {
                        continue;
                    }
                    let base = b * BUNKER_CELLS;
                    for r in 0..BUNKER_ROWS {
                        let ry = BUNKER_Y + r as f32 * BUNKER_CELL_H;
                        for c in 0..BUNKER_COLS {
                            if self.s.bunkers[base + r * BUNKER_COLS + c] != 0 {
                                let cell = Rect::new(left + c as f32 * BUNKER_CELL_W, ry, BUNKER_CELL_W, BUNKER_CELL_H);
                                if alien_rect.intersects(&cell) {
                                    self.s.bunkers[base + r * BUNKER_COLS + c] = 0;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn spawn_enemy_bomb(&mut self) {
        let Some(slot) = self.s.bombs.iter().position(|b| b.active == 0) else {
            return;
        };
        let mut active_cols = [0usize; COLS];
        let mut count = 0usize;
        for col in 0..COLS {
            if (0..ROWS).any(|row| self.s.aliens[Self::alien_idx(row, col)] != 0) {
                active_cols[count] = col;
                count += 1;
            }
        }
        if count == 0 {
            return;
        }
        let col = active_cols[self.s.rng.below(count as u32) as usize];
        for row in (0..ROWS).rev() {
            if self.s.aliens[Self::alien_idx(row, col)] != 0 {
                let (ax, ay) = self.alien_pos(row, col);
                self.s.bombs[slot] =
                    EnemyBomb { x: ax, y: ay + ALIEN_HALF_H + 3.0, active: 1, kind: self.s.rng.below(3), phase_ms: 0 };
                break;
            }
        }
    }

    fn trigger_player_hit(&mut self) -> u32 {
        let (cx, cy) = (self.s.cannon_x, CANNON_Y);
        self.s.laser_active = 0;
        self.s.bombs = [EnemyBomb::default(); MAX_BOMBS];
        self.s.ufo_active = 0;
        self.s.pointer_fire = 0;
        self.fx.burst(&mut self.s.rng, cx, cy, 24, 155.0, 4.2, 560, C_ORANGE, 110.0);
        self.fx.burst(&mut self.s.rng, cx, cy, 16, 125.0, 3.2, 460, C_PHOSPHOR, 80.0);
        self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 4.0, 34.0, C_WHITE, 0.9, 320, true);
        self.shake.trigger(6.5, 360);

        if self.s.lives > 1 {
            self.s.lives -= 1;
            self.s.respawn_ms = RESPAWN_MS;
            self.popups.push("HIT!", cx, cy - 22.0, 12.0, C_ORANGE, 750);
            wg::EV_HIT
        } else {
            self.s.lives = 0;
            self.s.game_over = 1;
            self.s.best = self.s.best.max(self.s.score);
            self.popups.push("DESTROYED!", cx, cy - 22.0, 13.0, C_UFO, 900);
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                wg::EV_GAMEOVER | wg::EV_LOSE
            } else {
                0
            }
        }
    }

    fn trigger_invasion_defeat(&mut self) -> u32 {
        let (cx, cy) = (self.s.cannon_x, CANNON_Y);
        self.s.lives = 0;
        self.s.game_over = 1;
        self.s.laser_active = 0;
        self.s.bombs = [EnemyBomb::default(); MAX_BOMBS];
        self.s.ufo_active = 0;
        self.s.best = self.s.best.max(self.s.score);
        self.fx.burst(&mut self.s.rng, cx, cy, 26, 165.0, 4.5, 620, C_UFO, 95.0);
        self.fx.emit(cx, cy, 0.0, 0.0, 0.0, 0.0, 5.0, 40.0, C_WHITE, 0.9, 360, true);
        self.shake.trigger(8.0, 440);
        self.popups.push("INVADED!", STAGE_W * 0.5, cy - 30.0, 14.0, C_UFO, 950);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            wg::EV_GAMEOVER | wg::EV_LOSE
        } else {
            0
        }
    }

    fn step_march(&mut self) -> u32 {
        let mut x_min = PLAY_MAX;
        let mut x_max = PLAY_MIN;
        let mut any_alive = false;
        for row in 0..ROWS {
            for col in 0..COLS {
                if self.s.aliens[Self::alien_idx(row, col)] != 0 {
                    any_alive = true;
                    let (ax, _) = self.alien_pos(row, col);
                    x_min = x_min.min(ax);
                    x_max = x_max.max(ax);
                }
            }
        }
        if !any_alive {
            return 0;
        }

        let step = self.s.march_dir as f32 * MARCH_STEP_X;
        let hit_right = self.s.march_dir > 0 && x_max + step > PLAY_MAX - 10.0;
        let hit_left = self.s.march_dir < 0 && x_min + step < PLAY_MIN + 10.0;
        if hit_right || hit_left {
            self.s.march_dir = -self.s.march_dir;
            self.s.march_bounces = self.s.march_bounces.saturating_add(1);
            self.s.formation_y += DOWN_SPEED;
        } else {
            self.s.formation_x += step;
        }
        self.s.march_frame ^= 1;
        self.s.march_tone = (self.s.march_tone + 1) % 4;
        self.erode_bunkers_by_aliens();

        let mut max_bottom = 0.0f32;
        for row in 0..ROWS {
            for col in 0..COLS {
                if self.s.aliens[Self::alien_idx(row, col)] != 0 {
                    let (_, ay) = self.alien_pos(row, col);
                    max_bottom = max_bottom.max(ay + ALIEN_HALF_H);
                }
            }
        }
        if max_bottom >= INVASION_Y {
            return self.trigger_invasion_defeat();
        }
        0
    }

    fn step_sim(&mut self, dt_ms: i32, input: &Input) -> u32 {
        let dt = dt_ms as f32 / 1000.0;
        let mut events = 0u32;

        // Player movement: keyboard LEFT/RIGHT overrides pointer target
        let move_left = (input.held & wg::LEFT) != 0 || self.s.pointer_dir < 0;
        let move_right = (input.held & wg::RIGHT) != 0 || self.s.pointer_dir > 0;
        if (input.held & (wg::LEFT | wg::RIGHT)) != 0 {
            self.s.pointer_active = 0;
        }
        if move_left && !move_right {
            self.s.cannon_x = (self.s.cannon_x - CANNON_SPEED * dt).max(PLAY_MIN);
        } else if move_right && !move_left {
            self.s.cannon_x = (self.s.cannon_x + CANNON_SPEED * dt).min(PLAY_MAX);
        } else if self.s.pointer_active != 0 {
            let diff = self.s.pointer_x - self.s.cannon_x;
            let step = POINTER_TRACK_SPEED * dt;
            if diff.abs() <= step {
                self.s.cannon_x = self.s.pointer_x.clamp(PLAY_MIN, PLAY_MAX);
            } else {
                self.s.cannon_x = (self.s.cannon_x + diff.signum() * step).clamp(PLAY_MIN, PLAY_MAX);
            }
        }

        // Player firing
        let fire_req = ((input.pressed | input.held) & (wg::A | wg::UP)) != 0
            || self.s.pointer_fire != 0
            || self.s.pointer_held != 0;
        self.s.pointer_fire = 0;
        if fire_req {
            events |= self.fire_player_laser();
        }

        // UFO saucer spawning and cruising
        if self.s.ufo_active != 0 {
            self.s.ufo_x += self.s.ufo_dir as f32 * UFO_SPEED * dt;
            if self.s.ufo_x < -60.0 || self.s.ufo_x > STAGE_W + 60.0 {
                self.s.ufo_active = 0;
                self.s.ufo_timer_ms = if self.is_hard() { 9_000 } else { 12_500 } + self.s.rng.range(0, 6_000);
            }
        } else {
            self.s.ufo_timer_ms -= dt_ms;
            if self.s.ufo_timer_ms <= 0 {
                self.s.ufo_dir = if self.s.rng.below(2) == 0 { 1 } else { -1 };
                self.s.ufo_x = if self.s.ufo_dir > 0 { -36.0 } else { STAGE_W + 36.0 };
                self.s.ufo_active = 1;
            }
        }

        // Player laser update & collisions
        if self.s.laser_active != 0 {
            self.s.laser_y -= LASER_SPEED * dt;
            if self.s.laser_y < LASER_TOP_Y {
                self.s.laser_active = 0;
            } else if self.erode_bunker_at(self.s.laser_x, self.s.laser_y, LASER_HALF_W, LASER_HALF_H, 1.35) {
                self.s.laser_active = 0;
            } else {
                // Check laser vs enemy bombs
                let l_rect = Rect::from_center(self.s.laser_x, self.s.laser_y, LASER_HALF_W * 2.4, LASER_HALF_H * 2.0);
                for bomb in &mut self.s.bombs {
                    if bomb.active == 0 {
                        continue;
                    }
                    let b_rect = Rect::from_center(bomb.x, bomb.y, BOMB_HALF_W * 2.2, BOMB_HALF_H * 2.0);
                    if l_rect.intersects(&b_rect) {
                        bomb.active = 0;
                        self.s.laser_active = 0;
                        self.fx.burst(&mut self.s.rng, bomb.x, bomb.y, 8, 90.0, 2.4, 240, C_CYAN, 0.0);
                        break;
                    }
                }
            }
        }

        // Laser vs UFO
        if self.s.laser_active != 0 && self.s.ufo_active != 0 {
            let l_rect = Rect::from_center(self.s.laser_x, self.s.laser_y, LASER_HALF_W * 2.0, LASER_HALF_H * 2.0);
            let u_rect = Rect::from_center(self.s.ufo_x, UFO_Y, UFO_W, UFO_H);
            if l_rect.intersects(&u_rect) {
                self.s.laser_active = 0;
                self.s.ufo_active = 0;
                self.s.ufo_timer_ms = if self.is_hard() { 10_000 } else { 14_000 } + self.s.rng.range(0, 6_000);
                let bonus = UFO_SCORES[(self.s.shots_fired as usize) % UFO_SCORES.len()];
                self.s.score = self.s.score.saturating_add(bonus);
                self.s.best = self.s.best.max(self.s.score);
                let (ux, uy) = (self.s.ufo_x, UFO_Y);
                self.fx.burst(&mut self.s.rng, ux, uy, 20, 145.0, 3.8, 520, C_UFO, 45.0);
                self.fx.burst(&mut self.s.rng, ux, uy, 12, 110.0, 2.8, 420, C_OCTOPUS, 20.0);
                self.fx.emit(ux, uy, 0.0, 0.0, 0.0, 0.0, 3.0, 28.0, C_WHITE, 0.9, 280, true);
                self.shake.trigger(3.8, 220);
                let label = format!("+{bonus}");
                self.popups.push(&label, ux, uy - 6.0, 13.0, C_OCTOPUS, 850);
                events |= wg::EV_HIT;
            }
        }

        // Laser vs alien grid
        if self.s.laser_active != 0 {
            let l_rect = Rect::from_center(self.s.laser_x, self.s.laser_y, LASER_HALF_W * 2.0, LASER_HALF_H * 2.0);
            'alien_hit: for row in 0..ROWS {
                for col in 0..COLS {
                    let idx = Self::alien_idx(row, col);
                    if self.s.aliens[idx] == 0 {
                        continue;
                    }
                    let (ax, ay) = self.alien_pos(row, col);
                    let a_rect = Rect::from_center(ax, ay, ALIEN_HALF_W * 2.0, ALIEN_HALF_H * 2.0);
                    if l_rect.intersects(&a_rect) {
                        self.s.aliens[idx] = 0;
                        self.s.laser_active = 0;
                        let pts = Self::row_points(row);
                        self.s.score = self.s.score.saturating_add(pts);
                        self.s.best = self.s.best.max(self.s.score);
                        self.s.kills = self.s.kills.saturating_add(1);
                        let col_rgb = Self::row_color(row);
                        self.fx.burst(&mut self.s.rng, ax, ay, 14, 125.0, 3.0, 360, col_rgb, 60.0);
                        self.fx.emit(ax, ay, 0.0, 0.0, 0.0, 0.0, 2.0, 18.0, C_WHITE, 0.85, 190, true);
                        let label = format!("+{pts}");
                        self.popups.push(&label, ax, ay - 8.0, 10.0, col_rgb, 520);
                        events |= wg::EV_HIT;
                        break 'alien_hit;
                    }
                }
            }
        }

        // Check wave clear
        if self.alive_count() == 0 {
            let next_wave = self.s.wave.saturating_add(1);
            self.s.score = self.s.score.saturating_add(WAVE_BONUS);
            self.s.best = self.s.best.max(self.s.score);
            self.setup_wave(next_wave);
            self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, 190.0, 28, 175.0, 3.8, 620, C_PHOSPHOR, 45.0);
            self.fx.burst(&mut self.s.rng, STAGE_W * 0.5, 190.0, 18, 140.0, 3.0, 520, C_CYAN, 25.0);
            let banner = format!("WAVE {next_wave}!");
            self.popups.push(&banner, STAGE_W * 0.5, 195.0, 16.0, C_PHOSPHOR_LITE, 1100);
            self.shake.trigger(4.0, 240);
            return events | wg::EV_LEVEL;
        }

        // Enemy bombs spawning & movement
        self.s.bomb_cooldown_ms -= dt_ms;
        if self.s.bomb_cooldown_ms <= 0 {
            self.spawn_enemy_bomb();
            self.s.bomb_cooldown_ms = self.next_bomb_cooldown();
        }

        let b_speed = self.bomb_speed();
        let mut hit_by_bomb = false;
        let cannon_rect = Rect::from_center(self.s.cannon_x, CANNON_Y + 1.0, CANNON_HALF_W * 1.8, CANNON_HALF_H * 1.8);
        for idx in 0..MAX_BOMBS {
            if self.s.bombs[idx].active == 0 {
                continue;
            }
            self.s.bombs[idx].y += b_speed * dt;
            self.s.bombs[idx].phase_ms = (self.s.bombs[idx].phase_ms + dt_ms) % 1000;
            let (bx, by) = (self.s.bombs[idx].x, self.s.bombs[idx].y);
            if by >= GROUND_Y - 2.0 {
                self.s.bombs[idx].active = 0;
                self.fx.burst(&mut self.s.rng, bx, GROUND_Y - 2.0, 5, 55.0, 2.0, 180, C_BOMB_B, 100.0);
                continue;
            }
            if by > BUNKER_Y - 8.0 && self.erode_bunker_at(bx, by, BOMB_HALF_W, BOMB_HALF_H, 1.65) {
                self.s.bombs[idx].active = 0;
                continue;
            }
            let b_rect = Rect::from_center(bx, by, BOMB_HALF_W * 2.0, BOMB_HALF_H * 2.0);
            if b_rect.intersects(&cannon_rect) {
                self.s.bombs[idx].active = 0;
                hit_by_bomb = true;
                break;
            }
        }
        if hit_by_bomb {
            return events | self.trigger_player_hit();
        }

        // Formation march cadence
        self.s.march_timer_ms += dt_ms;
        let interval = self.march_interval_ms();
        while self.s.march_timer_ms >= interval && self.s.game_over == 0 {
            self.s.march_timer_ms -= interval;
            let march_ev = self.step_march();
            if march_ev != 0 {
                return events | march_ev;
            }
        }

        events
    }

    fn ensure_alien_sprites(&mut self, s: &mut Screen) {
        let specs: [(&[u16; 8], usize, u32, u32, f32, f32); 6] = [
            (&SQUID_MASK[0], 8, C_SQUID, C_SQUID_LITE, 2.5, 2.1),
            (&SQUID_MASK[1], 8, C_SQUID, C_SQUID_LITE, 2.5, 2.1),
            (&CRAB_MASK[0], 11, C_CRAB, C_CRAB_LITE, 2.1, 2.1),
            (&CRAB_MASK[1], 11, C_CRAB, C_CRAB_LITE, 2.1, 2.1),
            (&OCTOPUS_MASK[0], 12, C_OCTOPUS, C_OCTOPUS_LITE, 2.0, 2.1),
            (&OCTOPUS_MASK[1], 12, C_OCTOPUS, C_OCTOPUS_LITE, 2.0, 2.1),
        ];
        for (idx, (mask, cols, body_c, lite_c, cw, ch)) in specs.into_iter().enumerate() {
            let mut sp = core::mem::take(&mut self.alien_sprites[idx]);
            s.sprite_make_alpha(&mut sp, (idx as u32) + 10, -14.0, -10.5, 28.0, 21.0, |s| {
                let w = cols as f32 * cw;
                let h = 8.0 * ch;
                let x0 = -w * 0.5;
                let y0 = -h * 0.5;
                s.shadow(x0 + 1.0, y0 + 1.0, w - 2.0, h - 2.0, 2.5, 2.2, body_c, 0.25);
                for (r, &bits) in mask.iter().enumerate() {
                    let y = y0 + r as f32 * ch;
                    let mut c = 0usize;
                    while c < cols {
                        if (bits >> (cols - 1 - c)) & 1 != 0 {
                            let start = c;
                            while c < cols && ((bits >> (cols - 1 - c)) & 1 != 0) {
                                c += 1;
                            }
                            let rw = (c - start) as f32 * cw;
                            let rx = x0 + start as f32 * cw;
                            let col = if r <= 1 { mix(lite_c, body_c, 0.45) } else { body_c };
                            s.rect(rx, y, rw + 0.15, ch + 0.15, 0.25, col, 1.0);
                            if r == 0 || r == 2 {
                                s.rect(rx, y, rw, ch * 0.35, 0.1, lite_c, 0.38);
                            }
                        } else {
                            c += 1;
                        }
                    }
                }
            });
            self.alien_sprites[idx] = sp;
        }
    }

    fn draw_bunkers(&self, s: &mut Screen) {
        let total_w = BUNKER_COLS as f32 * BUNKER_CELL_W;
        for (b, &cx) in BUNKER_CENTERS.iter().enumerate() {
            let left = cx - total_w * 0.5;
            let base = b * BUNKER_CELLS;
            for r in 0..BUNKER_ROWS {
                let y = BUNKER_Y + r as f32 * BUNKER_CELL_H;
                let row_col = if r < 3 {
                    C_PHOSPHOR_LITE
                } else if r < 8 {
                    C_PHOSPHOR
                } else {
                    mix(C_PHOSPHOR_DARK, C_PHOSPHOR, 0.55)
                };
                let mut c = 0usize;
                while c < BUNKER_COLS {
                    if self.s.bunkers[base + r * BUNKER_COLS + c] != 0 {
                        let start = c;
                        while c < BUNKER_COLS && self.s.bunkers[base + r * BUNKER_COLS + c] != 0 {
                            c += 1;
                        }
                        let w = (c - start) as f32 * BUNKER_CELL_W;
                        s.rect(
                            left + start as f32 * BUNKER_CELL_W,
                            y,
                            w + 0.1,
                            BUNKER_CELL_H + 0.1,
                            0.35,
                            row_col,
                            1.0,
                        );
                    } else {
                        c += 1;
                    }
                }
            }
        }
    }

    fn draw_ufo(&self, s: &mut Screen) {
        if self.s.ufo_active == 0 {
            return;
        }
        let (x, y) = (self.s.ufo_x, UFO_Y);
        s.shadow(x - 16.0, y - 6.0, 32.0, 12.0, 5.0, 4.5, C_UFO, 0.32);
        s.ellipse(x, y - 2.5, 8.0, 5.2, C_UFO_GLOW, 0.95);
        s.ellipse(x, y + 1.0, 16.5, 5.0, C_UFO, 1.0);
        s.rect(x - 11.0, y - 0.8, 22.0, 2.4, 1.2, mix(C_WHITE, C_UFO, 0.45), 0.75);
        let blink = ((self.s.elapsed_ms / 110) % 4) as usize;
        for i in 0..4 {
            let lx = x - 9.0 + i as f32 * 6.0;
            let col = if i == blink { C_WHITE } else { C_OCTOPUS };
            s.disc(lx, y + 1.6, 1.4, col, 1.0);
        }
    }

    fn draw_cannon(&self, s: &mut Screen) {
        if self.s.game_over != 0 {
            return;
        }
        if self.s.respawn_ms > 0 && ((self.s.respawn_ms / 90) % 2 == 0) {
            return;
        }
        let (x, y) = (self.s.cannon_x, CANNON_Y);
        s.shadow(x - 14.0, y - 4.0, 28.0, 12.0, 3.0, 4.5, C_PHOSPHOR, 0.25);
        // Barrel + turret + wide armored chassis
        s.rect(x - 2.0, y - 12.0, 4.0, 7.0, 1.0, C_PHOSPHOR_LITE, 1.0);
        s.rect(x - 1.0, y - 13.0, 2.0, 3.0, 0.6, C_WHITE, 0.95);
        s.rect(x - 5.5, y - 6.5, 11.0, 5.0, 1.5, C_PHOSPHOR, 1.0);
        s.rect(x - 14.0, y - 2.0, 28.0, 8.5, 2.2, C_PHOSPHOR, 1.0);
        s.rect(x - 12.0, y - 1.5, 24.0, 2.4, 1.0, C_PHOSPHOR_LITE, 0.55);
        s.rect(x - 14.0, y + 4.0, 28.0, 2.5, 1.0, C_PHOSPHOR_DARK, 0.95);
        s.disc(x, y + 1.5, 2.1, C_CYAN, 0.9);
    }

    fn draw_shots(&self, s: &mut Screen) {
        if self.s.laser_active != 0 {
            let (lx, ly) = (self.s.laser_x, self.s.laser_y);
            s.shadow(lx - 2.0, ly - 7.0, 4.0, 14.0, 2.0, 3.5, C_LASER, 0.55);
            s.rect(lx - 1.6, ly - 7.0, 3.2, 14.0, 1.2, C_LASER, 1.0);
            s.rect(lx - 0.8, ly - 6.0, 1.6, 12.0, 0.6, C_WHITE, 0.95);
        }

        for b in &self.s.bombs {
            if b.active == 0 {
                continue;
            }
            let flip = if (b.phase_ms / 85) % 2 == 0 { 1.0 } else { -1.0 };
            let col = match b.kind {
                0 => C_BOMB_A,
                1 => C_BOMB_B,
                _ => C_WHITE,
            };
            let pts = [
                (b.x - 2.2 * flip, b.y - 6.0),
                (b.x + 2.2 * flip, b.y - 2.0),
                (b.x - 2.2 * flip, b.y + 2.0),
                (b.x + 2.2 * flip, b.y + 6.0),
            ];
            s.polyline(&pts, false, 1.45, col, 0.95);
            s.polyline(&pts, false, 0.55, C_WHITE, 0.85);
        }
    }

    fn draw_mini_cannon(s: &mut Screen, x: f32, y: f32) {
        s.rect(x - 1.0, y - 5.0, 2.0, 3.0, 0.4, C_PHOSPHOR_LITE, 1.0);
        s.rect(x - 3.2, y - 2.5, 6.4, 2.5, 0.6, C_PHOSPHOR, 1.0);
        s.rect(x - 7.0, y, 14.0, 4.0, 1.0, C_PHOSPHOR, 1.0);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();

        // Top HUD bar
        s.rect(0.0, 0.0, STAGE_W, HUD_H, 0.0, C_HUD_BG, 0.9);
        s.line(vx0, HUD_H, vx1, HUD_H, 0.9, C_HUD_LINE, 0.8);

        let score_str = format!("SCORE {}", self.s.score);
        let best_str = format!("BEST {}", self.best());
        let wave_str = format!("WAVE {}", self.s.wave);
        s.text(&score_str, 12.0, 19.0, 11.5, C_WHITE, 1.0);
        s.text(&best_str, 134.0, 19.0, 11.0, C_OCTOPUS, 1.0);
        s.text(&wave_str, 266.0, 19.0, 11.0, C_SQUID, 1.0);

        let mode_label = if self.is_hard() { "HARD" } else { "ARCADE" };
        let mode_col = if self.is_hard() { C_UFO } else { C_PHOSPHOR };
        s.rect(358.0, 10.0, 62.0, 18.0, 4.0, mode_col, 0.20);
        s.rect_outline(358.0, 10.0, 62.0, 18.0, 4.0, 0.75, mode_col, 0.85);
        s.text_c(mode_label, 389.0, 19.0, 9.0, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Ground baseline and bottom status strip
        s.line(vx0, GROUND_Y, vx1, GROUND_Y, 0.9, C_PHOSPHOR, 0.35);
        s.line(PLAY_MIN - 10.0, GROUND_Y, PLAY_MAX + 10.0, GROUND_Y, 1.2, C_PHOSPHOR, 0.92);

        let lives_str = format!("LIVES {}", self.s.lives);
        s.text(&lives_str, 14.0, 392.0, 10.0, C_PHOSPHOR_LITE, 0.95);
        let max_icons = (self.s.lives as usize).min(5);
        for i in 0..max_icons {
            Self::draw_mini_cannon(s, 78.0 + i as f32 * 20.0, 392.0);
        }

        let acc = (self.s.kills as u64 * 100 / self.s.shots_fired.max(1) as u64).min(100);
        let right_info = format!("KILLS {}   ACC {}%   LEFT {}", self.s.kills, acc, self.alive_count());
        s.text_r(&right_info, STAGE_W - 14.0, 392.0, 10.0, C_CYAN, 0.95);

        if self.s.game_over != 0 {
            s.rect(142.0, 174.0, 216.0, 56.0, 8.0, C_HUD_BG, 0.90);
            s.rect_outline(142.0, 174.0, 216.0, 56.0, 8.0, 1.2, C_UFO, 0.95);
            s.text_c("GAME OVER", STAGE_W * 0.5, 194.0, 15.0, C_UFO, 1.0);
            s.text_c("PRESS R OR TAP RESTART", STAGE_W * 0.5, 214.0, 9.5, C_WHITE, 0.92);
        }

        // Portrait extra framing & tactile controls below stage
        if vy1 > STAGE_H + 35.0 {
            let pad_y = STAGE_H + 18.0;
            let pad_h = 58.0;
            s.rect(14.0, pad_y, 144.0, pad_h, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(14.0, pad_y, 144.0, pad_h, 8.0, 1.0, C_SQUID, 0.78);
            s.text_c("LEFT", 86.0, pad_y + 29.0, 13.0, C_SQUID, 0.95);

            s.rect(170.0, pad_y, 160.0, pad_h, 8.0, C_PHOSPHOR_DARK, 0.50);
            s.rect_outline(170.0, pad_y, 160.0, pad_h, 8.0, 1.1, C_PHOSPHOR, 0.9);
            s.text_c("FIRE", 250.0, pad_y + 29.0, 14.0, C_WHITE, 1.0);

            s.rect(342.0, pad_y, 144.0, pad_h, 8.0, C_HUD_BG, 0.88);
            s.rect_outline(342.0, pad_y, 144.0, pad_h, 8.0, 1.0, C_SQUID, 0.78);
            s.text_c("RIGHT", 414.0, pad_y + 29.0, 13.0, C_SQUID, 0.95);

            let foot_str = format!("TIME {}   DRAG PLAYFIELD TO AIM", clock(self.s.elapsed_ms));
            s.text_c(&foot_str, STAGE_W * 0.5, pad_y + pad_h + 22.0, 9.5, C_OCTOPUS, 0.9);
        }
        if vy0 < -35.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_PHOSPHOR, 0.45);
            s.text_c("SPACE INVADERS", STAGE_W * 0.5, -22.0, 14.0, C_PHOSPHOR_LITE, 0.95);
        }
    }
}

impl Game for Invaders {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Invaders {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            alien_sprites: Default::default(),
            hover_icon: None,
            last_ptr_x: -1.0,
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
        self.setup_wave(1);
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.last_ptr_x = -1.0;
    }

    fn update(&mut self, input: &Input) -> u32 {
        if input.dt <= 0 {
            return 0;
        }
        let dt_ms = input.dt;
        self.fx.tick(dt_ms);
        self.popups.tick(dt_ms);
        self.shake.tick(dt_ms);

        if self.s.game_over != 0 {
            self.s.pointer_fire = 0;
            self.s.pointer_held = 0;
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                return wg::EV_GAMEOVER | wg::EV_LOSE;
            }
            return 0;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);

        if self.s.respawn_ms > 0 {
            self.s.respawn_ms = (self.s.respawn_ms - dt_ms).max(0);
            self.s.pointer_fire = 0;
            if self.s.respawn_ms == 0 {
                self.s.cannon_x = CANNON_START_X;
            }
            return 0;
        }

        self.step_sim(dt_ms, input)
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        if (p.pressed & wg::M_LEFT) != 0 && Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
            let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
            self.start(next_seed);
            return wg::EV_BLIP;
        }

        if self.s.game_over != 0 || !p.inside {
            if (p.held & wg::M_LEFT) == 0 {
                self.s.pointer_dir = 0;
                self.s.pointer_held = 0;
            }
            return 0;
        }

        // Portrait tactile controls below the playfield
        if p.y > STAGE_H + 8.0 {
            self.s.pointer_active = 0;
            if (p.held & wg::M_LEFT) != 0 {
                if p.x < 165.0 {
                    self.s.pointer_dir = -1;
                    self.s.pointer_held = 0;
                } else if p.x > 335.0 {
                    self.s.pointer_dir = 1;
                    self.s.pointer_held = 0;
                } else {
                    self.s.pointer_dir = 0;
                    self.s.pointer_held = 1;
                    if (p.pressed & wg::M_LEFT) != 0 {
                        self.s.pointer_fire = 1;
                    }
                }
            } else {
                self.s.pointer_dir = 0;
                self.s.pointer_held = 0;
            }
            return 0;
        }

        self.s.pointer_dir = 0;
        let held_left = (p.held & wg::M_LEFT) != 0;
        let pressed_left = (p.pressed & wg::M_LEFT) != 0;
        let moved = self.last_ptr_x >= 0.0 && (p.x - self.last_ptr_x).abs() > 0.5;
        self.last_ptr_x = p.x;

        if p.y > HUD_H && (held_left || (!p.touch && moved)) {
            self.s.pointer_active = 1;
            self.s.pointer_x = p.x.clamp(PLAY_MIN, PLAY_MAX);
        }
        if p.y > HUD_H && pressed_left {
            self.s.pointer_fire = 1;
        }
        self.s.pointer_held = if p.y > HUD_H && held_left { 1 } else { 0 };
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
        self.ensure_alien_sprites(s);

        let bg_key = (self.s.opt[0] as u32) + 1;
        let hard = self.is_hard();
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            let mid = if hard { C_HARD_MID } else { C_SPACE_MID };
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_SPACE_TOP, C_SPACE_BOT, 1.0);
            s.rect_grad(bx0, HUD_H, bx1 - bx0, GROUND_Y - HUD_H, 0.0, mid, C_SPACE_BOT, 0.65);

            // Subtle deep-space grid lines
            let mut gx = (bx0 / 50.0).floor() * 50.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.3, C_GRID, 0.18);
                gx += 50.0;
            }
            let mut gy = (by0 / 50.0).floor() * 50.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.3, C_GRID, 0.16);
                gy += 50.0;
            }

            // Deterministic crisp starfield across entire visible canvas
            let mut star_rng = Rng::new(0x51A7_7EED ^ bg_key);
            let span_w = (bx1 - bx0).max(STAGE_W);
            let span_h = (by1 - by0).max(STAGE_H);
            let palette = [C_WHITE, C_CYAN, C_SQUID_LITE, C_OCTOPUS_LITE, C_PHOSPHOR_LITE];
            for i in 0..110 {
                let sx = bx0 + star_rng.float() * span_w;
                let sy = by0 + star_rng.float() * span_h;
                let r = if i % 9 == 0 {
                    1.35
                } else if i % 3 == 0 {
                    0.95
                } else {
                    0.65
                };
                let col = palette[i % palette.len()];
                let alpha = 0.28 + 0.58 * star_rng.float();
                s.disc(sx, sy, r, col, alpha);
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            // Subtle twinkling accent stars
            let phase = self.s.elapsed_ms as f32 * 0.004;
            for i in 0..8 {
                let sx = 42.0 + i as f32 * 58.0;
                let sy = 76.0 + ((i * 53) % 210) as f32;
                let tw = 0.25 + 0.45 * (phase + i as f32 * 1.1).sin().abs();
                s.disc(sx, sy, 1.1, C_WHITE, tw);
            }

            self.draw_bunkers(s);
            self.draw_ufo(s);

            let frame_off = (self.s.march_frame as usize) & 1;
            for row in 0..ROWS {
                let kind = match row {
                    0 => 0,
                    1 | 2 => 2,
                    _ => 4,
                };
                let sp = &self.alien_sprites[kind + frame_off];
                for col in 0..COLS {
                    if self.s.aliens[Self::alien_idx(row, col)] != 0 {
                        let (ax, ay) = self.alien_pos(row, col);
                        s.sprite(sp, ax - 14.0, ay - 10.5);
                    }
                }
            }

            self.draw_cannon(s);
            self.draw_shots(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.game_over == 0 || self.fx.busy() || self.popups.busy() || self.shake.busy()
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
        self.s.game_over != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.wave as i32,
            1 => self.s.kills as i32,
            2 => ((self.s.kills as u64 * 100) / (self.s.shots_fired.max(1) as u64)).min(100) as i32,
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
            || self.s.lives > 9
            || self.s.elapsed_ms < 0
            || self.s.game_over > 1
            || self.s.gameover_emitted > 1
            || !(0..=5_000).contains(&self.s.respawn_ms)
            || self.s.pointer_active > 1
            || !(-1..=1).contains(&self.s.pointer_dir)
            || self.s.pointer_fire > 1
            || self.s.pointer_held > 1
            || self.s.laser_active > 1
            || (self.s.march_dir != -1 && self.s.march_dir != 1)
            || self.s.march_frame > 1
            || !(0..=5_000).contains(&self.s.march_timer_ms)
            || self.s.march_tone >= 4
            || !(0..=10_000).contains(&self.s.bomb_cooldown_ms)
            || self.s.ufo_active > 1
            || (self.s.ufo_dir != -1 && self.s.ufo_dir != 1)
            || !(0..=60_000).contains(&self.s.ufo_timer_ms)
        {
            return false;
        }
        let floats = [
            self.s.cannon_x,
            self.s.pointer_x,
            self.s.laser_x,
            self.s.laser_y,
            self.s.formation_x,
            self.s.formation_y,
            self.s.ufo_x,
        ];
        if floats.iter().any(|v| !v.is_finite()) {
            return false;
        }
        if !(0.0..=STAGE_W).contains(&self.s.cannon_x)
            || !(0.0..=STAGE_W).contains(&self.s.pointer_x)
            || !(-20.0..=STAGE_W + 20.0).contains(&self.s.laser_x)
            || !(-50.0..=STAGE_H + 50.0).contains(&self.s.laser_y)
            || !(-400.0..=STAGE_W).contains(&self.s.formation_x)
            || !(0.0..=STAGE_H).contains(&self.s.formation_y)
            || !(-100.0..=STAGE_W + 100.0).contains(&self.s.ufo_x)
        {
            return false;
        }
        for &a in &self.s.aliens[..ALIEN_COUNT] {
            if a > 1 {
                return false;
            }
        }
        if self.s.aliens[ALIEN_COUNT] != 0 {
            return false;
        }
        for &b in &self.s.bunkers {
            if b > 1 {
                return false;
            }
        }
        for bomb in &self.s.bombs {
            if bomb.active > 1
                || bomb.kind >= 3
                || !(0..=5_000).contains(&bomb.phase_ms)
                || !bomb.x.is_finite()
                || !bomb.y.is_finite()
                || !(-20.0..=STAGE_W + 20.0).contains(&bomb.x)
                || !(-20.0..=STAGE_H + 50.0).contains(&bomb.y)
            {
                return false;
            }
        }

        self.s.pointer_active = 0;
        self.s.pointer_dir = 0;
        self.s.pointer_fire = 0;
        self.s.pointer_held = 0;
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.last_ptr_x = -1.0;
        true
    }
}

wg::game!(Invaders);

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
    fn init_and_arcade_hard_options() {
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

        let arcade_march = WG_GAME.get().game.march_interval_ms();
        let arcade_bomb = WG_GAME.get().game.bomb_speed();

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        let hard_march = WG_GAME.get().game.march_interval_ms();
        let hard_bomb = WG_GAME.get().game.bomb_speed();

        assert!(hard_march < arcade_march, "hard march {hard_march} should be faster than arcade {arcade_march}");
        assert!(hard_bomb > arcade_bomb, "hard bomb {hard_bomb} should be faster than arcade {arcade_bomb}");
    }

    #[test]
    fn movement_firing_alien_kills_and_bunker_erosion() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(101);
        wg_resize(800, 600);

        let start_x = WG_GAME.get().game.s.cannon_x;
        for _ in 0..10 {
            wg_frame(wg::LEFT as i32, 16);
        }
        let after_left = WG_GAME.get().game.s.cannon_x;
        assert!(after_left < start_x - 15.0, "cannon should move left");

        // Move back to center and fire through center gap to kill bottom row alien (10 pts)
        for _ in 0..10 {
            wg_frame(wg::RIGHT as i32, 16);
        }
        let ev = wg_frame(wg::A as i32, 16);
        assert_ne!(ev & wg::EV_BLIP as i32, 0, "firing laser should emit EV_BLIP");

        for _ in 0..60 {
            wg_frame(0, 16);
        }
        assert!(wg_stat(1) >= 1, "center shot should kill at least 1 alien");
        assert!(wg_score() >= 10, "bottom alien kill should award >= 10 points");
        assert!(wg_stat(2) > 0 && wg_stat(2) <= 100);

        // Move directly under bunker #1 (x = 197.0) and fire to erode bunker blocks
        let bunker_before: u32 =
            WG_GAME.get().game.s.bunkers[BUNKER_CELLS..2 * BUNKER_CELLS].iter().map(|&c| c as u32).sum();
        WG_GAME.get().game.s.cannon_x = BUNKER_CENTERS[1];
        WG_GAME.get().game.s.laser_active = 0;
        wg_frame(wg::UP as i32, 16);
        for _ in 0..25 {
            wg_frame(0, 16);
        }
        let bunker_after: u32 =
            WG_GAME.get().game.s.bunkers[BUNKER_CELLS..2 * BUNKER_CELLS].iter().map(|&c| c as u32).sum();
        assert!(bunker_after < bunker_before, "bunker should erode from {bunker_before} to {bunker_after}");
    }

    #[test]
    fn wave_clear_acceleration_and_defeat_gameover_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(800, 600);

        // Leave only 1 alien (top row, col 6 -> 30 pts) and lead shot into clear gap between bunkers 2 & 3
        {
            let g = &mut WG_GAME.get().game;
            g.s.aliens.fill(0);
            g.s.aliens[Invaders::alien_idx(0, 6)] = 1;
            let fast_march = g.march_interval_ms();
            assert!(fast_march <= 50, "last alien should march super fast, got {fast_march}ms");
            let (ax, _) = g.alien_pos(0, 6);
            g.s.cannon_x = ax + 76.0;
            g.s.laser_active = 0;
        }

        wg_frame(wg::A as i32, 16);
        let mut saw_level = false;
        for _ in 0..80 {
            let ev = wg_frame(0, 16);
            if ev & wg::EV_LEVEL as i32 != 0 {
                saw_level = true;
                break;
            }
        }
        assert!(saw_level, "clearing last alien must emit EV_LEVEL");
        assert_eq!(wg_stat(0), 2, "wave should advance to 2");
        assert_eq!(wg_score(), 30 + WAVE_BONUS);
        assert!(WG_GAME.get().game.s.formation_y > START_TOP_Y, "wave 2 should start lower");

        // Now lose all 3 lives cleanly by triggering bomb hits
        let mut gameover_count = 0;
        let expected_over = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        for life in 0..3 {
            {
                let g = &mut WG_GAME.get().game;
                g.s.respawn_ms = 0;
                g.s.bombs[0] = EnemyBomb { x: g.s.cannon_x, y: CANNON_Y - 1.0, active: 1, kind: 0, phase_ms: 0 };
            }
            let ev = wg_frame(0, 16);
            if life < 2 {
                assert_ne!(ev & wg::EV_HIT as i32, 0);
                assert_eq!(wg_over(), 0);
            } else {
                assert_eq!(ev & expected_over, expected_over);
                gameover_count += 1;
                assert_eq!(wg_over(), 1);
            }
        }
        assert_eq!(gameover_count, 1);

        // Subsequent frames must NOT re-emit EV_GAMEOVER
        for _ in 0..20 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
            assert_eq!(wg_over(), 1);
        }

        // Restart via 'r' key and verify alien invasion reaching cannon baseline also emits EV_GAMEOVER | EV_LOSE once
        assert_eq!(wg_key(b'r' as i32), 1);
        assert_eq!(wg_over(), 0);
        {
            let g = &mut WG_GAME.get().game;
            g.s.formation_y = INVASION_Y - 4.0 * ROW_STEP - ALIEN_HALF_H + 1.0;
            g.s.formation_x = PLAY_MAX - 10.0 - 10.0 * COL_STEP;
            g.s.march_dir = 1;
            g.s.march_timer_ms = g.march_interval_ms();
        }
        let inv_ev = wg_frame(0, 16);
        assert_eq!(inv_ev & expected_over, expected_over);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_frame(0, 16), 0);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(99);
        wg_resize(800, 600);

        wg_frame(wg::A as i32, 16);
        for _ in 0..65 {
            wg_frame(wg::RIGHT as i32, 16);
        }

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_kills = wg_stat(1);
        let saved_wave = wg_stat(0);

        // Advance further and mutate state
        for _ in 0..40 {
            wg_frame(wg::A as i32 | wg::LEFT as i32, 16);
        }

        // Restore saved snapshot
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(1), saved_kills);
        assert_eq!(wg_stat(0), saved_wave);

        // 0xFF corrupt save rejected
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_score(), 0);

        // 0x00 corrupt save rejected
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
        for _ in 0..10 {
            wg_frame(0, 16);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 12, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 12, "portrait had only {port_colors} colors");
    }

    #[test]
    fn pointer_aim_fire_ufo_and_restart() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);

        // Pointer click on playfield positions target and fires
        wg_mouse(160, 400, 1);
        let ev = wg_frame(0, 16);
        wg_mouse(160, 400, 0);
        assert_ne!(ev & wg::EV_BLIP as i32, 0);

        // Spawn UFO directly in front of a fresh laser and verify 50/100/150/300 bonus
        {
            let g = &mut WG_GAME.get().game;
            g.s.ufo_active = 1;
            g.s.ufo_x = 250.0;
            g.s.ufo_dir = 1;
            g.s.laser_active = 1;
            g.s.laser_x = 250.0;
            g.s.laser_y = UFO_Y + 4.0;
            g.s.score = 0;
        }
        let hit_ev = wg_frame(0, 16);
        assert_ne!(hit_ev & wg::EV_HIT as i32, 0);
        assert!(matches!(wg_score(), 50 | 100 | 150 | 300));

        // Click top-right Restart button: plan (477, 19) -> screen (770, 29) on 800x600?
        // Plan 500x410 fitted to 800x600: k = min(800/500=1.6, 600/410=1.4634) = 1.4634
        // ox = (800 - 500*1.4634)/2 = 34.15, oy = 0.0 -> px(477, 19) = (732, 28)
        wg_mouse(732, 28, 1);
        let rst_ev = wg_frame(0, 16);
        wg_mouse(732, 28, 0);
        assert_ne!(rst_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);
    }
}
