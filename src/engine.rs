#![allow(dead_code)]

use std::f32::consts::PI;
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint,
    PathBuilder, Pixmap, Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

pub const VIRTUAL_W: f32 = 1920.0;
pub const VIRTUAL_H: f32 = 1080.0;
pub const CX: f32 = VIRTUAL_W * 0.5;
pub const CY: f32 = VIRTUAL_H * 0.5;

pub const BG_DEEP: (u8, u8, u8) = (5, 7, 13);
pub const BG_DARK: (u8, u8, u8) = (9, 13, 22);
pub const BG_MID: (u8, u8, u8) = (18, 25, 44);
pub const CYAN: (u8, u8, u8) = (0, 229, 255);
pub const PURPLE: (u8, u8, u8) = (123, 44, 191);
pub const AMBER: (u8, u8, u8) = (255, 183, 3);
pub const CORAL: (u8, u8, u8) = (255, 77, 109);
pub const WHITE: (u8, u8, u8) = (237, 242, 244);

#[inline]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn sub_t(t: f32, start: f32, end: f32) -> f32 {
    if (end - start).abs() < 1e-6 {
        return if t >= end { 1.0 } else { 0.0 };
    }
    clamp01((t - start) / (end - start))
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = sub_t(x, edge0, edge1);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn ease_out_expo(t: f32) -> f32 {
    let t = clamp01(t);
    if t >= 1.0 {
        1.0
    } else {
        1.0 - 2.0f32.powf(-10.0 * t)
    }
}

#[inline]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = clamp01(t);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
    }
}

#[inline]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = clamp01(t);
    1.0 - (1.0 - t).powi(3)
}

#[inline]
pub fn ease_in_cubic(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * t
}

#[inline]
pub fn ease_out_back(t: f32) -> f32 {
    let t = clamp01(t);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

#[inline]
pub fn hash_u32(mut x: u32) -> u32 {
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

#[inline]
pub fn hash_f32(seed: u32) -> f32 {
    (hash_u32(seed) & 0x00ff_ffff) as f32 / 16_777_216.0
}

#[inline]
pub fn hash_signed(seed: u32) -> f32 {
    hash_f32(seed) * 2.0 - 1.0
}

#[inline]
pub fn rgba(rgb: (u8, u8, u8), alpha: f32) -> Color {
    let a = (clamp01(alpha) * 255.0).round() as u8;
    Color::from_rgba8(rgb.0, rgb.1, rgb.2, a)
}

#[inline]
pub fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let t = clamp01(t);
    (
        lerp(a.0 as f32, b.0 as f32, t).round() as u8,
        lerp(a.1 as f32, b.1 as f32, t).round() as u8,
        lerp(a.2 as f32, b.2 as f32, t).round() as u8,
    )
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub rot_deg: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: CX,
            y: CY,
            zoom: 1.0,
            rot_deg: 0.0,
        }
    }
}

impl Camera {
    pub fn with_shake(mut self, time: f32, intensity: f32) -> Self {
        if intensity > 0.01 {
            let sx = (time * 67.0).sin() * 0.65 + (time * 113.0).cos() * 0.35;
            let sy = (time * 79.0).cos() * 0.65 + (time * 131.0).sin() * 0.35;
            self.x += sx * intensity;
            self.y += sy * intensity;
            self.rot_deg += (time * 53.0).sin() * (intensity * 0.04);
        }
        self
    }

    pub fn to_transform(&self, pixmap_w: u32, pixmap_h: u32) -> Transform {
        let sx = pixmap_w as f32 / VIRTUAL_W;
        let sy = pixmap_h as f32 / VIRTUAL_H;
        Transform::from_translate(-self.x, -self.y)
            .post_concat(Transform::from_rotate(-self.rot_deg))
            .post_scale(self.zoom * sx, self.zoom * sy)
            .post_translate(pixmap_w as f32 * 0.5, pixmap_h as f32 * 0.5)
    }
}

pub fn draw_background(pixmap: &mut Pixmap, time: f32, grid_alpha: f32, tf: Transform) {
    pixmap.fill(Color::from_rgba8(BG_DEEP.0, BG_DEEP.1, BG_DEEP.2, 255));

    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;

    if let Some(rect) = Rect::from_xywh(0.0, 0.0, w, h) {
        let radius = w.max(h) * 0.75;
        let drift_x = w * (0.5 + 0.03 * (time * 0.17).sin());
        let drift_y = h * (0.48 + 0.025 * (time * 0.21).cos());
        if let Some(shader) = RadialGradient::new(
            Point::from_xy(drift_x, drift_y),
            Point::from_xy(drift_x, drift_y),
            radius,
            vec![
                GradientStop::new(0.0, Color::from_rgba8(BG_MID.0, BG_MID.1, BG_MID.2, 185)),
                GradientStop::new(0.5, Color::from_rgba8(BG_DARK.0, BG_DARK.1, BG_DARK.2, 220)),
                GradientStop::new(1.0, Color::from_rgba8(BG_DEEP.0, BG_DEEP.1, BG_DEEP.2, 0)),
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
        let step = 80.0;
        let pulse = 0.85 + 0.15 * (time * 1.1).sin();
        let line_a = grid_alpha * 0.34 * pulse;

        let mut pb = PathBuilder::new();
        let mut x = -320.0;
        while x <= VIRTUAL_W + 320.0 {
            pb.move_to(x, -240.0);
            pb.line_to(x, VIRTUAL_H + 240.0);
            x += step;
        }
        let mut y = -240.0;
        while y <= VIRTUAL_H + 240.0 {
            pb.move_to(-320.0, y);
            pb.line_to(VIRTUAL_W + 320.0, y);
            y += step;
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(rgba(CYAN, line_a));
            let stroke = Stroke {
                width: 1.0,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, tf, None);
        }

        let mut cross_pb = PathBuilder::new();
        let mut gx = -320.0;
        while gx <= VIRTUAL_W + 320.0 {
            let mut gy = -240.0;
            while gy <= VIRTUAL_H + 240.0 {
                cross_pb.move_to(gx - 3.2, gy);
                cross_pb.line_to(gx + 3.2, gy);
                cross_pb.move_to(gx, gy - 3.2);
                cross_pb.line_to(gx, gy + 3.2);
                gy += step * 2.0;
            }
            gx += step * 2.0;
        }
        if let Some(cross_path) = cross_pb.finish() {
            let mut dot_paint = Paint::default();
            dot_paint.anti_alias = true;
            dot_paint.blend_mode = BlendMode::Plus;
            dot_paint.set_color(rgba(CYAN, grid_alpha * 0.95 * pulse));
            let stroke = Stroke {
                width: 1.4,
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&cross_path, &dot_paint, &stroke, tf, None);
        }
    }

    draw_ambient_dust(pixmap, time, tf);
}

pub fn draw_ambient_dust(pixmap: &mut Pixmap, time: f32, tf: Transform) {
    let count = 56u32;
    for i in 0..count {
        let s = i * 47 + 13;
        let base_x = hash_f32(s) * (VIRTUAL_W + 360.0) - 180.0;
        let base_y = hash_f32(s + 1) * (VIRTUAL_H + 240.0) - 120.0;
        let vx = hash_signed(s + 2) * 14.0;
        let vy = -6.0 - hash_f32(s + 3) * 16.0;

        let span_w = VIRTUAL_W + 360.0;
        let span_h = VIRTUAL_H + 240.0;
        let px = ((base_x + time * vx + 180.0).rem_euclid(span_w)) - 180.0;
        let py = ((base_y + time * vy + 120.0).rem_euclid(span_h)) - 120.0;

        let twinkle = 0.45 + 0.55 * (time * (1.2 + hash_f32(s + 4) * 1.8) + i as f32).sin();
        let radius = 1.6 + hash_f32(s + 5) * 4.5;
        let col = match i % 4 {
            0 => CYAN,
            1 => PURPLE,
            2 => AMBER,
            _ => WHITE,
        };
        let alpha = (0.06 + hash_f32(s + 6) * 0.11) * twinkle;
        draw_glow_circle(pixmap, px, py, radius * 3.2, col, alpha, tf);
    }
}

pub fn draw_vignette(pixmap: &mut Pixmap, strength: f32) {
    if strength <= 0.005 {
        return;
    }
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let Some(rect) = Rect::from_xywh(0.0, 0.0, w, h) else {
        return;
    };
    let radius = w.hypot(h) * 0.54;
    let Some(shader) = RadialGradient::new(
        Point::from_xy(w * 0.5, h * 0.5),
        Point::from_xy(w * 0.5, h * 0.5),
        radius,
        vec![
            GradientStop::new(0.45, Color::from_rgba8(0, 0, 0, 0)),
            GradientStop::new(
                0.82,
                Color::from_rgba8(2, 3, 7, (clamp01(strength * 0.48) * 255.0) as u8),
            ),
            GradientStop::new(
                1.0,
                Color::from_rgba8(1, 2, 5, (clamp01(strength * 0.88) * 255.0) as u8),
            ),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };
    let mut paint = Paint::default();
    paint.blend_mode = BlendMode::SourceOver;
    paint.shader = shader;
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

pub fn draw_anamorphic_flare(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    half_w: f32,
    thickness: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if half_w <= 2.0 || thickness <= 0.2 || alpha <= 0.003 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(x - half_w, y);
    pb.quad_to(x, y - thickness, x + half_w, y);
    pb.quad_to(x, y + thickness, x - half_w, y);
    pb.close();

    let Some(path) = pb.finish() else {
        return;
    };
    let Some(shader) = LinearGradient::new(
        Point::from_xy(x - half_w, y),
        Point::from_xy(x + half_w, y),
        vec![
            GradientStop::new(0.0, rgba(rgb, 0.0)),
            GradientStop::new(0.35, rgba(rgb, alpha * 0.45)),
            GradientStop::new(0.5, rgba(WHITE, alpha)),
            GradientStop::new(0.65, rgba(rgb, alpha * 0.45)),
            GradientStop::new(1.0, rgba(rgb, 0.0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };

    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = BlendMode::Plus;
    paint.shader = shader;
    pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
}

pub fn draw_star_flare(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    size: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if size <= 1.0 || alpha <= 0.003 {
        return;
    }
    let pinch = size * 0.14;
    let mut pb = PathBuilder::new();
    pb.move_to(x, y - size);
    pb.quad_to(x + pinch, y - pinch, x + size, y);
    pb.quad_to(x + pinch, y + pinch, x, y + size);
    pb.quad_to(x - pinch, y + pinch, x - size, y);
    pb.quad_to(x - pinch, y - pinch, x, y - size);
    pb.close();

    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::Plus;
        paint.set_color(rgba(rgb, alpha * 0.72));
        pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }

    let inner = size * 0.55;
    let inner_pinch = inner * 0.12;
    let mut pb2 = PathBuilder::new();
    pb2.move_to(x, y - inner);
    pb2.quad_to(x + inner_pinch, y - inner_pinch, x + inner, y);
    pb2.quad_to(x + inner_pinch, y + inner_pinch, x, y + inner);
    pb2.quad_to(x - inner_pinch, y + inner_pinch, x - inner, y);
    pb2.quad_to(x - inner_pinch, y - inner_pinch, x, y - inner);
    pb2.close();
    if let Some(path2) = pb2.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::Plus;
        paint.set_color(rgba(WHITE, alpha * 0.9));
        pixmap.fill_path(&path2, &paint, FillRule::Winding, tf, None);
    }
}

pub fn draw_hud_brackets(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    corner: f32,
    stroke_w: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if w <= 2.0 || h <= 2.0 || alpha <= 0.003 {
        return;
    }
    let c = corner.min(w * 0.4).min(h * 0.4);
    let mut pb = PathBuilder::new();
    // Top-left
    pb.move_to(x, y + c);
    pb.line_to(x, y);
    pb.line_to(x + c, y);
    // Top-right
    pb.move_to(x + w - c, y);
    pb.line_to(x + w, y);
    pb.line_to(x + w, y + c);
    // Bottom-right
    pb.move_to(x + w, y + h - c);
    pb.line_to(x + w, y + h);
    pb.line_to(x + w - c, y + h);
    // Bottom-left
    pb.move_to(x + c, y + h);
    pb.line_to(x, y + h);
    pb.line_to(x, y + h - c);

    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::Plus;
        paint.set_color(rgba(rgb, alpha));
        let stroke = Stroke {
            width: stroke_w,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, tf, None);
    }
}

pub fn draw_glow_circle(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    radius: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if radius <= 0.5 || alpha <= 0.002 {
        return;
    }
    let Some(path) = PathBuilder::from_circle(x, y, radius) else {
        return;
    };
    let core_rgb = lerp_rgb(rgb, WHITE, 0.45);
    let Some(shader) = RadialGradient::new(
        Point::from_xy(x, y),
        Point::from_xy(x, y),
        radius,
        vec![
            GradientStop::new(0.0, rgba(core_rgb, alpha)),
            GradientStop::new(0.32, rgba(rgb, alpha * 0.52)),
            GradientStop::new(0.7, rgba(rgb, alpha * 0.14)),
            GradientStop::new(1.0, rgba(rgb, 0.0)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };

    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = BlendMode::Plus;
    paint.shader = shader;
    pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
}

pub fn draw_luminous_node(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    core_radius: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if core_radius <= 0.2 || alpha <= 0.003 {
        return;
    }
    draw_glow_circle(pixmap, x, y, core_radius * 4.2, rgb, alpha * 0.55, tf);
    draw_solid_circle(pixmap, x, y, core_radius, rgb, alpha, true, tf);
    draw_solid_circle(
        pixmap,
        x,
        y,
        core_radius * 0.52,
        WHITE,
        alpha * 0.95,
        true,
        tf,
    );
}

pub fn draw_solid_circle(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    radius: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if radius <= 0.15 || alpha <= 0.002 {
        return;
    }
    let Some(path) = PathBuilder::from_circle(x, y, radius) else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
}

pub fn draw_ring(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    radius: f32,
    width: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if radius <= 0.5 || width <= 0.05 || alpha <= 0.002 {
        return;
    }
    let Some(path) = PathBuilder::from_circle(x, y, radius) else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));

    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

pub fn draw_line(
    pixmap: &mut Pixmap,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    width: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if width <= 0.05 || alpha <= 0.002 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(x1, y1);
    pb.line_to(x2, y2);
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

pub fn draw_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if w <= 0.5 || h <= 0.5 || alpha <= 0.002 {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();

    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
}

pub fn stroke_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    stroke_w: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if w <= 0.5 || h <= 0.5 || stroke_w <= 0.05 || alpha <= 0.002 {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();

    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    let stroke = Stroke {
        width: stroke_w,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

#[inline]
pub fn eval_cubic(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    t: f32,
) -> (f32, f32) {
    let u = 1.0 - t;
    let tt = t * t;
    let uu = u * u;
    let uuu = uu * u;
    let ttt = tt * t;
    let x = uuu * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + ttt * p3.0;
    let y = uuu * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + ttt * p3.1;
    (x, y)
}

pub fn draw_cubic_bezier(
    pixmap: &mut Pixmap,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    width: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if width <= 0.05 || alpha <= 0.002 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(p0.0, p0.1);
    pb.cubic_to(p1.0, p1.1, p2.0, p2.1, p3.0, p3.1);
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

pub fn draw_gradient_cubic(
    pixmap: &mut Pixmap,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    width: f32,
    rgb_start: (u8, u8, u8),
    rgb_end: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if width <= 0.05 || alpha <= 0.002 {
        return;
    }
    let dx = p3.0 - p0.0;
    let dy = p3.1 - p0.1;
    if dx * dx + dy * dy < 1.0 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(p0.0, p0.1);
    pb.cubic_to(p1.0, p1.1, p2.0, p2.1, p3.0, p3.1);
    let Some(path) = pb.finish() else {
        return;
    };
    let Some(shader) = LinearGradient::new(
        Point::from_xy(p0.0, p0.1),
        Point::from_xy(p3.0, p3.1),
        vec![
            GradientStop::new(0.0, rgba(rgb_start, alpha)),
            GradientStop::new(0.5, rgba(lerp_rgb(rgb_start, rgb_end, 0.5), alpha)),
            GradientStop::new(1.0, rgba(rgb_end, alpha)),
        ],
        SpreadMode::Pad,
        Transform::identity(),
    ) else {
        return;
    };

    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.shader = shader;
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

pub fn draw_screen_overlay(pixmap: &mut Pixmap, rgb: (u8, u8, u8), alpha: f32, additive: bool) {
    if alpha <= 0.002 {
        return;
    }
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let Some(rect) = Rect::from_xywh(0.0, 0.0, w, h) else {
        return;
    };
    let mut paint = Paint::default();
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

pub fn project_3d(
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
    pitch: f32,
    fov: f32,
    cam_dist: f32,
) -> (f32, f32, f32) {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let x1 = x * cy - z * sy;
    let z1 = x * sy + z * cy;

    let cp = pitch.cos();
    let sp = pitch.sin();
    let y2 = y * cp - z1 * sp;
    let z2 = y * sp + z1 * cp;

    let depth = (cam_dist + z2).max(80.0);
    let scale = fov / depth;
    (CX + x1 * scale, CY + y2 * scale, scale)
}

pub fn draw_arc(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    width: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    additive: bool,
    tf: Transform,
) {
    if radius <= 0.5 || alpha <= 0.002 || (end_angle - start_angle).abs() < 1e-4 {
        return;
    }
    let steps = (((end_angle - start_angle).abs() / PI) * 48.0).clamp(8.0, 96.0) as usize;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let frac = i as f32 / steps as f32;
        let a = lerp(start_angle, end_angle, frac);
        let px = cx + a.cos() * radius;
        let py = cy + a.sin() * radius;
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    let Some(path) = pb.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = if additive {
        BlendMode::Plus
    } else {
        BlendMode::SourceOver
    };
    paint.set_color(rgba(rgb, alpha));
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

fn push_glyph(pb: &mut PathBuilder, ch: char, ox: f32, oy: f32, gw: f32, gh: f32) {
    let seg = |pb: &mut PathBuilder, pts: &[(f32, f32)]| {
        if pts.is_empty() {
            return;
        }
        pb.move_to(ox + pts[0].0 * gw, oy + pts[0].1 * gh);
        for &(px, py) in &pts[1..] {
            pb.line_to(ox + px * gw, oy + py * gh);
        }
    };

    match ch.to_ascii_uppercase() {
        'A' => {
            seg(pb, &[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)]);
            seg(pb, &[(0.18, 0.65), (0.82, 0.65)]);
        }
        'B' => {
            seg(
                pb,
                &[
                    (0.0, 1.0),
                    (0.0, 0.0),
                    (0.72, 0.0),
                    (0.92, 0.14),
                    (0.92, 0.36),
                    (0.72, 0.48),
                    (0.0, 0.48),
                ],
            );
            seg(
                pb,
                &[
                    (0.72, 0.48),
                    (0.96, 0.62),
                    (0.96, 0.86),
                    (0.72, 1.0),
                    (0.0, 1.0),
                ],
            );
        }
        'C' => {
            seg(
                pb,
                &[
                    (0.94, 0.16),
                    (0.72, 0.0),
                    (0.28, 0.0),
                    (0.02, 0.2),
                    (0.02, 0.8),
                    (0.28, 1.0),
                    (0.72, 1.0),
                    (0.94, 0.84),
                ],
            );
        }
        'D' => {
            seg(
                pb,
                &[
                    (0.0, 0.0),
                    (0.0, 1.0),
                    (0.62, 1.0),
                    (0.96, 0.78),
                    (0.96, 0.22),
                    (0.62, 0.0),
                    (0.0, 0.0),
                ],
            );
        }
        'E' => {
            seg(pb, &[(0.92, 0.0), (0.0, 0.0), (0.0, 1.0), (0.92, 1.0)]);
            seg(pb, &[(0.0, 0.49), (0.72, 0.49)]);
        }
        'F' => {
            seg(pb, &[(0.92, 0.0), (0.0, 0.0), (0.0, 1.0)]);
            seg(pb, &[(0.0, 0.49), (0.72, 0.49)]);
        }
        'G' => {
            seg(
                pb,
                &[
                    (0.94, 0.16),
                    (0.72, 0.0),
                    (0.28, 0.0),
                    (0.02, 0.2),
                    (0.02, 0.8),
                    (0.28, 1.0),
                    (0.76, 1.0),
                    (0.96, 0.82),
                    (0.96, 0.54),
                    (0.54, 0.54),
                ],
            );
        }
        'H' => {
            seg(pb, &[(0.0, 0.0), (0.0, 1.0)]);
            seg(pb, &[(1.0, 0.0), (1.0, 1.0)]);
            seg(pb, &[(0.0, 0.49), (1.0, 0.49)]);
        }
        'I' => {
            seg(pb, &[(0.5, 0.0), (0.5, 1.0)]);
        }
        'J' => {
            seg(
                pb,
                &[
                    (0.82, 0.0),
                    (0.82, 0.78),
                    (0.58, 1.0),
                    (0.26, 1.0),
                    (0.06, 0.78),
                ],
            );
        }
        'K' => {
            seg(pb, &[(0.0, 0.0), (0.0, 1.0)]);
            seg(pb, &[(0.95, 0.0), (0.0, 0.54), (0.98, 1.0)]);
        }
        'L' => {
            seg(pb, &[(0.0, 0.0), (0.0, 1.0), (0.9, 1.0)]);
        }
        'M' => {
            seg(
                pb,
                &[(0.0, 1.0), (0.0, 0.0), (0.5, 0.55), (1.0, 0.0), (1.0, 1.0)],
            );
        }
        'N' => {
            seg(pb, &[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)]);
        }
        'O' => {
            seg(
                pb,
                &[
                    (0.28, 0.0),
                    (0.72, 0.0),
                    (0.98, 0.22),
                    (0.98, 0.78),
                    (0.72, 1.0),
                    (0.28, 1.0),
                    (0.02, 0.78),
                    (0.02, 0.22),
                    (0.28, 0.0),
                ],
            );
        }
        'P' => {
            seg(
                pb,
                &[
                    (0.0, 1.0),
                    (0.0, 0.0),
                    (0.72, 0.0),
                    (0.96, 0.14),
                    (0.96, 0.38),
                    (0.72, 0.52),
                    (0.0, 0.52),
                ],
            );
        }
        'Q' => {
            seg(
                pb,
                &[
                    (0.28, 0.0),
                    (0.72, 0.0),
                    (0.98, 0.22),
                    (0.98, 0.78),
                    (0.72, 1.0),
                    (0.28, 1.0),
                    (0.02, 0.78),
                    (0.02, 0.22),
                    (0.28, 0.0),
                ],
            );
            seg(pb, &[(0.62, 0.72), (1.0, 1.04)]);
        }
        'R' => {
            seg(
                pb,
                &[
                    (0.0, 1.0),
                    (0.0, 0.0),
                    (0.72, 0.0),
                    (0.96, 0.14),
                    (0.96, 0.38),
                    (0.72, 0.52),
                    (0.0, 0.52),
                ],
            );
            seg(pb, &[(0.55, 0.52), (0.98, 1.0)]);
        }
        'S' => {
            seg(
                pb,
                &[
                    (0.92, 0.15),
                    (0.72, 0.0),
                    (0.26, 0.0),
                    (0.04, 0.15),
                    (0.04, 0.35),
                    (0.26, 0.47),
                    (0.74, 0.53),
                    (0.96, 0.65),
                    (0.96, 0.85),
                    (0.74, 1.0),
                    (0.26, 1.0),
                    (0.04, 0.85),
                ],
            );
        }
        'T' => {
            seg(pb, &[(0.0, 0.0), (1.0, 0.0)]);
            seg(pb, &[(0.5, 0.0), (0.5, 1.0)]);
        }
        'U' => {
            seg(
                pb,
                &[
                    (0.0, 0.0),
                    (0.0, 0.78),
                    (0.26, 1.0),
                    (0.74, 1.0),
                    (1.0, 0.78),
                    (1.0, 0.0),
                ],
            );
        }
        'V' => {
            seg(pb, &[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]);
        }
        'W' => {
            seg(
                pb,
                &[(0.0, 0.0), (0.24, 1.0), (0.5, 0.45), (0.76, 1.0), (1.0, 0.0)],
            );
        }
        'X' => {
            seg(pb, &[(0.0, 0.0), (1.0, 1.0)]);
            seg(pb, &[(1.0, 0.0), (0.0, 1.0)]);
        }
        'Y' => {
            seg(pb, &[(0.0, 0.0), (0.5, 0.52), (1.0, 0.0)]);
            seg(pb, &[(0.5, 0.52), (0.5, 1.0)]);
        }
        'Z' => {
            seg(pb, &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        }
        '0' => {
            seg(
                pb,
                &[
                    (0.28, 0.0),
                    (0.72, 0.0),
                    (0.96, 0.22),
                    (0.96, 0.78),
                    (0.72, 1.0),
                    (0.28, 1.0),
                    (0.04, 0.78),
                    (0.04, 0.22),
                    (0.28, 0.0),
                ],
            );
            seg(pb, &[(0.18, 0.82), (0.82, 0.18)]);
        }
        '1' => {
            seg(pb, &[(0.28, 0.18), (0.52, 0.0), (0.52, 1.0)]);
            seg(pb, &[(0.24, 1.0), (0.8, 1.0)]);
        }
        '2' => {
            seg(
                pb,
                &[
                    (0.08, 0.2),
                    (0.28, 0.0),
                    (0.74, 0.0),
                    (0.94, 0.18),
                    (0.94, 0.4),
                    (0.06, 1.0),
                    (0.96, 1.0),
                ],
            );
        }
        '3' => {
            seg(
                pb,
                &[
                    (0.1, 0.14),
                    (0.3, 0.0),
                    (0.74, 0.0),
                    (0.94, 0.18),
                    (0.94, 0.36),
                    (0.72, 0.48),
                    (0.42, 0.48),
                ],
            );
            seg(
                pb,
                &[
                    (0.72, 0.48),
                    (0.96, 0.62),
                    (0.96, 0.84),
                    (0.74, 1.0),
                    (0.28, 1.0),
                    (0.08, 0.84),
                ],
            );
        }
        '4' => {
            seg(pb, &[(0.76, 1.0), (0.76, 0.0), (0.04, 0.68), (0.98, 0.68)]);
        }
        '5' => {
            seg(
                pb,
                &[
                    (0.9, 0.0),
                    (0.1, 0.0),
                    (0.08, 0.46),
                    (0.72, 0.46),
                    (0.94, 0.62),
                    (0.94, 0.84),
                    (0.72, 1.0),
                    (0.26, 1.0),
                    (0.06, 0.84),
                ],
            );
        }
        '6' => {
            seg(
                pb,
                &[
                    (0.86, 0.12),
                    (0.68, 0.0),
                    (0.28, 0.0),
                    (0.04, 0.22),
                    (0.04, 0.82),
                    (0.26, 1.0),
                    (0.74, 1.0),
                    (0.94, 0.82),
                    (0.94, 0.6),
                    (0.74, 0.46),
                    (0.04, 0.46),
                ],
            );
        }
        '7' => {
            seg(pb, &[(0.06, 0.0), (0.94, 0.0), (0.34, 1.0)]);
        }
        '8' => {
            seg(
                pb,
                &[
                    (0.26, 0.48),
                    (0.06, 0.34),
                    (0.06, 0.14),
                    (0.26, 0.0),
                    (0.74, 0.0),
                    (0.94, 0.14),
                    (0.94, 0.34),
                    (0.74, 0.48),
                    (0.26, 0.48),
                    (0.04, 0.64),
                    (0.04, 0.86),
                    (0.26, 1.0),
                    (0.74, 1.0),
                    (0.96, 0.86),
                    (0.96, 0.64),
                    (0.74, 0.48),
                ],
            );
        }
        '9' => {
            seg(
                pb,
                &[
                    (0.94, 0.52),
                    (0.24, 0.52),
                    (0.06, 0.36),
                    (0.06, 0.16),
                    (0.26, 0.0),
                    (0.74, 0.0),
                    (0.96, 0.18),
                    (0.96, 0.8),
                    (0.72, 1.0),
                    (0.28, 1.0),
                    (0.1, 0.88),
                ],
            );
        }
        '.' => {
            seg(pb, &[(0.46, 0.94), (0.54, 1.0)]);
        }
        ':' => {
            seg(pb, &[(0.5, 0.28), (0.5, 0.34)]);
            seg(pb, &[(0.5, 0.72), (0.5, 0.78)]);
        }
        '-' => {
            seg(pb, &[(0.18, 0.5), (0.82, 0.5)]);
        }
        '/' => {
            seg(pb, &[(0.16, 1.0), (0.84, 0.0)]);
        }
        '!' => {
            seg(pb, &[(0.5, 0.0), (0.5, 0.68)]);
            seg(pb, &[(0.5, 0.9), (0.5, 0.98)]);
        }
        '&' => {
            seg(
                pb,
                &[
                    (0.92, 0.96),
                    (0.18, 0.34),
                    (0.18, 0.14),
                    (0.4, 0.0),
                    (0.68, 0.0),
                    (0.84, 0.14),
                    (0.84, 0.32),
                    (0.08, 0.72),
                    (0.08, 0.88),
                    (0.32, 1.0),
                    (0.66, 1.0),
                    (0.95, 0.62),
                ],
            );
        }
        '>' => {
            seg(pb, &[(0.18, 0.14), (0.86, 0.5), (0.18, 0.86)]);
        }
        '?' => {
            seg(
                pb,
                &[
                    (0.14, 0.2),
                    (0.32, 0.0),
                    (0.72, 0.0),
                    (0.9, 0.18),
                    (0.9, 0.36),
                    (0.5, 0.56),
                    (0.5, 0.72),
                ],
            );
            seg(pb, &[(0.5, 0.9), (0.5, 0.98)]);
        }
        '(' => {
            seg(pb, &[(0.72, 0.0), (0.34, 0.25), (0.34, 0.75), (0.72, 1.0)]);
        }
        ')' => {
            seg(pb, &[(0.28, 0.0), (0.66, 0.25), (0.66, 0.75), (0.28, 1.0)]);
        }
        '=' => {
            seg(pb, &[(0.15, 0.36), (0.85, 0.36)]);
            seg(pb, &[(0.15, 0.64), (0.85, 0.64)]);
        }
        '+' => {
            seg(pb, &[(0.15, 0.5), (0.85, 0.5)]);
            seg(pb, &[(0.5, 0.16), (0.5, 0.84)]);
        }
        '%' => {
            seg(pb, &[(0.12, 0.96), (0.88, 0.04)]);
            seg(pb, &[(0.14, 0.12), (0.32, 0.12), (0.32, 0.28), (0.14, 0.28), (0.14, 0.12)]);
            seg(pb, &[(0.68, 0.72), (0.86, 0.72), (0.86, 0.88), (0.68, 0.88), (0.68, 0.72)]);
        }
        ',' => {
            seg(pb, &[(0.56, 0.86), (0.42, 1.08)]);
        }
        '\'' => {
            seg(pb, &[(0.52, 0.0), (0.46, 0.24)]);
        }
        '|' => {
            seg(pb, &[(0.5, 0.0), (0.5, 1.0)]);
        }
        '^' => {
            seg(pb, &[(0.22, 0.36), (0.5, 0.06), (0.78, 0.36)]);
        }
        _ => {}
    }
}

#[inline]
pub fn curl_flow(x: f32, y: f32, t: f32) -> (f32, f32) {
    let k1 = 0.0042;
    let k2 = 0.0075;
    let ax = x * k1 + t * 0.45;
    let ay = y * k1 - t * 0.35;
    let diag = (x + y) * k2 - t * 0.55;
    // Divergence-free curl of Psi(x, y) = sin(ax)*cos(ay) + 0.5*cos(diag)
    let vx = -ax.sin() * ay.sin() - 0.5 * diag.sin() * (k2 / k1);
    let vy = -ax.cos() * ay.cos() + 0.5 * diag.sin() * (k2 / k1);
    (vx, vy)
}

pub fn draw_bokeh_node(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    core_radius: f32,
    depth_scale: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if core_radius <= 0.2 || alpha <= 0.003 {
        return;
    }
    let defocus = (depth_scale - 1.0).abs().clamp(0.0, 0.8);
    let halo_mult = 4.0 + defocus * 4.5;
    let core_sharpness = 1.0 - defocus * 0.75;
    draw_glow_circle(
        pixmap,
        x,
        y,
        core_radius * halo_mult,
        rgb,
        alpha * (0.55 - defocus * 0.18),
        tf,
    );
    draw_solid_circle(
        pixmap,
        x,
        y,
        core_radius * (1.0 + defocus * 0.55),
        rgb,
        alpha * core_sharpness,
        true,
        tf,
    );
    if core_sharpness > 0.35 {
        draw_solid_circle(
            pixmap,
            x,
            y,
            core_radius * 0.5,
            WHITE,
            alpha * 0.92 * core_sharpness,
            true,
            tf,
        );
    }
}

pub fn draw_text_typewriter(
    pixmap: &mut Pixmap,
    text: &str,
    cx: f32,
    cy: f32,
    char_h: f32,
    tracking: f32,
    stroke_w: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    reveal_p: f32,
    show_cursor: bool,
    tf: Transform,
) {
    if text.is_empty() || alpha <= 0.003 || char_h <= 1.0 {
        return;
    }
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let visible = ((total as f32 * clamp01(reveal_p)).ceil() as usize).min(total);
    if visible == 0 && !show_cursor {
        return;
    }
    let gw = char_h * 0.62;
    let step = gw + tracking;
    let total_w = (total as f32 - 1.0) * step + gw;
    let start_x = cx - total_w * 0.5;
    let top_y = cy - char_h * 0.5;

    let mut pb = PathBuilder::new();
    for (idx, &ch) in chars.iter().take(visible).enumerate() {
        let ox = start_x + idx as f32 * step;
        push_glyph(&mut pb, ch, ox, top_y, gw, char_h);
    }

    if let Some(path) = pb.finish() {
        let mut glow_paint = Paint::default();
        glow_paint.anti_alias = true;
        glow_paint.blend_mode = BlendMode::Plus;
        glow_paint.set_color(rgba(rgb, alpha * 0.32));
        let glow_stroke = Stroke {
            width: stroke_w * 3.0,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &glow_paint, &glow_stroke, tf, None);

        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::Plus;
        paint.set_color(rgba(rgb, alpha));
        let stroke = Stroke {
            width: stroke_w,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, tf, None);
    }

    if show_cursor {
        let cursor_x = start_x + visible as f32 * step;
        draw_rounded_rect(
            pixmap,
            cursor_x,
            top_y,
            (gw * 0.55).max(4.0),
            char_h,
            2.0,
            WHITE,
            alpha * 0.9,
            true,
            tf,
        );
    }
}

pub fn draw_scene_caption(
    pixmap: &mut Pixmap,
    caption: &str,
    alpha: f32,
    rgb: (u8, u8, u8),
) {
    if alpha <= 0.005 || caption.is_empty() {
        return;
    }
    let sx = pixmap.width() as f32 / VIRTUAL_W;
    let sy = pixmap.height() as f32 / VIRTUAL_H;
    let screen_tf = Transform::from_scale(sx, sy);
    draw_text_centered(
        pixmap,
        caption,
        CX,
        VIRTUAL_H - 48.0,
        13.0,
        4.5,
        1.45,
        rgb,
        alpha * 0.72,
        screen_tf,
    );
}

pub fn draw_text_centered(
    pixmap: &mut Pixmap,
    text: &str,
    cx: f32,
    cy: f32,
    char_h: f32,
    tracking: f32,
    stroke_w: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if text.is_empty() || alpha <= 0.003 || char_h <= 1.0 {
        return;
    }
    let gw = char_h * 0.62;
    let step = gw + tracking;
    let chars: Vec<char> = text.chars().collect();
    let total_w = (chars.len() as f32 - 1.0) * step + gw;
    let start_x = cx - total_w * 0.5;
    let top_y = cy - char_h * 0.5;

    let mut pb = PathBuilder::new();
    for (idx, &ch) in chars.iter().enumerate() {
        let ox = start_x + idx as f32 * step;
        push_glyph(&mut pb, ch, ox, top_y, gw, char_h);
    }

    let Some(path) = pb.finish() else {
        return;
    };

    // Subtle halo glow pass
    let mut glow_paint = Paint::default();
    glow_paint.anti_alias = true;
    glow_paint.blend_mode = BlendMode::Plus;
    glow_paint.set_color(rgba(rgb, alpha * 0.28));
    let glow_stroke = Stroke {
        width: stroke_w * 3.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &glow_paint, &glow_stroke, tf, None);

    // Crisp core stroke pass
    let mut paint = Paint::default();
    paint.anti_alias = true;
    paint.blend_mode = BlendMode::Plus;
    paint.set_color(rgba(rgb, alpha));
    let stroke = Stroke {
        width: stroke_w,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, tf, None);
}

pub fn draw_arrow(
    pixmap: &mut Pixmap,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    width: f32,
    head_len: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.003 {
        return;
    }
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx.hypot(dy);
    if len < 2.0 {
        return;
    }
    draw_line(pixmap, x1, y1, x2, y2, width, rgb, alpha, true, tf);
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let wing = head_len * 0.52;
    let bx = x2 - ux * head_len;
    let by = y2 - uy * head_len;
    draw_line(pixmap, x2, y2, bx + px * wing, by + py * wing, width, rgb, alpha, true, tf);
    draw_line(pixmap, x2, y2, bx - px * wing, by - py * wing, width, rgb, alpha, true, tf);
}

pub fn draw_act_card(
    pixmap: &mut Pixmap,
    act_tag: &str,
    title: &str,
    local_sec: f32,
    rgb: (u8, u8, u8),
) {
    let fade = smoothstep(0.15, 0.9, local_sec) * (1.0 - smoothstep(3.2, 4.3, local_sec));
    if fade <= 0.005 {
        return;
    }
    let sx = pixmap.width() as f32 / VIRTUAL_W;
    let sy = pixmap.height() as f32 / VIRTUAL_H;
    let stf = Transform::from_scale(sx, sy);

    let line_half = 240.0 * ease_out_expo(sub_t(local_sec, 0.15, 1.5)) * fade;
    draw_line(
        pixmap,
        CX - line_half,
        CY,
        CX + line_half,
        CY,
        1.6,
        rgb,
        fade * 0.65,
        true,
        stf,
    );
    draw_anamorphic_flare(pixmap, CX, CY, 320.0 * fade, 2.2, rgb, fade * 0.45, stf);
    draw_text_centered(
        pixmap,
        act_tag,
        CX,
        CY - 34.0,
        13.0,
        5.5,
        1.5,
        rgb,
        fade * 0.82,
        stf,
    );
    draw_text_centered(
        pixmap,
        title,
        CX,
        CY + 38.0,
        24.0,
        8.5,
        2.1,
        WHITE,
        fade * 0.96,
        stf,
    );
}
