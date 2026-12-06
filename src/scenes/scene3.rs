use crate::engine::*;
use std::f32::consts::PI;
use tiny_skia::Pixmap;

const LAYERS: [usize; 4] = [5, 7, 7, 4];

fn layer_positions() -> Vec<Vec<(f32, f32)>> {
    let xs = [350.0, 755.0, 1165.0, 1570.0];
    let mut out = Vec::with_capacity(LAYERS.len());
    for (li, &count) in LAYERS.iter().enumerate() {
        let mut col = Vec::with_capacity(count);
        let span = if count == 7 { 650.0 } else { 520.0 };
        for i in 0..count {
            let frac = if count > 1 {
                i as f32 / (count - 1) as f32
            } else {
                0.5
            };
            let y = CY - span * 0.5 + frac * span;
            col.push((xs[li], y));
        }
        out.push(col);
    }
    out
}

fn is_golden_edge(layer: usize, from: usize, to: usize) -> bool {
    match layer {
        0 => (from == 1 && to == 2) || (from == 2 && to == 3) || (from == 3 && to == 4),
        1 => (from == 2 && to == 2) || (from == 3 && to == 3) || (from == 4 && to == 2),
        2 => (from == 2 && to == 1) || (from == 3 && to == 1),
        _ => false,
    }
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 18.0;

    let error_time = 7.15;
    let shake = if sec > error_time && sec < error_time + 0.9 {
        let dt = sec - error_time;
        (-dt * 6.5).exp() * 16.0
    } else {
        0.0
    };

    let final_zoom_p = ease_in_cubic(sub_t(sec, 16.4, 18.0));
    let target_node = (1570.0, CY - 520.0 * 0.5 + (1.0 / 3.0) * 520.0);

    let cam = Camera {
        x: lerp(CX, target_node.0, final_zoom_p),
        y: lerp(CY, target_node.1, final_zoom_p),
        zoom: lerp(1.0, 5.2, final_zoom_p),
        rot_deg: 0.0,
    }
    .with_shake(time, shake);

    let tf = cam.to_transform(pixmap.width(), pixmap.height());
    draw_background(pixmap, time, 0.075, tf);

    let net_layers = layer_positions();
    let assemble_p = ease_in_out_cubic(sub_t(sec, 0.0, 3.6));

    let mut current_pos: Vec<Vec<(f32, f32)>> = Vec::with_capacity(LAYERS.len());
    for (li, col) in net_layers.iter().enumerate() {
        let mut cpos = Vec::with_capacity(col.len());
        for (ni, &(tx, ty)) in col.iter().enumerate() {
            let seed = (li as u32 * 31 + ni as u32) * 53 + 7;
            let sx = CX + hash_signed(seed) * 520.0;
            let sy = CY + hash_signed(seed + 1) * 340.0;
            let breath = (time * 1.6 + ni as f32 * 0.7).sin() * 3.0;
            cpos.push((lerp(sx, tx, assemble_p), lerp(sy, ty, assemble_p) + breath));
        }
        current_pos.push(cpos);
    }

    let hud_vis = smoothstep(1.8, 3.2, sec) * (1.0 - smoothstep(15.2, 16.4, sec));
    if hud_vis > 0.01 {
        let layer_names = ["INPUT", "HIDDEN", "HIDDEN", "OUTPUT"];
        let xs = [350.0, 755.0, 1165.0, 1570.0];
        for (idx, &lx) in xs.iter().enumerate() {
            draw_text_centered(
                pixmap,
                layer_names[idx],
                lx,
                148.0,
                11.0,
                3.5,
                1.3,
                CYAN,
                hud_vis * 0.55,
                tf,
            );
        }

        let (phase_label, phase_col) = if sec < 4.0 {
            ("03 // NEURAL NETWORK", CYAN)
        } else if sec < 7.15 {
            ("1. FORWARD GUESS", CYAN)
        } else if sec < 8.4 {
            ("2. ERROR DETECTED (LOSS!)", CORAL)
        } else if sec < 12.3 {
            ("3. BACKPROPAGATE WEIGHTS", AMBER)
        } else {
            ("4. CONVERGED", AMBER)
        };
        draw_text_centered(
            pixmap,
            phase_label,
            CX,
            78.0,
            15.0,
            5.0,
            1.6,
            phase_col,
            hud_vis * 0.85,
            tf,
        );
    }

    let backprop_wave_p = sub_t(sec, 8.2, 12.2);
    let convergence_p = ease_in_out_cubic(sub_t(sec, 11.8, 15.8));

    let edges_vis = smoothstep(1.8, 3.8, sec);
    if edges_vis > 0.01 {
        for li in 0..(LAYERS.len() - 1) {
            let layer_right_to_left = (2 - li) as f32 / 3.0;
            let bp_here =
                smoothstep(layer_right_to_left, layer_right_to_left + 0.35, backprop_wave_p);

            for (i, &p0) in current_pos[li].iter().enumerate() {
                for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                    let seed = (li as u32 * 100 + i as u32 * 13 + j as u32) * 19 + 5;
                    let init_w = 0.25 + hash_f32(seed) * 0.55;
                    let golden = is_golden_edge(li, i, j);

                    let learn_factor = (bp_here * 0.45 + convergence_p * 0.55).clamp(0.0, 1.0);
                    let weight = if golden {
                        lerp(init_w, 1.0, learn_factor)
                    } else {
                        lerp(init_w, 0.03, learn_factor)
                    };

                    if weight < 0.025 {
                        continue;
                    }

                    let mid_x = (p0.0 + p3.0) * 0.5;
                    let p1 = (mid_x, p0.1);
                    let p2 = (mid_x, p3.1);

                    let stroke_w = if golden {
                        lerp(1.1, 4.6, learn_factor)
                    } else {
                        0.7 + weight * 1.4
                    };

                    let alpha = edges_vis
                        * if golden {
                            lerp(0.18, 0.90, learn_factor)
                        } else {
                            weight * 0.22
                        };

                    if golden && convergence_p > 0.15 {
                        draw_gradient_cubic(
                            pixmap,
                            p0,
                            p1,
                            p2,
                            p3,
                            stroke_w,
                            CYAN,
                            AMBER,
                            alpha,
                            true,
                            tf,
                        );
                    } else {
                        let col = lerp_rgb(PURPLE, CYAN, weight * 0.7);
                        draw_cubic_bezier(pixmap, p0, p1, p2, p3, stroke_w, col, alpha, true, tf);
                    }
                }
            }
        }
    }

    // Forward pass (leading to error) with comet trails
    if sec >= 4.0 && sec <= 7.25 {
        let fp = sub_t(sec, 4.0, 7.15);
        let stage_f = fp * 3.0;
        let li = (stage_f.floor() as usize).min(2);
        let local_seg = (stage_f - li as f32).clamp(0.0, 1.0);

        for (i, &p0) in current_pos[li].iter().enumerate() {
            for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                if (i + j) % 2 != 0 && !(li == 2 && j == 3) {
                    continue;
                }
                let mid_x = (p0.0 + p3.0) * 0.5;
                let col = if li == 2 && j == 3 { CORAL } else { CYAN };
                for trail in 0..3 {
                    let tt = (local_seg - trail as f32 * 0.055).max(0.0);
                    let pt = eval_cubic(p0, (mid_x, p0.1), (mid_x, p3.1), p3, tt);
                    let fade = 1.0 - trail as f32 * 0.3;
                    draw_luminous_node(pixmap, pt.0, pt.1, 4.5 * fade, col, 0.85 * fade, tf);
                }
            }
        }
    }

    // Coral error shockwave & anamorphic impact
    if sec >= error_time && sec <= error_time + 1.6 {
        let ep = sub_t(sec, error_time, error_time + 1.6);
        let err_node = current_pos[3][3];
        let r1 = 15.0 + ease_out_expo(ep) * 280.0;
        let r2 = 10.0 + ease_out_expo(sub_t(ep, 0.12, 1.0)) * 190.0;
        let a = (1.0 - ep).powi(2);
        draw_glow_circle(pixmap, err_node.0, err_node.1, 155.0 * a + 20.0, CORAL, a * 0.95, tf);
        draw_ring(pixmap, err_node.0, err_node.1, r1, 4.8 * a + 0.8, CORAL, a, true, tf);
        draw_ring(pixmap, err_node.0, err_node.1, r2, 2.8 * a + 0.5, WHITE, a * 0.75, true, tf);
        draw_anamorphic_flare(
            pixmap,
            err_node.0,
            err_node.1,
            260.0 * a,
            4.5 * a + 1.0,
            CORAL,
            a * 0.85,
            tf,
        );
        draw_star_flare(pixmap, err_node.0, err_node.1, 75.0 * a, CORAL, a, tf);
        draw_text_centered(
            pixmap,
            "WRONG!",
            err_node.0 + 96.0,
            err_node.1,
            13.0,
            3.5,
            1.6,
            CORAL,
            a * 0.95,
            tf,
        );
        draw_screen_overlay(pixmap, CORAL, a * 0.14, true);
    }

    // Backpropagation wave with trailing gradient pulses
    if sec >= 8.2 && sec <= 12.3 {
        let stage_f = backprop_wave_p * 3.0;
        let rev_step = (stage_f.floor() as usize).min(2);
        let li = 2 - rev_step;
        let local_seg = 1.0 - (stage_f - rev_step as f32).clamp(0.0, 1.0);

        for (i, &p0) in current_pos[li].iter().enumerate() {
            for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                if !is_golden_edge(li, i, j) && (i + j) % 3 != 0 {
                    continue;
                }
                let mid_x = (p0.0 + p3.0) * 0.5;
                let col = if is_golden_edge(li, i, j) { AMBER } else { PURPLE };
                for trail in 0..3 {
                    let tt = (local_seg + trail as f32 * 0.055).min(1.0);
                    let pt = eval_cubic(p0, (mid_x, p0.1), (mid_x, p3.1), p3, tt);
                    let fade = 1.0 - trail as f32 * 0.28;
                    draw_luminous_node(pixmap, pt.0, pt.1, 5.2 * fade, col, 0.92 * fade, tf);
                }
            }
        }
    }

    // Convergence timelapse
    if sec >= 12.2 && sec <= 17.2 {
        let tl_t = sec - 12.2;
        let speed_phase = tl_t * 0.85 + tl_t * tl_t * 0.14;
        let cycle_p = speed_phase.fract();
        let stage_f = cycle_p * 3.0;
        let li = (stage_f.floor() as usize).min(2);
        let local_seg = (stage_f - li as f32).clamp(0.0, 1.0);

        for (i, &p0) in current_pos[li].iter().enumerate() {
            for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                if !is_golden_edge(li, i, j) {
                    continue;
                }
                let mid_x = (p0.0 + p3.0) * 0.5;
                for trail in 0..4 {
                    let tt = (local_seg - trail as f32 * 0.06).max(0.0);
                    let pt = eval_cubic(p0, (mid_x, p0.1), (mid_x, p3.1), p3, tt);
                    let fade = 1.0 - trail as f32 * 0.24;
                    let col = lerp_rgb(CYAN, AMBER, convergence_p);
                    draw_luminous_node(pixmap, pt.0, pt.1, 6.5 * fade, col, fade * 0.95, tf);
                }
            }
        }
    }

    for (li, col_nodes) in current_pos.iter().enumerate() {
        for (ni, &(nx, ny)) in col_nodes.iter().enumerate() {
            let is_target = li == 3 && ni == 1;
            let is_err = li == 3 && ni == 3 && sec >= error_time && sec <= error_time + 1.8;

            let mut r = 10.5;
            let mut col = match li {
                0 => CYAN,
                3 => WHITE,
                _ => lerp_rgb(PURPLE, CYAN, 0.5),
            };
            let mut alpha = 0.88;

            if is_target && hud_vis > 0.01 {
                draw_text_centered(
                    pixmap,
                    "TARGET",
                    nx + 94.0,
                    ny,
                    12.0,
                    3.5,
                    1.4,
                    AMBER,
                    hud_vis * (0.45 + 0.5 * convergence_p),
                    tf,
                );
            }

            if is_err {
                col = CORAL;
                r = 15.0;
            } else if is_target && convergence_p > 0.1 {
                col = AMBER;
                r = lerp(10.5, 23.0, convergence_p);
                alpha = 1.0;
                draw_glow_circle(pixmap, nx, ny, 105.0 * convergence_p, AMBER, 0.8 * convergence_p, tf);
                draw_ring(
                    pixmap,
                    nx,
                    ny,
                    34.0 + (time * 3.0).sin().abs() * 14.0,
                    2.5,
                    AMBER,
                    0.65 * convergence_p,
                    true,
                    tf,
                );
                let spin = time * 2.5;
                draw_arc(
                    pixmap,
                    nx,
                    ny,
                    48.0 * convergence_p,
                    spin,
                    spin + PI * 0.65,
                    2.0,
                    WHITE,
                    0.6 * convergence_p,
                    true,
                    tf,
                );
                draw_arc(
                    pixmap,
                    nx,
                    ny,
                    48.0 * convergence_p,
                    spin + PI,
                    spin + PI * 1.65,
                    2.0,
                    CYAN,
                    0.6 * convergence_p,
                    true,
                    tf,
                );
                if final_zoom_p > 0.05 {
                    draw_star_flare(
                        pixmap,
                        nx,
                        ny,
                        55.0 + final_zoom_p * 110.0,
                        AMBER,
                        0.75 * final_zoom_p,
                        tf,
                    );
                    draw_anamorphic_flare(
                        pixmap,
                        nx,
                        ny,
                        180.0 + final_zoom_p * 260.0,
                        3.5,
                        WHITE,
                        0.8 * final_zoom_p,
                        tf,
                    );
                }
            }

            draw_luminous_node(pixmap, nx, ny, r, col, alpha, tf);
            draw_ring(pixmap, nx, ny, r + 5.5, 1.4, col, alpha * 0.45, true, tf);
        }
    }

    let cap_a = smoothstep(1.0, 2.0, sec) * (1.0 - smoothstep(15.6, 16.8, sec));
    draw_scene_caption(pixmap, "ACT III : LEARNING FROM ERROR", cap_a, WHITE);

    draw_vignette(pixmap, 0.48 * (1.0 - final_zoom_p * 0.6));

    let intro = 1.0 - smoothstep(0.0, 0.65, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.85, false);
    }
    let flash = smoothstep(16.9, 17.95, sec);
    if flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, flash), flash, true);
    }
}
