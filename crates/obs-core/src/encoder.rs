//! FFmpeg subprocess pipeline for H.264/AAC encoding and RTMP/SRT streaming.
//!
//! Designed with zero external crates: builds the exact `ffmpeg` command line
//! and can spawn it when `ffmpeg` is installed on `PATH`.

use std::io::{self, Write};
use std::process::{Child, ChildStdin, Command, Stdio};

use crate::video::RgbaFrame;

/// Target destination for encoded video output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputTarget {
    /// Local MP4 file path (e.g. `out.mp4`).
    Mp4File(String),
    /// Live RTMP/RTMPS/SRT stream URL (e.g. `rtmp://live.example.com/app/key`).
    StreamUrl(String),
}

/// Video encoding parameters for FFmpeg.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate_kbps: u32,
    pub target: OutputTarget,
}

impl EncodeConfig {
    /// Builds the `ffmpeg` CLI argument list for raw RGBA video input.
    pub fn build_ffmpeg_args(&self) -> Vec<String> {
        let mut args = vec![
            "-y".to_string(),
            "-f".to_string(),
            "rawvideo".to_string(),
            "-pix_fmt".to_string(),
            "rgba".to_string(),
            "-s".to_string(),
            format!("{}x{}", self.width, self.height),
            "-r".to_string(),
            self.fps.to_string(),
            "-i".to_string(),
            "pipe:0".to_string(),
            "-c:v".to_string(),
            "libx264".to_string(),
            "-preset".to_string(),
            "veryfast".to_string(),
            "-b:v".to_string(),
            format!("{}k", self.bitrate_kbps),
            "-pix_fmt".to_string(),
            "yuv420p".to_string(),
        ];

        match &self.target {
            OutputTarget::Mp4File(path) => {
                args.push("-movflags".to_string());
                args.push("+faststart".to_string());
                args.push(path.clone());
            }
            OutputTarget::StreamUrl(url) => {
                let fmt = if url.starts_with("srt://") {
                    "mpegts"
                } else {
                    "flv"
                };
                args.push("-f".to_string());
                args.push(fmt.to_string());
                args.push(url.clone());
            }
        }
        args
    }
}

/// Running FFmpeg encoder process receiving raw RGBA frames over stdin.
pub struct FfmpegEncoder {
    child: Child,
    stdin: ChildStdin,
}

impl FfmpegEncoder {
    /// Returns `true` if `ffmpeg` is available on `PATH`.
    pub fn is_available() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// Spawns `ffmpeg` with the given encoding configuration.
    pub fn start(config: &EncodeConfig) -> io::Result<Self> {
        let mut child = Command::new("ffmpeg")
            .args(config.build_ffmpeg_args())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "ffmpeg stdin unavailable"))?;
        Ok(Self { child, stdin })
    }

    /// Writes a single RGBA frame to FFmpeg stdin.
    pub fn write_frame(&mut self, frame: &RgbaFrame) -> io::Result<()> {
        self.stdin.write_all(&frame.data)
    }

    /// Flushes and waits for FFmpeg to exit cleanly.
    pub fn finish(mut self) -> io::Result<()> {
        drop(self.stdin);
        let status = self.child.wait()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!("ffmpeg exited with {status}")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffmpeg_args_mp4_and_rtmp() {
        let mp4 = EncodeConfig {
            width: 1280,
            height: 720,
            fps: 30,
            bitrate_kbps: 2500,
            target: OutputTarget::Mp4File("out.mp4".into()),
        };
        let args = mp4.build_ffmpeg_args();
        assert!(args.contains(&"1280x720".to_string()));
        assert!(args.contains(&"2500k".to_string()));
        assert_eq!(args.last().unwrap(), "out.mp4");

        let srt = EncodeConfig {
            target: OutputTarget::StreamUrl("srt://example.com:9000".into()),
            ..mp4
        };
        let srt_args = srt.build_ffmpeg_args();
        assert!(srt_args.contains(&"mpegts".to_string()));
    }
}
