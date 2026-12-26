// SPDX-License-Identifier: GPL-2.0-only
//! Create In-Place Component from the window to the component in the assembly (#4433).

use super::*;
use crate::runtime::component_placement::placement_on;
use oblikovati_api::{
    types::{BOM_NORMAL, BOM_PURCHASED},
    wire::*,
};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::{DocumentKind, Vec3};
use oblikovati_gui::{
    GuiBrowserChoice, GuiComponentCreationAction as Creation, GuiComponentSource,
    GuiComponentTemplate, GuiNewComponent, GuiShellAction, GuiTemplateFolder, GuiTemplateKind,
};
use serde_json::{Value, json};

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

const COMMAND: &str = "Assembly.CreateInPlace";
const PROMPT: &str = "Select sketch plane for base feature";

/// An open assembly with the name Top.
fn assembly() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let args = json!({"type": "assembly", "name": "Top"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    show(&mut desktop);
    desktop
}

fn show(desktop: &mut Desktop) {
    desktop.sync_display_from_workspace().unwrap();
    desktop.refresh_document_projection();
}

fn file_component(name: &str, kind: GuiTemplateKind, constrain: bool) -> GuiNewComponent {
    GuiNewComponent {
        name: name.into(),
        structure: BOM_NORMAL,
        source: GuiComponentSource::File {
            template: GuiComponentTemplate {
                title: "Part".into(),
                kind,
                folder: GuiTemplateFolder::Root,
                path: None,
            },
            location: "/parts".into(),
            constrain_to_plane: constrain,
        },
    }
}

fn accept(desktop: &mut Desktop, component: GuiNewComponent) {
    desktop.start_command(COMMAND).unwrap();
    let action = GuiShellAction::ComponentCreation(Creation::Create(component));
    desktop.run_action(&action).unwrap();
}

fn click_plane(desktop: &mut Desktop, plane: OriginItem) {
    let document = desktop.workspace.active_document_id().unwrap().raw();
    let choice = GuiBrowserChoice::Origin(plane);
    desktop.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    show(desktop);
}

fn components(desktop: &mut Desktop) -> Vec<Value> {
    let placed = call_wire(desktop, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    placed["occurrences"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn constraints(desktop: &mut Desktop) -> Vec<Value> {
    let list = call_wire(desktop, METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    list["constraints"].as_array().cloned().unwrap_or_default()
}

fn front(desktop: &Desktop) -> String {
    let document = desktop.workspace.active_document().unwrap();
    document.display_name().to_owned()
}

#[test]
fn a_component_waits_for_its_plane_and_then_is_edited_on_it() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, true),
    );
    assert_eq!(desktop.status_message(), PROMPT);
    assert!(desktop.build_frame_commands().component_creation.is_none());
    assert!(
        components(&mut desktop).is_empty(),
        "nothing before the plane"
    );
    click_plane(&mut desktop, OriginItem::XzPlane);
    assert_eq!(front(&desktop), "Cover");
    let cover = desktop.workspace.active_document().unwrap();
    let file = cover.path().unwrap().display().to_string();
    assert_eq!(file, kept_path("/parts/Cover.opd"));
    desktop.start_command("Assembly.Return").unwrap();
    let placed = components(&mut desktop);
    assert_eq!(placed[0]["name"], "Cover:1");
    let first: OccurrenceInfo = serde_json::from_value(placed[0].clone()).unwrap();
    let normal = [2, 6, 10].map(|cell: usize| first.transform.cells[cell]);
    assert_eq!(normal, [0.0, 1.0, 0.0], "{:?}", first.transform);
    let related = constraints(&mut desktop);
    assert_eq!(related.len(), 1);
    assert!(
        related[0].to_string().to_lowercase().contains("flush"),
        "{related:?}"
    );
}

#[test]
fn a_subassembly_has_no_constraint_and_its_creation_is_one_step() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    let sub = file_component("Frame", GuiTemplateKind::Assembly, false);
    accept(&mut desktop, sub);
    click_plane(&mut desktop, OriginItem::XyPlane);
    let front = desktop.workspace.active_document().unwrap();
    assert_eq!(front.kind(), DocumentKind::Assembly);
    desktop.start_command("Assembly.Return").unwrap();
    assert!(constraints(&mut desktop).is_empty());
    // The return, the edit in place, and the new component.
    for _ in 0..3 {
        desktop.start_command("Edit.Undo").unwrap();
    }
    assert!(components(&mut desktop).is_empty());
}

#[test]
fn escape_before_the_plane_creates_nothing() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    let documents = desktop.workspace.documents().len();
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, false),
    );
    desktop.start_command("Cancel").unwrap();
    assert_eq!(desktop.status_message(), "Ready");
    click_plane(&mut desktop, OriginItem::XyPlane);
    assert!(components(&mut desktop).is_empty());
    assert_eq!(desktop.workspace.documents().len(), documents);
}

#[test]
fn an_axis_is_not_a_plane_and_the_component_waits_for_the_next_click() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, false),
    );
    click_plane(&mut desktop, OriginItem::XAxis);
    let status = desktop.status_message();
    assert!(
        status.contains("expected a planar face") && status.contains(PROMPT),
        "{status}"
    );
    click_plane(&mut desktop, OriginItem::XyPlane);
    assert_eq!(front(&desktop), "Cover");
}

#[test]
fn a_taken_name_keeps_the_window_open_with_the_cause() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, false),
    );
    click_plane(&mut desktop, OriginItem::XyPlane);
    desktop.start_command("Assembly.Return").unwrap();
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, false),
    );
    let window = desktop.build_frame_commands().component_creation.unwrap();
    let refusal = window.refusal.unwrap();
    let taken = Path::new("/parts").join("Cover.opd");
    assert!(refusal.contains(&*taken.to_string_lossy()), "{refusal}");
    assert!(window.taken_names.contains(&"Cover:1".to_owned()));
}

#[test]
fn the_plane_option_stays_for_the_session() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    desktop.start_command(COMMAND).unwrap();
    let shown = |desktop: &Desktop| {
        let window = desktop.build_frame_commands().component_creation.unwrap();
        window.constrain_to_plane
    };
    assert!(shown(&desktop));
    accept(
        &mut desktop,
        file_component("Cover", GuiTemplateKind::Part, false),
    );
    desktop.start_command("Cancel").unwrap();
    desktop.start_command(COMMAND).unwrap();
    assert!(!shown(&desktop));
}

#[test]
fn a_virtual_component_has_no_document() {
    let _lease = lock_gui_runtime();
    let mut desktop = assembly();
    let documents = desktop.workspace.documents().len();
    let grease = GuiNewComponent {
        name: "Grease".into(),
        structure: BOM_PURCHASED,
        source: GuiComponentSource::Virtual,
    };
    accept(&mut desktop, grease);
    let placed = components(&mut desktop);
    assert_eq!(
        (&placed[0]["name"], &placed[0]["virtual"]),
        (&json!("Grease:1"), &json!(true))
    );
    assert_eq!(desktop.workspace.documents().len(), documents);
    assert_eq!(front(&desktop), "Top");
}

#[test]
fn the_command_needs_an_assembly_in_front() {
    let _lease = lock_gui_runtime();
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let args = json!({"type": "part", "name": "Box"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    let refused = desktop.start_command(COMMAND).unwrap_err();
    assert!(refused.contains("expected an open assembly"), "{refused}");
}

#[test]
fn each_placement_is_a_rotation_onto_the_plane() {
    for normal in [
        [1., 0., 0.],
        [0., 1., 0.],
        [0., 0., 1.],
        [0., 0., -1.],
        [0.6, 0., 0.8],
    ] {
        let cells = placement_on([[1., 2., 3.], normal]).cells;
        let column = |at: usize| [cells[at], cells[4 + at], cells[8 + at]];
        assert_eq!((column(2), column(3)), (normal, [1., 2., 3.]));
        let turned = Vec3::cross(column(0), column(1));
        let error = Vec3::sub(turned, normal).map(f64::abs);
        assert!(
            error.iter().all(|it| *it <= 4.0 * f64::EPSILON),
            "{cells:?}"
        );
    }
}
