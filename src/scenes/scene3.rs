use crate::becker::*;
use crate::engine::*;
use std::f32::consts::PI;
use tiny_skia::Pixmap;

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
    let sec = local_t * 45.0;

    let err_ts = [22.0f32, 29.0];
    let mut shake = 0.0f32;
    for &et in &err_ts {
        if sec > et && sec < et + 1.0 {
            shake += (-(sec - et) * 5.5).exp() * 14.0;
        }
    }

    let final_zoom = ease_in_cubic(sub_t(sec, 41.5, 45.0));
    let target_node = (1570.0, CY - 520.0 * 0.5 + (1.0 / 3.0) * 520.0);

    let cam = Camera {
        x: lerp(CX, target_node.0, final_zoom),
        y: lerp(CY, target_node.1, final_zoom),
        zoom: lerp(1.0, 5.2, final_zoom),
        rot_deg: 0.0,
    }
    .with_shake(time, shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.3, AB_BOSS, tf);

    // 1) 0..17.5s: Hero Surfing at High Speed Down the 3D Loss Landscape!
    let terr_a = smoothstep(0.0, 1.2, sec) * (1.0 - smoothstep(16.0, 17.5, sec));
    if terr_a > 0.01 {
        let yaw = 0.55 + sec * 0.11;
        let pitch = 0.52;
        let grid = 15usize;
        let span = 260.0;
        let mut pts = vec![vec![(0.0f32, 0.0f32, 0.0f32); grid]; grid];
        for r in 0..grid {
            for c in 0..grid {
                let x = lerp(-span, span, c as f32 / (grid - 1) as f32);
                let z = lerp(-span, span, r as f32 / (grid - 1) as f32);
                let h = loss_surface(x, z);
                let (px, py, _) = project_3d(x, -h, z, yaw, pitch, 900.0, 960.0);
                pts[r][c] = (px, py, h);
            }
        }
        for r in 0..grid {
            for c in 0..grid {
                let p = pts[r][c];
                let col = if p.2 < -75.0 { AB_GOLD } else if p.2 > 35.0 { AB_BOSS } else { AB_AI };
                if c + 1 < grid { draw_line(pixmap, p.0, p.1, pts[r][c + 1].0, pts[r][c + 1].1, 1.4, col, terr_a * 0.45, true, tf); }
                if r + 1 < grid { draw_line(pixmap, p.0, p.1, pts[r + 1][c].0, pts[r + 1][c].1, 1.4, col, terr_a * 0.45, true, tf); }
            }
        }

        // Surfing Hero riding gradient orb down the jagged mountain!
        let roll_p = ease_in_out_cubic(sub_t(sec, 2.0, 15.2));
        let bx = lerp(-200.0, 85.0, roll_p) + (roll_p * PI * 4.0).sin() * 32.0 * (1.0 - roll_p);
        let bz = lerp(-160.0, 60.0, roll_p);
        let bh = loss_surface(bx, bz) + 18.0;
        let ball = project_3d(bx, -bh, bz, yaw, pitch, 900.0, 960.0);
        draw_luminous_node(pixmap, ball.0, ball.1, 13.0, AB_GOLD, terr_a, tf);
        draw_stick_figure(pixmap, ball.0, ball.1 - 42.0, 1.05, AB_HERO, if roll_p > 0.94 { StickPose::Jump } else { StickPose::Surf }, time * 7.0, true, terr_a, tf);
    }

    // 2) 16.5..45.0s: The Neural Gauntlet — Hero Dodgers Errors & Rides Backprop Wave!
    let net_a = smoothstep(16.5, 18.0, sec);
    if net_a > 0.01 {
        let net_layers = layer_positions();
        let learn = (smoothstep(23.0, 27.0, sec) * 0.3 + smoothstep(30.0, 34.0, sec) * 0.3 + smoothstep(36.0, 39.0, sec) * 0.4).clamp(0.0, 1.0);

        for li in 0..(LAYERS.len() - 1) {
            for (i, &p0) in net_layers[li].iter().enumerate() {
                for (j, &p3) in net_layers[li + 1].iter().enumerate() {
                    let golden = is_golden_edge(li, i, j);
                    let w = if golden { lerp(0.4, 1.0, learn) } else { lerp(0.4, 0.03, learn) };
                    if w < 0.025 { continue; }
                    let mx = (p0.0 + p3.0) * 0.5;
                    let sw = if golden { lerp(1.3, 5.0, learn) } else { 0.8 + w };
                    let a = net_a * if golden { lerp(0.25, 0.95, learn) } else { w * 0.22 };
                    if golden && learn > 0.4 {
                        draw_gradient_cubic(pixmap, p0, (mx, p0.1), (mx, p3.1), p3, sw, AB_AI, AB_GOLD, a, true, tf);
                    } else {
                        draw_cubic_bezier(pixmap, p0, (mx, p0.1), (mx, p3.1), p3, sw, AB_PURPLE, a, true, tf);
                    }
                }
            }
        }

        for (idx, &et) in err_ts.iter().enumerate() {
            if sec >= et && sec <= et + 1.6 {
                let en = net_layers[3][if idx == 0 { 3 } else { 0 }];
                draw_explosion(pixmap, en.0, en.1, 280.0, sub_t(sec, et, et + 1.6), AB_BOSS, tf);
                draw_text_centered(pixmap, "LOSS!", en.0 + 90.0, en.1, 15.0, 3.0, 1.8, AB_BOSS, 1.0 - sub_t(sec, et, et + 1.6), tf);
            }
        }

        // Hero surfing along the golden neural path!
        let hero_run = if sec < 29.0 {
            (lerp(350.0, 1420.0, sub_t(sec, 18.0, 22.0)), CY, StickPose::Run, true)
        } else if sec < 35.5 {
            // Knocked backward / riding backprop right-to-left!
            (lerp(1420.0, 520.0, sub_t(sec, 29.5, 34.5)), CY - 40.0, StickPose::Surf, false)
        } else {
            // Racing forward along golden path into target node!
            let p = ease_in_cubic(sub_t(sec, 35.5, 41.5));
            (lerp(520.0, target_node.0, p), lerp(CY - 40.0, target_node.1, p), StickPose::Run, true)
        };
        draw_stick_figure(pixmap, hero_run.0, hero_run.1, 1.15, AB_HERO, hero_run.2, time * 14.0, hero_run.3, 1.0 - final_zoom, tf);

        for (li, col_nodes) in net_layers.iter().enumerate() {
            for (ni, &(nx, ny)) in col_nodes.iter().enumerate() {
                let is_t = li == 3 && ni == 1;
                let col = if is_t && learn > 0.5 { AB_GOLD } else if li == 0 { AB_AI } else { AB_CHALK };
                draw_luminous_node(pixmap, nx, ny, if is_t { lerp(10.0, 22.0, learn) } else { 10.0 }, col, net_a * 0.9, tf);
            }
        }
    }

    draw_vignette(pixmap, 0.45 * (1.0 - final_zoom * 0.6));
    let intro = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, intro, false);
    }
    let flash = smoothstep(42.5, 44.95, sec);
    if flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AB_GOLD, AB_CHALK, flash), flash, true);
    }
}
