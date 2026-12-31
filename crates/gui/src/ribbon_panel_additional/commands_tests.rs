// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn each_additional_visibility_command_has_an_action() {
    let entries = additional_icon_entries(RibbonPanel::Visibility).unwrap();
    assert!(entries.iter().all(|it| additional_action(it.0).is_some()));
    assert_eq!(entry_count(RibbonPanel::Visibility), Some(entries.len()));
    assert!(super::super::available(
        RibbonTab::View,
        RibbonPanel::Visibility
    ));
}
/// The additional commands of the sketch panel "Create" were an empty window (#4429).
#[test]
fn each_additional_sketch_command_has_an_action() {
    let entries = additional_icon_entries(RibbonPanel::Create).unwrap();
    let labels: Vec<_> = entries.iter().map(|it| it.0).collect();
    assert_eq!(labels, ["Create Block", "Precise Input"]);
    assert!(labels.iter().all(|it| additional_action(it).is_some()));
}
#[test]
fn precise_input_waits_for_a_sketch_tool() {
    let mut state = GuiCommandState {
        document: Some(1),
        active_sketch: Some(oblikovati_foundation::DocumentSketchId(1)),
        sketch_at_ready: true,
        ..Default::default()
    };
    let action = additional_action("Precise Input").unwrap();
    assert!(!action.dispatchable(&state));
    state.sketch_at_ready = false;
    assert!(action.dispatchable(&state));
}
#[test]
fn expanded_commands_keep_their_real_actions() {
    assert_eq!(
        additional_action("Shell"),
        Some(GuiShellAction::OpenShellFeature)
    );
    assert_eq!(
        additional_action("Move Bodies"),
        Some(GuiShellAction::OpenMoveBody)
    );
    assert_eq!(
        additional_action("Constraint Inference Scope"),
        Some(GuiShellAction::OpenInferenceScope)
    );
    assert_eq!(
        additional_action("Bend Part"),
        Some(GuiShellAction::Command("Modify.BendPart"))
    );
}
