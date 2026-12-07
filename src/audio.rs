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
    if dt < 0.0 || dt > 3.8 {
        return 0.0;
    }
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
    let env = smoothstep(0.0, 0.01, dt) * (-dt * decay).exp();
    let p1 = (dt * freq * TAU).sin();
    let p2 = (dt * freq * 2.003 * TAU).sin() * 0.32 * (-dt * decay * 1.6).exp();
    let p3 = (dt * freq * 3.005 * TAU).sin() * 0.12 * (-dt * decay * 2.4).exp();
    (p1 + p2 + p3) * env
}

#[inline]
fn micro_tick(dt: f32, freq: f32) -> f32 {
    if dt < 0.0 || dt > 0.08 {
        return 0.0;
    }
    let env = smoothstep(0.0, 0.002, dt) * (-dt * 75.0).exp();
    ((dt * freq * TAU).sin() + 0.5 * (dt * freq * 2.1 * TAU).sin()) * env
}

fn synth_sample(t: f32) -> (f32, f32) {
    let mut left = 0.0f32;
    let mut right = 0.0f32;

    // 1. Harmonic Pad Progression across 10 Chapters (0..300s)
    let w0 = bell_window(t, 0.3, 2.0, 22.0, 25.0);
    if w0 > 0.001 {
        let swell = 0.65 + 0.35 * smoothstep(6.0, 19.0, t);
        let l = soft_pad_voice(t, 55.0, 0.0025) * 0.20 + soft_pad_voice(t, 146.83, 0.003) * 0.12;
        let r = soft_pad_voice(t + 0.2, 55.0, 0.0025) * 0.20 + soft_pad_voice(t, 220.0, 0.003) * 0.10;
        left += l * w0 * swell;
        right += r * w0 * swell;
    }

    let w1 = bell_window(t, 23.0, 2.5, 52.0, 56.0);
    if w1 > 0.001 {
        let l = soft_pad_voice(t, 73.42, 0.0025) * 0.22 + soft_pad_voice(t + 0.3, 146.83, 0.003) * 0.15;
        let r = soft_pad_voice(t + 0.15, 73.42, 0.0028) * 0.22 + soft_pad_voice(t, 220.0, 0.0035) * 0.12;
        left += l * w1;
        right += r * w1;
    }

    let w2 = bell_window(t, 52.0, 3.0, 82.0, 86.0);
    if w2 > 0.001 {
        let l = (soft_pad_voice(t, 73.42, 0.003) + soft_pad_voice(t, 174.61, 0.004) * 0.55 + soft_pad_voice(t, 261.63, 0.003) * 0.35) * 0.15;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003) + soft_pad_voice(t, 220.0, 0.004) * 0.5 + soft_pad_voice(t, 329.63, 0.0035) * 0.32) * 0.15;
        left += l * w2;
        right += r * w2;
    }

    let w3 = bell_window(t, 82.0, 3.0, 112.0, 116.0);
    if w3 > 0.001 {
        let grok = smoothstep(108.0, 112.0, t);
        let root = if t < 100.5 { 65.41 } else if t < 108.5 { 58.27 } else { 73.42 };
        let third = if grok > 0.3 { 185.00 } else { root * 2.5 };
        let l = (soft_pad_voice(t, root, 0.003) + soft_pad_voice(t, third, 0.004) * 0.45) * 0.17;
        let r = (soft_pad_voice(t + 0.08, root * 1.5, 0.0032) + soft_pad_voice(t, root * 3.0, 0.004) * (0.4 + 0.25 * grok)) * 0.17;
        left += l * w3;
        right += r * w3;
    }

    let w4 = bell_window(t, 112.0, 2.5, 142.0, 146.0);
    if w4 > 0.001 {
        let charge = smoothstep(134.0, 144.0, t);
        let l = (soft_pad_voice(t, 87.31, 0.003) + soft_pad_voice(t, 130.81, 0.004) * 0.6 + soft_pad_voice(t, 329.63, 0.005) * (0.28 + 0.35 * charge)) * 0.16;
        let r = (soft_pad_voice(t + 0.12, 87.31, 0.003) + soft_pad_voice(t, 220.0, 0.004) * 0.55 + soft_pad_voice(t, 392.0, 0.005) * (0.24 + 0.35 * charge)) * 0.16;
        left += l * w4;
        right += r * w4;
    }

    let w56 = bell_window(t, 142.0, 2.5, 202.0, 206.0);
    if w56 > 0.001 {
        let l = (soft_pad_voice(t, 73.42, 0.003) + soft_pad_voice(t, 146.83, 0.0035) * 0.6 + soft_pad_voice(t, 293.66, 0.004) * 0.32) * 0.16;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003) + soft_pad_voice(t, 220.0, 0.0038) * 0.55 + soft_pad_voice(t, 440.0, 0.004) * 0.28) * 0.16;
        left += l * w56;
        right += r * w56;
    }

    let w7 = bell_window(t, 204.0, 1.5, 232.0, 236.0);
    if w7 > 0.001 {
        let shadow_duck = 1.0 - bell_window(t, 206.0, 0.4, 224.0, 228.0) * 0.65;
        let l = (soft_pad_voice(t, 58.27, 0.003) + soft_pad_voice(t, 174.61, 0.004) * 0.35) * 0.15 * shadow_duck;
        let r = (soft_pad_voice(t, 87.31, 0.003) + soft_pad_voice(t, 261.63, 0.004) * 0.35) * 0.15 * shadow_duck;
        left += l * w7;
        right += r * w7;
    }

    let w89 = bell_window(t, 233.0, 3.0, 295.0, 299.5);
    if w89 > 0.001 {
        let fuse = smoothstep(277.0, 290.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.0025) + soft_pad_voice(t, 185.00, 0.003) * (0.2 + 0.55 * fuse) + soft_pad_voice(t, 293.66, 0.003) * 0.35) * 0.17;
        let r = (soft_pad_voice(t + 0.09, 110.0, 0.0025) + soft_pad_voice(t, 146.83, 0.003) * 0.5 + soft_pad_voice(t, 220.0, 0.003) * 0.42) * 0.17;
        left += l * w89;
        right += r * w89;
    }

    // 2. Rhythmic 150 BPM Sub-Pulse (from t = 86s to 260s, ducking during Shadow)
    if t >= 86.0 && t <= 260.0 {
        let beat_period = 0.4;
        let beat_idx = ((t - 86.0) / beat_period).floor() as usize;
        let beat_dt = (t - 86.0) - beat_idx as f32 * beat_period;
        let env_pulse = bell_window(t, 86.0, 2.5, 256.0, 260.0);
        let shadow_duck = 1.0 - bell_window(t, 206.0, 0.2, 224.0, 228.0) * 0.85;
        let accent = if beat_idx % 2 == 0 { 1.0 } else { 0.45 };
        let sub_p = impact_sub(beat_dt, 68.0, 38.0, 11.0) * 0.20 * accent * env_pulse * shadow_duck;
        left += sub_p;
        right += sub_p;
    }

    // 3. Synchronized SFX Events across all 10 Chapters
    // Cold Open (0..24s)
    if t >= 0.6 && t <= 3.5 || t >= 19.6 && t <= 22.0 {
        let step_t = 0.085;
        let idx = (t / step_t).floor() as usize;
        let dt = t - idx as f32 * step_t;
        let tick = micro_tick(dt, 1420.0 + (idx % 4) as f32 * 180.0) * 0.05;
        left += tick;
        right += tick;
    }
    if t >= 18.95 && t <= 22.5 {
        let boom = impact_sub(t - 18.95, 110.0, 34.0, 2.2) * 0.62;
        let ping = glass_ping(t - 19.0, 587.33, 1.3) * 0.14;
        left += boom + ping;
        right += boom + ping;
    }

    // Act I: Gears clicks + IF/ELSE shatter (41.5s) + Neuron fire
    if t >= 41.5 && t <= 44.5 {
        let dt = t - 41.5;
        let boom = impact_sub(dt, 105.0, 32.0, 2.4) * 0.56;
        left += boom;
        right += boom;
    }

    // Act II: KING -> QUEEN chord (78.5s)
    if t >= 78.5 && t <= 83.5 {
        let dt = t - 78.5;
        let chord = glass_ping(dt, 587.33, 1.0) * 0.14 + glass_ping(dt, 880.0, 1.1) * 0.12 + impact_sub(dt, 85.0, 36.7, 2.8) * 0.35;
        left += chord;
        right += chord;
    }

    // Act III: Error impacts (100.5, 104.5s) + Grokking (108.5s) + Flash (114.0s)
    for &et in &[100.5f32, 104.5] {
        if t >= et && t <= et + 2.8 {
            let dt = t - et;
            let boom = impact_sub(dt, 115.0, 32.0, 2.4) * 0.60;
            left += boom;
            right += boom;
        }
    }
    if t >= 108.5 && t <= 113.0 {
        let dt = t - 108.5;
        let hit = impact_sub(dt, 110.0, 36.7, 2.0) * 0.55 + glass_ping(dt, 587.33, 1.0) * 0.14 + glass_ping(dt, 880.0, 1.1) * 0.12;
        left += hit;
        right += hit;
    }
    if t >= 113.95 && t <= 117.0 {
        let hit = impact_sub(t - 113.95, 96.0, 40.0, 2.8) * 0.48 + glass_ping(t - 114.0, 880.0, 1.3) * 0.14;
        left += hit;
        right += hit;
    }

    // Act IV: Scaling riser (134..144s) + Singularity Boom (144.0s)
    if t >= 134.0 && t <= 144.0 {
        let r_p = smoothstep(134.0, 144.0, t);
        let dt = t - 134.0;
        let phase = TAU * (110.0 * dt + 330.0 * dt * r_p * r_p / 3.0);
        let riser = phase.sin() * 0.14 * r_p;
        left += riser;
        right += riser;
    }
    if t >= 144.0 && t <= 148.0 {
        let dt = t - 144.0;
        let boom = impact_sub(dt, 115.0, 36.7, 2.0) * 0.65;
        let shimmer = glass_ping(dt, 587.33, 1.0) * 0.16;
        left += boom + shimmer;
        right += boom + shimmer;
    }

    // Act V & VI: Crystalline arpeggios (147..202s)
    if t >= 147.0 && t <= 202.0 {
        let idx = ((t - 147.0) / 0.45).floor() as usize;
        let dt = (t - 147.0) - idx as f32 * 0.45;
        let notes = [587.33f32, 659.25, 880.0, 1046.5, 880.0, 783.99];
        let fade = bell_window(t, 147.0, 1.5, 198.0, 202.0);
        let p = glass_ping(dt, notes[idx % notes.len()], 4.2) * 0.08 * fade;
        let (gl, gr) = pan_gains(((idx % 3) as f32 - 1.0) * 0.55);
        left += p * gl;
        right += p * gr;
    }

    // Act VII: Dark Shadow Glitch (206.5..224s) + Alignment resolution (224.5s)
    if t >= 206.5 && t <= 225.0 {
        let shadow_env = bell_window(t, 206.5, 0.15, 222.0, 225.0);
        let slam = impact_sub(t - 206.5, 130.0, 29.0, 2.4) * 0.62;
        let buzz = ((t * 58.27 * TAU).sin() + (t * 82.41 * TAU).sin() * 0.65) * 0.11 * shadow_env;
        let tick = if (t * 7.3).fract() < 0.08 { (t * 1640.0 * TAU).sin() * 0.07 * shadow_env } else { 0.0 };
        left += slam + buzz + tick;
        right += slam + buzz - tick;
    }
    if t >= 224.5 && t <= 230.0 {
        let p = glass_ping(t - 224.5, 587.33, 1.1) * 0.14 + glass_ping(t - 224.7, 880.0, 1.2) * 0.11;
        left += p;
        right += p;
    }

    // Act IX: Dual mirror voices converging + final calm heartbeat (288s)
    if t >= 268.0 && t <= 289.0 {
        let fuse = smoothstep(280.0, 288.0, t);
        let env = bell_window(t, 268.0, 2.0, 286.0, 289.0);
        let (cl, cr) = pan_gains(-0.75 * (1.0 - fuse));
        let (al, ar) = pan_gains(0.75 * (1.0 - fuse));
        let cyan_v = ((t * 329.63 * TAU).sin() + 0.25 * (t * 659.25 * TAU).sin()) * 0.07 * env;
        let amber_v = ((t * 440.0 * TAU).sin() + 0.25 * (t * 880.0 * TAU).sin()) * 0.06 * env;
        left += cyan_v * cl + amber_v * al;
        right += cyan_v * cr + amber_v * ar;
    }
    if t >= 288.0 && t <= 292.0 {
        let hb = impact_sub(t - 288.0, 64.0, 36.7, 3.0) * 0.45;
        left += hb;
        right += hb;
    }

    (left, right)
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    fb: f32,
    damp: f32,
    store: f32,
}

impl Comb {
    fn new(len: usize, fb: f32, damp: f32) -> Self {
        Self { buf: vec![0.0; len], idx: 0, fb, damp, store: 0.0 }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.store = out * (1.0 - self.damp) + self.store * self.damp;
        self.buf[self.idx] = input + self.store * self.fb;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn new(len: usize) -> Self {
        Self { buf: vec![0.0; len], idx: 0 }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let out = -input + buf_out;
        self.buf[self.idx] = input + buf_out * 0.5;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

fn apply_reverb_and_delay(dry: &[(f32, f32)], duration_secs: f32) -> Vec<(i16, i16)> {
    let mut comb_l = [
        Comb::new(1557, 0.81, 0.24),
        Comb::new(1617, 0.80, 0.26),
        Comb::new(1491, 0.82, 0.22),
        Comb::new(1422, 0.79, 0.28),
    ];
    let mut comb_r = [
        Comb::new(1557 + 29, 0.81, 0.24),
        Comb::new(1617 + 29, 0.80, 0.26),
        Comb::new(1491 + 29, 0.82, 0.22),
        Comb::new(1422 + 29, 0.79, 0.28),
    ];
    let mut ap_l = [Allpass::new(225), Allpass::new(556)];
    let mut ap_r = [Allpass::new(225 + 23), Allpass::new(556 + 23)];

    let delay_len_l = (SAMPLE_RATE as f32 * 0.34) as usize;
    let delay_len_r = (SAMPLE_RATE as f32 * 0.48) as usize;
    let mut delay_l = vec![0.0f32; delay_len_l];
    let mut delay_r = vec![0.0f32; delay_len_r];
    let mut dl_idx = 0usize;
    let mut dr_idx = 0usize;

    let total = dry.len();
    let mut out = Vec::with_capacity(total);

    for (i, &(dl, dr)) in dry.iter().enumerate() {
        let t = i as f32 / SAMPLE_RATE as f32;
        let mono_in = (dl + dr) * 0.5;

        let mut wet_l = 0.0f32;
        let mut wet_r = 0.0f32;
        for c in &mut comb_l {
            wet_l += c.process(mono_in);
        }
        for c in &mut comb_r {
            wet_r += c.process(mono_in);
        }
        wet_l *= 0.25;
        wet_r *= 0.25;

        for ap in &mut ap_l {
            wet_l = ap.process(wet_l);
        }
        for ap in &mut ap_r {
            wet_r = ap.process(wet_r);
        }

        let tap_l = delay_l[dl_idx];
        let tap_r = delay_r[dr_idx];
        delay_l[dl_idx] = dl + tap_r * 0.32;
        delay_r[dr_idx] = dr + tap_l * 0.32;
        dl_idx += 1;
        if dl_idx >= delay_len_l {
            dl_idx = 0;
        }
        dr_idx += 1;
        if dr_idx >= delay_len_r {
            dr_idx = 0;
        }

        let master = smoothstep(0.0, 0.08, t) * (1.0 - smoothstep(duration_secs - 2.2, duration_secs, t));
        let mix_l = (dl * 0.84 + wet_l * 0.30 + tap_l * 0.14) * master;
        let mix_r = (dr * 0.84 + wet_r * 0.30 + tap_r * 0.14) * master;

        let lim_l = (mix_l * 0.90).tanh();
        let lim_r = (mix_r * 0.90).tanh();

        let li = (lim_l.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let ri = (lim_r.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.push((li, ri));
    }

    out
}

pub fn generate_wav(path: &str, duration_secs: f32) -> io::Result<()> {
    let total_samples = (duration_secs * SAMPLE_RATE as f32).round() as usize;

    let dry: Vec<(f32, f32)> = (0..total_samples)
        .into_par_iter()
        .map(|idx| {
            let t = idx as f32 / SAMPLE_RATE as f32;
            synth_sample(t)
        })
        .collect();

    let samples = apply_reverb_and_delay(&dry, duration_secs);

    let data_bytes = (total_samples * 4) as u32;
    let riff_size = 36 + data_bytes;

    let file = File::create(path)?;
    let mut w = BufWriter::with_capacity(256 * 1024, file);

    w.write_all(b"RIFF")?;
    w.write_all(&riff_size.to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?;
    w.write_all(&2u16.to_le_bytes())?;
    w.write_all(&SAMPLE_RATE.to_le_bytes())?;
    w.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?;
    w.write_all(&4u16.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;

    for (l, r) in samples {
        w.write_all(&l.to_le_bytes())?;
        w.write_all(&r.to_le_bytes())?;
    }
    w.flush()?;
    Ok(())
}
