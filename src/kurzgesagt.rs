#![allow(dead_code)]

use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint,
    PathBuilder, Pixmap, Point, RadialGradient, Rect, SpreadMode, Stroke, Transform,
};

pub const KZ_SKY_TOP: (u8, u8, u8) = (11, 16, 42);
pub const KZ_SKY_BOT: (u8, u8, u8) = (26, 39, 86);
pub const KZ_SKY_DUSK: (u8, u8, u8) = (52, 24, 68);
pub const KZ_SKY_RED: (u8, u8, u8) = (58, 16, 36);
pub const KZ_NAVY: (u8, u8, u8) = (18, 28, 62);
pub const KZ_TEAL: (u8, u8, u8) = (0, 224, 198);
pub const KZ_MINT: (u8, u8, u8) = (56, 232, 162);
pub const KZ_GOLD: (u8, u8, u8) = (255, 190, 28);
pub const KZ_ORANGE: (u8, u8, u8) = (255, 122, 42);
pub const KZ_CORAL: (u8, u8, u8) = (255, 82, 108);
pub const KZ_VIOLET: (u8, u8, u8) = (128, 86, 255);
pub const KZ_PINK: (u8, u8, u8) = (242, 108, 184);
pub const KZ_CREAM: (u8, u8, u8) = (255, 245, 230);
pub const KZ_SKIN: (u8, u8, u8) = (248, 198, 160);
pub const KZ_BLUE: (u8, u8, u8) = (46, 134, 255);

pub fn fill_poly(
    pixmap: &mut Pixmap,
    pts: &[(f32, f32)],
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if pts.len() < 3 || alpha <= 0.003 {
        return;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        pb.line_to(x, y);
    }
    pb.close();
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        paint.blend_mode = BlendMode::SourceOver;
        paint.set_color(rgba(rgb, alpha));
        pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
    }
}

pub fn draw_kz_sky(
    pixmap: &mut Pixmap,
    top_col: (u8, u8, u8),
    bot_col: (u8, u8, u8),
    time: f32,
    star_density: f32,
    tf: Transform,
) {
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    pixmap.fill(Color::from_rgba8(top_col.0, top_col.1, top_col.2, 255));

    if let Some(rect) = Rect::from_xywh(0.0, 0.0, w, h) {
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(0.0, 0.0),
            Point::from_xy(0.0, h),
            vec![
                GradientStop::new(0.0, rgba(top_col, 1.0)),
                GradientStop::new(1.0, rgba(bot_col, 1.0)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = shader;
            pixmap.fill_rect(rect, &paint, Transform::identity(), None);
        }
    }

    // Soft flat-vector nebula clouds in background
    let neb_col = lerp_rgb(bot_col, KZ_VIOLET, 0.35);
    let drift = (time * 0.15).sin() * 45.0;
    draw_solid_circle(pixmap, 360.0 + drift, 260.0, 260.0, neb_col, 0.18, false, tf);
    draw_solid_circle(pixmap, 520.0 + drift, 290.0, 190.0, neb_col, 0.16, false, tf);
    draw_solid_circle(pixmap, 1520.0 - drift, 760.0, 280.0, lerp_rgb(bot_col, KZ_TEAL, 0.25), 0.14, false, tf);
    draw_solid_circle(pixmap, 1340.0 - drift, 810.0, 200.0, lerp_rgb(bot_col, KZ_TEAL, 0.25), 0.12, false, tf);

    // Crisp twinkling stars
    if star_density > 0.01 {
        let count = 72u32;
        for i in 0..count {
            let s = i * 53 + 17;
            let sx = hash_f32(s) * (VIRTUAL_W + 240.0) - 120.0;
            let sy = hash_f32(s + 1) * (VIRTUAL_H + 160.0) - 80.0;
            let twinkle = 0.45 + 0.55 * (time * (1.2 + hash_f32(s + 2) * 2.0) + i as f32).sin();
            let col = match i % 6 {
                0 => KZ_GOLD,
                1 => KZ_TEAL,
                _ => KZ_CREAM,
            };
            let r = 1.6 + hash_f32(s + 3) * 2.4;
            let a = star_density * twinkle * (0.45 + hash_f32(s + 4) * 0.5);
            if i % 11 == 0 {
                draw_star_flare(pixmap, sx, sy, r * 4.5, col, a * 0.9, tf);
            } else {
                draw_solid_circle(pixmap, sx, sy, r, col, a, false, tf);
            }
        }
    }
}

pub fn draw_kz_cloud(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let s = scale;
    draw_rounded_rect(pixmap, cx - 90.0 * s, cy - 10.0 * s, 180.0 * s, 44.0 * s, 22.0 * s, col, alpha, false, tf);
    draw_solid_circle(pixmap, cx - 42.0 * s, cy - 12.0 * s, 36.0 * s, col, alpha, false, tf);
    draw_solid_circle(pixmap, cx + 6.0 * s, cy - 26.0 * s, 46.0 * s, col, alpha, false, tf);
    draw_solid_circle(pixmap, cx + 52.0 * s, cy - 8.0 * s, 30.0 * s, col, alpha, false, tf);
}

pub fn draw_kz_horizon(
    pixmap: &mut Pixmap,
    top_y: f32,
    radius: f32,
    col_lit: (u8, u8, u8),
    col_deep: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let cy = top_y + radius;
    draw_solid_circle(pixmap, CX, cy, radius + 16.0, col_lit, alpha * 0.22, false, tf);
    draw_solid_circle(pixmap, CX, cy, radius, col_deep, alpha, false, tf);
    draw_solid_circle(pixmap, CX, cy + 12.0, radius - 14.0, col_lit, alpha * 0.9, false, tf);
}

pub fn draw_kz_planet(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    col_lit: (u8, u8, u8),
    col_shadow: (u8, u8, u8),
    col_atmo: (u8, u8, u8),
    has_ring: bool,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 || r <= 1.0 {
        return;
    }

    // Atmosphere halo
    draw_glow_circle(pixmap, cx, cy, r * 1.65, col_atmo, alpha * 0.42, tf);

    // Back half of planetary ring
    if has_ring {
        let mut pb = PathBuilder::new();
        let segs = 36;
        for i in 0..=segs {
            let a = PI + (i as f32 / segs as f32) * PI; // back arc
            let rx = a.cos() * r * 1.85;
            let ry = a.sin() * r * 0.42;
            let rot = -0.28f32;
            let px = cx + rx * rot.cos() - ry * rot.sin();
            let py = cy + rx * rot.sin() + ry * rot.cos();
            if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(rgba(KZ_CREAM, alpha * 0.55));
            let stroke = Stroke { width: (r * 0.14).max(3.0), line_cap: LineCap::Round, ..Stroke::default() };
            pixmap.stroke_path(&p, &paint, &stroke, tf, None);
        }
    }

    // Lit sphere body with radial gradient shading (classic Kurzgesagt cel gradient)
    if let Some(path) = PathBuilder::from_circle(cx, cy, r) {
        if let Some(shader) = RadialGradient::new(
            Point::from_xy(cx - r * 0.32, cy - r * 0.32),
            Point::from_xy(cx - r * 0.32, cy - r * 0.32),
            r * 1.55,
            vec![
                GradientStop::new(0.0, rgba(lerp_rgb(col_lit, KZ_CREAM, 0.35), alpha)),
                GradientStop::new(0.45, rgba(col_lit, alpha)),
                GradientStop::new(0.82, rgba(col_shadow, alpha)),
                GradientStop::new(1.0, rgba(lerp_rgb(col_shadow, KZ_NAVY, 0.5), alpha)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.shader = shader;
            pixmap.fill_path(&path, &paint, FillRule::Winding, tf, None);
        }
    }

    // Specular rim arc
    draw_arc(pixmap, cx, cy, r * 0.92, PI * 1.05, PI * 1.48, (r * 0.05).max(2.0), KZ_CREAM, alpha * 0.45, false, tf);

    // Front half of planetary ring
    if has_ring {
        let mut pb = PathBuilder::new();
        let segs = 36;
        for i in 0..=segs {
            let a = (i as f32 / segs as f32) * PI; // front arc
            let rx = a.cos() * r * 1.85;
            let ry = a.sin() * r * 0.42;
            let rot = -0.28f32;
            let px = cx + rx * rot.cos() - ry * rot.sin();
            let py = cy + rx * rot.sin() + ry * rot.cos();
            if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(rgba(KZ_CREAM, alpha * 0.85));
            let stroke = Stroke { width: (r * 0.14).max(3.0), line_cap: LineCap::Round, ..Stroke::default() };
            pixmap.stroke_path(&p, &paint, &stroke, tf, None);
        }
    }
}

pub fn draw_kz_sun(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    time: f32,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let pulse = 1.0 + 0.04 * (time * 2.5).sin();
    draw_glow_circle(pixmap, cx, cy, r * 2.8 * pulse, KZ_ORANGE, alpha * 0.5, tf);
    draw_solid_circle(pixmap, cx, cy, r * 1.24 * pulse, KZ_ORANGE, alpha * 0.35, false, tf);
    draw_solid_circle(pixmap, cx, cy, r * 1.1 * pulse, KZ_GOLD, alpha * 0.6, false, tf);
    draw_solid_circle(pixmap, cx, cy, r, KZ_GOLD, alpha, false, tf);
    draw_solid_circle(pixmap, cx - r * 0.15, cy - r * 0.15, r * 0.72, KZ_CREAM, alpha * 0.55, false, tf);
}

pub fn draw_kz_character(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    suit_col: (u8, u8, u8),
    is_robot: bool,
    wave_phase: f32,
    facing_right: bool,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 || scale <= 0.02 {
        return;
    }
    let s = scale;
    let dir = if facing_right { 1.0 } else { -1.0 };
    let dark_suit = lerp_rgb(suit_col, KZ_NAVY, 0.42);
    let swing = wave_phase.sin();

    // Legs
    let leg_w = 13.0 * s;
    let leg_h = 36.0 * s;
    draw_rounded_rect(pixmap, cx - 16.0 * s + swing * 6.0 * s, cy + 28.0 * s, leg_w, leg_h, 6.0 * s, dark_suit, alpha, false, tf);
    draw_rounded_rect(pixmap, cx + 4.0 * s - swing * 6.0 * s, cy + 28.0 * s, leg_w, leg_h, 6.0 * s, suit_col, alpha, false, tf);

    // Back arm
    let arm_y = cy - 10.0 * s;
    draw_line(
        pixmap,
        cx - 18.0 * s * dir,
        arm_y,
        cx - (34.0 + swing * 10.0) * s * dir,
        arm_y + 24.0 * s,
        10.0 * s,
        dark_suit,
        alpha,
        false,
        tf,
    );

    // Rounded pill torso
    draw_rounded_rect(pixmap, cx - 22.0 * s, cy - 22.0 * s, 44.0 * s, 58.0 * s, 18.0 * s, suit_col, alpha, false, tf);
    // Chest badge
    draw_solid_circle(pixmap, cx + 6.0 * s * dir, cy - 2.0 * s, 7.0 * s, KZ_CREAM, alpha * 0.88, false, tf);

    // Front waving/reaching arm
    draw_line(
        pixmap,
        cx + 18.0 * s * dir,
        arm_y,
        cx + 42.0 * s * dir,
        arm_y - (14.0 + swing * 16.0) * s,
        10.0 * s,
        suit_col,
        alpha,
        false,
        tf,
    );

    // Head (Human vs Robot!)
    let hy = cy - 48.0 * s;
    if is_robot {
        // Cute Kurzgesagt Robot Monitor Head + Antenna
        draw_line(pixmap, cx, hy - 22.0 * s, cx, hy - 38.0 * s, 3.5 * s, KZ_CREAM, alpha, false, tf);
        draw_solid_circle(pixmap, cx, hy - 40.0 * s, 5.5 * s, KZ_GOLD, alpha, false, tf);
        draw_rounded_rect(pixmap, cx - 28.0 * s, hy - 24.0 * s, 56.0 * s, 46.0 * s, 16.0 * s, KZ_CREAM, alpha, false, tf);
        draw_rounded_rect(pixmap, cx - 21.0 * s, hy - 17.0 * s, 42.0 * s, 32.0 * s, 10.0 * s, KZ_NAVY, alpha, false, tf);
        // Glowing robot eyes
        let eye_x = cx + 4.0 * s * dir;
        draw_solid_circle(pixmap, eye_x - 8.0 * s, hy - 2.0 * s, 4.5 * s, KZ_TEAL, alpha, false, tf);
        draw_solid_circle(pixmap, eye_x + 8.0 * s, hy - 2.0 * s, 4.5 * s, KZ_TEAL, alpha, false, tf);
    } else {
        // Classic Kurzgesagt Human Head + Hair cap
        draw_solid_circle(pixmap, cx, hy, 24.0 * s, KZ_SKIN, alpha, false, tf);
        // Hair arc
        draw_arc(pixmap, cx - 2.0 * s * dir, hy - 4.0 * s, 21.0 * s, PI * 0.85, PI * 2.05, 11.0 * s, KZ_NAVY, alpha, false, tf);
        // Expressive eye
        draw_solid_circle(pixmap, cx + 10.0 * s * dir, hy - 2.0 * s, 3.6 * s, KZ_NAVY, alpha, false, tf);
    }
}

pub fn draw_kz_rocket(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    time: f32,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let s = scale;
    let flicker = 1.0 + 0.16 * (time * 28.0).sin();

    // Exhaust plume (Coral -> Orange -> Gold -> White)
    fill_poly(
        pixmap,
        &[
            (cx - 22.0 * s, cy + 52.0 * s),
            (cx + 22.0 * s, cy + 52.0 * s),
            (cx, cy + (145.0 * flicker) * s),
        ],
        KZ_CORAL,
        alpha * 0.9,
        tf,
    );
    fill_poly(
        pixmap,
        &[
            (cx - 14.0 * s, cy + 52.0 * s),
            (cx + 14.0 * s, cy + 52.0 * s),
            (cx, cy + (115.0 * flicker) * s),
        ],
        KZ_GOLD,
        alpha,
        tf,
    );

    // Side Fins
    fill_poly(
        pixmap,
        &[
            (cx - 26.0 * s, cy + 12.0 * s),
            (cx - 54.0 * s, cy + 58.0 * s),
            (cx - 24.0 * s, cy + 52.0 * s),
        ],
        KZ_CORAL,
        alpha,
        tf,
    );
    fill_poly(
        pixmap,
        &[
            (cx + 26.0 * s, cy + 12.0 * s),
            (cx + 54.0 * s, cy + 58.0 * s),
            (cx + 24.0 * s, cy + 52.0 * s),
        ],
        KZ_CORAL,
        alpha,
        tf,
    );

    // Body fuselage
    draw_rounded_rect(pixmap, cx - 28.0 * s, cy - 52.0 * s, 56.0 * s, 108.0 * s, 24.0 * s, KZ_CREAM, alpha, false, tf);
    // Nose cone
    fill_poly(
        pixmap,
        &[
            (cx - 27.0 * s, cy - 32.0 * s),
            (cx + 27.0 * s, cy - 32.0 * s),
            (cx, cy - 88.0 * s),
        ],
        KZ_CORAL,
        alpha,
        tf,
    );
    // Porthole window
    draw_solid_circle(pixmap, cx, cy - 6.0 * s, 16.0 * s, KZ_NAVY, alpha, false, tf);
    draw_solid_circle(pixmap, cx, cy - 6.0 * s, 11.0 * s, KZ_TEAL, alpha, false, tf);
    draw_solid_circle(pixmap, cx - 3.5 * s, cy - 9.5 * s, 3.5 * s, KZ_CREAM, alpha, false, tf);
}

pub fn draw_kz_chip(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    size: f32,
    core_col: (u8, u8, u8),
    time: f32,
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let hs = size * 0.5;
    let pins = 6usize;
    for i in 0..pins {
        let u = (i as f32 + 0.5) / pins as f32;
        let off = lerp(-hs * 0.72, hs * 0.72, u);
        let pin_len = size * 0.16;
        let pw = (size * 0.06).max(3.0);
        // Top & Bottom pins
        draw_rounded_rect(pixmap, cx + off - pw * 0.5, cy - hs - pin_len, pw, pin_len + 4.0, 2.0, KZ_GOLD, alpha, false, tf);
        draw_rounded_rect(pixmap, cx + off - pw * 0.5, cy + hs - 4.0, pw, pin_len + 4.0, 2.0, KZ_GOLD, alpha, false, tf);
        // Left & Right pins
        draw_rounded_rect(pixmap, cx - hs - pin_len, cy + off - pw * 0.5, pin_len + 4.0, pw, 2.0, KZ_GOLD, alpha, false, tf);
        draw_rounded_rect(pixmap, cx + hs - 4.0, cy + off - pw * 0.5, pin_len + 4.0, pw, 2.0, KZ_GOLD, alpha, false, tf);
    }

    draw_rounded_rect(pixmap, cx - hs, cy - hs, size, size, size * 0.12, KZ_NAVY, alpha, false, tf);
    stroke_rounded_rect(pixmap, cx - hs, cy - hs, size, size, size * 0.12, 3.0, core_col, alpha * 0.85, false, tf);

    let die = size * 0.52;
    let pulse = 0.82 + 0.18 * (time * 3.5).sin();
    draw_glow_circle(pixmap, cx, cy, die * 1.1, core_col, alpha * 0.35 * pulse, tf);
    draw_rounded_rect(pixmap, cx - die * 0.5, cy - die * 0.5, die, die, size * 0.08, core_col, alpha * 0.9, false, tf);
    draw_rounded_rect(pixmap, cx - die * 0.25, cy - die * 0.25, die * 0.5, die * 0.5, size * 0.04, KZ_CREAM, alpha * 0.85, false, tf);
}

pub fn draw_kz_book(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    cover_col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    draw_rounded_rect(pixmap, cx - w * 0.5, cy - h * 0.5, w, h, 5.0, cover_col, alpha, false, tf);
    draw_rounded_rect(pixmap, cx - w * 0.5, cy - h * 0.5, w * 0.18, h, 4.0, lerp_rgb(cover_col, KZ_NAVY, 0.35), alpha, false, tf);
    draw_rounded_rect(pixmap, cx - w * 0.22, cy - h * 0.3, w * 0.56, h * 0.18, 3.0, KZ_CREAM, alpha * 0.9, false, tf);
}

pub fn draw_kz_crown(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    size: f32,
    col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    let s = size;
    fill_poly(
        pixmap,
        &[
            (cx - s, cy + s * 0.5),
            (cx - s * 1.1, cy - s * 0.5),
            (cx - s * 0.45, cy + s * 0.05),
            (cx, cy - s * 0.7),
            (cx + s * 0.45, cy + s * 0.05),
            (cx + s * 1.1, cy - s * 0.5),
            (cx + s, cy + s * 0.5),
        ],
        col,
        alpha,
        tf,
    );
}

pub fn draw_kz_tree(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    scale: f32,
    foliage_col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let s = scale;
    draw_rounded_rect(pixmap, x - 8.0 * s, y - 50.0 * s, 16.0 * s, 55.0 * s, 4.0 * s, (124, 78, 56), alpha, false, tf);
    draw_solid_circle(pixmap, x - 22.0 * s, y - 62.0 * s, 28.0 * s, lerp_rgb(foliage_col, KZ_NAVY, 0.22), alpha, false, tf);
    draw_solid_circle(pixmap, x + 22.0 * s, y - 62.0 * s, 28.0 * s, foliage_col, alpha, false, tf);
    draw_solid_circle(pixmap, x, y - 86.0 * s, 34.0 * s, lerp_rgb(foliage_col, KZ_CREAM, 0.16), alpha, false, tf);
}

pub fn draw_kz_wipe(pixmap: &mut Pixmap, progress: f32, rgb: (u8, u8, u8)) {
    if progress <= 0.005 || progress >= 0.995 {
        return;
    }
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    let max_r = (w * 0.5).hypot(h * 0.5) * 1.05;
    let r = ease_in_out_cubic(progress) * max_r;
    draw_solid_circle(pixmap, w * 0.5, h * 0.5, r, rgb, 1.0, false, Transform::identity());
}

#[derive(Clone, Copy)]
pub enum HeroPose {
    Idle,
    Run,
    Jump,
    Surf,
    Push,
    Shield,
    TouchMirror,
}

pub fn draw_ab_hero(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    scale: f32,
    col: (u8, u8, u8),
    pose: HeroPose,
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
    let sw = 7.5 * s;

    let (lean, hip_y, l_knee, l_foot, r_knee, r_foot, l_elbow, l_hand, r_elbow, r_hand) = match pose {
        HeroPose::Idle => {
            let b = phase.sin() * 2.5 * s;
            (
                0.0,
                cy + b,
                (-8.0 * d, 22.0),
                (-12.0 * d, 44.0),
                (10.0 * d, 22.0),
                (12.0 * d, 44.0),
                (-16.0 * d, -12.0),
                (-22.0 * d, 6.0),
                (16.0 * d, -12.0),
                (24.0 * d, -2.0 + phase.cos() * 4.0),
            )
        }
        HeroPose::Run => {
            let cyc = phase;
            let s1 = cyc.sin();
            let c1 = cyc.cos();
            let bob = (cyc * 2.0).sin().abs() * -6.0 * s;
            (
                10.0 * d,
                cy + bob,
                (s1 * 18.0 * d, 20.0 - c1.max(0.0) * 8.0),
                (s1 * 28.0 * d - 8.0 * d, 40.0 - s1.max(0.0) * 14.0),
                (-s1 * 18.0 * d, 20.0 - (-c1).max(0.0) * 8.0),
                (-s1 * 28.0 * d - 8.0 * d, 40.0 - (-s1).max(0.0) * 14.0),
                (-s1 * 18.0 * d, -14.0),
                (-s1 * 28.0 * d + 6.0 * d, -28.0),
                (s1 * 18.0 * d, -14.0),
                (s1 * 28.0 * d + 6.0 * d, -28.0),
            )
        }
        HeroPose::Jump => {
            (
                6.0 * d,
                cy - 8.0 * s,
                (-16.0 * d, 14.0),
                (-26.0 * d, 28.0),
                (18.0 * d, 10.0),
                (10.0 * d, 26.0),
                (-22.0 * d, -34.0),
                (-30.0 * d, -52.0),
                (22.0 * d, -36.0),
                (30.0 * d, -54.0),
            )
        }
        HeroPose::Surf => {
            let sway = phase.sin() * 4.0;
            (
                8.0 * d,
                cy + 4.0 * s,
                (-18.0 * d, 16.0),
                (-20.0 * d, 34.0),
                (16.0 * d, 18.0),
                (18.0 * d, 34.0),
                (-24.0 * d, -28.0 + sway),
                (-42.0 * d, -32.0 + sway),
                (24.0 * d, -24.0 - sway),
                (44.0 * d, -28.0 - sway),
            )
        }
        HeroPose::Push => {
            let strain = phase.sin() * 2.0;
            (
                16.0 * d,
                cy + 4.0 * s,
                (-14.0 * d, 22.0),
                (-26.0 * d, 42.0),
                (14.0 * d, 20.0),
                (8.0 * d, 42.0),
                (22.0 * d, -26.0 + strain),
                (44.0 * d, -24.0 + strain),
                (24.0 * d, -16.0 - strain),
                (46.0 * d, -18.0 - strain),
            )
        }
        HeroPose::Shield => {
            (
                -4.0 * d,
                cy + 2.0 * s,
                (-18.0 * d, 22.0),
                (-24.0 * d, 44.0),
                (16.0 * d, 20.0),
                (18.0 * d, 44.0),
                (-18.0 * d, -18.0),
                (-26.0 * d, -4.0),
                (22.0 * d, -26.0),
                (42.0 * d, -28.0),
            )
        }
        HeroPose::TouchMirror => {
            (
                4.0 * d,
                cy,
                (-10.0 * d, 22.0),
                (-12.0 * d, 44.0),
                (10.0 * d, 22.0),
                (12.0 * d, 44.0),
                (-16.0 * d, -14.0),
                (-22.0 * d, 4.0),
                (22.0 * d, -28.0),
                (46.0 * d, -30.0),
            )
        }
    };

    let hip = (cx, hip_y);
    let shoulder = (cx + lean * s, hip_y - 32.0 * s);
    let head = (shoulder.0 + lean * 0.35 * s, shoulder.1 - 18.0 * s);

    draw_glow_circle(pixmap, shoulder.0, shoulder.1, 68.0 * s, col, alpha * 0.28, tf);

    // Back leg & arm (slightly darker for depth!)
    let dark = lerp_rgb(col, KZ_NAVY, 0.28);
    draw_line(pixmap, hip.0, hip.1, hip.0 + l_knee.0 * s, hip.1 + l_knee.1 * s, sw, dark, alpha, false, tf);
    draw_line(pixmap, hip.0 + l_knee.0 * s, hip.1 + l_knee.1 * s, hip.0 + l_foot.0 * s, hip.1 + l_foot.1 * s, sw, dark, alpha, false, tf);
    draw_line(pixmap, shoulder.0, shoulder.1, cx + l_elbow.0 * s, hip_y + l_elbow.1 * s, sw * 0.9, dark, alpha, false, tf);
    draw_line(pixmap, cx + l_elbow.0 * s, hip_y + l_elbow.1 * s, cx + l_hand.0 * s, hip_y + l_hand.1 * s, sw * 0.9, dark, alpha, false, tf);

    // Spine
    draw_line(pixmap, hip.0, hip.1, shoulder.0, shoulder.1, sw * 1.08, col, alpha, false, tf);

    // Front leg & arm
    draw_line(pixmap, hip.0, hip.1, hip.0 + r_knee.0 * s, hip.1 + r_knee.1 * s, sw, col, alpha, false, tf);
    draw_line(pixmap, hip.0 + r_knee.0 * s, hip.1 + r_knee.1 * s, hip.0 + r_foot.0 * s, hip.1 + r_foot.1 * s, sw, col, alpha, false, tf);
    draw_line(pixmap, shoulder.0, shoulder.1, cx + r_elbow.0 * s, hip_y + r_elbow.1 * s, sw * 0.9, col, alpha, false, tf);
    draw_line(pixmap, cx + r_elbow.0 * s, hip_y + r_elbow.1 * s, cx + r_hand.0 * s, hip_y + r_hand.1 * s, sw * 0.9, col, alpha, false, tf);

    // Expressive Head
    draw_solid_circle(pixmap, head.0, head.1, 16.5 * s, col, alpha, false, tf);
    draw_solid_circle(pixmap, head.0 - 4.0 * s, head.1 - 4.0 * s, 5.0 * s, KZ_CREAM, alpha * 0.45, false, tf);

    // Optional Shield Arc in Shield pose
    if matches!(pose, HeroPose::Shield) {
        let sx = cx + 48.0 * s * d;
        let sy = hip_y - 24.0 * s;
        let a_mid = if facing_right { 0.0 } else { PI };
        draw_arc(pixmap, sx - 28.0 * s * d, sy, 52.0 * s, a_mid - 0.85, a_mid + 0.85, 7.5 * s, KZ_TEAL, alpha, false, tf);
        draw_glow_circle(pixmap, sx, sy, 65.0 * s, KZ_TEAL, alpha * 0.35, tf);
    }
}
