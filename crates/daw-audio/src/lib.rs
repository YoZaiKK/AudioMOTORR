//! Audio service: bounded control requests, SPSC queues, manual and optional CPAL backends.
#[cfg(test)]
mod arrangement_test_support;
pub mod capture;
#[cfg(test)]
mod launcher_test_support;
mod metrics;
#[cfg(feature = "native-audio")]
mod native;
pub mod performance;
mod realtime;
mod service;
pub use metrics::{MemoryActivity, RealtimeMetrics};

use daw_engine::{
    ArrangementSnapshot, AudioEngine, EngineConfig, EngineSnapshot, LauncherControlError,
    LauncherSnapshot, MixerSettings, MixerSnapshot, Pattern, ResolvedArrangement,
    SAMPLE_BANK_SLOTS, SampleBank, SamplerTriggerError, SequencerSnapshot, Tempo,
};
use std::fmt;

pub use realtime::{COMMAND_CAPACITY, MAX_COMMANDS_PER_CALLBACK, SNAPSHOT_CAPACITY};
pub use service::{AudioHandle, AudioService};

pub const MAX_CHANNELS: u16 = 32;
pub const MANUAL_MAX_FRAMES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    InvalidArgument,
    Uninitialized,
    QueueFull,
    Busy,
    DeviceAbsent,
    UnsupportedSampleFormat,
    UnsupportedChannels,
    NativeAudioDisabled,
    StreamError,
    Timeout,
    ServiceClosed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioError {
    pub code: ErrorCode,
    pub message: String,
}

impl AudioError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}
impl std::error::Error for AudioError {}

pub type Result<T> = std::result::Result<T, AudioError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioServiceState {
    Uninitialized,
    Ready,
    Error,
    ShuttingDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Manual,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandAccepted {
    pub command_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceSnapshot {
    pub sequence: u64,
    pub state: AudioServiceState,
    pub backend: Option<Backend>,
    pub output: Option<OutputSelection>,
    pub engine: Option<EngineSnapshot>,
    pub callbacks: u64,
    pub last_applied_command: Option<u64>,
    pub error: Option<AudioError>,
    pub diagnostics: Option<RealtimeMetrics>,
    /// Latest lossy observation; never infer an older trigger's outcome from it.
    pub sampler: Option<SamplerTelemetry>,
    /// Applied mixed-session settings and peaks from the whole backend callback.
    pub mixer: Option<MixerSnapshot>,
    /// Applied sequenced-session state; latest event only, not a complete history.
    pub sequencer: Option<SequencerSnapshot>,
    /// Applied launcher state and latest request-processing report; lossy observation.
    pub launcher: Option<LauncherTelemetry>,
    /// Applied finite timeline, latest state only; no editable document or PCM.
    pub arrangement: Option<ArrangementSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClipLaunchReport {
    pub command_id: u64,
    /// Kernel request ID on success, not proof that a quantized transition fired.
    pub result: std::result::Result<u64, LauncherControlError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LauncherTelemetry {
    pub state: LauncherSnapshot,
    pub last_request: Option<ClipLaunchReport>,
}
impl LauncherTelemetry {
    pub(crate) fn for_engine(engine: &AudioEngine) -> Option<Self> {
        engine.launcher_snapshot().map(|state| Self {
            state,
            last_request: None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerReport {
    pub command_id: u64,
    pub result: std::result::Result<usize, SamplerTriggerError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Explicit trigger-command telemetry. Active voices also include scheduled notes;
/// those outcomes/counters live in ::sequencer, ::launcher or ::arrangement.
pub struct SamplerTelemetry {
    pub occupied_slots: u16,
    pub active_voices: usize,
    pub last_trigger: Option<TriggerReport>,
    /// Saturating cumulative counts within this initialized session.
    pub started: u64,
    pub rejected: u64,
}
impl SamplerTelemetry {
    pub(crate) fn for_engine(engine: &AudioEngine) -> Option<Self> {
        let sampler = engine.sampler()?;
        let occupied_slots = (0..SAMPLE_BANK_SLOTS).fold(0, |mask, slot| {
            mask | if sampler.bank().get(slot).is_some() {
                1 << slot
            } else {
                0
            }
        });
        Some(Self {
            occupied_slots,
            active_voices: 0,
            last_trigger: None,
            started: 0,
            rejected: 0,
        })
    }
}

pub(crate) enum Source {
    LivePiano(EngineConfig, MixerSettings),
    Looped(Box<Source>, daw_engine::LoopSettings),
    Automated(Box<Source>, Box<daw_engine::Automation>),
    PianoRoll(EngineConfig, MixerSettings, Box<daw_engine::PianoRoll>),
    Signal(Option<f64>),
    Sampler(Box<SampleBank>),
    MixedSampler(Box<SampleBank>, MixerSettings),
    SequencedSampler(Box<SampleBank>, MixerSettings, Pattern),
    ClipLauncher(Box<SampleBank>, MixerSettings),
    ArrangedSampler(Box<SampleBank>, MixerSettings, Box<ResolvedArrangement>),
}
impl Source {
    pub(crate) fn looped(self, settings: Option<daw_engine::LoopSettings>) -> Self {
        match settings {
            Some(s) => Self::Looped(Box::new(self), s),
            None => self,
        }
    }
    pub(crate) fn automated(self, automation: Option<daw_engine::Automation>) -> Self {
        match automation.filter(|a| a.enabled() && a.has_points()) {
            Some(a) => Self::Automated(Box::new(self), Box::new(a)),
            None => self,
        }
    }
    #[cfg(feature = "native-audio")]
    pub(crate) fn prepared_config(&self) -> Option<EngineConfig> {
        match self {
            Self::LivePiano(config, _) => Some(*config),
            Self::Automated(source, ..) | Self::Looped(source, ..) => source.prepared_config(),
            Self::Signal(_) => None,
            Self::PianoRoll(config, ..) => Some(*config),
            Self::Sampler(bank)
            | Self::MixedSampler(bank, ..)
            | Self::SequencedSampler(bank, ..)
            | Self::ClipLauncher(bank, ..)
            | Self::ArrangedSampler(bank, ..) => Some(bank.config()),
        }
    }

    pub(crate) fn engine(self, config: EngineConfig, tempo: Tempo) -> Result<AudioEngine> {
        match self {
            Self::LivePiano(expected, settings) => {
                if expected != config {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Live piano configuration mismatch",
                    ));
                }
                AudioEngine::with_live_piano(config, tempo, settings)
                    .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string()))
            }
            Self::Looped(source, settings) => source
                .engine(config, tempo)?
                .with_loop_settings(settings)
                .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string())),
            Self::Automated(source, automation) => source
                .engine(config, tempo)?
                .with_automation(*automation)
                .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string())),
            Self::PianoRoll(expected, settings, notes) => {
                if config != expected {
                    return Err(AudioError::new(
                        ErrorCode::InvalidArgument,
                        "Piano configuration mismatch",
                    ));
                }
                AudioEngine::with_piano_roll(config, tempo, settings, *notes)
                    .map_err(|e| AudioError::new(ErrorCode::InvalidArgument, e.to_string()))
            }
            Self::Signal(frequency) => engine_for_signal(config, tempo, frequency),
            Self::Sampler(bank) if bank.config() == config => {
                Ok(AudioEngine::with_sampler(*bank, tempo))
            }
            Self::MixedSampler(bank, settings) if bank.config() == config => {
                Ok(AudioEngine::with_mixed_sampler(*bank, tempo, settings))
            }
            Self::SequencedSampler(bank, settings, pattern) if bank.config() == config => Ok(
                AudioEngine::with_sequenced_sampler(*bank, tempo, settings, pattern),
            ),
            Self::ClipLauncher(bank, settings) if bank.config() == config => {
                Ok(AudioEngine::with_clip_launcher(*bank, tempo, settings))
            }
            Self::ArrangedSampler(bank, settings, arrangement) if bank.config() == config => Ok(
                AudioEngine::with_arranged_sampler(*bank, tempo, settings, *arrangement),
            ),
            Self::Sampler(_)
            | Self::MixedSampler(..)
            | Self::SequencedSampler(..)
            | Self::ClipLauncher(..)
            | Self::ArrangedSampler(..) => Err(AudioError::new(
                ErrorCode::InvalidArgument,
                "Device configuration must match the prepared bank rate and channels",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputSelection {
    pub device_id: String,
    pub name: String,
    pub sample_format: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputConfig {
    pub channels: u16,
    pub min_sample_rate: u32,
    pub max_sample_rate: u32,
    pub sample_format: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub configs: Vec<OutputConfig>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderReport {
    pub frames: usize,
    pub silent: bool,
}

pub(crate) fn validate_channels(config: EngineConfig) -> Result<()> {
    if config.channels() > MAX_CHANNELS {
        return Err(AudioError::new(
            ErrorCode::UnsupportedChannels,
            "Audio backends support 1–32 channels",
        ));
    }
    Ok(())
}

pub(crate) fn engine_for_signal(
    config: EngineConfig,
    tempo: daw_engine::Tempo,
    frequency: Option<f64>,
) -> Result<daw_engine::AudioEngine> {
    match frequency {
        None => Ok(daw_engine::AudioEngine::new(config, tempo)),
        Some(hz) => daw_engine::AudioEngine::with_ramped_sine(config, tempo, hz, 0.1)
            .map_err(|error| AudioError::new(ErrorCode::InvalidArgument, error.to_string())),
    }
}
