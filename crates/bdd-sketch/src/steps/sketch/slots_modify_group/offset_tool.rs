// SPDX-License-Identifier: GPL-2.0-only
//! The Offset command in the live window (#4430): the pointer selects the source and the position,
//! the keys give the distance, and the menu of the right mouse button has the two switches.

use super::common;
use crate::{
    steps::{
        expect,
        sketch::{
            curve_format,
            dimensions_group::round_tool,
            measure_tool,
            pick::{self, Target},
            primitives_group::rect_tool,
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_bdd_core::steps::sketch::menu_covers;
use std::time::Duration;

type Place = [f64; 2];

pub(super) const LOOP_SELECT: &str = "Loop Select";
pub(super) const CONSTRAIN: &str = "Constrain Offset";
pub(super) const CONTINUE: &str = "Continue";
const TITLE: &str = "Offset";
const FIELD: &str = "Distance";
const ASKS_SOURCE: &str = "Select sketch curve or loop to offset";
const ASKS_CONTINUE: &str = "Continue to the offset position";
const ASKS_POSITION: &str = "Select the offset position";
/// The place outside the source circle that the scenarios name, in centimeters.
pub(super) const TARGET: Place = [-1.004_33, 0.0];
/// Most places of a visible curve have its color; the text of the distance can cover some.
const VISIBLE: f64 = 0.8;
/// A curve that is not there: other curves can cross some of its places.
const ABSENT: f64 = 0.2;
const PREVIEW_TIME: Duration = Duration::from_secs(3);
const CIRCLE_PARTS: usize = 24;
/// Two places nearer than this are one place, in centimeters.
const SAME_CM: f64 = 1.0e-4; // tol:test

/// Start Offset in a view of the full sketch. It asks for a source.
///
/// # Example
/// `offset_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Offset");
    asks_for_source(world);
}

/// Offset is active and has no source.
///
/// # Example
/// `offset_tool::asks_for_source(world)`
pub(super) fn asks_for_source(world: &BddWorld) {
    expect::status(world, &[ASKS_SOURCE]);
}

/// Offset has a source and waits for the position of the result.
///
/// # Example
/// `offset_tool::asks_for_position(world)`
pub(super) fn asks_for_position(world: &BddWorld) {
    expect::status(world, &[ASKS_POSITION]);
}

/// Offset has a single source curve and waits for Continue.
///
/// # Example
/// `offset_tool::asks_for_continue(world)`
pub(super) fn asks_for_continue(world: &BddWorld) {
    expect::status(world, &[ASKS_CONTINUE]);
}

/// Select `target` as the full source.
///
/// # Example
/// `offset_tool::select(world, Target::CirclePerimeter)`
pub(super) fn select(world: &mut BddWorld, target: Target) {
    pick::click(world, target);
    asks_for_position(world);
}

/// Open the menu of the active command at `at`.
///
/// # Example
/// `offset_tool::open_menu(world, Target::Empty)`
pub(super) fn open_menu(world: &mut BddWorld, at: Target) {
    pick::right_click(world, at);
    expect::menu_open(world, true);
    curve_format::menu_row(world, CONSTRAIN);
}

/// Close the menu with Escape; the command stays active.
///
/// # Example
/// `offset_tool::dismiss_menu(world)`
pub(super) fn dismiss_menu(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    expect::menu_open(world, false);
}

/// The open menu has these states of Loop Select and Constrain Offset.
///
/// # Example
/// `offset_tool::switches_are(world, [true, false])`
pub(super) fn switches_are(world: &BddWorld, [loops, constrained]: [bool; 2]) {
    for (name, on) in [(LOOP_SELECT, loops), (CONSTRAIN, constrained)] {
        let row = curve_format::menu_row(world, name);
        assert_eq!(row.checked, on, "menu row {name:?}: check mark");
    }
}

/// Open the menu, set the switch `name`, and see that the menu is closed.
///
/// # Example
/// `offset_tool::set_switch(world, offset_tool::LOOP_SELECT, false)`
pub(super) fn set_switch(world: &mut BddWorld, name: &str, on: bool) {
    open_menu(world, Target::Empty);
    if curve_format::menu_row(world, name).checked == on {
        dismiss_menu(world);
    } else {
        // Offset keeps the switches for the next use, thus a kept window gives them to the next
        // scenario, whose first Offset must take loops (#4405).
        world.shell.isolated_profile = true;
        curve_format::choose_row(world, name);
    }
}

/// Type `text` into the distance field, without Return.
///
/// # Example
/// `offset_tool::type_distance(world, "-2")`
pub(super) fn type_distance(world: &mut BddWorld, text: &str) {
    world.type_text(text).expect("type the distance");
    expect::field_value(world, FIELD, text);
}

/// The distance field shows the typed text in red.
///
/// # Example
/// `offset_tool::is_red(world, "-2")`
pub(super) fn is_red(world: &mut BddWorld, text: &str) {
    expect::field_value(world, FIELD, text);
    expect::red_text(world, FIELD);
}

/// The command refuses the distance: no result, no dialog, and it still waits for a position.
///
/// # Example
/// `offset_tool::is_refused(world)`
pub(super) fn is_refused(world: &mut BddWorld) {
    asks_for_position(world);
    no_warning(world);
    trace::is_unchanged(world);
}

/// No dialog is open apart from the panel of the command.
///
/// # Example
/// `offset_tool::no_warning(world)`
pub(super) fn no_warning(world: &BddWorld) {
    expect::no_dialog_except(world, &[TITLE]);
}

/// Replace the text of the field, which stays after a refusal, and press Return.
///
/// # Example
/// `offset_tool::replace_distance(world, "2 mm")`
pub(super) fn replace_distance(world: &mut BddWorld, text: &str) {
    rect_tool::replace_all(world, text);
}

/// End the command.
///
/// # Example
/// `offset_tool::leave(world)`
pub(super) fn leave(world: &mut BddWorld) {
    round_tool::leave(world);
    expect::panel_open(world, &[TITLE], false);
}

/// The centers and the radii of the circles, in the order of the sketch, in centimeters.
///
/// # Example
/// `let (center, radius) = offset_tool::circles(world)[0];`
pub(super) fn circles(world: &BddWorld) -> Vec<(Place, f64)> {
    let rows = common::active_sketch_entities(world).into_iter();
    let circles = rows.filter(|row| row.kind == "circle");
    circles
        .map(|row| (common::entity_points_cm(&row)[0], row.radius))
        .collect()
}

/// End the command, and measure the circle `number`.
///
/// # Example
/// `offset_tool::measure_circle(world, 1)`
pub(super) fn measure_circle(world: &mut BddWorld, number: usize) {
    leave(world);
    let all = circles(world);
    let found = all.get(number);
    let ([x, y], radius) = *found.unwrap_or_else(|| panic!("circle {number}: got only {all:?}"));
    measure_tool::select(world, &[Target::At([x + 0.6 * radius, y + 0.8 * radius])]);
}

/// Places all around the first circle at the distance `offset` outside of it.
fn around_circle(world: &BddWorld, offset: f64) -> Vec<Place> {
    let ([x, y], radius) = circles(world)[0];
    let size = radius + offset;
    let place = |part: usize| {
        // The pointer is at the right side.
        let turn = (part as f64 + 0.5) / CIRCLE_PARTS as f64 * std::f64::consts::TAU;
        [x + size * turn.cos(), y + size * turn.sin()]
    };
    (0..CIRCLE_PARTS).map(place).collect()
}

/// The view shows the circle through [`TARGET`], or it does not.
///
/// # Example
/// `offset_tool::circle_is_previewed(world, true)`
pub(super) fn circle_is_previewed(world: &mut BddWorld, shown: bool) {
    let ([x, _], radius) = circles(world)[0];
    let places = around_circle(world, TARGET[0] - x - radius);
    curve_is_visible(world, &places, shown);
}

/// The view shows a line between the two places, or it does not.
///
/// # Example
/// `offset_tool::line_is_visible(world, [[0.3, 0.0], [0.3, 1.0]], true)`
pub(super) fn line_is_visible(world: &mut BddWorld, [from, to]: [Place; 2], shown: bool) {
    let at = |part: usize| {
        let part = (part as f64 + 0.5) / CIRCLE_PARTS as f64;
        [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
    };
    let places: Vec<Place> = (0..CIRCLE_PARTS).map(at).collect();
    curve_is_visible(world, &places, shown);
}

/// The view shows a curve through `places`, or no curve. A menu can cover some of them.
///
/// # Example
/// `offset_tool::curve_is_visible(world, &places, true)`
pub(super) fn curve_is_visible(world: &mut BddWorld, places: &[Place], shown: bool) {
    let mut pixels = pick::pixels_at(world, places);
    pixels.retain(|at| !menu_covers(world, *at));
    assert!(
        pixels.len() * 3 > places.len(),
        "a menu covers most of {places:?}"
    );
    let mut share = 0.0;
    let settled = wait_for(PREVIEW_TIME, || {
        share = curve_format::drawn_share(world, &pixels);
        let fits = if shown {
            share >= VISIBLE
        } else {
            share <= ABSENT
        };
        fits.then_some(())
    });
    assert!(
        settled.is_some(),
        "curve at {:?}: expected visible = {shown}, but {share:.2} of it is drawn",
        places[0]
    );
}

/// The vertical lines from left to right, each from its lower end to its upper end.
///
/// # Example
/// `let right = offset_tool::upright_lines(world).pop();`
pub(super) fn upright_lines(world: &BddWorld) -> Vec<[Place; 2]> {
    let rows = common::active_sketch_entities(world).into_iter();
    let ends = rows
        .filter(|row| row.kind == "line")
        .filter_map(|row| <[Place; 2]>::try_from(common::entity_points_cm(&row)).ok());
    let mut upright: Vec<_> = ends
        .filter(|[from, to]| (from[0] - to[0]).abs() < SAME_CM)
        .map(|[from, to]| {
            if from[1] <= to[1] {
                [from, to]
            } else {
                [to, from]
            }
        })
        .collect();
    upright.sort_by(|a, b| a[0][0].total_cmp(&b[0][0]));
    upright
}

/// The right side of the closed profile.
///
/// # Example
/// `let [low, high] = offset_tool::right_side(world);`
pub(super) fn right_side(world: &BddWorld) -> [Place; 2] {
    let last = upright_lines(world).pop();
    last.expect("sketch: expected a vertical line")
}

/// A place on a line, away from its middle, its ends, and the text of a new distance.
///
/// # Example
/// `pick::click(world, offset_tool::on(offset_tool::right_side(world)))`
pub(super) fn on(line: [Place; 2]) -> Target {
    let [from, to] = line;
    Target::At([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * 0.75))
}

/// Start with the right side of the profile as the source.
///
/// # Example
/// `offset_tool::select_right_side(world)`
pub(super) fn select_right_side(world: &mut BddWorld) {
    let at = on(right_side(world));
    select(world, at);
}

/// The horizontal line that is not a side of the profile, and the oblique line, by their ends.
///
/// # Example
/// `let [level, oblique] = offset_tool::free_lines(world);`
pub(super) fn free_lines(world: &BddWorld) -> [[Place; 2]; 2] {
    let rows = common::active_sketch_entities(world).into_iter();
    let lines = rows.filter(|row| row.kind == "line");
    let lines = lines.filter_map(|row| <[Place; 2]>::try_from(common::entity_points_cm(&row)).ok());
    let lines: Vec<[Place; 2]> = lines.collect();
    let touches = |end: &Place, other: &[Place; 2]| other.iter().any(|at| near(*at, *end));
    let is_free = |line: &&[Place; 2]| {
        let mut others = lines.iter().filter(|other| other != line);
        !others.any(|other| line.iter().any(|end| touches(end, other)))
    };
    let free: Vec<_> = lines.iter().filter(is_free).copied().collect();
    let is_level = |[from, to]: &[Place; 2]| (from[1] - to[1]).abs() < SAME_CM;
    let (level, oblique): (Vec<_>, Vec<_>) = free.into_iter().partition(is_level);
    match (level.as_slice(), oblique.as_slice()) {
        ([level, ..], [oblique, ..]) => [*level, *oblique],
        other => {
            panic!("sketch: expected a free horizontal and a free oblique line, got {other:?}")
        }
    }
}

fn near(a: Place, b: Place) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < SAME_CM
}

/// The circle in the fixture has the center (-20, 0) mm and the radius 6 mm.
///
/// # Example
/// `offset_tool::has_source_circle(world)`
pub(super) fn has_source_circle(world: &BddWorld) {
    let all = circles(world);
    let is_source = |(center, radius): &(Place, f64)| {
        near(*center, [-2.0, 0.0]) && (radius - 0.6).abs() < SAME_CM
    };
    assert!(
        all.len() == 1 && all.iter().all(is_source),
        "source circle: expected the center (-2, 0) cm and the radius 0.6 cm, got {all:?}"
    );
}

/// The view shows `line` in the color of the selection, or in another one.
///
/// # Example
/// `offset_tool::is_picked(world, offset_tool::right_side(world), true)`
pub(super) fn is_picked(world: &mut BddWorld, line: [Place; 2], picked: bool) {
    pick::hover(world, Target::Empty);
    let [from, to] = line;
    let at = [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * 0.7);
    pick::has_selection_color(world, at, picked);
}
