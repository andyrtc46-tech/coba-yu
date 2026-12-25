//! Pure Rust bitrate-based scene-switch classifier.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitrateState {
    Normal,
    Low,
    Disconnect,
}

#[derive(Debug, Clone, Copy)]
pub struct SwitcherConfig {
    pub low_kbps: u32,
    pub disconnect_kbps: u32,
    pub hysteresis_samples: u32,
}

impl Default for SwitcherConfig {
    fn default() -> Self {
        Self {
            low_kbps: 1500,
            disconnect_kbps: 300,
            hysteresis_samples: 2,
        }
    }
}

pub struct BitrateSwitcher {
    config: SwitcherConfig,
    current: BitrateState,
    pending: BitrateState,
    pending_count: u32,
}

impl BitrateSwitcher {
    pub fn new(config: SwitcherConfig) -> Self {
        Self {
            config,
            current: BitrateState::Normal,
            pending: BitrateState::Normal,
            pending_count: 0,
        }
    }

    pub fn state(&self) -> BitrateState {
        self.current
    }

    pub fn update(&mut self, bitrate_kbps: u32) -> BitrateState {
        let candidate = if bitrate_kbps <= self.config.disconnect_kbps {
            BitrateState::Disconnect
        } else if bitrate_kbps <= self.config.low_kbps {
            BitrateState::Low
        } else {
            BitrateState::Normal
        };

        if candidate == self.current {
            self.pending = candidate;
            self.pending_count = 0;
            return self.current;
        }

        if candidate == self.pending {
            self.pending_count += 1;
        } else {
            self.pending = candidate;
            self.pending_count = 1;
        }

        if self.pending_count >= self.config.hysteresis_samples.max(1) {
            self.current = candidate;
            self.pending_count = 0;
        }
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_switcher_hysteresis() {
        let mut sw = BitrateSwitcher::new(SwitcherConfig::default());
        assert_eq!(sw.update(1000), BitrateState::Normal);
        assert_eq!(sw.update(1000), BitrateState::Low);
        assert_eq!(sw.update(100), BitrateState::Low);
        assert_eq!(sw.update(100), BitrateState::Disconnect);
    }
}
