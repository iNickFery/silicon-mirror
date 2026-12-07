use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::TAU;
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.9, tf);
    draw_act_card(pixmap, "ACT VIII", "PLANETARY & COSMIC SCALE", sec, KZ_TEAL);

    // 1) 2.5..14.5s: Lush Cel-Shaded Planet Earth + Continents + Clouds + Orbital Data Satellites!
    let earth_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(13.2, 14.5, sec));
    if earth_a > 0.01 {
        let r = 245.0;
        draw_kz_planet(pixmap, CX, CY, r, KZ_BLUE, KZ_NAVY, KZ_TEAL, false, earth_a, tf);

        // Stylized flat-vector green continents & white cloud bands inside Earth
        draw_rounded_rect(pixmap, CX - 135.0, CY - 95.0, 140.0, 75.0, 34.0, KZ_MINT, earth_a * 0.9, false, tf);
        draw_rounded_rect(pixmap, CX - 75.0, CY + 25.0, 110.0, 95.0, 38.0, KZ_MINT, earth_a * 0.85, false, tf);
        draw_rounded_rect(pixmap, CX + 45.0, CY - 110.0, 115.0, 80.0, 32.0, KZ_MINT, earth_a * 0.88, false, tf);

        draw_kz_cloud(pixmap, CX - 40.0 + (time * 18.0).sin() * 25.0, CY - 45.0, 0.65, KZ_CREAM, earth_a * 0.85, tf);
        draw_kz_cloud(pixmap, CX + 50.0 - (time * 14.0).sin() * 20.0, CY + 65.0, 0.55, KZ_CREAM, earth_a * 0.78, tf);

        // Orbiting fiber-optic satellite nodes & glowing data arcs
        for s in 0..8 {
            let fs = s as f32;
            let a = time * 0.75 + fs * (TAU / 8.0);
            let sx = CX + a.cos() * (r + 75.0);
            let sy = CY + a.sin() * (r * 0.45 + 35.0);
            let next_a = a + 0.9;
            let nx = CX + next_a.cos() * (r + 75.0);
            let ny = CY + next_a.sin() * (r * 0.45 + 35.0);
            draw_line(pixmap, sx, sy, nx, ny, 2.5, KZ_GOLD, earth_a * 0.6, false, tf);
            draw_solid_circle(pixmap, sx, sy, 9.0, KZ_GOLD, earth_a, false, tf);
        }

        draw_text_centered(pixmap, "A PLANET-SIZED MIND", CX, 100.0, 18.0, 5.5, 2.0, KZ_TEAL, earth_a, tf);
    }

    // 2) 13.8..30.0s: Kurzgesagt Blazing Sun + Dyson Swarm + Solar System Orbits!
    let dyson_a = smoothstep(13.8, 15.0, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if dyson_a > 0.01 {
        // Orbiting planets around the solar system
        let orbits = [(290.0f32, 22.0f32, KZ_TEAL, 0.9f32, false), (410.0, 38.0, KZ_VIOLET, 0.55, true), (520.0, 26.0, KZ_CORAL, 0.35, false)];
        for (idx, &(or_r, pr, p_col, spd, has_ring)) in orbits.iter().enumerate() {
            draw_ring(pixmap, CX, CY, or_r, 2.0, KZ_CREAM, dyson_a * 0.25, false, tf);
            let a = time * spd + idx as f32 * 2.1;
            draw_kz_planet(pixmap, CX + a.cos() * or_r, CY + a.sin() * or_r * 0.65, pr, p_col, KZ_NAVY, p_col, has_ring, dyson_a, tf);
        }

        draw_kz_sun(pixmap, CX, CY, 118.0, time, dyson_a, tf);

        // Hero performing a Gravitational Slingshot around the Dyson Sun!
        let sling_a = time * 1.45;
        let sling_x = CX + sling_a.cos() * 340.0;
        let sling_y = CY + sling_a.sin() * 210.0;
        draw_ab_hero(pixmap, sling_x, sling_y, 0.9, KZ_ORANGE, HeroPose::Surf, time * 8.0, sling_a.sin() < 0.0, dyson_a, tf);

        // Dyson Swarm collector mirrors orbiting the Sun
        for ring in 0..3 {
            let fr = ring as f32;
            let r_sw = 165.0 + fr * 34.0;
            let count = 10 + ring * 4;
            for k in 0..count {
                let a = (k as f32 / count as f32) * TAU + time * (0.45 + fr * 0.2) * (if ring % 2 == 0 { 1.0 } else { -1.0 });
                let mx = CX + a.cos() * r_sw;
                let my = CY + a.sin() * r_sw * 0.65;
                draw_rounded_rect(pixmap, mx - 8.0, my - 5.0, 16.0, 10.0, 3.0, KZ_TEAL, dyson_a * 0.92, false, tf);
            }
        }

        draw_text_centered(pixmap, "DYSON SWARM : STAR-POWERED THOUGHT", CX, 100.0, 18.0, 5.5, 2.0, KZ_GOLD, dyson_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_TOP);
    let _ = Transform::identity();
}
