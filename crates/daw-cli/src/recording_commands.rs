use daw_app::{
    Application, Backend, EngineConfig, MixerSettings, PianoRoll, PlaybackMode, Tempo,
    recording::{CaptureOptions, CaptureState, PerformanceOpen, TakeState},
};
use std::{
    collections::HashMap,
    error::Error,
    thread,
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub const HELP: &str = "Recording/input commands:\n       daw-cli midi-inputs\n       daw-cli audio-inputs\n       daw-cli monitor-midi --input MIDI_ID [--device OUTPUT_ID] [--seconds 1..30] [--sample-rate HZ] [--channels 1|2] [--row 0..3] [--channel 1..16]\n       daw-cli record-midi --input MIDI_ID --output NEW.json [--device OUTPUT_ID] [--bars 1..64] [--bpm 20..300] [--count-in 0..4] [--quantize 0|6|12|24|48|96] [--row 0..3] [--channel 1..16] [--sample-rate HZ] [--channels 1|2]\n       daw-cli record-audio --input AUDIO_ID --output NEW.wav [--seconds 1..10] [--sample-rate HZ] [--channels 1|2]\nMIDI native commands require --features native-midi; audio capture requires --features native-audio. Input IDs are explicit; output defaults to the system device. MIDI defaults:120BPM,4bars,row0,all channels,0count-in,quantization off,48000Hz stereo. Audio defaults:3seconds,48000Hz mono, <=1048576frames, no input monitoring. New files only. Sustain/controllers are ignored and counted. Recording never starts from help or device enumeration.";
fn number<T: std::str::FromStr>(args: &HashMap<&str, &str>, key: &str, default: T) -> Result<T>
where
    T::Err: Error + Send + Sync + 'static,
{
    args.get(key)
        .map_or(Ok(default), |s| s.parse().map_err(Into::into))
}
pub fn run(command: &str, args: &[String]) -> Result<()> {
    let mut options = HashMap::new();
    for pair in args.chunks(2) {
        if pair.len() != 2 || pair[1].trim().is_empty() {
            return Err("Input/recording option requires a nonempty value".into());
        }
        let key = pair[0].as_str();
        let valid = match command {
            "record-audio" => [
                "--input",
                "--output",
                "--seconds",
                "--sample-rate",
                "--channels",
            ]
            .contains(&key),
            "record-midi" => [
                "--input",
                "--output",
                "--device",
                "--bars",
                "--bpm",
                "--count-in",
                "--quantize",
                "--row",
                "--channel",
                "--sample-rate",
                "--channels",
            ]
            .contains(&key),
            "monitor-midi" => [
                "--input",
                "--device",
                "--seconds",
                "--sample-rate",
                "--channels",
                "--row",
                "--channel",
            ]
            .contains(&key),
            _ => false,
        };
        if !valid || options.insert(key, pair[1].as_str()).is_some() {
            return Err("Unknown or duplicate input/recording option".into());
        }
    }
    let mut app = Application::new()?;
    if command == "midi-inputs" {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &app.list_midi_inputs()?
                    .into_iter()
                    .map(|p| serde_json::json!({"id":p.id,"name":p.name}))
                    .collect::<Vec<_>>()
            )?
        );
        return Ok(());
    }
    if command == "audio-inputs" {
        println!("{}",serde_json::to_string_pretty(&app.list_audio_inputs()?.into_iter().map(|d|serde_json::json!({"id":d.id,"name":d.name,"isDefault":d.is_default,"configs":d.configs.into_iter().map(|c|serde_json::json!({"channels":c.channels,"minSampleRate":c.min_sample_rate,"maxSampleRate":c.max_sample_rate,"sampleFormat":c.sample_format})).collect::<Vec<_>>()})).collect::<Vec<_>>())?);
        return Ok(());
    }
    let input = options
        .get("--input")
        .ok_or("Select an explicit --input ID")?
        .to_string();
    let rate = number(&options, "--sample-rate", 48000_u32)?;
    let channels = number(
        &options,
        "--channels",
        if command == "record-audio" { 1_u16 } else { 2 },
    )?;
    let output = options.get("--output");
    if command != "monitor-midi" && output.is_none() {
        return Err("Recording requires --output NEW_PATH".into());
    }
    if command == "record-audio" {
        let seconds = number(&options, "--seconds", 3_u8)?;
        if !(1..=10).contains(&seconds) {
            return Err("Audio duration must be 1..10 seconds".into());
        }
        app.start_audio_capture(CaptureOptions {
            backend: Backend::Native,
            device_id: Some(input),
            path: output.unwrap().into(),
            sample_rate: rate,
            channels,
            max_frames: u64::from(rate) * u64::from(seconds),
        })?;
        loop {
            let s = app.recording_status()?.audio;
            if s.state != CaptureState::Recording {
                if s.state != CaptureState::Ready {
                    return Err(s
                        .error
                        .unwrap_or_else(|| "Audio capture failed".into())
                        .into());
                }
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"path":s.path,"frames":s.frames.to_string(),"sampleRate":s.sample_rate,"channels":s.channels,"peak":s.peak,"droppedSamples":s.dropped_samples.to_string(),"captureLatencyUs":s.capture_latency_us.map(|v|v.to_string())})
                    )?
                );
                return Ok(());
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    let bpm = number(&options, "--bpm", 120.0_f64)?;
    let tempo = Tempo::new(bpm)?;
    let bars = number(&options, "--bars", 4_u16)?;
    let count_in = number(&options, "--count-in", 0_u8)?;
    let grid = number(&options, "--quantize", 0_u32)?;
    let row = number(&options, "--row", 0_u8)?;
    let channel = options
        .get("--channel")
        .map(|s| s.parse::<u8>())
        .transpose()?
        .map(|c| {
            c.checked_sub(1)
                .filter(|v| *v < 16)
                .ok_or("Channel must be 1..16")
        })
        .transpose()?;
    let seconds = number(&options, "--seconds", 5_u8)?;
    if row >= 4
        || count_in > 4
        || ![0, 6, 12, 24, 48, 96].contains(&grid)
        || !(1..=30).contains(&seconds)
    {
        return Err("Invalid MIDI row/count-in/quantization/duration".into());
    }
    let mut piano = PianoRoll::default();
    piano.set_bars(bars)?;
    app.project_set_playback_mode(PlaybackMode::PianoRoll)?;
    app.project_set_tempo(bpm)?;
    app.set_piano_roll(piano)?;
    app.open_midi_monitor(PerformanceOpen {
        backend: Backend::Native,
        input_id: Some(input),
        output_id: options.get("--device").map(|s| s.to_string()),
        config: EngineConfig::new(rate, channels)?,
        tempo,
        mixer: MixerSettings::default(),
        row,
        channel,
    })?;
    if command == "monitor-midi" {
        thread::sleep(Duration::from_secs(u64::from(seconds)));
        let s = app.recording_status()?.midi;
        app.shutdown_audio()?;
        if s.input_failure != 0 || !s.connected {
            return Err("MIDI input failed or disconnected during monitoring".into());
        }
        println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({"received":s.received.to_string(),"ignored":s.ignored.to_string(),"invalid":s.invalid.to_string(),"lateEvents":s.snapshot.late_events.to_string(),"voiceRejections":s.snapshot.voice_rejections.to_string(),"inputFailure":s.input_failure})
            )?
        );
        return Ok(());
    }
    let accepted = app.start_midi_take(count_in)?;
    let deadline = Instant::now()
        + Duration::from_secs_f64((f64::from(bars) + f64::from(count_in)) * 4.0 * 60.0 / bpm + 5.0);
    loop {
        let s = app.recording_status()?.midi.snapshot;
        if s.take_id == accepted.command_id
            && matches!(s.state, TakeState::Ready | TakeState::Failed)
        {
            if s.state == TakeState::Failed {
                return Err(format!("MIDI take rejected: {:?}", s.issue).into());
            }
            break;
        }
        if Instant::now() >= deadline {
            return Err("MIDI take timed out".into());
        }
        thread::sleep(Duration::from_millis(20));
    }
    app.shutdown_audio()?;
    app.apply_midi_take(accepted.command_id, grid)?;
    app.save_project(std::path::Path::new(output.unwrap()), false)?;
    println!(
        "record-midi OK: row={row}, bars={bars}, bpm={bpm}, output={}",
        output.unwrap()
    );
    Ok(())
}
