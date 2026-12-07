use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

const TOKEN_COUNT: usize = 5;
const SENTENCE_A: [&str; TOKEN_COUNT] = ["SIT", "BY", "THE", "RIVER", "BANK"];
const SENTENCE_B: [&str; TOKEN_COUNT] = ["PUT", "MONEY", "IN", "THE", "BANK"];

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let charge = ease_in_cubic(sub_t(sec, 38.0, 45.0));
    let cam = Camera { x: CX, y: CY, zoom: 1.0 + charge * 0.16, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.35, AB_GOLD, tf);

    // 1) 0..31s: Sentence Parkour Arena & Attention Tether Swing!
    if sec < 32.0 {
        let seg_a = 1.0 - smoothstep(29.5, 32.0, sec);
        let is_b = sec >= 21.0;
        let words = if is_b { &SENTENCE_B } else { &SENTENCE_A };
        let focus_idx = 4usize;
        let weights = if is_b { [0.2f32, 0.98, 0.15, 0.2, 1.0] } else { [0.25, 0.2, 0.18, 0.98, 1.0] };
        let badge_col = if is_b { AB_GOLD } else { AB_AI };

        let mut pos = [(0.0f32, 0.0f32); TOKEN_COUNT];
        for i in 0..TOKEN_COUNT {
            let u = i as f32 / (TOKEN_COUNT - 1) as f32;
            pos[i] = (lerp(290.0, VIRTUAL_W - 290.0, u), 805.0 - ((u - 0.5) * 2.0).powi(2) * 75.0);
        }

        let fp = pos[focus_idx];
        if sec >= 12.0 {
            let arc_a = smoothstep(12.0, 13.5, sec) * seg_a;
            for i in 0..TOKEN_COUNT {
                if i == focus_idx { continue; }
                let w = weights[i];
                let tp = pos[i];
                let peak = 165.0 + (tp.0 - fp.0).abs() * 0.36;
                draw_gradient_cubic(pixmap, fp, (lerp(fp.0, tp.0, 0.25), fp.1 - peak), (lerp(fp.0, tp.0, 0.75), tp.1 - peak), tp, 1.5 + w * 6.5, badge_col, AB_AI, (0.15 + w * 0.8) * arc_a, true, tf);
            }
        }

        for (i, &(tx, ty)) in pos.iter().enumerate() {
            let is_f = i == focus_idx;
            stroke_rounded_rect(pixmap, tx - 92.0, ty - 26.0, 184.0, 52.0, 26.0, 2.2, if is_f { badge_col } else { AB_CHALK }, seg_a * 0.85, true, tf);
            draw_text_centered(pixmap, words[i], tx, ty, 17.0, 4.5, 1.8, if is_f { badge_col } else { AB_CHALK }, seg_a, tf);
        }

        // Hero parkouring across words -> swinging on Attention tether!
        let (hx, hy, pose, face_r) = if sec < 12.0 {
            let p = sub_t(sec, 1.0, 12.0);
            let x = lerp(290.0, fp.0, p);
            let hop = (p * PI * 4.0).sin().abs() * 95.0;
            (x, 760.0 - hop, if hop > 25.0 { StickPose::Jump } else { StickPose::Run }, true)
        } else if sec < 21.0 {
            // Swings along tether from BANK (4) to RIVER (3)
            let p = sub_t(sec, 13.0, 20.0);
            let x = lerp(fp.0, pos[3].0, (p * PI).sin());
            let y = 740.0 - (p * PI).sin() * 240.0;
            (x, y, StickPose::Float, false)
        } else {
            // Yanks across to MONEY (1)!
            let p = ease_in_out_cubic(sub_t(sec, 21.5, 29.0));
            let x = lerp(fp.0, pos[1].0, p);
            let y = 740.0 - (p * PI).sin() * 280.0;
            (x, y, StickPose::Surf, false)
        };
        draw_stick_figure(pixmap, hx, hy, 1.25, AB_HERO, pose, time * 12.0, face_r, seg_a, tf);
        if sec >= 13.0 {
            let anchor = if is_b { pos[1] } else { pos[3] };
            draw_line(pixmap, hx, hy - 35.0, anchor.0, anchor.1 - 26.0, 2.5, badge_col, seg_a * 0.75, true, tf);
        }
    }

    // 2) 30.0..45.0s: Hero Cranks TEMP Slider -> 7-Ring Gyroscope Hyper-Launch!
    if sec >= 30.0 {
        let ta = smoothstep(30.0, 31.5, sec);
        let temp_p = ease_in_out_cubic(sub_t(sec, 31.0, 38.0));
        let sy = 760.0;
        let sx0 = 560.0;
        let sw = 800.0;

        if sec < 40.0 {
            let fade_sl = 1.0 - smoothstep(38.0, 40.0, sec);
            draw_line(pixmap, sx0, sy, sx0 + sw, sy, 4.0, AB_CHALK, ta * fade_sl * 0.5, true, tf);
            draw_line(pixmap, sx0, sy, sx0 + sw * temp_p, sy, 6.0, lerp_rgb(AB_AI, AB_BOSS, temp_p), ta * fade_sl, true, tf);
            draw_luminous_node(pixmap, sx0 + sw * temp_p, sy, 12.0, AB_GOLD, ta * fade_sl, tf);
            draw_stick_figure(pixmap, sx0 + sw * temp_p - 45.0, sy - 42.0, 1.15, AB_HERO, StickPose::Attack, time * 6.0, true, ta * fade_sl, tf);
            draw_text_centered(pixmap, &format!("TEMP: {:.1}", lerp(0.1, 1.5, temp_p)), CX, sy + 52.0, 15.0, 4.0, 1.6, AB_GOLD, ta * fade_sl, tf);
        }

        let core_r = lerp(30.0, 170.0, smoothstep(32.0, 43.0, sec));
        draw_glow_circle(pixmap, CX, CY, core_r * (2.4 + charge * 1.8), lerp_rgb(AB_AI, AB_GOLD, charge), ta * 0.8, tf);
        for ring_i in 0..7 {
            let fi = ring_i as f32;
            let yaw = time * (0.9 + fi * 0.3 + charge * 2.2) + fi * 0.7;
            let pitch = 0.55 + fi * 0.38 + time * (0.25 + charge * 1.1);
            let r_orbit = core_r * (0.65 + fi * 0.13);
            let col = match ring_i % 3 { 0 => AB_AI, 1 => AB_GOLD, _ => AB_PURPLE };
            let mut prev = None;
            for s in 0..=40 {
                let a = (s as f32 / 40.0) * TAU;
                let (px, py, _) = project_3d(a.cos() * r_orbit, a.sin() * r_orbit, 0.0, yaw, pitch, 1100.0, 1100.0);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, px, py, 2.0 + charge * 2.0, col, ta * 0.8, true, tf);
                }
                prev = Some((px, py));
            }
        }
        if charge > 0.05 {
            draw_anamorphic_flare(pixmap, CX, CY, 220.0 + charge * 780.0, 3.0 + charge * 8.0, AB_AI, charge * 0.92, tf);
        }
    }

    draw_vignette(pixmap, 0.45 * (1.0 - charge * 0.7));
    let intro = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AB_GOLD, AB_CHALK, intro), intro, true);
    }
    let outro = smoothstep(43.5, 44.95, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AB_AI, AB_CHALK, outro), outro, true);
    }
}
