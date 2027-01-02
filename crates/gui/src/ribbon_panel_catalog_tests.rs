// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// The panel was empty after the old dialogs were deleted (#4429).
#[test]
fn the_material_and_appearance_panel_opens_the_appearance_browser() {
    let (label, action) = RibbonPanel::ToolAssets.command().expect("a command");
    assert_eq!(
        (label, &action),
        ("Appearance", &crate::GuiAppearanceAction::OPEN)
    );
    let mut state = GuiCommandState {
        authoring: crate::GuiAuthoringContext::Part,
        ..Default::default()
    };
    assert!(action.enabled(&state));
    state.authoring = crate::GuiAuthoringContext::Sketch;
    assert!(!action.enabled(&state));
}

#[test]
fn assemble_tab_exposes_all_expected_command_groups() {
    let labels: Vec<&str> = panels_for(RibbonTab::Assemble, &GuiCommandState::default())
        .into_iter()
        .map(RibbonPanel::label)
        .collect();
    assert_eq!(
        labels,
        vec![
            "Component",
            "Position",
            "Relationships",
            "Pattern",
            "Manage",
            "Features",
            "Work Features",
            "Appearance",
            "Simplification",
        ]
    );
}

#[test]
fn the_manage_tab_of_a_part_has_the_clean_up_panel() {
    let state = GuiCommandState {
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };
    let panels = panels_for(RibbonTab::Manage, &state);
    assert_eq!(panels.last().map(|panel| panel.label()), Some("Clean Up"));
}

#[test]
fn part_tools_tab_lists_user_commands_for_show_panels() {
    let state = GuiCommandState {
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };
    let labels: Vec<&str> = panels_for(RibbonTab::Tools, &state)
        .into_iter()
        .map(RibbonPanel::label)
        .collect();
    assert_eq!(
        labels,
        vec![
            "Measure",
            "Material and Appearance",
            "Options",
            "Clipboard",
            "Find",
            "Team Web",
            "Tutorials",
            "User Commands",
        ]
    );
}
