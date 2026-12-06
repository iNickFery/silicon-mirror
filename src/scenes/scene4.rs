use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::{BlendMode, LineCap, Paint, PathBuilder, Pixmap, Stroke};

const TOKEN_COUNT: usize = 5;
const SENTENCE_A: [&str; TOKEN_COUNT] = ["SIT", "BY", "THE", "RIVER", "BANK"];
const SENTENCE_B: [&str; TOKEN_COUNT] = ["PUT", "MONEY", "IN", "THE", "BANK"];

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 80.0;

    let charge = ease_in_cubic(sub_t(sec, 68.0, 80.0));
    let scale_zoom = ease_in_out_cubic(sub_t(sec, 48.0, 66.0));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.04, 0.94, scale_zoom) + charge * 0.18,
        rot_deg: 0.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.075, tf);
    draw_act_card(pixmap, "ACT IV", "THE POWER OF ATTENTION", sec, AMBER);

    let is_sentence_b = sec >= 27.0;
    let words = if is_sentence_b { &SENTENCE_B } else { &SENTENCE_A };
    let focus_idx = 4usize; // "BANK"
    let attn_weights: [f32; TOKEN_COUNT] = if is_sentence_b {
        [0.25, 0.98, 0.16, 0.22, 1.0] // "BANK" -> "MONEY"
    } else {
        [0.30, 0.22, 0.18, 0.98, 1.0] // "BANK" -> "RIVER"
    };

    let tokens_in = ease_out_expo(sub_t(sec, 4.2, 8.5));
    let compress_p = ease_in_out_cubic(sub_t(sec, 47.0, 56.0));

    let mut token_pos = Vec::with_capacity(TOKEN_COUNT);
    for i in 0..TOKEN_COUNT {
        let u = i as f32 / (TOKEN_COUNT - 1) as f32;
        let arc_x = lerp(290.0, VIRTUAL_W - 290.0, u);
        let arch = ((u - 0.5) * 2.0).powi(2) * 85.0;
        let arc_y = 835.0 - arch + (1.0 - tokens_in) * 180.0;

        let orb_a = (i as f32 / TOKEN_COUNT as f32) * TAU + time * (0.8 + charge * 2.8);
        let orb_r = lerp(240.0, 95.0, compress_p) * (1.0 - charge * 0.55);
        let orb_x = CX + orb_a.cos() * orb_r;
        let orb_y = CY + orb_a.sin() * orb_r * 0.65;

        token_pos.push((lerp(arc_x, orb_x, compress_p), lerp(arc_y, orb_y, compress_p)));
    }

    let hud_vis = smoothstep(5.5, 8.0, sec) * (1.0 - smoothstep(46.0, 50.0, sec));
    if hud_vis > 0.01 {
        let top_txt = if !is_sentence_b {
            "CONTEXT A : BANK -> RIVER (NATURE)"
        } else {
            "CONTEXT B : BANK -> MONEY (FINANCE)"
        };
        let top_col = if !is_sentence_b { CYAN } else { AMBER };
        draw_text_centered(pixmap, top_txt, CX, 86.0, 16.0, 5.0, 1.7, top_col, hud_vis * 0.9, tf);
    }

    // Attention arcs for Sentence A (9..26s) and Sentence B (28..47s)
    let attn_vis_a = smoothstep(9.0, 11.5, sec) * (1.0 - smoothstep(24.5, 26.8, sec));
    let attn_vis_b = smoothstep(28.5, 31.0, sec) * (1.0 - smoothstep(45.5, 48.0, sec));
    let arc_fade = (attn_vis_a + attn_vis_b).clamp(0.0, 1.0);

    if arc_fade > 0.01 && compress_p < 0.7 {
        let focus_p = token_pos[focus_idx];
        let pillar_a = arc_fade * (1.0 - compress_p / 0.7) * 0.55;
        let badge_col = if is_sentence_b { AMBER } else { CYAN };

        draw_line(pixmap, focus_p.0, focus_p.1 - 30.0, focus_p.0, focus_p.1 - 310.0, 2.2, badge_col, pillar_a, true, tf);
        draw_star_flare(pixmap, focus_p.0, focus_p.1, 46.0, badge_col, pillar_a * 1.4, tf);

        // Floating disambiguation badge above "BANK"
        let badge_txt = if is_sentence_b { "FINANCE" } else { "NATURE" };
        draw_rounded_rect(pixmap, focus_p.0 - 95.0, focus_p.1 - 365.0, 190.0, 44.0, 10.0, BG_MID, arc_fade * 0.8, false, tf);
        stroke_rounded_rect(pixmap, focus_p.0 - 95.0, focus_p.1 - 365.0, 190.0, 44.0, 10.0, 1.8, badge_col, arc_fade * 0.9, true, tf);
        draw_text_centered(pixmap, badge_txt, focus_p.0, focus_p.1 - 343.0, 14.0, 4.0, 1.6, WHITE, arc_fade, tf);

        for (i, &target_p) in token_pos.iter().enumerate() {
            if i == focus_idx {
                continue;
            }
            let w = attn_weights[i];
            let dist = (target_p.0 - focus_p.0).abs();
            let peak_h = (165.0 + dist * 0.36) * (1.0 - compress_p * 0.55);
            let vib = (time * 9.0 + i as f32 * 1.3).sin() * (8.0 * w) * (1.0 - compress_p);

            let c1 = (lerp(focus_p.0, target_p.0, 0.25), focus_p.1 - peak_h + vib);
            let c2 = (lerp(focus_p.0, target_p.0, 0.75), target_p.1 - peak_h - vib);

            let stroke_w = 1.4 + w * 6.8;
            let alpha = (0.14 + w * 0.78) * arc_fade;
            draw_gradient_cubic(pixmap, focus_p, c1, c2, target_p, stroke_w, badge_col, CYAN, alpha, true, tf);
            if w > 0.65 {
                draw_gradient_cubic(pixmap, focus_p, c1, c2, target_p, stroke_w * 2.8, badge_col, PURPLE, alpha * 0.26, true, tf);
            }

            let spark_t = (time * (0.5 + w * 0.4) + i as f32 * 0.17).fract();
            let sp = eval_cubic(focus_p, c1, c2, target_p, spark_t);
            draw_luminous_node(pixmap, sp.0, sp.1, 3.0 + w * 4.0, lerp_rgb(badge_col, WHITE, spark_t), alpha, tf);
        }
    }

    // Token capsules
    let cap_scale = lerp(1.0, 0.28, compress_p) * (1.0 - charge * 0.65);
    let token_fade = 1.0 - smoothstep(73.0, 78.0, sec);
    let swap_dim = if sec >= 25.8 && sec <= 28.2 {
        1.0 - smoothstep(25.8, 27.0, sec) * (1.0 - smoothstep(27.0, 28.2, sec)) * 0.85
    } else {
        1.0
    };

    if token_fade > 0.01 {
        for (i, &(tx, ty)) in token_pos.iter().enumerate() {
            let is_focus = i == focus_idx && sec >= 8.5 && compress_p < 0.7;
            let w = attn_weights[i];
            let active_col = if is_sentence_b { AMBER } else { CYAN };
            let col = if is_focus {
                active_col
            } else if w > 0.7 && sec >= 9.0 {
                lerp_rgb(CYAN, AMBER, 0.4)
            } else {
                CYAN
            };

            let cw = 195.0 * cap_scale;
            let ch = 56.0 * cap_scale;
            let glow_r = if is_focus { 118.0 } else { 48.0 * (0.5 + w * 0.6) };

            draw_glow_circle(pixmap, tx, ty, glow_r, col, 0.42 * tokens_in * token_fade, tf);
            draw_rounded_rect(pixmap, tx - cw * 0.5, ty - ch * 0.5, cw, ch, ch * 0.5, BG_MID, tokens_in * token_fade * 0.7, false, tf);
            draw_rounded_rect(
                pixmap,
                tx - cw * 0.5,
                ty - ch * 0.5,
                cw,
                ch,
                ch * 0.5,
                col,
                tokens_in * token_fade * if is_focus { 0.38 } else { 0.14 + w * 0.18 },
                true,
                tf,
            );
            stroke_rounded_rect(
                pixmap,
                tx - cw * 0.5,
                ty - ch * 0.5,
                cw,
                ch,
                ch * 0.5,
                2.2,
                if is_focus { active_col } else { WHITE },
                tokens_in * token_fade * if is_focus { 0.98 } else { 0.55 + w * 0.35 },
                true,
                tf,
            );

            if cap_scale > 0.45 {
                let text_fade = ((cap_scale - 0.45) / 0.55).clamp(0.0, 1.0) * tokens_in * token_fade * swap_dim;
                draw_text_centered(
                    pixmap,
                    words[i],
                    tx,
                    ty,
                    18.0 * cap_scale,
                    4.5 * cap_scale,
                    1.9 * cap_scale,
                    WHITE,
                    text_fade * (if is_focus { 1.0 } else { 0.75 + w * 0.25 }),
                    tf,
                );
            }
        }
    }

    // Phase 2 (48..80s): Scaling Laws Explosion -> 1B -> 100B -> 1T+ Parameters
    if compress_p > 0.05 {
        let core_r = lerp(18.0, 165.0, compress_p) * (1.0 - charge * 0.22);

        draw_glow_circle(
            pixmap,
            CX,
            CY,
            core_r * (2.6 + charge * 2.0),
            lerp_rgb(CYAN, AMBER, 0.45 + charge * 0.3),
            compress_p * 0.80,
            tf,
        );

        let ring_count = if sec > 60.0 { 7 } else { 5 };
        for ring_i in 0..ring_count {
            let fi = ring_i as f32;
            let yaw = time * (0.8 + fi * 0.32 + charge * 2.2) + fi * 0.7;
            let pitch = 0.55 + fi * 0.38 + time * (0.25 + charge * 1.1);
            let r_orbit = core_r * (0.65 + fi * 0.13);
            let col = match ring_i % 3 {
                0 => CYAN,
                1 => AMBER,
                _ => PURPLE,
            };

            let segs = 48;
            let mut prev = None;
            for s in 0..=segs {
                let a = (s as f32 / segs as f32) * TAU;
                let (px, py, _) = project_3d(a.cos() * r_orbit, a.sin() * r_orbit, 0.0, yaw, pitch, 1100.0, 1100.0);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, px, py, 2.0 + charge * 2.0, col, compress_p * 0.76, true, tf);
                }
                prev = Some((px, py));
            }
        }

        draw_luminous_node(pixmap, CX, CY, 24.0 * compress_p + charge * 46.0, lerp_rgb(AMBER, WHITE, 0.5 + charge * 0.5), compress_p, tf);
        let spin = time * (2.4 + charge * 5.0);
        draw_arc(pixmap, CX, CY, core_r * 1.25, spin, spin + PI * 0.7, 3.2, WHITE, compress_p * 0.68, true, tf);

        // Scaling Law exponential curve + parameter counter
        let scale_vis = smoothstep(51.0, 56.0, sec) * (1.0 - smoothstep(75.5, 79.0, sec));
        if scale_vis > 0.01 {
            let curve_p = ease_in_cubic(sub_t(sec, 53.0, 74.0));
            let gx0 = 1390.0;
            let gy0 = 760.0;
            let gw = 380.0;
            let gh = 420.0;

            draw_line(pixmap, gx0, gy0, gx0 + gw, gy0, 1.5, WHITE, scale_vis * 0.45, true, tf);
            draw_line(pixmap, gx0, gy0, gx0, gy0 - gh, 1.5, WHITE, scale_vis * 0.45, true, tf);

            let mut pb = PathBuilder::new();
            let steps = 40;
            for s in 0..=steps {
                let u = (s as f32 / steps as f32) * curve_p;
                let px = gx0 + u * gw;
                let py = gy0 - u.powf(3.2) * gh;
                if s == 0 {
                    pb.move_to(px, py);
                } else {
                    pb.line_to(px, py);
                }
            }
            if let Some(path) = pb.finish() {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                paint.blend_mode = BlendMode::Plus;
                paint.set_color(rgba(AMBER, scale_vis * 0.92));
                let stroke = Stroke {
                    width: 3.4,
                    line_cap: LineCap::Round,
                    ..Stroke::default()
                };
                pixmap.stroke_path(&path, &paint, &stroke, tf, None);
            }

            let scale_tag = if sec < 59.0 {
                "100M PARAMS"
            } else if sec < 66.0 {
                "10B PARAMS"
            } else if sec < 72.0 {
                "100B PARAMS"
            } else {
                "1 TRILLION+ PARAMS"
            };
            draw_text_centered(pixmap, scale_tag, CX, 108.0, 19.0, 6.0, 2.0, AMBER, scale_vis * 0.95, tf);
            draw_text_centered(pixmap, "SCALE", gx0 + gw * 0.5, gy0 + 28.0, 12.0, 3.5, 1.4, WHITE, scale_vis * 0.7, tf);
        }

        if charge > 0.05 {
            draw_anamorphic_flare(pixmap, CX, CY, 220.0 + charge * 780.0, 2.5 + charge * 9.0, CYAN, charge * 0.92, tf);
            draw_star_flare(pixmap, CX, CY, 60.0 + charge * 240.0, WHITE, charge * 0.92, tf);
        }
    }

    let cap_a = smoothstep(4.5, 6.0, sec) * (1.0 - smoothstep(75.0, 78.0, sec));
    draw_scene_caption(pixmap, "ACT IV : THE POWER OF ATTENTION", cap_a, WHITE);

    draw_vignette(pixmap, 0.46 * (1.0 - charge * 0.7));

    let intro_flash = 1.0 - smoothstep(0.0, 1.0, sec);
    if intro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, intro_flash), intro_flash, true);
    }
    let outro_flash = smoothstep(78.2, 79.95, sec);
    if outro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(CYAN, WHITE, outro_flash), outro_flash, true);
    }
}
