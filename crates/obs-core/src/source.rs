//! Built-in video and audio source traits and generators.

use crate::audio::AudioBuffer;
use crate::video::{Color, RgbaFrame};

/// Trait implemented by any video source that can produce frames.
pub trait VideoSource {
    fn name(&self) -> &str;
    fn render(&self, frame_index: u64) -> RgbaFrame;
}

/// Trait implemented by any audio source that can generate PCM samples.
pub trait AudioSource {
    fn name(&self) -> &str;
    fn next_buffer(&mut self, frames: usize, sample_rate: u32, channels: u16) -> AudioBuffer;
}

/// A simple solid-color video source.
pub struct SolidColorSource {
    name: String,
    width: u32,
    height: u32,
    color: Color,
}

impl SolidColorSource {
    pub fn new(name: impl Into<String>, width: u32, height: u32, color: Color) -> Self {
        Self {
            name: name.into(),
            width,
            height,
            color,
        }
    }
}

impl VideoSource for SolidColorSource {
    fn name(&self) -> &str {
        &self.name
    }

    fn render(&self, _frame_index: u64) -> RgbaFrame {
        RgbaFrame::new(self.width, self.height, self.color)
    }
}

/// A classic color-bars test pattern source.
pub struct ColorBarsSource {
    name: String,
    width: u32,
    height: u32,
}

impl ColorBarsSource {
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            name: name.into(),
            width,
            height,
        }
    }
}

impl VideoSource for ColorBarsSource {
    fn name(&self) -> &str {
        &self.name
    }

    fn render(&self, frame_index: u64) -> RgbaFrame {
        const BARS: [Color; 7] = [
            Color::rgba(191, 191, 191, 255),
            Color::rgba(191, 191, 0, 255),
            Color::rgba(0, 191, 191, 255),
            Color::rgba(0, 191, 0, 255),
            Color::rgba(191, 0, 191, 255),
            Color::rgba(191, 0, 0, 255),
            Color::rgba(0, 0, 191, 255),
        ];
        let mut frame = RgbaFrame::new(self.width, self.height, Color::BLACK);
        let shift = (frame_index as usize) % BARS.len();
        for x in 0..self.width {
            let bar_idx =
                (((x as usize) * BARS.len()) / self.width.max(1) as usize + shift) % BARS.len();
            let color = BARS[bar_idx];
            for y in 0..self.height {
                frame.set_pixel(x, y, color);
            }
        }
        frame
    }
}

/// Sine wave audio tone generator for testing the audio mixer.
pub struct SineWaveSource {
    name: String,
    freq_hz: f32,
    amplitude: f32,
    phase: f32,
}

impl SineWaveSource {
    pub fn new(name: impl Into<String>, freq_hz: f32, amplitude: f32) -> Self {
        Self {
            name: name.into(),
            freq_hz,
            amplitude: amplitude.clamp(0.0, 1.0),
            phase: 0.0,
        }
    }
}

impl AudioSource for SineWaveSource {
    fn name(&self) -> &str {
        &self.name
    }

    fn next_buffer(&mut self, frames: usize, sample_rate: u32, channels: u16) -> AudioBuffer {
        let ch = channels.max(1) as usize;
        let sr = sample_rate.max(1) as f32;
        let mut samples = Vec::with_capacity(frames * ch);
        let step = 2.0 * std::f32::consts::PI * self.freq_hz / sr;
        for _ in 0..frames {
            let val = self.phase.sin() * self.amplitude;
            self.phase = (self.phase + step) % (2.0 * std::f32::consts::PI);
            for _ in 0..ch {
                samples.push(val);
            }
        }
        AudioBuffer {
            sample_rate,
            channels,
            samples,
        }
    }
}
