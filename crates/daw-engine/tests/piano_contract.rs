use daw_domain::{PianoNote, PianoRoll};
use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerChannel, MixerSettings, Tempo};

fn song() -> PianoRoll {
    let mut song = PianoRoll::default();
    song.set_bars(1).unwrap();
    song.set_note(1, 17, PianoNote::new(69, 96, 48, 144).unwrap())
        .unwrap();
    song
}
fn engine(bpm: f64, channels: u16) -> AudioEngine {
    engine_with_pitch(bpm, channels, 69)
}
fn engine_with_pitch(bpm: f64, channels: u16, pitch: u8) -> AudioEngine {
    let mut mix = MixerSettings::default();
    mix.set_channel(1, MixerChannel::new(0.5, -1.0, false).unwrap())
        .unwrap();
    AudioEngine::with_piano_roll(
        EngineConfig::new(8000, channels).unwrap(),
        Tempo::new(bpm).unwrap(),
        mix,
        {
            let mut document = song();
            document
                .set_note(1, 17, PianoNote::new(pitch, 96, 48, 144).unwrap())
                .unwrap();
            document
        },
    )
    .unwrap()
}
#[test]
fn octave_pitch_changes_use_the_expected_independent_frequencies() {
    for (pitch, frequency) in [(57, 220.0), (69, 440.0), (81, 880.0)] {
        let mut e = engine_with_pitch(120.0, 1, pitch);
        e.apply_command(EngineCommand::Play);
        let mut pcm = vec![0.0; 2100];
        e.render_interleaved(&mut pcm).unwrap();
        for (frame, sample) in pcm.iter().enumerate().skip(2040) {
            let expected =
                (std::f64::consts::TAU * frequency * (frame - 2000) as f64 / 8000.0).sin() * 96.0
                    / 127.0
                    * 0.5
                    / 16.0;
            assert!((f64::from(*sample) - expected).abs() < 1e-6);
        }
    }
}
#[test]
fn pcm_matches_independent_sine_envelope_timing_and_block_reference() {
    for bpm in [20.0, 127.25, 300.0] {
        for channels in [1, 2] {
            let on = (48.0_f64 * 8000.0 * 60.0 / (bpm * 96.0)).ceil() as usize;
            let off = (192.0_f64 * 8000.0 * 60.0 / (bpm * 96.0)).ceil() as usize;
            let frames = (240.0_f64 * 8000.0 / bpm).ceil() as usize + 40;
            let mut baseline = None;
            for block in [1, 127, 4096] {
                let mut engine = engine(bpm, channels);
                engine.apply_command(EngineCommand::Play);
                let mut output = vec![0.0; frames * channels as usize];
                for chunk in output.chunks_mut(block * channels as usize) {
                    engine.render_interleaved(chunk).unwrap();
                }
                let s = engine.snapshot().piano_roll.unwrap();
                assert!(s.completed);
                assert_eq!(s.active_voices, 0);
                assert_eq!(s.started, 1);
                assert_eq!(s.pool_full, 0);
                for (frame, pcm) in output.chunks_exact(channels as usize).enumerate() {
                    let expected = if frame >= on && frame < off + 40 {
                        let age = frame - on;
                        let envelope = if frame < off {
                            ((age + 1) as f64 / 40.0).min(1.0)
                        } else {
                            (off + 40 - frame) as f64 / 40.0
                        };
                        ((std::f64::consts::TAU * 440.0 * age as f64 / 8000.0).sin() * 96.0 / 127.0
                            * envelope) as f32
                            * 0.5
                            / 16.0
                    } else {
                        0.0
                    };
                    assert!(
                        (pcm[0] - expected).abs() < 1e-6,
                        "bpm={bpm} frame={frame} got={} expected={expected}",
                        pcm[0]
                    );
                    if channels == 2 {
                        assert_eq!(pcm[1], 0.0);
                    }
                }
                if let Some(expected) = &baseline {
                    assert_eq!(&output, expected);
                } else {
                    baseline = Some(output);
                }
            }
        }
    }
}
#[test]
fn bounded_pool_pause_tempo_stop_reset_and_render_memory() {
    let mut song = song();
    for id in 0..17 {
        song.set_note(0, id, PianoNote::new(60, 127, 0, 384).unwrap())
            .unwrap();
    }
    let mut e = AudioEngine::with_piano_roll(
        EngineConfig::new(8000, 2).unwrap(),
        Tempo::default(),
        MixerSettings::default(),
        song,
    )
    .unwrap();
    e.apply_command(EngineCommand::Play);
    let mut scratch = [0.0; 254];
    for _ in 0..12 {
        e.render_interleaved(&mut scratch).unwrap();
    }
    let s = e.snapshot().piano_roll.unwrap();
    assert_eq!(s.attempted, 17);
    assert_eq!(s.started, 16);
    assert_eq!(s.pool_full, 1);
    e.apply_command(EngineCommand::Pause);
    e.render_interleaved(&mut scratch).unwrap();
    let paused = e.snapshot().piano_roll.unwrap();
    assert_eq!(paused.whole_ticks, s.whole_ticks);
    assert_eq!(paused.phase_numerator, s.phase_numerator);
    e.apply_command(EngineCommand::SetTempo(Tempo::new(95.5).unwrap()));
    e.render_interleaved(&mut scratch).unwrap();
    assert_eq!(e.snapshot().piano_roll, Some(paused));
    assert!(scratch.iter().all(|s| *s == 0.0));
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut scratch).unwrap();
    assert!(e.snapshot().piano_roll.unwrap().whole_ticks > paused.whole_ticks);
    e.apply_command(EngineCommand::Stop);
    e.render_interleaved(&mut scratch).unwrap();
    let reset = e.snapshot().piano_roll.unwrap();
    assert_eq!(reset.whole_ticks, 0);
    assert_eq!(reset.active_voices, 0);
    assert_eq!(reset.started, 16);
    e.apply_command(EngineCommand::Play);
    e.render_interleaved(&mut scratch).unwrap();
    assert_eq!(e.snapshot().piano_roll.unwrap().attempted, 34);
}
#[test]
fn rejects_aliasing_and_preserves_state_on_unaligned_render() {
    assert!(
        AudioEngine::with_piano_roll(
            EngineConfig::new(800, 2).unwrap(),
            Tempo::default(),
            MixerSettings::default(),
            song()
        )
        .is_err()
    );
    let mut e = engine(120.0, 2);
    e.apply_command(EngineCommand::Play);
    let before = e.snapshot();
    let mut bad = [1.0; 3];
    assert!(e.render_interleaved(&mut bad).is_err());
    assert_eq!(e.snapshot(), before);
    assert_eq!(bad, [0.0; 3]);
}
