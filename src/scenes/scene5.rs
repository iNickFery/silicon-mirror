use crate::engine::*;
use crate::kurzgesagt::*;
use std::f32::consts::{FRAC_PI_2, TAU};
use tiny_skia::{Pixmap, Transform};

fn draw_fractal_branch(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    len: f32,
    angle: f32,
    depth: u32,
    grow: f32,
    alpha: f32,
    tf: Transform,
) {
    if depth == 0 || grow <= 0.02 {
        return;
    }
    let seg_grow = (grow * 2.0).clamp(0.0, 1.0);
    let x2 = x + angle.cos() * len * seg_grow;
    let y2 = y + angle.sin() * len * seg_grow;
    let col = if depth <= 2 { KZ_MINT } else { (124, 78, 56) };
    draw_line(pixmap, x, y, x2, y2, (depth as f32) * 2.2, col, alpha, false, tf);
    if depth == 1 && seg_grow > 0.7 {
        draw_solid_circle(pixmap, x2, y2, 9.0, KZ_MINT, alpha, false, tf);
    }
    if grow > 0.35 {
        let next_grow = (grow - 0.25) / 0.75;
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle - 0.46, depth - 1, next_grow, alpha, tf);
        draw_fractal_branch(pixmap, x2, y2, len * 0.72, angle + 0.46, depth - 1, next_grow, alpha, tf);
    }
}

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.8, tf);
    draw_act_card(pixmap, "ACT V", "DREAMING UP WORLDS", sec, KZ_MINT);

    // 1) 2.5..12.8s: Reverse Diffusion (Confetti Static -> Blooming Crystal Lotus & Sun!)
    let diff_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.6, 12.8, sec));
    if diff_a > 0.01 {
        let denoise = ease_in_out_cubic(sub_t(sec, 3.4, 10.6));
        let count = 180usize;
        for i in 0..count {
            let fi = i as f32;
            let s = i as u32 * 67 + 19;
            let nx = CX + hash_signed(s) * 560.0 + (time * 16.0 + fi).sin() * 14.0 * (1.0 - denoise);
            let ny = CY + hash_signed(s + 1) * 320.0 + (time * 20.0 + fi).cos() * 14.0 * (1.0 - denoise);

            let theta = (fi / count as f32) * TAU * 2.0 + time * 0.12;
            let layer = (i % 3) as f32;
            let petal_r = (95.0 + layer * 72.0) * (0.45 + 0.55 * (theta * 4.0).cos().abs());
            let tx = CX + theta.cos() * petal_r;
            let ty = CY + theta.sin() * petal_r;

            let col = match i % 4 { 0 => KZ_TEAL, 1 => KZ_GOLD, 2 => KZ_CORAL, _ => KZ_VIOLET };
            draw_solid_circle(pixmap, lerp(nx, tx, denoise), lerp(ny, ty, denoise), lerp(5.0, 9.5, denoise), col, diff_a * 0.92, false, tf);
        }
        let step_num = (denoise * 100.0).round() as u32;
        draw_text_centered(pixmap, &format!("DIFFUSION : NOISE -> ART ({step_num}%)"), CX, 100.0, 18.0, 5.0, 2.0, KZ_TEAL, diff_a, tf);
    }

    // 2) 12.0..20.8s: Green Fractal Tree (CODE) + Cel-Shaded Mini Solar System (PHYSICS)
    let dual_a = smoothstep(12.0, 13.2, sec) * (1.0 - smoothstep(19.6, 20.8, sec));
    if dual_a > 0.01 {
        let grow = ease_out_cubic(sub_t(sec, 12.6, 17.5));
        draw_rounded_rect(pixmap, 180.0, 165.0, 700.0, 745.0, 28.0, KZ_NAVY, dual_a * 0.85, false, tf);
        stroke_rounded_rect(pixmap, 180.0, 165.0, 700.0, 745.0, 28.0, 3.0, KZ_MINT, dual_a, false, tf);
        draw_fractal_branch(pixmap, 530.0, 825.0, 160.0, -FRAC_PI_2, 6, grow, dual_a, tf);
        draw_text_centered(pixmap, "GENERATIVE CODE", 530.0, 125.0, 16.0, 4.5, 1.8, KZ_MINT, dual_a, tf);

        let ox = 1390.0;
        let oy = CY;
        draw_rounded_rect(pixmap, 1040.0, 165.0, 700.0, 745.0, 28.0, KZ_NAVY, dual_a * 0.85, false, tf);
        stroke_rounded_rect(pixmap, 1040.0, 165.0, 700.0, 745.0, 28.0, 3.0, KZ_GOLD, dual_a, false, tf);
        draw_kz_sun(pixmap, ox, oy, 58.0, time, dual_a, tf);
        let planets = [(115.0f32, 18.0f32, KZ_TEAL, 1.5f32), (185.0, 26.0, KZ_CORAL, 1.0), (265.0, 22.0, KZ_VIOLET, 0.7)];
        for (idx, &(r_orb, pr, p_col, spd)) in planets.iter().enumerate() {
            let a = time * spd + idx as f32 * 2.0;
            draw_ring(pixmap, ox, oy, r_orb, 1.6, KZ_CREAM, dual_a * 0.35, false, tf);
            draw_kz_planet(pixmap, ox + a.cos() * r_orb, oy + a.sin() * r_orb * 0.75, pr, p_col, KZ_NAVY, p_col, idx == 2, dual_a, tf);
        }
        draw_text_centered(pixmap, "SIMULATED PHYSICS", ox, 125.0, 16.0, 4.5, 1.8, KZ_GOLD, dual_a, tf);
    }

    // 3) 20.0..30.0s: AlphaFold 3D Pastel Protein Folding
    let prot_a = smoothstep(20.0, 21.2, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if prot_a > 0.01 {
        let fold_p = ease_in_out_cubic(sub_t(sec, 21.5, 27.2));
        let yaw = time * 0.55;
        let pitch = 0.35;
        let nodes = 40usize;
        let mut pts = Vec::with_capacity(nodes);
        for i in 0..nodes {
            let u = i as f32 / (nodes - 1) as f32;
            let t_ang = u * TAU * 2.5;
            let x = lerp(lerp(-400.0, 400.0, u), (t_ang.sin() + 2.0 * (2.0 * t_ang).sin()) * 88.0, fold_p);
            let y = lerp((u * 12.0 + time * 2.0).sin() * 30.0, (t_ang.cos() - 2.0 * (2.0 * t_ang).cos()) * 88.0, fold_p);
            let z = lerp(0.0, -(3.0 * t_ang).sin() * 115.0, fold_p);
            let (px, py, sc) = project_3d(x, y, z, yaw, pitch, 920.0, 960.0);
            let col = match i % 3 { 0 => KZ_TEAL, 1 => KZ_GOLD, _ => KZ_CORAL };
            pts.push((px, py, sc, col));
        }
        for i in 0..(nodes - 1) {
            draw_line(pixmap, pts[i].0, pts[i].1, pts[i + 1].0, pts[i + 1].1, 5.0, KZ_CREAM, prot_a * 0.75, false, tf);
        }
        for &(px, py, sc, col) in &pts {
            draw_solid_circle(pixmap, px, py, 12.0 * sc, col, prot_a, false, tf);
            draw_solid_circle(pixmap, px - 3.0 * sc, py - 3.0 * sc, 4.0 * sc, KZ_CREAM, prot_a * 0.75, false, tf);
        }
        draw_text_centered(pixmap, "ALPHAFOLD : SOLVING BIOLOGY", CX, 100.0, 18.0, 5.5, 2.0, KZ_VIOLET, prot_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_TOP);
}
