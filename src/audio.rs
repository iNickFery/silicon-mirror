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

    // 1. Continuous deep ambient pad bed across all 6 scenes
    let w1 = bell_window(t, 0.4, 2.2, 10.5, 13.5);
    if w1 > 0.001 {
        let l = soft_pad_voice(t, 73.42, 0.0025) * 0.22
            + soft_pad_voice(t + 0.3, 146.83, 0.003) * 0.15;
        let r = soft_pad_voice(t + 0.15, 73.42, 0.0028) * 0.22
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
            * 0.15;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.5
            + soft_pad_voice(t, 329.63, 0.0035) * 0.32)
            * 0.15;
        left += l * w2 * swell;
        right += r * w2 * swell;
    }

    let w3 = bell_window(t, 26.0, 2.0, 43.5, 46.0);
    if w3 > 0.001 {
        let tension = smoothstep(27.0, 44.5, t);
        let root = if t < 34.15 {
            65.41
        } else if t < 39.2 {
            58.27
        } else {
            73.42
        };
        let l = (soft_pad_voice(t, root, 0.003)
            + soft_pad_voice(t, root * 2.5, 0.004) * (0.35 + 0.3 * tension))
            * 0.17;
        let r = (soft_pad_voice(t + 0.08, root * 1.5, 0.0032)
            + soft_pad_voice(t, root * 3.0, 0.004) * (0.35 + 0.35 * tension))
            * 0.17;
        left += l * w3;
        right += r * w3;
    }

    let w4 = bell_window(t, 44.5, 1.5, 60.8, 62.5);
    if w4 > 0.001 {
        let charge = smoothstep(56.0, 62.0, t);
        let l = (soft_pad_voice(t, 87.31, 0.003)
            + soft_pad_voice(t, 130.81, 0.004) * 0.6
            + soft_pad_voice(t, 329.63, 0.005) * (0.28 + 0.3 * charge))
            * 0.16;
        let r = (soft_pad_voice(t + 0.12, 87.31, 0.003)
            + soft_pad_voice(t, 220.0, 0.004) * 0.55
            + soft_pad_voice(t, 392.0, 0.005) * (0.24 + 0.3 * charge))
            * 0.16;
        left += l * w4;
        right += r * w4;
    }

    let w5 = bell_window(t, 61.5, 1.2, 76.5, 79.0);
    if w5 > 0.001 {
        let galaxy = smoothstep(71.5, 78.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.003)
            + soft_pad_voice(t, 146.83, 0.0035) * 0.6
            + soft_pad_voice(t, 293.66, 0.004) * (0.25 + 0.35 * galaxy))
            * 0.16;
        let r = (soft_pad_voice(t + 0.1, 110.0, 0.003)
            + soft_pad_voice(t, 220.0, 0.0038) * 0.55
            + soft_pad_voice(t, 440.0, 0.004) * (0.2 + 0.35 * galaxy))
            * 0.16;
        left += l * w5;
        right += r * w5;
    }

    // Scene 6 Picardy major resolution (D major warm glow)
    let w6 = bell_window(t, 77.5, 1.8, 87.0, 89.3);
    if w6 > 0.001 {
        let fuse = smoothstep(81.0, 86.0, t);
        let l = (soft_pad_voice(t, 73.42, 0.0025)
            + soft_pad_voice(t, 185.00, 0.003) * (0.3 + 0.45 * fuse)
            + soft_pad_voice(t, 293.66, 0.003) * 0.35)
            * 0.17;
        let r = (soft_pad_voice(t + 0.09, 110.0, 0.0025)
            + soft_pad_voice(t, 146.83, 0.003) * 0.5
            + soft_pad_voice(t, 220.0, 0.003) * 0.42)
            * 0.17;
        left += l * w6;
        right += r * w6;
    }

    // 2. Rhythmic 150 BPM / 75 BPM sub-pulse (t = 28..76s)
    if t >= 28.0 && t <= 76.5 {
        let beat_period = 0.4; // 150 BPM
        let beat_idx = ((t - 28.0) / beat_period).floor() as usize;
        let beat_dt = (t - 28.0) - beat_idx as f32 * beat_period;
        let env_pulse = bell_window(t, 28.0, 2.0, 74.0, 76.5);
        // Duck slightly around error drop
        let err_duck = 1.0 - bell_window(t, 34.0, 0.15, 34.6, 35.4) * 0.85;
        let accent = if beat_idx % 2 == 0 { 1.0 } else { 0.48 };
        let sub_p = impact_sub(beat_dt, 68.0, 38.0, 11.0) * 0.22 * accent * env_pulse * err_duck;
        left += sub_p;
        right += sub_p;
    }

    // 3. Scene 1 SFX: Opening pixel spark + typewriter (0.15..1.8s) + Heartbeat + Split + Laser
    if t >= 0.05 && t <= 2.2 {
        if t < 0.8 {
            let spark = glass_ping(t - 0.05, 1174.66, 3.0) * 0.12;
            left += spark;
            right += spark;
        }
        if t >= 0.22 && t <= 1.75 {
            let step_t = 0.085;
            let idx = ((t - 0.22) / step_t).floor() as usize;
            let dt = (t - 0.22) - idx as f32 * step_t;
            let tick = micro_tick(dt, 1480.0 + (idx % 4) as f32 * 160.0) * 0.055;
            left += tick * 0.9;
            right += tick * 1.1;
        }
    }

    if t >= 2.0 && t < 7.6 {
        let cycle_period = 0.8;
        let cycle_idx = (t / cycle_period).floor();
        let local_c = t - cycle_idx * cycle_period;
        let beat1_dt = local_c - 0.12;
        let beat2_dt = local_c - 0.272;
        let fade = smoothstep(2.0, 2.4, t) * (1.0 - smoothstep(6.2, 7.5, t));
        let hb = (impact_sub(beat1_dt, 72.0, 38.0, 7.5) * 0.50
            + impact_sub(beat2_dt, 64.0, 36.0, 9.5) * 0.34)
            * fade;
        left += hb;
        right += hb;
    }

    if t >= 3.0 && t <= 7.0 {
        let c1 = glass_ping(t - 3.05, 587.33, 1.4) * 0.13;
        let c2 = glass_ping(t - 3.6, 880.0, 1.2) * 0.10;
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
            * 0.10
            * env;
        // Quantized scan data ticks
        let tick_idx = ((t - 7.2) / 0.22).floor() as usize;
        let tick_dt = (t - 7.2) - tick_idx as f32 * 0.22;
        let chirp = micro_tick(tick_dt, 980.0 + (tick_idx % 5) as f32 * 180.0) * 0.045 * env;
        left += (shimmer + chirp) * gl;
        right += (shimmer + chirp) * gr;
    }

    // 4. Scene 2 SFX: Modality cards chimes
    let card_events = [(12.2, 587.33f32), (13.4, 698.46), (14.6, 880.0)];
    for &(ct, cf) in &card_events {
        if t >= ct && t <= ct + 3.5 {
            let p = glass_ping(t - ct, cf, 1.6) * 0.13;
            let (gl, gr) = pan_gains(-0.45);
            left += p * gl;
            right += p * gr;
        }
    }

    // 5. Scene 3 SFX: Forward pulses, Coral Error Impact (34.15s), Backprop & Convergence
    if t >= 31.0 && t <= 34.1 {
        let step = ((t - 31.0) / 0.38).floor();
        let dt = (t - 31.0) - step * 0.38;
        let f = 293.66 * (1.0 + step * 0.08);
        let p = glass_ping(dt, f, 6.0) * 0.075;
        let (gl, gr) = pan_gains(-0.6 + (step / 8.0) * 1.2);
        left += p * gl;
        right += p * gr;
    }
    if t >= 34.15 && t <= 37.5 {
        let dt = t - 34.15;
        let boom = impact_sub(dt, 118.0, 32.0, 2.3) * 0.65;
        let crunch = (dt * 233.08 * TAU).sin() * 0.11 * (-dt * 4.0).exp()
            + (dt * 246.94 * TAU).sin() * 0.09 * (-dt * 4.5).exp();
        left += boom + crunch * 0.9;
        right += boom + crunch * 1.1;
    }
    if t >= 35.2 && t <= 39.5 {
        let bp_notes = [(35.2, 659.25f32), (36.2, 587.33), (37.2, 523.25), (38.2, 440.0)];
        for &(nt, nf) in &bp_notes {
            if t >= nt && t <= nt + 2.5 {
                let p = glass_ping(t - nt, nf, 2.2) * 0.10;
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
        let p = glass_ping(note_dt, freq, 8.5) * 0.09 * smoothstep(39.2, 40.0, t);
        let pan = (cycle as f32 * 0.9).sin() * 0.55;
        let (gl, gr) = pan_gains(pan);
        left += p * gl;
        right += p * gr;
    }
    if t >= 44.95 && t <= 48.0 {
        let dt = t - 44.95;
        let hit = impact_sub(dt, 92.0, 40.0, 3.0) * 0.45
            + glass_ping(dt, 587.33, 1.3) * 0.15
            + glass_ping(dt, 880.0, 1.4) * 0.12;
        left += hit;
        right += hit;
    }

    // 6. Scene 4 SFX: Attention chimes + Orbital riser -> 62.0s Singularity burst
    let attn_bells = [(49.2, 659.25f32), (53.4, 783.99), (55.4, 880.0)];
    for &(at, af) in &attn_bells {
        if t >= at && t <= at + 3.0 {
            let p = glass_ping(t - at, af, 1.5) * 0.13;
            left += p * 0.7;
            right += p * 0.9;
        }
    }
    if t >= 57.0 && t <= 62.0 {
        let r_p = smoothstep(57.0, 62.0, t);
        let dt = t - 57.0;
        let f_riser = 110.0 + r_p * r_p * 330.0;
        let phase = TAU * (110.0 * dt + 330.0 * dt * r_p * r_p / 3.0);
        let riser = phase.sin() * 0.13 * r_p;
        left += riser + (t * f_riser * 1.5 * TAU).sin() * 0.035 * r_p;
        right += riser + (t * f_riser * 1.505 * TAU).sin() * 0.035 * r_p;
    }
    if t >= 62.0 && t <= 65.5 {
        let dt = t - 62.0;
        let boom = impact_sub(dt, 110.0, 36.7, 2.2) * 0.60;
        let shimmer = glass_ping(dt, 587.33, 1.1) * 0.15 + glass_ping(dt, 1174.66, 1.5) * 0.08;
        left += boom + shimmer * 0.9;
        right += boom + shimmer * 1.1;
    }

    // 7. Scene 5 SFX: Creation arpeggio + Code cursor chirps
    if t >= 63.0 && t <= 74.5 {
        let idx = ((t - 63.0) / 0.45).floor() as usize;
        let dt = (t - 63.0) - idx as f32 * 0.45;
        let notes = [587.33f32, 659.25, 880.0, 1046.5, 880.0, 783.99];
        let freq = notes[idx % notes.len()];
        let fade = bell_window(t, 63.0, 0.8, 72.0, 74.5);
        let p = glass_ping(dt, freq, 4.2) * 0.085 * fade;
        let pan = ((idx % 3) as f32 - 1.0) * 0.55;
        let (gl, gr) = pan_gains(pan);
        left += p * gl;
        right += p * gr;

        // Soft cursor ticks synced to code panel
        if t <= 72.0 {
            let row_idx = ((t - 63.0) / 0.208).floor() as usize;
            let row_dt = (t - 63.0) - row_idx as f32 * 0.208;
            let chirp = micro_tick(row_dt, 1320.0 + (row_idx % 3) as f32 * 220.0) * 0.032 * fade;
            left += chirp * 0.85;
            right += chirp * 0.35;
        }
    }

    // 8. Scene 6 SFX: Dual voices converging + final calm heartbeat
    if t >= 78.5 && t <= 87.5 {
        let fuse = smoothstep(82.5, 86.2, t);
        let env = bell_window(t, 78.5, 1.2, 85.8, 87.5);
        let (cl, cr) = pan_gains(-0.75 * (1.0 - fuse));
        let (al, ar) = pan_gains(0.75 * (1.0 - fuse));
        let cyan_v = ((t * 329.63 * TAU).sin() + 0.25 * (t * 659.25 * TAU).sin()) * 0.075 * env;
        let amber_v = ((t * 440.0 * TAU).sin() + 0.25 * (t * 880.0 * TAU).sin()) * 0.065 * env;
        left += cyan_v * cl + amber_v * al;
        right += cyan_v * cr + amber_v * ar;
    }
    if t >= 86.2 && t <= 89.0 {
        let hb = impact_sub(t - 86.2, 64.0, 36.7, 3.2) * 0.45;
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
    // Schroeder reverb + subtle stereo ping-pong delay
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

        // Cross-coupled stereo delay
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

        let master = smoothstep(0.0, 0.08, t) * (1.0 - smoothstep(duration_secs - 0.85, duration_secs, t));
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
