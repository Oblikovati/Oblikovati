// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 11) (#4306).

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
    rectangular_setups::{self as setups, ORIGIN},
    rectangular_tool::{self as tool, Axis, Seed},
};
use crate::{
    steps::{
        expect,
        sketch::{
            panel_checks,
            pick::{self},
            shared, trace,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Save is clicked and replacement of the backed-up fixture is confirmed")]
fn when_save_confirmed(world: &mut BddWorld) {
    ops::click_ui(world, "Save");
    ops::click_ui(world, "Yes");
}

#[then("the save dialogs close and the document tab displays the saved name")]
fn then_saved_name_displayed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::text_shown(world, &[".opd"]);
}

#[when("the document-window Close button is clicked")]
fn when_close_document(world: &mut BddWorld) {
    ops::click_ui(world, "Close");
}

#[then("the MCAD Software Home appears")]
fn then_home_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Home", "Recent"]);
}

#[when("the saved part Recent row is selected and Open Selected clicked")]
fn when_reopen_from_recent(world: &mut BddWorld) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the file of the saved document");
    let name = path.file_name().expect("the name of the file");
    let name = name.to_string_lossy().into_owned();
    ops::click_ui(world, &name);
    ops::click_ui(world, "Open Selected");
}

#[then("the document opens and the saved sketch can be edited")]
fn then_reopened_sketch_editable(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    expect::status(world, &["Ready"]);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, finishes the sketch, saves and closes the working native document, reopens it and edits Sketch1"
)]
fn given_p1_p2_p3_save_reopen(world: &mut BddWorld) {
    setups::create_three(world);
    shared::finish_and_save(world);
    shared::close_and_reopen(world, "Sketch1");
}

#[given("the fixture has been saved, closed and reopened")]
fn given_assert_reopened_p1_p2_p3(world: &mut BddWorld) {
    expect::browser_rows(
        world,
        &["Rectangular Pattern2", "Rectangular Pattern3"],
        true,
    );
}

#[when("Pattern2 Edit Pattern is opened and options expanded")]
fn when_open_p2_expanded(world: &mut BddWorld) {
    pattern_panel::edit(world, 2);
}

#[then("Direction 1 shows count 3 ul and distance 100.000 mm")]
fn then_p2_shows_3_100(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 3.0);
    panel_checks::number_is(world, "Column spacing", 100.0);
}

#[then("Direction 2 fields remain disabled with no direction selected")]
fn then_dir2_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
}

#[then("the dialog closes and three large circles remain visible")]
fn then_closes_three_large_circles(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    tool::looks(
        world,
        setups::UPPER_SEEDS[1],
        &[ORIGIN, [5.0, 0.0], [10.0, 0.0]],
        Look::Copy,
    );
}

#[when("Pattern3 Edit Pattern is opened and options expanded")]
fn when_open_p3_expanded(world: &mut BddWorld) {
    pattern_panel::edit(world, 3);
}

#[then("Include using occurrence base points remains selected")]
fn then_bp_remains_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, BASE_POINTS);
}

#[then("the lower circle boundary is shaded with six occurrence center markers visible")]
fn then_lower_shaded_six_markers(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LOWER);
    tool::has_markers(world, ORIGIN, &setups::six_steps(1, 5));
}

#[then("Associative remains checked and Fitted remains cleared")]
fn then_assoc_checked_fitted_cleared(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[then("the dialog closes with the six small circles visible")]
fn then_closes_six_small_visible(world: &mut BddWorld) {
    expect::panel_open(world, &[RECTANGULAR], false);
    tool::looks(world, ORIGIN, &setups::six_steps(1, 5), Look::Copy);
}

#[given(
    "the user opens Rectangular Pattern and selects the small seed circle, horizontal direction and lower circular Boundary"
)]
fn given_open_six_boundary_select_all(world: &mut BddWorld) {
    tool::open(world);
    tool::pick_seed(world, Seed::Circle(ORIGIN));
    tool::pick_direction(world, 1, Axis::X);
    tool::add_boundary(world, setups::LOWER);
}

#[given("the later separate circle seed and boundary in clear lower canvas")]
fn given_later_seed_and_boundary(world: &mut BddWorld) {
    tool::is_shaded(world, setups::LOWER);
}

#[when("the horizontal reference is used for Direction 1 with count 6 and spacing 11 mm")]
fn when_horiz_6_11(world: &mut BddWorld) {
    tool::set_values(world, 1, ["6", "11"]);
}

#[when("the seed center is selected for occurrence-base-point inclusion")]
fn when_seed_center_base_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    tool::use_base_point(world, ORIGIN);
}

#[when("OK is clicked with Associative checked and Fitted cleared")]
fn when_ok_assoc_not_fitted(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
    pattern_panel::accept(world);
}

#[then("a pattern entry and six small circles including the seed appear")]
fn then_pattern_and_six_small(world: &mut BddWorld) {
    trace::has_new(world, "circle", 5);
    expect::browser_rows(world, &["Rectangular Pattern1"], true);
    tool::looks(world, ORIGIN, &setups::six_steps(1, 5), Look::Copy);
}

#[when("creation is undone and redone after a cancelled inspection")]
fn when_cancel_inspect_undo_redo(world: &mut BddWorld) {
    pattern_panel::edit(world, 1);
    pattern_panel::cancel(world);
    ops::undo(world);
    trace::went_away(world);
    expect::browser_rows(world, &["Rectangular Pattern1"], false);
    ops::redo(world);
}
