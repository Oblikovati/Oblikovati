// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Joint Drive, Modify, Conflict, Diagnose, and Undo.
use super::super::*;
use super::setup::{aj_state, dispatch, last_joint, occurrence_names};
use cucumber::when;
use oblikovati_gui::{GuiAssemblyJointAction, GuiJointConflictChoice};
use oblikovati_model::assembly_constraint::{DriveIncrementMode, DriveRepetitionMode};
use oblikovati_model::assembly_joint::{
    AssemblyJointType, JointDialogTab, JointDriveParameter, JointOriginRef,
};

#[when(
    regex = r#"^the user (?:chooses|opens) Drive from (?:the joint(?: browser)? context menu|that joint in the model browser|the (?:Slider )?joint in the Relationships browser)$"#
)]
fn when_open_drive(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
}

#[when("reopens Drive for the same joint")]
fn when_reopen_drive(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
}

#[when("the user opens Drive and selects the Linear parameter")]
fn when_open_drive_select_linear(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSelectParameter(JointDriveParameter::Linear),
    );
}

#[when("the user selects Linear as the drive parameter")]
fn when_select_linear_drive_param(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSelectParameter(JointDriveParameter::Linear),
    );
}

#[when("the user expands the Drive window")]
fn when_expand_drive(world: &mut ApplicationWorld) {
    if super::super::common_relationship_drive::handle_expand_drive(world) {
        return;
    }
    dispatch(world, GuiAssemblyJointAction::DriveSetExpanded(true));
}

#[when("the user selects total number of steps")]
fn when_select_total_steps(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSetIncrementMode(DriveIncrementMode::TotalSteps),
    );
}

#[when("the user selects Start/End/Start under Repetitions")]
fn when_select_start_end_start(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEndStart),
    );
}

#[when(
    regex = r#"^the user (?:plays forward from Start to End|starts forward playback|plays in the opposite direction|plays the (?:angular|linear) drive forward)$"#
)]
fn when_drive_play_forward(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
}

#[when(regex = r#"^the user (?:plays in reverse|plays the (?:angular|linear) drive backward)$"#)]
fn when_drive_play_backward(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DrivePlayBackward);
}

#[when("the user selects Linear and plays forward from 0 mm to 10 mm")]
fn when_drive_linear_forward(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSelectParameter(JointDriveParameter::Linear),
    );
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
}

#[when("the user selects Angular and plays forward to its End")]
fn when_drive_angular_forward(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DriveSelectParameter(JointDriveParameter::Angular),
    );
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
}

#[when("the user sets the Drive End to 20 mm and plays forward")]
fn when_drive_set_end_20_play(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveSetEnd("20 mm".into()));
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
}

#[when("the user changes Drive End to 25 mm and cancels without playing")]
fn when_drive_set_end_25_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveSetEnd("25 mm".into()));
    dispatch(world, GuiAssemblyJointAction::DriveCancel);
}

#[when("the user changes Drive End to minus 60 degrees and plays in reverse again")]
fn when_drive_set_end_neg60_reverse(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveSetEnd("-60 deg".into()));
    dispatch(world, GuiAssemblyJointAction::DrivePlayBackward);
}

#[when("the user opens Drive and plays forward")]
fn when_open_drive_play_forward(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
}

#[when("the user opens Drive and plays in reverse")]
fn when_open_drive_play_reverse(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(world, GuiAssemblyJointAction::DrivePlayBackward);
}

#[when("the user opens Drive and changes Drive End to minus 25 degrees")]
fn when_open_drive_set_end_neg25(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(world, GuiAssemblyJointAction::DriveSetEnd("-25 deg".into()));
}

#[when("plays in reverse and accepts at Position minus 25 degrees")]
fn when_drive_reverse_and_accept(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DrivePlayBackward);
    dispatch(world, GuiAssemblyJointAction::DriveAccept);
}

#[when("the user accepts Drive and reopens the joint's Limits tab")]
fn when_drive_accept_reopen_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveAccept);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when(regex = r#"^the user cancels Drive and reopens the joint's Limits(?: tab)?$"#)]
fn when_drive_cancel_reopen_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveCancel);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user cancels Drive and reopens the joint context menu")]
fn when_drive_cancel_reopen_menu(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DriveCancel);
    let _ = last_joint(world);
}

#[when(
    regex = r#"^the user (?:chooses|opens) Modify(?: from (?:the joint's browser context menu|its browser context menu|the joint browser menu|the joint context menu))?$"#
)]
fn when_open_modify(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenModify(id));
}

#[when("the user opens the joint's in-place Modify controls")]
fn when_open_in_place_modify(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenModify(id));
}

#[when("opens the floating toolbar options menu")]
fn when_open_modify_options(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ModifySetOptionsOpen(true));
}

#[when(
    regex = r#"^(?:the user changes Linear to 2 mm|the user enters 4 mm in the toolbar's Linear field|replaces the Linear value with 6 mm|the user replaces the text with "7 mm \+ 3 mm"|replaces the Linear value with the unrecognized expression "nonsense")$"#
)]
fn when_modify_set_linear_expr(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let val = if s.contains("2 mm") {
        "2 mm"
    } else if s.contains("4 mm") {
        "4 mm"
    } else if s.contains("6 mm") {
        "6 mm"
    } else if s.contains("7 mm + 3 mm") {
        "7 mm + 3 mm"
    } else {
        "nonsense"
    };
    dispatch(world, GuiAssemblyJointAction::ModifySetLinear(val.into()));
}

#[when(
    regex = r#"^the user chooses Modify and enters (?:(3|4) mm in the Linear field|Linear (14) mm)$"#
)]
fn when_open_modify_set_linear(world: &mut ApplicationWorld, a: String, b: String) {
    let id = last_joint(world).id;
    let val = if !a.is_empty() { a } else { b };
    dispatch(world, GuiAssemblyJointAction::OpenModify(id));
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetLinear(format!("{val} mm")),
    );
}

#[when("enters 4 mm in Linear and 30 degrees in Angular")]
fn when_modify_linear_4_angular_30(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetLinear("4 mm".into()),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetAngular("30 deg".into()),
    );
}

#[when(
    regex = r#"^(?:the user replaces the Angular value with (0|30) degrees|replaces the Angular value with 30 degrees|enters minus 15 degrees for Angular|the user replaces Angular with minus 60 degrees)$"#
)]
fn when_modify_set_angular(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let val = if s.contains("minus 60") {
        "-60 deg"
    } else if s.contains("minus 15") {
        "-15 deg"
    } else if s.contains("30") {
        "30 deg"
    } else {
        "0 deg"
    };
    dispatch(world, GuiAssemblyJointAction::ModifySetAngular(val.into()));
}

#[when("the user replaces the Angular value with 30 degrees and cancels Modify")]
fn when_modify_angular_30_cancel(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetAngular("30 deg".into()),
    );
    dispatch(world, GuiAssemblyJointAction::ModifyCancel);
}

#[when(
    regex = r#"^(?:the user chooses Modify and accepts Angular minus (15|20) degrees|chooses Modify and accepts Angular minus (15) degrees)$"#
)]
fn when_open_modify_accept_angular(world: &mut ApplicationWorld, a: String, b: String) {
    let id = last_joint(world).id;
    let val = if !a.is_empty() { a } else { b };
    dispatch(world, GuiAssemblyJointAction::OpenModify(id));
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetAngular(format!("-{val} deg")),
    );
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
}

#[when("the user replaces Angular with minus 15 degrees and accepts")]
fn when_modify_angular_neg15_accept(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetAngular("-15 deg".into()),
    );
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
}

#[when(
    regex = r#"^(?:the user replaces the gap with 5 mm and accepts|the user enters 5 mm and accepts|modifies the Planar gap to 5 mm and accepts)$"#
)]
fn when_modify_gap_5_accept(world: &mut ApplicationWorld) {
    if aj_state(world).modify.is_none() {
        let id = last_joint(world).id;
        dispatch(world, GuiAssemblyJointAction::OpenModify(id));
    }
    dispatch(world, GuiAssemblyJointAction::ModifySetGap("5 mm".into()));
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
}

#[when("the user enters 12 mm and accepts the modification")]
fn when_modify_linear_12_accept(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetLinear("12 mm".into()),
    );
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
}

#[when("the user accepts the in-place modification")]
fn when_modify_accept(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
}

#[when(
    regex = r#"^(?:the user )?accepts (?:the (?:in-place )?modification|Modify) and (?:opens Edit Joint on Limits|reopens the joint's Limits tab)$"#
)]
fn when_modify_accept_open_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user chooses the toolbar's cancel control")]
fn when_modify_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ModifyCancel);
}

#[when("the user cancels Modify and reopens the joint's Limits tab")]
fn when_modify_cancel_reopen_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ModifyCancel);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user chooses OK again and then chooses Cancel the operation in the warning")]
fn when_ok_again_then_cancel_conflict(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Accept);
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Cancel),
    );
}

#[when("the user chooses Cancel the operation and reopens the joint's Limits tab")]
fn when_cancel_conflict_reopen_limits(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Cancel),
    );
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user chooses Undo this operation")]
fn when_conflict_undo_op(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::UndoOperation),
    );
}

#[when("the user chooses Diagnose the relationship")]
fn when_conflict_diagnose(world: &mut ApplicationWorld) {
    if super::super::assembly_constraint_dialog::ac_state(world)
        .conflict
        .is_some()
    {
        super::super::assembly_constraint_dialog::dispatch_constraint(
            world,
            oblikovati_gui::GuiAssemblyConstraintAction::ConflictChoice(
                oblikovati_gui::GuiConflictChoice::Diagnose,
            ),
        );
        return;
    }
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Diagnose),
    );
}

#[when(
    "the user clears Suppress on the joint and chooses Diagnose the relationship in the solve conflict dialog"
)]
fn when_unsuppress_and_diagnose(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleSuppress(id));
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Diagnose),
    );
}

#[when("the user checks Display only conflicting relationships")]
fn when_diagnose_only_conflicting(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::DiagnoseSetDisplayOnlyConflicting(true),
    );
}

#[when("the user cancels the analysis")]
fn when_diagnose_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::DiagnoseCancel);
}

#[when(
    regex = r#"^the user (?:selects Cylindrical|chooses Planar) and (?:picks|selects) (?:an origin on each occurrence|the grounded occurrence's top-face local \(0, 0, 8\) mm corner and the movable occurrence's (?:top|bottom)-face local \((?:40, 0, 8|0, 0, 0)\) mm corner)$"#
)]
fn when_select_conflict_joint_and_pick_both(
    world: &mut ApplicationWorld,
    step: &cucumber::gherkin::Step,
) {
    let s = step.value.as_str();
    let jt = if s.contains("Cylindrical") {
        AssemblyJointType::Cylindrical
    } else {
        AssemblyJointType::Planar
    };
    let (grounded, movable) = occurrence_names(world);
    let second_pt = if s.contains("0, 0, 0") {
        [0.0, 0.0, 0.0]
    } else {
        [40.0, 0.0, 8.0]
    };
    dispatch(world, GuiAssemblyJointAction::SelectType(jt));
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, second_pt)),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
}

#[when(regex = r#"^the user (?:undoes the edit|invokes Undo)$"#)]
fn when_undo_joint(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Undo,
            pressed: true,
        },
    )]);
    world.pump(Vec::new());
}
