use std::path::PathBuf;

use obs_core::{
    write_ppm, write_wav, AudioBuffer, AudioChannel, AudioMixer, AudioSource, BitrateSwitcher,
    Color, ColorBarsSource, Compositor, EncodeConfig, FfmpegEncoder, FrameStats, OutputTarget,
    PresetConfig, Scene, SineWaveSource, SolidColorSource, StreamConfig, SwitcherConfig, Transform,
};

struct CliArgs {
    width: u32,
    height: u32,
    fps: u32,
    frames: usize,
    url: String,
    out_dir: Option<PathBuf>,
    preset: Option<PathBuf>,
    save_preset: Option<PathBuf>,
    encode: Option<String>,
}

impl Default for CliArgs {
    fn default() -> Self {
        Self {
            width: 320,
            height: 180,
            fps: 30,
            frames: 8,
            url: "rtmp://live.example.com/app/stream_key".to_string(),
            out_dir: None,
            preset: None,
            save_preset: None,
            encode: None,
        }
    }
}

fn parse_args() -> Result<CliArgs, String> {
    let mut cfg = CliArgs::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--width" => {
                cfg.width = args
                    .next()
                    .ok_or("missing value for --width")?
                    .parse()
                    .map_err(|_| "invalid --width")?;
            }
            "--height" => {
                cfg.height = args
                    .next()
                    .ok_or("missing value for --height")?
                    .parse()
                    .map_err(|_| "invalid --height")?;
            }
            "--fps" => {
                cfg.fps = args
                    .next()
                    .ok_or("missing value for --fps")?
                    .parse()
                    .map_err(|_| "invalid --fps")?;
            }
            "--frames" => {
                cfg.frames = args
                    .next()
                    .ok_or("missing value for --frames")?
                    .parse()
                    .map_err(|_| "invalid --frames")?;
            }
            "--url" => {
                cfg.url = args.next().ok_or("missing value for --url")?;
            }
            "--out-dir" => {
                cfg.out_dir = Some(PathBuf::from(
                    args.next().ok_or("missing value for --out-dir")?,
                ));
            }
            "--preset" => {
                cfg.preset = Some(PathBuf::from(
                    args.next().ok_or("missing value for --preset")?,
                ));
            }
            "--save-preset" => {
                cfg.save_preset = Some(PathBuf::from(
                    args.next().ok_or("missing value for --save-preset")?,
                ));
            }
            "--encode" => {
                cfg.encode = Some(args.next().ok_or("missing value for --encode")?);
            }
            "--help" | "-h" => {
                println!(
                    "Usage: obs-rs [--width N] [--height N] [--fps N] [--frames N] [--url URL] [--out-dir DIR] [--preset FILE] [--save-preset FILE] [--encode OUT.mp4|URL]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(cfg)
}

fn main() {
    let mut cli = match parse_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Argument error: {e}");
            std::process::exit(2);
        }
    };

    if let Some(preset_path) = &cli.preset {
        match PresetConfig::load_from_file(preset_path) {
            Ok(p) => {
                cli.width = p.width;
                cli.height = p.height;
                cli.fps = p.fps;
                cli.url = p.url;
                println!("Loaded preset: {}", preset_path.display());
            }
            Err(e) => {
                eprintln!("Failed to load preset {}: {e}", preset_path.display());
                std::process::exit(1);
            }
        }
    }

    if let Some(save_path) = &cli.save_preset {
        let preset = PresetConfig {
            width: cli.width,
            height: cli.height,
            fps: cli.fps,
            bpp_milli: 100,
            url: cli.url.clone(),
            mic_gain_db: -3.0,
            bgm_gain_db: -12.0,
        };
        if let Err(e) = preset.save_to_file(save_path) {
            eprintln!("Failed to save preset {}: {e}", save_path.display());
            std::process::exit(1);
        }
        println!("Saved preset: {}", save_path.display());
    }

    let config = StreamConfig {
        width: cli.width,
        height: cli.height,
        fps: cli.fps,
        bpp_milli: 100,
        url: cli.url,
    };

    println!("=== obs-rs (Pure Rust OBS Core Rebuild) ===");
    match StreamConfig::validate_url(&config.url) {
        Ok(()) => println!("Stream URL: {} [VALID]", config.url),
        Err(e) => {
            eprintln!("Stream URL invalid: {e:?}");
            std::process::exit(1);
        }
    }
    println!(
        "Profile: {}x{} @ {}fps | Recommended bitrate: {} kbps",
        config.width,
        config.height,
        config.fps,
        config.bitrate_kbps()
    );

    if let Some(dir) = &cli.out_dir {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("Failed to create output directory {}: {e}", dir.display());
            std::process::exit(1);
        }
    }

    let mut scene = Scene::new("Main Scene");
    scene.add_source(
        Box::new(ColorBarsSource::new(
            "ColorBars",
            config.width,
            config.height,
        )),
        Transform {
            x: 0,
            y: 0,
            opacity: 1.0,
            z_order: 0,
        },
    );
    scene.add_source(
        Box::new(SolidColorSource::new(
            "Overlay",
            (config.width / 4).max(16),
            (config.height / 4).max(16),
            Color::rgba(255, 64, 64, 255),
        )),
        Transform {
            x: 16,
            y: 16,
            opacity: 0.75,
            z_order: 1,
        },
    );

    let mut compositor = Compositor::new(config.width, config.height, Color::BLACK);
    let mut stats = FrameStats::new();
    let mut switcher = BitrateSwitcher::new(SwitcherConfig::default());

    let mixer = AudioMixer::new(48_000, 2);
    let mic_ch = AudioChannel {
        name: "Mic".into(),
        gain_db: -3.0,
        muted: false,
    };
    let bgm_ch = AudioChannel {
        name: "BGM".into(),
        gain_db: -12.0,
        muted: false,
    };
    let mut mic_src = SineWaveSource::new("MicTone", 440.0, 0.5);
    let mut bgm_src = SineWaveSource::new("BgmTone", 220.0, 0.3);

    let mut encoder = if let Some(target_str) = &cli.encode {
        if !FfmpegEncoder::is_available() {
            eprintln!("ffmpeg not found on PATH; cannot encode to {target_str}");
            std::process::exit(1);
        }
        let target = if target_str.contains("://") {
            OutputTarget::StreamUrl(target_str.clone())
        } else {
            OutputTarget::Mp4File(target_str.clone())
        };
        let enc_cfg = EncodeConfig {
            width: config.width,
            height: config.height,
            fps: config.fps,
            bitrate_kbps: config.bitrate_kbps(),
            target,
        };
        match FfmpegEncoder::start(&enc_cfg) {
            Ok(enc) => Some(enc),
            Err(e) => {
                eprintln!("Failed to start ffmpeg: {e}");
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    let mut all_audio = AudioBuffer {
        sample_rate: 48_000,
        channels: 2,
        samples: Vec::new(),
    };

    let simulated_bitrates = [3000u32, 2800, 1200, 1100, 200, 150, 2500, 2600];

    println!(
        "\nRendering {} frames for scene '{}':",
        cli.frames, scene.name
    );
    for i in 0..cli.frames {
        let frame_idx = i as u64;
        let kbps = simulated_bitrates[i % simulated_bitrates.len()];
        let frame = compositor.render_scene(&scene, frame_idx);
        let dropped = kbps < 500;
        stats.record(dropped);
        let state = switcher.update(kbps);

        let mic_buf = mic_src.next_buffer(1024, 48_000, 2);
        let bgm_buf = bgm_src.next_buffer(1024, 48_000, 2);
        let mixed = mixer.mix(&[(&mic_ch, &mic_buf), (&bgm_ch, &bgm_buf)]);
        all_audio.samples.extend_from_slice(&mixed.samples);

        if let Some(enc) = encoder.as_mut() {
            if let Err(e) = enc.write_frame(frame) {
                eprintln!("Failed to write frame to ffmpeg: {e}");
                std::process::exit(1);
            }
        }

        if let Some(dir) = &cli.out_dir {
            let path = dir.join(format!("frame_{frame_idx:04}.ppm"));
            if let Err(e) = write_ppm(&path, frame) {
                eprintln!("Failed to write {}: {e}", path.display());
                std::process::exit(1);
            }
        }

        let sample_px = frame.get_pixel(20, 20).unwrap_or(Color::BLACK);
        println!(
            "  Frame #{frame_idx}: px(20,20)=({},{},{}) | audio_peak={:.3} rms={:.3} | bitrate={}kbps -> {:?}",
            sample_px.r,
            sample_px.g,
            sample_px.b,
            mixed.peak(),
            mixed.rms(),
            kbps,
            state
        );
    }

    if let Some(enc) = encoder {
        if let Err(e) = enc.finish() {
            eprintln!("ffmpeg encoding failed: {e}");
            std::process::exit(1);
        }
        println!("\nEncoding finished.");
    }

    if let Some(dir) = &cli.out_dir {
        let wav_path = dir.join("audio_mix.wav");
        if let Err(e) = write_wav(&wav_path, &all_audio) {
            eprintln!("Failed to write {}: {e}", wav_path.display());
            std::process::exit(1);
        }
        println!(
            "\nExported {} PPM frames and audio_mix.wav to {}",
            cli.frames,
            dir.display()
        );
    }

    println!(
        "\nStats: total={} dropped={} drop_rate={:.1}%",
        stats.total_frames(),
        stats.dropped_frames(),
        stats.drop_rate_permille() as f32 / 10.0
    );
}
