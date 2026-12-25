//! Audio buffer, channel controls, and PCM mixer.

/// Interleaved f32 PCM audio buffer.
#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

impl AudioBuffer {
    pub fn silence(frames: usize, sample_rate: u32, channels: u16) -> Self {
        Self {
            sample_rate,
            channels,
            samples: vec![0.0; frames * channels.max(1) as usize],
        }
    }

    pub fn peak(&self) -> f32 {
        self.samples
            .iter()
            .fold(0.0_f32, |acc, &s| acc.max(s.abs()))
    }

    pub fn rms(&self) -> f32 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let sum_sq: f32 = self.samples.iter().map(|&s| s * s).sum();
        (sum_sq / self.samples.len() as f32).sqrt()
    }
}

/// Converts decibels (dB) to linear gain multiplier.
pub fn db_to_linear(db: f32) -> f32 {
    if db <= -96.0 {
        0.0
    } else {
        10.0_f32.powf(db / 20.0)
    }
}

/// A named mixer channel with gain and mute controls.
#[derive(Debug, Clone)]
pub struct AudioChannel {
    pub name: String,
    pub gain_db: f32,
    pub muted: bool,
}

impl AudioChannel {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            gain_db: 0.0,
            muted: false,
        }
    }

    pub fn linear_gain(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            db_to_linear(self.gain_db)
        }
    }
}

/// Mixes multiple audio buffers with per-channel gain and soft clipping.
pub struct AudioMixer {
    pub sample_rate: u32,
    pub channels: u16,
}

impl AudioMixer {
    pub fn new(sample_rate: u32, channels: u16) -> Self {
        Self {
            sample_rate,
            channels: channels.max(1),
        }
    }

    pub fn mix(&self, tracks: &[(&AudioChannel, &AudioBuffer)]) -> AudioBuffer {
        let len = tracks
            .iter()
            .map(|(_, b)| b.samples.len())
            .max()
            .unwrap_or(0);
        let mut out = vec![0.0_f32; len];

        for (channel, buf) in tracks {
            let gain = channel.linear_gain();
            if gain == 0.0 {
                continue;
            }
            for (dst, &src) in out.iter_mut().zip(buf.samples.iter()) {
                *dst += src * gain;
            }
        }

        // Clamp to valid PCM range [-1.0, 1.0].
        for s in &mut out {
            *s = s.clamp(-1.0, 1.0);
        }

        AudioBuffer {
            sample_rate: self.sample_rate,
            channels: self.channels,
            samples: out,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mixer_gain_and_mute() {
        let mixer = AudioMixer::new(48_000, 2);
        let ch1 = AudioChannel {
            name: "Mic".into(),
            gain_db: 0.0,
            muted: false,
        };
        let ch2 = AudioChannel {
            name: "Music".into(),
            gain_db: 0.0,
            muted: true,
        };
        let b1 = AudioBuffer {
            sample_rate: 48_000,
            channels: 2,
            samples: vec![0.5, -0.5, 0.25, -0.25],
        };
        let b2 = AudioBuffer {
            sample_rate: 48_000,
            channels: 2,
            samples: vec![0.8, 0.8, 0.8, 0.8],
        };
        let mixed = mixer.mix(&[(&ch1, &b1), (&ch2, &b2)]);
        assert_eq!(mixed.samples, b1.samples);
    }
}
