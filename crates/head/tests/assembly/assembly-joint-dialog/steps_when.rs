// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Place/Edit Joint, Limits, orientation, and browser context menu.
use super::super::*;
use super::setup::{aj_state, dispatch, last_joint, occurrence_names};
use cucumber::when;
use oblikovati_gui::GuiAssemblyJointAction;
use oblikovati_model::assembly_joint::{AssemblyJointType, JointDialogTab, JointOriginRef};

#[when("the user chooses Joint on the Assemble ribbon")]
fn when_choose_joint_ribbon(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
}

#[when("the user hovers over Joint in the Assemble ribbon's Relationships panel")]
fn when_hover_joint_ribbon(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetTooltipHovered(true));
}

#[when(
    regex = r#"^(?:the user cancels Place Joint|the user cancels Edit Joint|the user cancels the joint|cancels Edit Joint)$"#
)]
fn when_cancel_joint_dialog(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Close);
}

#[when(
    regex = r#"^(?:the user clicks OK in Place Joint|chooses OK|the user confirms the joint|the user confirms the joint edit)$"#
)]
fn when_confirm_joint(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Accept);
}

#[when("the user chooses Joint and picks a corner on the first component")]
fn when_choose_joint_pick_first(world: &mut ApplicationWorld) {
    let (_, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
}

#[when("the user chooses Joint and picks an origin on each solid")]
fn when_choose_joint_pick_both(world: &mut ApplicationWorld) {
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
}

#[when(r#"the user selects an origin point on "LayoutComponent:1""#)]
fn when_select_origin_layout_component(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(
            "LayoutComponent:1",
            [0.0, 0.0, 8.0],
        )),
    );
}

#[when(
    regex = r#"^(?:the user selects an origin point on the first component occurrence|(?:the user )?selects an origin on the movable occurrence)$"#
)]
fn when_select_first_or_movable_origin(world: &mut ApplicationWorld) {
    let (first, second) = occurrence_names(world);
    let occ = if world
        .state()
        .browser
        .as_ref()
        .is_some_and(|b| b.occurrences.first().is_some_and(|o| o.name == first))
    {
        second
    } else {
        first
    };
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(occ, [0.0, 0.0, 8.0])),
    );
}

#[when(
    regex = r#"^(?:the user selects an origin point on the second component occurrence|the user picks a corner on the second component|(?:the user )?selects an origin on the(?: already connected)? grounded occurrence)$"#
)]
fn when_select_second_or_grounded_origin(world: &mut ApplicationWorld) {
    let (grounded, _) = occurrence_names(world);
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
}

#[when("the user picks a different visible corner on the movable occurrence")]
fn when_pick_different_movable_corner(world: &mut ApplicationWorld) {
    let (_, movable) = occurrence_names(world);
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [40.0, 0.0, 8.0])),
    );
}

#[when("activates the first Connect selector and picks the captured component corner")]
fn when_activate_first_connect_and_pick_captured(world: &mut ApplicationWorld) {
    let (_, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::SetActiveSelector(0));
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [40.0, 0.0, 8.0])),
    );
}

#[when(
    regex = r#"^(?:the user )?(?:selects|chooses) "?(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"? from the Type list$"#
)]
fn when_select_type_from_list(world: &mut ApplicationWorld, kind_name: String) {
    let jt = AssemblyJointType::from_label(&kind_name).expect("valid joint type");
    dispatch(world, GuiAssemblyJointAction::SelectType(jt));
}

#[when("changes the resolved joint Type to Rotational")]
fn when_change_resolved_type_rotational(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
    );
}

#[when("the user changes Type to Rotational and opens Limits")]
fn when_change_type_rotational_open_limits(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when(regex = r#"^(?:the user )?(?:opens the Limits tab|opens Limits|selects Limits)$"#)]
fn when_open_limits_tab(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when(regex = r#"^(?:the user )?(?:checks Angular Start|checks Angular Start and Angular End)$"#)]
fn when_check_angular_start(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(true));
}

#[when(regex = r#"^(?:the user )?checks Angular End$"#)]
fn when_check_angular_end(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetAngularEndChecked(true));
}

#[when("clears Angular Start")]
fn when_clear_angular_start(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(false));
}

#[when("the user edits an angular limit value")]
fn when_edit_angular_limit(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetAngularEndText("45 deg".into()),
    );
}

#[when("the user enters minus 30 degrees for Angular Start and 30 degrees for Angular End")]
fn when_enter_angular_neg30_30(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetAngularStartText("-30 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::SetAngularEndText("30 deg".into()),
    );
}

#[when("the user enters minus 30 degrees for Angular End and confirms the joint edit")]
fn when_enter_angular_end_neg30_confirm(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetAngularEndText("-30 deg".into()),
    );
    dispatch(world, GuiAssemblyJointAction::Accept);
}

#[when("enters 45 degrees in Angular Current")]
fn when_enter_45_angular_current(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetAngularCurrentText("45 deg".into()),
    );
}

#[when("the user checks Linear Start")]
fn when_check_linear_start(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(true));
}

#[when("the user clears Linear Start")]
fn when_clear_linear_start(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(false));
}

#[when("the user clears Linear Start and confirms the joint")]
fn when_clear_linear_start_confirm(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(false));
    dispatch(world, GuiAssemblyJointAction::Accept);
}

#[when(
    regex = r#"^(?:checks Linear End and enters 5 mm|enables the linear End limit and enters 5 mm)$"#
)]
fn when_enable_linear_end_5(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
    dispatch(
        world,
        GuiAssemblyJointAction::SetLinearEndText("5 mm".into()),
    );
}

#[when(regex = r#"^enables [Ll]inear Start and enters (10|15) mm$"#)]
fn when_enable_linear_start_val(world: &mut ApplicationWorld, val: String) {
    dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(true));
    dispatch(
        world,
        GuiAssemblyJointAction::SetLinearStartText(format!("{val} mm")),
    );
}

#[when(regex = r#"^enters 10 mm (?:in|for) [Ll]inear Current$"#)]
fn when_enter_linear_current_10(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetLinearCurrentText("10 mm".into()),
    );
}

#[when(
    regex = r#"^the user (?:opens|reopens) (?:Edit Joint|the joint(?: from the model browser)? for editing)$"#
)]
fn when_open_edit_joint(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
}

#[when(
    regex = r#"^(?:the user )?(?:opens|reopens) (?:Edit Joint and selects Limits|the joint's Limits(?: tab)?)$"#
)]
fn when_open_edit_joint_limits(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user opens Edit Joint on Limits and checks Angular Start")]
fn when_open_edit_limits_check_angular_start(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
    dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(true));
}

#[when(
    regex = r#"^the user (?:opens Edit Joint and changes Type to|edits the joint and changes its type to) (Rigid|Rotational|Slider|Cylindrical|Planar|Ball)$"#
)]
fn when_edit_joint_change_type(world: &mut ApplicationWorld, kind_name: String) {
    let id = last_joint(world).id;
    let jt = AssemblyJointType::from_label(&kind_name).expect("valid joint type");
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::SelectType(jt));
}

#[when("edits the joint again and changes its type to Rotational")]
fn when_edit_joint_again_rotational(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
    );
}

#[when("the user edits the joint, changes its type to Planar and confirms")]
fn when_edit_joint_planar_confirm(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Planar),
    );
    dispatch(world, GuiAssemblyJointAction::Accept);
}

#[when(r#"the user opens Edit Joint and enters "Capture Cylindrical" in Name"#)]
fn when_edit_joint_name_capture(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SetName("Capture Cylindrical".into()),
    );
}

#[when(r#"the user replaces Name with "Temporary joint" and cancels the edit"#)]
fn when_replace_name_cancel(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SetName("Temporary joint".into()),
    );
    dispatch(world, GuiAssemblyJointAction::Close);
}

#[when(regex = r#"^the user opens Edit Joint and replaces Gap with (minus 5|10) mm$"#)]
fn when_edit_joint_replace_gap(world: &mut ApplicationWorld, val: String) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SetGapText(format!("{val} mm")),
    );
}

#[when("the user opens Edit Joint and checks Suppress")]
fn when_edit_joint_check_suppress(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::SetSuppress(true));
}

#[when("checks Suppress")]
fn when_check_suppress(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::SetSuppress(true));
}

#[when("the user opens Edit Joint and activates the first Connect origin selector")]
fn when_edit_joint_activate_first_connect(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::SetActiveSelector(0));
}

#[when(
    "the user opens Edit Joint, activates the first Connect origin selector, and picks the captured component corner"
)]
fn when_edit_joint_replace_origin_captured(world: &mut ApplicationWorld) {
    let (_, movable) = occurrence_names(world);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::SetActiveSelector(0));
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [40.0, 0.0, 8.0])),
    );
}

#[when("the user opens Edit Joint and activates the third control in the Connect group")]
fn when_edit_joint_connect_flip(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::ToggleConnectFlip);
}

#[when("the user opens Edit Joint and activates the third control in the Align group")]
fn when_edit_joint_align_flip(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(world, GuiAssemblyJointAction::ToggleAlignFlip);
}

#[when(
    regex = r#"^the user activates (?:the third icon in the Align group|the same Align icon again|the third control in the Align group)$"#
)]
fn when_toggle_align_flip(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ToggleAlignFlip);
}

#[when("the user activates the third icon in the Connected group")]
fn when_toggle_connect_flip(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ToggleConnectFlip);
}

#[when("the user activates the third Connect control again and confirms")]
fn when_toggle_connect_flip_confirm(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::ToggleConnectFlip);
    dispatch(world, GuiAssemblyJointAction::Accept);
}

#[when("the user clears Automatic Playing and selects the Animate play control")]
fn when_clear_auto_play_and_animate(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    if aj_state(world).dialog.is_none() {
        dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    }
    dispatch(world, GuiAssemblyJointAction::SetAutomaticPlaying(false));
    dispatch(world, GuiAssemblyJointAction::AnimatePreview);
}

#[when(
    regex = r#"^the user confirms the edit and reopens (?:Edit Joint on Limits|the Limits tab|the joint's Limits(?: tab)?)$"#
)]
fn when_confirm_edit_and_reopen_limits(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Accept);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when("the user confirms and reopens the converted joint")]
fn when_confirm_and_reopen_converted(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Accept);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
}

#[when(regex = r#"^(?:the user )?(?:opens|reopens) the joint(?: browser)? context menu$"#)]
fn when_open_joint_context_menu(world: &mut ApplicationWorld) {
    let _ = last_joint(world);
}

#[when("the user closes the editor and opens the joint context menu")]
fn when_close_editor_open_context_menu(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Close);
    let _ = last_joint(world);
}
