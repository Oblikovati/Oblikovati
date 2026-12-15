// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_a` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open and active in the MCAD Software")]
fn open_sketch_part(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_sketch_part");
}

#[given(
    "the saved empty assembly fixture \"fixtures/cad/blank-metric-assembly.oad\" is active in the MCAD Software"
)]
fn open_assembly(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_assembly");
}

#[given("`fixtures/cad/blank-drawing.odd` is open and active in the MCAD Software")]
fn open_drawing(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_drawing");
}

#[then("the assembly document remains active")]
fn assembly_remains_active(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "assembly_remains_active");
}

#[then("no assembly command has been started")]
fn assembly_idle(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "assembly_idle");
}

#[when("the user selects the Place Views ribbon tab")]
fn select_place_views(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_place_views");
}

#[when("the user selects the Annotate ribbon tab")]
fn select_annotate(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_annotate");
}

#[then("the Place Views ribbon displays Create, Modify, Sketch and Sheets groups")]
fn drawing_view_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "drawing_view_groups");
}

#[then("the Annotate ribbon displays Dimension, Text and Symbols commands")]
fn drawing_annotation_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "drawing_annotation_groups");
}

#[given("sketch edit is inactive")]
fn sketch_edit_inactive(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "sketch_edit_inactive");
}

#[when("the user selects the Sketch ribbon tab")]
#[when("the user selects the Sketch ribbon tab again")]
#[given("the Sketch ribbon tab is selected")]
fn select_sketch_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_sketch_tab");
}

#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point are enabled in Create")]
#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point remain enabled in Create")]
fn create_commands_available(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "create_commands_available");
}

#[then("Project Geometry is disabled")]
#[then("Project Geometry remains disabled")]
fn project_geometry_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "project_geometry_unavailable");
}

#[then("the commands in Modify, Pattern, Constrain, Insert and Format are disabled")]
#[then("the commands in Modify, Pattern, Constrain, Insert and Format remain disabled")]
fn other_groups_unavailable(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "other_groups_unavailable");
}

#[then("the active part and model browser remain visible")]
fn part_and_browser_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "part_and_browser_visible");
}

#[when("the user opens the existing sketch from the model browser")]
#[when("the user opens Sketch1 from the model browser")]
fn open_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "open_sketch");
}

#[then("the Sketch ribbon tab is selected")]
fn sketch_tab_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "sketch_tab_selected");
}

#[then("the 2D sketch workspace shows the existing profile")]
fn existing_profile_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "existing_profile_visible");
}

#[then("Create, Modify, Pattern, Constrain, Insert and Format groups are displayed")]
fn editing_groups_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "editing_groups_visible");
}

#[then("Finish is available to exit sketch editing")]
fn finish_available(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "finish_available");
}

#[when("the user selects Line")]
fn select_line(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_line");
}

#[then("the Line command prompt requests a start point")]
fn line_prompt(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "line_prompt");
}

#[then("the Line tooltip indicates line and arc creation")]
fn line_tooltip(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "line_tooltip");
}

#[when("the user exits sketch editing with Finish")]
fn finish_sketch(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "finish_sketch");
}

#[then("the previous part workspace and ribbon context return")]
fn part_context_restored(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "part_context_restored");
}

#[then("the existing sketch remains in the model browser")]
#[then("Sketch1 remains in the model browser")]
fn sketch_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "sketch_remains");
}

#[given("unbolded c text and Ready sketch state")]
#[given("the user created and accepted unbolded lowercase c text and exited Text to Ready")]
fn prepare_unbolded_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "prepare_unbolded_text");
}

#[when("the user chooses Edit text, focus the editor, and press Ctrl+A")]
fn select_existing_text(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "select_existing_text");
}

#[when("the user clicks the Bold control")]
fn click_bold(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "click_bold");
}

#[then("Bold is highlighted and c thickens in the editor and live preview")]
fn expect_bold_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_bold_preview");
}

#[then("the character content remains c")]
fn expect_editor_content(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_editor_content");
}

#[then("the original thinner c returns and the sketch is Ready")]
fn expect_cancelled_preview(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_cancelled_preview");
}

#[then("the baseline solver count is retained")]
fn expect_solver_count(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "expect_solver_count");
}

#[when("the user enables strike-through")]
fn text25_enable_strikethrough(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text25_enable_strikethrough");
}

#[then("a line crosses the selected uppercase characters")]
fn text25_strikethrough_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text25_strikethrough_visible");
}

#[given("the identified Text Box control")]
#[given("the Text Box control is available")]
fn text26_open_right_view_text_box(world: &mut BddWorld) {
    step_op(world, "ribbon_cmd", "text26_open_right_view_text_box");
}

#[when("the user clicks it and open its newly enabled selector")]
fn text26_enable_text_box_open_orientation(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_cmd",
        "text26_enable_text_box_open_orientation",
    );
}

#[then("four orientation glyph choices appear")]
fn text26_four_orientations_appear(world: &mut BddWorld) {
    step_check(world, "ribbon_cmd", "text26_four_orientations_appear");
}

#[when("the user chooses the second option and center the preview")]
fn text26_choose_second_option_and_center(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_cmd",
        "text26_choose_second_option_and_center",
    );
}
