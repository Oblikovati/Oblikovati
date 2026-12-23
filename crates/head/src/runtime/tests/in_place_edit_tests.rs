// SPDX-License-Identifier: GPL-2.0-only
//! The window edits a component in its assembly and returns from it (#4438).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    AssemblyPanelKind, GuiBrowserChoice, GuiInPlaceReturns, GuiShellAction, PropertyPanelEvent,
};
use oblikovati_viewport::ViewportTriangle;
use serde_json::json;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

const FIXED: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

fn create(desktop: &mut Desktop, kind: &str, name: &str) -> u64 {
    let made = call_wire(
        desktop,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": name}),
    );
    made["id"].as_u64().unwrap()
}

fn place(desktop: &mut Desktop, document: u64, name: &str) {
    let args = json!({"document": document, "name": name, "transform": FIXED});
    call_wire(desktop, METHOD_ASSEMBLY_PLACE, args);
}

/// Top has Sub:1 and Box:9; Sub has Box:1.
fn nested() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut desktop, "Box", "5 mm");
    let part = desktop.workspace.active_document_id().unwrap().raw();
    let sub = create(&mut desktop, "assembly", "Sub");
    place(&mut desktop, part, "Box:1");
    create(&mut desktop, "assembly", "Top");
    place(&mut desktop, sub, "Sub:1");
    place(&mut desktop, part, "Box:9");
    show(&mut desktop);
    desktop
}

fn show(desktop: &mut Desktop) {
    desktop.sync_display_from_workspace().unwrap();
    desktop.refresh_document_projection();
}

fn front(desktop: &Desktop) -> String {
    let document = desktop.workspace.active_document().unwrap();
    document.display_name().to_owned()
}

fn edit_leaf(desktop: &mut Desktop) {
    let commands = desktop.build_frame_commands();
    let sub = &commands.browser.unwrap().occurrences[0];
    let choice = GuiBrowserChoice::EditOccurrence(sub.children[0].path.clone());
    let document = commands.document.unwrap();
    let action = GuiShellAction::BrowserChoice { document, choice };
    desktop.run_action(&action).unwrap();
    show(desktop);
}

fn returns(desktop: &Desktop) -> [bool; 2] {
    let GuiInPlaceReturns { parent, top } = desktop.build_frame_commands().in_place_returns;
    [parent, top]
}

#[test]
fn a_nested_row_opens_the_part_with_the_other_components_around_it() {
    let _lease = lock_gui_runtime();
    let mut desktop = nested();
    assert_eq!(returns(&desktop), [false; 2]);
    edit_leaf(&mut desktop);
    assert_eq!(front(&desktop), "Box");
    assert_eq!(returns(&desktop), [true; 2]);
    let triangles = &desktop.current_scene().triangles;
    let (edited, around): (Vec<ViewportTriangle>, Vec<ViewportTriangle>) =
        triangles.iter().partition(|it| it.face_index.is_some());
    assert!(
        !edited.is_empty() && edited.len() == around.len(),
        "Box and Box:9"
    );
    assert!(around.iter().all(|it| it.color[3] < 1.0));
}

#[test]
fn the_return_commands_and_undo_change_the_level() {
    let _lease = lock_gui_runtime();
    let mut desktop = nested();
    edit_leaf(&mut desktop);
    desktop.start_command("Assembly.Return").unwrap();
    assert_eq!(
        (front(&desktop).as_str(), returns(&desktop)),
        ("Sub", [true, false])
    );
    desktop.start_command("Edit.Undo").unwrap();
    show(&mut desktop);
    desktop.start_command("Assembly.ReturnToTop").unwrap();
    show(&mut desktop);
    // The name of the menu row must not stay in the window after the menu closes.
    assert_eq!(desktop.status_message(), "Editing Top");
    assert_eq!(
        (front(&desktop).as_str(), returns(&desktop)),
        ("Top", [false; 2])
    );
    let commands = desktop.build_frame_commands();
    assert_eq!(commands.undo_label.as_deref(), Some("Return to Top"));
    let refused = desktop
        .start_command("Assembly.ReturnToParent")
        .unwrap_err();
    assert!(refused.contains("got level 0"), "{refused}");
}

#[test]
fn the_return_button_ends_an_open_sketch_first() {
    let _lease = lock_gui_runtime();
    let mut desktop = nested();
    edit_leaf(&mut desktop);
    call_wire(&mut desktop, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    assert!(desktop.active_sketch_index().is_some());
    desktop.start_command("Assembly.Return").unwrap();
    assert!(desktop.active_sketch_index().is_none());
    assert_eq!(front(&desktop), "Box");
    desktop.start_command("Assembly.Return").unwrap();
    assert_eq!(front(&desktop), "Sub");
}

fn create_in_place(desktop: &mut Desktop, changes: &[(&str, PanelValue)]) -> String {
    desktop.start_command("Assembly.CreateInPlace").unwrap();
    for (field, value) in changes {
        let field_id = (*field).to_owned();
        let value = value.clone();
        desktop.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
    }
    let made = desktop.commit_assembly_panel_via_wire(AssemblyPanelKind::InPlaceEdit);
    show(desktop);
    made.unwrap()
}

#[test]
fn create_in_place_makes_a_part_and_edits_it_in_the_assembly() {
    let _lease = lock_gui_runtime();
    let mut desktop = nested();
    let name = ("component_name", PanelValue::Text("Cover".into()));
    let bom = ("bom_structure", PanelValue::Choice("Purchased".into()));
    create_in_place(&mut desktop, &[name, bom]);
    assert_eq!(
        (front(&desktop).as_str(), returns(&desktop)),
        ("Cover", [true, false])
    );
    desktop.start_command("Assembly.Return").unwrap();
    let placed = call_wire(&mut desktop, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    assert_eq!(placed["occurrences"][2]["name"], "Cover:1", "{placed}");
    assert_ne!(placed["occurrences"][2]["virtual"], true, "{placed}");
    // The return, the edit in place, and the new component.
    for _ in 0..3 {
        desktop.start_command("Edit.Undo").unwrap();
    }
    let placed = call_wire(&mut desktop, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    assert_eq!(
        placed["occurrences"].as_array().unwrap().len(),
        2,
        "{placed}"
    );
}

#[test]
fn a_virtual_component_has_no_document_to_edit() {
    let _lease = lock_gui_runtime();
    let mut desktop = nested();
    let documents = desktop.workspace.documents().len();
    let grease = ("component_name", PanelValue::Text("Grease".into()));
    let kind = ("virtual_component", PanelValue::Toggle(true));
    let status = create_in_place(&mut desktop, &[grease, kind]);
    assert_eq!(status, "Created virtual component Grease");
    assert_eq!(front(&desktop), "Top");
    assert_eq!(desktop.workspace.documents().len(), documents);
}
