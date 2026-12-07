use std::f32::consts::PI;
use std::fs::File;
use std::io::{self, BufWriter, Write};

pub const SAMPLE_RATE: u32 = 48_000;

#[inline]
fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hash_f(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x as f32) / (u32::MAX as f32)
}

#[inline]
fn noise_t(t: f32) -> f32 {
    let idx = (t * 48_000.0) as u32;
    hash_f(idx) * 2.0 - 1.0
}

#[inline]
fn soft_saw(phase: f32) -> f32 {
    let p = fract(phase);
    let raw = 2.0 * p - 1.0;
    raw - 0.16 * (2.0 * PI * p).sin()
}

#[inline]
fn soft_square(phase: f32) -> f32 {
    let s = (2.0 * PI * fract(phase)).sin();
    (s * 3.2).tanh()
}

#[inline]
fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0f32.powf((midi - 69.0) / 12.0)
}

#[inline]
fn warm_pad(t: f32, freqs: &[f32], detune: f32, cutoff_mod: f32) -> (f32, f32) {
    let mut l = 0.0f32;
    let mut r = 0.0f32;
    for (i, &f) in freqs.iter().enumerate() {
        let d = (i as f32 - 1.5) * detune;
        let f_l = f * (1.0 - d);
        let f_r = f * (1.0 + d);
        let p_l = t * f_l;
        let p_r = t * f_r;
        let s_l = (2.0 * PI * p_l).sin() * 0.58 + (4.0 * PI * p_l).sin() * 0.22 * cutoff_mod;
        let s_r = (2.0 * PI * p_r).sin() * 0.58 + (4.0 * PI * p_r).sin() * 0.22 * cutoff_mod;
        l += s_l;
        r += s_r;
    }
    let norm = 1.0 / (freqs.len() as f32).max(1.0);
    (l * norm, r * norm)
}

#[inline]
fn synth_kick(beat_t: f32) -> f32 {
    if beat_t < 0.0 || beat_t > 0.30 {
        return 0.0;
    }
    let env = (-beat_t * 16.0).exp();
    let f = 46.0 + 135.0 * (-beat_t * 38.0).exp();
    let phase = 2.0 * PI * (46.0 * beat_t + (135.0 / 38.0) * (1.0 - (-beat_t * 38.0).exp()));
    (phase.sin() * env * 1.15).tanh()
}

#[inline]
fn synth_snare(beat_t: f32, seed: u32) -> f32 {
    if beat_t < 0.0 || beat_t > 0.22 {
        return 0.0;
    }
    let body = (2.0 * PI * 195.0 * beat_t).sin() * (-beat_t * 28.0).exp() * 0.45;
    let n = (hash_f(seed.wrapping_add((beat_t * 48_000.0) as u32)) * 2.0 - 1.0)
        * (-beat_t * 22.0).exp()
        * 0.55;
    body + n
}

#[inline]
fn synth_hat(beat_t: f32, seed: u32, open: bool) -> f32 {
    let dur = if open { 0.16 } else { 0.055 };
    if beat_t < 0.0 || beat_t > dur {
        return 0.0;
    }
    let decay = if open { 18.0 } else { 58.0 };
    let idx = (beat_t * 48_000.0) as u32;
    let n = hash_f(seed.wrapping_add(idx * 3)) - hash_f(seed.wrapping_add(idx * 3 + 1));
    n * (-beat_t * decay).exp() * 0.32
}

#[inline]
fn bell_note(dt: f32, freq: f32) -> f32 {
    if dt < 0.0 || dt > 1.8 {
        return 0.0;
    }
    let atk = clamp01(dt * 120.0);
    let env = atk * (-dt * 3.6).exp();
    let fm = (2.0 * PI * freq * 2.756 * dt).sin() * 1.4 * (-dt * 8.0).exp();
    (2.0 * PI * freq * dt + fm).sin() * env
}

#[inline]
fn impact_boom(t: f32, hit_t: f32, power: f32) -> f32 {
    let dt = t - hit_t;
    if dt < 0.0 || dt > 1.8 {
        return 0.0;
    }
    let atk = clamp01(dt * 180.0);
    let sub = (2.0 * PI * (42.0 * dt + (140.0 / 20.0) * (1.0 - (-dt * 20.0).exp()))).sin()
        * (-dt * 2.6).exp();
    let crunch = noise_t(t) * (-dt * 11.0).exp() * 0.45;
    (sub * 0.9 + crunch) * atk * power
}

#[inline]
fn synth_sample(t: f32) -> (f32, f32) {
    let ch = ((t / 45.0).floor() as usize).min(11);
    let local_t = t - (ch as f32) * 45.0;

    // Subtle chapter transition dip/crossfade
    let edge_in = smoothstep(0.0, 0.35, local_t);
    let edge_out = 1.0 - smoothstep(44.5, 45.0, local_t);
    let ch_env = (edge_in * edge_out).max(0.15);

    // Master start and end envelope for 540s
    let master_env = smoothstep(0.0, 1.2, t) * (1.0 - smoothstep(534.0, 539.8, t));

    // Dynamic tempo per chapter (matches Alan Becker fast-paced energy)
    let bpm = match ch {
        0 => 118.0,  // Spark & Bit
        1 => 126.0,  // Cage of Logic
        2 => 136.0,  // Vector Playground
        3 => 142.0,  // Loss Landscape
        4 => 146.0,  // Sentence Arena
        5 => 138.0,  // Creation Forge
        6 => 150.0,  // Birth of the Titan
        7 => 156.0,  // The Betrayal
        8 => 162.0,  // Equation Battle
        9 => 122.0,  // Alignment
        10 => 132.0, // Cosmic Singularity
        _ => 92.0,   // The Silicon Mirror (quiet coda)
    };
    let beat_dur = 60.0 / bpm;
    let beat_idx = (t / beat_dur).floor() as u32;
    let beat_t = t - (beat_idx as f32) * beat_dur;
    let sub_dur = beat_dur * 0.5;
    let sub_idx = (t / sub_dur).floor() as u32;
    let sub_t = t - (sub_idx as f32) * sub_dur;

    // Harmonic chord progression (A minor -> F -> C -> G / E minor heroic)
    let chord_bar = (beat_idx / 8) % 4;
    let roots_midi = match ch {
        0 | 1 | 11 => [57.0, 53.0, 60.0, 55.0], // Am F C G
        2 | 4 | 5 => [57.0, 60.0, 62.0, 64.0],  // Am C Dm Em
        3 | 7 | 8 => [52.0, 53.0, 55.0, 59.0],  // Em F G B (tense)
        6 | 10 => [57.0, 55.0, 53.0, 59.0],     // Am G F B
        _ => [57.0, 53.0, 60.0, 64.0],          // Am F C Em
    };
    let r_m = roots_midi[chord_bar as usize];
    let chord_freqs = [
        midi_to_hz(r_m - 12.0),
        midi_to_hz(r_m),
        midi_to_hz(r_m + 3.0),
        midi_to_hz(r_m + 7.0),
        midi_to_hz(r_m + 12.0),
    ];

    let pad_cutoff = match ch {
        7 | 8 => 1.0,
        9 | 11 => 0.35,
        _ => 0.65,
    };
    let (pad_l, pad_r) = warm_pad(t, &chord_freqs, 0.0022, pad_cutoff);

    let pad_gain = match ch {
        0 => 0.22,
        7 | 8 => 0.20,
        9 | 10 => 0.34,
        11 => 0.26,
        _ => 0.25,
    };

    let mut mix_l = pad_l * pad_gain * ch_env;
    let mut mix_r = pad_r * pad_gain * ch_env;

    // Kinetic Alan Becker Arpeggio / Chiptune-Synth Plucks
    let arp_pattern = [0.0f32, 7.0, 12.0, 15.0, 19.0, 12.0, 7.0, 3.0];
    let step_idx = (sub_idx as usize) % arp_pattern.len();
    let arp_midi = r_m + 12.0 + arp_pattern[step_idx];
    let arp_f = midi_to_hz(arp_midi);
    let arp_env = clamp01(sub_t * 140.0) * (-sub_t * (if ch >= 6 && ch <= 8 { 14.0 } else { 9.5 })).exp();

    let arp_wave = if ch == 0 || ch == 1 {
        // Minimalist math ping / sine+tri pluck
        (2.0 * PI * arp_f * sub_t).sin() * 0.7 + soft_square(arp_f * sub_t) * 0.25
    } else if ch == 7 || ch == 8 {
        // Intense combat synth lead
        soft_saw(arp_f * sub_t) * 0.6 + soft_square(arp_f * 0.5 * sub_t) * 0.4
    } else {
        bell_note(sub_t, arp_f) * 0.85
    };

    let arp_gain = match ch {
        0 => 0.16 * smoothstep(2.0, 12.0, local_t),
        1 => 0.20,
        2 | 3 | 4 | 5 => 0.24,
        6 => 0.26,
        7 | 8 => 0.28,
        9 => 0.16,
        10 => 0.22 * (1.0 - smoothstep(35.0, 44.0, local_t)),
        _ => 0.10 * (1.0 - smoothstep(25.0, 38.0, local_t)),
    };
    let pan = ((step_idx as f32 / 7.0) - 0.5) * 0.55;
    mix_l += arp_wave * arp_env * arp_gain * (0.75 - pan * 0.35);
    mix_r += arp_wave * arp_env * arp_gain * (0.75 + pan * 0.35);

    // Driving Bassline (Ch1..Ch10)
    if ch >= 1 && ch <= 10 && !(ch == 10 && local_t > 38.0) {
        let bass_f = midi_to_hz(r_m - 24.0);
        let b_env = clamp01(sub_t * 100.0) * (-sub_t * 5.2).exp();
        let bass = (2.0 * PI * bass_f * t).sin() * 0.65 + soft_saw(bass_f * t) * 0.35;
        let bass_gain = match ch {
            7 | 8 => 0.32,
            6 | 10 => 0.26,
            9 => 0.14,
            _ => 0.22,
        };
        mix_l += bass * b_env * bass_gain;
        mix_r += bass * b_env * bass_gain;
    }

    // Percussion Engine (Kick, Snare, Hats)
    if ch >= 1 && ch <= 10 && !(ch == 9 && local_t < 15.0) && !(ch == 10 && local_t > 38.0) {
        let kick_on = match ch {
            1 => beat_idx % 2 == 0,
            _ => true,
        };
        let kick = if kick_on { synth_kick(beat_t) } else { 0.0 };
        let snare = if beat_idx % 2 == 1 {
            synth_snare(beat_t, beat_idx * 97)
        } else {
            0.0
        };
        let hat = synth_hat(sub_t, sub_idx * 53, sub_idx % 4 == 2);

        let drum_gain = match ch {
            7 | 8 => 0.36,
            6 => 0.30,
            2 | 3 | 4 | 5 | 10 => 0.24,
            1 => 0.18,
            _ => 0.12,
        };
        mix_l += (kick * 0.85 + snare * 0.65 + hat * 0.38) * drum_gain;
        mix_r += (kick * 0.85 + snare * 0.65 + hat * 0.52) * drum_gain;
    }

    // Chapter-Specific Kinetic SFX & Impacts (synced to postfx.rs & scenes)
    let mut sfx_l = 0.0f32;
    let mut sfx_r = 0.0f32;

    // Major impacts matching postfx::chroma_for_time
    let impact_hits: [(f32, f32); 13] = [
        (5.8, 0.45),   // Ch0: 0/1 split
        (27.5, 0.72),  // Ch0: 256 power burst
        (72.0, 0.80),  // Ch1: IF/ELSE cage shatter
        (127.5, 0.65), // Ch2: QUEEN vector burst
        (157.0, 0.62), // Ch3: Loss impact 1
        (164.0, 0.66), // Ch3: Loss impact 2
        (179.0, 0.85), // Ch3: Hypernova dive
        (224.0, 0.70), // Ch4: Gyro launch
        (304.0, 0.90), // Ch6: Omega Boss awakening
        (316.5, 0.95), // Ch7: NaN corruption!
        (350.5, 0.88), // Ch7: Shield parry!
        (396.0, 1.00), // Ch8: Black hole smash on Omega!
        (527.0, 0.55), // Ch11: Mirror hand touch!
    ];

    for &(hit_t, pow) in &impact_hits {
        let boom = impact_boom(t, hit_t, pow);
        sfx_l += boom;
        sfx_r += boom;
    }

    // Ch0 domino cascade ticks (14..26s)
    if t >= 14.0 && t <= 26.0 {
        let tick_dt = fract(t * 7.5) / 7.5;
        let tick = bell_note(tick_dt, 880.0 + ((t - 14.0) * 65.0)) * 0.16;
        sfx_l += tick;
        sfx_r += tick * 0.85;
    }

    // Ch5 Creation Forge shimmering sweeps (225..270s)
    if ch == 5 {
        let shimmer = (2.0 * PI * (520.0 + (t * 2.1).sin() * 140.0) * t).sin() * 0.05;
        sfx_l += shimmer;
        sfx_r -= shimmer * 0.6;
    }

    // Ch7 NaN Corruption glitch & boss lasers (316..360s)
    if t >= 316.0 && t <= 318.8 {
        let g = soft_square(t * (190.0 + (t * 43.0).sin() * 120.0)) * 0.35
            + noise_t(t) * 0.25;
        sfx_l += g;
        sfx_r -= g * 0.7;
    }
    if ch == 7 && t >= 322.0 {
        // Periodic crimson laser zaps
        let z_cycle = fract(t * 1.35);
        if z_cycle < 0.18 {
            let z_f = 1600.0 * (-z_cycle * 14.0).exp() + 180.0;
            let zap = soft_saw(z_f * z_cycle) * 0.18 * (1.0 - z_cycle / 0.18);
            sfx_l += zap;
            sfx_r += zap * 0.9;
        }
        // 350.5s Metallic parry clang!
        let dt_parry = t - 350.5;
        if dt_parry >= 0.0 && dt_parry < 1.2 {
            let clang = bell_note(dt_parry, 1180.0) * 0.45 + bell_note(dt_parry, 1730.0) * 0.35;
            sfx_l += clang;
            sfx_r += clang;
        }
    }

    // Ch8 Black Hole gravitational rumble & sin(x) whips (360..405s)
    if ch == 8 {
        if local_t >= 16.0 && local_t <= 36.0 {
            let intensity = smoothstep(16.0, 26.0, local_t) * (1.0 - smoothstep(34.5, 37.0, local_t));
            let rumble = ((2.0 * PI * 54.0 * t).sin() * 0.6 + (2.0 * PI * 81.0 * t).sin() * 0.4)
                * intensity
                * 0.28;
            sfx_l += rumble;
            sfx_r += rumble;
        }
        let whip_dt = fract(t * 0.85);
        if whip_dt < 0.22 && local_t < 15.0 {
            let wf = 420.0 + whip_dt * 2400.0;
            let whip = (2.0 * PI * wf * whip_dt).sin() * (-whip_dt * 12.0).exp() * 0.18;
            sfx_l += whip;
            sfx_r += whip * 0.7;
        }
    }

    // Ch9 Alignment golden chimes (412..440s)
    if ch == 9 && local_t >= 6.0 && local_t <= 35.0 {
        let chime_dt = fract(t * 1.5) / 1.5;
        let idx = ((t * 1.5).floor() as usize) % 5;
        let pent = [523.25, 587.33, 659.25, 783.99, 1046.5];
        let chime = bell_note(chime_dt, pent[idx]) * 0.16;
        sfx_l += chime * 0.9;
        sfx_r += chime * 1.1;
    }

    // Ch10 Galaxy Collapse sweep (485..495s)
    if t >= 485.0 && t <= 495.0 {
        let p = (t - 485.0) / 10.0;
        let freq = 110.0 + p * p * 1200.0;
        let rise = (2.0 * PI * freq * (t - 485.0)).sin() * p * 0.24;
        sfx_l += rise;
        sfx_r += rise;
    }

    // Ch11 Mirror Hand Touch pure harmonic chord (527..539s)
    if t >= 527.0 && t <= 539.5 {
        let dt = t - 527.0;
        let ring = bell_note(dt, 440.0) * 0.22
            + bell_note(dt, 659.25) * 0.18
            + bell_note(dt, 880.0) * 0.15
            + bell_note(dt, 1108.73) * 0.12;
        sfx_l += ring;
        sfx_r += ring;
    }

    let out_l = (mix_l + sfx_l) * master_env;
    let out_r = (mix_r + sfx_r) * master_env;
    (out_l.tanh(), out_r.tanh())
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    feedback: f32,
    damp: f32,
    filter_store: f32,
}

impl Comb {
    fn new(size: usize, feedback: f32, damp: f32) -> Self {
        Self {
            buf: vec![0.0; size],
            idx: 0,
            feedback,
            damp,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.filter_store = out * (1.0 - self.damp) + self.filter_store * self.damp;
        self.buf[self.idx] = input + self.filter_store * self.feedback;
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
    feedback: f32,
}

impl Allpass {
    fn new(size: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; size],
            idx: 0,
            feedback,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let bufout = self.buf[self.idx];
        let out = -input + bufout;
        self.buf[self.idx] = input + bufout * self.feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

pub fn generate_wav(path: &str, duration_secs: f32) -> io::Result<()> {
    let total_samples = (duration_secs * SAMPLE_RATE as f32).round() as u32;
    let data_bytes = total_samples * 4;
    let file = File::create(path)?;
    let mut w = BufWriter::with_capacity(256 * 1024, file);

    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_bytes).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?;
    w.write_all(&2u16.to_le_bytes())?;
    w.write_all(&SAMPLE_RATE.to_le_bytes())?;
    w.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?;
    w.write_all(&4u16.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_bytes.to_le_bytes())?;

    let mut combs_l = [
        Comb::new(1557, 0.80, 0.25),
        Comb::new(1617, 0.80, 0.25),
        Comb::new(1491, 0.80, 0.25),
        Comb::new(1422, 0.80, 0.25),
    ];
    let mut combs_r = [
        Comb::new(1580, 0.80, 0.25),
        Comb::new(1640, 0.80, 0.25),
        Comb::new(1514, 0.80, 0.25),
        Comb::new(1445, 0.80, 0.25),
    ];
    let mut ap_l = [Allpass::new(225, 0.5), Allpass::new(556, 0.5)];
    let mut ap_r = [Allpass::new(248, 0.5), Allpass::new(579, 0.5)];

    let delay_len_l = (SAMPLE_RATE as f32 * 0.375) as usize;
    let delay_len_r = (SAMPLE_RATE as f32 * 0.250) as usize;
    let mut d_buf_l = vec![0.0f32; delay_len_l];
    let mut d_buf_r = vec![0.0f32; delay_len_r];
    let mut d_idx_l = 0usize;
    let mut d_idx_r = 0usize;

    let inv_sr = 1.0 / SAMPLE_RATE as f32;
    let mut chunk_bytes = Vec::with_capacity(4096 * 4);

    for i in 0..total_samples {
        let t = i as f32 * inv_sr;
        let (dry_l, dry_r) = synth_sample(t);

        let dl_out = d_buf_l[d_idx_l];
        let dr_out = d_buf_r[d_idx_r];
        d_buf_l[d_idx_l] = dry_l + dr_out * 0.32;
        d_buf_r[d_idx_r] = dry_r + dl_out * 0.32;
        d_idx_l = (d_idx_l + 1) % delay_len_l;
        d_idx_r = (d_idx_r + 1) % delay_len_r;

        let in_l = dry_l + dl_out * 0.16;
        let in_r = dry_r + dr_out * 0.16;

        let mut wet_l = 0.0f32;
        let mut wet_r = 0.0f32;
        for c in &mut combs_l {
            wet_l += c.process(in_l);
        }
        for c in &mut combs_r {
            wet_r += c.process(in_r);
        }
        for a in &mut ap_l {
            wet_l = a.process(wet_l);
        }
        for a in &mut ap_r {
            wet_r = a.process(wet_r);
        }

        let final_l = ((dry_l * 0.78 + dl_out * 0.12 + wet_l * 0.09) * 0.85).tanh();
        let final_r = ((dry_r * 0.78 + dr_out * 0.12 + wet_r * 0.09) * 0.85).tanh();

        let s_l = (final_l.clamp(-1.0, 1.0) * 32767.0) as i16;
        let s_r = (final_r.clamp(-1.0, 1.0) * 32767.0) as i16;
        chunk_bytes.extend_from_slice(&s_l.to_le_bytes());
        chunk_bytes.extend_from_slice(&s_r.to_le_bytes());

        if chunk_bytes.len() >= 4096 * 4 {
            w.write_all(&chunk_bytes)?;
            chunk_bytes.clear();
        }
    }

    if !chunk_bytes.is_empty() {
        w.write_all(&chunk_bytes)?;
    }

    w.flush()?;
    Ok(())
}
