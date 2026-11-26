use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PianoNoteDto {
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub length: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PianoDocumentDto {
    pub bars: u16,
    pub rows: [Vec<Option<PianoNoteDto>>; 4],
}
impl From<daw_app::project_file::PianoDocument> for PianoDocumentDto {
    fn from(d: daw_app::project_file::PianoDocument) -> Self {
        Self {
            bars: d.bars,
            rows: d.rows.map(|r| {
                r.into_iter()
                    .map(|n| {
                        n.map(|n| PianoNoteDto {
                            pitch: n.pitch,
                            velocity: n.velocity,
                            start: n.start,
                            length: n.length,
                        })
                    })
                    .collect()
            }),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "edit", rename_all = "camelCase", deny_unknown_fields)]
pub enum PianoEditDto {
    Set { row: u8, id: u8, note: PianoNoteDto },
    Remove { row: u8, id: u8 },
    Bars { bars: u16 },
}
impl PianoEditDto {
    pub fn apply(
        self,
        app: &mut daw_app::Application,
    ) -> Result<daw_app::project_file::ProjectStatus, daw_app::AudioError> {
        let invalid = |e: daw_app::PianoError| {
            daw_app::AudioError::new(daw_app::ErrorCode::InvalidArgument, e.to_string())
        };
        let mut piano = app.get_piano_roll();
        match self {
            Self::Set { row, id, note: n } => piano
                .set_note(
                    row as usize,
                    id as usize,
                    daw_app::PianoNote::new(n.pitch, n.velocity, n.start, n.length)
                        .map_err(invalid)?,
                )
                .map_err(invalid)?,
            Self::Remove { row, id } => piano
                .remove_note(row as usize, id as usize)
                .map_err(invalid)?,
            Self::Bars { bars } => piano.set_bars(bars).map_err(invalid)?,
        }
        app.set_piano_roll(piano)?;
        Ok(app.project_status())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PianoSnapshotDto {
    pub duration_ticks: u32,
    pub whole_ticks: String,
    pub phase_numerator: String,
    pub phase_denominator: String,
    pub musical_frames: String,
    pub completed: bool,
    pub active_voices: u8,
    pub attempted: String,
    pub started: String,
    pub pool_full: String,
}
impl From<daw_app::PianoSnapshot> for PianoSnapshotDto {
    fn from(p: daw_app::PianoSnapshot) -> Self {
        Self {
            duration_ticks: p.duration_ticks,
            whole_ticks: p.whole_ticks.to_string(),
            phase_numerator: p.phase_numerator.to_string(),
            phase_denominator: p.phase_denominator.to_string(),
            musical_frames: p.musical_frames.to_string(),
            completed: p.completed,
            active_voices: p.active_voices,
            attempted: p.attempted.to_string(),
            started: p.started.to_string(),
            pool_full: p.pool_full.to_string(),
        }
    }
}
