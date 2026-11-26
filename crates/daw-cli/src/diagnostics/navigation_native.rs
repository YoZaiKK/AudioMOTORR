use super::{
    navigation_bench::{curve, reference, verify_position},
    navigation_fixture as f, piano_native,
    sampler_native::{settled, wait},
    sequencer_bench::{Result, Workload},
    sequencer_native,
};
use daw_app::{
    Application, AudioServiceState, Backend, EngineConfig, NavigationError, PlaybackMode,
    ServiceSnapshot, TransportState,
};
use std::time::Duration;
fn seed(app: &mut Application, o: &f::Options) -> Result<()> {
    let source = o.source.unwrap_or(f::Source::Piano);
    app.set_automation(f::automation())?;
    match source {
        f::Source::Piano => {
            app.set_piano_roll(f::piano())?;
            app.project_set_playback_mode(PlaybackMode::PianoRoll)?;
        }
        f::Source::Arrangement => {
            let (c, a) = f::arrangement();
            app.launcher_set_document(c)?;
            app.set_arrangement(a)?;
            app.project_set_playback_mode(PlaybackMode::Arrangement)?;
        }
    }
    app.set_loop_settings(o.range.unwrap_or(f::Range::Offset).settings())?;
    app.project_set_tempo(o.bpm.unwrap_or(509) as f64 / 4.0)?;
    for (row, gain) in f::GAINS.into_iter().enumerate() {
        app.mixer_set_channel(row, gain, 0.0, row == 3)?;
    }
    Ok(())
}
fn initialize(app: &mut Application, o: &f::Options, manual: bool) -> Result<ServiceSnapshot> {
    let config = EngineConfig::new(o.rate, o.channels)?;
    if o.source.unwrap_or(f::Source::Piano) == f::Source::Piano {
        return Ok(if manual {
            app.initialize_manual_piano_roll(config)?
        } else {
            app.initialize_piano_roll(config, o.device.clone())?
        });
    }
    let assets = sequencer_native::Options {
        directory: o
            .directory
            .clone()
            .ok_or("Arrangement requires --input-dir")?,
        device: o.device.clone().unwrap_or_default(),
        config,
        workload: Workload::Beat,
        numerator: o.bpm.unwrap_or(509),
        bars: 1,
    };
    let (id, metadata) = sequencer_native::prepare(app, &assets)?;
    println!("navigation-preparation: source=Arrangement, metadata={metadata:?}");
    Ok(if manual {
        app.initialize_manual_arrangement(id, app.get_arrangement())?
    } else {
        app.initialize_arrangement(id, app.get_arrangement(), o.device.clone())?
    })
}
fn nav(s: &ServiceSnapshot) -> Result<daw_app::NavigationSnapshot> {
    Ok(s.engine
        .and_then(|e| e.navigation)
        .ok_or("Missing navigation state")?)
}
fn attempted(s: &ServiceSnapshot) -> Result<u64> {
    Ok(if let Some(p) = s.engine.and_then(|e| e.piano_roll) {
        p.attempted
    } else {
        s.arrangement
            .ok_or("Missing arrangement")?
            .counters
            .attempted
    })
}
fn observe(s: &ServiceSnapshot) -> Result<()> {
    let n = nav(s)?;
    let e = s.engine.unwrap();
    let a = e.automation.ok_or("Missing wrapped automation")?;
    let phase = u128::from(n.whole_ticks) * n.phase_denominator + n.phase_numerator;
    if u128::from(a.whole_ticks) * a.phase_denominator + a.phase_numerator != phase {
        return Err("Navigation/automation phases disagree".into());
    }
    if let Some(p) = e.piano_roll {
        if u128::from(p.whole_ticks) * p.phase_denominator + p.phase_numerator != phase {
            return Err("Piano/navigation phases disagree".into());
        }
    } else {
        let p = s.arrangement.ok_or("Missing arrangement")?;
        if (u128::from(p.whole_steps) * p.phase_denominator + p.phase_numerator) * 96 != phase {
            return Err("Arrangement/navigation phases disagree".into());
        }
    }
    let step = (e.tempo.bpm() * (1_u128 << 48) as f64) as u128 * 96;
    let matches = |at| {
        (0..4).all(|row| {
            a.volume[row]
                .is_some_and(|v| (v - curve(row * 2, at, n.phase_denominator)).abs() < 1e-10)
                && a.pan[row].is_some_and(|v| {
                    (v - curve(row * 2 + 1, at, n.phase_denominator)).abs() < 1e-10
                })
        })
    };
    if !matches(phase) && !matches(phase.saturating_sub(step)) {
        return Err(format!(
            "Applied looped coefficients differ from independent reference: {a:?}"
        )
        .into());
    }
    let peak = s.mixer.ok_or("Missing navigation mixer")?.meters.channels[3];
    if peak.left != 0.0 || peak.right.is_some_and(|v| v != 0.0) {
        return Err("Looping bypassed mute".into());
    }
    Ok(())
}
fn fresh(s: &ServiceSnapshot, o: &f::Options) -> Result<()> {
    observe(s)?;
    let n = nav(s)?;
    let e = s.engine.unwrap();
    if n.whole_ticks != 0
        || n.phase_numerator != 0
        || n.wraps != 0
        || n.last_seek.is_some()
        || n.settings != o.range.unwrap_or(f::Range::Offset).settings()
        || e.transport != TransportState::Stopped
        || e.requested_transport != TransportState::Stopped
        || attempted(s)? != 0
        || s.last_applied_command.is_some()
    {
        return Err("Fresh navigation retained previous state".into());
    }
    Ok(())
}
fn seek(
    app: &Application,
    tick: u32,
    expected: Option<NavigationError>,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let id = app.transport_seek(tick)?.command_id;
    let s = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(nav(s)?.last_seek.is_some_and(|r| r.command_id == id))
    })?;
    let r = nav(&s)?.last_seek.unwrap();
    if r.result.err() != expected {
        return Err(format!("Seek outcome mismatch {r:?}").into());
    }
    observe(&s)?;
    println!("navigation-seek: {r:?}");
    Ok(s)
}
fn verify_run(
    s: &ServiceSnapshot,
    o: &f::Options,
    bpm: u64,
    frames_before: u64,
    events_before: u64,
    wraps_before: u64,
    seek_entry: bool,
) -> Result<()> {
    let frames = s
        .engine
        .unwrap()
        .transport_frames
        .checked_sub(frames_before)
        .ok_or("Transport regressed")?;
    let (_, mut expected) = reference(
        o.source.unwrap_or(f::Source::Piano),
        o.range.unwrap_or(f::Range::Offset),
        o.rate,
        o.channels,
        bpm,
        frames as usize,
        seek_entry,
    );
    expected.wraps += wraps_before;
    verify_position(nav(s)?, expected, o.rate)?;
    if attempted(s)? != events_before + expected.attempted {
        return Err(format!(
            "Native note oracle differs: observed={}, expected={}",
            attempted(s)?,
            events_before + expected.attempted
        )
        .into());
    }
    observe(s)?;
    Ok(())
}
fn lifecycle(
    app: &mut Application,
    o: &f::Options,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    fresh(&app.get_engine_snapshot()?, o)?;
    wait(app, advance, Duration::from_secs(4), |s| {
        Ok(s.callbacks >= 66)
    })?;
    settled(
        app,
        app.transport_play()?.command_id,
        TransportState::Playing,
        advance,
    )?;
    let first = wait(app, advance, Duration::from_secs(20), |s| {
        Ok(nav(s)?.wraps >= 3)
    })?;
    verify_run(&first, o, o.bpm.unwrap_or(509), 0, 0, 0, false)?;
    seek(app, 0, Some(NavigationError::TransportBusy), advance)?;
    let paused = settled(
        app,
        app.transport_pause()?.command_id,
        TransportState::Paused,
        advance,
    )?;
    let frozen = nav(&paused)?;
    let later = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= paused.callbacks + 4)
    })?;
    if nav(&later)? != frozen {
        return Err("Paused navigation advanced".into());
    }
    observe(&later)?;
    let endpoint = seek(app, 384, None, advance)?;
    if nav(&endpoint)?.whole_ticks != 384
        || endpoint.engine.unwrap().transport != TransportState::Paused
    {
        return Err("Endpoint seek changed playback intent".into());
    }
    let reset = seek(app, 0, None, advance)?;
    if nav(&reset)?.whole_ticks != 0 || reset.engine.unwrap().transport != TransportState::Paused {
        return Err("Paused seek did not reset phase without autoplay".into());
    }
    let next = if o.bpm.unwrap_or(509) == 1200 {
        382
    } else {
        1200
    };
    let edited = app.project_set_tempo(next as f64 / 4.0)?;
    let after = settled(
        app,
        edited.accepted.ok_or("Missing tempo receipt")?.command_id,
        TransportState::Paused,
        advance,
    )?;
    if nav(&after)? != nav(&reset)? {
        return Err("Tempo changed paused phase".into());
    }
    let wraps = nav(&after)?.wraps;
    let frames = after.engine.unwrap().transport_frames;
    let events = attempted(&after)?;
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
    let resumed = wait(app, advance, Duration::from_secs(20), |s| {
        Ok(nav(s)?.wraps >= wraps + 3)
    })?;
    verify_run(&resumed, o, next, frames, events, wraps, true)?;
    let stopped = settled(
        app,
        app.transport_stop()?.command_id,
        TransportState::Stopped,
        advance,
    )?;
    let n = nav(&stopped)?;
    if n.whole_ticks != 0 || n.phase_numerator != 0 || n.wraps != 0 {
        return Err("Stop did not reset navigation".into());
    }
    let silent = wait(app, advance, Duration::from_secs(3), |s| {
        Ok(s.callbacks >= stopped.callbacks + 4)
    })?;
    let m = silent.mixer.unwrap().meters.master;
    if m.left != 0.0 || m.right.is_some_and(|v| v != 0.0) {
        return Err("Stopped navigation not silent".into());
    }
    observe(&silent)?;
    println!(
        "navigation-lifecycle OK: source={:?}, range={:?}, first_wraps={}, resumed_wraps={}, first_attempted={}, resumed_attempted={}, final={:?}",
        o.source,
        o.range,
        nav(&first)?.wraps,
        nav(&resumed)?.wraps,
        attempted(&first)?,
        attempted(&resumed)?,
        nav(&silent)?
    );
    Ok(silent)
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let mut o = f::Options::parse(args, true)?;
    o.source = Some(o.source.unwrap_or(f::Source::Piano));
    o.range = Some(o.range.unwrap_or(f::Range::Offset));
    if !cfg!(feature = "native-audio") {
        return Err(daw_app::AudioError::new(
            daw_app::ErrorCode::NativeAudioDisabled,
            "navigation-native-check requires rt-diagnostics/native-audio",
        )
        .into());
    }
    let mut app = Application::new()?;
    seed(&mut app, &o)?;
    let ready = initialize(&mut app, &o, false)?;
    if ready.backend != Some(Backend::Native)
        || ready
            .output
            .as_ref()
            .is_none_or(|d| Some(&d.device_id) != o.device.as_ref())
    {
        return Err("Exact navigation output required; no fallback".into());
    }
    println!(
        "navigation-native-check starting: output={:?}, config={:?}, source={:?}, range={:?}, bpm={}; looping/automation enabled; metrics include stopped warmup and controls",
        ready.output,
        ready.engine.unwrap().config,
        o.source,
        o.range,
        o.bpm.unwrap_or(509) as f64 / 4.0
    );
    let mut advance = |_: &Application| {
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    };
    let result = (|| -> Result<()> {
        let first = lifecycle(&mut app, &o, &mut advance)?;
        piano_native::metrics(&first, false)?;
        app.shutdown_audio()?;
        if app.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err("Navigation close retained session".into());
        }
        seed(&mut app, &o)?;
        let reopened = initialize(&mut app, &o, false)?;
        if reopened.backend != ready.backend || reopened.output != ready.output {
            return Err("Navigation reopen changed output".into());
        }
        let second = lifecycle(&mut app, &o, &mut advance)?;
        piano_native::metrics(&second, false)?;
        println!(
            "navigation-native-check OK: first_metrics={:?}, reopen_metrics={:?}; independent phase/event/coefficient checks passed; listening not inferred",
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
    fn manual_navigation_protocol_checks_sources_ranges_layouts_and_reopen() {
        use super::super::sampler_native::{fixtures, sample_files::SampleFiles};
        for channels in [1, 2] {
            let files = SampleFiles::new();
            for name in ["kick.wav", "snare.wav", "hat.wav", "accent.wav"] {
                let mut bytes = fixtures::wav(
                    3,
                    32,
                    channels,
                    &0.1_f32.to_le_bytes().repeat(800 * channels as usize),
                    false,
                );
                bytes[24..28].copy_from_slice(&8000_u32.to_le_bytes());
                bytes[28..32].copy_from_slice(&(8000_u32 * u32::from(channels) * 4).to_le_bytes());
                files.write(name, &bytes);
            }
            for source in [f::Source::Piano, f::Source::Arrangement] {
                for range in [f::Range::Beat, f::Range::Offset, f::Range::Short] {
                    let o = f::Options {
                        source: Some(source),
                        range: Some(range),
                        bpm: Some(509),
                        block: None,
                        rate: 8000,
                        channels,
                        seconds: 2,
                        device: Some("manual".into()),
                        directory: Some(files.0.clone()),
                    };
                    let mut app = Application::new().unwrap();
                    let mut advance = |app: &Application| {
                        app.render_manual(127).map(|_| ()).map_err(|e| e.into())
                    };
                    for _ in 0..2 {
                        seed(&mut app, &o).unwrap();
                        initialize(&mut app, &o, true).unwrap();
                        lifecycle(&mut app, &o, &mut advance).unwrap();
                        app.shutdown_audio().unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn disabled_navigation_native_fails_before_open() {
        if !cfg!(feature = "native-audio") {
            assert!(
                run(&["--device".into(), "absent".into()])
                    .unwrap_err()
                    .to_string()
                    .contains("requires rt-diagnostics")
            );
        }
    }
}
