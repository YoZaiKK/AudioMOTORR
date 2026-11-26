use daw_domain::{Automation, AutomationPoint, Curve, PianoNote, PianoRoll};
use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerSettings, Tempo};
fn song() -> PianoRoll {
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    p.set_note(0, 0, PianoNote::new(69, 127, 0, 384).unwrap())
        .unwrap();
    p
}
fn document(curve: Curve) -> Automation {
    let mut a = Automation::default();
    a.set_enabled(true);
    for (lane, left, right) in [(0, 1.0, 0.25), (1, -1.0, 1.0)] {
        a.set_point(lane, 31, AutomationPoint::new(0, left, curve).unwrap())
            .unwrap();
        a.set_point(
            lane,
            0,
            AutomationPoint::new(384, right, Curve::Linear).unwrap(),
        )
        .unwrap();
    }
    a
}
fn engine(bpm: f64, channels: u16, a: Automation) -> AudioEngine {
    AudioEngine::with_piano_roll(
        EngineConfig::new(8000, channels).unwrap(),
        Tempo::new(bpm).unwrap(),
        MixerSettings::default(),
        song(),
    )
    .unwrap()
    .with_automation(a)
    .unwrap()
}
#[test]
fn automated_pcm_matches_independent_rational_volume_pan_reference_and_partitions() {
    for bpm in [20.0, 127.25, 300.0] {
        for channels in [1, 2] {
            for curve in [Curve::Linear, Curve::Hold] {
                let frames = (240.0_f64 * 8000.0 / bpm).ceil() as usize + 40;
                let mut dry = engine(bpm, channels, Automation::default());
                dry.apply_command(EngineCommand::Play);
                let mut reference = vec![0.0; frames * channels as usize];
                dry.render_interleaved(&mut reference).unwrap();
                let mut baseline = None;
                for block in [1, 127, 4096] {
                    let mut e = engine(bpm, channels, document(curve));
                    e.apply_command(EngineCommand::Play);
                    let mut pcm = vec![0.0; reference.len()];
                    for chunk in pcm.chunks_mut(block * channels as usize) {
                        e.render_interleaved(chunk).unwrap();
                    }
                    for (frame, (actual, original)) in pcm
                        .chunks_exact(channels as usize)
                        .zip(reference.chunks_exact(channels as usize))
                        .enumerate()
                    {
                        let fraction =
                            (frame as f64 * bpm * 96.0 / (8000.0 * 60.0) / 384.0).min(1.0);
                        let t = if curve == Curve::Hold && fraction < 1.0 {
                            0.0
                        } else {
                            fraction
                        };
                        let trim = 1.0 - 0.75 * t;
                        let pan = -1.0 + 2.0 * t;
                        for side in 0..channels as usize {
                            let balance = if channels == 1 {
                                1.0
                            } else if side == 0 {
                                1.0 - pan.max(0.0)
                            } else {
                                1.0 + pan.min(0.0)
                            };
                            let expected = f64::from(original[side]) * trim * balance;
                            assert!(
                                (f64::from(actual[side]) - expected).abs() < 2e-7,
                                "frame={frame} bpm={bpm}"
                            );
                        }
                    }
                    let observed = e.snapshot().automation.unwrap();
                    assert!(observed.completed);
                    assert_eq!(observed.whole_ticks, 384);
                    assert_eq!(observed.volume[0], Some(0.25));
                    assert_eq!(observed.pan[0], Some(1.0));
                    if let Some(expected) = &baseline {
                        assert_eq!(expected, &pcm);
                    } else {
                        baseline = Some(pcm);
                    }
                }
            }
        }
    }
}
#[test]
fn pause_freezes_curves_tempo_preserves_phase_stop_resets_and_disabled_is_legacy() {
    let mut e = engine(120.0, 2, document(Curve::Linear));
    e.apply_command(EngineCommand::Play);
    let mut scratch = [0.0; 254];
    e.render_interleaved(&mut scratch).unwrap();
    let before = e.snapshot().automation.unwrap();
    e.apply_command(EngineCommand::Pause);
    e.render_interleaved(&mut scratch).unwrap();
    let paused = e.snapshot().automation.unwrap();
    assert_eq!(paused.whole_ticks, before.whole_ticks);
    assert_eq!(paused.phase_numerator, before.phase_numerator);
    e.render_interleaved(&mut scratch).unwrap();
    assert_eq!(e.snapshot().automation, Some(paused));
    e.apply_command(EngineCommand::SetTempo(Tempo::new(95.5).unwrap()));
    assert_eq!(e.snapshot().automation, Some(paused));
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut scratch).unwrap();
    assert!(e.snapshot().automation.unwrap().whole_ticks >= paused.whole_ticks);
    e.apply_command(EngineCommand::Stop);
    e.render_interleaved(&mut scratch).unwrap();
    let reset = e.snapshot().automation.unwrap();
    assert_eq!(reset.whole_ticks, 0);
    assert_eq!(reset.phase_numerator, 0);
    assert_eq!(reset.volume[0], Some(1.0));
    let mut disabled = document(Curve::Linear);
    disabled.set_enabled(false);
    assert!(engine(120.0, 2, disabled).snapshot().automation.is_none());
}
