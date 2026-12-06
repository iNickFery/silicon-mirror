use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

const TOKEN_COUNT: usize = 7;
const WORDS: [&str; TOKEN_COUNT] = ["THE", "AI", "SEES", "ITSELF", "IN", "THE", "MIRROR"];

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 17.0;

    let charge = ease_in_cubic(sub_t(sec, 14.8, 17.0));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.06, 0.98, ease_in_out_cubic(local_t)) + charge * 0.14,
        rot_deg: 0.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.07, tf);

    let tokens_in = ease_out_expo(sub_t(sec, 0.4, 3.4));
    let compress_p = ease_in_out_cubic(sub_t(sec, 12.0, 16.2));

    let mut token_pos = Vec::with_capacity(TOKEN_COUNT);
    for i in 0..TOKEN_COUNT {
        let u = i as f32 / (TOKEN_COUNT - 1) as f32;
        let arc_x = lerp(240.0, VIRTUAL_W - 240.0, u);
        let arch = ((u - 0.5) * 2.0).powi(2) * 95.0;
        let arc_y = 845.0 - arch + (1.0 - tokens_in) * 180.0;

        let orb_a = (i as f32 / TOKEN_COUNT as f32) * TAU + time * (0.75 + charge * 2.4);
        let orb_r = lerp(240.0, 95.0, compress_p) * (1.0 - charge * 0.55);
        let orb_x = CX + orb_a.cos() * orb_r;
        let orb_y = CY + orb_a.sin() * orb_r * 0.65;

        token_pos.push((lerp(arc_x, orb_x, compress_p), lerp(arc_y, orb_y, compress_p)));
    }

    let focus_idx: usize = if sec < 8.4 { 3 } else { 6 };
    let attn_weights: [f32; TOKEN_COUNT] = if focus_idx == 3 {
        // "ITSELF" attends strongly to "AI" (1) and "SEES" (2)
        [0.32, 0.98, 0.85, 1.0, 0.22, 0.18, 0.55]
    } else {
        // "MIRROR" attends strongly to "AI" (1), "SEES" (2), and "ITSELF" (3)
        [0.24, 0.96, 0.90, 0.78, 0.45, 0.35, 1.0]
    };

    let hud_vis = smoothstep(0.9, 2.0, sec) * (1.0 - smoothstep(13.5, 15.2, sec));
    if hud_vis > 0.01 {
        let label = if sec < 4.2 {
            "04 // SELF-ATTENTION"
        } else if sec < 8.4 {
            "CONTEXT : ITSELF -> AI"
        } else if sec < 12.2 {
            "CONTEXT : MIRROR -> AI SEES"
        } else {
            "THOUGHT VECTOR COMPRESSED"
        };
        draw_text_centered(
            pixmap,
            label,
            CX,
            82.0,
            15.0,
            5.0,
            1.6,
            AMBER,
            hud_vis * 0.82,
            tf,
        );
    }

    let attn_phase = sub_t(sec, 4.0, 12.6);
    if attn_phase > 0.005 {
        let focus_p = token_pos[focus_idx];
        let arc_fade = (1.0 - smoothstep(13.5, 16.0, sec)) * smoothstep(4.0, 4.7, sec);

        if arc_fade > 0.05 && compress_p < 0.6 {
            let pillar_a = arc_fade * (1.0 - compress_p / 0.6) * 0.48;
            draw_line(
                pixmap,
                focus_p.0,
                focus_p.1 - 26.0,
                focus_p.0,
                focus_p.1 - 310.0,
                2.0,
                AMBER,
                pillar_a,
                true,
                tf,
            );
            draw_star_flare(pixmap, focus_p.0, focus_p.1, 44.0, AMBER, pillar_a * 1.4, tf);
        }

        for (i, &target_p) in token_pos.iter().enumerate() {
            if i == focus_idx {
                continue;
            }
            let w = attn_weights[i];
            let delay = (i as f32 * 0.14).min(0.9);
            let grow = ease_out_expo(sub_t(sec, 4.1 + delay, 5.5 + delay));
            if grow <= 0.01 {
                continue;
            }

            let dist = (target_p.0 - focus_p.0).abs();
            let peak_h = (165.0 + dist * 0.45) * (1.0 - compress_p * 0.55);
            let vib = (time * 9.0 + i as f32 * 1.3).sin() * (8.0 * w) * (1.0 - compress_p);

            let c1 = (lerp(focus_p.0, target_p.0, 0.25), focus_p.1 - peak_h + vib);
            let c2 = (lerp(focus_p.0, target_p.0, 0.75), target_p.1 - peak_h - vib);

            let stroke_w = 1.4 + w * 6.0;
            let alpha = (0.14 + w * 0.76) * grow * arc_fade;
            draw_gradient_cubic(
                pixmap,
                focus_p,
                c1,
                c2,
                target_p,
                stroke_w,
                AMBER,
                CYAN,
                alpha,
                true,
                tf,
            );
            if w > 0.65 {
                draw_gradient_cubic(
                    pixmap,
                    focus_p,
                    c1,
                    c2,
                    target_p,
                    stroke_w * 3.0,
                    AMBER,
                    PURPLE,
                    alpha * 0.24,
                    true,
                    tf,
                );
            }

            let spark_t = (time * (0.45 + w * 0.35) + i as f32 * 0.17).fract();
            let sp = eval_cubic(focus_p, c1, c2, target_p, spark_t);
            draw_luminous_node(
                pixmap,
                sp.0,
                sp.1,
                2.8 + w * 3.8,
                lerp_rgb(AMBER, CYAN, spark_t),
                alpha,
                tf,
            );
        }
    }

    let web_p = smoothstep(10.2, 12.6, sec) * (1.0 - smoothstep(15.2, 16.5, sec));
    if web_p > 0.01 {
        for i in 0..TOKEN_COUNT {
            for j in (i + 1)..TOKEN_COUNT {
                let p0 = token_pos[i];
                let p3 = token_pos[j];
                let lift = (130.0 + (j - i) as f32 * 48.0) * (1.0 - compress_p * 0.7);
                let c1 = (lerp(p0.0, p3.0, 0.3), p0.1.min(p3.1) - lift);
                let c2 = (lerp(p0.0, p3.0, 0.7), p0.1.min(p3.1) - lift);
                let col_a = if (i + j) % 2 == 0 { PURPLE } else { CYAN };
                let col_b = if (i + j) % 3 == 0 { AMBER } else { CYAN };
                draw_gradient_cubic(
                    pixmap,
                    p0,
                    c1,
                    c2,
                    p3,
                    1.4 + ((i + j) % 3) as f32 * 0.7,
                    col_a,
                    col_b,
                    web_p * 0.34,
                    true,
                    tf,
                );
            }
        }
    }

    let cap_scale = lerp(1.0, 0.28, compress_p) * (1.0 - charge * 0.65);
    let token_fade = 1.0 - smoothstep(16.2, 16.9, sec);
    if token_fade > 0.01 {
        for (i, &(tx, ty)) in token_pos.iter().enumerate() {
            let is_focus = i == focus_idx && sec >= 4.0 && compress_p < 0.7;
            let w = attn_weights[i];
            let col = if is_focus {
                AMBER
            } else if sec >= 4.2 && w > 0.7 {
                lerp_rgb(CYAN, AMBER, 0.35)
            } else {
                CYAN
            };

            let cw = 168.0 * cap_scale;
            let ch = 50.0 * cap_scale;
            let glow_r = if is_focus { 110.0 } else { 46.0 * (0.5 + w * 0.6) };

            draw_glow_circle(pixmap, tx, ty, glow_r, col, 0.42 * tokens_in * token_fade, tf);
            draw_rounded_rect(
                pixmap,
                tx - cw * 0.5,
                ty - ch * 0.5,
                cw,
                ch,
                ch * 0.5,
                BG_MID,
                tokens_in * token_fade * 0.65,
                false,
                tf,
            );
            draw_rounded_rect(
                pixmap,
                tx - cw * 0.5,
                ty - ch * 0.5,
                cw,
                ch,
                ch * 0.5,
                col,
                tokens_in * token_fade * if is_focus { 0.38 } else { 0.16 + w * 0.18 },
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
                2.0,
                if is_focus { AMBER } else { WHITE },
                tokens_in * token_fade * if is_focus { 0.98 } else { 0.55 + w * 0.35 },
                true,
                tf,
            );

            // Readable word inside each token capsule
            if cap_scale > 0.45 {
                let text_fade = ((cap_scale - 0.45) / 0.55).clamp(0.0, 1.0) * tokens_in * token_fade;
                draw_text_centered(
                    pixmap,
                    WORDS[i],
                    tx,
                    ty,
                    16.0 * cap_scale,
                    3.8 * cap_scale,
                    1.8 * cap_scale,
                    if is_focus { WHITE } else { lerp_rgb(WHITE, col, 0.3) },
                    text_fade * (if is_focus { 1.0 } else { 0.72 + w * 0.25 }),
                    tf,
                );
            }
        }
    }

    if compress_p > 0.05 {
        let core_r = lerp(12.0, 155.0, compress_p) * (1.0 - charge * 0.25);

        draw_glow_circle(
            pixmap,
            CX,
            CY,
            core_r * (2.6 + charge * 1.8),
            lerp_rgb(CYAN, AMBER, 0.45 + charge * 0.3),
            compress_p * 0.78,
            tf,
        );

        for ring_i in 0..5 {
            let fi = ring_i as f32;
            let yaw = time * (0.8 + fi * 0.35 + charge * 1.8) + fi * 0.7;
            let pitch = 0.55 + fi * 0.42 + time * (0.25 + charge * 0.9);
            let r_orbit = core_r * (0.72 + fi * 0.14);
            let col = match ring_i % 3 {
                0 => CYAN,
                1 => AMBER,
                _ => PURPLE,
            };

            let segs = 48;
            let mut prev = None;
            for s in 0..=segs {
                let a = (s as f32 / segs as f32) * TAU;
                let (px, py, _) = project_3d(
                    a.cos() * r_orbit,
                    a.sin() * r_orbit,
                    0.0,
                    yaw,
                    pitch,
                    1100.0,
                    1100.0,
                );
                if let Some((lx, ly)) = prev {
                    draw_line(
                        pixmap,
                        lx,
                        ly,
                        px,
                        py,
                        2.0 + charge * 1.8,
                        col,
                        compress_p * 0.75,
                        true,
                        tf,
                    );
                }
                prev = Some((px, py));
            }
        }

        draw_luminous_node(
            pixmap,
            CX,
            CY,
            24.0 * compress_p + charge * 42.0,
            lerp_rgb(AMBER, WHITE, 0.5 + charge * 0.5),
            compress_p,
            tf,
        );
        let spin = time * (2.4 + charge * 4.5);
        draw_arc(
            pixmap,
            CX,
            CY,
            core_r * 1.25,
            spin,
            spin + PI * 0.7,
            3.2,
            WHITE,
            compress_p * 0.68,
            true,
            tf,
        );

        if charge > 0.05 {
            draw_anamorphic_flare(
                pixmap,
                CX,
                CY,
                220.0 + charge * 720.0,
                2.5 + charge * 8.0,
                CYAN,
                charge * 0.9,
                tf,
            );
            draw_star_flare(
                pixmap,
                CX,
                CY,
                60.0 + charge * 220.0,
                WHITE,
                charge * 0.9,
                tf,
            );
        }
    }

    let cap_a = smoothstep(0.8, 1.8, sec) * (1.0 - smoothstep(15.2, 16.4, sec));
    draw_scene_caption(pixmap, "ACT IV : CONTEXT & SELF-ATTENTION", cap_a, WHITE);

    draw_vignette(pixmap, 0.46 * (1.0 - charge * 0.7));

    let intro_flash = 1.0 - smoothstep(0.0, 0.85, sec);
    if intro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(AMBER, WHITE, intro_flash), intro_flash, true);
    }

    let outro_flash = smoothstep(16.25, 16.98, sec);
    if outro_flash > 0.005 {
        draw_screen_overlay(pixmap, lerp_rgb(CYAN, WHITE, outro_flash), outro_flash, true);
    }
}
