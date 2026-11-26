use super::{
    piano_bench::{GAINS, Options, PANS, document, reference},
    sampler_native::{settled, wait},
    sequencer_bench::{Result, Workload},
};
use daw_app::{
    Application, AudioServiceState, Backend, EngineConfig, PlaybackMode, ServiceSnapshot,
    TransportState,
};
use std::time::Duration;
fn seed(app: &mut Application, workload: Workload, bpm: u64) -> Result<()> {
    app.set_piano_roll(document(workload)?)?;
    app.project_set_playback_mode(PlaybackMode::PianoRoll)?;
    app.project_set_tempo(bpm as f64 / 4.0)?;
    for row in 0..4 {
        app.mixer_set_channel(row, GAINS[row], PANS[row], false)?;
    }
    Ok(())
}
fn piano(s: &ServiceSnapshot) -> Result<daw_app::PianoSnapshot> {
    Ok(s.engine
        .and_then(|e| e.piano_roll)
        .ok_or("Missing piano state")?)
}
pub(super) fn fresh(s: &ServiceSnapshot) -> Result<()> {
    let p = piano(s)?;
    if s.engine
        .is_none_or(|e| e.transport != TransportState::Stopped)
        || p.completed
        || p.musical_frames != 0
        || p.active_voices != 0
        || p.attempted != 0
        || s.last_applied_command.is_some()
    {
        return Err("Fresh piano session restored old intent".into());
    }
    Ok(())
}
fn warm(app: &Application, advance: &mut impl FnMut(&Application) -> Result<()>) -> Result<()> {
    wait(app, advance, Duration::from_secs(4), |s| {
        Ok(s.callbacks >= 66)
    })?;
    Ok(())
}
pub(super) fn metrics(s: &ServiceSnapshot, silent: bool) -> Result<()> {
    let m = s.diagnostics.ok_or("Missing realtime metrics")?;
    if m.measured_callbacks == 0
        || m.measured_frames == 0
        || m.allocations != 0
        || m.deallocations != 0
        || m.allocated_bytes != 0
        || m.freed_bytes != 0
        || m.non_finite_samples != 0
        || m.deadline_misses != 0
        || !m.signal_peak.is_finite()
        || m.signal_peak > 1.000001
        || (silent && m.signal_peak != 0.0)
        || (!silent && m.signal_peak <= 0.0)
    {
        return Err(format!("Piano processing metrics failed: {m:?}").into());
    }
    Ok(())
}
fn stop(
    app: &Application,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let stopped = settled(
        app,
        app.transport_stop()?.command_id,
        TransportState::Stopped,
        advance,
    )?;
    let p = piano(&stopped)?;
    if p.whole_ticks != 0 || p.phase_numerator != 0 || p.completed || p.active_voices != 0 {
        return Err("Stop did not reset piano".into());
    }
    let observed = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= stopped.callbacks + 4)
    })?;
    if observed.mixer.is_none_or(|m| {
        m.meters.master.left != 0.0 || m.meters.master.right.is_some_and(|r| r != 0.0)
    }) {
        return Err("Stopped piano not silent".into());
    }
    Ok(observed)
}
pub(super) fn lifecycle(
    app: &mut Application,
    o: &Options,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let bpm = o.bpm.unwrap_or(509);
    let workload = o.workload.unwrap_or(Workload::Beat);
    let (_, expected) = reference(o.rate, o.channels, bpm, workload);
    warm(app, advance)?;
    settled(
        app,
        app.transport_play()?.command_id,
        TransportState::Playing,
        advance,
    )?;
    let initial = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(piano(s)?.musical_frames >= u64::from(o.rate) / 20)
    })?;
    let p = piano(&initial)?;
    if u128::from(p.whole_ticks) * p.phase_denominator + p.phase_numerator
        != u128::from(p.musical_frames) * u128::from(bpm) * (1_u128 << 46) * 96
    {
        return Err("Initial piano rational phase mismatch".into());
    }
    let paused = settled(
        app,
        app.transport_pause()?.command_id,
        TransportState::Paused,
        advance,
    )?;
    let frozen = piano(&paused)?;
    let still = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= paused.callbacks + 4)
    })?;
    if piano(&still)? != frozen {
        return Err("Paused piano advanced".into());
    }
    let next = if bpm == 1200 { 95.5 } else { 300.0 };
    let edit = app.project_set_tempo(next)?;
    settled(
        app,
        edit.accepted.ok_or("Missing tempo acceptance")?.command_id,
        TransportState::Paused,
        advance,
    )?;
    settled(
        app,
        app.signal_set_gain(0.4)?.command_id,
        TransportState::Paused,
        advance,
    )?;
    settled(
        app,
        app.transport_play()?.command_id,
        TransportState::Playing,
        advance,
    )?;
    let completed = wait(app, advance, Duration::from_secs(20), |s| {
        let p = piano(s)?;
        Ok(p.completed && p.active_voices == 0)
    })?;
    let p = piano(&completed)?;
    if p.whole_ticks != 384
        || p.phase_numerator != 0
        || (p.attempted, p.started, p.pool_full)
            != (expected.attempted, expected.started, expected.pool_full)
    {
        return Err(format!("Piano completion/reference mismatch {p:?}, {expected:?}").into());
    }
    let still = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= completed.callbacks + 4)
    })?;
    if piano(&still)? != p {
        return Err("Completed piano did not freeze".into());
    }
    stop(app, advance)
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let o = Options::parse(args, true)?;
    if !cfg!(feature = "native-audio") {
        return Err(daw_app::AudioError::new(
            daw_app::ErrorCode::NativeAudioDisabled,
            "piano-native-check requires rt-diagnostics/native-audio",
        )
        .into());
    }
    let mut app = Application::new()?;
    let workload = o.workload.unwrap_or(Workload::Beat);
    let bpm = o.bpm.unwrap_or(509);
    seed(&mut app, workload, bpm)?;
    let config = EngineConfig::new(o.rate, o.channels)?;
    let ready = app.initialize_piano_roll(config, o.device.clone())?;
    if ready.backend != Some(Backend::Native)
        || ready
            .output
            .as_ref()
            .is_none_or(|d| Some(&d.device_id) != o.device.as_ref())
    {
        return Err("Exact native output required; fallback forbidden".into());
    }
    fresh(&ready)?;
    println!(
        "piano-native-check starting: output={:?}, rate={}, channels={}, pattern={workload:?}, bpm={}; no WAV assets; metrics include stopped warmup and controls",
        ready.output,
        o.rate,
        o.channels,
        bpm as f64 / 4.0
    );
    let mut advance = |_: &Application| {
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    };
    let result = (|| -> Result<()> {
        let first = lifecycle(&mut app, &o, &mut advance)?;
        metrics(&first, workload == Workload::Empty)?;
        app.shutdown_audio()?;
        if app.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err("Piano shutdown retained session".into());
        }
        // A fresh beat proves the output path even when the initial graph was empty.
        seed(&mut app, Workload::Beat, bpm)?;
        fresh(&app.initialize_piano_roll(config, o.device.clone())?)?;
        warm(&app, &mut advance)?;
        settled(
            &app,
            app.transport_play()?.command_id,
            TransportState::Playing,
            &mut advance,
        )?;
        wait(&app, &mut advance, Duration::from_secs(3), |s| {
            Ok(s.diagnostics.is_some_and(|m| m.signal_peak > 0.0))
        })?;
        let second = stop(&app, &mut advance)?;
        metrics(&second, false)?;
        println!(
            "piano-native-check OK: first_metrics={:?}, reopen_metrics={:?}; independent note counts/lifecycle verified, listening not inferred",
            first.diagnostics, second.diagnostics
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
    #[test]
    fn manual_piano_lifecycle_verifies_workloads_layouts_and_fresh_reopen() {
        for channels in [1, 2] {
            for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                let mut app = Application::new().unwrap();
                let o = Options {
                    rate: 8000,
                    channels,
                    bpm: Some(509),
                    workload: Some(workload),
                    block: None,
                    device: Some("manual".into()),
                };
                seed(&mut app, workload, 509).unwrap();
                fresh(
                    &app.initialize_manual_piano_roll(EngineConfig::new(8000, channels).unwrap())
                        .unwrap(),
                )
                .unwrap();
                let mut advance =
                    |app: &Application| app.render_manual(127).map(|_| ()).map_err(|e| e.into());
                lifecycle(&mut app, &o, &mut advance).unwrap();
                app.shutdown_audio().unwrap();
                seed(&mut app, Workload::Beat, 509).unwrap();
                fresh(
                    &app.initialize_manual_piano_roll(EngineConfig::new(8000, channels).unwrap())
                        .unwrap(),
                )
                .unwrap();
            }
        }
    }
    #[test]
    fn disabled_native_fails_before_open() {
        if cfg!(feature = "native-audio") {
            return;
        }
        let error = run(&["--device".into(), "absent".into()])
            .unwrap_err()
            .to_string();
        assert!(error.contains("requires rt-diagnostics"));
    }
}
