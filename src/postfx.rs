use crate::engine::{clamp01, hash_u32, smoothstep};
use tiny_skia::Pixmap;

#[inline]
pub fn bloom_for_time(t: f32) -> f32 {
    // Boost bloom during high-energy transitions across the 540s timeline
    let f0 = smoothstep(19.4, 20.0, t) * (1.0 - smoothstep(20.0, 21.0, t));
    let f3 = smoothstep(282.0, 285.0, t) * (1.0 - smoothstep(285.0, 287.0, t));
    let f4 = smoothstep(362.0, 365.0, t) * (1.0 - smoothstep(365.0, 368.0, t));
    0.42 + (f0 + f3 + f4) * 0.25
}

#[inline]
pub fn chroma_for_time(t: f32) -> f32 {
    // Cold Open flash (20.0s)
    let c0 = smoothstep(19.4, 20.0, t) * (1.0 - smoothstep(20.0, 21.0, t)) * 6.5;

    // Act I: IF/ELSE shatter (71.0s)
    let c1 = smoothstep(70.5, 71.5, t) * (1.0 - smoothstep(72.5, 75.0, t)) * 6.0;

    // Act II: QUEEN vector discovery (177.5s)
    let c2 = smoothstep(177.0, 178.0, t) * (1.0 - smoothstep(179.5, 181.5, t)) * 4.0;

    // Act III: 3 error impacts (210.5s, 223.0s, 234.5s) & Grokking snap (258.0s) & Supernova (285.0s)
    let err_ts = [210.5f32, 223.0, 234.5, 258.0];
    let mut c3 = 0.0f32;
    for &et in &err_ts {
        let dt = t - et;
        if dt >= 0.0 && dt < 1.5 {
            c3 += (-dt * 4.0).exp() * 9.0;
        }
    }
    let c3_flash = smoothstep(282.5, 285.0, t) * (1.0 - smoothstep(285.0, 286.5, t)) * 7.5;

    // Act IV: Singularity burst (365.0s)
    let c4 = smoothstep(362.5, 365.0, t) * (1.0 - smoothstep(365.0, 367.5, t)) * 9.5;

    // Act V: Shadow Dark Twist glitch bursts (405..428s)
    let s5_hit = if t >= 405.0 && t <= 408.0 {
        (-(t - 405.0) * 2.2).exp() * 10.5
    } else if t >= 408.0 && t <= 428.0 && (t * 6.5).fract() < 0.12 {
        6.5
    } else {
        0.0
    };

    // Act VI: Iris fusion peak (508..516s)
    let c6 = smoothstep(506.0, 511.0, t) * (1.0 - smoothstep(511.0, 516.0, t)) * 4.2;

    c0 + c1 + c2 + c3 + c3_flash + c4 + s5_hit + c6
}

#[inline]
pub fn glitch_for_time(t: f32) -> f32 {
    if t >= 19.6 && t <= 20.2 {
        0.7
    } else if t >= 405.0 && t <= 407.2 {
        1.0
    } else if t >= 412.0 && t <= 427.0 && (t * 5.7).fract() < 0.09 {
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

    // 0. Optional Horizontal Glitch Band Slicing (Shadow twist / Cold open shock)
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

    // 1. Optional Radial Chromatic Aberration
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

    // 2. Optical Bloom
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

    // 3. Composite Bloom + Subtle Film Grain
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
            let grain = ((hval & 0xff) as f32 / 127.5 - 1.0) * 2.2;

            data[idx] = (r + grain).clamp(0.0, 255.0) as u8;
            data[idx + 1] = (g + grain).clamp(0.0, 255.0) as u8;
            data[idx + 2] = (b + grain).clamp(0.0, 255.0) as u8;
        }
    }
}
