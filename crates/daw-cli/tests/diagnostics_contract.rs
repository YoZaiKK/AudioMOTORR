use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_daw-cli"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn diagnostic_help_and_feature_or_profile_gates_do_not_open_hardware() {
    let help = run(&["--help"]);
    let text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help.status.success()
            && text.contains("sampler-bench")
            && text.contains("sampler-native-check")
            && text.contains("mixer-bench")
            && text.contains("mixer-native-check")
            && text.contains("sequencer-bench")
            && text.contains("sequencer-native-check")
            && text.contains("launcher-bench")
            && text.contains("launcher-native-check")
            && text.contains("arrangement-bench")
            && text.contains("arrangement-native-check")
            && text.contains("piano-bench")
            && text.contains("piano-native-check")
            && text.contains("automation-bench")
            && text.contains("automation-native-check")
            && text.contains("navigation-bench")
            && text.contains("navigation-native-check")
    );
    #[cfg(not(any(feature = "offline-diagnostics", feature = "rt-diagnostics")))]
    for name in [
        "sampler-bench",
        "sampler-native-check",
        "mixer-bench",
        "mixer-native-check",
        "sequencer-bench",
        "sequencer-native-check",
        "launcher-bench",
        "launcher-native-check",
        "arrangement-bench",
        "arrangement-native-check",
        "piano-bench",
        "piano-native-check",
        "automation-bench",
        "automation-native-check",
        "navigation-bench",
        "navigation-native-check",
    ] {
        let output = run(&[name]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Diagnostic commands require"));
    }
    #[cfg(all(
        debug_assertions,
        any(feature = "offline-diagnostics", feature = "rt-diagnostics")
    ))]
    {
        for name in [
            "sampler-bench",
            "mixer-bench",
            "mixer-native-check",
            "sequencer-bench",
            "sequencer-native-check",
            "launcher-bench",
            "launcher-native-check",
            "arrangement-bench",
            "arrangement-native-check",
            "piano-bench",
            "piano-native-check",
            "automation-bench",
            "automation-native-check",
            "navigation-bench",
            "navigation-native-check",
        ] {
            let output = run(&[name]);
            assert!(!output.status.success());
            assert!(String::from_utf8_lossy(&output.stderr).contains("Diagnostics require"));
        }
    }
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_launcher_matrix_checks_quantized_path_and_zero_processing_memory() {
    for channels in ["1", "2"] {
        let output = run(&["launcher-bench", "--bars", "1", "--channels", channels]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            text.lines()
                .filter(|s| s.starts_with("launcher-bench completed:"))
                .count(),
            108
        );
        for expected in [
            "source=clip_launcher",
            "clips=Empty",
            "clips=Beat",
            "clips=Dense",
            "quantization=Step",
            "quantization=Beat",
            "quantization=Bar",
            "last_request_id=5",
            "allocations: 0",
            "deallocations: 4",
            "p99_ns=",
            "measured_pool_full=",
            "transitions=",
        ] {
            assert!(text.contains(expected), "Missing {expected}");
        }
    }
    let output = run(&[
        "launcher-bench",
        "--bars",
        "1",
        "--bpm",
        "20",
        "--clips",
        "beat",
        "--quantization",
        "bar",
        "--block-size",
        "127",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("bpm=20"));
}
#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn launcher_invalid_options_and_feature_gates_precede_native_io() {
    for args in [
        vec!["launcher-bench", "--bars", "0"],
        vec!["launcher-bench", "--channels", "3"],
        vec!["launcher-bench", "--quantization", "unknown"],
        vec!["launcher-bench", "--bpm", "NaN"],
        vec!["launcher-native-check", "--input-dir", "missing"],
        vec![
            "launcher-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--bars",
            "3",
        ],
        vec![
            "launcher-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--quantization",
            "bar",
            "--quantization",
            "step",
        ],
    ] {
        let output = run(&args);
        assert!(!output.status.success());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("Preparation failed"));
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let output = run(&[
            "launcher-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("NativeAudioDisabled"));
    }
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_sequencer_matrix_reports_real_phase_events_and_owned_memory() {
    for channels in ["1", "2"] {
        let output = run(&["sequencer-bench", "--bars", "1", "--channels", channels]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            text.lines()
                .filter(|line| line.starts_with("sequencer-bench completed:"))
                .count(),
            36
        );
        for expected in [
            "source=sequenced_sampler",
            "pattern=Empty",
            "pattern=Beat",
            "pattern=Dense",
            "bpm=95.5",
            "bpm=127.25",
            "bpm=300",
            "block=1,",
            "block=127,",
            "block=256,",
            "block=4096,",
            "start_musical_frame=",
            "measured_counters=",
            "last_boundary=Some",
            "last_event=Some",
            "allocations: 0",
            "deallocations: 4",
            "p99_ns=",
        ] {
            assert!(text.contains(expected), "Missing {expected}");
        }
    }
    let output = run(&[
        "sequencer-bench",
        "--bars",
        "1",
        "--bpm",
        "20",
        "--block-size",
        "127",
        "--pattern",
        "beat",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("bpm=20"));
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn sequencer_invalid_options_and_native_feature_gate_precede_resource_io() {
    for args in [
        vec!["sequencer-bench", "--bars", "0"],
        vec!["sequencer-bench", "--channels", "3"],
        vec!["sequencer-bench", "--bpm", "inf"],
        vec!["sequencer-bench", "--pattern", "unknown"],
        vec!["sequencer-bench", "--block-size", "0"],
        vec!["sequencer-bench", "--bars", "1", "--bars", "2"],
        vec!["sequencer-native-check", "--input-dir", "missing"],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--bars",
            "3",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--sample-rate",
            "99",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--channels",
            "3",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--bpm",
            "NaN",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--pattern",
            "bad",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
            "--device",
            "again",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "   ",
        ],
        vec![
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
        ],
    ] {
        let output = run(&args);
        assert!(!output.status.success());
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            !error.contains("Io("),
            "Invalid options reached resource I/O: {error}"
        );
        assert!(
            !error.contains("NativeAudioDisabled") && !error.contains("preparation"),
            "Invalid options were not rejected before the feature/I/O gates: {error}"
        );
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let output = run(&[
            "sequencer-native-check",
            "--input-dir",
            "missing",
            "--device",
            "explicit",
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("NativeAudioDisabled"));
    }
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_mixer_commands_report_mixed_path_and_gate_native_io() {
    for channels in ["1", "2"] {
        let output = run(&["mixer-bench", "--channels", channels, "--iterations", "9"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            text.lines()
                .filter(|line| line.starts_with("mixer-bench completed:"))
                .count(),
            12
        );
        assert!(
            text.contains("source=mixed_sampler")
                && text.contains("allocations: 0")
                && text.contains("deallocations: 4")
                && text.contains("musical_peaks=")
                && text.contains("voices=16")
        );
    }
    for args in [
        vec!["mixer-bench", "--voices", "4"],
        vec!["mixer-bench", "--iterations", "0"],
        vec!["mixer-bench", "--channels", "3"],
        vec!["mixer-bench", "--voices", "1", "--voices", "16"],
        vec!["mixer-bench", "--iterations"],
        vec!["mixer-native-check", "--input", "missing.wav"],
        vec![
            "mixer-native-check",
            "--input",
            "missing.wav",
            "--device",
            "explicit",
            "--seconds",
            "6",
        ],
        vec![
            "mixer-native-check",
            "--input",
            "missing.wav",
            "--device",
            "explicit",
            "--voices",
            "4",
        ],
    ] {
        assert!(!run(&args).status.success());
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let output = run(&[
            "mixer-native-check",
            "--input",
            "missing.wav",
            "--device",
            "explicit",
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("NativeAudioDisabled"));
    }
}
#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_cli_reports_offline_matrix_and_rejects_bad_options_before_io() {
    let output = run(&["sampler-bench", "--iterations", "9"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("sampler-bench completed:"))
            .count(),
        12
    );
    assert!(
        text.contains("allocations: 0")
            && text.contains("deallocations: 0")
            && text.contains("voices=16")
            && text.contains("p99_ns=")
    );
    for args in [
        vec!["sampler-bench", "--voices", "2"],
        vec!["sampler-native-check", "--input", "does-not-exist.wav"],
        vec![
            "sampler-native-check",
            "--input",
            "x",
            "--device",
            "x",
            "--seconds",
            "6",
        ],
    ] {
        assert!(!run(&args).status.success());
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let output = run(&[
            "sampler-native-check",
            "--input",
            "does-not-exist.wav",
            "--device",
            "does-not-exist",
        ]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("NativeAudioDisabled"));
    }
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_automation_commands_verify_active_curves_and_gate_native_io() {
    for channels in ["1", "2"] {
        let output = run(&[
            "automation-bench",
            "--channels",
            channels,
            "--block-size",
            "4096",
            "--bpm",
            "300",
        ]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let text = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            text.lines()
                .filter(|s| s.starts_with("automation-bench OK:"))
                .count(),
            3
        );
        for item in [
            "curves=Linear",
            "curves=Hold",
            "curves=Dense",
            "points=256",
            "allocations=0, frees=0, bytes=0",
            "owner_frees=2",
        ] {
            assert!(text.contains(item), "{item}: {text}");
        }
    }
    for args in [
        vec!["automation-bench", "--curves", "invalid"],
        vec!["automation-bench", "--curves", "hold", "--curves", "dense"],
        vec!["automation-native-check"],
        vec!["automation-bench", "--bpm", "NaN"],
    ] {
        assert!(!run(&args).status.success());
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let output = run(&["automation-native-check", "--device", "absent"]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("NativeAudioDisabled"));
    }
}

#[cfg(all(not(debug_assertions), feature = "offline-diagnostics"))]
#[test]
fn release_navigation_commands_check_pcm_events_ranges_and_gate_io() {
    for channels in ["1", "2"] {
        let r = run(&[
            "navigation-bench",
            "--channels",
            channels,
            "--seconds",
            "1",
            "--bpm",
            "300",
            "--block-size",
            "4096",
        ]);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        let text = String::from_utf8_lossy(&r.stdout);
        assert_eq!(
            text.lines()
                .filter(|l| l.starts_with("navigation-bench OK:"))
                .count(),
            6
        );
        for item in [
            "source=Piano",
            "source=Arrangement",
            "range=Beat",
            "range=Offset",
            "range=Short",
            "allocations=0, frees=0, bytes=0",
            "owner_frees=2",
            "owner_frees=5",
        ] {
            assert!(text.contains(item), "{item}: {text}");
        }
    }
    for a in [
        vec!["navigation-bench", "--source", "other"],
        vec!["navigation-bench", "--seconds", "0"],
        vec!["navigation-bench", "--range", "offset", "--range", "short"],
        vec!["navigation-native-check"],
        vec![
            "navigation-native-check",
            "--device",
            "x",
            "--source",
            "arrangement",
        ],
    ] {
        assert!(!run(&a).status.success());
    }
    #[cfg(not(feature = "native-audio"))]
    {
        let r = run(&["navigation-native-check", "--device", "absent"]);
        assert!(!r.status.success());
        assert!(String::from_utf8_lossy(&r.stderr).contains("NativeAudioDisabled"));
    }
}
