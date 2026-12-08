//! Cannibals & Missionaries (`river-crossing`) — native `wasmgame-wg` port decoded
//! from `Cannibals_&_Missioneries.swf` (`flash/decoded/river-crossing/meta.json`,
//! stage `450x240` @ `12` fps).
//!
//! Decoded ActionScript references and authentic rules:
//! - `DefineSprite_98/frame_1/DoAction.as`: 3 Missionaries (`rmv1..3` / `lmv1..3`) and
//!   3 Cannibals (`rkv1..3` / `lkv1..3`), 2-seat raft (`sl`, `sr`, `smlv`, `smrv`,
//!   `sklv`, `skrv`), crossing lock (`shata`, `free`).
//! - `DefineSprite_98/frame_2/DoAction_2.as`:
//!   - `mjumpcheck` / `missirjump` / `kansirjump`: clicking a character on the docked
//!     shore boards them onto an open raft seat; clicking a passenger on the raft hops
//!     them back onto the docked shore.
//!   - `yesorno` / `checkgo`: rowing requires at least 1 passenger (`sl || sr`) and
//!     flips the raft between banks (`sir = !sir`).
//!   - `checkmov` & `checkarrive`: checks both banks (counting docked raft passengers
//!     with the bank they sit at); if on either bank `missionaries > 0 && cannibals > missionaries`
//!     (`rk == 3 && rm == 1`, `rk == 3 && rm == 2`, `rk == 2 && rm == 1`), cannibals
//!     feast (`fail = true`, `"eating"` animation).
//!   - `setvis`: when all characters stand safely on the destination shore, triggers `"goal"`.
//! - `DefineSprite_641/frame_45..70` & `frame_115..140`: smooth river crossing animation
//!   with rowing oars (`zafa.gotoAndPlay("moving")`) and arrival check (`arrive()`).
//! - Classic mode (`opt[0] == 0`): 3 Missionaries & 3 Cannibals, 2-seat raft (11-trip optimal).
//! - Challenge mode (`opt[0] == 1`): 4 Missionaries & 4 Cannibals, 3-seat raft (9-trip optimal).

use core::f32::consts::{PI, TAU};
use core::fmt::Write as _;
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake};
use wg::tween;
use wg::{bytes_of, hash, hex, Board, Game, Input, Plain, Pointer, Rng, Screen, Transform};

const SAVE_VERSION: u32 = 0x5256_0001;

const STAGE_W: f32 = 450.0;
const STAGE_H: f32 = 240.0;

const MAX_CHARS: usize = 8;
const MAX_SEATS: usize = 3;
const MAX_UNDO: usize = 32;

const KIND_M: u8 = 0;
const KIND_C: u8 = 1;

const LOC_LEFT: u8 = 0;
const LOC_RIGHT: u8 = 1;
const LOC_BOAT: u8 = 2;

const BOAT_LEFT: u32 = 0;
const BOAT_RIGHT: u32 = 1;

const PHASE_PLAY: u32 = 0;
const PHASE_CROSSING: u32 = 1;
const PHASE_WON: u32 = 2;
const PHASE_OUTNUMBERED: u32 = 3;

const CROSS_MS: i32 = 760;
const HOP_MS: i32 = 220;

const HUD_RIGHT: f32 = 440.0;
const HUD_BTN_Y: f32 = 25.0;

const RIVER_X0: f32 = 130.0;
const RIVER_X1: f32 = 320.0;
const WATER_Y: f32 = 142.0;
const BOAT_Y: f32 = 179.0;

const BANK_M_Y: f32 = 146.0;
const BANK_C_Y: f32 = 200.0;

// Palette anchored to `flash/decoded/river-crossing/meta.json` & lush river vector art
const C_SKY_TOP: u32 = hex(0x4b93db);
const C_SKY_MID: u32 = hex(0x9fd7f9);
const C_SKY_HORIZON: u32 = hex(0xfff7bb);
const C_SUN: u32 = hex(0xffea61);
const C_SUN_GLOW: u32 = hex(0xfff7bb);
const C_CLOUD: u32 = hex(0xffffff);
const C_MTN_FAR: u32 = hex(0x6d99bc);
const C_MTN_NEAR: u32 = hex(0x457c66);
const C_MTN_SNOW: u32 = hex(0xeff7ff);
const C_GRASS_TOP: u32 = hex(0x52c459);
const C_GRASS_MID: u32 = hex(0x2f8f41);
const C_GRASS_DARK: u32 = hex(0x006633);
const C_EARTH: u32 = hex(0x663300);
const C_EARTH_LIGHT: u32 = hex(0x8d5220);
const C_WATER_TOP: u32 = hex(0x2d9ae0);
const C_WATER_MID: u32 = hex(0x1869a8);
const C_WATER_DEEP: u32 = hex(0x0a3463);
const C_RIPPLE: u32 = hex(0xb8ecff);
const C_WOOD_LIGHT: u32 = hex(0xc57a00);
const C_WOOD_MID: u32 = hex(0x8d7100);
const C_WOOD_DARK: u32 = hex(0x5a3008);
const C_ROPE: u32 = hex(0xe8cd78);

// Characters
const C_MIS_ROBE: u32 = hex(0xfff7bb);
const C_MIS_ROBE_SHADE: u32 = hex(0xdfd08a);
const C_MIS_SASH: u32 = hex(0x663300);
const C_MIS_SKIN: u32 = hex(0xffd2b3);
const C_MIS_HAIR: u32 = hex(0x523117);
const C_CAN_SKIN: u32 = hex(0xc6783b);
const C_CAN_SKIN_SHADE: u32 = hex(0x9c5522);
const C_CAN_SKIRT: u32 = hex(0x239445);
const C_CAN_SKIRT_HL: u32 = hex(0x4ee06a);
const C_CAN_BAND: u32 = hex(0xee2d00);
const C_CAN_FEATHER: u32 = hex(0xffff00);
const C_WHITE: u32 = hex(0xffffff);
const C_BLACK: u32 = hex(0x141821);
const C_GOLD: u32 = hex(0xffd166);
const C_ORANGE: u32 = hex(0xff8c24);
const C_RED: u32 = hex(0xee2d00);
const C_EMERALD: u32 = hex(0x00e86b);
const C_HUD_BG: u32 = hex(0x0e1c2f);
const C_HUD_BORDER: u32 = hex(0x4b7aa8);
const C_FOCUS: u32 = hex(0xffdf59);

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct UndoEntry {
    pub loc: [u8; MAX_CHARS],
    pub seat: [u8; MAX_CHARS],
    pub boat_side: u8,
    pub _pad: u8,
    pub trips: u16,
}
unsafe impl Plain for UndoEntry {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Save {
    pub version: u32,
    pub opt: [i32; 1],
    pub rng: Rng,
    pub best: u32,
    pub best_trips_classic: u32,
    pub best_trips_challenge: u32,
    pub trips: u32,
    pub elapsed_ms: i32,
    pub phase: u32,
    pub boat_side: u32,
    pub cross_from: u32,
    pub cross_ms: i32,
    pub boat_t: f32,
    pub outnumbered_side: u32,
    pub gameover_emitted: u32,
    pub cursor_x: i32,
    pub cursor_y: i32,
    pub undo_len: u32,
    pub char_loc: [u8; MAX_CHARS],
    pub char_seat: [u8; MAX_CHARS],
    pub undo: [UndoEntry; MAX_UNDO],
}
unsafe impl Plain for Save {}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            opt: [0; 1],
            rng: Rng::new(1),
            best: 0,
            best_trips_classic: 0,
            best_trips_challenge: 0,
            trips: 0,
            elapsed_ms: 0,
            phase: PHASE_PLAY,
            boat_side: BOAT_LEFT,
            cross_from: BOAT_LEFT,
            cross_ms: 0,
            boat_t: 0.0,
            outnumbered_side: 0,
            gameover_emitted: 0,
            cursor_x: 0,
            cursor_y: 0,
            undo_len: 0,
            char_loc: [LOC_LEFT; MAX_CHARS],
            char_seat: [0; MAX_CHARS],
            undo: [UndoEntry::default(); MAX_UNDO],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct HopAnim {
    from_x: f32,
    from_y: f32,
    rem_ms: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverTarget {
    Char(usize),
    Seat(usize),
    BoatHull,
}

pub struct RiverCrossing {
    s: Save,
    fx: Particles<96>,
    popups: Popups<6>,
    shake: Shake,
    hops: [HopAnim; MAX_CHARS],
    water_phase: f32,
    cloud_phase: f32,
    blink_timer: f32,
    feast_phase: f32,
    hover_icon: Option<Icon>,
    hover_target: Option<HoverTarget>,
}

impl Default for RiverCrossing {
    fn default() -> Self {
        Self::new()
    }
}

impl RiverCrossing {
    fn controls_row() -> controls::Row {
        controls::row(&[Icon::Go, Icon::Undo, Icon::Restart], HUD_RIGHT, HUD_BTN_Y)
    }

    fn per_side(&self) -> usize {
        if self.s.opt[0] == 1 {
            4
        } else {
            3
        }
    }

    fn total_chars(&self) -> usize {
        self.per_side() * 2
    }

    fn boat_cap(&self) -> usize {
        if self.s.opt[0] == 1 {
            3
        } else {
            2
        }
    }

    fn optimal_par(&self) -> u32 {
        if self.s.opt[0] == 1 {
            9
        } else {
            11
        }
    }

    fn char_kind(&self, idx: usize) -> u8 {
        if idx < self.per_side() {
            KIND_M
        } else {
            KIND_C
        }
    }

    fn char_slot_in_kind(&self, idx: usize) -> usize {
        let n = self.per_side();
        if idx < n {
            idx
        } else {
            idx - n
        }
    }

    fn dock_x(&self, side: u32) -> f32 {
        let cap = self.boat_cap();
        match (cap, side) {
            (2, BOAT_LEFT) => 172.0,
            (2, _) => 278.0,
            (_, BOAT_LEFT) => 180.0,
            (_, _) => 270.0,
        }
    }

    fn boat_half_w(&self) -> f32 {
        if self.boat_cap() == 3 {
            45.0
        } else {
            36.0
        }
    }

    fn seat_dx(&self, seat: usize) -> f32 {
        if self.boat_cap() == 3 {
            match seat {
                0 => -26.0,
                1 => 0.0,
                _ => 26.0,
            }
        } else if seat == 0 {
            -16.0
        } else {
            16.0
        }
    }

    fn current_boat_x(&self) -> f32 {
        let x0 = self.dock_x(BOAT_LEFT);
        let x1 = self.dock_x(BOAT_RIGHT);
        let eased = tween::in_out_cubic(self.s.boat_t);
        tween::lerp(x0, x1, eased)
    }

    fn bank_char_pos(&self, idx: usize, side: u8) -> (f32, f32) {
        let n = self.per_side();
        let slot = self.char_slot_in_kind(idx);
        let y = if self.char_kind(idx) == KIND_M { BANK_M_Y } else { BANK_C_Y };
        let x = if side == LOC_LEFT {
            if n == 4 {
                22.0 + slot as f32 * 27.0
            } else {
                28.0 + slot as f32 * 32.0
            }
        } else if n == 4 {
            346.0 + slot as f32 * 27.0
        } else {
            358.0 + slot as f32 * 32.0
        };
        (x, y)
    }

    fn seat_char_pos(&self, seat: usize, boat_x: f32) -> (f32, f32) {
        (boat_x + self.seat_dx(seat), BOAT_Y - 11.0)
    }

    fn char_logical_pos(&self, idx: usize) -> (f32, f32) {
        match self.s.char_loc[idx] {
            LOC_LEFT => self.bank_char_pos(idx, LOC_LEFT),
            LOC_RIGHT => self.bank_char_pos(idx, LOC_RIGHT),
            _ => self.seat_char_pos(self.s.char_seat[idx] as usize, self.current_boat_x()),
        }
    }

    fn board_cols(&self) -> i32 {
        // [Left M, Left C, Seat 0, Seat 1, (Seat 2), Go/Row, Right M, Right C]
        if self.s.opt[0] == 1 {
            8
        } else {
            7
        }
    }

    fn seat_occupant(&self, seat: usize) -> Option<usize> {
        let total = self.total_chars();
        (0..total).find(|&i| self.s.char_loc[i] == LOC_BOAT && self.s.char_seat[i] as usize == seat)
    }

    fn boat_passenger_count(&self) -> usize {
        let total = self.total_chars();
        (0..total).filter(|&i| self.s.char_loc[i] == LOC_BOAT).count()
    }

    fn bank_counts(&self, include_docked_boat: bool) -> (u32, u32, u32, u32) {
        let total = self.total_chars();
        let (mut lm, mut lc, mut rm, mut rc) = (0u32, 0u32, 0u32, 0u32);
        for i in 0..total {
            let is_m = self.char_kind(i) == KIND_M;
            let side = match self.s.char_loc[i] {
                LOC_LEFT => Some(LOC_LEFT),
                LOC_RIGHT => Some(LOC_RIGHT),
                LOC_BOAT if include_docked_boat => {
                    Some(if self.s.boat_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT })
                }
                _ => None,
            };
            match (side, is_m) {
                (Some(LOC_LEFT), true) => lm += 1,
                (Some(LOC_LEFT), false) => lc += 1,
                (Some(LOC_RIGHT), true) => rm += 1,
                (Some(LOC_RIGHT), false) => rc += 1,
                _ => {}
            }
        }
        (lm, lc, rm, rc)
    }

    fn best_trips_for_mode(&self) -> u32 {
        if self.s.opt[0] == 1 {
            self.s.best_trips_challenge
        } else {
            self.s.best_trips_classic
        }
    }

    fn record_best_trips(&mut self, trips: u32) {
        if self.s.opt[0] == 1 {
            if self.s.best_trips_challenge == 0 || trips < self.s.best_trips_challenge {
                self.s.best_trips_challenge = trips;
            }
        } else if self.s.best_trips_classic == 0 || trips < self.s.best_trips_classic {
            self.s.best_trips_classic = trips;
        }
    }

    fn push_undo(&mut self) {
        let entry = UndoEntry {
            loc: self.s.char_loc,
            seat: self.s.char_seat,
            boat_side: self.s.boat_side as u8,
            _pad: 0,
            trips: self.s.trips.min(u16::MAX as u32) as u16,
        };
        let len = self.s.undo_len as usize;
        if len < MAX_UNDO {
            self.s.undo[len] = entry;
            self.s.undo_len += 1;
        } else {
            self.s.undo.copy_within(1.., 0);
            self.s.undo[MAX_UNDO - 1] = entry;
        }
    }

    fn start_hop(&mut self, idx: usize, from: (f32, f32)) {
        self.hops[idx] = HopAnim { from_x: from.0, from_y: from.1, rem_ms: HOP_MS };
    }

    fn snap_hops(&mut self) {
        for h in &mut self.hops {
            h.rem_ms = 0;
        }
    }

    fn embark_char(&mut self, idx: usize) -> (u32, &'static str) {
        if self.s.phase != PHASE_PLAY {
            return (0, "Wait for crossing to finish");
        }
        let docked = if self.s.boat_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT };
        if self.s.char_loc[idx] != docked {
            self.popups.push("BOAT ON OTHER BANK", 225.0, 74.0, 10.5, C_ORANGE, 750);
            return (wg::EV_HIT, "Boat is on the opposite bank");
        }
        let cap = self.boat_cap();
        let Some(open_seat) = (0..cap).find(|&s| self.seat_occupant(s).is_none()) else {
            self.popups.push("BOAT FULL!", self.current_boat_x(), 118.0, 11.0, C_ORANGE, 700);
            self.shake.trigger(2.0, 160);
            return (wg::EV_HIT, "Boat is full");
        };
        self.push_undo();
        let from = self.char_logical_pos(idx);
        self.s.char_loc[idx] = LOC_BOAT;
        self.s.char_seat[idx] = open_seat as u8;
        let to = self.char_logical_pos(idx);
        self.start_hop(idx, from);
        self.fx.burst(&mut self.s.rng, to.0, to.1 + 4.0, 6, 45.0, 2.2, 260, C_RIPPLE, 40.0);
        if self.char_kind(idx) == KIND_M {
            (wg::EV_BLIP, "Missionary boarded boat")
        } else {
            (wg::EV_BLIP, "Cannibal boarded boat")
        }
    }

    fn embark_group(&mut self, side: u8, kind: u8) -> (u32, &'static str) {
        if self.s.phase != PHASE_PLAY {
            return (0, "Cannot board now");
        }
        let docked = if self.s.boat_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT };
        let total = self.total_chars();
        let found = (0..total).find(|&i| self.s.char_loc[i] == side && self.char_kind(i) == kind);
        let Some(idx) = found else {
            return (
                wg::EV_HIT,
                if kind == KIND_M { "No missionaries on this bank" } else { "No cannibals on this bank" },
            );
        };
        if side != docked {
            self.popups.push("BOAT ON OTHER BANK", 225.0, 74.0, 10.5, C_ORANGE, 750);
            return (wg::EV_HIT, "Boat is on the opposite bank");
        }
        self.embark_char(idx)
    }

    fn disembark_seat(&mut self, seat: usize) -> (u32, &'static str) {
        if self.s.phase != PHASE_PLAY {
            return (0, "Cannot disembark now");
        }
        let Some(idx) = self.seat_occupant(seat) else {
            return (0, "Seat is empty");
        };
        self.push_undo();
        let from = self.char_logical_pos(idx);
        let bank = if self.s.boat_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT };
        self.s.char_loc[idx] = bank;
        self.s.char_seat[idx] = 0;
        let to = self.char_logical_pos(idx);
        self.start_hop(idx, from);
        self.fx.burst(&mut self.s.rng, to.0, to.1, 6, 40.0, 2.0, 260, C_GRASS_TOP, 50.0);
        let mut ev = wg::EV_BLIP;
        if self.check_all_landed_right() {
            ev |= self.trigger_win();
        }
        if self.char_kind(idx) == KIND_M {
            (ev, "Missionary stepped ashore")
        } else {
            (ev, "Cannibal stepped ashore")
        }
    }

    fn try_row(&mut self) -> (u32, &'static str) {
        if self.s.phase != PHASE_PLAY {
            return (0, "Cannot row now");
        }
        let aboard = self.boat_passenger_count();
        if aboard == 0 {
            self.popups.push("NEED 1+ ABOARD", self.current_boat_x(), 118.0, 10.5, C_ORANGE, 780);
            self.shake.trigger(2.2, 160);
            return (wg::EV_HIT, "Need at least 1 passenger to row");
        }
        self.push_undo();
        self.snap_hops();
        self.s.cross_from = self.s.boat_side;
        self.s.boat_side = 1 - self.s.boat_side;
        self.s.phase = PHASE_CROSSING;
        self.s.cross_ms = 0;
        self.s.trips = self.s.trips.saturating_add(1);
        let bx = self.current_boat_x();
        self.fx.burst(&mut self.s.rng, bx, BOAT_Y + 4.0, 10, 58.0, 2.6, 360, C_RIPPLE, 30.0);
        if self.s.boat_side == BOAT_RIGHT {
            (wg::EV_BLIP, "Rowing across to right bank")
        } else {
            (wg::EV_BLIP, "Rowing back to left bank")
        }
    }

    fn try_undo(&mut self) -> (u32, &'static str) {
        if self.s.phase != PHASE_PLAY || self.s.undo_len == 0 {
            return (wg::EV_HIT, "Nothing to undo");
        }
        self.s.undo_len -= 1;
        let top = self.s.undo[self.s.undo_len as usize];
        self.s.char_loc = top.loc;
        self.s.char_seat = top.seat;
        self.s.boat_side = top.boat_side as u32;
        self.s.cross_from = self.s.boat_side;
        self.s.cross_ms = 0;
        self.s.boat_t = if self.s.boat_side == BOAT_RIGHT { 1.0 } else { 0.0 };
        self.s.trips = top.trips as u32;
        self.snap_hops();
        (wg::EV_BLIP, "Undid last move")
    }

    fn check_all_landed_right(&self) -> bool {
        let total = self.total_chars();
        (0..total).all(|i| self.s.char_loc[i] == LOC_RIGHT)
    }

    fn trigger_win(&mut self) -> u32 {
        self.s.phase = PHASE_WON;
        let sc = self.compute_win_score();
        self.s.best = self.s.best.max(sc);
        self.record_best_trips(self.s.trips);
        self.fx.burst(&mut self.s.rng, 385.0, 128.0, 28, 130.0, 4.0, 820, C_GOLD, 95.0);
        self.fx.burst(&mut self.s.rng, 385.0, 128.0, 22, 115.0, 3.6, 780, C_EMERALD, 85.0);
        self.fx.burst(&mut self.s.rng, 385.0, 128.0, 16, 100.0, 3.2, 720, C_WHITE, 75.0);
        self.popups.push("SAFE CROSSING!", 225.0, 74.0, 15.0, C_GOLD, 1600);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            wg::EV_GAMEOVER | wg::EV_WIN
        } else {
            0
        }
    }

    fn trigger_outnumbered(&mut self, side: u32) -> u32 {
        self.s.phase = PHASE_OUTNUMBERED;
        self.s.outnumbered_side = side;
        let fx_x = if side == BOAT_LEFT { 70.0 } else { 380.0 };
        self.fx.burst(&mut self.s.rng, fx_x, 166.0, 24, 125.0, 4.4, 700, C_RED, 85.0);
        self.fx.burst(&mut self.s.rng, fx_x, 166.0, 16, 95.0, 3.8, 620, C_ORANGE, 70.0);
        self.fx.emit(fx_x, 166.0, 0.0, 0.0, 0.0, 0.0, 4.0, 36.0, C_RED, 0.85, 360, true);
        self.shake.trigger(7.0, 480);
        self.popups.push("OUTNUMBERED!", 225.0, 72.0, 15.0, C_RED, 1600);
        if self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            wg::EV_GAMEOVER | wg::EV_LOSE
        } else {
            0
        }
    }

    fn finish_crossing(&mut self) -> u32 {
        self.s.cross_ms = 0;
        self.s.boat_t = if self.s.boat_side == BOAT_RIGHT { 1.0 } else { 0.0 };
        let bx = self.current_boat_x();
        self.fx.burst(&mut self.s.rng, bx, BOAT_Y + 4.0, 12, 55.0, 2.5, 340, C_RIPPLE, 35.0);
        self.fx.emit(bx, BOAT_Y + 5.0, 0.0, 0.0, 0.0, 0.0, 8.0, 32.0, C_RIPPLE, 0.65, 320, true);

        let (lm, lc, rm, rc) = self.bank_counts(true);
        if lm > 0 && lc > lm {
            return self.trigger_outnumbered(BOAT_LEFT);
        }
        if rm > 0 && rc > rm {
            return self.trigger_outnumbered(BOAT_RIGHT);
        }

        // If everyone is safely on the destination side (0 left behind, boat docked right),
        // hop the remaining passengers onto the destination bank to complete the crossing!
        let total = self.total_chars();
        if self.s.boat_side == BOAT_RIGHT && lm == 0 && lc == 0 {
            for idx in 0..total {
                if self.s.char_loc[idx] == LOC_BOAT {
                    let from = self.seat_char_pos(self.s.char_seat[idx] as usize, bx);
                    self.s.char_loc[idx] = LOC_RIGHT;
                    self.s.char_seat[idx] = 0;
                    self.start_hop(idx, from);
                }
            }
            return self.trigger_win();
        }

        self.s.phase = PHASE_PLAY;
        wg::EV_BLIP
    }

    fn compute_win_score(&self) -> u32 {
        let base = if self.s.opt[0] == 1 { 2100i32 } else { 2000i32 };
        (base - (self.s.trips as i32) * 100).clamp(100, 2500) as u32
    }

    fn restart(&mut self) {
        let next_seed = self.s.rng.next() ^ 0x9E37_79B9;
        self.start(next_seed);
    }

    fn slot_kind_at(&self, x: i32) -> Option<SlotKind> {
        let cap = self.boat_cap();
        let go_col = 2 + cap as i32;
        if x == 0 {
            Some(SlotKind::LeftM)
        } else if x == 1 {
            Some(SlotKind::LeftC)
        } else if x >= 2 && x < go_col {
            Some(SlotKind::Seat((x - 2) as usize))
        } else if x == go_col {
            Some(SlotKind::Go)
        } else if x == go_col + 1 {
            Some(SlotKind::RightM)
        } else if x == go_col + 2 {
            Some(SlotKind::RightC)
        } else {
            None
        }
    }

    fn char_draw_pos(&self, idx: usize) -> (f32, f32) {
        let h = self.hops[idx];
        let (tx, ty) = self.char_logical_pos(idx);
        if h.rem_ms > 0 {
            let p = 1.0 - (h.rem_ms as f32 / HOP_MS as f32).clamp(0.0, 1.0);
            let ex = tween::in_out_quad(p);
            let arc = 22.0 * 4.0 * p * (1.0 - p);
            let x = tween::lerp(h.from_x, tx, ex);
            let y = tween::lerp(h.from_y, ty, ex) - arc;
            (x, y)
        } else {
            (tx, ty)
        }
    }

    fn draw_background_scene(&self, s: &mut Screen) {
        let bg_key = (self.s.opt[0] as u32) + 1;
        s.background(bg_key, |s| {
            let (vx0, vy0, vx1, vy1) = s.visible();
            let sky_bot = WATER_Y + 6.0;
            // Sky gradient (full-bleed above)
            s.rect_grad(vx0, vy0, vx1 - vx0, (sky_bot - vy0).max(20.0), 0.0, C_SKY_TOP, C_SKY_MID, 1.0);
            s.rect_grad(vx0, 56.0, vx1 - vx0, sky_bot - 56.0, 0.0, C_SKY_MID, C_SKY_HORIZON, 0.78);

            // Warm sun & radial halo
            s.disc_grad(225.0, 54.0, 34.0, C_SUN, C_SUN_GLOW, 0.92, 0.0);
            s.disc(225.0, 54.0, 15.0, C_SUN, 0.95);

            // Distant layered mountain peaks
            let far_mtn = [
                (vx0 - 20.0, 118.0),
                (40.0, 72.0),
                (108.0, 96.0),
                (176.0, 66.0),
                (238.0, 98.0),
                (302.0, 64.0),
                (372.0, 94.0),
                (435.0, 70.0),
                (vx1 + 20.0, 116.0),
                (vx1 + 20.0, 130.0),
                (vx0 - 20.0, 130.0),
            ];
            s.fill_poly(&far_mtn, C_MTN_FAR, 0.85);
            // Snow caps on distant peaks
            s.tri((176.0, 66.0), (159.0, 76.0), (190.0, 75.0), C_MTN_SNOW, 0.72);
            s.tri((302.0, 64.0), (285.0, 74.0), (318.0, 74.0), C_MTN_SNOW, 0.72);

            let near_hills = [
                (vx0 - 20.0, 116.0),
                (26.0, 90.0),
                (94.0, 106.0),
                (152.0, 96.0),
                (225.0, 112.0),
                (295.0, 95.0),
                (365.0, 106.0),
                (422.0, 88.0),
                (vx1 + 20.0, 114.0),
                (vx1 + 20.0, 132.0),
                (vx0 - 20.0, 132.0),
            ];
            s.fill_poly(&near_hills, C_MTN_NEAR, 0.9);

            // River water base (extends below STAGE_H for portrait full-bleed)
            let water_top = 112.0;
            let water_bot = vy1.max(STAGE_H + 20.0);
            s.rect_grad(vx0, water_top, vx1 - vx0, 56.0, 0.0, C_WATER_TOP, C_WATER_MID, 1.0);
            s.rect_grad(
                vx0,
                water_top + 56.0,
                vx1 - vx0,
                (water_bot - (water_top + 56.0)).max(20.0),
                0.0,
                C_WATER_MID,
                C_WATER_DEEP,
                1.0,
            );

            // Left earthen cliff & lush grassy shore
            let left_cliff = [
                (vx0 - 10.0, 118.0),
                (128.0, 118.0),
                (136.0, 148.0),
                (128.0, 214.0),
                (120.0, water_bot),
                (vx0 - 10.0, water_bot),
            ];
            s.fill_poly(&left_cliff, C_EARTH, 1.0);
            s.rect_grad(vx0 - 10.0, 112.0, (134.0 - (vx0 - 10.0)).max(20.0), 96.0, 6.0, C_GRASS_TOP, C_GRASS_MID, 1.0);
            s.rect(vx0 - 10.0, 200.0, (134.0 - (vx0 - 10.0)).max(20.0), 14.0, 4.0, C_GRASS_DARK, 0.9);
            // Shoreline highlight
            s.line(125.0, 116.0, 131.0, 208.0, 2.2, C_EARTH_LIGHT, 0.7);

            // Right earthen cliff & lush grassy shore
            let right_cliff = [
                (322.0, 118.0),
                (vx1 + 10.0, 118.0),
                (vx1 + 10.0, water_bot),
                (330.0, water_bot),
                (322.0, 214.0),
                (314.0, 148.0),
            ];
            s.fill_poly(&right_cliff, C_EARTH, 1.0);
            s.rect_grad(316.0, 112.0, (vx1 + 10.0 - 316.0).max(20.0), 96.0, 6.0, C_GRASS_TOP, C_GRASS_MID, 1.0);
            s.rect(316.0, 200.0, (vx1 + 10.0 - 316.0).max(20.0), 14.0, 4.0, C_GRASS_DARK, 0.9);
            s.line(325.0, 116.0, 319.0, 208.0, 2.2, C_EARTH_LIGHT, 0.7);

            // Trees / foliage silhouettes on far edges
            for &(tx, ty, r) in &[(14.0, 102.0, 16.0), (42.0, 105.0, 13.0), (434.0, 102.0, 16.0), (406.0, 106.0, 12.0)]
            {
                s.rect(tx - 2.5, ty, 5.0, 16.0, 1.0, C_WOOD_DARK, 1.0);
                s.disc(tx, ty - 2.0, r, C_GRASS_DARK, 1.0);
                s.disc(tx - 3.0, ty - 5.0, r * 0.72, C_GRASS_TOP, 0.85);
            }

            // Wooden destination flag on Right Bank
            s.line(426.0, 118.0, 426.0, 84.0, 1.8, C_WOOD_DARK, 1.0);
            s.tri((426.0, 85.0), (443.0, 91.0), (426.0, 97.0), C_GOLD, 1.0);
            s.disc(426.0, 83.5, 2.2, C_GOLD, 1.0);

            // Wooden docks / piers on both banks
            for &px in &[118.0f32, 314.0f32] {
                s.rect(px, 168.0, 18.0, 16.0, 2.0, C_WOOD_DARK, 1.0);
                s.rect(px + 1.0, 169.0, 16.0, 13.0, 1.5, C_WOOD_LIGHT, 0.95);
                for k in 0..3 {
                    let y = 171.5 + k as f32 * 4.2;
                    s.line(px + 2.0, y, px + 16.0, y, 0.6, C_WOOD_DARK, 0.7);
                }
            }
            // Bollard posts
            s.rect(128.0, 162.0, 4.5, 9.0, 1.2, C_WOOD_DARK, 1.0);
            s.rect(317.5, 162.0, 4.5, 9.0, 1.2, C_WOOD_DARK, 1.0);

            // Grass tufts & bank zone mats
            for &(gx, gy) in &[
                (26.0, 134.0),
                (74.0, 128.0),
                (108.0, 152.0),
                (48.0, 186.0),
                (342.0, 130.0),
                (394.0, 136.0),
                (348.0, 192.0),
                (412.0, 184.0),
            ] {
                s.line(gx, gy, gx - 3.0, gy - 5.0, 0.9, C_GRASS_DARK, 0.75);
                s.line(gx, gy, gx + 2.5, gy - 5.5, 0.9, C_GRASS_TOP, 0.8);
            }
        });
    }

    fn draw_clouds_and_water(&self, s: &mut Screen) {
        let (vx0, _, vx1, _) = s.visible();
        // Gentle drifting clouds
        let span = (vx1 - vx0 + 160.0).max(600.0);
        for &(base_x, y, scale) in &[(60.0f32, 34.0f32, 1.0f32), (210.0, 26.0, 0.82), (370.0, 40.0, 1.08)] {
            let cx = vx0 - 60.0 + (base_x + self.cloud_phase * 8.5).rem_euclid(span);
            s.disc(cx, y, 11.0 * scale, C_CLOUD, 0.78);
            s.disc(cx - 10.0 * scale, y + 3.0 * scale, 8.5 * scale, C_CLOUD, 0.74);
            s.disc(cx + 11.0 * scale, y + 3.0 * scale, 9.0 * scale, C_CLOUD, 0.74);
        }

        // Shimmering river current streaks
        for i in 0..7 {
            let fi = i as f32;
            let y = 126.0 + fi * 16.5;
            let shift = (self.water_phase * (14.0 + fi * 2.5) + fi * 29.0) % 48.0;
            let x0 = RIVER_X0 + 14.0 + ((i * 37) % 70) as f32 + (shift - 24.0) * 0.45;
            let len = 26.0 + (i % 3) as f32 * 12.0;
            let x1 = (x0 + len).min(RIVER_X1 - 12.0);
            if x1 > x0 + 6.0 {
                let wave = (self.water_phase * 2.2 + fi).sin() * 1.4;
                s.quad_bezier((x0, y), ((x0 + x1) * 0.5, y + wave), (x1, y), 1.1, C_RIPPLE, 0.36);
            }
        }
    }

    fn draw_boat(&self, s: &mut Screen) {
        let bx = self.current_boat_x();
        let bob = (self.water_phase * 2.6).sin() * 1.3;
        let tilt = if self.s.phase == PHASE_CROSSING {
            let p = self.s.boat_t;
            let dir = if self.s.boat_side == BOAT_RIGHT { 1.0 } else { -1.0 };
            dir * (p * PI).sin() * 0.045
        } else {
            0.0
        };
        let by = BOAT_Y + bob;
        let hw = self.boat_half_w();

        // Water reflection & hull wake
        s.ellipse(bx, by + 11.0, hw * 0.96, 5.2, C_WATER_DEEP, 0.45);
        let rip_w = hw + 6.0 + (self.water_phase * 3.0).sin() * 2.5;
        s.quad_bezier((bx - rip_w, by + 8.5), (bx, by + 12.0), (bx + rip_w, by + 8.5), 1.0, C_RIPPLE, 0.55);

        let xf = Transform::trs(bx, by, tilt, 1.0, 1.0);

        // Wooden raft hull (logs + curved prow ends + deck planks)
        let hull = [(-hw - 7.0, -5.0), (hw + 7.0, -5.0), (hw + 1.0, 8.0), (-hw - 1.0, 8.0)];
        s.fill_poly_xf(&hull, &xf, C_WOOD_DARK, 1.0);
        let deck = [(-hw - 4.5, -5.0), (hw + 4.5, -5.0), (hw + 1.5, 2.5), (-hw - 1.5, 2.5)];
        s.fill_poly_xf(&deck, &xf, C_WOOD_LIGHT, 1.0);
        let trim = [(-hw - 2.0, 2.5), (hw + 2.0, 2.5), (hw, 7.2), (-hw, 7.2)];
        s.fill_poly_xf(&trim, &xf, C_WOOD_MID, 1.0);

        // Rope lashings across raft logs
        for &rx in &[-hw * 0.65, 0.0, hw * 0.65] {
            let (a, b) = (xf.apply(rx, -5.0), xf.apply(rx, 7.2));
            s.line(a.0, a.1, b.0, b.1, 1.3, C_ROPE, 0.9);
        }

        // Boat seat markers (hovered/focused highlight)
        let cap = self.boat_cap();
        let active_cursor_kind = self.slot_kind_at(self.s.cursor_x);
        for seat in 0..cap {
            let dx = self.seat_dx(seat);
            let (sx, sy) = xf.apply(dx, -6.5);
            let focused = active_cursor_kind == Some(SlotKind::Seat(seat));
            let hovered = self.hover_target == Some(HoverTarget::Seat(seat));
            let occupied = self.seat_occupant(seat).is_some();
            if focused || hovered {
                s.rect_outline(sx - 12.0, sy - 27.0, 24.0, 34.0, 5.0, 1.3, C_FOCUS, 0.92);
            }
            s.rect(sx - 8.5, sy - 1.5, 17.0, 3.6, 1.5, if occupied { C_ROPE } else { C_WOOD_DARK }, 0.9);
        }

        // Animated rowing oar
        let oar_ang = if self.s.phase == PHASE_CROSSING { (self.water_phase * 14.0).sin() * 0.55 } else { 0.22 };
        let oar_pivot = xf.apply(0.0, -3.5);
        let oar_tip = (oar_pivot.0 + oar_ang.sin() * 14.0, oar_pivot.1 + oar_ang.cos() * 17.0);
        s.line(oar_pivot.0, oar_pivot.1, oar_tip.0, oar_tip.1, 1.4, C_WOOD_DARK, 1.0);
        s.disc(oar_tip.0, oar_tip.1, 3.4, C_ROPE, 0.95);

        // Subtle "ROW" pill on raft when passengers aboard & ready
        let aboard = self.boat_passenger_count();
        if aboard > 0 && self.s.phase == PHASE_PLAY {
            let dir_arrow = if self.s.boat_side == BOAT_LEFT { "ROW ->" } else { "<- ROW" };
            let hover_hull = self.hover_target == Some(HoverTarget::BoatHull);
            let pill_c = if hover_hull { C_GOLD } else { C_HUD_BG };
            let text_c = if hover_hull { C_BLACK } else { C_GOLD };
            s.rect(bx - 21.0, by + 13.0, 42.0, 13.0, 4.0, pill_c, 0.88);
            s.rect_outline(bx - 21.0, by + 13.0, 42.0, 13.0, 4.0, 0.8, C_GOLD, 0.9);
            s.text_c(dir_arrow, bx, by + 19.5, 7.6, text_c, 1.0);
        }
    }

    fn draw_character(&self, s: &mut Screen, idx: usize) {
        let (x, y) = self.char_draw_pos(idx);
        let kind = self.char_kind(idx);
        let loc = self.s.char_loc[idx];
        let is_hopping = self.hops[idx].rem_ms > 0;
        let is_crossing = loc == LOC_BOAT && self.s.phase == PHASE_CROSSING;

        // Subtle idle bob or celebration/feast leap
        let phase_off = idx as f32 * 1.1;
        let bob = if self.s.phase == PHASE_WON {
            ((self.water_phase * 5.2 + phase_off).sin().abs()) * -4.5
        } else if self.s.phase == PHASE_OUTNUMBERED && kind == KIND_C && self.char_on_outnumbered_side(idx) {
            ((self.feast_phase * 7.5 + phase_off).sin().abs()) * -5.0
        } else if !is_hopping && !is_crossing {
            (self.water_phase * 2.3 + phase_off).sin() * 0.7
        } else {
            0.0
        };
        let cy = y + bob;

        // Ground / deck shadow
        s.ellipse(x, y + 1.5, 8.5, 2.8, C_BLACK, 0.25);

        // Hover ring for clickable character
        if self.hover_target == Some(HoverTarget::Char(idx)) {
            s.rect_outline(x - 12.5, cy - 34.0, 25.0, 37.0, 6.0, 1.2, C_FOCUS, 0.95);
        }

        let blinking = ((self.blink_timer + idx as f32 * 0.41) % 3.6) < 0.14;
        let panicked = self.s.phase == PHASE_OUTNUMBERED && kind == KIND_M && self.char_on_outnumbered_side(idx);

        if kind == KIND_M {
            // Missionary: warm robe, brown sash, neat cap/hair, gentle eyes
            let robe = [(x - 6.5, cy - 17.0), (x + 6.5, cy - 17.0), (x + 8.5, cy), (x - 8.5, cy)];
            s.fill_poly(&robe, C_MIS_ROBE, 1.0);
            s.tri((x + 1.0, cy - 17.0), (x + 6.5, cy - 17.0), (x + 8.5, cy), C_MIS_ROBE_SHADE, 0.75);
            s.polyline(&robe, true, 0.65, C_MIS_SASH, 0.85);
            // Sash & collar
            s.rect(x - 6.5, cy - 9.0, 13.0, 2.4, 0.6, C_MIS_SASH, 1.0);
            s.line(x, cy - 16.5, x, cy - 10.0, 0.85, C_MIS_SASH, 0.9);
            // Head
            s.disc(x, cy - 23.0, 7.2, C_MIS_SKIN, 1.0);
            s.ring(x, cy - 23.0, 7.2, 0.65, C_MIS_SASH, 0.75);
            // Hair/hat brim
            s.arc(x, cy - 24.0, 7.0, PI, TAU, 2.4, C_MIS_HAIR, 1.0);
            s.line(x - 8.5, cy - 27.5, x + 8.5, cy - 27.5, 1.5, C_MIS_HAIR, 1.0);
            s.rect(x - 5.2, cy - 32.0, 10.4, 4.5, 2.0, C_MIS_SASH, 1.0);
            // Eyes & mouth
            if panicked {
                s.disc(x - 2.6, cy - 23.2, 1.35, C_WHITE, 1.0);
                s.disc(x + 2.6, cy - 23.2, 1.35, C_WHITE, 1.0);
                s.disc(x - 2.6, cy - 23.2, 0.65, C_BLACK, 1.0);
                s.disc(x + 2.6, cy - 23.2, 0.65, C_BLACK, 1.0);
                s.disc(x, cy - 19.6, 1.4, C_BLACK, 0.9);
            } else if blinking {
                s.line(x - 3.6, cy - 23.0, x - 1.4, cy - 23.0, 0.75, C_BLACK, 1.0);
                s.line(x + 1.4, cy - 23.0, x + 3.6, cy - 23.0, 0.75, C_BLACK, 1.0);
                s.arc(x, cy - 20.5, 2.0, 0.2, PI - 0.2, 0.65, C_MIS_SASH, 0.9);
            } else {
                s.disc(x - 2.5, cy - 23.0, 1.05, C_BLACK, 1.0);
                s.disc(x + 2.5, cy - 23.0, 1.05, C_BLACK, 1.0);
                s.arc(x, cy - 20.6, 2.1, 0.2, PI - 0.2, 0.7, C_MIS_SASH, 0.95);
            }
        } else {
            // Cannibal: bronze torso, leafy grass skirt, red headband, yellow feather
            // Legs
            s.line(x - 3.0, cy - 5.0, x - 3.2, cy, 1.4, C_CAN_SKIN_SHADE, 1.0);
            s.line(x + 3.0, cy - 5.0, x + 3.2, cy, 1.4, C_CAN_SKIN_SHADE, 1.0);
            // Torso
            let torso = [(x - 5.8, cy - 17.0), (x + 5.8, cy - 17.0), (x + 6.4, cy - 8.0), (x - 6.4, cy - 8.0)];
            s.fill_poly(&torso, C_CAN_SKIN, 1.0);
            // Grass skirt
            let skirt = [(x - 6.8, cy - 9.0), (x + 6.8, cy - 9.0), (x + 8.6, cy - 2.8), (x - 8.6, cy - 2.8)];
            s.fill_poly(&skirt, C_CAN_SKIRT, 1.0);
            for k in -2..=2 {
                let lx = x + k as f32 * 2.8;
                s.line(lx, cy - 8.8, lx * 1.0 + k as f32 * 0.4, cy - 3.0, 0.7, C_CAN_SKIRT_HL, 0.75);
            }
            // Head
            s.disc(x, cy - 23.0, 7.2, C_CAN_SKIN, 1.0);
            s.ring(x, cy - 23.0, 7.2, 0.65, C_WOOD_DARK, 0.8);
            // Feather / topknot & red headband
            s.tri((x - 1.5, cy - 30.0), (x + 2.5, cy - 36.0), (x + 3.2, cy - 29.0), C_CAN_FEATHER, 1.0);
            s.rect(x - 7.1, cy - 28.4, 14.2, 2.8, 1.0, C_CAN_BAND, 1.0);
            // Eyes & mischievous grin
            if blinking {
                s.line(x - 3.6, cy - 23.0, x - 1.4, cy - 23.0, 0.8, C_BLACK, 1.0);
                s.line(x + 1.4, cy - 23.0, x + 3.6, cy - 23.0, 0.8, C_BLACK, 1.0);
            } else {
                s.disc(x - 2.5, cy - 23.2, 1.15, C_BLACK, 1.0);
                s.disc(x + 2.5, cy - 23.2, 1.15, C_BLACK, 1.0);
                // Raised brow
                s.line(x - 4.0, cy - 25.0, x - 1.2, cy - 24.4, 0.65, C_BLACK, 0.9);
                s.line(x + 4.0, cy - 25.0, x + 1.2, cy - 24.4, 0.65, C_BLACK, 0.9);
            }
            // Wide grin with tiny white tooth
            s.arc(x, cy - 20.6, 2.8, 0.15, PI - 0.15, 0.85, C_BLACK, 0.95);
            s.tri((x - 1.2, cy - 19.6), (x - 0.2, cy - 19.6), (x - 0.7, cy - 18.0), C_WHITE, 0.95);
        }
    }

    fn char_on_outnumbered_side(&self, idx: usize) -> bool {
        let side = if self.s.outnumbered_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT };
        let boat_side = if self.s.boat_side == BOAT_LEFT { LOC_LEFT } else { LOC_RIGHT };
        self.s.char_loc[idx] == side || (self.s.char_loc[idx] == LOC_BOAT && boat_side == side)
    }

    fn draw_board_highlights(&self, s: &mut Screen) {
        if self.s.phase != PHASE_PLAY {
            return;
        }
        // Subtle focus outline on the active Board cell when cursor is on a bank group or Go
        if let Some((bx, by, bw, bh)) = self.cell_box(self.s.cursor_x, self.s.cursor_y) {
            match self.slot_kind_at(self.s.cursor_x) {
                Some(SlotKind::LeftM | SlotKind::LeftC | SlotKind::RightM | SlotKind::RightC) => {
                    s.rect_outline(bx, by, bw, bh, 7.0, 1.1, C_FOCUS, 0.65);
                }
                Some(SlotKind::Go) => {
                    s.ring(bx + bw * 0.5, by + bh * 0.5, bw * 0.5 + 2.0, 1.2, C_FOCUS, 0.85);
                }
                _ => {}
            }
        }
    }

    fn draw_hud(&self, s: &mut Screen) {
        let (vx0, vy0, vx1, vy1) = s.visible();
        let best = self.best_trips_for_mode();
        let par = self.optimal_par();
        let mode_label = if self.s.opt[0] == 1 { "4v4 CHAL" } else { "3v3 CLSC" };
        let mode_col = if self.s.opt[0] == 1 { C_ORANGE } else { C_EMERALD };

        s.rect(8.0, 8.0, 294.0, 26.0, 6.0, C_HUD_BG, 0.86);
        s.rect_outline(8.0, 8.0, 294.0, 26.0, 6.0, 0.85, C_HUD_BORDER, 0.85);

        let trips_str = format!("TRIPS {}", self.s.trips);
        let best_str = if best > 0 { format!("BEST {}", best) } else { format!("PAR {}", par) };
        let time_str = wg::clock(self.s.elapsed_ms);

        s.text(&trips_str, 16.0, 21.0, 10.8, C_WHITE, 1.0);
        s.text(&best_str, 84.0, 21.0, 10.5, C_GOLD, 1.0);
        s.text(&time_str, 152.0, 21.0, 10.5, C_RIPPLE, 0.95);

        s.rect(224.0, 12.0, 70.0, 18.0, 4.0, mode_col, 0.22);
        s.rect_outline(224.0, 12.0, 70.0, 18.0, 4.0, 0.7, mode_col, 0.85);
        s.text_c(mode_label, 259.0, 21.0, 8.8, mode_col, 1.0);

        let row = Self::controls_row();
        let can_go = self.s.phase == PHASE_PLAY && self.boat_passenger_count() > 0;
        let can_undo = self.s.phase == PHASE_PLAY && self.s.undo_len > 0;
        row.draw(
            s,
            self.hover_icon,
            |icon| match icon {
                Icon::Go => can_go,
                Icon::Undo => can_undo,
                _ => true,
            },
            HUD_RIGHT,
        );

        // Prompt strip on fresh run
        if self.s.trips == 0 && self.boat_passenger_count() == 0 && self.s.phase == PHASE_PLAY {
            s.rect(68.0, 216.0, 314.0, 20.0, 5.0, C_HUD_BG, 0.84);
            s.rect_outline(68.0, 216.0, 314.0, 20.0, 5.0, 0.75, C_HUD_BORDER, 0.8);
            let msg = if self.s.opt[0] == 1 {
                "BOARD 1-3 ON RAFT, THEN CLICK BOAT OR GO  |  KEEP M >= C"
            } else {
                "BOARD 1-2 ON RAFT, THEN CLICK BOAT OR GO  |  KEEP M >= C"
            };
            s.text_c(msg, 225.0, 226.0, 8.2, C_WHITE, 0.96);
        } else if self.s.phase == PHASE_WON {
            s.rect(112.0, 44.0, 226.0, 28.0, 6.0, C_HUD_BG, 0.88);
            s.rect_outline(112.0, 44.0, 226.0, 28.0, 6.0, 1.0, C_GOLD, 0.95);
            let msg = format!("SAFE CROSSING IN {} TRIPS! (SCORE {})", self.s.trips, self.score());
            s.text_c(&msg, 225.0, 58.0, 9.2, C_GOLD, 1.0);
        } else if self.s.phase == PHASE_OUTNUMBERED {
            s.rect(112.0, 44.0, 226.0, 28.0, 6.0, C_HUD_BG, 0.88);
            s.rect_outline(112.0, 44.0, 226.0, 28.0, 6.0, 1.0, C_RED, 0.95);
            s.text_c("OUTNUMBERED! PRESS R TO RETRY", 225.0, 58.0, 9.6, C_ORANGE, 1.0);
        }

        // Portrait telemetry framing when tall phone screen gives vertical margins
        if vy1 > STAGE_H + 34.0 {
            s.line(vx0, STAGE_H + 1.0, vx1, STAGE_H + 1.0, 1.2, C_RIPPLE, 0.35);
            s.rect(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 58.0, 8.0, C_HUD_BG, 0.84);
            s.rect_outline(16.0, STAGE_H + 18.0, STAGE_W - 32.0, 58.0, 8.0, 0.9, C_HUD_BORDER, 0.8);
            let mut status_buf = String::new();
            self.status(&mut status_buf);
            s.text_c(&status_buf, STAGE_W * 0.5, STAGE_H + 35.0, 9.2, C_WHITE, 0.98);
            s.text_c(
                "TAP CHARACTERS TO BOARD / TAP BOAT OR PLAY TO ROW",
                STAGE_W * 0.5,
                STAGE_H + 54.0,
                8.2,
                C_GOLD,
                0.95,
            );
        }
        if vy0 < -34.0 {
            s.line(vx0, -1.0, vx1, -1.0, 1.2, C_GOLD, 0.35);
            s.text_c("CANNIBALS & MISSIONARIES", STAGE_W * 0.5, -20.0, 13.5, C_HUD_BG, 0.9);
            s.text_c("CANNIBALS & MISSIONARIES", STAGE_W * 0.5 - 0.8, -21.0, 13.5, C_GOLD, 0.95);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotKind {
    LeftM,
    LeftC,
    Seat(usize),
    Go,
    RightM,
    RightC,
}

impl Game for RiverCrossing {
    type Save = Save;
    const PLAN: (f32, f32) = (STAGE_W, STAGE_H);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        let mut g = Self {
            s: Save::default(),
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            hops: [HopAnim::default(); MAX_CHARS],
            water_phase: 0.0,
            cloud_phase: 0.0,
            blink_timer: 0.0,
            feast_phase: 0.0,
            hover_icon: None,
            hover_target: None,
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
        let best_c = self.s.best_trips_classic;
        let best_ch = self.s.best_trips_challenge;
        self.s = Save {
            version: SAVE_VERSION,
            opt,
            rng: Rng::new(seed),
            best,
            best_trips_classic: best_c,
            best_trips_challenge: best_ch,
            ..Save::default()
        };
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hops = [HopAnim::default(); MAX_CHARS];
        self.water_phase = 0.0;
        self.cloud_phase = 0.0;
        self.blink_timer = 0.0;
        self.feast_phase = 0.0;
        self.hover_icon = None;
        self.hover_target = None;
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
        self.water_phase = (self.water_phase + dt_s * 1.4) % TAU;
        self.cloud_phase += dt_s;
        self.blink_timer = (self.blink_timer + dt_s) % 36.0;
        self.feast_phase = (self.feast_phase + dt_s * 1.2) % TAU;

        for h in &mut self.hops {
            if h.rem_ms > 0 {
                h.rem_ms = (h.rem_ms - dt_ms).max(0);
            }
        }

        let mut events = 0u32;

        if !self.over() {
            self.s.elapsed_ms = self.s.elapsed_ms.saturating_add(dt_ms);
        }

        // Advance boat crossing tween
        if self.s.phase == PHASE_CROSSING {
            self.s.cross_ms = self.s.cross_ms.saturating_add(dt_ms);
            let p = (self.s.cross_ms as f32 / CROSS_MS as f32).clamp(0.0, 1.0);
            self.s.boat_t = if self.s.boat_side == BOAT_RIGHT { p } else { 1.0 - p };
            if self.s.cross_ms >= CROSS_MS {
                events |= self.finish_crossing();
            }
            return events;
        }

        // Handle direct pad inputs if not intercepted by board.ts
        if self.s.phase == PHASE_PLAY {
            let cols = self.board_cols();
            if input.pressed & wg::LEFT != 0 {
                self.s.cursor_x = (self.s.cursor_x - 1).rem_euclid(cols);
            }
            if input.pressed & wg::RIGHT != 0 {
                self.s.cursor_x = (self.s.cursor_x + 1).rem_euclid(cols);
            }
            if input.pressed & wg::A != 0 {
                let mut said = String::new();
                events |= self.act(self.s.cursor_x, self.s.cursor_y, 0, &mut said);
            }
            if input.pressed & wg::B != 0 {
                let (ev, _) = self.try_undo();
                events |= ev;
            }
        }

        // Safety net if terminal state entered without emitting gameover yet
        if self.over() && self.s.gameover_emitted == 0 {
            self.s.gameover_emitted = 1;
            events |= wg::EV_GAMEOVER | if self.won() { wg::EV_WIN } else { wg::EV_LOSE };
        }

        events
    }

    fn pointer(&mut self, p: &Pointer) -> u32 {
        self.hover_icon = if p.inside { Self::controls_row().hit(p.x, p.y) } else { None };

        self.hover_target = None;
        if p.inside && self.hover_icon.is_none() && self.s.phase == PHASE_PLAY {
            let cap = self.boat_cap();
            let bx = self.current_boat_x();
            // Check occupied boat seats first
            for seat in 0..cap {
                if let Some(idx) = self.seat_occupant(seat) {
                    let (sx, sy) = self.seat_char_pos(seat, bx);
                    if (p.x - sx).abs() <= 12.5 && p.y >= sy - 35.0 && p.y <= sy + 6.0 {
                        self.hover_target = Some(HoverTarget::Char(idx));
                        break;
                    }
                }
            }
            // Check shore characters
            if self.hover_target.is_none() {
                let total = self.total_chars();
                for idx in 0..total {
                    if self.s.char_loc[idx] != LOC_BOAT {
                        let (cx, cy) = self.char_logical_pos(idx);
                        if (p.x - cx).abs() <= 13.0 && p.y >= cy - 35.0 && p.y <= cy + 6.0 {
                            self.hover_target = Some(HoverTarget::Char(idx));
                            break;
                        }
                    }
                }
            }
            // Check empty boat seat or boat hull
            if self.hover_target.is_none() {
                let hw = self.boat_half_w();
                if (p.x - bx).abs() <= hw + 8.0 && p.y >= BOAT_Y - 32.0 && p.y <= BOAT_Y + 28.0 {
                    self.hover_target = Some(HoverTarget::BoatHull);
                }
            }
        }

        if p.pressed & wg::M_LEFT == 0 {
            return 0;
        }

        if let Some(icon) = Self::controls_row().hit(p.x, p.y) {
            return match icon {
                Icon::Restart => {
                    self.restart();
                    wg::EV_BLIP
                }
                Icon::Undo => self.try_undo().0,
                Icon::Go => {
                    let cap = self.boat_cap();
                    self.s.cursor_x = 2 + cap as i32;
                    self.try_row().0
                }
                _ => 0,
            };
        }

        if self.s.phase != PHASE_PLAY {
            return 0;
        }

        // Click on boat seat / character
        if let Some(target) = self.hover_target {
            match target {
                HoverTarget::Char(idx) => {
                    if self.s.char_loc[idx] == LOC_BOAT {
                        let seat = self.s.char_seat[idx] as usize;
                        self.s.cursor_x = 2 + seat as i32;
                        return self.disembark_seat(seat).0;
                    } else {
                        let side = self.s.char_loc[idx];
                        let kind = self.char_kind(idx);
                        let cap = self.boat_cap() as i32;
                        self.s.cursor_x = match (side, kind) {
                            (LOC_LEFT, KIND_M) => 0,
                            (LOC_LEFT, _) => 1,
                            (_, KIND_M) => 2 + cap + 1,
                            _ => 2 + cap + 2,
                        };
                        return self.embark_char(idx).0;
                    }
                }
                HoverTarget::BoatHull | HoverTarget::Seat(_) => {
                    let cap = self.boat_cap() as i32;
                    self.s.cursor_x = 2 + cap;
                    return self.try_row().0;
                }
            }
        }

        0
    }

    fn key(&mut self, code: i32) -> bool {
        if controls::is_restart_key(code) {
            self.restart();
            return true;
        }
        if matches!(char::from_u32(code as u32), Some('u' | 'U')) {
            self.try_undo();
            return true;
        }
        false
    }

    fn draw(&mut self, s: &mut Screen) {
        self.draw_background_scene(s);
        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            self.draw_clouds_and_water(s);

            // Draw back-rank Missionaries on banks first
            let n = self.per_side();
            for idx in 0..n {
                if self.s.char_loc[idx] != LOC_BOAT {
                    self.draw_character(s, idx);
                }
            }

            // Boat + passengers aboard
            self.draw_boat(s);
            let total = self.total_chars();
            for idx in 0..total {
                if self.s.char_loc[idx] == LOC_BOAT {
                    self.draw_character(s, idx);
                }
            }

            // Front-rank Cannibals on banks
            for idx in n..total {
                if self.s.char_loc[idx] != LOC_BOAT {
                    self.draw_character(s, idx);
                }
            }

            self.draw_board_highlights(s);
            self.fx.draw(s);
            self.popups.draw(s);
        });
        self.draw_hud(s);
    }

    fn moving(&self) -> bool {
        self.s.phase == PHASE_CROSSING
            || self.s.phase == PHASE_PLAY
            || self.s.phase == PHASE_OUTNUMBERED
            || self.hops.iter().any(|h| h.rem_ms > 0)
            || self.fx.busy()
            || self.popups.busy()
            || self.shake.busy()
    }

    fn picture(&mut self) -> u32 {
        let mut h = hash(0, bytes_of(&self.s));
        let hov_icon = match self.hover_icon {
            Some(Icon::Go) => 1u8,
            Some(Icon::Undo) => 2u8,
            Some(Icon::Restart) => 3u8,
            _ => 0u8,
        };
        let hov_t = match self.hover_target {
            Some(HoverTarget::Char(i)) => 10 + i as u8,
            Some(HoverTarget::Seat(s)) => 30 + s as u8,
            Some(HoverTarget::BoatHull) => 40,
            None => 0,
        };
        h = hash(h, &[hov_icon, hov_t]);
        h
    }

    fn score(&self) -> u32 {
        if self.s.phase == PHASE_WON {
            self.compute_win_score()
        } else {
            0
        }
    }

    fn set_best(&mut self, best: u32) {
        self.s.best = self.s.best.max(best);
    }

    fn best(&self) -> u32 {
        self.s.best.max(self.score())
    }

    fn over(&self) -> bool {
        self.s.phase == PHASE_WON || self.s.phase == PHASE_OUTNUMBERED
    }

    fn won(&self) -> bool {
        self.s.phase == PHASE_WON
    }

    fn stat(&self, i: usize) -> i32 {
        match i {
            0 => self.s.trips as i32,
            1 => {
                let bt = self.best_trips_for_mode();
                if bt > 0 {
                    bt as i32
                } else {
                    -1
                }
            }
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
            || self.s.phase > PHASE_OUTNUMBERED
            || self.s.boat_side > BOAT_RIGHT
            || self.s.cross_from > BOAT_RIGHT
            || self.s.cross_ms < 0
            || self.s.cross_ms > CROSS_MS * 2
            || !self.s.boat_t.is_finite()
            || !(0.0..=1.0).contains(&self.s.boat_t)
            || self.s.outnumbered_side > BOAT_RIGHT
            || self.s.gameover_emitted > 1
            || self.s.trips > 9999
            || self.s.best_trips_classic > 9999
            || self.s.best_trips_challenge > 9999
            || self.s.undo_len > MAX_UNDO as u32
        {
            return false;
        }
        let cols = self.board_cols();
        if self.s.cursor_y != 0 || self.s.cursor_x < 0 || self.s.cursor_x >= cols {
            return false;
        }

        let total = self.total_chars();
        let cap = self.boat_cap();
        let validate_layout = |locs: &[u8; MAX_CHARS], seats: &[u8; MAX_CHARS]| -> bool {
            let mut seat_used = [false; MAX_SEATS];
            let mut aboard = 0usize;
            for i in 0..total {
                match locs[i] {
                    LOC_LEFT | LOC_RIGHT => {}
                    LOC_BOAT => {
                        let seat = seats[i] as usize;
                        if seat >= cap || seat_used[seat] {
                            return false;
                        }
                        seat_used[seat] = true;
                        aboard += 1;
                    }
                    _ => return false,
                }
            }
            if aboard > cap {
                return false;
            }
            for i in total..MAX_CHARS {
                if locs[i] != LOC_LEFT || seats[i] != 0 {
                    return false;
                }
            }
            true
        };

        if !validate_layout(&self.s.char_loc, &self.s.char_seat) {
            return false;
        }
        let aboard = self.boat_passenger_count();
        if self.s.phase == PHASE_CROSSING && aboard == 0 {
            return false;
        }
        if self.s.phase == PHASE_WON && (!self.check_all_landed_right() || self.s.boat_side != BOAT_RIGHT) {
            return false;
        }
        for i in 0..self.s.undo_len as usize {
            let u = self.s.undo[i];
            if u.boat_side as u32 > BOAT_RIGHT || !validate_layout(&u.loc, &u.seat) {
                return false;
            }
        }

        self.snap_hops();
        self.fx.reset();
        self.popups.reset();
        self.shake.reset();
        self.hover_icon = None;
        self.hover_target = None;
        true
    }
}

impl Board for RiverCrossing {
    fn grid(&self) -> Option<(i32, i32)> {
        Some((self.board_cols(), 1))
    }

    fn cursor(&self) -> (i32, i32) {
        (self.s.cursor_x, self.s.cursor_y)
    }

    fn focus(&mut self, x: i32, y: i32) {
        let cols = self.board_cols();
        self.s.cursor_x = x.clamp(0, cols - 1);
        self.s.cursor_y = y.clamp(0, 0);
    }

    fn rect(&self) -> (f32, f32, f32) {
        (10.0, 110.0, 52.0)
    }

    fn cell_box(&self, x: i32, y: i32) -> Option<(f32, f32, f32, f32)> {
        if y != 0 {
            return None;
        }
        let kind = self.slot_kind_at(x)?;
        let bx = self.current_boat_x();
        let row = Self::controls_row();
        let go_btn = row.iter().find(|b| b.icon == Icon::Go)?;
        Some(match kind {
            SlotKind::LeftM => (10.0, 110.0, 110.0, 44.0),
            SlotKind::LeftC => (10.0, 164.0, 110.0, 44.0),
            SlotKind::Seat(seat) => {
                let (sx, sy) = self.seat_char_pos(seat, bx);
                (sx - 13.0, sy - 34.0, 26.0, 38.0)
            }
            SlotKind::Go => (go_btn.x - go_btn.r, go_btn.y - go_btn.r, go_btn.r * 2.0, go_btn.r * 2.0),
            SlotKind::RightM => (330.0, 110.0, 110.0, 44.0),
            SlotKind::RightC => (330.0, 164.0, 110.0, 44.0),
        })
    }

    fn cell(&self, x: i32, y: i32, out: &mut String) {
        if y != 0 {
            return;
        }
        let Some(kind) = self.slot_kind_at(x) else {
            return;
        };
        let (lm, lc, rm, rc) = self.bank_counts(false);
        let aboard = self.boat_passenger_count();
        match kind {
            SlotKind::LeftM => {
                let _ = write!(out, "Left bank: {} missionaries", lm);
                if self.s.boat_side == BOAT_LEFT && lm > 0 {
                    out.push_str(", board boat");
                }
            }
            SlotKind::LeftC => {
                let _ = write!(out, "Left bank: {} cannibals", lc);
                if self.s.boat_side == BOAT_LEFT && lc > 0 {
                    out.push_str(", board boat");
                }
            }
            SlotKind::Seat(s) => {
                let _ = write!(out, "Boat seat {}: ", s + 1);
                match self.seat_occupant(s) {
                    Some(idx) => {
                        let role = if self.char_kind(idx) == KIND_M { "Missionary" } else { "Cannibal" };
                        let _ = write!(out, "{}, step ashore", role);
                    }
                    None => out.push_str("empty"),
                }
            }
            SlotKind::Go => {
                if self.s.phase == PHASE_CROSSING {
                    out.push_str("Boat crossing river");
                } else if aboard == 0 {
                    out.push_str("Row boat (need at least 1 passenger)");
                } else {
                    let dir = if self.s.boat_side == BOAT_LEFT { "right" } else { "left" };
                    let _ = write!(out, "Row boat {} with {} aboard", dir, aboard);
                }
            }
            SlotKind::RightM => {
                let _ = write!(out, "Right bank: {} missionaries", rm);
                if self.s.boat_side == BOAT_RIGHT && rm > 0 {
                    out.push_str(", board boat");
                }
            }
            SlotKind::RightC => {
                let _ = write!(out, "Right bank: {} cannibals", rc);
                if self.s.boat_side == BOAT_RIGHT && rc > 0 {
                    out.push_str(", board boat");
                }
            }
        }
    }

    fn status(&self, out: &mut String) {
        let (lm, lc, rm, rc) = self.bank_counts(false);
        let aboard = self.boat_passenger_count();
        let bank = if self.s.boat_side == BOAT_LEFT { "left" } else { "right" };
        let phase_note = match self.s.phase {
            PHASE_CROSSING => " | Crossing",
            PHASE_WON => " | Safe crossing!",
            PHASE_OUTNUMBERED => " | Outnumbered!",
            _ => "",
        };
        let _ = write!(
            out,
            "Left: {}M {}C | Boat ({}): {} | Right: {}M {}C | Trips: {}{}",
            lm, lc, bank, aboard, rm, rc, self.s.trips, phase_note
        );
    }

    fn keys(&self) -> &'static str {
        "Left/Right select slot, Space or A embark, disembark or row, X undo, I status, R restart."
    }

    fn act(&mut self, x: i32, y: i32, a: i32, said: &mut String) -> u32 {
        self.focus(x, y);
        if y != 0 {
            return 0;
        }
        if a == 1 {
            let (ev, msg) = self.try_undo();
            said.push_str(msg);
            return ev;
        }
        let Some(kind) = self.slot_kind_at(x) else {
            return 0;
        };
        let (ev, msg) = match kind {
            SlotKind::LeftM => self.embark_group(LOC_LEFT, KIND_M),
            SlotKind::LeftC => self.embark_group(LOC_LEFT, KIND_C),
            SlotKind::Seat(s) => self.disembark_seat(s),
            SlotKind::Go => self.try_row(),
            SlotKind::RightM => self.embark_group(LOC_RIGHT, KIND_M),
            SlotKind::RightC => self.embark_group(LOC_RIGHT, KIND_C),
        };
        said.push_str(msg);
        ev
    }

    fn rev(&mut self) -> u32 {
        let mut h = hash(0, &self.s.opt[0].to_le_bytes());
        h = hash(h, &self.s.phase.to_le_bytes());
        h = hash(h, &self.s.boat_side.to_le_bytes());
        h = hash(h, &self.s.trips.to_le_bytes());
        h = hash(h, &self.s.cursor_x.to_le_bytes());
        h = hash(h, &self.s.cursor_y.to_le_bytes());
        h = hash(h, &self.s.char_loc);
        h = hash(h, &self.s.char_seat);
        h
    }
}

wg::game!(RiverCrossing);
wg::board!(RiverCrossing);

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
        String::from_utf8(unsafe { std::slice::from_raw_parts(wg_a11y_buf(), n) }.to_vec()).unwrap()
    }

    fn run_crossing_to_arrival() -> i32 {
        let mut combined = 0;
        for _ in 0..80 {
            let ev = wg_frame(0, 16);
            combined |= ev;
            if WG_GAME.get().game.s.phase != PHASE_CROSSING {
                break;
            }
        }
        combined
    }

    fn do_act_and_tick(x: i32, a: i32) -> i32 {
        wg_a11y_act(x, 0, a);
        wg_frame(0, 16)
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
    fn init_classic_and_challenge_options() {
        let _g = lock_wg();
        assert_eq!(wg_option(0, 0), 0);
        wg_init(42);
        wg_resize(900, 480);

        assert_eq!(wg_over(), 0);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(wg_stat(1), -1);
        assert_eq!(wg_stat(2), 0);
        assert_eq!(wg_stat(3), -1);
        assert_eq!(wg_a11y_grid(), (7 << 16) | 1);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), "Left: 3M 3C | Boat (left): 0 | Right: 0M 0C | Trips: 0");

        assert_eq!(wg_option(0, 1), 1);
        wg_init(42);
        assert_eq!(wg_a11y_grid(), (8 << 16) | 1);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), "Left: 4M 4C | Boat (left): 0 | Right: 0M 0C | Trips: 0");
    }

    #[test]
    fn embark_disembark_row_and_undo() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(10);
        wg_resize(900, 480);

        // Cannot row empty boat
        let ev = do_act_and_tick(4, 0);
        assert_ne!(ev & wg::EV_HIT as i32, 0);
        assert_eq!(wg_stat(0), 0);

        // Board 2 Cannibals (slot 1) -> third attempt rejects (boat full)
        assert_ne!(do_act_and_tick(1, 0) & wg::EV_BLIP as i32, 0);
        assert_ne!(do_act_and_tick(1, 0) & wg::EV_BLIP as i32, 0);
        assert_ne!(do_act_and_tick(1, 0) & wg::EV_HIT as i32, 0);

        // Row across to Right bank
        assert_ne!(do_act_and_tick(4, 0) & wg::EV_BLIP as i32, 0);
        let arrive_ev = run_crossing_to_arrival();
        assert_ne!(arrive_ev & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 1);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), "Left: 3M 1C | Boat (right): 2 | Right: 0M 0C | Trips: 1");

        // Undo via wg::B restores back to left bank pre-row (trips back to 0)
        let ev_undo = wg_frame(wg::B as i32, 16);
        assert_ne!(ev_undo & wg::EV_BLIP as i32, 0);
        assert_eq!(wg_stat(0), 0);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), "Left: 3M 1C | Boat (left): 2 | Right: 0M 0C | Trips: 0");

        // Undo boarding steps via Icon::Undo / act(a=1)
        do_act_and_tick(0, 1);
        do_act_and_tick(0, 1);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), "Left: 3M 3C | Boat (left): 0 | Right: 0M 0C | Trips: 0");
    }

    #[test]
    fn solve_classic_11_trips_win() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(7);
        wg_resize(900, 480);

        // Slots in Classic (7 cols):
        // 0: Left M, 1: Left C, 2: Seat 0, 3: Seat 1, 4: Go/Row, 5: Right M, 6: Right C
        // 1. L->R: 2C
        do_act_and_tick(1, 0);
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark 1C, return 1C
        do_act_and_tick(2, 0);
        // 2. R->L: 1C
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // 3. L->R: board 1 more C (2C aboard)
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark 1C, return 1C
        do_act_and_tick(2, 0);
        // 4. R->L: 1C
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark C on Left
        do_act_and_tick(3, 0);
        // 5. L->R: 2M
        do_act_and_tick(0, 0);
        do_act_and_tick(0, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark 1M, board 1C (1M+1C aboard)
        do_act_and_tick(2, 0);
        do_act_and_tick(6, 0);
        // 6. R->L: 1M 1C
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark 1C, board 1M (2M aboard)
        do_act_and_tick(2, 0);
        do_act_and_tick(0, 0);
        // 7. L->R: 2M
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark both M, board 1C
        do_act_and_tick(2, 0);
        do_act_and_tick(3, 0);
        do_act_and_tick(6, 0);
        // 8. R->L: 1C
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // 9. L->R: board 1C (2C aboard)
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // Disembark 1C, return 1C
        do_act_and_tick(2, 0);
        // 10. R->L: 1C
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        // 11. L->R: board final 1C (2C aboard) -> arrives & wins!
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        let win_ev = run_crossing_to_arrival();

        let expected = (wg::EV_GAMEOVER | wg::EV_WIN) as i32;
        assert_eq!(win_ev & expected, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), 11);
        assert_eq!(wg_stat(1), 11);
        assert_eq!(wg_score(), 900);

        // No duplicate EV_GAMEOVER on subsequent frames
        for _ in 0..10 {
            assert_eq!(wg_frame(0, 16), 0);
        }
    }

    #[test]
    fn solve_challenge_9_trips_win() {
        let _g = lock_wg();
        wg_option(0, 1);
        wg_init(17);
        wg_resize(900, 480);

        // Slots in Challenge (8 cols):
        // 0: Left M, 1: Left C, 2..=4: Seats 0..2, 5: Go/Row, 6: Right M, 7: Right C
        // 1. L->R: 3C
        do_act_and_tick(1, 0);
        do_act_and_tick(1, 0);
        do_act_and_tick(1, 0);
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Disembark 2C
        do_act_and_tick(2, 0);
        do_act_and_tick(3, 0);
        // 2. R->L: 1C
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // 3. L->R: board 2C (wait, L has 2C left, so board 1C -> 2C aboard)
        do_act_and_tick(1, 0);
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Disembark 1C
        do_act_and_tick(2, 0);
        // 4. R->L: 1C
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Disembark 1C on Left
        do_act_and_tick(4, 0);
        // 5. L->R: 3M
        do_act_and_tick(0, 0);
        do_act_and_tick(0, 0);
        do_act_and_tick(0, 0);
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Disembark 2M, board 1C (1M + 1C aboard)
        do_act_and_tick(2, 0);
        do_act_and_tick(3, 0);
        do_act_and_tick(7, 0);
        // 6. R->L: 1M 1C
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Board 1M (2M + 1C aboard)
        do_act_and_tick(0, 0);
        // 7. L->R: 2M 1C
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // Disembark 2M (keep 1C aboard)
        do_act_and_tick(3, 0);
        do_act_and_tick(4, 0);
        // 8. R->L: 1C
        do_act_and_tick(5, 0);
        run_crossing_to_arrival();
        // 9. L->R: board last 1C (2C aboard) -> arrives & wins!
        do_act_and_tick(1, 0);
        do_act_and_tick(5, 0);
        let win_ev = run_crossing_to_arrival();

        let expected = (wg::EV_GAMEOVER | wg::EV_WIN) as i32;
        assert_eq!(win_ev & expected, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 1);
        assert_eq!(wg_stat(0), 9);
        assert_eq!(wg_stat(1), 9);
        assert_eq!(wg_score(), 1200);
    }

    #[test]
    fn outnumbered_loss_on_arrival_emits_once() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(33);
        wg_resize(900, 480);

        // Board 2 Missionaries -> leaves 1M + 3C on Left bank!
        do_act_and_tick(0, 0);
        do_act_and_tick(0, 0);
        do_act_and_tick(4, 0);
        let lose_ev = run_crossing_to_arrival();

        let expected = (wg::EV_GAMEOVER | wg::EV_LOSE) as i32;
        assert_eq!(lose_ev & expected, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
        assert_eq!(wg_score(), 0);
        assert!(a11y_text(wg::board::STATUS, 0, 0).contains("Outnumbered"));

        for _ in 0..15 {
            assert_eq!(wg_frame(wg::A as i32, 16), 0);
        }

        // Also verify arrival-bank outnumbering: send 1C, leave 1C on Right, return 0?
        // Actually send 2C -> disembark 1C -> return 1C -> send 1M + 1C? No, send 1M + 1C on Trip 1
        // to 0M+0C is safe, then disembark 1M -> return 1C? Wait: R has 1M 0C, L has 2M 3C (outnumbered on departure!).
        // Better: Trip 1: 2C -> disembark 2C? No, boat needs 1 to return.
        // Trip 1: 2C -> disembark 1C -> return 1C (R has 1C, L has 3M 2C).
        // Now board 1M -> L has 2M 2C (safe!), arrive at R -> R has 0M+1C + Boat(1M+1C) = 1M 2C (outnumbered on arrival bank!).
        wg_init(34);
        do_act_and_tick(1, 0);
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        do_act_and_tick(2, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();
        do_act_and_tick(0, 0);
        do_act_and_tick(4, 0);
        let arrive_lose = run_crossing_to_arrival();
        assert_eq!(arrive_lose & expected, expected);
        assert_eq!(wg_over(), 1);
        assert_eq!(wg_won(), 0);
    }

    #[test]
    fn board_exports_and_hitboxes() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(9);
        wg_resize(900, 480);

        assert_eq!(wg_a11y_arrows(), 0);
        assert_eq!(wg_a11y_grid(), (7 << 16) | 1);
        assert_ne!(wg_a11y_rect(2), 0);
        assert!(!a11y_text(wg::board::KEYS, 0, 0).is_empty());

        for x in 0..7 {
            let bx = wg_a11y_box(x, 0, 0);
            let by = wg_a11y_box(x, 0, 1);
            let bw = wg_a11y_box(x, 0, 2);
            let bh = wg_a11y_box(x, 0, 3);
            assert!(bx >= 0 && by >= 0 && bw > 10 && bh > 10, "slot {x} box invalid: {bx},{by},{bw},{bh}");
            assert!(!a11y_text(wg::board::CELL, x, 0).is_empty());
        }
        assert_eq!(wg_a11y_box(7, 0, 0), -1);

        let rev0 = wg_a11y_rev();
        wg_frame(0, 16);
        assert_eq!(wg_a11y_rev(), rev0, "rev must stay stable when discrete board state did not change");

        wg_a11y_focus(1, 0);
        assert_eq!(wg_a11y_cursor(), 1);
        assert_ne!(wg_a11y_rev(), rev0);

        wg_a11y_act(1, 0, 0);
        let said1 = a11y_text(wg::board::SAID, 0, 0);
        assert!(!said1.is_empty());
        assert_eq!(a11y_text(wg::board::SAID, 0, 0), "");
        assert_eq!(wg_frame(0, 16) & wg::EV_BLIP as i32, wg::EV_BLIP as i32);
    }

    #[test]
    fn save_roundtrip_and_corrupt_rejection() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(88);
        wg_resize(900, 480);

        do_act_and_tick(1, 0);
        do_act_and_tick(1, 0);
        do_act_and_tick(4, 0);
        run_crossing_to_arrival();

        let sz = wg_state_size() as usize;
        assert!(sz > 0 && sz < 256 * 1024);
        let saved = unsafe { std::slice::from_raw_parts(wg_state(), sz) }.to_vec();
        let saved_trips = wg_stat(0);
        let saved_time = wg_stat(2);
        let saved_status = a11y_text(wg::board::STATUS, 0, 0);
        assert_eq!(saved_trips, 1);

        // Mutate state with another move
        do_act_and_tick(2, 0);
        assert_ne!(a11y_text(wg::board::STATUS, 0, 0), saved_status);

        // Restore saved bytes
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        assert_eq!(wg_state_loaded(), 1);
        assert_eq!(wg_stat(0), saved_trips);
        assert_eq!(wg_stat(2), saved_time);
        assert_eq!(a11y_text(wg::board::STATUS, 0, 0), saved_status);

        // Reject 0xFF and 0x00 corrupt saves
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0xff);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 0);

        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.fill(0x00);
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 0);

        // Reject NaN float even when version matches
        unsafe { std::slice::from_raw_parts_mut(wg_state(), sz) }.copy_from_slice(&saved);
        WG_GAME.get().game.s.boat_t = f32::NAN;
        assert_eq!(wg_state_loaded(), 0);
        assert_eq!(wg_stat(0), 0);
    }

    #[test]
    fn fb_colors_landscape_and_portrait_and_pointer_play() {
        let _g = lock_wg();
        wg_option(0, 0);
        wg_init(21);

        wg_resize(900, 480);
        wg_frame(0, 16);
        let land_colors = unique_rgb_count();
        assert!(land_colors >= 20, "landscape had only {land_colors} colors");

        // Click Left Cannibal #0 directly via pointer (plan ~(28, 190) -> px (56, 380) at 900x480)
        wg_mouse(56, 380, 1);
        let ev1 = wg_frame(0, 16);
        wg_mouse(56, 380, 0);
        assert_ne!(ev1 & wg::EV_BLIP as i32, 0);

        // Click Icon::Go (plan ~(354, 25) -> px (708, 50) at 900x480)
        wg_mouse(708, 50, 1);
        let ev2 = wg_frame(0, 16);
        wg_mouse(708, 50, 0);
        assert_ne!(ev2 & wg::EV_BLIP as i32, 0);
        run_crossing_to_arrival();
        assert_eq!(wg_stat(0), 1);

        // Restart via 'r' key
        assert_eq!(wg_key('r' as i32), 1);
        assert_eq!(wg_stat(0), 0);

        wg_resize(390, 844);
        wg_frame(0, 16);
        let port_colors = unique_rgb_count();
        assert!(port_colors >= 20, "portrait had only {port_colors} colors");
    }
}
