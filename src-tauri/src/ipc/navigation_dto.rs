use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LoopSettingsDto {
    pub enabled: bool,
    pub start_tick: u32,
    pub end_tick: u32,
}
impl TryFrom<LoopSettingsDto> for daw_app::LoopSettings {
    type Error = daw_app::AudioError;
    fn try_from(s: LoopSettingsDto) -> Result<Self, Self::Error> {
        daw_app::LoopSettings::new(s.enabled, s.start_tick, s.end_tick).map_err(|e| {
            daw_app::AudioError::new(daw_app::ErrorCode::InvalidArgument, e.to_string())
        })
    }
}
impl From<daw_app::LoopSettings> for LoopSettingsDto {
    fn from(s: daw_app::LoopSettings) -> Self {
        Self {
            enabled: s.enabled(),
            start_tick: s.start(),
            end_tick: s.end(),
        }
    }
}
impl From<daw_app::project_file::LoopDocument> for LoopSettingsDto {
    fn from(s: daw_app::project_file::LoopDocument) -> Self {
        Self {
            enabled: s.enabled,
            start_tick: s.start_tick,
            end_tick: s.end_tick,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SeekRequestDto {
    pub tick: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NavigationRejectionDto {
    NoFiniteSong,
    InvalidRange,
    OutOfRange,
    TransportBusy,
}
impl From<daw_app::NavigationError> for NavigationRejectionDto {
    fn from(e: daw_app::NavigationError) -> Self {
        match e {
            daw_app::NavigationError::NoFiniteSong => Self::NoFiniteSong,
            daw_app::NavigationError::InvalidRange => Self::InvalidRange,
            daw_app::NavigationError::OutOfRange => Self::OutOfRange,
            daw_app::NavigationError::TransportBusy => Self::TransportBusy,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SeekReportDto {
    pub command_id: String,
    pub tick: u32,
    pub error: Option<NavigationRejectionDto>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NavigationSnapshotDto {
    pub settings: LoopSettingsDto,
    pub duration_ticks: u32,
    pub whole_ticks: u32,
    pub phase_numerator: String,
    pub phase_denominator: String,
    pub wraps: String,
    pub boundary_gain: f32,
    pub last_seek: Option<SeekReportDto>,
}
impl From<daw_app::NavigationSnapshot> for NavigationSnapshotDto {
    fn from(n: daw_app::NavigationSnapshot) -> Self {
        Self {
            settings: n.settings.into(),
            duration_ticks: n.duration_ticks,
            whole_ticks: n.whole_ticks,
            phase_numerator: n.phase_numerator.to_string(),
            phase_denominator: n.phase_denominator.to_string(),
            wraps: n.wraps.to_string(),
            boundary_gain: n.boundary_gain,
            last_seek: n.last_seek.map(|s| SeekReportDto {
                command_id: s.command_id.to_string(),
                tick: s.tick,
                error: s.result.err().map(Into::into),
            }),
        }
    }
}
