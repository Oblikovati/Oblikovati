// SPDX-License-Identifier: GPL-2.0-only
//! The toolbar beside a clicked item of a 3D sketch that is not open (#4429).

use super::browser_rows_tests::Probe;
use crate::{
    GuiCommandState, GuiPointerButton::Left, GuiShellAction, GuiSketchItemPlace, GuiSketchPickCue,
};
use oblikovati_foundation::DocumentSketchId;

#[test]
fn the_toolbar_opens_the_sketch_of_the_item() {
    let _lease = crate::test_context::acquire();
    let sketch = DocumentSketchId(7);
    let pixel = [400, 300];
    let mut probe = Probe::new(GuiCommandState {
        document: Some(1),
        sketch_item_place: Some(GuiSketchItemPlace { pixel, sketch }),
        ..Default::default()
    });
    let asked = probe.press("Edit 3D Sketch", Left);
    let edit = GuiShellAction::EditSketch {
        document: 1,
        sketch,
    };
    assert!(asked.contains(&edit), "{asked:?}");
}

/// The bar covered the rows "4. Extrusion1" and "5. Edge" (shared-tool-lifecycle:1141).
#[test]
fn the_open_list_of_candidates_has_no_toolbar_over_it() {
    let _lease = crate::test_context::acquire();
    let pixel = [400, 300];
    for list_open in [false, true] {
        let mut probe = Probe::new(GuiCommandState {
            document: Some(1),
            model_face_chosen: true,
            face_toolbar_anchor: Some(pixel),
            sketch_pick_cue: Some(GuiSketchPickCue {
                pixel,
                candidates: vec!["1. Face".into(), "2. Extrusion1".into()],
                active: 0,
                list_open,
            }),
            ..Default::default()
        });
        let has_bar = probe.labels().contains(&"Zoom Selected".to_owned());
        assert_eq!(has_bar, !list_open);
    }
}
