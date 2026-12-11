// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for nested in-place assembly Return, identity preservation, and undo/redo (#3960).
use super::*;
use oblikovati_api::types::Matrix;
use oblikovati_gui::declarative::view_models::GuiInPlaceComponentKind as InPlaceComponentKind;
use oblikovati_gui::{GuiAssemblyInPlaceAction, GuiOccurrencePath, GuiShellAction};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

struct NestedAssemblyFixture {
    top_doc: u64,
    sub_doc: u64,
    leaf_doc: u64,
    sub_path: GuiOccurrencePath,
    leaf_path: GuiOccurrencePath,
    sub_session_id: u64,
    leaf_session_id: u64,
}

fn create_saved_doc(owner: &mut TestOwner, awake: &Receiver<()>, type_: &str, name: &str) -> u64 {
    let type_owned = type_.to_owned();
    let name_owned = name.to_owned();
    let doc = invoke(owner, awake, move |client| {
        client
            .documents()
            .create(&CreateDocumentArgs {
                type_: type_owned,
                name: name_owned,
                ..Default::default()
            })
            .unwrap()
            .id
    });
    let ext = if type_ == "assembly" { "oad" } else { "opd" };
    let virtual_path = std::env::temp_dir()
        .join("oblikovati-virtual")
        .join(format!("{name}.{ext}"));
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: virtual_path.to_string_lossy().into_owned(),
        })
        .unwrap();
    doc
}

fn identity_cells() -> [f64; 16] {
    [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ]
}

fn setup_nested_assembly(owner: &mut TestOwner, awake: &Receiver<()>) -> NestedAssemblyFixture {
    let leaf_doc = create_saved_doc(owner, awake, "part", "LeafPart");
    let sub_doc = create_saved_doc(owner, awake, "assembly", "SubAssembly");
    let top_doc = create_saved_doc(owner, awake, "assembly", "TopAssembly");

    // Place LeafPart inside SubAssembly.
    invoke(owner, awake, move |client| {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: sub_doc })
            .unwrap();
    });
    owner
        .place_component_from_gui(
            sub_doc,
            &PlaceOccurrenceArgs {
                document: leaf_doc,
                name: "LeafPart:1".into(),
                transform: Matrix {
                    cells: identity_cells(),
                },
            },
        )
        .unwrap();
    let sub_path = std::env::temp_dir()
        .join("oblikovati-virtual")
        .join("SubAssembly.oad");
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: sub_doc,
            new_full_document_name: sub_path.to_string_lossy().into_owned(),
        })
        .unwrap();

    // Place SubAssembly inside TopAssembly and keep TopAssembly active.
    invoke(owner, awake, move |client| {
        client
            .documents()
            .activate(&ActivateDocumentArgs { id: top_doc })
            .unwrap();
    });
    owner
        .place_component_from_gui(
            top_doc,
            &PlaceOccurrenceArgs {
                document: sub_doc,
                name: "SubAssembly:1".into(),
                transform: Matrix {
                    cells: identity_cells(),
                },
            },
        )
        .unwrap();

    let state = owner.gui_command_state().unwrap();
    let browser = state.browser.as_ref().expect("expected assembly browser");
    let sub_row = &browser.occurrences[0];
    let leaf_row = &sub_row.children[0];
    let sub_session_id = owner
        .documents()
        .workspace()
        .session(top_doc)
        .unwrap()
        .snapshot()
        .assembly
        .as_ref()
        .unwrap()[0]
        .session_id;
    let leaf_session_id = owner
        .documents()
        .workspace()
        .session(sub_doc)
        .unwrap()
        .snapshot()
        .assembly
        .as_ref()
        .unwrap()[0]
        .session_id;

    NestedAssemblyFixture {
        top_doc,
        sub_doc,
        leaf_doc,
        sub_path: sub_row.path.clone(),
        leaf_path: leaf_row.path.clone(),
        sub_session_id,
        leaf_session_id,
    }
}

fn press_history_key(owner: &mut TestOwner, key: ViewportKey) {
    let event = ViewportEvent::Input(ViewportInput::Key { key, pressed: true });
    assert!(owner.process_inputs(&[event]).unwrap());
    let notice = owner.take_command_notice().unwrap();
    assert!(
        matches!(notice, DesktopCommandNotice::HistoryCompleted { .. }),
        "expected HistoryCompleted, got {notice:?}"
    );
}

#[test]
fn nested_in_place_return_to_parent_and_top_preserves_identity_and_edits() {
    let (mut owner, awake) = owner();
    let fixture = setup_nested_assembly(&mut owner, &awake);

    let return_parent = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToParent);
    let return_top = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToTop);

    // Depth 0: both Return targets disabled and no-op.
    let state0 = owner.gui_command_state().unwrap();
    assert!(!return_parent.enabled(&state0));
    assert!(!return_top.enabled(&state0));
    assert!(
        !owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToParent)
            .unwrap()
    );
    assert!(
        !owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToTop)
            .unwrap()
    );

    // Depth 1: enter SubAssembly:1 -> Return to Parent enabled, Return to Top disabled.
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: fixture.sub_path.clone(),
            })
            .unwrap()
    );
    let state1 = owner.gui_command_state().unwrap();
    let in_place1 = state1.assembly_in_place.as_ref().unwrap();
    assert_eq!(in_place1.edit_stack.len(), 1);
    assert_eq!(
        in_place1
            .editing_occurrence
            .as_ref()
            .unwrap()
            .target_document,
        Some(fixture.sub_doc)
    );
    assert_eq!(
        in_place1.editing_occurrence.as_ref().unwrap().kind,
        InPlaceComponentKind::Assembly
    );
    assert!(return_parent.enabled(&state1));
    assert!(!return_top.enabled(&state1));
    assert!(
        !owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToTop)
            .unwrap()
    );

    // Depth 2: enter LeafPart:1 inside SubAssembly:1 -> both Return to Parent and Return to Top enabled.
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: fixture.leaf_path.clone(),
            })
            .unwrap()
    );
    let state2 = owner.gui_command_state().unwrap();
    let in_place2 = state2.assembly_in_place.as_ref().unwrap();
    assert_eq!(in_place2.edit_stack.len(), 2);
    assert_eq!(
        in_place2
            .editing_occurrence
            .as_ref()
            .unwrap()
            .target_document,
        Some(fixture.leaf_doc)
    );
    assert_eq!(
        in_place2.editing_occurrence.as_ref().unwrap().kind,
        InPlaceComponentKind::Part
    );
    assert!(return_parent.enabled(&state2));
    assert!(return_top.enabled(&state2));

    // Edit LeafPart and SubAssembly documents while editing in place.
    commands::dirty_property(&mut owner, fixture.leaf_doc);
    commands::dirty_property(&mut owner, fixture.sub_doc);
    let leaf_undo_before = owner
        .documents()
        .workspace()
        .session(fixture.leaf_doc)
        .unwrap()
        .undo_labels()
        .len();
    let sub_undo_before = owner
        .documents()
        .workspace()
        .session(fixture.sub_doc)
        .unwrap()
        .undo_labels()
        .len();
    assert!(leaf_undo_before >= 1);
    assert!(sub_undo_before >= 1);

    // Return to Parent: steps back from LeafPart:1 to SubAssembly:1 (depth 1).
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToParent)
            .unwrap()
    );
    let after_parent = owner.gui_command_state().unwrap();
    assert_eq!(after_parent.document, Some(fixture.top_doc));
    let in_place_parent = after_parent.assembly_in_place.as_ref().unwrap();
    assert_eq!(in_place_parent.edit_stack.len(), 1);
    assert_eq!(
        in_place_parent
            .editing_occurrence
            .as_ref()
            .unwrap()
            .occurrence_name,
        "SubAssembly:1"
    );
    assert!(return_parent.enabled(&after_parent));
    assert!(!return_top.enabled(&after_parent));

    // Re-enter LeafPart:1 and Return to Top -> jumps directly to top-level assembly (depth 0).
    let fresh_leaf_path = after_parent.browser.as_ref().unwrap().occurrences[0].children[0]
        .path
        .clone();
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: fresh_leaf_path,
            })
            .unwrap()
    );
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToTop)
            .unwrap()
    );
    let after_top = owner.gui_command_state().unwrap();
    assert_eq!(after_top.document, Some(fixture.top_doc));
    assert!(
        after_top
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );
    assert!(!return_parent.enabled(&after_top));
    assert!(!return_top.enabled(&after_top));

    // Verify document & occurrence identity, edits, and edit histories are preserved.
    let ws = owner.documents().workspace();
    assert_eq!(
        ws.session(fixture.leaf_doc).unwrap().undo_labels().len(),
        leaf_undo_before
    );
    assert_eq!(
        ws.session(fixture.sub_doc).unwrap().undo_labels().len(),
        sub_undo_before
    );
    assert!(ws.needs_save(fixture.leaf_doc).unwrap());
    assert!(ws.needs_save(fixture.sub_doc).unwrap());
    assert_eq!(
        ws.session(fixture.top_doc)
            .unwrap()
            .snapshot()
            .assembly
            .as_ref()
            .unwrap()[0]
            .session_id,
        fixture.sub_session_id
    );
    assert_eq!(
        ws.session(fixture.sub_doc)
            .unwrap()
            .snapshot()
            .assembly
            .as_ref()
            .unwrap()[0]
            .session_id,
        fixture.leaf_session_id
    );
}

#[test]
fn nested_in_place_return_supports_undo_and_redo() {
    let (mut owner, awake) = owner();
    let fixture = setup_nested_assembly(&mut owner, &awake);

    // Top -> SubAssembly (depth 1) -> LeafPart (depth 2) -> Return to Parent (depth 1).
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: fixture.sub_path.clone(),
            })
            .unwrap()
    );
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: fixture.leaf_path.clone(),
            })
            .unwrap()
    );
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToParent)
            .unwrap()
    );

    let st = owner.gui_command_state().unwrap();
    assert_eq!(st.undo_label.as_deref(), Some("Return to Parent"));
    assert_eq!(st.assembly_in_place.as_ref().unwrap().edit_stack.len(), 1);

    // Undo Return to Parent -> back to depth 2 (LeafPart:1).
    press_history_key(&mut owner, ViewportKey::Undo);
    let st = owner.gui_command_state().unwrap();
    assert_eq!(st.redo_label.as_deref(), Some("Return to Parent"));
    assert_eq!(st.assembly_in_place.as_ref().unwrap().edit_stack.len(), 2);
    assert_eq!(
        st.assembly_in_place
            .as_ref()
            .unwrap()
            .editing_occurrence
            .as_ref()
            .unwrap()
            .occurrence_name,
        "LeafPart:1"
    );

    // Undo Enter LeafPart -> back to depth 1 (SubAssembly:1).
    press_history_key(&mut owner, ViewportKey::Undo);
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .unwrap()
            .edit_stack
            .len(),
        1
    );

    // Undo Enter SubAssembly -> back to depth 0 (top assembly).
    press_history_key(&mut owner, ViewportKey::Undo);
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );

    // Redo back to depth 1, then depth 2.
    press_history_key(&mut owner, ViewportKey::Redo);
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .unwrap()
            .edit_stack
            .len(),
        1
    );
    press_history_key(&mut owner, ViewportKey::Redo);
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .unwrap()
            .edit_stack
            .len(),
        2
    );

    // Return to Top -> depth 0, then Undo -> restores depth 2, then Redo -> depth 0.
    assert!(
        owner
            .assembly_in_place_command(GuiAssemblyInPlaceAction::ReturnToTop)
            .unwrap()
    );
    let st = owner.gui_command_state().unwrap();
    assert_eq!(st.undo_label.as_deref(), Some("Return to Top"));
    assert!(
        st.assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );

    press_history_key(&mut owner, ViewportKey::Undo);
    let st = owner.gui_command_state().unwrap();
    assert_eq!(st.redo_label.as_deref(), Some("Return to Top"));
    assert_eq!(st.assembly_in_place.as_ref().unwrap().edit_stack.len(), 2);

    press_history_key(&mut owner, ViewportKey::Redo);
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );
}
