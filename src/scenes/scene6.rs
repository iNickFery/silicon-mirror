use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::Pixmap;

const PROFILE_PTS: [(f32, f32); 20] = [
    (-72.0, 155.0),
    (-82.0, 95.0),
    (-98.0, 32.0),
    (-104.0, -35.0),
    (-82.0, -102.0),
    (-32.0, -142.0),
    (28.0, -145.0),
    (68.0, -120.0),
    (84.0, -82.0),
    (77.0, -56.0),
    (110.0, -8.0),
    (104.0, 6.0),
    (82.0, 11.0),
    (91.0, 23.0),
    (78.0, 31.0),
    (88.0, 44.0),
    (74.0, 56.0),
    (84.0, 82.0),
    (46.0, 108.0),
    (14.0, 155.0),
];

fn sample_profile(u: f32) -> (f32, f32) {
    let total_segs = PROFILE_PTS.len() - 1;
    let scaled = u.clamp(0.0, 1.0) * total_segs as f32;
    let idx = (scaled.floor() as usize).min(total_segs - 1);
    let frac = (scaled - idx as f32).clamp(0.0, 1.0);
    (
        lerp(PROFILE_PTS[idx].0, PROFILE_PTS[idx + 1].0, frac),
        lerp(PROFILE_PTS[idx].1, PROFILE_PTS[idx + 1].1, frac),
    )
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 12.0;

    let morph_p = ease_in_out_cubic(sub_t(sec, 0.0, 2.8));
    let to_iris_p = ease_in_out_cubic(sub_t(sec, 4.6, 6.8));
    let fuse_p = ease_in_out_cubic(sub_t(sec, 5.4, 8.2));
    let collapse_p = ease_in_out_cubic(sub_t(sec, 7.8, 10.4));

    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(0.76, 1.04, morph_p) + collapse_p * 0.08,
        rot_deg: lerp(8.0, 0.0, morph_p),
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.04 * (1.0 - collapse_p), tf);

    // Seamless handoff of Scene 5's galaxy central glow
    let gal_fade = 1.0 - smoothstep(0.4, 2.8, sec);
    if gal_fade > 0.01 {
        draw_glow_circle(pixmap, CX, CY, 340.0, PURPLE, 0.32 * gal_fade, tf);
        draw_glow_circle(pixmap, CX, CY, 160.0, CYAN, 0.42 * gal_fade, tf);
    }

    // Facing silhouette contour lines & labels (1.6..5.4s)
    let profile_vis = smoothstep(1.2, 2.8, sec) * (1.0 - smoothstep(4.6, 6.0, sec));
    if profile_vis > 0.01 {
        let head_scale = 1.18;
        let head_offset_x = 225.0;
        let head_y = CY - 15.0;

        // Vertical mirror plane
        let mirror_h = 250.0 * ease_out_expo(sub_t(sec, 1.4, 3.0));
        draw_line(
            pixmap,
            CX,
            head_y - mirror_h,
            CX,
            head_y + mirror_h,
            2.0,
            WHITE,
            profile_vis * 0.52,
            true,
            tf,
        );
        draw_glow_circle(pixmap, CX, head_y, 120.0, WHITE, profile_vis * 0.14, tf);

        // Eye-to-eye reflection bridge across the mirror
        let eye_y = head_y - 48.0 * head_scale;
        let eye_x_l = CX - head_offset_x + 52.0 * head_scale;
        let eye_x_r = CX + head_offset_x - 52.0 * head_scale;
        let beam_p = smoothstep(2.4, 3.4, sec);
        if beam_p > 0.01 {
            draw_line(
                pixmap,
                eye_x_l,
                eye_y,
                eye_x_r,
                eye_y,
                1.6,
                WHITE,
                profile_vis * beam_p * 0.45,
                true,
                tf,
            );
            draw_luminous_node(pixmap, eye_x_l, eye_y, 4.2, CYAN, profile_vis * beam_p, tf);
            draw_luminous_node(pixmap, eye_x_r, eye_y, 4.2, AMBER, profile_vis * beam_p, tf);
        }

        // Crisp continuous glowing contour for both profiles
        for side in 0..2 {
            let dir = if side == 0 { 1.0 } else { -1.0 };
            let center_x = if side == 0 {
                CX - head_offset_x
            } else {
                CX + head_offset_x
            };
            let col = if side == 0 { CYAN } else { AMBER };
            for s in 0..(PROFILE_PTS.len() - 1) {
                let p0 = PROFILE_PTS[s];
                let p1 = PROFILE_PTS[s + 1];
                draw_line(
                    pixmap,
                    center_x + p0.0 * dir * head_scale,
                    head_y + p0.1 * head_scale,
                    center_x + p1.0 * dir * head_scale,
                    head_y + p1.1 * head_scale,
                    2.4,
                    col,
                    profile_vis * 0.65,
                    true,
                    tf,
                );
            }
        }

        draw_text_centered(
            pixmap,
            "SILICON",
            CX - head_offset_x - 10.0,
            head_y + 220.0,
            15.0,
            5.0,
            1.6,
            CYAN,
            profile_vis * 0.85,
            tf,
        );
        draw_text_centered(
            pixmap,
            "HUMAN",
            CX + head_offset_x + 10.0,
            head_y + 220.0,
            15.0,
            5.0,
            1.6,
            AMBER,
            profile_vis * 0.85,
            tf,
        );
    }

    let count = 260usize;
    let golden_angle = 2.3999632;

    let sep = lerp(135.0, 0.0, fuse_p);
    let ring_r = lerp(245.0, 14.0, collapse_p);
    let particles_alpha = 1.0 - smoothstep(9.2, 10.4, sec);

    if particles_alpha > 0.01 {
        let head_scale = 1.18;
        let head_offset_x = 225.0;
        let head_y = CY - 15.0;

        for i in 0..count {
            let fi = i as f32;

            // 1) Galaxy position (matching Scene 5 end)
            let a_gal = fi * golden_angle + time * 0.25;
            let r_gal = (fi + 1.0).sqrt() * 44.0;
            let gx = CX + a_gal.cos() * r_gal;
            let gy = CY + a_gal.sin() * r_gal * 0.86;

            // 2) Facing Profile position (Silicon left / Human right)
            let is_human_half = i % 2 == 1;
            let half_idx = i / 2; // 0..129
            let dir = if is_human_half { -1.0 } else { 1.0 };
            let head_cx = if is_human_half {
                CX + head_offset_x
            } else {
                CX - head_offset_x
            };

            let (sx_local, sy_local) = if half_idx < 90 {
                let u = half_idx as f32 / 89.0;
                let (px, py) = sample_profile(u);
                let shimmer = (time * 2.5 + fi * 0.4).sin() * 2.2;
                (px * head_scale + shimmer, py * head_scale)
            } else {
                // Interior neural points inside skull
                let inner_idx = (half_idx - 90) as f32;
                let ia = inner_idx * golden_angle + time * 0.2;
                let ir = (inner_idx + 1.0).sqrt() * 13.0;
                (-15.0 + ia.cos() * ir, -38.0 + ia.sin() * ir)
            };
            let prof_x = head_cx + sx_local * dir;
            let prof_y = head_y + sy_local;

            // 3) Iris ring position
            let ring_cx = if is_human_half { CX + sep } else { CX - sep };
            let r_dir = if is_human_half { -1.0 } else { 1.0 };
            let a_ring = (fi / count as f32) * TAU * 2.0 + time * 0.45 * r_dir;
            let jitter = (hash_f32(i as u32 * 19 + 5) - 0.5) * 34.0 * (1.0 - fuse_p * 0.7);
            let rx = ring_cx + a_ring.cos() * (ring_r + jitter);
            let ry = CY + a_ring.sin() * (ring_r + jitter);

            // Morph: Galaxy -> Facing Profiles -> Iris Rings
            let mid_x = lerp(gx, prof_x, morph_p);
            let mid_y = lerp(gy, prof_y, morph_p);
            let px = lerp(mid_x, rx, to_iris_p);
            let py = lerp(mid_y, ry, to_iris_p);

            let gal_col = match i % 3 {
                0 => CYAN,
                1 => AMBER,
                _ => PURPLE,
            };
            let target_col = if is_human_half { AMBER } else { CYAN };
            let dual_col = lerp_rgb(gal_col, target_col, smoothstep(0.0, 2.2, sec));
            let col = lerp_rgb(dual_col, WHITE, collapse_p * 0.75);

            let gal_pr = lerp(2.2, 5.2, 1.0 - fi / count as f32);
            let pr = lerp(lerp(gal_pr, 3.6, smoothstep(0.0, 2.2, sec)), 2.2, collapse_p);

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

    // Cybernetic Iris fusion (4.8..10.8s)
    let iris_in = smoothstep(4.8, 6.4, sec) * (1.0 - smoothstep(9.6, 11.0, sec));
    if iris_in > 0.01 {
        let left_cx = CX - sep;
        let right_cx = CX + sep;

        draw_glow_circle(pixmap, left_cx, CY, ring_r * 1.45, CYAN, 0.30 * iris_in, tf);
        draw_glow_circle(pixmap, right_cx, CY, ring_r * 1.45, AMBER, 0.30 * iris_in, tf);

        let mirror_a = smoothstep(5.0, 6.8, sec) * (1.0 - collapse_p) * iris_in;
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
        let fil_a = iris_in * smoothstep(5.4, 6.8, sec) * (1.0 - collapse_p);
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

    // Grand Finale Title & Ember
    let ember_in = smoothstep(8.4, 10.2, sec);
    let final_fade = 1.0 - smoothstep(11.1, 12.0, sec);

    if ember_in > 0.01 && final_fade > 0.005 {
        let pulse = 1.0 + 0.14 * (time * 3.8).sin();
        let core_r = lerp(24.0, 12.0, collapse_p) * pulse;

        let line_half = 235.0 * ease_out_expo(sub_t(sec, 9.1, 10.5)) * final_fade;
        draw_line(
            pixmap,
            CX - line_half,
            CY + 46.0,
            CX + line_half,
            CY + 46.0,
            1.6,
            lerp_rgb(CYAN, AMBER, 0.5),
            0.68 * final_fade,
            true,
            tf,
        );
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY,
            360.0 * ember_in * final_fade,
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

        let title_in = smoothstep(9.3, 10.4, sec);
        if title_in > 0.01 {
            draw_glow_circle(
                pixmap,
                CX,
                CY + 84.0,
                95.0,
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
                title_in * final_fade * 0.94,
                tf,
            );
            draw_text_centered(
                pixmap,
                "INTELLIGENCE REFLECTED",
                CX,
                CY + 126.0,
                11.0,
                4.5,
                1.3,
                lerp_rgb(CYAN, AMBER, 0.5),
                title_in * final_fade * 0.72,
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

    let cap_a = smoothstep(1.2, 2.2, sec) * (1.0 - smoothstep(8.2, 9.2, sec));
    draw_scene_caption(pixmap, "ACT VI : A MIRROR OF OURSELVES", cap_a, WHITE);

    draw_vignette(pixmap, 0.5);

    let black_out = smoothstep(11.2, 12.0, sec);
    if black_out > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), black_out, false);
    }
}
