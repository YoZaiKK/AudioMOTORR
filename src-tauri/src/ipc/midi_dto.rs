use super::dto::{ApiError, PianoNoteDto};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiPartDto {
    pub id: u16,
    pub track: u16,
    pub channel: u8,
    pub name: String,
    pub note_count: u32,
    pub duration_ticks: u32,
    pub rounded_notes: u32,
    pub issues: Vec<String>,
    pub notes: Vec<PianoNoteDto>,
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiPreviewDto {
    pub id: String,
    pub source: String,
    pub format: u16,
    pub ppqn: u16,
    pub bpm: f64,
    pub ignored_events: u32,
    pub ignored_metadata: u32,
    pub issues: Vec<String>,
    pub parts: Vec<MidiPartDto>,
}
impl From<daw_app::midi::MidiPreview> for MidiPreviewDto {
    fn from(p: daw_app::midi::MidiPreview) -> Self {
        Self {
            id: p.id.to_string(),
            source: p.source,
            format: p.format,
            ppqn: p.ppqn,
            bpm: p.bpm,
            ignored_events: p.ignored_events,
            ignored_metadata: p.ignored_metadata,
            issues: p.issues,
            parts: p
                .parts
                .into_iter()
                .map(|p| MidiPartDto {
                    id: p.id,
                    track: p.track,
                    channel: p.channel,
                    name: p.name,
                    note_count: p.note_count,
                    duration_ticks: p.duration_ticks,
                    rounded_notes: p.rounded_notes,
                    issues: p.issues,
                    notes: p
                        .notes
                        .into_iter()
                        .map(|n| PianoNoteDto {
                            pitch: n.pitch,
                            velocity: n.velocity,
                            start: n.start,
                            length: n.length,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MidiImportDto {
    pub preview_id: String,
    pub parts: Vec<u16>,
    pub allow_lossy: bool,
}
impl MidiImportDto {
    pub fn options(self) -> Result<daw_app::midi::MidiImportOptions, ApiError> {
        let id = self.preview_id.parse::<u64>().map_err(|_| bad_id())?;
        if id == 0 || id.to_string() != self.preview_id {
            return Err(bad_id());
        }
        Ok(daw_app::midi::MidiImportOptions {
            preview_id: id,
            parts: self.parts,
            allow_lossy: self.allow_lossy,
        })
    }
}
fn bad_id() -> ApiError {
    daw_app::AudioError::new(
        daw_app::ErrorCode::InvalidArgument,
        "Invalid MIDI preview identity",
    )
    .into()
}
