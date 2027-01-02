// SPDX-License-Identifier: GPL-2.0-only
//! Show Dimensions of a feature labels its hidden sketch, and the document stays the same (#4429).

use super::{
    author_extruded_part, call_wire,
    sketch_tool_input_tests::{Runtime, entities, frame},
};
use oblikovati_api::wire::{METHOD_SKETCH_ADD_DIMENSION, METHOD_TRANSACTION_UNDO};
use oblikovati_gui::{GuiBrowserChoice, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

/// A block whose sketch has one dimension and is hidden.
fn dimensioned_block() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Block", "5 mm");
    let line = &entities(&mut rt, "line")[0]["id"];
    let width = json!({"sketchIndex": 0, "kind": "distance", "entities": [line],
        "expression": "20 mm", "textPoint": [1.0, 2.0]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_DIMENSION, width);
    rt.sync_display_from_workspace().unwrap();
    frame(&mut rt);
    let sketch = rt.frame.projection.browser().unwrap().sketches[0].clone();
    if sketch.visible {
        let document = rt.active_document_number().unwrap();
        rt.run_action(&GuiShellAction::SetSketchVisibility {
            document,
            sketch: sketch.id,
            visible: false,
        })
        .unwrap();
        frame(&mut rt);
    }
    rt
}

fn labels(rt: &Runtime) -> Vec<String> {
    let labels = rt.build_frame_commands().dimension_labels;
    labels.into_iter().map(|label| label.text).collect()
}

fn choose(rt: &mut Runtime, is_shown: bool) {
    let feature = rt.frame.projection.browser_features()[0].id;
    let choice = GuiBrowserChoice::ShowFeatureDimensions(is_shown.then_some(feature));
    let document = rt.active_document_number().unwrap();
    rt.run_action(&GuiShellAction::BrowserChoice { document, choice })
        .unwrap();
    frame(rt);
}

#[test]
fn the_labels_of_a_hidden_sketch_come_and_go() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_block();
    assert!(labels(&rt).is_empty());
    let undo = rt.build_frame_commands().undo_label;
    choose(&mut rt, true);
    frame(&mut rt);
    assert_eq!(labels(&rt), ["20"]);
    let browser = rt.build_frame_commands().browser.unwrap();
    assert!(!browser.sketches[0].visible, "the sketch stays hidden");
    assert_eq!(rt.build_frame_commands().undo_label, undo);
    choose(&mut rt, false);
    assert!(labels(&rt).is_empty());
}

#[test]
fn the_labels_follow_a_change_of_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = dimensioned_block();
    choose(&mut rt, true);
    // The sketch gets visible again, thus it shows its label itself.
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    rt.sync_display_from_workspace().unwrap();
    frame(&mut rt);
    frame(&mut rt);
    assert!(labels(&rt).len() <= 1, "no label is there two times");
}
