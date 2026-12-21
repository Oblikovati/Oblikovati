// SPDX-License-Identifier: GPL-2.0-only
//! Lineage, in-place edit, and stitch-target tests (Oblikovati.API v0.171.0).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        FeatureId,
        non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseRecipe},
        part::PartFeatureDefinition,
    },
    features::wire::dispatch_wire,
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
