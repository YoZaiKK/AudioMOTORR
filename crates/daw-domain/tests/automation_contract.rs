use daw_domain::{AUTOMATION_MAX_TICKS, Automation, AutomationPoint, Curve};
#[test]
fn validates_fixed_targets_values_duplicates_and_atomic_identity_edits() {
    let mut a = Automation::default();
    assert!(!a.enabled());
    for (lane, id, tick, value) in [
        (0, 0, 0, -0.1),
        (8, 0, 0, 1.0),
        (0, 32, 0, 1.0),
        (1, 0, AUTOMATION_MAX_TICKS + 1, 0.0),
        (0, 0, 0, f64::NAN),
    ] {
        let before = a;
        let result =
            AutomationPoint::new(tick, value, Curve::Linear).and_then(|p| a.set_point(lane, id, p));
        assert!(result.is_err());
        assert_eq!(a, before);
    }
    for lane in 0..8 {
        for id in 0..32 {
            a.set_point(
                lane,
                id,
                AutomationPoint::new(
                    (31 - id) as u32 * 384,
                    if lane % 2 == 0 { 0.5 } else { -0.5 },
                    Curve::Hold,
                )
                .unwrap(),
            )
            .unwrap();
        }
    }
    let before = a;
    assert!(
        a.set_point(0, 0, AutomationPoint::new(0, 1.0, Curve::Linear).unwrap())
            .is_err()
    );
    assert_eq!(a, before);
    a.set_enabled(true);
    assert!(a.has_points());
    let mut project = daw_domain::Project::default();
    project.set_automation(a);
    let copy = project.clone();
    a.remove_point(0, 0).unwrap();
    project.set_automation(a);
    assert_ne!(copy, project);
    assert!(copy.automation().point(0, 0).unwrap().is_some());
}
