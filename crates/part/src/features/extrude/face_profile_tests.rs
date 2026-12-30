// SPDX-License-Identifier: GPL-2.0-only
//! A planar face as the profile of an extrusion (#4432).
use crate::{
    features::{
        PartFeatureKind::Extrude,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    kernel::body_queries::hex_key,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A block of 1 x 1 x 2 cm.
fn block() -> Fixture {
    let mut part = fixture();
    // The sketch of the fixture has its own identities, up to 11.
    for _ in 0..20 {
        part.doc.allocate_id_wire().unwrap();
    }
    part.add("extrude", json!({ "sketchIndex": 0, "distance": "20 mm" }));
    part
}

/// Cut a round hole with a radius of 3 mm through the block.
fn drill(part: &mut Fixture) {
    let mut sketch = Sketch2D::default();
    let [center, circle] = [101, 102].map(SketchEntityId);
    sketch.add_point(center, [1.5, 0.5]).unwrap();
    sketch.add_circle(circle, center, 0.3).unwrap();
    let sketch = part.doc.add_sketch("Bore", SketchPlane::xy(), sketch);
    let sketch = part.position(sketch.unwrap().0);
    let cut = json!({ "sketchIndex": sketch, "distance": "20 mm", "operation": "cut" });
    part.add("extrude", cut);
}

#[test]
fn the_boundary_of_a_face_is_the_profile() {
    let mut part = block();
    let top = part.face([1.5, 0.5, 2.0], UP);
    part.panel(
        Extrude,
        &[("profiles", selected([&top])), ("distance", typed("5 mm"))],
    );
    part.assert_volume(2.5);
    assert_eq!(part.body_count(), 1, "Join adds to the block");
    let sketches = part.doc.sketches().sketches();
    assert_eq!(sketches.len(), 2, "the face has a sketch of its own");
    assert_eq!(sketches[1].geometry().lines().len(), 4);
}

/// The search for the profiles of a sketch on a face failed: it asked for the place of the face.
#[test]
fn a_sketch_on_a_face_gives_its_profiles() {
    let mut part = block();
    let top = part.face([1.5, 0.5, 2.0], UP);
    part.panel(Extrude, &[("profiles", selected([&top]))]);
    let sketch = part.doc.sketches().sketches()[1].id();
    let profiles = part.doc.sketch_profiles(sketch).unwrap();
    assert_eq!(profiles.len(), 1);
    assert!((profiles[0].area - 1.0).abs() < 1.0e-9);
}

#[test]
fn an_edit_of_the_extrusion_shows_the_profile_of_the_face() {
    let mut part = block();
    let top = part.face([1.5, 0.5, 2.0], UP);
    part.panel(Extrude, &[("profiles", selected([&top]))]);
    let sketch = part.doc.sketches().sketches()[1].id().0;
    let shown = format!("sketch:{sketch}/profile/0");
    assert_eq!(part.shown("profiles"), selected([&shown]));
}

#[test]
fn a_hole_in_the_face_stays_a_hole() {
    let mut part = block();
    drill(&mut part);
    let before = part.volume();
    let top = part.face([1.5, 0.5, 2.0], UP);
    part.panel(
        Extrude,
        &[("profiles", selected([&top])), ("distance", typed("20 mm"))],
    );
    part.assert_volume(2.0 * before);
}

#[test]
fn a_face_that_is_not_flat_is_refused() {
    let mut part = block();
    drill(&mut part);
    let result = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (result.scope(), result.document_guid());
    let body = result.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(scope, guid).unwrap();
    let is_round = |key: &&Vec<u8>| body.face_plane(scope, guid, key).is_err();
    let round = keys.iter().find(is_round).expect("the wall of the bore");
    let round = format!("face:{}", hex_key(round));
    part.assert_panel_refused(
        Extrude,
        &[("profiles", selected([&round]))],
        "a planar face",
    );
}

#[test]
fn a_face_together_with_another_profile_is_refused() {
    let mut part = block();
    let top = part.face([1.5, 0.5, 2.0], UP);
    let sketch = part.doc.sketches().sketches()[0].id().0;
    let square = format!("sketch:{sketch}/profile/0");
    let both = [("profiles", selected([&top, &square]))];
    part.assert_panel_refused(Extrude, &both, "one planar face");
}

#[test]
fn a_cut_from_a_face_goes_into_the_block() {
    let mut part = block();
    let top = part.face([1.5, 0.5, 2.0], UP);
    let values = [
        ("profiles", selected([&top])),
        ("boolean", chosen("Cut")),
        ("direction", chosen("Flipped")),
        ("distance", typed("5 mm")),
    ];
    part.panel(Extrude, &values);
    part.assert_volume(1.5);
}
