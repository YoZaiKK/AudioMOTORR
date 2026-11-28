#[path = "../../daw-app/tests/support/midi_files.rs"]
mod midi_files;
#[path = "../../daw-app/tests/support/sample_files.rs"]
mod sample_files;
use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_daw-cli"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn midi_cli_preview_import_portable_v6_and_partition_equivalent_export() {
    let files = sample_files::SampleFiles::new();
    let input = files.write("four parts.mid", &midi_files::demo());
    let input = input.to_str().unwrap();
    let preview = run(&["midi-preview", "--input", input]);
    assert!(preview.status.success());
    let p: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(p["parts"].as_array().unwrap().len(), 4);
    let output = files.0.join("imported song.json");
    let output = output.to_str().unwrap();
    let r = run(&[
        "import-midi",
        "--input",
        input,
        "--output",
        output,
        "--parts",
        "3,0",
    ]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let bytes = std::fs::read(output).unwrap();
    let p: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(p["version"], 6);
    assert_eq!(p["piano_roll"]["rows"][0][0]["pitch"], 69);
    assert_eq!(p["piano_roll"]["rows"][1][1]["start"], 96);
    assert!(
        !run(&[
            "import-midi",
            "--input",
            input,
            "--output",
            output,
            "--parts",
            "0"
        ])
        .status
        .success()
    );
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    let mut wavs = Vec::new();
    for block in ["127", "4096"] {
        let wav = files.0.join(format!("{block}.wav"));
        let r = run(&[
            "export-beat",
            "--project",
            output,
            "--output",
            wav.to_str().unwrap(),
            "--sample-rate",
            "8000",
            "--block-size",
            block,
        ]);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        wavs.push(std::fs::read(wav).unwrap());
    }
    assert_eq!(wavs[0], wavs[1]);
}
#[test]
fn midi_cli_strict_arguments_and_help_are_device_free() {
    let help = run(&["--help"]);
    let text = String::from_utf8_lossy(&help.stdout);
    assert!(text.contains("midi-preview") && text.contains("import-midi"));
    for args in [
        vec!["midi-preview"],
        vec!["midi-preview", "--input", "x", "--input", "x"],
        vec!["import-midi", "--input", "x"],
        vec![
            "import-midi",
            "--input",
            "x",
            "--output",
            "x",
            "--parts",
            "0,0",
        ],
    ] {
        assert!(!run(&args).status.success());
    }
}
