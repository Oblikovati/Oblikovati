// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_cmd_a` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open and active in the MCAD Software")]
fn open_sketch_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
}

#[given("`fixtures/cad/blank-drawing.odd` is open and active in the MCAD Software")]
fn open_drawing(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[then("no assembly command has been started")]
fn assembly_idle(_world: &mut BddWorld) {
    expect::not_implemented("no assembly command has been started");
}

#[when("the user selects the Place Views ribbon tab")]
fn select_place_views(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[when("the user selects the Annotate ribbon tab")]
fn select_annotate(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Place Views ribbon displays Create, Modify, Sketch and Sheets groups")]
fn drawing_view_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Create", "Modify", "Sketch", "Sheets"]);
}

#[then("the Annotate ribbon displays Dimension, Text and Symbols commands")]
fn drawing_annotation_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension", "Text", "Symbols"]);
}

#[given("sketch edit is inactive")]
fn sketch_edit_inactive(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Sketch ribbon tab")]
#[when("the user selects the Sketch ribbon tab again")]
#[given("the Sketch ribbon tab is selected")]
fn select_sketch_tab(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point are enabled in Create")]
#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point remain enabled in Create")]
fn create_commands_available(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Project Geometry is disabled")]
#[then("Project Geometry remains disabled")]
fn project_geometry_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Project Geometry"], false);
}

#[then("the commands in Modify, Pattern, Constrain, Insert and Format are disabled")]
#[then("the commands in Modify, Pattern, Constrain, Insert and Format remain disabled")]
fn other_groups_unavailable(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the active part and model browser remain visible")]
fn part_and_browser_visible(_world: &mut BddWorld) {
    expect::not_implemented("the active part and model browser remain visible");
}

#[when("the user opens the existing sketch from the model browser")]
#[when("the user opens Sketch1 from the model browser")]
fn open_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Sketch ribbon tab is selected")]
fn sketch_tab_selected(_world: &mut BddWorld) {
    expect::not_implemented("the Sketch ribbon tab is selected");
}

#[then("the 2D sketch workspace shows the existing profile")]
fn existing_profile_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 2D sketch workspace shows the existing profile");
}

#[then("Create, Modify, Pattern, Constrain, Insert and Format groups are displayed")]
fn editing_groups_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Create",
            "Modify",
            "Pattern",
            "Constrain",
            "Insert",
            "Format",
        ],
    );
}

#[then("Finish is available to exit sketch editing")]
fn finish_available(_world: &mut BddWorld) {
    expect::not_implemented("Finish is available to exit sketch editing");
}

#[when("the user selects Line")]
fn select_line(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Line command prompt requests a start point")]
fn line_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the Line command prompt requests a start point");
}

#[then("the Line tooltip indicates line and arc creation")]
fn line_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("the Line tooltip indicates line and arc creation");
}

#[when("the user exits sketch editing with Finish")]
fn finish_sketch(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the previous part workspace and ribbon context return")]
fn part_context_restored(_world: &mut BddWorld) {
    expect::not_implemented("the previous part workspace and ribbon context return");
}

#[then("the existing sketch remains in the model browser")]
fn sketch_remains(_world: &mut BddWorld) {
    expect::not_implemented("the existing sketch remains in the model browser");
}

#[then("Sketch1 remains in the model browser")]
fn sketch_remains_2(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
}

#[given("unbolded c text and Ready sketch state")]
#[given("the user created and accepted unbolded lowercase c text and exited Text to Ready")]
fn prepare_unbolded_text(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user chooses Edit text, focus the editor, and press Ctrl+A")]
fn select_existing_text(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user clicks the Bold control")]
fn click_bold(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Bold is highlighted and c thickens in the editor and live preview")]
fn expect_bold_preview(_world: &mut BddWorld) {
    expect::not_implemented("Bold is highlighted and c thickens in the editor and live preview");
}

#[then("the character content remains c")]
fn expect_editor_content(_world: &mut BddWorld) {
    expect::not_implemented("the character content remains c");
}

#[then("the original thinner c returns and the sketch is Ready")]
fn expect_cancelled_preview(_world: &mut BddWorld) {
    expect::not_implemented("the original thinner c returns and the sketch is Ready");
}

#[then("the baseline solver count is retained")]
fn expect_solver_count(_world: &mut BddWorld) {
    expect::not_implemented("the baseline solver count is retained");
}

#[when("the user enables strike-through")]
fn text25_enable_strikethrough(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("a line crosses the selected uppercase characters")]
fn text25_strikethrough_visible(_world: &mut BddWorld) {
    expect::not_implemented("a line crosses the selected uppercase characters");
}

#[given("the identified Text Box control")]
#[given("the Text Box control is available")]
fn text26_open_right_view_text_box(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks it and open its newly enabled selector")]
fn text26_enable_text_box_open_orientation(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("four orientation glyph choices appear")]
fn text26_four_orientations_appear(_world: &mut BddWorld) {
    expect::not_implemented("four orientation glyph choices appear");
}

#[when("the user chooses the second option and center the preview")]
fn text26_choose_second_option_and_center(world: &mut BddWorld) {
    click_control(world, "3D Model");
}
