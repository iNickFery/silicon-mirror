#![allow(dead_code)]

use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, Paint, PathBuilder, Pixmap,
    Point, RadialGradient, SpreadMode, Stroke, Transform,
};

pub const AB_VOID: (u8, u8, u8) = (6, 8, 15);
pub const AB_HERO: (u8, u8, u8) = (255, 132, 24); // Signature vibrant orange hero
pub const AB_AI: (u8, u8, u8) = (0, 229, 255); // Cyan AI companion
pub const AB_BOSS: (u8, u8, u8) = (255, 56, 96); // Crimson/Coral rogue energy
pub const AB_GOLD: (u8, u8, u8) = (255, 200, 40);
pub const AB_PURPLE: (u8, u8, u8) = (156, 92, 255);
pub const AB_MINT: (u8, u8, u8) = (46, 236, 168);
pub const AB_CHALK: (u8, u8, u8) = (240, 244, 250);

#[derive(Clone, Copy)]
pub enum StickPose {
    Idle,
    Run,
    Jump,
    Surf,
    Attack,
    Whip,
    Shield,
    Knockback,
    Reach,
    Float,
}

pub fn draw_ab_bg(pixmap: &mut Pixmap, time: f32, grid_alpha: f32, tint: (u8, u8, u8), tf: Transform) {
    pixmap.fill(Color::from_rgba8(AB_VOID.0, AB_VOID.1, AB_VOID.2, 255));
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;

    if let Some(rect) = tiny_skia::Rect::from_xywh(0.0, 0.0, w, h) {
        let rad = w.max(h) * 0.72;
        if let Some(shader) = RadialGradient::new(
            Point::from_xy(w * 0.5, h * 0.5),
            Point::from_xy(w * 0.5, h * 0.5),
            rad,
            vec![
                GradientStop::new(0.0, rgba(lerp_rgb(AB_VOID, tint, 0.22), 0.85)),
                GradientStop::new(0.6, rgba(AB_VOID, 0.95)),
                GradientStop::new(1.0, rgba((2, 3, 7), 0.0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = shader;
            pixmap.fill_rect(rect, &paint, Transform::identity(), None);
        }
    }

    if grid_alpha > 0.004 {
        let step = 90.0;
        let mut pb = PathBuilder::new();
        let mut x = -540.0;
        while x <= VIRTUAL_W + 540.0 {
            pb.move_to(x, -360.0);
            pb.line_to(x, VIRTUAL_H + 360.0);
            x += step;
        }
        let mut y = -360.0;
        while y <= VIRTUAL_H + 360.0 {
            pb.move_to(-540.0, y);
            pb.line_to(VIRTUAL_W + 540.0, y);
            y += step;
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(rgba(tint, grid_alpha * 0.26));
            let stroke = Stroke { width: 1.0, ..Stroke::default() };
            pixmap.stroke_path(&path, &paint, &stroke, tf, None);
        }
    }

    // Sparse crisp dust particles for speed sense
    for i in 0..32u32 {
        let s = i * 61 + 7;
        let px = ((hash_f32(s) * (VIRTUAL_W + 400.0) + time * hash_signed(s + 1) * 18.0).rem_euclid(VIRTUAL_W + 400.0)) - 200.0;
        let py = ((hash_f32(s + 2) * (VIRTUAL_H + 300.0) - time * (8.0 + hash_f32(s + 3) * 12.0)).rem_euclid(VIRTUAL_H + 300.0)) - 150.0;
        draw_solid_circle(pixmap, px, py, 1.5 + hash_f32(s + 4) * 1.6, AB_CHALK, 0.14, true, tf);
    }
}

pub fn draw_stick_figure(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    col: (u8, u8, u8),
    pose: StickPose,
    phase: f32,
    facing_right: bool,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 || scale <= 0.02 {
        return;
    }
    let s = scale;
    let d = if facing_right { 1.0 } else { -1.0 };
    let sw = 6.8 * s;

    let (lean, hip_y, lk, lf, rk, rf, le, lh, re, rh) = match pose {
        StickPose::Idle => {
            let b = phase.sin() * 2.5 * s;
            (
                0.0,
                cy + b,
                (-9.0 * d, 22.0),
                (-12.0 * d, 44.0),
                (9.0 * d, 22.0),
                (12.0 * d, 44.0),
                (-16.0 * d, -14.0),
                (-22.0 * d, 6.0),
                (16.0 * d, -14.0),
                (22.0 * d, 4.0 + phase.cos() * 3.0),
            )
        }
        StickPose::Run => {
            let s1 = phase.sin();
            let c1 = phase.cos();
            let bob = (phase * 2.0).sin().abs() * -7.0 * s;
            (
                13.0 * d,
                cy + bob,
                (s1 * 20.0 * d, 19.0 - c1.max(0.0) * 9.0),
                (s1 * 32.0 * d - 10.0 * d, 39.0 - s1.max(0.0) * 16.0),
                (-s1 * 20.0 * d, 19.0 - (-c1).max(0.0) * 9.0),
                (-s1 * 32.0 * d - 10.0 * d, 39.0 - (-s1).max(0.0) * 16.0),
                (-s1 * 20.0 * d, -15.0),
                (-s1 * 32.0 * d + 8.0 * d, -28.0),
                (s1 * 20.0 * d, -15.0),
                (s1 * 32.0 * d + 8.0 * d, -28.0),
            )
        }
        StickPose::Jump => (
            6.0 * d,
            cy - 6.0 * s,
            (-18.0 * d, 14.0),
            (-28.0 * d, 26.0),
            (20.0 * d, 10.0),
            (12.0 * d, 26.0),
            (-22.0 * d, -34.0),
            (-32.0 * d, -52.0),
            (22.0 * d, -36.0),
            (32.0 * d, -54.0),
        ),
        StickPose::Surf => {
            let sway = phase.sin() * 4.5;
            (
                10.0 * d,
                cy + 4.0 * s,
                (-18.0 * d, 16.0),
                (-22.0 * d, 34.0),
                (16.0 * d, 18.0),
                (20.0 * d, 34.0),
                (-26.0 * d, -28.0 + sway),
                (-46.0 * d, -34.0 + sway),
                (26.0 * d, -24.0 - sway),
                (46.0 * d, -30.0 - sway),
            )
        }
        StickPose::Attack => {
            let swp = phase.clamp(0.0, 1.0);
            let arm_a = lerp(-2.2, 0.4, swp);
            (
                14.0 * d,
                cy + 2.0 * s,
                (-16.0 * d, 20.0),
                (-26.0 * d, 42.0),
                (18.0 * d, 18.0),
                (22.0 * d, 42.0),
                (-14.0 * d, -16.0),
                (-24.0 * d, -4.0),
                (arm_a.cos() * 22.0 * d, -28.0 + arm_a.sin() * 18.0),
                (arm_a.cos() * 46.0 * d, -28.0 + arm_a.sin() * 38.0),
            )
        }
        StickPose::Whip => (
            -6.0 * d,
            cy,
            (-18.0 * d, 20.0),
            (-24.0 * d, 42.0),
            (16.0 * d, 20.0),
            (22.0 * d, 42.0),
            (-22.0 * d, -24.0),
            (-36.0 * d, -12.0),
            (24.0 * d, -28.0),
            (46.0 * d, -30.0),
        ),
        StickPose::Shield => (
            -4.0 * d,
            cy + 2.0 * s,
            (-18.0 * d, 22.0),
            (-26.0 * d, 44.0),
            (18.0 * d, 20.0),
            (20.0 * d, 44.0),
            (-18.0 * d, -18.0),
            (-28.0 * d, -4.0),
            (22.0 * d, -26.0),
            (42.0 * d, -28.0),
        ),
        StickPose::Knockback => {
            let sp = phase;
            (
                -18.0 * d,
                cy,
                (-14.0 * d, 18.0),
                (-26.0 * d, 24.0),
                (14.0 * d, 16.0),
                (28.0 * d, 14.0),
                (-22.0 * d, -22.0 + sp.sin() * 8.0),
                (-38.0 * d, -34.0 + sp.sin() * 10.0),
                (20.0 * d, -24.0 - sp.sin() * 8.0),
                (36.0 * d, -36.0 - sp.sin() * 10.0),
            )
        }
        StickPose::Reach => (
            6.0 * d,
            cy,
            (-10.0 * d, 22.0),
            (-12.0 * d, 44.0),
            (10.0 * d, 22.0),
            (12.0 * d, 44.0),
            (-16.0 * d, -14.0),
            (-22.0 * d, 6.0),
            (22.0 * d, -28.0),
            (48.0 * d, -30.0),
        ),
        StickPose::Float => {
            let f = phase.sin() * 5.0;
            (
                -4.0 * d,
                cy + f,
                (-14.0 * d, 18.0),
                (-20.0 * d, 36.0),
                (14.0 * d, 16.0),
                (18.0 * d, 34.0),
                (-22.0 * d, -24.0 + f * 0.5),
                (-38.0 * d, -18.0 + f),
                (22.0 * d, -24.0 - f * 0.5),
                (38.0 * d, -18.0 - f),
            )
        }
    };

    let hip = (cx, hip_y);
    let shoulder = (cx + lean * s, hip_y - 32.0 * s);
    let head = (shoulder.0 + lean * 0.35 * s, shoulder.1 - 18.0 * s);

    draw_glow_circle(pixmap, shoulder.0, shoulder.1, 75.0 * s, col, alpha * 0.32, tf);

    let back_col = lerp_rgb(col, AB_VOID, 0.35);
    draw_line(pixmap, hip.0, hip.1, hip.0 + lk.0 * s, hip.1 + lk.1 * s, sw, back_col, alpha, false, tf);
    draw_line(pixmap, hip.0 + lk.0 * s, hip.1 + lk.1 * s, hip.0 + lf.0 * s, hip.1 + lf.1 * s, sw, back_col, alpha, false, tf);
    draw_line(pixmap, shoulder.0, shoulder.1, cx + le.0 * s, hip_y + le.1 * s, sw * 0.9, back_col, alpha, false, tf);
    draw_line(pixmap, cx + le.0 * s, hip_y + le.1 * s, cx + lh.0 * s, hip_y + lh.1 * s, sw * 0.9, back_col, alpha, false, tf);

    draw_line(pixmap, hip.0, hip.1, shoulder.0, shoulder.1, sw * 1.1, col, alpha, false, tf);

    draw_line(pixmap, hip.0, hip.1, hip.0 + rk.0 * s, hip.1 + rk.1 * s, sw, col, alpha, false, tf);
    draw_line(pixmap, hip.0 + rk.0 * s, hip.1 + rk.1 * s, hip.0 + rf.0 * s, hip.1 + rf.1 * s, sw, col, alpha, false, tf);
    draw_line(pixmap, shoulder.0, shoulder.1, cx + re.0 * s, hip_y + re.1 * s, sw * 0.9, col, alpha, false, tf);
    draw_line(pixmap, cx + re.0 * s, hip_y + re.1 * s, cx + rh.0 * s, hip_y + rh.1 * s, sw * 0.9, col, alpha, false, tf);

    // Classic hollow-or-solid Alan Becker Second-Coming style head (glowing ring + dark/solid center or solid luminous head)
    draw_solid_circle(pixmap, head.0, head.1, 16.5 * s, col, alpha, false, tf);
    draw_solid_circle(pixmap, head.0, head.1, 10.5 * s, AB_VOID, alpha * 0.9, false, tf);
    draw_ring(pixmap, head.0, head.1, 13.5 * s, 4.8 * s, col, alpha, true, tf);
}

pub fn draw_stick_reaction(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    sym: &str,
    col: (u8, u8, u8),
    pop: f32,
    tf: Transform,
) {
    if pop <= 0.01 {
        return;
    }
    let sc = ease_out_back(pop);
    draw_text_centered(pixmap, sym, x, y - 82.0 * sc, 20.0 * sc, 2.0, 2.5, col, pop, tf);
}

pub fn draw_explosion(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    max_r: f32,
    p: f32,
    col: (u8, u8, u8),
    tf: Transform,
) {
    if p <= 0.005 || p >= 0.995 {
        return;
    }
    let a = (1.0 - p).powi(2);
    let r = ease_out_expo(p) * max_r;
    draw_glow_circle(pixmap, cx, cy, r * 1.2, col, a * 0.75, tf);
    draw_ring(pixmap, cx, cy, r, 6.0 * a + 1.0, col, a, true, tf);
    draw_ring(pixmap, cx, cy, r * 0.68, 3.0 * a + 0.5, AB_CHALK, a * 0.8, true, tf);
    draw_anamorphic_flare(pixmap, cx, cy, r * 1.4, 4.0 * a + 1.0, col, a * 0.9, tf);
    for s in 0..12 {
        let ang = (s as f32 / 12.0) * TAU + 0.2;
        let r1 = r * 0.55;
        let r2 = r * (0.95 + (s % 3) as f32 * 0.14);
        draw_line(pixmap, cx + ang.cos() * r1, cy + ang.sin() * r1, cx + ang.cos() * r2, cy + ang.sin() * r2, 3.0 * a + 0.8, AB_CHALK, a, true, tf);
    }
}

pub fn draw_sine_whip(
    pixmap: &mut Pixmap,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    amp: f32,
    freq: f32,
    time: f32,
    col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx.hypot(dy).max(1.0);
    let nx = -dy / len;
    let ny = dx / len;
    let steps = 40;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let env = (u * PI).sin();
        let wave = (u * freq - time * 18.0).sin() * amp * env;
        let px = lerp(x1, x2, u) + nx * wave;
        let py = lerp(y1, y2, u) + ny * wave;
        if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
    }
    if let Some(p) = pb.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::Plus;
        paint.set_color(rgba(col, alpha));
        let stroke = Stroke { width: 4.2, line_cap: LineCap::Round, ..Stroke::default() };
        pixmap.stroke_path(&p, &paint, &stroke, tf, None);
    }
}

pub fn draw_black_hole(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    time: f32,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 || r <= 1.0 {
        return;
    }
    draw_glow_circle(pixmap, cx, cy, r * 3.2, AB_BOSS, alpha * 0.65, tf);
    draw_glow_circle(pixmap, cx, cy, r * 2.2, AB_GOLD, alpha * 0.55, tf);

    // Swirling accretion rings
    for ring in 0..4 {
        let fr = ring as f32;
        let rr = r * (1.25 + fr * 0.32);
        let a = time * (2.6 - fr * 0.4) + fr;
        let col = if ring % 2 == 0 { AB_GOLD } else { AB_BOSS };
        draw_arc(pixmap, cx, cy, rr, a, a + PI * 1.4, 3.2 - fr * 0.4, col, alpha * 0.85, true, tf);
    }

    // Event horizon pure pitch black core
    draw_solid_circle(pixmap, cx, cy, r, (0, 0, 0), alpha, false, tf);
    draw_ring(pixmap, cx, cy, r + 2.0, 2.5, AB_CHALK, alpha * 0.9, true, tf);
}

pub fn draw_omega_boss(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    corrupted: f32,
    time: f32,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let col = lerp_rgb(AB_AI, AB_BOSS, corrupted);
    let accent = lerp_rgb(AB_GOLD, AB_PURPLE, corrupted);

    draw_glow_circle(pixmap, cx, cy, r * 2.2, col, alpha * 0.55, tf);

    // 3 Counter-rotating octagonal / hexagonal armor rings
    for layer in 0..3 {
        let fl = layer as f32;
        let sides = if layer == 1 { 8 } else { 6 };
        let rr = r * (0.72 + fl * 0.28);
        let rot = time * (if layer % 2 == 0 { 0.8 } else { -1.1 }) * (1.0 + corrupted * 1.5);
        let mut pb = PathBuilder::new();
        for s in 0..=sides {
            let a = rot + (s as f32 / sides as f32) * TAU;
            let px = cx + a.cos() * rr;
            let py = cy + a.sin() * rr;
            if s == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.blend_mode = BlendMode::Plus;
            paint.set_color(rgba(if layer == 1 { accent } else { col }, alpha * 0.85));
            let stroke = Stroke { width: 4.0 - fl * 0.7, line_join: LineJoin::Round, ..Stroke::default() };
            pixmap.stroke_path(&p, &paint, &stroke, tf, None);
        }
    }

    // Menacing Core Pupil
    draw_solid_circle(pixmap, cx, cy, r * 0.38, (4, 5, 10), alpha, false, tf);
    draw_ring(pixmap, cx, cy, r * 0.38, 3.2, col, alpha, true, tf);
    draw_luminous_node(pixmap, cx, cy, r * 0.14, if corrupted > 0.4 { AB_BOSS } else { AB_CHALK }, alpha, tf);
}

pub fn draw_tesseract_4d(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    size: f32,
    t: f32,
    col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let xw_a = t * 0.7;
    let yw_a = t * 0.5;
    let xz_a = t * 0.4;

    let mut proj = [(0.0f32, 0.0f32); 16];
    for i in 0..16usize {
        let mut x = if i & 1 != 0 { 1.0f32 } else { -1.0 };
        let mut y = if i & 2 != 0 { 1.0f32 } else { -1.0 };
        let mut z = if i & 4 != 0 { 1.0f32 } else { -1.0 };
        let mut w = if i & 8 != 0 { 1.0f32 } else { -1.0 };

        // Rotate XW
        let nx = x * xw_a.cos() - w * xw_a.sin();
        let nw = x * xw_a.sin() + w * xw_a.cos();
        x = nx;
        w = nw;

        // Rotate YW
        let ny = y * yw_a.cos() - w * yw_a.sin();
        w = y * yw_a.sin() + w * yw_a.cos();
        y = ny;

        // Rotate XZ
        let nx2 = x * xz_a.cos() - z * xz_a.sin();
        z = x * xz_a.sin() + z * xz_a.cos();
        x = nx2;

        // 4D -> 3D stereographic projection
        let w_dist = 2.8 - w;
        let s4 = 1.8 / w_dist.max(0.6);
        let p3x = x * s4;
        let p3y = y * s4;
        let p3z = z * s4;

        // 3D -> 2D perspective
        let z_dist = 4.2 - p3z;
        let s3 = (size * 1.45) / z_dist.max(1.2);
        proj[i] = (cx + p3x * s3, cy + p3y * s3);
    }

    for i in 0..16usize {
        for bit in 0..4 {
            let j = i ^ (1 << bit);
            if j > i {
                let c = if bit == 3 { AB_GOLD } else { col };
                draw_line(pixmap, proj[i].0, proj[i].1, proj[j].0, proj[j].1, 1.8, c, alpha * 0.72, true, tf);
            }
        }
    }
    for &(px, py) in &proj {
        draw_luminous_node(pixmap, px, py, 3.0, AB_CHALK, alpha * 0.9, tf);
    }
}
