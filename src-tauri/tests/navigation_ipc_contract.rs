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
fn navigation_ipc_v5_migration_v6_save_observed_commands_and_single_pass_export() {
    let files = sample_files::SampleFiles::new();
    let input = files.write(
        "v5.json",
        include_bytes!("../../docs/examples/automation-piano.json"),
    );
    let original = std::fs::read(&input).unwrap();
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
    assert_eq!(opened["loopSettings"]["enabled"], false);
    assert_eq!(std::fs::read(&input).unwrap(), original);
    let settings = json!({"enabled":true,"startTick":0,"endTick":96});
    let selected = invoke("navigation_edit", json!({"request":settings})).unwrap();
    assert_eq!(selected["loopSettings"], settings);
    for request in [
        json!({"enabled":true,"startTick":96,"endTick":96}),
        json!({"enabled":true,"startTick":0,"endTick":769}),
        json!({"enabled":true,"startTick":0,"endTick":96,"extra":0}),
    ] {
        assert!(invoke("navigation_edit", json!({"request":request})).is_err());
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), selected);
    }
    let path = files.0.join("loop-v6.json");
    invoke(
        "save_project",
        json!({"path":path,"overwrite":false,"title":"Ensayo"}),
    )
    .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["version"],
        6
    );
    let moved = files.write("moved loop.json", &bytes);
    invoke("open_project", json!({"path":moved})).unwrap();
    state
        .access(|a| a.initialize_manual_piano_roll(daw_app::EngineConfig::new(8000, 2).unwrap()))
        .unwrap();
    let seek = invoke("transport_seek", json!({"request":{"tick":24}})).unwrap();
    let before = invoke("get_engine_snapshot", json!({})).unwrap();
    assert!(before["engine"]["navigation"]["lastSeek"].is_null());
    state.access(|a| a.render_manual(127)).unwrap();
    let applied = invoke("get_engine_snapshot", json!({})).unwrap();
    assert_eq!(
        applied["engine"]["navigation"]["lastSeek"]["commandId"],
        seek["commandId"]
    );
    assert_eq!(applied["engine"]["navigation"]["wholeTicks"], 24);
    assert_eq!(applied["engine"]["transport"], "stopped");
    assert!(applied["engine"]["navigation"]["phaseDenominator"].is_string());
    invoke("transport_play", json!({})).unwrap();
    let rejected = invoke("transport_seek", json!({"request":{"tick":0}})).unwrap();
    state.access(|a| a.render_manual(127)).unwrap();
    let busy = invoke("get_engine_snapshot", json!({})).unwrap();
    assert_eq!(
        busy["engine"]["navigation"]["lastSeek"]["commandId"],
        rejected["commandId"]
    );
    assert_eq!(
        busy["engine"]["navigation"]["lastSeek"]["error"],
        "transportBusy"
    );
    for _ in 0..4 {
        state.access(|a| a.render_manual(1000)).unwrap();
    }
    let looping = invoke("get_engine_snapshot", json!({})).unwrap();
    assert!(
        looping["engine"]["navigation"]["wraps"]
            .as_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert_eq!(
        invoke("navigation_edit", json!({"request":settings})).unwrap_err()["code"],
        "busy"
    );
    assert!(invoke("transport_seek", json!({"request":{"tick":769}})).is_err());
    assert!(invoke("transport_seek", json!({"request":{"tick":0,"extra":1}})).is_err());
    let mut old = None;
    for block in [127, 4096] {
        let output = files.0.join(format!("song-{block}.wav"));
        invoke("export_project_beat",json!({"request":{"outputPath":output,"sampleRate":8000,"channels":2,"bars":1,"blockSize":block,"tail":"finish"}})).unwrap();
        let bytes = std::fs::read(output).unwrap();
        if let Some(ref expected) = old {
            assert_eq!(expected, &bytes);
        } else {
            old = Some(bytes);
        }
    }
    assert_eq!(invoke("get_engine_snapshot", json!({})).unwrap(), looping);
    invoke("shutdown_audio", json!({})).unwrap();
}
