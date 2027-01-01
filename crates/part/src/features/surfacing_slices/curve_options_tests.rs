// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    codec::PartCodec,
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
};

const ARCH: [&str; 4] = ["1,0,0", "1,3,0", "5,3,0", "5,0,0"];

fn drawn(pivot: &str) -> (Fixture, FeatureId) {
    let mut part = fixture();
    let values = [("points", selected(ARCH)), (PIVOT, chosen(pivot))];
    part.panel(Kind::CvCurve, &values);
    let id = part.doc.features().features().last().unwrap().id();
    (part, id)
}

fn assert_near(read: [f64; 3], wanted: [f64; 3], case: &str) {
    assert!(
        vec3::dist(read, wanted) < 1e-3,
        "{case}: {read:?}, expected {wanted:?}"
    ); // tol:test
}

/// The arch is symmetric, and its middle is at 3/4 of the height of its hull.
#[test]
fn a_new_curve_has_its_pivot_at_the_chosen_place() {
    for (pivot, wanted) in [
        ("Origin", [0.0; 3]),
        ("First CV", [1.0, 0.0, 0.0]),
        ("Last CV", [5.0, 0.0, 0.0]),
        ("Curve Center", [3.0, 2.25, 0.0]),
        (BOX_CENTER, [3.0, 1.125, 0.0]),
    ] {
        let (part, id) = drawn(pivot);
        assert_near(
            part.doc.stored_object_pivots(id).unwrap_or_default().scale,
            wanted,
            pivot,
        );
    }
}

#[test]
fn the_pivot_stays_in_the_file_until_its_curve_goes() {
    let (mut part, id) = drawn("Last CV");
    let saved = PartCodec::save_opd(&part.doc).unwrap();
    let opened = PartCodec::load_opd(&saved).unwrap();
    let wanted = ObjectPivots::at([5.0, 0.0, 0.0]);
    assert_eq!(opened.stored_object_pivots(id), Some(wanted));
    part.doc.delete_feature(id).unwrap();
    assert!(part.doc.saved_object_pivots().is_empty());
}

/// Without a picked pivot, Non-p Scale keeps the pivot of the curve in its place, two times.
#[test]
fn a_scale_uses_the_pivot_of_the_curve() {
    let (mut part, id) = drawn("Last CV");
    let mut body = format!("body:{}", id.0);
    for length in [8.0, 16.0] {
        let values = [
            ("objects", selected([body.as_str()])),
            ("scaleX", typed("2")),
        ];
        let made = part.panel(Kind::AxisScale, &values);
        body = format!("body:{}", made["id"]);
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let body = evaluated.evaluation().ordered_bodies().next().unwrap();
        let all = body.bounding_box(evaluated.scope(), evaluated.document_guid());
        let all = all.unwrap();
        assert_near([all[0], all[3], 0.0], [5.0 - length, 5.0, 0.0], "ends in X");
    }
}

#[test]
fn the_options_are_for_a_new_curve_and_an_old_degree_stays() {
    let (mut part, _) = drawn("Origin");
    let new = InitialPanelValues::new();
    assert!(is_shown(PIVOT, &new) && is_shown("nextCurve", &new));
    let points = serde_json::json!([[0, 0, 0], [1, 1, 0], [2, 0, 0], [3, 1, 0], [4, 0, 0]]);
    part.add(
        "cvCurve",
        serde_json::json!({ "points": points, "degree": 4 }),
    );
    assert_eq!(part.shown(DEGREE), chosen("4"));
    let id = part.doc.features().features().last().unwrap().id();
    let moved = selected(["0,0,0", "1,2,0", "2,0,0", "3,1,0", "4,0,0"]);
    let moved = [("points".to_owned(), moved)].into_iter().collect();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &moved).unwrap();
    assert_eq!(part.shown(DEGREE), chosen("4"));
}
