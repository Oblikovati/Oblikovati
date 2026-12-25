// SPDX-License-Identifier: GPL-2.0-only
//! Selection of the irregular members of a pattern in the view (#4432).

use crate::{
    Workspace,
    wave4_edit_commit_tests::{EditGuids, add_feature, call_part, new_part_ws},
};
use oblikovati_api::wire::{METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE, featureargs};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::json;

const TOP_VIEW: [f64; 3] = [0.0, 0.0, -1.0];
/// The part of the view line that the view shows (cm).
const IN_VIEW: [([f64; 2], bool); 1] = [([0.0, 100.0], false)];

fn above([x, y]: [f64; 2]) -> [[f64; 3]; 2] {
    [[x, y, 10.0], TOP_VIEW]
}

/// A block on the XY plane from one corner to the other; returns its feature number.
fn block(
    (ws, guids): (&mut Workspace<MemoryDocumentFiles>, &mut EditGuids),
    [[left, low], [right, high]]: [[f64; 2]; 2],
    (height, operation): (&str, &str),
) -> u64 {
    let sketch = call_part(ws, guids, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let index = &sketch["sketchIndex"];
    let corners = [[left, low], [right, low], [right, high], [left, high]];
    for (at, start) in corners.into_iter().enumerate() {
        let points = [start, corners[(at + 1) % 4]];
        let line = json!({ "sketchIndex": index, "kind": "line", "points": points });
        let _ = call_part(ws, guids, METHOD_SKETCH_ADD_ENTITY, line);
    }
    let args = json!({ "sketchIndex": index, "distance": height, "operation": operation });
    add_feature(ws, guids, featureargs::KIND_EXTRUDE, args).raw()
}

/// Four blocks on a plate about the Z axis, and the open panel of their pattern.
fn open_pattern() -> Workspace<MemoryDocumentFiles> {
    let (mut ws, mut guids) = new_part_ws("Members");
    block(
        (&mut ws, &mut guids),
        [[-4.0, -4.0], [4.0, 4.0]],
        ("10 mm", "newBody"),
    );
    let boss = block(
        (&mut ws, &mut guids),
        [[2.0, -0.5], [3.0, 0.5]],
        ("20 mm", "join"),
    );
    let args = json!({ "sourceFeatures": [boss], "count": 4, "angle": "360 deg" });
    let kind = featureargs::KIND_PATTERN_CIRCULAR;
    let pattern = add_feature(&mut ws, &mut guids, kind, args);
    let document = ws.active_document_id().unwrap();
    ws.edit_feature_in_repl(document, pattern).unwrap();
    ws
}

#[test]
fn a_click_on_an_occurrence_selects_it_and_shows_its_angle() {
    let mut ws = open_pattern();
    let kind = SelectorKind::Occurrence;
    let mut pick = |at| {
        ws.pick_active_item(kind, above(at), &IN_VIEW, [0.01, 0.0])
            .unwrap()
    };
    assert_eq!(pick([2.5, 0.0]), None, "the source is no occurrence");
    let member = pick([0.0, 2.5]).expect("the occurrence at 90 deg");
    let edit = ws.edit_active_tool_field("members", PanelValue::Selection(vec![member]));
    assert!(edit.error.is_empty(), "{}", edit.error);
    let values = ws.repl().active_tool().unwrap().commit_values();
    let angle = PanelValue::Expression("90 deg".into());
    assert_eq!(values.get("member_angle"), Some(&angle));
}

#[test]
fn a_pick_without_a_pattern_names_what_it_expects() {
    let (mut ws, _) = new_part_ws("Empty");
    let kind = SelectorKind::Occurrence;
    let refused = ws.pick_active_item(kind, above([0.0; 2]), &[], [0.01, 0.0]);
    let refused = refused.unwrap_err().to_string();
    assert!(
        refused.contains("expected an open panel of a pattern"),
        "{refused}"
    );
}
