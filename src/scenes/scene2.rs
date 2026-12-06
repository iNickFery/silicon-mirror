use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 85.0;

    let zoom_out = ease_in_out_cubic(sub_t(sec, 14.0, 32.0));
    let zoom_in_math = ease_in_out_cubic(sub_t(sec, 38.0, 50.0));
    let cam = Camera {
        x: lerp(CX - 90.0, CX, zoom_out),
        y: CY,
        zoom: lerp(1.08, 0.92, zoom_out) + zoom_in_math * 0.24,
        rot_deg: 0.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.09, tf);
    draw_act_card(pixmap, "ACT II", "THE GEOMETRY OF MEANING", sec, PURPLE);

    let left_x = 340.0;
    let dissolve_all = ease_in_out_cubic(sub_t(sec, 19.0, 27.0));
    let icons_master = smoothstep(4.0, 6.2, sec) * (1.0 - dissolve_all);

    if icons_master > 0.01 {
        // 1) Sound wave card
        let audio_in = ease_out_expo(sub_t(sec, 4.5, 7.5));
        let audio_y = 290.0;
        let a_alpha = audio_in * icons_master;
        draw_rounded_rect(pixmap, left_x - 135.0, audio_y - 68.0, 270.0, 136.0, 18.0, BG_MID, a_alpha * 0.38, false, tf);
        stroke_rounded_rect(pixmap, left_x - 135.0, audio_y - 68.0, 270.0, 136.0, 18.0, 1.8, CYAN, a_alpha * 0.48, true, tf);
        draw_hud_brackets(pixmap, left_x - 143.0, audio_y - 76.0, 286.0, 152.0, 16.0, 1.5, CYAN, a_alpha * 0.45, tf);
        draw_text_centered(pixmap, "SOUND", left_x, audio_y + 92.0, 12.0, 4.5, 1.4, CYAN, a_alpha * 0.85, tf);

        for wave_layer in 0..2 {
            let mut pb = PathBuilder::new();
            let steps = 48;
            for i in 0..=steps {
                let u = i as f32 / steps as f32;
                let wx = lerp(left_x - 108.0, left_x + 108.0, u);
                let env = (u * PI).sin();
                let freq = if wave_layer == 0 { 16.0 } else { 27.0 };
                let amp = if wave_layer == 0 { 36.0 } else { 20.0 };
                let wy = audio_y + (u * freq + time * 6.5 + wave_layer as f32).sin() * amp * env;
                if i == 0 {
                    pb.move_to(wx, wy);
                } else {
                    pb.line_to(wx, wy);
                }
            }
            if let Some(path) = pb.finish() {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                paint.blend_mode = BlendMode::Plus;
                paint.set_color(rgba(if wave_layer == 0 { CYAN } else { WHITE }, a_alpha * if wave_layer == 0 { 0.95 } else { 0.55 }));
                let stroke = Stroke {
                    width: if wave_layer == 0 { 3.2 } else { 1.6 },
                    line_cap: LineCap::Round,
                    ..Stroke::default()
                };
                pixmap.stroke_path(&path, &paint, &stroke, tf, None);
            }
        }

        // 2) Image matrix card
        let img_in = ease_out_expo(sub_t(sec, 7.5, 10.5));
        let img_y = 540.0;
        let i_alpha = img_in * icons_master;
        draw_rounded_rect(pixmap, left_x - 135.0, img_y - 68.0, 270.0, 136.0, 18.0, BG_MID, i_alpha * 0.38, false, tf);
        stroke_rounded_rect(pixmap, left_x - 135.0, img_y - 68.0, 270.0, 136.0, 18.0, 1.8, PURPLE, i_alpha * 0.48, true, tf);
        draw_hud_brackets(pixmap, left_x - 143.0, img_y - 76.0, 286.0, 152.0, 16.0, 1.5, PURPLE, i_alpha * 0.45, tf);
        draw_text_centered(pixmap, "IMAGE", left_x, img_y + 92.0, 12.0, 4.5, 1.4, PURPLE, i_alpha * 0.85, tf);

        let cell = 28.0;
        let gap = 7.0;
        let grid_w = cell * 3.0 + gap * 2.0;
        for row in 0..3 {
            for col in 0..3 {
                let idx = (row * 3 + col) as u32;
                let gx = left_x - grid_w * 0.5 + col as f32 * (cell + gap);
                let gy = img_y - grid_w * 0.5 + row as f32 * (cell + gap);
                let shimmer = 0.55 + 0.45 * (time * 3.5 + idx as f32 * 0.9).sin();
                let color = match idx % 3 {
                    0 => CYAN,
                    1 => PURPLE,
                    _ => AMBER,
                };
                draw_rounded_rect(pixmap, gx, gy, cell, cell, 5.0, color, i_alpha * shimmer * 0.85, true, tf);
            }
        }

        // 3) Text block card
        let txt_in = ease_out_expo(sub_t(sec, 10.5, 13.5));
        let txt_y = 790.0;
        let t_alpha = txt_in * icons_master;
        draw_rounded_rect(pixmap, left_x - 135.0, txt_y - 68.0, 270.0, 136.0, 18.0, BG_MID, t_alpha * 0.38, false, tf);
        stroke_rounded_rect(pixmap, left_x - 135.0, txt_y - 68.0, 270.0, 136.0, 18.0, 1.8, AMBER, t_alpha * 0.48, true, tf);
        draw_hud_brackets(pixmap, left_x - 143.0, txt_y - 76.0, 286.0, 152.0, 16.0, 1.5, AMBER, t_alpha * 0.45, tf);
        draw_text_centered(pixmap, "TEXT", left_x, txt_y + 92.0, 12.0, 4.5, 1.4, AMBER, t_alpha * 0.85, tf);

        let line_specs: [(f32, f32, (u8, u8, u8)); 4] = [
            (-34.0, 175.0, WHITE),
            (-12.0, 130.0, AMBER),
            (10.0, 195.0, CYAN),
            (32.0, 95.0, WHITE),
        ];
        for (idx, &(dy, target_w, col)) in line_specs.iter().enumerate() {
            let line_p = ease_out_cubic(sub_t(sec, 10.8 + idx as f32 * 0.45, 12.5 + idx as f32 * 0.45));
            draw_rounded_rect(pixmap, left_x - 102.0, txt_y + dy - 5.0, target_w * line_p, 10.0, 5.0, col, t_alpha * 0.85, true, tf);
        }

        let enc_a = smoothstep(13.0, 16.0, sec) * icons_master;
        if enc_a > 0.01 {
            draw_text_centered(pixmap, "ENCODE -> NUMBERS", left_x + 275.0, CY - 32.0, 13.0, 4.0, 1.4, WHITE, enc_a * 0.82, tf);
        }
    }

    let space_in = ease_out_cubic(sub_t(sec, 20.0, 29.0));
    let yaw = 0.42 + (sec - 20.0).max(0.0) * 0.085;
    let pitch = 0.28 + (time * 0.28).sin() * 0.07;
    let fov = 920.0;
    let cam_dist = 980.0;

    if space_in > 0.01 {
        let b = 275.0 * space_in;
        let corners = [
            (-b, -b, -b), (b, -b, -b), (b, b, -b), (-b, b, -b),
            (-b, -b, b), (b, -b, b), (b, b, b), (-b, b, b),
        ];
        let proj_c: Vec<(f32, f32, f32)> = corners
            .iter()
            .map(|&(x, y, z)| project_3d(x, y, z, yaw, pitch, fov, cam_dist))
            .collect();
        let cube_edges = [
            (0, 1), (1, 2), (2, 3), (3, 0),
            (4, 5), (5, 6), (6, 7), (7, 4),
            (0, 4), (1, 5), (2, 6), (3, 7),
        ];
        for &(a, b_idx) in &cube_edges {
            let depth_fade = ((proj_c[a].2 + proj_c[b_idx].2) * 0.5).clamp(0.6, 1.3);
            draw_line(pixmap, proj_c[a].0, proj_c[a].1, proj_c[b_idx].0, proj_c[b_idx].1, 1.0, PURPLE, 0.16 * space_in * depth_fade, true, tf);
        }

        let axis_len = 360.0 * space_in;
        let origin = project_3d(0.0, 0.0, 0.0, yaw, pitch, fov, cam_dist);
        let axes = [
            ((axis_len, 0.0, 0.0), (-axis_len, 0.0, 0.0), CYAN),
            ((0.0, axis_len, 0.0), (0.0, -axis_len, 0.0), PURPLE),
            ((0.0, 0.0, axis_len), (0.0, 0.0, -axis_len), AMBER),
        ];
        for &(pos_end, neg_end, col) in &axes {
            let p1 = project_3d(pos_end.0, pos_end.1, pos_end.2, yaw, pitch, fov, cam_dist);
            let p2 = project_3d(neg_end.0, neg_end.1, neg_end.2, yaw, pitch, fov, cam_dist);
            draw_line(pixmap, p2.0, p2.1, p1.0, p1.1, 1.6, col, 0.40 * space_in, true, tf);
            draw_luminous_node(pixmap, p1.0, p1.1, 3.8, col, 0.78 * space_in, tf);
        }
        draw_glow_circle(pixmap, origin.0, origin.1, 46.0, WHITE, 0.28 * space_in, tf);

        let ring_steps = 64;
        let mut prev = None;
        for i in 0..=ring_steps {
            let a = (i as f32 / ring_steps as f32) * TAU;
            let p = project_3d(a.cos() * 290.0, 0.0, a.sin() * 290.0, yaw, pitch, fov, cam_dist);
            if let Some((px, py)) = prev {
                draw_line(pixmap, px, py, p.0, p.1, 1.1, CYAN, 0.16 * space_in, true, tf);
            }
            prev = Some((p.0, p.1));
        }
    }

    let clusters: [((f32, f32, f32), (u8, u8, u8), f32, &str); 3] = [
        ((-175.0, -110.0, 90.0), CYAN, 290.0, "AUDIO"),
        ((185.0, 15.0, -110.0), PURPLE, 540.0, "VISION"),
        ((-20.0, 145.0, 130.0), AMBER, 790.0, "LANGUAGE"),
    ];

    let cluster_lbl_fade = 1.0 - smoothstep(38.0, 44.0, sec);
    if space_in > 0.05 && cluster_lbl_fade > 0.01 {
        for &(center3d, col, _, label) in &clusters {
            let (cx_p, cy_p, sc) = project_3d(center3d.0, center3d.1, center3d.2, yaw, pitch, fov, cam_dist);
            draw_glow_circle(pixmap, cx_p, cy_p, 135.0 * sc, col, 0.20 * space_in, tf);
            draw_text_centered(
                pixmap,
                label,
                cx_p,
                cy_p - 108.0 * sc,
                11.5 * sc.clamp(0.8, 1.15),
                3.5,
                1.4,
                col,
                space_in * cluster_lbl_fade * 0.78,
                tf,
            );
        }
    }

    let total_pts = 126usize;
    let mut screen_pts: Vec<(f32, f32, f32, (u8, u8, u8), f32, usize)> = Vec::with_capacity(total_pts);
    let dim_cloud = 1.0 - smoothstep(40.0, 48.0, sec) * 0.62;

    for i in 0..total_pts {
        let cluster_idx = i % 3;
        let (center3d, col, src_y, _) = clusters[cluster_idx];
        let s = i as u32 * 37 + 101;

        let theta = hash_f32(s) * TAU;
        let phi = (hash_f32(s + 1) * 2.0 - 1.0).acos();
        let rad = 28.0 + hash_f32(s + 2).powf(0.6) * 95.0;
        let tx = center3d.0 + rad * phi.sin() * theta.cos();
        let ty = center3d.1 + rad * phi.cos();
        let tz = center3d.2 + rad * phi.sin() * theta.sin();

        let (dest_x, dest_y, depth_scale) = project_3d(tx, ty, tz, yaw, pitch, fov, cam_dist);

        let start_delay = 14.5 + (i as f32 / total_pts as f32) * 10.5;
        let travel_p = ease_in_out_cubic(sub_t(sec, start_delay, start_delay + 6.5));

        let origin_x = left_x + hash_signed(s + 5) * 95.0;
        let origin_y = src_y + hash_signed(s + 6) * 45.0;

        let ctrl1 = (lerp(origin_x, dest_x, 0.35), origin_y - 70.0 + hash_signed(s + 7) * 80.0);
        let ctrl2 = (lerp(origin_x, dest_x, 0.7), dest_y + hash_signed(s + 8) * 70.0);

        let eval_with_curl = |tp: f32| -> (f32, f32) {
            let (bx, by) = eval_cubic((origin_x, origin_y), ctrl1, ctrl2, (dest_x, dest_y), tp);
            let (fx, fy) = curl_flow(bx, by, time);
            let swirl = (tp * PI).sin() * 58.0;
            (bx + fx * swirl, by + fy * swirl)
        };

        let (px, py) = eval_with_curl(travel_p);
        let vis = smoothstep(start_delay - 0.3, start_delay + 0.8, sec);

        if travel_p > 0.03 && travel_p < 0.96 && vis > 0.05 {
            for seg in 1..=3 {
                let t_a = (travel_p - (seg - 1) as f32 * 0.032).max(0.0);
                let t_b = (travel_p - seg as f32 * 0.032).max(0.0);
                let pa = eval_with_curl(t_a);
                let pb = eval_with_curl(t_b);
                let tail_fade = 1.0 - (seg as f32 - 1.0) * 0.3;
                draw_line(pixmap, pb.0, pb.1, pa.0, pa.1, 2.4 * tail_fade, col, vis * 0.48 * tail_fade, true, tf);
            }
        }

        if vis > 0.01 {
            screen_pts.push((px, py, depth_scale, col, vis * (0.3 + 0.7 * travel_p) * dim_cloud, cluster_idx));
        }
    }

    let edge_in = smoothstep(26.0, 32.0, sec);
    if edge_in > 0.01 {
        for i in 0..screen_pts.len() {
            for j in (i + 1)..screen_pts.len() {
                if screen_pts[i].5 != screen_pts[j].5 {
                    continue;
                }
                let dx = screen_pts[i].0 - screen_pts[j].0;
                let dy = screen_pts[i].1 - screen_pts[j].1;
                let d2 = dx * dx + dy * dy;
                if d2 < 92.0 * 92.0 {
                    let strength = (1.0 - d2.sqrt() / 92.0) * edge_in * screen_pts[i].4 * screen_pts[j].4;
                    draw_line(pixmap, screen_pts[i].0, screen_pts[i].1, screen_pts[j].0, screen_pts[j].1, 1.15, screen_pts[i].3, strength * 0.38, true, tf);
                }
            }
        }
    }

    screen_pts.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    for &(px, py, scale, col, vis, _) in &screen_pts {
        let r = (3.4 * scale).clamp(1.8, 6.2);
        let alpha = (0.35 + 0.65 * scale.clamp(0.4, 1.25)).min(1.0) * vis;
        draw_bokeh_node(pixmap, px, py, r, scale, col, alpha, tf);
    }

    // Viral 3D Vector Arithmetic Showcase: KING - MAN + WOMAN = QUEEN (42..84s)
    let math_in = smoothstep(42.0, 46.0, sec) * (1.0 - smoothstep(82.5, 84.5, sec));
    if math_in > 0.01 {
        let man3 = (-165.0, 95.0, 55.0);
        let woman3 = (135.0, 95.0, -45.0);
        let king3 = (-145.0, -115.0, 75.0);
        let queen3 = (155.0, -115.0, -25.0); // king3 + (woman3 - man3)

        let p_man = project_3d(man3.0, man3.1, man3.2, yaw, pitch, fov, cam_dist);
        let p_woman = project_3d(woman3.0, woman3.1, woman3.2, yaw, pitch, fov, cam_dist);
        let p_king = project_3d(king3.0, king3.1, king3.2, yaw, pitch, fov, cam_dist);
        let p_queen = project_3d(queen3.0, queen3.1, queen3.2, yaw, pitch, fov, cam_dist);

        // 1. Vector MAN -> WOMAN (52..62s)
        let vec1_p = ease_out_cubic(sub_t(sec, 52.0, 58.0));
        if vec1_p > 0.01 {
            let ex = lerp(p_man.0, p_woman.0, vec1_p);
            let ey = lerp(p_man.1, p_woman.1, vec1_p);
            draw_arrow(pixmap, p_man.0, p_man.1, ex, ey, 3.2, 14.0, CYAN, math_in * 0.9, tf);
        }

        // 2. Copy & Translate vector onto KING -> QUEEN (62..74s)
        let trans_p = ease_in_out_cubic(sub_t(sec, 62.0, 69.0));
        let draw2_p = ease_out_cubic(sub_t(sec, 66.0, 73.0));
        if trans_p > 0.01 && trans_p < 0.99 {
            let ax = lerp(p_man.0, p_king.0, trans_p);
            let ay = lerp(p_man.1, p_king.1, trans_p);
            let bx = lerp(p_woman.0, p_queen.0, trans_p);
            let by = lerp(p_woman.1, p_queen.1, trans_p);
            draw_arrow(pixmap, ax, ay, bx, by, 2.8, 13.0, WHITE, math_in * 0.72, tf);
        }
        if draw2_p > 0.01 {
            let ex = lerp(p_king.0, p_queen.0, draw2_p);
            let ey = lerp(p_king.1, p_queen.1, draw2_p);
            draw_arrow(pixmap, p_king.0, p_king.1, ex, ey, 3.6, 15.0, AMBER, math_in * 0.95, tf);
        }

        // Draw Word Anchor Nodes
        let anchors = [
            (p_man, "MAN", CYAN, smoothstep(42.5, 45.0, sec)),
            (p_woman, "WOMAN", PURPLE, smoothstep(45.5, 48.0, sec)),
            (p_king, "KING", WHITE, smoothstep(48.5, 51.0, sec)),
            (p_queen, "QUEEN", AMBER, smoothstep(72.0, 74.5, sec)),
        ];

        for &(pt, word, col, vis) in &anchors {
            if vis <= 0.01 {
                continue;
            }
            let a = vis * math_in;
            let r = if word == "QUEEN" { 10.5 } else { 7.5 };
            draw_luminous_node(pixmap, pt.0, pt.1, r * pt.2.clamp(0.8, 1.3), col, a, tf);
            draw_ring(pixmap, pt.0, pt.1, 18.0 * pt.2, 1.6, col, a * 0.7, true, tf);
            if word == "QUEEN" {
                draw_star_flare(pixmap, pt.0, pt.1, 68.0 * vis, AMBER, a * 0.9, tf);
                draw_anamorphic_flare(pixmap, pt.0, pt.1, 220.0 * vis, 3.0, AMBER, a * 0.8, tf);
            }
            draw_text_centered(
                pixmap,
                word,
                pt.0,
                pt.1 - 28.0 * pt.2,
                13.0 * pt.2.clamp(0.85, 1.25),
                3.5,
                1.6,
                col,
                a * 0.96,
                tf,
            );
        }

        // Top Equation Banner
        let eq_a = smoothstep(72.5, 75.0, sec) * math_in;
        if eq_a > 0.01 {
            let sx = pixmap.width() as f32 / VIRTUAL_W;
            let sy = pixmap.height() as f32 / VIRTUAL_H;
            let stf = Transform::from_scale(sx, sy);
            draw_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 14.0, BG_DEEP, eq_a * 0.82, false, stf);
            stroke_rounded_rect(pixmap, CX - 360.0, 44.0, 720.0, 62.0, 14.0, 1.8, AMBER, eq_a * 0.75, true, stf);
            draw_text_centered(pixmap, "KING - MAN + WOMAN = QUEEN", CX, 75.0, 17.0, 5.0, 1.8, WHITE, eq_a, stf);
        }
    }

    let cap_a = smoothstep(4.5, 6.0, sec) * (1.0 - smoothstep(83.0, 84.5, sec));
    draw_scene_caption(pixmap, "ACT II : MEANING IN 3D SPACE", cap_a, WHITE);

    draw_vignette(pixmap, 0.45);

    let intro = 1.0 - smoothstep(0.0, 1.0, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let outro = smoothstep(83.5, 85.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
