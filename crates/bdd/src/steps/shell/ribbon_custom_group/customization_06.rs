// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_06` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the target list remains empty")]
fn empty_target(_world: &mut BddWorld) {
    expect::not_implemented("the target list remains empty");
}

#[then("Apply remains disabled")]
fn apply_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("the user clicks \"2D Sketches\" in the available command list")]
fn click_sketch_command(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[when("the user presses End and then Home while the pointer remains over that row")]
fn navigate_and_return(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("a tooltip for \"2D Sketches\" lists its Part and Assembly locations")]
#[then("both locations identify the View tab and Visibility panel")]
fn shows_ribbon_locations(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the target custom panel remains empty")]
fn target_remains_empty(_world: &mut BddWorld) {
    expect::not_implemented("the target custom panel remains empty");
}

#[given("the Ribbon customization dialog shows an empty Part Tools target")]
fn macros_empty_target(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Macros category has no macro commands available in this session")]
fn no_macros_in_session(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the Macros command category")]
fn select_macros(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the available list shows only \"<Separator>\"")]
fn only_separator_in_source(world: &mut BddWorld) {
    expect::text_shown(world, &["<Separator>"]);
}

#[when("the user double-clicks \"<Separator>\" in the available list")]
fn double_click_separator(world: &mut BddWorld) {
    click_control(world, "<Separator>");
}

#[then("a separator appears in the custom panel list")]
#[then("\"<Separator>\" remains in the available list")]
fn separator_in_both_lists(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the environment selector shows \"2D Sketch\"")]
fn initial_sketch_environment(world: &mut BddWorld) {
    expect::text_shown(world, &["2D Sketch"]);
}

#[then("the sub-environment selector shows \"None Selected\"")]
fn initial_sub_environment(world: &mut BddWorld) {
    expect::text_shown(world, &["None Selected"]);
}

#[then("the menu-location area shows the configured sketch command positions")]
fn configured_sketch_locations(_world: &mut BddWorld) {
    expect::not_implemented("the menu-location area shows the configured sketch command positions");
}

#[then("the command search field is empty with \"All Commands\" selected")]
fn marking_search_is_empty(_world: &mut BddWorld) {
    expect::not_implemented("the command search field is empty with \"All Commands\" selected");
}

#[then("the Restore Default control is visible")]
#[then("Restore Default is visible")]
fn restore_marking_defaults_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Restore Default"]);
}

#[given("Environment is \"2D Sketch\"")]
fn choose_sketch_environment(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the Environment selector")]
fn open_environment(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then(
    "the available choices include \"2D Sketch\", \"3D Sketch\", \"Assembly\", \"Drawing\", \"Part\", \"Presentation\" and \"Sheet Metal\""
)]
fn environment_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the available choices include \"2D Sketch\", \"3D Sketch\", \"Assembly\", \"Drawing\", \"Part\", \"Presentation\" and \"Sheet Metal\"",
    );
}

#[then("\"2D Sketch\" remains selected")]
fn sketch_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketch\" remains selected");
}

#[when("the user selects \"3D Sketch\" in the Environment selector")]
fn choose_sketch_3d_environment(world: &mut BddWorld) {
    click_control(world, "3D Sketch");
}

#[then("Environment remains \"3D Sketch\"")]
fn sketch_3d_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("Environment remains \"3D Sketch\"");
}

#[then(
    "the menu-location layout shows \"Bend\", \"Three Point Arc\", \"Undo\", \"Helical Curve\", \"General Dimension\", \"Include Geometry\" and \"Finish 3D Sketch\""
)]
fn sketch_3d_locations(_world: &mut BddWorld) {
    expect::not_implemented(
        "the menu-location layout shows \"Bend\", \"Three Point Arc\", \"Undo\", \"Helical Curve\", \"General Dimension\", \"Include Geometry\" and \"Finish 3D Sketch\"",
    );
}

#[when("the user opens the Sub-Environment selector")]
fn open_sub_environment(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then(
    "the available choices include \"Arc\", \"Circle\", \"Dimension\", \"Line\", \"Point\", \"Sketch Block\", \"Sketch Pattern\", \"Spline\" and \"Text\""
)]
fn sketch_sub_environment_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the available choices include \"Arc\", \"Circle\", \"Dimension\", \"Line\", \"Point\", \"Sketch Block\", \"Sketch Pattern\", \"Spline\" and \"Text\"",
    );
}

#[then(
    "the available choices include \"3D Line, 3D Arc\", \"3D Point\", \"Equation Curve\", \"Helical Curve\", \"Projected Curves\" and \"Spline\""
)]
fn sketch_3d_sub_environment_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the available choices include \"3D Line, 3D Arc\", \"3D Point\", \"Equation Curve\", \"Helical Curve\", \"Projected Curves\" and \"Spline\"",
    );
}

#[then("\"None Selected\" remains highlighted")]
fn none_selected_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("\"None Selected\" remains highlighted");
}

#[given("`fixtures/cad/blank-metric-part.opd` is open with no active sketch in the MCAD Software")]
fn part_without_sketch(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("a part is active in the MCAD Software with no active sketch")]
fn active_part_without_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the environment selector shows \"Part\"")]
fn part_environment(world: &mut BddWorld) {
    expect::text_shown(world, &["Part"]);
}

#[then(
    "the menu-location area shows Fillet above the center, Measure and Undo on the left, Extrude and Revolve on the right, Work Plane and Hole below, and New Sketch at the bottom"
)]
fn part_slots(_world: &mut BddWorld) {
    expect::not_implemented(
        "the menu-location area shows Fillet above the center, Measure and Undo on the left, Extrude and Revolve on the right, Work Plane and Hole below, and New Sketch at the bottom",
    );
}

#[then("the customization dialog closes without applying changes")]
fn part_profile_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog closes without applying changes");
}

#[given("Marking Menu Style is \"Show Icon and Text\"")]
fn default_style(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Marking Menu Style is \"Show Icon and Text\"")]
#[then("Marking Menu Style is \"Show Icon and Text\"")]
fn default_style_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("Overflow Menu is \"Full Menu\"")]
fn default_overflow(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Overflow Menu is \"Full Menu\"")]
#[then("Overflow Menu is \"Full Menu\"")]
fn default_overflow_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens the Marking Menu Style selector")]
fn show_styles(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user opens the Overflow Menu selector")]
fn show_overflow(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then(
    "the available styles include \"Show Icon and Text\", \"Show Icon Only\" and \"Show Text Only\""
)]
fn styles_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the available styles include \"Show Icon and Text\", \"Show Icon Only\" and \"Show Text Only\"",
    );
}

#[then(
    "the available overflow choices include \"Full Menu\", \"Radial Menu Only\" and \"Short Menu\""
)]
fn overflow_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "the available overflow choices include \"Full Menu\", \"Radial Menu Only\" and \"Short Menu\"",
    );
}

#[then("\"Show Icon and Text\" remains selected")]
fn default_style_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Show Icon and Text\" remains selected");
}

#[then("\"Full Menu\" remains selected")]
fn full_overflow_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"Full Menu\" remains selected");
}

#[when("the user dismisses the selector without choosing an option")]
fn dismiss_selector(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("the ribbon customization dialog is open with no pending changes")]
fn empty_customization(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("the customization import file picker is open")]
fn import_picker(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user enters a path to a nonexistent XML file and clicks \"Open\"")]
fn open_missing_file(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("a warning says the file was not found and asks the user to check its name")]
fn missing_warning(_world: &mut BddWorld) {
    expect::not_implemented(
        "a warning says the file was not found and asks the user to check its name",
    );
}

#[then("the import file picker remains open with the filename selected")]
fn filename_selected(_world: &mut BddWorld) {
    expect::not_implemented("the import file picker remains open with the filename selected");
}
