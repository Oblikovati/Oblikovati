// SPDX-License-Identifier: GPL-2.0-only
//! The Direct Edit, Sculpt, Mirror, and Loft panels as API arguments (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use crate::feature::part::PartFeatureDefinition as Definition;
use crate::kernel::body_queries::hex_key;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::f64::consts::PI;

const BOX: &str = "body/0";

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The only cylinder of the body.
fn bore_of(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(scope, guid).unwrap();
    let is_bore = |key: &&Vec<u8>| {
        let radius = body.face_cylinder_radius(scope, guid, key);
        matches!(radius, Ok(Some(_)))
    };
    let bore = keys.iter().find(is_bore).unwrap();
    format!("face:{}", hex_key(bore))
}

#[test]
fn direct_edit_moves_turns_scales_and_deletes() {
    let along_x = ("axis", selected(["origin/axis/x"]));
    let mut part = box_part();
    part.panel(Kind::DirectEdit, &[("target", selected([BOX]))]);
    part.assert_volume(2.0 * 1.1f64.powi(3));
    // The origin does not move, so the far side goes from 2 cm to 2.2 cm.
    part.face([2.2, 0.55, 1.1], [1.0, 0.0, 0.0]);

    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let drill = [
        ("placement", selected([&side])),
        ("diameter", typed("4 mm")),
    ];
    part.panel(Kind::Hole, &drill);
    let bore = bore_of(&mut part);
    let fill = [("target", selected([&bore])), ("mode", chosen("Delete"))];
    part.panel(Kind::DirectEdit, &fill);
    part.assert_volume(2.0);

    let mut part = box_part();
    let whole = [
        ("target", selected([BOX])),
        ("mode", chosen("Move")),
        along_x.clone(),
        ("distance", typed("-5 mm")),
    ];
    part.panel(Kind::DirectEdit, &whole);
    part.assert_volume(2.0);
    part.face([0.5, 0.5, 1.0], [-1.0, 0.0, 0.0]);

    let turn = [
        ("target", selected([BOX])),
        ("mode", chosen("Rotate")),
        ("axis", selected(["origin/axis/z"])),
        ("angle", typed("90 deg")),
    ];
    let mut part = box_part();
    part.panel(Kind::DirectEdit, &turn);
    part.face([-0.5, 2.0, 1.0], [0.0, 1.0, 0.0]);
}

#[test]
fn direct_edit_refuses_inputs_that_it_cannot_use() {
    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let on_body = |mode| [("target", selected([BOX])), ("mode", chosen(mode))];
    part.assert_panel_refused(Kind::DirectEdit, &on_body("Delete"), "face");
    part.assert_panel_refused(Kind::DirectEdit, &on_body("Size"), "face");
    part.assert_panel_refused(Kind::DirectEdit, &on_body("Move"), "axis");
    part.assert_panel_refused(Kind::DirectEdit, &[("target", selected([&side]))], "faces");
    part.assert_panel_refused(Kind::DirectEdit, &[], "target");
}

/// Without a selected axis the body turns about Z: at its center in the local system, and at the
/// origin of the part in the world system.
#[test]
fn a_direct_edit_turns_about_the_origin_of_its_coordinate_system() {
    let turn = |system| {
        [
            ("target", selected([BOX])),
            ("mode", chosen("Rotate")),
            ("angle", typed("90 deg")),
            ("coordinate", chosen(system)),
        ]
    };
    let mut part = box_part();
    part.panel(Kind::DirectEdit, &turn("Local"));
    part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let mut part = box_part();
    part.panel(Kind::DirectEdit, &turn("World"));
    part.face([-0.5, 2.0, 1.0], [0.0, 1.0, 0.0]);
}

/// `local` had no effect before, thus a recipe that has it keeps its axis in the part.
#[test]
fn an_older_local_rotation_keeps_its_place() {
    let mut part = box_part();
    let turn = [
        ("target", selected([BOX])),
        ("mode", chosen("Rotate")),
        ("angle", typed("90 deg")),
        ("coordinate", chosen("World")),
    ];
    part.panel(Kind::DirectEdit, &turn);
    let Definition::DirectEdit(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    let text = serde_json::to_string(&made.recipe()).unwrap();
    let text = text.replace("\"World\"", "\"Local\"");
    assert!(text.contains("\"Local\""), "{text}");
    let recipe = serde_json::from_str(&text).unwrap();
    let old = crate::feature::direct_edit::DirectEditDefinition::from_recipe(recipe).unwrap();
    let id = part.doc.features().features().last().unwrap().id();
    part.doc
        .replace_feature(id, Definition::DirectEdit(Box::new(old)))
        .unwrap();
    part.face([-0.5, 2.0, 1.0], [0.0, 1.0, 0.0]);
}

#[test]
fn direct_edit_refuses_a_snap_reference_with_its_name() {
    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let turn = [
        ("target", selected([BOX])),
        ("mode", chosen("Rotate")),
        ("snap_parallel", selected([&side])),
    ];
    part.assert_panel_refused(Kind::DirectEdit, &turn, "enter the angle");
}

#[test]
fn direct_edit_size_offsets_selected_face() {
    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let grow = [
        ("target", selected([&side])),
        ("mode", chosen("Size")),
        ("distance", typed("5 mm")),
    ];
    part.panel(Kind::DirectEdit, &grow);
    part.assert_volume(3.0);
    part.face([2.5, 0.5, 1.0], [1.0, 0.0, 0.0]);
}

#[test]
fn mirror_copies_a_feature_or_a_body_across_a_plane() {
    let across = ("mirror_plane", selected(["origin/plane/yz"]));
    let solid = ("mode", chosen("Solid"));
    let mut part = box_part();
    part.panel(
        Kind::Mirror,
        &[("sources", selected([BOX])), across.clone(), solid],
    );
    part.assert_volume(4.0);

    let body = [
        ("sources", selected([BOX])),
        across.clone(),
        ("mode", chosen("Solid")),
        ("remove_original", ON),
    ];
    let mut part = box_part();
    part.panel(Kind::Mirror, &body);
    part.assert_volume(2.0);
    part.face([-2.0, 0.5, 1.0], [-1.0, 0.0, 0.0]);

    let mut part = box_part();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let sources = ("sources", selected([BOX]));
    part.assert_panel_refused(Kind::Mirror, std::slice::from_ref(&sources), "mirror_plane");
    let at_face = [sources.clone(), ("mirror_plane", selected([&side]))];
    part.assert_panel_refused(Kind::Mirror, &at_face, "work plane");
    let features = ("mode", chosen("Features"));
    let joined = [sources, across, features, ("operation", chosen("Join"))];
    part.assert_panel_refused(Kind::Mirror, &joined, "operation");
}

/// Two circles, 2 cm apart, and a sketch with the line between their centers.
fn loft_part() -> (Fixture, [String; 3]) {
    let mut part = fixture();
    let circle = |first: u64, radius| {
        let mut sketch = Sketch2D::default();
        let center = SketchEntityId(first);
        sketch.add_point(center, [0.0, 0.0]).unwrap();
        let id = SketchEntityId(first + 1);
        sketch.add_circle(id, center, radius).unwrap();
        sketch
    };
    let raised = SketchPlane::from_directions(
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    );
    let first = part
        .doc
        .add_sketch("First", SketchPlane::xy(), circle(41, 1.0));
    let last = part
        .doc
        .add_sketch("Last", raised.unwrap(), circle(43, 2.0));
    let mut line = Sketch2D::default();
    for (id, end) in [(51, [0.0, 0.0]), (52, [0.0, -2.0])] {
        line.add_point(SketchEntityId(id), end).unwrap();
    }
    let ends = [SketchEntityId(51), SketchEntityId(52)];
    line.add_line(SketchEntityId(53), ends).unwrap();
    let line = part.doc.add_sketch("Line", SketchPlane::xz(), line);
    let ids = [first, last, line].map(|sketch| format!("sketch:{}", sketch.unwrap().0));
    (part, ids)
}

#[test]
fn loft_joins_two_circles_and_follows_a_center_line() {
    let (mut part, [first, last, line]) = loft_part();
    let sections = ("sections", selected([&first, &last]));
    part.panel(Kind::Loft, std::slice::from_ref(&sections));
    // A cone frustum: h/3 (A1 + A2 + sqrt(A1 A2)).
    part.assert_volume(2.0 / 3.0 * PI * (1.0 + 4.0 + 2.0));

    let (mut part, _) = loft_part();
    let along = ("centerline", selected([&line]));
    let placed = [
        sections.clone(),
        along,
        ("path", chosen("With Placed Sections")),
        ("placed_position", typed("0.4")),
        ("placed_scale", typed("1.2")),
    ];
    part.panel(Kind::Loft, &placed);
    let recipe = match part.last() {
        Definition::SketchLoft(def) => def.recipe().clone(),
        other => panic!("{}", other.kind()),
    };
    let stop = recipe.placed.unwrap();
    assert_eq!((stop.position, stop.area_scale), (0.4, 1.2));

    let (mut part, _) = loft_part();
    let angled = [
        sections.clone(),
        ("output", chosen("Surface")),
        ("start", chosen("Angle")),
        ("takeoff_angle", typed("80 deg")),
    ];
    part.panel(Kind::Loft, &angled);
    let solid = [sections.clone(), ("start", chosen("Angle"))];
    part.assert_panel_refused(Kind::Loft, &solid, "loft");
    let without_line = [sections, ("path", chosen("With Center Line"))];
    part.assert_panel_refused(Kind::Loft, &without_line, "centerline");
}

#[test]
fn a_loft_keeps_its_path_mode_and_a_surface_has_its_own_name() {
    let (mut part, [first, last, line]) = loft_part();
    let sections = ("sections", selected([&first, &last]));
    let values = [
        sections.clone(),
        ("path", chosen("With Center Line")),
        ("centerline", selected([&line])),
    ];
    part.panel(Kind::Loft, &values);
    assert_eq!(part.shown("path"), chosen("With Center Line"));
    let (mut part, _) = loft_part();
    part.panel(Kind::Loft, &[sections, ("output", chosen("Surface"))]);
    let made = part.doc.features().features().last().unwrap();
    assert!(made.name().starts_with("LoftSrf"), "{}", made.name());
    assert_eq!(part.shown("path"), chosen("With Rails"));
}

/// A center line and its section were in the panel of a loft that has rails (#4432).
#[test]
fn the_loft_panel_shows_the_fields_of_its_path_mode() {
    use super::loft::is_shown;
    for (field, path, start, expected) in [
        ("rails", "With Rails", "Free", true),
        ("rails", "With Center Line", "Free", false),
        ("centerline", "With Rails", "Free", false),
        ("centerline", "With Placed Sections", "Free", true),
        ("placed_scale", "With Center Line", "Free", false),
        ("placed_scale", "With Placed Sections", "Free", true),
        ("takeoff_weight", "With Rails", "Free", false),
        ("takeoff_weight", "With Rails", "Angle", true),
    ] {
        assert_eq!(
            is_shown(field, path, start),
            expected,
            "{field} {path} {start}"
        );
    }
}

#[test]
fn sculpt_needs_surface_bodies() {
    let mut part = box_part();
    part.assert_panel_refused(Kind::Sculpt, &[], "surfaces");
    let not_a_surface = [("surfaces", selected([BOX]))];
    part.assert_panel_refused(Kind::Sculpt, &not_a_surface, "surface");
}
