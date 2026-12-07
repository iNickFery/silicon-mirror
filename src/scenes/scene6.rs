use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.8, tf);
    draw_act_card(pixmap, "ACT VI", "SWARMS, BODIES & RECURSION", sec, KZ_GOLD);

    // 1) 2.5..12.0s: 5 Cute Kurzgesagt Robots passing glowing messages in a pentagon!
    let swarm_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(10.8, 12.0, sec));
    if swarm_a > 0.01 {
        let names = ["PLANNER", "CODER", "CRITIC", "RESEARCH", "VERIFY"];
        let cols = [KZ_TEAL, KZ_GOLD, KZ_CORAL, KZ_VIOLET, KZ_MINT];
        let mut pts = [(0.0f32, 0.0f32); 5];
        for i in 0..5 {
            let a = (i as f32 / 5.0) * TAU - FRAC_PI_2;
            pts[i] = (CX + a.cos() * 270.0, CY + 20.0 + a.sin() * 230.0);
        }

        for i in 0..5 {
            for j in (i + 1)..5 {
                draw_line(pixmap, pts[i].0, pts[i].1, pts[j].0, pts[j].1, 3.0, KZ_CREAM, swarm_a * 0.25, false, tf);
                let pkt = (time * 0.7 + (i * 3 + j) as f32 * 0.21).fract();
                draw_solid_circle(pixmap, lerp(pts[i].0, pts[j].0, pkt), lerp(pts[i].1, pts[j].1, pkt), 8.0, KZ_GOLD, swarm_a, false, tf);
            }
        }

        for i in 0..5 {
            let (px, py) = pts[i];
            draw_kz_character(pixmap, px, py, 0.85, cols[i], true, time * 2.5 + i as f32, px < CX, swarm_a, tf);
            draw_text_centered(pixmap, names[i], px, py + 76.0, 13.0, 3.5, 1.5, cols[i], swarm_a, tf);
        }
        draw_text_centered(pixmap, "MULTI-AGENT TEAMWORK", CX, 94.0, 18.0, 5.5, 2.0, KZ_TEAL, swarm_a, tf);
    }

    // 2) 11.2..21.2s: Sleek Solid Robotic Arm painting a glowing Coral Infinity Ribbon
    let arm_a = smoothstep(11.2, 12.4, sec) * (1.0 - smoothstep(20.0, 21.2, sec));
    if arm_a > 0.01 {
        let base_x = CX - 260.0;
        let base_y = CY + 150.0;
        let l1 = 270.0f32;
        let l2 = 240.0f32;
        let t_inf = time * 1.6;
        let tx = CX + 130.0 + t_inf.sin() * 145.0;
        let ty = CY - 20.0 + (t_inf * 2.0).sin() * 85.0;

        let dx = tx - base_x;
        let dy = ty - base_y;
        let dist = dx.hypot(dy).clamp((l1 - l2).abs() + 10.0, l1 + l2 - 8.0);
        let cos_q2 = ((dist * dist - l1 * l1 - l2 * l2) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
        let q2 = -cos_q2.acos();
        let q1 = dy.atan2(dx) - (l2 * q2.sin()).atan2(l1 + l2 * q2.cos());

        let ex = base_x + q1.cos() * l1;
        let ey = base_y + q1.sin() * l1;
        let wx = ex + (q1 + q2).cos() * l2;
        let wy = ey + (q1 + q2).sin() * l2;

        draw_kz_horizon(pixmap, base_y + 25.0, 2200.0, KZ_NAVY, (10, 15, 36), arm_a, tf);
        for s in 0..64 {
            let u0 = (s as f32 / 64.0) * TAU;
            let u1 = ((s + 1) as f32 / 64.0) * TAU;
            draw_line(
                pixmap,
                CX + 130.0 + u0.sin() * 145.0,
                CY - 20.0 + (u0 * 2.0).sin() * 85.0,
                CX + 130.0 + u1.sin() * 145.0,
                CY - 20.0 + (u1 * 2.0).sin() * 85.0,
                5.5,
                KZ_CORAL,
                arm_a * 0.6,
                false,
                tf,
            );
        }

        draw_rounded_rect(pixmap, base_x - 65.0, base_y - 10.0, 130.0, 42.0, 14.0, KZ_CREAM, arm_a, false, tf);
        draw_line(pixmap, base_x, base_y, ex, ey, 24.0, KZ_TEAL, arm_a, false, tf);
        draw_line(pixmap, ex, ey, wx, wy, 18.0, KZ_VIOLET, arm_a, false, tf);
        draw_solid_circle(pixmap, base_x, base_y, 20.0, KZ_GOLD, arm_a, false, tf);
        draw_solid_circle(pixmap, ex, ey, 16.0, KZ_CREAM, arm_a, false, tf);
        draw_solid_circle(pixmap, wx, wy, 14.0, KZ_GOLD, arm_a, false, tf);
        draw_text_centered(pixmap, "BODIES IN THE REAL WORLD", CX, 94.0, 18.0, 5.5, 2.0, KZ_GOLD, arm_a, tf);
    }

    // 3) 20.4..30.0s: Kurzgesagt Robot Evolution Ladder (Small -> Medium -> Giant Gold AI!)
    let rec_a = smoothstep(20.4, 21.6, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if rec_a > 0.01 {
        draw_kz_horizon(pixmap, 790.0, 2200.0, KZ_NAVY, (10, 15, 36), rec_a, tf);
        let p1 = ease_out_back(sub_t(sec, 20.6, 22.0));
        let p2 = ease_out_back(sub_t(sec, 22.2, 23.8));
        let p3 = ease_out_back(sub_t(sec, 24.0, 26.0));

        draw_kz_character(pixmap, 480.0, 725.0, 0.9 * p1, KZ_TEAL, true, time * 2.0, true, rec_a, tf);
        if p1 > 0.5 { draw_text_centered(pixmap, "GEN 1", 480.0, 845.0, 13.0, 3.5, 1.5, KZ_TEAL, rec_a, tf); }

        if p2 > 0.05 {
            draw_arrow(pixmap, 580.0, 660.0, 810.0, 620.0, 4.0, 14.0, KZ_CREAM, rec_a * 0.7, tf);
            draw_kz_character(pixmap, 930.0, 665.0, 1.45 * p2, KZ_VIOLET, true, time * 2.2, true, rec_a, tf);
            if p2 > 0.5 { draw_text_centered(pixmap, "GEN 2", 930.0, 845.0, 14.0, 3.5, 1.6, KZ_VIOLET, rec_a, tf); }
        }

        if p3 > 0.05 {
            draw_arrow(pixmap, 1080.0, 580.0, 1290.0, 520.0, 5.0, 16.0, KZ_GOLD, rec_a * 0.85, tf);
            draw_glow_circle(pixmap, 1460.0, 540.0, 220.0 * p3, KZ_GOLD, rec_a * 0.35, tf);
            draw_kz_character(pixmap, 1460.0, 575.0, 2.25 * p3, KZ_GOLD, true, time * 2.5, false, rec_a, tf);
            if p3 > 0.5 { draw_text_centered(pixmap, "GEN 3+", 1460.0, 845.0, 16.0, 4.0, 1.8, KZ_GOLD, rec_a, tf); }
        }
        draw_text_centered(pixmap, "AI IMPROVING ITSELF", CX, 100.0, 18.0, 5.5, 2.0, KZ_CREAM, rec_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_RED);
    let _ = Transform::identity();
}
