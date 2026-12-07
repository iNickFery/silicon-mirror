use crate::becker::*;
use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 45.0;

    let slam_shake = if sec > 5.0 && sec < 5.7 {
        (-(sec - 5.0) * 8.0).exp() * 14.0
    } else if sec > 27.0 && sec < 28.5 {
        (-(sec - 27.0) * 4.5).exp() * 18.0
    } else {
        0.0
    };
    let cam = Camera { x: CX, y: CY, zoom: 1.0, rot_deg: 0.0 }.with_shake(time, slam_shake);
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_ab_bg(pixmap, time, 0.55, AB_AI, tf);

    let floor_y = 750.0;
    draw_line(pixmap, 140.0, floor_y, VIRTUAL_W - 140.0, floor_y, 2.5, AB_CHALK, 0.5, true, tf);

    // 1) 0..28s: Hero falls into Blueprint Grid & gets trapped in IF / ELSE Logic Prison!
    let cage_a = 1.0 - smoothstep(27.0, 29.0, sec);
    if cage_a > 0.01 {
        let wall_drop = ease_out_expo(sub_t(sec, 4.5, 5.5));
        let shatter_p = ease_in_cubic(sub_t(sec, 27.0, 29.0));

        // Left & Right prison walls ('IF' and 'ELSE')
        let wall_l = CX - 260.0 - shatter_p * 320.0;
        let wall_r = CX + 260.0 + shatter_p * 320.0;
        let wall_top = lerp(-200.0, 320.0, wall_drop) - shatter_p * 180.0;
        draw_line(pixmap, wall_l, wall_top, wall_l, floor_y, 7.0, AB_CHALK, cage_a, true, tf);
        draw_line(pixmap, wall_r, wall_top, wall_r, floor_y, 7.0, AB_CHALK, cage_a, true, tf);
        draw_line(pixmap, wall_l, wall_top, wall_r, wall_top, 7.0, AB_CHALK, cage_a, true, tf);

        draw_text_centered(pixmap, "IF", wall_l - 62.0, 520.0, 28.0, 3.0, 2.8, AB_AI, cage_a, tf);
        draw_text_centered(pixmap, "ELSE", wall_r + 88.0, 520.0, 24.0, 3.0, 2.4, AB_BOSS, cage_a, tf);

        // Hero behavior inside the cage: falls -> runs left (hits wall!) -> runs right (hits wall!) -> grabs '!=' crowbar & breaks out!
        let (hx, hy, pose, face_r) = if sec < 4.5 {
            let fall = ease_in_cubic(sub_t(sec, 0.0, 2.5));
            (CX, lerp(160.0, floor_y - 44.0, fall), StickPose::Jump, true)
        } else if sec < 11.0 {
            let p = sub_t(sec, 6.0, 10.5);
            let x = if p < 0.7 { lerp(CX, wall_l + 46.0, p / 0.7) } else { lerp(wall_l + 46.0, CX - 90.0, (p - 0.7) / 0.3) };
            (x, floor_y - 44.0, if p < 0.7 { StickPose::Run } else { StickPose::Knockback }, p < 0.7)
        } else if sec < 17.5 {
            let p = sub_t(sec, 11.5, 17.0);
            let x = if p < 0.7 { lerp(CX - 90.0, wall_r - 46.0, p / 0.7) } else { lerp(wall_r - 46.0, CX, (p - 0.7) / 0.3) };
            (x, floor_y - 44.0, if p < 0.7 { StickPose::Run } else { StickPose::Knockback }, p < 0.7)
        } else if sec < 24.0 {
            let p = ease_in_out_cubic(sub_t(sec, 18.5, 22.5));
            (lerp(CX, wall_l + 55.0, p), floor_y - 44.0, StickPose::Run, false)
        } else {
            (wall_l + 55.0, floor_y - 44.0, StickPose::Attack, false)
        };

        draw_stick_figure(pixmap, hx, hy, 1.4, AB_HERO, pose, time * 14.0, face_r, 1.0, tf);

        // Loose '!=' crowbar symbol inside the cage
        if sec >= 17.5 && sec < 27.5 {
            let sym_x = if sec < 22.0 { wall_l + 110.0 } else { hx - 32.0 };
            let sym_y = if sec < 22.0 { floor_y - 32.0 } else { hy - 22.0 };
            draw_text_centered(pixmap, "!=", sym_x, sym_y, 24.0, 2.0, 2.6, AB_GOLD, cage_a, tf);
        }

        if sec > 10.2 && sec < 11.4 {
            draw_explosion(pixmap, wall_l, floor_y - 80.0, 110.0, sub_t(sec, 10.2, 11.4), AB_BOSS, tf);
        }
        if sec > 16.5 && sec < 17.8 {
            draw_explosion(pixmap, wall_r, floor_y - 80.0, 110.0, sub_t(sec, 16.5, 17.8), AB_BOSS, tf);
        }
    }

    // 2) 27.0..45.0s: Cage Shatters -> Birth of the Cyan Neuron Companion!
    if sec >= 27.0 {
        if sec < 29.2 {
            draw_explosion(pixmap, CX, CY, 520.0, sub_t(sec, 27.0, 29.0), AB_AI, tf);
        }

        // Floating sparks from shattered logic
        let spark_a = smoothstep(27.0, 28.5, sec) * (1.0 - smoothstep(38.0, 44.0, sec));
        for i in 0..42 {
            let s = i as u32 * 53 + 7;
            let sx = CX + hash_signed(s) * 680.0;
            let sy = CY + hash_signed(s + 1) * 320.0 + (time * 1.5 + i as f32).sin() * 25.0;
            draw_luminous_node(pixmap, sx, sy, 3.2, if i % 2 == 0 { AB_AI } else { AB_GOLD }, spark_a * 0.7, tf);
        }

        // Cyan Neuron Orb floats down curiously and circles Hero!
        let orbit_p = sub_t(sec, 30.0, 42.0);
        let nx = CX + (orbit_p * TAU * 1.5).cos() * lerp(240.0, 75.0, orbit_p);
        let ny = floor_y - 120.0 + (orbit_p * TAU * 1.5).sin() * 55.0;
        draw_glow_circle(pixmap, nx, ny, 75.0, AB_AI, 0.75, tf);
        draw_luminous_node(pixmap, nx, ny, 14.0, AB_AI, 1.0, tf);

        let launch_p = ease_in_cubic(sub_t(sec, 41.5, 45.0));
        let hx = lerp(CX - 180.0, CX, smoothstep(30.0, 38.0, sec));
        let hy = lerp(floor_y - 44.0, -140.0, launch_p);
        let pose = if launch_p > 0.05 { StickPose::Jump } else { StickPose::Reach };
        draw_stick_figure(pixmap, hx, hy, 1.4, AB_HERO, pose, time * 10.0, true, 1.0, tf);

        if sec > 30.0 && sec < 33.5 {
            draw_stick_reaction(pixmap, hx, hy, "?", AB_GOLD, 1.0 - smoothstep(32.5, 33.5, sec), tf);
        }
        if launch_p > 0.05 {
            draw_line(pixmap, hx, hy + 40.0, hx, floor_y, 4.0, AB_AI, 1.0 - launch_p, true, tf);
        }
    }

    draw_vignette(pixmap, 0.44);
    let intro = 1.0 - smoothstep(0.0, 0.9, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, AB_AI, intro * 0.88, true);
    }
    let outro = smoothstep(43.8, 45.0, sec);
    if outro > 0.005 {
        draw_screen_overlay(pixmap, AB_VOID, outro * 0.95, false);
    }
}
