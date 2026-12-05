// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `curve-to-curve-deviation/curve-to-curve-deviation.feature`
//! (#4256, #4261).

use super::SurfacingStudioWorld;
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_gui::{CurveToCurveDeviationWindow, GuiMeasureLengthMode};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::measure_curve_to_curve_deviation;

#[given("two curves that differ by 0 to 2 mm")]
fn given_two_curves_differ_0_to_2_mm(world: &mut SurfacingStudioWorld) {
    // Database length unit is cm: 100 mm = 10.0 cm, 2 mm = 0.2 cm.
    // Curve A lies along X from (0,0,0) to (10,0,0).
    // Curve B starts at (0,0,0) (0 mm gap) and rises smoothly in Z to (10,0,0.2) (2 mm gap).
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.333_333_333, 0.0, 0.0],
            [6.666_666_667, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve A");
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.333_333_333, 0.0, 0.066_666_667],
            [6.666_666_667, 0.0, 0.133_333_333],
            [10.0, 0.0, 0.2],
        ],
        None,
    )
    .expect("curve B");
    world.curve_a = Some(curve_a);
    world.curve_b = Some(curve_b);
}

#[when("I add a curve-to-curve locator")]
fn when_add_curve_to_curve_locator(world: &mut SurfacingStudioWorld) {
    let ca = world.curve_a.as_ref().expect("curve A");
    let cb = world.curve_b.as_ref().expect("curve B");
    let report =
        measure_curve_to_curve_deviation(ca, cb, 41, 0.05).expect("curve-to-curve deviation");
    assert_eq!(report.needles.len(), 41);
    world.deviation_report = Some(report);
}

#[then("the locator reports a minimum near 0 mm and a maximum near 2 mm")]
fn then_locator_reports_min_0_max_2_mm(world: &mut SurfacingStudioWorld) {
    let report = world.deviation_report.as_ref().expect("deviation report");
    let min_mm = report.min_distance * 10.0;
    let max_mm = report.max_distance * 10.0;
    assert!(
        min_mm < 0.05,
        "expected minimum deviation near 0 mm, got {min_mm} mm"
    );
    assert!(
        (max_mm - 2.0).abs() < 0.05,
        "expected maximum deviation near 2 mm, got {max_mm} mm"
    );
    assert!(
        report.out_of_tolerance_count > 0,
        "expected needles exceeding 0.5 mm tolerance"
    );
}

#[when("I start Curve to Curve from the ribbon")]
fn when_locate_curve_to_curve_in_palette(world: &mut SurfacingStudioWorld) {
    world.curve_dev_window = Some(CurveToCurveDeviationWindow::open_default());
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_curve_to_curve_matches_capture(world: &mut SurfacingStudioWorld, step: &Step) {
    let doc = step.docstring.as_deref().expect("expected docstring");
    let w = world
        .curve_dev_window
        .as_ref()
        .expect("Curve to Curve Deviation window");
    assert!(w.open);
    assert_eq!(w.title(), "Curve to Curve Deviation");
    assert!(doc.contains("Title: Curve to Curve Deviation."));
    assert_eq!(w.length_mode, GuiMeasureLengthMode::True);
    assert!(doc.contains("Length: True (default) or Projected"));
    assert!(w.show_min, "Show Min must default on");
    assert!(!w.show_mean, "Show Mean must default off");
    assert!(w.show_max, "Show Max must default on");
    assert!(w.show_comb, "Show Comb must default on");
    assert!(w.modify_range, "Modify Range must default on");
    assert!((w.range_start - 0.0).abs() < 1e-12);
    assert!((w.range_end - 1.0).abs() < 1e-12);
    assert!(
        !w.range_inputs_enabled,
        "Start/End range inputs must be disabled until edited"
    );
    assert!(!w.chain_select, "Chain Select must default off");
    assert!(!w.connect, "Connect must default off");
    assert!(!w.connect_enabled, "Connect must be disabled by default");
    assert_eq!(w.continuity_choices, ["G0", "G1", "G2"]);
    assert!(
        !w.continuity_enabled,
        "G0/G1/G2 choices must be disabled by default"
    );
    assert!(doc.contains(w.prompt()));
}

#[given("curve A shorter than curve B")]
fn given_curve_a_shorter_than_curve_b(world: &mut SurfacingStudioWorld) {
    // Curve A: [0..4] cm (40 mm). Curve B: [0..10] cm (100 mm), coincident on [0..4].
    let curve_a = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0]], None)
        .expect("short curve A");
    let curve_b = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None)
        .expect("long curve B");
    world.curve_a = Some(curve_a);
    world.curve_b = Some(curve_b);
}

#[then("measuring A to B differs from B to A")]
fn then_measuring_a_to_b_differs_from_b_to_a(world: &mut SurfacingStudioWorld) {
    let ca = world.curve_a.as_ref().expect("curve A");
    let cb = world.curve_b.as_ref().expect("curve B");
    let ab = measure_curve_to_curve_deviation(ca, cb, 25, 0.05).expect("A->B deviation");
    let ba = measure_curve_to_curve_deviation(cb, ca, 25, 0.05).expect("B->A deviation");
    assert!(
        ab.max_distance < 1e-6,
        "A is a subset of B so A->B max deviation should be ~0, got {}",
        ab.max_distance
    );
    assert!(
        (ba.max_distance - 6.0).abs() < 1e-4,
        "B extends 6 cm past A so B->A max deviation should be ~6.0 cm, got {}",
        ba.max_distance
    );
    assert!(
        (ba.max_distance - ab.max_distance).abs() > 5.0,
        "expected asymmetric A->B vs B->A deviation"
    );
}
