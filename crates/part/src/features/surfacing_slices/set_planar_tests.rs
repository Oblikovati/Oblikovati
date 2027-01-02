// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, ON, fixture},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;

/// A closed square of 4 cm with one corner at the height `lift`; gives its edge and its points.
fn add_loop(part: &mut Fixture, lift: f64) -> String {
    let args = json!({ "degree": 1, "points": square(lift) });
    part.add("cvCurve", args);
    part.edges().last().unwrap().0.clone()
}

fn square(lift: f64) -> [[f64; 3]; 5] {
    let corner = [4.0, 4.0, lift];
    [[0.0; 3], [4.0, 0.0, 0.0], corner, [0.0, 4.0, 0.0], [0.0; 3]]
}

fn one(edge: &str) -> PanelValue {
    PanelValue::Selection(vec![edge.to_owned()])
}

/// What the history tells about its newest feature.
fn health(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health().iter().last();
    format!("{health:?}")
}

#[test]
fn a_planar_loop_gives_a_flat_surface_that_must_stay_planar() {
    let mut part = fixture();
    let edge = add_loop(&mut part, 0.0);
    let curve = part.doc.features().features().last().unwrap().id().0;
    part.panel(Kind::SetPlanar, &[(EDGES, one(&edge))]);
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("{:?}", part.last());
    };
    assert!(matches!(
        surface.operation(),
        SurfacingOperation::SetPlanar { .. }
    ));
    assert_eq!(part.shown(REQUIRE_PLANAR), ON);
    assert!(!health(&mut part).contains("planar curves"));
    let lifted = json!({ "id": curve, "args": { "points": square(1.0) } });
    part.request(METHOD_FEATURES_EDIT, &lifted).unwrap();
    assert!(
        health(&mut part).contains("planar curves"),
        "{}",
        health(&mut part)
    );
}

#[test]
fn a_loop_that_no_plane_holds_is_refused_and_a_plain_patch_takes_it() {
    let mut part = fixture();
    let edge = add_loop(&mut part, 2.0);
    part.assert_panel_refused(Kind::SetPlanar, &[(EDGES, one(&edge))], "planar curves");
    part.panel(Kind::BoundaryPatch, &[(EDGES, one(&edge))]);
}

#[test]
fn a_boundary_patch_of_four_curves_can_require_a_plane() {
    for (lift, is_made) in [(0.0, true), (2.0, false)] {
        let mut part = fixture();
        let corners = square(lift);
        for side in corners.windows(2) {
            part.add("cvCurve", json!({ "degree": 1, "points": side }));
        }
        let edges: Vec<String> = part.edges().into_iter().map(|(key, _)| key).collect();
        let values = [(EDGES, PanelValue::Selection(edges)), (REQUIRE_PLANAR, ON)];
        let made = part.try_panel(Kind::BoundaryPatch, &values);
        assert_eq!(made.is_ok(), is_made, "{made:?}");
    }
}

#[test]
fn the_profile_of_a_sketch_keeps_the_option() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "requirePlanar": true });
    part.add("boundaryPatch", args);
    assert_eq!(part.shown(REQUIRE_PLANAR), ON);
    part.assert_panel_shows_all_inputs();
}
