use crate::engine::*;
use std::f32::consts::PI;
use tiny_skia::Pixmap;

fn loss_surface(x: f32, y: f32) -> f32 {
    // Rugged 3D loss landscape with a local bump and deep global minimum valley
    let bowl = (x * x + y * y) * 0.0014;
    let ripples = (x * 0.025).sin() * (y * 0.025).cos() * 48.0;
    let pit = -165.0 * (-(((x - 85.0).powi(2) + (y - 60.0).powi(2)) / 6500.0)).exp();
    bowl + ripples + pit - 20.0
}

const LAYERS: [usize; 4] = [5, 7, 7, 4];

fn layer_positions() -> Vec<Vec<(f32, f32)>> {
    let xs = [350.0, 755.0, 1165.0, 1570.0];
    let mut out = Vec::with_capacity(LAYERS.len());
    for (li, &count) in LAYERS.iter().enumerate() {
        let mut col = Vec::with_capacity(count);
        let span = if count == 7 { 650.0 } else { 520.0 };
        for i in 0..count {
            let frac = if count > 1 { i as f32 / (count - 1) as f32 } else { 0.5 };
            col.push((xs[li], CY - span * 0.5 + frac * span));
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
    let sec = local_t * 30.0;

    let error_times = [16.5f32, 20.5];
    let mut shake = 0.0f32;
    for &et in &error_times {
        if sec > et && sec < et + 0.9 {
            shake += (-(sec - et) * 6.0).exp() * 14.0;
        }
    }

    let final_zoom_p = ease_in_cubic(sub_t(sec, 27.6, 30.0));
    let target_node = (1570.0, CY - 520.0 * 0.5 + (1.0 / 3.0) * 520.0);

    let cam = Camera {
        x: lerp(CX, target_node.0, final_zoom_p),
        y: lerp(CY, target_node.1, final_zoom_p),
        zoom: lerp(1.0, 5.2, final_zoom_p),
        rot_deg: 0.0,
    }
    .with_shake(time, shake);

    let tf = cam.to_transform(pixmap.width(), pixmap.height());
    draw_background(pixmap, time, 0.08, tf);
    draw_act_card(pixmap, "ACT III", "GRADIENT DESCENT & GROKKING", sec, CORAL);

    // 1) 2.5..12.8s: 3D Loss Landscape Wireframe Terrain + Rolling Ball into Global Minimum!
    let terrain_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.8, 13.0, sec));
    if terrain_a > 0.01 {
        let yaw = 0.55 + (sec - 2.5) * 0.14;
        let pitch = 0.52;
        let fov = 900.0;
        let cam_dist = 960.0;
        let grid = 15usize;
        let span = 260.0;

        let mut pts = vec![vec![(0.0f32, 0.0f32, 0.0f32); grid]; grid];
        for r in 0..grid {
            for c in 0..grid {
                let x = lerp(-span, span, c as f32 / (grid - 1) as f32);
                let z = lerp(-span, span, r as f32 / (grid - 1) as f32);
                let h = loss_surface(x, z);
                let (px, py, sc) = project_3d(x, -h, z, yaw, pitch, fov, cam_dist);
                pts[r][c] = (px, py, h);
                let _ = sc;
            }
        }

        for r in 0..grid {
            for c in 0..grid {
                let p = pts[r][c];
                let col = if p.2 < -85.0 { AMBER } else if p.2 > 40.0 { CORAL } else { CYAN };
                if c + 1 < grid {
                    draw_line(pixmap, p.0, p.1, pts[r][c + 1].0, pts[r][c + 1].1, 1.3, col, terrain_a * 0.42, true, tf);
                }
                if r + 1 < grid {
                    draw_line(pixmap, p.0, p.1, pts[r + 1][c].0, pts[r + 1][c].1, 1.3, col, terrain_a * 0.42, true, tf);
                }
            }
        }

        // Descending Gradient Ball (rolls from (-180, -140) -> global pit (85, 60))
        let roll_p = ease_in_out_cubic(sub_t(sec, 3.8, 11.2));
        let bx = lerp(-180.0, 85.0, roll_p) + (roll_p * PI * 3.0).sin() * 28.0 * (1.0 - roll_p);
        let bz = lerp(-140.0, 60.0, roll_p);
        let bh = loss_surface(bx, bz) + 14.0;
        let ball = project_3d(bx, -bh, bz, yaw, pitch, fov, cam_dist);
        draw_glow_circle(pixmap, ball.0, ball.1, 65.0, AMBER, terrain_a * 0.8, tf);
        draw_luminous_node(pixmap, ball.0, ball.1, 11.0, AMBER, terrain_a, tf);
        draw_text_centered(pixmap, "GLOBAL MINIMUM", ball.0, ball.1 - 32.0, 12.0, 3.5, 1.4, WHITE, terrain_a * roll_p, tf);
        draw_text_centered(pixmap, "3D LOSS LANDSCAPE : GRADIENT DESCENT", CX, 94.0, 16.0, 5.0, 1.7, CYAN, terrain_a * 0.92, tf);
    }

    // 2) 12.2..30.0s: Rapid Backprop + Grokking Phase Transition + 5.2x Zoom
    let net_a = smoothstep(12.0, 13.4, sec);
    if net_a > 0.01 {
        let net_layers = layer_positions();
        let assemble_p = ease_in_out_cubic(sub_t(sec, 12.0, 14.8));
        let mut current_pos: Vec<Vec<(f32, f32)>> = Vec::with_capacity(LAYERS.len());
        for (li, col) in net_layers.iter().enumerate() {
            let mut cpos = Vec::with_capacity(col.len());
            for (ni, &(tx, ty)) in col.iter().enumerate() {
                let seed = (li as u32 * 31 + ni as u32) * 53 + 7;
                let sx = CX + hash_signed(seed) * 520.0;
                let sy = CY + hash_signed(seed + 1) * 340.0;
                cpos.push((lerp(sx, tx, assemble_p), lerp(sy, ty, assemble_p)));
            }
            current_pos.push(cpos);
        }

        let cycle_learn = smoothstep(17.0, 19.2, sec) * 0.25 + smoothstep(21.0, 23.0, sec) * 0.25;
        let grok_p = ease_out_expo(sub_t(sec, 24.5, 26.8));
        let total_learn = (cycle_learn + grok_p * 0.5).clamp(0.0, 1.0);

        for li in 0..(LAYERS.len() - 1) {
            for (i, &p0) in current_pos[li].iter().enumerate() {
                for (j, &p3) in current_pos[li + 1].iter().enumerate() {
                    let golden = is_golden_edge(li, i, j);
                    let w = if golden { lerp(0.4, 1.0, total_learn) } else { lerp(0.4, 0.03, total_learn) };
                    if w < 0.025 {
                        continue;
                    }
                    let mid_x = (p0.0 + p3.0) * 0.5;
                    let sw = if golden { lerp(1.3, 4.8, total_learn) } else { 0.8 + w * 1.2 };
                    let a = net_a * if golden { lerp(0.25, 0.92, total_learn) } else { w * 0.22 };
                    if golden && grok_p > 0.1 {
                        draw_gradient_cubic(pixmap, p0, (mid_x, p0.1), (mid_x, p3.1), p3, sw, CYAN, AMBER, a, true, tf);
                    } else {
                        draw_cubic_bezier(pixmap, p0, (mid_x, p0.1), (mid_x, p3.1), p3, sw, lerp_rgb(PURPLE, CYAN, w), a, true, tf);
                    }
                }
            }
        }

        // Error shockwaves at 16.5 and 20.5
        for (idx, &et) in error_times.iter().enumerate() {
            if sec >= et && sec <= et + 1.4 {
                let ep = sub_t(sec, et, et + 1.4);
                let err_node = current_pos[3][if idx == 0 { 3 } else { 0 }];
                let a = (1.0 - ep).powi(2);
                draw_glow_circle(pixmap, err_node.0, err_node.1, 150.0 * a + 20.0, CORAL, a * 0.95, tf);
                draw_ring(pixmap, err_node.0, err_node.1, 15.0 + ease_out_expo(ep) * 260.0, 4.5 * a + 0.8, CORAL, a, true, tf);
                draw_text_centered(pixmap, "WRONG!", err_node.0 + 96.0, err_node.1, 13.0, 3.5, 1.6, CORAL, a * 0.95, tf);
            }
        }

        // Grokking Snap at 24.5s
        if sec >= 24.5 && sec <= 28.5 {
            let gp = sub_t(sec, 24.5, 28.5);
            let a = (1.0 - gp).powi(2);
            draw_ring(pixmap, current_pos[3][1].0, current_pos[3][1].1, 20.0 + ease_out_expo(gp) * 1400.0, 5.0 * a + 1.0, AMBER, a * 0.9, true, tf);
        }

        for (li, col_nodes) in current_pos.iter().enumerate() {
            for (ni, &(nx, ny)) in col_nodes.iter().enumerate() {
                let is_target = li == 3 && ni == 1;
                let col = if is_target && grok_p > 0.1 { AMBER } else if li == 0 { CYAN } else { WHITE };
                let r = if is_target { lerp(10.5, 23.0, grok_p) } else { 10.5 };
                if is_target && grok_p > 0.1 {
                    draw_glow_circle(pixmap, nx, ny, 110.0 * grok_p, AMBER, 0.8 * grok_p, tf);
                    if final_zoom_p > 0.05 {
                        draw_star_flare(pixmap, nx, ny, 60.0 + final_zoom_p * 120.0, AMBER, 0.85 * final_zoom_p, tf);
                    }
                }
                draw_luminous_node(pixmap, nx, ny, r, col, net_a * 0.9, tf);
            }
        }

        let hud_a = net_a * (1.0 - smoothstep(27.0, 28.2, sec));
        if hud_a > 0.01 {
            let lbl = if sec < 24.5 { "BACKPROPAGATING WEIGHTS..." } else { "GROKKED! ACCURACY : 99.9%" };
            draw_text_centered(pixmap, lbl, CX, 78.0, 16.0, 5.0, 1.7, if sec < 24.5 { CORAL } else { AMBER }, hud_a * 0.92, tf);
        }
    }

    draw_scene_caption(pixmap, "ACT III : GRADIENT DESCENT & GROKKING", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(27.5, 28.8, sec)), WHITE);
    draw_vignette(pixmap, 0.48 * (1.0 - final_zoom_p * 0.6));

    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
    let flash = smoothstep(28.5, 29.95, sec);
    if flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, flash), flash, true);
    }
}
