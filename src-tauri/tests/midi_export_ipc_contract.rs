#[path = "../../crates/daw-app/tests/support/sample_files.rs"]
mod sample_files;
use daw_app::{Application, EngineConfig, PianoNote, PianoRoll, PlaybackMode};
use rust_daw_desktop_lib::ipc::{self, state::DesktopState};
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{INVOKE_KEY, get_ipc_response, mock_builder},
    webview::InvokeRequest,
};
#[test]
fn midi_export_ipc_checks_strict_requests_rounding_live_session_and_unchanged_document() {
    let files = sample_files::SampleFiles::new();
    let mut application = Application::new().unwrap();
    application
        .project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    application.project_set_tempo(127.25).unwrap();
    let mut piano = PianoRoll::default();
    piano
        .set_note(3, 63, PianoNote::new(84, 127, 1, 383).unwrap())
        .unwrap();
    application.set_piano_roll(piano).unwrap();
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
    let p = invoke("midi_export_preview", json!({})).unwrap();
    assert_eq!(p["tempoRounded"], true);
    assert_eq!(p["notes"], 1);
    assert_eq!(p["durationTicks"], 1536);
    let output = files.0.join("song.mid");
    for request in [
        json!({"path":output,"allowTempoRounding":false}),
        json!({"path":output,"allowTempoRounding":true,"extra":true}),
        json!({"path":output}),
        json!({"path":output,"allowTempoRounding":"true"}),
    ] {
        assert!(invoke("midi_export", json!({"request":request})).is_err());
        assert!(!output.exists());
    }
    // Preview is advisory; backend rechecks the current composition on every write.
    state
        .access(|app| {
            let mut piano = app.get_piano_roll();
            piano
                .set_note(3, 0, PianoNote::new(84, 100, 1, 96).unwrap())
                .unwrap();
            app.set_piano_roll(piano)
        })
        .unwrap();
    assert_eq!(
        invoke(
            "midi_export",
            json!({"request":{"path":output,"allowTempoRounding":true}})
        )
        .unwrap_err()["code"],
        "invalidArgument"
    );
    assert!(!output.exists());
    state
        .access(|app| {
            app.set_piano_roll(piano)?;
            app.initialize_manual_piano_roll(EngineConfig::new(8000, 2).unwrap())?;
            app.transport_play()?;
            app.render_manual(256)?;
            Ok(())
        })
        .unwrap();
    let audio = invoke("get_engine_snapshot", json!({})).unwrap();
    let r = invoke(
        "midi_export",
        json!({"request":{"path":output,"allowTempoRounding":true}}),
    )
    .unwrap();
    assert_eq!(r["preview"], p);
    assert_eq!(r["bytes"], std::fs::metadata(&output).unwrap().len());
    assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    assert_eq!(
        invoke("get_engine_snapshot", json!({})).unwrap()["engine"],
        audio["engine"]
    );
    let bytes = std::fs::read(&output).unwrap();
    assert!(
        invoke(
            "midi_export",
            json!({"request":{"path":output,"allowTempoRounding":true}})
        )
        .is_err()
    );
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    let existing = files.write("keep.mid", b"keep me");
    assert!(
        invoke(
            "midi_export",
            json!({"request":{"path":existing,"allowTempoRounding":true}})
        )
        .is_err()
    );
    assert_eq!(std::fs::read(existing).unwrap(), b"keep me");
    state.close();
}
