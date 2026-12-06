// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::DOCUMENT_DRAWING;
#[test]
fn named_members_and_active_selection_round_trip() {
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part");
    let mut members = package.restore_model_states().unwrap().unwrap();
    members.insert(2, "Large").unwrap();
    members.activate(2).unwrap();
    let stored = package.with_model_states(Some(&members)).unwrap();
    assert_eq!(stored.restore_model_states().unwrap(), Some(members));
    assert!(stored.with_model_states(None).is_err());
    super::validation::validate_root(stored.root()).unwrap();
}
#[test]
fn authored_property_cells_survive_native_yaml_round_trip() {
    use oblikovati_api::types::{ModelStatePropertyKey, Variant, VariantValue};
    use crate::model_state::{
        ModelStatePropertyBase, ModelStatePropertyTable, ModelStatePropertyValue,
    };
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part");
    let mut members = ModelStateMembers::default();
    members.insert(2, "Review").unwrap();
    let key = ModelStatePropertyKey {
        set: "Summary Information".into(),
        name: "Category".into(),
    };
    let value = Variant {
        value: VariantValue::String("Prototype".into()),
        unit: String::new(),
    };
    let table = ModelStatePropertyTable::new(
        vec![key.clone()],
        vec![ModelStatePropertyValue {
            member: 2,
            property: key.clone(),
            value: value.clone(),
        }],
    )
    .with_bases(vec![ModelStatePropertyBase {
        property: key.clone(),
        value: None,
    }]);
    members.set_property_table(table).unwrap();
    members
        .set_table_columns(vec![
            crate::model_state::ModelStateTableColumn::Property(key.clone()),
        ])
        .unwrap();
    let encoded = package
        .with_model_states(Some(&members))
        .unwrap()
        .encode()
        .unwrap();
    let restored = DocumentPackage::decode(&encoded)
        .unwrap()
        .restore_model_states()
        .unwrap()
        .unwrap();
    assert_eq!(restored, members);
    assert_eq!(
        restored.property_table().effective_value(2, &key),
        Some(&value)
    );
    assert!(restored.property_table().effective_value(1, &key).is_none());
}
#[test]
fn malformed_and_wrong_document_members_are_refused() {
    let mut package = DocumentPackage::empty(DOCUMENT_PART, "Part");
    package.root_mut().insert(SECTION.into(), Value::from(3));
    assert!(package.restore_model_states().is_err());
    let drawing = DocumentPackage::empty(DOCUMENT_DRAWING, "Drawing");
    assert!(drawing.restore_model_states().unwrap().is_none());
    assert!(
        drawing
            .with_model_states(Some(&ModelStateMembers::default()))
            .is_err()
    );
}
#[test]
fn stored_model_state_with_nul_is_refused_before_document_adoption() {
    let mut package = DocumentPackage::empty(DOCUMENT_PART, "Part");
    let section: Value = serde_yaml_ng::from_str(
        "members:\n  - {id: 1, name: Primary}\n  - {id: 2, name: \"bad\\0name\"}\nactive: 1\n",
    )
    .unwrap();
    package.root_mut().insert(SECTION.into(), section);
    let error = package.restore_model_states().unwrap_err().to_string();
    assert!(error.contains("bad\\0name"), "{error}");
}
