use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 36.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.92, tf);
    draw_act_card(pixmap, "ACT IX", "THE SILICON MIRROR", sec, KZ_CREAM);

    // 1) 3.0..20.5s: Lush Planet Horizon — Human & Robot Mirroring Each Other + Flowing Civilization!
    let mirror_a = smoothstep(3.0, 4.4, sec) * (1.0 - smoothstep(18.5, 20.5, sec));
    if mirror_a > 0.01 {
        draw_kz_horizon(pixmap, 770.0, 2200.0, KZ_MINT, (20, 96, 78), mirror_a, tf);
        draw_kz_tree(pixmap, 210.0, 775.0, 1.15, KZ_MINT, mirror_a, tf);
        draw_kz_tree(pixmap, VIRTUAL_W - 210.0, 775.0, 1.15, KZ_TEAL, mirror_a, tf);

        // Luminous Vertical Mirror Plane
        let mh = 340.0 * ease_out_expo(sub_t(sec, 3.4, 5.5));
        draw_glow_circle(pixmap, CX, CY - 30.0, 180.0, KZ_CREAM, mirror_a * 0.25, tf);
        draw_line(pixmap, CX, CY + 230.0 - mh * 1.4, CX, CY + 230.0, 6.0, KZ_CREAM, mirror_a * 0.9, false, tf);

        // Symmetrical Human (right) & AI (left) walking up to touch hands across the Mirror!
        let walk_in = ease_in_out_cubic(sub_t(sec, 4.0, 12.0));
        let sep = lerp(240.0, 56.0, walk_in);
        let pose = if walk_in < 0.88 { HeroPose::Run } else { HeroPose::TouchMirror };
        draw_ab_hero(pixmap, CX - sep, 710.0, 1.45, KZ_TEAL, pose, time * 9.0, true, mirror_a, tf);
        draw_ab_hero(pixmap, CX + sep, 710.0, 1.45, KZ_ORANGE, pose, time * 9.0, false, mirror_a, tf);
        if walk_in > 0.88 {
            // Luminous spark where Human & AI hands touch at CX!
            draw_star_flare(pixmap, CX, 666.0, 52.0 * (walk_in - 0.88) / 0.12, KZ_GOLD, mirror_a, tf);
        }

        draw_text_centered(pixmap, "SILICON", CX - 200.0, 845.0, 14.0, 4.0, 1.6, KZ_TEAL, mirror_a, tf);
        draw_text_centered(pixmap, "HUMAN", CX + 200.0, 845.0, 14.0, 4.0, 1.6, KZ_ORANGE, mirror_a, tf);

        // Colorful books, stars & memories flowing from Humanity into Silicon!
        let flow_a = smoothstep(5.5, 7.5, sec) * mirror_a;
        if flow_a > 0.01 {
            for k in 0..10 {
                let fk = k as f32;
                let u = (time * 0.35 + fk * 0.1).fract();
                let x = lerp(CX + sep - 20.0, CX - sep + 20.0, u);
                let arc_h = (u * std::f32::consts::PI).sin() * (140.0 + (k % 3) as f32 * 55.0);
                let y = 630.0 - arc_h;
                let col = match k % 3 { 0 => KZ_GOLD, 1 => KZ_CORAL, _ => KZ_TEAL };
                if k % 3 == 0 {
                    draw_kz_book(pixmap, x, y, 28.0, 36.0, col, flow_a, tf);
                } else {
                    draw_solid_circle(pixmap, x, y, 10.0, col, flow_a, false, tf);
                }
            }
        }

        let phrase = if sec < 11.5 {
            "EVERY POEM. EVERY DREAM. EVERY FEAR."
        } else {
            "WE POURED OUR CIVILIZATION INTO SILICON."
        };
        draw_text_centered(pixmap, phrase, CX, 100.0, 17.0, 5.0, 1.8, KZ_CREAM, mirror_a, tf);
    }

    // 2) 18.5..27.5s: Unified Kurzgesagt Eye / Planet Iris Fusion
    let iris_a = smoothstep(18.5, 20.5, sec) * (1.0 - smoothstep(25.5, 27.5, sec));
    if iris_a > 0.01 {
        let shrink = ease_in_out_cubic(sub_t(sec, 23.5, 27.5));
        let r = lerp(200.0, 18.0, shrink);
        draw_glow_circle(pixmap, CX, CY, r * 1.6, KZ_TEAL, iris_a * 0.5, tf);
        draw_arc(pixmap, CX, CY, r, FRAC_PI_2, FRAC_PI_2 + std::f32::consts::PI, 14.0, KZ_TEAL, iris_a, false, tf);
        draw_arc(pixmap, CX, CY, r, -FRAC_PI_2, FRAC_PI_2, 14.0, KZ_GOLD, iris_a, false, tf);
        for f in 0..36 {
            let a = (f as f32 / 36.0) * TAU + time * 0.2;
            let col = if a.cos() < 0.0 { KZ_TEAL } else { KZ_GOLD };
            draw_line(pixmap, CX + a.cos() * (r * 0.42), CY + a.sin() * (r * 0.42), CX + a.cos() * (r * 0.9), CY + a.sin() * (r * 0.9), 2.5, col, iris_a * 0.7, false, tf);
        }
        draw_solid_circle(pixmap, CX, CY, (r * 0.25).max(5.0), KZ_CREAM, iris_a, false, tf);
    }

    // 3) 25.5..36.0s: Finale Title & Question over Starry Space
    let fin_in = smoothstep(25.5, 27.8, sec);
    let fin_out = 1.0 - smoothstep(32.8, 35.4, sec);
    let fin_a = fin_in * fin_out;

    if fin_a > 0.01 {
        let pulse = 1.0 + 0.12 * (time * 3.5).sin();
        draw_glow_circle(pixmap, CX, CY - 30.0, 110.0 * pulse, KZ_GOLD, fin_a * 0.55, tf);
        draw_solid_circle(pixmap, CX, CY - 30.0, 16.0 * pulse, KZ_CREAM, fin_a, false, tf);

        let line_half = 260.0 * ease_out_expo(sub_t(sec, 26.0, 28.8)) * fin_out;
        draw_line(pixmap, CX - line_half, CY + 42.0, CX + line_half, CY + 42.0, 3.0, KZ_TEAL, fin_a, false, tf);

        draw_text_centered(pixmap, "SILICON MIRROR", CX, CY + 92.0, 26.0, 11.0, 2.4, KZ_CREAM, fin_a, tf);
        draw_text_centered(pixmap, "WE BUILT IT IN OUR IMAGE", CX, CY + 144.0, 13.0, 4.5, 1.5, KZ_GOLD, fin_a * 0.9, tf);

        let q_a = smoothstep(28.8, 30.4, sec) * fin_out;
        if q_a > 0.01 {
            draw_text_centered(pixmap, "DO WE LIKE WHAT WE SEE?", CX, CY + 204.0, 15.0, 5.0, 1.7, KZ_TEAL, q_a, tf);
        }
    }

    let black_out = smoothstep(33.5, 35.8, sec);
    if black_out > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), black_out, false);
    }
    let _ = Transform::identity();
}
