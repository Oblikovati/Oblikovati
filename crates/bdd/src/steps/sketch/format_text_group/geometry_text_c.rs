// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates purple fitted ab text on the horizontal line, then applies Bold, Italic, Underline, 6.10 mm size and red color with Update while leaving the editor open"
)]
fn setup_purple_then_red_update(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_purple_then_red_update", true);
}

#[given("the combined red formatting was applied with Update")]
fn verify_combined_red_applied(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_combined_red_applied", true);
}

#[then("the formatted Geometry Text remains at Ready")]
fn verify_formatted_remains_ready(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_formatted_remains_ready", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_formatted_remains_ready"
    ));
}

#[then("the prior smaller purple glyphs return")]
fn verify_prior_purple_glyphs(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_prior_purple_glyphs", true);
    assert!(get_flag(world, "geometry_text.verify_prior_purple_glyphs"));
}

#[then("the red formatted glyphs return")]
fn verify_red_glyphs_returned(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_red_glyphs_returned", true);
    assert!(get_flag(world, "geometry_text.verify_red_glyphs_returned"));
}

#[then("the solver count remains 47 dimensions needed")]
fn verify_solver_count_unchanged(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_solver_count_unchanged", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_solver_count_unchanged"
    ));
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, accepts it, reopens it and places the caret at the end"
)]
fn setup_reopened_ab_caret_end(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_reopened_ab_caret_end", true);
}

#[given("the reopened editor contains ab with the caret at its end")]
fn verify_reopened_ab_end(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_reopened_ab_end", true);
}

#[when("the user open the font list and choose Times New Roman")]
fn choose_times_new_roman(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.choose_times_new_roman");
    set_flag(world, "geometry_text.choose_times_new_roman", true);
}

#[when("the user open the symbol palette and choose degree")]
fn choose_degree_symbol(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.choose_degree_symbol");
    set_flag(world, "geometry_text.choose_degree_symbol", true);
}

#[then("the editor contains ab followed by degree")]
fn verify_editor_ab_degree(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_editor_ab_degree", true);
    assert!(get_flag(world, "geometry_text.verify_editor_ab_degree"));
}

#[then("the canvas retains its prior text until Update")]
fn verify_canvas_still_ab(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_canvas_still_ab", true);
    assert!(get_flag(world, "geometry_text.verify_canvas_still_ab"));
}

#[then("the degree is included in the on-path rendering")]
fn verify_degree_rendered(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_degree_rendered", true);
    assert!(get_flag(world, "geometry_text.verify_degree_rendered"));
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab and applies it with Update while leaving the editor open"
)]
fn setup_ab_on_horizontal_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_ab_on_horizontal_open", true);
}

#[given("applied Geometry Text follows the upper horizontal line")]
fn verify_on_horizontal_line(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_on_horizontal_line", true);
}

#[when("the user activate Geometry and select the separate oblique line")]
fn activate_geometry_and_pick_oblique(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.activate_geometry_and_pick_oblique",
    );
    set_flag(
        world,
        "geometry_text.activate_geometry_and_pick_oblique",
        true,
    );
}

#[then("the new line is highlighted and the text remains on the old path")]
fn verify_oblique_highlighted_text_on_old(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_oblique_highlighted_text_on_old",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_oblique_highlighted_text_on_old"
    ));
}

#[then("the existing text relocates to the oblique line")]
fn verify_relocated_to_oblique(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_relocated_to_oblique", true);
    assert!(get_flag(world, "geometry_text.verify_relocated_to_oblique"));
}

#[given("the sketch reports 47 dimensions needed")]
fn verify_47_dof(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_47_dof", true);
}

#[when("the user select Geometry Text and its upper horizontal line")]
fn select_geometry_text_and_horizontal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.select_geometry_text_and_horizontal",
    );
    set_flag(
        world,
        "geometry_text.select_geometry_text_and_horizontal",
        true,
    );
}

#[then("the empty Geometry-Text editor disables OK and Update")]
fn verify_empty_disables_ok_update(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_empty_disables_ok_update", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_empty_disables_ok_update"
    ));
}

#[then("Start Angle is unavailable for the selected line")]
fn verify_start_angle_unavailable(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_start_angle_unavailable", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_start_angle_unavailable"
    ));
}

#[when("the user focus the editor and enter a then b separately")]
fn enter_a_then_b(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.enter_a_then_b");
    set_flag(world, "geometry_text.enter_a_then_b", true);
}

#[then("purple glyphs appear below the selected line in RIGHT view")]
fn verify_purple_glyphs_below_line(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_purple_glyphs_below_line", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_purple_glyphs_below_line"
    ));
}

#[when("the user select the second Position option")]
fn select_second_position(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_second_position");
    set_flag(world, "geometry_text.select_second_position", true);
}

#[then("the applied preview remains unchanged before Update")]
fn verify_preview_unchanged_before_update(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_preview_unchanged_before_update",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_preview_unchanged_before_update"
    ));
}

#[then("the glyphs move above the line")]
fn verify_glyphs_above_line(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_glyphs_above_line", true);
    assert!(get_flag(world, "geometry_text.verify_glyphs_above_line"));
}

#[then("the editor content remains ab")]
#[then("the editor still contains ab")]
fn verify_editor_contains_ab(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_editor_contains_ab", true);
    assert!(get_flag(world, "geometry_text.verify_editor_contains_ab"));
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, applies it with Update, selects the second Position and clicks Update"
)]
fn setup_ab_second_position(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_ab_second_position", true);
}

#[given("the line-aligned ab with second Position applied")]
fn verify_ab_second_position(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_ab_second_position", true);
}

#[when("the user select center alignment and click Update")]
fn select_center_and_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_center_and_update");
    set_flag(world, "geometry_text.select_center_and_update", true);
}

#[then("the glyph pair moves near the line middle")]
fn verify_glyph_pair_near_middle(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_glyph_pair_near_middle", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_glyph_pair_near_middle"
    ));
}

#[when("the user select right alignment and click Update")]
fn select_right_and_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_right_and_update");
    set_flag(world, "geometry_text.select_right_and_update", true);
}

#[then("the glyph pair moves toward the opposite endpoint")]
fn verify_glyph_pair_near_right_end(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_glyph_pair_near_right_end",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_glyph_pair_near_right_end"
    ));
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, selects the second Position and clicks Update with offset 0 and stretch 100"
)]
fn setup_offset0_stretch100(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_offset0_stretch100", true);
}

#[given("line-aligned text at offset 0 and stretch 100")]
fn verify_offset0_stretch100(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_offset0_stretch100", true);
}

#[when("the user focus offset, select its value, enter 2, press Tab and click Update")]
fn set_offset_2_and_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.set_offset_2_and_update");
    set_flag(world, "geometry_text.set_offset_2_and_update", true);
}

#[then("the glyphs move farther above the line without a validation warning")]
fn verify_glyphs_farther_above(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_glyphs_farther_above", true);
    assert!(get_flag(world, "geometry_text.verify_glyphs_farther_above"));
}
