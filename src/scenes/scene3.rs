use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::PI;
use tiny_skia::{Pixmap, Transform};

fn loss_surface(x: f32, y: f32) -> f32 {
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

    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_DUSK, KZ_SKY_TOP, time, 0.7, tf);
    draw_act_card(pixmap, "ACT III", "TRILLIONS OF MISTAKES", sec, KZ_CORAL);

    // 1) 2.5..12.8s: Layered Kurzgesagt Mountain Range (Loss Landscape) + Bouncing Orb!
    let terrain_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.8, 12.8, sec));
    if terrain_a > 0.01 {
        let yaw = 0.55 + (sec - 2.5) * 0.12;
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
                let (px, py, _) = project_3d(x, -h, z, yaw, pitch, fov, cam_dist);
                pts[r][c] = (px, py, h);
            }
        }

        // Solid cel-shaded mountain strips back-to-front!
        for r in 0..(grid - 1) {
            for c in 0..(grid - 1) {
                let p00 = pts[r][c];
                let p10 = pts[r][c + 1];
                let p11 = pts[r + 1][c + 1];
                let p01 = pts[r + 1][c];
                let avg_h = (p00.2 + p10.2 + p11.2 + p01.2) * 0.25;
                let tile_col = if avg_h < -75.0 {
                    KZ_GOLD
                } else if avg_h > 35.0 {
                    KZ_CORAL
                } else {
                    KZ_VIOLET
                };
                fill_poly(
                    pixmap,
                    &[(p00.0, p00.1), (p10.0, p10.1), (p11.0, p11.1), (p01.0, p01.1)],
                    tile_col,
                    terrain_a * 0.32,
                    tf,
                );
                draw_line(pixmap, p00.0, p00.1, p10.0, p10.1, 1.8, KZ_CREAM, terrain_a * 0.45, false, tf);
                draw_line(pixmap, p00.0, p00.1, p01.0, p01.1, 1.8, KZ_CREAM, terrain_a * 0.45, false, tf);
            }
        }

        // Rolling glowing ball + Hero surfing down the 3D Loss Landscape!
        let roll_p = ease_in_out_cubic(sub_t(sec, 3.8, 11.2));
        let bx = lerp(-180.0, 85.0, roll_p) + (roll_p * PI * 3.0).sin() * 28.0 * (1.0 - roll_p);
        let bz = lerp(-140.0, 60.0, roll_p);
        let bh = loss_surface(bx, bz) + 18.0;
        let ball = project_3d(bx, -bh, bz, yaw, pitch, fov, cam_dist);
        draw_glow_circle(pixmap, ball.0, ball.1, 70.0, KZ_GOLD, terrain_a * 0.65, tf);
        draw_solid_circle(pixmap, ball.0, ball.1, 18.0, KZ_GOLD, terrain_a, false, tf);
        draw_solid_circle(pixmap, ball.0 - 5.0, ball.1 - 5.0, 6.0, KZ_CREAM, terrain_a, false, tf);
        draw_ab_hero(pixmap, ball.0, ball.1 - 44.0, 0.95, KZ_ORANGE, if roll_p > 0.94 { HeroPose::Jump } else { HeroPose::Surf }, time * 6.0, true, terrain_a, tf);

        draw_text_centered(pixmap, "FINDING THE VALLEY OF TRUTH", CX, 96.0, 18.0, 5.5, 2.0, KZ_GOLD, terrain_a, tf);
    }

    // 2) 12.2..30.0s: Solid Flat-Vector Neural Network + Error Bursts + Golden Convergence
    let net_a = smoothstep(12.2, 13.4, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if net_a > 0.01 {
        let net_layers = layer_positions();
        let cycle_learn = smoothstep(17.0, 19.2, sec) * 0.25 + smoothstep(21.0, 23.0, sec) * 0.25;
        let grok_p = ease_out_expo(sub_t(sec, 24.5, 26.8));
        let total_learn = (cycle_learn + grok_p * 0.5).clamp(0.0, 1.0);

        for li in 0..(LAYERS.len() - 1) {
            for (i, &p0) in net_layers[li].iter().enumerate() {
                for (j, &p3) in net_layers[li + 1].iter().enumerate() {
                    let golden = is_golden_edge(li, i, j);
                    let w = if golden { lerp(0.45, 1.0, total_learn) } else { lerp(0.45, 0.06, total_learn) };
                    let mid_x = (p0.0 + p3.0) * 0.5;
                    let sw = if golden { lerp(2.0, 7.5, total_learn) } else { 1.5 };
                    let col = if golden && grok_p > 0.1 { KZ_GOLD } else if golden { KZ_TEAL } else { KZ_VIOLET };
                    let a = net_a * if golden { lerp(0.4, 0.95, total_learn) } else { w * 0.3 };
                    draw_cubic_bezier(pixmap, p0, (mid_x, p0.1), (mid_x, p3.1), p3, sw, col, a, false, tf);
                }
            }
        }

        for (idx, &et) in error_times.iter().enumerate() {
            if sec >= et && sec <= et + 1.4 {
                let ep = sub_t(sec, et, et + 1.4);
                let err_node = net_layers[3][if idx == 0 { 3 } else { 0 }];
                let a = (1.0 - ep).powi(2);
                draw_ring(pixmap, err_node.0, err_node.1, 22.0 + ease_out_expo(ep) * 240.0, 8.0 * a + 2.0, KZ_CORAL, a, false, tf);
                draw_text_centered(pixmap, "OOPS!", err_node.0 + 98.0, err_node.1, 16.0, 3.5, 2.0, KZ_CORAL, a, tf);
            }
        }

        for (li, col_nodes) in net_layers.iter().enumerate() {
            for (ni, &(nx, ny)) in col_nodes.iter().enumerate() {
                let is_target = li == 3 && ni == 1;
                let col = if is_target && grok_p > 0.1 { KZ_GOLD } else if li == 0 { KZ_TEAL } else { KZ_CREAM };
                let r = if is_target { lerp(16.0, 30.0, grok_p) } else { 16.0 };
                draw_solid_circle(pixmap, nx, ny, r + 4.0, KZ_NAVY, net_a, false, tf);
                draw_solid_circle(pixmap, nx, ny, r, col, net_a, false, tf);
            }
        }

        let lbl = if sec < 24.5 { "ADJUSTING BILLIONS OF WEIGHTS" } else { "AHA! ACCURACY : 99.9%" };
        draw_text_centered(pixmap, lbl, CX, 78.0, 18.0, 5.0, 2.0, if sec < 24.5 { KZ_CORAL } else { KZ_GOLD }, net_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_GOLD);
    let _ = Transform::identity();
}
