// SPDX-License-Identifier: GPL-2.0-only
//! A derived part uses a work plane as its mirror plane, as an origin plane.
use super::{
    PartFeatureKind as Kind,
    panel_edit::shown_values,
    test_args_fixture::{Fixture, OFF, ON, fixture, identity_in, selected},
};
use crate::{
    PartCodec, PartFeatureSlice,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use oblikovati_api::wire::{
    METHOD_FEATURES_DEPENDENCIES, METHOD_FEATURES_EDIT, METHOD_FEATURES_SET_SUPPRESSED,
    METHOD_WORK_FEATURES_DELETE, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const BASE: &str = "/parts/base.opd";
const YZ: &str = "origin/plane/yz";

/// A part that can derive from a box between x = 1 and x = 2 cm.
fn target() -> Fixture {
    let (mut source, mut part) = (fixture(), fixture());
    source.add_box();
    part.doc.register_derived_source(BASE, &source.doc);
    part
}

fn mirrored(plane: &str) -> Value {
    json!({ "sourcePath": BASE, "mirror": true, "mirrorPlane": plane })
}

impl Fixture {
    /// A plane parallel to YZ, as its reference and its identity.
    fn plane_at(&mut self, offset: &str) -> (String, u64) {
        let args = json!({ "kind": "plane-offset", "refs": [YZ], "offset": offset });
        let reply = self.request(METHOD_WORK_PLANES_CREATE, &args).unwrap();
        (
            reply["ref"].as_str().unwrap().to_owned(),
            identity_in(&reply),
        )
    }

    fn change(&mut self, id: u64, args: &Value) -> Result<Value, String> {
        let request = json!({ "id": id, "args": args });
        self.request(METHOD_FEATURES_EDIT, &request)
    }

    fn newest_id(&self) -> u64 {
        self.doc.features().features().last().unwrap().id().0
    }

    /// The box ends at `x` on its positive side.
    fn assert_end(&mut self, x: f64) {
        self.assert_volume(2.0);
        let _ = self.face([x, 0.5, 1.0], [1.0, 0.0, 0.0]);
    }
}

#[test]
fn a_derived_part_follows_its_work_plane() {
    let mut part = target();
    let (plane, plane_id) = part.plane_at("30 mm");
    part.add("derive", mirrored(&plane));
    part.assert_end(5.0);
    let derived = part.newest_id();
    let links = json!({ "id": derived });
    let links = part.request(METHOD_FEATURES_DEPENDENCIES, &links).unwrap();
    assert_eq!(links["workPlaneIds"], json!([plane_id]), "{links}");
    let moved = json!({ "id": plane_id, "scalars": [{ "index": 0, "value": "4 cm" }] });
    part.request(METHOD_FEATURES_EDIT, &moved).unwrap();
    part.assert_end(7.0);
}

#[test]
fn the_origin_planes_keep_their_names_and_their_place() {
    let mut part = target();
    let ends = [
        ("YZ", -1.0),
        ("yz", -1.0),
        (YZ, -1.0),
        ("XY", 2.0),
        ("XZ", 2.0),
    ];
    for (plane, end) in ends {
        let mut part = part.clone_of();
        part.add("derive", mirrored(plane));
        let (y, z) = (
            if plane == "XZ" { -0.5 } else { 0.5 },
            if plane == "XY" { -1.0 } else { 1.0 },
        );
        let _ = part.face([end, y, z], [1.0, 0.0, 0.0]);
    }
    let unknown = part.try_add("derive", mirrored("plane/99")).unwrap_err();
    assert!(unknown.contains("derive mirrorPlane"), "{unknown}");
}

/// As for each feature that reads a plane: the host does not delete the plane under it, and a plane
/// without a place gives the reader an issue that says why.
#[test]
fn a_plane_that_is_not_available_gives_the_derived_part_a_named_issue() {
    let mut part = target();
    let (plane, plane_id) = part.plane_at("30 mm");
    part.add("derive", mirrored(&plane));
    let delete = json!({ "ref": plane, "retainDependents": true });
    let refused = part.request(METHOD_WORK_FEATURES_DELETE, &delete);
    let refused = refused.unwrap_err();
    assert!(refused.contains("expected no readers"), "{refused}");

    let suppress = json!({ "id": plane_id, "suppressed": true });
    part.request(METHOD_FEATURES_SET_SUPPRESSED, &suppress)
        .unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health();
    let text = format!("{:?}", health.last().unwrap());
    assert!(text.contains("derive mirror plane"), "{text}");
    assert_eq!(evaluated.evaluation().ordered_bodies().count(), 0);

    let restore = json!({ "id": plane_id, "suppressed": false });
    part.request(METHOD_FEATURES_SET_SUPPRESSED, &restore)
        .unwrap();
    part.assert_end(5.0);
}

#[test]
fn an_edit_changes_the_mirror_plane_and_keeps_the_other_inputs() {
    let mut part = target();
    let (plane, _) = part.plane_at("30 mm");
    part.add("derive", mirrored("YZ"));
    part.assert_end(-1.0);
    let derived = part.newest_id();
    part.change(derived, &json!({ "mirrorPlane": plane }))
        .unwrap();
    part.assert_end(5.0);
    let double = json!({ "scale": 2.0 });
    part.change(derived, &double).unwrap();
    part.assert_volume(16.0);
    part.change(derived, &json!({ "scale": 1.0, "mirrorPlane": "YZ" }))
        .unwrap();
    part.assert_end(-1.0);
}

#[test]
fn a_saved_part_keeps_the_work_plane_of_its_derived_part() {
    let mut part = target();
    let (plane, _) = part.plane_at("30 mm");
    part.add("derive", mirrored(&plane));
    // An origin plane has the same text in the file as before the work planes.
    let mut old = part.clone_of();
    old.add("derive", mirrored("YZ"));
    let PartFeatureDefinition::DerivedPart(derived) = old.last() else {
        panic!("{:?}", old.last());
    };
    let recipe = serde_json::to_value(derived.recipe()).unwrap();
    assert_eq!(recipe["mirror_plane"], "YZ");

    let mut source = fixture();
    source.add_box();
    let mut doc = PartCodec::load_opd(&PartCodec::save_opd(&part.doc).unwrap()).unwrap();
    doc.register_derived_source(BASE, &source.doc);
    let eval = PartEvaluationService::new();
    Fixture { doc, eval }.assert_end(5.0);
}

#[test]
fn the_panel_takes_a_work_plane_and_shows_it_again() {
    let mut part = target();
    let (plane, _) = part.plane_at("30 mm");
    let source = ("source", PanelValue::Text(BASE.into()));
    let values = [
        source.clone(),
        ("mirror", ON),
        ("plane", selected([&plane])),
    ];
    part.panel(Kind::DerivedPart, &values);
    part.assert_end(5.0);
    let id = FeatureId(part.newest_id());
    let (_, shown) = shown_values(&part.doc, id).unwrap();
    assert_eq!(shown["plane"], selected([&plane]));
    let edited = [("plane".to_owned(), selected([YZ]))].into();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &edited).unwrap();
    part.assert_end(-1.0);

    let no_plane = [source.clone(), ("mirror", ON)];
    part.assert_panel_refused(Kind::DerivedPart, &no_plane, "plane");
    let unused = [source, ("mirror", OFF), ("plane", selected([&plane]))];
    part.panel(Kind::DerivedPart, &unused);
}
