//! Simon (Flash) — native `wasmgame-wg` port decoded from `simon.swf`
//! (`flash/decoded/simon-says/meta.json`, stage `500x400` @ 20 fps).
//!
//! Decoded ActionScript references and authentic mechanics/constants:
//! - `scripts/scripts/frame_18/DoAction.as`:
//!   - `init()` resets sequence state (`seq`, `tempSeq`, `compTurn = false`).
//!   - `check(num)` shifts `thisNum = Number(tempSeq.shift())`; on mismatch jumps to `"Lose"`
//!     frame (`19`) while highlighting the expected pad (`tellTarget(thisNum) { nextFrame(); }`),
//!     and on `tempSeq.length == 0` increments `score` and loops back to computer playback (`53`).
//! - `scripts/scripts/frame_53/DoAction.as` .. `frame_64/DoAction.as`:
//!   - Computer appends `Math.floor(4 * Math.random())` to `seq` and plays back one pad per cycle
//!     at 20 fps (`50 ms/frame`), accelerating as `score` crosses `4`, `9`, `14`, and `19`.
//! - `scripts/scripts/DefineSprite_21`, `28`, `33`, `37` (`frame_1`, `frame_5`, `frame_6`, `frame_8`):
//!   - Each colored wedge flashes and shortens its lit duration as `score` passes `4`, `9`, and `14`.
//! - `scripts/scripts/DefineButton2_41`..`44`:
//!   - Classic four-quadrant color pads (Emerald Green, Crimson Red, Amber Yellow, Sapphire Blue)
//!     with `#33ff33`, `#cc3333`, `#ffff33`, `#0033cc`, `#ccffcc`, `#ccccff` palette highlights.

use core::f32::consts::{FRAC_PI_2, PI, TAU};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::{
    bytes_of, hash, hex, mix, Board, Game, Input, Plain, Pointer, Rng, Screen, DIRS, DOWN, LEFT, M_LEFT, RIGHT, UP,
};

const SAVE_VERSION: u32 = 0x5349_4D01;

const STAGE_W: f32 = 500.0;
const STAGE_H: f32 = 400.0;

const CX: f32 = 250.0;
const CY: f32 = 212.0;
const R_CASE: f32 = 154.0;
const R_BAY: f32 = 140.0;
const R_PAD_OUT: f32 = 136.0;
const R_PAD_IN: f32 = 46.0;
const R_HUB: f32 = 45.0;
const DIVIDER_HALF: f32 = 6.0;

const HUD_RIGHT: f32 = 488.0;
const HUD_BTN_Y: f32 = 22.0;

const MAX_SEQ: usize = 128;
const WIN_ROUND: u32 = 32;

const PHASE_LEAD: u32 = 0;
const PHASE_SHOW: u32 = 1;
const PHASE_GAP: u32 = 2;
const PHASE_PLAY: u32 = 3;
const PHASE_OVER: u32 = 4;

const PAD_GREEN: u8 = 0;
const PAD_RED: u8 = 1;
const PAD_YELLOW: u8 = 2;
const PAD_BLUE: u8 = 3;

// Palette anchored to `flash/decoded/simon-says/meta.json`
const C_BG_TOP: u32 = hex(0x090d16);
const C_BG_MID: u32 = hex(0x111827);
const C_BG_BOT: u32 = hex(0x060910);
const C_BG_GRID: u32 = hex(0x1b2538);
const C_CASE_DARK: u32 = hex(0x161b24);
const C_CASE_MID: u32 = hex(0x232a38);
const C_CASE_RIM: u32 = hex(0x556278);
const C_BAY: u32 = hex(0x0b0e14);
const C_HUB_DARK: u32 = hex(0x1b212c);
const C_HUB_LIGHT: u32 = hex(0x4b566b);
const C_HUB_RIM: u32 = hex(0x8e99ad);
const C_HUD_BG: u32 = hex(0x0b101b);
const C_HUD_LINE: u32 = hex(0x2d3a52);
const C_WHITE: u32 = hex(0xffffff);
const C_SILVER: u32 = hex(0xcccccc);
const C_MUTED: u32 = hex(0x8a97ad);
const C_GOLD: u32 = hex(0xffd166);
const C_CYAN: u32 = hex(0x38bdf8);
const C_ERR_RED: u32 = hex(0xff4444);

// [Green (0,0), Red (1,0), Yellow (0,1), Blue (1,1)]
const PAD_IDLE: [u32; 4] = [hex(0x127834), hex(0x8f1c22), hex(0x9c7c0d), hex(0x0d368f)];
const PAD_INNER: [u32; 4] = [hex(0x1b9c46), hex(0xb5262e), hex(0xc29c14), hex(0x154ab8)];
const PAD_LIT: [u32; 4] = [hex(0x33ff33), hex(0xff4545), hex(0xffff33), hex(0x3385ff)];
const PAD_CORE: [u32; 4] = [hex(0xccffcc), hex(0xffd2d2), hex(0xffffc8), hex(0xccccff)];
const PAD_HALO: [u32; 4] = [hex(0x00ff00), hex(0xcc3333), hex(0xffff00), hex(0x0066ff)];

// Sector angles in y-down screen space: Green TL, Red TR, Yellow BL, Blue BR
const PAD_ANGLES: [(f32, f32); 4] = [(PI, 1.5 * PI), (-FRAC_PI_2, 0.0), (FRAC_PI_2, PI), (0.0, FRAC_PI_2)];

const PAD_OFFSETS: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub score: u32,
    pub round: u32,
    pub tones_matched: u32,
    pub elapsed_ms: i32,
    pub phase: u32,
    pub broken: u32,
    pub won: u32,
    pub gameover_emitted: u32,
    pub pending_events: u32,
    pub seq_len: u32,
    pub seq: [u8; MAX_SEQ],
    pub playback_idx: u32,
    pub input_idx: u32,
    pub phase_timer_ms: i32,
    pub active_pad: i32,
    pub pad_timers_ms: [i32; 4],
    pub expected_pad: i32,
    pub wrong_pad: i32,
    pub error_timer_ms: i32,
    pub cur_x: i32,
    pub cur_y: i32,
    pub pulse_phase: f32,
    pub ring_progress: [f32; 4],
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
            round: 1,
            tones_matched: 0,
            elapsed_ms: 0,
            phase: PHASE_LEAD,
            broken: 0,
            won: 0,
            gameover_emitted: 0,
            pending_events: 0,
            seq_len: 1,
            seq: [0; MAX_SEQ],
            playback_idx: 0,
            input_idx: 0,
            phase_timer_ms: 200,
            active_pad: -1,
            pad_timers_ms: [0; 4],
            expected_pad: -1,
            wrong_pad: -1,
            error_timer_ms: 0,
            cur_x: 0,
            cur_y: 0,
            pulse_phase: 0.0,
            ring_progress: [0.0; 4],
        }
    }
}

pub struct SimonSays {
    s: Save,
    fx: Particles<80>,
    popups: Popups<6>,
    shake: Shake,
    hover_icon: Option<Icon>,
    hover_pad: Option<u8>,
}

impl Default for SimonSays {
    fn default() -> Self {
        Self::new()
    }
}

impl SimonSays {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn is_fast(&self) -> bool {
        self.s.opt[0] == 1
    }

    fn lead_ms(&self, first_round: bool) -> i32 {
        match (self.is_fast(), first_round) {
            (false, true) => 200,
            (false, false) => 340,
            (true, true) => 110,
            (true, false) => 200,
        }
    }

    /// Authentic Flash 20 fps cadence thresholds (`score > 4, 9, 14, 19`), scaled for Fast mode.
    fn flash_ms(&self) -> i32 {
        let cleared = self.s.round.saturating_sub(1);
        if self.is_fast() {
            if cleared >= 20 {
                100
            } else if cleared >= 15 {
                125
            } else if cleared >= 10 {
                150
            } else if cleared >= 5 {
                185
            } else {
                220
            }
        } else if cleared >= 20 {
            165
        } else if cleared >= 15 {
            200
        } else if cleared >= 10 {
            250
        } else if cleared >= 5 {
            320
        } else {
            380
        }
    }

    fn gap_ms(&self) -> i32 {
        let cleared = self.s.round.saturating_sub(1);
        if self.is_fast() {
            if cleared >= 20 {
                45
            } else if cleared >= 15 {
                55
            } else if cleared >= 10 {
                65
            } else if cleared >= 5 {
                75
            } else {
                90
            }
        } else if cleared >= 20 {
            75
        } else if cleared >= 15 {
            90
        } else if cleared >= 10 {
            110
        } else if cleared >= 5 {
            130
        } else {
            160
        }
    }

    fn pad_name(pad: u8) -> &'static str {
        match pad {
            PAD_GREEN => "Green",
            PAD_RED => "Red",
            PAD_YELLOW => "Yellow",
            _ => "Blue",
        }
    }

    fn pad_key_label(pad: u8) -> &'static str {
        match pad {
            PAD_GREEN => "1",
            PAD_RED => "2",
            PAD_YELLOW => "3",
            _ => "4",
        }
    }

    fn pad_coords(pad: u8) -> (i32, i32) {
        ((pad % 2) as i32, (pad / 2) as i32)
    }

    fn pad_at(x: i32, y: i32) -> Option<u8> {
        if (0..2).contains(&x) && (0..2).contains(&y) {
            Some((y * 2 + x) as u8)
        } else {
            None
        }
    }

    fn pad_center(pad: u8) -> (f32, f32) {
        let (ox, oy) = PAD_OFFSETS[(pad as usize).min(3)];
        (CX + ox * 64.0, CY + oy * 64.0)
    }

    fn pad_from_pointer(px: f32, py: f32) -> Option<u8> {
        let dx = px - CX;
        let dy = py - CY;
        let dist = dx.hypot(dy);
        if dist < R_PAD_IN - 2.0 || dist > R_PAD_OUT + 6.0 {
            return None;
        }
        if dx.abs() < 2.5 || dy.abs() < 2.5 {
            return None;
        }
        let ang = dy.atan2(dx);
        if (-PI..-FRAC_PI_2).contains(&ang) {
            Some(PAD_GREEN)
        } else if (-FRAC_PI_2..0.0).contains(&ang) {
            Some(PAD_RED)
        } else if (0.0..FRAC_PI_2).contains(&ang) {
            Some(PAD_BLUE)
        } else {
            Some(PAD_YELLOW)
        }
    }

    fn pad_from_dirs(d: u32) -> Option<u8> {
        if d == 0 {
            return None;
        }
        let u = d & UP != 0;
        let dn = d & DOWN != 0;
        let l = d & LEFT != 0;
        let r = d & RIGHT != 0;
        if u && l {
            Some(PAD_GREEN)
        } else if u && r {
            Some(PAD_RED)
        } else if dn && l {
            Some(PAD_YELLOW)
        } else if dn && r {
            Some(PAD_BLUE)
        } else if u {
            Some(PAD_GREEN)
        } else if r {
            Some(PAD_RED)
        } else if dn {
            Some(PAD_BLUE)
        } else {
            Some(PAD_YELLOW)
        }
    }

    fn trigger_playback_tone(&mut self, idx: usize) {
        if idx >= self.s.seq_len as usize {
            return;
        }
        let pad = (self.s.seq[idx] as usize).min(3);
        let flash = self.flash_ms();
        self.s.phase = PHASE_SHOW;
        self.s.active_pad = pad as i32;
        self.s.phase_timer_ms = flash;
        self.s.pad_timers_ms[pad] = flash;
        self.s.ring_progress[pad] = 0.01;
        let (px, py) = Self::pad_center(pad as u8);
        self.fx.burst(&mut self.s.rng, px, py, 6, 65.0, 3.0, 280, PAD_CORE[pad], 10.0);
    }

    fn press_pad(&mut self, pad: u8) -> u32 {
        if self.s.broken != 0 || self.s.phase != PHASE_PLAY || pad >= 4 {
            return 0;
        }
        let (cx, cy) = Self::pad_coords(pad);
        self.s.cur_x = cx;
        self.s.cur_y = cy;

        let idx = self.s.input_idx as usize;
        if idx >= self.s.seq_len as usize {
            return 0;
        }
        let expected = self.s.seq[idx];
        let (px, py) = Self::pad_center(pad);

        if pad != expected {
            self.s.broken = 1;
            self.s.won = 0;
            self.s.phase = PHASE_OVER;
            self.s.active_pad = -1;
            self.s.wrong_pad = pad as i32;
            self.s.expected_pad = expected as i32;
            self.s.error_timer_ms = 1400;
            self.s.pad_timers_ms[expected as usize] = 1400;
            self.s.ring_progress[expected as usize] = 0.01;
            self.s.best = self.s.best.max(self.s.score);
            self.s.gameover_emitted = 1;

            self.shake.trigger(8.0, 420);
            self.fx.burst(&mut self.s.rng, px, py, 18, 145.0, 4.5, 520, C_ERR_RED, 80.0);
            self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 8.0, 52.0, C_WHITE, 0.9, 360, true);
            self.popups.push("WRONG!", px, py - 10.0, 13.5, C_ERR_RED, 950);
            return wg::EV_GAMEOVER | wg::EV_LOSE;
        }

        let p_idx = pad as usize;
        let flash = if self.is_fast() { 180 } else { 250 };
        self.s.pad_timers_ms[p_idx] = flash;
        self.s.ring_progress[p_idx] = 0.01;
        self.s.tones_matched = self.s.tones_matched.saturating_add(1);
        self.s.score = self.s.score.saturating_add(10);
        self.s.best = self.s.best.max(self.s.score);

        self.fx.burst(&mut self.s.rng, px, py, 14, 115.0, 4.0, 400, PAD_CORE[p_idx], 40.0);
        self.fx.emit(px, py, 0.0, 0.0, 0.0, 0.0, 10.0, 46.0, PAD_LIT[p_idx], 0.85, 320, true);

        self.s.input_idx += 1;
        if self.s.input_idx >= self.s.seq_len {
            let cleared_round = self.s.round;
            let bonus = 50 * cleared_round;
            self.s.score = self.s.score.saturating_add(bonus);
            self.s.best = self.s.best.max(self.s.score);

            if cleared_round >= WIN_ROUND {
                self.s.won = 1;
                self.s.broken = 1;
                self.s.phase = PHASE_OVER;
                self.s.gameover_emitted = 1;
                for i in 0..4 {
                    let (qx, qy) = Self::pad_center(i as u8);
                    self.fx.burst(&mut self.s.rng, qx, qy, 16, 140.0, 4.5, 650, PAD_LIT[i], 30.0);
                }
                self.fx.emit(CX, CY, 0.0, 0.0, 0.0, 0.0, R_HUB, R_CASE + 24.0, C_GOLD, 0.9, 550, true);
                let msg = format!("PERFECT 32! +{}", bonus);
                self.popups.push(&msg, CX, CY - 62.0, 14.0, C_GOLD, 1200);
                return wg::EV_WIN | wg::EV_GAMEOVER;
            }

            let msg = format!("ROUND {}! +{}", cleared_round, bonus);
            self.popups.push(&msg, CX, CY - 58.0, 12.0, C_GOLD, 900);
            self.fx.emit(CX, CY, 0.0, 0.0, 0.0, 0.0, R_HUB, R_CASE + 18.0, C_GOLD, 0.78, 450, true);

            let next_pad = self.s.rng.below(4) as u8;
            let len = self.s.seq_len as usize;
            if len < MAX_SEQ {
                self.s.seq[len] = next_pad;
                self.s.seq_len += 1;
                self.s.round += 1;
            }
            self.s.input_idx = 0;
            self.s.playback_idx = 0;
            self.s.phase = PHASE_LEAD;
            self.s.phase_timer_ms = self.lead_ms(false);
            return wg::EV_BLIP | wg::EV_LEVEL;
        }

        self.popups.push("+10", px, py - 12.0, 10.5, PAD_CORE[p_idx], 480);
        wg::EV_BLIP
    }

    fn restart_run(&mut self) {
        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
        self.start(next_seed);
    }

    fn pad_lit_amount(&self, pad: usize) -> f32 {
        let t_ms = self.s.pad_timers_ms[pad];
        if t_ms <= 0 {
            return 0.0;
        }
        let max_ms = if self.s.broken != 0 && self.s.expected_pad == pad as i32 {
            1400.0
        } else {
            self.flash_ms().max(180) as f32
        };
        (t_ms as f32 / max_ms).clamp(0.0, 1.0)
    }

    fn draw_console_shell(s: &mut Screen) {
        // Outer drop shadow & anodized console shell
        s.disc_grad(CX, CY + 10.0, R_CASE + 18.0, hex(0x000000), hex(0x000000), 0.72, 0.0);
        s.disc(CX, CY, R_CASE, C_CASE_DARK, 1.0);
        s.ring(CX, CY, R_CASE, 2.5, C_CASE_RIM, 0.8);
        s.disc(CX, CY, R_CASE - 6.0, C_CASE_MID, 1.0);
        s.ring(CX, CY, R_CASE - 6.5, 1.2, hex(0x0a0d14), 0.9);
        s.disc(CX, CY, R_BAY, C_BAY, 1.0);
    }

    fn draw_console(&self, s: &mut Screen) {
        // Four colored quadrant wedges (clipped to each quadrant for fast rasterization)
        let focus_pad = Self::pad_at(self.s.cur_x, self.s.cur_y);
        for (idx, &(a0, a1)) in PAD_ANGLES.iter().enumerate() {
            let (ox, oy) = PAD_OFFSETS[idx];
            let qx = if ox < 0.0 { CX - R_PAD_OUT - 2.0 } else { CX };
            let qy = if oy < 0.0 { CY - R_PAD_OUT - 2.0 } else { CY };
            s.set_clip(qx, qy, R_PAD_OUT + 2.0, R_PAD_OUT + 2.0);

            let lit = self.pad_lit_amount(idx);
            let hovered = self.hover_pad == Some(idx as u8) && self.s.phase == PHASE_PLAY && self.s.broken == 0;
            let focused = focus_pad == Some(idx as u8);
            let is_expected = self.s.broken != 0 && self.s.won == 0 && self.s.expected_pad == idx as i32;
            let is_wrong = self.s.broken != 0 && self.s.won == 0 && self.s.wrong_pad == idx as i32;

            let base_col = if lit > 0.0 {
                mix(PAD_LIT[idx], PAD_INNER[idx], lit)
            } else if hovered {
                mix(PAD_INNER[idx], PAD_IDLE[idx], 0.6)
            } else {
                mix(PAD_INNER[idx], PAD_IDLE[idx], 0.45)
            };

            s.sector(CX, CY, R_PAD_OUT, a0, a1, base_col, 1.0);

            let (pcx, pcy) = Self::pad_center(idx as u8);
            if lit > 0.0 {
                let pulse = if is_expected { 0.55 + 0.45 * (self.s.pulse_phase * 5.0).sin().abs() } else { 1.0 };
                s.disc_grad(pcx, pcy, 58.0, PAD_CORE[idx], PAD_LIT[idx], 0.80 * lit * pulse, 0.0);
                s.arc(CX, CY, R_PAD_OUT - 3.5, a0 + 0.07, a1 - 0.07, 2.2, C_WHITE, 0.78 * lit * pulse);
            } else {
                let rim_alpha = if hovered { 0.68 } else { 0.30 };
                let rim_col = if hovered { PAD_CORE[idx] } else { PAD_LIT[idx] };
                s.arc(CX, CY, R_PAD_OUT - 3.5, a0 + 0.07, a1 - 0.07, 1.4, rim_col, rim_alpha);
                s.arc(CX, CY, R_PAD_OUT - 1.2, a0 + 0.06, a1 - 0.06, 0.9, PAD_IDLE[idx], 0.85);
            }

            if focused && self.s.broken == 0 {
                s.arc(CX, CY, R_PAD_OUT - 10.0, a0 + 0.14, a1 - 0.14, 1.3, C_WHITE, 0.45);
            }

            if is_wrong && self.s.error_timer_ms > 0 {
                let blink = (self.s.error_timer_ms / 130) % 2 == 0;
                if blink {
                    s.sector(CX, CY, R_PAD_OUT, a0, a1, C_ERR_RED, 0.38);
                }
                s.line(pcx - 12.0, pcy - 12.0, pcx + 12.0, pcy + 12.0, 3.0, C_WHITE, 0.95);
                s.line(pcx + 12.0, pcy - 12.0, pcx - 12.0, pcy + 12.0, 3.0, C_WHITE, 0.95);
            }
            s.no_clip();

            // Animated sound-wave arc radiating outside the wedge on flash
            let rp = self.s.ring_progress[idx];
            if rp > 0.0 {
                let wave_r = R_PAD_OUT + 6.0 + rp * 26.0;
                let wave_a = (1.0 - rp) * 0.85;
                s.arc(CX, CY, wave_r, a0 + 0.08, a1 - 0.08, 2.4 * (1.0 - 0.5 * rp), PAD_HALO[idx], wave_a);
            }
        }

        // Matte dark divider cross-bars masking wedge seams cleanly
        s.rect(CX - R_BAY, CY - DIVIDER_HALF, R_BAY * 2.0, DIVIDER_HALF * 2.0, 0.0, C_BAY, 1.0);
        s.rect(CX - DIVIDER_HALF, CY - R_BAY, DIVIDER_HALF * 2.0, R_BAY * 2.0, 0.0, C_BAY, 1.0);
        s.line(CX - R_BAY + 4.0, CY - DIVIDER_HALF, CX + R_BAY - 4.0, CY - DIVIDER_HALF, 0.6, C_CASE_RIM, 0.35);
        s.line(CX - R_BAY + 4.0, CY + DIVIDER_HALF, CX + R_BAY - 4.0, CY + DIVIDER_HALF, 0.6, C_CASE_RIM, 0.35);
        s.line(CX - DIVIDER_HALF, CY - R_BAY + 4.0, CX - DIVIDER_HALF, CY + R_BAY - 4.0, 0.6, C_CASE_RIM, 0.35);
        s.line(CX + DIVIDER_HALF, CY - R_BAY + 4.0, CX + DIVIDER_HALF, CY + R_BAY - 4.0, 0.6, C_CASE_RIM, 0.35);

        // Ambient LED bloom over active pads
        for idx in 0..4 {
            let lit = self.pad_lit_amount(idx);
            if lit > 0.05 {
                let (pcx, pcy) = Self::pad_center(idx as u8);
                s.disc_grad(pcx, pcy, 88.0, PAD_HALO[idx], PAD_HALO[idx], 0.24 * lit, 0.0);
            }
        }

        // Subtle key badges ("1".."4") inside each quadrant
        for idx in 0..4 {
            let (ox, oy) = PAD_OFFSETS[idx];
            let bx = CX + ox * 72.0;
            let by = CY + oy * 72.0;
            let lit = self.pad_lit_amount(idx);
            let bg_a = 0.48 - 0.16 * lit;
            s.disc(bx, by, 10.5, C_BAY, bg_a);
            s.ring(bx, by, 10.5, 0.8, C_WHITE, 0.25 + 0.45 * lit);
            s.text_c(Self::pad_key_label(idx as u8), bx, by, 10.0, C_WHITE, 0.82 + 0.18 * lit);
        }

        // Center metallic hub
        s.disc(CX, CY, R_HUB + 4.0, C_BAY, 1.0);
        s.disc(CX, CY, R_HUB, C_HUB_DARK, 1.0);
        s.disc_grad(CX - 6.0, CY - 8.0, R_HUB - 2.0, C_HUB_LIGHT, C_HUB_DARK, 0.9, 0.95);
        s.ring(CX, CY, R_HUB, 1.8, C_HUB_RIM, 0.85);
        s.ring(CX, CY, R_HUB - 6.0, 0.9, C_BAY, 0.9);

        // Animated progress/status ring on hub perimeter
        let seq_total = self.s.seq_len.max(1) as f32;
        let (ring_frac, ring_col) = if self.s.won != 0 {
            (1.0, C_GOLD)
        } else if self.s.broken != 0 {
            (1.0, C_ERR_RED)
        } else if self.s.phase == PHASE_PLAY {
            ((self.s.input_idx as f32 / seq_total).max(0.05), PAD_LIT[0])
        } else {
            let shown = (self.s.playback_idx as f32 + if self.s.phase == PHASE_SHOW { 0.5 } else { 0.0 }) / seq_total;
            (shown.clamp(0.05, 1.0), C_CYAN)
        };
        s.arc(CX, CY, R_HUB - 3.2, -FRAC_PI_2, -FRAC_PI_2 + ring_frac * TAU, 1.9, ring_col, 0.92);

        s.text_c("SIMON", CX, CY - 22.0, 8.5, C_SILVER, 0.92);
        let round_str = format!("{}", self.s.round);
        s.text_c(&round_str, CX, CY - 2.0, 21.0, C_WHITE, 1.0);

        let (pill_txt, pill_col) = if self.s.won != 0 {
            ("WIN!", C_GOLD)
        } else if self.s.broken != 0 {
            ("MISS", C_ERR_RED)
        } else if self.s.phase == PHASE_PLAY {
            ("PLAY", PAD_LIT[0])
        } else {
            ("WATCH", C_CYAN)
        };
        s.rect(CX - 22.0, CY + 12.0, 44.0, 14.0, 7.0, pill_col, 0.22);
        s.rect_outline(CX - 22.0, CY + 12.0, 44.0, 14.0, 7.0, 0.7, pill_col, 0.85);
        s.text_c(pill_txt, CX, CY + 19.0, 8.0, pill_col, 1.0);

        let mode_str = if self.is_fast() { "FAST" } else { "CLASSIC" };
        s.text_c(mode_str, CX, CY + 33.0, 6.8, C_MUTED, 0.95);
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let best = self.best();
        let mode_label = if self.is_fast() { "FAST" } else { "CLASSIC" };
        let mode_col = if self.is_fast() { C_GOLD } else { C_CYAN };

        // Top HUD card
        s.rect(12.0, 8.0, 424.0, 28.0, 7.0, C_HUD_BG, 0.88);
        s.rect_outline(12.0, 8.0, 424.0, 28.0, 7.0, 0.9, C_HUD_LINE, 0.9);

        let r_str = format!("ROUND {}/{}", self.s.round, WIN_ROUND);
        let s_str = format!("SCORE {}", self.s.score);
        let b_str = format!("BEST {}", best);
        let t_str = format!("TONES {}", self.s.tones_matched);
        s.text(&r_str, 22.0, 22.0, 10.5, C_WHITE, 1.0);
        s.text(&s_str, 114.0, 22.0, 10.5, C_GOLD, 1.0);
        s.text(&b_str, 198.0, 22.0, 10.5, PAD_LIT[0], 1.0);
        s.text(&t_str, 282.0, 22.0, 10.5, C_SILVER, 1.0);

        s.rect(368.0, 13.0, 58.0, 18.0, 4.0, mode_col, 0.2);
        s.rect_outline(368.0, 13.0, 58.0, 18.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 397.0, 22.0, 8.5, mode_col, 1.0);

        let row = Self::controls_row();
        row.draw(s, self.hover_icon, |_| true, HUD_RIGHT);

        // Bottom status strip
        s.rect(24.0, 373.0, 452.0, 20.0, 6.0, C_HUD_BG, 0.84);
        s.rect_outline(24.0, 373.0, 452.0, 20.0, 6.0, 0.75, C_HUD_LINE, 0.8);
        let footer = if self.s.won != 0 {
            "VICTORY! ALL 32 ROUNDS COMPLETE  •  PRESS R TO PLAY AGAIN".to_string()
        } else if self.s.broken != 0 {
            let exp = if self.s.expected_pad >= 0 { Self::pad_name(self.s.expected_pad as u8) } else { "?" };
            format!("GAME OVER — EXPECTED {}  •  PRESS R TO RETRY", exp.to_ascii_uppercase())
        } else if self.s.phase == PHASE_PLAY {
            format!(
                "YOUR TURN: STEP {}/{}  •  CLICK PADS / ARROWS / 1-4  •  R RESTART",
                (self.s.input_idx + 1).min(self.s.seq_len),
                self.s.seq_len
            )
        } else {
            format!("WATCH SIMON'S PATTERN ({} TONES)...", self.s.seq_len)
        };
        let footer_col = if self.s.broken != 0 && self.s.won == 0 {
            C_ERR_RED
        } else if self.s.won != 0 {
            C_GOLD
        } else if self.s.phase == PHASE_PLAY {
            PAD_CORE[0]
        } else {
            C_CYAN
        };
        s.text_c(&footer, CX, 383.0, 9.0, footer_col, 0.96);

        // Portrait extra header and footer panels
        if vy0 < -40.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.0, C_HUD_LINE, 0.55);
            s.text_c("SIMON SAYS", CX, -36.0, 16.0, C_GOLD, 0.96);
            s.text_c("FOLLOW THE LIGHTS & TONES", CX, -18.0, 9.5, C_SILVER, 0.9);
        }
        if vy1 > STAGE_H + 40.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.0, C_HUD_LINE, 0.55);
            s.rect(24.0, STAGE_H + 22.0, STAGE_W - 48.0, 52.0, 8.0, C_HUD_BG, 0.86);
            s.rect_outline(24.0, STAGE_H + 22.0, STAGE_W - 48.0, 52.0, 8.0, 0.9, C_HUD_LINE, 0.85);
            let clk = format!("TIME {}", wg::clock(self.s.elapsed_ms));
            s.text("TAP COLORED SECTORS OR PRESS 1-4", 40.0, STAGE_H + 39.0, 10.0, C_WHITE, 0.95);
            s.text(&clk, 40.0, STAGE_H + 58.0, 9.5, C_GOLD, 0.95);
            s.text_r(mode_label, STAGE_W - 40.0, STAGE_H + 58.0, 9.5, mode_col, 0.95);
        }
    }
}

impl Game for SimonSays {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = SimonSays {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hover_icon: None,
            hover_pad: None,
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
        let mut rng = Rng::new(seed);
        let first_pad = rng.below(4) as u8;
        let mut seq = [0u8; MAX_SEQ];
        seq[0] = first_pad;
        let lead = if opt[0] == 1 { 110 } else { 200 };
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng,
            best,
            seq,
            phase: PHASE_LEAD,
            phase_timer_ms: lead,
            ..Save::default()
        };
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_pad = None;
    }

    fn update(&mut self, input: &Input) -> u32 {
        let mut events = self.s.pending_events;
        self.s.pending_events = 0;

        if input.dt <= 0 {
            return events;
        }
        let dt = input.dt;

        self.fx.tick(dt);
        self.popups.tick(dt);
        self.shake.tick(dt);
        self.s.pulse_phase = (self.s.pulse_phase + dt as f32 * 0.0032) % TAU;

        for t in &mut self.s.pad_timers_ms {
            if *t > 0 {
                *t = (*t - dt).max(0);
            }
        }
        for rp in &mut self.s.ring_progress {
            if *rp > 0.0 {
                *rp += dt as f32 / 420.0;
                if *rp >= 1.0 {
                    *rp = 0.0;
                }
            }
        }
        if self.s.error_timer_ms > 0 {
            self.s.error_timer_ms = (self.s.error_timer_ms - dt).max(0);
        }

        if self.s.broken != 0 {
            if self.s.gameover_emitted == 0 {
                self.s.gameover_emitted = 1;
                events |= wg::EV_GAMEOVER | if self.s.won != 0 { wg::EV_WIN } else { wg::EV_LOSE };
            }
            return events;
        }

        self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt);

        match self.s.phase {
            PHASE_LEAD => {
                self.s.phase_timer_ms -= dt;
                if self.s.phase_timer_ms <= 0 {
                    self.s.playback_idx = 0;
                    self.trigger_playback_tone(0);
                    events |= wg::EV_BLIP;
                }
            }
            PHASE_SHOW => {
                self.s.phase_timer_ms -= dt;
                if self.s.phase_timer_ms <= 0 {
                    self.s.active_pad = -1;
                    self.s.playback_idx += 1;
                    if self.s.playback_idx >= self.s.seq_len {
                        self.s.phase = PHASE_PLAY;
                        self.s.input_idx = 0;
                        self.s.phase_timer_ms = 0;
                    } else {
                        self.s.phase = PHASE_GAP;
                        self.s.phase_timer_ms = self.gap_ms();
                    }
                }
            }
            PHASE_GAP => {
                self.s.phase_timer_ms -= dt;
                if self.s.phase_timer_ms <= 0 {
                    let idx = self.s.playback_idx as usize;
                    self.trigger_playback_tone(idx);
                    events |= wg::EV_BLIP;
                }
            }
            PHASE_PLAY => {
                if let Some(pad) = Self::pad_from_dirs(input.pressed & DIRS) {
                    events |= self.press_pad(pad);
                }
            }
            _ => {}
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };
        self.hover_pad = if p.inside && self.hover_icon.is_none() { Self::pad_from_pointer(p.x, p.y) } else { None };

        if p.pressed & M_LEFT != 0 {
            if Self::controls_row().hit(p.x, p.y) == Some(Icon::Restart) {
                self.restart_run();
                return wg::EV_BLIP;
            }
            if let Some(pad) = Self::pad_from_pointer(p.x, p.y) {
                return self.press_pad(pad);
            }
        }
        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart_run();
            self.s.pending_events |= wg::EV_BLIP;
            return true;
        }
        let pad = match char::from_u32(code as u32) {
            Some('1' | 'g' | 'G') => Some(PAD_GREEN),
            Some('2') => Some(PAD_RED),
            Some('3' | 'y' | 'Y') => Some(PAD_YELLOW),
            Some('4' | 'b' | 'B') => Some(PAD_BLUE),
            _ => None,
        };
        if let Some(pad) = pad {
            let ev = self.press_pad(pad);
            self.s.pending_events |= ev;
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        let shaking = self.shake.busy();
        let bg_key = ((self.s.opt[0] as u32) + 1) | if shaking { 0x100 } else { 0 };
        s.background(bg_key, |s| {
            let (bx0, by0, bx1, by1) = s.visible();
            s.rect_grad(bx0, by0, bx1 - bx0, by1 - by0, 0.0, C_BG_TOP, C_BG_BOT, 1.0);
            s.disc_grad(CX, CY, 250.0, C_BG_MID, C_BG_BOT, 0.85, 0.0);

            // Subtle studio grid & concentric acoustic rings
            let mut gx = (bx0 / 40.0).floor() * 40.0;
            while gx <= bx1 {
                s.line(gx, by0, gx, by1, 0.35, C_BG_GRID, 0.26);
                gx += 40.0;
            }
            let mut gy = (by0 / 40.0).floor() * 40.0;
            while gy <= by1 {
                s.line(bx0, gy, bx1, gy, 0.35, C_BG_GRID, 0.24);
                gy += 40.0;
            }
            s.ring(CX, CY, 192.0, 0.8, C_BG_GRID, 0.45);
            s.ring(CX, CY, 226.0, 0.8, C_BG_GRID, 0.3);
            if !shaking {
                Self::draw_console_shell(s);
            }
        });

        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            if shaking {
                Self::draw_console_shell(s);
            }
            self.draw_console(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });

        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.broken == 0
            || self.s.error_timer_ms > 0
            || self.s.pad_timers_ms.iter().any(|&t| t > 0)
            || self.s.ring_progress.iter().any(|&r| r > 0.0)
            || self.fx.busy()
            || self.shake.busy()
            || self.popups.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_icon = match self.hover_icon {
            Some(Icon::Restart) => 1u8,
            _ => 0u8,
        };
        let hov_pad = self.hover_pad.map_or(255u8, |p| p);
        h = hash(h, &[hov_icon, hov_pad]);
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
        self.s.broken != 0
    }

    fn won(&self) -> bool {
        self.s.won != 0
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.round as i32,
            1 => self.s.tones_matched as i32,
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
            || self.s.phase > PHASE_OVER
            || self.s.broken > 1
            || self.s.won > 1
            || self.s.gameover_emitted > 1
        {
            return false;
        }
        if self.s.won == 1 && self.s.broken == 0 {
            return false;
        }
        if (self.s.broken == 0 && self.s.phase == PHASE_OVER) || (self.s.broken == 1 && self.s.phase != PHASE_OVER) {
            return false;
        }
        if self.s.seq_len == 0 || (self.s.seq_len as usize) > MAX_SEQ || self.s.round != self.s.seq_len {
            return false;
        }
        if self.s.seq[..self.s.seq_len as usize].iter().any(|&v| v >= 4) {
            return false;
        }
        if self.s.playback_idx > self.s.seq_len || self.s.input_idx > self.s.seq_len {
            return false;
        }
        if !(0..=10_000).contains(&self.s.phase_timer_ms)
            || !(-1..=3).contains(&self.s.active_pad)
            || !(-1..=3).contains(&self.s.expected_pad)
            || !(-1..=3).contains(&self.s.wrong_pad)
        {
            return false;
        }
        if self.s.pad_timers_ms.iter().any(|&t| !(0..=5_000).contains(&t)) {
            return false;
        }
        if !(0..=5_000).contains(&self.s.error_timer_ms) {
            return false;
        }
        if !(0..2).contains(&self.s.cur_x) || !(0..2).contains(&self.s.cur_y) {
            return false;
        }
        if (self.s.pending_events & !0x3f) != 0 {
            return false;
        }
        if !self.s.pulse_phase.is_finite() || self.s.pulse_phase < 0.0 || self.s.pulse_phase > TAU + 0.1 {
            return false;
        }
        if self.s.ring_progress.iter().any(|&r| !r.is_finite() || !(0.0..=1.0).contains(&r)) {
            return false;
        }
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_pad = None;
        true
    }
}

impl Board for SimonSays {
    fn grid(&self) -> Option<(i32, i32)> {
        Some((2, 2))
    }

    fn cursor(&self) -> (i32, i32) {
        (self.s.cur_x, self.s.cur_y)
    }

    fn focus(&mut self, x: i32, y: i32) {
        self.s.cur_x = x.clamp(0, 1);
        self.s.cur_y = y.clamp(0, 1);
    }

    fn rect(&self) -> (f32, f32, f32) {
        (CX - R_PAD_OUT, CY - R_PAD_OUT, R_PAD_OUT)
    }

    fn cell_box(&self, x: i32, y: i32) -> Option<(f32, f32, f32, f32)> {
        if !(0..2).contains(&x) || !(0..2).contains(&y) {
            return None;
        }
        let side = R_PAD_OUT - DIVIDER_HALF;
        let left = if x == 0 { CX - R_PAD_OUT } else { CX + DIVIDER_HALF };
        let top = if y == 0 { CY - R_PAD_OUT } else { CY + DIVIDER_HALF };
        Some((left, top, side, side))
    }

    fn cell(&self, x: i32, y: i32, out: &mut String) {
        let Some(pad) = Self::pad_at(x, y) else {
            return;
        };
        let pos = match pad {
            PAD_GREEN => "top-left",
            PAD_RED => "top-right",
            PAD_YELLOW => "bottom-left",
            _ => "bottom-right",
        };
        out.push_str(&format!("{} pad ({}, key {})", Self::pad_name(pad), pos, Self::pad_key_label(pad)));
        if self.s.pad_timers_ms[pad as usize] > 0 {
            out.push_str(", lit");
        }
    }

    fn status(&self, out: &mut String) {
        if self.s.won != 0 {
            out.push_str(&format!("Victory! Completed all {} rounds, score {}.", WIN_ROUND, self.s.score));
        } else if self.s.broken != 0 {
            let exp = if self.s.expected_pad >= 0 { Self::pad_name(self.s.expected_pad as u8) } else { "unknown" };
            out.push_str(&format!("Game over on round {}. Expected {}. Score {}.", self.s.round, exp, self.s.score));
        } else if self.s.phase == PHASE_PLAY {
            out.push_str(&format!(
                "Round {}, your turn, step {} of {}",
                self.s.round,
                (self.s.input_idx + 1).min(self.s.seq_len),
                self.s.seq_len
            ));
        } else {
            out.push_str(&format!("Round {}, watching sequence ({} tones)...", self.s.round, self.s.seq_len));
        }
    }

    fn keys(&self) -> &'static str {
        "Arrows select quadrant, Space or 1-4 presses pad, I status, R restart."
    }

    fn act(&mut self, x: i32, y: i32, a: i32, said: &mut String) -> u32 {
        let Some(pad) = Self::pad_at(x, y) else {
            return 0;
        };
        self.focus(x, y);
        if a != 0 {
            self.cell(x, y, said);
            return 0;
        }
        if self.s.broken != 0 {
            said.push_str("Run finished. Press R to restart.");
            return 0;
        }
        if self.s.phase != PHASE_PLAY {
            said.push_str("Wait, watching sequence.");
            return 0;
        }
        let expected = self.s.seq[self.s.input_idx as usize];
        let prev_round = self.s.round;
        let ev = self.press_pad(pad);
        if self.s.won != 0 {
            said.push_str(&format!("{}, round {} complete! Victory!", Self::pad_name(pad), prev_round));
        } else if self.s.broken != 0 {
            said.push_str(&format!("Wrong! Pressed {}, expected {}.", Self::pad_name(pad), Self::pad_name(expected)));
        } else if ev & wg::EV_LEVEL != 0 {
            said.push_str(&format!(
                "{}, round {} clear! Watching round {}.",
                Self::pad_name(pad),
                prev_round,
                self.s.round
            ));
        } else {
            said.push_str(&format!("{}, step {} of {}.", Self::pad_name(pad), self.s.input_idx, self.s.seq_len));
        }
        ev
    }
}

wg::game!(SimonSays);
wg::board!(SimonSays);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn lock_wg() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn a11y_text(kind: i32, x: i32, y: i32) -> String {
        let n = wg_a11y_text(kind, x, y) as usize;
        String::from_utf8(unsafe { core::slice::from_raw_parts(wg_a11y_buf(), n) }.to_vec()).unwrap()
    }

    fn advance_until_play_turn(max_frames: usize) -> usize {
        for f in 1..=max_frames {
            wg_frame(0, 16);
            let rt = WG_GAME.get();
            if rt.game.s.phase == PHASE_PLAY || rt.game.s.broken != 0 {
                return f;
            }
        }
        panic!("timed out waiting for PHASE_PLAY");
    }

    fn dir_for_pad(pad: u8) -> i32 {
        match pad {
            PAD_GREEN => wg::UP as i32,
            PAD_RED => wg::RIGHT as i32,
            PAD_YELLOW => wg::LEFT as i32,
            _ => wg::DOWN as i32,
        }
    }

    fn screen_pos_for_pad(pad: u8) -> (i32, i32) {
        let (px, py) = SimonSays::pad_center(pad);
        let s = &WG_GAME.get().screen;
        ((s.ox + px * s.k).round() as i32, (s.oy + py * s.k).round() as i32)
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
    fn init_and_classic_vs_fast_cadence() {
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
        let classic_frames = advance_until_play_turn(100);
        assert!(wg_stat(2) > 0);

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        wg_resize(800, 600);
        let fast_frames = advance_until_play_turn(100);
        assert!(
            fast_frames < classic_frames,
            "Fast ({fast_frames}) should finish Round 1 playback quicker than Classic ({classic_frames})"
        );
    }

    #[test]
    fn playback_to_player_turn_sequence_matching() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(101);
        wg_resize(800, 600);

        // Observe playback flashing pad 0 during computer turn
        let mut saw_playback_flash = false;
        let expected0 = WG_GAME.get().game.s.seq[0];
        for _ in 0..80 {
            wg_frame(0, 16);
            let rt = WG_GAME.get();
            if rt.game.s.phase == PHASE_SHOW && rt.game.s.active_pad == expected0 as i32 {
                saw_playback_flash = true;
            }
            if rt.game.s.phase == PHASE_PLAY {
                break;
            }
        }
        assert!(saw_playback_flash, "expected playback to flash initial pad");
        assert_eq!(WG_GAME.get().game.s.phase, PHASE_PLAY);

        // Match Round 1 via DIRS
        let ev1 = wg_frame(dir_for_pad(expected0), 16);
        assert_ne!(ev1 & wg::EV_BLIP as i32, 0);
        assert_ne!(ev1 & wg::EV_LEVEL as i32, 0);
        wg_frame(0, 16); // release held button
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_stat(1), 1);
        assert!(wg_score() >= 60);

        // Wait for Round 2 playback and match both tones via numeric keys '1'..'4'
        advance_until_play_turn(120);
        let s0 = WG_GAME.get().game.s.seq[0];
        let s1 = WG_GAME.get().game.s.seq[1];
        assert_eq!(wg_key((b'1' + s0) as i32), 1);
        let ev2a = wg_frame(0, 16);
        assert_eq!(ev2a, wg::EV_BLIP as i32);
        assert_eq!(wg_stat(1), 2);

        assert_eq!(wg_key((b'1' + s1) as i32), 1);
        let ev2b = wg_frame(0, 16);
        assert_ne!(ev2b & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_stat(0), 3);
        assert_eq!(wg_stat(1), 3);

        // Wait for Round 3 playback and match via pointer click
        advance_until_play_turn(160);
        for i in 0..3 {
            let p = WG_GAME.get().game.s.seq[i];
            let (mx, my) = screen_pos_for_pad(p);
            wg_mouse(mx, my, 1);
            let ev = wg_frame(0, 16);
            wg_mouse(mx, my, 0);
            assert_ne!(ev & wg::EV_BLIP as i32, 0);
            if i == 2 {
                assert_ne!(ev & wg::EV_LEVEL as i32, 0);
            }
        }
        assert_eq!(wg_stat(0), 4);
        assert_eq!(wg_stat(1), 6);
    }

    #[test]
    fn wrong_press_emits_gameover_and_lose_only_once() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(7);
        wg_resize(800, 600);
        advance_until_play_turn(80);

        let expected = WG_GAME.get().game.s.seq[0];
        let wrong = (expected + 1) % 4;
        let ev = wg_frame(dir_for_pad(wrong), 16);
        assert_eq!(ev, (wg::EV_GAMEOVER | wg::EV_LOSE) as i32);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(WG_GAME.get().game.s.expected_pad, expected as i32);
        assert_eq!(WG_GAME.get().game.s.wrong_pad, wrong as i32);

        for _ in 0..25 {
            assert_eq!(wg_frame(0, 16), 0);
            assert_eq!(wg_over(), 1);
        }
    }

    #[test]
    fn board_a11y_exports_and_actions() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(33);
        wg_resize(800, 600);

        assert_eq!(wg_a11y_grid(), 0x20002);
        assert_eq!(wg_a11y_arrows(), 0);
        assert_eq!(wg_a11y_box(2, 0, 0), -1);
        for y in 0..2 {
            for x in 0..2 {
                assert!(wg_a11y_box(x, y, 0) >= 0);
                assert!(wg_a11y_box(x, y, 1) >= 0);
                assert!(wg_a11y_box(x, y, 2) > 50);
                assert!(wg_a11y_box(x, y, 3) > 50);
            }
        }
        assert!(a11y_text(0, 0, 0).contains("Green"));
        assert!(a11y_text(0, 1, 0).contains("Red"));
        assert!(a11y_text(0, 0, 1).contains("Yellow"));
        assert!(a11y_text(0, 1, 1).contains("Blue"));

        let watch_status = a11y_text(1, 0, 0);
        assert!(!watch_status.is_empty());
        assert!(watch_status.contains("Round 1"));
        assert!(!a11y_text(3, 0, 0).is_empty());

        advance_until_play_turn(80);
        let turn_status = a11y_text(1, 0, 0);
        assert!(turn_status.contains("your turn"), "got status: {turn_status}");

        let pad = WG_GAME.get().game.s.seq[0];
        let (cx, cy) = SimonSays::pad_coords(pad);
        let rev = wg_a11y_rev();
        wg_a11y_act(cx, cy, 0);
        assert_ne!(wg_a11y_rev(), rev);
        assert_eq!(wg_a11y_cursor(), (cy << 16) | cx);
        let said = a11y_text(2, 0, 0);
        assert!(!said.is_empty());
        assert_eq!(a11y_text(2, 0, 0), "");

        let ev = wg_frame(0, 16);
        assert_ne!(ev & wg::EV_LEVEL as i32, 0);
        assert_eq!(wg_stat(0), 2);
        assert_eq!(wg_stat(1), 1);

        wg_a11y_focus(1, 1);
        assert_eq!(wg_a11y_cursor(), (1 << 16) | 1);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(77);
        wg_resize(800, 600);
        advance_until_play_turn(100);
        let p0 = WG_GAME.get().game.s.seq[0];
        wg_frame(dir_for_pad(p0), 16);
        wg_frame(0, 16);

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { core::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_score = wg_score();
        let saved_round = wg_stat(0);
        let saved_tones = wg_stat(1);
        let saved_time = wg_stat(2);
        assert!(saved_score > 0 && saved_round == 2 && saved_tones == 1);

        // Mutate state forward, then restore
        advance_until_play_turn(140);
        assert_ne!(wg_stat(2), saved_time);

        unsafe { core::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_score(), saved_score);
        assert_eq!(wg_stat(0), saved_round);
        assert_eq!(wg_stat(1), saved_tones);
        assert_eq!(wg_stat(2), saved_time);

        // 0xFF and 0x00 corrupt saves must be rejected
        unsafe { core::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_over(), 0);
        assert_eq!(wg_stat(0), 1);

        unsafe { core::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_plus_restart_and_win() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(123);

        wg_resize(800, 600);
        for _ in 0..16 {
            wg_frame(0, 20);
        }
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 16, "landscape had only {land_colors} colors");

        wg_resize(390, 844);
        wg_frame(0, 20);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 16, "portrait had only {port_colors} colors");

        // Test Restart key 'r' and Restart icon button
        wg_resize(800, 600);
        advance_until_play_turn(80);
        let p0 = WG_GAME.get().game.s.seq[0];
        wg_frame(dir_for_pad(p0), 16);
        wg_frame(0, 16);
        assert!(wg_score() > 0);
        assert_eq!(wg_key(b'r' as i32), 1);
        let ev_rst = wg_frame(0, 16);
        assert_ne!(ev_rst & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);

        advance_until_play_turn(80);
        let p1 = WG_GAME.get().game.s.seq[0];
        wg_frame(dir_for_pad(p1), 16);
        wg_frame(0, 16);
        assert!(wg_score() > 0);
        let btn = SimonSays::controls_row()[0];
        let (rx, ry) = {
            let s = &WG_GAME.get().screen;
            ((s.ox + btn.x * s.k).round() as i32, (s.oy + btn.y * s.k).round() as i32)
        };
        wg_mouse(rx, ry, 1);
        let ev_btn = wg_frame(0, 16);
        wg_mouse(rx, ry, 0);
        assert_ne!(ev_btn & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 1);

        // Verify Round 32 win path emits EV_WIN | EV_GAMEOVER
        {
            let rt = WG_GAME.get();
            rt.game.s.round = WIN_ROUND;
            rt.game.s.seq_len = WIN_ROUND;
            rt.game.s.phase = PHASE_PLAY;
            rt.game.s.input_idx = WIN_ROUND - 1;
        }
        let last_pad = WG_GAME.get().game.s.seq[(WIN_ROUND - 1) as usize];
        let win_ev = wg_frame(dir_for_pad(last_pad), 16);
        assert_eq!(win_ev, (wg::EV_WIN | wg::EV_GAMEOVER) as i32);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
    }
}
