//! Video and audio filter utilities.

use crate::audio::AudioBuffer;
use crate::video::{Color, RgbaFrame};

/// Crops a rectangular region from `frame`. Out-of-bounds areas are clamped.
pub fn crop(frame: &RgbaFrame, x: u32, y: u32, width: u32, height: u32) -> RgbaFrame {
    let w = width.min(frame.width.saturating_sub(x));
    let h = height.min(frame.height.saturating_sub(y));
    let mut out = RgbaFrame::new(w, h, Color::TRANSPARENT);
    for dy in 0..h {
        for dx in 0..w {
            if let Some(px) = frame.get_pixel(x + dx, y + dy) {
                out.set_pixel(dx, dy, px);
            }
        }
    }
    out
}

/// Adjusts brightness (`-1.0..=1.0`) and contrast (`0.0..=3.0`) in place.
pub fn brightness_contrast(frame: &mut RgbaFrame, brightness: f32, contrast: f32) {
    let b = brightness * 255.0;
    for px in frame.data.as_chunks_mut::<4>().0 {
        for ch in &mut px[..3] {
            let v = ((*ch as f32 - 128.0) * contrast + 128.0 + b).round();
            *ch = v.clamp(0.0, 255.0) as u8;
        }
    }
}

/// Applies chroma key (e.g. green screen) by setting matching pixels' alpha to 0.
pub fn chroma_key(frame: &mut RgbaFrame, key: Color, threshold: u8) {
    let thr = threshold as i32;
    for px in frame.data.as_chunks_mut::<4>().0 {
        let dr = (px[0] as i32 - key.r as i32).abs();
        let dg = (px[1] as i32 - key.g as i32).abs();
        let db = (px[2] as i32 - key.b as i32).abs();
        if dr <= thr && dg <= thr && db <= thr {
            px[3] = 0;
        }
    }
}

/// Silences audio samples whose absolute amplitude falls below `threshold`.
pub fn noise_gate(buf: &mut AudioBuffer, threshold: f32) {
    let thr = threshold.abs();
    for s in &mut buf.samples {
        if s.abs() < thr {
            *s = 0.0;
        }
    }
}

/// Hard/soft-clamps audio samples into `[-limit, limit]`.
pub fn soft_limiter(buf: &mut AudioBuffer, limit: f32) {
    let lim = limit.clamp(0.01, 1.0);
    for s in &mut buf.samples {
        *s = s.clamp(-lim, lim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_video_and_audio_filters() {
        let mut frame = RgbaFrame::new(4, 4, Color::rgba(0, 255, 0, 255));
        chroma_key(&mut frame, Color::rgba(0, 255, 0, 255), 10);
        assert_eq!(frame.get_pixel(0, 0).unwrap().a, 0);

        let cropped = crop(&frame, 1, 1, 2, 2);
        assert_eq!(cropped.width, 2);
        assert_eq!(cropped.height, 2);

        let mut bright = RgbaFrame::new(1, 1, Color::rgba(100, 100, 100, 255));
        brightness_contrast(&mut bright, 0.2, 1.0);
        assert!(bright.get_pixel(0, 0).unwrap().r > 100);

        let mut audio = AudioBuffer {
            sample_rate: 48_000,
            channels: 1,
            samples: vec![0.01, -0.02, 0.9, -0.95],
        };
        noise_gate(&mut audio, 0.05);
        soft_limiter(&mut audio, 0.8);
        assert_eq!(audio.samples, vec![0.0, 0.0, 0.8, -0.8]);
    }
}
