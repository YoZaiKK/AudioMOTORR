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
fn automation_ipc_v4_migration_v5_portability_live_gates_and_exports() {
    let files = sample_files::SampleFiles::new();
    let input = files.write(
        "piano-v4.json",
        include_bytes!("../../docs/examples/piano-roll.json"),
    );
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
    let opened = invoke("open_project", json!({"path":input})).unwrap();
    assert_eq!(opened["automation"]["enabled"], false);
    for (lane, left, right) in [(0, 1.0, 0.25), (1, -1.0, 1.0)] {
        for (id, tick, value) in [(31, 0, left), (0, 768, right)] {
            invoke("automation_edit",json!({"request":{"edit":"set","lane":lane,"id":id,"point":{"tick":tick,"value":value,"curve":"linear"}}})).unwrap();
        }
    }
    invoke(
        "automation_edit",
        json!({"request":{"edit":"enabled","enabled":true}}),
    )
    .unwrap();
    let before = invoke("get_project_document", json!({})).unwrap();
    for request in [
        json!({"edit":"set","lane":8,"id":0,"point":{"tick":0,"value":1,"curve":"linear"}}),
        json!({"edit":"set","lane":0,"id":32,"point":{"tick":1,"value":1,"curve":"linear"}}),
        json!({"edit":"set","lane":0,"id":1,"point":{"tick":0,"value":1,"curve":"linear"}}),
        json!({"edit":"set","lane":0,"id":1,"point":{"tick":1,"value":-0.1,"curve":"linear"}}),
    ] {
        assert_eq!(
            invoke("automation_edit", json!({"request":request})).unwrap_err()["code"],
            "invalidArgument"
        );
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    }
    assert!(
        invoke(
            "automation_edit",
            json!({"request":{"edit":"enabled","enabled":true,"extra":1}})
        )
        .is_err()
    );
    let path = files.0.join("automated.json");
    invoke(
        "save_project",
        json!({"path":path,"overwrite":false,"title":"Curvas portables"}),
    )
    .unwrap();
    let disk: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(disk["version"], 6);
    let relocated = files.write("moved automation.json", &std::fs::read(&path).unwrap());
    invoke("open_project", json!({"path":relocated})).unwrap();
    state
        .access(|app| {
            app.initialize_manual_piano_roll(daw_app::EngineConfig::new(8000, 2).unwrap())
        })
        .unwrap();
    invoke("transport_play", json!({})).unwrap();
    state.access(|app| app.render_manual(127)).unwrap();
    let observed = invoke("get_engine_snapshot", json!({})).unwrap();
    assert!(observed["engine"]["automation"]["phaseDenominator"].is_string());
    assert!(
        observed["engine"]["automation"]["wholeTicks"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(
        invoke(
            "automation_edit",
            json!({"request":{"edit":"enabled","enabled":false}})
        )
        .unwrap_err()["code"],
        "busy"
    );
    let mut baseline = None;
    for block in [1, 127, 4096] {
        let output = files.0.join(format!("auto-{block}.wav"));
        invoke("export_project_beat",json!({"request":{"outputPath":output,"sampleRate":8000,"channels":2,"bars":1,"blockSize":block,"tail":"finish"}})).unwrap();
        let bytes = std::fs::read(output).unwrap();
        if let Some(expected) = &baseline {
            assert_eq!(expected, &bytes);
        } else {
            baseline = Some(bytes);
        }
    }
    assert_eq!(
        invoke("get_engine_snapshot", json!({})).unwrap()["engine"],
        observed["engine"]
    );
    invoke("shutdown_audio", json!({})).unwrap();
    assert_eq!(
        invoke("get_project_document", json!({})).unwrap()["automation"],
        before["automation"]
    );
    state.close();
}
