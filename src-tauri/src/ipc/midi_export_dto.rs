use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiExportPreviewDto {
    pub format: u16,
    pub ppqn: u16,
    pub tracks: u16,
    pub notes: u16,
    pub bars: u16,
    pub duration_ticks: u32,
    pub source_bpm: f64,
    pub encoded_bpm: f64,
    pub microseconds_per_quarter: u32,
    pub tempo_rounded: bool,
    pub issues: Vec<String>,
}
impl From<daw_app::midi::export::MidiExportPreview> for MidiExportPreviewDto {
    fn from(p: daw_app::midi::export::MidiExportPreview) -> Self {
        Self {
            format: p.format,
            ppqn: p.ppqn,
            tracks: p.tracks,
            notes: p.notes,
            bars: p.bars,
            duration_ticks: p.duration_ticks,
            source_bpm: p.source_bpm,
            encoded_bpm: p.encoded_bpm,
            microseconds_per_quarter: p.microseconds_per_quarter,
            tempo_rounded: p.tempo_rounded,
            issues: p.issues,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MidiExportReportDto {
    pub path: String,
    pub bytes: u32,
    pub preview: MidiExportPreviewDto,
}
impl From<daw_app::midi::export::MidiExportReport> for MidiExportReportDto {
    fn from(r: daw_app::midi::export::MidiExportReport) -> Self {
        Self {
            path: r.path,
            bytes: r.bytes,
            preview: r.preview.into(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MidiExportRequestDto {
    pub path: String,
    pub allow_tempo_rounding: bool,
}
