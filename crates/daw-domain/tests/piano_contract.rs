use daw_domain::{PianoNote, PianoRoll};

#[test]
fn validates_ranges_and_keeps_failed_edits_atomic() {
    for args in [
        (23, 127, 0, 1),
        (85, 127, 0, 1),
        (60, 0, 0, 1),
        (60, 128, 0, 1),
        (60, 127, 0, 0),
        (60, 127, u32::MAX, 1),
    ] {
        assert!(PianoNote::new(args.0, args.1, args.2, args.3).is_err());
    }
    let mut song = PianoRoll::default();
    song.set_bars(64).unwrap();
    song.set_note(3, 63, PianoNote::new(84, 1, 24575, 1).unwrap())
        .unwrap();
    let before = song;
    assert!(song.set_bars(63).is_err());
    assert!(song.set_bars(0).is_err());
    assert!(song.remove_note(4, 0).is_err());
    assert!(
        song.set_note(0, 64, PianoNote::new(24, 127, 0, 1).unwrap())
            .is_err()
    );
    assert_eq!(song, before);
    song.remove_note(3, 63).unwrap();
    song.set_bars(1).unwrap();
    assert!(
        song.set_note(0, 0, PianoNote::new(24, 127, 383, 2).unwrap())
            .is_err()
    );
}

#[test]
fn identities_overlap_and_project_copies_are_independent() {
    let mut project = daw_domain::Project::default();
    let mut notes = PianoRoll::default();
    for row in 0..4 {
        for id in 0..64 {
            notes
                .set_note(row, id, PianoNote::new(60, 64, 0, 384).unwrap())
                .unwrap();
        }
    }
    project.set_piano_roll(notes);
    project.set_playback_mode(daw_domain::PlaybackMode::PianoRoll);
    let mut copy = project.clone();
    let mut next = *copy.piano_roll();
    next.remove_note(0, 0).unwrap();
    copy.set_piano_roll(next);
    assert!(project.piano_roll().note(0, 0).unwrap().is_some());
    assert_ne!(copy, project);
    assert_eq!(
        project.piano_roll().note(3, 63).unwrap(),
        notes.note(3, 63).unwrap()
    );
}
