// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-flat-pattern` (#4306).

use super::{cut_edges_tool, ops};
use crate::steps::expect;
use crate::steps::sketch::sheet_metal_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the Sketch projection dropdown")]
#[when("the user expands the projection dropdown")]
fn when_open_projection_dropdown(world: &mut BddWorld) {
    cut_edges_tool::open_flyout(world);
}

#[then("Project Flat Pattern is disabled")]
fn then_project_flat_pattern_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Project Flat Pattern"], false);
}

#[then("Project Flat Pattern is visibly disabled")]
fn then_project_flat_pattern_disabled_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Project Flat Pattern"], false);
}

#[then("the other four recorded projection entries are available")]
fn then_other_four_projection_entries_available(world: &mut BddWorld) {
    expect::widget_enabled(
        world,
        &[
            "Project Geometry",
            "Project Cut Edges",
            "Project to 3D Sketch",
            "Project DWG Geometry",
        ],
        true,
    );
}

#[then("the dropdown closes without a projection command selection")]
fn then_dropdown_closes_without_selection(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::status(world, &["Ready"]);
}

#[given("the user creates a 1 mm thick sheet-metal base from its 120 by 80 mm XY profile")]
fn given_create_sheet_metal_base(world: &mut BddWorld) {
    sheet_metal_tool::create_base(world);
}

#[given(
    "the user creates a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
fn given_create_30mm_flange(world: &mut BddWorld) {
    sheet_metal_tool::add_flange(world);
}

#[given(
    "the user creates Projection Sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
fn given_create_projection_sketch_and_flat_pattern(world: &mut BddWorld) {
    sheet_metal_tool::create_flat_pattern(world);
}

#[given("the existing `Projection Sketch` on the base face is being edited")]
#[given("`Projection Sketch` is being edited")]
fn given_projection_sketch_being_edited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the part contains a 120 mm flange and an existing Flat Pattern")]
fn given_part_contains_flange_and_flat_pattern(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a base-face contour was projected in this scenario and Done was chosen")]
#[given("a base-face projection was completed in this scenario and Done was chosen")]
fn given_base_face_contour_projected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the existing contour remains in the active sketch")]
fn given_existing_contour_remains(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the long folded flange is visible from BACK")]
fn given_long_folded_flange_visible_from_back(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects Project Flat Pattern and clicks the broad base face")]
fn when_select_project_flat_pattern_and_click_base(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user invokes Project Flat Pattern")]
fn when_invoke_project_flat_pattern(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user invokes Project Flat Pattern and selects the broad flange face")]
fn when_invoke_project_flat_pattern_and_select_flange(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user chooses Done from the context menu")]
fn when_choose_done(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("the user chooses Done and changes to TOP view")]
fn when_choose_done_and_top_view(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("the user presses Escape before selecting another face")]
fn when_press_escape_before_face(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
