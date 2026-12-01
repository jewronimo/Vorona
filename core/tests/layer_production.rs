//! Owner-approved layer routing; rejected concurrent/back-node solvers stay opt-in.
use vstone_core::{model::CoreInput, rectified_assembly, surface::Surface};
#[test]
fn production_uses_prescribed_layers_and_checks_actual_solids() {
    let input: CoreInput = serde_json::from_str(include_str!(
        "../../tests/fixtures/core_input_a06_cylinder.json"
    ))
    .unwrap();
    let surface = Surface::from_profile(&input.surface.profile)
        .unwrap()
        .for_pattern(input.params.pattern);
    let mut p = input.params;
    p.depth = 0.;
    p.randomness = 0.;
    let actual = rectified_assembly::solve_assembly(&surface, &p).unwrap();
    let prescribed =
        rectified_assembly::solve_explicit_layers_reporting(&surface, &p, |_, _| {}).unwrap();
    assert_eq!(
        serde_json::to_value(&actual.pieces).unwrap(),
        serde_json::to_value(&prescribed.pieces).unwrap()
    );
    assert!(
        actual.corner_joints.is_none(),
        "concurrent solver must never run by default"
    );
    let audit = actual.layer_audit.as_ref().unwrap();
    assert!(audit.max_sat_penetration <= 0.001);
    assert_eq!(audit.closure_failures, 0);
    assert_eq!(audit.side_line_failures, 0);
    assert_eq!(
        actual.own_front_void_audit.as_ref().unwrap()["passed"],
        true
    );
    assert!(actual.solid_errors.is_empty(), "{:?}", actual.solid_errors);
    assert!(actual.violations.is_empty(), "{:?}", actual.violations);
}
