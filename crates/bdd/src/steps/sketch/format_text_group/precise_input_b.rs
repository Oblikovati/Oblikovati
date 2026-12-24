// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input: the coordinate modes, the triad, and the options (#4306, #4430).

use super::super::{
    measure_tool,
    pick::{self, Target},
    shared::click_ui,
};
use super::{ops, precise_tool as tool};
use crate::{steps::expect, world::BddWorld};
use cucumber::{gherkin::Step, given, then, when};

const MODE_LIST: &str = "Coordinate mode";
/// The rows of the scenario: the mode, the first field, the two inputs, and the place in mm.
const TRIALS: [(&str, &str, [&str; 2], [f64; 2]); 4] = [
    ("X and Y coordinate", "X", ["5", "6"], [5.0, 6.0]),
    (
        "Distance and X axis angle",
        "Distance",
        ["10", "45"],
        [7.071_067_811_865, 7.071_067_811_865],
    ),
    (
        "X coordinate and X axis angle",
        "X",
        ["8", "30"],
        [8.0, 4.618_802_153_517],
    ),
    (
        "Y coordinate and X axis angle",
        "Y",
        ["8", "60"],
        [4.618_802_153_517, 8.0],
    ),
];

#[when("I press Return")]
#[when("the user press Return")]
#[when("the user press Enter")]
fn press_return(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the Red value remains and no visible point is committed")]
fn red_remains(world: &mut BddWorld) {
    expect::field_value(world, "X", "a");
    expect::red_text(world, "X");
    tool::has_new_points(world, 0);
}

#[when("I press Escape and restart Point")]
#[when("the user press Escape and restart Point")]
fn escape_and_restart(world: &mut BddWorld) {
    // Escape in a field ends the typing, and the next one ends the command.
    ops::tap_key(world, "Escape");
    if tool::is_open(world) {
        ops::tap_key(world, "Escape");
    }
    tool::is_closed(world);
    tool::start(world);
}

#[then("Precise Input reopens with numeric fields")]
fn reopened_numeric(world: &mut BddWorld) {
    expect::panel_open(world, &[tool::WINDOW], true);
    tool::fields_are_empty(world);
}

#[when("the user open the coordinate-mode dropdown")]
fn open_modes(world: &mut BddWorld) {
    click_ui(world, MODE_LIST);
}

#[then("it offers X and Y coordinate")]
#[then("it offers X coordinate and X axis angle")]
#[then("it offers Y coordinate and X axis angle")]
#[then("it offers Distance and X axis angle")]
fn offers_modes(world: &mut BddWorld, step: &Step) {
    let mode = step.value.trim_start_matches("it offers ");
    expect::label_shown(world, mode);
}

/// The list is open at the start of this step.
#[when("the user create a point in each mode using the original triad and the following inputs")]
fn create_in_each_mode(world: &mut BddWorld) {
    for (number, (mode, first, typed, place)) in TRIALS.into_iter().enumerate() {
        if number > 0 {
            click_ui(world, MODE_LIST);
        }
        click_ui(world, mode);
        tool::enter(world, first, typed);
        tool::point_is_there(world, place, true);
    }
    tool::triad_is_at_start(world, true);
    tool::has_new_points(world, TRIALS.len());
}

#[when("the user measure each point in the specified sketch-plane fixture")]
fn measure_each(world: &mut BddWorld) {
    tool::leave(world);
    measure_tool::open(world);
}

#[then("Measure reports these global positions to 0.001 mm")]
fn positions_reported(world: &mut BddWorld, step: &Step) {
    let table = step.table.as_ref().expect("a table of positions");
    let rows = &table.rows[1..];
    assert_eq!(rows.len(), TRIALS.len(), "rows of the table");
    for (row, (mode, _, typed, place)) in rows.iter().zip(TRIALS) {
        let inputs = [&row[1], &row[2]].map(|cell| cell.trim_end_matches(" degrees"));
        assert_eq!((row[0].as_str(), inputs), (mode, typed));
        tool::measured_at(world, place, &row[3..6].join(", "));
    }
}

#[given("the sketch has one isolated line with a visible endpoint away from the origin")]
fn isolated_line(world: &mut BddWorld) {
    tool::line_end(world);
}

#[when("I activate Reposition Triad")]
#[when("the user activate Reposition Triad")]
fn activate_reposition(world: &mut BddWorld) {
    click_ui(world, "Reposition Triad");
    expect::status(world, &["Select the triad"]);
}

#[when("click the displayed origin then the isolated line endpoint")]
fn click_origin_then_end(world: &mut BddWorld) {
    let end = tool::line_end(world);
    pick::click(world, Target::At([0.0; 2]));
    expect::status(world, &["Select a point for the triad"]);
    pick::click(world, Target::At(end));
}

#[then("the triad visibly moves to that endpoint")]
fn triad_moved(world: &mut BddWorld) {
    tool::triad_is_at_start(world, false);
    let end = tool::line_end(world);
    let [wanted, shown] = [pick::pixel_at(world, end), tool::triad(world)];
    let gap = f64::from(wanted[0] - shown[0]).hypot(f64::from(wanted[1] - shown[1]));
    // tol:pixel the window rounds the place two times.
    assert!(gap < 3.0, "triad: expected {wanted:?}, got {shown:?}");
}

#[then("Select center point is restored")]
fn prompt_restored(world: &mut BddWorld) {
    expect::status(world, &["Select center point"]);
}

#[when("I choose Reset to Origin")]
#[when("the user choose Reset to Origin")]
fn choose_reset(world: &mut BddWorld) {
    click_ui(world, "Reset to Origin");
}

#[then("the triad returns to its prior origin position")]
fn triad_back(world: &mut BddWorld) {
    tool::triad_is_at_start(world, true);
}

#[when("I open toolbar options")]
#[when("the user open toolbar options")]
fn open_options(world: &mut BddWorld) {
    click_ui(world, "Options");
}

#[then("Pin Mini-Toolbar Position, Auto Fade and Close are listed")]
fn options_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade", "Close"]);
}

#[then("the toolbar and triad disappear while Point remains active")]
fn toolbar_gone(world: &mut BddWorld) {
    tool::only_tool_is_open(world);
}

#[then("Point ends and Ready is displayed")]
fn point_ended(world: &mut BddWorld) {
    tool::is_closed(world);
}
