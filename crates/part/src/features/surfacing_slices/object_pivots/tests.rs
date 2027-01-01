// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    codec::PartCodec,
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, selected, typed},
    },
    vec3,
};
use serde_json::json;

/// The CVs are not symmetric, thus the centroid is not the middle of the box.
const UNEVEN: [&str; 4] = ["0,0,0", "1,0,0", "2,0,0", "10,0,0"];

fn drawn() -> Fixture {
    let mut part = fixture();
    part.panel(Kind::CvCurve, &[("points", selected(UNEVEN))]);
    part
}

fn read(part: &mut Fixture) -> ObjectPivots {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let [rotate, scale, handle] = evaluated.object_pivots(&part.doc, 0).unwrap();
    ObjectPivots {
        rotate,
        scale,
        handle,
    }
}

fn place(part: &mut Fixture, pivots: ObjectPivots) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let places = [pivots.rotate, pivots.scale, pivots.handle];
    part.doc.place_object_pivots(&evaluated, 0, places).unwrap();
}

fn body_name(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let ((id, _), _) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    format!("body:{}", id.0)
}

fn assert_near(read: [f64; 3], wanted: [f64; 3]) {
    let gap = vec3::dist(read, wanted);
    assert!(gap < 1e-6, "{read:?}, expected {wanted:?}"); // tol:test
}

fn ends(part: &mut Fixture) -> [f64; 6] {
    let all = part.eval.evaluate(&mut part.doc).unwrap();
    let body = all.evaluation().ordered_bodies().next().unwrap();
    body.bounding_box(all.scope(), all.document_guid()).unwrap()
}

fn two_places() -> ObjectPivots {
    ObjectPivots {
        rotate: [10.0, 0.0, 0.0],
        scale: [0.0; 3],
        handle: [1.0, 2.0, 3.0],
    }
}

#[test]
fn each_center_is_at_its_own_place() {
    let mut part = drawn();
    let all = part.eval.evaluate(&mut part.doc).unwrap();
    let center_by = |center| all.object_center(&part.doc, 0, center).unwrap();
    assert_near(center_by(center::CV_CENTROID), [3.25, 0.0, 0.0]);
    assert_near(center_by(center::CV_BOX), [5.0, 0.0, 0.0]);
    assert_near(center_by(center::GEOMETRY_BOX), [5.0, 0.0, 0.0]);
    for (body, method) in [(7, center::CV_BOX), (0, "Middle")] {
        assert!(all.object_center(&part.doc, body, method).is_err());
    }
}

/// The weight of a CV of a rational object pulls the centroid.
#[test]
fn a_centroid_uses_the_weights() {
    let cvs = center::weighted([[0.0; 3], [4.0, 0.0, 0.0]].into_iter(), Some(&[1.0, 3.0]));
    assert_near(center::centroid(&cvs), [3.0, 0.0, 0.0]);
    assert_near(center::box_middle(&cvs), [2.0, 0.0, 0.0]);
}

/// The turn is about the one pivot, and the scale about the other one.
#[test]
fn a_rotational_scale_uses_both_pivots() {
    let mut part = drawn();
    place(&mut part, two_places());
    let object = body_name(&mut part);
    let values = [
        ("objects", selected([object.as_str()])),
        ("factor", typed("2")),
        ("angle", typed("90 deg")),
    ];
    part.panel(Kind::RotationalScale, &values);
    // The scale gives 0 to 20 along X. The turn about X = 10 gives -10 to 10 along Y.
    let all = ends(&mut part);
    assert_near([all[0], all[1], all[2]], [10.0, -10.0, 0.0]);
    assert_near([all[3], all[4], all[5]], [10.0, 10.0, 0.0]);
    let kept = read(&mut part);
    assert_near(kept.rotate, [10.0, 0.0, 0.0]);
    assert_near(kept.scale, [0.0; 3]);
}

/// A turn of 90 degrees about Z and then a step of 5 cm along X take the pivots along.
#[test]
fn a_move_and_the_file_keep_the_pivots() {
    let mut part = drawn();
    place(&mut part, two_places());
    let turn = json!({ "type": "rotateAboutLine", "point": [0, 0, 0], "dir": [0, 0, 1], "angle": "90 deg" });
    let step = json!({ "type": "freeDrag", "x": "5 cm", "y": "0 cm", "z": "0 cm" });
    let moved = json!({ "bodyIndex": 0, "operations": [turn, step] });
    part.add("moveBody", moved);
    let saved = PartCodec::save_opd(&part.doc).unwrap();
    part.doc = PartCodec::load_opd(&saved).unwrap();
    let opened = read(&mut part);
    assert_near(opened.rotate, [5.0, 10.0, 0.0]);
    assert_near(opened.scale, [5.0, 0.0, 0.0]);
    assert_near(opened.handle, [3.0, 1.0, 3.0]);
    let reply = part.request("objectTransforms.get", &json!({})).unwrap();
    assert_eq!(
        reply["transforms"][0]["rotatePivot"],
        json!([10.0, 0.0, 0.0])
    );
}

#[test]
fn zero_transforms_puts_the_pivots_at_the_origin() {
    let mut part = fixture();
    part.add_box();
    place(&mut part, two_places());
    let reply = part.request("objectTransforms.get", &json!({})).unwrap();
    let key = reply["transforms"][0]["bodyKey"].clone();
    part.add("zeroTransforms", json!({ "targets": [{ "bodyKey": key }] }));
    assert_eq!(read(&mut part), ObjectPivots::default());
}

/// The files before the second pivot have one place for each object.
#[test]
fn a_file_with_one_pivot_opens_with_all_at_its_place() {
    let old: ObjectPivots = serde_yaml_ng::from_str("[1.0, 2.0, 3.0]").unwrap();
    assert_eq!(old, ObjectPivots::at([1.0, 2.0, 3.0]));
    let text = serde_yaml_ng::to_string(&old).unwrap();
    assert!(!text.contains("rotate"), "{text}");
    let text = serde_yaml_ng::to_string(&two_places()).unwrap();
    assert_eq!(
        serde_yaml_ng::from_str::<ObjectPivots>(&text).unwrap(),
        two_places()
    );
    assert!(serde_yaml_ng::from_str::<ObjectPivots>("[1.0, 2.0]").is_err());
}

#[test]
fn a_pivot_that_is_not_finite_is_refused() {
    let mut part = drawn();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let wrong = [[f64::NAN, 0.0, 0.0]; 3];
    let refused = part.doc.place_object_pivots(&evaluated, 0, wrong);
    assert!(refused.unwrap_err().to_string().contains("finite"));
}
