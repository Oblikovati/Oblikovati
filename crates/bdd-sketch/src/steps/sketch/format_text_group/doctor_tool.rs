// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor in the live window (#4430). The pointer uses each control, and the picture shows
//! which curves have the green highlight.

use super::{
    super::{
        dimensions_group::line_tool,
        pick::{self, Target},
        shared::{click_ui, open_folded_tool},
        shared_asserts::{active_sketch_entities, entity_points_cm},
        widget_state,
    },
    construction_a::CONSTRUCTION,
    curve_format,
};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::{is_green, pictures_at},
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Place = [f64; 2];

const WIZARD: &str = "Sketch Doctor";
const CHOOSE_TESTS: &str = "Diagnose Sketch...";
const SELECT_PAGE: &str = "Select a problem to examine.";
pub(super) const TESTS: [&str; 5] = [
    "Redundant points",
    "Missing coincident constraints",
    "Overlapping curves",
    "Open loops",
    "Self-intersecting loops",
];
const PICTURE_TIME: Duration = Duration::from_secs(3);
/// Places along each curve that the picture must show.
const SAMPLES: usize = 40;
/// The ends of a curve have marks, and other curves start there.
const PARTS: [f64; 2] = [0.1, 0.9];
/// Marks of constraints can hide some places of a highlighted curve.
const HIGHLIGHTED: f64 = 0.8;
/// A highlighted curve can cross a curve that has no highlight.
const PLAIN: f64 = 0.15;

/// Open Sketch Doctor from the ribbon. It starts without problems.
///
/// # Example
/// `doctor_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    open_folded_tool(world, "Format", WIZARD);
    expect::text_shown(world, &[SELECT_PAGE]);
    expect::widget_enabled(world, &["Next"], false);
}

/// Open the list of the tests; all of them are checked.
///
/// # Example
/// `doctor_tool::open_tests(world)`
pub(super) fn open_tests(world: &mut BddWorld) {
    click_ui(world, CHOOSE_TESTS);
    expect::text_shown(world, &TESTS);
    widget_state::checked_boxes_are(world, TESTS.len());
}

/// Remove the check mark of each test that is not in `kept`.
///
/// # Example
/// `doctor_tool::keep_tests(world, &["Open loops"])`
pub(super) fn keep_tests(world: &mut BddWorld, kept: &[&str]) {
    for test in TESTS {
        if !kept.contains(&test) {
            click_ui(world, test);
        }
        expect::widget_checked(world, &[test], kept.contains(&test));
    }
}

/// Run the tests of the open list.
///
/// # Example
/// `doctor_tool::accept_tests(world)`
pub(super) fn accept_tests(world: &mut BddWorld) {
    click_ui(world, "OK");
    expect::text_shown(world, &[SELECT_PAGE]);
}

/// Open Sketch Doctor and run the tests `kept`.
///
/// # Example
/// `doctor_tool::diagnose(world, &doctor_tool::TESTS)`
pub(super) fn diagnose(world: &mut BddWorld, kept: &[&str]) {
    open(world);
    open_tests(world);
    keep_tests(world, kept);
    accept_tests(world);
}

/// Go to the page Examine of the selected problem.
///
/// # Example
/// `doctor_tool::examine(world)`
pub(super) fn examine(world: &mut BddWorld) {
    click_ui(world, "Next");
    expect::text_shown(world, &["Examine"]);
}

/// Go from Examine to Treat.
///
/// # Example
/// `doctor_tool::treat(world)`
pub(super) fn treat(world: &mut BddWorld) {
    click_ui(world, "Next");
    expect::text_shown(world, &["Treat", "Edit Sketch"]);
}

/// Close Sketch Doctor.
///
/// # Example
/// `doctor_tool::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    click_ui(world, "Cancel");
    is_closed(world);
}

/// No window is open, and no command is active.
///
/// # Example
/// `doctor_tool::is_closed(world)`
pub(super) fn is_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

/// The lines `green` have the highlight, and the other lines of the sketch have none.
///
/// # Example
/// `doctor_tool::green_lines_are(world, &[0, 1])`
pub(super) fn green_lines_are(world: &mut BddWorld, green: &[usize]) {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    assert!(count > 0, "sketch: expected lines");
    let mut shares = Vec::new();
    let settled = wait_for(PICTURE_TIME, || {
        shares = (0..count)
            .map(|number| green_share(world, number))
            .collect();
        let mut lines = shares.iter().enumerate();
        lines
            .all(|(number, share)| match green.contains(&number) {
                true => *share > HIGHLIGHTED,
                false => *share < PLAIN,
            })
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "highlight: expected on the lines {green:?} only, got the green parts {shares:?}"
    );
}

fn green_share(world: &mut BddWorld, number: usize) -> f64 {
    let [from, to] = line_tool::ends(world, number);
    let [first, last] = PARTS;
    let at = |index: usize| {
        let part = first + (last - first) * index as f64 / (SAMPLES - 1) as f64;
        [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
    };
    let places: Vec<Place> = (0..SAMPLES).map(at).collect();
    share_of_green(world, &places)
}

/// The part of `places`, in centimeters, that the picture shows in green.
///
/// # Example
/// `doctor_tool::share_of_green(world, &[[0.0, 0.0]])`
pub(super) fn share_of_green(world: &mut BddWorld, places: &[Place]) -> f64 {
    const AROUND: i16 = 1;
    let side = 2 * AROUND + 1;
    let pixels = pick::pixels_at(world, places).into_iter();
    let areas: Vec<_> = pixels
        .map(|[x, y]| [x - AROUND, y - AROUND, side, side])
        .collect();
    let pictures = pictures_at(world, &areas, side as usize);
    let green = pictures
        .iter()
        .filter(|colors| colors.iter().any(|it| is_green(*it)));
    green.count() as f64 / places.len() as f64
}

/// The number of the line that goes down to the right.
///
/// # Example
/// `let diagonal = doctor_tool::descending(world);`
pub(super) fn descending(world: &BddWorld) -> usize {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let goes_down = |number: &usize| {
        let [from, to] = line_tool::ends(world, *number);
        (to[0] - from[0]) * (to[1] - from[1]) < -SAME_CM
    };
    let found = (0..count).find(goes_down);
    found.expect("sketch: expected a line that goes down to the right")
}

/// Lengths in centimeters below this are zero.
const SAME_CM: f64 = 1.0e-6;
/// The number of the arc with the highlight has this name in the state of the scenario.
const GREEN_ARC: &str = "sketch_doctor_arc";

/// The lines without the descending diagonal.
///
/// # Example
/// `doctor_tool::green_lines_are(world, &doctor_tool::profile(world))`
pub(super) fn profile(world: &BddWorld) -> Vec<usize> {
    let diagonal = descending(world);
    (0..4).filter(|number| *number != diagonal).collect()
}

/// Change the descending diagonal to construction geometry, with the pointer and the ribbon.
///
/// # Example
/// `doctor_tool::convert_diagonal(world)`
pub(super) fn convert_diagonal(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let diagonal = descending(world);
    let target: Target = line_tool::curve(world, diagonal);
    curve_format::apply_and_clear(world, target, CONSTRUCTION);
    curve_format::line_is_broken(world, diagonal, true);
}

/// The number of the highest line of the bow-tie.
///
/// # Example
/// `let upper = doctor_tool::upper(world);`
pub(super) fn upper(world: &BddWorld) -> usize {
    let height = |number: &usize| {
        let [from, to] = line_tool::ends(world, *number);
        from[1] + to[1]
    };
    let lines = profile(world).into_iter();
    let highest = lines.max_by(|a, b| height(a).total_cmp(&height(b)));
    highest.expect("sketch: expected three lines")
}

/// The descending diagonal is construction geometry, and the other lines are not.
///
/// # Example
/// `doctor_tool::diagonal_is_construction(world)`
pub(super) fn diagonal_is_construction(world: &mut BddWorld) {
    let diagonal = descending(world);
    for number in 0..4 {
        curve_format::line_is_broken(world, number, number == diagonal);
    }
}

/// The information window asks the user to correct the problem, and nothing is green.
///
/// # Example
/// `doctor_tool::returns_to_sketch(world)`
pub(super) fn returns_to_sketch(world: &mut BddWorld) {
    expect::text_shown(world, &["Return To Sketch Environment", "manually"]);
    green_lines_are(world, &[]);
}

/// The centers and the radii of the arcs, in centimeters.
fn arcs(world: &BddWorld) -> Vec<(Place, f64)> {
    let rows = active_sketch_entities(world);
    let arcs = rows.iter().filter(|row| row.kind == "arc");
    arcs.map(|row| (entity_points_cm(row)[0], row.radius))
        .collect()
}

/// Places on the upper half of a circle. The arcs of `separated-arcs.opd` are such halves.
fn upper_half((center, radius): (Place, f64)) -> Vec<Place> {
    let [first, last] = PARTS;
    let at = |index: usize| {
        let part = first + (last - first) * index as f64 / (SAMPLES - 1) as f64;
        let (sin, cos) = (part * std::f64::consts::PI).sin_cos();
        [center[0] + radius * cos, center[1] + radius * sin]
    };
    (0..SAMPLES).map(at).collect()
}

/// Only one of the arcs has the highlight. The next steps can click it.
///
/// # Example
/// `doctor_tool::one_arc_is_green(world)`
pub(super) fn one_arc_is_green(world: &mut BddWorld) {
    let halves: Vec<_> = arcs(world).into_iter().map(upper_half).collect();
    let mut shares = Vec::new();
    let green = wait_for(PICTURE_TIME, || {
        shares = halves
            .iter()
            .map(|half| share_of_green(world, half))
            .collect();
        let green = shares.iter().position(|share| *share > HIGHLIGHTED)?;
        let plain = shares.iter().filter(|share| **share < PLAIN).count();
        (plain + 1 == shares.len()).then_some(green)
    });
    let green = green.unwrap_or_else(|| panic!("arcs: expected one green arc, got {shares:?}"));
    world.sketch.kv.insert(GREEN_ARC.into(), green.to_string());
}

/// The highest place of the arc that had the highlight, in centimeters.
///
/// # Example
/// `pick::click(world, Target::At(doctor_tool::noted_arc_top(world)))`
pub(super) fn noted_arc_top(world: &BddWorld) -> Place {
    let number = world
        .sketch
        .kv
        .get(GREEN_ARC)
        .and_then(|text| text.parse().ok());
    let number: usize = number.expect("arc: expected an earlier highlight");
    let (center, radius) = arcs(world)[number];
    [center[0], center[1] + radius]
}

/// Turn the wheel above the list of the problems to its end.
///
/// # Example
/// `doctor_tool::scroll_to_last(world)`
pub(super) fn scroll_to_last(world: &mut BddWorld) {
    const TURNS: i16 = -10;
    let nodes = world.query_widgets().expect("query widgets");
    let row = nodes.iter().find(|node| node.name.starts_with("Open loop"));
    let [x, y] = row
        .and_then(A11yNode::center)
        .expect("list: expected an open loop");
    world.scroll_at(x, y, TURNS).expect("turn the wheel");
}
