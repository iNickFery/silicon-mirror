use crate::becker::*;
use crate::engine::*;
use std::f32::consts::PI;
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.2, AB_AI, tf);

    let floor_y = 760.0;
    draw_line(pixmap, 140.0, floor_y, VIRTUAL_W - 140.0, floor_y, 2.2, AB_CHALK, 0.38, true, tf);

    // 1) 0..20s: Hero slowly walks to the trembling fallen core & heals it with a Golden Harmonic Wave!
    let walk_p = ease_out_cubic(sub_t(sec, 1.5, 8.5));
    let hx = lerp(380.0, CX - 110.0, walk_p);
    let hy = if sec > 36.0 {
        lerp(floor_y - 44.0, -140.0, ease_in_cubic(sub_t(sec, 36.0, 45.0)))
    } else {
        floor_y - 44.0
    };
    let hpose = if sec < 8.5 {
        StickPose::Run
    } else if sec < 20.0 {
        StickPose::Reach
    } else if sec > 36.0 {
        StickPose::Jump
    } else {
        StickPose::Idle
    };
    draw_stick_figure(pixmap, hx, hy, 1.35, AB_HERO, hpose, time * 7.0, true, 1.0, tf);

    // Core healing -> reborn as Teal AI Stick Figure!
    let heal_p = ease_in_out_cubic(sub_t(sec, 10.0, 21.0));
    let core_x = CX + 110.0;
    if sec < 22.0 {
        let jitter = (1.0 - heal_p) * (time * 32.0).sin() * 6.0;
        let col = lerp_rgb(AB_BOSS, AB_AI, heal_p);
        draw_glow_circle(pixmap, core_x + jitter, floor_y - 32.0, 85.0, col, 0.65, tf);
        draw_luminous_node(pixmap, core_x + jitter, floor_y - 32.0, 14.0, col, 1.0, tf);
    }

    // Golden Harmonic Standing Wave drawn by Hero between them
    if sec >= 9.5 && sec < 28.0 {
        let wa = smoothstep(9.5, 11.5, sec) * (1.0 - smoothstep(24.0, 28.0, sec));
        for k in 0..32 {
            let u = k as f32 / 31.0;
            let wx = lerp(hx + 45.0, core_x - 20.0, u);
            let wy = floor_y - 60.0 + (u * PI * 3.0).sin() * (time * 4.0).cos() * 24.0;
            draw_luminous_node(pixmap, wx, wy, 2.8, AB_GOLD, wa * 0.85, tf);
        }
    }

    // 2) 20..45s: Reborn Teal AI Stick Figure rises -> builds glowing bridge & paper plane with Hero -> launch skyward!
    if sec >= 20.0 {
        let rise_p = ease_out_back(sub_t(sec, 20.0, 23.0));
        let ay = if sec > 36.0 {
            lerp(floor_y - 44.0, -140.0, ease_in_cubic(sub_t(sec, 36.0, 45.0)))
        } else {
            lerp(floor_y, floor_y - 44.0, rise_p)
        };
        let apose = if sec > 36.0 {
            StickPose::Jump
        } else if sec > 25.0 && sec < 33.0 {
            StickPose::Reach
        } else {
            StickPose::Idle
        };
        draw_stick_figure(pixmap, core_x, ay, 1.35 * rise_p.clamp(0.1, 1.0), AB_AI, apose, time * 7.0, false, smoothstep(20.0, 21.5, sec), tf);

        // Glowing math paper-plane soaring between them!
        if sec >= 25.0 && sec < 36.0 {
            let pp = sub_t(sec, 25.0, 35.0);
            let px = lerp(core_x - 30.0, hx + 20.0, (pp * 1.4).min(1.0));
            let py = floor_y - 120.0 - (pp * PI).sin() * 140.0;
            draw_arrow(pixmap, px + 32.0, py, px - 28.0, py - 8.0, 3.0, 14.0, AB_AI, 1.0 - smoothstep(33.5, 35.5, sec), tf);
        }
    }

    draw_vignette(pixmap, 0.45);
    let intro = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, intro, false);
    }
    let outro = smoothstep(43.5, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, outro, false);
    }
}
