use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.09, tf);
    draw_act_card(pixmap, "ACT VI", "AGENTS, BODIES & RECURSION", sec, AMBER);

    // 1) 2.5..11.8s: Multi-Agent Swarm Pentagon passing task packets
    let swarm_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(10.8, 12.0, sec));
    if swarm_a > 0.01 {
        let names = ["PLANNER", "CODER", "CRITIC", "RESEARCH", "VERIFY"];
        let cols = [CYAN, AMBER, CORAL, PURPLE, WHITE];
        let mut pts = [(0.0f32, 0.0f32); 5];
        for i in 0..5 {
            let a = (i as f32 / 5.0) * TAU - FRAC_PI_2;
            pts[i] = (CX + a.cos() * 270.0, CY + 20.0 + a.sin() * 230.0);
        }

        // All-to-all agent communication arcs + traveling task packets
        for i in 0..5 {
            for j in (i + 1)..5 {
                draw_line(pixmap, pts[i].0, pts[i].1, pts[j].0, pts[j].1, 1.5, PURPLE, swarm_a * 0.35, true, tf);
                let pkt = (time * 0.75 + (i * 3 + j) as f32 * 0.21).fract();
                let px = lerp(pts[i].0, pts[j].0, pkt);
                let py = lerp(pts[i].1, pts[j].1, pkt);
                draw_luminous_node(pixmap, px, py, 4.0, lerp_rgb(cols[i], cols[j], pkt), swarm_a * 0.9, tf);
            }
        }

        for i in 0..5 {
            let (px, py) = pts[i];
            draw_glow_circle(pixmap, px, py, 65.0, cols[i], swarm_a * 0.4, tf);
            draw_luminous_node(pixmap, px, py, 16.0, cols[i], swarm_a, tf);
            draw_ring(pixmap, px, py, 26.0 + (time * 3.0 + i as f32).sin().abs() * 6.0, 2.0, cols[i], swarm_a * 0.7, true, tf);
            draw_text_centered(pixmap, names[i], px, py + 46.0, 12.0, 3.5, 1.4, cols[i], swarm_a * 0.95, tf);
        }

        draw_text_centered(pixmap, "MULTI-AGENT SWARM INTELLIGENCE", CX, 94.0, 16.0, 5.0, 1.7, CYAN, swarm_a * 0.94, tf);
    }

    // 2) 11.2..21.2s: 2-Link Inverse-Kinematics Robotic Arm tracing a glowing infinity curve
    let arm_a = smoothstep(11.2, 12.4, sec) * (1.0 - smoothstep(20.0, 21.2, sec));
    if arm_a > 0.01 {
        let base_x = CX - 260.0;
        let base_y = CY + 140.0;
        let l1 = 270.0f32;
        let l2 = 240.0f32;

        // Target moving along infinity curve (lemniscate) on right
        let t_inf = time * 1.6;
        let tx = CX + 130.0 + t_inf.sin() * 145.0;
        let ty = CY - 20.0 + (t_inf * 2.0).sin() * 85.0;

        // Analytic 2-link IK
        let dx = tx - base_x;
        let dy = ty - base_y;
        let dist = dx.hypot(dy).clamp((l1 - l2).abs() + 10.0, l1 + l2 - 8.0);
        let cos_q2 = ((dist * dist - l1 * l1 - l2 * l2) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
        let q2 = -cos_q2.acos(); // elbow-up
        let q1 = dy.atan2(dx) - (l2 * q2.sin()).atan2(l1 + l2 * q2.cos());

        let ex = base_x + q1.cos() * l1;
        let ey = base_y + q1.sin() * l1;
        let wx = ex + (q1 + q2).cos() * l2;
        let wy = ey + (q1 + q2).sin() * l2;

        // Draw faint glowing infinity trail
        let segs = 64;
        for s in 0..segs {
            let u0 = (s as f32 / segs as f32) * TAU;
            let u1 = ((s + 1) as f32 / segs as f32) * TAU;
            let p0 = (CX + 130.0 + u0.sin() * 145.0, CY - 20.0 + (u0 * 2.0).sin() * 85.0);
            let p1 = (CX + 130.0 + u1.sin() * 145.0, CY - 20.0 + (u1 * 2.0).sin() * 85.0);
            draw_line(pixmap, p0.0, p0.1, p1.0, p1.1, 2.2, AMBER, arm_a * 0.42, true, tf);
        }

        // Base pedestal
        draw_rounded_rect(pixmap, base_x - 55.0, base_y, 110.0, 32.0, 8.0, BG_MID, arm_a * 0.85, false, tf);
        stroke_rounded_rect(pixmap, base_x - 55.0, base_y, 110.0, 32.0, 8.0, 2.0, CYAN, arm_a * 0.85, true, tf);

        // Robotic links
        draw_line(pixmap, base_x, base_y, ex, ey, 12.0, CYAN, arm_a * 0.75, true, tf);
        draw_line(pixmap, base_x, base_y, ex, ey, 4.0, WHITE, arm_a * 0.9, true, tf);
        draw_line(pixmap, ex, ey, wx, wy, 9.0, PURPLE, arm_a * 0.8, true, tf);
        draw_line(pixmap, ex, ey, wx, wy, 3.0, WHITE, arm_a * 0.9, true, tf);

        // Joints & glowing effector
        draw_luminous_node(pixmap, base_x, base_y, 14.0, CYAN, arm_a, tf);
        draw_luminous_node(pixmap, ex, ey, 12.0, WHITE, arm_a, tf);
        draw_luminous_node(pixmap, wx, wy, 10.0, AMBER, arm_a, tf);
        draw_star_flare(pixmap, wx, wy, 48.0, AMBER, arm_a * 0.9, tf);

        draw_text_centered(pixmap, "EMBODIED AI : KINEMATICS", CX, 94.0, 16.0, 5.0, 1.7, AMBER, arm_a * 0.94, tf);
    }

    // 3) 20.4..30.0s: Recursive Self-Improvement Spiral (GEN 1 -> GEN 2 -> GEN 3...)
    let rec_a = smoothstep(20.4, 21.6, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if rec_a > 0.01 {
        let accel = (sec - 20.4).max(0.0);
        let speed = 1.8 + accel * 0.85;
        let gen_num = (1 + (accel * 0.75) as u32).min(99);

        for ring in 0..4 {
            let fr = ring as f32;
            let r = 85.0 + fr * 62.0;
            let a = time * speed * (if ring % 2 == 0 { 1.0 } else { -1.3 }) + fr;
            let col = match ring % 3 { 0 => CYAN, 1 => AMBER, _ => PURPLE };
            draw_arc(pixmap, CX, CY, r, a, a + PI * 1.45, 3.8, col, rec_a * 0.85, true, tf);
            let tip_x = CX + (a + PI * 1.45).cos() * r;
            let tip_y = CY + (a + PI * 1.45).sin() * r;
            draw_luminous_node(pixmap, tip_x, tip_y, 6.0, WHITE, rec_a, tf);
        }

        draw_glow_circle(pixmap, CX, CY, 115.0, WHITE, rec_a * 0.45, tf);
        draw_text_centered(pixmap, &format!("GEN {gen_num}"), CX, CY, 22.0, 6.0, 2.0, WHITE, rec_a, tf);
        draw_text_centered(pixmap, "RECURSIVE SELF-IMPROVEMENT", CX, 94.0, 16.0, 5.0, 1.7, WHITE, rec_a * 0.94, tf);
    }

    draw_scene_caption(pixmap, "ACT VI : AGENTS, BODIES & RECURSION", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.46);

    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let outro = smoothstep(28.8, 30.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
