//! Tests for the extended engine primitives: geom, tween, fx, vector drawing,
//! camera scopes, controls, board arrow extensions, and wg_* ABI exports.

use core::f32::consts::{FRAC_PI_2, PI};
use wg::controls::{self, Icon};
use wg::fx::{Particles, Popups, Shake, Trail};
use wg::geom::{
    circle_vs_circle, circle_vs_rect, circle_vs_seg, closest_on_seg, dist_to_seg, obb_vs_obb, point_in_poly,
    seg_intersect, swept_circle_vs_seg,
};
use wg::grid::{bfs_flow, flood_region, flow_step, hex_neighbors};
use wg::tween;
use wg::{hex, hsv, unrgb, Board, Camera3D, Game, Input, Plain, Rect, Rng, Screen, Transform, Vec2};

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Save {
    opt: [i32; 1],
    pos: Vec2,
    box_r: Rect,
    best_seen: u32,
    zoom_calls: i32,
    wheel_sum: f32,
    dpr_seen: f32,
    cur: [i32; 2],
    grid: [i32; 4],
}
unsafe impl Plain for Save {}

struct ExtGame {
    s: Save,
    fx: Particles<16>,
    popups: Popups<8>,
    shake: Shake,
    trail: Trail<16>,
}

impl Game for ExtGame {
    type Save = Save;
    const PLAN: (f32, f32) = (400.0, 300.0);
    const CHOICES: &'static [i32] = &[2];

    fn new() -> Self {
        ExtGame {
            s: Save {
                pos: Vec2::new(100.0, 100.0),
                box_r: Rect::new(20.0, 20.0, 60.0, 40.0),
                dpr_seen: 1.0,
                ..Save::default()
            },
            fx: Particles::new(),
            popups: Popups::new(),
            shake: Shake::new(),
            trail: Trail::new(),
        }
    }

    fn save(&mut self) -> &mut Save {
        &mut self.s
    }

    fn options(&mut self) -> &mut [i32] {
        &mut self.s.opt
    }

    fn start(&mut self, _seed: u32) {
        let opt = self.s.opt;
        self.s = Save {
            opt,
            pos: Vec2::new(100.0, 100.0),
            box_r: Rect::new(20.0, 20.0, 60.0, 40.0),
            dpr_seen: 1.0,
            ..Save::default()
        };
        let mut rng = Rng::new(7);
        self.fx.reset();
        self.fx.burst(&mut rng, 200.0, 150.0, 8, 60.0, 4.0, 400, hex(0xffaa33), 50.0);
        self.popups.reset();
        self.popups.push("+100", 200.0, 120.0, 14.0, hex(0xffffff), 500);
        self.shake.reset();
        self.shake.trigger(4.0, 250);
        self.trail.reset();
        self.trail.push(100.0, 100.0, 2.0);
        self.trail.push(130.0, 110.0, 2.0);
        self.trail.push(160.0, 105.0, 2.0);
    }

    fn wheel(&mut self, lines: f32) -> u32 {
        self.s.wheel_sum += lines;
        wg::EV_BLIP
    }

    fn pinch(&mut self, _x: f32, _y: f32, spread: f32) -> u32 {
        if spread > 0.0 {
            self.s.zoom_calls += 1;
        }
        0
    }

    fn set_best(&mut self, best: u32) {
        self.s.best_seen = best;
    }

    fn best(&self) -> u32 {
        self.s.best_seen
    }

    fn dpr(&mut self, dpr: f32) {
        self.s.dpr_seen = dpr;
    }

    fn update(&mut self, input: &Input) -> u32 {
        self.fx.tick(input.dt);
        self.popups.tick(input.dt);
        self.shake.tick(input.dt);
        if input.pressed & wg::A != 0 {
            self.s.pos += Vec2::new(5.0, 0.0);
            self.trail.push(self.s.pos.x, self.s.pos.y, 2.0);
        }
        0
    }

    fn draw(&mut self, s: &mut Screen) {
        let (ox, oy) = self.shake.offset();
        s.with_offset(ox, oy, |s| {
            s.clear(hex(0x101824));
            s.rect_grad_h(10.0, 10.0, 120.0, 30.0, 6.0, hex(0x224488), hex(0x882244), 1.0);
            s.rect_outline(10.0, 50.0, 120.0, 40.0, 8.0, 3.0, hex(0xffd166), 1.0);
            s.rect_turned(200.0, 60.0, 70.0, 30.0, 6.0, 0.4, hex(0x44ddaa), 0.9);
            s.disc_grad(320.0, 60.0, 30.0, hex(0xffffff), hex(0x2255ff), 0.9, 0.0);
            s.arc(90.0, 150.0, 32.0, -FRAC_PI_2, PI, 4.0, hex(0xff6688), 1.0);
            s.sector(180.0, 150.0, 32.0, 0.0, 2.3, hex(0x66ccff), 0.85);
            s.quad_bezier((20.0, 220.0), (90.0, 170.0), (160.0, 220.0), 2.5, hex(0xaaff66), 1.0);
            s.cubic_bezier(
                (20.0, 260.0),
                (60.0, 210.0),
                (120.0, 290.0),
                (160.0, 240.0),
                2.0,
                hsv(0.75, 0.8, 0.95),
                1.0,
            );
            s.quad((290.0, 210.0), (350.0, 220.0), (340.0, 270.0), (280.0, 260.0), hex(0x33ddff), 0.9);
            // 10-vertex concave star
            let mut star = [(0.0f32, 0.0f32); 10];
            for (i, pt) in star.iter_mut().enumerate() {
                let a = i as f32 * PI / 5.0 - FRAC_PI_2;
                let r = if i % 2 == 0 { 36.0 } else { 15.0 };
                *pt = (270.0 + r * a.cos(), 160.0 + r * a.sin());
            }
            let xf = Transform::trs(10.0, 10.0, 0.15, 1.0, 1.0);
            s.fill_poly_xf(&star, &xf, hex(0xffcc33), 0.9);
            s.polyline_xf(&star, true, &xf, 1.5, hex(0xffffff), 1.0);
            self.trail.draw(s, 3.0, hex(0xff8844), 0.9);

            s.with_view(200.0, 150.0, 1.25, |s| {
                self.fx.draw(s);
                self.popups.draw(s);
            });
            let row = controls::row(&[Icon::FastForward, Icon::Pause, Icon::Restart], 390.0, 24.0);
            row.draw(s, Some(Icon::Pause), |_| true, 390.0);
        });
    }

    fn score(&self) -> u32 {
        self.s.best_seen
    }
}

impl Board for ExtGame {
    const ARROWS: bool = true;
    fn grid(&self) -> Option<(i32, i32)> {
        Some((2, 2))
    }
    fn cursor(&self) -> (i32, i32) {
        (self.s.cur[0], self.s.cur[1])
    }
    fn focus(&mut self, x: i32, y: i32) {
        self.s.cur = [x, y];
    }
    fn rect(&self) -> (f32, f32, f32) {
        (40.0, 40.0, 50.0)
    }
    fn cell(&self, x: i32, y: i32, out: &mut String) {
        out.push_str(if self.s.grid[(y * 2 + x) as usize] != 0 { "on" } else { "off" });
    }
    fn way(&self, dir: i32) -> &'static str {
        match dir {
            0 => "Slide up",
            1 => "Slide right",
            2 => "Slide down",
            _ => "Slide left",
        }
    }
    fn status(&self, out: &mut String) {
        out.push_str("ready");
    }
    fn keys(&self) -> &'static str {
        "Arrows slide"
    }
    fn act(&mut self, x: i32, y: i32, _a: i32, said: &mut String) -> u32 {
        self.s.grid[(y * 2 + x) as usize] ^= 1;
        said.push_str("toggled");
        wg::EV_BLIP
    }
}

wg::game!(ExtGame);
wg::board!(ExtGame);

#[test]
fn geom_and_transforms() {
    let a = Vec2::new(3.0, 4.0);
    assert!((a.len() - 5.0).abs() < 1e-5);
    assert!((a.norm().len() - 1.0).abs() < 1e-5);
    assert_eq!(Vec2::new(1.0, -2.0).reflect(Vec2::new(0.0, 1.0)), Vec2::new(1.0, 2.0));

    let xf = Transform::trs(10.0, 20.0, FRAC_PI_2, 2.0, 3.0);
    let inv = xf.invert().unwrap();
    let p = Vec2::new(4.0, -5.0);
    let back = inv.apply_vec(xf.apply_vec(p));
    assert!((back - p).len() < 1e-4);

    let (t, q) = closest_on_seg(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(3.0, 4.0));
    assert!((t - 0.3).abs() < 1e-5 && (q - Vec2::new(3.0, 0.0)).len() < 1e-5);
    assert!((dist_to_seg(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(3.0, 4.0)) - 4.0).abs() < 1e-5);

    let hit =
        seg_intersect(Vec2::new(0.0, 0.0), Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0), Vec2::new(10.0, 0.0)).unwrap();
    assert!((hit - Vec2::new(5.0, 5.0)).len() < 1e-5);

    assert!(circle_vs_circle(Vec2::new(0.0, 0.0), 5.0, Vec2::new(8.0, 0.0), 5.0).is_some());
    assert!(circle_vs_circle(Vec2::new(0.0, 0.0), 3.0, Vec2::new(8.0, 0.0), 3.0).is_none());
    assert!(circle_vs_rect(Vec2::new(15.0, 25.0), 6.0, Rect::new(20.0, 20.0, 40.0, 40.0)).is_some());
    assert!(circle_vs_seg(Vec2::new(5.0, 3.0), 4.0, Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0)).is_some());

    let (toi, n) = swept_circle_vs_seg(
        Vec2::new(5.0, -10.0),
        Vec2::new(5.0, 10.0),
        2.0,
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
    )
    .unwrap();
    assert!((toi - 0.4).abs() < 1e-4 && (n - Vec2::new(0.0, -1.0)).len() < 1e-4);

    assert!(obb_vs_obb(
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 5.0),
        0.3,
        Vec2::new(14.0, 2.0),
        Vec2::new(8.0, 5.0),
        -0.2
    )
    .is_some());
    assert!(obb_vs_obb(Vec2::new(0.0, 0.0), Vec2::new(4.0, 4.0), 0.0, Vec2::new(20.0, 0.0), Vec2::new(4.0, 4.0), 0.0)
        .is_none());

    let l_shape = [(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 10.0), (10.0, 20.0), (0.0, 20.0)];
    assert!(point_in_poly(Vec2::new(5.0, 15.0), &l_shape));
    assert!(!point_in_poly(Vec2::new(15.0, 15.0), &l_shape));
}

#[test]
fn tweens_and_colors() {
    assert_eq!(tween::linear(0.5), 0.5);
    assert_eq!(tween::in_quad(0.0), 0.0);
    assert_eq!(tween::out_quad(1.0), 1.0);
    assert_eq!(tween::out_elastic(0.0), 0.0);
    assert_eq!(tween::out_elastic(1.0), 1.0);
    assert!((tween::out_bounce(1.0) - 1.0).abs() < 1e-5);
    assert!((tween::angle_diff(0.1, -0.1) + 0.2).abs() < 1e-5);
    let red = hsv(0.0, 1.0, 1.0);
    assert_eq!(unrgb(red), (255, 0, 0));
    assert_eq!(unrgb(hsv(1.0 / 3.0, 1.0, 1.0)), (0, 255, 0));
}

#[test]
fn runtime_exports_and_vector_render() {
    wg_init(42);
    wg_resize(400, 300);
    wg_dpr(200);
    assert_eq!(wg_best(1234), 1234);
    assert_eq!(wg_best(-1), 1234);
    wg_wheel(150);
    wg_pinch(200, 150, 100);
    assert_eq!(wg_frame(wg::A as i32, 16), wg::EV_BLIP as i32);
    assert_eq!(wg_drawn(), 1);
    assert_eq!(wg_a11y_arrows(), 1);
    let n = wg_a11y_text(4, 1, 0) as usize;
    let way = String::from_utf8(unsafe { std::slice::from_raw_parts(wg_a11y_buf(), n) }.to_vec()).unwrap();
    assert_eq!(way, "Slide right");

    let px = unsafe { std::slice::from_raw_parts(wg_fb(), (wg_w() * wg_h()) as usize) };
    let mut uniq = px.to_vec();
    uniq.sort_unstable();
    uniq.dedup();
    assert!(uniq.len() >= 16, "expected rich vector colors, got {}", uniq.len());
}

#[test]
fn camera3d_and_trail() {
    let mut cam = Camera3D::new([0.0, -2.0, 0.0], 200.0, 1.0);
    let (sx, sy, scale) = cam.project(2.0, 0.0, 10.0, 200.0, 150.0).unwrap();
    assert!((scale - 20.0).abs() < 1e-4);
    assert!((sx - 240.0).abs() < 1e-4 && (sy - 190.0).abs() < 1e-4);
    assert!(cam.project(0.0, 0.0, 0.5, 200.0, 150.0).is_none());

    // Clip segment crossing the near plane
    let (a, b) = cam.project_seg([1.0, -2.0, -1.0], [1.0, -2.0, 3.0], 200.0, 150.0).unwrap();
    assert!((a.0 - 400.0).abs() < 1e-3 && (b.0 - 266.6667).abs() < 1e-2);
    assert!(cam.project_seg([0.0, 0.0, -5.0], [1.0, 0.0, -2.0], 200.0, 150.0).is_none());

    cam.roll = 0.25;
    let (rx, ry, rz) = cam.to_cam(3.0, -2.0, 10.0);
    assert!((rz - 10.0).abs() < 1e-4);
    assert!((rx * rx + ry * ry - 9.0).abs() < 1e-4);

    let mut trail = Trail::<4>::new();
    assert!(trail.is_empty());
    trail.push(10.0, 10.0, 3.0);
    trail.push(11.0, 10.5, 3.0); // ignored, too close
    assert_eq!(trail.len(), 1);
    trail.push(20.0, 10.0, 3.0);
    trail.push(30.0, 10.0, 3.0);
    trail.push(40.0, 10.0, 3.0);
    trail.push(50.0, 10.0, 3.0);
    assert_eq!(trail.len(), 4);
    trail.reset();
    assert_eq!(trail.len(), 0);
}

#[test]
fn grid_flow_flood_and_hex() {
    // 4x3 grid with wall at x=1, y=0..2 -> only bottom row open at x=1, y=2
    let mut dist = [0i32; 12];
    let reachable = bfs_flow(4, 3, |x, y| x == 1 && y < 2, &[(3, 0)], &mut dist);
    assert_eq!(reachable, 10);
    assert_eq!(dist[3], 0);
    assert_eq!(dist[1], -1);
    // From (0, 0), must go down (0,1)->(0,2)->(1,2)
    assert_eq!(flow_step(4, 3, &dist, 0, 0), Some((0, 1)));
    assert_eq!(flow_step(4, 3, &dist, 3, 0), None);
    assert_eq!(flow_step(4, 3, &dist, 1, 0), None);

    // Flood fill separated by a diagonal-safe 4-connected wall at x=2
    let mut visited = [0u8; 12];
    let count = flood_region(4, 3, &[(0, 0)], |x, _y| x != 2, &mut visited);
    assert_eq!(count, 6);
    assert_eq!(visited[0], 1);
    assert_eq!(visited[3], 0);

    // Offset hex neighbors symmetry check
    let nbrs_even = hex_neighbors(2, 2, true);
    assert!(nbrs_even.contains(&(1, 1)) && nbrs_even.contains(&(2, 1)));
    let nbrs_odd = hex_neighbors(1, 1, true);
    assert!(nbrs_odd.contains(&(2, 2)));
}
