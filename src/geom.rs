//! 2D math, [`Plain`]-safe vectors and boxes, affine transforms, and Flash-style
//! hit tests and collision primitives.

use core::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::Plain;

/// A 2D point or vector, safe to store inside [`Game::Save`](crate::Game::Save).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
unsafe impl Plain for Vec2 {}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }

    #[inline]
    pub fn from_angle(angle: f32) -> Self {
        Vec2 { x: angle.cos(), y: angle.sin() }
    }

    #[inline]
    pub fn len2(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    pub fn len(self) -> f32 {
        self.len2().sqrt()
    }

    #[inline]
    pub fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            Vec2 { x: self.x / l, y: self.y / l }
        } else {
            Vec2::ZERO
        }
    }

    #[inline]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }

    #[inline]
    pub fn cross(self, rhs: Self) -> f32 {
        self.x * rhs.y - self.y * rhs.x
    }

    /// Perpendicular vector rotated +90 degrees in screen coordinates (`y` down).
    #[inline]
    pub const fn perp(self) -> Self {
        Vec2 { x: -self.y, y: self.x }
    }

    #[inline]
    pub fn lerp(self, to: Self, t: f32) -> Self {
        Vec2 { x: self.x + (to.x - self.x) * t, y: self.y + (to.y - self.y) * t }
    }

    #[inline]
    pub fn rotate(self, angle: f32) -> Self {
        let (c, s) = (angle.cos(), angle.sin());
        Vec2 { x: self.x * c - self.y * s, y: self.x * s + self.y * c }
    }

    #[inline]
    pub fn dist2(self, other: Self) -> f32 {
        (self - other).len2()
    }

    #[inline]
    pub fn dist(self, other: Self) -> f32 {
        (self - other).len()
    }

    #[inline]
    pub fn clamp_len(self, max_len: f32) -> Self {
        let l2 = self.len2();
        if l2 > max_len * max_len && l2 > 1e-12 {
            self * (max_len / l2.sqrt())
        } else {
            self
        }
    }

    /// Reflects this vector across a unit `normal`.
    #[inline]
    pub fn reflect(self, normal: Self) -> Self {
        self - normal * (2.0 * self.dot(normal))
    }

    #[inline]
    pub fn tuple(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

impl From<(f32, f32)> for Vec2 {
    #[inline]
    fn from((x, y): (f32, f32)) -> Self {
        Vec2 { x, y }
    }
}

impl Add for Vec2 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl Sub for Vec2 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Vec2 { x: self.x - rhs.x, y: self.y - rhs.y }
    }
}

impl Neg for Vec2 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Vec2 { x: -self.x, y: -self.y }
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Vec2 { x: self.x * rhs, y: self.y * rhs }
    }
}

impl Mul<Vec2> for f32 {
    type Output = Vec2;
    #[inline]
    fn mul(self, rhs: Vec2) -> Vec2 {
        Vec2 { x: self * rhs.x, y: self * rhs.y }
    }
}

impl Div<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f32) -> Self {
        Vec2 { x: self.x / rhs, y: self.y / rhs }
    }
}

impl AddAssign for Vec2 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vec2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl MulAssign<f32> for Vec2 {
    #[inline]
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

/// An axis-aligned rectangle in plan units, safe inside [`Game::Save`](crate::Game::Save).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
unsafe impl Plain for Rect {}

impl Rect {
    #[inline]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Rect { x, y, w, h }
    }

    #[inline]
    pub fn from_center(cx: f32, cy: f32, w: f32, h: f32) -> Self {
        Rect { x: cx - w * 0.5, y: cy - h * 0.5, w, h }
    }

    #[inline]
    pub fn center(self) -> Vec2 {
        Vec2 { x: self.x + self.w * 0.5, y: self.y + self.h * 0.5 }
    }

    #[inline]
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.w && y >= self.y && y <= self.y + self.h
    }

    #[inline]
    pub fn contains_vec(self, p: Vec2) -> bool {
        self.contains(p.x, p.y)
    }

    #[inline]
    pub fn intersects(self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    #[inline]
    pub fn inset(self, d: f32) -> Self {
        Rect { x: self.x + d, y: self.y + d, w: (self.w - 2.0 * d).max(0.0), h: (self.h - 2.0 * d).max(0.0) }
    }

    #[inline]
    pub fn clamp_point(self, p: Vec2) -> Vec2 {
        Vec2 { x: p.x.clamp(self.x, self.x + self.w), y: p.y.clamp(self.y, self.y + self.h) }
    }
}

/// 2D affine transform matching Flash `flash.geom.Matrix`:
/// `x' = a*x + c*y + tx`, `y' = b*x + d*y + ty`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform {
    pub const IDENTITY: Self = Transform { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };

    #[inline]
    pub const fn translate(tx: f32, ty: f32) -> Self {
        Transform { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx, ty }
    }

    #[inline]
    pub const fn scale(sx: f32, sy: f32) -> Self {
        Transform { a: sx, b: 0.0, c: 0.0, d: sy, tx: 0.0, ty: 0.0 }
    }

    #[inline]
    pub fn rotate(angle: f32) -> Self {
        let (c, s) = (angle.cos(), angle.sin());
        Transform { a: c, b: s, c: -s, d: c, tx: 0.0, ty: 0.0 }
    }

    /// Translate, rotate (`angle` clockwise in screen coords), and scale `(sx, sy)`.
    #[inline]
    pub fn trs(x: f32, y: f32, angle: f32, sx: f32, sy: f32) -> Self {
        let (c, s) = (angle.cos(), angle.sin());
        Transform { a: c * sx, b: s * sx, c: -s * sy, d: c * sy, tx: x, ty: y }
    }

    /// Composes `self` followed by `next` (`next * self`).
    #[inline]
    pub fn then(self, next: &Transform) -> Self {
        Transform {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            tx: next.a * self.tx + next.c * self.ty + next.tx,
            ty: next.b * self.tx + next.d * self.ty + next.ty,
        }
    }

    #[inline]
    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.tx, self.b * x + self.d * y + self.ty)
    }

    #[inline]
    pub fn apply_vec(&self, p: Vec2) -> Vec2 {
        let (x, y) = self.apply(p.x, p.y);
        Vec2 { x, y }
    }

    pub fn invert(&self) -> Option<Self> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-8 {
            return None;
        }
        let inv = 1.0 / det;
        Some(Transform {
            a: self.d * inv,
            b: -self.b * inv,
            c: -self.c * inv,
            d: self.a * inv,
            tx: (self.c * self.ty - self.d * self.tx) * inv,
            ty: (self.b * self.tx - self.a * self.ty) * inv,
        })
    }
}

/// Returns `(t, point)` for the closest point on segment `a..=b` to `p`, with `t` in `0..=1`.
#[inline]
pub fn closest_on_seg(a: Vec2, b: Vec2, p: Vec2) -> (f32, Vec2) {
    let d = b - a;
    let ll = d.len2();
    let t = if ll > 1e-12 { ((p - a).dot(d) / ll).clamp(0.0, 1.0) } else { 0.0 };
    (t, a + d * t)
}

#[inline]
pub fn dist_to_seg(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    closest_on_seg(a, b, p).1.dist(p)
}

/// Intersection point of two finite segments `a0..=a1` and `b0..=b1`, if any.
pub fn seg_intersect(a0: Vec2, a1: Vec2, b0: Vec2, b1: Vec2) -> Option<Vec2> {
    let r = a1 - a0;
    let s = b1 - b0;
    let denom = r.cross(s);
    if denom.abs() < 1e-8 {
        return None;
    }
    let qp = b0 - a0;
    let t = qp.cross(s) / denom;
    let u = qp.cross(r) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(a0 + r * t)
    } else {
        None
    }
}

/// Circle 0 vs Circle 1: returns `(unit_normal_from_1_to_0, penetration_depth)`.
pub fn circle_vs_circle(c0: Vec2, r0: f32, c1: Vec2, r1: f32) -> Option<(Vec2, f32)> {
    let d = c0 - c1;
    let r = r0 + r1;
    let d2 = d.len2();
    if d2 >= r * r {
        return None;
    }
    let dist = d2.sqrt();
    let normal = if dist > 1e-6 { d / dist } else { Vec2::new(0.0, -1.0) };
    Some((normal, r - dist))
}

/// Circle vs axis-aligned `Rect`: returns `(unit_normal_outward_from_rect, penetration_depth)`.
pub fn circle_vs_rect(c: Vec2, r: f32, rect: Rect) -> Option<(Vec2, f32)> {
    let closest = rect.clamp_point(c);
    let d = c - closest;
    let d2 = d.len2();
    if d2 >= r * r {
        return None;
    }
    if d2 > 1e-10 {
        let dist = d2.sqrt();
        return Some((d / dist, r - dist));
    }
    // Center is inside the rectangle: push out toward nearest edge.
    let left = c.x - rect.x;
    let right = rect.x + rect.w - c.x;
    let top = c.y - rect.y;
    let bottom = rect.y + rect.h - c.y;
    let m = left.min(right).min(top).min(bottom);
    let normal = if m == left {
        Vec2::new(-1.0, 0.0)
    } else if m == right {
        Vec2::new(1.0, 0.0)
    } else if m == top {
        Vec2::new(0.0, -1.0)
    } else {
        Vec2::new(0.0, 1.0)
    };
    Some((normal, r + m))
}

/// Circle vs finite segment `a..=b`: returns `(unit_normal_to_circle, penetration_depth)`.
pub fn circle_vs_seg(c: Vec2, r: f32, a: Vec2, b: Vec2) -> Option<(Vec2, f32)> {
    let (_, q) = closest_on_seg(a, b, c);
    let d = c - q;
    let d2 = d.len2();
    if d2 >= r * r {
        return None;
    }
    let dist = d2.sqrt();
    let normal = if dist > 1e-6 {
        d / dist
    } else {
        let seg = (b - a).norm();
        if seg.len2() > 0.0 {
            seg.perp()
        } else {
            Vec2::new(0.0, -1.0)
        }
    };
    Some((normal, r - dist))
}

/// Continuous time-of-impact (`0.0..=1.0`) and outward unit normal for a circle of radius `r`
/// sweeping linearly from `p0` to `p1` against finite segment `a..=b`.
pub fn swept_circle_vs_seg(p0: Vec2, p1: Vec2, r: f32, a: Vec2, b: Vec2) -> Option<(f32, Vec2)> {
    if let Some((n, _)) = circle_vs_seg(p0, r, a, b) {
        return Some((0.0, n));
    }
    let d = p1 - p0;
    let d2 = d.len2();
    if d2 < 1e-12 {
        return None;
    }
    let mut best_t = 2.0f32;
    let mut best_n = Vec2::ZERO;

    let ab = b - a;
    let len = ab.len();
    if len > 1e-6 {
        let u = ab / len;
        let perp = u.perp();
        for n in [perp, -perp] {
            let vn = d.dot(n);
            if vn < -1e-6 {
                let dist0 = (p0 - a).dot(n);
                let t = (r - dist0) / vn;
                if (0.0..=1.0).contains(&t) && t < best_t {
                    let q = p0 + d * t;
                    let s = (q - a).dot(u);
                    if (0.0..=len).contains(&s) {
                        best_t = t;
                        best_n = n;
                    }
                }
            }
        }
    }

    for cap in [a, b] {
        let m = p0 - cap;
        let bq = m.dot(d);
        let cq = m.len2() - r * r;
        if bq >= 0.0 && cq > 0.0 {
            continue;
        }
        let disc = bq * bq - d2 * cq;
        if disc < 0.0 {
            continue;
        }
        let t = (-bq - disc.sqrt()) / d2;
        if (0.0..=1.0).contains(&t) && t < best_t {
            let q = p0 + d * t;
            best_t = t;
            best_n = (q - cap).norm();
        }
    }

    if best_t <= 1.0 {
        Some((best_t, best_n))
    } else {
        None
    }
}

/// Oriented bounding box overlap via 2D Separating Axis Theorem.
/// Returns `(unit_normal_from_1_to_0, penetration_depth)`.
pub fn obb_vs_obb(c0: Vec2, half0: Vec2, ang0: f32, c1: Vec2, half1: Vec2, ang1: f32) -> Option<(Vec2, f32)> {
    let u0 = Vec2::from_angle(ang0);
    let v0 = u0.perp();
    let u1 = Vec2::from_angle(ang1);
    let v1 = u1.perp();
    let delta = c0 - c1;

    let mut min_overlap = f32::MAX;
    let mut best_axis = Vec2::ZERO;

    for ax in [u0, v0, u1, v1] {
        let p0 = half0.x * ax.dot(u0).abs() + half0.y * ax.dot(v0).abs();
        let p1 = half1.x * ax.dot(u1).abs() + half1.y * ax.dot(v1).abs();
        let dist = delta.dot(ax).abs();
        let overlap = p0 + p1 - dist;
        if overlap <= 0.0 {
            return None;
        }
        if overlap < min_overlap {
            min_overlap = overlap;
            best_axis = if delta.dot(ax) < 0.0 { -ax } else { ax };
        }
    }
    Some((best_axis, min_overlap))
}

/// Even-odd point-in-polygon hit test matching Flash `hitTest(x, y, true)`.
pub fn point_in_poly(p: Vec2, poly: &[(f32, f32)]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > p.y) != (yj > p.y) {
            let x_int = xi + (p.y - yi) * (xj - xi) / (yj - yi);
            if p.x < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

/// Lightweight 3D perspective camera (`x` right, `y` down, `z` forward), safe inside [`Game::Save`](crate::Game::Save).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera3D {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub focal: f32,
    pub near: f32,
}
unsafe impl Plain for Camera3D {}

impl Default for Camera3D {
    fn default() -> Self {
        Self::new([0.0, 0.0, 0.0], 300.0, 0.1)
    }
}

impl Camera3D {
    #[inline]
    pub const fn new(pos: [f32; 3], focal: f32, near: f32) -> Self {
        Camera3D { pos, yaw: 0.0, pitch: 0.0, roll: 0.0, focal, near }
    }

    /// Transforms world coordinates `(x, y, z)` into camera space `(rx, ry, rz)`.
    #[inline]
    pub fn to_cam(&self, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let dx = x - self.pos[0];
        let dy = y - self.pos[1];
        let dz = z - self.pos[2];

        let (x1, z1) = if self.yaw != 0.0 {
            let (cy, sy) = (self.yaw.cos(), self.yaw.sin());
            (dx * cy - dz * sy, dx * sy + dz * cy)
        } else {
            (dx, dz)
        };

        let (y2, z2) = if self.pitch != 0.0 {
            let (cp, sp) = (self.pitch.cos(), self.pitch.sin());
            (dy * cp + z1 * sp, -dy * sp + z1 * cp)
        } else {
            (dy, z1)
        };

        let (x3, y3) = if self.roll != 0.0 {
            let (cr, sr) = (self.roll.cos(), self.roll.sin());
            (x1 * cr - y2 * sr, x1 * sr + y2 * cr)
        } else {
            (x1, y2)
        };

        (x3, y3, z2)
    }

    /// Projects a world point onto screen coordinates centred at `(cx, cy)`, returning `(sx, sy, scale)`.
    #[inline]
    pub fn project(&self, x: f32, y: f32, z: f32, cx: f32, cy: f32) -> Option<(f32, f32, f32)> {
        let (rx, ry, rz) = self.to_cam(x, y, z);
        if rz < self.near || rz <= 1e-5 {
            return None;
        }
        let scale = self.focal / rz;
        Some((cx + rx * scale, cy + ry * scale, scale))
    }

    /// Projects a 3D segment `[a, b]` clipped cleanly against the `near` plane.
    pub fn project_seg(&self, a: [f32; 3], b: [f32; 3], cx: f32, cy: f32) -> Option<((f32, f32), (f32, f32))> {
        let mut pa = self.to_cam(a[0], a[1], a[2]);
        let mut pb = self.to_cam(b[0], b[1], b[2]);
        let near = self.near.max(1e-4);
        if pa.2 < near && pb.2 < near {
            return None;
        }
        if pa.2 < near {
            let t = (near - pa.2) / (pb.2 - pa.2);
            pa = (pa.0 + (pb.0 - pa.0) * t, pa.1 + (pb.1 - pa.1) * t, near);
        } else if pb.2 < near {
            let t = (near - pb.2) / (pa.2 - pb.2);
            pb = (pb.0 + (pa.0 - pb.0) * t, pb.1 + (pa.1 - pb.1) * t, near);
        }
        let sa = self.focal / pa.2;
        let sb = self.focal / pb.2;
        Some(((cx + pa.0 * sa, cy + pa.1 * sa), (cx + pb.0 * sb, cy + pb.1 * sb)))
    }
}
