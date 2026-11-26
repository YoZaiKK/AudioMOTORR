#![cfg(feature = "offline-diagnostics")]
#[test]
fn piano_render_controls_and_observation_allocate_and_free_nothing() {
    use daw_app::{PianoNote, PianoRoll};
    use daw_engine::{AudioEngine, EngineCommand, EngineConfig, MixerSettings, Tempo};
    let mut song = PianoRoll::default();
    song.set_bars(1).unwrap();
    for row in 0..4 {
        for id in 0..64 {
            song.set_note(
                row,
                id,
                PianoNote::new(48 + (id % 24) as u8, 127, (id * 6) as u32, 6).unwrap(),
            )
            .unwrap();
        }
    }
    let mut engine = AudioEngine::with_piano_roll(
        EngineConfig::new(8000, 2).unwrap(),
        Tempo::new(300.0).unwrap(),
        MixerSettings::default(),
        song,
    )
    .unwrap();
    let mut buffer = [0.0; 254];
    let activity = allocation_counter::measure(|| {
        engine.apply_command(EngineCommand::Play);
        for index in 0..300 {
            if index == 10 {
                engine.apply_command(EngineCommand::Pause);
            }
            if index == 12 {
                engine.apply_command(EngineCommand::Play);
            }
            engine.render_interleaved(&mut buffer).unwrap();
            std::hint::black_box(engine.snapshot());
        }
        engine.apply_command(EngineCommand::Stop);
        engine.render_interleaved(&mut buffer).unwrap();
    });
    assert_eq!(activity.count_total, 0);
    // No allocations plus zero net change also proves zero frees.
    assert_eq!(activity.count_current, 0);
    assert_eq!(activity.bytes_total, 0);
    assert_eq!(activity.bytes_current, 0);
    let owner_drop = allocation_counter::measure(|| drop(engine));
    assert_eq!(owner_drop.count_total, 0);
    assert_eq!(owner_drop.count_current, -1);
    assert!(owner_drop.bytes_current < 0);
}
