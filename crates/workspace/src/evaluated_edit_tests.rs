// SPDX-License-Identifier: GPL-2.0-only
//! OK in a panel does not evaluate the features again that the document has already (#4482).
use crate::wave4_edit_commit_tests::{add_feature, new_part_ws};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DomainError, FeatureId};
use serde_json::json;

const BOX: &str = "freeformBox";

#[test]
fn an_edit_gets_the_bodies_that_the_document_has() {
    let (mut ws, mut guids) = new_part_ws("Kept");
    let size = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let _ = add_feature(&mut ws, &mut guids, BOX, size);
    let part = ws.active_document_id().unwrap();
    ws.evaluate_part(part).unwrap();
    let edit = ws.state.edit_evaluated_part(part, "Read", |doc, eval| {
        Ok(eval.evaluate(doc)?.stats().evaluated_features)
    });
    assert_eq!(edit.unwrap().0, 0, "features that were evaluated again");
}

#[test]
fn a_failed_edit_leaves_the_document_and_its_bodies() {
    let (mut ws, mut guids) = new_part_ws("Failed");
    let size = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let made: FeatureId = add_feature(&mut ws, &mut guids, BOX, size);
    let part = ws.active_document_id().unwrap();
    ws.evaluate_part(part).unwrap();
    let refused = ws.state.edit_evaluated_part(part, "Fail", |doc, eval| {
        doc.delete_feature(oblikovati_foundation::DatumFeatureId(made.raw()))?;
        eval.evaluate(doc)?;
        Err::<(), _>(DomainError::Validation {
            subject: "edit".into(),
            expected: "no edit".into(),
        })
    });
    assert!(refused.is_err());
    let evaluated = ws.evaluate_part(part).unwrap();
    assert_eq!(evaluated.body_count(), 1, "the box is back");
}
