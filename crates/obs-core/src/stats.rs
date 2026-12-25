//! Frame and drop-rate statistics tracking.

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FrameStats {
    total_frames: u64,
    dropped_frames: u64,
}

impl FrameStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, dropped: bool) {
        self.total_frames = self.total_frames.saturating_add(1);
        if dropped {
            self.dropped_frames = self.dropped_frames.saturating_add(1);
        }
    }

    pub fn total_frames(&self) -> u64 {
        self.total_frames
    }

    pub fn dropped_frames(&self) -> u64 {
        self.dropped_frames
    }

    /// Drop rate in permille (0..=1000, where 25 means 2.5%).
    pub fn drop_rate_permille(&self) -> u32 {
        if self.total_frames == 0 {
            return 0;
        }
        (self.dropped_frames.saturating_mul(1000) / self.total_frames) as u32
    }

    pub fn reset(&mut self) {
        self.total_frames = 0;
        self.dropped_frames = 0;
    }
}
