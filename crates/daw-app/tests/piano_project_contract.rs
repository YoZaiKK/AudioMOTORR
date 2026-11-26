#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, EngineConfig, PianoNote, PianoRoll, PlaybackMode,
    project_file::{ProjectDocument, decode_project, read_project_with_version, save_project},
    project_render::{BeatRender, BeatRenderOptions, TailPolicy},
};

#[test]
fn v3_migration_preserves_nonempty_arrangement_graph_and_mode() {
    use daw_domain::{Arrangement, Clip, ClipRegion, Project};
    let mut project = Project::default();
    project
        .launcher_mut()
        .set_clip(0, 15, Clip::new(0).unwrap())
        .unwrap();
    let mut arrangement = Arrangement::default();
    arrangement
        .set_region(
            0,
            31,
            ClipRegion::new(15, 2, 2).unwrap(),
            project.launcher(),
        )
        .unwrap();
    project.set_arrangement(arrangement).unwrap();
    project.set_playback_mode(PlaybackMode::Arrangement);
    let mut legacy = serde_json::to_value(ProjectDocument::from_project(&project)).unwrap();
    legacy["version"] = 3.into();
    legacy.as_object_mut().unwrap().remove("piano_roll");
    legacy.as_object_mut().unwrap().remove("automation");
    legacy.as_object_mut().unwrap().remove("loop_settings");
    let migrated = decode_project(&serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert_eq!(migrated, project);
    assert_eq!(migrated.piano_roll(), &PianoRoll::default());
}

#[test]
fn strict_v4_roundtrip_v1_v2_v3_migration_and_failed_open_preserve_state() {
    let files = sample_files::SampleFiles::new();
    let mut app = Application::new().unwrap();
    let mut piano = PianoRoll::default();
    piano.set_bars(64).unwrap();
    piano
        .set_note(3, 63, PianoNote::new(84, 1, 24575, 1).unwrap())
        .unwrap();
    app.set_piano_roll(piano).unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    let path = files.0.join("song.json");
    app.save_project(&path, false).unwrap();
    let (project, _, version) = read_project_with_version(&path).unwrap();
    assert_eq!(version, 6);
    assert_eq!(project.piano_roll(), &piano);
    assert!(!app.project_status().dirty);
    let encoded = serde_json::to_vec(&ProjectDocument::from_project(&project)).unwrap();
    assert_eq!(decode_project(&encoded).unwrap(), project);
    for version in [1, 2, 3] {
        let mut legacy = serde_json::to_value(ProjectDocument::from_project(&project)).unwrap();
        legacy["version"] = version.into();
        legacy["playback_mode"] = "pattern".into();
        let object = legacy.as_object_mut().unwrap();
        object.remove("piano_roll");
        object.remove("automation");
        object.remove("loop_settings");
        if version < 3 {
            object.remove("arrangement");
        }
        if version == 1 {
            for field in ["launcher", "playback_mode", "initial_scene", "quantization"] {
                object.remove(field);
            }
        }
        let bytes = serde_json::to_vec(&legacy).unwrap();
        let migrated = decode_project(&bytes).unwrap();
        assert_eq!(migrated.piano_roll(), &PianoRoll::default());
        assert_eq!(migrated.playback_mode(), PlaybackMode::Pattern);
        if version > 1 {
            legacy["playback_mode"] = "pianoRoll".into();
            assert!(decode_project(&serde_json::to_vec(&legacy).unwrap()).is_err());
        }
    }
    let before = app.project_status();
    let mut invalid = serde_json::to_value(&before.document).unwrap();
    invalid["piano_roll"]["rows"][3][63]["length"] = 2.into();
    let bad = files.write("bad.json", &serde_json::to_vec(&invalid).unwrap());
    assert!(app.open_project(&bad).is_err());
    assert_eq!(app.project_status().document, before.document);
    invalid["piano_roll"]["rows"][3][63]["length"] = 1.into();
    invalid["piano_roll"]["rows"][0] = serde_json::json!([]);
    assert!(decode_project(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let text = String::from_utf8(encoded).unwrap();
    let duplicate = text.replacen("\"velocity\":1", "\"velocity\":1,\"velocity\":1", 1);
    assert!(decode_project(duplicate.as_bytes()).is_err());
}
#[test]
fn portable_reopen_and_export_are_partition_invariant_with_exact_release() {
    let files = sample_files::SampleFiles::new();
    let mut project = daw_domain::Project::default();
    let mut piano = PianoRoll::default();
    piano.set_bars(1).unwrap();
    piano
        .set_note(0, 0, PianoNote::new(69, 127, 0, 384).unwrap())
        .unwrap();
    project.set_piano_roll(piano);
    project.set_playback_mode(PlaybackMode::PianoRoll);
    let (_, path) = save_project(&project, None, &files.0.join("source.json"), false).unwrap();
    let moved = files.0.join("moved");
    std::fs::create_dir(&moved).unwrap();
    std::fs::copy(path, moved.join("song.json")).unwrap();
    let mut baseline = None;
    for tail in [TailPolicy::Cut, TailPolicy::Finish] {
        for block_size in [1, 127, 4096] {
            let render = BeatRender::open(
                &moved.join("song.json"),
                BeatRenderOptions {
                    config: EngineConfig::new(8000, 2).unwrap(),
                    bars: 1,
                    block_size,
                    tail,
                },
            )
            .unwrap();
            let bound = render.frames_upper_bound();
            let mut pcm = Vec::new();
            let report = render
                .render(|s| {
                    pcm.extend_from_slice(s);
                    Ok(())
                })
                .unwrap();
            assert_eq!(report.musical_frames, 16000);
            assert_eq!(
                report.tail_frames,
                if tail == TailPolicy::Finish { 40 } else { 0 }
            );
            assert_eq!(report.counters.started, 1);
            assert!(report.total_frames <= bound);
            if block_size == 1 {
                baseline = Some(pcm.clone());
            } else {
                assert_eq!(baseline.as_ref().unwrap(), &pcm);
            }
        }
    }
    let options = BeatRenderOptions {
        config: EngineConfig::new(8000, 1).unwrap(),
        bars: 2,
        block_size: 127,
        tail: TailPolicy::Finish,
    };
    assert!(BeatRender::from_project(&project, None, options).is_err());
    let mut empty = project.clone();
    empty.set_piano_roll(PianoRoll::default());
    let mut count = 0;
    let report = BeatRender::from_project(&empty, None, BeatRenderOptions { bars: 1, ..options })
        .unwrap()
        .render(|s| {
            assert!(s.iter().all(|v| *v == 0.0));
            count += s.len();
            Ok(())
        })
        .unwrap();
    assert_eq!(report.tail_frames, 0);
    assert_eq!(count, 64000);
}
#[test]
fn manual_session_uses_project_notes_and_gates_edits_until_close() {
    let mut app = Application::new().unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    app.project_set_tempo(300.0).unwrap();
    let mut song = PianoRoll::default();
    song.set_bars(1).unwrap();
    song.set_note(0, 0, PianoNote::new(60, 100, 0, 384).unwrap())
        .unwrap();
    app.set_piano_roll(song).unwrap();
    let before = app.project_status().document;
    let s = app
        .initialize_manual_piano_roll(EngineConfig::new(8000, 2).unwrap())
        .unwrap();
    assert_eq!(s.engine.unwrap().piano_roll.unwrap().started, 0);
    app.transport_play().unwrap();
    for _ in 0..52 {
        app.render_manual(127).unwrap();
    }
    let s = app
        .get_engine_snapshot()
        .unwrap()
        .engine
        .unwrap()
        .piano_roll
        .unwrap();
    assert!(s.completed);
    assert_eq!(s.active_voices, 0);
    assert_eq!(s.started, 1);
    assert_eq!(app.project_status().document, before);
    assert_eq!(
        app.set_piano_roll(PianoRoll::default()).unwrap_err().code,
        daw_app::ErrorCode::Busy
    );
    app.shutdown_audio().unwrap();
    assert!(app.get_engine_snapshot().unwrap().engine.is_none());
    app.set_piano_roll(PianoRoll::default()).unwrap();
}
