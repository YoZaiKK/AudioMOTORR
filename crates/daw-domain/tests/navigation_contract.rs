use daw_domain::{LoopSettings, NavigationError, Project};
#[test]
fn loop_ranges_are_bounded_nonempty_and_project_owned() {
    assert!(!LoopSettings::default().enabled());
    for (start, end) in [(0, 0), (10, 9), (0, 4096 * 384 + 1)] {
        assert_eq!(
            LoopSettings::new(false, start, end),
            Err(NavigationError::InvalidRange)
        );
    }
    let settings = LoopSettings::new(true, 1, 384).unwrap();
    assert!(settings.validate_duration(384).is_ok());
    assert!(settings.validate_duration(383).is_err());
    let mut p = Project::default();
    p.set_loop_settings(settings);
    assert_eq!(p.clone().loop_settings(), settings);
    assert!(
        LoopSettings::new(false, 0, 384)
            .unwrap()
            .validate_duration(0)
            .is_ok()
    );
}
