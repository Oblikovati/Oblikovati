// SPDX-License-Identifier: GPL-2.0-only
use super::browser_rows_tests::Probe;
use crate::{
    GuiBrowserFeature, GuiBrowserSketch, GuiCommandState, GuiModelBrowser, GuiPointerButton::Left,
    GuiShellAction, GuiSourceBreadcrumb,
};
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

const SKETCH: DocumentSketchId = DocumentSketchId(4);

fn feature() -> DatumFeatureId {
    DatumFeatureId(9)
}

/// A part with the feature "Boss" that uses the sketch "Outline".
fn browser() -> GuiModelBrowser {
    let boss = GuiBrowserFeature {
        id: feature(),
        name: "Boss".into(),
        suppressed: false,
        extended: None,
        kind: "Extrusion",
        problem: None,
    };
    let outline = GuiBrowserSketch {
        id: SKETCH,
        inspection: Err("not read".into()),
        name: "Outline".into(),
        visible: false,
        consumed_by: Some(feature()),
        line_style: Default::default(),
        dimensions_shown: false,
    };
    GuiModelBrowser {
        features: vec![boss],
        sketches: vec![outline],
        ..Default::default()
    }
}

#[test]
fn only_a_feature_with_a_sketch_has_a_breadcrumb() {
    let steps = GuiSourceBreadcrumb::of_feature(&browser(), feature()).unwrap();
    assert_eq!(steps.feature, (feature(), "Boss".to_owned()));
    assert_eq!(steps.sketch, (SKETCH, "Outline".to_owned()));
    let other = DatumFeatureId(10);
    assert_eq!(GuiSourceBreadcrumb::of_feature(&browser(), other), None);
}

#[test]
fn the_open_sketch_goes_back_to_its_feature() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(GuiCommandState {
        document: Some(1),
        active_sketch: Some(SKETCH),
        browser: Some(browser()),
        ..Default::default()
    });
    let asked = probe.press("Boss", Left);
    let back = [
        GuiShellAction::FinishSketch,
        GuiShellAction::OpenFeatureEdit(feature()),
    ];
    assert!(asked.ends_with(&back), "{asked:?}");
}
