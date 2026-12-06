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
    let sec = local_t * 95.0;

    // 3 error impacts at sec = 20.5, 33.0, 44.5 + grokking snap at 68.0
    let error_times = [20.5f32, 33.0, 44.5];
    let mut shake = 0.0f32;
    for &et in &error_times {
        if sec > et && sec < et + 1.1 {
            let dt = sec - et;
            shake += (-dt * 5.5).exp() * 14.0;
        }
    }

    let final_zoom_p = ease_in_cubic(sub_t(sec, 85.0, 95.0));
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
    draw_act_card(pixmap, "ACT III", "LEARNING BY PAIN", sec, CORAL);

    let net_layers = layer_positions();
    let assemble_p = ease_in_out_cubic(sub_t(sec, 4.0, 14.0));

    let mut current_pos: Vec<Vec<(f32, f32)>> = Vec::with_capacity(LAYERS.len());
    for (li, col) in net_layers.iter().enumerate() {
        let mut cpos = Vec::with_capacity(col.len());
        for (ni, &(tx, ty)) in col.iter().enumerate() {
            let seed = (li as u32 * 31 + ni as u32) * 53 + 7;
            let sx = CX + hash_signed(seed) * 520.0;
            let sy = CY + hash_signed(seed + 1) * 340.0;
            let breath = (time * 1.4 + ni as f32 * 0.7).sin() * 3.0;
            cpos.push((lerp(sx, tx, assemble_p), lerp(sy, ty, assemble_p) + breath));
        }
        current_pos.push(cpos);
    }

    // Learning progress across cycles -> sudden Grokking jump at sec = 68.0
    let cycle_learn = smoothstep(22.0, 28.0, sec) * 0.16
        + smoothstep(34.0, 40.0, sec) * 0.18
        + smoothstep(45.5, 51.5, sec) * 0.20;
    let grok_p = ease_out_expo(sub_t(sec, 68.0, 74.0));
    let total_learn = (cycle_learn + grok_p * 0.46).clamp(0.0, 1.0);

    // HUD: Layer names + live phase + Accuracy / Loss bar
    let hud_vis = smoothstep(8.0, 12.0, sec) * (1.0 - smoothstep(83.5, 86.0, sec));
    if hud_vis > 0.01 {
        let layer_names = ["INPUT", "HIDDEN", "HIDDEN", "OUTPUT"];
        let xs = [350.0, 755.0, 1165.0, 1570.0];
        for (idx, &lx) in xs.iter().enumerate() {
            draw_text_centered(pixmap, layer_names[idx], lx, 142.0, 11.0, 3.5, 1.3, CYAN, hud_vis * 0.55, tf);
        }

        let (phase_label, phase_col) = if sec < 15.0 {
            ("03 // NEURAL NETWORK", CYAN)
        } else if (sec >= 20.5 && sec < 22.4) || (sec >= 33.0 && sec < 34.4) || (sec >= 44.5 && sec < 45.8) {
            ("ERROR DETECTED (LOSS!)", CORAL)
        } else if sec < 52.0 {
            ("TRIAL -> ERROR -> BACKPROP", AMBER)
        } else if sec < 68.0 {
            ("BILLIONS OF ITERATIONS...", PURPLE)
        } else {
            ("GROKKING : RULE DISCOVERED!", AMBER)
        };
        draw_text_centered(pixmap, phase_label, CX - 120.0, 74.0, 15.0, 4.5, 1.6, phase_col, hud_vis * 0.88, tf);

        // Live Accuracy Bar (top right)
        let acc = (0.08 + cycle_learn * 0.55 + grok_p * 0.589).clamp(0.0, 0.999);
        let acc_pct = (acc * 100.0).round() as u32;
        let bar_x = 1480.0;
        let bar_y = 64.0;
        let bar_w = 240.0;
        let bar_col = if grok_p > 0.2 { AMBER } else { CYAN };
        draw_rounded_rect(pixmap, bar_x, bar_y, bar_w, 16.0, 8.0, BG_MID, hud_vis * 0.75, false, tf);
        draw_rounded_rect(pixmap, bar_x, bar_y, bar_w * acc, 16.0, 8.0, bar_col, hud_vis * 0.9, true, tf);
        stroke_rounded_rect(pixmap, bar_x, bar_y, bar_w, 16.0, 8.0, 1.5, WHITE, hud_vis * 0.6, true, tf);
        let acc_str = if grok_p > 0.5 {
            "ACC: 99.9%".to_string()
        } else {
            format!("ACC: {acc_pct}%")
        };
        draw_text_centered(pixmap, &acc_str, bar_x + bar_w * 0.5, bar_y + 34.0, 12.0, 3.5, 1.4, bar_col, hud_vis * 0.9, tf);
    }

    // Active backprop wave helper across the 3 cycles
    let active_bp = if sec >= 22.0 && sec <= 28.5 {
        Some(sub_t(sec, 22.0, 28.0))
    } else if sec >= 34.0 && sec <= 40.5 {
        Some(sub_t(sec, 34.0, 40.0))
    } else if sec >= 45.5 && sec <= 51.5 {
        Some(sub_t(sec, 45.5, 51.0))
    } else {
        None
    };

    let edges_vis = smoothstep(8.0, 13.5, sec);
    if edges_vis > 0.01 {
        for li in 0..(LAYERS.len() - 1) {
            for (i, &p0) in current_pos[li].iter().enumerate() {
                for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                    let seed = (li as u32 * 100 + i as u32 * 13 + j as u32) * 19 + 5;
                    let init_w = 0.25 + hash_f32(seed) * 0.55;
                    let golden = is_golden_edge(li, i, j);

                    let weight = if golden {
                        lerp(init_w, 1.0, total_learn)
                    } else {
                        lerp(init_w, 0.025, total_learn)
                    };
                    if weight < 0.022 {
                        continue;
                    }

                    let mid_x = (p0.0 + p3.0) * 0.5;
                    let p1 = (mid_x, p0.1);
                    let p2 = (mid_x, p3.1);

                    let stroke_w = if golden {
                        lerp(1.1, 4.8, total_learn)
                    } else {
                        0.7 + weight * 1.4
                    };

                    let alpha = edges_vis
                        * if golden {
                            lerp(0.18, 0.92, total_learn)
                        } else {
                            weight * 0.22
                        };

                    if golden && grok_p > 0.1 {
                        draw_gradient_cubic(pixmap, p0, p1, p2, p3, stroke_w, CYAN, AMBER, alpha, true, tf);
                    } else {
                        let col = lerp_rgb(PURPLE, CYAN, weight * 0.7);
                        draw_cubic_bezier(pixmap, p0, p1, p2, p3, stroke_w, col, alpha, true, tf);
                    }
                }
            }
        }
    }

    // 3 Forward passes leading to errors
    let active_fp = if sec >= 15.0 && sec <= 20.6 {
        Some((sub_t(sec, 15.0, 20.5), 3usize))
    } else if sec >= 29.0 && sec <= 33.1 {
        Some((sub_t(sec, 29.0, 33.0), 0usize))
    } else if sec >= 41.0 && sec <= 44.6 {
        Some((sub_t(sec, 41.0, 44.5), 2usize))
    } else {
        None
    };

    if let Some((fp, err_row)) = active_fp {
        let stage_f = fp * 3.0;
        let li = (stage_f.floor() as usize).min(2);
        let local_seg = (stage_f - li as f32).clamp(0.0, 1.0);

        for (i, &p0) in current_pos[li].iter().enumerate() {
            for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                if (i + j) % 2 != 0 && !(li == 2 && j == err_row) {
                    continue;
                }
                let mid_x = (p0.0 + p3.0) * 0.5;
                let col = if li == 2 && j == err_row { CORAL } else { CYAN };
                for trail in 0..3 {
                    let tt = (local_seg - trail as f32 * 0.055).max(0.0);
                    let pt = eval_cubic(p0, (mid_x, p0.1), (mid_x, p3.1), p3, tt);
                    let fade = 1.0 - trail as f32 * 0.3;
                    draw_luminous_node(pixmap, pt.0, pt.1, 4.5 * fade, col, 0.85 * fade, tf);
                }
            }
        }
    }

    // Error shockwaves for the 3 failure impacts
    let err_rows = [3usize, 0, 2];
    for (idx, &et) in error_times.iter().enumerate() {
        if sec >= et && sec <= et + 1.8 {
            let ep = sub_t(sec, et, et + 1.8);
            let err_node = current_pos[3][err_rows[idx]];
            let r1 = 15.0 + ease_out_expo(ep) * 280.0;
            let r2 = 10.0 + ease_out_expo(sub_t(ep, 0.12, 1.0)) * 190.0;
            let a = (1.0 - ep).powi(2);
            draw_glow_circle(pixmap, err_node.0, err_node.1, 155.0 * a + 20.0, CORAL, a * 0.95, tf);
            draw_ring(pixmap, err_node.0, err_node.1, r1, 4.8 * a + 0.8, CORAL, a, true, tf);
            draw_ring(pixmap, err_node.0, err_node.1, r2, 2.8 * a + 0.5, WHITE, a * 0.75, true, tf);
            draw_anamorphic_flare(pixmap, err_node.0, err_node.1, 260.0 * a, 4.5 * a + 1.0, CORAL, a * 0.85, tf);
            draw_star_flare(pixmap, err_node.0, err_node.1, 75.0 * a, CORAL, a, tf);
            draw_text_centered(pixmap, "WRONG!", err_node.0 + 96.0, err_node.1, 13.0, 3.5, 1.6, CORAL, a * 0.95, tf);
            draw_screen_overlay(pixmap, CORAL, a * 0.13, true);
        }
    }

    // Backpropagation wave pulses
    if let Some(bp_p) = active_bp {
        let stage_f = bp_p * 3.0;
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

    // Plateau Timelapse (52..68s) -> Grokking Phase Transition (68..91s)
    if sec >= 52.0 && sec <= 91.0 {
        let tl_t = sec - 52.0;
        let speed_phase = tl_t * 0.9 + tl_t * tl_t * 0.035;
        let cycle_p = speed_phase.fract();
        let stage_f = cycle_p * 3.0;
        let li = (stage_f.floor() as usize).min(2);
        let local_seg = (stage_f - li as f32).clamp(0.0, 1.0);

        for (i, &p0) in current_pos[li].iter().enumerate() {
            for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                let golden = is_golden_edge(li, i, j);
                if grok_p > 0.25 && !golden {
                    continue;
                }
                if !golden && (i + j) % 4 != 0 {
                    continue;
                }
                let mid_x = (p0.0 + p3.0) * 0.5;
                for trail in 0..4 {
                    let tt = (local_seg - trail as f32 * 0.06).max(0.0);
                    let pt = eval_cubic(p0, (mid_x, p0.1), (mid_x, p3.1), p3, tt);
                    let fade = 1.0 - trail as f32 * 0.24;
                    let col = if golden {
                        lerp_rgb(CYAN, AMBER, grok_p)
                    } else {
                        PURPLE
                    };
                    draw_luminous_node(pixmap, pt.0, pt.1, 6.2 * fade, col, fade * 0.92, tf);
                }
            }
        }
    }

    // Grokking Snap Shockwave (68.0..71.5s)
    if sec >= 68.0 && sec <= 71.5 {
        let gp = sub_t(sec, 68.0, 71.5);
        let a = (1.0 - gp).powi(2);
        let tn = current_pos[3][1];
        draw_ring(pixmap, tn.0, tn.1, 20.0 + ease_out_expo(gp) * 1450.0, 5.0 * a + 1.0, AMBER, a * 0.85, true, tf);
        draw_anamorphic_flare(pixmap, CX, CY, 1100.0 * a, 6.0 * a, WHITE, a * 0.7, tf);
    }

    for (li, col_nodes) in current_pos.iter().enumerate() {
        for (ni, &(nx, ny)) in col_nodes.iter().enumerate() {
            let is_target = li == 3 && ni == 1;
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
                    hud_vis * (0.45 + 0.55 * grok_p),
                    tf,
                );
            }

            if is_target && grok_p > 0.05 {
                col = AMBER;
                r = lerp(10.5, 24.0, grok_p);
                alpha = 1.0;
                draw_glow_circle(pixmap, nx, ny, 115.0 * grok_p, AMBER, 0.82 * grok_p, tf);
                draw_ring(pixmap, nx, ny, 36.0 + (time * 3.0).sin().abs() * 14.0, 2.5, AMBER, 0.65 * grok_p, true, tf);
                let spin = time * 2.5;
                draw_arc(pixmap, nx, ny, 50.0 * grok_p, spin, spin + PI * 0.65, 2.0, WHITE, 0.65 * grok_p, true, tf);
                draw_arc(pixmap, nx, ny, 50.0 * grok_p, spin + PI, spin + PI * 1.65, 2.0, CYAN, 0.65 * grok_p, true, tf);
                if final_zoom_p > 0.05 {
                    draw_star_flare(pixmap, nx, ny, 55.0 + final_zoom_p * 120.0, AMBER, 0.8 * final_zoom_p, tf);
                    draw_anamorphic_flare(pixmap, nx, ny, 180.0 + final_zoom_p * 280.0, 3.8, WHITE, 0.85 * final_zoom_p, tf);
                }
            }

            draw_luminous_node(pixmap, nx, ny, r, col, alpha, tf);
            draw_ring(pixmap, nx, ny, r + 5.5, 1.4, col, alpha * 0.45, true, tf);
        }
    }

    let cap_a = smoothstep(4.5, 6.0, sec) * (1.0 - smoothstep(84.0, 86.0, sec));
    draw_scene_caption(pixmap, "ACT III : LEARNING BY PAIN", cap_a, WHITE);

    draw_vignette(pixmap, 0.48 * (1.0 - final_zoom_p * 0.6));

    let intro = 1.0 - smoothstep(0.0, 0.9, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let flash = smoothstep(90.5, 94.8, sec);
    if flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, flash), flash, true);
    }
}
