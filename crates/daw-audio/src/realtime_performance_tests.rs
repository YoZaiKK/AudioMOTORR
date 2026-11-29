use super::*;
use crate::performance::*;
use daw_engine::{EngineConfig, MixerSettings, Tempo};
fn setup() -> (ControlQueues, Realtime) {
    Realtime::new(
        AudioEngine::with_live_piano(
            EngineConfig::new(8000, 2).unwrap(),
            Tempo::default(),
            MixerSettings::default(),
        )
        .unwrap(),
    )
}
#[test]
fn performance_timestamps_match_pcm_across_chunk_partitions_and_fail_safe_on_overflow() {
    let mut reference = None;
    for block in [1, 127, 256, 4096] {
        let (mut q, mut rt) = setup();
        let mut ingress = q.performance.ingress.take().unwrap();
        q.commands
            .push(Command {
                id: 1,
                command: RealtimeCommand::Performance(PerformanceControl::Monitor {
                    row: 0,
                    channel: None,
                }),
            })
            .unwrap();
        q.commands
            .push(Command {
                id: 2,
                command: RealtimeCommand::Performance(PerformanceControl::Record {
                    bars: 1,
                    count_in_bars: 0,
                }),
            })
            .unwrap();
        for (frame, pitch, velocity) in [(0, 60, 100), (41, 64, 80), (1000, 60, 0), (4000, 64, 0)] {
            ingress
                .push(LiveMidiEvent {
                    frame,
                    row: 0,
                    channel: 0,
                    pitch,
                    velocity,
                })
                .unwrap();
        }
        let mut output = vec![0.0; 16000 * 2];
        for part in output.chunks_mut(block * 2) {
            rt.begin();
            rt.render(part);
            rt.end();
        }
        assert!(output.iter().any(|s| s.abs() > 0.01));
        assert_eq!(rt.performance.snapshot.state, TakeState::Ready);
        assert_eq!(rt.performance.snapshot.late_events, 0);
        if let Some(r) = &reference {
            assert_eq!(&output, r);
        } else {
            reference = Some(output);
        }
        rt.performance.shared.failure.store(1, Ordering::Release);
        rt.begin();
        rt.render(&mut [0.0; 400]);
        rt.end();
        assert!(!rt.performance.snapshot.enabled);
        assert_eq!(rt.engine.snapshot().piano_roll.unwrap().active_voices, 0);
        assert_eq!(q.failure.load(Ordering::Relaxed), 0);
    }
}
#[cfg(feature = "rt-diagnostics")]
#[test]
fn performance_callback_has_no_allocations_or_frees_with_recording_and_queue_pressure() {
    let (mut q, mut rt) = setup();
    let mut ingress = q.performance.ingress.take().unwrap();
    q.commands
        .push(Command {
            id: 1,
            command: RealtimeCommand::Performance(PerformanceControl::Monitor {
                row: 0,
                channel: None,
            }),
        })
        .unwrap();
    q.commands
        .push(Command {
            id: 2,
            command: RealtimeCommand::Performance(PerformanceControl::Record {
                bars: 1,
                count_in_bars: 0,
            }),
        })
        .unwrap();
    for i in 0..256 {
        ingress
            .push(LiveMidiEvent {
                frame: i * 20,
                row: 0,
                channel: 0,
                pitch: 60,
                velocity: if i % 2 == 0 { 100 } else { 0 },
            })
            .unwrap();
    }
    let mut output = [0.0; 512];
    let memory = allocation_counter::measure(|| {
        for _ in 0..64 {
            rt.begin();
            rt.render(&mut output);
            rt.end();
        }
    });
    assert_eq!(
        (
            memory.count_total,
            memory.bytes_total,
            memory.count_current,
            memory.bytes_current
        ),
        (0, 0, 0, 0)
    );
    assert_eq!(rt.performance.snapshot.state, TakeState::Failed);
    assert_eq!(rt.performance.snapshot.issue, Some(TakeIssue::Capacity));
}
