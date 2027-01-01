// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
    vec3,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};

const AXIS_Y: &str = "origin/axis/y";

/// A part with a line of 4 cm beside the Y axis, and the selection of the line.
fn part_with_line() -> (Fixture, String) {
    let (mut part, mut sketch) = (fixture(), Sketch2D::default());
    let ends = [SketchEntityId(101), SketchEntityId(102)];
    for (id, at) in ends.into_iter().zip([[3.0, 0.0], [3.0, 4.0]]) {
        sketch.add_point(id, at).unwrap();
    }
    sketch.add_line(SketchEntityId(103), ends).unwrap();
    let id = part.doc.add_sketch("Profile", SketchPlane::xy(), sketch);
    let line = format!("sketch:{}/entity/103", id.unwrap().0);
    (part, line)
}

/// The panel values after one edit for each of `edits`.
fn edited(edits: &[(&str, PanelValue)]) -> InitialPanelValues {
    let (mut values, sheet) = (
        InitialPanelValues::new(),
        ParameterSheet::new(Default::default()),
    );
    for (field, value) in edits {
        values.insert((*field).into(), value.clone());
        follow_turn(field, &mut values, &sheet);
    }
    values
}

fn assert_degrees(values: &InitialPanelValues, expected: &[(&str, f64)]) {
    for (field, angle) in expected {
        let shown = degrees(&values[*field], &ParameterSheet::new(Default::default())).unwrap();
        assert!((shown - angle).abs() < 1e-9, "{field}: {shown}");
    }
}

#[test]
fn the_sweep_angle_is_the_segments_times_their_angle() {
    let values = edited(&[("segments", typed("2")), ("perSegment", typed("80 deg"))]);
    assert_degrees(&values, &[("angle", 160.0), ("endAngle", 160.0)]);
}

#[test]
fn the_sweep_angle_changes_the_angle_of_a_segment() {
    let values = edited(&[("startAngle", typed("10")), ("angle", typed("180 deg"))]);
    assert_degrees(&values, &[("perSegment", 45.0), ("endAngle", 190.0)]);
}

#[test]
fn two_angles_give_the_sweep_between_them() {
    let values = edited(&[
        ("startAngle", typed("30 deg")),
        ("endAngle", typed("120 deg")),
    ]);
    assert_degrees(&values, &[("angle", 90.0), ("perSegment", 22.5)]);
}

#[test]
fn a_field_without_a_number_changes_nothing() {
    let values = edited(&[("segments", typed("2 mm +"))]);
    assert_eq!(values.len(), 1);
}

#[test]
fn a_side_glass_has_two_angles_and_no_segments() {
    let values = edited(&[("surfaceType", chosen(BARREL))]);
    assert_degrees(&values, &[("angle", GLASS_TURN), ("endAngle", GLASS_TURN)]);
    assert!(is_shown("endAngle", &values) && !is_shown("segments", &values));
    assert!(is_shown("segments", &InitialPanelValues::new()));
}

fn made_patch(part: &Fixture) -> NurbsSurfacePatch {
    operation(part.last()).unwrap().build_patch().unwrap()
}

#[test]
fn the_panel_keeps_all_options_and_makes_the_turn() {
    let (mut part, line) = part_with_line();
    let values = [
        ("profile", selected([&line])),
        ("axis", selected([AXIS_Y])),
        ("startAngle", typed("30 deg")),
        ("angle", typed("180 deg")),
        ("segments", typed("2")),
        ("degree", typed("4")),
        ("pitch", typed("5 mm")),
    ];
    part.panel(Kind::RevolvedSurface, &values);
    let shown = show(part.last(), &part.doc);
    assert_degrees(&shown, &[("startAngle", 30.0), ("endAngle", 210.0)]);
    assert_degrees(
        &shown,
        &[("perSegment", 90.0), ("segments", 2.0), ("degree", 4.0)],
    );
    let patch = made_patch(&part);
    let [start, end] = [0.0, 1.0].map(|u| patch.eval(u, 0.0));
    let radius = (start[0].hypot(start[2]), end[0].hypot(end[2]));
    assert!((radius.0 - 3.0).abs() < 1e-9 && (radius.1 - 3.0).abs() < 1e-9);
    assert!((end[1] - start[1] - 0.25).abs() < 1e-9, "half of the pitch");
    assert!((vec3::dist(start, end) - 6.0_f64.hypot(0.25)).abs() < 1e-9);
}

#[test]
fn a_side_glass_refuses_the_options_of_a_freeform_turn() {
    let (mut part, line) = part_with_line();
    let mut values = vec![
        ("profile", selected([&line])),
        ("axis", selected([AXIS_Y])),
        ("surfaceType", chosen(BARREL)),
        ("angle", typed("60 deg")),
    ];
    part.panel(Kind::RevolvedSurface, &values);
    let patch = made_patch(&part);
    assert_eq!((patch.u_degree, patch.cv_grid.len()), (2, 3));
    values[3] = ("angle", typed("200 deg"));
    part.assert_panel_refused(Kind::RevolvedSurface, &values, "side glass turn 200");
}

/// The panel gives each option, thus it could not show a revolve that the API made without them.
#[test]
fn a_revolve_without_options_opens_in_the_panel_and_stays_the_same() {
    let (mut part, line) = part_with_line();
    let values = [
        ("profile", selected([&line])),
        ("axis", selected([AXIS_Y])),
        ("angle", typed("200 deg")),
        ("segments", typed("3")),
        ("degree", typed("2")),
    ];
    part.panel(Kind::RevolvedSurface, &values);
    let Some(SurfacingOperation::Revolve { turn: None, .. }) = operation(part.last()) else {
        panic!("expected no options, got {:?}", operation(part.last()));
    };
    let (without, mut with) = (made_patch(&part), operation(part.last()).unwrap().clone());
    if let SurfacingOperation::Revolve {
        turn, angle_rad, ..
    } = &mut with
    {
        *turn = Some(plain_turn(*angle_rad));
    }
    assert_eq!(with.build_patch().unwrap(), without);
}
