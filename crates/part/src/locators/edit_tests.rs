// SPDX-License-Identifier: GPL-2.0-only
use super::tests::{DOWN, Model, line};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const CURVES: &str = "Inspect.CurveDeviation";

fn fields<const N: usize>(all: [(&str, PanelValue); N]) -> Vec<(String, PanelValue)> {
    all.map(|(id, value)| (id.to_owned(), value)).to_vec()
}

/// Two curves with a locator that measures the first third of one of them.
fn measured() -> (Model, u64) {
    let mut model = Model::with("keypointCurve", &line([9.0, 0.0, 0.0]));
    let upper = json!({ "shape": "line", "points": [[0, 0.1, 0], [9, 0.4, 0]] });
    model.add("keypointCurve", &upper);
    let part = PanelValue::Expression("0.333333333".into());
    model.measure(
        CURVES,
        &[[7.0, 0.0], [7.0, 0.333]],
        &fields([("end", part)]),
    );
    let id = model.doc.locator_names()[0].0;
    (model, id)
}

#[test]
fn a_change_keeps_the_name_the_moved_label_and_the_other_options() {
    let (mut model, id) = measured();
    model.doc.rename_locator(id, "Gap of the door").unwrap();
    model
        .doc
        .move_locator_label(id, "Max", [0.0, 1.0, 0.0])
        .unwrap();
    let before = model.doc.extras.locators[0].clone();
    let changes = fields([("Min", PanelValue::Toggle(false))]);
    model.doc.change_locator((id, &changes, DOWN)).unwrap();
    model.reopen();
    let after = &model.doc.extras.locators[0];
    assert_eq!(after.options.range, before.options.range);
    assert_eq!(
        (&after.name, &after.anchors),
        (&before.name, &before.anchors)
    );
    assert_eq!(after.label_offsets, before.label_offsets);
    let names: Vec<_> = model
        .shown()
        .labels
        .into_iter()
        .map(|label| label.0)
        .collect();
    assert_eq!(names, ["Max"]);
}

#[test]
fn the_preview_of_a_change_leaves_the_document() {
    let (mut model, id) = measured();
    let before = model.doc.extras.locators.clone();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let changes = fields([("Max", PanelValue::Toggle(false))]);
    let shown =
        evaluated.shown_locators_during(&model.doc, (Some((id, &changes, DOWN)), None), None);
    let shown = shown.unwrap();
    assert_eq!((shown.len(), shown[0].labels.len()), (1, 1));
    assert_eq!(model.doc.extras.locators, before);
}

/// A locator for all surfaces has no selected ones to change to.
#[test]
fn a_change_that_needs_more_items_is_refused() {
    let mut model = Model::with("keypointCurve", &line([9.0, 0.0, 0.0]));
    let added = model
        .doc
        .add_locator("Inspect.MinMaxCurvature", &[], &[], DOWN);
    let changes = fields([("scope", PanelValue::Choice("Active".into()))]);
    let refused = model.doc.change_locator((added.unwrap(), &changes, DOWN));
    let refused = refused.unwrap_err().to_string();
    assert!(refused.contains("make a new locator"), "{refused}");
}
