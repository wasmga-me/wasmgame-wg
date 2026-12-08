//! Colours as the page reads them, and blending.

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Blending keeps each pixel's coverage as its alpha (see [`Screen::overlay`](crate::Screen::overlay)).
static OVERLAY: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_overlay(on: bool) {
    OVERLAY.store(on, Relaxed);
}

/// The alpha a pixel of alpha `d` gets under `a` (0..256) more coverage:
/// opaque, unless the screen is an overlay.
#[inline(always)]
pub(crate) fn alpha_over(d: u32, ia: u32) -> u32 {
    if OVERLAY.load(Relaxed) {
        (255 - (((255 - (d >> 24)) * ia) >> 8)) << 24
    } else {
        0xFF00_0000
    }
}

/// Colour as the page reads it: 0xAABBGGRR.
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    0xFF00_0000 | (b as u32) << 16 | (g as u32) << 8 | r as u32
}

/// `0xRRGGBB` as written in CSS, for colours copied from a design.
pub const fn hex(c: u32) -> u32 {
    rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Blends colour `c` over the pixel with coverage `a` (0..256).
#[inline(always)]
pub fn blend(p: &mut u32, c: u32, a: u32) {
    if a >= 256 {
        *p = c;
        return;
    }
    if a == 0 {
        return;
    }
    let d = *p;
    let ia = 256 - a;
    let rb = (((c & 0xFF00FF) * a + (d & 0xFF00FF) * ia) >> 8) & 0xFF00FF;
    let g = (((c & 0x00FF00) * a + (d & 0x00FF00) * ia) >> 8) & 0x00FF00;
    *p = alpha_over(d, ia) | rb | g;
}

/// Mixes two colours: `t` = 0..1 of `c` over `d`.
pub fn mix(c: u32, d: u32, t: f32) -> u32 {
    let mut out = d;
    blend(&mut out, c, (t.clamp(0.0, 1.0) * 256.0) as u32);
    out
}

/// The blend weight (0..256, for [`blend`]) of a pixel a shape covers
/// `cov` (0..1) of, drawn at `alpha`.
#[inline(always)]
pub(crate) fn weight(cov: f32, alpha: f32) -> u32 {
    (cov * alpha * 256.0) as u32
}

/// Extracts `(r, g, b)` channels from a packed `0xAABBGGRR` colour.
pub const fn unrgb(c: u32) -> (u8, u8, u8) {
    (c as u8, (c >> 8) as u8, (c >> 16) as u8)
}

/// Colour from hue (`0.0..1.0`, wraps), saturation (`0.0..=1.0`), and value (`0.0..=1.0`).
pub fn hsv(h: f32, s: f32, v: f32) -> u32 {
    let h = h.rem_euclid(1.0) * 6.0;
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    rgb((r * 255.0 + 0.5) as u8, (g * 255.0 + 0.5) as u8, (b * 255.0 + 0.5) as u8)
}
