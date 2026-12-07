use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::Pixmap;

fn draw_fractal_branch(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    len: f32,
    angle: f32,
    depth: u32,
    grow: f32,
    alpha: f32,
    tf: tiny_skia::Transform,
) {
    if depth == 0 || grow <= 0.02 {
        return;
    }
    let seg_grow = (grow * 2.0).clamp(0.0, 1.0);
    let x2 = x + angle.cos() * len * seg_grow;
    let y2 = y + angle.sin() * len * seg_grow;
    let col = if depth <= 2 { AB_MINT } else { AB_AI };
    draw_line(pixmap, x, y, x2, y2, (depth as f32) * 0.9, col, alpha * 0.88, true, tf);
    if grow > 0.35 {
        let ng = (grow - 0.25) / 0.75;
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle - 0.46, depth - 1, ng, alpha, tf);
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle + 0.46, depth - 1, ng, alpha, tf);
    }
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.3, AB_MINT, tf);

    if sec < 2.5 {
        draw_explosion(pixmap, CX, CY, 680.0, sub_t(sec, 0.0, 2.5), AB_AI, tf);
    }

    // 1) 1.5..17.5s: Hero Swings Sigma Staff -> Denoises Static Chaos into Sacred Geometry Mandala!
    if sec >= 1.5 && sec < 18.0 {
        let da = smoothstep(1.5, 2.8, sec) * (1.0 - smoothstep(16.2, 17.8, sec));
        let denoise = ease_in_out_cubic(sub_t(sec, 3.0, 14.5));
        let count = 200usize;
        for i in 0..count {
            let fi = i as f32;
            let s = i as u32 * 67 + 19;
            let nx = CX + hash_signed(s) * 620.0 + (time * 18.0 + fi).sin() * 16.0 * (1.0 - denoise);
            let ny = CY + hash_signed(s + 1) * 340.0 + (time * 22.0 + fi).cos() * 16.0 * (1.0 - denoise);

            let theta = (fi / count as f32) * TAU * 2.0 + time * 0.15;
            let petal_r = (95.0 + (i % 3) as f32 * 75.0) * (0.45 + 0.55 * (theta * 4.0).cos().abs());
            let tx = CX + theta.cos() * petal_r;
            let ty = CY + theta.sin() * petal_r;

            let col = lerp_rgb(AB_CHALK, match i % 3 { 0 => AB_AI, 1 => AB_GOLD, _ => AB_PURPLE }, denoise);
            draw_luminous_node(pixmap, lerp(nx, tx, denoise), lerp(ny, ty, denoise), lerp(2.2, 4.4, denoise), col, da * 0.9, tf);
        }

        // Hero floating & sweeping the Sigma Staff!
        let swing_p = ((sec - 2.0) * 0.45).fract();
        let hx = CX - 290.0 + (time * 1.4).sin() * 35.0;
        let hy = CY + 40.0 + (time * 1.8).cos() * 25.0;
        draw_stick_figure(pixmap, hx, hy, 1.3, AB_HERO, StickPose::Attack, swing_p, true, da, tf);
        draw_text_centered(pixmap, "E", hx + 55.0, hy - 42.0, 22.0, 2.0, 2.2, AB_GOLD, da, tf);
    }

    // 2) 16.5..31.5s: Recursive Fractal Tree Erupts Beneath Hero's Feet!
    if sec >= 16.5 && sec < 32.0 {
        let ta = smoothstep(16.5, 17.8, sec) * (1.0 - smoothstep(30.0, 31.8, sec));
        let grow = ease_out_cubic(sub_t(sec, 17.5, 27.5));
        draw_line(pixmap, 240.0, 820.0, VIRTUAL_W - 240.0, 820.0, 2.5, AB_CHALK, ta * 0.45, true, tf);
        draw_fractal_branch(pixmap, CX, 820.0, 175.0, -FRAC_PI_2, 6, grow, ta, tf);

        // Hero riding upward on the growing central trunk/canopy!
        let lift_y = lerp(775.0, 310.0, grow);
        let jump_off = if sec > 28.0 { ((sec - 28.0) / 2.0 * std::f32::consts::PI).sin() * 140.0 } else { 0.0 };
        draw_stick_figure(pixmap, CX, lift_y - jump_off, 1.2, AB_HERO, if sec > 27.5 { StickPose::Jump } else { StickPose::Idle }, time * 6.0, true, ta, tf);
    }

    // 3) 30.5..45.0s: Zero-G Orbital Trefoil Protein Knot & Slingshot!
    if sec >= 30.5 {
        let pa = smoothstep(30.5, 32.0, sec) * (1.0 - smoothstep(43.5, 45.0, sec));
        let fold_p = ease_in_out_cubic(sub_t(sec, 31.5, 39.5));
        let yaw = time * 0.55;
        let pitch = 0.35;
        let nodes = 42usize;
        let mut pts = Vec::with_capacity(nodes);

        for i in 0..nodes {
            let u = i as f32 / (nodes - 1) as f32;
            let t_ang = u * TAU * 2.5;
            let x = lerp(lerp(-420.0, 420.0, u), (t_ang.sin() + 2.0 * (2.0 * t_ang).sin()) * 92.0, fold_p);
            let y = lerp((u * 12.0 + time * 2.0).sin() * 35.0, (t_ang.cos() - 2.0 * (2.0 * t_ang).cos()) * 92.0, fold_p);
            let z = lerp(0.0, -(3.0 * t_ang).sin() * 120.0, fold_p);
            let (px, py, sc) = project_3d(x, y, z, yaw, pitch, 920.0, 960.0);
            let col = match i % 3 { 0 => AB_AI, 1 => AB_GOLD, _ => AB_PURPLE };
            pts.push((px, py, sc, col));
        }

        for i in 0..(nodes - 1) {
            draw_line(pixmap, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, 3.0, AB_CHALK, pa * 0.65, true, tf);
        }
        for &(px, py, sc, col) in &pts {
            draw_luminous_node(pixmap, px, py, 5.5 * sc, col, pa * 0.95, tf);
        }

        // Hero orbiting & weaving the trefoil knot!
        let orb_idx = (((time * 12.0) as usize) % nodes).min(nodes - 1);
        let hp = pts[orb_idx];
        draw_stick_figure(pixmap, hp.0, hp.1 - 36.0, 1.0, AB_HERO, StickPose::Float, time * 8.0, true, pa, tf);
    }

    draw_vignette(pixmap, 0.45);
    let intro = 1.0 - smoothstep(0.0, 0.7, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AB_AI, AB_CHALK, intro), intro, true);
    }
    let outro = smoothstep(43.6, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, outro, false);
    }
}
