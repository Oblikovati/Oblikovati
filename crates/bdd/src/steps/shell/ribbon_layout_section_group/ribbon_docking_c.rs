// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part C (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Start 2D Sketch scrolls out of view")]
fn floating_groups_sketch_is_clipped(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_groups_sketch_is_clipped");
}

#[then("Shape Generator, Work Features, Pattern, and Create Freeform are visible")]
fn floating_groups_lower_groups_are_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "floating_groups_lower_groups_are_visible",
    );
}

#[given("a part is active and the ribbon is floating with 3D Model selected")]
fn floating_groups_floating_model_part(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "floating_groups_floating_model_part",
    );
}

#[when("the user selects the Annotate tab on the floating ribbon")]
#[when("the user selects Annotate")]
fn floating_groups_select_annotate(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_groups_select_annotate");
}

#[then(
    "the ribbon displays Geometric Annotation, General Annotation, Notes, Manage, and Tolerance Analysis groups"
)]
#[then("the ribbon displays its annotation groups")]
fn floating_groups_annotation_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_groups_annotation_groups");
}

#[when("the user selects the Notes group")]
#[when("the user selects Notes")]
fn floating_groups_select_notes(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_groups_select_notes");
}

#[then("an adjacent panel displays Leader Text, General Note, and General Profile Note commands")]
#[then("the adjacent panel lists Leader Text, General Note and General Profile Note")]
fn floating_groups_note_entries(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_groups_note_entries");
}

#[when("the user selects 3D Model")]
fn floating_groups_restore_model_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_groups_restore_model_tab");
}

#[then("the modeling groups return")]
fn floating_groups_floating_model_groups(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "floating_groups_floating_model_groups",
    );
}

#[given("the ribbon is floating")]
fn floating_title_floating(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_title_floating");
}

#[given("a part is active and the ribbon is floating")]
fn floating_title_floating_part(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_title_floating_part");
}

#[when("the user right-clicks the active 3D Model tab and chooses Undock Ribbon")]
#[when("the user undocks the ribbon")]
fn floating_title_undock_from_model_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "floating_title_undock_from_model_tab",
    );
}

#[when("the user right-clicks the floating ribbon title bar")]
#[when("the user right-clicks the floating ribbon title")]
#[when("the user opens the floating title menu again")]
fn floating_title_open_title_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_title_open_title_menu");
}

#[then("a menu offers \"Dock to Top\", \"Dock to Left\", and \"Dock to Right\"")]
#[then("the title menu offers Dock to Top, Dock to Left, and Dock to Right")]
#[then("the context menu offers Dock to Top, Dock to Left and docks to Right")]
#[then("the menu offers Dock to Top, Dock to Left and docks to Right")]
fn floating_title_dock_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_title_dock_choices");
}

#[then("it does not offer Undock Ribbon")]
fn floating_title_floating_title_omits_undock(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_docking",
        "floating_title_floating_title_omits_undock",
    );
}

#[when("the user selects Dock to Top")]
#[when("the user chooses Dock to Top")]
#[when("chooses Dock to Top")]
fn floating_title_select_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_title_select_top");
}

#[when(regex = "^chooses Dock to (Left|Right) from the floating title menu$")]
fn floating_title_choose_title_dock(world: &mut BddWorld, side: String) {
    set_kv(world, "ribbon_docking.side", side);
    step_op(world, "ribbon_docking", "floating_title_choose_title_dock");
}

#[when("the user docks the floating ribbon at the top")]
fn floating_title_restore_from_floating_title(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "floating_title_restore_from_floating_title",
    );
}

#[then("the ribbon is docked horizontally above the viewport")]
#[then("the full ribbon is docked horizontally above the workspace")]
fn floating_title_ribbon_top(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_title_ribbon_top");
}

#[then("the title menu closes")]
fn floating_title_title_menu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_title_title_menu_closed");
}

#[given("the ribbon is docked on the right with the 3D Model tab selected")]
fn right_docked_right_model(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_docked_right_model");
}

#[given("a part is active with the 3D Model ribbon docked on the right")]
fn right_docked_part_with_right_ribbon(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_docking",
        "right_docked_part_with_right_ribbon",
    );
}

#[given("Modify and Work Features are displayed as compact group buttons")]
#[given("Modify and Work Features are shown as compact group buttons")]
fn right_docked_group_buttons(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_docked_group_buttons");
}

#[when("the user selects the Modify group button")]
#[when("the user selects Modify")]
fn right_docked_select_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_docked_select_modify");
}

#[when("the user selects the Work Features group button")]
#[when("the user selects Work Features")]
fn right_docked_select_work(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_docked_select_work");
}

#[then("a temporary Modify panel opens to the left of the ribbon")]
#[then("its command panel opens to the left of the ribbon")]
fn right_docked_modify_left(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_modify_left");
}

#[then("the panel displays Hole, Fillet and other Modify commands")]
fn right_docked_modify_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_modify_commands");
}

#[then("the Modify group button is highlighted")]
#[then("Modify is highlighted")]
fn right_docked_modify_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_modify_highlighted");
}

#[then("a temporary Work Features panel opens to the left of the ribbon")]
fn right_docked_work_left(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_work_left");
}

#[then("its command panel replaces the Modify panel")]
fn right_docked_work_replaces_modify(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_work_replaces_modify");
}

#[then("the panel displays Plane, Axis, Point and UCS")]
#[then("lists Plane, Axis, Point and UCS")]
fn right_docked_work_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_work_commands");
}

#[then("the Work Features group button is highlighted")]
fn right_docked_work_highlighted(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_work_highlighted");
}

#[when("the user docks the ribbon at the top")]
fn right_docked_dock_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_docked_dock_top");
}

#[then("the temporary Work Features panel closes")]
#[then("the temporary command panel closes")]
fn right_docked_work_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_work_closed");
}
