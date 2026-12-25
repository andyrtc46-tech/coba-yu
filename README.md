# coba-yu (`obs-rs`)

Engine inti streaming dan compositing video/audio bergaya OBS yang dibangun ulang dari nol menggunakan **pure Rust** tanpa dependensi eksternal (`zero-dependency`).

## Fitur

- **Video Compositor (`video.rs`, `scene.rs`, `source.rs`)**: buffer `RgbaFrame`, *alpha blending*, manajemen `Scene`/`SceneItem`/`Transform`, dan generator `ColorBarsSource` & `SolidColorSource`.
- **Audio Mixer (`audio.rs`)**: `AudioBuffer`, `AudioChannel` (gain dB & mute), `AudioMixer`, dan generator `SineWaveSource`.
- **Filter Video & Audio (`filters.rs`)**: `crop`, `brightness_contrast`, `chroma_key` (green screen), `noise_gate`, dan `soft_limiter`.
- **Encoding & Streaming (`encoder.rs`)**: integrasi subprocess `ffmpeg` untuk output `.mp4` (H.264) atau streaming live `RTMP`/`SRT`.
- **Preset Konfigurasi (`preset.rs`)**: load/save preset `key = value` (resolusi, FPS, URL stream, gain audio).
- **Ekspor Offline (`export.rs`)**: ekspor frame ke **PPM (P6)** dan audio ke **WAV PCM 16-bit**.
- **Adaptive Switcher & Stats (`switcher.rs`, `stats.rs`)**: `BitrateSwitcher` berbasis hysteresis (`Normal` / `Low` / `Disconnect`) dan `FrameStats`.
- **C ABI & Android (`ffi.rs`, `include/obs_core.h`, `android/ObsCore.kt`)**: output `cdylib` (`libobs_core.so`) + skrip `scripts/build-android.sh` untuk build `arm64-v8a` dengan `cargo-ndk`.

## Menjalankan & Menguji

```bash
# Jalankan semua unit test
cargo test

# Jalankan CLI demo
cargo run -- --width 320 --height 180 --fps 30 --frames 8 \
  --url rtmp://live.example.com/app/stream_key

# Ekspor frame PPM & audio WAV
cargo run -- --width 160 --height 90 --fps 30 --frames 3 \
  --url srt://ingest.example.com:9000 --out-dir ./out
```

## Build untuk Android (`arm64-v8a`)

```bash
cargo install cargo-ndk
rustup target add aarch64-linux-android
./scripts/build-android.sh
```
