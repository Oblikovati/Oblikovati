// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a component and its Properties window show the values of the assembly (#4433).

use super::*;
use crate::runtime::component_properties::{mass_text, offset_texts};
use oblikovati_api::{
    types::{BOM_DEFAULT, BOM_REFERENCE, Matrix, SUB_TYPE_SHEET_METAL_PART},
    wire::*,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    GuiBrowserChoice, GuiBrowserKind, GuiBrowserOccurrence, GuiComponentProperties,
    GuiOccurrencePath, GuiPropertyTab, GuiShellAction,
};
use serde_json::json;

type Desktop = DesktopRuntime<MemoryDocumentFiles>;

const IDENTITY: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

fn show(desktop: &mut Desktop) {
    desktop.sync_display_from_workspace().unwrap();
    desktop.refresh_document_projection();
}

/// An assembly with the purchased virtual component Grease.
fn with_grease() -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let args = json!({"type": "assembly", "name": "Top"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    let args = json!({"name": "Grease:1", "partNumber": "GR-1", "structure": "purchased"});
    call_wire(&mut desktop, METHOD_ASSEMBLY_ADD_VIRTUAL, args);
    show(&mut desktop);
    desktop
}

/// The same assembly with a component that has a file.
fn with_box(sub_type: &str) -> Desktop {
    let mut desktop = Desktop::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let args = json!({"type": "part", "name": "Box", "subType": sub_type});
    let part = call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    let args = json!({"document": part["id"], "set": "Design Tracking Properties",
        "name": "Part Number", "value": {"type": "string", "value": "BX-7", "unit": ""}});
    call_wire(&mut desktop, METHOD_DOCUMENTS_SET_PROPERTY, args);
    let args = json!({"type": "assembly", "name": "Top"});
    call_wire(&mut desktop, METHOD_DOCUMENTS_CREATE, args);
    let args = json!({"document": part["id"], "name": "Box:1", "transform": IDENTITY});
    call_wire(&mut desktop, METHOD_ASSEMBLY_PLACE, args);
    show(&mut desktop);
    desktop
}

fn rows(desktop: &Desktop) -> Vec<GuiBrowserOccurrence> {
    desktop.build_frame_commands().browser.unwrap().occurrences
}

fn choose(desktop: &mut Desktop, choice: impl FnOnce(GuiOccurrencePath) -> GuiBrowserChoice) {
    let choice = choice(rows(desktop)[0].path.clone());
    let document = desktop.workspace.active_document_id().unwrap().raw();
    desktop.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    show(desktop);
}

fn shown(desktop: &Desktop) -> GuiComponentProperties {
    let commands = desktop.build_frame_commands();
    let shown = commands.component_properties;
    shown.unwrap_or_else(|| panic!("no window: {}", desktop.status_message()))
}

#[test]
fn a_reference_component_keeps_its_default_structure() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_grease();
    let structures = |desktop: &Desktop| {
        let row = rows(desktop).remove(0);
        [row.bom_default, row.bom_override]
    };
    assert_eq!(structures(&desktop), ["purchased", ""]);
    for (structure, own) in [(BOM_REFERENCE, "reference"), (BOM_DEFAULT, "")] {
        choose(&mut desktop, |path| {
            GuiBrowserChoice::SetOccurrenceStructure { path, structure }
        });
        assert_eq!(structures(&desktop), ["purchased", own]);
    }
}

#[test]
fn a_virtual_component_has_a_part_number_and_no_mass() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_grease();
    choose(&mut desktop, GuiBrowserChoice::OccurrenceProperties);
    let grease = shown(&desktop);
    assert_eq!(
        (grease.name.as_str(), grease.structure.as_str()),
        ("Grease:1", "Default (Purchased)")
    );
    let number = (GuiPropertyTab::Project, "Part Number".into(), "GR-1".into());
    assert_eq!(grease.rows, [number]);
    let mass = grease.mass.unwrap();
    assert_eq!(mass.values.mass, "0.000 g");
    assert_eq!(mass.values.center, ["N/A"; 3]);
    assert_eq!(mass.moments, ["N/A"; 3]);
}

#[test]
fn the_window_follows_a_change_and_closes_with_its_component() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_grease();
    choose(&mut desktop, GuiBrowserChoice::OccurrenceProperties);
    choose(&mut desktop, |path| {
        GuiBrowserChoice::SetOccurrenceSuppressed {
            path,
            suppressed: true,
        }
    });
    desktop.handle_shell_action(&oblikovati_gui::GuiShellAction::AnswerSuppression(true));
    show(&mut desktop);
    assert!(shown(&desktop).suppressed, "{}", desktop.status_message);
    for _ in 0..2 {
        desktop.start_command("Edit.Undo").unwrap();
    }
    show(&mut desktop);
    assert!(
        desktop
            .build_frame_commands()
            .component_properties
            .is_none()
    );
}

#[test]
fn a_component_with_a_file_shows_the_properties_of_its_document() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_box("");
    choose(&mut desktop, GuiBrowserChoice::OccurrenceProperties);
    let shown = shown(&desktop);
    let number = (GuiPropertyTab::Project, "Part Number".into(), "BX-7".into());
    assert_eq!((shown.is_virtual, &shown.rows), (false, &vec![number]));
    assert_eq!(shown.mass.unwrap().values.mass, "0.000 g");
}

#[test]
fn open_shows_the_document_of_the_component_by_itself() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_box("");
    choose(&mut desktop, GuiBrowserChoice::OpenOccurrence);
    let front = desktop.workspace.active_document().unwrap();
    assert_eq!(
        (front.display_name(), front.kind()),
        ("Box", DocumentKind::Part)
    );
    assert_eq!(desktop.workspace.in_place_depth(), 0);
}

#[test]
fn an_edited_sheet_metal_component_stays_below_its_assembly_in_the_browser() {
    let _lease = lock_gui_runtime();
    let mut desktop = with_box(&SUB_TYPE_SHEET_METAL_PART.0);
    choose(&mut desktop, GuiBrowserChoice::EditOccurrence);
    let browser = desktop.build_frame_commands().browser.unwrap();
    assert_eq!(browser.kind, GuiBrowserKind::SheetMetal);
    let documents = desktop.build_frame_commands().documents;
    let sheet_metal = documents.iter().find(|it| it.active).unwrap();
    assert_eq!(sheet_metal.sub_type, SUB_TYPE_SHEET_METAL_PART.0);
    let [level] = &browser.edited_in[..] else {
        panic!("expected one assembly, got {:?}", browser.edited_in);
    };
    assert_eq!(
        (level.assembly.as_str(), &level.components[level.edited][..]),
        ("Top", "Box:1")
    );
    desktop.start_command("Assembly.Return").unwrap();
    show(&mut desktop);
    let browser = desktop.build_frame_commands().browser.unwrap();
    assert!(browser.edited_in.is_empty());
}

#[test]
fn the_offsets_are_millimeters_and_degrees() {
    // A quarter turn about Z at (1, 2, 3) centimeters.
    let cells = [
        0., -1., 0., 1., 1., 0., 0., 2., 0., 0., 1., 3., 0., 0., 0., 1.,
    ];
    let placement = Matrix { cells };
    let expected = [
        "10.000 mm",
        "20.000 mm",
        "30.000 mm",
        "0.000 deg",
        "0.000 deg",
        "90.000 deg",
    ];
    assert_eq!(offset_texts(&placement), expected);
}

#[test]
fn a_body_has_a_center_and_moments() {
    let mass = MassPropertiesResult {
        mass_g: 2.0,
        centroid_x_mm: 1.5,
        ..Default::default()
    };
    let text = mass_text(&mass, "Steel".into());
    assert_eq!(text.material, "Steel");
    assert_eq!(text.values.center, ["1.500 mm", "0.000 mm", "0.000 mm"]);
    assert_eq!(text.moments, ["0.000 g mm^2"; 3]);
}
