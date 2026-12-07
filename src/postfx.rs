use crate::engine::{clamp01, hash_u32, smoothstep};
use tiny_skia::Pixmap;

#[inline]
pub fn bloom_for_time(t: f32) -> f32 {
    let f_ch1 = smoothstep(71.5, 73.0, t) * (1.0 - smoothstep(73.0, 75.5, t));
    let f_ch3 = smoothstep(177.0, 180.0, t) * (1.0 - smoothstep(180.0, 182.0, t));
    let f_ch4 = smoothstep(222.5, 225.0, t) * (1.0 - smoothstep(225.0, 227.5, t));
    let f_ch8 = smoothstep(395.0, 398.0, t) * (1.0 - smoothstep(398.0, 402.0, t));
    0.34 + (f_ch1 + f_ch3 + f_ch4 + f_ch8) * 0.24
}

#[inline]
pub fn chroma_for_time(t: f32) -> f32 {
    // Explosion & impact timestamps across the 540s Alan Becker timeline
    let impacts = [
        5.8f32,  // Ch1: 0/1 split
        27.5,    // Ch1: 256 power burst
        72.0,    // Ch2: IF/ELSE cage shatter
        127.5,   // Ch3: QUEEN vector burst
        157.0,   // Ch4: Loss impact 1
        164.0,   // Ch4: Loss impact 2
        179.0,   // Ch4: Hypernova dive
        224.0,   // Ch5: Gyro launch
        304.0,   // Ch7: Omega Boss awakening
        316.5,   // Ch8: Rogue NaN corruption!
        350.5,   // Ch8: Shield parry!
        396.0,   // Ch9: Black hole smash on Omega!
        527.0,   // Ch12: Mirror hand touch!
    ];
    let mut c = 0.0f32;
    for &it in &impacts {
        let dt = t - it;
        if dt >= 0.0 && dt < 1.8 {
            c += (-dt * 3.2).exp() * 8.5;
        }
    }

    // Glitch spikes during Omega Boss fight (315..398s)
    if t >= 316.0 && t <= 396.0 && (t * 6.5).fract() < 0.08 {
        c += 5.5;
    }
    c
}

#[inline]
pub fn glitch_for_time(t: f32) -> f32 {
    if t >= 316.0 && t <= 318.8 {
        1.0
    } else if t >= 325.0 && t <= 395.0 && (t * 5.3).fract() < 0.06 {
        0.65
    } else {
        0.0
    }
}

fn box_blur_h(src: &[[f32; 3]], dst: &mut [[f32; 3]], w: usize, h: usize, rad: usize) {
    let win = (2 * rad + 1) as f32;
    let r_i = rad as isize;
    let max_x = w as isize - 1;
    for y in 0..h {
        let row = y * w;
        let mut sr = 0.0f32;
        let mut sg = 0.0f32;
        let mut sb = 0.0f32;
        for k in -r_i..=r_i {
            let idx = row + k.clamp(0, max_x) as usize;
            sr += src[idx][0];
            sg += src[idx][1];
            sb += src[idx][2];
        }
        for x in 0..w {
            dst[row + x] = [sr / win, sg / win, sb / win];
            let rem = row + (x as isize - r_i).clamp(0, max_x) as usize;
            let add = row + (x as isize + r_i + 1).clamp(0, max_x) as usize;
            sr += src[add][0] - src[rem][0];
            sg += src[add][1] - src[rem][1];
            sb += src[add][2] - src[rem][2];
        }
    }
}

fn box_blur_v(src: &[[f32; 3]], dst: &mut [[f32; 3]], w: usize, h: usize, rad: usize) {
    let win = (2 * rad + 1) as f32;
    let r_i = rad as isize;
    let max_y = h as isize - 1;
    for x in 0..w {
        let mut sr = 0.0f32;
        let mut sg = 0.0f32;
        let mut sb = 0.0f32;
        for k in -r_i..=r_i {
            let y_idx = k.clamp(0, max_y) as usize;
            let idx = y_idx * w + x;
            sr += src[idx][0];
            sg += src[idx][1];
            sb += src[idx][2];
        }
        for y in 0..h {
            dst[y * w + x] = [sr / win, sg / win, sb / win];
            let rem_y = (y as isize - r_i).clamp(0, max_y) as usize;
            let add_y = (y as isize + r_i + 1).clamp(0, max_y) as usize;
            let rem = rem_y * w + x;
            let add = add_y * w + x;
            sr += src[add][0] - src[rem][0];
            sg += src[add][1] - src[rem][1];
            sb += src[add][2] - src[rem][2];
        }
    }
}

pub fn apply_post_fx(
    pixmap: &mut Pixmap,
    frame: u32,
    chroma_amount: f32,
    bloom_strength: f32,
    glitch_amount: f32,
) {
    let w = pixmap.width() as usize;
    let h = pixmap.height() as usize;
    if w < 8 || h < 8 {
        return;
    }

    let data = pixmap.data_mut();

    if glitch_amount > 0.05 {
        let band_h = (h / 26).max(4);
        let max_shift = ((w as f32 * 0.025) * glitch_amount) as isize;
        let mut row_tmp = vec![0u8; w * 4];
        for y in 0..h {
            let band_idx = (y / band_h) as u32;
            let hval = hash_u32(band_idx ^ frame.wrapping_mul(0x7f4a_7c15));
            if (hval % 7) == 0 {
                let shift = ((hval >> 8) as isize % (2 * max_shift + 1)) - max_shift;
                if shift != 0 {
                    let row_start = y * w * 4;
                    row_tmp.copy_from_slice(&data[row_start..row_start + w * 4]);
                    for x in 0..w {
                        let sx = (x as isize - shift).clamp(0, w as isize - 1) as usize;
                        let dst_i = row_start + x * 4;
                        let src_i = sx * 4;
                        data[dst_i] = row_tmp[src_i];
                        data[dst_i + 1] = row_tmp[src_i + 1];
                        data[dst_i + 2] = row_tmp[src_i + 2];
                    }
                }
            }
        }
    }

    if chroma_amount > 0.15 {
        let src_copy = data.to_vec();
        let cx = w as f32 * 0.5;
        let cy = h as f32 * 0.5;
        let inv_cx = 1.0 / cx.max(1.0);
        let inv_cy = 1.0 / cy.max(1.0);
        let scale_px = chroma_amount * (w as f32 / 1920.0);
        let max_x = (w - 1) as isize;
        let max_y = (h - 1) as isize;

        for y in 0..h {
            let dy = (y as f32 - cy) * inv_cy;
            let dy2 = dy * dy;
            for x in 0..w {
                let dx = (x as f32 - cx) * inv_cx;
                let dist2 = dx * dx + dy2;
                let shift = scale_px * dist2;
                if shift < 0.25 {
                    continue;
                }

                let rx = (x as f32 - dx * shift).round() as isize;
                let ry = (y as f32 - dy * shift).round() as isize;
                let bx = (x as f32 + dx * shift).round() as isize;
                let by = (y as f32 + dy * shift).round() as isize;

                let r_idx = (ry.clamp(0, max_y) as usize * w + rx.clamp(0, max_x) as usize) * 4;
                let b_idx = (by.clamp(0, max_y) as usize * w + bx.clamp(0, max_x) as usize) * 4;
                let dst_idx = (y * w + x) * 4;

                data[dst_idx] = src_copy[r_idx];
                data[dst_idx + 2] = src_copy[b_idx + 2];
            }
        }
    }

    let bw = (w / 4).max(1);
    let bh = (h / 4).max(1);
    let mut buf_a = vec![[0.0f32; 3]; bw * bh];
    let mut buf_b = vec![[0.0f32; 3]; bw * bh];

    if bloom_strength > 0.01 {
        for by in 0..bh {
            let sy0 = (by * 4).min(h - 1);
            let sy1 = (sy0 + 2).min(h - 1);
            for bx in 0..bw {
                let sx0 = (bx * 4).min(w - 1);
                let sx1 = (sx0 + 2).min(w - 1);

                let i00 = (sy0 * w + sx0) * 4;
                let i10 = (sy0 * w + sx1) * 4;
                let i01 = (sy1 * w + sx0) * 4;
                let i11 = (sy1 * w + sx1) * 4;

                let r = (data[i00] as f32 + data[i10] as f32 + data[i01] as f32 + data[i11] as f32) * 0.25;
                let g = (data[i00 + 1] as f32 + data[i10 + 1] as f32 + data[i01 + 1] as f32 + data[i11 + 1] as f32) * 0.25;
                let b = (data[i00 + 2] as f32 + data[i10 + 2] as f32 + data[i01 + 2] as f32 + data[i11 + 2] as f32) * 0.25;

                let luma = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
                let weight = clamp01((luma - 0.36) / 0.64).powf(1.25);
                buf_a[by * bw + bx] = [r * weight, g * weight, b * weight];
            }
        }

        let rad_x = (bw / 96).clamp(3, 24);
        let rad_y = (bh / 54).clamp(3, 24);
        box_blur_h(&buf_a, &mut buf_b, bw, bh, rad_x);
        box_blur_v(&buf_b, &mut buf_a, bw, bh, rad_y);
        box_blur_h(&buf_a, &mut buf_b, bw, bh, rad_x);
        box_blur_v(&buf_b, &mut buf_a, bw, bh, rad_y);
    }

    let frame_seed = frame.wrapping_mul(0x9e37_79b9);
    let max_bx = (bw - 1) as f32;
    let max_by = (bh - 1) as f32;

    for y in 0..h {
        let fy = (y as f32 * 0.25).min(max_by);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(bh - 1);
        let ty = fy - y0 as f32;

        for x in 0..w {
            let idx = (y * w + x) * 4;
            let mut r = data[idx] as f32;
            let mut g = data[idx + 1] as f32;
            let mut b = data[idx + 2] as f32;

            if bloom_strength > 0.01 {
                let fx = (x as f32 * 0.25).min(max_bx);
                let x0 = fx.floor() as usize;
                let x1 = (x0 + 1).min(bw - 1);
                let tx = fx - x0 as f32;

                let c00 = buf_a[y0 * bw + x0];
                let c10 = buf_a[y0 * bw + x1];
                let c01 = buf_a[y1 * bw + x0];
                let c11 = buf_a[y1 * bw + x1];

                let w00 = (1.0 - tx) * (1.0 - ty);
                let w10 = tx * (1.0 - ty);
                let w01 = (1.0 - tx) * ty;
                let w11 = tx * ty;

                r += (c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11) * bloom_strength;
                g += (c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11) * bloom_strength;
                b += (c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11) * bloom_strength;
            }

            let hval = hash_u32((y * w + x) as u32 ^ frame_seed);
            let grain = ((hval & 0xff) as f32 / 127.5 - 1.0) * 1.8;

            data[idx] = (r + grain).clamp(0.0, 255.0) as u8;
            data[idx + 1] = (g + grain).clamp(0.0, 255.0) as u8;
            data[idx + 2] = (b + grain).clamp(0.0, 255.0) as u8;
        }
    }
}
