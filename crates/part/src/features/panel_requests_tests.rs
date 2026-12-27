// SPDX-License-Identifier: GPL-2.0-only
//! Each field of a sketch, pattern, or body panel changes the feature that the panel makes (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use crate::feature::part::PartFeatureDefinition as Definition;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::f64::consts::PI;

const BOX: &str = "body/0";

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The number of the only sketch in the fixture.
fn sketch(part: &Fixture) -> u64 {
    part.doc.sketches().sketches()[0].id().0
}

#[test]
fn the_extrude_panel_uses_its_extent_distance_taper_and_operation() {
    let mut part = fixture();
    let sketch = format!("sketch:{}/profile/0", sketch(&part));
    let profile = ("profiles", selected([&sketch]));
    part.panel(Kind::Extrude, std::slice::from_ref(&profile));
    part.assert_volume(1.0);
    let higher = [profile.clone(), ("distance", typed("30 mm"))];
    part.panel(Kind::Extrude, &higher);
    part.assert_volume(3.0);
    let cut = [
        ("extent", chosen("Through All")),
        ("boolean", chosen("Cut")),
    ];
    part.assert_panel_refused(
        Kind::Extrude,
        &[cut[0].clone(), ("distance", typed("x"))],
        "x",
    );
    part.panel(
        Kind::Extrude,
        &[("distance", typed("5 mm")), cut[1].clone()],
    );
    part.assert_volume(2.5);
    let symmetric = [
        ("direction", chosen("Symmetric")),
        ("boolean", chosen("New Solid")),
    ];
    part.panel(Kind::Extrude, &symmetric);
    part.assert_volume(3.5);
}

#[test]
fn the_extrude_panel_can_stop_at_a_face_or_use_a_taper() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let to_face = [
        ("extent", chosen("To Face")),
        ("to_face", selected([&top])),
        ("boolean", chosen("New Solid")),
    ];
    part.panel(Kind::Extrude, &to_face);
    part.assert_volume(4.0);
    part.assert_panel_refused(Kind::Extrude, &to_face[..1], "to_face");
    let mut part = fixture();
    part.panel(Kind::Extrude, &[("taper", typed("5 deg"))]);
    assert!((part.volume() - 1.0).abs() > 0.05, "{}", part.volume());
}

#[test]
fn a_panel_does_not_guess_the_sketch() {
    let mut part = fixture();
    let missing = [("profiles", selected(["sketch:99"]))];
    part.assert_panel_refused(Kind::Extrude, &missing, "99");
    let curve = [("profiles", selected(["sketch:2/entity/5"]))];
    part.assert_panel_refused(Kind::Extrude, &curve, "a profile");
    let point = [("profiles", selected(["pt3:0,0,0"]))];
    part.assert_panel_refused(Kind::Extrude, &point, "sketch:<id>");
    let second = Sketch2D::default();
    let plane = SketchPlane::xy();
    part.doc.add_sketch("Sketch2", plane, second).unwrap();
    part.assert_panel_refused(Kind::Extrude, &[], "the part has 2");
}

#[test]
fn the_revolve_panel_turns_the_profile_about_the_selected_line() {
    let mut part = fixture();
    let axis = format!("sketch:{}/entity/9", sketch(&part));
    let axis = ("axis", selected([&axis]));
    part.panel(Kind::Revolve, &[axis.clone(), ("angle", typed("180 deg"))]);
    part.assert_volume(1.5 * PI);
    part.assert_panel_refused(Kind::Revolve, &[], "axis");
    let datum = [("axis", selected(["origin/axis/y"]))];
    part.assert_panel_refused(Kind::Revolve, &datum, "a line in the profile sketch");
    let mut part = fixture();
    part.panel(Kind::Revolve, &[axis, ("surface", ON)]);
    let body = part.eval.evaluate(&mut part.doc).unwrap();
    assert!(
        body.evaluation()
            .ordered_bodies()
            .all(|body| body.is_surface())
    );
}

/// Add an open path of 3 cm along Z and a line that is not a part of it.
fn add_path(part: &mut Fixture) -> u64 {
    add_path_to(part, 3.0)
}

/// The Y axis of the XZ plane is opposite to Z, thus a negative end is above the XY plane.
fn add_path_to(part: &mut Fixture, end: f64) -> u64 {
    let mut path = Sketch2D::default();
    let ends = [[1.0, 0.0], [1.0, end], [5.0, 0.0], [5.0, 1.0]];
    for (id, end) in (21..).zip(ends) {
        path.add_point(SketchEntityId(id), end).unwrap();
    }
    for (id, [start, end]) in [(25, [23, 24]), (26, [21, 22])] {
        let ends = [SketchEntityId(start), SketchEntityId(end)];
        path.add_line(SketchEntityId(id), ends).unwrap();
    }
    let added = part.doc.add_sketch("Path", SketchPlane::xz(), path);
    added.unwrap().0
}

#[test]
fn the_sweep_panel_follows_the_path_that_has_the_selected_curve() {
    let mut part = fixture();
    let profile = format!("sketch:{}", sketch(&part));
    let path = add_path(&mut part);
    let along = format!("sketch:{path}/entity/26");
    let values = [
        ("profile", selected([&profile])),
        ("path", selected([&along])),
    ];
    part.panel(Kind::Sweep, &values);
    part.assert_volume(3.0);
    part.assert_panel_refused(Kind::Sweep, &values[..1], "path");
    let both = format!("sketch:{path}/entity/25");
    let both = [values[0].clone(), ("path", selected([&along, &both]))];
    part.assert_panel_refused(Kind::Sweep, &both, "one path");
    let twisted = [
        values[0].clone(),
        values[1].clone(),
        ("orientation", chosen("Fixed")),
        ("twist", typed("90 deg")),
    ];
    // The panel does not show the twist of a fixed section, thus the value has no effect.
    part.panel(Kind::Sweep, &twisted);
    part.assert_volume(6.0);
}

/// A circle with a radius of 0.2 cm in the bottom face of the box.
fn add_circle_profile(part: &mut Fixture) -> String {
    let mut circle = Sketch2D::default();
    let [center, curve] = [31, 32].map(SketchEntityId);
    circle.add_point(center, [1.5, 0.5]).unwrap();
    circle.add_circle(curve, center, 0.2).unwrap();
    let added = part.doc.add_sketch("Circle", SketchPlane::xy(), circle);
    format!("sketch:{}", added.unwrap().0)
}

#[test]
fn a_sweep_with_a_surface_output_uses_no_operation() {
    let mut part = box_part();
    let profile = add_circle_profile(&mut part);
    let path = format!("sketch:{}/entity/26", add_path(&mut part));
    let values = [
        ("profile", selected([&profile])),
        ("path", selected([&path])),
        ("surface", ON),
        // The panel hides this field, thus the value of the time before has no effect.
        ("boolean", chosen("Join")),
    ];
    let made = part.panel(Kind::Sweep, &values);
    assert_eq!(made["name"], "SweepSrf1", "{made}");
    assert_eq!(part.body_count(), 2);
}

#[test]
fn a_sweep_can_keep_only_the_common_part() {
    let mut part = box_part();
    let profile = add_circle_profile(&mut part);
    let path = format!("sketch:{}/entity/26", add_path_to(&mut part, -3.0));
    let values = [
        ("profile", selected([&profile])),
        ("path", selected([&path])),
        ("boolean", chosen("Intersect")),
    ];
    part.panel(Kind::Sweep, &values);
    assert_eq!(part.body_count(), 1);
    // The box is 2 cm high and the sweep is 3 cm high.
    part.assert_volume(PI * 0.2 * 0.2 * 2.0);
}

#[test]
fn a_rectangular_pattern_uses_both_directions() {
    let mut part = box_part();
    let grid = [
        ("sources", selected([BOX])),
        ("count1", typed("3")),
        ("spacing1", typed("10 mm")),
        ("count2", typed("2")),
        ("spacing2", typed("20 mm")),
        ("direction2", selected(["origin/axis/z"])),
    ];
    part.panel(Kind::RectangularPattern, &grid);
    part.assert_volume(12.0);
    let recipe = match part.last() {
        Definition::RectangularPattern(def) => def.recipe(),
        other => panic!("{}", other.kind()),
    };
    assert_eq!(recipe.steps, [[1.0, 0.0, 0.0], [0.0, 0.0, 2.0]]);
    let id = part.doc.features().features().last().unwrap().id();
    let back = [("reverse1".to_owned(), ON)].into();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &back).unwrap();
    let Definition::RectangularPattern(def) = part.last() else {
        panic!("expected the same pattern after its edit");
    };
    assert_eq!(def.recipe().steps, [[-1.0, 0.0, 0.0], [0.0, 0.0, 2.0]]);
    let half = [("sources", selected([BOX])), ("count1", typed("2.5"))];
    part.assert_panel_refused(Kind::RectangularPattern, &half, "whole number");
}

#[test]
fn a_circular_pattern_turns_about_the_selected_axis() {
    let mut part = box_part();
    let joined = part.panel(Kind::Extrude, &[("distance", typed("30 mm"))]);
    let source = format!("feature:{}", joined["id"]);
    let turn = [
        ("sources", selected([&source])),
        ("axis", selected(["origin/axis/z"])),
        ("count", typed("3")),
        ("angle", typed("20 deg")),
        ("spacing", chosen("Between")),
        ("mid_plane", ON),
    ];
    part.assert_panel_refused(Kind::CircularPattern, &turn[..1], "axis");
    part.panel(Kind::CircularPattern, &turn);
    let recipe = match part.last() {
        Definition::CircularPattern(def) => def.recipe(),
        other => panic!("{}", other.kind()),
    };
    assert_eq!((recipe.count, recipe.mid_plane), (3, true));
    assert_eq!(format!("{:?}", recipe.spacing), "Between");
    let angle = recipe.angle.resolve(part.doc.parameters()).unwrap();
    assert!((angle - 20f64.to_radians()).abs() < 1e-12, "{angle}");
}

#[test]
fn a_body_moves_freely_along_an_axis_or_about_it() {
    let center = |part: &mut Fixture| {
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let body = evaluated.evaluation().ordered_bodies().next().unwrap();
        let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
        let bounds = body.bounding_box(scope, guid).unwrap();
        [0, 1, 2].map(|axis| (bounds[axis] + bounds[axis + 3]) / 2.0)
    };
    let bodies = ("bodies", selected([BOX]));
    let cases = [
        (vec![("dy", typed("20 mm"))], [2.5, 2.5, 1.0]),
        (
            vec![
                ("mode", chosen("MoveAlongRay")),
                ("axis", selected(["origin/axis/z"])),
                ("distance", typed("30 mm")),
            ],
            [1.5, 0.5, 4.0],
        ),
        (
            vec![
                ("mode", chosen("RotateAboutLine")),
                ("axis", selected(["origin/axis/z"])),
                ("angle", typed("180 deg")),
            ],
            [-1.5, -0.5, 1.0],
        ),
    ];
    for (mut values, expected) in cases {
        let mut part = box_part();
        values.push(bodies.clone());
        part.panel(Kind::MoveBody, &values);
        let name = part.doc.features().features().last().unwrap().name();
        assert_eq!(name, "Move1");
        let center = center(&mut part);
        let off = (0..3).map(|axis| (center[axis] - expected[axis]).abs());
        assert!(off.fold(0.0, f64::max) < 1e-6, "{center:?} != {expected:?}");
    }
    let no_axis = [bodies, ("mode", chosen("MoveAlongRay"))];
    box_part().assert_panel_refused(Kind::MoveBody, &no_axis, "axis");
}

#[test]
fn combine_and_delete_use_the_selected_bodies() {
    let mut part = box_part();
    let second = [("boolean", chosen("New Solid"))];
    part.panel(Kind::Extrude, &second);
    part.assert_volume(3.0);
    let cut = [
        ("base_body", selected(["body/0"])),
        ("tool_bodies", selected(["body/1"])),
        ("operation", chosen("Cut")),
        ("keep_toolbodies", ON),
    ];
    part.panel(Kind::Combine, &cut);
    part.assert_volume(2.0);
    let consumed = [
        ("bodies", selected(["body/0"])),
        ("scope", chosen("KeepConsumed")),
    ];
    part.assert_panel_refused(Kind::DeleteBody, &consumed, "scope");
    part.panel(Kind::DeleteBody, &consumed[..1]);
    part.assert_volume(1.0);
    part.assert_panel_refused(Kind::DeleteBody, &[], "bodies");
}
