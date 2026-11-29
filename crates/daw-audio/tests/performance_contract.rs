use daw_audio::{AudioService, Backend, ErrorCode, performance::*};
use daw_domain::{MixerSettings, Tempo};
use daw_engine::EngineConfig;
fn open(service: &AudioService) {
    service
        .handle()
        .performance_open(PerformanceOpen {
            backend: Backend::Manual,
            output_id: None,
            input_id: None,
            config: EngineConfig::new(8000, 2).unwrap(),
            tempo: Tempo::new(120.0).unwrap(),
            mixer: MixerSettings::default(),
            row: 2,
            channel: None,
        })
        .unwrap();
}
fn inject(service: &AudioService, frame: u64, pitch: u8, velocity: u8) {
    service
        .handle()
        .performance_event(LiveMidiEvent {
            frame,
            row: 0,
            channel: 1,
            pitch,
            velocity,
        })
        .unwrap();
}
fn render(service: &AudioService, frames: usize, block: usize) {
    let handle = service.handle();
    let mut left = frames;
    while left > 0 {
        let count = left.min(block);
        handle.render_manual(count).unwrap();
        left -= count;
    }
}
#[test]
fn live_take_uses_audio_ticks_preserves_velocity_and_is_partition_invariant() {
    let mut reference = None;
    for block in [1, 127, 256, 4096] {
        let service = AudioService::new().unwrap();
        open(&service);
        let h = service.handle();
        let receipt = h.record_performance(1, 0).unwrap();
        inject(&service, 0, 60, 100);
        inject(&service, 4000, 60, 0);
        inject(&service, 4000, 60, 90);
        inject(&service, 8000, 60, 0);
        inject(&service, 12000, 64, 127);
        render(&service, 16000, block);
        let s = h.performance_status().unwrap();
        assert_eq!(s.snapshot.state, TakeState::Ready);
        assert_eq!(s.snapshot.take_id, receipt.command_id);
        assert_eq!(s.snapshot.row, 2);
        assert_eq!(s.snapshot.closed_held, 1);
        assert_eq!(
            s.snapshot.notes[0],
            Some(PerformedNote {
                pitch: 60,
                velocity: 100,
                start: 0,
                length: 96
            })
        );
        assert_eq!(
            s.snapshot.notes[1],
            Some(PerformedNote {
                pitch: 60,
                velocity: 90,
                start: 96,
                length: 96
            })
        );
        assert_eq!(
            s.snapshot.notes[2],
            Some(PerformedNote {
                pitch: 64,
                velocity: 127,
                start: 288,
                length: 96
            })
        );
        assert_eq!(s.snapshot.late_events, 0);
        if let Some(r) = reference {
            assert_eq!(s.snapshot, r);
        } else {
            reference = Some(s.snapshot);
        }
        h.shutdown().unwrap();
        assert_eq!(
            h.performance_status().unwrap().snapshot.state,
            TakeState::Ready
        );
    }
}
#[test]
fn count_in_pending_gates_overflow_and_disconnect_are_observable() {
    let service = AudioService::new().unwrap();
    open(&service);
    let h = service.handle();
    h.record_performance(1, 1).unwrap();
    assert_eq!(
        h.record_performance(1, 0).unwrap_err().code,
        ErrorCode::Busy
    );
    assert_eq!(
        h.command(daw_engine::EngineCommand::SetTempo(
            Tempo::new(100.0).unwrap()
        ))
        .unwrap_err()
        .code,
        ErrorCode::Busy
    );
    inject(&service, 0, 60, 100);
    inject(&service, 1000, 60, 0);
    inject(&service, 16000, 64, 80);
    inject(&service, 20000, 64, 0);
    render(&service, 32000, 127);
    let s = h.performance_status().unwrap();
    assert_eq!(s.snapshot.state, TakeState::Ready);
    assert_eq!(
        s.snapshot.notes[0],
        Some(PerformedNote {
            pitch: 64,
            velocity: 80,
            start: 0,
            length: 96
        })
    );
    assert!(s.snapshot.notes[1].is_none());
    h.record_performance(1, 0).unwrap();
    h.render_manual(1).unwrap();
    h.shutdown().unwrap();
    assert_eq!(
        h.performance_status().unwrap().snapshot.state,
        TakeState::Failed
    );
    open(&service);
    for i in 0..MIDI_EVENT_CAPACITY {
        inject(&service, i as u64, 60, if i % 2 == 0 { 100 } else { 0 });
    }
    assert_eq!(
        h.performance_event(LiveMidiEvent {
            frame: MIDI_EVENT_CAPACITY as u64,
            row: 0,
            channel: 0,
            pitch: 60,
            velocity: 100
        })
        .unwrap_err()
        .code,
        ErrorCode::QueueFull
    );
    h.render_manual(256).unwrap();
    let s = h.performance_status().unwrap();
    assert_eq!(s.input_failure, 1);
    assert!(!s.snapshot.enabled);
    assert_eq!(
        h.snapshot()
            .unwrap()
            .engine
            .unwrap()
            .piano_roll
            .unwrap()
            .active_voices,
        0
    );
}
#[test]
fn duplicate_notes_and_capacity_fail_without_silently_truncating_a_take() {
    for capacity in [false, true] {
        let service = AudioService::new().unwrap();
        open(&service);
        let h = service.handle();
        h.record_performance(4, 0).unwrap();
        if capacity {
            for id in 0..65 {
                inject(&service, id * 100, 60, 100);
                inject(&service, id * 100 + 50, 60, 0);
            }
        } else {
            inject(&service, 0, 60, 100);
            inject(&service, 10, 60, 100);
        }
        render(&service, 7000, 127);
        assert_eq!(
            h.performance_status().unwrap().snapshot.issue,
            Some(if capacity {
                TakeIssue::Capacity
            } else {
                TakeIssue::DuplicateNote
            })
        );
    }
}
