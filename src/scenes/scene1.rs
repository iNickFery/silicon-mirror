use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::{
    BlendMode, GradientStop, LinearGradient, Paint, Pixmap, Point, Rect, SpreadMode, Transform,
};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 70.0;

    let fail_shake = if sec >= 36.0 && sec <= 39.5 {
        let dt = sec - 36.0;
        (-dt * 2.2).exp() * 11.0
    } else {
        0.0
    };

    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.06, 0.96, ease_in_out_cubic(local_t)) + 0.008 * (time * 1.1).sin(),
        rot_deg: (time * 0.35).sin() * 0.4,
    }
    .with_shake(time, fail_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let grid_alpha = smoothstep(4.0, 9.0, sec) * 0.13;
    draw_background(pixmap, time, grid_alpha, tf);

    // Act I Title Card (0..4.3s)
    draw_act_card(pixmap, "ACT I", "THE GHOST IN SAND", sec, CYAN);

    // Phase 1 (4.0..20.0s): Binary 0 & 1 split + heartbeat ripples
    let split_p = ease_in_out_cubic(sub_t(sec, 6.0, 10.5));
    let heartbeat = {
        let cycle = (sec * 1.25).fract();
        let beat1 = (-((cycle - 0.15) * 14.0).powi(2)).exp();
        let beat2 = (-((cycle - 0.34) * 18.0).powi(2)).exp() * 0.65;
        beat1 + beat2
    };

    let ripple_a = smoothstep(4.2, 5.5, sec) * (1.0 - smoothstep(14.0, 18.5, sec));
    if ripple_a > 0.01 {
        for i in 0..6 {
            let phase = (sec * 0.55 + i as f32 * 0.166).fract();
            let r = 18.0 + ease_out_cubic(phase) * 480.0;
            let a = (1.0 - phase).powi(2) * 0.38 * ripple_a;
            draw_ring(
                pixmap,
                CX,
                CY,
                r,
                lerp(3.0, 0.7, phase),
                lerp_rgb(WHITE, CYAN, phase),
                a,
                true,
                tf,
            );
        }
    }

    let core_alpha = smoothstep(4.0, 5.4, sec) * (1.0 - smoothstep(16.5, 20.0, sec));
    if core_alpha > 0.01 {
        let offset = split_p * 245.0;
        let pulse_r = 17.0 + heartbeat * 7.0;

        draw_anamorphic_flare(
            pixmap,
            CX,
            CY,
            (280.0 + heartbeat * 220.0) * (1.0 - split_p * 0.5),
            2.2,
            CYAN,
            core_alpha * 0.55,
            tf,
        );

        if split_p > 0.02 && split_p < 0.98 {
            let bridge_a = (1.0 - (split_p - 0.5).abs() * 2.0).max(0.0) * 0.75 * core_alpha;
            draw_line(pixmap, CX - offset, CY, CX + offset, CY, 3.0, CYAN, bridge_a, true, tf);
        }

        // '0'
        let lx = CX - offset;
        draw_glow_circle(pixmap, lx, CY, 110.0 + heartbeat * 30.0, CYAN, 0.45 * core_alpha, tf);
        draw_ring(
            pixmap,
            lx,
            CY,
            lerp(pulse_r, 42.0, split_p),
            lerp(8.0, 5.5, split_p),
            lerp_rgb(WHITE, CYAN, split_p),
            core_alpha,
            true,
            tf,
        );
        if split_p > 0.25 {
            draw_text_centered(
                pixmap,
                "0",
                lx,
                CY + 84.0,
                16.0,
                2.0,
                1.8,
                CYAN,
                core_alpha * split_p * 0.85,
                tf,
            );
        }

        // '1'
        let rx = CX + offset;
        draw_glow_circle(pixmap, rx, CY, 110.0 + heartbeat * 30.0, PURPLE, 0.45 * core_alpha, tf);
        let pill_w = lerp(pulse_r * 1.8, 14.0, split_p);
        let pill_h = lerp(pulse_r * 1.8, 84.0, split_p);
        draw_rounded_rect(
            pixmap,
            rx - pill_w * 0.5,
            CY - pill_h * 0.5,
            pill_w,
            pill_h,
            pill_w * 0.5,
            lerp_rgb(WHITE, CYAN, split_p * 0.7),
            core_alpha,
            true,
            tf,
        );
        if split_p > 0.25 {
            draw_text_centered(
                pixmap,
                "1",
                rx,
                CY + 84.0,
                16.0,
                2.0,
                1.8,
                PURPLE,
                core_alpha * split_p * 0.85,
                tf,
            );
        }
    }

    // Phase 2 (19.0..49.0s): Rigid IF / ELSE Hand-Coded Rules failing on real-world chaos
    let rules_a = smoothstep(19.5, 22.0, sec) * (1.0 - smoothstep(45.5, 49.0, sec));
    if rules_a > 0.01 {
        let shatter_p = ease_in_cubic(sub_t(sec, 36.0, 45.0));
        let is_failing = sec >= 34.5;

        let rule_boxes: [(f32, f32, &str); 5] = [
            (CX, 270.0, "IF PIXEL > 128"),
            (CX - 340.0, 480.0, "IF EDGE == LINE"),
            (CX + 340.0, 480.0, "ELSE IF CURVE"),
            (CX - 480.0, 710.0, "RULE 04: REJECT"),
            (CX + 480.0, 710.0, "RULE 05: ERROR"),
        ];
        let tree_links = [(0, 1), (0, 2), (1, 3), (2, 4)];

        // Draw orthogonal tree links
        for &(a, b) in &tree_links {
            let pa = rule_boxes[a];
            let pb = rule_boxes[b];
            let col = if is_failing {
                lerp_rgb(CYAN, CORAL, smoothstep(34.5, 37.0, sec))
            } else {
                CYAN
            };
            let drop_a = shatter_p * 120.0;
            let drop_b = shatter_p * 180.0;
            draw_line(
                pixmap,
                pa.0,
                pa.1 + 36.0 + drop_a,
                pb.0,
                pb.1 - 36.0 + drop_b,
                2.0,
                col,
                rules_a * (1.0 - shatter_p * 0.7) * 0.55,
                true,
                tf,
            );
        }

        for (idx, &(bx, by, label)) in rule_boxes.iter().enumerate() {
            let s = idx as u32 * 41 + 9;
            let fall_dx = hash_signed(s) * 260.0 * shatter_p;
            let fall_dy = (120.0 + hash_f32(s + 1) * 320.0) * shatter_p;
            let rx = bx + fall_dx;
            let ry = by + fall_dy;

            let col = if is_failing {
                lerp_rgb(CYAN, CORAL, smoothstep(34.5, 37.5, sec))
            } else {
                CYAN
            };
            let box_a = rules_a * (1.0 - shatter_p * 0.85);
            draw_rounded_rect(
                pixmap,
                rx - 155.0,
                ry - 36.0,
                310.0,
                72.0,
                10.0,
                BG_MID,
                box_a * 0.65,
                false,
                tf,
            );
            stroke_rounded_rect(
                pixmap,
                rx - 155.0,
                ry - 36.0,
                310.0,
                72.0,
                10.0,
                2.0,
                col,
                box_a * 0.85,
                true,
                tf,
            );
            draw_text_centered(
                pixmap,
                label,
                rx,
                ry,
                13.0,
                3.5,
                1.5,
                if is_failing { CORAL } else { WHITE },
                box_a * 0.92,
                tf,
            );
        }

        // Real-world chaotic particle stream crashing against the rigid rules
        if sec >= 28.0 {
            let storm_in = smoothstep(28.0, 32.0, sec);
            for k in 0..48 {
                let fk = k as f32;
                let angle = fk * 0.45 + time * 1.8;
                let r = 90.0 + ((k * 37) % 240) as f32;
                let px = CX + angle.cos() * r * (1.0 + shatter_p * 0.6);
                let py = CY + angle.sin() * r * 0.72;
                draw_luminous_node(
                    pixmap,
                    px,
                    py,
                    3.5,
                    if is_failing { AMBER } else { PURPLE },
                    rules_a * storm_in * 0.75,
                    tf,
                );
            }
        }

        if sec >= 36.0 && sec <= 46.5 {
            let err_a = smoothstep(36.0, 37.2, sec) * (1.0 - smoothstep(44.5, 46.5, sec));
            draw_text_centered(
                pixmap,
                "MANUAL RULES CANNOT CODE REALITY",
                CX,
                CY - 38.0,
                17.0,
                5.5,
                1.8,
                CORAL,
                err_a * 0.95,
                tf,
            );
        }
    }

    // Phase 3 (47.0..70.0s): Adaptive Cloud + Laser Scan -> "LET IT LEARN"
    let burst_p = ease_out_expo(sub_t(sec, 47.0, 53.0));
    let cluster_p = ease_in_out_cubic(sub_t(sec, 52.0, 57.0));
    let scan_p = ease_in_out_cubic(sub_t(sec, 56.5, 65.5));
    let scan_x = lerp(240.0, VIRTUAL_W - 240.0, scan_p);
    let scan_active = smoothstep(56.2, 57.0, sec) * (1.0 - smoothstep(65.0, 66.5, sec));

    if burst_p > 0.005 {
        let node_count = 110usize;
        let mut pts = Vec::with_capacity(node_count);

        for i in 0..node_count {
            let fi = i as f32;
            let ring_idx = (i / 22) as f32 + 1.0;
            let angle_grid = (fi / 22.0) * TAU + ring_idx * 0.35 + time * (0.14 / ring_idx);
            let rad_grid = ring_idx * 94.0 * burst_p;
            let gx = CX + angle_grid.cos() * rad_grid;
            let gy = CY + angle_grid.sin() * rad_grid;

            let golden_angle = 2.3999632;
            let r_cluster = (fi + 0.5).sqrt() * 31.0;
            let a_cluster = fi * golden_angle + time * 0.22;
            let cx_p = CX + a_cluster.cos() * r_cluster;
            let cy_p = CY + a_cluster.sin() * r_cluster;

            pts.push((lerp(gx, cx_p, cluster_p), lerp(gy, cy_p, cluster_p)));
        }

        let link_alpha_base = burst_p * 0.24 * (1.0 - 0.42 * scan_p);
        for i in 0..node_count {
            for j in (i + 1)..node_count {
                let dx = pts[i].0 - pts[j].0;
                let dy = pts[i].1 - pts[j].1;
                let d2 = dx * dx + dy * dy;
                if d2 < 138.0 * 138.0 {
                    let fade = 1.0 - d2.sqrt() / 138.0;
                    draw_line(
                        pixmap,
                        pts[i].0,
                        pts[i].1,
                        pts[j].0,
                        pts[j].1,
                        1.15,
                        PURPLE,
                        fade * link_alpha_base,
                        true,
                        tf,
                    );
                }
            }
        }

        for (i, &(px, py)) in pts.iter().enumerate() {
            let scanned = if sec > 56.5 {
                smoothstep(scan_x + 40.0, scan_x - 30.0, px)
            } else {
                0.0
            };

            let near_laser = if scan_active > 0.01 {
                (-((px - scan_x) / 38.0).powi(2)).exp() * scan_active
            } else {
                0.0
            };

            let col = if near_laser > 0.15 {
                lerp_rgb(CYAN, WHITE, near_laser)
            } else if scanned > 0.5 {
                if i % 5 == 0 { AMBER } else { CYAN }
            } else {
                lerp_rgb(PURPLE, CYAN, hash_f32(i as u32 + 11))
            };

            let r = lerp(5.0, 3.2, scanned) + near_laser * 4.8;
            draw_luminous_node(pixmap, px, py, r, col, burst_p * 0.9, tf);

            if near_laser > 0.45 {
                draw_star_flare(pixmap, px, py, 22.0 * near_laser, WHITE, near_laser * 0.7, tf);
            }

            if scanned > 0.1 {
                let ca = scanned * 0.68;
                let arm = 9.0 + hash_f32(i as u32 + 99) * 5.0;
                draw_line(pixmap, px - arm, py, px - 4.0, py, 1.1, col, ca, true, tf);
                draw_line(pixmap, px + 4.0, py, px + arm, py, 1.1, col, ca, true, tf);
                draw_line(pixmap, px, py - arm, px, py - 4.0, 1.1, col, ca, true, tf);
                draw_line(pixmap, px, py + 4.0, px, py + arm, 1.1, col, ca, true, tf);
            }
        }
    }

    if scan_active > 0.005 {
        let beam_w = 150.0;
        if let Some(rect) = Rect::from_xywh(scan_x - beam_w, 75.0, beam_w + 20.0, VIRTUAL_H - 150.0)
        {
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(scan_x - beam_w, CY),
                Point::from_xy(scan_x + 20.0, CY),
                vec![
                    GradientStop::new(0.0, rgba(CYAN, 0.0)),
                    GradientStop::new(0.84, rgba(CYAN, 0.28 * scan_active)),
                    GradientStop::new(0.92, rgba(WHITE, 0.78 * scan_active)),
                    GradientStop::new(1.0, rgba(CYAN, 0.0)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                let mut paint = Paint::default();
                paint.blend_mode = BlendMode::Plus;
                paint.shader = shader;
                pixmap.fill_rect(rect, &paint, tf, None);
            }
        }
        draw_line(pixmap, scan_x, 75.0, scan_x, VIRTUAL_H - 75.0, 2.8, WHITE, scan_active * 0.95, true, tf);
        draw_anamorphic_flare(pixmap, scan_x, CY, 190.0, 3.0, CYAN, scan_active * 0.65, tf);
        draw_hud_brackets(
            pixmap,
            210.0,
            75.0,
            VIRTUAL_W - 420.0,
            VIRTUAL_H - 150.0,
            26.0,
            1.8,
            CYAN,
            scan_active * 0.42,
            tf,
        );
        draw_text_centered(
            pixmap,
            "LET THE MACHINE LEARN",
            CX,
            115.0,
            17.0,
            5.5,
            1.7,
            AMBER,
            scan_active * 0.9,
            tf,
        );
    }

    let cap_a = smoothstep(4.5, 6.0, sec) * (1.0 - smoothstep(68.2, 69.5, sec));
    draw_scene_caption(pixmap, "ACT I : THE GHOST IN SAND", cap_a, WHITE);

    draw_vignette(pixmap, 0.46);

    let intro = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro, false);
    }
    let outro = smoothstep(68.8, 70.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.92, false);
    }
}
