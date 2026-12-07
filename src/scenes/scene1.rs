use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::TAU;
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

fn draw_solid_gear(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    teeth: usize,
    angle: f32,
    col: (u8, u8, u8),
    alpha: f32,
    tf: Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    let dark = lerp_rgb(col, KZ_NAVY, 0.35);
    for t in 0..teeth {
        let a = angle + (t as f32 / teeth as f32) * TAU;
        draw_line(
            pixmap,
            cx + a.cos() * (r * 0.72),
            cy + a.sin() * (r * 0.72),
            cx + a.cos() * (r * 1.04),
            cy + a.sin() * (r * 1.04),
            16.0,
            dark,
            alpha,
            false,
            tf,
        );
    }
    draw_solid_circle(pixmap, cx, cy, r * 0.82, col, alpha, false, tf);
    draw_solid_circle(pixmap, cx, cy, r * 0.34, KZ_SKY_BOT, alpha, false, tf);
    draw_ring(pixmap, cx, cy, r * 0.34, 4.0, KZ_CREAM, alpha * 0.8, false, tf);
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.75, tf);
    draw_act_card(pixmap, "ACT I", "FROM GEARS TO NEURONS", sec, KZ_TEAL);

    // 1) 2.5..9.5s: Colorful Clockwork Gears + Human turning crank
    let gear_a = smoothstep(2.4, 3.4, sec) * (1.0 - smoothstep(8.6, 9.6, sec));
    if gear_a > 0.01 {
        let pop = ease_out_back(sub_t(sec, 2.5, 3.8));
        draw_solid_gear(pixmap, CX - 160.0, CY - 40.0, 145.0 * pop, 12, time * 0.8, KZ_GOLD, gear_a, tf);
        draw_solid_gear(pixmap, CX + 80.0, CY - 40.0, 95.0 * pop, 8, -time * 1.2 + 0.3, KZ_TEAL, gear_a, tf);
        draw_solid_gear(pixmap, CX + 210.0, CY + 115.0, 110.0 * pop, 10, time * 0.96, KZ_CORAL, gear_a, tf);
        draw_kz_horizon(pixmap, 810.0, 2100.0, KZ_NAVY, (10, 14, 34), gear_a, tf);
        draw_ab_hero(pixmap, CX - 345.0, 745.0, 1.45, KZ_ORANGE, HeroPose::Push, time * 8.0, true, gear_a, tf);
        draw_text_centered(pixmap, "MECHANICAL LOGIC", CX, 110.0, 18.0, 5.5, 2.0, KZ_GOLD, gear_a, tf);
    }

    // 2) 9.0..15.8s: Turing Tape Machine with Pastel Cards & Robot
    let tape_a = smoothstep(9.0, 10.0, sec) * (1.0 - smoothstep(14.8, 15.8, sec));
    if tape_a > 0.01 {
        let scroll = sec * 2.5;
        let base_cell = scroll.floor() as i32;
        let frac = scroll - base_cell as f32;
        let cell_w = 124.0;
        for offset in -7..=7 {
            let idx = base_cell + offset;
            let cx_c = CX + (offset as f32 - frac) * cell_w;
            let bit = if hash_u32(idx as u32 * 37 + 11) % 2 == 0 { "0" } else { "1" };
            let is_head = (cx_c - CX).abs() < cell_w * 0.55;
            let card_col = if is_head { KZ_GOLD } else if bit == "0" { KZ_TEAL } else { KZ_VIOLET };
            draw_rounded_rect(pixmap, cx_c - 50.0, CY - 62.0, 100.0, 124.0, 16.0, card_col, tape_a * if is_head { 1.0 } else { 0.72 }, false, tf);
            draw_text_centered(pixmap, bit, cx_c, CY, 30.0, 2.0, 2.6, KZ_NAVY, tape_a, tf);
        }
        draw_hud_brackets(pixmap, CX - 64.0, CY - 78.0, 128.0, 156.0, 22.0, 3.0, KZ_CREAM, tape_a, tf);
        draw_ab_hero(pixmap, CX, CY - 110.0, 1.15, KZ_ORANGE, HeroPose::Run, time * 14.0, true, tape_a, tf);
        draw_kz_character(pixmap, CX, CY + 195.0, 1.15, KZ_TEAL, true, time * 4.0, true, tape_a, tf);
        draw_text_centered(pixmap, "TURING TAPE : 0 AND 1", CX, 110.0, 18.0, 5.5, 2.0, KZ_TEAL, tape_a, tf);
    }

    // 3) 15.2..22.8s: Rigid IF/ELSE Tower Shattering when Reality (Trees & Clouds!) Appears
    let rules_a = smoothstep(15.2, 16.2, sec) * (1.0 - smoothstep(21.6, 22.8, sec));
    if rules_a > 0.01 {
        let shatter = ease_in_cubic(sub_t(sec, 17.8, 21.8));
        let failing = sec >= 17.5;
        draw_kz_horizon(pixmap, 810.0, 2100.0, KZ_MINT, (20, 95, 76), rules_a, tf);
        draw_kz_tree(pixmap, 360.0, 815.0, 1.3, KZ_MINT, rules_a, tf);
        draw_kz_cloud(pixmap, 1520.0, 340.0, 1.4, KZ_CREAM, rules_a * 0.85, tf);

        let boxes: [(f32, f32, &str, (u8, u8, u8)); 3] = [
            (CX, 280.0, "IF SKY == BLUE", KZ_BLUE),
            (CX - 280.0, 460.0, "IF LEAF == GREEN", KZ_TEAL),
            (CX + 280.0, 460.0, "ELSE ERROR", KZ_CORAL),
        ];
        for (i, &(bx, by, lbl, base_c)) in boxes.iter().enumerate() {
            let s = i as u32 * 41 + 9;
            let rx = bx + hash_signed(s) * 260.0 * shatter;
            let ry = by + (140.0 + hash_f32(s + 1) * 260.0) * shatter;
            let col = if failing { KZ_CORAL } else { base_c };
            let a = rules_a * (1.0 - shatter * 0.8);
            draw_rounded_rect(pixmap, rx - 155.0, ry - 36.0, 310.0, 72.0, 14.0, col, a, false, tf);
            draw_text_centered(pixmap, lbl, rx, ry, 13.0, 3.5, 1.6, KZ_CREAM, a, tf);
        }
        draw_text_centered(
            pixmap,
            if failing { "RIGID RULES BREAK!" } else { "HARD-CODED RULES" },
            CX,
            110.0,
            18.0,
            5.5,
            2.0,
            if failing { KZ_CORAL } else { KZ_CREAM },
            rules_a,
            tf,
        );
    }

    // 4) 22.2..30.0s: Bouncy Artificial Neuron + Colorful Sigmoid Activation
    let neur_a = smoothstep(22.2, 23.4, sec) * (1.0 - smoothstep(29.0, 30.0, sec));
    if neur_a > 0.01 {
        let nx = CX - 80.0;
        let ny = CY;
        let ys = [330.0f32, 540.0, 750.0];
        let cols = [KZ_TEAL, KZ_VIOLET, KZ_CORAL];
        for (i, &iy) in ys.iter().enumerate() {
            let ix = 340.0;
            draw_gradient_cubic(pixmap, (ix, iy), (lerp(ix, nx, 0.5), iy), (lerp(ix, nx, 0.5), ny), (nx, ny), 6.0, cols[i], KZ_GOLD, neur_a * 0.85, false, tf);
            let sp = eval_cubic((ix, iy), (lerp(ix, nx, 0.5), iy), (lerp(ix, nx, 0.5), ny), (nx, ny), (time * 1.4 + i as f32 * 0.3).fract());
            draw_solid_circle(pixmap, sp.0, sp.1, 9.0, KZ_CREAM, neur_a, false, tf);
            draw_solid_circle(pixmap, ix, iy, 22.0, cols[i], neur_a, false, tf);
        }
        draw_glow_circle(pixmap, nx, ny, 140.0, KZ_GOLD, neur_a * 0.6, tf);
        draw_solid_circle(pixmap, nx, ny, 48.0, KZ_GOLD, neur_a, false, tf);
        draw_solid_circle(pixmap, nx - 12.0, ny - 12.0, 16.0, KZ_CREAM, neur_a * 0.8, false, tf);

        let gx = 1220.0;
        let gy = CY;
        let gw = 340.0;
        let gh = 220.0;
        draw_rounded_rect(pixmap, gx - 20.0, gy - gh * 0.5 - 30.0, gw + 40.0, gh + 60.0, 20.0, KZ_NAVY, neur_a * 0.9, false, tf);
        stroke_rounded_rect(pixmap, gx - 20.0, gy - gh * 0.5 - 30.0, gw + 40.0, gh + 60.0, 20.0, 3.0, KZ_TEAL, neur_a, false, tf);

        let mut pb = PathBuilder::new();
        let draw_p = ease_out_cubic(sub_t(sec, 23.4, 27.2));
        for s in 0..=40 {
            let u = (s as f32 / 40.0) * draw_p;
            let x_val = lerp(-6.0, 6.0, u);
            let sig = 1.0 / (1.0 + (-x_val).exp());
            let px = gx + u * gw;
            let py = (gy + gh * 0.45) - sig * (gh * 0.9);
            if s == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        if let Some(p) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.blend_mode = BlendMode::SourceOver;
            paint.set_color(rgba(KZ_GOLD, neur_a));
            let stroke = Stroke { width: 5.0, line_cap: LineCap::Round, ..Stroke::default() };
            pixmap.stroke_path(&p, &paint, &stroke, tf, None);
        }
        draw_line(pixmap, nx + 44.0, ny, gx - 20.0, ny, 2.5, KZ_GOLD, neur_a * 0.75, false, tf);
        // Hero surfing up the Sigmoid Activation curve!
        let surf_u = draw_p;
        let sx_h = gx + surf_u * gw;
        let sx_v = lerp(-6.0, 6.0, surf_u);
        let sy_h = (gy + gh * 0.45) - (1.0 / (1.0 + (-sx_v).exp())) * (gh * 0.9) - 48.0;
        draw_ab_hero(pixmap, sx_h, sy_h, 0.95, KZ_ORANGE, HeroPose::Surf, time * 6.0, true, neur_a, tf);
        draw_text_centered(pixmap, "THE ARTIFICIAL NEURON", CX, 110.0, 18.0, 5.5, 2.0, KZ_GOLD, neur_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_BOT);
}
