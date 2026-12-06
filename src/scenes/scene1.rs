use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::{
    BlendMode, GradientStop, LinearGradient, Paint, Pixmap, Point, Rect, SpreadMode, Transform,
};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 12.0;

    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.07, 0.96, ease_in_out_cubic(local_t)) + 0.008 * (time * 1.4).sin(),
        rot_deg: (time * 0.45).sin() * 0.5,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let grid_alpha = ease_out_cubic(sub_t(sec, 3.0, 6.5)) * 0.14;
    draw_background(pixmap, time, grid_alpha, tf);

    // Opening Hook (0.0..2.5s): Single pixel awakening + typewriter question
    let hook_fade = 1.0 - smoothstep(1.9, 2.6, sec);
    if hook_fade > 0.01 {
        let spark_r = lerp(2.2, 16.0, ease_out_expo(sub_t(sec, 0.0, 1.8)));
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY - 30.0,
            240.0 * ease_out_expo(sub_t(sec, 0.0, 1.4)),
            1.8,
            CYAN,
            hook_fade * 0.65,
            tf,
        );
        draw_luminous_node(pixmap, CX, CY - 30.0, spark_r * 0.45, WHITE, hook_fade, tf);

        let tw_p = sub_t(sec, 0.22, 1.72);
        let cursor_blink = (time * 10.0).sin() > 0.0 && sec < 2.0;
        draw_text_typewriter(
            pixmap,
            "WHAT IF SILICON COULD THINK?",
            CX,
            CY + 52.0,
            18.0,
            7.0,
            1.9,
            WHITE,
            hook_fade * 0.92,
            tw_p,
            cursor_blink,
            tf,
        );
    }

    let split_p = ease_in_out_cubic(sub_t(sec, 3.0, 5.2));
    let cluster_p = ease_in_out_cubic(sub_t(sec, 6.8, 9.2));

    let heartbeat = {
        let cycle = (sec * 1.25).fract();
        let beat1 = (-((cycle - 0.15) * 14.0).powi(2)).exp();
        let beat2 = (-((cycle - 0.34) * 18.0).powi(2)).exp() * 0.65;
        beat1 + beat2
    };

    let ripple_fade_out = smoothstep(1.8, 2.4, sec) * (1.0 - smoothstep(5.5, 8.0, sec));
    if ripple_fade_out > 0.01 {
        for i in 0..6 {
            let phase = (sec * 0.55 + i as f32 * 0.166).fract();
            let r = 18.0 + ease_out_cubic(phase) * 480.0;
            let a = (1.0 - phase).powi(2) * 0.40 * ripple_fade_out;
            let col = lerp_rgb(WHITE, CYAN, phase);
            draw_ring(pixmap, CX, CY, r, lerp(3.0, 0.7, phase), col, a, true, tf);
        }
    }

    let core_alpha = smoothstep(1.8, 2.5, sec) * (1.0 - smoothstep(6.2, 7.6, sec));
    if core_alpha > 0.01 {
        let offset = split_p * 235.0;
        let pulse_r = 17.0 + heartbeat * 7.0;

        let flare_a = (0.35 + heartbeat * 0.55) * core_alpha * (1.0 - split_p * 0.6);
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY,
            320.0 + heartbeat * 260.0,
            2.2 + heartbeat * 2.5,
            CYAN,
            flare_a,
            tf,
        );
        draw_star_flare(
            pixmap,
            CX,
            CY,
            36.0 + heartbeat * 42.0,
            CYAN,
            flare_a * 0.85,
            tf,
        );

        if split_p > 0.02 && split_p < 0.98 {
            let bridge_a = (1.0 - (split_p - 0.5).abs() * 2.0).max(0.0) * 0.75 * core_alpha;
            draw_line(
                pixmap,
                CX - offset,
                CY,
                CX + offset,
                CY,
                3.2,
                CYAN,
                bridge_a,
                true,
                tf,
            );
            draw_anamorphic_flare(pixmap, CX, CY, offset * 1.15, 2.5, WHITE, bridge_a * 0.6, tf);
        }

        // Left binary '0'
        let lx = CX - offset;
        draw_glow_circle(pixmap, lx, CY, 108.0 + heartbeat * 34.0, CYAN, 0.48 * core_alpha, tf);
        draw_ring(
            pixmap,
            lx,
            CY,
            lerp(pulse_r, 38.0, split_p),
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
                CY + 78.0,
                16.0,
                2.0,
                1.8,
                CYAN,
                core_alpha * split_p * 0.8,
                tf,
            );
            for k in 0..4 {
                let ka = time * 2.6 + k as f32 * (TAU / 4.0);
                let kr = 58.0 * split_p;
                draw_luminous_node(
                    pixmap,
                    lx + ka.cos() * kr,
                    CY + ka.sin() * kr,
                    2.2,
                    CYAN,
                    core_alpha * split_p * 0.7,
                    tf,
                );
            }
        }

        // Right binary '1'
        let rx = CX + offset;
        draw_glow_circle(pixmap, rx, CY, 108.0 + heartbeat * 34.0, PURPLE, 0.48 * core_alpha, tf);
        let pill_w = lerp(pulse_r * 1.8, 13.0, split_p);
        let pill_h = lerp(pulse_r * 1.8, 78.0, split_p);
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
                CY + 78.0,
                16.0,
                2.0,
                1.8,
                PURPLE,
                core_alpha * split_p * 0.8,
                tf,
            );
            for k in 0..4 {
                let ka = -time * 2.6 + k as f32 * (TAU / 4.0);
                let kr = 58.0 * split_p;
                draw_luminous_node(
                    pixmap,
                    rx + ka.cos() * kr,
                    CY + ka.sin() * kr,
                    2.2,
                    PURPLE,
                    core_alpha * split_p * 0.7,
                    tf,
                );
            }
        }
    }

    let burst_p = ease_out_expo(sub_t(sec, 3.6, 6.8));
    let scan_p = ease_in_out_cubic(sub_t(sec, 7.2, 11.4));
    let scan_x = lerp(240.0, VIRTUAL_W - 240.0, scan_p);
    let scan_active = smoothstep(7.0, 7.5, sec) * (1.0 - smoothstep(11.0, 11.8, sec));

    if burst_p > 0.005 {
        let node_count = 92usize;
        let mut pts = Vec::with_capacity(node_count);

        for i in 0..node_count {
            let fi = i as f32;
            let ring_idx = (i / 23) as f32 + 1.0;
            let angle_grid = (fi / 23.0) * TAU + ring_idx * 0.35 + time * (0.14 / ring_idx);
            let rad_grid = ring_idx * 102.0 * burst_p;
            let gx = CX + angle_grid.cos() * rad_grid;
            let gy = CY + angle_grid.sin() * rad_grid;

            let golden_angle = 2.3999632;
            let r_cluster = (fi + 0.5).sqrt() * 32.0;
            let a_cluster = fi * golden_angle + time * 0.22;
            let cx_p = CX + a_cluster.cos() * r_cluster;
            let cy_p = CY + a_cluster.sin() * r_cluster;

            let px = lerp(gx, cx_p, cluster_p);
            let py = lerp(gy, cy_p, cluster_p);
            pts.push((px, py));
        }

        let link_alpha_base = burst_p * 0.24 * (1.0 - 0.42 * scan_p);
        for i in 0..node_count {
            for j in (i + 1)..node_count {
                let dx = pts[i].0 - pts[j].0;
                let dy = pts[i].1 - pts[j].1;
                let d2 = dx * dx + dy * dy;
                if d2 < 142.0 * 142.0 {
                    let fade = 1.0 - d2.sqrt() / 142.0;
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
            let scanned = if sec > 7.2 {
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

            let r = lerp(5.2, 3.2, scanned) + near_laser * 4.8;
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

                if i % 3 == 0 {
                    let bar_w = 10.0 + hash_f32(i as u32 + 303) * 18.0;
                    draw_rounded_rect(
                        pixmap,
                        px + 10.0,
                        py - 2.0,
                        bar_w * scanned,
                        3.5,
                        1.5,
                        CYAN,
                        ca * 0.85,
                        true,
                        tf,
                    );
                }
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
        draw_line(
            pixmap,
            scan_x,
            75.0,
            scan_x,
            VIRTUAL_H - 75.0,
            2.8,
            WHITE,
            scan_active * 0.95,
            true,
            tf,
        );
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
            "01 // DIGITIZING REALITY",
            415.0,
            108.0,
            14.0,
            4.5,
            1.5,
            CYAN,
            scan_active * 0.78,
            tf,
        );
    }

    let cap_a = smoothstep(2.4, 3.4, sec) * (1.0 - smoothstep(11.0, 11.9, sec));
    draw_scene_caption(pixmap, "ACT I : FROM BINARY TO DATA", cap_a, WHITE);

    draw_vignette(pixmap, 0.45);

    let intro_fade = 1.0 - smoothstep(0.0, 0.35, sec);
    if intro_fade > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro_fade, false);
    }
    let outro_fade = smoothstep(11.35, 12.0, sec);
    if outro_fade > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro_fade * 0.88, false);
    }
}
