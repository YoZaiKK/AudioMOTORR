//! Bounded Standard MIDI File import on the control thread, never in render.
mod reader;
use crate::{Application, AudioError, AudioServiceState, ErrorCode, PianoNote, PianoRoll};
use daw_domain::{Automation, LoopSettings, PlaybackMode, Tempo};
use serde::Serialize;
use std::{fs::File, io::Read, path::Path};

pub const MAX_MIDI_BYTES: usize = 1024 * 1024;
pub const MAX_MIDI_TRACKS: usize = 64;
pub const MAX_MIDI_EVENTS: usize = 65536;
pub const MAX_MIDI_NOTES: usize = 8192;
pub type MidiResult<T> = Result<T, AudioError>;
pub(super) fn invalid(message: impl Into<String>) -> AudioError {
    AudioError::new(ErrorCode::InvalidArgument, message)
}
#[derive(Debug, Clone, Serialize)]
pub struct MidiNote {
    pub pitch: u8,
    pub velocity: u8,
    pub start: u32,
    pub length: u32,
}
#[derive(Debug, Clone, Serialize)]
pub struct MidiPart {
    pub id: u16,
    pub track: u16,
    /// Display channel is 1..16.
    pub channel: u8,
    pub name: String,
    pub note_count: u32,
    pub duration_ticks: u32,
    pub rounded_notes: u32,
    pub issues: Vec<String>,
    pub notes: Vec<MidiNote>,
}
#[derive(Debug, Clone, Serialize)]
pub struct MidiPreview {
    pub id: u64,
    pub source: String,
    pub format: u16,
    pub ppqn: u16,
    pub bpm: f64,
    pub ignored_events: u32,
    pub ignored_metadata: u32,
    pub issues: Vec<String>,
    pub parts: Vec<MidiPart>,
}
#[derive(Debug, Clone)]
pub struct MidiImportOptions {
    pub preview_id: u64,
    /// Ordered source part identities become piano rows 0..3.
    pub parts: Vec<u16>,
    /// Explicit acknowledgement of rounded ticks and discarded performance messages.
    pub allow_lossy: bool,
}
pub fn parse_midi(bytes: &[u8]) -> MidiResult<MidiPreview> {
    reader::parse(bytes)
}
pub fn read_midi(path: &Path) -> MidiResult<MidiPreview> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| invalid(format!("Cannot open MIDI: {e}")))?
        .take((MAX_MIDI_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| invalid(format!("Cannot read MIDI: {e}")))?;
    let mut preview = parse_midi(&bytes)?;
    preview.source = path
        .canonicalize()
        .map_err(|e| invalid(format!("Cannot resolve MIDI: {e}")))?
        .display()
        .to_string();
    Ok(preview)
}
pub fn build_piano(preview: &MidiPreview, options: &MidiImportOptions) -> MidiResult<PianoRoll> {
    if options.preview_id != preview.id || options.parts.is_empty() || options.parts.len() > 4 {
        return Err(invalid(
            "Choose 1..4 unique parts from the current MIDI preview",
        ));
    }
    if !preview.issues.is_empty() {
        return Err(invalid(preview.issues.join("; ")));
    }
    let mut selected = Vec::new();
    for (row, id) in options.parts.iter().enumerate() {
        if options.parts[..row].contains(id) {
            return Err(invalid("Duplicate MIDI part selection"));
        }
        let p = preview
            .parts
            .iter()
            .find(|p| p.id == *id)
            .ok_or_else(|| invalid("Unknown MIDI part"))?;
        if !p.issues.is_empty()
            || p.notes.is_empty()
            || p.note_count as usize != p.notes.len()
            || p.notes.len() > 64
        {
            return Err(invalid(format!(
                "Track {} channel {}: {}",
                p.track + 1,
                p.channel,
                p.issues.join("; ")
            )));
        }
        selected.push(p);
    }
    if !options.allow_lossy
        && (preview.ignored_events > 0 || selected.iter().any(|p| p.rounded_notes > 0))
    {
        return Err(invalid(
            "Acknowledge discarded MIDI performance messages and rounded timing before import",
        ));
    }
    let end = selected.iter().map(|p| p.duration_ticks).max().unwrap();
    let mut piano = PianoRoll::default();
    piano
        .set_bars(
            end.div_ceil(384)
                .max(1)
                .try_into()
                .map_err(|_| invalid("MIDI exceeds 64 bars"))?,
        )
        .map_err(|e| invalid(e.to_string()))?;
    for (row, part) in selected.iter().enumerate() {
        for (id, n) in part.notes.iter().enumerate() {
            piano
                .set_note(
                    row,
                    id,
                    PianoNote::new(n.pitch, n.velocity, n.start, n.length)
                        .map_err(|e| invalid(e.to_string()))?,
                )
                .map_err(|e| invalid(e.to_string()))?;
        }
    }
    Ok(piano)
}
impl Application {
    pub fn preview_midi(&mut self, path: &Path) -> MidiResult<MidiPreview> {
        // A failed preview invalidates any previous receipt as well.
        self.midi_preview = None;
        self.next_midi_preview = self
            .next_midi_preview
            .checked_add(1)
            .ok_or_else(|| invalid("MIDI preview identity exhausted"))?;
        let mut preview = read_midi(path)?;
        preview.id = self.next_midi_preview;
        self.midi_preview = Some(preview.clone());
        Ok(preview)
    }
    pub fn import_midi(
        &mut self,
        options: &MidiImportOptions,
    ) -> MidiResult<crate::project_file::ProjectStatus> {
        self.sample_preparation();
        self.samples.ensure_idle()?;
        let state = self.get_engine_snapshot()?;
        if let Some(error) = state.error {
            return Err(error);
        }
        if state.state != AudioServiceState::Uninitialized {
            return Err(AudioError::new(
                ErrorCode::Busy,
                "Close audio before importing MIDI",
            ));
        }
        let preview = self
            .midi_preview
            .as_ref()
            .ok_or_else(|| invalid("Analyze MIDI before importing"))?;
        let piano = build_piano(preview, options)?;
        let tempo = Tempo::new(preview.bpm).map_err(|e| invalid(e.to_string()))?;
        let mut next = self.project.clone();
        next.set_piano_roll(piano);
        next.set_playback_mode(PlaybackMode::PianoRoll);
        next.set_tempo(tempo);
        next.set_loop_settings(LoopSettings::default());
        next.set_automation(Automation::default());
        Self::validate_project_navigation(&next)?;
        self.project = next;
        self.midi_preview = None;
        Ok(self.project_status())
    }
}
