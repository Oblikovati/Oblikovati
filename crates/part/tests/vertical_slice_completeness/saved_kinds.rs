// SPDX-License-Identifier: GPL-2.0-only
//! Each feature that the API makes can go to a file and come back from it.
use crate::{
    slice_fixture::PartFixture,
    slice_sketches::{revolve_sketch_2d, xy_plane},
};
use oblikovati_api::{
    types::{
        WORK_AXIS_ANALYTIC_EDGE, WORK_AXIS_LINE_AND_POINT, WORK_AXIS_PLANE_INTERSECTION,
        WORK_AXIS_POINT_AND_PLANE, WORK_AXIS_REVOLVED_FACE, WORK_POINT_ON_POINT,
        WORK_POINT_POSITION,
    },
    wire::{
        METHOD_SKETCH_SET_COORDINATE_FRAME, METHOD_WORK_AXES_CREATE, METHOD_WORK_POINTS_CREATE,
    },
};
use oblikovati_part::{PartCodec, PartFeatureKind, PartFeatureSlice};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;

/// The definitions of a part, or the reason that the part has no file.
fn reopened(part: &PartFixture) -> Result<Vec<String>, String> {
    let bytes = PartCodec::save_opd(&part.doc).map_err(|cause| cause.to_string())?;
    let opened = PartCodec::load_opd(&bytes).map_err(|cause| cause.to_string())?;
    Ok(definitions(&opened))
}

fn same_in_json<T: Serialize + DeserializeOwned + PartialEq>(recipe: &T) -> Result<(), String> {
    let text = serde_json::to_string(recipe).map_err(|cause| cause.to_string())?;
    let read: T = serde_json::from_str(&text).map_err(|cause| format!("JSON: {cause}: {text}"))?;
    (read == *recipe).then_some(()).ok_or(text)
}

fn definitions(part: &oblikovati_part::PartDocument) -> Vec<String> {
    let features = part.features().features().iter();
    features.map(|f| format!("{:?}", f.definition())).collect()
}

#[test]
fn every_part_feature_kind_can_be_saved_and_opened() {
    let mut refused = Vec::new();
    for &kind in PartFeatureKind::ALL {
        let mut part = PartFixture::new(kind);
        let _ = part.wire_create(kind);
        match reopened(&part) {
            Ok(features) if features == definitions(&part.doc) => {}
            Ok(_) => refused.push(format!("{kind:?}: a different definition")),
            Err(cause) => refused.push(format!("{kind:?}: {cause}")),
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");
}

/// Makes an axis from planes and from a point, one of each kind.
fn add_axes(part: &mut PartFixture, point: &str) {
    for (kind, refs) in [
        (
            WORK_AXIS_PLANE_INTERSECTION,
            ["origin/plane/xz", "origin/plane/yz"],
        ),
        (WORK_AXIS_POINT_AND_PLANE, [point, "origin/plane/xy"]),
        (WORK_AXIS_LINE_AND_POINT, ["origin/axis/z", point]),
    ] {
        let args = json!({"kind": kind.0, "refs": refs});
        part.dispatch_work_create(METHOD_WORK_AXES_CREATE, &args);
    }
}

#[test]
fn a_work_axis_and_a_point_on_a_point_stay_the_same_in_a_file() {
    let mut part = PartFixture::new(PartFeatureKind::WorkAxisFromGeometry);
    let point = json!({"kind": WORK_POINT_POSITION.0, "at": [1.0, 2.0, 3.0]});
    let point = part.dispatch_work_create(METHOD_WORK_POINTS_CREATE, &point);
    let point = format!("point/{point}");
    add_axes(&mut part, &point);
    let edge = part.edge_link();
    let args = json!({"kind": WORK_AXIS_ANALYTIC_EDGE.0, "refs": [edge]});
    part.dispatch_work_create(METHOD_WORK_AXES_CREATE, &args);
    let face = part.create_round_face();
    let args = json!({"kind": WORK_AXIS_REVOLVED_FACE.0, "refs": [face]});
    part.dispatch_work_create(METHOD_WORK_AXES_CREATE, &args);
    for reference in [point.as_str(), "origin/point/center"] {
        let args = json!({"kind": WORK_POINT_ON_POINT.0, "refs": [reference]});
        part.dispatch_work_create(METHOD_WORK_POINTS_CREATE, &args);
    }
    assert_eq!(reopened(&part), Ok(definitions(&part.doc)));
    for feature in part.doc.features().features() {
        assert_eq!(same_in_json(&feature.definition().recipe()), Ok(()));
    }
}

/// The files from before #4458 have this text for a point on the center point.
#[test]
fn a_point_on_the_center_point_keeps_its_text_in_a_file() {
    let mut part = PartFixture::new(PartFeatureKind::WorkPointAtReference);
    let args = json!({"kind": WORK_POINT_ON_POINT.0, "refs": ["origin/point/center"]});
    part.dispatch_work_create(METHOD_WORK_POINTS_CREATE, &args);
    let text = String::from_utf8(PartCodec::save_opd(&part.doc).unwrap()).unwrap();
    assert!(
        text.contains("definition: !PointAtReference Origin\n"),
        "{text}"
    );
}

#[test]
fn a_coil_about_a_work_axis_stays_the_same_in_a_file() {
    let mut part = PartFixture::new(PartFeatureKind::Coil);
    let refs = ["origin/plane/xy", "origin/plane/yz"];
    let args = json!({"kind": WORK_AXIS_PLANE_INTERSECTION.0, "refs": refs});
    let axis = part.dispatch_work_create(METHOD_WORK_AXES_CREATE, &args);
    let (sketch, _) = revolve_sketch_2d();
    let sketch = part.doc.add_sketch("Coil", xy_plane(0.0), sketch).unwrap();
    let args = json!({
        "sketchIndex": part.position(sketch), "profileIndex": 0, "axisRef": format!("axis/{axis}"),
        "pitch": "30 mm", "revolutions": "1",
    });
    part.add_feature("coil", args);
    assert_eq!(reopened(&part), Ok(definitions(&part.doc)));
}

#[test]
fn a_sketch_on_a_work_point_stays_the_same_in_a_file() {
    let mut part = PartFixture::new(PartFeatureKind::Coil);
    let at = json!({"kind": WORK_POINT_POSITION.0, "at": [1.0, 2.0, 0.0]});
    let point = part.dispatch_work_create(METHOD_WORK_POINTS_CREATE, &at);
    let (sketch, _) = revolve_sketch_2d();
    let sketch = part
        .doc
        .add_sketch("Placed", xy_plane(0.0), sketch)
        .unwrap();
    let edit = json!({
        "sketchIndex": part.position(sketch), "origin": {"datumRef": format!("point/{point}")},
    });
    let method = METHOD_SKETCH_SET_COORDINATE_FRAME;
    PartFeatureSlice::dispatch_wire(&mut part.doc, &mut part.eval, method, &edit.to_string())
        .unwrap();
    let bytes = PartCodec::save_opd(&part.doc).unwrap();
    let opened = PartCodec::load_opd(&bytes).unwrap();
    assert_eq!(opened.sketches(), part.doc.sketches());
}
