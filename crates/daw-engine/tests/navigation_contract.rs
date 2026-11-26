use daw_domain::{
    Arrangement, Automation, AutomationPoint, Clip, ClipLauncher, ClipRegion, Curve, LoopSettings,
    PianoNote, PianoRoll,
};
use daw_engine::{
    AudioEngine, EngineCommand, EngineConfig, Gain, MixerSettings, NavigationError, SampleBank,
    SampleBuffer, Tempo, TransportState,
};
fn song() -> PianoRoll {
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    p.set_note(0, 0, PianoNote::new(69, 127, 0, 96).unwrap())
        .unwrap();
    p
}
fn automation() -> Automation {
    let mut a = Automation::default();
    a.set_enabled(true);
    for (lane, x, y) in [(0, 1.0, 0.25), (1, -1.0, 1.0)] {
        a.set_point(lane, 31, AutomationPoint::new(0, x, Curve::Linear).unwrap())
            .unwrap();
        a.set_point(lane, 0, AutomationPoint::new(96, y, Curve::Hold).unwrap())
            .unwrap();
    }
    a
}
fn engine(rate: u32, channels: u16, bpm: f64, looped: bool) -> AudioEngine {
    AudioEngine::with_piano_roll(
        EngineConfig::new(rate, channels).unwrap(),
        Tempo::new(bpm).unwrap(),
        MixerSettings::default(),
        song(),
    )
    .unwrap()
    .with_automation(automation())
    .unwrap()
    .with_loop_settings(LoopSettings::new(looped, 0, 96).unwrap())
    .unwrap()
}
#[test]
fn exact_loops_match_independent_sine_curve_fades_and_partitions_without_drift() {
    for rate in [8000_u32, 48000] {
        for channels in [1, 2] {
            for numerator in [382_u64, 509, 1200] {
                let frames = rate as usize * 3;
                let fade = rate.div_ceil(200) as u64;
                let mut baseline = None;
                for block in [1, 127, 4096] {
                    let mut e = engine(rate, channels, numerator as f64 / 4.0, true);
                    e.apply_command(EngineCommand::Play);
                    let mut pcm = vec![0.0; frames * channels as usize];
                    for chunk in pcm.chunks_mut(block * channels as usize) {
                        e.render_interleaved(chunk).unwrap();
                    }
                    for (f, frame) in pcm.chunks_exact(channels as usize).enumerate() {
                        let total = f as u64 * numerator;
                        let span = u64::from(rate) * 240;
                        let cycle = total / span;
                        let phase = total % span;
                        let first = (cycle * span).div_ceil(numerator);
                        let age = f as u64 - first;
                        let attack = ((age + 1) as f64 / fade as f64).min(1.0);
                        let source = (std::f64::consts::TAU * 440.0 * age as f64 / f64::from(rate))
                            .sin() as f32
                            * attack as f32;
                        let t = phase as f64 / span as f64;
                        let trim = (1.0 - 0.75 * t) as f32;
                        let pan = -1.0 + 2.0 * t;
                        let enter = if cycle == 0 { 1.0 } else { attack };
                        let leave =
                            ((span - phase).div_ceil(numerator) as f64 / fade as f64).min(1.0);
                        let master = ((f as f64 + 1.0) / fade as f64).min(1.0) as f32
                            * enter.min(leave) as f32;
                        for (side, actual) in frame.iter().enumerate() {
                            let balance = if channels == 1 {
                                1.0
                            } else if side == 0 {
                                (1.0 - pan.max(0.0)) as f32
                            } else {
                                (1.0 + pan.min(0.0)) as f32
                            };
                            let expected = source * trim * balance / 16.0 * master;
                            assert!(
                                (*actual - expected).abs() < 5e-7,
                                "rate={rate} bpm={numerator}/4 block={block} f={f} actual={} expected={expected}",
                                actual
                            );
                        }
                    }
                    let n = e.snapshot().navigation.unwrap();
                    let total = frames as u128 * u128::from(numerator) * 96;
                    assert_eq!(n.wraps, (total / (u128::from(rate) * 240 * 96)) as u64);
                    let expected = total % (u128::from(rate) * 240 * 96);
                    let observed =
                        u128::from(n.whole_ticks) * n.phase_denominator + n.phase_numerator;
                    assert_eq!(observed / (1_u128 << 46), expected);
                    assert_eq!(
                        e.snapshot().piano_roll.unwrap().attempted,
                        n.wraps + u64::from(n.phase_numerator != 0 || n.whole_ticks != 0)
                    );
                    if let Some(ref old) = baseline {
                        assert_eq!(old, &pcm);
                    } else {
                        baseline = Some(pcm);
                    }
                }
            }
        }
    }
}
#[test]
fn seeks_reject_busy_atomically_discard_prior_notes_and_align_automation() {
    let mut e = engine(8000, 2, 127.25, false);
    let before = e.snapshot();
    assert_eq!(e.seek_tick(385), Err(NavigationError::OutOfRange));
    assert_eq!(e.snapshot(), before);
    e.seek_tick(48).unwrap();
    assert_eq!(e.snapshot().navigation.unwrap().whole_ticks, 48);
    assert_eq!(e.snapshot().automation.unwrap().volume[0], Some(0.625));
    e.apply_command(EngineCommand::Play);
    let busy = e.snapshot();
    assert_eq!(e.seek_tick(0), Err(NavigationError::TransportBusy));
    assert_eq!(e.snapshot(), busy);
    let mut out = [1.0; 254];
    e.render_interleaved(&mut out).unwrap();
    assert!(out.iter().all(|v| *v == 0.0));
    e.apply_command(EngineCommand::Pause);
    assert_eq!(e.seek_tick(0), Err(NavigationError::TransportBusy));
    e.render_interleaved(&mut out).unwrap();
    let paused = e.snapshot().navigation.unwrap();
    e.render_interleaved(&mut out).unwrap();
    assert_eq!(e.snapshot().navigation, Some(paused));
    e.apply_seek(12, 0);
    assert!(
        e.snapshot()
            .navigation
            .unwrap()
            .last_seek
            .unwrap()
            .result
            .is_ok()
    );
    assert_eq!(e.snapshot().transport, TransportState::Paused);
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut out).unwrap();
    assert!(out.iter().any(|v| *v != 0.0));
    e.apply_command(EngineCommand::Stop);
    e.render_interleaved(&mut out).unwrap();
    assert_eq!(e.snapshot().navigation.unwrap().whole_ticks, 0);
    assert_eq!(e.snapshot().navigation.unwrap().wraps, 0);
    let mut a = engine(8000, 1, 120.0, false);
    let mut b = AudioEngine::with_piano_roll(
        EngineConfig::new(8000, 1).unwrap(),
        Tempo::default(),
        MixerSettings::default(),
        song(),
    )
    .unwrap()
    .with_automation(automation())
    .unwrap();
    a.apply_command(EngineCommand::Play);
    b.apply_command(EngineCommand::Play);
    let (mut x, mut y) = (vec![0.0; 17000], vec![0.0; 17000]);
    a.render_interleaved(&mut x).unwrap();
    b.render_interleaved(&mut y).unwrap();
    assert_eq!(x, y);
    assert_eq!(
        AudioEngine::new(EngineConfig::new(8000, 1).unwrap(), Tempo::default()).seek_tick(0),
        Err(NavigationError::NoFiniteSong)
    );
}
#[test]
fn arrangement_wraps_due_start_boundaries_preserve_phase_tempo_and_pause() {
    let config = EngineConfig::new(8000, 2).unwrap();
    let mut slots = [const { None }; 16];
    slots[0] = Some(SampleBuffer::new(config, vec![0.5; 400]).unwrap());
    let mut clips = ClipLauncher::default();
    let mut clip = Clip::default();
    clip.set_step(0, true).unwrap();
    clips.set_clip(0, 0, clip).unwrap();
    let mut a = Arrangement::default();
    a.set_region(0, 0, ClipRegion::new(0, 0, 1).unwrap(), &clips)
        .unwrap();
    let mut e = AudioEngine::with_arranged_sampler(
        SampleBank::new(config, slots).unwrap(),
        Tempo::new(127.25).unwrap(),
        MixerSettings::default(),
        a.resolve(&clips).unwrap(),
    )
    .with_loop_settings(LoopSettings::new(true, 0, 24).unwrap())
    .unwrap();
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut vec![0.0; 8000]).unwrap();
    let n = e.snapshot().navigation.unwrap();
    let clock = e.arrangement_snapshot().unwrap();
    assert_eq!(clock.counters.attempted, n.wraps + 1);
    assert_eq!(clock.counters.started, clock.counters.attempted);
    let before = e.snapshot().navigation.unwrap();
    e.apply_command(EngineCommand::SetTempo(Tempo::new(95.5).unwrap()));
    assert_eq!(e.snapshot().navigation, Some(before));
    e.apply_command(EngineCommand::Pause);
    e.render_interleaved(&mut [0.0; 254]).unwrap();
    let paused = e.snapshot().navigation;
    e.render_interleaved(&mut [0.0; 254]).unwrap();
    assert_eq!(e.snapshot().navigation, paused);
    e.seek_tick(1).unwrap();
    e.apply_command(EngineCommand::SetGain(Gain::new(0.5).unwrap()));
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut [0.0; 254]).unwrap();
    assert_eq!(e.arrangement_snapshot().unwrap().active, [None; 4]);
}
