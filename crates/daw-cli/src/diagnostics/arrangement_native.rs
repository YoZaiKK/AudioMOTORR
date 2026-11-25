//! Explicit-device finite arrangement lifecycle; also exercised with manual audio.
use super::{
    arrangement_bench::{document, launcher, placements},
    sampler_native::{check_metrics, settled, wait},
    sequencer_bench::{Result, Workload, boundary},
    sequencer_native::{Options, prepare, silence_check},
};
use daw_app::{
    Application, AudioServiceState, Backend, PlaybackMode, ServiceSnapshot, TransportState,
};
use std::time::Duration;

fn options(args: &[String]) -> Result<Options> {
    let mut converted = Vec::new();
    let mut pairs = args.chunks_exact(2);
    for pair in &mut pairs {
        match pair[0].as_str() {
            "--sections" => {
                converted.push("--bars".into());
                converted.push(pair[1].clone());
            }
            "--bars" => {
                return Err(
                    "Use --sections 1..2 (four bars each) for arrangement native checks".into(),
                );
            }
            _ => converted.extend_from_slice(pair),
        }
    }
    if !pairs.remainder().is_empty() {
        return Err("Missing arrangement native option value".into());
    }
    Options::parse(&converted)
}
fn seed(app: &mut Application, o: &Options) -> Result<()> {
    app.launcher_set_document(launcher(o.workload))?;
    let document = document(&app.get_launcher_settings().launcher, o.bars * 4)?;
    app.set_arrangement(document)?;
    app.project_set_playback_mode(PlaybackMode::Arrangement)?;
    app.project_set_tempo(o.numerator as f64 / 4.0)?;
    for row in 0..4 {
        app.mixer_set_channel(row, 0.25, 0.0, false)?;
    }
    Ok(())
}
fn fresh(s: &ServiceSnapshot) -> Result<()> {
    let a = s.arrangement.ok_or("Missing arrangement session")?;
    if s.engine
        .is_none_or(|e| e.transport != TransportState::Stopped)
        || a.completed
        || a.musical_frames != 0
        || a.counters != Default::default()
        || a.active.iter().any(Option::is_some)
        || s.last_applied_command.is_some()
    {
        return Err("Fresh arrangement restored old playback intent".into());
    }
    Ok(())
}
fn log(label: &str, s: &ServiceSnapshot) {
    println!(
        "arrangement-native-phase: label={label}, sequence={}, applied_id={:?}, output={:?}, engine={:?}, arrangement={:?}, sampler={:?}, metrics={:?}",
        s.sequence,
        s.last_applied_command,
        s.output,
        s.engine,
        s.arrangement,
        s.sampler,
        s.diagnostics
    );
}
fn stop(
    app: &Application,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let s = settled(
        app,
        app.transport_stop()?.command_id,
        TransportState::Stopped,
        advance,
    )?;
    let a = s.arrangement.ok_or("Missing stopped arrangement")?;
    if a.completed
        || a.whole_steps != 0
        || a.musical_frames != 0
        || a.last_boundary.is_some()
        || s.sampler.is_none_or(|v| v.active_voices != 0)
    {
        return Err("Arrangement Stop did not reset and clear voices".into());
    }
    let s = wait(app, advance, Duration::from_secs(3), |v| {
        Ok(v.callbacks >= s.callbacks + 2)
    })?;
    silence_check(&s)?;
    log("stop-reset", &s);
    Ok(s)
}
fn lifecycle(
    app: &mut Application,
    o: &Options,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let warm = wait(app, advance, Duration::from_secs(15), |s| {
        Ok(s.callbacks >= 66)
    })?;
    log("warmup-stopped", &warm);
    settled(
        app,
        app.transport_play()?.command_id,
        TransportState::Playing,
        advance,
    )?;
    let initial = wait(app, advance, Duration::from_secs(15), |s| {
        Ok(s.arrangement
            .is_some_and(|a| a.musical_frames >= boundary(5, o.numerator, o.config.sample_rate())))
    })?;
    let a = initial.arrangement.unwrap();
    let den = u64::from(o.config.sample_rate()) * 60;
    if a.whole_steps != a.musical_frames * o.numerator / den
        || a.phase_numerator != u128::from(a.musical_frames * o.numerator % den) * (1 << 46)
    {
        return Err("Initial arrangement phase differs from rational reference".into());
    }
    log("initial-playing", &initial);
    let paused = settled(
        app,
        app.transport_pause()?.command_id,
        TransportState::Paused,
        advance,
    )?;
    let frozen = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= paused.callbacks + 3)
    })?;
    if frozen.arrangement != paused.arrangement {
        return Err("Pause advanced the arrangement clock".into());
    }
    let edit = app.project_set_tempo(if o.numerator == 382 { 127.25 } else { 95.5 })?;
    let changed = settled(
        app,
        edit.accepted.ok_or("Missing tempo acceptance")?.command_id,
        TransportState::Paused,
        advance,
    )?;
    if changed.arrangement != paused.arrangement {
        return Err("Paused tempo edit changed musical phase".into());
    }
    log("paused-tempo", &changed);
    settled(
        app,
        app.transport_play()?.command_id,
        TransportState::Playing,
        advance,
    )?;
    let done = wait(app, advance, Duration::from_secs(60), |s| {
        Ok(s.arrangement.is_some_and(|a| a.completed)
            && s.sampler.is_some_and(|v| v.active_voices == 0))
    })?;
    let a = done.arrangement.unwrap();
    let bars = o.bars * 4;
    let (mut attempted, mut missing) = (0, 0);
    for ordinal in 0..bars * 16 {
        for row in 0..4 {
            if let Some((_, _, clip, _, _)) =
                placements(bars).into_iter().find(|(r, _, _, start, len)| {
                    *r == row && (*start * 16..(*start + *len) * 16).contains(&ordinal)
                })
                && o.workload.enabled(row, (ordinal % 16) as usize)
            {
                attempted += 1;
                if row == 3 && clip == 15 {
                    missing += 1;
                }
            }
        }
    }
    if a.whole_steps != bars * 16
        || a.phase_numerator != 0
        || a.counters.boundaries != bars * 16 + 1
        || a.counters.attempted != attempted
        || a.counters.missing_asset != missing
        || a.counters.started + a.counters.pool_full + missing != attempted
    {
        return Err("Completed arrangement counters differ from placement reference".into());
    }
    log("completed-natural-tails", &done);
    let later = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= done.callbacks + 3)
    })?;
    if later.arrangement != done.arrangement {
        return Err("Completed arrangement repeated notes or advanced its clock".into());
    }
    if o.workload == Workload::Empty {
        let id = app.trigger_sample(0, 0.25)?.command_id;
        wait(app, advance, Duration::from_secs(3), |s| {
            Ok(s.sampler
                .and_then(|v| v.last_trigger)
                .is_some_and(|r| r.command_id == id && r.result.is_ok()))
        })?;
        wait(app, advance, Duration::from_secs(3), |s| {
            Ok(s.diagnostics.is_some_and(|m| m.signal_peak > 0.0)
                || s.mixer.is_some_and(|m| m.meters.master.left > 0.0))
        })?;
    }
    stop(app, advance)
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let o = options(args)?;
    if !cfg!(feature = "native-audio") {
        return Err(daw_app::AudioError::new(
            daw_app::ErrorCode::NativeAudioDisabled,
            "arrangement-native-check requires rt-diagnostics/native-audio",
        )
        .into());
    }
    let mut app = Application::new()?;
    seed(&mut app, &o)?;
    let (id, metadata) = prepare(&mut app, &o)?;
    let ready = app.initialize_project_sampler(id, Some(o.device.clone()))?;
    if ready.backend != Some(Backend::Native)
        || ready
            .output
            .as_ref()
            .is_none_or(|s| s.device_id != o.device)
    {
        return Err("Expected exact native arrangement device; fallback forbidden".into());
    }
    fresh(&ready)?;
    println!(
        "arrangement-native-check starting: source=arranged_sampler, input={:?}, prepared={metadata:?}, output={:?}, pattern={:?}, bpm={}, bars={}; metrics include stopped warmup and control phases",
        o.directory,
        ready.output,
        o.workload,
        o.numerator as f64 / 4.0,
        o.bars * 4
    );
    let mut advance = |_: &Application| {
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    };
    let result = (|| -> Result<()> {
        let measured = lifecycle(&mut app, &o, &mut advance)?;
        check_metrics(&measured)?;
        app.shutdown_audio()?;
        if app.get_engine_snapshot()?.state != AudioServiceState::Uninitialized
            || app.get_arrangement_status()?.installed.is_some()
        {
            return Err("Shutdown retained arrangement state".into());
        }
        let (id, same) = prepare(&mut app, &o)?;
        if same != metadata {
            return Err("Prepared assets changed on reopen".into());
        }
        let fresh_state = app.initialize_project_sampler(id, Some(o.device.clone()))?;
        fresh(&fresh_state)?;
        wait(&app, &mut advance, Duration::from_secs(15), |s| {
            Ok(s.callbacks >= 66)
        })?;
        settled(
            &app,
            app.transport_play()?.command_id,
            TransportState::Playing,
            &mut advance,
        )?;
        app.trigger_sample(0, 0.25)?;
        wait(&app, &mut advance, Duration::from_secs(3), |s| {
            Ok(s.diagnostics.is_some_and(|m| m.signal_peak > 0.0))
        })?;
        let reopened = stop(&app, &mut advance)?;
        check_metrics(&reopened)?;
        println!(
            "arrangement-native-check OK: first_metrics={:?}, reopen_metrics={:?}; processing verified, listening not inferred",
            measured.diagnostics, reopened.diagnostics
        );
        Ok(())
    })();
    let closed = app.shutdown_audio();
    result?;
    closed?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::sampler_native::{fixtures, sample_files};
    #[test]
    fn manual_wav_arrangement_lifecycle_covers_workloads_channels_and_reopen() {
        for channels in [1, 2] {
            let files = sample_files::SampleFiles::new();
            for name in ["kick.wav", "snare.wav", "hat.wav", "accent.wav"] {
                files.write(
                    name,
                    &fixtures::wav(
                        3,
                        32,
                        channels,
                        &0.25_f32.to_le_bytes().repeat(channels as usize * 2400),
                        false,
                    ),
                );
            }
            for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                let o = Options {
                    directory: files.0.clone(),
                    device: "manual".into(),
                    config: daw_app::EngineConfig::new(48000, channels).unwrap(),
                    workload,
                    numerator: 1200,
                    bars: 1,
                };
                let mut app = Application::new().unwrap();
                seed(&mut app, &o).unwrap();
                let (id, _) = prepare(&mut app, &o).unwrap();
                fresh(&app.initialize_manual_project_sampler(id).unwrap()).unwrap();
                let mut advance = |app: &Application| {
                    app.render_manual(4096)?;
                    Ok(())
                };
                lifecycle(&mut app, &o, &mut advance).unwrap();
                app.shutdown_audio().unwrap();
                let (id, _) = prepare(&mut app, &o).unwrap();
                fresh(&app.initialize_manual_project_sampler(id).unwrap()).unwrap();
                app.shutdown_audio().unwrap();
            }
        }
    }
    #[test]
    fn parser_rejects_implicit_device_and_invalid_sections() {
        for args in [
            vec!["--input-dir", "x"],
            vec!["--input-dir", "x", "--device", "x", "--sections", "3"],
            vec!["--input-dir", "x", "--device", "x", "--bars", "4"],
        ] {
            assert!(options(&args.into_iter().map(String::from).collect::<Vec<_>>()).is_err());
        }
    }
    #[cfg(not(feature = "native-audio"))]
    #[test]
    fn disabled_native_fails_before_file_io() {
        assert!(
            run(&["--input-dir", "nonexistent", "--device", "explicit"].map(String::from))
                .unwrap_err()
                .downcast_ref::<daw_app::AudioError>()
                .is_some_and(|e| e.code == daw_app::ErrorCode::NativeAudioDisabled)
        );
    }
}
