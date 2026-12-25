//! Core pure-Rust OBS-like streaming, compositing, and audio mixing engine.
//!
//! Zero external dependencies so it compiles cleanly on host and Android targets.

pub mod audio;
pub mod config;
pub mod encoder;
pub mod export;
pub mod ffi;
pub mod filters;
pub mod jni;
pub mod preset;
pub mod scene;
pub mod source;
pub mod stats;
pub mod switcher;
pub mod video;

pub use audio::{AudioBuffer, AudioChannel, AudioMixer};
pub use config::{StreamConfig, StreamUrlError};
pub use encoder::{EncodeConfig, FfmpegEncoder, OutputTarget};
pub use export::{write_ppm, write_wav};
pub use filters::{brightness_contrast, chroma_key, crop, noise_gate, soft_limiter};
pub use preset::PresetConfig;
pub use scene::{Scene, SceneItem, Transform, VideoFilter};
pub use source::{AudioSource, ColorBarsSource, SineWaveSource, SolidColorSource, VideoSource};
pub use stats::FrameStats;
pub use switcher::{BitrateState, BitrateSwitcher, SwitcherConfig};
pub use video::{Color, Compositor, RgbaFrame};
