#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, Automation, AutomationPoint, Curve, EngineConfig, PianoNote, PianoRoll,
    PlaybackMode,
    project_file::{ProjectDocument, decode_project, read_project_with_version},
    project_render::{BeatRender, BeatRenderOptions, TailPolicy},
};
fn automation() -> Automation {
    let mut a = Automation::default();
    a.set_enabled(true);
    for (lane, left, right) in [(0, 1.0, 0.0), (1, -1.0, 1.0)] {
        a.set_point(
            lane,
            31,
            AutomationPoint::new(0, left, Curve::Linear).unwrap(),
        )
        .unwrap();
        a.set_point(
            lane,
            0,
            AutomationPoint::new(384, right, Curve::Hold).unwrap(),
        )
        .unwrap();
    }
    a
}
#[test]
fn v6_roundtrip_and_v4_migration_are_strict_atomic_and_independent() {
    let files = sample_files::SampleFiles::new();
    let mut app = Application::new().unwrap();
    app.set_automation(automation()).unwrap();
    let path = files.0.join("song.json");
    app.save_project(&path, false).unwrap();
    let (project, _, v) = read_project_with_version(&path).unwrap();
    assert_eq!(v, 6);
    assert_eq!(project.automation(), &automation());
    assert!(!app.project_status().dirty);
    let mut old = serde_json::to_value(ProjectDocument::from_project(&project)).unwrap();
    old["version"] = 4.into();
    old.as_object_mut().unwrap().remove("automation");
    old.as_object_mut().unwrap().remove("loop_settings");
    let migrated = decode_project(&serde_json::to_vec(&old).unwrap()).unwrap();
    assert_eq!(migrated.piano_roll(), project.piano_roll());
    assert_eq!(migrated.automation(), &Automation::default());
    old["automation"] = serde_json::json!({});
    assert!(decode_project(&serde_json::to_vec(&old).unwrap()).is_err());
    let before = app.project_status().document;
    for pointer in ["/automation/lanes/0/31/value", "/automation/lanes/0/0/tick"] {
        let mut invalid = serde_json::to_value(&before).unwrap();
        *invalid.pointer_mut(pointer).unwrap() = if pointer.ends_with("value") {
            (-0.25).into()
        } else {
            0.into()
        };
        let p = files.write("bad.json", &serde_json::to_vec(&invalid).unwrap());
        assert!(app.open_project(&p).is_err());
        assert_eq!(app.project_status().document, before);
    }
    let encoded = serde_json::to_string(&before).unwrap();
    let duplicate = encoded.replacen("\"tick\":0", "\"tick\":0,\"tick\":0", 1);
    assert!(decode_project(duplicate.as_bytes()).is_err());
}
#[test]
fn project_sessions_install_curves_and_export_without_touching_live_state() {
    let mut app = Application::new().unwrap();
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    p.set_note(0, 0, PianoNote::new(69, 127, 0, 384).unwrap())
        .unwrap();
    app.set_piano_roll(p).unwrap();
    app.set_automation(automation()).unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    let config = EngineConfig::new(8000, 2).unwrap();
    let ready = app.initialize_manual_piano_roll(config).unwrap();
    assert!(ready.engine.unwrap().automation.is_some());
    app.transport_play().unwrap();
    app.render_manual(127).unwrap();
    let observed = app.get_engine_snapshot().unwrap().engine.unwrap();
    assert!(observed.automation.unwrap().phase_numerator > 0);
    assert_eq!(
        app.set_automation(Automation::default()).unwrap_err().code,
        daw_app::ErrorCode::Busy
    );
    let mut baseline = None;
    for block_size in [1, 127, 4096] {
        let mut pcm = Vec::new();
        let r = app
            .project_render(BeatRenderOptions {
                config,
                bars: 1,
                block_size,
                tail: TailPolicy::Finish,
            })
            .unwrap()
            .render(|s| {
                pcm.extend_from_slice(s);
                Ok(())
            })
            .unwrap();
        assert_eq!(r.tail_frames, 40);
        assert!(pcm[16000 * 2..].iter().all(|s| *s == 0.0));
        if let Some(expected) = &baseline {
            assert_eq!(expected, &pcm);
        } else {
            baseline = Some(pcm);
        }
    }
    assert_eq!(app.get_engine_snapshot().unwrap().engine.unwrap(), observed);
    app.shutdown_audio().unwrap();
    app.set_automation(Automation::default()).unwrap();
}
#[test]
fn pattern_project_initialization_applies_automation_without_changing_existing_source_semantics() {
    let mut app = Application::new().unwrap();
    app.set_automation(automation()).unwrap();
    let config = EngineConfig::new(8000, 1).unwrap();
    let id = app
        .prepare_samples(config, vec![])
        .unwrap()
        .preparation_id
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
    while app.sample_preparation().state == daw_app::sampler_session::PreparationState::Loading {
        assert!(std::time::Instant::now() < deadline);
        std::thread::yield_now();
    }
    let ready = app.initialize_manual_project_sampler(id).unwrap();
    assert!(ready.sequencer.is_some());
    assert!(ready.engine.unwrap().automation.is_some());
    app.transport_play().unwrap();
    app.render_manual(127).unwrap();
    assert!(
        app.get_engine_snapshot()
            .unwrap()
            .engine
            .unwrap()
            .automation
            .unwrap()
            .phase_numerator
            > 0
    );
    let project = daw_domain::Project::default();
    let render = BeatRender::from_project(
        &project,
        None,
        BeatRenderOptions {
            config,
            bars: 1,
            block_size: 127,
            tail: TailPolicy::Finish,
        },
    )
    .unwrap();
    let r = render
        .render(|s| {
            assert!(s.iter().all(|v| *v == 0.0));
            Ok(())
        })
        .unwrap();
    assert_eq!(r.counters.started, 0);
}
