use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke};

const TOKEN_COUNT: usize = 5;
const SENTENCE_A: [&str; TOKEN_COUNT] = ["SIT", "BY", "THE", "RIVER", "BANK"];
const SENTENCE_B: [&str; TOKEN_COUNT] = ["PUT", "MONEY", "IN", "THE", "BANK"];

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let charge = ease_in_cubic(sub_t(sec, 25.0, 30.0));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.04, 0.96, sub_t(sec, 12.0, 22.0)) + charge * 0.16,
        rot_deg: 0.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.075, tf);
    draw_act_card(pixmap, "ACT IV", "ATTENTION, TEMPERATURE & SCALE", sec, AMBER);

    // 1) 2.5..12.8s: Contrastive Attention (RIVER BANK vs MONEY BANK)
    let attn_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.8, 13.0, sec));
    if attn_a > 0.01 {
        let is_b = sec >= 7.5;
        let words = if is_b { &SENTENCE_B } else { &SENTENCE_A };
        let focus_idx = 4usize;
        let weights = if is_b { [0.25f32, 0.98, 0.15, 0.22, 1.0] } else { [0.30, 0.22, 0.18, 0.98, 1.0] };
        let badge_col = if is_b { AMBER } else { CYAN };

        let mut pos = [(0.0f32, 0.0f32); TOKEN_COUNT];
        for i in 0..TOKEN_COUNT {
            let u = i as f32 / (TOKEN_COUNT - 1) as f32;
            let x = lerp(290.0, VIRTUAL_W - 290.0, u);
            let y = 805.0 - ((u - 0.5) * 2.0).powi(2) * 80.0;
            pos[i] = (x, y);
        }

        let fp = pos[focus_idx];
        for i in 0..TOKEN_COUNT {
            if i == focus_idx {
                continue;
            }
            let w = weights[i];
            let tp = pos[i];
            let peak = 160.0 + (tp.0 - fp.0).abs() * 0.36;
            let c1 = (lerp(fp.0, tp.0, 0.25), fp.1 - peak);
            let c2 = (lerp(fp.0, tp.0, 0.75), tp.1 - peak);
            draw_gradient_cubic(pixmap, fp, c1, c2, tp, 1.4 + w * 6.4, badge_col, CYAN, (0.15 + w * 0.78) * attn_a, true, tf);
            let sp = eval_cubic(fp, c1, c2, tp, (time * (0.6 + w * 0.4) + i as f32 * 0.2).fract());
            draw_luminous_node(pixmap, sp.0, sp.1, 3.0 + w * 3.5, WHITE, attn_a * 0.9, tf);
        }

        for (i, &(tx, ty)) in pos.iter().enumerate() {
            let is_f = i == focus_idx;
            let col = if is_f { badge_col } else { CYAN };
            draw_rounded_rect(pixmap, tx - 95.0, ty - 28.0, 190.0, 56.0, 28.0, BG_MID, attn_a * 0.75, false, tf);
            stroke_rounded_rect(pixmap, tx - 95.0, ty - 28.0, 190.0, 56.0, 28.0, 2.2, if is_f { badge_col } else { WHITE }, attn_a * 0.9, true, tf);
            draw_text_centered(pixmap, words[i], tx, ty, 18.0, 4.5, 1.9, col, attn_a, tf);
        }

        let badge = if is_b { "CONTEXT : FINANCE (MONEY -> BANK)" } else { "CONTEXT : NATURE (RIVER -> BANK)" };
        draw_text_centered(pixmap, badge, CX, 96.0, 16.0, 5.0, 1.7, badge_col, attn_a * 0.94, tf);
    }

    // 2) 12.2..21.5s: Next-Token Probability Bars & Temperature Slider (0.1 -> 1.4)
    let temp_a = smoothstep(12.2, 13.4, sec) * (1.0 - smoothstep(20.5, 21.6, sec));
    if temp_a > 0.01 {
        let temp_p = ease_in_out_cubic(sub_t(sec, 13.5, 19.5));
        let temp_val = lerp(0.1, 1.4, temp_p);
        let prompt = "THE FUTURE IS ...";
        draw_text_centered(pixmap, prompt, CX, 155.0, 20.0, 6.0, 2.0, WHITE, temp_a * 0.95, tf);

        let candidates = ["WRITTEN", "HUMAN", "DREAMING", "UNWRITTEN"];
        let cold_probs = [0.76f32, 0.15, 0.06, 0.03];
        let hot_probs = [0.27f32, 0.25, 0.24, 0.24];

        let bx0 = 480.0;
        let bw_max = 760.0;
        for i in 0..4 {
            let p = lerp(cold_probs[i], hot_probs[i], temp_p);
            let y = 320.0 + i as f32 * 92.0;
            let col = lerp_rgb(CYAN, if i >= 2 { AMBER } else { PURPLE }, temp_p);
            let pct = (p * 100.0).round() as u32;

            draw_text_centered(pixmap, candidates[i], bx0 - 150.0, y + 18.0, 15.0, 4.0, 1.6, WHITE, temp_a * 0.92, tf);
            draw_rounded_rect(pixmap, bx0, y, bw_max, 36.0, 10.0, BG_MID, temp_a * 0.65, false, tf);
            draw_rounded_rect(pixmap, bx0, y, bw_max * p, 36.0, 10.0, col, temp_a * 0.88, true, tf);
            stroke_rounded_rect(pixmap, bx0, y, bw_max, 36.0, 10.0, 1.5, col, temp_a * 0.75, true, tf);
            draw_text_centered(pixmap, &format!("{pct}%"), bx0 + bw_max + 78.0, y + 18.0, 15.0, 3.5, 1.6, col, temp_a * 0.95, tf);
        }

        // Temperature Slider
        let sy = 760.0;
        let sx0 = 560.0;
        let sw = 800.0;
        draw_rounded_rect(pixmap, sx0, sy, sw, 14.0, 7.0, BG_MID, temp_a * 0.8, false, tf);
        draw_rounded_rect(pixmap, sx0, sy, sw * temp_p, 14.0, 7.0, lerp_rgb(CYAN, CORAL, temp_p), temp_a * 0.95, true, tf);
        draw_luminous_node(pixmap, sx0 + sw * temp_p, sy + 7.0, 14.0, WHITE, temp_a, tf);
        draw_text_centered(
            pixmap,
            &format!("TEMPERATURE : {:.1} ({})", temp_val, if temp_val < 0.6 { "FOCUSED" } else { "CREATIVE" }),
            CX,
            sy + 52.0,
            15.0,
            4.5,
            1.6,
            lerp_rgb(CYAN, AMBER, temp_p),
            temp_a * 0.95,
            tf,
        );
    }

    // 3) 20.8..30.0s: Scaling Laws Exponential Hyper-Core (1B -> 100B -> 1T+ -> Singularity)
    let scale_a = smoothstep(20.8, 22.2, sec);
    if scale_a > 0.01 {
        let core_r = lerp(35.0, 175.0, smoothstep(21.0, 27.5, sec)) * (1.0 - charge * 0.22);
        draw_glow_circle(pixmap, CX, CY, core_r * (2.6 + charge * 2.0), lerp_rgb(CYAN, AMBER, 0.45 + charge * 0.3), scale_a * 0.82, tf);

        for ring_i in 0..7 {
            let fi = ring_i as f32;
            let yaw = time * (0.9 + fi * 0.32 + charge * 2.2) + fi * 0.7;
            let pitch = 0.55 + fi * 0.38 + time * (0.25 + charge * 1.1);
            let r_orbit = core_r * (0.65 + fi * 0.13);
            let col = match ring_i % 3 { 0 => CYAN, 1 => AMBER, _ => PURPLE };
            let segs = 44;
            let mut prev = None;
            for s in 0..=segs {
                let a = (s as f32 / segs as f32) * TAU;
                let (px, py, _) = project_3d(a.cos() * r_orbit, a.sin() * r_orbit, 0.0, yaw, pitch, 1100.0, 1100.0);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, px, py, 2.0 + charge * 2.0, col, scale_a * 0.78, true, tf);
                }
                prev = Some((px, py));
            }
        }
        draw_luminous_node(pixmap, CX, CY, 28.0 + charge * 46.0, lerp_rgb(AMBER, WHITE, 0.5 + charge * 0.5), scale_a, tf);

        // Scaling curve on right
        let curve_p = ease_in_cubic(sub_t(sec, 21.5, 28.5));
        let gx0 = 1400.0;
        let gy0 = 760.0;
        let gw = 360.0;
        let gh = 400.0;
        draw_line(pixmap, gx0, gy0, gx0 + gw, gy0, 1.5, WHITE, scale_a * 0.45, true, tf);
        draw_line(pixmap, gx0, gy0, gx0, gy0 - gh, 1.5, WHITE, scale_a * 0.45, true, tf);
        let mut pb = PathBuilder::new();
        for s in 0..=36 {
            let u = (s as f32 / 36.0) * curve_p;
            let px = gx0 + u * gw;
            let py = gy0 - u.powf(3.0) * gh;
            if s == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
        }
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.blend_mode = BlendMode::Plus;
            paint.set_color(rgba(AMBER, scale_a * 0.92));
            let stroke = Stroke { width: 3.4, line_cap: LineCap::Round, ..Stroke::default() };
            pixmap.stroke_path(&path, &paint, &stroke, tf, None);
        }

        let tag = if sec < 24.0 { "10B PARAMS" } else if sec < 27.0 { "100B PARAMS" } else { "1 TRILLION+ PARAMS" };
        draw_text_centered(pixmap, tag, CX, 96.0, 19.0, 6.0, 2.0, AMBER, scale_a * 0.95, tf);

        if charge > 0.05 {
            draw_anamorphic_flare(pixmap, CX, CY, 220.0 + charge * 780.0, 2.5 + charge * 9.0, CYAN, charge * 0.92, tf);
            draw_star_flare(pixmap, CX, CY, 60.0 + charge * 240.0, WHITE, charge * 0.92, tf);
        }
    }

    draw_scene_caption(pixmap, "ACT IV : ATTENTION, TEMPERATURE & SCALE", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(27.5, 29.0, sec)), WHITE);
    draw_vignette(pixmap, 0.46 * (1.0 - charge * 0.7));

    let intro_flash = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, intro_flash), intro_flash, true);
    }
    let outro_flash = smoothstep(28.6, 29.95, sec);
    if outro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(CYAN, WHITE, outro_flash), outro_flash, true);
    }
}
