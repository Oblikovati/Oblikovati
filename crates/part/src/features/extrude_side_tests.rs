// SPDX-License-Identifier: GPL-2.0-only
//! A cut goes to the side of the sketch that has the solid (#4424).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};

const PROFILE: &str = "sketch:2/profile/0";

fn is_behind(part: &mut Fixture) -> bool {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.is_material_behind(&part.doc, PROFILE).unwrap()
}

#[test]
fn only_a_solid_behind_the_sketch_turns_a_cut() {
    for (direction, behind) in [("Default", false), ("Flipped", true), ("Symmetric", false)] {
        let mut part = fixture();
        assert!(!is_behind(&mut part), "no solid is on a side");
        let block = [
            ("profiles", selected([PROFILE])),
            ("direction", chosen(direction)),
            ("distance", typed("20 mm")),
        ];
        part.panel(Kind::Extrude, &block);
        assert_eq!(is_behind(&mut part), behind, "{direction}");
    }
}

/// The cylinder touches the plane of the sketch along a line. The first hit of its face is there,
/// thus a look from the sketch did not see the solid behind that line.
#[test]
fn a_cylinder_that_touches_the_sketch_plane_is_behind_it() {
    let mut part = fixture();
    let cylinder = serde_json::json!({
        "kind": "cylinderCone", "bottom": [1.5, -1.0, -0.5], "top": [1.5, 2.0, -0.5],
        "bottomRadius": 0.5, "topRadius": 0.5,
    });
    part.add_primitive(&cylinder);
    assert!(is_behind(&mut part));
}

#[test]
fn a_face_is_not_a_profile() {
    let mut part = fixture();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let refused = evaluated.is_material_behind(&part.doc, "1,2,3");
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains("a profile of a sketch"), "{refused}");
}
