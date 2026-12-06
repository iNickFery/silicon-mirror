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

    // 1. Ambient Pads across all 7 Acts (0..540s)
    // Cold Open (0..35s): tense dark drone
    let w0 = bell_window(t, 0.5, 3.0, 32.0, 35.5);
    if w0 > 0.001 {
        let swell = 0.65 + 0.35 * smoothstep(8.0, 20.0, t);
        let l = soft_pad_voice(t, 55.0, 0.0025) * 0.20 + soft_pad_voice(t, 146.83, 0.003) * 0.12;
        let r = soft_pad_voice(t + 0.2, 55.0, 0.0025) * 0.20 + soft_pad_voice(t, 220.0, 0.003) * 0.10;
        left += l * w0 * swell;
        right += r * w0 * swell;
    }

    // Act I (35..105s)
    let w1 = bell_window(t, 34.0, 3.5, 102.0, 106.5);
    if w1 > 0.001 {
        let l = soft_pad_voice(t, 73.42, 0.0025) * 0.22 + soft_pad_voice(t + 0.3, 146.83, 0.003) * 0.15;
        let r = soft_pad_voice(t + 0.15, 73.42, 0.0028) * 0.22 + soft_pad_voice(t, 220.0, 0.0035) * 0.12;
        left += l * w1;
        right += r * w1;
    }

    // Act II (105..190s): Warm Dm9 expansive pad
    let w2 = bell_window(t, 103.5, 4.0, 186.5, 191.5);
    if w2 > 0.001 {
        let swell = 0.75 + 0.25 * (t * 0.35).sin();
        let l = (soft_pad_voice(t, 73.42, 0.003)
            + soft_pad_voice(t, 174.61, 0.004) * 0.55
            + soft_pad_voice(t, 261.63, 0.003) * 0.35)
            * 0.15;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.5
            + soft_pad_voice(t, 329.63, 0.0035) * 0.32)
            * 0.15;
        left += l * w2 * swell;
        right += r * w2 * swell;
    }

    // Act III (190..285s): Tension -> Grokking D major lift
    let w3 = bell_window(t, 188.5, 3.5, 282.0, 286.5);
    if w3 > 0.001 {
        let grok = smoothstep(257.5, 263.0, t);
        let root = if t < 223.0 {
            65.41
        } else if t < 258.0 {
            58.27
        } else {
            73.42
        };
        let third = if grok > 0.3 { 185.00 } else { root * 2.5 };
        let l = (soft_pad_voice(t, root, 0.003) + soft_pad_voice(t, third, 0.004) * 0.45) * 0.17;
        let r = (soft_pad_voice(t + 0.08, root * 1.5, 0.0032)
            + soft_pad_voice(t, root * 3.0, 0.004) * (0.4 + 0.25 * grok))
            * 0.17;
        left += l * w3;
        right += r * w3;
    }

    // Act IV (285..365s): Fmaj7 -> Scaling grandeur
    let w4 = bell_window(t, 284.0, 2.5, 362.5, 366.5);
    if w4 > 0.001 {
        let charge = smoothstep(345.0, 365.0, t);
        let l = (soft_pad_voice(t, 87.31, 0.003)
            + soft_pad_voice(t, 130.81, 0.004) * 0.6
            + soft_pad_voice(t, 329.63, 0.005) * (0.28 + 0.35 * charge))
            * 0.16;
        let r = (soft_pad_voice(t + 0.12, 87.31, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.55
            + soft_pad_voice(t, 392.0, 0.005) * (0.24 + 0.35 * charge))
            * 0.16;
        left += l * w4;
        right += r * w4;
    }

    // Act V (365..450s): Emergence pad -> ducks during Dark Shadow (405..430s) -> Alignment warmth
    let w5 = bell_window(t, 364.0, 2.0, 447.0, 452.0);
    if w5 > 0.001 {
        let shadow_duck = 1.0 - bell_window(t, 405.0, 0.4, 427.0, 432.0) * 0.72;
        let l = (soft_pad_voice(t, 73.42, 0.003)
            + soft_pad_voice(t, 146.83, 0.0035) * 0.6
            + soft_pad_voice(t, 293.66, 0.004) * 0.32)
            * 0.16
            * shadow_duck;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.0038) * 0.55
            + soft_pad_voice(t, 440.0, 0.004) * 0.28)
            * 0.16
            * shadow_duck;
        left += l * w5;
        right += r * w5;
    }

    // Act VI (450..540s): Reflective Dm -> warm D Major Picardy resolution
    let w6 = bell_window(t, 448.0, 3.0, 533.0, 539.0);
    if w6 > 0.001 {
        let fuse = smoothstep(498.0, 520.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.0025)
            + soft_pad_voice(t, 185.00, 0.003) * (0.2 + 0.55 * fuse)
            + soft_pad_voice(t, 293.66, 0.003) * 0.35)
            * 0.17;
        let r = (soft_pad_voice(t + 0.09, 110.0, 0.0025)
            + soft_pad_voice(t, 146.83, 0.003) * 0.5
            + soft_pad_voice(t, 220.0, 0.003) * 0.42)
            * 0.17;
        left += l * w6;
        right += r * w6;
    }

    // 2. Rhythmic 150 BPM Sub-Pulse (Acts III, IV, V — ducking during Shadow silence)
    if t >= 198.0 && t <= 445.0 {
        let beat_period = 0.4;
        let beat_idx = ((t - 198.0) / beat_period).floor() as usize;
        let beat_dt = (t - 198.0) - beat_idx as f32 * beat_period;
        let env_pulse = bell_window(t, 198.0, 3.0, 440.0, 445.0);
        let shadow_duck = 1.0 - bell_window(t, 405.0, 0.2, 427.0, 431.0) * 0.85;
        let accent = if beat_idx % 2 == 0 { 1.0 } else { 0.45 };
        let sub_p = impact_sub(beat_dt, 68.0, 38.0, 11.0) * 0.20 * accent * env_pulse * shadow_duck;
        left += sub_p;
        right += sub_p;
    }

    // 3. Cold Open SFX (0..35s)
    if t >= 0.1 && t <= 0.9 {
        let p = glass_ping(t - 0.1, 1174.66, 2.5) * 0.13;
        left += p;
        right += p;
    }
    if (t >= 1.0 && t <= 3.45) || (t >= 5.1 && t <= 7.05) || (t >= 22.0 && t <= 24.85) || (t >= 28.0 && t <= 31.25) {
        let step_t = 0.085;
        let idx = (t / step_t).floor() as usize;
        let dt = t - idx as f32 * step_t;
        let tick = micro_tick(dt, 1420.0 + (idx % 4) as f32 * 180.0) * 0.05;
        left += tick * 0.9;
        right += tick * 1.1;
    }
    if t >= 8.0 && t <= 20.0 {
        let p = smoothstep(8.0, 19.8, t);
        let step_t = 0.14 - p * 0.08;
        let idx = ((t - 8.0) / 0.08).floor() as usize;
        let dt = (t - 8.0) - idx as f32 * 0.08;
        if dt < step_t {
            let tick = micro_tick(dt, 780.0 + p * 800.0) * 0.045 * (0.4 + 0.6 * p);
            let (gl, gr) = pan_gains(((idx as f32) * 1.7).sin() * 0.7);
            left += tick * gl;
            right += tick * gr;
        }
    }
    if t >= 19.95 && t <= 23.5 {
        let boom = impact_sub(t - 19.95, 110.0, 34.0, 2.2) * 0.62;
        let ping = glass_ping(t - 20.0, 587.33, 1.3) * 0.14;
        left += boom + ping;
        right += boom + ping;
    }

    // 4. Act I SFX (35..105s): Heartbeat + IF/ELSE shatter (71.0s) + Laser scan (91.5..100.5s)
    if t >= 39.0 && t <= 53.0 {
        let cycle_period = 0.8;
        let local_c = t - (t / cycle_period).floor() * cycle_period;
        let fade = smoothstep(39.0, 40.5, t) * (1.0 - smoothstep(50.5, 53.0, t));
        let hb = (impact_sub(local_c - 0.12, 72.0, 38.0, 7.5) * 0.48
            + impact_sub(local_c - 0.272, 64.0, 36.0, 9.5) * 0.32)
            * fade;
        left += hb;
        right += hb;
    }
    if t >= 71.0 && t <= 74.5 {
        let dt = t - 71.0;
        let boom = impact_sub(dt, 105.0, 32.0, 2.4) * 0.56;
        let shatter = (dt * 233.08 * TAU).sin() * 0.10 * (-dt * 4.0).exp();
        left += boom + shatter;
        right += boom - shatter;
    }
    if t >= 91.5 && t <= 100.8 {
        let scan_p = smoothstep(91.5, 100.5, t);
        let env = bell_window(t, 91.5, 0.4, 99.8, 100.8);
        let (gl, gr) = pan_gains(-0.8 + scan_p * 1.6);
        let beam_freq = 440.0 + scan_p * 240.0;
        let shimmer = ((t * beam_freq * TAU).sin() * 0.5 + (t * beam_freq * 1.5 * TAU).sin() * 0.25) * 0.10 * env;
        left += shimmer * gl;
        right += shimmer * gr;
    }

    // 5. Act II SFX (105..190s): Cards + Word Anchors + QUEEN golden chord (177.0s)
    let act2_pings = [
        (109.5, 587.33f32, -0.45f32),
        (112.5, 698.46, -0.45),
        (115.5, 880.0, -0.45),
        (147.5, 523.25, -0.25),
        (150.5, 659.25, 0.25),
        (153.5, 783.99, -0.2),
    ];
    for &(pt, pf, pan) in &act2_pings {
        if t >= pt && t <= pt + 3.5 {
            let p = glass_ping(t - pt, pf, 1.5) * 0.12;
            let (gl, gr) = pan_gains(pan);
            left += p * gl;
            right += p * gr;
        }
    }
    if t >= 177.0 && t <= 183.0 {
        let dt = t - 177.0;
        let chord = glass_ping(dt, 587.33, 0.9) * 0.14
            + glass_ping(dt, 880.0, 1.0) * 0.12
            + glass_ping(dt, 1174.66, 1.2) * 0.08
            + impact_sub(dt, 85.0, 36.7, 2.8) * 0.35;
        left += chord;
        right += chord;
    }

    // 6. Act III SFX (190..285s): 3 Error Drops (210.5, 223.0, 234.5s) + Grokking (258.0s) + Flash (285.0s)
    for &et in &[210.5f32, 223.0, 234.5] {
        if t >= et && t <= et + 3.2 {
            let dt = t - et;
            let boom = impact_sub(dt, 115.0, 32.0, 2.4) * 0.62;
            let crunch = (dt * 233.08 * TAU).sin() * 0.11 * (-dt * 4.0).exp();
            left += boom + crunch;
            right += boom - crunch;
        }
    }
    if t >= 242.0 && t <= 258.0 {
        let tl_t = t - 242.0;
        let phase_val = tl_t * 1.1 + tl_t * tl_t * 0.05;
        let frac = phase_val.fract();
        let cycle = phase_val.floor() as usize;
        let arp = [440.0f32, 523.25, 587.33, 659.25, 880.0];
        let p = glass_ping(frac * 0.35, arp[cycle % arp.len()], 8.0) * 0.085;
        let (gl, gr) = pan_gains((cycle as f32 * 0.9).sin() * 0.55);
        left += p * gl;
        right += p * gr;
    }
    if t >= 258.0 && t <= 264.0 {
        let dt = t - 258.0;
        let grok_hit = impact_sub(dt, 110.0, 36.7, 2.0) * 0.58
            + glass_ping(dt, 587.33, 0.9) * 0.15
            + glass_ping(dt, 739.99, 1.0) * 0.12
            + glass_ping(dt, 880.0, 1.1) * 0.12;
        left += grok_hit;
        right += grok_hit;
    }
    if t >= 284.95 && t <= 288.5 {
        let dt = t - 284.95;
        let hit = impact_sub(dt, 96.0, 40.0, 2.8) * 0.48 + glass_ping(dt, 880.0, 1.3) * 0.14;
        left += hit;
        right += hit;
    }

    // 7. Act IV SFX (285..365s): Disambiguation bells + Scaling riser -> 365s Singularity Boom
    for &(at, af) in &[(294.0f32, 659.25f32), (313.5, 783.99), (338.0, 880.0)] {
        if t >= at && t <= at + 3.0 {
            let p = glass_ping(t - at, af, 1.5) * 0.12;
            left += p * 0.75;
            right += p * 0.95;
        }
    }
    if t >= 345.0 && t <= 365.0 {
        let r_p = smoothstep(345.0, 365.0, t);
        let dt = t - 345.0;
        let f_riser = 110.0 + r_p * r_p * 330.0;
        let phase = TAU * (110.0 * dt + 330.0 * dt * r_p * r_p / 3.0);
        let riser = phase.sin() * 0.13 * r_p;
        left += riser + (t * f_riser * 1.5 * TAU).sin() * 0.035 * r_p;
        right += riser + (t * f_riser * 1.505 * TAU).sin() * 0.035 * r_p;
    }
    if t >= 365.0 && t <= 369.0 {
        let dt = t - 365.0;
        let boom = impact_sub(dt, 115.0, 36.7, 2.0) * 0.65;
        let shimmer = glass_ping(dt, 587.33, 1.0) * 0.16 + glass_ping(dt, 1174.66, 1.4) * 0.09;
        left += boom + shimmer * 0.9;
        right += boom + shimmer * 1.1;
    }

    // 8. Act V SFX (365..450s): Creation arp + Dark Shadow Glitch (405..428s) + Alignment (428s)
    if t >= 369.0 && t <= 405.0 {
        let idx = ((t - 369.0) / 0.45).floor() as usize;
        let dt = (t - 369.0) - idx as f32 * 0.45;
        let notes = [587.33f32, 659.25, 880.0, 1046.5, 880.0, 783.99];
        let fade = bell_window(t, 369.0, 1.0, 403.0, 405.0);
        let p = glass_ping(dt, notes[idx % notes.len()], 4.2) * 0.08 * fade;
        let (gl, gr) = pan_gains(((idx % 3) as f32 - 1.0) * 0.55);
        left += p * gl;
        right += p * gr;
    }
    if t >= 405.0 && t <= 429.0 {
        let shadow_env = bell_window(t, 405.0, 0.15, 425.0, 429.0);
        let dt = t - 405.0;
        let slam = impact_sub(dt, 130.0, 29.0, 2.5) * 0.62;
        // Tense low dissonant tritone pulse
        let buzz = ((t * 58.27 * TAU).sin() + (t * 82.41 * TAU).sin() * 0.65) * 0.11 * shadow_env;
        let glitch_tick = if (t * 7.3).fract() < 0.08 {
            ((t * 1640.0 * TAU).sin()) * 0.07 * shadow_env
        } else {
            0.0
        };
        left += slam + buzz + glitch_tick;
        right += slam + buzz - glitch_tick;
    }
    if t >= 427.0 && t <= 433.0 {
        let p = glass_ping(t - 427.0, 587.33, 1.1) * 0.14 + glass_ping(t - 427.2, 880.0, 1.2) * 0.11;
        left += p;
        right += p;
    }

    // 9. Act VI SFX (450..540s): Dual voices + mirror flow chimes + final heartbeat
    if t >= 464.0 && t <= 515.0 {
        let fuse = smoothstep(498.0, 514.0, t);
        let env = bell_window(t, 464.0, 2.0, 510.0, 515.0);
        let (cl, cr) = pan_gains(-0.75 * (1.0 - fuse));
        let (al, ar) = pan_gains(0.75 * (1.0 - fuse));
        let cyan_v = ((t * 329.63 * TAU).sin() + 0.25 * (t * 659.25 * TAU).sin()) * 0.07 * env;
        let amber_v = ((t * 440.0 * TAU).sin() + 0.25 * (t * 880.0 * TAU).sin()) * 0.06 * env;
        left += cyan_v * cl + amber_v * al;
        right += cyan_v * cr + amber_v * ar;
    }
    if t >= 522.0 && t <= 526.0 {
        let hb = impact_sub(t - 522.0, 64.0, 36.7, 3.0) * 0.45;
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
        Self {
            buf: vec![0.0; len],
            idx: 0,
            fb,
            damp,
            store: 0.0,
        }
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
        Self {
            buf: vec![0.0; len],
            idx: 0,
        }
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
