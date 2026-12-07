use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let hit_shake = if sec >= 1.5 && sec <= 4.0 {
        (-(sec - 1.5) * 2.0).exp() * 16.0
    } else if sec >= 35.0 && sec <= 38.0 {
        (-(sec - 35.0) * 2.4).exp() * 18.0
    } else {
        0.0
    };
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, hit_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    let corrupt = smoothstep(0.8, 2.5, sec);
    draw_ab_bg(pixmap, time, 0.35, lerp_rgb(AB_AI, AB_BOSS, corrupt), tf);

    let floor_y = 770.0;
    draw_line(pixmap, 120.0, floor_y, VIRTUAL_W - 120.0, floor_y, 2.5, AB_CHALK, 0.45, true, tf);

    // 1) Omega Boss hovering at top-right / center-top firing lasers & NaN!
    let boss_x = lerp(CX, CX + 320.0, smoothstep(5.0, 11.0, sec));
    let boss_y = lerp(CY - 55.0, 290.0, smoothstep(5.0, 11.0, sec));
    draw_omega_boss(pixmap, boss_x, boss_y, 145.0, corrupt, time, 1.0, tf);

    if sec >= 1.0 && sec <= 4.5 {
        draw_explosion(pixmap, boss_x, boss_y, 380.0, sub_t(sec, 1.0, 3.8), AB_BOSS, tf);
        draw_text_centered(pixmap, "NaN", boss_x, boss_y - 175.0, 22.0, 4.0, 2.2, AB_BOSS, 1.0 - sub_t(sec, 3.0, 4.5), tf);
    }

    // 2) 10..31s: Boss Sweeping Crimson Lasers & Rogue Swarm Chasing Hero!
    if sec >= 10.0 && sec < 33.0 {
        // Sweeping crimson laser beam
        let sweep = ((sec - 10.0) * 0.55).sin();
        let target_x = CX - 180.0 + sweep * 520.0;
        draw_line(pixmap, boss_x, boss_y, target_x, floor_y, 14.0, AB_BOSS, 0.55, true, tf);
        draw_line(pixmap, boss_x, boss_y, target_x, floor_y, 4.0, AB_CHALK, 0.9, true, tf);
        draw_glow_circle(pixmap, target_x, floor_y, 55.0, AB_BOSS, 0.75, tf);

        // Chasing red drones
        for d in 0..18 {
            let fd = d as f32;
            let u = (time * 0.55 + fd * 0.08).fract();
            let dx = lerp(boss_x, 220.0, u);
            let dy = lerp(boss_y, floor_y - 60.0, u) + (fd * 1.9 + time * 5.0).sin() * 65.0;
            draw_luminous_node(pixmap, dx, dy, 4.5, AB_BOSS, 0.9, tf);
        }
    }

    // 3) Hero Choreography: Knocked back -> Sprinting/Backflipping -> Cornered -> Parabolic Shield Parry!
    let (hx, hy, pose, face_r) = if sec < 6.0 {
        let p = ease_out_cubic(sub_t(sec, 1.5, 5.5));
        (lerp(CX - 160.0, 320.0, p), floor_y - 44.0 - (p * PI).sin() * 90.0, StickPose::Knockback, true)
    } else if sec < 28.0 {
        let sprint = ((sec - 6.0) * 0.45).sin();
        let x = CX - 260.0 + sprint * 360.0;
        let jump_h = ((sec * 2.2).sin().max(0.0)).powi(2) * 140.0;
        (x, floor_y - 44.0 - jump_h, if jump_h > 25.0 { StickPose::Jump } else { StickPose::Run }, (sec - 6.0).cos() >= 0.0)
    } else if sec < 34.0 {
        (lerp(CX - 260.0, 330.0, sub_t(sec, 28.0, 32.0)), floor_y - 44.0, StickPose::Run, false)
    } else {
        // Epic Shield Parry stance!
        (330.0, floor_y - 44.0, StickPose::Shield, true)
    };
    draw_stick_figure(pixmap, hx, hy, 1.35, AB_HERO, pose, time * 15.0, face_r, 1.0, tf);

    // 4) 34..45s: Giant Boss Laser Beam vs Hero's Cyan Parabolic Shield Parry!
    if sec >= 34.0 {
        let shield_x = hx + 62.0;
        let shield_y = hy - 28.0;
        // Incoming crimson mega-beam
        draw_line(pixmap, boss_x, boss_y, shield_x, shield_y, 20.0, AB_BOSS, 0.72, true, tf);
        draw_line(pixmap, boss_x, boss_y, shield_x, shield_y, 6.0, AB_CHALK, 0.95, true, tf);
        draw_glow_circle(pixmap, shield_x, shield_y, 95.0, AB_AI, 0.85, tf);

        // Deflected Cyan Counter-Beam shooting right back at Boss after sec = 38.0!
        if sec >= 38.0 {
            let ret_p = ease_out_expo(sub_t(sec, 38.0, 42.0));
            let rx = lerp(shield_x, boss_x, ret_p);
            let ry = lerp(shield_y, boss_y, ret_p);
            draw_line(pixmap, shield_x, shield_y, rx, ry, 14.0, AB_AI, 0.9, true, tf);
            draw_line(pixmap, shield_x, shield_y, rx, ry, 4.5, AB_CHALK, 1.0, true, tf);
            if ret_p > 0.9 {
                draw_explosion(pixmap, boss_x, boss_y, 340.0, sub_t(sec, 41.5, 45.0), AB_AI, tf);
            }
        }
    }

    draw_vignette(pixmap, 0.48);
}
