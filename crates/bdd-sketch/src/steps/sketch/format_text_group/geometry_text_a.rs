// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306, #4430).

use super::{
    ops,
    path_text_ink::{self as ink, ARC_TEXT, Ink, NEAR_END},
    path_text_tool::{self as tool, Path},
};
use crate::{
    steps::{
        expect,
        sketch::{
            panel_checks,
            pick::{self, Target},
            view_colors::{Color, PURPLE, RED},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::{f64::consts::PI, time::Duration};

/// The oblique line has the length 3.16.
const FULL_OBLIQUE: f64 = 2.8;
/// The color that the window shows for a new text.
const NEW_TEXT: Color = [148, 87, 235];
const PICTURE_TIME: Duration = Duration::from_millis(500);
const STATES: &str = "places of the arc text";

/// The letters start at the start of the arc.
fn is_at_arc_start(letters: &Ink) -> bool {
    letters.along[0] < NEAR_END
}

/// The letters start at the end of the arc, which is half of a circle with the radius 2.
fn is_at_arc_end(letters: &Ink) -> bool {
    letters.along[1] > 2.0 * PI - NEAR_END
}

/// The end of the arc where the text starts now: "start", "end", or "none" without a text.
fn arc_state(world: &mut BddWorld) -> &'static str {
    // The picture changes some frames after the key.
    std::thread::sleep(PICTURE_TIME);
    match ink::find(world, Path::Arc, PURPLE) {
        None => "none",
        Some(letters) if is_at_arc_start(&letters) => "start",
        Some(letters) if is_at_arc_end(&letters) => "end",
        Some(letters) => panic!("letters: expected at an end of the arc, got {letters:?}"),
    }
}

fn keep_states(world: &mut BddWorld, seen: [&str; 3]) {
    world.sketch.kv.insert(STATES.into(), seen.join(" "));
}

fn states_are(world: &BddWorld, wanted: [&str; 3]) {
    let seen = world
        .sketch
        .kv
        .get(STATES)
        .expect("the states of the step before");
    assert_eq!(
        *seen,
        wanted.join(" "),
        "places of the arc text after each key"
    );
}

#[given(
    regex = r"^a (?:disposable )?copy of `(fixtures/cad/geometry-text/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited in RIGHT view$"
)]
fn open_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    ops::open_fixture_on_sketch(world, &fixture, &sketch_name);
    ops::set_view_orientation(world, "RIGHT");
}

#[given("an editable sketch with an eligible line or arc path")]
fn editable_sketch_with_path(world: &mut BddWorld) {
    for (kind, count) in [("line", 2), ("arc", 1)] {
        expect::sketch_has(world, kind, count);
    }
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA, applies it with Update, selects the second Direction, and applies it with Update"
)]
fn setup_arc_rea_reversed(world: &mut BddWorld) {
    ink::apply_new(world, Path::Arc, "REA");
    tool::choose(world, "Direction 2");
    tool::update(world);
    ink::settles(world, ARC_TEXT, "at the end of the arc", is_at_arc_end);
}

#[given("REA follows the selected arc after Update")]
fn verify_rea_on_arc(world: &mut BddWorld) {
    tool::holds(world, "REA");
    tool::has_texts(world, 1);
    ink::is_there(world, Path::Arc, PURPLE);
}

#[given("the second Direction has been applied with Update")]
fn verify_second_direction_applied(world: &mut BddWorld) {
    expect::radio_chosen(world, "Direction 2");
    ink::settles(world, ARC_TEXT, "at the end of the arc", is_at_arc_end);
}

#[when("the user select the first Direction and click OK")]
fn select_first_direction_and_ok(world: &mut BddWorld) {
    tool::choose(world, "Direction 1");
    tool::close(world, "OK");
}

#[then("the first Direction is applied and the dialog closes to Ready")]
fn verify_first_direction_applied_and_ready(world: &mut BddWorld) {
    tool::is_closed(world);
    ink::settles(world, ARC_TEXT, "at the start of the arc", is_at_arc_start);
}

#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
fn setup_red_text_then_start_again(world: &mut BddWorld) {
    tool::open_on(world, Path::Oblique);
    tool::write(world, "ab");
    tool::make_red(world);
    tool::close(world, "OK");
    ink::is_there(world, Path::Oblique, RED);
    tool::start(world);
}

#[given("Geometry Text is waiting for alignment geometry")]
fn verify_waiting_for_path(world: &mut BddWorld) {
    tool::waits_for_path(world);
}

#[when("the user double-click the existing red text glyph")]
fn double_click_existing_red_glyph(world: &mut BddWorld) {
    let letters = ink::noted(world);
    pick::double_click(world, Target::At(letters.place));
}

#[then("no Geometry Text dialog opens and path selection remains active")]
fn verify_no_dialog_and_path_active(world: &mut BddWorld) {
    world.settle_input();
    tool::waits_for_path(world);
}

#[when("the user click the upper arc")]
fn click_upper_arc(world: &mut BddWorld) {
    tool::pick_path(world, Path::Arc);
}

#[then("an empty Geometry Text dialog opens for that arc")]
fn verify_empty_arc_dialog(world: &mut BddWorld) {
    tool::holds(world, "");
    expect::field_enabled(world, "Start Angle", true);
    pick::target_has_selection_color(world, Path::Arc.target(), true);
}

#[given("the user starts Geometry Text and selects the upper horizontal line")]
fn start_and_select_horizontal(world: &mut BddWorld) {
    tool::open_on(world, Path::Level);
}

#[given("the upper horizontal path is selected for new Geometry Text")]
fn verify_horizontal_selected_for_new(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Path::Level.target(), true);
    tool::has_texts(world, 0);
}

#[when("the user enter y and click Cancel before Update")]
fn enter_y_and_cancel(world: &mut BddWorld) {
    tool::write(world, "y");
    tool::close(world, "Cancel");
}

#[then("the dialog closes without retaining the new y")]
fn verify_closed_without_y(world: &mut BddWorld) {
    tool::is_closed(world);
    tool::has_texts(world, 0);
    ink::is_absent(world, Path::Level);
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA and clicks Update, selects the second Direction and clicks Update, then selects the first Direction and accepts with OK in this session"
)]
fn setup_three_arc_history_steps(world: &mut BddWorld) {
    setup_arc_rea_reversed(world);
    select_first_direction_and_ok(world);
}

#[given("the arc workflow has initial and reversed Update states and a final accepted direction")]
fn verify_arc_three_states_ready(world: &mut BddWorld) {
    verify_first_direction_applied_and_ready(world);
    tool::has_texts(world, 1);
}

#[when("the user press Ctrl+Z three times with a reference after each key")]
fn press_ctrl_z_three_times(world: &mut BddWorld) {
    let seen = [0, 1, 2].map(|_| {
        ops::undo(world);
        arc_state(world)
    });
    keep_states(world, seen);
}

#[then("the reversed state and initial state and absence of arc text appear in order")]
fn verify_undo_order(world: &mut BddWorld) {
    states_are(world, ["end", "start", "none"]);
}

#[when("the user press Ctrl+Y three times with a reference after each key")]
fn press_ctrl_y_three_times(world: &mut BddWorld) {
    let seen = [0, 1, 2].map(|_| {
        ops::redo(world);
        arc_state(world)
    });
    keep_states(world, seen);
}

#[then("those applied states are restored in order")]
fn verify_redo_order(world: &mut BddWorld) {
    states_are(world, ["start", "end", "start"]);
}

#[given(
    "the user creates Geometry Text ab followed by a degree symbol on the oblique line, selects Fit Text, applies red formatting and accepts it"
)]
fn setup_red_fitted_ab_degree(world: &mut BddWorld) {
    tool::open_on(world, Path::Oblique);
    tool::write(world, "ab");
    tool::add_degree(world, "ab");
    tool::turn_on(world, "Fit Text");
    tool::make_red(world);
    tool::close(world, "OK");
}

#[given("red fitted ab-degree text exists on the oblique line")]
fn verify_red_fitted_exists(world: &mut BddWorld) {
    tool::has_texts(world, 1);
    ink::settles(
        world,
        (Path::Oblique, RED),
        "along the full line",
        |letters| letters.width() > FULL_OBLIQUE,
    );
}

#[when("the user start Geometry Text and select the new upper arc")]
fn start_and_select_upper_arc(world: &mut BddWorld) {
    tool::open_on(world, Path::Arc);
}

#[then("the editor is empty with OK and Update disabled")]
fn verify_empty_disabled_ok_update(world: &mut BddWorld) {
    tool::holds(world, "");
    tool::can_apply(world, false);
}

#[then("it shows Tahoma size 3.05 mm and purple color")]
fn verify_default_font_size_color(world: &mut BddWorld) {
    expect::field_value(world, "Font", "Tahoma");
    expect::field_value(world, "Size", "3.05 mm");
    tool::swatch_is(world, NEW_TEXT);
}

#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
fn verify_default_layout_fields(world: &mut BddWorld) {
    panel_checks::number_is(world, "Offset", 0.0);
    panel_checks::number_is(world, "Stretch", 100.0);
    expect::radio_chosen(world, "Direction 1");
    expect::radio_chosen(world, "Position 1");
}

#[then("Start Angle zero is enabled")]
fn verify_start_angle_zero_enabled(world: &mut BddWorld) {
    panel_checks::number_is(world, "Start Angle", 0.0);
    expect::field_enabled(world, "Start Angle", true);
}

#[given("an editable sketch and an oblique line without Geometry Text")]
fn verify_oblique_without_text(world: &mut BddWorld) {
    tool::has_texts(world, 0);
    tool::look(world);
    ink::is_absent(world, Path::Oblique);
}

#[when("the user start Geometry Text and select the fixture oblique line")]
fn start_and_select_oblique(world: &mut BddWorld) {
    tool::open_on(world, Path::Oblique);
}

#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
fn verify_empty_dialog_line(world: &mut BddWorld) {
    tool::holds(world, "");
    tool::can_apply(world, false);
}

#[then("Start Angle is disabled for this line path")]
fn verify_start_angle_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Start Angle", false);
}

#[when("the user focus the editor and type x")]
fn focus_and_type_x(world: &mut BddWorld) {
    tool::write(world, "x");
}

#[then("OK and Update become enabled")]
fn verify_ok_update_enabled(world: &mut BddWorld) {
    tool::can_apply(world, true);
}

#[when("the user click Update")]
fn step_click_update(world: &mut BddWorld) {
    tool::update(world);
}

#[then("x appears along the line while the dialog stays open")]
fn verify_x_on_line_dialog_open(world: &mut BddWorld) {
    tool::holds(world, "x");
    tool::has_texts(world, 1);
    ink::is_there(world, Path::Oblique, PURPLE);
}
