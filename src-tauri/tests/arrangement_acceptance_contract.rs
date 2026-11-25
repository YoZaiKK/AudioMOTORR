#[path = "../../crates/daw-app/tests/support/sample_files.rs"]
mod sample_files;
#[path = "../../crates/daw-app/tests/support/wav_fixtures.rs"]
mod wav_fixtures;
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
fn arrangement_ipc_save_relocate_reopen_play_and_export_preserve_the_complete_document() {
    let files = sample_files::SampleFiles::new();
    let mut doc = daw_app::Application::new()
        .unwrap()
        .project_status()
        .document;
    doc.bpm = 300.0;
    for (row, slot) in [15, 7, 0, 3].into_iter().enumerate() {
        let mut wav = wav_fixtures::wav(3, 32, 2, &0.25_f32.to_le_bytes().repeat(137 * 2), false);
        wav[24..28].copy_from_slice(&800_u32.to_le_bytes());
        wav[28..32].copy_from_slice(&6400_u32.to_le_bytes());
        let name = format!("source-{row}.wav");
        files.write(&name, &wav);
        doc.assets[row] = Some(name);
        let mut steps = [false; 16];
        steps[0] = true;
        steps[15] = true;
        doc.launcher.clips[row][slot] = Some(daw_app::project_file::ClipDocument {
            steps,
            sample_slot: row as u8,
        });
    }
    let path = files.0.join("original.json");
    files.write("original.json", &serde_json::to_vec(&doc).unwrap());
    let state = Arc::new(DesktopState::new().unwrap());
    let app = ipc::configure(mock_builder(), Arc::clone(&state))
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
        .map(|v| v.deserialize::<Value>().unwrap())
    };
    invoke("open_project", json!({"path":path})).unwrap();
    for (row, clip) in [15, 7, 0, 3].into_iter().enumerate() {
        invoke("arrangement_edit",json!({"request":{"edit":"set","row":row,"slot":31,"region":{"clipSlot":clip,"startBar":row,"lengthBars":1}}})).unwrap();
    }
    let before = invoke("get_project_document", json!({})).unwrap();
    for request in [
        json!({"edit":"set","row":4,"slot":0,"region":{"clipSlot":15,"startBar":0,"lengthBars":1}}),
        json!({"edit":"set","row":0,"slot":0,"region":{"clipSlot":15,"startBar":0,"lengthBars":1}}),
        json!({"edit":"set","row":0,"slot":0,"region":{"clipSlot":14,"startBar":2,"lengthBars":1}}),
    ] {
        assert_eq!(
            invoke("arrangement_edit", json!({"request":request})).unwrap_err()["code"],
            "invalidArgument"
        );
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), before);
    }
    invoke("project_set_playback_mode", json!({"mode":"arrangement"})).unwrap();
    let saved = files.0.join("song.json");
    invoke(
        "save_project",
        json!({"path":saved,"overwrite":false,"title":"Arreglo integrado"}),
    )
    .unwrap();
    let read = daw_app::project_file::read_project(&saved).unwrap().0;
    assert_eq!(read.playback_mode(), daw_app::PlaybackMode::Arrangement);
    let moved = files.0.join("moved");
    std::fs::create_dir(&moved).unwrap();
    let relocated = moved.join("song.json");
    daw_app::project_file::save_project(&read, Some(&saved), &relocated, false).unwrap();
    invoke("open_project", json!({"path":relocated})).unwrap();
    let prepared = invoke(
        "prepare_project_samples",
        json!({"sampleRate":800,"channels":2}),
    )
    .unwrap();
    let id = prepared["preparationId"].as_str().unwrap().parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let state = invoke("get_sample_preparation", json!({})).unwrap();
        if state["state"] == "ready" {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    state
        .access(|app| app.initialize_manual_project_sampler(id))
        .unwrap();
    let initial = invoke("get_engine_snapshot", json!({})).unwrap();
    assert_eq!(initial["arrangement"]["durationSteps"], "64");
    assert_eq!(
        invoke(
            "arrangement_edit",
            json!({"request":{"edit":"remove","row":0,"slot":31}})
        )
        .unwrap_err()["code"],
        "busy"
    );
    invoke("transport_play", json!({})).unwrap();
    state.access(|app| app.render_manual(4096)).unwrap();
    let observed = invoke("get_engine_snapshot", json!({})).unwrap();
    assert_eq!(observed["arrangement"]["completed"], true);
    assert_eq!(observed["arrangement"]["wholeSteps"], "64");
    let document = invoke("get_project_document", json!({})).unwrap();
    let mut baseline = None;
    for block in [1, 127, 4096] {
        let output = files.0.join(format!("song-{block}.wav"));
        let result=invoke("export_project_beat",json!({"request":{"outputPath":output,"sampleRate":800,"channels":2,"bars":1,"blockSize":block,"tail":"finish"}})).unwrap();
        assert_eq!(result["musicalFrames"], "2560");
        let bytes = std::fs::read(&output).unwrap();
        let mut offset = 12;
        let mut pcm = Vec::new();
        while offset + 8 <= bytes.len() {
            let length =
                u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
            if &bytes[offset..offset + 4] == b"data" {
                pcm = bytes[offset + 8..offset + 8 + length]
                    .chunks_exact(4)
                    .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
                    .collect();
            }
            offset += 8 + length + length % 2;
        }
        assert!(pcm.iter().any(|v| *v != 0.0));
        if let Some(expected) = &baseline {
            assert_eq!(&pcm, expected);
        } else {
            baseline = Some(pcm);
        }
        assert_eq!(invoke("get_engine_snapshot", json!({})).unwrap(), observed);
        assert_eq!(invoke("get_project_document", json!({})).unwrap(), document);
    }
    invoke("shutdown_audio", json!({})).unwrap();
    assert!(invoke("get_engine_snapshot", json!({})).unwrap()["arrangement"].is_null());
    let bad = files.write("bad.json", b"{\"version\":3}");
    assert!(invoke("open_project", json!({"path":bad})).is_err());
    assert_eq!(invoke("get_project_document", json!({})).unwrap(), document);
    state.close();
}
