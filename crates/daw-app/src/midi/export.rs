//! Deterministic, bounded SMF1 composition export. Never used by render.
use super::{MidiResult, invalid};
use crate::{Application, PianoRoll};
use daw_domain::{NOTES_PER_ROW, PIANO_ROWS, PlaybackMode, Project, TICKS_PER_BEAT, Tempo};
use serde::Serialize;
use std::{fs::OpenOptions, io::Write, path::Path};

#[derive(Debug, Clone, Serialize)]
pub struct MidiExportPreview {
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
#[derive(Debug, Clone, Serialize)]
pub struct MidiExportReport {
    pub path: String,
    pub bytes: u32,
    pub preview: MidiExportPreview,
}
pub fn export_preview(project: &Project) -> MidiExportPreview {
    let piano = project.piano_roll();
    let source_bpm = project.tempo().bpm();
    let micros = (60_000_000.0 / source_bpm).round() as u32;
    let encoded_bpm = 60_000_000.0 / f64::from(micros);
    let mut p = MidiExportPreview {
        format: 1,
        ppqn: TICKS_PER_BEAT as u16,
        tracks: PIANO_ROWS as u16 + 1,
        notes: 0,
        bars: piano.bars(),
        duration_ticks: piano.duration_ticks(),
        source_bpm,
        encoded_bpm,
        microseconds_per_quarter: micros,
        tempo_rounded: source_bpm != encoded_bpm,
        issues: Vec::new(),
    };
    if project.playback_mode() != PlaybackMode::PianoRoll {
        p.issues
            .push("Select Piano roll mode before exporting MIDI".into());
    }
    for row in 0..PIANO_ROWS {
        let mut notes: Vec<_> = (0..NOTES_PER_ROW)
            .filter_map(|id| piano.note(row, id).unwrap().map(|n| (id, n)))
            .collect();
        p.notes += notes.len() as u16;
        notes.sort_by_key(|&(id, n)| (n.pitch(), n.start(), id));
        for pair in notes.windows(2) {
            if pair[0].1.pitch() == pair[1].1.pitch() && pair[1].1.start() < pair[0].1.end() {
                p.issues.push(format!("Piano row {}: overlapping pitch {} at note identities {}/{} cannot be paired unambiguously in MIDI",row+1,pair[0].1.pitch(),pair[0].0,pair[1].0));
                break;
            }
        }
    }
    p
}
fn vlq(mut value: u32, out: &mut Vec<u8>) {
    let mut bytes = [0_u8; 4];
    let mut at = 3;
    bytes[at] = (value & 127) as u8;
    while {
        value >>= 7;
        value != 0
    } {
        at -= 1;
        bytes[at] = (value & 127) as u8 | 128;
    }
    out.extend_from_slice(&bytes[at..]);
}
fn event(delta: u32, message: &[u8], out: &mut Vec<u8>) {
    vlq(delta, out);
    out.extend_from_slice(message);
}
fn chunk(data: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(data);
}
fn track(piano: &PianoRoll, row: usize, out: &mut Vec<u8>) {
    let mut data = Vec::new();
    // Associates the track name and end marker with a channel even on empty rows.
    event(0, &[0xff, 0x20, 1, row as u8], &mut data);
    let name = format!("Piano {}", row + 1);
    event(0, &[0xff, 3, name.len() as u8], &mut data);
    data.extend_from_slice(name.as_bytes());
    let mut events = Vec::new();
    for id in 0..NOTES_PER_ROW {
        if let Some(n) = piano.note(row, id).unwrap() {
            events.push((n.start(), true, id, n));
            events.push((n.end(), false, id, n));
        }
    }
    events.sort_by_key(|&(tick, on, id, _)| (tick, on, id));
    let mut previous = 0;
    for (tick, on, _, n) in events {
        event(
            tick - previous,
            &[
                if on { 0x90 } else { 0x80 } | row as u8,
                n.pitch(),
                if on { n.velocity() } else { 0 },
            ],
            &mut data,
        );
        previous = tick;
    }
    event(
        piano.duration_ticks() - previous,
        &[0xff, 0x2f, 0],
        &mut data,
    );
    chunk(&data, out);
}
pub fn encode_midi(
    project: &Project,
    allow_tempo_rounding: bool,
) -> MidiResult<(Vec<u8>, MidiExportPreview)> {
    let preview = export_preview(project);
    if !preview.issues.is_empty() {
        return Err(invalid(preview.issues.join("; ")));
    }
    if preview.tempo_rounded && !allow_tempo_rounding {
        return Err(invalid(
            "MIDI tempo requires rounding to integer microseconds; acknowledge tempo rounding before export",
        ));
    }
    // Project's Tempo and PianoRoll constructors enforce these bounds.
    Tempo::new(preview.encoded_bpm).map_err(|e| invalid(e.to_string()))?;
    let mut out = b"MThd\0\0\0\x06\0\x01\0\x05\0\x60".to_vec();
    let micros = preview.microseconds_per_quarter;
    let mut conductor = vec![
        0,
        0xff,
        0x51,
        3,
        (micros >> 16) as u8,
        (micros >> 8) as u8,
        micros as u8,
        0,
        0xff,
        0x58,
        4,
        4,
        2,
        24,
        8,
    ];
    event(preview.duration_ticks, &[0xff, 0x2f, 0], &mut conductor);
    chunk(&conductor, &mut out);
    for row in 0..PIANO_ROWS {
        track(project.piano_roll(), row, &mut out);
    }
    Ok((out, preview))
}
/// Validate and encode before exclusively creating the destination. No overwrite.
pub fn write_midi(
    project: &Project,
    path: &Path,
    allow_tempo_rounding: bool,
) -> MidiResult<MidiExportReport> {
    let (bytes, preview) = encode_midi(project, allow_tempo_rounding)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            invalid(format!(
                "Cannot create MIDI destination (existing files are not overwritten): {e}"
            ))
        })?;
    let result = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = result {
        // This invocation exclusively created this file; no recursive cleanup.
        let _ = std::fs::remove_file(path);
        return Err(invalid(format!("Cannot finish MIDI export: {error}")));
    }
    Ok(MidiExportReport {
        path: path.display().to_string(),
        bytes: bytes.len() as u32,
        preview,
    })
}
impl Application {
    pub fn midi_export_preview(&self) -> MidiExportPreview {
        export_preview(&self.project)
    }
    pub fn export_midi(
        &self,
        path: &Path,
        allow_tempo_rounding: bool,
    ) -> MidiResult<MidiExportReport> {
        write_midi(&self.project, path, allow_tempo_rounding)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variable_length_encoding_boundaries_match_the_smf_octets() {
        for (value, expected) in [
            (0, vec![0]),
            (127, vec![127]),
            (128, vec![129, 0]),
            (16383, vec![255, 127]),
            (16384, vec![129, 128, 0]),
            (0x0fffffff, vec![255, 255, 255, 127]),
        ] {
            let mut bytes = Vec::new();
            vlq(value, &mut bytes);
            assert_eq!(bytes, expected);
        }
    }
}
