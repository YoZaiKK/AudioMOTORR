#[path = "../../daw-app/tests/support/sample_files.rs"]
mod sample_files;
use daw_app::{Application, PianoNote, PianoRoll, PlaybackMode, midi::read_midi};
use std::{
    path::Path,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_daw-cli"))
        .args(args)
        .output()
        .unwrap()
}
fn json(out: Output) -> serde_json::Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn project(path: &Path, bpm: f64) {
    let mut app = Application::new().unwrap();
    app.project_set_playback_mode(PlaybackMode::PianoRoll)
        .unwrap();
    app.project_set_tempo(bpm).unwrap();
    let mut piano = PianoRoll::default();
    piano.set_bars(8).unwrap();
    for row in [0, 2, 3] {
        piano
            .set_note(
                row,
                63,
                PianoNote::new(60 + row as u8, 100, 96, 192).unwrap(),
            )
            .unwrap();
    }
    app.set_piano_roll(piano).unwrap();
    app.save_project(path, false).unwrap();
}
#[test]
fn midi_cli_roundtrip_preserves_four_rows_notes_tempo_and_final_silence() {
    let files = sample_files::SampleFiles::new();
    let path = files.0.join("song with spaces.json");
    project(&path, 120.0);
    let original = std::fs::read(&path).unwrap();
    // Export is composition-only and must not open unrelated/missing WAVs.
    let mut doc: serde_json::Value = serde_json::from_slice(&original).unwrap();
    doc["assets"][0] = "missing sample.wav".into();
    let missing = files.write("missing asset.json", &serde_json::to_vec(&doc).unwrap());
    let p = json(run(&[
        "midi-export-preview",
        "--project",
        missing.to_str().unwrap(),
    ]));
    assert_eq!(
        (p["tracks"].as_u64(), p["notes"].as_u64()),
        (Some(5), Some(3))
    );
    let output = files.0.join("song.mid");
    let output = output.to_str().unwrap();
    let report = json(run(&[
        "export-midi",
        "--project",
        missing.to_str().unwrap(),
        "--output",
        output,
    ]));
    assert_eq!(report["preview"], p);
    let bytes = std::fs::read(output).unwrap();
    assert_eq!(report["bytes"], bytes.len());
    let parsed = read_midi(Path::new(output)).unwrap();
    assert_eq!(parsed.parts.len(), 4);
    assert_eq!(parsed.parts[1].note_count, 0);
    assert_eq!(parsed.bpm, 120.0);
    assert_eq!(parsed.parts[3].duration_ticks, 8 * 384);
    let imported = files.0.join("roundtrip.json");
    let r = run(&[
        "import-midi",
        "--input",
        output,
        "--output",
        imported.to_str().unwrap(),
        "--parts",
        "0,1,2,3",
    ]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(imported).unwrap()).unwrap();
    assert_eq!(doc["piano_roll"]["bars"], 8);
    assert!(
        doc["piano_roll"]["rows"][1]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n.is_null())
    );
    for row in [0, 2, 3] {
        assert_eq!(
            doc["piano_roll"]["rows"][row][0],
            serde_json::json!({"pitch":60+row,"velocity":100,"start":96,"length":192})
        );
    }
    assert!(
        !run(&[
            "export-midi",
            "--project",
            path.to_str().unwrap(),
            "--output",
            output
        ])
        .status
        .success()
    );
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    assert_eq!(std::fs::read(path).unwrap(), original);
}
#[test]
fn midi_cli_requires_rounding_ack_rejects_bad_arguments_and_has_help() {
    let files = sample_files::SampleFiles::new();
    let path = files.0.join("rounded.json");
    project(&path, 127.25);
    let path = path.to_str().unwrap();
    let output = files.0.join("rounded.mid");
    let output = output.to_str().unwrap();
    assert!(
        json(run(&["midi-export-preview", "--project", path]))["tempo_rounded"]
            .as_bool()
            .unwrap()
    );
    for args in [
        vec!["export-midi", "--project", path, "--output", output],
        vec!["export-midi", "--project", path],
        vec![
            "export-midi",
            "--project",
            path,
            "--output",
            output,
            "--unknown",
        ],
        vec![
            "export-midi",
            "--project",
            path,
            "--output",
            output,
            "--allow-tempo-rounding",
            "--allow-tempo-rounding",
        ],
        vec!["midi-export-preview", "--project", path, "--project", path],
        vec!["midi-export-preview", "--project", path, "--output", output],
        vec![
            "midi-export-preview",
            "--project",
            path,
            "--allow-tempo-rounding",
        ],
        vec!["midi-export-preview", "--project", " "],
        vec!["midi-export-preview", "--project"],
    ] {
        assert!(!run(&args).status.success(), "{args:?}");
        assert!(!Path::new(output).exists());
    }
    let report = json(run(&[
        "export-midi",
        "--project",
        path,
        "--output",
        output,
        "--allow-tempo-rounding",
    ]));
    assert_eq!(report["preview"]["microseconds_per_quarter"], 471513);
    let help = run(&["--help"]);
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(
        help.contains("export-midi")
            && help.contains("midi-export-preview")
            && help.contains("--allow-tempo-rounding")
    );
}
