use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let vortex_zoom = ease_in_cubic(sub_t(sec, 34.0, 45.0)) * 2.8;
    let kick_shake = if sec > 5.8 && sec < 6.4 { (-(sec - 5.8) * 10.0).exp() * 9.0 } else { 0.0 };
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: 1.0 + vortex_zoom,
        rot_deg: if sec > 34.0 { (sec - 34.0) * 12.0 } else { 0.0 },
    }
    .with_shake(time, kick_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, smoothstep(5.5, 10.0, sec) * 0.45, AB_AI, tf);

    let floor_y = 740.0;
    let floor_a = smoothstep(0.5, 2.0, sec) * (1.0 - smoothstep(32.0, 36.0, sec));
    if floor_a > 0.01 {
        draw_line(pixmap, 120.0, floor_y, VIRTUAL_W - 120.0, floor_y, 2.5, AB_CHALK, floor_a * 0.45, true, tf);
    }

    // 1) 0..8.5s: Hero discovers glowing '0', pokes it -> splits into '0' and '1'!
    if sec < 10.0 {
        let zero_a = smoothstep(0.4, 1.2, sec) * (1.0 - smoothstep(8.2, 9.5, sec));
        let split_p = ease_out_expo(sub_t(sec, 5.8, 7.6));

        let run_p = ease_in_out_cubic(sub_t(sec, 1.8, 5.5));
        let hx = lerp(420.0, CX - 95.0, run_p);
        let pose = if sec < 1.8 {
            StickPose::Idle
        } else if sec < 5.4 {
            StickPose::Run
        } else if sec < 6.4 {
            StickPose::Attack
        } else {
            StickPose::Jump
        };
        let hy = if sec >= 6.4 && sec < 8.5 {
            floor_y - 44.0 - ((sec - 6.4) * PI / 2.1).sin().max(0.0) * 80.0
        } else {
            floor_y - 44.0
        };

        draw_stick_figure(pixmap, hx, hy, 1.4, AB_HERO, pose, time * 10.0, true, 1.0 - smoothstep(8.8, 9.8, sec), tf);
        if sec > 1.2 && sec < 3.0 {
            draw_stick_reaction(pixmap, hx, hy, "?", AB_GOLD, smoothstep(1.2, 1.6, sec) * (1.0 - smoothstep(2.5, 3.0, sec)), tf);
        }
        if sec > 5.8 && sec < 7.6 {
            draw_stick_reaction(pixmap, hx, hy, "!", AB_AI, 1.0 - smoothstep(6.8, 7.6, sec), tf);
        }

        if split_p < 0.05 {
            let bounce_y = floor_y - 45.0 - (time * 3.5).sin().abs() * 24.0;
            draw_glow_circle(pixmap, CX + 30.0, bounce_y, 75.0, AB_AI, zero_a * 0.5, tf);
            draw_text_centered(pixmap, "0", CX + 30.0, bounce_y, 38.0, 2.0, 3.5, AB_CHALK, zero_a, tf);
        } else {
            draw_explosion(pixmap, CX + 30.0, floor_y - 60.0, 140.0, sub_t(sec, 5.8, 6.9), AB_AI, tf);
            let lx = lerp(CX + 30.0, CX - 110.0, split_p);
            let rx = lerp(CX + 30.0, CX + 170.0, split_p);
            draw_text_centered(pixmap, "0", lx, floor_y - 65.0, 38.0, 2.0, 3.5, AB_AI, zero_a, tf);
            draw_text_centered(pixmap, "1", rx, floor_y - 65.0, 38.0, 2.0, 3.5, AB_GOLD, zero_a, tf);
        }
    }

    // 2) 9.0..19.5s: Hero grabs '1' spear, triggers rolling domino cascade of 0s and 1s!
    if sec >= 8.8 && sec < 20.0 {
        let seg_a = smoothstep(8.8, 9.6, sec) * (1.0 - smoothstep(18.5, 19.8, sec));
        let dodge_p = sub_t(sec, 11.5, 18.0);
        let hx = lerp(CX - 140.0, 360.0, ease_in_out_cubic(sub_t(sec, 11.5, 16.0)));
        let jump_arc = if sec > 14.5 && sec < 16.5 {
            ((sec - 14.5) / 2.0 * PI).sin() * 175.0
        } else {
            0.0
        };
        let hy = floor_y - 44.0 - jump_arc;
        let pose = if jump_arc > 10.0 {
            StickPose::Jump
        } else if sec < 11.5 {
            StickPose::Attack
        } else {
            StickPose::Run
        };
        draw_stick_figure(pixmap, hx, hy, 1.4, AB_HERO, pose, time * 14.0, sec < 11.5, seg_a, tf);

        // Hero's '1' staff
        if sec < 12.0 {
            draw_line(pixmap, hx + 40.0, hy - 55.0, hx + 115.0, hy - 15.0, 5.0, AB_GOLD, seg_a, true, tf);
        }

        // Rolling cascade of binary bits chasing Hero
        for i in 0..14 {
            let fi = i as f32;
            let delay = fi * 0.35;
            let bp = sub_t(sec, 10.2 + delay, 18.2 + delay);
            if bp > 0.01 && bp < 1.0 {
                let bx = lerp(CX + 260.0, 180.0, bp);
                let by = floor_y - 36.0 - (bp * PI * 4.0).sin().abs() * 55.0;
                let bit = if i % 2 == 0 { "0" } else { "1" };
                let col = if i % 2 == 0 { AB_AI } else { AB_GOLD };
                draw_text_centered(pixmap, bit, bx, by, 30.0, 2.0, 2.8, col, seg_a, tf);
            }
        }
        let _ = dodge_p;
    }

    // 3) 18.8..32.0s: Exponential Power Chain (1+1=2 -> 4 -> 16 -> 256!)
    if sec >= 18.8 && sec < 33.5 {
        let eq_a = smoothstep(18.8, 19.8, sec) * (1.0 - smoothstep(31.5, 33.2, sec));
        let hx = lerp(380.0, CX - 260.0, ease_out_cubic(sub_t(sec, 19.0, 22.0)));
        draw_stick_figure(pixmap, hx, floor_y - 44.0, 1.4, AB_HERO, if sec < 22.0 { StickPose::Run } else { StickPose::Attack }, sub_t(sec, 22.0, 29.0), true, eq_a, tf);

        let eqs = [
            (20.0f32, "1 + 1 = 2", AB_CHALK, 320.0f32),
            (22.5, "2 * 2 = 4", AB_AI, 410.0),
            (25.0, "4 * 4 = 16", AB_GOLD, 500.0),
            (27.5, "16 * 16 = 256", AB_PURPLE, 590.0),
        ];
        for (idx, &(t_on, txt, col, y)) in eqs.iter().enumerate() {
            if sec >= t_on {
                let pop = ease_out_back(sub_t(sec, t_on, t_on + 0.8));
                draw_text_centered(pixmap, txt, CX + 90.0, y, 22.0 * pop, 5.0, 2.2, col, eq_a, tf);
                if idx == 3 && sec < 29.0 {
                    draw_explosion(pixmap, CX + 90.0, y, 220.0, sub_t(sec, 27.5, 29.0), AB_PURPLE, tf);
                }
            }
        }
    }

    // 4) 31.5..45.0s: Swirling Binary Vortex Pulling Hero into the Digital World!
    if sec >= 31.5 {
        let va = smoothstep(31.5, 34.0, sec);
        let spin_p = sub_t(sec, 32.0, 45.0);
        for i in 0..96 {
            let fi = i as f32;
            let a = fi * 2.3999632 + time * (1.2 + spin_p * 3.0);
            let r = (fi + 1.0).sqrt() * 44.0 * (1.0 - spin_p * 0.45);
            let px = CX + a.cos() * r;
            let py = CY + a.sin() * r;
            let col = if i % 2 == 0 { AB_AI } else { AB_GOLD };
            draw_luminous_node(pixmap, px, py, 3.6, col, va * 0.85, tf);
        }
        let suck_x = lerp(CX - 260.0, CX, ease_in_cubic(spin_p));
        let suck_y = lerp(floor_y - 44.0, CY, ease_in_cubic(spin_p));
        let hero_s = lerp(1.4, 0.15, ease_in_cubic(spin_p));
        draw_stick_figure(pixmap, suck_x, suck_y, hero_s, AB_HERO, StickPose::Float, time * 12.0, true, va, tf);
    }

    draw_vignette(pixmap, 0.45);
    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), intro, false);
    }
    let outro = smoothstep(43.5, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_AI, outro * 0.9, true);
    }
}
