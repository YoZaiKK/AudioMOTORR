use crate::AUTOMATION_MAX_TICKS;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopSettings {
    enabled: bool,
    start: u32,
    end: u32,
}
impl Default for LoopSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            start: 0,
            end: 384,
        }
    }
}
impl LoopSettings {
    pub fn new(enabled: bool, start: u32, end: u32) -> Result<Self, NavigationError> {
        if start >= end || end > AUTOMATION_MAX_TICKS {
            return Err(NavigationError::InvalidRange);
        }
        Ok(Self {
            enabled,
            start,
            end,
        })
    }
    pub const fn enabled(self) -> bool {
        self.enabled
    }
    pub const fn start(self) -> u32 {
        self.start
    }
    pub const fn end(self) -> u32 {
        self.end
    }
    pub fn validate_duration(self, duration: u32) -> Result<(), NavigationError> {
        if self.enabled && self.end > duration {
            Err(NavigationError::InvalidRange)
        } else {
            Ok(())
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationError {
    NoFiniteSong,
    InvalidRange,
    OutOfRange,
    TransportBusy,
}
impl fmt::Display for NavigationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoFiniteSong => "navigation requires a piano song or arrangement",
            Self::InvalidRange => "loop must be a nonempty bounded range inside the finite song",
            Self::OutOfRange => "seek target is outside the song",
            Self::TransportBusy => "pause or stop audio and wait for the release before seeking",
        })
    }
}
impl std::error::Error for NavigationError {}
