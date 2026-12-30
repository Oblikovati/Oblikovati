// SPDX-License-Identifier: GPL-2.0-only
//! The origin frame comes first in each work feature list, with its true visibility.

use crate::{OriginItem, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

fn call(doc: &mut PartDocument, method: &str, args: &Value) -> Result<Value, String> {
    let mut eval = PartEvaluationService::default();
    PartFeatureSlice::dispatch_wire(doc, &mut eval, method, &args.to_string())
        .map(|reply| serde_json::from_str(&reply).unwrap())
        .map_err(|cause| cause.to_string())
}

fn part() -> PartDocument {
    PartDocument::new(DocumentId::new(907).unwrap(), "OriginFrame")
}

#[test]
fn an_empty_part_lists_its_origin_frame() {
    let mut doc = part();
    doc.set_origin_visible(OriginItem::XyPlane, true);
    let planes = call(&mut doc, METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    let axes = call(&mut doc, METHOD_WORK_AXES_LIST, &json!({})).unwrap();
    let points = call(&mut doc, METHOD_WORK_POINTS_LIST, &json!({})).unwrap();
    let xy = &planes["planes"][2];
    assert_eq!(xy["ref"], "origin/plane/xy");
    assert_eq!(xy["normal"], json!([0.0, 0.0, 1.0]));
    assert_eq!(
        (&xy["isOrigin"], &xy["visible"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(planes["planes"][0]["visible"], false);
    assert_eq!(axes["axes"][1]["direction"], json!([0.0, 1.0, 0.0]));
    assert_eq!(points["points"][0]["ref"], "origin/point/center");
}

#[test]
fn a_hidden_user_plane_is_listed_as_hidden() {
    let mut doc = part();
    let create = json!({"kind": "fixed", "origin": [0.0, 0.0, 2.0]});
    let created = call(&mut doc, METHOD_WORK_PLANES_CREATE, &create).unwrap();
    let hide = json!({"ref": created["ref"], "visible": false});
    call(&mut doc, METHOD_WORK_FEATURES_SET_VISIBLE, &hide).unwrap();
    let planes = call(&mut doc, METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    let user = &planes["planes"][3];
    assert_eq!(
        (&user["visible"], &user["kind"]),
        (&json!(false), &json!("fixed-frame"))
    );
}

#[test]
fn an_origin_plane_cannot_be_flipped() {
    let mut doc = part();
    let planes = call(&mut doc, METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    let flip = json!({"index": planes["planes"][0]["index"]});
    assert!(call(&mut doc, METHOD_WORK_PLANES_FLIP_NORMAL, &flip).is_err());
}

#[test]
fn an_origin_plane_keeps_its_auto_resize_setting_in_the_file() {
    let mut doc = part();
    let resize = json!({"index": 2, "autoResize": false});
    let changed = call(&mut doc, METHOD_WORK_PLANES_REDEFINE, &resize).unwrap();
    assert_eq!(changed["plane"]["ref"], "origin/plane/xy");
    let bytes = crate::PartCodec::save_opd(&doc).unwrap();
    let mut opened = crate::PartCodec::load_opd(&bytes).unwrap();
    let list = call(&mut opened, METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    // The API leaves out a setting that is off.
    let automatic = |place: usize| list["planes"][place]["autoResize"] == json!(true);
    assert_eq!([0, 1, 2].map(automatic), [true, true, false]);
}

#[test]
fn an_origin_plane_refuses_a_change_of_its_position() {
    let mut doc = part();
    let moved = json!({"index": 2, "autoResize": false, "grounded": true});
    assert!(call(&mut doc, METHOD_WORK_PLANES_REDEFINE, &moved).is_err());
    assert!(doc.origin_fixed_sizes().is_empty());
}
