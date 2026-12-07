use crate::engine::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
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
    let col = if depth <= 2 { AMBER } else { CYAN };
    draw_line(pixmap, x, y, x2, y2, (depth as f32) * 0.85, col, alpha * 0.85, true, tf);
    if depth == 1 && seg_grow > 0.7 {
        draw_luminous_node(pixmap, x2, y2, 3.0, WHITE, alpha * 0.85, tf);
    }
    if grow > 0.35 {
        let next_grow = (grow - 0.25) / 0.75;
        let spread = 0.46;
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle - spread, depth - 1, next_grow, alpha, tf);
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle + spread, depth - 1, next_grow, alpha, tf);
    }
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.08, tf);
    draw_act_card(pixmap, "ACT V", "DIFFUSION, CODE & DISCOVERY", sec, CYAN);

    // Burst catch from Scene 4
    let burst_p = ease_out_expo(sub_t(sec, 0.0, 2.2));
    let burst_fade = 1.0 - smoothstep(1.0, 2.6, sec);
    if burst_fade > 0.01 {
        draw_glow_circle(pixmap, CX, CY, 220.0 + burst_p * 520.0, WHITE, burst_fade * 0.6, tf);
        draw_ring(pixmap, CX, CY, 60.0 + burst_p * 740.0, 5.5 * burst_fade, CYAN, burst_fade, true, tf);
    }

    // 1) 2.5..12.8s: Reverse Diffusion (Pure Static Noise -> Crystal Lotus Mandala!)
    let diff_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.6, 12.8, sec));
    if diff_a > 0.01 {
        let denoise = ease_in_out_cubic(sub_t(sec, 3.4, 10.6));
        let count = 210usize;
        for i in 0..count {
            let fi = i as f32;
            let s = i as u32 * 67 + 19;
            // Random static noise coordinates
            let nx = CX + hash_signed(s) * 580.0 + (time * 18.0 + fi).sin() * 14.0 * (1.0 - denoise);
            let ny = CY + hash_signed(s + 1) * 340.0 + (time * 22.0 + fi).cos() * 14.0 * (1.0 - denoise);

            // Target Crystal Lotus geometry (8-petal rose curve r = cos(4*theta))
            let theta = (fi / count as f32) * TAU * 2.0 + time * 0.15;
            let layer = (i % 3) as f32;
            let petal_r = (90.0 + layer * 75.0) * (0.45 + 0.55 * (theta * 4.0).cos().abs());
            let tx = CX + theta.cos() * petal_r;
            let ty = CY + theta.sin() * petal_r;

            let px = lerp(nx, tx, denoise);
            let py = lerp(ny, ty, denoise);
            let col = lerp_rgb(WHITE, match i % 3 { 0 => CYAN, 1 => PURPLE, _ => AMBER }, denoise);
            draw_luminous_node(pixmap, px, py, lerp(2.2, 4.4, denoise), col, diff_a * 0.9, tf);
        }

        if denoise > 0.45 {
            draw_glow_circle(pixmap, CX, CY, 140.0 * denoise, CYAN, diff_a * 0.35 * denoise, tf);
        }
        let step_num = (denoise * 100.0).round() as u32;
        draw_text_centered(
            pixmap,
            &format!("DIFFUSION : NOISE -> ART (STEP {step_num})"),
            CX,
            96.0,
            16.0,
            4.5,
            1.7,
            CYAN,
            diff_a * 0.94,
            tf,
        );
    }

    // 2) 12.0..20.8s: Dual Discovery (Recursive Fractal Code Tree on Left + N-Body Physics on Right)
    let dual_a = smoothstep(12.0, 13.2, sec) * (1.0 - smoothstep(19.6, 20.8, sec));
    if dual_a > 0.01 {
        let grow = ease_out_cubic(sub_t(sec, 12.6, 17.5));
        // Left: Fractal Tree (CODE)
        draw_hud_brackets(pixmap, 180.0, 170.0, 700.0, 740.0, 26.0, 1.8, CYAN, dual_a * 0.45, tf);
        draw_fractal_branch(pixmap, 530.0, 810.0, 165.0, -FRAC_PI_2, 6, grow, dual_a, tf);
        draw_text_centered(pixmap, "RECURSIVE CODE", 530.0, 128.0, 15.0, 4.5, 1.6, CYAN, dual_a * 0.9, tf);

        // Right: 3-Body Orbital Simulation (PHYSICS)
        let ox = 1390.0;
        let oy = CY;
        draw_hud_brackets(pixmap, 1040.0, 170.0, 700.0, 740.0, 26.0, 1.8, AMBER, dual_a * 0.45, tf);
        draw_glow_circle(pixmap, ox, oy, 110.0, AMBER, dual_a * 0.45, tf);
        draw_luminous_node(pixmap, ox, oy, 18.0, AMBER, dual_a, tf);

        for p_idx in 0..3 {
            let fp = p_idx as f32;
            let r_orb = 110.0 + fp * 78.0;
            let spd = 1.6 - fp * 0.35;
            let a = time * spd + fp * 2.1;
            let col = match p_idx { 0 => CYAN, 1 => WHITE, _ => PURPLE };
            draw_ring(pixmap, ox, oy, r_orb, 1.2, col, dual_a * 0.3, true, tf);
            for t_seg in 0..8 {
                let ta = a - t_seg as f32 * 0.08;
                let fade = 1.0 - t_seg as f32 * 0.11;
                draw_luminous_node(pixmap, ox + ta.cos() * r_orb, oy + ta.sin() * r_orb * 0.75, 6.0 * fade, col, dual_a * fade, tf);
            }
        }
        draw_text_centered(pixmap, "ORBITAL PHYSICS", ox, 128.0, 15.0, 4.5, 1.6, AMBER, dual_a * 0.9, tf);
    }

    // 3) 20.0..30.0s: AlphaFold-Style 3D Protein Folding (Linear Chain -> Folded 3D Helix)
    let prot_a = smoothstep(20.0, 21.2, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if prot_a > 0.01 {
        let fold_p = ease_in_out_cubic(sub_t(sec, 21.5, 27.2));
        let yaw = time * 0.55;
        let pitch = 0.35 + (time * 0.4).sin() * 0.15;
        let nodes = 44usize;
        let mut pts = Vec::with_capacity(nodes);

        for i in 0..nodes {
            let u = i as f32 / (nodes - 1) as f32;
            // Linear unfolded chain
            let lx = lerp(-420.0, 420.0, u);
            let ly = (u * 12.0 + time * 2.0).sin() * 35.0;
            let lz = 0.0;

            // Folded 3D trefoil/helical protein structure
            let t_ang = u * TAU * 2.5;
            let fx = (t_ang.sin() + 2.0 * (2.0 * t_ang).sin()) * 88.0;
            let fy = (t_ang.cos() - 2.0 * (2.0 * t_ang).cos()) * 88.0;
            let fz = -(3.0 * t_ang).sin() * 115.0;

            let x = lerp(lx, fx, fold_p);
            let y = lerp(ly, fy, fold_p);
            let z = lerp(lz, fz, fold_p);
            let (px, py, sc) = project_3d(x, y, z, yaw, pitch, 920.0, 960.0);
            let col = match i % 3 { 0 => CYAN, 1 => AMBER, _ => PURPLE };
            pts.push((px, py, sc, col));
        }

        for i in 0..(nodes - 1) {
            draw_line(pixmap, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, 3.0, WHITE, prot_a * 0.65, true, tf);
        }
        // Hydrogen-bond cross-links snapping into place when folded
        if fold_p > 0.65 {
            let bond_a = (fold_p - 0.65) / 0.35 * prot_a * 0.45;
            for i in 0..nodes {
                let partner = (i + 15) % nodes;
                draw_line(pixmap, pts[i].0, pts[i].1, pts[partner].0, pts[partner].1, 1.2, CYAN, bond_a, true, tf);
            }
        }
        for &(px, py, sc, col) in &pts {
            draw_bokeh_node(pixmap, px, py, 6.2 * sc, sc, col, prot_a * 0.95, tf);
        }

        draw_text_centered(pixmap, "ALPHAFOLD : 3D PROTEIN FOLDING", CX, 96.0, 16.0, 5.0, 1.7, PURPLE, prot_a * 0.94, tf);
    }

    draw_scene_caption(pixmap, "ACT V : DIFFUSION, CODE & DISCOVERY", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.45);

    let intro_flash = 1.0 - smoothstep(0.0, 0.7, sec);
    if intro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(CYAN, WHITE, intro_flash), intro_flash, true);
    }
    let outro = smoothstep(28.8, 30.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, outro * 0.9, false);
    }
}
