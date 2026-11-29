#[path = "../../crates/daw-app/tests/support/sample_files.rs"]
mod sample_files;
use daw_app::{
    Application, Backend, EngineConfig, PianoRoll, PlaybackMode,
    recording::{CaptureOptions, LiveMidiEvent, PerformanceOpen},
};
use rust_daw_desktop_lib::ipc::{self, state::DesktopState};
use serde_json::{Value, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{INVOKE_KEY, get_ipc_response, mock_builder},
    webview::InvokeRequest,
};
#[test]
fn recording_ipc_preserves_receipts_atomic_takes_and_explicit_captured_sample_flow() {
    let files = sample_files::SampleFiles::new();
    let existing = files.write("keep.wav", b"existing bytes");
    let mut application = Application::new().unwrap();
    application
        .project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    let mut piano = PianoRoll::default();
    piano.set_bars(1).unwrap();
    application.set_piano_roll(piano).unwrap();
    application
        .open_midi_monitor(PerformanceOpen {
            backend: Backend::Manual,
            input_id: None,
            output_id: None,
            config: EngineConfig::new(8000, 2).unwrap(),
            tempo: application.get_project_summary().tempo,
            mixer: application.get_mixer_settings(),
            row: 1,
            channel: None,
        })
        .unwrap();
    let state = Arc::new(DesktopState::with_application(application));
    let app = ipc::configure(mock_builder(), state.clone())
        .build(tauri::generate_context!())
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |name: &str, body: Value| {
        get_ipc_response(
            &window,
            InvokeRequest {
                cmd: name.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(|r| r.deserialize::<Value>().unwrap())
    };
    let before = invoke("get_project_document", json!({})).unwrap();
    for request in [
        json!({"countInBars":5}),
        json!({"countInBars":0,"extra":true}),
        json!({"countInBars":"0"}),
    ] {
        assert!(invoke("midi_take_start", json!({"request":request})).is_err());
    }
    let accepted = invoke("midi_take_start", json!({"request":{"countInBars":0}})).unwrap();
    let id = accepted["commandId"].as_str().unwrap();
    assert!(invoke("midi_take_discard", json!({})).is_err());
    state
        .access(|a| {
            a.inject_manual_midi(LiveMidiEvent {
                frame: 0,
                row: 0,
                channel: 0,
                pitch: 60,
                velocity: 100,
            })?;
            a.inject_manual_midi(LiveMidiEvent {
                frame: 4000,
                row: 0,
                channel: 0,
                pitch: 60,
                velocity: 0,
            })?;
            for _ in 0..4 {
                a.render_manual(4000)?;
            }
            Ok(())
        })
        .unwrap();
    let s = invoke("get_recording_status", json!({})).unwrap();
    assert_eq!(s["pendingTakeId"], id);
    assert_eq!(s["midi"]["row"], 1);
    assert_eq!(s["midi"]["take"]["state"], "ready");
    assert_eq!(
        s["midi"]["take"]["notes"][0],
        json!({"pitch":60,"velocity":100,"start":0,"length":96})
    );
    assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    assert_eq!(
        invoke(
            "midi_take_apply",
            json!({"request":{"takeId":id,"quantizeTicks":0}})
        )
        .unwrap_err()["code"],
        "busy"
    );
    invoke("shutdown_audio", json!({})).unwrap();
    for request in [
        json!({"takeId":format!("0{id}"),"quantizeTicks":0}),
        json!({"takeId":id,"quantizeTicks":7}),
        json!({"takeId":id,"quantizeTicks":0,"replaceAll":true}),
        json!({"takeId":9007199254740993_u64,"quantizeTicks":0}),
    ] {
        assert!(invoke("midi_take_apply", json!({"request":request})).is_err());
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    }
    let applied = invoke(
        "midi_take_apply",
        json!({"request":{"takeId":id,"quantizeTicks":0}}),
    )
    .unwrap();
    assert_eq!(applied["pianoRoll"]["rows"][1][0]["pitch"], 60);
    assert_eq!(
        invoke("get_recording_status", json!({})).unwrap()["pendingTakeId"],
        Value::Null
    );
    let path = files.0.join("input.wav");
    assert!(invoke("audio_capture_start",json!({"request":{"inputId":"missing","path":existing,"sampleRate":7999,"channels":1,"seconds":1}})).is_err());
    for request in [
        json!({"inputId":"missing","path":path,"sampleRate":8000,"channels":1,"seconds":0}),
        json!({"inputId":"missing","path":path,"sampleRate":7999,"channels":1,"seconds":1}),
        json!({"inputId":"missing","path":path,"sampleRate":8000,"channels":1,"seconds":1,"overwrite":true}),
    ] {
        assert!(invoke("audio_capture_start", json!({"request":request})).is_err());
        assert!(!path.exists());
    }
    let mut feeder = state
        .access(|a| {
            a.start_manual_audio_capture(CaptureOptions {
                backend: Backend::Manual,
                device_id: None,
                path: path.clone(),
                sample_rate: 8000,
                channels: 1,
                max_frames: 256,
            })
        })
        .unwrap();
    feeder.push(&[0.25; 256]);
    let end = Instant::now() + Duration::from_secs(3);
    loop {
        let s = invoke("get_recording_status", json!({})).unwrap();
        if s["audio"]["state"] == "ready" {
            assert_eq!(s["audio"]["frames"], "256");
            break;
        }
        assert!(Instant::now() < end);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(invoke("audio_capture_prepare", json!({"request":{"slot":16}})).is_err());
    let p = invoke("audio_capture_prepare", json!({"request":{"slot":3}})).unwrap();
    assert!(p["preparationId"].is_string());
    assert!(invoke("get_project_document", json!({})).unwrap()["assets"][3].is_string());
    state.close();
    assert!(path.exists());
    assert_eq!(std::fs::read(existing).unwrap(), b"existing bytes");
}
