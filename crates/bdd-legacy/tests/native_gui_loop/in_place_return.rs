// SPDX-License-Identifier: GPL-2.0-only
//! Native GUI test for nested in-place assembly Return, ribbon transitions, and undo/redo (#3960).
use super::*;
use oblikovati_api::client::Client;
use oblikovati_api::types::Matrix;
use oblikovati_api::wire::{
    ActivateDocumentArgs, CreateDocumentArgs, PlaceOccurrenceArgs, SaveDocumentAsArgs,
};
use oblikovati_gui::{GuiAssemblyInPlaceAction, GuiShellAction};
use oblikovati_model::assembly_in_place::InPlaceComponentKind;
use oblikovati_viewport::ViewportKey;

fn identity_cells() -> [f64; 16] {
    [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ]
}

fn create_and_save(
    owner: &mut NativeDesktopOwner,
    dir: &std::path::Path,
    type_: &str,
    name: &str,
) -> u64 {
    let doc = Client::new(owner.document_host())
        .documents()
        .create(&CreateDocumentArgs {
            type_: type_.into(),
            name: name.into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let ext = if type_ == "assembly" { "oad" } else { "opd" };
    let path = dir.join(format!("{name}.{ext}"));
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_string_lossy().into_owned(),
        })
        .unwrap();
    doc
}

fn pump(window: &mut ScriptedGuiWindow, owner: &mut NativeDesktopOwner) {
    crate::frames::run_frames(window, HeadOptions { frames: Some(3) }, owner).unwrap();
}

#[test]
fn native_gui_nested_in_place_return_transitions_and_undo_redo() {
    let dir = tempfile::tempdir().unwrap();
    let native = NativeHeadWindow::open().unwrap();
    let mut owner = native_owner(native.wake.clone()).unwrap();

    let leaf_doc = create_and_save(&mut owner, dir.path(), "part", "LeafPart");
    let sub_doc = create_and_save(&mut owner, dir.path(), "assembly", "SubAssembly");
    let top_doc = create_and_save(&mut owner, dir.path(), "assembly", "TopAssembly");

    Client::new(owner.document_host())
        .documents()
        .activate(&ActivateDocumentArgs { id: sub_doc })
        .unwrap();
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
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: sub_doc,
            new_full_document_name: dir
                .path()
                .join("SubAssembly.oad")
                .to_string_lossy()
                .into_owned(),
        })
        .unwrap();

    Client::new(owner.document_host())
        .documents()
        .activate(&ActivateDocumentArgs { id: top_doc })
        .unwrap();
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

    let mut window = scripted_window(native);
    pump(&mut window, &mut owner);

    let return_parent = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToParent);
    let return_top = GuiShellAction::AssemblyInPlace(GuiAssemblyInPlaceAction::ReturnToTop);

    let state0 = owner.gui_command_state().unwrap();
    assert!(!return_parent.enabled(&state0));
    assert!(!return_top.enabled(&state0));
    let sub_path = state0.browser.as_ref().unwrap().occurrences[0].path.clone();
    let leaf_path = state0.browser.as_ref().unwrap().occurrences[0].children[0]
        .path
        .clone();

    // Enter depth 1 (SubAssembly:1).
    assert!(
        owner
            .assembly_in_place_from_gui(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: sub_path,
            })
            .unwrap()
    );
    pump(&mut window, &mut owner);
    let state1 = owner.gui_command_state().unwrap();
    assert_eq!(
        state1.assembly_in_place.as_ref().unwrap().edit_stack.len(),
        1
    );
    assert!(return_parent.enabled(&state1));
    assert!(!return_top.enabled(&state1));
    let _ = application_bdd::rendered_label_center("Return");

    // Enter depth 2 (LeafPart:1 inside SubAssembly:1).
    assert!(
        owner
            .assembly_in_place_from_gui(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: leaf_path.clone(),
            })
            .unwrap()
    );
    pump(&mut window, &mut owner);
    let state2 = owner.gui_command_state().unwrap();
    let in_place2 = state2.assembly_in_place.as_ref().unwrap();
    assert_eq!(in_place2.edit_stack.len(), 2);
    assert_eq!(
        in_place2.editing_occurrence.as_ref().unwrap().kind,
        InPlaceComponentKind::Part
    );
    assert!(return_parent.enabled(&state2));
    assert!(return_top.enabled(&state2));
    let _ = application_bdd::rendered_label_center("3D Model");

    // Open the Return panel flyout -> open the target dropdown ("v") -> click "Return to Parent".
    let return_pos = application_bdd::rendered_label_center("Return");
    click_shell_position(&mut window, &mut owner, return_pos);
    let arrow_pos = application_bdd::rendered_label_center("v");
    click_shell_position(&mut window, &mut owner, arrow_pos);
    let parent_item_pos = application_bdd::rendered_label_center("Return to Parent");
    click_shell_position(&mut window, &mut owner, parent_item_pos);
    let state_parent = owner.gui_command_state().unwrap();
    assert_eq!(
        state_parent
            .assembly_in_place
            .as_ref()
            .unwrap()
            .edit_stack
            .len(),
        1
    );
    assert!(!return_top.enabled(&state_parent));

    // Re-enter LeafPart:1 -> open Return flyout -> click "v" -> click "Return to Top".
    assert!(
        owner
            .assembly_in_place_from_gui(GuiAssemblyInPlaceAction::EnterInPlaceEdit {
                path: leaf_path,
            })
            .unwrap()
    );
    pump(&mut window, &mut owner);
    let group_pos = application_bdd::rendered_label_center("Return");
    click_shell_position(&mut window, &mut owner, group_pos);
    let arrow_pos = application_bdd::rendered_label_center("v");
    click_shell_position(&mut window, &mut owner, arrow_pos);
    let top_item_pos = application_bdd::rendered_label_center("Return to Top");
    click_shell_position(&mut window, &mut owner, top_item_pos);
    let state_top = owner.gui_command_state().unwrap();
    assert!(
        state_top
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );
    assert!(!return_parent.enabled(&state_top));
    assert!(!return_top.enabled(&state_top));

    // Undo Return to Top -> restores depth 2 (LeafPart:1); Redo -> back to depth 0.
    window
        .scripted
        .push(ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Undo,
            pressed: true,
        }));
    pump(&mut window, &mut owner);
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
    let _ = application_bdd::rendered_label_center("3D Model");

    window
        .scripted
        .push(ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Redo,
            pressed: true,
        }));
    pump(&mut window, &mut owner);
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none()
    );

    owner.finish().unwrap();
    window.finish().unwrap();
}
