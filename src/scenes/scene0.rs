use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 24.0;

    let zoom = if sec < 6.0 {
        lerp(1.12, 1.0, ease_out_cubic(sub_t(sec, 0.0, 5.5)))
    } else if sec < 12.0 {
        lerp(1.0, 1.08, sub_t(sec, 6.0, 12.0))
    } else if sec < 19.0 {
        lerp(1.0, 1.85, ease_in_cubic(sub_t(sec, 12.0, 19.0)))
    } else {
        lerp(1.25, 1.0, ease_out_expo(sub_t(sec, 19.0, 22.0)))
    };

    let cam = Camera {
        x: CX,
        y: CY,
        zoom,
        rot_deg: if sec >= 12.0 && sec < 19.0 {
            (sec - 12.0) * 1.6
        } else {
            0.0
        },
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let grid_a = smoothstep(6.0, 9.0, sec) * 0.12 * (1.0 - smoothstep(18.5, 20.0, sec));
    draw_background(pixmap, time, grid_a, tf);

    // 1) 0..6.5s: 3D Rotating Quartz Crystal + "IT STARTED WITH SAND"
    let crystal_a = 1.0 - smoothstep(5.5, 6.8, sec);
    if crystal_a > 0.01 {
        let yaw = time * 0.75;
        let pitch = 0.35 + (time * 0.5).sin() * 0.15;
        let r = 135.0 * ease_out_expo(sub_t(sec, 0.2, 2.5));
        let h = 190.0 * ease_out_expo(sub_t(sec, 0.2, 2.5));

        let mut top_ring = [(0.0f32, 0.0f32, 0.0f32); 6];
        let mut bot_ring = [(0.0f32, 0.0f32, 0.0f32); 6];
        for i in 0..6 {
            let a = (i as f32 / 6.0) * TAU;
            top_ring[i] = project_3d(a.cos() * r, -h * 0.45, a.sin() * r, yaw, pitch, 950.0, 980.0);
            bot_ring[i] = project_3d(a.cos() * r, h * 0.45, a.sin() * r, yaw, pitch, 950.0, 980.0);
        }
        let apex_t = project_3d(0.0, -h * 0.9, 0.0, yaw, pitch, 950.0, 980.0);
        let apex_b = project_3d(0.0, h * 0.9, 0.0, yaw, pitch, 950.0, 980.0);

        draw_glow_circle(pixmap, CX, CY - 20.0, 180.0, CYAN, crystal_a * 0.28, tf);
        for i in 0..6 {
            let next = (i + 1) % 6;
            draw_line(pixmap, top_ring[i].0, top_ring[i].1, top_ring[next].0, top_ring[next].1, 2.0, CYAN, crystal_a * 0.8, true, tf);
            draw_line(pixmap, bot_ring[i].0, bot_ring[i].1, bot_ring[next].0, bot_ring[next].1, 2.0, PURPLE, crystal_a * 0.7, true, tf);
            draw_line(pixmap, top_ring[i].0, top_ring[i].1, bot_ring[i].0, bot_ring[i].1, 1.8, WHITE, crystal_a * 0.65, true, tf);
            draw_line(pixmap, apex_t.0, apex_t.1, top_ring[i].0, top_ring[i].1, 1.8, WHITE, crystal_a * 0.75, true, tf);
            draw_line(pixmap, apex_b.0, apex_b.1, bot_ring[i].0, bot_ring[i].1, 1.8, CYAN, crystal_a * 0.65, true, tf);
            draw_luminous_node(pixmap, top_ring[i].0, top_ring[i].1, 3.6, WHITE, crystal_a * 0.9, tf);
        }

        let tw_p = sub_t(sec, 0.6, 3.4);
        draw_text_typewriter(
            pixmap,
            "IT STARTED WITH SAND.",
            CX,
            CY + 240.0,
            18.0,
            6.5,
            1.9,
            WHITE,
            crystal_a * 0.94,
            tw_p,
            (time * 9.0).sin() > 0.0 && sec < 4.5,
            tf,
        );
    }

    // 2) 5.8..12.8s: Silicon Wafer UV Lithography Laser Etching
    let wafer_a = smoothstep(5.8, 7.0, sec) * (1.0 - smoothstep(11.8, 12.8, sec));
    if wafer_a > 0.01 {
        let etch_p = ease_out_cubic(sub_t(sec, 6.2, 11.4));
        let wafer_r = 320.0;
        draw_ring(pixmap, CX, CY, wafer_r, 3.2, CYAN, wafer_a * 0.75, true, tf);
        draw_ring(pixmap, CX, CY, wafer_r * 0.94, 1.2, WHITE, wafer_a * 0.35, true, tf);

        // Die grid etched inside circular wafer
        let step = 52.0;
        let sweep_y = lerp(CY - wafer_r, CY + wafer_r, etch_p);
        let mut gx = -wafer_r;
        while gx <= wafer_r {
            let mut gy = -wafer_r;
            while gy <= wafer_r {
                if gx * gx + gy * gy < (wafer_r - 28.0) * (wafer_r - 28.0) {
                    let wy = CY + gy;
                    if wy <= sweep_y {
                        let wx = CX + gx;
                        let near = (-((wy - sweep_y) / 28.0).powi(2)).exp();
                        let col = if near > 0.25 { WHITE } else { CYAN };
                        stroke_rounded_rect(pixmap, wx - 20.0, wy - 20.0, 40.0, 40.0, 4.0, 1.3, col, wafer_a * (0.42 + near * 0.58), true, tf);
                    }
                }
                gy += step;
            }
            gx += step;
        }

        // Active UV Lithography Laser Beam scanning vertically
        if etch_p > 0.02 && etch_p < 0.98 {
            let half_chord = (wafer_r * wafer_r - (sweep_y - CY).powi(2)).max(0.0).sqrt();
            draw_line(pixmap, CX - half_chord, sweep_y, CX + half_chord, sweep_y, 3.0, PURPLE, wafer_a * 0.9, true, tf);
            draw_anamorphic_flare(pixmap, CX, sweep_y, half_chord * 1.2, 3.2, WHITE, wafer_a * 0.85, tf);
        }

        let sx = pixmap.width() as f32 / VIRTUAL_W;
        let sy = pixmap.height() as f32 / VIRTUAL_H;
        let stf = Transform::from_scale(sx, sy);
        draw_text_centered(pixmap, "SILICON LITHOGRAPHY", CX, 96.0, 16.0, 5.5, 1.7, CYAN, wafer_a * 0.9, stf);
    }

    // 3) 12.0..19.2s: Isometric Transistor Highway & Logic Pulses
    let city_a = smoothstep(12.0, 13.0, sec) * (1.0 - smoothstep(18.6, 19.3, sec));
    if city_a > 0.01 {
        let cols = 15usize;
        let rows = 9usize;
        let sx_step = 120.0;
        let sy_step = 110.0;
        let x0 = CX - ((cols - 1) as f32 * sx_step) * 0.5;
        let y0 = CY - ((rows - 1) as f32 * sy_step) * 0.5;
        let tick = (sec * 10.0).floor() as u32;

        for r in 0..rows {
            for c in 0..cols {
                let x = x0 + c as f32 * sx_step;
                let y = y0 + r as f32 * sy_step;
                let seed = (r as u32 * 31 + c as u32 * 17) ^ tick;
                let active = (hash_u32(seed) % 4) == 0;
                let col = if active {
                    if (c + r) % 3 == 0 { AMBER } else { CYAN }
                } else {
                    PURPLE
                };
                draw_luminous_node(pixmap, x, y, if active { 5.0 } else { 2.3 }, col, city_a * if active { 0.92 } else { 0.22 }, tf);
                if active && c + 1 < cols {
                    draw_line(pixmap, x, y, x + sx_step, y, 2.0, col, city_a * 0.5, true, tf);
                }
                if active && r + 1 < rows && (hash_u32(seed + 5) % 2 == 0) {
                    draw_line(pixmap, x, y, x, y + sy_step, 2.0, WHITE, city_a * 0.4, true, tf);
                }
            }
        }

        let sx = pixmap.width() as f32 / VIRTUAL_W;
        let sy = pixmap.height() as f32 / VIRTUAL_H;
        let stf = Transform::from_scale(sx, sy);
        draw_rounded_rect(pixmap, CX - 260.0, CY - 34.0, 520.0, 68.0, 14.0, BG_DEEP, city_a * 0.78, false, stf);
        draw_text_centered(pixmap, "BILLIONS OF SWITCHES", CX, CY, 18.0, 6.0, 1.9, WHITE, city_a * 0.96, stf);
    }

    // 4) 19.0..24.0s: Digital Eye Awakening + "WHAT IS STARING BACK?"
    let eye_a = smoothstep(19.0, 20.0, sec) * (1.0 - smoothstep(23.2, 24.0, sec));
    if eye_a > 0.01 {
        let eye_y = CY - 35.0;
        let blink_sq = if sec > 21.4 && sec < 21.9 {
            1.0 - (((sec - 21.4) / 0.5) * PI).sin() * 0.9
        } else {
            1.0
        };
        let iris_r = 150.0;
        draw_glow_circle(pixmap, CX, eye_y, 260.0, CYAN, eye_a * 0.36, tf);
        draw_ring(pixmap, CX, eye_y, iris_r * blink_sq.max(0.12), 3.6, CYAN, eye_a * 0.88, true, tf);
        draw_ring(pixmap, CX, eye_y, iris_r * 0.42 * blink_sq.max(0.12), 2.4, AMBER, eye_a * 0.8, true, tf);

        for f in 0..64 {
            let a = (f as f32 / 64.0) * TAU + time * 0.2;
            let r_in = iris_r * 0.44;
            let r_out = iris_r * (0.94 + 0.05 * (a * 7.0 + time * 2.5).sin());
            let col = if f % 5 == 0 { AMBER } else { CYAN };
            draw_line(pixmap, CX + a.cos() * r_in, eye_y + a.sin() * r_in * blink_sq, CX + a.cos() * r_out, eye_y + a.sin() * r_out * blink_sq, 1.35, col, eye_a * 0.55, true, tf);
        }
        draw_arc(pixmap, CX, eye_y + 135.0 * blink_sq * 0.75, 255.0, -FRAC_PI_2 - 0.85, -FRAC_PI_2 + 0.85, 2.4, WHITE, eye_a * 0.65, true, tf);
        draw_arc(pixmap, CX, eye_y - 135.0 * blink_sq * 0.75, 255.0, FRAC_PI_2 - 0.85, FRAC_PI_2 + 0.85, 2.4, WHITE, eye_a * 0.65, true, tf);
        draw_anamorphic_flare(pixmap, CX, eye_y, 440.0 * eye_a, 2.6, CYAN, eye_a * 0.6, tf);

        draw_text_typewriter(
            pixmap,
            "WHAT IS STARING BACK?",
            CX,
            CY + 205.0,
            19.0,
            6.5,
            2.0,
            AMBER,
            eye_a * 0.96,
            sub_t(sec, 19.6, 21.8),
            (time * 9.0).sin() > 0.0,
            tf,
        );
    }

    draw_vignette(pixmap, 0.5);

    let mid_flash = smoothstep(18.6, 19.0, sec) * (1.0 - smoothstep(19.0, 20.0, sec));
    if mid_flash > 0.005 {
        draw_screen_overlay(pixmap, WHITE, mid_flash * 0.92, true);
    }
    let intro = 1.0 - smoothstep(0.0, 0.4, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), intro, false);
    }
    let outro = smoothstep(23.2, 24.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro, false);
    }
}
