// SPDX-License-Identifier: GPL-2.0-only
//! The browser hides the dimensions of a sketch, and an open sketch shows them (#4429).

use super::{
    call_wire,
    sketch_marks_tests::marked_line,
    sketch_tool_input_tests::{Runtime, frame},
};
use oblikovati_api::wire::METHOD_SKETCH_EXIT_EDIT;
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserSketch, GuiShellAction};
use serde_json::json;

fn row(rt: &Runtime) -> GuiBrowserSketch {
    let browser = rt.build_frame_commands().browser.expect("browser");
    browser.sketches[0].clone()
}

fn labels(rt: &Runtime) -> usize {
    let labels = rt.frame.annotations.iter();
    labels
        .filter(|label| matches!(label, SketchAnnotation::Dimension(_)))
        .count()
}

fn show(rt: &mut Runtime, shown: bool) {
    let choice = GuiBrowserChoice::SketchDimensionsShown {
        sketch: row(rt).id,
        shown,
    };
    let document = rt.active_document_number().unwrap();
    rt.run_action(&GuiShellAction::BrowserChoice { document, choice })
        .unwrap();
    frame(rt);
}

#[test]
fn the_choice_hides_only_the_labels_and_brings_them_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let all = labels(&rt);
    assert!(all > 0);
    show(&mut rt, false);
    assert_eq!(labels(&rt), all, "an open sketch shows its dimensions");
    call_wire(&mut rt, METHOD_SKETCH_EXIT_EDIT, json!({}));
    frame(&mut rt);
    assert_eq!(labels(&rt), 0);
    assert!(!row(&rt).dimensions_shown && row(&rt).visible);
    show(&mut rt, true);
    assert_eq!(labels(&rt), all);
    assert!(row(&rt).dimensions_shown);
}
