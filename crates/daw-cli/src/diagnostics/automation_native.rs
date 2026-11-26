//! Hardware automation runner; shared piano transport protocol, additional independent curve checks.
use super::{
    automation_bench::{Curves, Options, document, points, value},
    piano_bench, piano_native,
    sequencer_bench::{Result, Workload},
};
use daw_app::{
    Application, AudioServiceState, Backend, EngineConfig, PlaybackMode, ServiceSnapshot,
    TransportState,
};
use std::time::Duration;

fn seed(app: &mut Application, workload: Workload, bpm: u64, curves: Curves) -> Result<()> {
    app.set_piano_roll(piano_bench::document(workload)?)?;
    app.set_automation(document(curves)?)?;
    app.project_set_playback_mode(PlaybackMode::PianoRoll)?;
    app.project_set_tempo(bpm as f64 / 4.0)?;
    for row in 0..4 {
        app.mixer_set_channel(
            row,
            piano_bench::GAINS[row],
            piano_bench::PANS[row],
            row == 3,
        )?;
    }
    Ok(())
}
struct Oracle {
    lanes: Vec<Vec<(u32, f64, daw_app::Curve)>>,
    observations: u64,
}
impl Oracle {
    fn new(curves: Curves) -> Self {
        Self {
            lanes: (0..8).map(|lane| points(curves, lane)).collect(),
            observations: 0,
        }
    }
    fn observe(&mut self, s: &ServiceSnapshot) -> Result<()> {
        let e = s.engine.ok_or("Missing engine")?;
        let a = e.automation.ok_or("Automation was not installed")?;
        let p = e.piano_roll.ok_or("Missing piano")?;
        if u64::from(a.whole_ticks) != p.whole_ticks
            || a.phase_numerator != p.phase_numerator
            || a.phase_denominator != p.phase_denominator
            || a.end_tick != 384
            || a.completed != p.completed
        {
            return Err(
                format!("Automation/native musical clock disagreement: {a:?}, {p:?}").into(),
            );
        }
        let phase = u128::from(a.whole_ticks) * a.phase_denominator + a.phase_numerator;
        let step = (e.tempo.bpm() * (1_u128 << 48) as f64) as u128 * 96;
        // Telemetry reports next position and last evaluated coefficients. During pause/release
        // evaluation can already be at the frozen position; accept either complete coefficient vector.
        let matches = |at| {
            (0..4).all(|row| {
                a.volume[row].is_some_and(|v| {
                    (v - value(&self.lanes[2 * row], at, a.phase_denominator)).abs() < 1e-10
                }) && a.pan[row].is_some_and(|v| {
                    (v - value(&self.lanes[2 * row + 1], at, a.phase_denominator)).abs() < 1e-10
                })
            })
        };
        if !matches(phase) && !matches(phase.saturating_sub(step)) {
            return Err(format!(
                "Native applied coefficients disagree with independent scan: {a:?}"
            )
            .into());
        }
        if let Some(m) = s.mixer {
            let peak = m.meters.channels[3];
            if peak.left != 0.0 || peak.right.is_some_and(|v| v != 0.0) {
                return Err("Automation overrode channel mute".into());
            }
        }
        self.observations += 1;
        Ok(())
    }
}
fn fresh(s: &ServiceSnapshot, oracle: &mut Oracle) -> Result<()> {
    piano_native::fresh(s)?;
    oracle.observe(s)?;
    let a = s.engine.unwrap().automation.unwrap();
    if a.whole_ticks != 0 || a.phase_numerator != 0 || a.completed {
        return Err("Reopened automation retained position".into());
    }
    Ok(())
}
fn lifecycle(
    app: &mut Application,
    o: &Options,
    advance: &mut impl FnMut(&Application) -> Result<()>,
) -> Result<ServiceSnapshot> {
    let curves = o.curves.unwrap_or(Curves::Dense);
    let mut oracle = Oracle::new(curves);
    fresh(&app.get_engine_snapshot()?, &mut oracle)?;
    let mut observed = |app: &Application| -> Result<()> {
        advance(app)?;
        oracle.observe(&app.get_engine_snapshot()?)?;
        Ok(())
    };
    let end = piano_native::lifecycle(app, &o.piano, &mut observed)?;
    oracle.observe(&end)?;
    if end
        .engine
        .is_none_or(|e| e.transport != TransportState::Stopped)
        || oracle.observations < 5
    {
        return Err("Incomplete automation lifecycle".into());
    }
    println!(
        "automation-observations: independent_coefficients={}, clocks=mapped_to_piano, muted_channel=3, final_automation={:?}",
        oracle.observations,
        end.engine.unwrap().automation
    );
    Ok(end)
}
pub(super) fn run(args: &[String]) -> Result<()> {
    let mut o = Options::parse(args, true)?;
    if !cfg!(feature = "native-audio") {
        return Err(daw_app::AudioError::new(
            daw_app::ErrorCode::NativeAudioDisabled,
            "automation-native-check requires rt-diagnostics/native-audio",
        )
        .into());
    }
    let curves = o.curves.unwrap_or(Curves::Dense);
    o.curves = Some(curves);
    let workload = o.piano.workload.unwrap_or(Workload::Dense);
    o.piano.workload = Some(workload);
    let bpm = o.piano.bpm.unwrap_or(509);
    let config = EngineConfig::new(o.piano.rate, o.piano.channels)?;
    let mut app = Application::new()?;
    seed(&mut app, workload, bpm, curves)?;
    let ready = app.initialize_piano_roll(config, o.piano.device.clone())?;
    if ready.backend != Some(Backend::Native)
        || ready
            .output
            .as_ref()
            .is_none_or(|d| Some(&d.device_id) != o.piano.device.as_ref())
    {
        return Err("Exact native output required; fallback forbidden".into());
    }
    println!(
        "automation-native-check starting: output={:?}, rate={}, channels={}, curves={curves:?}, pattern={workload:?}, bpm={}; automation enabled, mute channel3; metrics include stopped warmup/controls; listening not inferred",
        ready.output,
        o.piano.rate,
        o.piano.channels,
        bpm as f64 / 4.0
    );
    let mut advance = |_: &Application| {
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    };
    let result = (|| -> Result<()> {
        let first = lifecycle(&mut app, &o, &mut advance)?;
        piano_native::metrics(&first, workload == Workload::Empty)?;
        app.shutdown_audio()?;
        if app.get_engine_snapshot()?.state != AudioServiceState::Uninitialized {
            return Err("Automation shutdown retained session".into());
        }
        seed(&mut app, Workload::Beat, bpm, curves)?;
        o.piano.workload = Some(Workload::Beat);
        let reopened = app.initialize_piano_roll(config, o.piano.device.clone())?;
        if reopened.backend != ready.backend || reopened.output != ready.output {
            return Err("Automation reopen selected another output".into());
        }
        let second = lifecycle(&mut app, &o, &mut advance)?;
        piano_native::metrics(&second, false)?;
        println!(
            "automation-native-check OK: first_metrics={:?}, reopen_metrics={:?}; independent coefficients/clock/mute/lifecycle verified, listening not inferred",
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
    fn manual_runner_verifies_active_curves_controls_and_fresh_reopens() {
        for channels in [1, 2] {
            for curves in [Curves::Linear, Curves::Hold, Curves::Dense] {
                for workload in [Workload::Empty, Workload::Beat, Workload::Dense] {
                    let mut app = Application::new().unwrap();
                    let mut o = Options {
                        piano: piano_bench::Options {
                            rate: 8000,
                            channels,
                            bpm: Some(509),
                            workload: Some(workload),
                            block: None,
                            device: Some("manual".into()),
                        },
                        curves: Some(curves),
                    };
                    let config = EngineConfig::new(8000, channels).unwrap();
                    let mut advance = |app: &Application| {
                        app.render_manual(127).map(|_| ()).map_err(|e| e.into())
                    };
                    for next in [workload, Workload::Beat] {
                        seed(&mut app, next, 509, curves).unwrap();
                        o.piano.workload = Some(next);
                        app.initialize_manual_piano_roll(config).unwrap();
                        lifecycle(&mut app, &o, &mut advance).unwrap();
                        app.shutdown_audio().unwrap();
                    }
                }
            }
        }
    }
    #[test]
    fn offline_feature_rejects_native_before_device_open() {
        if cfg!(feature = "native-audio") {
            return;
        }
        assert!(
            run(&["--device".into(), "absent".into()])
                .unwrap_err()
                .to_string()
                .contains("requires rt-diagnostics")
        );
    }
}
