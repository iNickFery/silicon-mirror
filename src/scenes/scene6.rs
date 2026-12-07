use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let wake_shake = if sec > 34.0 && sec < 36.5 {
        (-(sec - 34.0) * 2.2).exp() * 14.0
    } else {
        0.0
    };
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, wake_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.35, AB_AI, tf);

    // 1) 0..16s: Hero feeds Data Streams into Cyan Core -> Core Grows Giant!
    if sec < 16.5 {
        let sa = 1.0 - smoothstep(14.5, 16.5, sec);
        let grow = ease_in_out_cubic(sub_t(sec, 2.0, 14.0));
        let core_r = lerp(22.0, 115.0, grow);

        draw_stick_figure(pixmap, 360.0, 680.0, 1.35, AB_HERO, StickPose::Reach, time * 8.0, true, sa, tf);
        for k in 0..8 {
            let fk = k as f32;
            let u = (time * 0.9 + fk * 0.125).fract();
            let px = lerp(420.0, CX + 120.0, u);
            let py = lerp(635.0, CY, u) - (u * std::f32::consts::PI).sin() * (80.0 + (k % 3) as f32 * 40.0);
            draw_luminous_node(pixmap, px, py, 5.0, if k % 2 == 0 { AB_GOLD } else { AB_AI }, sa, tf);
        }

        draw_glow_circle(pixmap, CX + 120.0, CY, core_r * 2.2, AB_AI, sa * 0.6, tf);
        draw_luminous_node(pixmap, CX + 120.0, CY, core_r * 0.45, AB_AI, sa, tf);
        draw_ring(pixmap, CX + 120.0, CY, core_r, 3.5, AB_CHALK, sa * 0.85, true, tf);
    }

    // 2) 15..33s: Alan Becker 5-Stick Squad (Hero + 4 Colored Clones) in Synchronized Pentagon!
    if sec >= 15.0 && sec < 34.0 {
        let sq_a = smoothstep(15.0, 16.5, sec) * (1.0 - smoothstep(32.0, 34.0, sec));
        let cols = [AB_HERO, AB_AI, AB_PURPLE, AB_GOLD, AB_MINT];
        let mut pts = [(0.0f32, 0.0f32); 5];
        for i in 0..5 {
            let a = (i as f32 / 5.0) * TAU - FRAC_PI_2 + (sec - 15.0) * 0.18;
            pts[i] = (CX + a.cos() * 310.0, CY + a.sin() * 250.0);
        }

        for i in 0..5 {
            for j in (i + 1)..5 {
                draw_line(pixmap, pts[i].0, pts[i].1, pts[j].0, pts[j].1, 1.8, AB_AI, sq_a * 0.35, true, tf);
                let pkt = (time * 1.1 + (i * 3 + j) as f32 * 0.19).fract();
                draw_luminous_node(pixmap, lerp(pts[i].0, pts[j].0, pkt), lerp(pts[i].1, pts[j].1, pkt), 4.5, lerp_rgb(cols[i], cols[j], pkt), sq_a, tf);
            }
        }

        for i in 0..5 {
            let (px, py) = pts[i];
            draw_stick_figure(pixmap, px, py, 1.1, cols[i], StickPose::Attack, (time * 2.0 + i as f32).fract(), px < CX, sq_a, tf);
        }
    }

    // 3) 31..45s: Squad Channels Energy into Center -> Awakening the Colossal Omega Boss!
    if sec >= 31.0 {
        let oa = smoothstep(31.0, 33.5, sec);
        let charge_p = ease_out_expo(sub_t(sec, 32.0, 39.0));
        let r_boss = lerp(25.0, 155.0, charge_p);

        if sec >= 34.0 && sec < 37.0 {
            draw_explosion(pixmap, CX, CY, 480.0, sub_t(sec, 34.0, 37.0), AB_AI, tf);
        }

        // 5 Stick figures hovering below in awe as Omega awakens!
        let cols = [AB_HERO, AB_AI, AB_PURPLE, AB_GOLD, AB_MINT];
        for i in 0..5 {
            let hx = CX - 340.0 + i as f32 * 170.0;
            let hy = 780.0;
            draw_stick_figure(pixmap, hx, hy, 1.05, cols[i], StickPose::Reach, time * 5.0, hx < CX, oa, tf);
            if sec < 36.5 {
                draw_line(pixmap, hx, hy - 35.0, CX, CY, 2.5, cols[i], oa * (1.0 - sub_t(sec, 34.5, 36.5)), true, tf);
            }
        }

        draw_omega_boss(pixmap, CX, CY - 55.0, r_boss, 0.0, time, oa, tf);
    }

    draw_vignette(pixmap, 0.45);
    let intro = 1.0 - smoothstep(0.0, 0.7, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, intro, false);
    }
}
