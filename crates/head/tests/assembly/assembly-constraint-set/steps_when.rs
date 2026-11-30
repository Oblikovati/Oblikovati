// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for `assembly/assembly-constraint-set`.
use super::super::*;
use super::setup::*;
use cucumber::when;
use oblikovati_gui::GuiAssemblyConstraintAction;
use oblikovati_model::assembly_constraint::AssemblyConstraintRef;

#[when("the user clicks the second occurrence's planar top face in the viewport")]
fn when_click_occ2_planar_top_face(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(AssemblyConstraintRef::OccurrencePlanarFace {
            occurrence: "LayoutComponent:2".into(),
            face_id: "TopFace".into(),
            normal: [0.0, 0.0, 1.0],
            origin: [6.0, 0.0, 8.0],
        }),
    );
}

#[when("the user clicks the second occurrence's browser row")]
fn when_click_occ2_browser_row(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(
            AssemblyConstraintRef::OccurrenceOriginCenterPoint {
                occurrence: "LayoutComponent:2".into(),
            },
        ),
    );
}

#[when("the user cancels placement")]
fn when_cancel_placement(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Close);
}

#[when("the user clicks the coordinate system triad at its origin in the viewport")]
#[when("the user selects the assembly coordinate system at its viewport triad")]
fn when_select_assembly_ucs_triad(world: &mut ApplicationWorld) {
    let asm_ref = assembly_ucs_ref(world);
    dispatch(world, GuiAssemblyConstraintAction::PickReference(asm_ref));
}

#[when("the user selects the occurrence coordinate system at its viewport triad")]
fn when_select_occ2_ucs_triad(world: &mut ApplicationWorld) {
    let occ_ref = occurrence_ucs_ref(world, "LayoutComponent:2");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ_ref));
}

#[when("the user confirms with OK")]
fn when_confirm_with_ok(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user opens the first new Flush entry for editing")]
#[when("the user opens the first generated Flush relationship for editing")]
fn when_open_first_flush_edit(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let first = flushes.first().expect("expected first generated Flush");
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(first.id));
}

#[when("the user opens the second generated Flush relationship for editing")]
fn when_open_second_flush_edit(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let second = flushes.get(1).expect("expected second generated Flush");
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(second.id));
}

#[when("changes Offset to 5 mm and confirms")]
fn when_change_offset_to_5mm_and_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user opens the second generated Flush for editing, checks Suppress and confirms")]
fn when_edit_second_flush_suppress_confirm(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let second = flushes.get(1).expect("expected second generated Flush");
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(second.id));
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(true));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user chooses Suppress in that context menu again")]
fn when_toggle_suppress_second_flush_again(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let second = flushes.get(1).expect("expected second generated Flush");
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id: second.id,
            suppressed: !second.suppressed,
        },
    );
}

#[when("the user checks Suppress before selecting references")]
fn when_check_suppress_before_selection(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(true));
}

#[when("the user selects the first occurrence coordinate system in the viewport")]
fn when_select_first_occ_ucs_viewport(world: &mut ApplicationWorld) {
    let occ2 = occurrence_ucs_ref(world, "LayoutComponent:2");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ2));
}

#[when("selects the second occurrence coordinate system in the browser")]
fn when_select_second_occ_ucs_browser(world: &mut ApplicationWorld) {
    let occ1 = occurrence_ucs_ref(world, "LayoutComponent:1");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ1));
}

#[when("the user opens each new Flush entry context menu in turn")]
fn when_open_each_new_flush_context_menu(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[when("the user chooses Suppress on the third entry to restore it")]
fn when_restore_third_new_flush(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    let third = flushes.last().expect("expected third new Flush");
    assert!(
        third.suppressed,
        "expected third new Flush suppressed before restore"
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id: third.id,
            suppressed: false,
        },
    );
}

#[when("the user selects the first and second occurrence coordinate systems from the browser")]
fn when_select_both_occ_ucs_from_browser(world: &mut ApplicationWorld) {
    let occ2 = occurrence_ucs_ref(world, "LayoutComponent:2");
    let occ1 = occurrence_ucs_ref(world, "LayoutComponent:1");
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ2));
    dispatch(world, GuiAssemblyConstraintAction::PickReference(occ1));
}
