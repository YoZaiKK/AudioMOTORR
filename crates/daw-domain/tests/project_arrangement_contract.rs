use daw_domain::{
    Arrangement, ArrangementError, Clip, ClipLauncher, ClipRegion, PlaybackMode, Project,
};
#[test]
fn project_owns_arrangement_and_rejects_invalid_graph_changes_atomically() {
    let mut project = Project::default();
    assert_eq!(project.arrangement().duration_bars(), 0);
    let mut launcher = ClipLauncher::default();
    for row in 0..4 {
        launcher.set_clip(row, 15, Clip::new(row).unwrap()).unwrap();
    }
    project.set_launcher(launcher).unwrap();
    let mut document = Arrangement::default();
    for row in 0..4 {
        document
            .set_region(row, 31, ClipRegion::new(15, 4095, 1).unwrap(), &launcher)
            .unwrap();
    }
    project.set_arrangement(document).unwrap();
    project.set_playback_mode(PlaybackMode::Arrangement);
    let before = project.clone();
    for row in 0..4 {
        let mut next = launcher;
        next.remove_clip(row, 15).unwrap();
        assert_eq!(
            project.set_launcher(next),
            Err(ArrangementError::MissingClip)
        );
        assert_eq!(project, before);
    }
    let mut edited = project.clone();
    edited.set_arrangement(Arrangement::default()).unwrap();
    assert_ne!(edited, project);
    assert_eq!(project.arrangement(), &document);
}
