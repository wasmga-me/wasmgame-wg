//! Allocation-free visual effects kept outside `Save`: particles, floating
//! score popups, and screen shake.

use core::f32::consts::TAU;

use crate::{Rng, Screen};

#[derive(Clone, Copy, Default)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    gravity: f32,
    drag: f32,
    r0: f32,
    r1: f32,
    color: u32,
    alpha: f32,
    age: i32,
    life: i32,
    ring: bool,
}

/// Fixed-capacity particle pool with no heap allocations.
pub struct Particles<const N: usize> {
    items: [Particle; N],
    cursor: usize,
}

impl<const N: usize> Default for Particles<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Particles<N> {
    pub const fn new() -> Self {
        Particles {
            items: [Particle {
                x: 0.0,
                y: 0.0,
                vx: 0.0,
                vy: 0.0,
                gravity: 0.0,
                drag: 0.0,
                r0: 0.0,
                r1: 0.0,
                color: 0,
                alpha: 0.0,
                age: 0,
                life: 0,
                ring: false,
            }; N],
            cursor: 0,
        }
    }

    pub fn reset(&mut self) {
        for p in &mut self.items {
            p.life = 0;
        }
        self.cursor = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        gravity: f32,
        drag: f32,
        r0: f32,
        r1: f32,
        color: u32,
        alpha: f32,
        life_ms: i32,
        ring: bool,
    ) {
        if N == 0 || life_ms <= 0 {
            return;
        }
        let slot = self.items.iter().position(|p| p.life <= 0).unwrap_or_else(|| {
            let idx = self.cursor % N;
            self.cursor = (idx + 1) % N;
            idx
        });
        self.items[slot] = Particle { x, y, vx, vy, gravity, drag, r0, r1, color, alpha, age: 0, life: life_ms, ring };
    }

    #[allow(clippy::too_many_arguments)]
    pub fn burst(
        &mut self,
        rng: &mut Rng,
        x: f32,
        y: f32,
        count: usize,
        speed: f32,
        r: f32,
        life_ms: i32,
        color: u32,
        gravity: f32,
    ) {
        for _ in 0..count {
            let ang = rng.float() * TAU;
            let spd = speed * (0.35 + 0.65 * rng.float());
            let l = ((life_ms as f32) * (0.7 + 0.5 * rng.float())).round() as i32;
            self.emit(x, y, ang.cos() * spd, ang.sin() * spd, gravity, 1.6, r, 0.2, color, 1.0, l.max(1), false);
        }
    }

    pub fn tick(&mut self, dt_ms: i32) {
        if dt_ms <= 0 {
            return;
        }
        let dt = dt_ms as f32 / 1000.0;
        for p in &mut self.items {
            if p.life <= 0 {
                continue;
            }
            p.age += dt_ms;
            if p.age >= p.life {
                p.life = 0;
                continue;
            }
            let damp = (-p.drag * dt).exp();
            p.vx *= damp;
            p.vy = p.vy * damp + p.gravity * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
        }
    }

    pub fn busy(&self) -> bool {
        self.items.iter().any(|p| p.life > 0)
    }

    pub fn draw(&self, s: &mut Screen) {
        for p in &self.items {
            if p.life <= 0 {
                continue;
            }
            let t = (p.age as f32 / p.life as f32).clamp(0.0, 1.0);
            let r = p.r0 + (p.r1 - p.r0) * t;
            let a = p.alpha * (1.0 - t * t);
            if r <= 0.0 || a <= 0.0 {
                continue;
            }
            if p.ring {
                s.ring(p.x, p.y, r, (r * 0.25).max(0.8), p.color, a);
            } else {
                s.disc(p.x, p.y, r, p.color, a);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Popup {
    buf: [u8; 24],
    len: u8,
    x: f32,
    y: f32,
    size: f32,
    color: u32,
    age: i32,
    life: i32,
}

impl Default for Popup {
    fn default() -> Self {
        Popup { buf: [0; 24], len: 0, x: 0.0, y: 0.0, size: 12.0, color: 0, age: 0, life: 0 }
    }
}

/// Floating score and callout popups with upward drift and fade.
pub struct Popups<const N: usize> {
    items: [Popup; N],
    cursor: usize,
}

impl<const N: usize> Default for Popups<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Popups<N> {
    pub const fn new() -> Self {
        Popups {
            items: [Popup { buf: [0; 24], len: 0, x: 0.0, y: 0.0, size: 12.0, color: 0, age: 0, life: 0 }; N],
            cursor: 0,
        }
    }

    pub fn reset(&mut self) {
        for p in &mut self.items {
            p.life = 0;
        }
        self.cursor = 0;
    }

    pub fn push(&mut self, label: &str, x: f32, y: f32, size: f32, color: u32, ms: i32) {
        if N == 0 || ms <= 0 {
            return;
        }
        let slot = self.items.iter().position(|p| p.life <= 0).unwrap_or_else(|| {
            let idx = self.cursor % N;
            self.cursor = (idx + 1) % N;
            idx
        });
        let bytes = label.as_bytes();
        let mut n = bytes.len().min(24);
        while n > 0 && !label.is_char_boundary(n) {
            n -= 1;
        }
        let mut buf = [0u8; 24];
        buf[..n].copy_from_slice(&bytes[..n]);
        self.items[slot] = Popup { buf, len: n as u8, x, y, size, color, age: 0, life: ms };
    }

    pub fn tick(&mut self, dt_ms: i32) {
        if dt_ms <= 0 {
            return;
        }
        let dt = dt_ms as f32 / 1000.0;
        for p in &mut self.items {
            if p.life <= 0 {
                continue;
            }
            p.age += dt_ms;
            if p.age >= p.life {
                p.life = 0;
                continue;
            }
            p.y -= 28.0 * dt;
        }
    }

    pub fn busy(&self) -> bool {
        self.items.iter().any(|p| p.life > 0)
    }

    pub fn draw(&self, s: &mut Screen) {
        for p in &self.items {
            if p.life <= 0 || p.len == 0 {
                continue;
            }
            let t = (p.age as f32 / p.life as f32).clamp(0.0, 1.0);
            let a = 1.0 - t * t;
            if let Ok(text) = core::str::from_utf8(&p.buf[..p.len as usize]) {
                s.text_c(text, p.x, p.y, p.size, p.color, a);
            }
        }
    }
}

/// Camera shake offset generator.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shake {
    amp: f32,
    rem: i32,
    total: i32,
    phase: f32,
}

impl Shake {
    pub const fn new() -> Self {
        Shake { amp: 0.0, rem: 0, total: 0, phase: 0.0 }
    }

    pub fn reset(&mut self) {
        self.amp = 0.0;
        self.rem = 0;
        self.total = 0;
    }

    pub fn trigger(&mut self, amp: f32, ms: i32) {
        if ms <= 0 || amp <= 0.0 {
            return;
        }
        self.amp = self.amp.max(amp);
        self.rem = self.rem.max(ms);
        self.total = self.total.max(ms);
    }

    pub fn tick(&mut self, dt_ms: i32) {
        if self.rem <= 0 || dt_ms <= 0 {
            return;
        }
        self.rem = (self.rem - dt_ms).max(0);
        self.phase += dt_ms as f32 * 0.095;
        if self.rem == 0 {
            self.amp = 0.0;
            self.total = 0;
        }
    }

    pub fn offset(&self) -> (f32, f32) {
        if self.rem <= 0 || self.total <= 0 {
            return (0.0, 0.0);
        }
        let falloff = self.rem as f32 / self.total as f32;
        let m = self.amp * falloff;
        (m * (self.phase * 1.7).sin(), m * (self.phase * 2.3 + 1.1).cos())
    }

    pub fn busy(&self) -> bool {
        self.rem > 0
    }
}

/// Fixed-capacity motion trail ring buffer with zero heap allocation.
pub struct Trail<const N: usize> {
    pts: [(f32, f32); N],
    head: usize,
    count: usize,
}

impl<const N: usize> Default for Trail<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Trail<N> {
    pub const fn new() -> Self {
        Trail { pts: [(0.0, 0.0); N], head: 0, count: 0 }
    }

    pub fn reset(&mut self) {
        self.head = 0;
        self.count = 0;
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn push(&mut self, x: f32, y: f32, min_dist: f32) {
        if N == 0 {
            return;
        }
        if self.count > 0 {
            let prev = self.pts[(self.head + N - 1) % N];
            let dx = x - prev.0;
            let dy = y - prev.1;
            if dx * dx + dy * dy < min_dist * min_dist {
                return;
            }
        }
        self.pts[self.head] = (x, y);
        self.head = (self.head + 1) % N;
        if self.count < N {
            self.count += 1;
        }
    }

    pub fn draw(&self, s: &mut Screen, r_head: f32, c: u32, alpha: f32) {
        if self.count == 0 || r_head <= 0.0 || alpha <= 0.0 {
            return;
        }
        let oldest = (self.head + N - self.count) % N;
        if self.count == 1 {
            let p = self.pts[oldest];
            s.disc(p.0, p.1, r_head, c, alpha);
            return;
        }
        let denom = (self.count - 1) as f32;
        let mut prev = self.pts[oldest];
        for i in 1..self.count {
            let cur = self.pts[(oldest + i) % N];
            let t = i as f32 / denom;
            let r = (r_head * t).max(0.4);
            let a = alpha * t * t;
            if a > 0.01 {
                s.line(prev.0, prev.1, cur.0, cur.1, r, c, a);
            }
            prev = cur;
        }
    }
}
