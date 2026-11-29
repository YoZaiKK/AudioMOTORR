#[path = "support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, Backend, EngineConfig, LoopSettings, PianoNote, PianoRoll, PlaybackMode,
    midi::{MidiImportOptions, build_piano, export::encode_midi, parse_midi},
    recording::*,
};
use std::time::{Duration, Instant};
fn app() -> Application {
    let mut app = Application::new().unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    let mut piano = PianoRoll::default();
    piano.set_bars(1).unwrap();
    piano
        .set_note(0, 63, PianoNote::new(64, 80, 0, 96).unwrap())
        .unwrap();
    piano
        .set_note(2, 63, PianoNote::new(70, 90, 0, 48).unwrap())
        .unwrap();
    app.set_piano_roll(piano).unwrap();
    app.set_loop_settings(LoopSettings::new(true, 96, 192).unwrap())
        .unwrap();
    app
}
fn open(app: &Application) {
    app.open_midi_monitor(PerformanceOpen {
        backend: Backend::Manual,
        input_id: None,
        output_id: None,
        config: EngineConfig::new(8000, 2).unwrap(),
        tempo: app.get_project_summary().tempo,
        mixer: app.get_mixer_settings(),
        row: 2,
        channel: None,
    })
    .unwrap();
}
fn event(app: &Application, frame: u64, velocity: u8) {
    app.inject_manual_midi(LiveMidiEvent {
        frame,
        row: 0,
        channel: 0,
        pitch: 60,
        velocity,
    })
    .unwrap();
}
fn complete(app: &Application) {
    for _ in 0..4 {
        app.render_manual(4000).unwrap();
    }
}
#[test]
fn midi_take_is_reviewed_atomic_single_use_and_preserves_other_document_content() {
    let files = sample_files::SampleFiles::new();
    let mut app = app();
    app.save_project(&files.0.join("before.json"), false)
        .unwrap();
    let before = app.project_status();
    open(&app);
    let id = app.start_midi_take(0).unwrap().command_id;
    event(&app, 100, 100);
    event(&app, 1500, 0);
    complete(&app);
    assert_eq!(app.project_status(), before);
    assert!(app.apply_midi_take(id, 0).is_err());
    app.shutdown_audio().unwrap();
    assert!(app.apply_midi_take(id + 1, 0).is_err());
    assert!(app.apply_midi_take(id, 7).is_err());
    assert_eq!(app.project_status(), before);
    let applied = app.apply_midi_take(id, 24).unwrap();
    assert!(applied.dirty);
    assert_eq!(
        app.get_piano_roll().note(2, 0).unwrap(),
        Some(PianoNote::new(60, 100, 0, 48).unwrap())
    );
    assert!(app.get_piano_roll().note(2, 63).unwrap().is_none());
    assert_eq!(
        app.get_piano_roll().note(0, 63).unwrap(),
        Some(PianoNote::new(64, 80, 0, 96).unwrap())
    );
    assert_eq!(
        applied.document.loop_settings,
        before.document.loop_settings
    );
    assert_eq!(applied.document.automation, before.document.automation);
    assert_eq!(applied.document.mixer, before.document.mixer);
    assert!(app.apply_midi_take(id, 0).is_err());
    let saved = files.0.join("take.json");
    app.save_project(&saved, false).unwrap();
    let project = daw_app::project_file::decode_project(&std::fs::read(saved).unwrap()).unwrap();
    let (midi, _) = encode_midi(&project, false).unwrap();
    let p = parse_midi(&midi).unwrap();
    let piano = build_piano(
        &p,
        &MidiImportOptions {
            preview_id: p.id,
            parts: vec![0, 1, 2, 3],
            allow_lossy: false,
        },
    )
    .unwrap();
    assert_eq!(
        piano.note(2, 0).unwrap(),
        app.get_piano_roll().note(2, 0).unwrap()
    );
    assert_eq!(piano.bars(), 1);
}
#[test]
fn changed_project_failed_take_and_discard_never_overwrite_the_piano() {
    let mut app = app();
    open(&app);
    let id = app.start_midi_take(0).unwrap().command_id;
    event(&app, 0, 100);
    event(&app, 1000, 0);
    complete(&app);
    app.shutdown_audio().unwrap();
    app.project_set_tempo(100.0).unwrap();
    let changed = app.project_status();
    assert!(app.apply_midi_take(id, 0).is_err());
    assert_eq!(app.project_status(), changed);
    app.discard_midi_take().unwrap();
    assert!(app.apply_midi_take(id, 0).is_err());
    open(&app);
    app.start_midi_take(0).unwrap();
    assert!(app.discard_midi_take().is_err()); // Pending arm cannot be discarded before application.
    app.render_manual(1).unwrap();
    app.shutdown_audio().unwrap();
    assert_eq!(
        app.recording_status().unwrap().midi.snapshot.state,
        TakeState::Failed
    );
    assert_eq!(app.project_status(), changed);
}
#[test]
fn audio_take_can_be_prepared_as_sample_and_saved_portably_after_explicit_action() {
    let files = sample_files::SampleFiles::new();
    let path = files.0.join("capture.wav");
    let mut app = app();
    let before = app.project_status();
    let mut input = app
        .start_manual_audio_capture(CaptureOptions {
            backend: Backend::Manual,
            device_id: None,
            path: path.clone(),
            sample_rate: 8000,
            channels: 1,
            max_frames: 256,
        })
        .unwrap();
    input.push(&[0.25; 256]);
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let s = app.recording_status().unwrap();
        if s.audio.state != CaptureState::Recording {
            assert_eq!(s.audio.state, CaptureState::Ready);
            assert_eq!(s.audio.frames, 256);
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(app.project_status(), before);
    assert!(app.prepare_captured_sample(16).is_err());
    let p = app.prepare_captured_sample(3).unwrap();
    let id = p.preparation_id.unwrap();
    loop {
        let s = app.sample_preparation();
        if s.state == daw_app::sampler_session::PreparationState::Ready {
            break;
        }
        assert_ne!(s.state, daw_app::sampler_session::PreparationState::Error);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(app.prepared_sample_info(id, 3).unwrap().frames, 256);
    assert!(app.project_status().dirty);
    app.cancel_sample_preparation(id).unwrap();
    let project = files.0.join("portable.json");
    app.save_project(&project, false).unwrap();
    let moved = files.write("moved.json", &std::fs::read(project).unwrap());
    app.open_project(&moved).unwrap();
    assert!(!app.project_status().dirty);
    assert!(path.exists());
}
