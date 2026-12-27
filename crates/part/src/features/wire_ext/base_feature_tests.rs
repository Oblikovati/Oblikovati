// SPDX-License-Identifier: GPL-2.0-only
//! Lineage, in-place edit, and stitch-target tests (Oblikovati.API v0.171.0).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        non_parametric_base::{
            NonParametricBaseDefinition, NonParametricBaseOutputType, NonParametricBaseRecipe,
        },
        part::PartFeatureDefinition,
    },
    features::wire::dispatch_wire,
    kernel::{NamedFaceMesh, PrismMeshOptions, body_queries::hex_key},
    surfacing::subd::{SubdCage, subd_to_nurbs_patches},
};
use oblikovati_api::wire::{
    METHOD_BODY_LIST, METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

struct WirePart {
    doc: PartDocument,
    eval: PartEvaluationService,
}

impl WirePart {
    fn new() -> Self {
        let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "BaseFeature");
        doc.add_user_parameter("span", "20 mm").unwrap();
        Self {
            doc,
            eval: PartEvaluationService::new(),
        }
    }

    fn call(&mut self, method: &str, request: &Value) -> Result<Value, String> {
        dispatch_wire(&mut self.doc, &mut self.eval, method, &request.to_string())
            .map(|reply| serde_json::from_str(&reply).unwrap())
            .map_err(|e| e.to_string())
    }

    fn block(&mut self, height: f64) -> u64 {
        let block = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, height]});
        self.call(METHOD_BREP_CREATE_PRIMITIVE, &block).unwrap()["handle"]
            .as_u64()
            .unwrap()
    }

    fn add_wing(&mut self) -> u64 {
        let args = json!({
            "bodyHandle": self.block(2.0), "name": "Wing", "clientId": "org.example.loft",
            "clientFeatureId": "WING-1", "drivingParameters": ["span"],
        });
        let request = json!({"kind": "nonParametricBaseFeature", "args": args});
        self.call(METHOD_FEATURES_ADD, &request).unwrap()["id"]
            .as_u64()
            .unwrap()
    }

    fn edit(&mut self, id: u64, args: Value) -> Result<Value, String> {
        self.call(METHOD_FEATURES_EDIT, &json!({"id": id, "args": args}))
    }

    fn body_keys(&mut self) -> Vec<Value> {
        let bodies = self.call(METHOD_BODY_LIST, &json!({})).unwrap();
        let bodies = bodies["bodies"].as_array().unwrap().iter();
        bodies.map(|body| body["key"].clone()).collect()
    }

    /// The key of the face of the only body whose points are all at this height.
    fn top_face(&mut self, height: f64) -> String {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let slot = evaluated.live_body_slots()[0];
        let options = PrismMeshOptions {
            chord_error: 0.05,
            angular_error: 0.25,
        };
        let faces = evaluated.tessellate_body(slot, options).unwrap();
        let is_top = |face: &&NamedFaceMesh| {
            let mut points = face.triangles.iter().flatten();
            points.all(|point| (point[2] - height).abs() < 1e-9)
        };
        hex_key(&faces.iter().find(is_top).unwrap().key)
    }

    fn volume(&mut self) -> f64 {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        evaluated.all_body_volumes().unwrap()[0].2
    }

    fn base(&self, id: u64) -> NonParametricBaseDefinition {
        match self.doc.features().get(FeatureId(id)).unwrap().definition() {
            PartFeatureDefinition::NonParametricBase(base) => (**base).clone(),
            other => panic!("expected a base feature, got {}", other.kind()),
        }
    }
}

fn height(base: &NonParametricBaseDefinition) -> f64 {
    let vertices = base.body_definition().vertices.iter();
    vertices.map(|v| v.position[2]).fold(f64::MIN, f64::max)
}

#[test]
fn edit_replaces_the_body_and_keeps_the_feature_identity() {
    let mut part = WirePart::new();
    let id = part.add_wing();
    let taller = part.block(5.0);
    let reply = part.edit(id, json!({"bodyHandle": taller})).unwrap();
    assert_eq!(
        (&reply["feature"]["id"], &reply["feature"]["name"]),
        (&json!(id), &json!("Wing"))
    );
    let base = part.base(id);
    assert!((height(&base) - 5.0).abs() < 1e-9);
    assert_eq!(base.lineage().client_feature_id, "WING-1");
    assert_eq!(base.lineage().driving_parameters.len(), 1);
}

#[test]
fn driving_parameter_is_a_read_that_survives_a_scalar_edit_and_blocks_deletion() {
    let mut part = WirePart::new();
    let id = part.add_wing();
    let scalar = json!({"id": id, "scalars": [{"index": 0, "value": "1"}]});
    part.call(METHOD_FEATURES_EDIT, &scalar).unwrap();
    assert_eq!(part.base(id).reads().keys().len(), 1);
    let refused = part.doc.remove_parameter("span").unwrap_err().to_string();
    assert!(
        refused.contains("span") || refused.contains("referenc"),
        "{refused}"
    );
    part.edit(id, json!({"drivingParameters": null})).unwrap();
    part.doc.remove_parameter("span").unwrap();
}

#[test]
fn lineage_survives_the_recipe_and_old_recipes_still_load() {
    let mut part = WirePart::new();
    let id = part.add_wing();
    let base = part.base(id);
    let mut saved = serde_json::to_value(base.recipe()).unwrap();
    let read: NonParametricBaseRecipe = serde_json::from_value(saved.clone()).unwrap();
    assert_eq!(
        NonParametricBaseDefinition::from_recipe(&read).unwrap(),
        base
    );
    saved.as_object_mut().unwrap().remove("lineage").unwrap();
    let old: NonParametricBaseRecipe = serde_json::from_value(saved).unwrap();
    assert!(old.lineage.is_empty());
}

#[test]
fn edits_that_break_the_lineage_are_refused_and_change_nothing() {
    let mut part = WirePart::new();
    let id = part.add_wing();
    let before = part.base(id);
    let cases = [
        (json!({"clientFeatureId": "WING-2"}), "WING-2"),
        (json!({"clientId": "org.other"}), "org.other"),
        (json!({"drivingParameters": ["chord"]}), "chord"),
        (json!({"name": "Tail"}), "features.rename"),
        (json!({"bodyHandle": 99}), "99"),
    ];
    for (patch, expected) in cases {
        let error = part.edit(id, patch).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    }
    assert_eq!(part.base(id), before);
}

#[test]
fn component_id_without_an_owner_is_refused() {
    let mut part = WirePart::new();
    let args = json!({"bodyHandle": part.block(2.0), "clientFeatureId": "WING-1"});
    let request = json!({"kind": "nonParametricBaseFeature", "args": args});
    let error = part.call(METHOD_FEATURES_ADD, &request).unwrap_err();
    assert!(error.contains("clientId"), "{error}");
}

/// The keys of the faces are from the feature, thus a later feature still finds its face after an
/// add-in gives a new body (#4378).
#[test]
fn a_later_feature_follows_the_new_body() {
    let mut part = WirePart::new();
    let id = part.add_wing();
    let top = part.top_face(2.0);
    let shell = json!({"kind": "shell", "args": {"faceRefs": [top], "thickness": "1 mm"}});
    let shell = part.call(METHOD_FEATURES_ADD, &shell).unwrap();
    assert_eq!(shell["healthy"], true, "{shell}");
    let taller = part.block(5.0);
    part.edit(id, json!({"bodyHandle": taller})).unwrap();
    assert_eq!(part.top_face(5.0), top);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let shell = FeatureId(shell["id"].as_u64().unwrap());
    assert_eq!(evaluated.feature_health_summary(shell), "");
    let volume = part.volume();
    let expected = 2.0 * 2.0 * 5.0 - 1.8 * 1.8 * 4.9;
    assert!((volume - expected).abs() < 1e-6, "{volume} != {expected}");
}

/// The request joins only the two bodies that it names.
#[test]
fn stitch_joins_the_target_bodies_and_leaves_the_others() {
    let mut part = WirePart::new();
    for left in [0.0, 2.0, 10.0] {
        let square = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        let points = square.map(|[x, y]| [x + left, y, 0.0]).to_vec();
        let sheet = SubdCage::new(points, vec![vec![0, 1, 2, 3]]).unwrap();
        let body = subd_to_nurbs_patches(&sheet, 0).unwrap().brep_body;
        let output = NonParametricBaseOutputType::Surface;
        let base = NonParametricBaseDefinition::new(body, output).unwrap();
        let base = PartFeatureDefinition::NonParametricBase(Box::new(base));
        part.doc.append_feature("Sheet", base).unwrap();
    }
    let keys = part.body_keys();
    assert_eq!(keys.len(), 3);
    let stitch = json!({"kind": "stitch", "args": {"targetBodyKeys": keys[..2]}});
    let stitch = part.call(METHOD_FEATURES_ADD, &stitch).unwrap();
    assert_eq!(stitch["healthy"], true, "{stitch}");
    let left = part.body_keys();
    assert!(left.len() == 2 && left.contains(&keys[2]), "{left:?}");
}

#[test]
fn stitch_reads_target_body_keys_and_refuses_both_spellings() {
    let mut part = WirePart::new();
    part.add_wing();
    let bodies = part.call(METHOD_BODY_LIST, &json!({})).unwrap();
    let key = bodies["bodies"][0]["key"].clone();
    let both = json!({"kind": "stitch", "args": {"targetBodyKeys": [key], "surfaces": [key]}});
    let error = part.call(METHOD_FEATURES_ADD, &both).unwrap_err();
    assert!(error.contains("got both"), "{error}");
    let unknown = json!({"kind": "stitch", "args": {"targetBodyKeys": ["body:77", "body:78"]}});
    let error = part.call(METHOD_FEATURES_ADD, &unknown).unwrap_err();
    assert!(error.contains("body:77"), "{error}");
}

#[test]
fn surface_output_of_a_solid_definition_makes_an_open_surface_body() {
    let mut part = WirePart::new();
    for (output, is_surface) in [("surface", true), ("solid", false)] {
        let args = json!({"bodyHandle": part.block(2.0), "outputType": output});
        let request = json!({"kind": "nonParametricBaseFeature", "args": args});
        part.call(METHOD_FEATURES_ADD, &request).unwrap();
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let body = evaluated.evaluation().ordered_bodies().last().unwrap();
        assert_eq!(body.is_surface(), is_surface, "outputType {output}");
    }
}
