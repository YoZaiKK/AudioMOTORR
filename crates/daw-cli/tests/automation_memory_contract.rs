#![cfg(feature = "offline-diagnostics")]
#[test]
fn automation_render_controls_and_snapshots_are_allocation_free_with_control_owner_cleanup() {
    use daw_app::{Automation, AutomationPoint, Curve, PianoNote, PianoRoll};
    use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerSettings, Tempo};
    let mut a = Automation::default();
    a.set_enabled(true);
    for lane in 0..8 {
        for id in 0..32 {
            a.set_point(
                lane,
                id,
                AutomationPoint::new(
                    (id * 48) as u32,
                    (id % 8) as f64 / 8.0,
                    if id % 2 == 0 {
                        Curve::Linear
                    } else {
                        Curve::Hold
                    },
                )
                .unwrap(),
            )
            .unwrap();
        }
    }
    let mut song = PianoRoll::default();
    for row in 0..4 {
        song.set_note(
            row,
            0,
            PianoNote::new(60 + row as u8, 100, 0, 1536).unwrap(),
        )
        .unwrap();
    }
    let mut e = AudioEngine::with_piano_roll(
        EngineConfig::new(8000, 2).unwrap(),
        Tempo::new(300.0).unwrap(),
        MixerSettings::default(),
        song,
    )
    .unwrap()
    .with_automation(a)
    .unwrap();
    let mut buffer = [0.0; 254];
    let activity = allocation_counter::measure(|| {
        e.apply_command(EngineCommand::Play);
        for i in 0..300 {
            if i == 10 {
                e.apply_command(EngineCommand::Pause);
            }
            if i == 12 {
                e.apply_command(EngineCommand::Play);
            }
            e.render_interleaved(&mut buffer).unwrap();
            std::hint::black_box(e.snapshot());
        }
        e.apply_command(EngineCommand::Stop);
        e.render_interleaved(&mut buffer).unwrap();
    });
    assert_eq!(activity.count_total, 0);
    assert_eq!(activity.count_current, 0);
    assert_eq!(activity.bytes_total, 0);
    assert_eq!(activity.bytes_current, 0);
    let owner = allocation_counter::measure(|| drop(e));
    assert_eq!(owner.count_total, 0);
    assert_eq!(owner.count_current, -2);
    assert!(owner.bytes_current < 0);
}
