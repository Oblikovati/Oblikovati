// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiBrowserSketch, GuiModelBrowser};

const SKETCH: DocumentSketchId = DocumentSketchId(4);

fn state(consumed_by: Option<FeatureId>, is_new: bool) -> GuiCommandState {
    let sketch = GuiBrowserSketch {
        id: SKETCH,
        inspection: Err("not read".into()),
        name: "Sketch1".into(),
        visible: true,
        consumed_by,
        line_style: Default::default(),
        dimensions_shown: true,
    };
    let row = GuiBrowserRow::SketchItem(SKETCH, SketchLocalEntityId(9));
    GuiCommandState {
        browser: Some(GuiModelBrowser {
            sketches: vec![sketch],
            found_row: Some(GuiFoundRow { row, is_new }),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn a_new_row_opens_its_branches_and_ends_the_search() {
    let feature = oblikovati_foundation::DatumFeatureId(7);
    let mut view = BrowserView::default();
    view.set_search_for_test("Extrude");
    let found = state(Some(feature), true);
    prepare(&found, &mut view);
    assert_eq!(view.query(), None);
    assert_eq!(view.feature_expansion, Some((feature, true)));
    assert!(opens(&found, "Sketches") && !opens(&found, "Origin"));
}

#[test]
fn a_shown_row_leaves_the_tree_to_the_user() {
    let mut view = BrowserView::default();
    view.set_search_for_test("Extrude");
    let shown = state(None, false);
    prepare(&shown, &mut view);
    assert_eq!(view.query(), Some("Extrude"));
    assert!(!opens(&shown, "Sketches") && new_row(&shown).is_none());
    let row = GuiBrowserRow::SketchItem(SKETCH, SketchLocalEntityId(9));
    assert!(is_found(&shown, row));
    assert!(!is_found(&shown, GuiBrowserRow::Sketch(SKETCH)));
}
