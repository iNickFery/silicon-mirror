use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 12.0;

    let morph_p = ease_in_out_cubic(sub_t(sec, 0.0, 4.8));
    let fuse_p = ease_in_out_cubic(sub_t(sec, 5.0, 8.2));
    let collapse_p = ease_in_out_cubic(sub_t(sec, 7.6, 10.6));

    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(0.76, 1.05, morph_p) + collapse_p * 0.08,
        rot_deg: lerp(8.0, 0.0, morph_p),
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.04 * (1.0 - collapse_p), tf);

    // Seamless handoff of Scene 5's galaxy central glow
    let gal_fade = 1.0 - smoothstep(0.4, 3.2, sec);
    if gal_fade > 0.01 {
        draw_glow_circle(pixmap, CX, CY, 340.0, PURPLE, 0.32 * gal_fade, tf);
        draw_glow_circle(pixmap, CX, CY, 160.0, CYAN, 0.42 * gal_fade, tf);
    }

    let count = 260usize;
    let golden_angle = 2.3999632;

    let sep = lerp(135.0, 0.0, fuse_p);
    let ring_r = lerp(245.0, 14.0, collapse_p);
    let particles_alpha = 1.0 - smoothstep(9.2, 10.6, sec);

    if particles_alpha > 0.01 {
        for i in 0..count {
            let fi = i as f32;

            let a_gal = fi * golden_angle + time * 0.25;
            let r_gal = (fi + 1.0).sqrt() * 44.0;
            let gx = CX + a_gal.cos() * r_gal;
            let gy = CY + a_gal.sin() * r_gal * 0.86;

            let is_human_half = i % 2 == 1;
            let ring_cx = if is_human_half { CX + sep } else { CX - sep };
            let dir = if is_human_half { -1.0 } else { 1.0 };
            let a_ring = (fi / count as f32) * TAU * 2.0 + time * 0.45 * dir;
            let jitter = (hash_f32(i as u32 * 19 + 5) - 0.5) * 34.0 * (1.0 - fuse_p * 0.7);
            let rx = ring_cx + a_ring.cos() * (ring_r + jitter);
            let ry = CY + a_ring.sin() * (ring_r + jitter);

            let px = lerp(gx, rx, morph_p);
            let py = lerp(gy, ry, morph_p);

            // Smoothly morph Scene 5's 3-color galaxy into Cyan/Amber halves
            let gal_col = match i % 3 {
                0 => CYAN,
                1 => AMBER,
                _ => PURPLE,
            };
            let target_col = if is_human_half { AMBER } else { CYAN };
            let dual_col = lerp_rgb(gal_col, target_col, smoothstep(0.0, 2.2, sec));
            let col = lerp_rgb(dual_col, WHITE, collapse_p * 0.75);

            let gal_pr = lerp(2.2, 5.2, 1.0 - fi / count as f32);
            let pr = lerp(lerp(gal_pr, 3.8, smoothstep(0.0, 2.2, sec)), 2.2, collapse_p);

            if gal_fade > 0.01 && i >= 13 && i % 2 == 0 {
                let fi_prev = (i - 13) as f32;
                let a2 = fi_prev * golden_angle + time * 0.25;
                let r2 = (fi_prev + 1.0).sqrt() * 44.0;
                let px2 = CX + a2.cos() * r2;
                let py2 = CY + a2.sin() * r2 * 0.86;
                draw_line(pixmap, px, py, px2, py2, 1.1, gal_col, gal_fade * 0.22, true, tf);
            }

            draw_luminous_node(pixmap, px, py, pr, col, particles_alpha * 0.88, tf);
        }
    }

    let iris_in = smoothstep(2.2, 4.8, sec) * (1.0 - smoothstep(9.8, 11.2, sec));
    if iris_in > 0.01 {
        let left_cx = CX - sep;
        let right_cx = CX + sep;

        draw_glow_circle(pixmap, left_cx, CY, ring_r * 1.45, CYAN, 0.30 * iris_in, tf);
        draw_glow_circle(pixmap, right_cx, CY, ring_r * 1.45, AMBER, 0.30 * iris_in, tf);

        // Vertical mirror symmetry axis shimmering during fusion
        let mirror_a = smoothstep(4.2, 6.8, sec) * (1.0 - collapse_p) * iris_in;
        if mirror_a > 0.01 {
            let axis_h = ring_r * 1.32;
            draw_line(
                pixmap,
                CX,
                CY - axis_h,
                CX,
                CY + axis_h,
                1.6,
                WHITE,
                mirror_a * 0.38,
                true,
                tf,
            );
        }

        let stroke_w = lerp(3.8, 5.5, fuse_p) * (1.0 - collapse_p * 0.4);
        draw_ring(
            pixmap,
            left_cx,
            CY,
            ring_r,
            stroke_w,
            lerp_rgb(CYAN, WHITE, collapse_p * 0.6),
            iris_in * 0.9,
            true,
            tf,
        );
        draw_ring(
            pixmap,
            right_cx,
            CY,
            ring_r,
            stroke_w,
            lerp_rgb(AMBER, WHITE, collapse_p * 0.6),
            iris_in * 0.9,
            true,
            tf,
        );

        let filaments = 48;
        let fil_a = iris_in * smoothstep(3.5, 5.5, sec) * (1.0 - collapse_p);
        if fil_a > 0.01 {
            for f in 0..filaments {
                let a = (f as f32 / filaments as f32) * TAU + time * 0.14;
                let inner_r = ring_r * 0.42;
                let outer_r = ring_r * (0.94 + 0.05 * (a * 6.0 + time * 2.0).sin());
                let x1 = CX + a.cos() * inner_r;
                let y1 = CY + a.sin() * inner_r;
                let x2 = CX + a.cos() * outer_r;
                let y2 = CY + a.sin() * outer_r;
                let col = if a.cos() < 0.0 { CYAN } else { AMBER };
                draw_line(pixmap, x1, y1, x2, y2, 1.3, col, fil_a * 0.48, true, tf);
            }

            // Counter-rotating outer calibration ticks
            for t_i in 0..24 {
                let a = (t_i as f32 / 24.0) * TAU - time * 0.18;
                let r_in = ring_r * 1.06;
                let r_out = ring_r * (if t_i % 3 == 0 { 1.15 } else { 1.10 });
                let col = if a.cos() < 0.0 { CYAN } else { AMBER };
                draw_line(
                    pixmap,
                    CX + a.cos() * r_in,
                    CY + a.sin() * r_in,
                    CX + a.cos() * r_out,
                    CY + a.sin() * r_out,
                    1.5,
                    col,
                    fil_a * 0.55,
                    true,
                    tf,
                );
            }
        }

        let arc_r = ring_r * 1.22;
        draw_arc(
            pixmap,
            CX,
            CY,
            arc_r,
            -FRAC_PI_2 - 0.9,
            -FRAC_PI_2 + 0.9,
            2.0,
            CYAN,
            iris_in * (1.0 - collapse_p) * 0.62,
            true,
            tf,
        );
        draw_arc(
            pixmap,
            CX,
            CY,
            arc_r,
            FRAC_PI_2 - 0.9,
            FRAC_PI_2 + 0.9,
            2.0,
            AMBER,
            iris_in * (1.0 - collapse_p) * 0.62,
            true,
            tf,
        );
    }

    let ember_in = smoothstep(8.4, 10.2, sec);
    let final_fade = 1.0 - smoothstep(11.0, 12.0, sec);

    if ember_in > 0.01 && final_fade > 0.005 {
        let pulse = 1.0 + 0.14 * (time * 3.8).sin();
        let core_r = lerp(24.0, 12.0, collapse_p) * pulse;

        let line_half = 215.0 * ease_out_expo(sub_t(sec, 9.2, 10.6)) * final_fade;
        draw_line(
            pixmap,
            CX - line_half,
            CY + 46.0,
            CX + line_half,
            CY + 46.0,
            1.6,
            lerp_rgb(CYAN, AMBER, 0.5),
            0.65 * final_fade,
            true,
            tf,
        );
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY,
            340.0 * ember_in * final_fade,
            2.2,
            WHITE,
            0.55 * ember_in * final_fade,
            tf,
        );
        draw_star_flare(
            pixmap,
            CX,
            CY,
            48.0 * pulse,
            CYAN,
            0.65 * ember_in * final_fade,
            tf,
        );

        let title_in = smoothstep(9.5, 10.6, sec);
        if title_in > 0.01 {
            draw_glow_circle(
                pixmap,
                CX,
                CY + 84.0,
                90.0,
                CYAN,
                0.16 * title_in * final_fade,
                tf,
            );
            draw_text_centered(
                pixmap,
                "SILICON MIRROR",
                CX,
                CY + 84.0,
                22.0,
                11.0,
                2.0,
                WHITE,
                title_in * final_fade * 0.92,
                tf,
            );
        }

        draw_glow_circle(pixmap, CX, CY, 125.0 * pulse, WHITE, 0.58 * ember_in * final_fade, tf);
        draw_luminous_node(pixmap, CX, CY, core_r, WHITE, ember_in * final_fade, tf);
        draw_ring(
            pixmap,
            CX,
            CY,
            core_r * 2.4 + (sec - 9.5).max(0.0) * 18.0,
            1.5,
            CYAN,
            0.35 * ember_in * final_fade,
            true,
            tf,
        );
    }

    draw_vignette(pixmap, 0.5);

    let black_out = smoothstep(11.15, 12.0, sec);
    if black_out > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), black_out, false);
    }
}
