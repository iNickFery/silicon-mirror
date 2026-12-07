use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::TAU;
use tiny_skia::{Pixmap, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.75, tf);
    draw_act_card(pixmap, "ACT II", "HOW MACHINES SEE & MEAN", sec, KZ_VIOLET);

    // 1) 2.5..10.5s: Kurzgesagt Robot + 3x3 Convolution Kernel extracting Edges
    let cnn_a = smoothstep(2.4, 3.5, sec) * (1.0 - smoothstep(9.5, 10.6, sec));
    if cnn_a > 0.01 {
        let grid_n = 8usize;
        let cell = 42.0;
        let left_x0 = 330.0;
        let top_y0 = CY - (grid_n as f32 * cell) * 0.5;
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
        let cur_idx = (scan_p * 36.0).floor() as usize;
        let kr = cur_idx / 6;
        let kc = cur_idx % 6;

        for r in 0..grid_n {
            for c in 0..grid_n {
                let on = mask[r][c] == 1;
                draw_rounded_rect(pixmap, left_x0 + c as f32 * cell + 2.0, top_y0 + r as f32 * cell + 2.0, cell - 4.0, cell - 4.0, 8.0, if on { KZ_VIOLET } else { KZ_NAVY }, cnn_a * if on { 0.95 } else { 0.65 }, false, tf);
            }
        }
        let kx = left_x0 + kc as f32 * cell;
        let ky = top_y0 + kr as f32 * cell;
        stroke_rounded_rect(pixmap, kx - 2.0, ky - 2.0, cell * 3.0 + 4.0, cell * 3.0 + 4.0, 10.0, 4.0, KZ_GOLD, cnn_a, false, tf);

        let right_x0 = 1230.0;
        let r_top = CY - 3.0 * cell;
        for r in 0..6 {
            for c in 0..6 {
                if r * 6 + c > cur_idx { continue; }
                let center = mask[r + 1][c + 1] as i32;
                let edge_on = (center - mask[r][c + 1] as i32).abs() + (center - mask[r + 1][c] as i32).abs() > 0;
                draw_rounded_rect(pixmap, right_x0 + c as f32 * cell + 2.0, r_top + r as f32 * cell + 2.0, cell - 4.0, cell - 4.0, 8.0, if edge_on { KZ_TEAL } else { KZ_NAVY }, cnn_a * if edge_on { 0.95 } else { 0.45 }, false, tf);
            }
        }
        draw_kz_character(pixmap, CX, CY + 220.0, 1.15, KZ_TEAL, true, time * 3.0, true, cnn_a, tf);
        draw_text_centered(pixmap, "CONVOLUTION : PIXELS -> EDGES", CX, 108.0, 18.0, 5.5, 2.0, KZ_TEAL, cnn_a, tf);
    }

    // 2) 9.8..16.8s: Colorful Sound Bars + Flying Library of Books!
    let spec_a = smoothstep(9.8, 10.8, sec) * (1.0 - smoothstep(15.6, 16.8, sec));
    if spec_a > 0.01 {
        let bands = 24usize;
        let bw = 28.0;
        let gap = 14.0;
        let x0 = CX - (bands as f32 * (bw + gap)) * 0.5;
        let base_y = CY + 200.0;
        for b in 0..bands {
            let fb = b as f32;
            let amp = 0.28 + 0.72 * ((fb * 0.45 + time * 4.2).sin() * 0.5 + 0.5);
            let bh = 40.0 + amp * 260.0;
            let col = match b % 4 { 0 => KZ_TEAL, 1 => KZ_GOLD, 2 => KZ_CORAL, _ => KZ_VIOLET };
            draw_rounded_rect(pixmap, x0 + fb * (bw + gap), base_y - bh, bw, bh, 12.0, col, spec_a * 0.9, false, tf);
        }
        // Floating Kurzgesagt Books above sound waves
        for k in 0..5 {
            let bx = CX - 340.0 + k as f32 * 170.0;
            let by = 270.0 + (time * 2.5 + k as f32).sin() * 18.0;
            let col = match k % 3 { 0 => KZ_CORAL, 1 => KZ_GOLD, _ => KZ_TEAL };
            draw_kz_book(pixmap, bx, by, 54.0, 72.0, col, spec_a, tf);
        }
        draw_text_centered(pixmap, "READING SOUND, IMAGES & BOOKS", CX, 108.0, 18.0, 5.5, 2.0, KZ_GOLD, spec_a, tf);
    }

    // 3) 16.0..30.0s: 3D Meaning Galaxy + Illustrated KING - MAN + WOMAN = QUEEN!
    let space_a = smoothstep(16.0, 17.4, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if space_a > 0.01 {
        let yaw = 0.4 + (sec - 16.0) * 0.12;
        let pitch = 0.25;
        let fov = 920.0;
        let cam_dist = 980.0;

        // Colorful 3D concept planets floating in meaning space
        for i in 0..24 {
            let s = i as u32 * 43 + 7;
            let th = hash_f32(s) * TAU;
            let ph = (hash_f32(s + 1) * 2.0 - 1.0).acos();
            let rad = 110.0 + hash_f32(s + 2) * 180.0;
            let p = project_3d(rad * ph.sin() * th.cos(), rad * ph.cos(), rad * ph.sin() * th.sin(), yaw, pitch, fov, cam_dist);
            let col = match i % 3 { 0 => KZ_TEAL, 1 => KZ_VIOLET, _ => KZ_GOLD };
            draw_solid_circle(pixmap, p.0, p.1, 8.0 * p.2, col, space_a * 0.45, false, tf);
        }

        let p_man = project_3d(-165.0, 95.0, 55.0, yaw, pitch, fov, cam_dist);
        let p_woman = project_3d(135.0, 95.0, -45.0, yaw, pitch, fov, cam_dist);
        let p_king = project_3d(-145.0, -115.0, 75.0, yaw, pitch, fov, cam_dist);
        let p_queen = project_3d(155.0, -115.0, -25.0, yaw, pitch, fov, cam_dist);

        let v1 = ease_out_cubic(sub_t(sec, 19.5, 22.0));
        if v1 > 0.01 {
            draw_arrow(pixmap, p_man.0, p_man.1, lerp(p_man.0, p_woman.0, v1), lerp(p_man.1, p_woman.1, v1), 5.0, 16.0, KZ_TEAL, space_a, tf);
        }
        let v2 = ease_out_cubic(sub_t(sec, 22.5, 25.0));
        if v2 > 0.01 {
            draw_arrow(pixmap, p_king.0, p_king.1, lerp(p_king.0, p_queen.0, v2), lerp(p_king.1, p_queen.1, v2), 5.5, 16.0, KZ_GOLD, space_a, tf);
        }
        // Alan Becker Hero pushing the vector arrow from MAN->WOMAN up onto KING->QUEEN!
        let carry_p = ease_in_out_cubic(sub_t(sec, 21.5, 25.0));
        let hx = lerp(p_man.0 - 40.0, p_king.0 - 45.0, carry_p);
        let hy = lerp(p_man.1 - 10.0, p_king.1 - 10.0, carry_p);
        let hpose = if sec > 25.2 { HeroPose::Jump } else { HeroPose::Push };
        draw_ab_hero(pixmap, hx, hy, 1.0, KZ_ORANGE, hpose, time * 8.0, true, space_a, tf);

        // Illustrated Nodes!
        let m_vis = smoothstep(17.2, 18.4, sec);
        if m_vis > 0.01 {
            draw_solid_circle(pixmap, p_man.0, p_man.1, 26.0, KZ_BLUE, space_a * m_vis, false, tf);
            draw_text_centered(pixmap, "MAN", p_man.0, p_man.1 + 42.0, 13.0, 3.5, 1.6, KZ_CREAM, space_a * m_vis, tf);
        }
        let w_vis = smoothstep(18.0, 19.2, sec);
        if w_vis > 0.01 {
            draw_solid_circle(pixmap, p_woman.0, p_woman.1, 26.0, KZ_PINK, space_a * w_vis, false, tf);
            draw_text_centered(pixmap, "WOMAN", p_woman.0, p_woman.1 + 42.0, 13.0, 3.5, 1.6, KZ_CREAM, space_a * w_vis, tf);
        }
        let k_vis = smoothstep(18.8, 20.0, sec);
        if k_vis > 0.01 {
            draw_solid_circle(pixmap, p_king.0, p_king.1, 28.0, KZ_VIOLET, space_a * k_vis, false, tf);
            draw_kz_crown(pixmap, p_king.0, p_king.1 - 32.0, 18.0, KZ_GOLD, space_a * k_vis, tf);
            draw_text_centered(pixmap, "KING", p_king.0, p_king.1 + 44.0, 13.0, 3.5, 1.6, KZ_CREAM, space_a * k_vis, tf);
        }
        let q_vis = ease_out_back(sub_t(sec, 24.5, 25.8));
        if q_vis > 0.01 {
            draw_glow_circle(pixmap, p_queen.0, p_queen.1, 90.0 * q_vis, KZ_GOLD, space_a * 0.65, tf);
            draw_solid_circle(pixmap, p_queen.0, p_queen.1, 32.0 * q_vis, KZ_GOLD, space_a, false, tf);
            draw_kz_crown(pixmap, p_queen.0, p_queen.1 - 36.0 * q_vis, 20.0 * q_vis, KZ_CREAM, space_a, tf);
            draw_text_centered(pixmap, "QUEEN", p_queen.0, p_queen.1 + 48.0, 14.0, 4.0, 1.8, KZ_GOLD, space_a, tf);
        }

        let eq_a = smoothstep(24.8, 26.0, sec) * space_a;
        if eq_a > 0.01 {
            draw_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 18.0, KZ_NAVY, eq_a * 0.9, false, tf);
            stroke_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 18.0, 2.5, KZ_GOLD, eq_a, false, tf);
            draw_text_centered(pixmap, "KING - MAN + WOMAN = QUEEN", CX, 75.0, 17.0, 5.0, 1.8, KZ_CREAM, eq_a, tf);
        }
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_DUSK);
    let _ = Transform::identity();
}
