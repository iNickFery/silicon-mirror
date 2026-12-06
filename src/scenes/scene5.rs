use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke};

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 16.0;

    let galaxy_p = ease_in_out_cubic(sub_t(sec, 10.2, 15.2));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.0, 0.76, galaxy_p),
        rot_deg: galaxy_p * 8.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.08 * (1.0 - galaxy_p * 0.5), tf);

    let burst_p = ease_out_expo(sub_t(sec, 0.0, 2.4));
    let burst_fade = 1.0 - smoothstep(1.2, 2.8, sec);
    if burst_fade > 0.01 {
        draw_glow_circle(pixmap, CX, CY, 220.0 + burst_p * 560.0, WHITE, burst_fade * 0.65, tf);
        draw_anamorphic_flare(
            pixmap,
            CX,
            CY,
            840.0 * burst_fade,
            4.5 * burst_fade + 1.0,
            CYAN,
            burst_fade * 0.85,
            tf,
        );
        draw_ring(
            pixmap,
            CX,
            CY,
            60.0 + burst_p * 780.0,
            6.0 * burst_fade,
            CYAN,
            burst_fade,
            true,
            tf,
        );
        draw_ring(
            pixmap,
            CX,
            CY,
            30.0 + burst_p * 620.0,
            3.5 * burst_fade,
            AMBER,
            burst_fade * 0.85,
            true,
            tf,
        );
    }

    let panels_alpha = smoothstep(0.9, 2.2, sec) * (1.0 - smoothstep(10.0, 12.4, sec));
    if panels_alpha > 0.01 {
        draw_text_centered(
            pixmap,
            "05 // GENERATIVE CREATION",
            CX,
            84.0,
            15.0,
            5.0,
            1.6,
            WHITE,
            panels_alpha * 0.72,
            tf,
        );

        let panel_w = 520.0;
        let panel_h = 680.0;
        let py_top = CY - panel_h * 0.5;
        let centers = [350.0, CX, VIRTUAL_W - 350.0];
        let panel_cols = [CYAN, PURPLE, AMBER];
        let panel_titles = ["CODE", "ART", "SCIENCE"];

        for (idx, &pcx) in centers.iter().enumerate() {
            let enter = ease_out_expo(sub_t(sec, 1.0 + idx as f32 * 0.45, 2.6 + idx as f32 * 0.45));
            let slide_y = (1.0 - enter) * 90.0;
            let pa = enter * panels_alpha;
            if pa <= 0.01 {
                continue;
            }

            draw_rounded_rect(
                pixmap,
                pcx - panel_w * 0.5,
                py_top + slide_y,
                panel_w,
                panel_h,
                22.0,
                BG_MID,
                pa * 0.38,
                false,
                tf,
            );
            stroke_rounded_rect(
                pixmap,
                pcx - panel_w * 0.5,
                py_top + slide_y,
                panel_w,
                panel_h,
                22.0,
                1.8,
                panel_cols[idx],
                pa * 0.48,
                true,
                tf,
            );
            draw_hud_brackets(
                pixmap,
                pcx - panel_w * 0.5 - 8.0,
                py_top + slide_y - 8.0,
                panel_w + 16.0,
                panel_h + 16.0,
                22.0,
                1.6,
                panel_cols[idx],
                pa * 0.42,
                tf,
            );
            draw_text_centered(
                pixmap,
                panel_titles[idx],
                pcx,
                py_top + slide_y + panel_h + 30.0,
                14.0,
                5.0,
                1.6,
                panel_cols[idx],
                pa * 0.85,
                tf,
            );

            match idx {
                0 => {
                    let base_x = pcx - panel_w * 0.5 + 54.0;
                    let gutter_x = pcx - panel_w * 0.5 + 28.0;
                    let base_y = py_top + slide_y + 48.0;
                    let rows = 18usize;
                    let cursor_row = ((sec * 4.8) as usize) % rows;

                    for r in 0..rows {
                        let ry = base_y + r as f32 * 33.0;
                        let indent = ((hash_u32(r as u32 * 13 + 7) % 4) as f32) * 26.0;
                        let seg_count = 2 + (hash_u32(r as u32 * 29 + 3) % 3) as usize;
                        let row_reveal =
                            smoothstep(1.2 + r as f32 * 0.14, 1.8 + r as f32 * 0.14, sec);
                        if row_reveal <= 0.01 {
                            continue;
                        }

                        draw_solid_circle(
                            pixmap,
                            gutter_x,
                            ry + 5.5,
                            2.4,
                            if r == cursor_row { CYAN } else { WHITE },
                            pa * (if r == cursor_row { 0.9 } else { 0.25 }) * row_reveal,
                            true,
                            tf,
                        );

                        let mut cx_bar = base_x + indent;
                        for s in 0..seg_count {
                            let bw = (40.0 + hash_f32(r as u32 * 71 + s as u32 * 17) * 90.0)
                                * row_reveal;
                            if cx_bar + bw > pcx + panel_w * 0.5 - 32.0 {
                                break;
                            }
                            let col = match (r + s) % 4 {
                                0 => CYAN,
                                1 => WHITE,
                                2 => AMBER,
                                _ => PURPLE,
                            };
                            let active_boost = if r == cursor_row { 1.0 } else { 0.62 };
                            draw_rounded_rect(
                                pixmap,
                                cx_bar,
                                ry,
                                bw,
                                11.0,
                                5.5,
                                col,
                                pa * active_boost * row_reveal,
                                true,
                                tf,
                            );
                            cx_bar += bw + 12.0;
                        }

                        if r == cursor_row && ((time * 8.0).sin() > -0.2) {
                            draw_rounded_rect(
                                pixmap,
                                cx_bar + 4.0,
                                ry - 2.0,
                                8.0,
                                15.0,
                                2.0,
                                WHITE,
                                pa,
                                true,
                                tf,
                            );
                        }
                    }
                }
                1 => {
                    let cy_panel = CY + slide_y;
                    for ribbon in 0..3 {
                        let rf = ribbon as f32;
                        let col = match ribbon {
                            0 => CYAN,
                            1 => PURPLE,
                            _ => AMBER,
                        };
                        for echo in 0..2 {
                            let ef = echo as f32;
                            let mut pb = PathBuilder::new();
                            let steps = 160;
                            let a_freq = 3.0 + rf;
                            let b_freq = 2.0 + rf * 0.5;
                            let phase = time * (0.9 + rf * 0.25) + rf * 1.1 - ef * 0.16;

                            for s in 0..=steps {
                                let u = (s as f32 / steps as f32) * TAU;
                                let lx = pcx + (u * a_freq + phase).sin() * (190.0 - rf * 24.0);
                                let ly = cy_panel + (u * b_freq).sin() * (240.0 - rf * 28.0);
                                if s == 0 {
                                    pb.move_to(lx, ly);
                                } else {
                                    pb.line_to(lx, ly);
                                }
                            }
                            if let Some(path) = pb.finish() {
                                let mut paint = Paint::default();
                                paint.anti_alias = true;
                                paint.blend_mode = BlendMode::Plus;
                                let echo_a = if echo == 0 { 0.8 } else { 0.28 };
                                paint.set_color(rgba(col, pa * echo_a));
                                let stroke = Stroke {
                                    width: (3.2 - rf * 0.5) * if echo == 0 { 1.0 } else { 1.8 },
                                    line_cap: LineCap::Round,
                                    ..Stroke::default()
                                };
                                pixmap.stroke_path(&path, &paint, &stroke, tf, None);
                            }
                        }
                    }
                    for k in 0..8 {
                        let ka = time * 1.3 + k as f32 * (TAU / 8.0);
                        let nx = pcx + (ka * 3.0).sin() * 165.0;
                        let ny = cy_panel + (ka * 2.0).sin() * 210.0;
                        draw_luminous_node(pixmap, nx, ny, 5.5, WHITE, pa * 0.85, tf);
                    }
                }
                _ => {
                    let cy_panel = CY + slide_y;
                    let nodes = 22usize;
                    for n in 0..nodes {
                        let u = n as f32 / (nodes - 1) as f32;
                        let y = lerp(cy_panel - 255.0, cy_panel + 255.0, u);
                        let phase = u * TAU * 1.65 - time * 2.4;
                        let amp = 135.0 * (0.65 + 0.35 * (u * PI).sin());

                        let x1 = pcx + phase.sin() * amp;
                        let x2 = pcx - phase.sin() * amp;
                        let depth = phase.cos();
                        let s1 = 1.0 + depth * 0.38;
                        let s2 = 1.0 - depth * 0.38;

                        draw_line(
                            pixmap,
                            x1,
                            y,
                            x2,
                            y,
                            1.6,
                            lerp_rgb(PURPLE, AMBER, u),
                            pa * 0.42,
                            true,
                            tf,
                        );
                        if depth < 0.0 {
                            draw_bokeh_node(pixmap, x1, y, 4.8, s1, CYAN, pa * 0.58, tf);
                            draw_bokeh_node(
                                pixmap,
                                x2,
                                y,
                                5.2,
                                s2,
                                AMBER,
                                pa * (0.68 + 0.32 * (-depth)),
                                tf,
                            );
                        } else {
                            draw_bokeh_node(pixmap, x2, y, 4.8, s2, AMBER, pa * 0.58, tf);
                            draw_bokeh_node(
                                pixmap,
                                x1,
                                y,
                                5.2,
                                s1,
                                CYAN,
                                pa * (0.68 + 0.32 * depth),
                                tf,
                            );
                        }
                    }
                }
            }
        }
    }

    if galaxy_p > 0.01 {
        let count = 260usize;
        let golden_angle = 2.3999632;
        let curl_amp = (galaxy_p * PI).sin() * 28.0;

        draw_glow_circle(pixmap, CX, CY, 340.0 * galaxy_p, PURPLE, 0.32 * galaxy_p, tf);
        draw_glow_circle(pixmap, CX, CY, 160.0 * galaxy_p, CYAN, 0.42 * galaxy_p, tf);

        for i in 0..count {
            let fi = i as f32;
            let a = fi * golden_angle + time * 0.25;
            let r = (fi + 1.0).sqrt() * 44.0 * lerp(1.5, 1.0, galaxy_p);
            let base_x = CX + a.cos() * r;
            let base_y = CY + a.sin() * r * 0.86;
            let (fx, fy) = curl_flow(base_x, base_y, time);
            let gx = base_x + fx * curl_amp;
            let gy = base_y + fy * curl_amp;

            let col = match i % 3 {
                0 => CYAN,
                1 => AMBER,
                _ => PURPLE,
            };
            let pr = lerp(2.2, 5.2, 1.0 - fi / count as f32);
            let bokeh_s = 0.82 + 0.36 * (a.sin());
            draw_bokeh_node(pixmap, gx, gy, pr, bokeh_s, col, galaxy_p * 0.9, tf);

            if i >= 13 && i % 2 == 0 {
                let fi_prev = (i - 13) as f32;
                let a2 = fi_prev * golden_angle + time * 0.25;
                let r2 = (fi_prev + 1.0).sqrt() * 44.0 * lerp(1.5, 1.0, galaxy_p);
                let bx2 = CX + a2.cos() * r2;
                let by2 = CY + a2.sin() * r2 * 0.86;
                let (fx2, fy2) = curl_flow(bx2, by2, time);
                let px2 = bx2 + fx2 * curl_amp;
                let py2 = by2 + fy2 * curl_amp;
                draw_line(pixmap, gx, gy, px2, py2, 1.1, col, galaxy_p * 0.22, true, tf);
            }
        }
    }

    let cap_a = smoothstep(1.0, 2.0, sec) * (1.0 - smoothstep(14.5, 15.6, sec));
    draw_scene_caption(pixmap, "ACT V : GENERATIVE CREATION", cap_a, WHITE);

    draw_vignette(pixmap, 0.45);

    let intro_flash = 1.0 - smoothstep(0.0, 0.72, sec);
    if intro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(CYAN, WHITE, intro_flash), intro_flash, true);
    }
}
