// SPDX-License-Identifier: GPL-2.0-only
use super::commands::dirty_property;
use super::*;
use oblikovati_gui::{GuiCommandState, GuiShellAction};
pub(super) fn assert_authoring_context(
    owner: &mut TestOwner,
    expected: oblikovati_gui::GuiAuthoringContext,
    can_place_rectangle: bool,
) {
    let state = owner.gui_command_state().unwrap();
    assert_eq!(state.authoring, expected);
    assert_eq!(
        GuiShellAction::ChooseSketchPlane.enabled(&state),
        expected == oblikovati_gui::GuiAuthoringContext::Part
    );
    assert_eq!(
        GuiShellAction::PlaceSketchTool(oblikovati_gui::GuiSketchTool::Rectangle).enabled(&state),
        can_place_rectangle,
    );
}
#[test]
fn gui_command_metadata_follows_the_active_owner_history() {
    let (mut owner, awake) = owner();
    assert_eq!(owner.gui_command_state().unwrap(), empty_owner_gui_state());
    let document = create(&mut owner, &awake);
    assert_eq!(
        owner.gui_command_state().unwrap().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
    dirty_property(&mut owner, document);
    let edited = owner.gui_command_state().unwrap();
    assert!(edited.undo_label.is_some() && edited.redo_label.is_none());
    verify_history_state_moves(&mut owner, &edited);
    verify_transaction_metadata(&mut owner);
    let mut owner = verify_script_owner_command_state(owner);
    verify_document_focus_state(&mut owner, &awake, document);
}
fn verify_history_state_moves(owner: &mut TestOwner, edited: &GuiCommandState) {
    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    let undone = owner.gui_command_state().unwrap();
    assert!(undone.undo_label.is_none());
    assert_eq!(undone.redo_label, edited.undo_label);
    assert!(undone.document_generation > edited.document_generation);
    Client::new(owner.document_host())
        .transactions()
        .redo()
        .unwrap();
    let redone = owner.gui_command_state().unwrap();
    assert!(redone.document_generation > undone.document_generation);
    assert_replayed_state(edited, redone);
}
fn assert_replayed_state(before: &GuiCommandState, replayed: GuiCommandState) {
    assert!(replayed.document_generation > before.document_generation);
    let generation = replayed.document_generation.unwrap();
    let mut expected = before.clone();
    expected.document_generation = Some(generation);
    std::sync::Arc::make_mut(expected.model_state_table.as_mut().unwrap()).generation = generation;
    expected.fillet_selection.as_mut().unwrap().0 = generation;
    assert_eq!(replayed, expected);
}
fn verify_transaction_metadata(owner: &mut TestOwner) {
    let before = owner.gui_command_state().unwrap();
    Client::new(owner.document_host())
        .transactions()
        .begin(&TransactionBeginArgs {
            label: "Pending edit".into(),
        })
        .unwrap();
    let pending = owner.gui_command_state().unwrap();
    assert!(pending.transaction_open);
    assert_eq!(pending.undo_label, before.undo_label);
    assert!(GuiShellAction::Undo.enabled(&pending));
    assert!(!GuiShellAction::Undo.dispatchable(&pending));
    Client::new(owner.document_host())
        .transactions()
        .abort()
        .unwrap();
    assert_replayed_state(&before, owner.gui_command_state().unwrap());
}

fn verify_script_owner_command_state(mut owner: TestOwner) -> TestOwner {
    let expected = owner.gui_command_state().unwrap();
    let engine =
        oblikovati_script::IsolatedLuaEngine::new(&std::env::current_exe().unwrap(), Vec::new());
    let mut desktop =
        crate::DesktopScripts::new(owner, engine, oblikovati_script::ScriptLimits::gui());
    assert_eq!(desktop.gui_command_state().unwrap(), expected);
    assert_eq!(
        crate::work_idle::IdleHeadWork.gui_command_state().unwrap(),
        GuiCommandState::default()
    );
    desktop.into_document_owner()
}

fn verify_document_focus_state(owner: &mut TestOwner, awake: &Receiver<()>, first: u64) {
    let previous = owner.gui_command_state().unwrap();
    let second = create(owner, awake);
    assert_eq!(
        owner.gui_command_state().unwrap().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: second,
            force: true,
        })
        .unwrap();
    assert_eq!(owner.gui_command_state().unwrap(), previous);
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: first,
            force: true,
        })
        .unwrap();
    assert_eq!(owner.gui_command_state().unwrap(), empty_owner_gui_state());
}

fn empty_owner_gui_state() -> GuiCommandState {
    let keymap = oblikovati_model::keymap::Keymap::desktop_defaults();
    GuiCommandState {
        marking_menus: Some(Default::default()),
        keymap_bindings: keymap.catalog(),
        keymap: Some(keymap),
        template_sizes: document_creation::gui_template_sizes().unwrap(),
        template_materials: [
            oblikovati_gui::GuiTemplateKind::Part,
            oblikovati_gui::GuiTemplateKind::SheetMetal,
        ]
        .into_iter()
        .flat_map(|kind| {
            [
                oblikovati_gui::GuiTemplateUnits::Metric,
                oblikovati_gui::GuiTemplateUnits::Inch,
            ]
            .map(move |units| oblikovati_gui::GuiTemplateMaterialEntry {
                template: oblikovati_gui::GuiDocumentTemplate { kind, units },
                material: oblikovati_gui::GuiTemplateMaterial::Unassigned,
            })
        })
        .collect(),
        sketch_options: Some(Default::default()),
        color_scheme: Some(
            oblikovati_gui::GuiColorSchemeState::from_registry(
                &oblikovati_model::color_scheme::ColorSchemeRegistry::default(),
            )
            .unwrap(),
        ),
        ..Default::default()
    }
}

#[path = "gui_commands/legacy.rs"]
mod legacy;
#[path = "gui_commands/part_api.rs"]
mod part_api;
