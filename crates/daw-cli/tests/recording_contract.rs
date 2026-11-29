use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_daw-cli"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn recording_help_and_argument_rejections_do_not_open_devices() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for command in [
        "midi-inputs",
        "audio-inputs",
        "monitor-midi",
        "record-midi",
        "record-audio",
    ] {
        assert!(text.contains(command));
    }
    for args in [
        vec!["midi-inputs", "--input", "x"],
        vec!["audio-inputs", "--seconds", "1"],
        vec!["monitor-midi"],
        vec!["record-midi", "--input", "x"],
        vec!["record-audio", "--input", "x"],
        vec![
            "record-audio",
            "--input",
            "x",
            "--output",
            "x",
            "--seconds",
            "0",
        ],
        vec![
            "record-audio",
            "--input",
            "x",
            "--output",
            "x",
            "--seconds",
            "11",
        ],
        vec![
            "record-midi",
            "--input",
            "x",
            "--output",
            "x",
            "--channel",
            "0",
        ],
        vec!["record-midi", "--input", "x", "--output", "x", "--row", "4"],
        vec![
            "record-midi",
            "--input",
            "x",
            "--output",
            "x",
            "--quantize",
            "7",
        ],
        vec!["monitor-midi", "--input", "x", "--input", "x"],
        vec!["monitor-midi", "--input", "x", "--wat"],
    ] {
        assert!(!run(&args).status.success(), "{args:?}");
    }
}
