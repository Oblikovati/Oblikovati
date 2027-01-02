// SPDX-License-Identifier: GPL-2.0-only
//! Names of the old and of the present body of a form (#4405).
use super::*;
use crate::identity::{DocumentGuid, SemanticReferenceName};

fn face(reference_key: Option<String>) -> SurfacingGeometryRef {
    SurfacingGeometryRef::SurfaceBody {
        feature: "Form1".into(),
        feature_id: Some(FeatureId(2)),
        face_index: 3,
        reference_key,
    }
}

fn key(producer: u64, tag: &str) -> Option<String> {
    let document: DocumentGuid = "33330000-0000-4000-8000-000000000001".parse().unwrap();
    let name = SemanticReferenceName::new(document, producer, 1, tag, "face", &[4]);
    Some(hex_key(&name.unwrap().encode().unwrap()))
}

fn form() -> Record {
    let form = crate::feature::freeform::FreeformDefinition::from_plane(Default::default(), true);
    let form = WorkGeometryDefinition::Freeform(Box::new(form.unwrap()));
    AuthoredFeature::new(FeatureId(2), "Form1", form, Default::default())
}

#[test]
fn only_a_name_of_the_old_body_is_refused() {
    let form = form();
    for (key, is_old) in [
        (key(2, FORM_TAG), false),
        (key(2, "base-surface"), true),
        (key(2, "freeform"), true),
        (key(3, "base-surface"), false),
        (Some(REPLACED_NAME.into()), true),
        (None, false),
    ] {
        assert_eq!(face(key.clone()).has_old_name(&form), is_old, "{key:?}");
    }
}

#[test]
fn a_key_of_the_old_form_is_not_a_key_of_another_feature() {
    let bytes = |key: Option<String>| crate::kernel::body_queries::decode_hex_key(&key.unwrap());
    let is_old = |present, key| is_old_form_name(&bytes(present).unwrap(), &bytes(key).unwrap());
    assert!(is_old(key(2, FORM_TAG), key(2, "base-surface")));
    assert!(!is_old(key(2, FORM_TAG), key(2, FORM_TAG)));
    assert!(!is_old(key(2, FORM_TAG), key(3, "base-surface")));
    assert!(!is_old(key(2, "base-surface"), key(2, "base-solid")));
}

fn reader(tool: &str, source: SurfacingGeometryRef) -> SurfacingFeatureRecipe {
    let recipe = format!(
        "version: 1
operation: {{op: subdSurface, params: {{vertices: [], faces: [], subdivLevels: 1}}}}
curveEditRecipe: {tool}"
    );
    let mut recipe: SurfacingFeatureRecipe = serde_yaml_ng::from_str(&recipe).unwrap();
    recipe.input_refs.body_refs = vec![source];
    recipe
}

const UNIFORM: &str = "{op: cageEdit, params: {edit: {type: makeUniform}}}";

#[test]
fn a_reference_with_only_a_number_gets_an_old_name() {
    let form = (FeatureId(2), "Form1");
    let named = |tool: &str, source, other_numbers| {
        let mut reader = reader(tool, source);
        reader.name_old_form(form, other_numbers);
        reader.input_refs.body_refs[0]
            .model_key()
            .map(str::to_owned)
    };
    let old = Some(REPLACED_NAME.to_owned());
    assert_eq!(named("null", face(None), false), old);
    assert_eq!(named("null", face(key(2, "base")), true), key(2, "base"));
    assert_eq!(named(UNIFORM, face(key(2, "base")), true), old);
    assert_eq!(named(UNIFORM, face(None), false), None);
    let other = SurfacingGeometryRef::model_edge("Form2", 1);
    assert_eq!(named("null", other, true), None);
}
