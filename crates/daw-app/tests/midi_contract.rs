mod support {
    pub mod midi_files;
}
use daw_app::{Application, AudioServiceState, EngineConfig, ErrorCode, midi::*};
use support::midi_files::*;
#[path = "support/sample_files.rs"]
mod sample_files;
fn options(p: &MidiPreview, parts: Vec<u16>, allow_lossy: bool) -> MidiImportOptions {
    MidiImportOptions {
        preview_id: p.id,
        parts,
        allow_lossy,
    }
}
#[test]
fn midi_format_one_tracks_channels_durations_and_selection_order_are_exact() {
    let p = parse_midi(&demo()).unwrap();
    assert_eq!((p.format, p.ppqn, p.bpm, p.parts.len()), (1, 480, 120.0, 4));
    assert!(p.issues.is_empty());
    let roll = build_piano(&p, &options(&p, vec![3, 0], false)).unwrap();
    assert_eq!(roll.bars(), 1);
    for (row, source) in [3, 0].into_iter().enumerate() {
        for id in 0..3 {
            let n = roll.note(row, id).unwrap().unwrap();
            assert_eq!(
                (n.pitch(), n.velocity(), n.start(), n.length()),
                (
                    60 + source * 3 + id as u8,
                    100 - id as u8 * 10,
                    id as u32 * 96,
                    48
                )
            );
        }
    }
    assert!(roll.note(2, 0).unwrap().is_none());
    for parts in [vec![], vec![0, 0], vec![4], vec![0, 1, 2, 3, 0]] {
        assert!(build_piano(&p, &options(&p, parts, false)).is_err());
    }
}
#[test]
fn midi_silent_tracks_require_an_unambiguous_initial_channel_prefix() {
    let conductor = vec![0, 255, 47, 0];
    let empty = vec![0, 255, 32, 1, 2, 0x83, 0, 255, 47, 0];
    let p = parse_midi(&smf(1, 96, &[conductor.clone(), empty])).unwrap();
    assert!(p.issues.is_empty());
    assert_eq!(
        (p.parts[0].track, p.parts[0].channel, p.parts[0].note_count),
        (1, 3, 0)
    );
    assert_eq!(
        build_piano(&p, &options(&p, vec![0], false))
            .unwrap()
            .bars(),
        1
    );
    for silent in [
        vec![0x83, 0, 255, 47, 0],                      // No channel identity.
        vec![1, 255, 32, 1, 2, 0x82, 0x7f, 255, 47, 0], // Late prefix.
        vec![0, 255, 32, 1, 2, 0, 255, 32, 1, 3, 0x83, 0, 255, 47, 0], // Multiple prefixes.
        vec![0, 255, 32, 1, 2, 0, 0xc2, 10, 0x83, 0, 255, 47, 0], // Performance events.
    ] {
        assert!(
            parse_midi(&smf(1, 96, &[conductor.clone(), silent]))
                .unwrap()
                .parts
                .is_empty()
        );
    }
    for invalid in [vec![0, 255, 32, 0], vec![0, 255, 32, 1, 16]] {
        assert!(parse_midi(&smf(1, 96, &[conductor.clone(), invalid])).is_err());
    }
}
#[test]
fn midi_running_status_velocity_zero_rounding_and_discard_acknowledgement() {
    let mut t = vec![0, 0xc0, 5, 0, 0x90, 60, 100];
    event(&mut t, 1, &[64, 90]); // running note-on
    event(&mut t, 2, &[60, 0]);
    event(&mut t, 1, &[64, 0]);
    end(&mut t, 1);
    let p = parse_midi(&smf(0, 100, &[t])).unwrap();
    assert_eq!(p.ignored_events, 1);
    assert_eq!(
        (p.parts[0].notes[0].start, p.parts[0].notes[0].length),
        (0, 3)
    );
    assert!(p.parts[0].rounded_notes > 0);
    assert!(build_piano(&p, &options(&p, vec![0], false)).is_err());
    assert!(build_piano(&p, &options(&p, vec![0], true)).is_ok());
}
#[test]
fn midi_format_zero_splits_channels_and_accepts_exact_capacity_boundaries() {
    let mut t = Vec::new();
    for channel in 0..4 {
        event(&mut t, 0, &[0x90 | channel, 60, 100]);
    }
    for channel in 0..4 {
        event(&mut t, 96, &[0x80 | channel, 60, 0]);
    }
    end(&mut t, 0);
    let p = parse_midi(&smf(0, 96, &[t])).unwrap();
    assert_eq!(p.parts.len(), 4);
    for channel in 0..4 {
        assert_eq!(
            (
                p.parts[channel].track,
                p.parts[channel].channel,
                p.parts[channel].notes[0].length
            ),
            (0, channel as u8 + 1, (channel as u32 + 1) * 96)
        );
    }
    let mut t = Vec::new();
    for _ in 0..64 {
        event(&mut t, 0, &[0x90, 84, 127]);
        event(&mut t, 96, &[0x80, 84, 0]);
    }
    end(&mut t, 64 * 384 - 64 * 96);
    let p = parse_midi(&smf(0, 96, &[t])).unwrap();
    let piano = build_piano(&p, &options(&p, vec![0], false)).unwrap();
    assert_eq!(piano.bars(), 64);
    assert!(piano.note(0, 63).unwrap().is_some());
}
#[test]
fn midi_unsupported_tempo_meter_pitch_capacity_and_horizon_are_reported() {
    let mut tempo = vec![0, 0xff, 0x51, 3, 7, 0xa1, 0x20];
    event(&mut tempo, 96, &[0xff, 0x51, 3, 6, 0x1a, 0x80]);
    end(&mut tempo, 0);
    let mut notes = Vec::new();
    for i in 0..65 {
        event(&mut notes, 0, &[0x90, if i == 0 { 1 } else { 60 }, 100]);
        event(&mut notes, 96, &[0x80, if i == 0 { 1 } else { 60 }, 0]);
    }
    event(&mut notes, 0, &[0xff, 0x58, 4, 3, 2, 24, 8]);
    end(&mut notes, 96 * 300);
    let p = parse_midi(&smf(1, 96, &[tempo, notes])).unwrap();
    assert!(p.issues.iter().any(|s| s.contains("tempo changes")));
    assert!(p.issues.iter().any(|s| s.contains("4/4")));
    let issues = p.parts[0].issues.join(";");
    assert!(issues.contains("64 notes") && issues.contains("24..84") && issues.contains("64 bars"));
    assert!(build_piano(&p, &options(&p, vec![0], true)).is_err());
}
#[test]
fn midi_rejects_all_truncations_status_corruption_smpte_and_unmatched_notes() {
    let bytes = demo();
    for end in 0..bytes.len() {
        assert!(parse_midi(&bytes[..end]).is_err(), "prefix {end}");
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(parse_midi(&trailing).is_err());
    assert!(parse_midi(&vec![0; MAX_MIDI_BYTES + 1]).is_err());
    for t in [
        vec![0, 60, 100],
        vec![0xff, 0xff, 0xff, 0xff, 0x7f],
        vec![0, 0x90, 60, 128],
        vec![0, 0x80, 60, 0],
        vec![0, 0x90, 60, 100, 0, 0x90, 60, 100],
        vec![0, 0xff, 0x2f, 1, 0],
        vec![0, 0xff, 0x51, 3, 0, 0, 0],
        vec![0, 0x90, 60, 100, 0, 0xff, 0x2f, 0],
    ] {
        assert!(parse_midi(&smf(0, 96, &[t])).is_err());
    }
    for (format, ppqn) in [(2, 96), (0, 0), (0, 0xe728)] {
        assert!(parse_midi(&smf(format, ppqn, &[vec![0, 0xff, 0x2f, 0]])).is_err());
    }
}
#[test]
fn midi_import_is_atomic_pinned_consumed_and_busy_gated_with_v6_roundtrip() {
    let files = sample_files::SampleFiles::new();
    let input = files.write("source.mid", &demo());
    let mut app = Application::new().unwrap();
    let before = app.project_status();
    let old = app.preview_midi(&input).unwrap();
    let p = app.preview_midi(&input).unwrap();
    assert_eq!(app.project_status(), before);
    assert!(app.import_midi(&options(&old, vec![0], false)).is_err());
    assert!(app.import_midi(&options(&p, vec![0, 0], false)).is_err());
    assert_eq!(app.project_status(), before);
    app.initialize_manual(EngineConfig::new(8000, 2).unwrap())
        .unwrap();
    assert_eq!(
        app.import_midi(&options(&p, vec![0], false))
            .unwrap_err()
            .code,
        ErrorCode::Busy
    );
    app.shutdown_audio().unwrap();
    std::fs::write(&input, b"changed after analysis").unwrap();
    let imported = app
        .import_midi(&options(&p, vec![0, 1, 2, 3], false))
        .unwrap();
    assert!(imported.dirty);
    assert!(!imported.document.loop_settings.enabled);
    assert!(!imported.document.automation.enabled);
    assert!(app.import_midi(&options(&p, vec![0], false)).is_err());
    let saved = files.0.join("imported.json");
    app.save_project(&saved, false).unwrap();
    let moved = files.write("relocated.json", &std::fs::read(saved).unwrap());
    app.open_project(&moved).unwrap();
    assert!(!app.project_status().dirty);
    assert_eq!(app.project_status().document, imported.document);
    app.initialize_manual_piano_roll(EngineConfig::new(8000, 2).unwrap())
        .unwrap();
    app.transport_play().unwrap();
    for _ in 0..4 {
        app.render_manual(4000).unwrap();
    }
    let s = app.get_engine_snapshot().unwrap();
    assert_eq!(s.state, AudioServiceState::Ready);
    assert_eq!(s.engine.unwrap().piano_roll.unwrap().started, 12);
    app.shutdown_audio().unwrap();
    assert!(app.preview_midi(&input).is_err());
    assert!(app.import_midi(&options(&p, vec![0], true)).is_err());
}
