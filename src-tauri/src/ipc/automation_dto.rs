use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CurveDto {
    Linear,
    Hold,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AutomationPointDto {
    pub tick: u32,
    pub value: f64,
    pub curve: CurveDto,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AutomationDocumentDto {
    pub enabled: bool,
    pub lanes: [[Option<AutomationPointDto>; 32]; 8],
}
impl From<daw_app::project_file::AutomationDocument> for AutomationDocumentDto {
    fn from(d: daw_app::project_file::AutomationDocument) -> Self {
        Self {
            enabled: d.enabled,
            lanes: d.lanes.map(|r| {
                r.map(|p| {
                    p.map(|p| AutomationPointDto {
                        tick: p.tick,
                        value: p.value,
                        curve: match p.curve {
                            daw_app::project_file::CurveDocument::Linear => CurveDto::Linear,
                            daw_app::project_file::CurveDocument::Hold => CurveDto::Hold,
                        },
                    })
                })
            }),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "edit", rename_all = "camelCase", deny_unknown_fields)]
pub enum AutomationEditDto {
    Set {
        lane: u8,
        id: u8,
        point: AutomationPointDto,
    },
    Remove {
        lane: u8,
        id: u8,
    },
    Enabled {
        enabled: bool,
    },
}
impl AutomationEditDto {
    pub fn apply(
        self,
        app: &mut daw_app::Application,
    ) -> Result<daw_app::project_file::ProjectStatus, daw_app::AudioError> {
        let invalid = |e: daw_app::AutomationError| {
            daw_app::AudioError::new(daw_app::ErrorCode::InvalidArgument, e.to_string())
        };
        let mut a = app.get_automation();
        match self {
            Self::Set { lane, id, point: p } => a
                .set_point(
                    lane as usize,
                    id as usize,
                    daw_app::AutomationPoint::new(
                        p.tick,
                        p.value,
                        match p.curve {
                            CurveDto::Linear => daw_app::Curve::Linear,
                            CurveDto::Hold => daw_app::Curve::Hold,
                        },
                    )
                    .map_err(invalid)?,
                )
                .map_err(invalid)?,
            Self::Remove { lane, id } => a
                .remove_point(lane as usize, id as usize)
                .map_err(invalid)?,
            Self::Enabled { enabled } => a.set_enabled(enabled),
        }
        app.set_automation(a)?;
        Ok(app.project_status())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AutomationSnapshotDto {
    pub whole_ticks: u32,
    pub phase_numerator: String,
    pub phase_denominator: String,
    pub end_tick: u32,
    pub completed: bool,
    pub volume: [Option<f64>; 4],
    pub pan: [Option<f64>; 4],
}
impl From<daw_app::AutomationSnapshot> for AutomationSnapshotDto {
    fn from(s: daw_app::AutomationSnapshot) -> Self {
        Self {
            whole_ticks: s.whole_ticks,
            phase_numerator: s.phase_numerator.to_string(),
            phase_denominator: s.phase_denominator.to_string(),
            end_tick: s.end_tick,
            completed: s.completed,
            volume: s.volume,
            pan: s.pan,
        }
    }
}
