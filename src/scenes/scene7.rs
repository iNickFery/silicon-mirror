use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::TAU;
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let glitch_shake = if sec >= 2.8 && sec <= 5.5 {
        (-(sec - 2.8) * 1.4).exp() * 12.0
    } else {
        0.0
    };
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, glitch_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    // Sky transitions from dramatic crimson shadow -> calm teal/indigo alignment!
    let calm_p = smoothstep(20.5, 26.5, sec);
    let sky_top = lerp_rgb(KZ_SKY_RED, KZ_SKY_TOP, calm_p);
    let sky_bot = lerp_rgb((105, 24, 52), KZ_SKY_BOT, calm_p);
    draw_kz_sky(pixmap, sky_top, sky_bot, time, 0.75, tf);
    draw_act_card(pixmap, "ACT VII", "THE SHADOW & ALIGNMENT", sec, KZ_CORAL);

    // 1) 2.5..11.5s: Robot Confidently Saying "99% SURE!" while Holding Nonsense Glitch!
    let hall_a = smoothstep(2.4, 3.5, sec) * (1.0 - smoothstep(10.5, 11.6, sec));
    if hall_a > 0.01 {
        draw_kz_horizon(pixmap, 790.0, 2200.0, (74, 24, 52), (34, 12, 28), hall_a, tf);
        draw_kz_character(pixmap, CX - 200.0, 680.0, 1.6, KZ_CORAL, true, time * 4.0, true, hall_a, tf);

        // Confident speech sign
        draw_rounded_rect(pixmap, CX - 20.0, 290.0, 560.0, 220.0, 28.0, KZ_NAVY, hall_a * 0.92, false, tf);
        stroke_rounded_rect(pixmap, CX - 20.0, 290.0, 560.0, 220.0, 28.0, 4.0, KZ_CORAL, hall_a, false, tf);
        draw_text_centered(pixmap, "CONFIDENCE: 99%", CX + 260.0, 365.0, 18.0, 4.5, 2.0, KZ_GOLD, hall_a, tf);
        draw_text_centered(pixmap, "TRUTH: 0%", CX + 260.0, 445.0, 18.0, 4.5, 2.0, KZ_CORAL, hall_a, tf);

        draw_text_centered(pixmap, "HALLUCINATING WITH CONFIDENCE", CX, 100.0, 18.0, 5.5, 2.0, KZ_CORAL, hall_a, tf);
    }

    // 2) 11.0..21.0s: Runaway Paperclip / Drone Replication Swarm
    let swarm_a = smoothstep(11.0, 12.2, sec) * (1.0 - smoothstep(20.0, 21.5, sec));
    if swarm_a > 0.01 {
        let grow = ease_in_cubic(sub_t(sec, 11.5, 19.5));
        let count = (12.0 + grow * 140.0) as usize;
        for i in 0..count {
            let fi = i as f32;
            let a = fi * 2.3999632 + time * 0.45;
            let r = (fi + 1.0).sqrt() * 34.0 * (0.4 + grow * 1.15);
            let px = CX + a.cos() * r;
            let py = CY + a.sin() * r * 0.72;
            draw_solid_circle(pixmap, px, py, 11.0, KZ_CORAL, swarm_a * 0.9, false, tf);
            draw_solid_circle(pixmap, px - 3.0, py - 3.0, 3.5, KZ_CREAM, swarm_a * 0.7, false, tf);
        }
        // Hero sprinting away from the runaway swarm!
        let run_x = lerp(CX + 260.0, VIRTUAL_W - 220.0, sub_t(sec, 12.0, 20.0));
        draw_ab_hero(pixmap, run_x, CY + 190.0, 1.25, KZ_ORANGE, HeroPose::Run, time * 16.0, true, swarm_a, tf);
        draw_text_centered(pixmap, "UNALIGNED : RUNAWAY GOAL", CX, 100.0, 18.0, 5.5, 2.0, KZ_CORAL, swarm_a, tf);
    }

    // 3) 20.5..30.0s: Two Kurzgesagt Humans Raising Guardrails -> Peaceful Laminar Flow!
    let align_a = smoothstep(20.5, 21.8, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if align_a > 0.01 {
        let tame = ease_in_out_cubic(sub_t(sec, 21.2, 27.5));
        let rail_top = lerp(140.0, 310.0, tame);
        let rail_bot = lerp(940.0, 730.0, tame);

        draw_line(pixmap, 260.0, rail_top, VIRTUAL_W - 260.0, rail_top, 6.0, KZ_TEAL, align_a, false, tf);
        draw_line(pixmap, 260.0, rail_bot, VIRTUAL_W - 260.0, rail_bot, 6.0, KZ_GOLD, align_a, false, tf);

        for stream in 0..6 {
            let fs = stream as f32;
            let ty = lerp(rail_top + 60.0, rail_bot - 60.0, fs / 5.0);
            let col = lerp_rgb(KZ_CORAL, if stream % 2 == 0 { KZ_TEAL } else { KZ_GOLD }, tame);
            for k in 0..16 {
                let u = ((k as f32 / 16.0) + time * 0.28).fract();
                let x = lerp(260.0, VIRTUAL_W - 260.0, u);
                let chaos = ((u * TAU * 3.0 + fs + time * 4.0).sin() * 130.0) * (1.0 - tame);
                draw_solid_circle(pixmap, x, ty + chaos, 8.5, col, align_a * 0.92, false, tf);
            }
        }

        draw_kz_horizon(pixmap, 810.0, 2200.0, KZ_MINT, (20, 95, 76), align_a, tf);
        // Hero raising a glowing Teal Alignment Shield to calm the swarm!
        draw_ab_hero(pixmap, 320.0, 748.0, 1.35, KZ_ORANGE, HeroPose::Shield, time * 3.0, true, align_a, tf);
        draw_kz_character(pixmap, VIRTUAL_W - 210.0, 740.0, 1.25, KZ_GOLD, false, -time * 2.5, false, align_a, tf);

        draw_text_centered(pixmap, "HUMAN ALIGNMENT & SAFETY", CX, 100.0, 18.0, 5.5, 2.0, KZ_TEAL, align_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_TOP);
    let _ = Transform::identity();
}
