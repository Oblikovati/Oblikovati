// SPDX-License-Identifier: GPL-2.0-only
//! The options for the faces where an extrusion ends (#4432).
use crate::{
    features::{
        PartFeatureKind::Extrude,
        test_args_fixture::{Fixture, chosen, fixture, selected},
    },
    kernel::body_queries::hex_key,
};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;
use std::f64::consts::PI;

const RADIUS: f64 = 0.1;
/// The volume of the profile for each centimeter of its length.
const PER_CM: f64 = PI * RADIUS * RADIUS;

fn circle(part: &mut Fixture, name: &str, plane: SketchPlane, at: [f64; 2], radius: f64) -> i64 {
    // The sketch of the fixture has its own identities, up to 11.
    for _ in 0..20 {
        part.doc.allocate_id_wire().unwrap();
    }
    let mut sketch = Sketch2D::default();
    let [center, curve] = [0, 1].map(|_| SketchEntityId(part.doc.allocate_id_wire().unwrap()));
    sketch.add_point(center, at).unwrap();
    sketch.add_circle(curve, center, radius).unwrap();
    let sketch = part.doc.add_sketch(name, plane, sketch);
    part.position(sketch.unwrap().0)
}

/// A cylinder along Z with a radius of 5 mm around the origin.
fn cylinder() -> Fixture {
    let mut part = fixture();
    let sketch = circle(&mut part, "Post", SketchPlane::xy(), [0.0, 0.0], 0.5);
    let post = json!({ "sketchIndex": sketch, "distance": "40 mm" });
    part.add("extrude", post);
    part
}

fn round_face(part: &mut Fixture) -> String {
    let result = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (result.scope(), result.document_guid());
    let body = result.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(scope, guid).unwrap();
    let items = keys.iter().map(|key| format!("face:{}", hex_key(key)));
    let mut round = items.filter(|item| result.is_curved_face(item));
    round.next().expect("the wall of the cylinder")
}

/// Extrude a small circle on the plane X = -2 cm to the wall of the cylinder.
fn to_the_wall(part: &mut Fixture, is_nearer: bool) -> f64 {
    let mut plane = SketchPlane::xy().recipe();
    plane.origin = [-2.0, 0.0, 2.0];
    (plane.x_axis, plane.y_axis) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let plane = SketchPlane::from_recipe(plane, SketchPlane::xy().options()).unwrap();
    let sketch = circle(part, "Rod", plane, [0.0, 0.0], RADIUS);
    let index = usize::try_from(sketch).unwrap();
    let sketch = part.doc.sketches().sketches()[index].id().0;
    let (profile, wall) = (format!("sketch:{sketch}/profile/0"), round_face(part));
    let before = part.volume();
    let values = [
        ("profiles", selected([&profile])),
        ("boolean", chosen("New Solid")),
        ("extent", chosen("To Face")),
        ("to_face", selected([&wall])),
        ("curved_end", PanelValue::Toggle(true)),
        ("alternate_solution", PanelValue::Toggle(is_nearer)),
    ];
    part.panel(Extrude, &values);
    part.volume() - before
}

#[test]
fn the_alternate_solution_ends_at_the_nearer_side_of_a_curved_face() {
    // The wall is not flat, thus the end of the rod is a little longer or shorter in the middle.
    let sag = 0.01 * PER_CM;
    for (is_nearer, length) in [(true, 1.5), (false, 2.5)] {
        let mut part = cylinder();
        let volume = to_the_wall(&mut part, is_nearer);
        assert!(
            (volume - length * PER_CM).abs() < sag,
            "{is_nearer}: {volume}"
        );
        let shown = part.shown("alternate_solution");
        assert_eq!(shown, PanelValue::Toggle(is_nearer));
        part.assert_panel_shows_all_inputs();
    }
}

/// The block covers X from 1 to 2 cm. The circle is around X = 1 cm, thus the top of the block
/// covers only one half of it.
fn half_covered_profile(part: &mut Fixture, extend: bool) -> Result<serde_json::Value, String> {
    rod_to_the_top(part, 1.0, extend)
}

/// Extrude a circle around `x` from a plane 3 cm above the block down to its top.
fn rod_to_the_top(part: &mut Fixture, x: f64, extend: bool) -> Result<serde_json::Value, String> {
    part.add("extrude", json!({ "sketchIndex": 0, "distance": "20 mm" }));
    let mut plane = SketchPlane::xy().recipe();
    plane.origin = [0.0, 0.0, 5.0];
    let plane = SketchPlane::from_recipe(plane, SketchPlane::xy().options()).unwrap();
    let sketch = circle(part, "Half", plane, [x, 0.5], RADIUS);
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let args = json!({
        "sketchIndex": sketch, "extent": "to-face", "direction": "negative",
        "toFace": top.strip_prefix("face:").unwrap(), "extendFace": extend,
    });
    part.try_add("extrude", args)
}

#[test]
fn a_face_that_covers_a_part_of_the_profile_ends_it_only_when_it_is_extended() {
    let mut part = fixture();
    half_covered_profile(&mut part, true).unwrap();
    part.assert_volume(2.0 + 3.0 * PER_CM);
    let sick = half_covered_profile(&mut fixture(), false).unwrap();
    assert_eq!(sick["healthy"], false);
    let reason = sick["reason"].as_str().unwrap();
    assert!(reason.contains("did not intersect"), "{reason}");
}

#[test]
fn a_face_that_covers_the_profile_ends_it_without_an_extension() {
    let mut part = fixture();
    rod_to_the_top(&mut part, 1.5, false).unwrap();
    part.assert_volume(2.0 + 3.0 * PER_CM);
}

#[test]
fn an_option_for_a_face_needs_a_face() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "distance": "5 mm", "extendFace": false });
    let refused = part.try_add("extrude", args).unwrap_err();
    assert!(refused.contains("an extent with a face"), "{refused}");
}
