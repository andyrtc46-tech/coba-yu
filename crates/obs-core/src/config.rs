//! Stream profile configuration and URL validation.

/// Error returned when a stream URL is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamUrlError {
    Empty,
    ContainsWhitespace,
    UnsupportedScheme,
    MissingHost,
}

/// Core streaming profile configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bpp_milli: u32,
    pub url: String,
}

impl StreamConfig {
    pub fn recommend_bitrate_kbps(width: u32, height: u32, fps: u32, bpp_milli: u32) -> u32 {
        if width == 0 || height == 0 || fps == 0 {
            return 0;
        }
        let effective_bpp = if bpp_milli == 0 { 100 } else { bpp_milli };
        let pixels_per_sec = (width as u64)
            .saturating_mul(height as u64)
            .saturating_mul(fps as u64);
        let kbps = pixels_per_sec.saturating_mul(effective_bpp as u64) / 1_000_000;
        kbps.clamp(500, 50_000) as u32
    }

    pub fn bitrate_kbps(&self) -> u32 {
        Self::recommend_bitrate_kbps(self.width, self.height, self.fps, self.bpp_milli)
    }

    pub fn validate_url(url: &str) -> Result<(), StreamUrlError> {
        const SCHEMES: &[&str] = &[
            "rtmp://", "rtmps://", "srt://", "rist://", "http://", "https://", "whip://",
        ];
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return Err(StreamUrlError::Empty);
        }
        if trimmed.contains(char::is_whitespace) {
            return Err(StreamUrlError::ContainsWhitespace);
        }
        let lower = trimmed.to_ascii_lowercase();
        for scheme in SCHEMES {
            if let Some(rest) = lower.strip_prefix(scheme) {
                if rest.is_empty() || rest.starts_with('/') {
                    return Err(StreamUrlError::MissingHost);
                }
                return Ok(());
            }
        }
        Err(StreamUrlError::UnsupportedScheme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bitrate_and_url() {
        assert_eq!(
            StreamConfig::recommend_bitrate_kbps(1920, 1080, 60, 100),
            12441
        );
        assert!(StreamConfig::validate_url("rtmp://live.twitch.tv/app/key").is_ok());
        assert_eq!(
            StreamConfig::validate_url("ftp://example.com"),
            Err(StreamUrlError::UnsupportedScheme)
        );
    }
}
