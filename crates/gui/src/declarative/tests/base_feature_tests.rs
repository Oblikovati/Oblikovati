// SPDX-License-Identifier: GPL-2.0-only
//! A base feature has no inputs, thus no place in the window offers its edit (#4405).
use super::browser_rows_tests::Probe;
use crate::{
    BASE_FEATURE_KIND, GuiAuthoringContext, GuiBrowserChoice, GuiBrowserFeature, GuiCommandState,
    GuiModelBrowser,
    GuiPointerButton::{Left, Right},
    GuiShellAction,
};
use oblikovati_foundation::DatumFeatureId;

const FEATURE: DatumFeatureId = DatumFeatureId(9);
const NAME: &str = "Sphere1";

fn part(kind: &'static str) -> Probe {
    let row = GuiBrowserFeature {
        id: FEATURE,
        name: NAME.into(),
        suppressed: false,
        extended: None,
        kind,
        problem: None,
    };
    Probe::new(GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        browser: Some(GuiModelBrowser {
            features: vec![row],
            ..Default::default()
        }),
        ..Default::default()
    })
}

const EDIT: GuiShellAction = GuiShellAction::OpenFeatureEdit(FEATURE);

fn double_click_edits(kind: &'static str) -> bool {
    let mut probe = part(kind);
    probe.press(NAME, Left);
    probe.press(NAME, Left).contains(&EDIT)
}

/// The state of Edit Feature, which is also what a press on it does.
fn edit_offered(probe: &mut Probe) -> bool {
    let enabled = probe.find("Edit Feature").enabled;
    assert_eq!(probe.press("Edit Feature", Left).contains(&EDIT), enabled);
    enabled
}

fn menu_edits(kind: &'static str) -> bool {
    let mut probe = part(kind);
    probe.press(NAME, Right);
    edit_offered(&mut probe)
}

fn toolbar_edits(kind: &'static str) -> bool {
    let mut probe = part(kind);
    let commands = &mut probe.request.commands;
    commands.browser.as_mut().unwrap().selected_feature = Some(FEATURE);
    commands.selection_corner = Some([700, 400]);
    edit_offered(&mut probe)
}

fn offers(kind: &'static str) -> [bool; 3] {
    [
        double_click_edits(kind),
        menu_edits(kind),
        toolbar_edits(kind),
    ]
}

#[test]
fn all_places_agree_that_a_base_feature_has_no_edit() {
    let _lease = crate::test_context::acquire();
    assert_eq!(offers(BASE_FEATURE_KIND), [false; 3]);
    assert_eq!(offers("Surface Primitive"), [true; 3]);
}

#[test]
fn the_menu_still_deletes_a_base_feature() {
    let _lease = crate::test_context::acquire();
    let delete = GuiShellAction::BrowserChoice {
        document: 1,
        choice: GuiBrowserChoice::DeleteItems {
            sketches: Vec::new(),
            features: vec![FEATURE],
        },
    };
    assert!(
        part(BASE_FEATURE_KIND)
            .choose(NAME, "Delete")
            .contains(&delete)
    );
}
