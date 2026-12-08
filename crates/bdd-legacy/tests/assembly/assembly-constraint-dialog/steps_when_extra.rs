// SPDX-License-Identifier: GPL-2.0-only
//! Additional When step bindings (values, limits, Drive, Modify, Suppress, Visibility, Recover).
use super::super::*;
use super::setup::*;
use cucumber::when;
use oblikovati_gui::GuiAssemblyConstraintAction;

#[when("the user enters 30 degrees for Angle and chooses OK")]
fn when_angle_30_ok(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("30 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user enters 30 degrees in Angle")]
#[when("the user enters 30 degrees")]
fn when_angle_30(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("30 deg".into()),
    );
}

#[when("replaces its Offset with 5 mm in Edit Constraint")]
#[when("sets Offset to 5 mm")]
fn when_offset_5(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
}

#[when("the user sets Offset to 5 mm and confirms the edit")]
fn when_offset_5_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user sets Offset to 3 mm and confirms the edit")]
fn when_offset_3_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("3 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("sets Offset to 15 mm and confirms the edit")]
fn when_offset_15_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("15 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user replaces Offset with 7 mm")]
fn when_offset_7(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("7 mm".into()),
    );
}

#[when("the user enters 2 for Ratio and selects the second solution")]
fn when_ratio_2_sol2(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("2 ul".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(1));
}

#[when("the user enters 5 mm for Distance and chooses OK")]
fn when_distance_5_ok(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user changes Maximum to 10 mm")]
fn when_max_10(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 mm".into()),
    );
}

#[when("the user sets Maximum to 10 mm and Minimum to 0 mm")]
fn when_max_10_min_0(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 mm".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("0 mm".into()),
    );
}

#[when("sets Minimum to 15 mm while Maximum remains 10 mm")]
fn when_min_15(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("15 mm".into()),
    );
}

#[when("enters Contact clearance in Name and confirms the edit")]
fn when_name_contact_clearance(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetName("Contact clearance".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user replaces Name with Temporary name and cancels the editor")]
fn when_name_temp_cancel(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetName("Temporary name".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Close);
}

#[when("enters \"AngleCapture\" in Name and confirms")]
fn when_name_angle_capture(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetName("AngleCapture".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("enters 60 degrees for Maximum and 10 degrees for Minimum")]
fn when_angle_max_60_min_10(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("60 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("10 deg".into()),
    );
}

#[when("the user edits the constraint and checks Use Angle As Resting Position")]
fn when_edit_check_resting_angle(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
}

#[when("the user enters 40 degrees and confirms")]
fn when_angle_40_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("40 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user edits the constraint and enters 90 degrees for Angle")]
fn when_edit_angle_90(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("90 deg".into()),
    );
}

#[when("the user edits the constraint and enters 0 degrees for Angle")]
fn when_edit_angle_0(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("0 deg".into()),
    );
}

#[when("the user acknowledges the warning and replaces the selected Angle with 40 degrees")]
fn when_ack_and_angle_40(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::AcknowledgeWarning);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("40 deg".into()),
    );
}

#[when("the user edits the constraint and clears Use Angle As Resting Position")]
fn when_edit_clear_resting(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(false));
}

#[when("changes Maximum to 5 degrees and confirms")]
fn when_max_5_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("5 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user acknowledges the warning and replaces the selected Maximum with 10 degrees")]
fn when_ack_and_max_10(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::AcknowledgeWarning);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMaxText("10 deg".into()),
    );
}

#[when("the user edits the constraint and sets Minimum to 60 degrees")]
fn when_edit_min_60(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetMinText("60 deg".into()),
    );
}

#[when("the user edits the constraint and selects the third Angle solution")]
fn when_edit_select_sol3(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(2));
}

#[when("the user edits the constraint and activates the third geometry selector")]
fn when_edit_activate_sel3(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetActiveSelector(2));
}

#[when("the user edits the constraint and selects the first solution")]
fn when_edit_select_sol1(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(0));
}

#[when("the user edits the constraint and selects the second solution")]
fn when_edit_select_sol2(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SelectSolution(1));
}

#[when("the user edits the constraint and clears Minimum")]
fn when_edit_clear_min(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(false));
}

#[when("the user clears Minimum and confirms the edit")]
fn when_clear_min_confirm(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetMinEnabled(false));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user enables Use Angle As Resting Position and confirms the edit")]
fn when_enable_resting_confirm(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("checks Suppress in Edit Constraint")]
fn when_check_suppress_edit(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(true));
}

#[when("the user checks Suppress and chooses OK")]
#[when("checks Suppress and confirms the edit")]
fn when_check_suppress_ok(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(true));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user clears Suppress and chooses OK")]
#[when("the user clears Suppress and confirms the edit")]
fn when_clear_suppress_ok(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_clear_suppress_confirm(world) {
        return;
    }
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(false));
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user chooses Suppress from its browser context menu")]
#[when("the user chooses Suppress from the constraint browser context menu")]
#[when("the user chooses Suppress from the Angle relationship context menu")]
fn when_suppress_browser(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id: rel.id,
            suppressed: !rel.suppressed,
        },
    );
}

#[when("the user chooses Suppress again to restore the constraint")]
fn when_unsuppress_browser(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id: rel.id,
            suppressed: false,
        },
    );
}

#[when("the user chooses Lock Rotation from its browser context menu")]
#[when("the user chooses Lock Rotation again and reopens the context menu")]
fn when_toggle_lock_rotation(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::ToggleLockRotation(rel.id),
    );
}

#[when("the user chooses Repeat Constraint from the Insert browser context menu")]
#[when("the user chooses Repeat Constraint from its occurrence context menu")]
fn when_repeat_constraint(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    dispatch(world, GuiAssemblyConstraintAction::RepeatFrom(rel.id));
}

#[when("the user chooses Visibility from the Insert browser context menu")]
#[when("the user clears Visibility from an occurrence's Insert context menu")]
#[when("the user chooses Visibility from the Tangent browser context menu")]
#[when("the user chooses Visibility from its occurrence browser context menu")]
#[when("the user chooses Visibility from the Angle relationship context menu")]
fn when_toggle_visibility(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    dispatch(world, GuiAssemblyConstraintAction::ToggleVisibility(rel.id));
}

#[when("the user chooses Other Half from the Insert context menu")]
#[when("the user chooses Other Half from the Tangent context menu")]
#[when("the user chooses Other Half from that entry's context menu")]
#[when("the user chooses Other Half from that Angle entry's context menu")]
fn when_other_half(world: &mut ApplicationWorld) {
    let rel = last_relationship(world);
    let from = rel.occurrences.first().cloned();
    dispatch(
        world,
        GuiAssemblyConstraintAction::OtherHalf {
            id: rel.id,
            from_occurrence: from,
        },
    );
}
