//! Extended vector drawing primitives for ActionScript / Flash-style games:
//! outlines, rotated rounded boxes, horizontal & radial gradients, smooth arcs
//! and sectors, seamless polylines, quadratic/cubic Bézier curves, arbitrary
//! concave polygon fills, and affine-transformed paths.

use core::f32::consts::{PI, TAU};

use super::shapes::{along_segment, round_box_dist};
use super::{blend, mix, weight, Screen};
use crate::Transform;

impl Screen {
    /// A rounded box whose colour runs horizontally from `left` to `right`.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_grad_h(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, left: u32, right: u32, alpha: f32) {
        if left == right {
            return self.rect(x, y, w, h, r, left, alpha);
        }
        let k = self.k;
        let (x, y, w, h, r) = (self.sx(x), self.sy(y), w * k, h * k, r * k);
        if w <= 0.0 || h <= 0.0 || alpha <= 0.0 {
            return;
        }
        let r = r.min(w.min(h) / 2.0).max(0.0);
        let (cx, cy, hw, hh) = (x + w / 2.0, y + h / 2.0, w / 2.0 - r, h / 2.0 - r);
        let (x0, y0, x1, y1) = self.clipped(x, y, x + w, y + h);
        if x1 <= x0 {
            return;
        }
        let full = weight(1.0, alpha);
        let ri = r - 0.5;
        for (j, row) in self.rows(y0, y1) {
            let qy = (j as f32 + 0.5 - cy).abs() - hh;
            let (mut a, mut b) = (x1, x1);
            if qy <= ri {
                let e = hw + if qy <= 0.0 { ri } else { (ri * ri - qy * qy).sqrt() };
                a = ((cx - e - 0.5).ceil() as i32).clamp(x0, x1);
                b = (((cx + e - 0.5).floor() as i32) + 1).clamp(a, x1);
            }
            for i in x0..x1 {
                let t = (i as f32 + 0.5 - x) / w;
                let c = mix(right, left, t);
                if i >= a && i < b {
                    blend(&mut row[i as usize], c, full);
                } else {
                    let qx = (i as f32 + 0.5 - cx).abs() - hw;
                    let cov = (0.5 - round_box_dist(qx, qy, r)).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        blend(&mut row[i as usize], c, weight(cov, alpha));
                    }
                }
            }
        }
    }

    /// A rounded rectangle border `t` plan units thick, drawn inside `x, y, w, h`.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_outline(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: u32, alpha: f32) {
        if w <= 0.0 || h <= 0.0 || t <= 0.0 || alpha <= 0.0 {
            return;
        }
        if 2.0 * t >= w.min(h) {
            return self.rect(x, y, w, h, r, c, alpha);
        }
        let k = self.k;
        let (x, y, w, h) = (self.sx(x), self.sy(y), w * k, h * k);
        let t_px = t * k;
        let r_out = r.min(w.min(h) / 2.0).max(0.0) * k;
        let r_in = (r_out - t_px).clamp(0.0, (w.min(h) * 0.5 - t_px).max(0.0));
        let (cx, cy) = (x + w * 0.5, y + h * 0.5);
        let (hw_out, hh_out) = (w * 0.5 - r_out, h * 0.5 - r_out);
        let (hw_in, hh_in) = (w * 0.5 - t_px - r_in, h * 0.5 - t_px - r_in);
        let (x0, y0, x1, y1) = self.clipped(x, y, x + w, y + h);
        if x1 <= x0 {
            return;
        }
        for (j, row) in self.rows(y0, y1) {
            let ay = (j as f32 + 0.5 - cy).abs();
            let qy_out = ay - hh_out;
            let qy_in = ay - hh_in;
            for i in x0..x1 {
                let ax = (i as f32 + 0.5 - cx).abs();
                let d_in = round_box_dist(ax - hw_in, qy_in, r_in);
                if d_in <= -0.5 {
                    continue;
                }
                let d_out = round_box_dist(ax - hw_out, qy_out, r_out);
                let cov = (0.5 - d_out).clamp(0.0, 1.0) - (0.5 - d_in).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend(&mut row[i as usize], c, weight(cov, alpha));
                }
            }
        }
    }

    /// A rounded box `w` x `h` centred on `(cx, cy)` and turned clockwise by `angle` radians.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_turned(&mut self, cx: f32, cy: f32, w: f32, h: f32, r: f32, angle: f32, c: u32, alpha: f32) {
        if angle == 0.0 {
            return self.rect(cx - w * 0.5, cy - h * 0.5, w, h, r, c, alpha);
        }
        if w <= 0.0 || h <= 0.0 || alpha <= 0.0 {
            return;
        }
        let k = self.k;
        let (pcx, pcy) = (self.sx(cx), self.sy(cy));
        let (pw, ph) = (w * k, h * k);
        let r = r.min(w.min(h) * 0.5).max(0.0) * k;
        let (hw, hh) = (pw * 0.5 - r, ph * 0.5 - r);
        let (cos, sin) = (angle.cos(), angle.sin());
        let rx = (pw * 0.5) * cos.abs() + (ph * 0.5) * sin.abs();
        let ry = (pw * 0.5) * sin.abs() + (ph * 0.5) * cos.abs();
        let (x0, y0, x1, y1) = self.clipped(pcx - rx - 1.0, pcy - ry - 1.0, pcx + rx + 1.0, pcy + ry + 1.0);
        if x1 <= x0 {
            return;
        }
        for (j, row) in self.rows(y0, y1) {
            let py = j as f32 + 0.5 - pcy;
            for i in x0..x1 {
                let px = i as f32 + 0.5 - pcx;
                let qx = (px * cos + py * sin).abs() - hw;
                let qy = (-px * sin + py * cos).abs() - hh;
                let cov = (0.5 - round_box_dist(qx, qy, r)).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend(&mut row[i as usize], c, weight(cov, alpha));
                }
            }
        }
    }

    /// Radial gradient disc from `(inner_c, inner_a)` at the centre to `(outer_c, outer_a)` at radius `r`.
    #[allow(clippy::too_many_arguments)]
    pub fn disc_grad(&mut self, cx: f32, cy: f32, r: f32, inner_c: u32, outer_c: u32, inner_a: f32, outer_a: f32) {
        let r_px = r * self.k;
        if r_px <= 0.0 || (inner_a <= 0.0 && outer_a <= 0.0) {
            return;
        }
        let (pcx, pcy) = (self.sx(cx), self.sy(cy));
        let (x0, y0, x1, y1) = self.clipped(pcx - r_px - 1.0, pcy - r_px - 1.0, pcx + r_px + 1.0, pcy + r_px + 1.0);
        let inv_r = 1.0 / r_px;
        let out2 = (r_px + 0.5) * (r_px + 0.5);
        for (j, row) in self.rows(y0, y1) {
            let dy = j as f32 + 0.5 - pcy;
            for i in x0..x1 {
                let dx = i as f32 + 0.5 - pcx;
                let d2 = dx * dx + dy * dy;
                if d2 >= out2 {
                    continue;
                }
                let d = d2.sqrt();
                let cov = (r_px + 0.5 - d).clamp(0.0, 1.0);
                let t = (d * inv_r).clamp(0.0, 1.0);
                let a = inner_a + (outer_a - inner_a) * t;
                if cov > 0.0 && a > 0.0 {
                    let c = if inner_c == outer_c { inner_c } else { mix(outer_c, inner_c, t) };
                    blend(&mut row[i as usize], c, weight(cov, a));
                }
            }
        }
    }

    /// Circular arc stroke of centerline radius `r` and half-width `w`, from `a0` to `a1` radians (`y` down),
    /// with seamless anti-aliased round endcaps.
    #[allow(clippy::too_many_arguments)]
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, w: f32, c: u32, alpha: f32) {
        let span = (a1 - a0).abs();
        if r <= 0.0 || w <= 0.0 || span <= 0.0 || alpha <= 0.0 {
            return;
        }
        if span >= TAU - 1e-4 {
            return self.ring(cx, cy, r + w, 2.0 * w, c, alpha);
        }
        let (start, end) = if a1 >= a0 { (a0, a1) } else { (a1, a0) };
        let mid = 0.5 * (start + end);
        let half = 0.5 * (end - start);
        let (mc, ms) = (mid.cos(), mid.sin());
        let (hc, hs) = (half.cos(), half.sin());
        let r_px = r * self.k;
        let w_px = w * self.k;
        let (pcx, pcy) = (self.sx(cx), self.sy(cy));
        let bound = r_px + w_px + 1.0;
        let (x0, y0, x1, y1) = self.clipped(pcx - bound, pcy - bound, pcx + bound, pcy + bound);
        let (ex, ey) = (r_px * hc, r_px * hs);
        for (j, row) in self.rows(y0, y1) {
            let dy = j as f32 + 0.5 - pcy;
            for i in x0..x1 {
                let dx = i as f32 + 0.5 - pcx;
                let lx = dx * mc + dy * ms;
                let ly = (-dx * ms + dy * mc).abs();
                let dist = if hs * lx - hc * ly >= 0.0 {
                    ((dx * dx + dy * dy).sqrt() - r_px).abs()
                } else {
                    ((lx - ex) * (lx - ex) + (ly - ey) * (ly - ey)).sqrt()
                };
                let cov = (w_px + 0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend(&mut row[i as usize], c, weight(cov, alpha));
                }
            }
        }
    }

    /// Filled circular sector (pie wedge) of radius `r`, from `a0` to `a1` radians (`y` down).
    #[allow(clippy::too_many_arguments)]
    pub fn sector(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, c: u32, alpha: f32) {
        let span = (a1 - a0).abs();
        if r <= 0.0 || span <= 0.0 || alpha <= 0.0 {
            return;
        }
        if span >= TAU - 1e-4 {
            return self.disc(cx, cy, r, c, alpha);
        }
        let (start, end) = if a1 >= a0 { (a0, a1) } else { (a1, a0) };
        let mid = 0.5 * (start + end);
        let half = 0.5 * (end - start);
        let (mc, ms) = (mid.cos(), mid.sin());
        let (hc, hs) = (half.cos(), half.sin());
        let r_px = r * self.k;
        let (pcx, pcy) = (self.sx(cx), self.sy(cy));
        let (x0, y0, x1, y1) = self.clipped(pcx - r_px - 1.0, pcy - r_px - 1.0, pcx + r_px + 1.0, pcy + r_px + 1.0);
        let (ex, ey) = (r_px * hc, r_px * hs);
        let inv_r2 = if r_px > 1e-6 { 1.0 / (r_px * r_px) } else { 0.0 };
        for (j, row) in self.rows(y0, y1) {
            let dy = j as f32 + 0.5 - pcy;
            for i in x0..x1 {
                let dx = i as f32 + 0.5 - pcx;
                let d = (dx * dx + dy * dy).sqrt();
                if d > r_px + 1.0 {
                    continue;
                }
                let lx = dx * mc + dy * ms;
                let ly = (-dx * ms + dy * mc).abs();
                let inside_ang = hs * lx - hc * ly >= 0.0;
                let (_, d2_ray) = along_segment(0.0, 0.0, ex, ey, inv_r2, lx, ly);
                let d_ray = d2_ray.sqrt();
                let sd = if d <= r_px && inside_ang {
                    -((r_px - d).min(d_ray))
                } else if inside_ang {
                    d - r_px
                } else {
                    d_ray
                };
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                if cov > 0.0 {
                    blend(&mut row[i as usize], c, weight(cov, alpha));
                }
            }
        }
    }

    /// Multi-segment continuous stroke with round caps and joints and no overlap darkening.
    pub fn polyline(&mut self, pts: &[(f32, f32)], closed: bool, r: f32, c: u32, alpha: f32) {
        if pts.is_empty() || r <= 0.0 || alpha <= 0.0 {
            return;
        }
        if pts.len() == 1 {
            return self.disc(pts[0].0, pts[0].1, r, c, alpha);
        }
        let r_px = r * self.k;
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in pts {
            let (px, py) = (self.sx(x), self.sy(y));
            minx = minx.min(px);
            maxx = maxx.max(px);
            miny = miny.min(py);
            maxy = maxy.max(py);
        }
        let pad = r_px + 1.0;
        let (x0, y0, x1, y1) = self.clipped(minx - pad, miny - pad, maxx + pad, maxy + pad);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let segs = if closed { pts.len() } else { pts.len() - 1 };
        let mut cache: Vec<(f32, f32, f32, f32, f32)> = Vec::with_capacity(segs);
        for idx in 0..segs {
            let (a, b) = (pts[idx], pts[(idx + 1) % pts.len()]);
            let (ax, ay, bx, by) = (self.sx(a.0), self.sy(a.1), self.sx(b.0), self.sy(b.1));
            let (dx, dy) = (bx - ax, by - ay);
            let ll = dx * dx + dy * dy;
            let inv = if ll > 0.0 { 1.0 / ll } else { 0.0 };
            cache.push((ax, ay, dx, dy, inv));
        }
        let in2 = if r_px > 0.5 { (r_px - 0.5) * (r_px - 0.5) } else { 0.0 };
        let out2 = (r_px + 0.5) * (r_px + 0.5);
        let full = weight(1.0, alpha);
        for (j, row) in self.rows(y0, y1) {
            let py = j as f32 + 0.5;
            for i in x0..x1 {
                let px = i as f32 + 0.5;
                let mut best = out2;
                for &(ax, ay, dx, dy, inv) in &cache {
                    let (_, d2) = along_segment(ax, ay, dx, dy, inv, px, py);
                    if d2 < best {
                        best = d2;
                        if best <= in2 {
                            break;
                        }
                    }
                }
                if best >= out2 {
                    continue;
                }
                if best <= in2 {
                    blend(&mut row[i as usize], c, full);
                } else {
                    let cov = (r_px + 0.5 - best.sqrt()).clamp(0.0, 1.0);
                    blend(&mut row[i as usize], c, weight(cov, alpha));
                }
            }
        }
    }

    /// Quadratic Bézier curve (`p0`, control `p1`, `p2`) matching Flash `curveTo`, stroked cleanly.
    #[allow(clippy::too_many_arguments)]
    pub fn quad_bezier(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), r: f32, c: u32, alpha: f32) {
        let mut pts = Vec::with_capacity(17);
        pts.push(p0);
        subdivide_quad(p0, p1, p2, self.k, 0, &mut pts);
        self.polyline(&pts, false, r, c, alpha);
    }

    /// Cubic Bézier curve (`p0`, controls `p1`, `p2`, `p3`) stroked cleanly.
    #[allow(clippy::too_many_arguments)]
    pub fn cubic_bezier(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        r: f32,
        c: u32,
        alpha: f32,
    ) {
        let mut pts = Vec::with_capacity(25);
        pts.push(p0);
        subdivide_cubic(p0, p1, p2, p3, self.k, 0, &mut pts);
        self.polyline(&pts, false, r, c, alpha);
    }

    /// Filled arbitrary simple or concave polygon (3+ vertices, even-odd rule), anti-aliased.
    pub fn fill_poly(&mut self, pts: &[(f32, f32)], c: u32, alpha: f32) {
        let n = pts.len();
        if n < 3 || alpha <= 0.0 {
            return;
        }
        let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut sp: Vec<(f32, f32)> = Vec::with_capacity(n);
        for &(x, y) in pts {
            let (px, py) = (self.sx(x), self.sy(y));
            minx = minx.min(px);
            maxx = maxx.max(px);
            miny = miny.min(py);
            maxy = maxy.max(py);
            sp.push((px, py));
        }
        let (x0, y0, x1, y1) = self.clipped(minx - 1.0, miny - 1.0, maxx + 1.0, maxy + 1.0);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let span_w = (x1 - x0) as usize;
        let mut cov = vec![0.0f32; span_w];
        let mut xs: Vec<f32> = Vec::with_capacity(16);
        let full = weight(1.0, alpha);
        let sub_offs = [0.125f32, 0.375, 0.625, 0.875];
        for (j, row) in self.rows(y0, y1) {
            cov.fill(0.0);
            let jf = j as f32;
            for &off in &sub_offs {
                let sy = jf + off;
                xs.clear();
                let mut prev = sp[n - 1];
                for &cur in &sp {
                    if (prev.1 > sy) != (cur.1 > sy) {
                        let ix = prev.0 + (sy - prev.1) * (cur.0 - prev.0) / (cur.1 - prev.1);
                        xs.push(ix);
                    }
                    prev = cur;
                }
                if xs.len() < 2 {
                    continue;
                }
                xs.sort_by(f32::total_cmp);
                for pair in xs.chunks_exact(2) {
                    let xa = pair[0].max(x0 as f32);
                    let xb = pair[1].min(x1 as f32);
                    if xb <= xa {
                        continue;
                    }
                    let ia = (xa.floor() as i32).max(x0);
                    let ib = (xb.ceil() as i32).min(x1);
                    for i in ia..ib {
                        let seg = ((i as f32 + 1.0).min(xb) - (i as f32).max(xa)).clamp(0.0, 1.0);
                        cov[(i - x0) as usize] += seg * 0.25;
                    }
                }
            }
            for (idx, &v) in cov.iter().enumerate() {
                if v <= 0.0 {
                    continue;
                }
                let p = &mut row[x0 as usize + idx];
                if v >= 0.999 {
                    blend(p, c, full);
                } else {
                    blend(p, c, weight(v, alpha));
                }
            }
        }
    }

    /// Filled quadrilateral, anti-aliased.
    pub fn quad(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), c: u32, alpha: f32) {
        self.fill_poly(&[p0, p1, p2, p3], c, alpha);
    }

    /// Filled concave polygon transformed by a Flash [`Transform`].
    pub fn fill_poly_xf(&mut self, pts: &[(f32, f32)], xf: &Transform, c: u32, alpha: f32) {
        if pts.len() <= 32 {
            let mut buf = [(0.0f32, 0.0f32); 32];
            for (dst, &(x, y)) in buf.iter_mut().zip(pts.iter()) {
                *dst = xf.apply(x, y);
            }
            self.fill_poly(&buf[..pts.len()], c, alpha);
        } else {
            let mut tx: Vec<(f32, f32)> = Vec::with_capacity(pts.len());
            for &(x, y) in pts {
                tx.push(xf.apply(x, y));
            }
            self.fill_poly(&tx, c, alpha);
        }
    }

    /// Polyline transformed by a Flash [`Transform`].
    pub fn polyline_xf(&mut self, pts: &[(f32, f32)], closed: bool, xf: &Transform, r: f32, c: u32, alpha: f32) {
        if pts.len() <= 32 {
            let mut buf = [(0.0f32, 0.0f32); 32];
            for (dst, &(x, y)) in buf.iter_mut().zip(pts.iter()) {
                *dst = xf.apply(x, y);
            }
            self.polyline(&buf[..pts.len()], closed, r, c, alpha);
        } else {
            let mut tx: Vec<(f32, f32)> = Vec::with_capacity(pts.len());
            for &(x, y) in pts {
                tx.push(xf.apply(x, y));
            }
            self.polyline(&tx, closed, r, c, alpha);
        }
    }
}

fn subdivide_quad(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), k: f32, depth: u8, out: &mut Vec<(f32, f32)>) {
    let dx = p2.0 - p0.0;
    let dy = p2.1 - p0.1;
    let d2 = ((p1.0 - p2.0) * dy - (p1.1 - p2.1) * dx).abs();
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let err = (d2 / len) * k;
    if depth >= 6 || err <= 0.35 {
        out.push(p2);
        return;
    }
    let m01 = (0.5 * (p0.0 + p1.0), 0.5 * (p0.1 + p1.1));
    let m12 = (0.5 * (p1.0 + p2.0), 0.5 * (p1.1 + p2.1));
    let mid = (0.5 * (m01.0 + m12.0), 0.5 * (m01.1 + m12.1));
    subdivide_quad(p0, m01, mid, k, depth + 1, out);
    subdivide_quad(mid, m12, p2, k, depth + 1, out);
}

fn subdivide_cubic(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    k: f32,
    depth: u8,
    out: &mut Vec<(f32, f32)>,
) {
    let dx = p3.0 - p0.0;
    let dy = p3.1 - p0.1;
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let d1 = ((p1.0 - p3.0) * dy - (p1.1 - p3.1) * dx).abs();
    let d2 = ((p2.0 - p3.0) * dy - (p2.1 - p3.1) * dx).abs();
    let err = (d1.max(d2) / len) * k;
    if depth >= 6 || err <= 0.35 {
        out.push(p3);
        return;
    }
    let avg = |a: (f32, f32), b: (f32, f32)| (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let m01 = avg(p0, p1);
    let m12 = avg(p1, p2);
    let m23 = avg(p2, p3);
    let l1 = avg(m01, m12);
    let r1 = avg(m12, m23);
    let mid = avg(l1, r1);
    subdivide_cubic(p0, m01, l1, mid, k, depth + 1, out);
    subdivide_cubic(mid, r1, m23, p3, k, depth + 1, out);
}

#[allow(dead_code)]
const _PI_USED: f32 = PI;
