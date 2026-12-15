// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Place/Edit Joint, Limits, orientation, and browser context menu (#4302).

use super::{
    latest_joint_name, open_edit_joint, open_place_joint, replace_field_text,
    toggle_joint_flip_wire,
};
use crate::{
    steps::assembly::helpers::{click_widget_live, right_click_widget_live, wait_for_widget},
    world::BddWorld,
};
use cucumber::when;

fn pick_origin_in_viewport(world: &mut BddWorld, selector: &str, coords: [i16; 2]) {
    click_widget_live(world, selector);
    world
        .click_at(coords)
        .unwrap_or_else(|e| panic!("pick {selector} at {coords:?}: {e}"));
}

#[when("the user chooses Joint on the Assemble ribbon")]
fn when_choose_joint_ribbon(world: &mut BddWorld) {
    open_place_joint(world);
}

#[when("the user hovers over Joint in the Assemble ribbon's Relationships panel")]
fn when_hover_joint_ribbon(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Joint");
    let center = node.center().expect("Joint ribbon widget bounds");
    world.drag_between(center, center, 1).expect("hover Joint");
}

#[when(
    regex = r#"^(?:the user cancels Place Joint|the user cancels Edit Joint|the user cancels the joint|cancels Edit Joint)$"#
)]
fn when_cancel_joint_dialog(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user clicks OK in Place Joint|chooses OK|the user confirms the joint|the user confirms the joint edit)$"#
)]
fn when_confirm_joint(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("the user chooses Joint and picks a corner on the first component")]
fn when_choose_joint_pick_first(world: &mut BddWorld) {
    open_place_joint(world);
    pick_origin_in_viewport(world, "Origin 1", [520, 380]);
}

#[when("the user chooses Joint and picks an origin on each solid")]
fn when_choose_joint_pick_both(world: &mut BddWorld) {
    open_place_joint(world);
    pick_origin_in_viewport(world, "Origin 1", [520, 380]);
    pick_origin_in_viewport(world, "Origin 2", [720, 380]);
}

#[when(r#"the user selects an origin point on "LayoutComponent:1""#)]
fn when_select_origin_layout_component(world: &mut BddWorld) {
    pick_origin_in_viewport(world, "Origin 1", [520, 380]);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the first component occurrence|(?:the user )?selects an origin on the movable occurrence)$"#
)]
fn when_select_first_or_movable_origin(world: &mut BddWorld) {
    pick_origin_in_viewport(world, "Origin 1", [520, 380]);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the second component occurrence|the user picks a corner on the second component|(?:the user )?selects an origin on the(?: already connected)? grounded occurrence)$"#
)]
fn when_select_second_or_grounded_origin(world: &mut BddWorld) {
    pick_origin_in_viewport(world, "Origin 2", [720, 380]);
}

#[when("the user picks a different visible corner on the movable occurrence")]
fn when_pick_different_movable_corner(world: &mut BddWorld) {
    pick_origin_in_viewport(world, "Origin 1", [560, 360]);
}

#[when("activates the first Connect selector and picks the captured component corner")]
fn when_activate_first_connect_and_pick_captured(world: &mut BddWorld) {
    pick_origin_in_viewport(world, "Origin 1", [560, 360]);
}

#[when(
    regex = r#"^(?:the user )?(?:selects|chooses) "?(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"? from the Type list$"#
)]
fn when_select_type_from_list(world: &mut BddWorld, kind_name: String) {
    click_widget_live(world, &kind_name);
}

#[when("changes the resolved joint Type to Rotational")]
fn when_change_resolved_type_rotational(world: &mut BddWorld) {
    click_widget_live(world, "Rotational");
}

#[when("the user changes Type to Rotational and opens Limits")]
fn when_change_type_rotational_open_limits(world: &mut BddWorld) {
    click_widget_live(world, "Rotational");
    click_widget_live(world, "Limits");
}

#[when(regex = r#"^(?:the user )?(?:opens the Limits tab|opens Limits|selects Limits)$"#)]
fn when_open_limits_tab(world: &mut BddWorld) {
    click_widget_live(world, "Limits");
}

#[when(regex = r#"^(?:the user )?(?:checks Angular Start|checks Angular Start and Angular End)$"#)]
fn when_check_angular_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}

#[when(regex = r#"^(?:the user )?checks Angular End$"#)]
fn when_check_angular_end(world: &mut BddWorld) {
    click_widget_live(world, "End");
}

#[when("clears Angular Start")]
fn when_clear_angular_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}

#[when("the user edits an angular limit value")]
fn when_edit_angular_limit(world: &mut BddWorld) {
    replace_field_text(world, "End", "45 deg");
}

#[when("the user enters minus 30 degrees for Angular Start and 30 degrees for Angular End")]
fn when_enter_angular_neg30_30(world: &mut BddWorld) {
    replace_field_text(world, "Start", "-30 deg");
    replace_field_text(world, "End", "30 deg");
}

#[when("the user enters minus 30 degrees for Angular End and confirms the joint edit")]
fn when_enter_angular_end_neg30_confirm(world: &mut BddWorld) {
    replace_field_text(world, "End", "-30 deg");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("enters 45 degrees in Angular Current")]
fn when_enter_45_angular_current(world: &mut BddWorld) {
    replace_field_text(world, "Current", "45 deg");
}

#[when("the user checks Linear Start")]
fn when_check_linear_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}

#[when("the user clears Linear Start")]
fn when_clear_linear_start(world: &mut BddWorld) {
    click_widget_live(world, "Start");
}

#[when("the user clears Linear Start and confirms the joint")]
fn when_clear_linear_start_confirm(world: &mut BddWorld) {
    click_widget_live(world, "Start");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:checks Linear End and enters 5 mm|enables the linear End limit and enters 5 mm)$"#
)]
fn when_enable_linear_end_5(world: &mut BddWorld) {
    click_widget_live(world, "End");
    world.type_text("5 mm").expect("type 5 mm");
}

#[when(regex = r#"^enables [Ll]inear Start and enters (10|15) mm$"#)]
fn when_enable_linear_start_val(world: &mut BddWorld, val: String) {
    click_widget_live(world, "Start");
    world
        .type_text(&format!("{val} mm"))
        .expect("type linear start");
}

#[when(regex = r#"^enters 10 mm (?:in|for) [Ll]inear Current$"#)]
fn when_enter_linear_current_10(world: &mut BddWorld) {
    replace_field_text(world, "Current", "10 mm");
}

#[when(
    regex = r#"^the user (?:opens|reopens) (?:Edit Joint|the joint(?: from the model browser)? for editing)$"#
)]
fn when_open_edit_joint(world: &mut BddWorld) {
    open_edit_joint(world);
}

#[when(
    regex = r#"^(?:the user )?(?:opens|reopens) (?:Edit Joint and selects Limits|the joint's Limits(?: tab)?)$"#
)]
fn when_open_edit_joint_limits(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user opens Edit Joint on Limits and checks Angular Start")]
fn when_open_edit_limits_check_angular_start(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Limits");
    click_widget_live(world, "Start");
}

#[when(
    regex = r#"^the user (?:opens Edit Joint and changes Type to|edits the joint and changes its type to) (Rigid|Rotational|Slider|Cylindrical|Planar|Ball)$"#
)]
fn when_edit_joint_change_type(world: &mut BddWorld, kind_name: String) {
    open_edit_joint(world);
    click_widget_live(world, &kind_name);
}

#[when("edits the joint again and changes its type to Rotational")]
fn when_edit_joint_again_rotational(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Rotational");
}

#[when("the user edits the joint, changes its type to Planar and confirms")]
fn when_edit_joint_planar_confirm(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Planar");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when(r#"the user opens Edit Joint and enters "Capture Cylindrical" in Name"#)]
fn when_edit_joint_name_capture(world: &mut BddWorld) {
    open_edit_joint(world);
    replace_field_text(world, "Name", "Capture Cylindrical");
}

#[when(r#"the user replaces Name with "Temporary joint" and cancels the edit"#)]
fn when_replace_name_cancel(world: &mut BddWorld) {
    replace_field_text(world, "Name", "Temporary joint");
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when(regex = r#"^the user opens Edit Joint and replaces Gap with (minus 5|10) mm$"#)]
fn when_edit_joint_replace_gap(world: &mut BddWorld, val: String) {
    open_edit_joint(world);
    let formatted = if val == "minus 5" { "-5 mm" } else { "10 mm" };
    replace_field_text(world, "Gap", formatted);
}

#[when("the user opens Edit Joint and checks Suppress")]
fn when_edit_joint_check_suppress(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Suppress");
}

#[when("checks Suppress")]
fn when_check_suppress(world: &mut BddWorld) {
    click_widget_live(world, "Suppress");
}

#[when("the user opens Edit Joint and activates the first Connect origin selector")]
fn when_edit_joint_activate_first_connect(world: &mut BddWorld) {
    open_edit_joint(world);
    click_widget_live(world, "Origin 1");
}

#[when(
    "the user opens Edit Joint, activates the first Connect origin selector, and picks the captured component corner"
)]
fn when_edit_joint_replace_origin_captured(world: &mut BddWorld) {
    open_edit_joint(world);
    pick_origin_in_viewport(world, "Origin 1", [560, 360]);
}

#[when("the user opens Edit Joint and activates the third control in the Connect group")]
fn when_edit_joint_connect_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
}

#[when("the user opens Edit Joint and activates the third control in the Align group")]
fn when_edit_joint_align_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Invert Align");
}

#[when(
    regex = r#"^the user activates (?:the third icon in the Align group|the same Align icon again|the third control in the Align group)$"#
)]
fn when_toggle_align_flip(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Invert Align");
}

#[when("the user activates the third icon in the Connected group")]
fn when_toggle_connect_flip(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
}

#[when("the user activates the third Connect control again and confirms")]
fn when_toggle_connect_flip_confirm(world: &mut BddWorld) {
    toggle_joint_flip_wire(world);
    click_widget_live(world, "Flip Connect");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("the user clears Automatic Playing and selects the Animate play control")]
fn when_clear_auto_play_and_animate(world: &mut BddWorld) {
    click_widget_live(world, "Automatic Playing");
    click_widget_live(world, "Animate");
}

#[when(
    regex = r#"^the user confirms the edit and reopens (?:Edit Joint on Limits|the Limits tab|the joint's Limits(?: tab)?)$"#
)]
fn when_confirm_edit_and_reopen_limits(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user confirms and reopens the converted joint")]
fn when_confirm_and_reopen_converted(world: &mut BddWorld) {
    when_confirm_edit_and_reopen_limits(world);
}

#[when(regex = r#"^(?:the user )?(?:opens|reopens) the joint(?: browser)? context menu$"#)]
fn when_open_joint_context_menu(world: &mut BddWorld) {
    let name = latest_joint_name(world);
    right_click_widget_live(world, &name);
}

#[when("the user closes the editor and opens the joint context menu")]
fn when_close_editor_open_context_menu(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    when_open_joint_context_menu(world);
}
