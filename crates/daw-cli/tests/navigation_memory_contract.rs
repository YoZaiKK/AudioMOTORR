#![cfg(feature = "offline-diagnostics")]
#[test]
fn loops_seeks_fades_controls_and_snapshots_allocate_nothing_in_processing() {
    use daw_app::{Automation, AutomationPoint, Curve, PianoNote, PianoRoll};
    use daw_engine::{
        AudioEngine, EngineCommand, EngineConfig, LoopSettings, MixerSettings, Tempo,
    };
    let mut p = PianoRoll::default();
    p.set_bars(1).unwrap();
    for row in 0..4 {
        p.set_note(row, 0, PianoNote::new(60 + row as u8, 127, 0, 384).unwrap())
            .unwrap();
    }
    let mut a = Automation::default();
    a.set_enabled(true);
    for lane in 0..8 {
        for i in 0..32 {
            a.set_point(
                lane,
                31 - i,
                AutomationPoint::new(
                    i as u32 * 12,
                    (i % 8) as f64 / 8.0,
                    if i % 2 == 0 {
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
    let mut e = AudioEngine::with_piano_roll(
        EngineConfig::new(8000, 2).unwrap(),
        Tempo::new(127.25).unwrap(),
        MixerSettings::default(),
        p,
    )
    .unwrap()
    .with_automation(a)
    .unwrap()
    .with_loop_settings(LoopSettings::new(true, 0, 24).unwrap())
    .unwrap();
    let mut out = [0.0; 254];
    let m = allocation_counter::measure(|| {
        e.seek_tick(0).unwrap();
        e.apply_command(EngineCommand::Play);
        for i in 0..300 {
            if i == 50 {
                e.apply_command(EngineCommand::Pause);
            }
            if i == 52 {
                e.seek_tick(0).unwrap();
                e.apply_command(EngineCommand::SetTempo(Tempo::new(95.5).unwrap()));
                e.apply_command(EngineCommand::Play);
            }
            e.render_interleaved(&mut out).unwrap();
            std::hint::black_box(e.snapshot());
        }
        e.apply_command(EngineCommand::Stop);
        e.render_interleaved(&mut out).unwrap();
    });
    assert_eq!(
        (
            m.count_total,
            m.count_current,
            m.bytes_total,
            m.bytes_current
        ),
        (0, 0, 0, 0)
    );
    let owner = allocation_counter::measure(|| drop(e));
    assert_eq!((owner.count_total, owner.count_current), (0, -2));
    assert!(owner.bytes_current < 0);
}
