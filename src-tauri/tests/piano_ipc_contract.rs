#[path = "../../crates/daw-app/tests/support/sample_files.rs"]
mod sample_files;
use rust_daw_desktop_lib::ipc::{self, state::DesktopState};
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::{
    ipc::{CallbackFn, InvokeBody},
    test::{INVOKE_KEY, get_ipc_response, mock_builder},
    webview::InvokeRequest,
};

#[test]
fn piano_ipc_edit_save_relocate_session_observation_and_independent_export() {
    let files = sample_files::SampleFiles::new();
    let state = Arc::new(DesktopState::new().unwrap());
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
    invoke("project_set_playback_mode", json!({"mode":"pianoRoll"})).unwrap();
    invoke("project_set_tempo", json!({"bpm":300})).unwrap();
    invoke("piano_edit", json!({"request":{"edit":"bars","bars":1}})).unwrap();
    for row in 0..4 {
        invoke("piano_edit",json!({"request":{"edit":"set","row":row,"id":63,"note":{"pitch":60+row*4,"velocity":100,"start":row*24,"length":384-row*24}}})).unwrap();
    }
    let before = invoke("get_project_document", json!({})).unwrap();
    for request in [
        json!({"edit":"set","row":4,"id":0,"note":{"pitch":60,"velocity":100,"start":0,"length":96}}),
        json!({"edit":"set","row":0,"id":64,"note":{"pitch":60,"velocity":100,"start":0,"length":96}}),
        json!({"edit":"set","row":0,"id":0,"note":{"pitch":85,"velocity":100,"start":0,"length":96}}),
        json!({"edit":"bars","bars":0}),
    ] {
        assert_eq!(
            invoke("piano_edit", json!({"request":request})).unwrap_err()["code"],
            "invalidArgument"
        );
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    }
    assert!(
        invoke(
            "piano_edit",
            json!({"request":{"edit":"remove","row":0,"id":0,"extra":true}})
        )
        .is_err()
    );
    let path = files.0.join("song.json");
    invoke(
        "save_project",
        json!({"path":path,"overwrite":false,"title":"Piano portable"}),
    )
    .unwrap();
    let disk: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(disk["version"], 5);
    let moved = files.write("moved song.json", &std::fs::read(path).unwrap());
    invoke("open_project", json!({"path":moved})).unwrap();
    let config = daw_app::EngineConfig::new(8000, 2).unwrap();
    state
        .access(|app| app.initialize_manual_piano_roll(config))
        .unwrap();
    invoke("transport_play", json!({})).unwrap();
    state.access(|app| app.render_manual(4096)).unwrap();
    state.access(|app| app.render_manual(2904)).unwrap();
    let observed = invoke("get_engine_snapshot", json!({})).unwrap();
    assert_eq!(observed["engine"]["pianoRoll"]["completed"], true);
    assert_eq!(observed["engine"]["pianoRoll"]["started"], "4");
    assert_eq!(
        invoke(
            "piano_edit",
            json!({"request":{"edit":"remove","row":0,"id":63}})
        )
        .unwrap_err()["code"],
        "busy"
    );
    let mut baseline = None;
    for block in [1, 127, 4096] {
        let output = files.0.join(format!("piano-{block}.wav"));
        let report=invoke("export_project_beat",json!({"request":{"outputPath":output,"sampleRate":8000,"channels":2,"bars":1,"blockSize":block,"tail":"finish"}})).unwrap();
        assert_eq!(report["musicalFrames"], "6400");
        assert_eq!(report["tailFrames"], "40");
        let bytes = std::fs::read(output).unwrap();
        if let Some(expected) = &baseline {
            assert_eq!(expected, &bytes);
        } else {
            baseline = Some(bytes);
        }
    }
    assert_eq!(
        invoke("get_engine_snapshot", json!({})).unwrap()["engine"]["pianoRoll"],
        observed["engine"]["pianoRoll"]
    );
    invoke("shutdown_audio", json!({})).unwrap();
    assert_eq!(
        invoke("get_engine_snapshot", json!({})).unwrap()["engine"],
        Value::Null
    );
    let doc = invoke("get_project_document", json!({})).unwrap();
    assert_eq!(doc["pianoRoll"]["rows"], before["pianoRoll"]["rows"]);
    state.close();
}
