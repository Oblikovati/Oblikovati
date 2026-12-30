// SPDX-License-Identifier: GPL-2.0-only
//! The patterns with which the Rectangular Pattern scenarios start (#4430). The places are those of
//! the fixtures in `fixtures/cad/sketch-pattern-rectangular`, in centimeters.

use super::{
    circular_preview::Look,
    ops,
    pattern_panel::{accept, cancel, edit},
    rectangular_tool::{
        Area, Axis, Grid, Place, Seed, Values, add_boundary, circle_near, create, is_shaded, looks,
        set_spacing, set_values, start, use_base_point,
    },
};
use crate::{
    steps::{
        expect,
        sketch::{
            measure_tool,
            pick::{self, Target},
            transforms_group::rotate_tool::set_option,
            view_colors,
        },
    },
    world::BddWorld,
};

pub(super) const ORIGIN: Place = [0.0; 2];
/// The large circle of `circular-boundary.opd`.
pub(super) const LARGE: Area = Area {
    outline: [-1.52, 2.02],
    inside: [-1.0, 0.5],
    beside: [3.5, -1.5],
};
/// The lower circle of `six-boundary.opd`.
pub(super) const LOWER: Area = Area {
    outline: [2.75, -2.8],
    inside: [2.75, -1.5],
    beside: [-0.5, -2.5],
};
/// The upper circle of `six-boundary.opd`.
pub(super) const UPPER: Area = Area {
    outline: [2.75, 9.0],
    inside: [2.75, 7.9],
    beside: [-0.5, -2.5],
};
/// The circle of `symmetric-boundary.opd`.
pub(super) const WIDE: Area = Area {
    outline: [1.0, -3.0],
    inside: [1.0, -2.2],
    beside: [5.0, -2.2],
};
/// The rectangle of `construction-boundaries.opd` and of `endpoint-boundaries.opd`.
pub(super) const RECTANGLE: Area = Area {
    outline: [-0.8, -2.0],
    inside: [-1.2, -1.2],
    beside: [3.4, 0.4],
};
/// The circle that crosses the rectangle of `construction-boundaries.opd`.
pub(super) const CROSSING: Area = Area {
    outline: [2.3, 0.0],
    inside: [2.15, 0.1],
    beside: [3.4, 0.4],
};
/// The circle around the origin of `endpoint-boundaries.opd`.
pub(super) const ROUND: Area = Area {
    outline: [2.5, 0.0],
    inside: [2.25, 0.4],
    beside: [3.4, 0.4],
};
/// The ends of the construction line of `endpoint-boundaries.opd`.
pub(super) const LINE_ENDS: [Place; 2] = [[0.5, 0.0], [1.5, 1.732]];
/// The separate seeds above the boundary of `six-boundary-earlier-seeds.opd`.
pub(super) const UPPER_SEEDS: [Place; 2] = [[-3.0, 7.0], [8.0, 7.0]];
const SYMMETRIC_SEEDS: [Place; 2] = [[-4.0, 7.0], [6.0, 7.0]];
const PRIOR_SEED: Place = [-6.0, 5.0];
/// The seed of `construction-boundaries.opd`.
const CROSSING_SEED: Place = [1.8, 0.0];

const FIVE_MM_ROWS: Option<(Axis, Values)> = Some((Axis::Y, ["2", "5"]));

const fn grid(columns: Values, rows: Option<(Axis, Values)>) -> Grid {
    Grid {
        seed: Seed::Circle(ORIGIN),
        columns: (Axis::X, columns),
        rows,
        fitted: false,
    }
}

pub(super) const TWO: Grid = grid(["2", "10"], None);
pub(super) const THREE_BY_TWO: Grid = grid(["3", "10"], FIVE_MM_ROWS);
pub(super) const FOUR_BY_TWO: Grid = grid(["4", "10"], FIVE_MM_ROWS);
/// The pattern of `circular-boundary.opd`.
pub(super) const FOUR_BY_TWO_WIDE: Grid = grid(["4", "10"], Some((Axis::Y, ["2", "10"])));
/// The pattern of the scenarios with six small circles.
pub(super) const SIX: Grid = grid(["6", "11"], None);

/// A pattern of one row of the circle near `seed`.
///
/// # Example
/// `rectangular_setups::row([8.0, 7.0], Axis::X, ["3", "100"], true)`
pub(super) const fn row(seed: Place, axis: Axis, values: Values, fitted: bool) -> Grid {
    Grid {
        seed: Seed::Circle(seed),
        columns: (axis, values),
        rows: None,
        fitted,
    }
}

/// The steps to the copies of [`SIX`] from `first` to `last`, without the seed.
///
/// # Example
/// `rectangular_setups::six_steps(1, 5)`
pub(super) fn six_steps(first: i32, last: i32) -> Vec<Place> {
    let steps = (first..=last).filter(|index| *index != 0);
    steps.map(|index| [f64::from(index) * 1.1, 0.0]).collect()
}

/// Start the pattern of `circular-boundary.opd` with its large circle as the boundary.
///
/// # Example
/// `rectangular_setups::start_in_large_circle(world)`
pub(super) fn start_in_large_circle(world: &mut BddWorld) {
    start(world, FOUR_BY_TWO_WIDE);
    add_boundary(world, LARGE);
}

/// Start the pattern of six circles in `area`, with the center of the seed as its base point.
///
/// # Example
/// `rectangular_setups::start_six(world, LOWER)`
pub(super) fn start_six(world: &mut BddWorld, area: Area) {
    start(world, SIX);
    add_boundary(world, area);
    use_base_point(world, ORIGIN);
}

/// Make the two fitted patterns of the upper seeds, and the pattern of six circles.
///
/// # Example
/// `rectangular_setups::create_three(world)`
pub(super) fn create_three(world: &mut BddWorld) {
    create_upper_pair(world);
    start_six(world, LOWER);
    accept(world);
}

/// Make the two fitted patterns of the upper seeds.
///
/// # Example
/// `rectangular_setups::create_upper_pair(world)`
pub(super) fn create_upper_pair(world: &mut BddWorld) {
    for seed in UPPER_SEEDS {
        create(world, row(seed, Axis::X, ["3", "100"], true));
    }
}

/// Make two patterns of the upper seeds of `symmetric-boundary.opd` and the pattern of six circles,
/// and open its editor.
///
/// # Example
/// `rectangular_setups::edit_bounded_six(world)`
pub(super) fn edit_bounded_six(world: &mut BddWorld) {
    for seed in SYMMETRIC_SEEDS {
        create(world, row(seed, Axis::X, ["2", "10"], false));
    }
    start_six(world, WIDE);
    accept(world);
    edit(world, 3);
}

/// As [`edit_bounded_six`], with copies on the two sides of the seed.
///
/// # Example
/// `rectangular_setups::edit_symmetric_six(world)`
pub(super) fn edit_symmetric_six(world: &mut BddWorld) {
    edit_bounded_six(world);
    set_option(world, "Direction 1 Symmetric", true);
    accept(world);
    edit(world, 3);
}

/// Make three patterns of the circle with its center near `seed`.
fn create_priors(world: &mut BddWorld, seed: Place) {
    for spacing in ["20", "30", "40"] {
        create(world, row(seed, Axis::X, ["2", spacing], false));
    }
}

/// Make the three earlier patterns of `construction-boundaries.opd`.
///
/// # Example
/// `rectangular_setups::create_crossing_priors(world)`
pub(super) fn create_crossing_priors(world: &mut BddWorld) {
    create_priors(world, CROSSING_SEED);
}

/// Make the patterns of `endpoint-boundaries.opd`, and open the editor of the fourth one.
///
/// # Example
/// `rectangular_setups::edit_line_pattern(world)`
pub(super) fn edit_line_pattern(world: &mut BddWorld) {
    create_priors(world, PRIOR_SEED);
    let line = Grid {
        seed: Seed::Construction,
        ..TWO
    };
    start(world, line);
    add_boundary(world, RECTANGLE);
    use_base_point(world, LINE_ENDS[0]);
    accept(world);
    edit(world, 4);
}

/// Make a pattern of the direction line of `nonassoc-measured.opd`, and then the pattern of its
/// circle along the line.
///
/// # Example
/// `rectangular_setups::create_along_line(world, ["3", "100"])`
pub(super) fn create_along_line(world: &mut BddWorld, values: Values) {
    create_of_line(world);
    create(world, row(ORIGIN, Axis::Y, values, true));
}

/// Make a pattern of the direction line of `nonassoc-measured.opd`.
///
/// # Example
/// `rectangular_setups::create_of_line(world)`
pub(super) fn create_of_line(world: &mut BddWorld) {
    let line = Grid {
        seed: Seed::Line(Axis::Y),
        ..row(ORIGIN, Axis::Y, ["2", "10"], false)
    };
    create(world, line);
}

/// Open the editor of the fitted pattern with a count of 2.5, refuse the count -2, and give 3.
///
/// # Example
/// `rectangular_setups::recover_count(world)`
pub(super) fn recover_count(world: &mut BddWorld) {
    create_along_line(world, ["2.5", "100"]);
    edit(world, 2);
    set_values(world, 1, ["-2", "100"]);
    ops::click_ui(world, "OK");
    dismiss_warning(world);
    ops::set_field(world, "Columns", "3");
}

/// As [`recover_count`], and then refuse the distance -10 with and without Fitted. The last message
/// stays open.
///
/// # Example
/// `rectangular_setups::refuse_distance(world)`
pub(super) fn refuse_distance(world: &mut BddWorld) {
    recover_count(world);
    set_spacing(world, 1, "-10");
    ops::click_ui(world, "OK");
    dismiss_warning(world);
    set_option(world, "Fitted", false);
    ops::click_ui(world, "OK");
}

/// Close the message about a value out of its range with Return.
///
/// # Example
/// `rectangular_setups::dismiss_warning(world)`
pub(super) fn dismiss_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["expected range"]);
    ops::tap_key(world, "Return");
    expect::text_absent(world, &["expected range"]);
}

/// Take the other end of the construction line as the base point of the open editor.
///
/// # Example
/// `rectangular_setups::change_to_last_end(world)`
pub(super) fn change_to_last_end(world: &mut BddWorld) {
    ops::click_ui(world, "Base Points");
    pick::look_at_sketch(world);
    pick::click(world, Target::At(LINE_ENDS[1]));
    expect::widget_enabled(world, &["OK"], true);
}

/// Make the three patterns, show the upper circle as one more boundary, and cancel that edit.
///
/// # Example
/// `rectangular_setups::cancel_upper_boundary(world)`
pub(super) fn cancel_upper_boundary(world: &mut BddWorld) {
    create_three(world);
    edit(world, 3);
    add_boundary(world, UPPER);
    is_shaded(world, UPPER);
    cancel(world);
}

/// The lower circle has the fill of the boundary, and the upper one has none.
///
/// # Example
/// `rectangular_setups::only_lower_is_shaded(world)`
pub(super) fn only_lower_is_shaded(world: &mut BddWorld) {
    is_shaded(world, LOWER);
    view_colors::is_not_filled(world, UPPER.inside, UPPER.beside);
}

/// The copies above and below the seed, along the oblique line, are in the view.
///
/// # Example
/// `rectangular_setups::three_rows_are_shown(world)`
pub(super) fn three_rows_are_shown(world: &mut BddWorld) {
    // The line goes one unit to the right and one and a half up.
    let length = 1.0_f64.hypot(1.5);
    let up = [1.0 / length, 1.5 / length];
    let rows = [ORIGIN, up, up.map(|part| -part)];
    looks(world, ORIGIN, &rows, Look::Copy);
}

/// Measure from the center of the circle nearest to the origin to the center of its copy, this
/// many centimeters above it.
///
/// # Example
/// `rectangular_setups::measure_centers(world, 5.0)`
pub(super) fn measure_centers(world: &mut BddWorld, up: f64) {
    pick::look_at_sketch(world);
    let ([x, y], _) = circle_near(world, ORIGIN);
    measure_tool::select(world, &[Target::At([x, y]), Target::At([x, y + up])]);
}
