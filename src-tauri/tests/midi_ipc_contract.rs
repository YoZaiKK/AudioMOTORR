#[path = "../../crates/daw-app/tests/support/midi_files.rs"]
mod midi_files;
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
fn midi_ipc_preview_strict_receipts_atomic_rejection_busy_and_v6_import() {
    let files = sample_files::SampleFiles::new();
    let source = files.write("notes.mid", &midi_files::demo());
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
    let before = invoke("get_project_document", json!({})).unwrap();
    let p = invoke("midi_preview", json!({"path":source})).unwrap();
    assert!(p["id"].is_string());
    assert_eq!(p["parts"].as_array().unwrap().len(), 4);
    for request in [
        json!({"previewId":p["id"],"parts":[0,0],"allowLossy":false}),
        json!({"previewId":"01","parts":[0],"allowLossy":false}),
        json!({"previewId":p["id"],"parts":[0],"allowLossy":false,"extra":true}),
    ] {
        assert!(invoke("midi_import", json!({"request":request})).is_err());
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    }
    state
        .access(|app| app.initialize_manual(daw_app::EngineConfig::new(8000, 2).unwrap()))
        .unwrap();
    assert_eq!(
        invoke(
            "midi_import",
            json!({"request":{"previewId":p["id"],"parts":[3,0],"allowLossy":false}})
        )
        .unwrap_err()["code"],
        "busy"
    );
    state.access(|app| app.shutdown_audio()).unwrap();
    let imported = invoke(
        "midi_import",
        json!({"request":{"previewId":p["id"],"parts":[3,0],"allowLossy":false}}),
    )
    .unwrap();
    assert_eq!(imported["dirty"], true);
    assert_eq!(imported["pianoRoll"]["rows"][0][0]["pitch"], 69);
    assert_eq!(imported["launcher"]["mode"], "pianoRoll");
    assert_eq!(imported["loopSettings"]["enabled"], false);
    assert!(
        invoke(
            "midi_import",
            json!({"request":{"previewId":p["id"],"parts":[0],"allowLossy":false}})
        )
        .is_err()
    );
    let output = files.0.join("imported.json");
    invoke(
        "save_project",
        json!({"path":output,"overwrite":false,"title":"MIDI imported"}),
    )
    .unwrap();
    let bytes = std::fs::read(output).unwrap();
    let document: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(document["version"], 6);
}
