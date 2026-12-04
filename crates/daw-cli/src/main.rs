use daw_app::Application;
use daw_engine::EngineConfig;
use std::{error::Error, process::ExitCode};

#[cfg(any(feature = "rt-diagnostics", feature = "offline-diagnostics"))]
mod diagnostics;
mod export;
mod midi_commands;
mod midi_export;
mod project_commands;
mod recording_commands;

const HELP: &str = "Usage: daw-cli smoke [--frames N | --seconds N] [--block-size 1..4096]\n       daw-cli export-wav --output PATH --frames N [--block-size 1..4096] [--sample-rate HZ] [--channels 1|2] [--frequency HZ] [--amplitude 0..1]\n       daw-cli devices\n       daw-cli live-smoke [--seconds 1..60] [--device ID]\nExport defaults: 48000 Hz, stereo, 440 Hz sine, peak amplitude 0.1, block 256, float32 WAV; never overwrites.\nNative commands require --features native-audio. Smoke uses 48000 Hz stereo.\nRelease diagnostics (--features rt-diagnostics):\n       daw-cli engine-bench [--block-size 1..4096] [--iterations N]\n       daw-cli tone-check [--seconds 1..60] [--frequency HZ] [--device ID]";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

const SAMPLER_HELP: &str = "Sampler diagnostics (release only):\n       daw-cli sampler-bench [--block-size 1..4096] [--voices 0|1|16] [--iterations 1..1000000] [--channels 1|2]\n       daw-cli sampler-native-check --input PATH --device ID [--sample-rate 100..192000] [--channels 1|2] [--voices 0|1|16] [--seconds 1..5]\nSampler bench defaults: all blocks 1/127/256/4096 and voices 0/1/16, 2000 iterations, 48000 Hz stereo synthetic distinct-channel PCM.\n--features offline-diagnostics enables device-free diagnostics without CPAL; --features rt-diagnostics also enables native audio.\nNative sampler requires an explicit device and WAV lasting seconds+4 through 15 seconds. Processing diagnostics do not prove acoustic continuity.";

const MIXER_HELP: &str = "Mixer diagnostics (release only):\n       daw-cli mixer-bench [--block-size 1..4096] [--voices 0|1|16] [--iterations 1..1000000] [--channels 1|2]\n       daw-cli mixer-native-check --input PATH --device ID [--sample-rate 100..192000] [--channels 1|2] [--voices 0|1|16] [--seconds 1..5]\nMixer bench uses four synthetic assets with separate routes/gain/pan/mute, at 48000 Hz.\nNative mixer loads the WAV into four slots; requires seconds+4 through 15 seconds of PCM. It exercises controls and sound after the initial 0/1/16-voice window.\nRequires offline-diagnostics for bench, rt-diagnostics for native. Native output is explicit; no acoustic loopback claim.";

const SEQUENCER_HELP: &str = "Sequencer diagnostics (release only):\n       daw-cli sequencer-bench [--block-size 1..4096] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--bars 1..8] [--channels 1|2]\n       daw-cli sequencer-native-check --input-dir DIR --device ID [--sample-rate 100..192000] [--channels 1|2] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--bars 1..2]\nBench defaults: blocks 1/127/256/4096, all three patterns, BPM 95.5/127.25/300, two bars, 48000 Hz stereo; independent PCM/event oracle and memory checks. Requires offline-diagnostics.\nNative defaults: beat, 127.25 BPM, one bar, 48000 Hz stereo. Requires rt-diagnostics, explicit device, and kick/snare/hat/accent.wav assets lasting >0 through 2 seconds. Later control/reopen phases generate sound even with an empty initial pattern. Processing observations do not prove listening.";

const PROJECT_HELP: &str = "Project commands (device-free):\n       daw-cli project-check --project PATH\n       daw-cli export-beat --project PATH --output PATH [--scene 0..15] [--bars 1..4096] [--tail cut|finish] [--block-size 1..4096] [--sample-rate 100..192000] [--channels 1|2]\nReads projects v1 through v7. V7 includes WAV regions in the arrangement. Arrangement and piano-roll exports use full document length with --bars 1, independently of live cursor and audition loops. Export uses document mode/initial scene; --scene explicitly selects a scene from silence.\nBeat defaults: one bar, finish tails, 48000 Hz stereo, block 256, float32 WAV. WAV sources must match output sample rate; piano roll uses the built-in sine instrument. No overwrite, live service or device opened.";

const LAUNCHER_HELP: &str = "Launcher diagnostics (release only):\n       daw-cli launcher-bench [--block-size 1..4096] [--clips empty|beat|dense] [--bpm 20|95.5|127.25|300] [--quantization step|beat|bar] [--bars 1..8] [--channels 1|2]\n       daw-cli launcher-native-check --input-dir DIR --device ID [--sample-rate 100..192000] [--channels 1|2] [--clips empty|beat|dense] [--bpm 20|95.5|127.25|300] [--quantization step|beat|bar] [--bars 1..2]\nBench defaults: 48000 Hz stereo, two bars, all four blocks, three workloads, three BPM and three quantizations. Independent PCM/event/transition/meter oracle; memory and owner teardown checks. Requires offline-diagnostics.\nNative defaults: beat, 127.25 BPM, Bar, one bar, 48000 Hz stereo. Requires rt-diagnostics and an explicit device; uses kick/snare/hat/accent.wav (>0 through 2 seconds), e.g. scripts/sequencer-fixtures.mjs. Later controls/reopen generate sound even for empty clips. Never infers listening from processing metrics.";

const ARRANGEMENT_HELP: &str = "Arrangement diagnostics (release only):\n       daw-cli arrangement-bench [--block-size 1..4096] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--bars 4..8] [--channels 1|2]\n       daw-cli arrangement-native-check --input-dir DIR --device ID [--sample-rate 100..192000] [--channels 1|2] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--sections 1|2]\nBench defaults: four bars, 48000 Hz stereo, all blocks/workloads, BPM 95.5/127.25/300; independent PCM/event/voice oracle, timing and processing-memory checks. Requires offline-diagnostics.\nNative requires rt-diagnostics and an explicit device; sections contain four bars each. Uses kick/snare/hat/accent.wav, tests pause/tempo/completion/tails/Stop and close/reopen. Metrics include stopped warmup. Does not infer listening.";

fn run(args: Vec<String>) -> std::result::Result<(), Box<dyn Error>> {
    let Some(command) = args.first() else {
        println!(
            "{HELP}\n{SAMPLER_HELP}\n{MIXER_HELP}\n{SEQUENCER_HELP}\n{PROJECT_HELP}\n{MIDI_HELP}\n{LAUNCHER_HELP}\n{ARRANGEMENT_HELP}\n{PIANO_HELP}\n{AUTOMATION_HELP}\n{NAVIGATION_HELP}\n{}",
            recording_commands::HELP
        );
        return Ok(());
    };
    if command == "--help" || command == "-h" {
        println!(
            "{HELP}\n{SAMPLER_HELP}\n{MIXER_HELP}\n{SEQUENCER_HELP}\n{PROJECT_HELP}\n{MIDI_HELP}\n{LAUNCHER_HELP}\n{ARRANGEMENT_HELP}\n{PIANO_HELP}\n{AUTOMATION_HELP}\n{NAVIGATION_HELP}\n{}",
            recording_commands::HELP
        );
        return Ok(());
    }
    if matches!(
        command.as_str(),
        "midi-inputs" | "audio-inputs" | "monitor-midi" | "record-midi" | "record-audio"
    ) {
        return recording_commands::run(command, &args[1..]).map_err(|e| e as Box<dyn Error>);
    }
    if matches!(command.as_str(), "export-midi" | "midi-export-preview") {
        return midi_export::run(command, &args[1..]).map_err(|e| e as Box<dyn Error>);
    }
    if matches!(command.as_str(), "midi-preview" | "import-midi") {
        return midi_commands::run(command, &args[1..]).map_err(|e| e as Box<dyn Error>);
    }
    if command == "export-wav" {
        return export::run(&args[1..]);
    }
    if matches!(command.as_str(), "project-check" | "export-beat") {
        return project_commands::run(command, &args[1..]).map_err(|error| error as Box<dyn Error>);
    }
    if matches!(
        command.as_str(),
        "tone-check"
            | "engine-bench"
            | "sampler-bench"
            | "sampler-native-check"
            | "mixer-bench"
            | "mixer-native-check"
            | "sequencer-bench"
            | "sequencer-native-check"
            | "launcher-bench"
            | "launcher-native-check"
            | "piano-bench"
            | "piano-native-check"
            | "automation-bench"
            | "automation-native-check"
            | "navigation-bench"
            | "navigation-native-check"
            | "arrangement-bench"
            | "arrangement-native-check"
    ) {
        #[cfg(any(feature = "rt-diagnostics", feature = "offline-diagnostics"))]
        {
            return diagnostics::run(command, &args[1..]);
        }
        #[cfg(not(any(feature = "rt-diagnostics", feature = "offline-diagnostics")))]
        {
            return Err("Diagnostic commands require --release --features rt-diagnostics".into());
        }
    }
    let mut frames = None;
    let mut seconds = None;
    let mut block_size = 256usize;
    let mut device = None;
    let mut seen = std::collections::HashSet::new();
    let mut options = args[1..].chunks_exact(2);
    for pair in &mut options {
        if !seen.insert(pair[0].as_str()) {
            return Err("Duplicate option".into());
        }
        match (command.as_str(), pair[0].as_str()) {
            ("smoke", "--frames") => frames = Some(pair[1].parse::<u64>()?),
            ("smoke", "--seconds") | ("live-smoke", "--seconds") => {
                seconds = Some(pair[1].parse::<u64>()?)
            }
            ("smoke", "--block-size") => block_size = pair[1].parse()?,
            ("live-smoke", "--device") => device = Some(pair[1].clone()),
            _ => return Err(format!("Unknown command or option\n{HELP}").into()),
        }
    }
    if !options.remainder().is_empty() {
        return Err("Missing option value".into());
    }
    let app = Application::new()?;
    match command.as_str() {
        "smoke" => {
            if frames.is_some() && seconds.is_some() {
                return Err("Choose --frames or --seconds".into());
            }
            if !(1..=4096).contains(&block_size) {
                return Err("Block size must be 1..4096".into());
            }
            let total = match (frames, seconds) {
                (Some(frames), _) => frames,
                (_, Some(seconds)) => seconds
                    .checked_mul(48_000)
                    .ok_or("Duration overflows frame count")?,
                _ => 48_000,
            };
            app.initialize_manual(EngineConfig::new(48_000, 2)?)?;
            let accepted = app.transport_play()?;
            let mut remaining = total;
            while remaining > 0 {
                let count = remaining.min(block_size as u64) as usize;
                let report = app.render_manual(count)?;
                if !report.silent || report.frames != count {
                    return Err("Render did not produce the requested silence".into());
                }
                remaining -= count as u64;
            }
            let snapshot = app.get_engine_snapshot()?;
            let engine = snapshot.engine.ok_or("Missing engine snapshot")?;
            if engine.device_frames != total
                || engine.transport_frames != total
                || (total > 0 && snapshot.last_applied_command != Some(accepted.command_id))
            {
                return Err("Frame count or command acknowledgement mismatch".into());
            }
            app.shutdown_audio()?;
            println!(
                "smoke OK: frames={total}, block_size={block_size}, sample_rate=48000, channels=2, silence=true"
            );
        }
        "devices" => {
            for device in app.list_output_devices()? {
                println!(
                    "{} {} {}",
                    if device.is_default { "*" } else { " " },
                    device.id,
                    device.name
                );
                for config in device.configs {
                    println!(
                        "  {} channels, {}..{} Hz, {}",
                        config.channels,
                        config.min_sample_rate,
                        config.max_sample_rate,
                        config.sample_format
                    );
                }
            }
        }
        "live-smoke" => {
            #[cfg(not(feature = "native-audio"))]
            {
                let _ = (seconds, device);
                return Err("live-smoke requires native-audio".into());
            }
            #[cfg(feature = "native-audio")]
            {
                let seconds = seconds.unwrap_or(2);
                if !(1..=60).contains(&seconds) {
                    return Err("Live duration must be 1..60 seconds".into());
                }
                let initial = app.initialize_audio(device)?;
                let play = app.transport_play()?;
                std::thread::sleep(std::time::Duration::from_secs(seconds));
                let snapshot = app.get_engine_snapshot()?;
                if snapshot.state != daw_app::AudioServiceState::Ready
                    || snapshot.callbacks == 0
                    || snapshot.last_applied_command != Some(play.command_id)
                    || !snapshot.engine.is_some_and(|engine| {
                        engine.device_frames > 0 && engine.transport_frames > 0
                    })
                {
                    return Err(format!(
                        "Native callbacks or applied state not confirmed: {snapshot:?}"
                    )
                    .into());
                }
                let pause = app.transport_pause()?;
                let paused = wait_applied(&app, pause.command_id)?;
                if paused.engine.map(|e| e.transport) != Some(daw_engine::TransportState::Paused) {
                    return Err("Pause was not applied".into());
                }
                let stop = app.transport_stop()?;
                let stopped = wait_applied(&app, stop.command_id)?;
                if !stopped.engine.is_some_and(|e| {
                    e.transport == daw_engine::TransportState::Stopped && e.transport_frames == 0
                }) {
                    return Err("Stop did not reset transport".into());
                }
                app.shutdown_audio()?;
                println!(
                    "live-smoke OK: config={:?}, callbacks={}, engine={:?}, output={:?}, pause=applied, stop=applied",
                    initial.engine.map(|e| e.config),
                    snapshot.callbacks,
                    snapshot.engine,
                    snapshot.output
                );
            }
        }
        _ => return Err(format!("Unknown command\n{HELP}").into()),
    }
    Ok(())
}

#[cfg(feature = "native-audio")]
fn wait_applied(
    app: &Application,
    id: u64,
) -> std::result::Result<daw_app::ServiceSnapshot, Box<dyn Error>> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let snapshot = app.get_engine_snapshot()?;
        if snapshot.state != daw_app::AudioServiceState::Ready {
            return Err(format!("Audio service failed: {snapshot:?}").into());
        }
        if snapshot
            .last_applied_command
            .is_some_and(|applied| applied >= id)
        {
            return Ok(snapshot);
        }
        if std::time::Instant::now() >= deadline {
            return Err("Timed out waiting for applied command".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

const PIANO_HELP: &str = "Piano diagnostics (release only):\n       daw-cli piano-bench [--block-size 1..4096] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--channels 1|2]\n       daw-cli piano-native-check --device ID [--sample-rate 8000..192000] [--channels 1|2] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300]\nBench: one-bar built-in sine instrument; independent PCM/envelope/pool oracle, timing and zero processing memory. Native: exact explicit output, pause/tempo/completion/Stop and fresh beat reopen. No WAV needed. Offline diagnostics does not open audio; native requires rt-diagnostics and never infers listening.";

const AUTOMATION_HELP: &str = "Automation diagnostics (release only):\n       daw-cli automation-bench [--curves linear|hold|dense] [--block-size 1..4096] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300] [--channels 1|2]\n       daw-cli automation-native-check --device ID [--sample-rate 8000..192000] [--channels 1|2] [--curves linear|hold|dense] [--pattern empty|beat|dense] [--bpm 20|95.5|127.25|300]\nBench defaults: all curves/BPM 95.5/127.25/300/blocks 1/127/256/4096, dense one-bar piano, 48000 Hz stereo. Independent per-frame PCM/curve oracle; eight lanes, up to 256 points, muted channel, zero processing memory. Native defaults: dense curves/notes, 127.25 BPM; exact output, independent coefficients/clock, pause/tempo/completion/Stop and full fresh beat reopen. No WAV required. Native requires rt-diagnostics; offline-diagnostics never opens hardware. Listening is recorded separately.";

const NAVIGATION_HELP: &str = "Navigation diagnostics (release only):\n       daw-cli navigation-bench [--source piano|arrangement] [--range beat|offset|short] [--channels 1|2] [--bpm 20|95.5|127.25|300] [--block-size 1..4096] [--seconds 1..4]\n       daw-cli navigation-native-check --device ID [--source piano|arrangement] [--input-dir DIR] [--range beat|offset|short] [--channels 1|2] [--sample-rate 8000..192000] [--bpm 20|95.5|127.25|300]\nBench defaults: both sources, ranges 0..96/13..157/97..103 ticks, BPM 95.5/127.25/300, blocks 1/127/256/4096, two seconds, 48000 Hz stereo. Independent sample/event/phase/fade reference and processing-memory/owner cleanup checks. Native defaults: piano, offset range,127.25 BPM; requires rt-diagnostics and exact device. Arrangement additionally requires kick/snare/hat/accent.wav in --input-dir (matching format/rate, >0 through2sec). Both sessions verify loops, seek rejection/application, pause/tempo/Stop and fresh reopen; metrics never imply listening.";

const MIDI_HELP: &str = "MIDI files (device-free):\n       daw-cli midi-preview --input PATH.mid\n       daw-cli import-midi --input PATH.mid --output NEW_PROJECT.json --parts ID[,ID...] [--allow-lossy]\n       daw-cli midi-export-preview --project PATH.json\n       daw-cli export-midi --project PATH.json --output NEW.mid [--allow-tempo-rounding]\nAnalyze SMF0/1 PPQN; select 1..4 part IDs from preview (track/channel pairs). Import replaces the piano with up to64 notes/row, pitch24..84 and64bars, fixed20..300BPM/4-4. Preview IDs are source part IDs, not track numbers. Timing rounds endpoints to96ticks/quarter; discarded controllers/program/bend/SysEx and rounding require --allow-lossy. Variable tempo/meter, ambiguous/unmatched notes and capacity overflow are rejected. Silent SMF1 tracks with an initial channel prefix can preserve empty rows.\nExport requires Piano roll mode and writes SMF1 at96PPQN: conductor plus four tracks/channels, full song including final silence. Same-pitch overlaps within a row are rejected. Tempo rounding to integer microseconds requires --allow-tempo-rounding. Mixer, automation, instrument, audition loops and note slot identities are not encoded. No MIDI hardware or audio device opens; destinations must be new files.";
