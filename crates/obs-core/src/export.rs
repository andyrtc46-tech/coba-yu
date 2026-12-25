//! Zero-dependency export utilities for video frames (PPM) and audio (WAV).

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use crate::audio::AudioBuffer;
use crate::video::RgbaFrame;

/// Writes an `RgbaFrame` as a binary PPM (P6) image file.
pub fn write_ppm(path: impl AsRef<Path>, frame: &RgbaFrame) -> io::Result<()> {
    let mut file = File::create(path)?;
    write!(file, "P6\n{} {}\n255\n", frame.width, frame.height)?;

    let mut rgb = Vec::with_capacity((frame.width as usize) * (frame.height as usize) * 3);
    for px in frame.data.as_chunks::<4>().0 {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }
    file.write_all(&rgb)
}

/// Writes an interleaved f32 `AudioBuffer` as a 16-bit PCM WAV file.
pub fn write_wav(path: impl AsRef<Path>, buf: &AudioBuffer) -> io::Result<()> {
    let mut file = File::create(path)?;
    let channels = buf.channels.max(1);
    let sample_rate = buf.sample_rate.max(1);
    let bits_per_sample: u16 = 16;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample as u32 / 8);
    let block_align = channels * (bits_per_sample / 8);
    let data_len = (buf.samples.len() * 2) as u32;
    let riff_len = 36 + data_len;

    file.write_all(b"RIFF")?;
    file.write_all(&riff_len.to_le_bytes())?;
    file.write_all(b"WAVE")?;

    file.write_all(b"fmt ")?;
    file.write_all(&16u32.to_le_bytes())?; // PCM chunk size
    file.write_all(&1u16.to_le_bytes())?; // PCM format
    file.write_all(&channels.to_le_bytes())?;
    file.write_all(&sample_rate.to_le_bytes())?;
    file.write_all(&byte_rate.to_le_bytes())?;
    file.write_all(&block_align.to_le_bytes())?;
    file.write_all(&bits_per_sample.to_le_bytes())?;

    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;
    for &s in &buf.samples {
        let clamped = s.clamp(-1.0, 1.0);
        let sample_i16 = (clamped * i16::MAX as f32).round() as i16;
        file.write_all(&sample_i16.to_le_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::Color;

    #[test]
    fn test_write_ppm_and_wav() {
        let tmp = std::env::temp_dir();
        let ppm_path = tmp.join("obs_rs_test_frame.ppm");
        let wav_path = tmp.join("obs_rs_test_audio.wav");

        let frame = RgbaFrame::new(4, 4, Color::rgba(255, 0, 128, 255));
        write_ppm(&ppm_path, &frame).unwrap();
        let ppm_bytes = std::fs::read(&ppm_path).unwrap();
        assert!(ppm_bytes.starts_with(b"P6\n4 4\n255\n"));
        assert_eq!(ppm_bytes.len(), b"P6\n4 4\n255\n".len() + 4 * 4 * 3);

        let buf = AudioBuffer::silence(16, 48_000, 2);
        write_wav(&wav_path, &buf).unwrap();
        let wav_bytes = std::fs::read(&wav_path).unwrap();
        assert!(wav_bytes.starts_with(b"RIFF"));
        assert_eq!(&wav_bytes[8..12], b"WAVE");

        let _ = std::fs::remove_file(ppm_path);
        let _ = std::fs::remove_file(wav_path);
    }
}
