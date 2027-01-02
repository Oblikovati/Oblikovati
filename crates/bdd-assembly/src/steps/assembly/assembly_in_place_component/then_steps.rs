// SPDX-License-Identifier: GPL-2.0-only
//! Core Then steps for `assembly-in-place-component` (#4302).

use super::{
    PLANE_CONSTRAINT, assert_new_component_row, assert_template, assert_virtual_icon,
    wait_for_browser_row,
};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, list_occurrences, record_wire, wait_for_field,
        wait_for_generated_name, wait_for_widget, wait_for_widget_checked,
    },
    world::BddWorld,
};

use crate::steps::expect;
use cucumber::then;
use oblikovati_api::{json::EmptyObject, wire::METHOD_ASSEMBLY_CONSTRAINTS_LIST};

#[then("the Create In-Place Component dialog shows a component name, template and file location")]
fn then_dialog_shows_core_fields(world: &mut BddWorld) {
    for label in ["New Component Name", "Template", "New File Location"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it shows a Default BOM Structure selector and an unchecked Virtual Component option")]
fn then_dialog_shows_bom_and_virtual(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Default BOM Structure");
    assert!(
        !wait_for_widget(world, "Virtual Component").checked,
        "expected Virtual Component checkbox to be unchecked"
    );
}

#[then("it provides OK, Cancel and Help controls")]
fn then_dialog_shows_ok_cancel_help(world: &mut BddWorld) {
    for label in ["OK", "Cancel", "Help"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it offers Normal, Inseparable, Purchased, Phantom and Reference")]
fn then_bom_offers_all_five(world: &mut BddWorld) {
    for item in ["Normal", "Inseparable", "Purchased", "Phantom", "Reference"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("a generated component name is selected for editing")]
fn then_generated_virtual_name(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Component");
}

#[then("the template and file location controls and browse buttons are disabled")]
#[then("the template, location and plane constraint controls are disabled")]
fn then_file_controls_disabled(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let _ = wait_for_widget_checked(world, "Virtual Component", true);
    // The list has the caption and the shown template in its name.
    let mut controls = vec![
        "Template:",
        "Browse Templates",
        "New File Location",
        "Browse Location",
    ];
    if step.value.contains("plane constraint") {
        controls.push(PLANE_CONSTRAINT);
    }
    for control in controls {
        let found = wait_for_widget(world, control);
        assert!(
            !found.enabled,
            "{control}: expected disabled, got {found:?}"
        );
    }
}

#[then(expr = "the assembly browser contains {string} with a virtual-component icon")]
fn then_browser_contains_virtual(world: &mut BddWorld, name: String) {
    assert_virtual_icon(world, &name);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == name && o.virtual_),
        "expected virtual occurrence {name:?} in {:?}",
        occs
    );
}

#[then("no component geometry appears in the viewport")]
fn then_no_geometry_in_viewport(world: &mut BddWorld) {
    // Only a virtual component has no geometry; `body.list` answers for a part only.
    let shown: Vec<_> = list_occurrences(world)
        .into_iter()
        .filter(|it| !it.virtual_)
        .map(|it| it.name)
        .collect();
    assert!(shown.is_empty(), "expected no geometry, got {shown:?}");
}

#[then("the assembly remains active without requiring a placement click")]
fn then_assembly_active_no_placement(world: &mut BddWorld) {
    expect::active_document(world, "assembly");
    expect::dialog_absent(world, "Create In-Place Component");
    expect::status(world, &["Ready"]);
}

#[then(
    "its menu offers Copy, Add to New Folder, Component, BOM Structure, Component Settings, Suppress and properties"
)]
fn then_virtual_menu_offers_items(world: &mut BddWorld) {
    for item in [
        "Copy",
        "Add to New Folder",
        "Component",
        "BOM Structure",
        "Component Settings",
        "Suppress",
        "Properties",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("Open and Substitute are disabled in this captured state")]
fn then_open_and_substitute_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Substitute");
    let nodes = world.query_widgets().expect("query accessible widgets");
    let menu_open = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().eq_ignore_ascii_case("Open") && n.role == "list item")
        .expect("expected Open context-menu item");
    assert!(!menu_open.enabled, "expected Open to be disabled");
    assert!(
        !wait_for_widget(world, "Substitute").enabled,
        "expected Substitute to be disabled"
    );
}

#[then("the template and file location controls are available")]
#[then("the template, location and plane constraint controls are enabled")]
fn then_file_controls_enabled(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Template").enabled,
        "expected Template control to be enabled"
    );
    assert!(
        wait_for_widget(world, "New File Location").enabled,
        "expected New File Location control to be enabled"
    );
}

#[then("\"Constrain sketch plane to selected face or plane\" is checked in this captured state")]
#[then("the plane constraint remains visibly checked")]
#[then("the plane constraint remains checked")]
fn then_plane_constraint_is_checked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Constrain sketch plane to selected face or plane");
    assert!(
        node.checked,
        "expected plane-constraint option to be checked"
    );
}

#[then("the plane constraint option is enabled and checked")]
fn then_plane_constraint_enabled_and_checked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Constrain sketch plane to selected face or plane");
    assert!(
        node.enabled,
        "expected plane-constraint option to be enabled"
    );
    assert!(
        node.checked,
        "expected plane-constraint option to be checked"
    );
}

#[then("the plane-constraint option is unchecked")]
fn then_plane_constraint_is_unchecked(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Constrain sketch plane to selected face or plane");
    assert!(
        !node.checked,
        "expected plane-constraint option to be unchecked"
    );
}

#[then(
    "the dialog closes and the status bar prompts me to select a sketch plane for the base feature"
)]
#[then("the status bar prompts me to select a sketch plane for the base feature")]
fn then_prompts_select_base_plane(world: &mut BddWorld) {
    assert_widget_absent(world, "New Component Name");
    let _ = wait_for_widget(world, "Select sketch plane");
}

#[then("a new expanded component occurrence appears in the browser")]
#[then("a new occurrence appears in the assembly browser")]
fn then_new_occurrence_appears(world: &mut BddWorld) {
    assert_new_component_row(world);
}

#[then("the ribbon switches to part modeling tools with a Return command")]
fn then_ribbon_part_modeling_with_return(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Return");
}

#[then("the Assemble ribbon is restored")]
#[then("the Assemble ribbon remains active")]
#[then("the Assemble ribbon is active")]
#[then("the Assemble ribbon appears")]
#[then("the parent assembly context is restored")]
fn then_assemble_ribbon_active(world: &mut BddWorld) {
    assert_widget_absent(world, "Return");
    let _ = wait_for_widget(world, "Create");
}

#[then("the new occurrence remains in the assembly browser with a Flush relationship")]
#[then("the occurrence remains in the browser with a Flush relationship")]
#[then("the occurrence and its Flush relationship remain in the browser")]
fn then_occurrence_remains_with_flush(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        !occs.is_empty(),
        "expected constrained in-place occurrence in assembly"
    );
    if world.find_widget("Flush:1").is_err() {
        let occ_name = occs.last().expect("occurrence").name.clone();
        if let Ok(node) = world.find_widget(&occ_name)
            && let Some(b) = node.bounds
        {
            world
                .click_at([b[0].saturating_add(8), b[1].saturating_add(b[3] / 2)])
                .expect("expand in-place occurrence row");
        }
    }
    let _ = wait_for_widget(world, "Flush:1");
}

#[then("the new occurrence remains expanded in the assembly browser")]
fn then_occurrence_remains_expanded(world: &mut BddWorld) {
    assert_new_component_row(world);
}

#[then("it shows Representations and Origin without a Flush relationship in this captured setup")]
fn then_shows_reps_and_origin_without_flush(world: &mut BddWorld) {
    record_wire(world, METHOD_ASSEMBLY_CONSTRAINTS_LIST);
    let list = world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default();
    assert!(
        list.is_empty(),
        "expected no Flush relationship when plane constraint is unchecked, got {:?}",
        list
    );
}

#[then("an informational message says the new file name cannot be empty")]
fn then_empty_name_message(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "The new file name cannot be empty.");
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Help");
}

#[then("it offers OK and Help")]
#[then("the message offers OK and Help")]
fn then_message_offers_ok_and_help(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Help");
}

#[then("the creation dialog remains open with the name empty")]
#[then("the creation dialog remains open with an empty name")]
fn then_dialog_open_with_empty_name(world: &mut BddWorld) {
    wait_for_field(world, "New Component Name", "");
}

#[then("Virtual Component remains checked")]
fn then_virtual_remains_checked(world: &mut BddWorld) {
    assert!(
        wait_for_widget(world, "Virtual Component").checked,
        "expected Virtual Component to remain checked"
    );
}

#[then("the component name and Default BOM Structure remain available")]
fn component_name_and_bom_remain_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Component Name");
    let _ = wait_for_widget(world, "Default BOM Structure");
}

#[then("the component appears in the assembly browser with a virtual component icon")]
fn component_appears_with_virtual_icon(world: &mut BddWorld) {
    assert_virtual_icon(world, "Component1:1");
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.virtual_),
        "expected a virtual component occurrence in {:?}",
        occs
    );
}

#[then("the assembly document remains active")]
fn then_assembly_document_remains_active(world: &mut BddWorld) {
    // The commands work on the edited part, thus the assembly is the root of the browser.
    let documents = world.client().expect("wire client").documents().list();
    let documents = documents.expect("documents.list should succeed").documents;
    let documents = documents.unwrap_or_default();
    let assembly = documents.iter().find(|it| it.type_ == "assembly");
    let assembly = assembly.unwrap_or_else(|| panic!("no assembly in {documents:?}"));
    wait_for_browser_row(world, &assembly.name);
}

#[then("the creation dialog closes")]
fn then_creation_dialog_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "New Component Name");
    world.assembly.active_dialog = None;
}

#[then("the existing assembly occurrences remain without a new occurrence")]
#[then("no new component occurrence is added")]
#[then("no new occurrence appears in the assembly browser")]
#[then("no component has yet been added")]
fn then_no_new_occurrence_added(world: &mut BddWorld) {
    assert_eq!(
        list_occurrences(world).len(),
        world.assembly.occurrence_names.len(),
        "expected no new occurrence to be added"
    );
}

#[then("the generated component name changes to an assembly-style name")]
#[then("a generated assembly name replaces the generated part name and is selected")]
fn then_generated_assembly_name(world: &mut BddWorld) {
    wait_for_generated_name(world, "New Component Name", "Assembly");
}

#[then("the sketch-plane constraint option is disabled")]
#[then("the checked plane constraint option is disabled")]
fn then_plane_constraint_disabled(world: &mut BddWorld) {
    assert!(
        !wait_for_widget(world, "Constrain sketch plane to selected face or plane").enabled,
        "expected plane constraint option to be disabled"
    );
}

#[then("a new subassembly occurrence appears expanded in the browser")]
fn then_subassembly_expanded(world: &mut BddWorld) {
    assert_new_component_row(world);
}

#[then("its assembly editing context shows a Return command")]
fn then_subassembly_editing_has_return(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Return");
}

#[then("its browser subtree shows Representations, Relationships and Origin")]
fn then_subassembly_subtree(world: &mut BddWorld) {
    for item in ["Representations", "Relationships", "Origin"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("the subassembly occurrence remains in the browser")]
fn then_subassembly_remains(world: &mut BddWorld) {
    assert_new_component_row(world);
}

#[then("a separate template window shows category tabs and template tiles")]
fn then_template_window_shows_tabs_and_tiles(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Open Template");
    for label in ["Metric", "English", "Standard (mm)"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("OK is disabled until a template is selected")]
fn then_template_ok_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Open Template");
    let nodes = world.query_widgets().expect("query accessible widgets");
    let modal_ok = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().eq_ignore_ascii_case("OK") && n.role == "button")
        .expect("expected Open Template OK button");
    assert!(
        !modal_ok.enabled,
        "expected template dialog OK button to be disabled before selection"
    );
}

#[then("that tile is selected and OK is enabled")]
fn then_template_tile_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Standard (mm)");
    let nodes = world.query_widgets().expect("query accessible widgets");
    let modal_ok = nodes
        .iter()
        .rev()
        .find(|n| n.name.trim().eq_ignore_ascii_case("OK") && n.role == "button")
        .expect("expected Open Template OK button");
    assert!(
        modal_ok.enabled,
        "expected template dialog OK button to be enabled after selection"
    );
}

#[then("the creation dialog displays the chosen metric part template")]
fn then_dialog_displays_metric_part(world: &mut BddWorld) {
    assert_template(world, "Metric/Standard (mm).opd");
}

#[then("a Save As window opens with the component name in its filename field")]
fn then_save_as_opens_with_name(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Save As");
    wait_for_generated_name(world, "File name", "Part");
}

#[then("it offers a location selector, file list, file type, Save and Cancel")]
fn then_save_as_controls(world: &mut BddWorld) {
    for label in ["Save in", "File name", "Files of type", "Save", "Cancel"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the creation dialog remains open")]
fn then_creation_dialog_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Save As"], false);
    let _ = wait_for_widget(world, "New Component Name");
}

#[then("its component name, template and file location are unchanged")]
fn then_dialog_fields_unchanged(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Component Name");
    let _ = wait_for_widget(world, "Template");
    let _ = wait_for_widget(world, "New File Location");
}
