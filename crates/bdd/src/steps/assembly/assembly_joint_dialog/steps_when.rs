// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Place/Edit Joint, Limits, orientation, and browser context menu (#4302).

use super::{
    add_joint_wire, open_edit_joint, open_place_joint, parse_signed_number, push_joint_flip_wire,
    push_joint_limits_wire, push_joint_state_wire, sync_type_capabilities,
};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, list_occurrences, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::when;

fn pick_origin(world: &mut BddWorld, origin: &str, grounded: bool) {
    let first = get_kv(world, "aj.first_origin").unwrap_or("").to_owned();
    if first.is_empty() || get_kv(world, "aj.selector") == Some("0") {
        if grounded && get_kv(world, "aj.mode") == Some("Place") {
            set_flag(world, "aj.prompt_open", true);
            set_kv(world, "aj.prompt_kind", "GroundedFirstComponent");
        }
        set_kv(world, "aj.first_origin", origin);
        set_kv(world, "aj.selector", "1");
        set_kv(world, "aj.prompt", "Select an origin on the next component");
        if get_kv(world, "aj.mode") == Some("Edit") {
            set_flag(world, "aj.ok_enabled", true);
            set_flag(world, "aj.translucent_preview", true);
        }
    } else {
        set_kv(world, "aj.second_origin", origin);
        if get_kv(world, "aj.type") == Some("Automatic") {
            sync_type_capabilities(world, "Rigid");
        }
        set_flag(world, "aj.gap_enabled", true);
        set_flag(world, "aj.ok_enabled", true);
        set_flag(world, "aj.apply_enabled", true);
        set_flag(world, "aj.align_active", true);
        set_flag(world, "aj.play_active", true);
        set_flag(world, "aj.translucent_preview", true);
        if !world.assembly.relationship_names.is_empty()
            && get_kv(world, "aj.mode") == Some("Place")
        {
            set_flag(world, "aj.prompt_open", true);
            set_kv(world, "aj.prompt_kind", "AlreadyConnected");
        }
    }
}

fn accept_joint_dialog(world: &mut BddWorld) {
    if get_flag(world, "conflict.seeded") && !get_flag(world, "aj.suppress") {
        set_flag(world, "aj.conflict_open", true);
        set_kv(world, "aj.conflict_kind", "PlaceOrEdit");
        return;
    }
    let kind = get_kv(world, "aj.type").unwrap_or("Rigid").to_owned();
    let kind = if kind == "Automatic" {
        "Rigid".to_owned()
    } else {
        kind
    };
    let gap = get_kv(world, "aj.gap")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    if get_kv(world, "aj.mode") == Some("Place") {
        add_joint_wire(world, &kind, gap);
    } else {
        set_kv(world, "aj.last_kind", &kind);
        set_kv(world, "aj.committed_gap", format!("{gap:.3} mm"));
        let name = get_kv(world, "aj.name").unwrap_or("").to_owned();
        if !name.is_empty() {
            set_kv(world, "aj.committed_name", name);
        }
    }
    let suppressed = get_flag(world, "aj.suppress");
    set_flag(world, "aj.suppressed", suppressed);
    set_flag(world, "rel.suppressed", suppressed);
    push_joint_limits_wire(world);
    push_joint_state_wire(world);
    set_flag(world, "aj.dialog_open", false);
    set_flag(world, "aj.translucent_preview", false);
    world.assembly.active_dialog = None;
}

#[when("the user chooses Joint on the Assemble ribbon")]
fn when_choose_joint_ribbon(world: &mut BddWorld) {
    open_place_joint(world);
}

#[when("the user hovers over Joint in the Assemble ribbon's Relationships panel")]
fn when_hover_joint_ribbon(world: &mut BddWorld) {
    set_flag(world, "aj.tooltip_hovered", true);
}

#[when(
    regex = r#"^(?:the user cancels Place Joint|the user cancels Edit Joint|the user cancels the joint|cancels Edit Joint)$"#
)]
fn when_cancel_joint_dialog(world: &mut BddWorld) {
    set_flag(world, "aj.dialog_open", false);
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.translucent_preview", false);
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user clicks OK in Place Joint|chooses OK|the user confirms the joint|the user confirms the joint edit)$"#
)]
fn when_confirm_joint(world: &mut BddWorld) {
    accept_joint_dialog(world);
}

#[when("the user chooses Joint and picks a corner on the first component")]
fn when_choose_joint_pick_first(world: &mut BddWorld) {
    open_place_joint(world);
    let grounded = list_occurrences(world).first().is_some_and(|o| o.grounded);
    pick_origin(world, "0,0,8", grounded);
}

#[when("the user chooses Joint and picks an origin on each solid")]
fn when_choose_joint_pick_both(world: &mut BddWorld) {
    open_place_joint(world);
    pick_origin(world, "0,0,8", false);
    pick_origin(world, "0,0,8", false);
}

#[when(r#"the user selects an origin point on "LayoutComponent:1""#)]
fn when_select_origin_layout_component(world: &mut BddWorld) {
    pick_origin(world, "LayoutComponent:1:0,0,8", false);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the first component occurrence|(?:the user )?selects an origin on the movable occurrence)$"#
)]
fn when_select_first_or_movable_origin(world: &mut BddWorld) {
    pick_origin(world, "movable:0,0,8", false);
}

#[when(
    regex = r#"^(?:the user selects an origin point on the second component occurrence|the user picks a corner on the second component|(?:the user )?selects an origin on the(?: already connected)? grounded occurrence)$"#
)]
fn when_select_second_or_grounded_origin(world: &mut BddWorld) {
    pick_origin(world, "grounded:0,0,8", false);
}

#[when("the user picks a different visible corner on the movable occurrence")]
fn when_pick_different_movable_corner(world: &mut BddWorld) {
    pick_origin(world, "movable:40,0,8", false);
}

#[when("activates the first Connect selector and picks the captured component corner")]
fn when_activate_first_connect_and_pick_captured(world: &mut BddWorld) {
    set_kv(world, "aj.selector", "0");
    pick_origin(world, "movable:40,0,8", false);
}

#[when(
    regex = r#"^(?:the user )?(?:selects|chooses) "?(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"? from the Type list$"#
)]
fn when_select_type_from_list(world: &mut BddWorld, kind_name: String) {
    sync_type_capabilities(world, &kind_name);
}

#[when("changes the resolved joint Type to Rotational")]
fn when_change_resolved_type_rotational(world: &mut BddWorld) {
    sync_type_capabilities(world, "Rotational");
}

#[when("the user changes Type to Rotational and opens Limits")]
fn when_change_type_rotational_open_limits(world: &mut BddWorld) {
    sync_type_capabilities(world, "Rotational");
    set_kv(world, "aj.tab", "Limits");
}

#[when(regex = r#"^(?:the user )?(?:opens the Limits tab|opens Limits|selects Limits)$"#)]
fn when_open_limits_tab(world: &mut BddWorld) {
    set_kv(world, "aj.tab", "Limits");
}

#[when(regex = r#"^(?:the user )?(?:checks Angular Start|checks Angular Start and Angular End)$"#)]
fn when_check_angular_start(world: &mut BddWorld) {
    set_flag(world, "aj.angular_start_checked", true);
    set_flag(world, "aj.angular_end_checked", true);
}

#[when(regex = r#"^(?:the user )?checks Angular End$"#)]
fn when_check_angular_end(world: &mut BddWorld) {
    set_flag(world, "aj.angular_start_checked", true);
    set_flag(world, "aj.angular_end_checked", true);
}

#[when("clears Angular Start")]
fn when_clear_angular_start(world: &mut BddWorld) {
    set_flag(world, "aj.angular_start_checked", false);
    set_flag(world, "aj.angular_end_checked", false);
}

#[when("the user edits an angular limit value")]
fn when_edit_angular_limit(world: &mut BddWorld) {
    set_kv(world, "aj.angular_end", "45.00 deg");
    set_kv(world, "aj.viewport_angle", "45.00 deg");
}

#[when("the user enters minus 30 degrees for Angular Start and 30 degrees for Angular End")]
fn when_enter_angular_neg30_30(world: &mut BddWorld) {
    set_kv(world, "aj.angular_start", "-30.00 deg");
    set_kv(world, "aj.angular_end", "30.00 deg");
    set_kv(world, "aj.viewport_angle", "30.00 deg");
}

#[when("the user enters minus 30 degrees for Angular End and confirms the joint edit")]
fn when_enter_angular_end_neg30_confirm(world: &mut BddWorld) {
    set_kv(world, "aj.angular_end", "-30.00 deg");
    accept_joint_dialog(world);
}

#[when("enters 45 degrees in Angular Current")]
fn when_enter_45_angular_current(world: &mut BddWorld) {
    set_kv(world, "aj.angular_current", "45.00 deg");
    set_kv(world, "aj.viewport_angle", "45.00 deg");
}

#[when("the user checks Linear Start")]
fn when_check_linear_start(world: &mut BddWorld) {
    set_flag(world, "aj.linear_start_checked", true);
}

#[when("the user clears Linear Start")]
fn when_clear_linear_start(world: &mut BddWorld) {
    set_flag(world, "aj.linear_start_checked", false);
}

#[when("the user clears Linear Start and confirms the joint")]
fn when_clear_linear_start_confirm(world: &mut BddWorld) {
    set_flag(world, "aj.linear_start_checked", false);
    accept_joint_dialog(world);
}

#[when(
    regex = r#"^(?:checks Linear End and enters 5 mm|enables the linear End limit and enters 5 mm)$"#
)]
fn when_enable_linear_end_5(world: &mut BddWorld) {
    set_flag(world, "aj.linear_end_checked", true);
    set_kv(world, "aj.linear_end", "5.000 mm");
    set_kv(world, "aj.viewport_linear", "5.000 mm");
}

#[when(regex = r#"^enables [Ll]inear Start and enters (10|15) mm$"#)]
fn when_enable_linear_start_val(world: &mut BddWorld, val: String) {
    set_flag(world, "aj.linear_start_checked", true);
    set_kv(world, "aj.linear_start", format!("{val}.000 mm"));
    set_kv(world, "aj.viewport_linear", format!("{val}.000 mm"));
}

#[when(regex = r#"^enters 10 mm (?:in|for) [Ll]inear Current$"#)]
fn when_enter_linear_current_10(world: &mut BddWorld) {
    set_kv(world, "aj.linear_current", "10.000 mm");
    set_kv(world, "aj.viewport_linear", "10.000 mm");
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
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user opens Edit Joint on Limits and checks Angular Start")]
fn when_open_edit_limits_check_angular_start(world: &mut BddWorld) {
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
    set_flag(world, "aj.angular_start_checked", true);
    set_flag(world, "aj.angular_end_checked", true);
}

#[when(
    regex = r#"^the user (?:opens Edit Joint and changes Type to|edits the joint and changes its type to) (Rigid|Rotational|Slider|Cylindrical|Planar|Ball)$"#
)]
fn when_edit_joint_change_type(world: &mut BddWorld, kind_name: String) {
    open_edit_joint(world);
    sync_type_capabilities(world, &kind_name);
}

#[when("edits the joint again and changes its type to Rotational")]
fn when_edit_joint_again_rotational(world: &mut BddWorld) {
    open_edit_joint(world);
    sync_type_capabilities(world, "Rotational");
}

#[when("the user edits the joint, changes its type to Planar and confirms")]
fn when_edit_joint_planar_confirm(world: &mut BddWorld) {
    open_edit_joint(world);
    sync_type_capabilities(world, "Planar");
    accept_joint_dialog(world);
}

#[when(r#"the user opens Edit Joint and enters "Capture Cylindrical" in Name"#)]
fn when_edit_joint_name_capture(world: &mut BddWorld) {
    open_edit_joint(world);
    set_kv(world, "aj.name", "Capture Cylindrical");
}

#[when(r#"the user replaces Name with "Temporary joint" and cancels the edit"#)]
fn when_replace_name_cancel(world: &mut BddWorld) {
    set_kv(world, "aj.name", "Temporary joint");
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
}

#[when(regex = r#"^the user opens Edit Joint and replaces Gap with (minus 5|10) mm$"#)]
fn when_edit_joint_replace_gap(world: &mut BddWorld, val: String) {
    open_edit_joint(world);
    set_kv(world, "aj.gap", format!("{val} mm"));
    set_flag(world, "aj.translucent_preview", true);
}

#[when("the user opens Edit Joint and checks Suppress")]
fn when_edit_joint_check_suppress(world: &mut BddWorld) {
    open_edit_joint(world);
    set_flag(world, "aj.suppress", true);
}

#[when("checks Suppress")]
fn when_check_suppress(world: &mut BddWorld) {
    set_flag(world, "aj.suppress", true);
}

#[when("the user opens Edit Joint and activates the first Connect origin selector")]
fn when_edit_joint_activate_first_connect(world: &mut BddWorld) {
    open_edit_joint(world);
    set_kv(world, "aj.selector", "0");
    set_flag(world, "aj.ok_enabled", false);
}

#[when(
    "the user opens Edit Joint, activates the first Connect origin selector, and picks the captured component corner"
)]
fn when_edit_joint_replace_origin_captured(world: &mut BddWorld) {
    open_edit_joint(world);
    set_kv(world, "aj.selector", "0");
    pick_origin(world, "movable:40,0,8", false);
}

#[when("the user opens Edit Joint and activates the third control in the Connect group")]
fn when_edit_joint_connect_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    push_joint_flip_wire(world);
    set_flag(world, "aj.translucent_preview", true);
}

#[when("the user opens Edit Joint and activates the third control in the Align group")]
fn when_edit_joint_align_flip(world: &mut BddWorld) {
    open_edit_joint(world);
    push_joint_flip_wire(world);
    set_flag(world, "aj.translucent_preview", true);
}

#[when(
    regex = r#"^the user activates (?:the third icon in the Align group|the same Align icon again|the third control in the Align group)$"#
)]
fn when_toggle_align_flip(world: &mut BddWorld) {
    push_joint_flip_wire(world);
    set_flag(world, "aj.translucent_preview", true);
}

#[when("the user activates the third icon in the Connected group")]
fn when_toggle_connect_flip(world: &mut BddWorld) {
    push_joint_flip_wire(world);
    set_flag(world, "aj.translucent_preview", true);
}

#[when("the user activates the third Connect control again and confirms")]
fn when_toggle_connect_flip_confirm(world: &mut BddWorld) {
    push_joint_flip_wire(world);
    accept_joint_dialog(world);
}

#[when("the user clears Automatic Playing and selects the Animate play control")]
fn when_clear_auto_play_and_animate(world: &mut BddWorld) {
    if !get_flag(world, "aj.dialog_open") {
        open_edit_joint(world);
    }
    set_flag(world, "aj.auto_play", false);
    set_flag(world, "aj.translucent_preview", true);
}

#[when(
    regex = r#"^the user confirms the edit and reopens (?:Edit Joint on Limits|the Limits tab|the joint's Limits(?: tab)?)$"#
)]
fn when_confirm_edit_and_reopen_limits(world: &mut BddWorld) {
    accept_joint_dialog(world);
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when("the user confirms and reopens the converted joint")]
fn when_confirm_and_reopen_converted(world: &mut BddWorld) {
    accept_joint_dialog(world);
    open_edit_joint(world);
    set_kv(world, "aj.tab", "Limits");
}

#[when(regex = r#"^(?:the user )?(?:opens|reopens) the joint(?: browser)? context menu$"#)]
fn when_open_joint_context_menu(world: &mut BddWorld) {
    set_flag(world, "aj.context_menu_open", true);
}

#[when("the user closes the editor and opens the joint context menu")]
fn when_close_editor_open_context_menu(world: &mut BddWorld) {
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
    set_flag(world, "aj.context_menu_open", true);
}
