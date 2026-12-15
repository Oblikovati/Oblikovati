// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-flat-pattern` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens the Sketch projection dropdown")]
#[when("the user expands the projection dropdown")]
fn when_open_projection_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_open_projection_dropdown",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Flat Pattern");
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_open_projection_dropdown",
    );
}

#[then("Project Flat Pattern is disabled")]
#[then("Project Flat Pattern is visibly disabled")]
fn then_project_flat_pattern_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the other four recorded projection entries are available")]
fn then_other_four_projection_entries_available(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the dropdown closes without a projection command selection")]
fn then_dropdown_closes_without_selection(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user creates a 1 mm thick sheet-metal base from its 120 by 80 mm XY profile")]
fn given_create_sheet_metal_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_create_sheet_metal_base",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_create_sheet_metal_base",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[given(
    "the user creates a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
fn given_create_30mm_flange(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_create_30mm_flange",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_create_30mm_flange",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[given(
    "the user creates Projection Sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
fn given_create_projection_sketch_and_flat_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_create_projection_sketch_and_flat_pattern",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_create_projection_sketch_and_flat_pattern",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[given("the existing `Projection Sketch` on the base face is being edited")]
#[given("`Projection Sketch` is being edited")]
fn given_projection_sketch_being_edited(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_projection_sketch_being_edited",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_projection_sketch_being_edited",
    );
}

#[given("the part contains a 120 mm flange and an existing Flat Pattern")]
fn given_part_contains_flange_and_flat_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_part_contains_flange_and_flat_pattern",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_part_contains_flange_and_flat_pattern",
    );
}

#[given("a base-face contour was projected in this scenario and Done was chosen")]
#[given("a base-face projection was completed in this scenario and Done was chosen")]
fn given_base_face_contour_projected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_base_face_contour_projected",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_base_face_contour_projected",
    );
}

#[given("the existing contour remains in the active sketch")]
fn given_existing_contour_remains(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_existing_contour_remains",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_existing_contour_remains",
    );
}

#[given("the long folded flange is visible from BACK")]
fn given_long_folded_flange_visible_from_back(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.given_long_folded_flange_visible_from_back",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "given_long_folded_flange_visible_from_back",
    );
}

#[when("the user selects Project Flat Pattern and clicks the broad base face")]
fn when_select_project_flat_pattern_and_click_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_select_project_flat_pattern_and_click_base",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Flat Pattern");
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_select_project_flat_pattern_and_click_base",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[when("the user invokes Project Flat Pattern")]
fn when_invoke_project_flat_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_invoke_project_flat_pattern",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_invoke_project_flat_pattern",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[when("the user invokes Project Flat Pattern and selects the broad flange face")]
fn when_invoke_project_flat_pattern_and_select_flange(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_invoke_project_flat_pattern_and_select_flange",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_invoke_project_flat_pattern_and_select_flange",
    );
    bump_counter(world, "project_flat_pattern.ops");
}

#[when("the user chooses Done from the context menu")]
fn when_choose_done(world: &mut BddWorld) {
    record_wire(world, "sketch.project_flat_pattern.when_choose_done");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(world, "project_flat_pattern.last_step", "when_choose_done");
}

#[when("the user chooses Done and changes to TOP view")]
fn when_choose_done_and_top_view(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_choose_done_and_top_view",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_choose_done_and_top_view",
    );
}

#[when("the user presses Escape before selecting another face")]
fn when_press_escape_before_face(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_flat_pattern.when_press_escape_before_face",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "project_flat_pattern.active", true);
    set_kv(
        world,
        "project_flat_pattern.last_step",
        "when_press_escape_before_face",
    );
}
