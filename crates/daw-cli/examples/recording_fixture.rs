//! Device-free acceptance fixture through the same input queues and use cases.
use daw_app::{
    Application, Backend, EngineConfig, LoopSettings, PianoNote, PianoRoll, PlaybackMode,
    recording::{CaptureOptions, CaptureState, LiveMidiEvent, PerformanceOpen},
    sampler_session::PreparationState,
};
use std::{
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};
fn main() -> std::result::Result<(), Box<dyn Error>> {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("Usage: recording_fixture NEW_DIRECTORY")?,
    );
    std::fs::create_dir(&root)?;
    let mut app = Application::new()?;
    app.project_set_playback_mode(PlaybackMode::PianoRoll)?;
    let mut piano = PianoRoll::default();
    piano.set_bars(1)?;
    piano.set_note(0, 63, PianoNote::new(64, 80, 0, 96)?)?;
    piano.set_note(2, 63, PianoNote::new(70, 90, 0, 48)?)?;
    app.set_piano_roll(piano)?;
    app.set_loop_settings(LoopSettings::new(true, 96, 192)?)?;
    app.save_project(&root.join("before.json"), false)?;
    let before = app.project_status();
    app.open_midi_monitor(PerformanceOpen {
        backend: Backend::Manual,
        input_id: None,
        output_id: None,
        config: EngineConfig::new(8000, 2)?,
        tempo: app.get_project_summary().tempo,
        mixer: app.get_mixer_settings(),
        row: 2,
        channel: None,
    })?;
    let id = app.start_midi_take(1)?.command_id;
    for (frame, pitch, velocity) in [
        (16000, 60, 100),
        (20000, 60, 0),
        (22000, 64, 80),
        (24000, 64, 0),
        (28000, 67, 90),
    ] {
        app.inject_manual_midi(LiveMidiEvent {
            frame,
            row: 0,
            channel: 0,
            pitch,
            velocity,
        })?;
    }
    for _ in 0..8 {
        app.render_manual(4000)?;
    }
    let take = app.recording_status()?.midi.snapshot;
    assert_eq!(take.state, daw_app::recording::TakeState::Ready);
    assert_eq!(take.closed_held, 1);
    assert_eq!(app.project_status(), before);
    app.shutdown_audio()?;
    app.apply_midi_take(id, 0)?;
    app.save_project(&root.join("recorded.json"), false)?;
    app.export_midi(&root.join("recorded.mid"), false)?;
    let captured = root.join("captured.wav");
    let mut input = app.start_manual_audio_capture(CaptureOptions {
        backend: Backend::Manual,
        device_id: None,
        path: captured.clone(),
        sample_rate: 8000,
        channels: 2,
        max_frames: 2048,
    })?;
    let samples: Vec<_> = (0..2048)
        .flat_map(|i| {
            let time = f64::from(i) / 8000.0;
            [
                (0.25 * (time * 440.0 * std::f64::consts::TAU).sin()) as f32,
                (0.125 * (time * 330.0 * std::f64::consts::TAU).sin()) as f32,
            ]
        })
        .collect();
    for chunk in samples.chunks(254) {
        input.push(chunk);
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    let capture = loop {
        let s = app.recording_status()?.audio;
        if s.state != CaptureState::Recording {
            assert_eq!(s.state, CaptureState::Ready);
            break s;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(capture.frames, 2048);
    let decoded = hound::WavReader::open(&captured)?
        .samples::<f32>()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    assert_eq!(decoded, samples);
    let prepared = app.prepare_captured_sample(3)?;
    let preparation = prepared.preparation_id.unwrap();
    loop {
        let s = app.sample_preparation();
        if s.state == PreparationState::Ready {
            break;
        }
        assert_ne!(s.state, PreparationState::Error);
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(app.prepared_sample_info(preparation, 3)?.frames, 2048);
    app.cancel_sample_preparation(preparation)?;
    app.save_project(&root.join("recorded-with-capture.json"), false)?;
    let report = serde_json::json!({"backend":"manual deterministic fixture; no physical MIDI or microphone", "takeId":id.to_string(),"row":take.row,"countInBars":take.count_in_bars,"closedHeld":take.closed_held,"notes":take.notes.iter().flatten().map(|n|serde_json::json!({"pitch":n.pitch,"velocity":n.velocity,"start":n.start,"length":n.length})).collect::<Vec<_>>(),"capture":{"frames":capture.frames.to_string(),"sampleRate":capture.sample_rate,"channels":capture.channels,"peak":capture.peak,"droppedSamples":capture.dropped_samples.to_string()},"portableProject":root.join("recorded-with-capture.json").display().to_string()});
    std::fs::write(
        root.join("verification.json"),
        serde_json::to_string_pretty(&report)? + "\n",
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
