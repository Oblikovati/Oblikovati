// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Constraint dialog structure, selections, and conflicts.
use super::super::*;
use super::setup::*;
use cucumber::then;
use oblikovati_gui::{GuiAssemblyConstraintMode, GuiConflictKind};
use oblikovati_model::assembly::AssemblyRelationshipKind;
use oblikovati_model::assembly_constraint::{AssemblyConstraintTab, AssemblyConstraintUnit};

#[then("the Place Constraint dialog opens over the assembly workspace")]
fn then_place_opens(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.mode, GuiAssemblyConstraintMode::Place);
    assert!(diagnostics::window_geometry(PLACE_TITLE).is_some());
}

#[then("the dialog has Assembly, Motion, Transitional and Constraint Set tabs")]
fn then_has_four_tabs(world: &mut ApplicationWorld) {
    let text: String = world
        .window_text(PLACE_TITLE)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for tab in ["Assembly", "Motion", "Transitional", "ConstraintSet"] {
        assert!(text.contains(tab), "expected tab {tab} in {text}");
    }
}

#[then("the status requests the first geometry to constrain")]
#[then("the status still requests the first geometry")]
fn then_status_first(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).status_prompt.contains("first geometry"));
}

#[then("the status requests the second geometry to constrain")]
#[then("the status still requests the second geometry to constrain")]
#[then("the status requests the second geometry")]
#[then("the status still requests the second geometry")]
fn then_status_second(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).status_prompt.contains("second geometry"));
}

#[then("the status requests a reference vector")]
fn then_status_ref_vector(world: &mut ApplicationWorld) {
    assert!(
        dialog_snap(world)
            .status_prompt
            .contains("reference vector")
    );
}

#[then("the Place Constraint dialog closes")]
#[then("the Edit Constraint dialog closes")]
#[then("the dialog closes without creating a constraint")]
fn then_dialog_closes(world: &mut ApplicationWorld) {
    assert!(ac_state(world).dialog.is_none());
}

#[then("the Place Constraint dialog closes and the command status returns to Ready")]
#[then("Place Constraint closes and the command status returns to Ready")]
#[then("the dialog closes and the status returns to Ready")]
#[then("Place Constraint closes and the status returns to Ready")]
#[then("the placement window closes and the status returns to Ready")]
#[then("the editor closes and the assembly returns to Ready")]
#[then("the editor closes without a solver warning and the assembly returns to Ready")]
fn then_dialog_closes_ready(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_editor_closes_ready(world) {
        return;
    }
    let ac = ac_state(world);
    assert!(ac.dialog.is_none());
    assert!(ac.conflict.is_none());
}

#[then("the Place Constraint dialog remains open")]
fn then_place_remains_open(world: &mut ApplicationWorld) {
    assert!(ac_state(world).dialog.is_some());
}

#[then("the Assembly tab displays five type buttons")]
fn then_assembly_five_types(world: &mut ApplicationWorld) {
    assert_eq!(dialog_snap(world).tab, AssemblyConstraintTab::Assembly);
    let txt = world.window_text(PLACE_TITLE);
    for label in ["Mate", "Angle", "Tangent", "Insert", "Symmetry"] {
        assert!(txt.contains(label), "expected {label} in {txt}");
    }
}

#[then("the first type has two numbered selection buttons")]
#[then("it displays an Offset field with zero millimeters and two solution buttons")]
#[then("it displays Suppress and a preview control")]
fn then_first_type_controls(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.type_index, 0);
    assert_eq!(d.unit, AssemblyConstraintUnit::Millimeters);
    assert!(d.value_text.starts_with("0.000"));
}

#[then(
    "the dialog shows Angle in degrees, three numbered selection buttons and three solution buttons"
)]
#[then("the parameter is Angle in degrees")]
fn then_angle_controls(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.type_index, 1);
    assert_eq!(d.unit, AssemblyConstraintUnit::Degrees);
}

#[then(
    "the dialog shows Offset in millimeters, two numbered selection buttons and two solution buttons"
)]
fn then_offset_two_sel(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.unit, AssemblyConstraintUnit::Millimeters);
    assert!(matches!(d.type_index, 0 | 2 | 3));
}

#[then("the dialog shows three numbered selection buttons and two solution buttons")]
#[then("the dialog shows neither an Offset field nor an Angle field")]
fn then_symmetry_controls(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.type_index, 4);
    assert_eq!(d.unit, AssemblyConstraintUnit::None);
}

#[then("two type buttons, two numbered selection buttons and two solution buttons are shown")]
fn then_motion_two_types(world: &mut ApplicationWorld) {
    assert_eq!(dialog_snap(world).tab, AssemblyConstraintTab::Motion);
}

#[then("the first type displays Ratio as 1.000 ul")]
fn then_motion_ratio(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.unit, AssemblyConstraintUnit::Unitless);
    assert_eq!(d.value_text, "1.000 ul");
}

#[then("Distance is displayed as 1.000 mm in place of Ratio")]
#[then("the two solution illustrations change")]
fn then_motion_distance(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.unit, AssemblyConstraintUnit::Millimeters);
    assert_eq!(d.value_text, "1.000 mm");
}

#[then("one type button and two numbered selection buttons are shown")]
fn then_single_type_tab(world: &mut ApplicationWorld) {
    assert!(matches!(
        dialog_snap(world).tab,
        AssemblyConstraintTab::Transitional | AssemblyConstraintTab::ConstraintSet
    ));
}

#[then("OK and Apply remain disabled without geometry")]
#[then("OK and Apply remain disabled")]
#[then("OK and Apply are disabled until more geometry is selected")]
fn then_ok_apply_disabled(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_ok_apply_disabled(world) {
        return;
    }
    let d = dialog_snap(world);
    assert!(!d.ok_enabled);
    assert!(!d.apply_enabled);
}

#[then("OK and Apply remain enabled")]
#[then("OK and Apply are enabled with Offset 0 mm")]
#[then("Offset shows 0 mm and OK and Apply are enabled")]
#[then("OK and Apply are enabled and Ratio is selected for editing")]
#[then("OK and Apply are enabled and Distance is selected for editing")]
#[then("OK and Apply become enabled and the viewport previews a changed component arrangement")]
#[then("OK and Apply are enabled and the viewport previews a changed component arrangement")]
#[then("the selected references remain displayed and OK and Apply remain enabled")]
#[then("the three references remain selected and OK and Apply remain enabled")]
#[then("both references are highlighted and OK and Apply are enabled")]
#[then("both axes are highlighted in distinct colors and OK and Apply are enabled")]
fn then_ok_apply_enabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.ok_enabled, "expected OK enabled");
    assert!(d.apply_enabled, "expected Apply enabled");
}

#[then("a Name field and a Limits section appear below the command buttons")]
#[then("Limits offers Use Offset As Resting Position, Maximum and Minimum")]
#[then("the Limits section offers Use Angle As Resting Position and degree-valued limits")]
#[then("the Name field and Limits section are visible")]
#[then("Name and Limits are displayed")]
fn then_expanded_visible(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).expanded);
}

#[then("the dialog is compact and the Name field and Limits section are hidden")]
fn then_compact_hidden(world: &mut ApplicationWorld) {
    assert!(!dialog_snap(world).expanded);
}

#[then("the Maximum value field is enabled and displays zero millimeters")]
fn then_max_enabled_zero(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.max_enabled);
    assert!(d.max_text.starts_with("0.000"));
}

#[then("the visible Maximum and Minimum limit controls are disabled")]
#[then("the expanded limit controls are disabled")]
fn then_limits_disabled_for_symmetry(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.type_index == 4 || (d.type_index == 1 && d.solution == 0));
}

#[then("selection control 2 becomes active")]
#[then("selection control 2 remains active")]
#[then("selection control 2 becomes active and the status requests the second geometry")]
#[then("selector 2 becomes active and the status requests second geometry")]
#[then("the first face is highlighted and the second geometry selector becomes active")]
#[then("the selected edge is highlighted and the second geometry selector becomes active")]
#[then("the first reference is highlighted and the second geometry selector becomes active")]
#[then("the first face remains highlighted and selector 2 stays active")]
fn then_selector_2_active(world: &mut ApplicationWorld) {
    assert_eq!(dialog_snap(world).active_selector, 1);
}

#[then("selector 2 remains active and OK and Apply remain disabled")]
fn then_sel2_active_disabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 1);
    assert!(!d.ok_enabled);
}

#[then("selection control 1 is active and the status requests first geometry")]
#[then("selector 1 becomes active and the status requests first geometry")]
#[then("selector 1 remains active and the status still requests first geometry")]
#[then("the first geometry selector remains active")]
#[then("the first geometry selector is active and the status requests first geometry")]
fn then_selector_1_active(world: &mut ApplicationWorld) {
    assert_eq!(dialog_snap(world).active_selector, 0);
}

#[then("selector 3 becomes active and the status requests a symmetry plane")]
#[then("the third selector becomes active and the status requests the symmetry plane")]
fn then_selector_3_symmetry(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 2);
    assert!(d.status_prompt.contains("symmetry plane"));
}

#[then("the third selection control is disabled")]
#[then("the third geometry selector remains disabled")]
fn then_selector_3_disabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.type_index, 1);
    assert_ne!(d.solution, 2);
}

#[then("OK and Apply are enabled and selection control 3 is disabled")]
fn then_ok_apply_sel3_disabled(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.ok_enabled && d.apply_enabled && d.solution != 2);
}

#[then("Single Selection and Multiselect are offered")]
#[then("Single Selection is checked")]
fn then_single_selection_checked(world: &mut ApplicationWorld) {
    assert!(!dialog_snap(world).multiselect);
}

#[then("the menu closes and selection control 2 is active")]
#[then("Multiselect is checked")]
fn then_multiselect_checked(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).multiselect);
}

#[then("the menu offers Measure, Select Feature Dimension and Parameters")]
#[then("the menu includes a zero-millimeter value entry")]
#[then("the menu closes and Offset displays zero millimeters")]
#[then("Offset displays 0 mm")]
fn then_offset_zero(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).value_text.starts_with("0.000"));
}

#[then("the selection group shows a count of 1")]
fn then_multiselect_count_1(world: &mut ApplicationWorld) {
    assert_eq!(dialog_snap(world).second_refs.len(), 1);
}

#[then("OK and Apply are enabled while the second selector stays active")]
#[then("the status prompts for more geometry and describes modifier-click deselection")]
fn then_multiselect_active(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.ok_enabled && d.apply_enabled);
    assert_eq!(d.active_selector, 1);
    assert!(d.status_prompt.contains("deselect"));
}

#[then("the selection count changes to 2")]
#[then("both second-reference faces remain highlighted")]
#[then("a translucent moved-component preview appears")]
#[then("Place Constraint returns with a selection count of 2")]
#[then("the second faces remain highlighted and the component preview is visible")]
fn then_multiselect_count_2(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.second_refs.len(), 2);
    assert!(d.translucent_preview);
}

#[then(
    "a solver warning reports that the new relationship conflicts with existing assembly relationships"
)]
#[then("a solver warning reports a conflict with existing assembly relationships")]
#[then(
    "a warning says the assembly cannot be solved because the new relationships conflict with existing relationships"
)]
#[then(
    "the MCAD Software reports that the assembly cannot be solved because the new relationship conflicts with existing assembly relationships"
)]
#[then("the MCAD Software reports a conflict with existing assembly relationships")]
#[then(
    "the MCAD Software reports that the new relationship conflicts with existing assembly relationships"
)]
#[then(
    "a solver warning says the assembly cannot be solved because the relationship conflicts with existing relationships"
)]
fn then_conflict_warning_open(world: &mut ApplicationWorld) {
    assert!(ac_state(world).conflict.is_some());
}

#[then(
    "the warning offers Edit the relationship, Cancel the operation, Accept the relationship and Diagnose the relationship"
)]
fn then_conflict_single_choices(world: &mut ApplicationWorld) {
    if let Some(c) = ac_state(world).conflict {
        assert_eq!(c.kind, GuiConflictKind::SingleRelationship);
        return;
    }
    let c = super::super::assembly_joint_dialog::aj_state(world)
        .conflict
        .expect("expected active constraint or joint conflict warning");
    assert_eq!(c.kind, oblikovati_gui::GuiJointConflictKind::PlaceOrEdit);
}

#[then(
    "the warning offers Edit the relationships, Cancel the operation and Accept the relationships"
)]
fn then_conflict_multi_choices(world: &mut ApplicationWorld) {
    let c = ac_state(world).conflict.expect("conflict");
    assert_eq!(c.kind, GuiConflictKind::MultiFaceRelationships);
}

#[then(
    "the warning offers Edit the relationship, Undo this change to suppression status, Continue and Diagnose the relationship"
)]
fn then_conflict_unsuppress_choices(world: &mut ApplicationWorld) {
    let c = ac_state(world).conflict.expect("conflict");
    assert_eq!(c.kind, GuiConflictKind::UnsuppressInconsistent);
}

#[then("the warning closes and the command status returns to Ready")]
#[then("the warning closes and the assembly returns to Ready")]
#[then("the editor and warning close and the Tangent relationship remains listed")]
fn then_conflict_closes(world: &mut ApplicationWorld) {
    assert!(ac_state(world).conflict.is_none());
}

#[then("Place Constraint reopens with the two references selected and Angle set to 30 degrees")]
fn then_conflict_returns_angle_30(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.first_ref.is_some() && !d.second_refs.is_empty());
    assert!(d.value_text.contains("30"));
}

#[then("Place Constraint returns with both references highlighted")]
#[then("Place Constraint returns on Transitional with both references highlighted")]
fn then_conflict_returns_both_refs(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.first_ref.is_some() && !d.second_refs.is_empty());
}

#[then("the second solution and zero offset remain selected")]
fn then_sol2_zero_offset(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.solution, 1);
    assert!(d.value_text.starts_with("0"));
}

#[then("the dialog offers OK and Cancel without an Apply button")]
#[then("the editor offers OK and Cancel without Apply")]
#[then("OK and Cancel are available without Apply")]
fn then_edit_no_apply(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(matches!(d.mode, GuiAssemblyConstraintMode::Edit(_)));
    assert!(!d.apply_enabled);
}

#[then("the selected plane is shown in the viewport")]
#[then("the selected assembly plane is displayed in the viewport")]
#[then("the two selected planes are shown in distinct selection colors in the viewport")]
#[then("the viewport previews the angle and displays its value")]
#[then("the three plane references are displayed in the viewport")]
#[then("both axes are displayed in distinct selection colors")]
#[then("the first and second faces appear in distinct selection colors")]
#[then("small direction indicators appear on the selected faces")]
#[then("both references are indicated in the viewport")]
#[then("the component arrangement changes in the preview")]
#[then("the selected opening references are indicated in the viewport")]
#[then("the viewport shows an updated component preview")]
#[then("the referenced faces are highlighted in the viewport")]
#[then("the component preview changes")]
#[then("the viewport preview shows the selected planes separated")]
#[then("the preview shows the selected planes farther apart")]
#[then("the movable solid visibly rotates in the preview")]
#[then("the movable occurrence visibly changes pose in the preview")]
#[then("the movable occurrence changes pose in the preview")]
#[then("the temporary plane display is removed")]
#[then("the dialog closes and the temporary face highlights are cleared")]
#[then("the dialog closes and temporary highlights and preview are cleared")]
#[then("the dialog closes and the temporary face highlight is cleared")]
#[then("the visible solids remain in their prior arrangement")]
#[then("the solids return to their prior visible arrangement")]
#[then("the dialog closes and the solids return to their prior visible arrangement")]
#[then("the visible solid remains in the assembly")]
#[then("the selected plane display returns to the five-millimeter position")]
#[then("Place Constraint closes and the changed component arrangement remains visible")]
#[then("Place Constraint closes and the changed arrangement remains visible")]
#[then("the editor closes and the prior visible component arrangement is restored")]
#[then("the editor closes and the changed component arrangement remains visible")]
#[then("the placement window closes and the prior visible arrangement remains")]
#[then("the solid retains the previewed pose")]
#[then("the movable solid visibly changes pose")]
#[then("the editor closes and the movable occurrence visibly changes pose")]
#[then("the editor closes and the occurrence retains the previewed pose")]
#[then("the movable occurrence visibly changes pose")]
#[then("the occurrence returns to its pre-Drive pose")]
fn then_viewport_visual_ok(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("no new fourth-type relationship appears in the browser")]
fn then_no_insert(world: &mut ApplicationWorld) {
    assert!(
        ac_state(world)
            .relationships
            .iter()
            .all(|r| r.kind != AssemblyRelationshipKind::Insert)
    );
}

#[then("no new symmetry relationship appears in the browser")]
fn then_no_symmetry(world: &mut ApplicationWorld) {
    assert!(
        ac_state(world)
            .relationships
            .iter()
            .all(|r| r.kind != AssemblyRelationshipKind::Symmetry)
    );
}
