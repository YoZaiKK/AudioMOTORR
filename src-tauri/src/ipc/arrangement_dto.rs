use super::dto::{SequencerBoundaryDto, SequencerCountersDto};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegionDto {
    pub clip_slot: u8,
    pub start_bar: u16,
    pub length_bars: u16,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AudioRegionDto {
    pub sample_slot: u8,
    pub start_bar: u16,
    pub length_bars: u16,
    pub source_start: u32,
    pub frame_count: u32,
    pub sample_rate: u32,
}

impl From<daw_app::project_file::AudioRegionDocument> for AudioRegionDto {
    fn from(r: daw_app::project_file::AudioRegionDocument) -> Self {
        Self {
            sample_slot: r.sample_slot,
            start_bar: r.start_bar,
            length_bars: r.length_bars,
            source_start: r.source_start,
            frame_count: r.frame_count,
            sample_rate: r.sample_rate,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AudioRegionTrimDto {
    pub start_bar: u16,
    pub length_bars: u16,
    pub source_start: u32,
    pub frame_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "edit", rename_all = "camelCase", deny_unknown_fields)]
pub enum ArrangementEditDto {
    Set {
        row: u8,
        slot: u8,
        region: RegionDto,
    },
    Remove {
        row: u8,
        slot: u8,
    },
    ImportWav {
        row: u8,
        slot: u8,
        path: String,
        start: u16,
    },
    SetWav {
        row: u8,
        slot: u8,
        trim: AudioRegionTrimDto,
    },
    RemoveWav {
        row: u8,
        slot: u8,
    },
}
impl ArrangementEditDto {
    pub fn apply(
        self,
        app: &mut daw_app::Application,
    ) -> Result<daw_app::project_file::ProjectStatus, daw_app::AudioError> {
        let invalid = |error: &dyn std::fmt::Display| {
            daw_app::AudioError::new(daw_app::ErrorCode::InvalidArgument, error.to_string())
        };
        let mut document = app.get_arrangement();
        match self {
            Self::Set { row, slot, region } => {
                let region = daw_app::ClipRegion::new(
                    region.clip_slot as usize,
                    region.start_bar as usize,
                    region.length_bars as usize,
                )
                .map_err(|e| invalid(&e))?;
                document
                    .set_region(
                        row as usize,
                        slot as usize,
                        region,
                        &app.get_launcher_settings().launcher,
                    )
                    .map_err(|e| invalid(&e))?;
            }
            Self::Remove { row, slot } => document
                .remove_region(row as usize, slot as usize)
                .map_err(|e| invalid(&e))?,
            Self::ImportWav {
                row,
                slot,
                path,
                start,
            } => {
                app.import_wav_region(row.into(), slot.into(), std::path::Path::new(&path), start)?;
                return Ok(app.project_status());
            }
            Self::SetWav { row, slot, trim } => {
                app.edit_wav_region(
                    row.into(),
                    slot.into(),
                    Some((
                        trim.start_bar,
                        trim.length_bars,
                        trim.source_start,
                        trim.frame_count,
                    )),
                )?;
                return Ok(app.project_status());
            }
            Self::RemoveWav { row, slot } => {
                app.edit_wav_region(row.into(), slot.into(), None)?;
                return Ok(app.project_status());
            }
        }
        app.set_arrangement(document)?;
        Ok(app.project_status())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ActiveRegionDto {
    pub region_slot: u8,
    pub clip_slot: u8,
    pub sample_slot: u8,
    pub start_step: String,
    pub end_step: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArrangementEventDto {
    pub boundary: SequencerBoundaryDto,
    pub row: u8,
    pub region_slot: u8,
    pub clip_slot: u8,
    pub clip_step: u8,
    pub sample_slot: u8,
    pub device_frame: String,
    pub voice: Option<u8>,
    pub rejection: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArrangementSnapshotDto {
    pub duration_steps: String,
    pub completed: bool,
    pub active: [Option<ActiveRegionDto>; 4],
    pub musical_frames: String,
    pub whole_steps: String,
    pub phase_numerator: String,
    pub phase_denominator: String,
    pub last_boundary: Option<SequencerBoundaryDto>,
    pub counters: SequencerCountersDto,
    pub last_event: Option<ArrangementEventDto>,
}
impl From<daw_app::ArrangementSnapshot> for ArrangementSnapshotDto {
    fn from(s: daw_app::ArrangementSnapshot) -> Self {
        Self {
            duration_steps: s.duration_steps.to_string(),
            completed: s.completed,
            active: s.active.map(|r| {
                r.map(|r| ActiveRegionDto {
                    region_slot: r.region_slot,
                    clip_slot: r.clip_slot,
                    sample_slot: r.sample_slot as u8,
                    start_step: r.start_step.to_string(),
                    end_step: r.end_step.to_string(),
                })
            }),
            musical_frames: s.musical_frames.to_string(),
            whole_steps: s.whole_steps.to_string(),
            phase_numerator: s.phase_numerator.to_string(),
            phase_denominator: s.phase_denominator.to_string(),
            last_boundary: s.last_boundary.map(Into::into),
            counters: SequencerCountersDto {
                boundaries: s.counters.boundaries.to_string(),
                attempted: s.counters.attempted.to_string(),
                started: s.counters.started.to_string(),
                missing_asset: s.counters.missing_asset.to_string(),
                pool_full: s.counters.pool_full.to_string(),
            },
            last_event: s.last_event.map(|e| ArrangementEventDto {
                boundary: e.boundary.into(),
                row: e.row as u8,
                region_slot: e.region_slot,
                clip_slot: e.clip_slot,
                clip_step: e.clip_step as u8,
                sample_slot: e.sample_slot as u8,
                device_frame: e.device_frame.to_string(),
                voice: e.outcome.ok().map(|v| v as u8),
                rejection: e.outcome.err().map(|e| e.to_string()),
            }),
        }
    }
}
