use crate::engine::*;
use crate::kurzgesagt::*;
use tiny_skia::{Pixmap, Transform};

const TOKEN_COUNT: usize = 5;
const SENTENCE_A: [&str; TOKEN_COUNT] = ["SIT", "BY", "THE", "RIVER", "BANK"];
const SENTENCE_B: [&str; TOKEN_COUNT] = ["PUT", "MONEY", "IN", "THE", "BANK"];

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_kz_sky(pixmap, KZ_SKY_TOP, KZ_SKY_BOT, time, 0.8, tf);
    draw_act_card(pixmap, "ACT IV", "CONTEXT, CHANCE & SCALE", sec, KZ_GOLD);

    // 1) 2.5..12.8s: Illustrated Context (River + Tree vs Gold Coins)
    let attn_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(11.8, 12.8, sec));
    if attn_a > 0.01 {
        let is_b = sec >= 7.5;
        let words = if is_b { &SENTENCE_B } else { &SENTENCE_A };
        let focus_idx = 4usize;
        let weights = if is_b { [0.25f32, 0.98, 0.15, 0.22, 1.0] } else { [0.30, 0.22, 0.18, 0.98, 1.0] };
        let badge_col = if is_b { KZ_GOLD } else { KZ_TEAL };

        // Illustrated icon showing actual meaning above!
        if !is_b {
            draw_kz_tree(pixmap, CX, 390.0, 1.5, KZ_MINT, attn_a, tf);
            draw_rounded_rect(pixmap, CX - 180.0, 390.0, 360.0, 38.0, 19.0, KZ_BLUE, attn_a * 0.9, false, tf);
            draw_text_centered(pixmap, "NATURE", CX, 465.0, 16.0, 4.5, 1.8, KZ_TEAL, attn_a, tf);
        } else {
            for c in 0..3 {
                draw_solid_circle(pixmap, CX - 50.0 + c as f32 * 50.0, 340.0 + (c % 2) as f32 * 20.0, 34.0, KZ_GOLD, attn_a, false, tf);
                draw_solid_circle(pixmap, CX - 50.0 + c as f32 * 50.0, 340.0 + (c % 2) as f32 * 20.0, 22.0, KZ_ORANGE, attn_a, false, tf);
            }
            draw_text_centered(pixmap, "FINANCE", CX, 440.0, 16.0, 4.5, 1.8, KZ_GOLD, attn_a, tf);
        }

        let mut pos = [(0.0f32, 0.0f32); TOKEN_COUNT];
        for i in 0..TOKEN_COUNT {
            let u = i as f32 / (TOKEN_COUNT - 1) as f32;
            pos[i] = (lerp(290.0, VIRTUAL_W - 290.0, u), 815.0 - ((u - 0.5) * 2.0).powi(2) * 75.0);
        }

        let fp = pos[focus_idx];
        for i in 0..TOKEN_COUNT {
            if i == focus_idx { continue; }
            let w = weights[i];
            let tp = pos[i];
            let peak = 140.0 + (tp.0 - fp.0).abs() * 0.3;
            draw_gradient_cubic(pixmap, fp, (lerp(fp.0, tp.0, 0.25), fp.1 - peak), (lerp(fp.0, tp.0, 0.75), tp.1 - peak), tp, 2.0 + w * 7.5, badge_col, KZ_VIOLET, (0.2 + w * 0.78) * attn_a, false, tf);
        }

        for (i, &(tx, ty)) in pos.iter().enumerate() {
            let is_f = i == focus_idx;
            draw_rounded_rect(pixmap, tx - 95.0, ty - 28.0, 190.0, 56.0, 28.0, if is_f { badge_col } else { KZ_NAVY }, attn_a, false, tf);
            stroke_rounded_rect(pixmap, tx - 95.0, ty - 28.0, 190.0, 56.0, 28.0, 2.5, if is_f { KZ_CREAM } else { KZ_TEAL }, attn_a, false, tf);
            draw_text_centered(pixmap, words[i], tx, ty, 18.0, 4.5, 1.9, if is_f { KZ_NAVY } else { KZ_CREAM }, attn_a, tf);
        }
        draw_text_centered(pixmap, "ATTENTION RESOLVES MEANING", CX, 100.0, 18.0, 5.5, 2.0, KZ_CREAM, attn_a, tf);
    }

    // 2) 12.2..21.5s: Temperature Slider & Probability Bars + Robot
    let temp_a = smoothstep(12.2, 13.4, sec) * (1.0 - smoothstep(20.5, 21.6, sec));
    if temp_a > 0.01 {
        let temp_p = ease_in_out_cubic(sub_t(sec, 13.5, 19.5));
        let temp_val = lerp(0.1, 1.4, temp_p);
        draw_text_centered(pixmap, "THE FUTURE IS ...", CX, 145.0, 20.0, 6.0, 2.0, KZ_CREAM, temp_a, tf);

        let candidates = ["WRITTEN", "HUMAN", "DREAMING", "WILD"];
        let cold_probs = [0.76f32, 0.15, 0.06, 0.03];
        let hot_probs = [0.27f32, 0.25, 0.24, 0.24];
        let bx0 = 520.0;
        let bw_max = 720.0;
        for i in 0..4 {
            let p = lerp(cold_probs[i], hot_probs[i], temp_p);
            let y = 300.0 + i as f32 * 92.0;
            let col = lerp_rgb(KZ_TEAL, if i >= 2 { KZ_GOLD } else { KZ_CORAL }, temp_p);
            let pct = (p * 100.0).round() as u32;
            draw_text_centered(pixmap, candidates[i], bx0 - 150.0, y + 18.0, 15.0, 4.0, 1.6, KZ_CREAM, temp_a, tf);
            draw_rounded_rect(pixmap, bx0, y, bw_max, 38.0, 14.0, KZ_NAVY, temp_a * 0.85, false, tf);
            draw_rounded_rect(pixmap, bx0, y, bw_max * p, 38.0, 14.0, col, temp_a, false, tf);
            draw_text_centered(pixmap, &format!("{pct}%"), bx0 + bw_max + 78.0, y + 18.0, 15.0, 3.5, 1.6, col, temp_a, tf);
        }

        let sy = 760.0;
        let sx0 = 560.0;
        let sw = 800.0;
        draw_rounded_rect(pixmap, sx0, sy, sw, 18.0, 9.0, KZ_NAVY, temp_a * 0.9, false, tf);
        draw_rounded_rect(pixmap, sx0, sy, sw * temp_p, 18.0, 9.0, lerp_rgb(KZ_TEAL, KZ_CORAL, temp_p), temp_a, false, tf);
        draw_solid_circle(pixmap, sx0 + sw * temp_p, sy + 9.0, 18.0, KZ_CREAM, temp_a, false, tf);
        // Hero physically pushing the Temperature slider knob!
        draw_ab_hero(pixmap, sx0 + sw * temp_p - 44.0, sy - 30.0, 1.05, KZ_ORANGE, HeroPose::Push, time * 7.0, true, temp_a, tf);
        draw_text_centered(pixmap, &format!("TEMPERATURE : {:.1}", temp_val), CX, sy + 56.0, 16.0, 4.5, 1.8, KZ_GOLD, temp_a, tf);
        draw_kz_character(pixmap, 250.0, 680.0, 1.25, KZ_TEAL, true, time * 3.0, true, temp_a, tf);
    }

    // 3) 20.8..30.0s: Classic Kurzgesagt Scale-Comparison Planets -> Giant Star (10M -> 1B -> 100B -> 1T+)!
    let scale_a = smoothstep(20.8, 22.0, sec) * (1.0 - smoothstep(28.8, 30.0, sec));
    if scale_a > 0.01 {
        let p1 = ease_out_back(sub_t(sec, 21.4, 22.4));
        let p2 = ease_out_back(sub_t(sec, 22.6, 23.8));
        let p3 = ease_out_back(sub_t(sec, 24.0, 25.4));
        let p4 = ease_out_back(sub_t(sec, 25.6, 27.2));

        draw_kz_planet(pixmap, 310.0, CY + 40.0, 26.0 * p1, KZ_TEAL, KZ_NAVY, KZ_TEAL, false, scale_a, tf);
        if p1 > 0.4 { draw_text_centered(pixmap, "10M", 310.0, CY + 120.0, 14.0, 3.5, 1.6, KZ_TEAL, scale_a, tf); }

        draw_kz_planet(pixmap, 560.0, CY + 20.0, 62.0 * p2, KZ_BLUE, KZ_NAVY, KZ_TEAL, false, scale_a, tf);
        if p2 > 0.4 { draw_text_centered(pixmap, "1B", 560.0, CY + 140.0, 15.0, 3.5, 1.7, KZ_CREAM, scale_a, tf); }

        draw_kz_planet(pixmap, 930.0, CY - 10.0, 128.0 * p3, KZ_VIOLET, KZ_NAVY, KZ_PINK, true, scale_a, tf);
        if p3 > 0.4 { draw_text_centered(pixmap, "100B", 930.0, CY + 175.0, 16.0, 4.0, 1.8, KZ_PINK, scale_a, tf); }

        draw_kz_sun(pixmap, 1470.0, CY - 30.0, 230.0 * p4, time, scale_a, tf);
        if p4 > 0.4 { draw_text_centered(pixmap, "1 TRILLION+", 1470.0, CY + 255.0, 18.0, 4.5, 2.0, KZ_GOLD, scale_a, tf); }

        draw_text_centered(pixmap, "THE EXPLOSION OF SCALE", CX, 100.0, 18.0, 5.5, 2.0, KZ_GOLD, scale_a, tf);
    }

    draw_kz_wipe(pixmap, sub_t(sec, 29.0, 30.0), KZ_SKY_TOP);
    let _ = Transform::identity();
}
