// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306, #4430).

use super::{
    ops,
    path_text_ink::{self as ink, LEVEL_LENGTH, LEVEL_TEXT, NEAR_END},
    path_text_tool::{self as tool, Path},
};
use crate::{
    steps::{
        expect,
        sketch::{
            pick,
            view_colors::{PURPLE, RED},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates purple fitted ab text on the horizontal line, then applies Bold, Italic, Underline, 6.10 mm size and red color with Update while leaving the editor open"
)]
fn setup_purple_then_red_update(world: &mut BddWorld) {
    ink::create_fitted_ab(world);
    tool::format_red(world);
    tool::update(world);
}

#[given("the combined red formatting was applied with Update")]
fn verify_combined_red_applied(world: &mut BddWorld) {
    ink::is_large_and_red(world);
}

#[then("the formatted Geometry Text remains at Ready")]
fn verify_formatted_remains_ready(world: &mut BddWorld) {
    tool::is_closed(world);
    ink::is_still(world, Path::Level, RED);
}

#[then("the prior smaller purple glyphs return")]
fn verify_prior_purple_glyphs(world: &mut BddWorld) {
    let red = ink::noted(world);
    ink::settles(world, LEVEL_TEXT, "smaller purple letters", |letters| {
        letters.height() < 0.8 * red.height()
    });
    assert_eq!(ink::find(world, Path::Level, RED), None, "red letters");
    tool::has_texts(world, 1);
}

#[then("the red formatted glyphs return")]
fn verify_red_glyphs_returned(world: &mut BddWorld) {
    ink::is_large_and_red(world);
}

#[then("the solver count remains 47 dimensions needed")]
fn verify_solver_count_unchanged(world: &mut BddWorld) {
    expect::dimensions_needed(world, 47);
}

#[given(
    "the user creates ab Geometry Text on the horizontal line, accepts it, reopens it and places the caret at the end"
)]
fn setup_reopened_ab_caret_end(world: &mut BddWorld) {
    ink::apply_new(world, Path::Level, "ab");
    tool::close(world, "OK");
    let letters = ink::noted(world);
    tool::reopen_at(world, letters.place);
    tool::focus(world);
    ops::tap_key(world, "End");
}

#[given("the reopened editor contains ab with the caret at its end")]
fn verify_reopened_ab_end(world: &mut BddWorld) {
    tool::holds(world, "ab");
}

#[when("the user open the font list and choose Times New Roman")]
fn choose_times_new_roman(world: &mut BddWorld) {
    tool::choose_row(world, "Font", "Times New Roman");
    expect::field_value(world, "Font", "Times New Roman");
}

#[when("the user open the symbol palette and choose degree")]
fn choose_degree_symbol(world: &mut BddWorld) {
    tool::choose_row(world, "Symbol", "Degree");
}

#[then("the editor contains ab followed by degree")]
fn verify_editor_ab_degree(world: &mut BddWorld) {
    tool::holds(world, tool::AB_DEGREE);
}

#[then("the canvas retains its prior text until Update")]
fn verify_canvas_still_ab(world: &mut BddWorld) {
    ink::is_still(world, Path::Level, PURPLE);
}

#[then("the degree is included in the on-path rendering")]
fn verify_degree_rendered(world: &mut BddWorld) {
    let before = ink::noted(world);
    ink::settles(world, LEVEL_TEXT, "one more letter", |letters| {
        letters.along[1] > before.along[1] + ink::STILL
    });
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab and applies it with Update while leaving the editor open"
)]
fn setup_ab_on_horizontal_open(world: &mut BddWorld) {
    ink::apply_new(world, Path::Level, "ab");
}

#[given("applied Geometry Text follows the upper horizontal line")]
fn verify_on_horizontal_line(world: &mut BddWorld) {
    ink::is_there(world, Path::Level, PURPLE);
    ink::is_absent(world, Path::Oblique);
}

#[when("the user activate Geometry and select the separate oblique line")]
fn activate_geometry_and_pick_oblique(world: &mut BddWorld) {
    tool::replace_path(world, Path::Oblique);
}

#[then("the new line is highlighted and the text remains on the old path")]
fn verify_oblique_highlighted_text_on_old(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Path::Oblique.target(), true);
    pick::target_has_selection_color(world, Path::Level.target(), false);
    ink::is_still(world, Path::Level, PURPLE);
}

#[then("the existing text relocates to the oblique line")]
fn verify_relocated_to_oblique(world: &mut BddWorld) {
    ink::is_there(world, Path::Oblique, PURPLE);
    ink::is_absent(world, Path::Level);
    tool::has_texts(world, 1);
}

#[given("the sketch reports 47 dimensions needed")]
fn verify_47_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 47);
}

#[when("the user select Geometry Text and its upper horizontal line")]
fn select_geometry_text_and_horizontal(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
}

#[then("the empty Geometry-Text editor disables OK and Update")]
fn verify_empty_disables_ok_update(world: &mut BddWorld) {
    tool::holds(world, "");
    tool::can_apply(world, false);
}

#[then("Start Angle is unavailable for the selected line")]
fn verify_start_angle_unavailable(world: &mut BddWorld) {
    expect::field_enabled(world, "Start Angle", false);
}

#[when("the user focus the editor and enter a then b separately")]
fn enter_a_then_b(world: &mut BddWorld) {
    tool::write(world, "ab");
}

#[then("purple glyphs appear below the selected line in RIGHT view")]
fn verify_purple_glyphs_below_line(world: &mut BddWorld) {
    ink::settles(world, LEVEL_TEXT, "below the line", |letters| {
        letters.away[1] < ink::STILL
    });
}

#[when("the user select the second Position option")]
fn select_second_position(world: &mut BddWorld) {
    tool::choose(world, "Position 2");
}

#[then("the applied preview remains unchanged before Update")]
fn verify_preview_unchanged_before_update(world: &mut BddWorld) {
    ink::is_still(world, Path::Level, PURPLE);
}

#[then("the glyphs move above the line")]
fn verify_glyphs_above_line(world: &mut BddWorld) {
    ink::settles(world, LEVEL_TEXT, "above the line", |letters| {
        letters.away[0] > -ink::STILL
    });
}

#[then("the editor content remains ab")]
#[then("the editor still contains ab")]
fn verify_editor_contains_ab(world: &mut BddWorld) {
    tool::holds(world, "ab");
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, applies it with Update, selects the second Position and clicks Update"
)]
fn setup_ab_second_position(world: &mut BddWorld) {
    ink::apply_new(world, Path::Level, "ab");
    tool::choose(world, "Position 2");
    tool::update(world);
}

#[given("the line-aligned ab with second Position applied")]
fn verify_ab_second_position(world: &mut BddWorld) {
    ink::settles(
        world,
        LEVEL_TEXT,
        "above the start of the line",
        |letters| letters.away[0] > -ink::STILL && letters.along[0] < NEAR_END,
    );
}

#[when("the user select center alignment and click Update")]
fn select_center_and_update(world: &mut BddWorld) {
    tool::choose(world, "Center");
    tool::update(world);
}

#[then("the glyph pair moves near the line middle")]
fn verify_glyph_pair_near_middle(world: &mut BddWorld) {
    ink::settles(world, LEVEL_TEXT, "at the middle of the line", |letters| {
        (letters.middle() - 0.5 * LEVEL_LENGTH).abs() < NEAR_END
    });
}

#[when("the user select right alignment and click Update")]
fn select_right_and_update(world: &mut BddWorld) {
    tool::choose(world, "Right");
    tool::update(world);
}

#[then("the glyph pair moves toward the opposite endpoint")]
fn verify_glyph_pair_near_right_end(world: &mut BddWorld) {
    ink::settles(world, LEVEL_TEXT, "at the end of the line", |letters| {
        (letters.along[1] - LEVEL_LENGTH).abs() < NEAR_END
    });
}

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, selects the second Position and clicks Update with offset 0 and stretch 100"
)]
fn setup_offset0_stretch100(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
    tool::write(world, "ab");
    tool::choose(world, "Position 2");
    tool::has_layout(world, 0.0, 100.0);
    tool::update(world);
}

#[given("line-aligned text at offset 0 and stretch 100")]
fn verify_offset0_stretch100(world: &mut BddWorld) {
    tool::has_layout(world, 0.0, 100.0);
    ink::settles(world, LEVEL_TEXT, "above the line", |letters| {
        letters.away[0] > -ink::STILL
    });
}

#[when("the user focus offset, select its value, enter 2, press Tab and click Update")]
fn set_offset_2_and_update(world: &mut BddWorld) {
    tool::fill(world, "Offset", "2");
    tool::update(world);
}

#[then("the glyphs move farther above the line without a validation warning")]
fn verify_glyphs_farther_above(world: &mut BddWorld) {
    expect::text_absent(world, &["out of the expected range"]);
    let before = ink::noted(world);
    ink::settles(world, LEVEL_TEXT, "2 mm farther above", |letters| {
        (letters.away[0] - before.away[0] - 0.2).abs() <= ink::STILL
    });
}
