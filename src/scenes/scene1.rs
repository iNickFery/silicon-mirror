use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke};

fn draw_gear(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    radius: f32,
    teeth: usize,
    angle: f32,
    rgb: (u8, u8, u8),
    alpha: f32,
    tf: tiny_skia::Transform,
) {
    if alpha <= 0.005 {
        return;
    }
    draw_ring(pixmap, cx, cy, radius * 0.78, 2.4, rgb, alpha * 0.85, true, tf);
    draw_ring(pixmap, cx, cy, radius * 0.32, 2.0, WHITE, alpha * 0.6, true, tf);
    for t in 0..teeth {
        let a = angle + (t as f32 / teeth as f32) * TAU;
        let x1 = cx + a.cos() * (radius * 0.78);
        let y1 = cy + a.sin() * (radius * 0.78);
        let x2 = cx + a.cos() * (radius * 1.02);
        let y2 = cy + a.sin() * (radius * 1.02);
        draw_line(pixmap, x1, y1, x2, y2, 6.0, rgb, alpha * 0.85, true, tf);
    }
    for s in 0..4 {
        let a = angle + s as f32 * (TAU / 4.0);
        draw_line(
            pixmap,
            cx + a.cos() * (radius * 0.32),
            cy + a.sin() * (radius * 0.32),
            cx + a.cos() * (radius * 0.78),
            cy + a.sin() * (radius * 0.78),
            2.2,
            rgb,
            alpha * 0.65,
            true,
            tf,
        );
    }
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let fail_shake = if sec >= 17.5 && sec <= 19.5 {
        let dt = sec - 17.5;
        (-dt * 2.8).exp() * 11.0
    } else {
        0.0
    };

    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.04, 0.98, ease_in_out_cubic(local_t)),
        rot_deg: 0.0,
    }
    .with_shake(time, fail_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.1, tf);
    draw_act_card(pixmap, "ACT I", "FROM GEARS TO NEURONS", sec, CYAN);

    // 1) 2.5..9.5s: Interlocking Mechanical Gears
    let gear_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(8.5, 9.6, sec));
    if gear_a > 0.01 {
        draw_gear(pixmap, CX - 190.0, CY - 40.0, 145.0, 16, time * 0.8, CYAN, gear_a, tf);
        draw_gear(pixmap, CX + 45.0, CY - 40.0, 95.0, 10, -time * 1.28 + 0.2, AMBER, gear_a, tf);
        draw_gear(pixmap, CX + 205.0, CY + 85.0, 118.0, 12, time * 1.06, PURPLE, gear_a, tf);
        draw_text_centered(pixmap, "MECHANICAL CALCULATION", CX, 115.0, 16.0, 5.0, 1.7, CYAN, gear_a * 0.9, tf);
    }

    // 2) 8.5..15.5s: Alan Turing's Infinite Binary Tape & Read/Write Head
    let tape_a = smoothstep(8.5, 9.6, sec) * (1.0 - smoothstep(14.5, 15.6, sec));
    if tape_a > 0.01 {
        let scroll = sec * 2.6;
        let base_cell = scroll.floor() as i32;
        let frac = scroll - base_cell as f32;
        let cell_w = 115.0;

        for offset in -8..=8 {
            let cell_idx = base_cell + offset;
            let cx_cell = CX + (offset as f32 - frac) * cell_w;
            let dist_center = (cx_cell - CX).abs();
            let edge_fade = (1.0 - (dist_center / 900.0)).clamp(0.0, 1.0);
            let bit = if hash_u32(cell_idx as u32 * 37 + 11) % 2 == 0 { "0" } else { "1" };
            let is_head = dist_center < cell_w * 0.55;
            let col = if is_head { AMBER } else { CYAN };

            draw_rounded_rect(pixmap, cx_cell - 48.0, CY - 55.0, 96.0, 110.0, 12.0, BG_MID, tape_a * edge_fade * 0.65, false, tf);
            stroke_rounded_rect(pixmap, cx_cell - 48.0, CY - 55.0, 96.0, 110.0, 12.0, if is_head { 2.8 } else { 1.6 }, col, tape_a * edge_fade * 0.88, true, tf);
            draw_text_centered(pixmap, bit, cx_cell, CY, 28.0, 2.0, 2.4, if is_head { WHITE } else { col }, tape_a * edge_fade, tf);
        }

        // Read/Write Scanner Head
        draw_hud_brackets(pixmap, CX - 64.0, CY - 78.0, 128.0, 156.0, 20.0, 2.4, AMBER, tape_a * 0.92, tf);
        draw_line(pixmap, CX, CY - 140.0, CX, CY - 82.0, 2.5, AMBER, tape_a * 0.85, true, tf);
        draw_text_centered(pixmap, "TURING MACHINE : READ / WRITE", CX, 115.0, 16.0, 5.0, 1.7, AMBER, tape_a * 0.9, tf);
    }

    // 3) 14.5..22.5s: Rigid IF/ELSE Rules Shattering Under Real-World Chaos
    let rules_a = smoothstep(14.5, 15.5, sec) * (1.0 - smoothstep(21.5, 22.8, sec));
    if rules_a > 0.01 {
        let shatter_p = ease_in_cubic(sub_t(sec, 17.5, 21.8));
        let is_failing = sec >= 17.2;

        let rule_boxes: [(f32, f32, &str); 3] = [
            (CX, 285.0, "IF PIXEL > 128"),
            (CX - 330.0, 505.0, "IF EDGE == LINE"),
            (CX + 330.0, 505.0, "ELSE REJECT"),
        ];
        for &(a, b) in &[(0usize, 1usize), (0, 2)] {
            let pa = rule_boxes[a];
            let pb = rule_boxes[b];
            let col = if is_failing { CORAL } else { CYAN };
            draw_line(pixmap, pa.0, pa.1 + 36.0 + shatter_p * 80.0, pb.0, pb.1 - 36.0 + shatter_p * 140.0, 2.0, col, rules_a * (1.0 - shatter_p * 0.7) * 0.6, true, tf);
        }

        for (idx, &(bx, by, label)) in rule_boxes.iter().enumerate() {
            let s = idx as u32 * 41 + 9;
            let rx = bx + hash_signed(s) * 240.0 * shatter_p;
            let ry = by + (110.0 + hash_f32(s + 1) * 260.0) * shatter_p;
            let col = if is_failing { CORAL } else { CYAN };
            let ba = rules_a * (1.0 - shatter_p * 0.85);
            draw_rounded_rect(pixmap, rx - 155.0, ry - 36.0, 310.0, 72.0, 10.0, BG_MID, ba * 0.65, false, tf);
            stroke_rounded_rect(pixmap, rx - 155.0, ry - 36.0, 310.0, 72.0, 10.0, 2.0, col, ba * 0.88, true, tf);
            draw_text_centered(pixmap, label, rx, ry, 13.0, 3.5, 1.5, if is_failing { CORAL } else { WHITE }, ba * 0.94, tf);
        }

        if is_failing {
            draw_text_centered(pixmap, "RULES SHATTER ON REALITY", CX, 115.0, 16.0, 5.0, 1.7, CORAL, rules_a * 0.95, tf);
        }
    }

    // 4) 22.0..30.0s: Birth of the Artificial Neuron (Weighted Inputs -> Sigmoid Activation!)
    let neur_a = smoothstep(22.0, 23.2, sec) * (1.0 - smoothstep(29.0, 30.0, sec));
    if neur_a > 0.01 {
        let inputs_y = [330.0f32, 540.0, 750.0];
        let weights = [0.85f32, 0.42, 0.96];
        let nx = CX - 80.0;
        let ny = CY;

        for (i, &iy) in inputs_y.iter().enumerate() {
            let ix = 340.0;
            let w = weights[i];
            let pulse = (time * 1.4 + i as f32 * 0.3).fract();
            draw_gradient_cubic(pixmap, (ix, iy), (lerp(ix, nx, 0.5), iy), (lerp(ix, nx, 0.5), ny), (nx, ny), 1.5 + w * 4.5, CYAN, AMBER, neur_a * 0.65, true, tf);
            let sp = eval_cubic((ix, iy), (lerp(ix, nx, 0.5), iy), (lerp(ix, nx, 0.5), ny), (nx, ny), pulse);
            draw_luminous_node(pixmap, sp.0, sp.1, 4.5, WHITE, neur_a * 0.9, tf);
            draw_luminous_node(pixmap, ix, iy, 11.0, CYAN, neur_a, tf);
            let w_lbl = format!("W{}", i + 1);
            draw_text_centered(pixmap, &w_lbl, ix - 55.0, iy, 13.0, 3.0, 1.5, CYAN, neur_a * 0.85, tf);
        }

        // Summing Nucleus
        let fire = (time * 2.2).sin().abs();
        draw_glow_circle(pixmap, nx, ny, 120.0 + fire * 35.0, AMBER, neur_a * 0.55, tf);
        draw_luminous_node(pixmap, nx, ny, 28.0, AMBER, neur_a, tf);
        draw_ring(pixmap, nx, ny, 44.0, 2.5, WHITE, neur_a * 0.75, true, tf);

        // Live Sigmoid Activation Curve on right
        let gx = 1220.0;
        let gy = CY;
        let gw = 340.0;
        let gh = 240.0;
        draw_rounded_rect(pixmap, gx - 20.0, gy - gh * 0.5 - 30.0, gw + 40.0, gh + 60.0, 16.0, BG_MID, neur_a * 0.55, false, tf);
        stroke_rounded_rect(pixmap, gx - 20.0, gy - gh * 0.5 - 30.0, gw + 40.0, gh + 60.0, 16.0, 1.6, CYAN, neur_a * 0.55, true, tf);

        let mut pb = PathBuilder::new();
        let draw_p = ease_out_cubic(sub_t(sec, 23.5, 27.5));
        let steps = 48;
        for s in 0..=steps {
            let u = (s as f32 / steps as f32) * draw_p;
            let x_val = lerp(-6.0, 6.0, u);
            let sig = 1.0 / (1.0 + (-x_val).exp());
            let px = gx + u * gw;
            let py = (gy + gh * 0.45) - sig * (gh * 0.9);
            if s == 0 {
                pb.move_to(px, py);
            } else {
                pb.line_to(px, py);
            }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.blend_mode = BlendMode::Plus;
            paint.set_color(rgba(AMBER, neur_a * 0.95));
            let stroke = Stroke { width: 3.4, line_cap: LineCap::Round, ..Stroke::default() };
            pixmap.stroke_path(&path, &paint, &stroke, tf, None);
        }
        draw_line(pixmap, nx + 44.0, ny, gx - 20.0, ny, 2.5, AMBER, neur_a * 0.75, true, tf);
        draw_text_centered(pixmap, "ACTIVATION", gx + gw * 0.5, gy + gh * 0.5 + 16.0, 12.0, 3.5, 1.4, WHITE, neur_a * 0.8, tf);
        draw_text_centered(pixmap, "THE ARTIFICIAL NEURON", CX, 115.0, 16.0, 5.0, 1.7, AMBER, neur_a * 0.92, tf);
    }

    draw_scene_caption(pixmap, "ACT I : FROM GEARS TO NEURONS", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.46);

    let intro = 1.0 - smoothstep(0.0, 0.7, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro, false);
    }
    let outro = smoothstep(29.0, 30.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
