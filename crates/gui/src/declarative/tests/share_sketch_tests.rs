// SPDX-License-Identifier: GPL-2.0-only
//! The rows of a sketch that a feature uses, and its Share Sketch item (#4430).

use super::browser_rows_tests::{Probe, asks};
use crate::*;
use oblikovati_api::wire::SketchInfo;
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};

const SKETCH: DocumentSketchId = DocumentSketchId(7);

fn part(plane: &str, shared: bool) -> Probe {
    let feature = GuiBrowserFeature {
        id: DatumFeatureId(3),
        name: "Loft1".into(),
        suppressed: false,
        extended: None,
        kind: "Loft",
        problem: None,
    };
    let sketch = GuiBrowserSketch {
        id: SKETCH,
        name: "Outline".into(),
        visible: true,
        consumed_by: Some(feature.id),
        line_style: Default::default(),
        dimensions_shown: true,
        inspection: Ok(SketchInfo {
            plane: plane.into(),
            healthy: true,
            shared,
            ..Default::default()
        }),
    };
    let browser = GuiModelBrowser {
        name: "Plate".into(),
        features: vec![feature],
        sketches: vec![sketch],
        ..Default::default()
    };
    let mut probe = Probe::new(GuiCommandState {
        document: Some(12),
        authoring: GuiAuthoringContext::Part,
        browser: Some(browser),
        ..Default::default()
    });
    if rows(&mut probe) == usize::from(shared) {
        probe.expand("Loft1");
    }
    probe
}

fn rows(probe: &mut Probe) -> usize {
    let labels = probe.labels();
    labels.iter().filter(|label| *label == "Outline").count()
}

#[test]
fn a_shared_sketch_has_one_more_row() {
    let _lease = crate::test_context::acquire();
    for plane in ["XY", "3D"] {
        assert_eq!(rows(&mut part(plane, false)), 1, "{plane}");
        assert_eq!(rows(&mut part(plane, true)), 2, "{plane}");
    }
}

#[test]
fn the_menu_gives_a_sketch_a_new_name() {
    let _lease = crate::test_context::acquire();
    for (typed, name) in [("Nose", Some("Nose")), ("Outline", None), ("  ", None)] {
        let mut probe = part("XY", false);
        probe.press("Outline", GuiPointerButton::Right);
        for _ in 0..2 {
            probe.press("Rename", GuiPointerButton::Left);
        }
        // The double-click selects the word, thus the text replaces it.
        probe.frame(vec![GuiInputEvent::Text(typed.into())]);
        let enter = GuiInputEvent::Key {
            key: GuiKey::Enter,
            pressed: true,
        };
        let actions = probe.frame(vec![enter]).actions;
        let renamed = |action: &GuiShellAction| match action {
            GuiShellAction::BrowserChoice {
                choice: GuiBrowserChoice::RenameSketch { sketch, name },
                ..
            } if *sketch == SKETCH => Some(name.clone()),
            _ => None,
        };
        assert_eq!(
            actions.iter().find_map(renamed).as_deref(),
            name,
            "{typed:?}"
        );
    }
}

#[test]
fn the_menu_shares_a_sketch_and_takes_it_back() {
    let _lease = crate::test_context::acquire();
    for (shared, item) in [(false, "Share Sketch"), (true, "Unshare")] {
        let actions = part("3D", shared).choose("Outline", item);
        let choice = GuiBrowserChoice::ShareSketch {
            sketch: SKETCH,
            shared: !shared,
        };
        assert!(asks(&actions, &choice), "{item}: {actions:?}");
    }
}
