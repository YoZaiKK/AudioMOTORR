#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, EngineConfig, PianoNote, PianoRoll, PlaybackMode,
    midi::{export::*, *},
};
use daw_domain::{Project, Tempo};

fn song(bars: u16, bpm: f64) -> Project {
    let mut project = Project::default();
    project.set_playback_mode(PlaybackMode::PianoRoll);
    project.set_tempo(Tempo::new(bpm).unwrap());
    let mut piano = PianoRoll::default();
    piano.set_bars(bars).unwrap();
    project.set_piano_roll(piano);
    project
}
fn canonical(piano: &PianoRoll, row: usize) -> Vec<(u8, u8, u32, u32)> {
    let mut notes: Vec<_> = (0..64)
        .filter_map(|id| piano.note(row, id).unwrap())
        .map(|n| (n.pitch(), n.velocity(), n.start(), n.length()))
        .collect();
    notes.sort();
    notes
}
fn roundtrip(project: &Project, allow: bool) -> (Vec<u8>, MidiPreview, PianoRoll) {
    let (bytes, preview) = encode_midi(project, allow).unwrap();
    assert!(bytes.len() < 4096);
    // Explicit SMF header, conductor tempo/meter and no extra file chunks.
    assert_eq!(&bytes[..14], b"MThd\0\0\0\x06\0\x01\0\x05\0\x60");
    assert_eq!(&bytes[14..18], b"MTrk");
    assert_eq!(
        u32::from_be_bytes(bytes[18..22].try_into().unwrap()),
        19 + if preview.duration_ticks > 16383 { 2 } else { 1 }
    );
    assert_eq!(&bytes[22..26], &[0, 255, 81, 3]);
    let micros = (u32::from(bytes[26]) << 16) | (u32::from(bytes[27]) << 8) | u32::from(bytes[28]);
    assert_eq!(micros, preview.microseconds_per_quarter);
    assert_eq!(&bytes[29..37], &[0, 255, 88, 4, 4, 2, 24, 8]);
    let parsed = parse_midi(&bytes).unwrap();
    assert!(parsed.issues.is_empty());
    assert_eq!(parsed.bpm, preview.encoded_bpm);
    assert_eq!(parsed.parts.len(), 4);
    assert_eq!(parsed.ignored_events, 0);
    assert_eq!(parsed.ignored_metadata, 0);
    for (row, part) in parsed.parts.iter().enumerate() {
        assert_eq!(
            (part.track, part.channel, part.name.as_str()),
            (
                row as u16 + 1,
                row as u8 + 1,
                format!("Piano {}", row + 1).as_str()
            )
        );
        assert_eq!(part.duration_ticks, project.piano_roll().duration_ticks());
        assert_eq!(part.rounded_notes, 0);
    }
    let piano = build_piano(
        &parsed,
        &MidiImportOptions {
            preview_id: parsed.id,
            parts: vec![0, 1, 2, 3],
            allow_lossy: false,
        },
    )
    .unwrap();
    assert_eq!(piano.bars(), project.piano_roll().bars());
    for row in 0..4 {
        assert_eq!(canonical(&piano, row), canonical(project.piano_roll(), row));
    }
    assert_eq!(bytes, encode_midi(project, allow).unwrap().0);
    (bytes, parsed, piano)
}
#[test]
fn midi_export_preserves_chords_rearticulation_sparse_rows_and_final_silence() {
    let mut project = song(8, 120.0);
    let mut piano = *project.piano_roll();
    // Slot order differs from time order. Row 1 remains silent between populated rows.
    for (row, id, pitch, velocity, start, length) in [
        (0, 63, 60, 1, 96, 96),
        (0, 17, 60, 127, 0, 96),
        (0, 0, 64, 75, 0, 192),
        (2, 32, 24, 1, 1, 1),
        (3, 61, 84, 127, 383, 385),
    ] {
        piano
            .set_note(
                row,
                id,
                PianoNote::new(pitch, velocity, start, length).unwrap(),
            )
            .unwrap();
    }
    project.set_piano_roll(piano);
    let (_, p, _) = roundtrip(&project, false);
    assert_eq!(p.parts[1].note_count, 0);
    assert_eq!(p.parts[0].note_count, 3);
}
#[test]
fn midi_export_empty_song_and_full_capacity_maximum_horizon_are_lossless() {
    roundtrip(&song(1, 20.0), false);
    let mut project = song(64, 300.0);
    let mut piano = *project.piano_roll();
    for row in 0..4 {
        for id in 0..64 {
            piano
                .set_note(
                    row,
                    id,
                    PianoNote::new(24 + (id % 61) as u8, 1 + id as u8, id as u32 * 384, 384)
                        .unwrap(),
                )
                .unwrap();
        }
    }
    project.set_piano_roll(piano);
    let (bytes, _, _) = roundtrip(&project, false);
    assert!(bytes.len() > 2000);
    assert_eq!(export_preview(&project).notes, 256);
}
#[test]
fn midi_export_rejects_wrong_mode_and_ambiguous_same_pitch_before_creating_files() {
    let files = sample_files::SampleFiles::new();
    let path = files.0.join("rejected.mid");
    assert!(write_midi(&Project::default(), &path, true).is_err());
    for (start, length) in [(0, 96), (48, 96), (1, 1)] {
        let mut project = song(1, 120.0);
        let mut piano = *project.piano_roll();
        piano
            .set_note(0, 63, PianoNote::new(60, 100, 0, 192).unwrap())
            .unwrap();
        piano
            .set_note(0, 0, PianoNote::new(60, 100, start, length).unwrap())
            .unwrap();
        project.set_piano_roll(piano);
        assert!(export_preview(&project).issues[0].contains("overlapping pitch 60"));
        assert!(write_midi(&project, &path, true).is_err());
        assert!(!path.exists());
    }
    // Equal pitches on separate channels are independent.
    let mut project = song(1, 120.0);
    let mut piano = *project.piano_roll();
    for row in 0..4 {
        piano
            .set_note(row, 0, PianoNote::new(60, 100, 0, 192).unwrap())
            .unwrap();
    }
    project.set_piano_roll(piano);
    roundtrip(&project, false);
}
#[test]
fn midi_export_rounding_requires_explicit_ack_and_never_overwrites_destinations() {
    let files = sample_files::SampleFiles::new();
    let path = files.0.join("rounded song.mid");
    let project = song(4, 127.25);
    let p = export_preview(&project);
    assert!(p.tempo_rounded);
    assert_eq!(p.microseconds_per_quarter, 471513);
    assert!(write_midi(&project, &path, false).is_err());
    assert!(!path.exists());
    let existing = files.write("existing.mid", b"keep existing bytes");
    assert!(write_midi(&project, &existing, true).is_err());
    assert_eq!(std::fs::read(existing).unwrap(), b"keep existing bytes");
    let (expected, _, _) = roundtrip(&project, true);
    let report = write_midi(&project, &path, true).unwrap();
    assert_eq!(report.bytes as usize, expected.len());
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    assert!(write_midi(&song(4, 120.0), &path, false).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    assert!(write_midi(&project, &files.0, true).is_err());
    assert!(write_midi(&project, &files.0.join("missing/child.mid"), true).is_err());
}
#[test]
fn midi_export_does_not_mutate_saved_document_or_active_transport() {
    let files = sample_files::SampleFiles::new();
    let mut app = Application::new().unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    let mut piano = PianoRoll::default();
    piano
        .set_note(0, 63, PianoNote::new(60, 100, 0, 384).unwrap())
        .unwrap();
    app.set_piano_roll(piano).unwrap();
    app.set_loop_settings(daw_app::LoopSettings::new(true, 96, 192).unwrap())
        .unwrap();
    app.save_project(&files.0.join("saved.json"), false)
        .unwrap();
    let before = app.project_status();
    app.initialize_manual_piano_roll(EngineConfig::new(8000, 2).unwrap())
        .unwrap();
    app.transport_play().unwrap();
    app.render_manual(256).unwrap();
    let first = app.get_engine_snapshot().unwrap();
    let report = app.export_midi(&files.0.join("live.mid"), false).unwrap();
    assert_eq!(report.preview.duration_ticks, 1536);
    assert_eq!(app.project_status(), before);
    let after = app.get_engine_snapshot().unwrap();
    assert_eq!(format!("{:?}", after.engine), format!("{:?}", first.engine));
    app.render_manual(256).unwrap();
    assert_ne!(
        format!("{:?}", app.get_engine_snapshot().unwrap().engine),
        format!("{:?}", first.engine)
    );
    app.shutdown_audio().unwrap();
}
