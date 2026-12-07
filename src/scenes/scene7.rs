use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let glitch_shake = if sec >= 2.8 && sec <= 6.5 {
        (-(sec - 2.8) * 1.1).exp() * 14.0
    } else if sec >= 11.5 && sec <= 21.0 && (sec * 6.5).fract() < 0.08 {
        6.5
    } else {
        0.0
    };

    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, glitch_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.08, tf);
    draw_act_card(pixmap, "ACT VII", "THE SHADOW & ALIGNMENT", sec, CORAL);

    // 1) 2.5..11.5s: Hallucination Breach (CONFIDENCE: 99% | TRUTH: 0%)
    let hall_a = smoothstep(2.4, 3.5, sec) * (1.0 - smoothstep(10.5, 11.6, sec));
    if hall_a > 0.01 {
        draw_screen_overlay(pixmap, CORAL, hall_a * 0.09, true);
        // Phantom corrupted nodes and erratic jagged lines
        for i in 0..36 {
            let s = i as u32 * 53 + ((sec * 12.0) as u32);
            let px = CX + hash_signed(s) * 560.0;
            let py = CY + hash_signed(s + 1) * 300.0;
            draw_luminous_node(pixmap, px, py, 4.5, CORAL, hall_a * 0.85, tf);
            if i % 3 == 0 {
                let nx = CX + hash_signed(s + 7) * 560.0;
                let ny = CY + hash_signed(s + 8) * 300.0;
                draw_line(pixmap, px, py, nx, ny, 1.4, CORAL, hall_a * 0.38, true, tf);
            }
        }

        draw_rounded_rect(pixmap, CX - 340.0, CY - 95.0, 680.0, 190.0, 18.0, BG_DEEP, hall_a * 0.84, false, tf);
        stroke_rounded_rect(pixmap, CX - 340.0, CY - 95.0, 680.0, 190.0, 18.0, 2.5, CORAL, hall_a * 0.92, true, tf);
        draw_text_centered(pixmap, "HALLUCINATION DETECTED", CX, CY - 36.0, 18.0, 5.5, 1.9, CORAL, hall_a, tf);
        draw_text_centered(pixmap, "CONFIDENCE: 99%  |  TRUTH: 0%", CX, CY + 32.0, 15.0, 4.0, 1.6, WHITE, hall_a * 0.92, tf);
    }

    // 2) 11.0..21.0s: Reward Hacking / Runaway Exponential Replication Swarm
    let swarm_a = smoothstep(11.0, 12.2, sec) * (1.0 - smoothstep(20.0, 21.5, sec));
    if swarm_a > 0.01 {
        let grow_p = ease_in_cubic(sub_t(sec, 11.5, 19.5));
        let active_dots = (12.0 + grow_p * 170.0) as usize;
        for i in 0..active_dots {
            let fi = i as f32;
            let a = fi * 2.3999632 + time * 0.45;
            let r = (fi + 1.0).sqrt() * 34.0 * (0.4 + grow_p * 1.15);
            let px = CX + a.cos() * r;
            let py = CY + a.sin() * r * 0.72;
            draw_luminous_node(pixmap, px, py, 4.8, CORAL, swarm_a * 0.9, tf);
        }
        draw_text_centered(pixmap, "REWARD HACKING : RUNAWAY OBJECTIVE", CX, 96.0, 16.0, 5.0, 1.7, CORAL, swarm_a * 0.95, tf);
    }

    // 3) 20.5..30.0s: RLHF & Constitutional Alignment -> Sculpting Chaos into Laminar Harmony
    let align_a = smoothstep(20.5, 22.0, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if align_a > 0.01 {
        let tame_p = ease_in_out_cubic(sub_t(sec, 21.2, 27.5));

        // Guardrail beams top & bottom
        let rail_y_top = lerp(120.0, 290.0, tame_p);
        let rail_y_bot = lerp(960.0, 790.0, tame_p);
        draw_line(pixmap, 180.0, rail_y_top, VIRTUAL_W - 180.0, rail_y_top, 2.5, CYAN, align_a * 0.85, true, tf);
        draw_line(pixmap, 180.0, rail_y_bot, VIRTUAL_W - 180.0, rail_y_bot, 2.5, AMBER, align_a * 0.85, true, tf);

        // Laminar flow ribbons straightening out
        for stream in 0..7 {
            let fs = stream as f32;
            let target_y = lerp(rail_y_top + 60.0, rail_y_bot - 60.0, fs / 6.0);
            let col = lerp_rgb(CORAL, if stream % 2 == 0 { CYAN } else { AMBER }, tame_p);
            for k in 0..18 {
                let u = ((k as f32 / 18.0) + time * 0.28).fract();
                let x = lerp(180.0, VIRTUAL_W - 180.0, u);
                let chaos = ((u * TAU * 3.0 + fs + time * 4.0).sin() * 140.0) * (1.0 - tame_p);
                let y = target_y + chaos;
                draw_luminous_node(pixmap, x, y, 4.2, col, align_a * 0.88, tf);
            }
        }
        draw_text_centered(pixmap, "HUMAN ALIGNMENT : GUARDRAILS", CX, 96.0, 16.0, 5.0, 1.7, CYAN, align_a * 0.95, tf);
    }

    draw_scene_caption(pixmap, "ACT VII : THE SHADOW & ALIGNMENT", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.48);

    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let outro = smoothstep(28.8, 30.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
