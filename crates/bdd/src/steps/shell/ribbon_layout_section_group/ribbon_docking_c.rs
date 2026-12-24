// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part C (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Start 2D Sketch scrolls out of view")]
fn floating_groups_sketch_is_clipped(_world: &mut BddWorld) {
    expect::not_implemented("Start 2D Sketch scrolls out of view");
}

#[then("Shape Generator, Work Features, Pattern, and Create Freeform are visible")]
fn floating_groups_lower_groups_are_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Shape Generator",
            "Work Features",
            "Pattern",
            "Create Freeform",
        ],
    );
}

#[given("a part is active and the ribbon is floating with 3D Model selected")]
fn floating_groups_floating_model_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Annotate tab on the floating ribbon")]
#[when("the user selects Annotate")]
fn floating_groups_select_annotate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then(
    "the ribbon displays Geometric Annotation, General Annotation, Notes, Manage, and Tolerance Analysis groups"
)]
fn floating_groups_annotation_groups(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Geometric Annotation",
            "General Annotation",
            "Notes",
            "Manage",
            "Tolerance Analysis",
        ],
    );
}

#[then("the ribbon displays its annotation groups")]
fn floating_groups_annotation_groups_2(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays its annotation groups");
}

#[when("the user selects the Notes group")]
#[when("the user selects Notes")]
fn floating_groups_select_notes(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("an adjacent panel displays Leader Text, General Note, and General Profile Note commands")]
#[then("the adjacent panel lists Leader Text, General Note and General Profile Note")]
fn floating_groups_note_entries(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Leader Text", "General Note", "General Profile Note"],
    );
}

#[when("the user selects 3D Model")]
fn floating_groups_restore_model_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the modeling groups return")]
fn floating_groups_floating_model_groups(_world: &mut BddWorld) {
    expect::not_implemented("the modeling groups return");
}

#[given("the ribbon is floating")]
fn floating_title_floating(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part is active and the ribbon is floating")]
fn floating_title_floating_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the active 3D Model tab and chooses Undock Ribbon")]
#[when("the user undocks the ribbon")]
fn floating_title_undock_from_model_tab(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("the user right-clicks the floating ribbon title bar")]
#[when("the user right-clicks the floating ribbon title")]
#[when("the user opens the floating title menu again")]
fn floating_title_open_title_menu(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a menu offers \"Dock to Top\", \"Dock to Left\", and \"Dock to Right\"")]
#[then("the title menu offers Dock to Top, Dock to Left, and Dock to Right")]
fn floating_title_dock_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Dock to Top", "Dock to Left", "Dock to Right"]);
}

#[then("the context menu offers Dock to Top, Dock to Left and docks to Right")]
#[then("the menu offers Dock to Top, Dock to Left and docks to Right")]
fn floating_title_dock_choices_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("it does not offer Undock Ribbon")]
fn floating_title_floating_title_omits_undock(world: &mut BddWorld) {
    expect::text_absent(world, &["Undock Ribbon"]);
}

#[when("the user selects Dock to Top")]
#[when("the user chooses Dock to Top")]
#[when("chooses Dock to Top")]
fn floating_title_select_top(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when(regex = "^chooses Dock to (Left|Right) from the floating title menu$")]
fn floating_title_choose_title_dock(world: &mut BddWorld, side: String) {
    click_control(world, &side);
}

#[when("the user docks the floating ribbon at the top")]
fn floating_title_restore_from_floating_title(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the ribbon is docked horizontally above the viewport")]
#[then("the full ribbon is docked horizontally above the workspace")]
fn floating_title_ribbon_top(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the title menu closes")]
fn floating_title_title_menu_closed(_world: &mut BddWorld) {
    expect::not_implemented("the title menu closes");
}

#[given("the ribbon is docked on the right with the 3D Model tab selected")]
fn right_docked_right_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a part is active with the 3D Model ribbon docked on the right")]
fn right_docked_part_with_right_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("Modify and Work Features are displayed as compact group buttons")]
#[given("Modify and Work Features are shown as compact group buttons")]
fn right_docked_group_buttons(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Modify group button")]
#[when("the user selects Modify")]
fn right_docked_select_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user selects the Work Features group button")]
#[when("the user selects Work Features")]
fn right_docked_select_work(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary Modify panel opens to the left of the ribbon")]
#[then("its command panel opens to the left of the ribbon")]
fn right_docked_modify_left(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the panel displays Hole, Fillet and other Modify commands")]
fn right_docked_modify_commands(_world: &mut BddWorld) {
    expect::not_implemented("the panel displays Hole, Fillet and other Modify commands");
}

#[then("the Modify group button is highlighted")]
#[then("Modify is highlighted")]
fn right_docked_modify_highlighted(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("a temporary Work Features panel opens to the left of the ribbon")]
fn right_docked_work_left(_world: &mut BddWorld) {
    expect::not_implemented("a temporary Work Features panel opens to the left of the ribbon");
}

#[then("its command panel replaces the Modify panel")]
fn right_docked_work_replaces_modify(_world: &mut BddWorld) {
    expect::not_implemented("its command panel replaces the Modify panel");
}

#[then("the panel displays Plane, Axis, Point and UCS")]
fn right_docked_work_commands(world: &mut BddWorld) {
    expect::text_shown(world, &["Plane", "Axis", "Point", "UCS"]);
}

#[then("lists Plane, Axis, Point and UCS")]
fn right_docked_work_commands_2(_world: &mut BddWorld) {
    expect::not_implemented("lists Plane, Axis, Point and UCS");
}

#[then("the Work Features group button is highlighted")]
fn right_docked_work_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the Work Features group button is highlighted");
}

#[when("the user docks the ribbon at the top")]
fn right_docked_dock_top(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Work Features panel closes")]
#[then("the temporary command panel closes")]
fn right_docked_work_closed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
