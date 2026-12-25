//! Zero-dependency TOML-like configuration preset loader/saver.

use std::fs;
use std::io;
use std::path::Path;

use crate::config::StreamConfig;

/// Serializable preset combining stream profile and audio gain settings.
#[derive(Debug, Clone, PartialEq)]
pub struct PresetConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bpp_milli: u32,
    pub url: String,
    pub mic_gain_db: f32,
    pub bgm_gain_db: f32,
}

impl Default for PresetConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            fps: 30,
            bpp_milli: 100,
            url: "rtmp://live.example.com/app/stream_key".to_string(),
            mic_gain_db: -3.0,
            bgm_gain_db: -12.0,
        }
    }
}

impl PresetConfig {
    pub fn to_stream_config(&self) -> StreamConfig {
        StreamConfig {
            width: self.width,
            height: self.height,
            fps: self.fps,
            bpp_milli: self.bpp_milli,
            url: self.url.clone(),
        }
    }

    /// Formats the preset as a simple human-readable `key = value` file.
    pub fn to_config_string(&self) -> String {
        format!(
            "width = {}\nheight = {}\nfps = {}\nbpp_milli = {}\nurl = {}\nmic_gain_db = {}\nbgm_gain_db = {}\n",
            self.width,
            self.height,
            self.fps,
            self.bpp_milli,
            self.url,
            self.mic_gain_db,
            self.bgm_gain_db
        )
    }

    /// Parses a `key = value` configuration string (comments starting with `#` ignored).
    pub fn parse_config_string(content: &str) -> Result<Self, String> {
        let mut preset = Self::default();
        for (line_no, raw) in content.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, val) = line
                .split_once('=')
                .ok_or_else(|| format!("line {}: expected key = value", line_no + 1))?;
            let key = key.trim();
            let val = val.trim().trim_matches('"');
            match key {
                "width" => {
                    preset.width = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid width", line_no + 1))?;
                }
                "height" => {
                    preset.height = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid height", line_no + 1))?;
                }
                "fps" => {
                    preset.fps = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid fps", line_no + 1))?;
                }
                "bpp_milli" => {
                    preset.bpp_milli = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid bpp_milli", line_no + 1))?;
                }
                "url" => preset.url = val.to_string(),
                "mic_gain_db" => {
                    preset.mic_gain_db = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid mic_gain_db", line_no + 1))?;
                }
                "bgm_gain_db" => {
                    preset.bgm_gain_db = val
                        .parse()
                        .map_err(|_| format!("line {}: invalid bgm_gain_db", line_no + 1))?;
                }
                other => return Err(format!("line {}: unknown key '{other}'", line_no + 1)),
            }
        }
        Ok(preset)
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.to_config_string())
    }

    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::parse_config_string(&content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preset_roundtrip() {
        let original = PresetConfig {
            width: 1920,
            height: 1080,
            fps: 60,
            bpp_milli: 120,
            url: "srt://ingest.example.com:9000".into(),
            mic_gain_db: -1.5,
            bgm_gain_db: -15.0,
        };
        let text = original.to_config_string();
        let parsed = PresetConfig::parse_config_string(&text).unwrap();
        assert_eq!(original, parsed);
    }
}
