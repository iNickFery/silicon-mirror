use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let zoom = if sec < 17.0 {
        1.0
    } else {
        lerp(0.95, 1.18, ease_in_out_cubic(sub_t(sec, 17.0, 26.0)))
    };

    let cam = Camera { x: CX, y: CY, zoom, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.09, tf);
    draw_act_card(pixmap, "ACT II", "HOW MACHINES SEE & MEAN", sec, PURPLE);

    // 1) 2.5..10.5s: Convolutional 3x3 Edge-Detector Kernel scanning an image into Feature Map
    let cnn_a = smoothstep(2.4, 3.5, sec) * (1.0 - smoothstep(9.5, 10.6, sec));
    if cnn_a > 0.01 {
        let grid_n = 8usize;
        let cell = 42.0;
        let left_x0 = 330.0;
        let top_y0 = CY - (grid_n as f32 * cell) * 0.5;

        // Simple 8x8 cat/face pixel pattern (1 = bright, 0 = dark)
        let mask: [[u8; 8]; 8] = [
            [0, 1, 0, 0, 0, 0, 1, 0],
            [0, 1, 1, 0, 0, 1, 1, 0],
            [0, 1, 1, 1, 1, 1, 1, 0],
            [0, 1, 0, 1, 1, 0, 1, 0],
            [0, 1, 1, 1, 1, 1, 1, 0],
            [0, 0, 1, 1, 1, 1, 0, 0],
            [0, 0, 1, 0, 0, 1, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
        ];

        let scan_p = sub_t(sec, 3.2, 9.2);
        let total_pos = ((grid_n - 2) * (grid_n - 2)) as f32;
        let cur_idx = (scan_p * total_pos).floor() as usize;
        let kr = cur_idx / (grid_n - 2);
        let kc = cur_idx % (grid_n - 2);

        for r in 0..grid_n {
            for c in 0..grid_n {
                let px = left_x0 + c as f32 * cell;
                let py = top_y0 + r as f32 * cell;
                let on = mask[r][c] == 1;
                let col = if on { PURPLE } else { BG_MID };
                draw_rounded_rect(pixmap, px + 2.0, py + 2.0, cell - 4.0, cell - 4.0, 5.0, col, cnn_a * if on { 0.82 } else { 0.45 }, on, tf);
            }
        }

        // Sliding 3x3 Convolution Kernel Box
        let kx = left_x0 + kc as f32 * cell;
        let ky = top_y0 + kr as f32 * cell;
        stroke_rounded_rect(pixmap, kx - 2.0, ky - 2.0, cell * 3.0 + 4.0, cell * 3.0 + 4.0, 8.0, 3.0, AMBER, cnn_a * 0.95, true, tf);
        draw_glow_circle(pixmap, kx + cell * 1.5, ky + cell * 1.5, 95.0, AMBER, cnn_a * 0.28, tf);

        // Right side: Extracted Edge Feature Map
        let right_x0 = 1230.0;
        let r_top = CY - ((grid_n - 2) as f32 * cell) * 0.5;
        for r in 0..(grid_n - 2) {
            for c in 0..(grid_n - 2) {
                let idx = r * (grid_n - 2) + c;
                if idx > cur_idx {
                    continue;
                }
                // Edge contrast score
                let center = mask[r + 1][c + 1] as i32;
                let diff = (center - mask[r][c + 1] as i32).abs()
                    + (center - mask[r + 1][c] as i32).abs();
                let edge_on = diff > 0;
                let px = right_x0 + c as f32 * cell;
                let py = r_top + r as f32 * cell;
                let col = if edge_on { CYAN } else { BG_MID };
                draw_rounded_rect(pixmap, px + 2.0, py + 2.0, cell - 4.0, cell - 4.0, 5.0, col, cnn_a * if edge_on { 0.9 } else { 0.25 }, edge_on, tf);
            }
        }

        let dst_x = right_x0 + kc as f32 * cell + cell * 0.5;
        let dst_y = r_top + kr as f32 * cell + cell * 0.5;
        draw_gradient_cubic(
            pixmap,
            (kx + cell * 3.0, ky + cell * 1.5),
            (CX, ky + cell * 1.5 - 60.0),
            (CX, dst_y - 60.0),
            (dst_x, dst_y),
            2.4,
            AMBER,
            CYAN,
            cnn_a * 0.85,
            true,
            tf,
        );
        draw_text_centered(pixmap, "3X3 FILTER", kx + cell * 1.5, ky - 22.0, 11.0, 3.0, 1.4, AMBER, cnn_a * 0.9, tf);
        draw_text_centered(pixmap, "CONVOLUTION : PIXELS -> EDGES", CX, 108.0, 16.0, 5.0, 1.7, CYAN, cnn_a * 0.92, tf);
    }

    // 2) 9.8..16.8s: Live Audio Spectrogram Waterfall -> Tokens
    let spec_a = smoothstep(9.8, 10.8, sec) * (1.0 - smoothstep(15.6, 16.8, sec));
    if spec_a > 0.01 {
        let bands = 32usize;
        let bar_w = 24.0;
        let gap = 12.0;
        let total_w = bands as f32 * (bar_w + gap);
        let x0 = CX - total_w * 0.5;
        let base_y = CY + 170.0;

        for b in 0..bands {
            let fb = b as f32;
            let amp = (0.3 + 0.7 * ((fb * 0.45 + time * 4.2).sin() * 0.5 + 0.5))
                * (0.5 + 0.5 * (fb * 0.22 - time * 2.8).cos());
            let bh = 35.0 + amp * 310.0;
            let bx = x0 + b as f32 * (bar_w + gap);
            let col = lerp_rgb(CYAN, AMBER, amp);
            draw_rounded_rect(pixmap, bx, base_y - bh, bar_w, bh, 6.0, col, spec_a * 0.82, true, tf);
            draw_luminous_node(pixmap, bx + bar_w * 0.5, base_y - bh - 12.0, 3.5, WHITE, spec_a * 0.9, tf);
        }
        draw_text_centered(pixmap, "AUDIO SPECTROGRAM -> TOKENS", CX, 108.0, 16.0, 5.0, 1.7, AMBER, spec_a * 0.92, tf);
    }

    // 3) 16.0..30.0s: 3D Meaning Space + Punchy KING - MAN + WOMAN = QUEEN
    let space_a = smoothstep(16.0, 17.5, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if space_a > 0.01 {
        let yaw = 0.4 + (sec - 16.0) * 0.14;
        let pitch = 0.26 + (time * 0.3).sin() * 0.07;
        let fov = 920.0;
        let cam_dist = 980.0;

        // Wireframe bounding cube + background bokeh stars
        let b = 265.0;
        let corners = [
            (-b, -b, -b), (b, -b, -b), (b, b, -b), (-b, b, -b),
            (-b, -b, b), (b, -b, b), (b, b, b), (-b, b, b),
        ];
        let pc: Vec<(f32, f32, f32)> = corners.iter().map(|&(x, y, z)| project_3d(x, y, z, yaw, pitch, fov, cam_dist)).collect();
        for &(i, j) in &[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)] {
            draw_line(pixmap, pc[i].0, pc[i].1, pc[j].0, pc[j].1, 1.0, PURPLE, space_a * 0.18, true, tf);
        }

        for i in 0..72 {
            let s = i as u32 * 43 + 7;
            let th = hash_f32(s) * TAU;
            let ph = (hash_f32(s + 1) * 2.0 - 1.0).acos();
            let rad = 70.0 + hash_f32(s + 2) * 190.0;
            let p = project_3d(rad * ph.sin() * th.cos(), rad * ph.cos(), rad * ph.sin() * th.sin(), yaw, pitch, fov, cam_dist);
            let col = match i % 3 { 0 => CYAN, 1 => PURPLE, _ => AMBER };
            draw_bokeh_node(pixmap, p.0, p.1, 3.0 * p.2, p.2, col, space_a * 0.42, tf);
        }

        let p_man = project_3d(-165.0, 95.0, 55.0, yaw, pitch, fov, cam_dist);
        let p_woman = project_3d(135.0, 95.0, -45.0, yaw, pitch, fov, cam_dist);
        let p_king = project_3d(-145.0, -115.0, 75.0, yaw, pitch, fov, cam_dist);
        let p_queen = project_3d(155.0, -115.0, -25.0, yaw, pitch, fov, cam_dist);

        let v1 = ease_out_cubic(sub_t(sec, 19.5, 22.0));
        if v1 > 0.01 {
            draw_arrow(pixmap, p_man.0, p_man.1, lerp(p_man.0, p_woman.0, v1), lerp(p_man.1, p_woman.1, v1), 3.2, 14.0, CYAN, space_a * 0.9, tf);
        }
        let v2 = ease_out_cubic(sub_t(sec, 22.5, 25.0));
        if v2 > 0.01 {
            draw_arrow(pixmap, p_king.0, p_king.1, lerp(p_king.0, p_queen.0, v2), lerp(p_king.1, p_queen.1, v2), 3.6, 15.0, AMBER, space_a * 0.95, tf);
        }

        for &(pt, word, col, vis) in &[
            (p_man, "MAN", CYAN, smoothstep(17.5, 18.8, sec)),
            (p_woman, "WOMAN", PURPLE, smoothstep(18.2, 19.5, sec)),
            (p_king, "KING", WHITE, smoothstep(18.8, 20.2, sec)),
            (p_queen, "QUEEN", AMBER, smoothstep(24.5, 25.8, sec)),
        ] {
            if vis <= 0.01 {
                continue;
            }
            let a = vis * space_a;
            draw_luminous_node(pixmap, pt.0, pt.1, if word == "QUEEN" { 10.5 } else { 7.2 }, col, a, tf);
            if word == "QUEEN" {
                draw_star_flare(pixmap, pt.0, pt.1, 70.0 * vis, AMBER, a * 0.9, tf);
                draw_anamorphic_flare(pixmap, pt.0, pt.1, 220.0 * vis, 3.0, AMBER, a * 0.8, tf);
            }
            draw_text_centered(pixmap, word, pt.0, pt.1 - 28.0, 13.0, 3.5, 1.6, col, a, tf);
        }

        let eq_a = smoothstep(24.8, 26.0, sec) * space_a;
        if eq_a > 0.01 {
            let sx = pixmap.width() as f32 / VIRTUAL_W;
            let sy = pixmap.height() as f32 / VIRTUAL_H;
            let stf = Transform::from_scale(sx, sy);
            draw_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 14.0, BG_DEEP, eq_a * 0.82, false, stf);
            stroke_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 14.0, 1.8, AMBER, eq_a * 0.78, true, stf);
            draw_text_centered(pixmap, "KING - MAN + WOMAN = QUEEN", CX, 75.0, 17.0, 5.0, 1.8, WHITE, eq_a, stf);
        }
    }

    draw_scene_caption(pixmap, "ACT II : HOW MACHINES SEE & MEAN", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.45);

    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let outro = smoothstep(28.8, 30.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
