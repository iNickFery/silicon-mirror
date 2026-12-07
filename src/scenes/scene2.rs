use crate::becker::*;
use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(0.95, 1.15, ease_in_out_cubic(sub_t(sec, 20.0, 38.0))),
        rot_deg: 0.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.25, AB_PURPLE, tf);

    let yaw = 0.4 + sec * 0.09;
    let pitch = 0.26 + (time * 0.3).sin() * 0.06;
    let fov = 920.0;
    let cam_dist = 980.0;

    // 3D Coordinate Axes snapping into void
    let axes_a = smoothstep(0.5, 3.0, sec);
    let len = 380.0 * ease_out_expo(sub_t(sec, 0.5, 3.5));
    for &(p_a, p_b, col) in &[
        ((-len, 0.0, 0.0), (len, 0.0, 0.0), AB_AI),
        ((0.0, -len, 0.0), (0.0, len, 0.0), AB_PURPLE),
        ((0.0, 0.0, -len), (0.0, 0.0, len), AB_GOLD),
    ] {
        let a = project_3d(p_a.0, p_a.1, p_a.2, yaw, pitch, fov, cam_dist);
        let b = project_3d(p_b.0, p_b.1, p_b.2, yaw, pitch, fov, cam_dist);
        draw_line(pixmap, a.0, a.1, b.0, b.1, 2.0, col, axes_a * 0.48, true, tf);
    }

    // Floating 3D semantic dust nodes
    for i in 0..84 {
        let s = i as u32 * 43 + 7;
        let th = hash_f32(s) * TAU;
        let ph = (hash_f32(s + 1) * 2.0 - 1.0).acos();
        let rad = 75.0 + hash_f32(s + 2) * 195.0;
        let p = project_3d(rad * ph.sin() * th.cos(), rad * ph.cos(), rad * ph.sin() * th.sin(), yaw, pitch, fov, cam_dist);
        let col = match i % 3 { 0 => AB_AI, 1 => AB_PURPLE, _ => AB_GOLD };
        draw_luminous_node(pixmap, p.0, p.1, 3.2 * p.2, col, axes_a * 0.5, tf);
    }

    // 1) 0..22s: Hero floating in 3D space -> grabs Velocity Vector Arrow & rides it!
    if sec < 23.0 {
        let ride_p = ease_in_out_cubic(sub_t(sec, 7.0, 20.0));
        let (hx, hy) = if sec < 7.0 {
            let fall = ease_out_cubic(sub_t(sec, 0.0, 4.0));
            (CX - 220.0, lerp(140.0, CY, fall))
        } else {
            let a = ride_p * TAU * 1.2;
            (CX + a.cos() * 260.0, CY + (a * 2.0).sin() * 140.0)
        };
        let pose = if sec < 7.0 { StickPose::Float } else { StickPose::Surf };
        let h_fade = 1.0 - smoothstep(21.5, 23.0, sec);
        draw_stick_figure(pixmap, hx, hy, 1.3, AB_HERO, pose, time * 8.0, true, h_fade, tf);

        // Glowing Vector Rocket Arrow beneath Hero's feet
        if sec >= 6.0 {
            draw_arrow(pixmap, hx - 60.0, hy + 46.0, hx + 85.0, hy + 46.0, 4.5, 16.0, AB_AI, h_fade, tf);
        }
    }

    // 2) 21..45s: Hero grabs MAN->WOMAN vector javelin & throws it onto KING -> QUEEN!
    if sec >= 21.0 {
        let va = smoothstep(21.0, 23.0, sec);
        let p_man = project_3d(-165.0, 95.0, 55.0, yaw, pitch, fov, cam_dist);
        let p_woman = project_3d(135.0, 95.0, -45.0, yaw, pitch, fov, cam_dist);
        let p_king = project_3d(-145.0, -115.0, 75.0, yaw, pitch, fov, cam_dist);
        let p_queen = project_3d(155.0, -115.0, -25.0, yaw, pitch, fov, cam_dist);

        let v1 = ease_out_cubic(sub_t(sec, 24.0, 28.5));
        if v1 > 0.01 {
            draw_arrow(pixmap, p_man.0, p_man.1, lerp(p_man.0, p_woman.0, v1), lerp(p_man.1, p_woman.1, v1), 4.2, 15.0, AB_AI, va, tf);
        }

        let carry_p = ease_in_out_cubic(sub_t(sec, 29.0, 35.0));
        let v2 = ease_out_cubic(sub_t(sec, 34.5, 38.0));
        if v2 > 0.01 {
            draw_arrow(pixmap, p_king.0, p_king.1, lerp(p_king.0, p_queen.0, v2), lerp(p_king.1, p_queen.1, v2), 5.0, 16.0, AB_GOLD, va, tf);
        }

        let hx = lerp(p_man.0 - 45.0, p_king.0 - 45.0, carry_p);
        let hy = lerp(p_man.1 - 15.0, p_king.1 - 15.0, carry_p);
        let hpose = if sec > 38.0 { StickPose::Jump } else if sec > 33.5 { StickPose::Attack } else { StickPose::Run };
        draw_stick_figure(pixmap, hx, hy, 1.15, AB_HERO, hpose, time * 12.0, true, va, tf);

        for &(pt, word, col, vis) in &[
            (p_man, "MAN", AB_AI, smoothstep(21.5, 23.0, sec)),
            (p_woman, "WOMAN", AB_PURPLE, smoothstep(22.5, 24.0, sec)),
            (p_king, "KING", AB_CHALK, smoothstep(23.5, 25.0, sec)),
            (p_queen, "QUEEN", AB_GOLD, smoothstep(37.5, 39.0, sec)),
        ] {
            if vis <= 0.01 { continue; }
            draw_luminous_node(pixmap, pt.0, pt.1, if word == "QUEEN" { 13.0 } else { 8.0 }, col, va * vis, tf);
            draw_text_centered(pixmap, word, pt.0, pt.1 - 28.0, 14.0, 3.5, 1.7, col, va * vis, tf);
        }

        if sec >= 37.5 && sec < 40.5 {
            draw_explosion(pixmap, p_queen.0, p_queen.1, 240.0, sub_t(sec, 37.5, 40.5), AB_GOLD, tf);
        }
        if sec >= 38.0 {
            draw_text_centered(pixmap, "KING - MAN + WOMAN = QUEEN", CX, 86.0, 17.0, 5.0, 1.8, AB_GOLD, smoothstep(38.0, 39.5, sec), tf);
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
