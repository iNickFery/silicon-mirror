#![allow(dead_code)]

use rayon::prelude::*;
use std::f32::consts::TAU;
use std::fs::File;
use std::io::{self, BufWriter, Write};

pub const SAMPLE_RATE: u32 = 48_000;

#[inline]
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn bell_window(t: f32, start: f32, fade_in: f32, hold_end: f32, fade_out: f32) -> f32 {
    smoothstep(start, start + fade_in, t) * (1.0 - smoothstep(hold_end, fade_out, t))
}

#[inline]
fn soft_pad_voice(t: f32, freq: f32, detune: f32) -> f32 {
    let f1 = freq * (1.0 - detune);
    let f2 = freq * (1.0 + detune);
    let s1 = (t * f1 * TAU).sin() + 0.25 * (t * f1 * 2.0 * TAU).sin();
    let s2 = (t * f2 * TAU).sin() + 0.25 * (t * f2 * 2.0 * TAU).sin();
    (s1 + s2) * 0.4
}

#[inline]
fn pan_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0) * 0.5 + 0.5;
    let angle = p * std::f32::consts::FRAC_PI_2;
    (angle.cos(), angle.sin())
}

#[inline]
fn impact_sub(dt: f32, f_start: f32, f_end: f32, decay: f32) -> f32 {
    if dt < 0.0 || dt > 3.5 {
        return 0.0;
    }
    // Analytic integral of f_end + (f_start - f_end) * exp(-k * dt)
    let k = 8.5;
    let phase = TAU * (f_end * dt + ((f_start - f_end) / k) * (1.0 - (-k * dt).exp()));
    let env = smoothstep(0.0, 0.008, dt) * (-dt * decay).exp();
    (phase.sin() + 0.3 * (phase * 0.5).sin()) * env
}

#[inline]
fn glass_ping(dt: f32, freq: f32, decay: f32) -> f32 {
    if dt < 0.0 || dt > 4.0 {
        return 0.0;
    }
    let env = smoothstep(0.0, 0.012, dt) * (-dt * decay).exp();
    let p1 = (dt * freq * TAU).sin();
    let p2 = (dt * freq * 2.003 * TAU).sin() * 0.32 * (-dt * decay * 1.6).exp();
    let p3 = (dt * freq * 3.005 * TAU).sin() * 0.12 * (-dt * decay * 2.4).exp();
    (p1 + p2 + p3) * env
}

fn synth_sample(t: f32, duration: f32) -> (f32, f32) {
    let mut left = 0.0f32;
    let mut right = 0.0f32;

    // 1. Continuous deep sub/pad bed across all 6 scenes
    let w1 = bell_window(t, 0.0, 1.8, 10.5, 13.5);
    if w1 > 0.001 {
        let l = soft_pad_voice(t, 73.42, 0.0025) * 0.24
            + soft_pad_voice(t + 0.3, 146.83, 0.003) * 0.16;
        let r = soft_pad_voice(t + 0.15, 73.42, 0.0028) * 0.24
            + soft_pad_voice(t, 220.0, 0.0035) * 0.12;
        left += l * w1;
        right += r * w1;
    }

    let w2 = bell_window(t, 10.5, 2.5, 25.5, 28.5);
    if w2 > 0.001 {
        let swell = 0.75 + 0.25 * (t * 0.45).sin();
        let l = (soft_pad_voice(t, 73.42, 0.003)
            + soft_pad_voice(t, 174.61, 0.004) * 0.55
            + soft_pad_voice(t, 261.63, 0.003) * 0.35)
            * 0.16;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.5
            + soft_pad_voice(t, 329.63, 0.0035) * 0.32)
            * 0.16;
        left += l * w2 * swell;
        right += r * w2 * swell;
    }

    let w3 = bell_window(t, 26.0, 2.0, 43.5, 46.0);
    if w3 > 0.001 {
        let tension = smoothstep(27.0, 44.5, t);
        let root = if t < 34.15 {
            65.41 // C2
        } else if t < 39.2 {
            58.27 // Bb1
        } else {
            73.42 // D2
        };
        let l = (soft_pad_voice(t, root, 0.003)
            + soft_pad_voice(t, root * 2.5, 0.004) * (0.35 + 0.3 * tension))
            * 0.18;
        let r = (soft_pad_voice(t + 0.08, root * 1.5, 0.0032)
            + soft_pad_voice(t, root * 3.0, 0.004) * (0.35 + 0.35 * tension))
            * 0.18;
        left += l * w3;
        right += r * w3;
    }

    let w4 = bell_window(t, 44.5, 1.5, 60.8, 62.5);
    if w4 > 0.001 {
        let charge = smoothstep(56.0, 62.0, t);
        let l = (soft_pad_voice(t, 87.31, 0.003)
            + soft_pad_voice(t, 130.81, 0.004) * 0.6
            + soft_pad_voice(t, 329.63, 0.005) * (0.28 + 0.3 * charge))
            * 0.17;
        let r = (soft_pad_voice(t + 0.12, 87.31, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.55
            + soft_pad_voice(t, 392.0, 0.005) * (0.24 + 0.3 * charge))
            * 0.17;
        left += l * w4;
        right += r * w4;
    }

    let w5 = bell_window(t, 61.5, 1.2, 76.5, 79.0);
    if w5 > 0.001 {
        let galaxy = smoothstep(71.5, 78.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.003)
            + soft_pad_voice(t, 146.83, 0.0035) * 0.6
            + soft_pad_voice(t, 293.66, 0.004) * (0.25 + 0.35 * galaxy))
            * 0.17;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.0038) * 0.55
            + soft_pad_voice(t, 440.0, 0.004) * (0.2 + 0.35 * galaxy))
            * 0.17;
        left += l * w5;
        right += r * w5;
    }

    // Scene 6 Picardy major resolution (Dm -> D major warm glow)
    let w6 = bell_window(t, 77.5, 1.8, 87.2, 89.8);
    if w6 > 0.001 {
        let fuse = smoothstep(81.0, 86.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.0025)
            + soft_pad_voice(t, 185.00, 0.003) * (0.3 + 0.45 * fuse)
            + soft_pad_voice(t, 293.66, 0.003) * 0.35)
            * 0.18;
        let r = (soft_pad_voice(t + 0.09, 110.0, 0.0025)
            + soft_pad_voice(t, 146.83, 0.003) * 0.5
            + soft_pad_voice(t, 220.0, 0.003) * 0.42)
            * 0.18;
        left += l * w6;
        right += r * w6;
    }

    // 2. Scene 1 SFX: Heartbeat (0..7.4s) + Split chime + Laser sweep (7.2..11.4s)
    if t < 7.6 {
        let cycle_period = 0.8; // 1.0 / 1.25
        let cycle_idx = (t / cycle_period).floor();
        let local_c = t - cycle_idx * cycle_period;
        let beat1_dt = local_c - 0.12;
        let beat2_dt = local_c - 0.272;
        let fade = 1.0 - smoothstep(6.2, 7.5, t);
        let hb = (impact_sub(beat1_dt, 72.0, 38.0, 7.5) * 0.52
            + impact_sub(beat2_dt, 64.0, 36.0, 9.5) * 0.34)
            * fade;
        left += hb;
        right += hb;
    }
    if t >= 3.0 && t <= 7.0 {
        let c1 = glass_ping(t - 3.05, 587.33, 1.4) * 0.14;
        let c2 = glass_ping(t - 3.6, 880.0, 1.2) * 0.11;
        left += c1 * 0.8 + c2 * 0.3;
        right += c1 * 0.3 + c2 * 0.8;
    }
    if t >= 7.1 && t <= 11.7 {
        let scan_p = smoothstep(7.2, 11.4, t);
        let env = bell_window(t, 7.1, 0.3, 11.0, 11.7);
        let pan = -0.8 + scan_p * 1.6;
        let (gl, gr) = pan_gains(pan);
        let beam_freq = 440.0 + scan_p * 220.0;
        let shimmer = ((t * beam_freq * TAU).sin() * 0.5
            + (t * beam_freq * 1.5 * TAU).sin() * 0.28
            + (t * beam_freq * 2.0 * TAU).sin() * 0.14)
            * 0.11
            * env;
        left += shimmer * gl;
        right += shimmer * gr;
    }

    // 3. Scene 2 SFX: Modality cards chime (12.2, 13.4, 14.6s)
    let card_events = [(12.2, 587.33f32), (13.4, 698.46), (14.6, 880.0)];
    for &(ct, cf) in &card_events {
        if t >= ct && t <= ct + 3.5 {
            let p = glass_ping(t - ct, cf, 1.6) * 0.14;
            let (gl, gr) = pan_gains(-0.45);
            left += p * gl;
            right += p * gr;
        }
    }

    // 4. Scene 3 SFX: Forward pulses, Coral Error Impact (34.15s), Backprop & Convergence
    if t >= 31.0 && t <= 34.1 {
        let step = ((t - 31.0) / 0.38).floor();
        let dt = (t - 31.0) - step * 0.38;
        let f = 293.66 * (1.0 + step * 0.08);
        let p = glass_ping(dt, f, 6.0) * 0.08;
        let (gl, gr) = pan_gains(-0.6 + (step / 8.0) * 1.2);
        left += p * gl;
        right += p * gr;
    }
    if t >= 34.15 && t <= 37.5 {
        let dt = t - 34.15;
        let boom = impact_sub(dt, 115.0, 32.0, 2.4) * 0.65;
        let crunch = (dt * 233.08 * TAU).sin() * 0.12 * (-dt * 4.0).exp()
            + (dt * 246.94 * TAU).sin() * 0.10 * (-dt * 4.5).exp();
        left += boom + crunch * 0.9;
        right += boom + crunch * 1.1;
    }
    if t >= 35.2 && t <= 39.5 {
        let bp_notes = [(35.2, 659.25f32), (36.2, 587.33), (37.2, 523.25), (38.2, 440.0)];
        for &(nt, nf) in &bp_notes {
            if t >= nt && t <= nt + 2.5 {
                let p = glass_ping(t - nt, nf, 2.2) * 0.11;
                left += p * 0.85;
                right += p * 0.85;
            }
        }
    }
    if t >= 39.2 && t <= 44.9 {
        let tl_t = t - 39.2;
        let phase_val = tl_t * 1.1 + tl_t * tl_t * 0.22;
        let frac = phase_val.fract();
        let cycle = phase_val.floor() as usize;
        let arp = [440.0f32, 523.25, 587.33, 659.25, 880.0];
        let freq = arp[cycle % arp.len()];
        let note_dt = frac * 0.35;
        let p = glass_ping(note_dt, freq, 8.5) * 0.10 * smoothstep(39.2, 40.0, t);
        let pan = ((cycle as f32 * 0.9).sin()) * 0.55;
        let (gl, gr) = pan_gains(pan);
        left += p * gl;
        right += p * gr;
    }
    // Scene 3 -> 4 white flash hit at t = 45.0s
    if t >= 44.95 && t <= 48.0 {
        let dt = t - 44.95;
        let hit = impact_sub(dt, 92.0, 40.0, 3.0) * 0.45
            + glass_ping(dt, 587.33, 1.3) * 0.16
            + glass_ping(dt, 880.0, 1.4) * 0.13;
        left += hit;
        right += hit;
    }

    // 5. Scene 4 SFX: Attention chimes + Orbital riser -> 62.0s Singularity burst
    let attn_bells = [(49.2, 659.25f32), (53.4, 783.99), (55.4, 880.0)];
    for &(at, af) in &attn_bells {
        if t >= at && t <= at + 3.0 {
            let p = glass_ping(t - at, af, 1.5) * 0.14;
            left += p * 0.7;
            right += p * 0.9;
        }
    }
    if t >= 57.0 && t <= 62.0 {
        let r_p = smoothstep(57.0, 62.0, t);
        let dt = t - 57.0;
        let f_riser = 110.0 + r_p * r_p * 330.0;
        let phase = TAU * (110.0 * dt + 330.0 * dt * r_p * r_p / 3.0);
        let riser = phase.sin() * 0.14 * r_p;
        left += riser + (t * f_riser * 1.5 * TAU).sin() * 0.04 * r_p;
        right += riser + (t * f_riser * 1.505 * TAU).sin() * 0.04 * r_p;
    }
    if t >= 62.0 && t <= 65.5 {
        let dt = t - 62.0;
        let boom = impact_sub(dt, 110.0, 36.7, 2.2) * 0.62;
        let shimmer = glass_ping(dt, 587.33, 1.1) * 0.16 + glass_ping(dt, 1174.66, 1.5) * 0.09;
        left += boom + shimmer * 0.9;
        right += boom + shimmer * 1.1;
    }

    // 6. Scene 5 SFX: Creation arpeggio (63..74s)
    if t >= 63.0 && t <= 74.5 {
        let idx = ((t - 63.0) / 0.45).floor() as usize;
        let dt = (t - 63.0) - idx as f32 * 0.45;
        let notes = [587.33f32, 659.25, 880.0, 1046.5, 880.0, 783.99];
        let freq = notes[idx % notes.len()];
        let fade = bell_window(t, 63.0, 0.8, 72.0, 74.5);
        let p = glass_ping(dt, freq, 4.2) * 0.09 * fade;
        let pan = ((idx % 3) as f32 - 1.0) * 0.55;
        let (gl, gr) = pan_gains(pan);
        left += p * gl;
        right += p * gr;
    }

    // 7. Scene 6 SFX: Dual voices converging to mirror center + final heartbeat
    if t >= 78.5 && t <= 87.5 {
        let fuse = smoothstep(81.0, 86.2, t);
        let env = bell_window(t, 78.5, 1.2, 85.8, 87.5);
        let (cl, cr) = pan_gains(-0.75 * (1.0 - fuse));
        let (al, ar) = pan_gains(0.75 * (1.0 - fuse));
        let cyan_v = ((t * 329.63 * TAU).sin() + 0.25 * (t * 659.25 * TAU).sin()) * 0.08 * env;
        let amber_v = ((t * 440.0 * TAU).sin() + 0.25 * (t * 880.0 * TAU).sin()) * 0.07 * env;
        left += cyan_v * cl + amber_v * al;
        right += cyan_v * cr + amber_v * ar;
    }
    if t >= 86.2 && t <= 89.2 {
        let hb = impact_sub(t - 86.2, 64.0, 36.7, 3.2) * 0.48;
        left += hb;
        right += hb;
    }

    // Global master envelope & soft tanh limiter
    let master = smoothstep(0.0, 0.08, t) * (1.0 - smoothstep(duration - 0.6, duration, t));
    let l_out = (left * master * 0.92).tanh();
    let r_out = (right * master * 0.92).tanh();
    (l_out, r_out)
}

pub fn generate_wav(path: &str, duration_secs: f32) -> io::Result<()> {
    let total_samples = (duration_secs * SAMPLE_RATE as f32).round() as usize;

    let samples: Vec<(i16, i16)> = (0..total_samples)
        .into_par_iter()
        .map(|idx| {
            let t = idx as f32 / SAMPLE_RATE as f32;
            let (l, r) = synth_sample(t, duration_secs);
            let li = (l.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            let ri = (r.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            (li, ri)
        })
        .collect();

    let data_bytes = (total_samples * 4) as u32;
    let riff_size = 36 + data_bytes;

    let file = File::create(path)?;
    let mut w = BufWriter::with_capacity(256 * 1024, file);

    w.write_all(b"RIFF")?;
    w.write_all(&riff_size.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?; // PCM chunk size
    w.write_all(&1u16.to_le_bytes())?; // AudioFormat = 1 (PCM)
    w.write_all(&2u16.to_le_bytes())?; // NumChannels = 2 (Stereo)
    w.write_all(&SAMPLE_RATE.to_le_bytes())?;
    w.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?; // ByteRate
    w.write_all(&4u16.to_le_bytes())?; // BlockAlign
    w.write_all(&16u16.to_le_bytes())?; // BitsPerSample
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;

    for (l, r) in samples {
        w.write_all(&l.to_le_bytes())?;
        w.write_all(&r.to_le_bytes())?;
    }
    w.flush()?;
    Ok(())
}
