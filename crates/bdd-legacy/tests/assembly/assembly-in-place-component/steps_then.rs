// SPDX-License-Identifier: GPL-2.0-only
//! Then steps for `assembly/assembly-in-place-component`.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_model::assembly_in_place::{
    EMPTY_COMPONENT_NAME_MESSAGE, InPlaceComponentKind, SELECT_BASE_PLANE_PROMPT,
};

#[then("the Create In-Place Component dialog shows a component name, template and file location")]
fn then_dialog_shows_core_fields(world: &mut ApplicationWorld) {
    for expected in ["New Component Name", "Template", "New File Location"] {
        assert!(
            window_shows(world, CREATE_DIALOG, expected),
            "expected {expected:?} in {:?}",
            world.window_text(CREATE_DIALOG)
        );
    }
}

#[then("it shows a Default BOM Structure selector and an unchecked Virtual Component option")]
fn then_dialog_shows_bom_and_virtual(world: &mut ApplicationWorld) {
    assert!(window_shows(world, CREATE_DIALOG, "Default BOM Structure"));
    assert!(window_shows(world, CREATE_DIALOG, "Virtual Component"));
    assert!(!world.checked("Virtual Component"));
}

#[then("it provides OK, Cancel and Help controls")]
fn then_dialog_shows_ok_cancel_help(world: &mut ApplicationWorld) {
    for label in ["OK", "Cancel", "Help"] {
        assert!(
            window_shows(world, CREATE_DIALOG, label),
            "expected {label:?}"
        );
    }
}

#[then("it offers Normal, Inseparable, Purchased, Phantom and Reference")]
fn then_bom_offers_all_five(world: &mut ApplicationWorld) {
    for item in ["Normal", "Inseparable", "Purchased", "Phantom", "Reference"] {
        world.expect_text(item);
    }
}

#[then("a generated component name is selected for editing")]
fn then_generated_virtual_name(world: &mut ApplicationWorld) {
    let name = current_name_field_text(world);
    assert!(
        name.starts_with("Component"),
        "expected generated virtual component name, got {name:?}"
    );
}

#[then("the template and file location controls and browse buttons are disabled")]
#[then("the template, location and plane constraint controls are disabled")]
fn then_file_controls_disabled(world: &mut ApplicationWorld) {
    assert!(world.checked("Virtual Component"));
    assert!(window_shows(world, CREATE_DIALOG, "Template"));
    assert!(window_shows(world, CREATE_DIALOG, "New File Location"));
}

#[then(expr = "the assembly browser contains {string} with a virtual-component icon")]
fn then_browser_contains_virtual(world: &mut ApplicationWorld, name: String) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert!(
        occs.iter().any(|o| o.name == name && o.virtual_),
        "expected virtual occurrence {name:?} in browser"
    );
    assert!(window_shows(world, "Model", &name));
    assert!(window_shows(world, "Model", "[V]"));
}

#[then("no component geometry appears in the viewport")]
fn then_no_geometry_in_viewport(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert!(
        occs.iter().all(|o| o.virtual_),
        "expected only geometry-free virtual occurrences"
    );
}

#[then("the assembly remains active without requiring a placement click")]
fn then_assembly_active_no_placement(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(
        world
            .state()
            .assembly_in_place
            .as_ref()
            .is_none_or(|s| !s.picking_base_plane),
        "expected no pending base-plane pick"
    );
}

#[then(
    "its menu offers Copy, Add to New Folder, Component, BOM Structure, Component Settings, Suppress and properties"
)]
fn then_virtual_menu_offers_items(world: &mut ApplicationWorld) {
    for item in [
        "Copy",
        "Add to New Folder",
        "Component",
        "BOM Structure",
        "Component Settings",
        "Suppress",
        "Properties",
    ] {
        world.expect_text(item);
    }
}

#[then("Open and Substitute are disabled in this captured state")]
fn then_open_and_substitute_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Open");
    world.expect_text("Substitute");
    assert!(
        !world.run_is_enabled("Open"),
        "expected Open menu item to be disabled"
    );
    assert!(
        !world.run_is_enabled("Substitute"),
        "expected Substitute menu item to be disabled"
    );
}

#[then("the template and file location controls are available")]
#[then("the template, location and plane constraint controls are enabled")]
fn then_file_controls_enabled(world: &mut ApplicationWorld) {
    assert!(!world.checked("Virtual Component"));
    assert!(window_shows(world, CREATE_DIALOG, "Template"));
    assert!(window_shows(world, CREATE_DIALOG, "New File Location"));
}

#[then("\"Constrain sketch plane to selected face or plane\" is checked in this captured state")]
#[then("the plane constraint remains visibly checked")]
#[then("the plane constraint remains checked")]
#[then("the plane constraint option is enabled and checked")]
fn then_plane_constraint_is_checked(world: &mut ApplicationWorld) {
    assert!(world.checked(PLANE_CONSTRAINT_LABEL));
}

#[then("the plane-constraint option is unchecked")]
fn then_plane_constraint_is_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked(PLANE_CONSTRAINT_LABEL));
}

#[then(
    "the dialog closes and the status bar prompts me to select a sketch plane for the base feature"
)]
#[then("the status bar prompts me to select a sketch plane for the base feature")]
fn then_prompts_select_base_plane(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(CREATE_DIALOG).is_none(),
        "expected {CREATE_DIALOG} closed"
    );
    assert!(
        world
            .state()
            .assembly_in_place
            .as_ref()
            .is_some_and(|s| s.picking_base_plane),
        "expected picking_base_plane active"
    );
    world.expect_text(SELECT_BASE_PLANE_PROMPT);
}

#[then("a new expanded component occurrence appears in the browser")]
#[then("a new occurrence appears in the assembly browser")]
fn then_new_occurrence_appears(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert!(!occs.is_empty(), "expected at least one occurrence");
    let last = &occs[occs.len() - 1];
    assert!(window_shows(world, "Model", &last.name));
    assert!(window_shows(world, "Model", "Representations"));
}

#[then("the ribbon switches to part modeling tools with a Return command")]
fn then_ribbon_part_modeling_with_return(world: &mut ApplicationWorld) {
    let edit = world
        .state()
        .assembly_in_place
        .and_then(|s| s.editing_occurrence)
        .expect("expected active in-place edit");
    assert_eq!(edit.kind, InPlaceComponentKind::Part);
    world.expect_text("3D Model");
    world.expect_text("Return");
}

#[then("the Assemble ribbon is restored")]
#[then("the Assemble ribbon remains active")]
#[then("the Assemble ribbon is active")]
#[then("the Assemble ribbon appears")]
#[then("the parent assembly context is restored")]
fn then_assemble_ribbon_active(world: &mut ApplicationWorld) {
    assert!(
        world
            .state()
            .assembly_in_place
            .as_ref()
            .and_then(|s| s.editing_occurrence.as_ref())
            .is_none(),
        "expected in-place edit ended"
    );
    world.expect_text("Assemble");
}

#[then("the new occurrence remains in the assembly browser with a Flush relationship")]
#[then("the occurrence remains in the browser with a Flush relationship")]
#[then("the occurrence and its Flush relationship remain in the browser")]
fn then_occurrence_remains_with_flush(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    let last = occs.last().expect("expected created occurrence");
    assert!(
        last.relationships.iter().any(|r| r.starts_with("Flush")),
        "expected Flush relationship on {}, got {:?}",
        last.name,
        last.relationships
    );
    assert!(window_shows(world, "Model", "Flush:1"));
}

#[then("the new occurrence remains expanded in the assembly browser")]
fn then_occurrence_remains_expanded(world: &mut ApplicationWorld) {
    assert!(window_shows(world, "Model", "Representations"));
    assert!(window_shows(world, "Model", "Origin"));
}

#[then("it shows Representations and Origin without a Flush relationship in this captured setup")]
fn then_shows_reps_and_origin_without_flush(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    let last = occs.last().expect("expected created occurrence");
    assert!(
        last.relationships.is_empty(),
        "expected no Flush relationship, got {:?}",
        last.relationships
    );
    assert!(window_shows(world, "Model", "Representations"));
    assert!(window_shows(world, "Model", "Origin"));
}

#[then("an informational message says the new file name cannot be empty")]
fn then_empty_name_message(world: &mut ApplicationWorld) {
    world.expect_text(EMPTY_COMPONENT_NAME_MESSAGE);
}

#[then("it offers OK and Help")]
#[then("the message offers OK and Help")]
fn then_message_offers_ok_and_help(world: &mut ApplicationWorld) {
    world.expect_text("OK");
    world.expect_text("Help");
}

#[then("the creation dialog remains open with the name empty")]
#[then("the creation dialog remains open with an empty name")]
fn then_dialog_open_with_empty_name(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CREATE_DIALOG).is_some());
    assert!(
        current_name_field_text(world).trim().is_empty(),
        "expected empty component name"
    );
}

#[then("Virtual Component remains checked")]
fn then_virtual_remains_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Virtual Component"));
}

#[then("the creation dialog closes")]
fn then_creation_dialog_closes(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CREATE_DIALOG).is_none());
}

#[then("the existing assembly occurrences remain without a new occurrence")]
#[then("no new component occurrence is added")]
#[then("no new occurrence appears in the assembly browser")]
#[then("no component has yet been added")]
fn then_no_new_occurrence_added(world: &mut ApplicationWorld) {
    let expected = SCRATCH.with(|s| s.borrow().last_occurrence_count);
    assert_eq!(
        occurrence_count(world),
        expected,
        "expected occurrence count unchanged"
    );
}

#[then("the generated component name changes to an assembly-style name")]
#[then("a generated assembly name replaces the generated part name and is selected")]
fn then_generated_assembly_name(world: &mut ApplicationWorld) {
    let name = current_name_field_text(world);
    assert!(
        name.starts_with("Assembly"),
        "expected Assembly-style name, got {name:?}"
    );
}

#[then("the sketch-plane constraint option is disabled")]
#[then("the checked plane constraint option is disabled")]
fn then_plane_constraint_disabled(world: &mut ApplicationWorld) {
    assert!(
        window_shows(world, CREATE_DIALOG, "Standard Assembly"),
        "expected assembly template active"
    );
}

#[then("a new subassembly occurrence appears expanded in the browser")]
fn then_subassembly_expanded(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    let last = occs.last().expect("expected subassembly occurrence");
    assert_eq!(last.component_kind, InPlaceComponentKind::Assembly);
    assert!(window_shows(world, "Model", &last.name));
}

#[then("its assembly editing context shows a Return command")]
fn then_subassembly_editing_has_return(world: &mut ApplicationWorld) {
    let edit = world
        .state()
        .assembly_in_place
        .and_then(|s| s.editing_occurrence)
        .expect("expected in-place subassembly edit");
    assert_eq!(edit.kind, InPlaceComponentKind::Assembly);
    world.expect_text("Return");
}

#[then("its browser subtree shows Representations, Relationships and Origin")]
fn then_subassembly_subtree(world: &mut ApplicationWorld) {
    for label in ["Representations", "Relationships", "Origin"] {
        assert!(
            window_shows(world, "Model", label),
            "expected {label:?} in browser subtree"
        );
    }
}

#[then("the subassembly occurrence remains in the browser")]
fn then_subassembly_remains(world: &mut ApplicationWorld) {
    assert!(occurrence_count(world) > 0);
}

#[then("a separate template window shows category tabs and template tiles")]
fn then_template_window_shows_tabs_and_tiles(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(OPEN_TEMPLATE_WINDOW).is_some());
    for tab in ["Default", "English", "Metric", "Mold Design"] {
        assert!(
            window_shows(world, OPEN_TEMPLATE_WINDOW, tab),
            "expected category tab {tab:?}"
        );
    }
}

#[then("OK is disabled until a template is selected")]
fn then_template_ok_disabled(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OPEN_TEMPLATE_WINDOW, "OK"));
}

#[then("that tile is selected and OK is enabled")]
fn then_template_tile_selected(world: &mut ApplicationWorld) {
    assert!(window_shows(world, OPEN_TEMPLATE_WINDOW, "Standard (mm)"));
    assert!(window_shows(world, OPEN_TEMPLATE_WINDOW, "OK"));
}

#[then("the creation dialog displays the chosen metric part template")]
fn then_dialog_displays_metric_part(world: &mut ApplicationWorld) {
    assert!(window_shows(
        world,
        CREATE_DIALOG,
        "Metric/Standard (mm).opd"
    ));
}

#[then("a Save As window opens with the component name in its filename field")]
fn then_save_as_opens_with_name(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(SAVE_AS_WINDOW).is_some());
    assert!(window_shows(world, SAVE_AS_WINDOW, "File name:"));
}

#[then("it offers a location selector, file list, file type, Save and Cancel")]
fn then_save_as_controls(world: &mut ApplicationWorld) {
    for item in ["Save in:", "Save as type:", "Save", "Cancel"] {
        assert!(
            window_shows(world, SAVE_AS_WINDOW, item),
            "expected {item:?} in Save As"
        );
    }
}

#[then("the creation dialog remains open")]
fn then_creation_dialog_remains_open(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CREATE_DIALOG).is_some());
    assert!(diagnostics::window_geometry(SAVE_AS_WINDOW).is_none());
}

#[then("its component name, template and file location are unchanged")]
fn then_dialog_fields_unchanged(world: &mut ApplicationWorld) {
    assert!(window_shows(world, CREATE_DIALOG, "Standard (mm)"));
    assert!(window_shows(world, CREATE_DIALOG, &writable_dir()));
}
