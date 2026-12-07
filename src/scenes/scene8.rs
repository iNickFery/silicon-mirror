use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let slam_shake = if sec >= 35.5 && sec <= 39.5 {
        (-(sec - 35.5) * 1.8).exp() * 20.0
    } else {
        0.0
    };
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, slam_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let armor_broken = smoothstep(35.8, 39.0, sec);
    draw_ab_bg(pixmap, time, 0.3, lerp_rgb(AB_BOSS, AB_AI, armor_broken), tf);

    let boss_x = CX + 420.0;
    let boss_y = CY - 40.0;
    let boss_corrupt = 1.0 - armor_broken;
    if sec < 40.5 {
        draw_omega_boss(pixmap, boss_x, boss_y, 145.0 * (1.0 - armor_broken * 0.55), boss_corrupt, time, 1.0 - smoothstep(38.0, 40.5, sec), tf);
    }

    // 1) 0..17s: Hero Wields sin(x) Whip slicing 2^x missiles!
    if sec < 17.5 {
        let wa = 1.0 - smoothstep(15.5, 17.5, sec);
        let hx = 410.0;
        let hy = CY + 80.0 - (time * 3.0).sin().abs() * 65.0;
        draw_stick_figure(pixmap, hx, hy, 1.3, AB_HERO, StickPose::Whip, time * 10.0, true, wa, tf);

        let whip_end_x = lerp(hx + 80.0, boss_x - 140.0, (sec * 0.7).sin().abs());
        let whip_end_y = CY - 40.0 + (sec * 2.4).cos() * 180.0;
        draw_sine_whip(pixmap, hx + 46.0, hy - 30.0, whip_end_x, whip_end_y, 48.0, 18.0, time, AB_AI, wa, tf);
        draw_text_centered(pixmap, "sin(x)", hx - 60.0, hy - 70.0, 15.0, 3.0, 1.6, AB_AI, wa, tf);

        // Exponential 2^x enemy missiles flying from Boss toward Hero!
        for m in 0..10 {
            let fm = m as f32;
            let u = (time * 0.65 + fm * 0.1).fract();
            let mx = lerp(boss_x - 120.0, hx + 120.0, u);
            let my = boss_y + (fm - 4.5) * 65.0;
            draw_text_centered(pixmap, "2^x", mx, my, 16.0, 2.0, 1.8, AB_BOSS, wa * (1.0 - u), tf);
        }
    }

    // 2) 16..37s: Hero Spawns Mini Black Hole -> Sucks in Missiles & Launches Gravitational Slingshot!
    if sec >= 16.0 {
        let bh_a = smoothstep(16.0, 18.0, sec) * (1.0 - smoothstep(41.0, 44.5, sec));
        let bh_r = lerp(10.0, 58.0, ease_out_expo(sub_t(sec, 16.5, 22.0)));
        let bh_x = CX - 40.0;
        let bh_y = CY + 20.0;

        if sec < 40.0 {
            draw_black_hole(pixmap, bh_x, bh_y, bh_r, time, bh_a * (1.0 - smoothstep(37.0, 40.0, sec)), tf);
        }

        // Spiraling red projectiles getting swallowed by the Black Hole!
        if sec < 34.0 {
            let sw_fade = 1.0 - smoothstep(30.0, 34.0, sec);
            for k in 0..24 {
                let fk = k as f32;
                let u = (time * 0.45 + fk * 0.041).fract();
                let spiral_r = lerp(480.0, bh_r + 8.0, u);
                let ang = fk * 1.7 + u * TAU * 1.8;
                let px = bh_x + ang.cos() * spiral_r;
                let py = bh_y + ang.sin() * spiral_r * 0.72;
                draw_luminous_node(pixmap, px, py, 4.2, AB_BOSS, bh_a * sw_fade, tf);
            }
        }

        // Hero performs hypersonic gravitational slingshot around the Black Hole -> Smashes Omega Boss!
        let (hx, hy, pose) = if sec < 28.0 {
            (280.0, CY + 120.0, StickPose::Float)
        } else if sec < 35.8 {
            let sp = sub_t(sec, 28.0, 35.8);
            if sp < 0.72 {
                // Orbiting faster and faster around Black Hole!
                let u = sp / 0.72;
                let ang = u * TAU * 1.75 + PI;
                let rr = lerp(280.0, 110.0, u);
                (bh_x + ang.cos() * rr, bh_y + ang.sin() * rr, StickPose::Surf)
            } else {
                // Slingshot rocket dash straight into Omega Boss!
                let u = (sp - 0.72) / 0.28;
                (lerp(bh_x, boss_x, ease_in_cubic(u)), lerp(bh_y - 110.0, boss_y, ease_in_cubic(u)), StickPose::Attack)
            }
        } else {
            // Landing beside the shattered core
            let p = ease_out_cubic(sub_t(sec, 35.8, 42.0));
            (lerp(boss_x, CX - 140.0, p), lerp(boss_y, CY + 120.0, p), StickPose::Float)
        };

        // Hypersonic speed trail during slingshot
        if sec >= 28.0 && sec <= 36.2 {
            for t_i in 1..=6 {
                let prev_a = ((sec - 28.0) - t_i as f32 * 0.04) * 3.0;
                draw_glow_circle(pixmap, hx - prev_a.cos() * 14.0, hy, 18.0 - t_i as f32 * 2.0, AB_GOLD, 0.35, tf);
            }
        }
        draw_stick_figure(pixmap, hx, hy, 1.25, AB_HERO, pose, time * 12.0, true, 1.0, tf);

        // Colossal Shattering Explosion when Hero hits Omega!
        if sec >= 35.6 && sec <= 40.5 {
            draw_explosion(pixmap, boss_x, boss_y, 580.0, sub_t(sec, 35.6, 40.5), AB_GOLD, tf);
        }
    }

    draw_vignette(pixmap, 0.45);
    let outro = smoothstep(43.5, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, outro, false);
    }
}
