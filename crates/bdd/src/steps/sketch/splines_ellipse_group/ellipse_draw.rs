// SPDX-License-Identifier: GPL-2.0-only
//! The Ellipse command in the live window (#4430): the picks that the scenario names in sketch
//! coordinates, and clicks on the curve of an ellipse.

use super::super::{
    dimensions_group::annotation,
    pick::{self, Target},
    primitives_group::{rect_shape::CHANGE_TIME, rect_tool},
    shared_asserts::{active_sketch_entities, entity_points_cm},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};

type Place = [f64; 2];

const TOOL: &str = "Ellipse";
const PROMPTS: [&str; 3] = [
    "Select center of ellipse",
    "Select first axis point",
    "Select point on ellipse",
];
/// The names in the scenario state of the three picks, in millimeters.
const PICKS: [&str; 3] = [
    "ellipse.center_mm",
    "ellipse.axis_mm",
    "ellipse.perimeter_mm",
];
/// The place in the scenario state for the number of ellipses before the command.
const ELLIPSES_BEFORE: &str = "ellipses_before";
/// The visible area is this many times larger than the distance between two picks.
const AREA: f64 = 3.0;
/// The direction from the center to a pick that is not on a named point of the curve.
const BESIDE_AXIS: f64 = 0.7;

/// The size and the direction of an ellipse, in centimeters. The contract gives only its center.
#[derive(Clone, Copy, Debug)]
pub(super) struct Oval {
    pub(super) axis: Place,
    pub(super) radii: Place,
}

/// The radii of the ellipse along the axes in the fixtures `axis-…`, in centimeters.
pub(super) const INITIAL: Oval = level([0.638_325_49, 0.297_885_23]);
pub(super) const MAJOR_8: Oval = level([0.8, 0.297_885_23]);
pub(super) const BOTH_8_4: Oval = level([0.8, 0.4]);
/// The ellipse through the target points of `measured-pick-targets.opd`.
pub(super) const ROTATED: Oval = Oval {
    axis: [0.8, 0.6],
    radii: [0.757_95, 0.380_65],
};

const fn level(radii: Place) -> Oval {
    Oval {
        axis: [1.0, 0.0],
        radii,
    }
}

fn centers(world: &BddWorld) -> Vec<Place> {
    let rows = active_sketch_entities(world).into_iter();
    let ellipses = rows.filter(|row| row.kind == "ellipse");
    ellipses.map(|row| entity_points_cm(&row)[0]).collect()
}

fn named_pick(world: &BddWorld, number: usize) -> Option<Place> {
    let noted = world.sketch.kv.get(PICKS[number])?;
    let parts: Vec<f64> = noted
        .split(',')
        .filter_map(|part| part.parse().ok())
        .collect();
    let [x, y] = <Place>::try_from(parts).ok()?;
    Some([x / 10.0, y / 10.0])
}

/// Look at the picks that the scenario names, and start Ellipse from the list beside Circle.
pub(super) fn start(world: &mut BddWorld) {
    let center = named_pick(world, 0).expect("the center of the ellipse in the scenario");
    let axis = named_pick(world, 1).unwrap_or([center[0] + 1.0, center[1]]);
    let size = (axis[0] - center[0]).hypot(axis[1] - center[1]);
    pick::look_at_area(world, center, size * AREA);
    let count = centers(world).len().to_string();
    world.sketch.kv.insert(ELLIPSES_BEFORE.into(), count);
    rect_tool::choose_beside(world, "Circle", TOOL);
    asks_for(world, 0);
}

/// Click the pick `number` of the scenario: the center, the axis point, or the point on the curve.
pub(super) fn click(world: &mut BddWorld, number: usize) {
    let place = named_pick(world, number);
    let place = place.unwrap_or_else(|| panic!("{}: expected in the scenario", PICKS[number]));
    pick::click(world, Target::At(place));
}

/// The command waits for the pick `number`, and no warning is open.
pub(super) fn asks_for(world: &BddWorld, number: usize) {
    expect::status(world, &[PROMPTS[number]]);
    rect_tool::no_warning(world);
}

/// Start the command and click its first `count` picks.
pub(super) fn draw(world: &mut BddWorld, count: usize) {
    start(world);
    for number in 0..count {
        click(world, number);
        asks_for(world, (number + 1) % PICKS.len());
    }
}

/// The sketch has `count` more ellipses than before the command.
pub(super) fn added(world: &BddWorld, count: usize) {
    let before = world.sketch.kv.get(ELLIPSES_BEFORE);
    let before: usize = before.and_then(|count| count.parse().ok()).unwrap_or(0);
    let wanted = before + count;
    let settled = wait_for(CHANGE_TIME, || {
        (centers(world).len() == wanted).then_some(())
    });
    let found = centers(world);
    assert!(
        settled.is_some(),
        "ellipses: expected {wanted}, got {found:?}"
    );
}

/// The command ended without a new ellipse.
pub(super) fn ended_empty(world: &BddWorld) {
    expect::status(world, &["Ready"]);
    added(world, 0);
}

/// A place on the first ellipse of the sketch, away from its named points.
fn on_curve(world: &BddWorld, oval: Oval) -> Target {
    let center = *centers(world).first().expect("an ellipse in the sketch");
    let along = oval.radii[0] * BESIDE_AXIS.cos();
    let across = oval.radii[1] * BESIDE_AXIS.sin();
    let [x, y] = oval.axis;
    Target::At([
        center[0] + along * x - across * y,
        center[1] + along * y + across * x,
    ])
}

/// Look at the ellipse, which fills a third of the view.
fn look(world: &BddWorld, oval: Oval) {
    let center = *centers(world).first().expect("an ellipse in the sketch");
    pick::look_at_area(world, center, oval.radii[0] * 2.0 * AREA);
}

/// Open Measure and select the curve of the ellipse.
pub(super) fn measure(world: &mut BddWorld, oval: Oval) {
    super::super::dimensions_group::round_tool::leave(world);
    look(world, oval);
    super::super::measure_tool::open(world);
    pick::click(world, on_curve(world, oval));
}

/// Select the curve with General Dimension and click the place of the text.
pub(super) fn place_size(world: &mut BddWorld, oval: Oval) {
    look(world, oval);
    annotation::start_tool(world);
    pick::click(world, on_curve(world, oval));
    expect::status(world, &["Click the place of the text"]);
    annotation::place_text(world);
}
