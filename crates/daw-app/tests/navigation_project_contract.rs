#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, EngineConfig, ErrorCode, LoopSettings, NavigationError, PianoNote, PianoRoll,
    PlaybackMode, TransportState,
    project_file::{ProjectDocument, decode_project, read_project_with_version},
    project_render::{BeatRender, BeatRenderOptions, TailPolicy},
};
fn seed() -> Application {
    let mut a = Application::new().unwrap();
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    p.set_note(0, 0, PianoNote::new(69, 127, 0, 384).unwrap())
        .unwrap();
    a.set_piano_roll(p).unwrap();
    a.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    a.set_loop_settings(LoopSettings::new(true, 0, 96).unwrap())
        .unwrap();
    a
}
#[test]
fn v6_loops_migrate_all_older_versions_and_reject_invalid_documents_atomically() {
    let files = sample_files::SampleFiles::new();
    let mut app = seed();
    let path = files.0.join("loop.json");
    app.save_project(&path, false).unwrap();
    let (p, _, version) = read_project_with_version(&path).unwrap();
    assert_eq!(version, 6);
    assert_eq!(p.loop_settings(), app.get_loop_settings());
    for version in 1..=5 {
        let mut v = serde_json::to_value(ProjectDocument::from_project(&p)).unwrap();
        v["version"] = version.into();
        let o = v.as_object_mut().unwrap();
        o.remove("loop_settings");
        if version < 5 {
            o.remove("automation");
        }
        if version < 4 {
            o.remove("piano_roll");
            o.insert("playback_mode".into(), "pattern".into());
        }
        if version < 3 {
            o.remove("arrangement");
        }
        if version == 1 {
            for f in ["launcher", "playback_mode", "quantization", "initial_scene"] {
                o.remove(f);
            }
        }
        let bytes = serde_json::to_vec(&v).unwrap();
        let migrated = decode_project(&bytes).unwrap();
        assert_eq!(migrated.loop_settings(), LoopSettings::default());
        assert_eq!(migrated.tempo(), p.tempo());
        v["loop_settings"] = serde_json::json!({"enabled":false,"start_tick":0,"end_tick":384});
        assert!(decode_project(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    let before = app.project_status();
    for settings in [
        serde_json::json!({"enabled":true,"start_tick":10,"end_tick":10}),
        serde_json::json!({"enabled":true,"start_tick":0,"end_tick":385}),
        serde_json::json!({"enabled":false,"start_tick":0,"end_tick":1572865}),
        serde_json::json!({"enabled":false,"start_tick":0,"end_tick":384,"extra":0}),
    ] {
        let mut v = serde_json::to_value(&before.document).unwrap();
        v["loop_settings"] = settings;
        let bad = files.write("bad-loop.json", &serde_json::to_vec(&v).unwrap());
        assert!(app.open_project(&bad).is_err());
        assert_eq!(app.project_status().document, before.document);
    }
    let text = serde_json::to_string(&before.document).unwrap();
    assert!(
        decode_project(
            text.replacen("\"start_tick\":0", "\"start_tick\":0,\"start_tick\":0", 1)
                .as_bytes()
        )
        .is_err()
    );
    let mut missing = serde_json::to_value(&before.document).unwrap();
    missing.as_object_mut().unwrap().remove("loop_settings");
    assert!(decode_project(&serde_json::to_vec(&missing).unwrap()).is_err());
    let moved = files.write("relocated loop.json", &std::fs::read(path).unwrap());
    app.open_project(&moved).unwrap();
    assert_eq!(app.get_loop_settings(), p.loop_settings());
    assert!(!app.project_status().dirty);
}
#[test]
fn queued_seek_outcomes_busy_rejection_pause_stop_and_reopen_are_observed() {
    let mut app = seed();
    let config = EngineConfig::new(8000, 2).unwrap();
    app.initialize_manual_piano_roll(config).unwrap();
    let receipt = app.transport_seek(48).unwrap();
    assert!(
        app.get_engine_snapshot()
            .unwrap()
            .engine
            .unwrap()
            .navigation
            .unwrap()
            .last_seek
            .is_none()
    );
    app.render_manual(64).unwrap();
    let n = app
        .get_engine_snapshot()
        .unwrap()
        .engine
        .unwrap()
        .navigation
        .unwrap();
    assert_eq!(n.whole_ticks, 48);
    assert_eq!(n.last_seek.unwrap().command_id, receipt.command_id);
    assert!(n.last_seek.unwrap().result.is_ok());
    let before = app.project_status().document;
    assert_eq!(
        app.set_loop_settings(LoopSettings::default())
            .unwrap_err()
            .code,
        ErrorCode::Busy
    );
    assert_eq!(app.project_status().document, before);
    app.transport_play().unwrap();
    let rejected = app.transport_seek(0).unwrap();
    app.render_manual(127).unwrap();
    let n = app
        .get_engine_snapshot()
        .unwrap()
        .engine
        .unwrap()
        .navigation
        .unwrap();
    assert_eq!(n.last_seek.unwrap().command_id, rejected.command_id);
    assert_eq!(
        n.last_seek.unwrap().result,
        Err(NavigationError::TransportBusy)
    );
    for _ in 0..6 {
        app.render_manual(1000).unwrap();
    }
    assert!(
        app.get_engine_snapshot()
            .unwrap()
            .engine
            .unwrap()
            .navigation
            .unwrap()
            .wraps
            > 0
    );
    app.transport_pause().unwrap();
    app.render_manual(127).unwrap();
    app.transport_seek(0).unwrap();
    app.render_manual(127).unwrap();
    let paused = app.get_engine_snapshot().unwrap().engine.unwrap();
    assert_eq!(paused.transport, TransportState::Paused);
    assert_eq!(paused.navigation.unwrap().whole_ticks, 0);
    assert!(paused.navigation.unwrap().last_seek.unwrap().result.is_ok());
    app.transport_stop().unwrap();
    app.render_manual(127).unwrap();
    let n = app
        .get_engine_snapshot()
        .unwrap()
        .engine
        .unwrap()
        .navigation
        .unwrap();
    assert_eq!((n.whole_ticks, n.wraps), (0, 0));
    app.shutdown_audio().unwrap();
    let ready = app
        .initialize_manual_piano_roll(config)
        .unwrap()
        .engine
        .unwrap();
    assert_eq!(
        (
            ready.navigation.unwrap().whole_ticks,
            ready.navigation.unwrap().wraps
        ),
        (0, 0)
    );
    assert!(ready.navigation.unwrap().last_seek.is_none());
    assert_eq!(ready.transport, TransportState::Stopped);
    app.shutdown_audio().unwrap();
    app.set_loop_settings(LoopSettings::new(true, 0, 384).unwrap())
        .unwrap();
    let before = app.project_status().document;
    assert!(
        app.project_set_playback_mode(PlaybackMode::Arrangement)
            .is_err()
    );
    assert_eq!(app.project_status().document, before);
    let settings = LoopSettings::new(false, 24, 96).unwrap();
    app.set_loop_settings(settings).unwrap();
    let installed = app.initialize_manual_piano_roll(config).unwrap();
    assert_eq!(
        installed.engine.unwrap().navigation.unwrap().settings,
        settings
    );
    app.shutdown_audio().unwrap();
}
#[test]
fn full_song_export_ignores_audition_loop_and_preserves_live_cursor() {
    let app = seed();
    let config = EngineConfig::new(8000, 2).unwrap();
    app.initialize_manual_piano_roll(config).unwrap();
    app.transport_seek(48).unwrap();
    app.render_manual(127).unwrap();
    let before = app.get_engine_snapshot().unwrap().engine.unwrap();
    let project = app.project_status().document.into_project().unwrap();
    let mut expected = None;
    for looped in [false, true] {
        let mut p = project.clone();
        p.set_loop_settings(LoopSettings::new(looped, 0, 96).unwrap());
        for block in [1, 127, 4096] {
            let mut pcm = Vec::new();
            let report = BeatRender::from_project(
                &p,
                None,
                BeatRenderOptions {
                    config,
                    bars: 1,
                    block_size: block,
                    tail: TailPolicy::Finish,
                },
            )
            .unwrap()
            .render(|samples| {
                pcm.extend_from_slice(samples);
                Ok(())
            })
            .unwrap();
            assert_eq!(report.musical_frames, 16000);
            assert_eq!(report.tail_frames, 40);
            if let Some(ref old) = expected {
                assert_eq!(old, &pcm);
            } else {
                expected = Some(pcm);
            }
        }
    }
    assert_eq!(app.get_engine_snapshot().unwrap().engine.unwrap(), before);
    app.shutdown_audio().unwrap();
}
