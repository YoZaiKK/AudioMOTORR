use super::*;
use crate::realtime::{Command, RealtimeCommand};
use daw_domain::{Automation, AutomationPoint, Curve, PianoNote, PianoRoll};
fn engine(channels: u16, looped: bool) -> AudioEngine {
    let mut notes = PianoRoll::default();
    notes.set_bars(1).unwrap();
    for row in 0..4 {
        notes
            .set_note(row, 0, PianoNote::new(60 + row as u8, 100, 0, 384).unwrap())
            .unwrap();
    }
    let mut a = Automation::default();
    a.set_enabled(true);
    for lane in 0..8 {
        for (id, tick, value) in [
            (31, 0, 1.0),
            (0, 384, if lane % 2 == 0 { 0.25 } else { -1.0 }),
        ] {
            a.set_point(
                lane,
                id,
                AutomationPoint::new(tick, value, Curve::Linear).unwrap(),
            )
            .unwrap();
        }
    }
    let config = EngineConfig::new(8000, channels).unwrap();
    let source = Source::PianoRoll(config, MixerSettings::default(), Box::new(notes))
        .automated(Some(a))
        .looped(looped.then(|| daw_engine::LoopSettings::new(true, 0, 24).unwrap()));
    assert_eq!(source.prepared_config(), Some(config));
    source.engine(config, Tempo::new(300.0).unwrap()).unwrap()
}
#[test]
fn automated_looped_piano_callback_chunking_formats_seeks_controls_and_telemetry_match() {
    fn compare<T: SizedSample + FromSample<f32> + PartialEq + std::fmt::Debug>(
        channels: usize,
        chunk: usize,
        looped: bool,
    ) {
        let (mut queues, mut actual) = Realtime::new(engine(channels as u16, looped));
        let (mut reference_queues, mut reference) = Realtime::new(engine(channels as u16, looped));
        let mut scratch = vec![0.0; chunk * channels];
        let mut output = vec![T::EQUILIBRIUM; 1001 * channels];
        let mut expected = vec![0.0; output.len()];
        for (id, command) in [
            daw_engine::EngineCommand::Play.into(),
            RealtimeCommand::Seek(24),
            daw_engine::EngineCommand::Pause.into(),
            RealtimeCommand::Seek(0),
            daw_engine::EngineCommand::Play.into(),
            daw_engine::EngineCommand::SetTempo(Tempo::new(95.5).unwrap()).into(),
            daw_engine::EngineCommand::Stop.into(),
            RealtimeCommand::Seek(24),
            daw_engine::EngineCommand::Play.into(),
        ]
        .into_iter()
        .enumerate()
        {
            for queue in [&mut queues, &mut reference_queues] {
                queue
                    .commands
                    .push(Command {
                        id: id as u64 + 1,
                        command,
                    })
                    .unwrap();
            }
            #[cfg(feature = "rt-diagnostics")]
            {
                let m = allocation_counter::measure(|| {
                    process_output(&mut actual, &mut output, &mut scratch, channels)
                });
                assert_eq!(
                    (
                        m.count_total,
                        m.bytes_total,
                        m.count_current,
                        m.bytes_current
                    ),
                    (0, 0, 0, 0)
                );
            }
            #[cfg(not(feature = "rt-diagnostics"))]
            process_output(&mut actual, &mut output, &mut scratch, channels);
            reference.begin();
            reference.render(&mut expected);
            reference.end();
            for (a, b) in output.iter().zip(&expected) {
                assert_eq!(*a, T::from_sample(*b));
            }
            let actual = queues.snapshots.pop().unwrap();
            let reference = reference_queues.snapshots.pop().unwrap();
            assert_eq!(actual.engine, reference.engine);
            assert_eq!(actual.mixer, reference.mixer);
        }
    }
    for channels in [1, 2] {
        for chunk in [1, 127, 512] {
            for looped in [false, true] {
                compare::<f32>(channels, chunk, looped);
                compare::<i16>(channels, chunk, looped);
                compare::<u16>(channels, chunk, looped);
            }
        }
    }
}
