mod audio;
mod engine;
mod kurzgesagt;
mod postfx;
mod scenes;

use rayon::prelude::*;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::time::Instant;
use tiny_skia::Pixmap;

const DURATION_SECS: f32 = 300.0;

struct Config {
    width: u32,
    height: u32,
    fps: u32,
    crf: u32,
    chunk: u32,
    total_chunks: u32,
    output: String,
    audio_only: bool,
    no_audio: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60,
            crf: 16,
            chunk: 0,
            total_chunks: 1,
            output: "silicon_mirror.mp4".to_string(),
            audio_only: false,
            no_audio: false,
        }
    }
}

fn parse_args() -> Config {
    let mut cfg = Config::default();
    let mut output_explicit = false;
    let args: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--preview" => {
                cfg.width = 960;
                cfg.height = 540;
                cfg.fps = 30;
                cfg.crf = 21;
                if !output_explicit {
                    cfg.output = "preview.mp4".to_string();
                }
            }
            "--audio-only" => {
                cfg.audio_only = true;
            }
            "--no-audio" => {
                cfg.no_audio = true;
            }
            "--width" if i + 1 < args.len() => {
                i += 1;
                cfg.width = args[i].parse().expect("Invalid --width");
            }
            "--height" if i + 1 < args.len() => {
                i += 1;
                cfg.height = args[i].parse().expect("Invalid --height");
            }
            "--fps" if i + 1 < args.len() => {
                i += 1;
                cfg.fps = args[i].parse().expect("Invalid --fps");
            }
            "--crf" if i + 1 < args.len() => {
                i += 1;
                cfg.crf = args[i].parse().expect("Invalid --crf");
            }
            "--chunk" if i + 1 < args.len() => {
                i += 1;
                cfg.chunk = args[i].parse().expect("Invalid --chunk");
            }
            "--total-chunks" if i + 1 < args.len() => {
                i += 1;
                cfg.total_chunks = args[i].parse().expect("Invalid --total-chunks");
            }
            "--output" if i + 1 < args.len() => {
                i += 1;
                cfg.output = args[i].clone();
                output_explicit = true;
            }
            other => {
                eprintln!("Unknown argument ignored: {other}");
            }
        }
        i += 1;
    }
    if cfg.audio_only && !output_explicit {
        cfg.output = "soundtrack.wav".to_string();
    }
    assert!(cfg.total_chunks >= 1, "--total-chunks must be >= 1");
    assert!(cfg.chunk < cfg.total_chunks, "--chunk must be < --total-chunks");
    cfg
}

fn render_frame_bytes(frame: u32, fps: u32, width: u32, height: u32) -> Vec<u8> {
    let mut pixmap = Pixmap::new(width, height).expect("Failed to allocate Pixmap");
    let t = frame as f32 / fps as f32;

    if t < 24.0 {
        scenes::scene0::render(&mut pixmap, (t / 24.0).clamp(0.0, 1.0), t);
    } else if t < 54.0 {
        scenes::scene1::render(&mut pixmap, ((t - 24.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 84.0 {
        scenes::scene2::render(&mut pixmap, ((t - 54.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 114.0 {
        scenes::scene3::render(&mut pixmap, ((t - 84.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 144.0 {
        scenes::scene4::render(&mut pixmap, ((t - 114.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 174.0 {
        scenes::scene5::render(&mut pixmap, ((t - 144.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 204.0 {
        scenes::scene6::render(&mut pixmap, ((t - 174.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 234.0 {
        scenes::scene7::render(&mut pixmap, ((t - 204.0) / 30.0).clamp(0.0, 1.0), t);
    } else if t < 264.0 {
        scenes::scene8::render(&mut pixmap, ((t - 234.0) / 30.0).clamp(0.0, 1.0), t);
    } else {
        scenes::scene9::render(&mut pixmap, ((t - 264.0) / 36.0).clamp(0.0, 1.0), t);
    }

    postfx::apply_post_fx(
        &mut pixmap,
        frame,
        postfx::chroma_for_time(t),
        postfx::bloom_for_time(t),
        postfx::glitch_for_time(t),
    );

    pixmap.take()
}

fn main() -> io::Result<()> {
    let cfg = parse_args();

    if cfg.audio_only {
        let t0 = Instant::now();
        println!(
            "Silicon Mirror | Synthesizing {}s 48kHz stereo soundtrack -> '{}'",
            DURATION_SECS, cfg.output
        );
        audio::generate_wav(&cfg.output, DURATION_SECS)?;
        println!(
            "Done! Saved '{}' in {:.2}s",
            cfg.output,
            t0.elapsed().as_secs_f32()
        );
        return Ok(());
    }

    let total_frames = (DURATION_SECS * cfg.fps as f32).round() as u32;
    let start_frame = ((total_frames as u64 * cfg.chunk as u64) / cfg.total_chunks as u64) as u32;
    let end_frame = ((total_frames as u64 * (cfg.chunk as u64 + 1)) / cfg.total_chunks as u64) as u32;
    let chunk_frames = end_frame - start_frame;

    let frame_bytes = (cfg.width as usize) * (cfg.height as usize) * 4;
    let batch_size = ((256 * 1024 * 1024) / frame_bytes.max(1)).clamp(2, 64) as u32;

    let temp_audio_path = if cfg.total_chunks == 1 && !cfg.no_audio {
        let wav_path = format!("{}.soundtrack.wav", cfg.output);
        println!("Synthesizing procedural stereo soundtrack -> '{wav_path}'");
        audio::generate_wav(&wav_path, DURATION_SECS)?;
        Some(wav_path)
    } else {
        None
    };

    println!(
        "Silicon Mirror | Chunk {}/{} | Frames {}..{} ({} frames) | {}x{}@{}fps | Rayon threads: {} | Batch: {}",
        cfg.chunk + 1,
        cfg.total_chunks,
        start_frame,
        end_frame,
        chunk_frames,
        cfg.width,
        cfg.height,
        cfg.fps,
        rayon::current_num_threads(),
        batch_size
    );

    let size_arg = format!("{}x{}", cfg.width, cfg.height);
    let fps_arg = cfg.fps.to_string();
    let crf_arg = cfg.crf.to_string();
    let gop_arg = cfg.fps.to_string();

    let mut ff_args: Vec<String> = [
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-vcodec",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &size_arg,
        "-r",
        &fps_arg,
        "-i",
        "-",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    if let Some(ref wav_path) = temp_audio_path {
        ff_args.push("-i".to_string());
        ff_args.push(wav_path.clone());
    }

    ff_args.extend(
        [
            "-c:v",
            "libx264",
            "-preset",
            "slow",
            "-crf",
            &crf_arg,
            "-pix_fmt",
            "yuv420p",
            "-profile:v",
            "high",
            "-g",
            &gop_arg,
            "-video_track_timescale",
            "90000",
        ]
        .into_iter()
        .map(String::from),
    );

    if temp_audio_path.is_some() {
        ff_args.extend(
            ["-c:a", "aac", "-b:a", "256k", "-shortest"]
                .into_iter()
                .map(String::from),
        );
    }

    ff_args.push("-movflags".to_string());
    ff_args.push("+faststart".to_string());
    ff_args.push(cfg.output.clone());

    let mut ffmpeg = Command::new("ffmpeg")
        .args(&ff_args)
        .stdin(Stdio::piped())
        .spawn()?;

    let mut stdin = ffmpeg.stdin.take().expect("Failed to open FFmpeg stdin");
    let t0 = Instant::now();

    let mut cur = start_frame;
    while cur < end_frame {
        let batch_end = (cur + batch_size).min(end_frame);

        let rendered_batch: Vec<Vec<u8>> = (cur..batch_end)
            .into_par_iter()
            .map(|frame| render_frame_bytes(frame, cfg.fps, cfg.width, cfg.height))
            .collect();

        for raw_rgba in rendered_batch {
            stdin.write_all(&raw_rgba)?;
        }

        cur = batch_end;
        let done = cur - start_frame;
        if done % (batch_size * 4) == 0 || cur == end_frame {
            let elapsed = t0.elapsed().as_secs_f32().max(0.001);
            let render_fps = done as f32 / elapsed;
            println!(
                "  Progress: {}/{} ({:.1}%) — {:.1} frames/sec",
                done,
                chunk_frames,
                (done as f32 / chunk_frames as f32) * 100.0,
                render_fps
            );
        }
    }

    drop(stdin);
    let status = ffmpeg.wait()?;

    if let Some(ref wav_path) = temp_audio_path {
        let _ = fs::remove_file(wav_path);
    }

    if !status.success() {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("FFmpeg exited with status: {status}"),
        ));
    }

    println!(
        "Done! Saved '{}' in {:.2}s",
        cfg.output,
        t0.elapsed().as_secs_f32()
    );
    Ok(())
}
