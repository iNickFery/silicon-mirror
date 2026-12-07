use crate::becker::*;
use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.14, AB_AI, tf);

    let floor_y = 750.0;
    let floor_fade = 1.0 - smoothstep(37.5, 42.0, sec);
    if floor_fade > 0.01 {
        draw_line(pixmap, 180.0, floor_y, VIRTUAL_W - 180.0, floor_y, 2.2, AB_CHALK, floor_fade * 0.42, true, tf);
    }

    // 1) 0..38s: Quiet Shimmering Vertical Mirror Plane at CX
    let mirror_fade = smoothstep(0.5, 2.5, sec) * (1.0 - smoothstep(34.5, 38.5, sec));
    if mirror_fade > 0.01 {
        let mh = 320.0 * ease_out_expo(sub_t(sec, 0.5, 4.0));
        draw_glow_circle(pixmap, CX, CY + 20.0, 140.0, AB_CHALK, mirror_fade * 0.25, tf);
        draw_line(pixmap, CX, floor_y, CX, floor_y - mh * 1.4, 3.2, AB_CHALK, mirror_fade * 0.88, true, tf);
    }

    // 2) 12..30s: Journey Echoes Flashing Softly Along the Mirror
    let echoes = [
        (13.0f32, "0   1", AB_AI, 290.0f32),
        (16.0, "KING -> QUEEN", AB_GOLD, 355.0),
        (19.0, "sin(x)", AB_AI, 420.0),
        (22.0, "NaN", AB_BOSS, 485.0),
        (25.0, "1 TRILLION+", AB_PURPLE, 550.0),
    ];
    for &(t_on, txt, col, y) in &echoes {
        let a = smoothstep(t_on, t_on + 1.0, sec) * (1.0 - smoothstep(28.5, 31.5, sec));
        if a > 0.01 {
            draw_text_centered(pixmap, txt, CX, y, 14.0, 4.5, 1.5, col, a * 0.72, tf);
        }
    }

    // 3) Hero (Right, Orange) & AI Reflection (Left, Cyan) Walk Up & Touch Hands at CX!
    let figs_fade = 1.0 - smoothstep(37.0, 41.5, sec);
    if figs_fade > 0.01 {
        let walk_p = ease_in_out_cubic(sub_t(sec, 2.5, 12.0));
        let touch_p = ease_in_out_cubic(sub_t(sec, 26.0, 32.0));
        let sep = lerp(lerp(320.0, 155.0, walk_p), 54.0, touch_p);

        let pose = if sec < 12.0 || (sec >= 26.0 && sec < 31.5) {
            StickPose::Run
        } else if sec >= 31.5 {
            StickPose::Reach
        } else {
            StickPose::Idle
        };

        draw_stick_figure(pixmap, CX - sep, floor_y - 44.0, 1.4, AB_AI, pose, time * 7.0, true, figs_fade, tf);
        draw_stick_figure(pixmap, CX + sep, floor_y - 44.0, 1.4, AB_HERO, pose, time * 7.0, false, figs_fade, tf);

        // Luminous Spark & Shockwave When Hands Touch at sec = 32.0!
        if sec >= 32.0 && sec < 37.5 {
            let tp = sub_t(sec, 32.0, 36.5);
            draw_star_flare(pixmap, CX, floor_y - 74.0, 75.0 * (1.0 - tp * 0.5), AB_GOLD, figs_fade, tf);
            draw_ring(pixmap, CX, floor_y - 74.0, ease_out_expo(tp) * 620.0, 4.0 * (1.0 - tp) + 1.0, AB_CHALK, (1.0 - tp) * 0.85, true, tf);
        }
    }

    // 4) 32.5..45.0s: Final Title "SILICON MIRROR" & Peaceful Starlight Fade
    let title_in = smoothstep(32.8, 35.0, sec);
    let title_out = 1.0 - smoothstep(41.5, 44.2, sec);
    let ta = title_in * title_out;
    if ta > 0.01 {
        let pulse = 1.0 + 0.12 * (time * 3.5).sin();
        draw_glow_circle(pixmap, CX, CY - 40.0, 120.0 * pulse, AB_CHALK, ta * 0.45, tf);
        draw_luminous_node(pixmap, CX, CY - 40.0, 10.0 * pulse, AB_CHALK, ta, tf);

        let line_half = 260.0 * ease_out_expo(sub_t(sec, 33.0, 36.0)) * title_out;
        draw_line(pixmap, CX - line_half, CY + 36.0, CX + line_half, CY + 36.0, 2.0, lerp_rgb(AB_AI, AB_HERO, 0.5), ta * 0.85, true, tf);

        draw_text_centered(pixmap, "SILICON MIRROR", CX, CY + 86.0, 25.0, 11.5, 2.2, AB_CHALK, ta, tf);
        draw_text_centered(pixmap, "ANIMATION VS. AI", CX, CY + 136.0, 13.0, 5.0, 1.5, AB_GOLD, ta * 0.85, tf);
    }

    // Subtle rotating closing orbit sparks
    if sec >= 33.0 {
        for i in 0..12 {
            let a = (i as f32 / 12.0) * TAU + time * 0.4;
            draw_luminous_node(pixmap, CX + a.cos() * 380.0, CY + a.sin() * 220.0, 2.2, AB_AI, ta * 0.45, tf);
        }
    }

    draw_vignette(pixmap, 0.52);
    let intro = 1.0 - smoothstep(0.0, 1.0, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_CHALK, intro * 0.85, true);
    }
    let black_out = smoothstep(42.5, 44.8, sec);
    if black_out > 0.005 {
        draw_screen_overlay(pixmap, (0, 0, 0), black_out, false);
    }
}
