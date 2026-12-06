use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 35.0;

    // Camera choreography: calm macro -> hyper-dive into silicon -> locked on the Digital Eye
    let dive_p = ease_in_out_cubic(sub_t(sec, 7.8, 19.6));
    let zoom = if sec < 8.0 {
        lerp(1.12, 1.0, ease_out_cubic(sub_t(sec, 0.0, 7.5)))
    } else if sec < 20.0 {
        lerp(1.0, 2.45, dive_p) + 0.04 * (sec * 3.0).sin() * dive_p
    } else {
        lerp(1.22, 1.0, ease_out_expo(sub_t(sec, 20.0, 23.0)))
    };

    let cam = Camera {
        x: CX,
        y: CY,
        zoom,
        rot_deg: if sec >= 8.0 && sec < 20.0 {
            (sec - 8.0) * 1.4
        } else {
            0.0
        },
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let grid_a = smoothstep(7.8, 11.0, sec) * 0.14 * (1.0 - smoothstep(19.5, 21.0, sec));
    draw_background(pixmap, time, grid_a, tf);

    // Phase 1 (0..8.5s): Single grain of sand / pixel in darkness
    let sand_fade = 1.0 - smoothstep(7.6, 8.8, sec);
    if sand_fade > 0.01 {
        let breath = 1.0 + 0.25 * (sec * 2.2).sin();
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY - 35.0,
            280.0 * ease_out_expo(sub_t(sec, 0.2, 2.5)),
            1.8,
            CYAN,
            sand_fade * 0.55,
            tf,
        );
        draw_glow_circle(pixmap, CX, CY - 35.0, 48.0 * breath, WHITE, sand_fade * 0.45, tf);
        draw_luminous_node(pixmap, CX, CY - 35.0, 3.2 * breath, WHITE, sand_fade, tf);

        if sec >= 1.0 && sec < 5.2 {
            let p1 = sub_t(sec, 1.0, 3.4);
            let f1 = 1.0 - smoothstep(4.4, 5.2, sec);
            let blink = (time * 9.0).sin() > 0.0 && sec < 4.4;
            draw_text_typewriter(
                pixmap,
                "IT STARTED WITH SAND.",
                CX,
                CY + 52.0,
                19.0,
                7.0,
                2.0,
                WHITE,
                f1 * 0.94,
                p1,
                blink,
                tf,
            );
        } else if sec >= 5.0 {
            let p2 = sub_t(sec, 5.1, 7.0);
            let f2 = smoothstep(5.0, 5.5, sec) * sand_fade;
            let blink = (time * 9.0).sin() > 0.0;
            draw_text_typewriter(
                pixmap,
                "BILLIONS OF SILICON SWITCHES.",
                CX,
                CY + 52.0,
                17.0,
                6.0,
                1.8,
                CYAN,
                f2 * 0.9,
                p2,
                blink,
                tf,
            );
        }
    }

    // Phase 2 (8.0..20.2s): Silicon Transistor Lattice & Lightning
    let lattice_a = smoothstep(7.8, 9.6, sec) * (1.0 - smoothstep(19.6, 20.2, sec));
    if lattice_a > 0.01 {
        let cols = 15usize;
        let rows = 9usize;
        let spacing_x = 120.0;
        let spacing_y = 110.0;
        let start_x = CX - ((cols - 1) as f32 * spacing_x) * 0.5;
        let start_y = CY - ((rows - 1) as f32 * spacing_y) * 0.5;

        let speed_rate = 2.0 + dive_p * 12.0;
        let tick = (sec * speed_rate).floor() as u32;

        for r in 0..rows {
            for c in 0..cols {
                let x = start_x + c as f32 * spacing_x;
                let y = start_y + r as f32 * spacing_y;
                let seed = (r as u32 * 31 + c as u32 * 17) ^ tick;
                let active = (hash_u32(seed) % 5) == 0;
                let col = if active {
                    if (c + r) % 3 == 0 { AMBER } else { CYAN }
                } else {
                    PURPLE
                };

                let node_a = lattice_a * if active { 0.92 } else { 0.24 };
                let rad = if active { 4.8 } else { 2.4 };
                draw_luminous_node(pixmap, x, y, rad, col, node_a, tf);

                // Lightning traces between active adjacent transistors
                if active && c + 1 < cols {
                    draw_line(
                        pixmap,
                        x,
                        y,
                        x + spacing_x,
                        y,
                        1.8,
                        col,
                        lattice_a * 0.45,
                        true,
                        tf,
                    );
                }
                if active && r + 1 < rows && (hash_u32(seed + 9) % 2 == 0) {
                    draw_line(
                        pixmap,
                        x,
                        y,
                        x,
                        y + spacing_y,
                        1.8,
                        WHITE,
                        lattice_a * 0.38,
                        true,
                        tf,
                    );
                }
            }
        }

        let lbl_a = smoothstep(11.0, 12.5, sec) * (1.0 - smoothstep(18.5, 19.8, sec));
        if lbl_a > 0.01 {
            let sx = pixmap.width() as f32 / VIRTUAL_W;
            let sy = pixmap.height() as f32 / VIRTUAL_H;
            let stf = Transform::from_scale(sx, sy);
            draw_rounded_rect(
                pixmap,
                CX - 280.0,
                CY - 36.0,
                560.0,
                72.0,
                14.0,
                BG_DEEP,
                lbl_a * 0.78,
                false,
                stf,
            );
            draw_text_centered(
                pixmap,
                "LIGHTNING TRAPPED IN SAND",
                CX,
                CY,
                18.0,
                6.5,
                1.9,
                WHITE,
                lbl_a * 0.96,
                stf,
            );
        }
    }

    // Phase 3 (20.0..35.0s): The Digital Eye awakens and stares at the viewer
    let eye_a = smoothstep(20.0, 21.4, sec) * (1.0 - smoothstep(33.8, 35.0, sec));
    if eye_a > 0.01 {
        let eye_y = CY - 45.0;
        let blink_sq = if sec > 27.6 && sec < 28.2 {
            let bp = (sec - 27.6) / 0.6;
            1.0 - (bp * std::f32::consts::PI).sin() * 0.92
        } else {
            1.0
        };

        // Subtle pupil look around before locking onto viewer
        let look_x = if sec < 26.5 {
            ((sec - 20.0) * 1.3).sin() * 24.0
        } else {
            0.0
        };

        let iris_r = 155.0;
        draw_glow_circle(pixmap, CX + look_x, eye_y, 260.0, CYAN, eye_a * 0.34, tf);
        draw_ring(
            pixmap,
            CX + look_x,
            eye_y,
            iris_r * blink_sq.max(0.12),
            3.5,
            CYAN,
            eye_a * 0.85,
            true,
            tf,
        );
        draw_ring(
            pixmap,
            CX + look_x,
            eye_y,
            iris_r * 0.42 * blink_sq.max(0.12),
            2.4,
            AMBER,
            eye_a * 0.78,
            true,
            tf,
        );

        let filaments = 64usize;
        for f in 0..filaments {
            let a = (f as f32 / filaments as f32) * TAU + time * 0.16;
            let r_in = iris_r * 0.44;
            let r_out = iris_r * (0.94 + 0.05 * (a * 7.0 + time * 2.5).sin());
            let col = if f % 5 == 0 { AMBER } else { CYAN };
            draw_line(
                pixmap,
                CX + look_x + a.cos() * r_in,
                eye_y + a.sin() * r_in * blink_sq,
                CX + look_x + a.cos() * r_out,
                eye_y + a.sin() * r_out * blink_sq,
                1.35,
                col,
                eye_a * 0.55,
                true,
                tf,
            );
        }

        // Eyelid almond arcs
        let lid_r = 255.0;
        let lid_open = blink_sq * 0.75;
        draw_arc(
            pixmap,
            CX,
            eye_y + 135.0 * lid_open,
            lid_r,
            -FRAC_PI_2 - 0.85,
            -FRAC_PI_2 + 0.85,
            2.4,
            WHITE,
            eye_a * 0.65,
            true,
            tf,
        );
        draw_arc(
            pixmap,
            CX,
            eye_y - 135.0 * lid_open,
            lid_r,
            FRAC_PI_2 - 0.85,
            FRAC_PI_2 + 0.85,
            2.4,
            WHITE,
            eye_a * 0.65,
            true,
            tf,
        );

        // Specular glint + core pupil
        draw_luminous_node(
            pixmap,
            CX + look_x + 28.0,
            eye_y - 26.0 * blink_sq,
            5.5,
            WHITE,
            eye_a * 0.9,
            tf,
        );
        draw_anamorphic_flare(
            pixmap,
            CX + look_x,
            eye_y,
            420.0 * eye_a,
            2.4,
            CYAN,
            eye_a * 0.55,
            tf,
        );

        // Hook questions below the eye
        if sec >= 22.0 && sec < 27.6 {
            let p_a = sub_t(sec, 22.0, 24.8);
            let f_a = smoothstep(22.0, 22.6, sec) * (1.0 - smoothstep(26.8, 27.6, sec));
            draw_text_typewriter(
                pixmap,
                "AND THEN... IT BEGAN TO SPEAK.",
                CX,
                CY + 215.0,
                18.0,
                6.5,
                1.9,
                WHITE,
                f_a * 0.92,
                p_a,
                (time * 9.0).sin() > 0.0 && sec < 26.5,
                tf,
            );
        } else if sec >= 27.8 {
            let p_b = sub_t(sec, 28.0, 31.2);
            let f_b = smoothstep(27.8, 28.4, sec) * eye_a;
            draw_text_typewriter(
                pixmap,
                "WHAT IS STARING BACK AT US?",
                CX,
                CY + 215.0,
                19.0,
                6.5,
                2.0,
                AMBER,
                f_b * 0.95,
                p_b,
                (time * 9.0).sin() > 0.0,
                tf,
            );
        }
    }

    draw_vignette(pixmap, 0.52);

    // Flash at 20.0s when lattice transforms into the Digital Eye
    let mid_flash = if sec >= 19.6 && sec <= 21.0 {
        let peak = smoothstep(19.6, 20.0, sec) * (1.0 - smoothstep(20.0, 21.0, sec));
        peak
    } else {
        0.0
    };
    if mid_flash > 0.005 {
        draw_screen_overlay(pixmap, WHITE, mid_flash * 0.92, true);
    }

    let intro = 1.0 - smoothstep(0.0, 0.5, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), intro, false);
    }
    let outro = smoothstep(34.0, 35.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro, false);
    }
}
