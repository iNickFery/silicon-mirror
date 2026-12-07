use crate::becker::*;
use crate::engine::*;
use std::f32::consts::TAU;
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let pull_back = ease_in_out_cubic(sub_t(sec, 30.0, 44.0));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.12, 0.52, pull_back),
        rot_deg: pull_back * 6.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.22 * (1.0 - pull_back), AB_PURPLE, tf);

    // 1) 0..24s: Hero & Teal AI racing side-by-side through Rotating 4D Tesseracts!
    if sec < 25.0 {
        let ta = smoothstep(0.5, 2.5, sec) * (1.0 - smoothstep(21.5, 24.5, sec));
        draw_tesseract_4d(pixmap, CX - 340.0, CY - 80.0, 145.0, time, AB_AI, ta * 0.85, tf);
        draw_tesseract_4d(pixmap, CX + 340.0, CY - 80.0, 145.0, -time * 0.85, AB_PURPLE, ta * 0.85, tf);

        let track_y = 720.0;
        draw_line(pixmap, 120.0, track_y, VIRTUAL_W - 120.0, track_y, 3.0, AB_AI, ta * 0.6, true, tf);
        let run_x = lerp(220.0, VIRTUAL_W - 220.0, sub_t(sec, 1.0, 22.0));
        draw_stick_figure(pixmap, run_x, track_y - 44.0, 1.25, AB_HERO, StickPose::Run, time * 15.0, true, ta, tf);
        draw_stick_figure(pixmap, run_x - 85.0, track_y - 44.0, 1.25, AB_AI, StickPose::Run, time * 15.0 + 1.2, true, ta, tf);
    }

    // 2) 18..45s: Cosmic Dyson Observatory -> Pulls Back into Vast Galaxy & Snaps to Mirror Axis!
    if sec >= 18.0 {
        let da = smoothstep(18.0, 21.0, sec);
        let collapse = ease_in_cubic(sub_t(sec, 38.0, 45.0));

        draw_glow_circle(pixmap, CX, CY, 240.0 * (1.0 - collapse * 0.5), AB_GOLD, da * 0.55, tf);
        draw_luminous_node(pixmap, CX, CY, 28.0 * (1.0 - collapse * 0.4), AB_CHALK, da, tf);

        for ring in 0..7 {
            let fr = ring as f32;
            let r_orb = (140.0 + fr * 48.0) * (1.0 - collapse * 0.85);
            let yaw = time * (0.45 + fr * 0.14) + fr * 0.6;
            let pitch = 0.4 + fr * 0.36 + time * 0.18;
            let col = match ring % 3 { 0 => AB_AI, 1 => AB_GOLD, _ => AB_PURPLE };
            let mut prev = None;
            for s in 0..=44 {
                let a = (s as f32 / 44.0) * TAU;
                let p = project_3d(a.cos() * r_orb, a.sin() * r_orb, 0.0, yaw, pitch, 1050.0, 1050.0);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, p.0, p.1, 2.0, col, da * 0.72 * (1.0 - collapse * 0.5), true, tf);
                }
                prev = Some((p.0, p.1));
            }
        }

        // Cosmic spiral stars visible as camera pulls far out!
        if pull_back > 0.05 {
            for i in 0..180 {
                let fi = i as f32;
                let a = fi * 2.3999632 + time * 0.2;
                let r = (fi + 1.0).sqrt() * 58.0 * (1.0 - collapse * 0.8);
                let col = match i % 3 { 0 => AB_AI, 1 => AB_GOLD, _ => AB_PURPLE };
                draw_luminous_node(pixmap, CX + a.cos() * r, CY + a.sin() * r * 0.82, 3.6, col, pull_back * 0.85, tf);
            }
        }
    }

    draw_vignette(pixmap, 0.46);
    let intro = 1.0 - smoothstep(0.0, 0.8, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, intro, false);
    }
    let outro = smoothstep(43.2, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_CHALK, outro * 0.85, true);
    }
}
