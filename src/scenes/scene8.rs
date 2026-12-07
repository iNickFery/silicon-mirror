use crate::engine::*;
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

pub fn render(pixmap: &mut Pixmap, local_t: f32, time: f32) {
    let sec = local_t * 30.0;

    let galaxy_p = ease_in_out_cubic(sub_t(sec, 23.0, 29.0));
    let cam = Camera {
        x: CX,
        y: CY,
        zoom: lerp(1.0, 0.76, galaxy_p),
        rot_deg: galaxy_p * 8.0,
    };
    let tf = cam.to_transform(pixmap.width(), pixmap.height());

    draw_background(pixmap, time, 0.07 * (1.0 - galaxy_p * 0.5), tf);
    draw_act_card(pixmap, "ACT VIII", "PLANETARY & COSMIC SCALE", sec, PURPLE);

    // 1) 2.5..13.5s: 3D Rotating Earth Sphere + Intercontinental Fiber-Optic Data Arcs
    let earth_a = smoothstep(2.4, 3.6, sec) * (1.0 - smoothstep(12.2, 13.5, sec));
    if earth_a > 0.01 {
        let yaw = time * 0.38;
        let pitch = 0.32;
        let r = 240.0;
        let fov = 950.0;
        let cam_dist = 980.0;

        draw_glow_circle(pixmap, CX, CY, 310.0, CYAN, earth_a * 0.25, tf);

        // Latitude rings
        for lat_i in -3..=3 {
            let lat = (lat_i as f32 / 4.0) * (PI * 0.5);
            let ring_r = r * lat.cos();
            let ring_y = r * lat.sin();
            let segs = 40;
            let mut prev = None;
            for s in 0..=segs {
                let lon = (s as f32 / segs as f32) * TAU;
                let p = project_3d(lon.cos() * ring_r, ring_y, lon.sin() * ring_r, yaw, pitch, fov, cam_dist);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, p.0, p.1, 1.1, CYAN, earth_a * 0.28, true, tf);
                }
                prev = Some((p.0, p.1));
            }
        }

        // Longitude meridians
        for lon_i in 0..8 {
            let lon = (lon_i as f32 / 8.0) * PI;
            let segs = 32;
            let mut prev = None;
            for s in 0..=segs {
                let lat = lerp(-PI * 0.5, PI * 0.5, s as f32 / segs as f32);
                let p = project_3d(lat.cos() * lon.cos() * r, lat.sin() * r, lat.cos() * lon.sin() * r, yaw, pitch, fov, cam_dist);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, p.0, p.1, 1.1, PURPLE, earth_a * 0.24, true, tf);
                }
                prev = Some((p.0, p.1));
            }
        }

        // Glowing surface data nodes & orbital fiber arcs
        for hub in 0..14 {
            let fh = hub as f32;
            let lat1 = hash_signed(hub * 31 + 3) * 1.1;
            let lon1 = hash_f32(hub * 31 + 4) * TAU;
            let lat2 = hash_signed(hub * 31 + 9) * 1.1;
            let lon2 = lon1 + 1.4;

            let p1 = project_3d(lat1.cos() * lon1.cos() * r, lat1.sin() * r, lat1.cos() * lon1.sin() * r, yaw, pitch, fov, cam_dist);
            let p2 = project_3d(lat2.cos() * lon2.cos() * r, lat2.sin() * r, lat2.cos() * lon2.sin() * r, yaw, pitch, fov, cam_dist);
            draw_luminous_node(pixmap, p1.0, p1.1, 4.2, AMBER, earth_a * 0.9, tf);
            let mid_x = (p1.0 + p2.0) * 0.5;
            let mid_y = (p1.1 + p2.1) * 0.5 - 85.0;
            draw_gradient_cubic(pixmap, (p1.0, p1.1), (mid_x, mid_y), (mid_x, mid_y), (p2.0, p2.1), 1.6, CYAN, AMBER, earth_a * 0.55, true, tf);
            let sp = eval_cubic((p1.0, p1.1), (mid_x, mid_y), (mid_x, mid_y), (p2.0, p2.1), (time * 0.7 + fh * 0.13).fract());
            draw_luminous_node(pixmap, sp.0, sp.1, 3.2, WHITE, earth_a * 0.9, tf);
        }

        draw_text_centered(pixmap, "PLANETARY NEURAL NETWORK", CX, 94.0, 16.0, 5.0, 1.7, CYAN, earth_a * 0.94, tf);
    }

    // 2) 12.6..24.2s: 3D Dyson Computational Star Sphere
    let dyson_a = smoothstep(12.6, 14.0, sec) * (1.0 - smoothstep(22.6, 24.4, sec));
    if dyson_a > 0.01 {
        draw_glow_circle(pixmap, CX, CY, 195.0, AMBER, dyson_a * 0.65, tf);
        draw_luminous_node(pixmap, CX, CY, 34.0, WHITE, dyson_a, tf);
        draw_anamorphic_flare(pixmap, CX, CY, 440.0 * dyson_a, 3.0, AMBER, dyson_a * 0.6, tf);

        for ring in 0..8 {
            let fr = ring as f32;
            let r_orb = 140.0 + fr * 26.0;
            let yaw = time * (0.45 + fr * 0.14) + fr * 0.6;
            let pitch = 0.4 + fr * 0.38 + time * 0.18;
            let col = match ring % 3 { 0 => AMBER, 1 => CYAN, _ => PURPLE };
            let segs = 48;
            let mut prev = None;
            for s in 0..=segs {
                let a = (s as f32 / segs as f32) * TAU;
                let p = project_3d(a.cos() * r_orb, a.sin() * r_orb, 0.0, yaw, pitch, 1050.0, 1050.0);
                if let Some((lx, ly)) = prev {
                    draw_line(pixmap, lx, ly, p.0, p.1, 2.0, col, dyson_a * 0.78, true, tf);
                }
                prev = Some((p.0, p.1));
            }
            // Orbiting collector node on each Dyson ring
            let na = time * (1.1 + fr * 0.25) + fr;
            let np = project_3d(na.cos() * r_orb, na.sin() * r_orb, 0.0, yaw, pitch, 1050.0, 1050.0);
            draw_luminous_node(pixmap, np.0, np.1, 5.2, WHITE, dyson_a, tf);
        }

        draw_text_centered(pixmap, "HARVESTING STARLIGHT FOR THOUGHT", CX, 94.0, 16.0, 5.0, 1.7, AMBER, dyson_a * 0.94, tf);
    }

    // 3) 23.0..30.0s: Knowledge Galaxy Emergence -> exact handoff to Scene 9
    if galaxy_p > 0.01 {
        let count = 260usize;
        let golden_angle = 2.3999632;
        let curl_amp = (galaxy_p * PI).sin() * 28.0;

        draw_glow_circle(pixmap, CX, CY, 340.0 * galaxy_p, PURPLE, 0.32 * galaxy_p, tf);
        draw_glow_circle(pixmap, CX, CY, 160.0 * galaxy_p, CYAN, 0.42 * galaxy_p, tf);

        for i in 0..count {
            let fi = i as f32;
            let a = fi * golden_angle + time * 0.25;
            let r = (fi + 1.0).sqrt() * 44.0 * lerp(1.5, 1.0, galaxy_p);
            let bx = CX + a.cos() * r;
            let by = CY + a.sin() * r * 0.86;
            let (fx, fy) = curl_flow(bx, by, time);
            let gx = bx + fx * curl_amp;
            let gy = by + fy * curl_amp;

            let col = match i % 3 { 0 => CYAN, 1 => AMBER, _ => PURPLE };
            let pr = lerp(2.2, 5.2, 1.0 - fi / count as f32);
            draw_bokeh_node(pixmap, gx, gy, pr, 0.82 + 0.36 * a.sin(), col, galaxy_p * 0.9, tf);

            if i >= 13 && i % 2 == 0 {
                let fp = (i - 13) as f32;
                let a2 = fp * golden_angle + time * 0.25;
                let r2 = (fp + 1.0).sqrt() * 44.0 * lerp(1.5, 1.0, galaxy_p);
                let bx2 = CX + a2.cos() * r2;
                let by2 = CY + a2.sin() * r2 * 0.86;
                let (fx2, fy2) = curl_flow(bx2, by2, time);
                draw_line(pixmap, gx, gy, bx2 + fx2 * curl_amp, by2 + fy2 * curl_amp, 1.1, col, galaxy_p * 0.22, true, tf);
            }
        }
    }

    draw_scene_caption(pixmap, "ACT VIII : PLANETARY & COSMIC SCALE", smoothstep(2.5, 4.0, sec) * (1.0 - smoothstep(28.5, 29.8, sec)), WHITE);
    draw_vignette(pixmap, 0.46);

    let intro = 1.0 - smoothstep(0.0, 0.6, sec);
    if intro > 0.005 {
        draw_screen_overlay(pixmap, BG_DEEP, intro * 0.9, false);
    }
}
