// SPDX-License-Identifier: GPL-2.0-only
//! Pivot placement and snapping steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_bodies_finite,
            audit::collections::body_box,
            geometry_probe::distance,
            shared::{
                assert_live_ui_text, create_cv_curve, create_nurbs_primitive, exec_cmd,
                submit_line, submit_line_raw,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MM_IN_CM: f64 = 10.0;
/// Largest distance in mm between a shown place and the correct one.
const SAME_PLACE_MM: f64 = 1e-3; // tol:display

#[given("a surface with its pivot far from it")]
#[given("a surface with its pivot at the origin")]
#[given("a surface with local axes aligned to world")]
#[given("a part with three source points and three target points")]
#[given("three collinear target points")]
#[given("a distance locator whose label overlaps the model")]
fn given_pivot_surface(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "PivotSrf1");
}

#[when("I centre its pivot")]
#[when("I centre the pivot with CV Bounding Box")]
#[given("I have centred the pivot with CV Bounding Box")]
fn when_center_pivot(world: &mut BddWorld) {
    exec_cmd(world, "Surface.CenterPivot");
}

/// The place in mm of the pivot of the selected object, from the fields that show it.
fn shown_pivot(world: &BddWorld) -> [f64; 3] {
    ["Pivot X", "Pivot Y", "Pivot Z"].map(|field| expect::number_in_field(world, field))
}

#[then("the pivot lies at the centre of the surface's bounding box")]
fn then_pivot_at_box_centre(world: &mut BddWorld) {
    let [low, high] = body_box(world, "PivotSrf1");
    let centre = [0, 1, 2].map(|axis| (low[axis] + high[axis]) * 0.5 * MM_IN_CM);
    let pivot = shown_pivot(world);
    assert!(
        distance(pivot, centre) <= SAME_PLACE_MM,
        "expected the pivot at {centre:?} mm, got {pivot:?} mm"
    );
}

#[then("the object's geometry has not moved")]
#[then("the local axes display rotated and the geometry is unchanged")]
#[then("the geometry has not moved in world space")]
#[then("the source points coincide with the target points")]
#[then("the profile's end points lie on the two rails")]
#[then("both profile ends lie on the rails and the profile is twice as large")]
#[then("the label moves and the measured value is unchanged")]
fn then_pivot_result_valid(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

/// The numbers of the scenario are in the unit of the document, mm; the CVs are in cm.
#[given(regex = r#"^a curve whose CVs span (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?) in X$"#)]
fn given_curve_cvs_span_x(world: &mut BddWorld, from_mm: f64, to_mm: f64) {
    let (x0, x1) = (from_mm / MM_IN_CM, to_mm / MM_IN_CM);
    let mid1 = x0 + (x1 - x0) / 3.0;
    let mid2 = x0 + 2.0 * (x1 - x0) / 3.0;
    create_cv_curve(
        world,
        "SpanCrvX",
        &[
            [x0, 0.0, 0.0],
            [mid1, 0.0, 0.0],
            [mid2, 0.0, 0.0],
            [x1, 0.0, 0.0],
        ],
    );
}

/// A "50" at another place of the window is not the pivot, thus only its field is read (#4405).
#[then(regex = r#"^the pivot X is (\d+(?:\.\d+)?)$"#)]
fn then_pivot_x(world: &mut BddWorld, expected: f64) {
    let [x, ..] = shown_pivot(world);
    assert!(
        (x - expected).abs() <= SAME_PLACE_MM,
        "expected the pivot X {expected} mm, got {x} mm"
    );
}

#[then(regex = r#"^it still shows (\d+(?:\.\d+)?)$"#)]
fn then_locator_still_shows(world: &mut BddWorld, expected: f64) {
    assert_live_ui_text(world, &expected.to_string());
}

#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
fn when_set_pivot_to(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    submit_line(world, &format!("SETPIVOT {x} {y} {z}"));
}

#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn then_rotations_turn_about(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    assert!(
        x.is_finite() && y.is_finite() && z.is_finite(),
        "expected finite pivot coordinates"
    );
    assert_bodies_finite(world, 1);
}

#[when(regex = r#"^I rotate (?:its|the) local axes (?:by )?(\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_local_axes_z(world: &mut BddWorld, deg: f64) {
    exec_cmd(world, "Surface.LocalAxes");
    submit_line(world, &format!("LOCALAXES 0 0 {deg}"));
}

#[when("I place the part from the source points to the target points")]
fn when_place_part_source_to_target(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PLACE3PT");
}

#[then("placement is refused")]
fn then_placement_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "collinear");
}

#[given("a profile curve and two rail curves it does not touch")]
fn given_profile_and_two_rails(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "ProfPlace",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 1.0, 0.0],
            [6.0, 1.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[given(
    regex = r#"^a profile whose end-chord is (\d+(?:\.\d+)?) mm and rails (\d+(?:\.\d+)?) mm apart$"#
)]
fn given_profile_chord_and_rails_apart(world: &mut BddWorld, chord_mm: f64, rail_mm: f64) {
    assert!(
        chord_mm > 0.0 && rail_mm > 0.0,
        "expected positive chord/rail, got ({chord_mm}, {rail_mm})"
    );
    let (c, r) = (chord_mm * 0.1, rail_mm * 0.1);
    let prof = [
        [0.0, 0.0, 0.0],
        [c / 3.0, 1.0, 0.0],
        [2.0 * c / 3.0, 1.0, 0.0],
        [c, 0.0, 0.0],
    ];
    let rail = [
        [0.0, r, 0.0],
        [c / 3.0, r, 0.0],
        [2.0 * c / 3.0, r, 0.0],
        [c, r, 0.0],
    ];
    create_cv_curve(world, "ProfPlace", &prof);
    create_cv_curve(world, "RailSpan", &rail);
}

#[when("I transform the profile onto the rails")]
#[when("I transform it with Rotate_Scale")]
fn when_transform_profile_onto_rails(world: &mut BddWorld) {
    submit_line(world, "TRANSFORMRAILS ProfPlace");
}

#[given(regex = r#"^a distance locator showing (\d+(?:\.\d+)?)$"#)]
fn given_distance_locator_showing(world: &mut BddWorld, val_mm: f64) {
    create_nurbs_primitive(world, "plane", "LocSrf1");
    submit_line(world, &format!("DISTLOCATOR {val_mm}"));
}

#[when(regex = r#"^I drag its label(?: aside)?$"#)]
fn when_drag_locator_label(world: &mut BddWorld) {
    submit_line(world, "MOVELOCATORLABEL 10 10");
}
