use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 24.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    // Sky transitions from warm desert dusk -> deep Kurzgesagt cosmic indigo
    let sky_p = smoothstep(5.5, 13.0, sec);
    let top_col = lerp_rgb(KZ_SKY_DUSK, KZ_SKY_TOP, sky_p);
    let bot_col = lerp_rgb((118, 48, 88), KZ_SKY_BOT, sky_p);
    draw_kz_sky(pixmap, top_col, bot_col, time, 0.85, tf);

    // 1) 0..6.5s: Desert Dunes Horizon + Golden Grain of Sand
    let desert_a = 1.0 - smoothstep(5.6, 6.6, sec);
    if desert_a > 0.01 {
        draw_kz_cloud(pixmap, 380.0 + sec * 12.0, 260.0, 1.3, KZ_PINK, desert_a * 0.35, tf);
        draw_kz_cloud(pixmap, 1480.0 - sec * 10.0, 320.0, 1.1, KZ_ORANGE, desert_a * 0.32, tf);
        draw_kz_horizon(pixmap, 730.0, 2200.0, KZ_GOLD, KZ_ORANGE, desert_a, tf);
        draw_kz_horizon(pixmap, 790.0, 2200.0, (235, 148, 52), (175, 86, 48), desert_a, tf);

        let pop = ease_out_back(sub_t(sec, 0.3, 1.4));
        draw_glow_circle(pixmap, CX, CY - 30.0, 110.0 * pop, KZ_GOLD, desert_a * 0.6, tf);
        draw_solid_circle(pixmap, CX, CY - 30.0, 22.0 * pop, KZ_GOLD, desert_a, false, tf);
        draw_solid_circle(pixmap, CX - 6.0, CY - 36.0, 7.0 * pop, KZ_CREAM, desert_a * 0.9, false, tf);

        // Hero runs up to inspect the glowing grain of sand!
        let run_p = ease_out_cubic(sub_t(sec, 0.4, 2.6));
        let hero_x = lerp(CX - 380.0, CX - 95.0, run_p);
        let hero_pose = if sec < 2.6 { HeroPose::Run } else { HeroPose::Idle };
        draw_ab_hero(pixmap, hero_x, 680.0, 1.4, KZ_ORANGE, hero_pose, time * 11.0, true, desert_a, tf);

        draw_text_typewriter(
            pixmap,
            "IT STARTED WITH SAND.",
            CX,
            CY + 70.0,
            20.0,
            6.5,
            2.2,
            KZ_CREAM,
            desert_a * 0.96,
            sub_t(sec, 0.8, 3.6),
            (time * 9.0).sin() > 0.0 && sec < 4.5,
            tf,
        );
    }

    // 2) 6.0..13.0s: Vibrant Kurzgesagt Microchip + Circuit Traces
    let chip_a = smoothstep(5.8, 6.8, sec) * (1.0 - smoothstep(12.0, 13.0, sec));
    if chip_a > 0.01 {
        let pop = ease_out_back(sub_t(sec, 6.0, 7.2));
        for k in 0..8 {
            let a = (k as f32 / 8.0) * TAU + time * 0.25;
            let r1 = 190.0 * pop;
            let r2 = 340.0 * pop;
            draw_line(pixmap, CX + a.cos() * r1, CY + a.sin() * r1, CX + a.cos() * r2, CY + a.sin() * r2, 4.0, KZ_TEAL, chip_a * 0.6, false, tf);
            draw_solid_circle(pixmap, CX + a.cos() * r2, CY + a.sin() * r2, 10.0, KZ_GOLD, chip_a, false, tf);
        }
        draw_kz_chip(pixmap, CX, CY, 250.0 * pop, KZ_TEAL, time, chip_a, tf);
        draw_text_centered(pixmap, "BILLIONS OF SWITCHES", CX, 120.0, 18.0, 5.5, 2.0, KZ_CREAM, chip_a, tf);
    }

    // 3) 12.2..19.2s: Kurzgesagt Rocket Blasting Past a Ringed Planet!
    let rkt_a = smoothstep(12.2, 13.2, sec) * (1.0 - smoothstep(18.2, 19.2, sec));
    if rkt_a > 0.01 {
        let fly = sub_t(sec, 12.2, 19.0);
        draw_kz_planet(pixmap, 1480.0, 320.0, 140.0, KZ_VIOLET, KZ_NAVY, KZ_PINK, true, rkt_a, tf);
        draw_kz_planet(pixmap, 360.0, 720.0, 85.0, KZ_TEAL, KZ_NAVY, KZ_TEAL, false, rkt_a, tf);

        let rx = lerp(520.0, 1240.0, ease_in_out_cubic(fly));
        let ry = lerp(820.0, 250.0, ease_in_out_cubic(fly));
        // Exhaust smoke clouds trail
        for s in 0..6 {
            let fs = s as f32;
            let t_off = (fly - fs * 0.04).max(0.0);
            let sx = lerp(520.0, 1240.0, t_off) - fs * 10.0;
            let sy = lerp(820.0, 250.0, t_off) + 110.0 + fs * 18.0;
            draw_solid_circle(pixmap, sx, sy, 18.0 + fs * 6.0, KZ_CREAM, rkt_a * (0.45 - fs * 0.06), false, tf);
        }
        draw_kz_rocket(pixmap, rx, ry, 1.35, time, rkt_a, tf);
        // Hero riding the rocket!
        draw_ab_hero(pixmap, rx - 38.0, ry - 15.0, 0.95, KZ_ORANGE, HeroPose::Jump, time * 8.0, true, rkt_a, tf);
        draw_text_centered(pixmap, "A LEAP IN INTELLIGENCE", CX, 110.0, 18.0, 5.5, 2.0, KZ_GOLD, rkt_a, tf);
    }

    // 4) 18.5..24.0s: Kurzgesagt Eye over Earth + Human & Robot looking up!
    let eye_a = smoothstep(18.5, 19.4, sec) * (1.0 - smoothstep(23.2, 24.0, sec));
    if eye_a > 0.01 {
        draw_kz_horizon(pixmap, 790.0, 2100.0, KZ_MINT, (24, 110, 92), eye_a, tf);
        draw_kz_character(pixmap, CX - 130.0, 740.0, 1.3, KZ_BLUE, false, time * 2.0, true, eye_a, tf);
        draw_kz_character(pixmap, CX + 130.0, 740.0, 1.3, KZ_CORAL, true, -time * 2.0, false, eye_a, tf);

        // Giant stylized Kurzgesagt Eye in the cosmic sky
        let ey = 320.0;
        let blink = if sec > 21.0 && sec < 21.5 { 0.15 } else { 1.0 };
        draw_glow_circle(pixmap, CX, ey, 220.0, KZ_TEAL, eye_a * 0.4, tf);
        draw_arc(pixmap, CX, ey + 115.0 * blink, 220.0, -FRAC_PI_2 - 0.85, -FRAC_PI_2 + 0.85, 8.0, KZ_CREAM, eye_a * 0.9, false, tf);
        draw_arc(pixmap, CX, ey - 115.0 * blink, 220.0, FRAC_PI_2 - 0.85, FRAC_PI_2 + 0.85, 8.0, KZ_CREAM, eye_a * 0.9, false, tf);
        draw_solid_circle(pixmap, CX, ey, 95.0 * blink, KZ_TEAL, eye_a, false, tf);
        draw_solid_circle(pixmap, CX, ey, 46.0 * blink, KZ_NAVY, eye_a, false, tf);
        draw_solid_circle(pixmap, CX - 24.0, ey - 24.0 * blink, 16.0 * blink, KZ_CREAM, eye_a, false, tf);

        draw_text_centered(pixmap, "WHAT IS STARING BACK?", CX, 535.0, 20.0, 6.0, 2.2, KZ_GOLD, eye_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 23.2, 24.0), KZ_SKY_TOP);

    let intro = 1.0 - smoothstep(0.0, 0.4, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), intro, false);
    }
    let _ = Transform::identity();
}
