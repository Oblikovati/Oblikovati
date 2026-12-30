// SPDX-License-Identifier: GPL-2.0-only
//! The Rectangular Pattern command in the live window (#4430). The pointer selects the geometry,
//! the directions, and the boundary, and the keys give the values.

use super::{
    circular_preview::{Look, has_look},
    ops,
    pattern_panel::{self, BASE_POINTS, RECTANGULAR},
};
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::line_tool,
            panel_checks,
            pick::{self, Target},
            shared_asserts::{active_sketch_entities, distance, entity_points_cm},
            transforms_group::rotate_tool::set_option,
            view_colors,
        },
    },
    world::BddWorld,
};

pub(super) type Place = [f64; 2];
/// A count, and a distance in millimeters, as the user types them.
pub(super) type Values = [&'static str; 2];

/// The names of the count and of the distance of each direction.
const FIELDS: [[&str; 2]; 2] = [["Columns", "Column spacing"], ["Rows", "Row spacing"]];
/// A line below this part of its length is along an axis.
const STRAIGHT: f64 = 1.0e-6;
/// Two places below this distance, in centimeters, are equal.
const SAME_PLACE: f64 = 1.0e-6;
/// The view for a click on a circle, in radii: its center and its outline are far apart.
const CLOSE_VIEW: f64 = 16.0;

/// The direction of a line in the sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    X,
    Y,
    Oblique,
}

/// The geometry that a pattern copies.
#[derive(Clone, Copy, Debug)]
pub(super) enum Seed {
    /// The circle with its center nearest to this place, in centimeters.
    Circle(Place),
    Line(Axis),
    Construction,
}

/// A pattern as the user makes it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grid {
    pub seed: Seed,
    pub columns: (Axis, Values),
    pub rows: Option<(Axis, Values)>,
    pub fitted: bool,
}

/// A boundary: a place on its outline, one in it without curves, and one out of each area.
#[derive(Clone, Copy, Debug)]
pub(super) struct Area {
    pub outline: Place,
    pub inside: Place,
    pub beside: Place,
}

/// Start Rectangular Pattern and wait for its panel.
///
/// # Example
/// `rectangular_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_command(world, "Sketch.RectangularPattern");
    expect::panel_open(world, &[RECTANGULAR], true);
}

/// Click the geometry that the pattern copies.
///
/// # Example
/// `rectangular_tool::pick_seed(world, Seed::Construction)`
pub(super) fn pick_seed(world: &mut BddWorld, seed: Seed) {
    match seed {
        Seed::Circle(near) => {
            let circle = circle_near(world, near);
            click_circle(world, circle);
        }
        Seed::Line(axis) => pick_line(world, |line| !line.1 && line.0 == axis),
        Seed::Construction => pick_line(world, |line| line.1),
    }
}

/// The center and the radius of the circle with its center nearest to `near`.
///
/// # Example
/// `rectangular_tool::circle_near(world, [0.0; 2])`
pub(super) fn circle_near(world: &BddWorld, near: Place) -> (Place, f64) {
    let rows = active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    let circles = circles.map(|row| (entity_points_cm(row)[0], row.radius));
    let away = |circle: &(Place, f64)| distance(circle.0, near);
    let nearest = circles.min_by(|a, b| away(a).total_cmp(&away(b)));
    nearest.unwrap_or_else(|| panic!("sketch: expected a circle, got {rows:?}"))
}

/// The sketch has a circle with its center at `at`, in centimeters.
///
/// # Example
/// `rectangular_tool::has_circle(world, [1.0, 0.0])`
pub(super) fn has_circle(world: &BddWorld, at: Place) {
    let (center, _) = circle_near(world, at);
    let is_there = distance(center, at) < SAME_PLACE;
    assert!(
        is_there,
        "sketch: expected a circle at {at:?}, the nearest one is at {center:?}"
    );
}

/// Click the right side of the outline, in a closer view, and then look at the sketch again.
fn click_circle(world: &mut BddWorld, ([x, y], radius): (Place, f64)) {
    pick::look_at_area(world, [x, y], radius * CLOSE_VIEW);
    pick::click(world, Target::At([x + radius, y]));
    pick::look_at_sketch(world);
}

/// Click the last line that `is_wanted` by its direction and its construction format.
fn pick_line(world: &mut BddWorld, is_wanted: impl Fn(&(Axis, bool)) -> bool) {
    let rows = active_sketch_entities(world);
    let lines = rows.iter().filter(|row| row.kind == "line");
    let lines = lines.map(|row| (axis_of(&entity_points_cm(row)), row.construction));
    let numbered = lines.enumerate().filter(|(_, line)| is_wanted(line));
    let number = numbered.last().map(|(number, _)| number);
    let number = number.unwrap_or_else(|| panic!("sketch: expected such a line, got {rows:?}"));
    let place = line_tool::curve(world, number);
    pick::click(world, place);
}

fn axis_of(ends: &[Place]) -> Axis {
    let [from, to] = [ends[0], ends[ends.len() - 1]];
    let small = distance(from, to) * STRAIGHT;
    match [0, 1].map(|part| (to[part] - from[part]).abs() <= small) {
        [_, true] => Axis::X,
        [true, _] => Axis::Y,
        _ => Axis::Oblique,
    }
}

/// Start the pick of the direction `number`, 1 or 2, and click its line.
///
/// # Example
/// `rectangular_tool::pick_direction(world, 1, Axis::X)`
pub(super) fn pick_direction(world: &mut BddWorld, number: usize, axis: Axis) {
    ops::click_ui(world, &format!("Direction {number}"));
    pick_seed(world, Seed::Line(axis));
    expect::field_enabled(world, FIELDS[number - 1][0], true);
}

/// Type the count and the distance of the direction `number`.
///
/// # Example
/// `rectangular_tool::set_values(world, 1, ["3", "10"])`
pub(super) fn set_values(world: &mut BddWorld, number: usize, [count, spacing]: Values) {
    let [count_field, _] = FIELDS[number - 1];
    ops::set_field(world, count_field, count);
    set_spacing(world, number, spacing);
}

/// Type the distance of the direction `number` in millimeters.
///
/// # Example
/// `rectangular_tool::set_spacing(world, 1, "50")`
pub(super) fn set_spacing(world: &mut BddWorld, number: usize, spacing: &str) {
    ops::set_field(world, FIELDS[number - 1][1], &format!("{spacing} mm"));
}

/// The panel shows this count and this distance for the direction `number`.
///
/// # Example
/// `rectangular_tool::shows(world, 1, [3.0, 10.0])`
pub(super) fn shows(world: &BddWorld, number: usize, values: [f64; 2]) {
    for (field, value) in FIELDS[number - 1].into_iter().zip(values) {
        panel_checks::number_is(world, field, value);
    }
}

/// Start the command and give it all of `grid`. The panel stays open.
///
/// # Example
/// `rectangular_tool::start(world, grid)`
pub(super) fn start(world: &mut BddWorld, grid: Grid) {
    open(world);
    pick_seed(world, grid.seed);
    let directions = [Some(grid.columns), grid.rows].into_iter().flatten();
    for (number, (axis, values)) in (1..).zip(directions) {
        pick_direction(world, number, axis);
        set_values(world, number, values);
    }
    set_option(world, "Associative", true);
    set_option(world, "Fitted", grid.fitted);
}

/// As [`start`], and then accept the pattern.
///
/// # Example
/// `rectangular_tool::create(world, grid)`
pub(super) fn create(world: &mut BddWorld, grid: Grid) {
    start(world, grid);
    pattern_panel::accept(world);
}

/// Start Boundary, and click the outline of `area`.
///
/// # Example
/// `rectangular_tool::add_boundary(world, area)`
pub(super) fn add_boundary(world: &mut BddWorld, area: Area) {
    ops::click_ui(world, "Boundary");
    pick::look_at_sketch(world);
    pick::click(world, Target::At(area.outline));
}

/// The boundary `area` has the fill of a selection.
///
/// # Example
/// `rectangular_tool::is_shaded(world, area)`
pub(super) fn is_shaded(world: &mut BddWorld, area: Area) {
    pick::look_at_sketch(world);
    view_colors::is_filled(world, area.inside, area.beside);
}

/// Choose the inclusion by base points, and click the point `at` of the seed.
///
/// # Example
/// `rectangular_tool::use_base_point(world, [0.0; 2])`
pub(super) fn use_base_point(world: &mut BddWorld, at: Place) {
    pattern_panel::choose_inclusion(world, BASE_POINTS);
    pick::click(world, Target::At(at));
    expect::widget_enabled(world, &["OK"], true);
}

/// The circle near `seed` has a copy with the look `look` at each of these distances.
///
/// # Example
/// `rectangular_tool::looks(world, [0.0; 2], &[[1.0, 0.0]], Look::Copy)`
pub(super) fn looks(world: &mut BddWorld, seed: Place, steps: &[Place], look: Look) {
    let (center, radius) = circle_near(world, seed);
    let places = moved(center, steps);
    look_at_places(world, center, &places, radius);
    for place in places {
        has_look(world, (place, radius), look);
    }
}

/// Each of these places has the green base point of a copy.
///
/// # Example
/// `rectangular_tool::has_markers(world, [0.0; 2], &[[1.1, 0.0]])`
pub(super) fn has_markers(world: &mut BddWorld, base: Place, steps: &[Place]) {
    let places = moved(base, steps);
    look_at_places(world, base, &places, 0.5);
    // The point below the pointer has a different color.
    pick::hover(world, Target::Empty);
    for place in places {
        pick::target_is_green(world, Target::At(place));
    }
}

/// Click the outline of the copy of the circle near `seed` at this distance.
///
/// # Example
/// `rectangular_tool::click_copy(world, [0.0; 2], [1.0, 0.0])`
pub(super) fn click_copy(world: &mut BddWorld, seed: Place, step: Place) {
    let (center, radius) = circle_near(world, seed);
    let place = moved(center, &[step])[0];
    click_circle(world, (place, radius));
}

fn moved(from: Place, steps: &[Place]) -> Vec<Place> {
    let to = |step: &Place| [from[0] + step[0], from[1] + step[1]];
    steps.iter().map(to).collect()
}

/// The preview can go out of the view of the sketch, thus look at all of these places.
fn look_at_places(world: &BddWorld, from: Place, places: &[Place], margin: f64) {
    let all = || places.iter().chain([&from]);
    let ends = [0, 1].map(|axis| {
        let parts = all().map(|place| place[axis]);
        parts.fold([f64::MAX, f64::MIN], |[low, high], at| {
            [low.min(at), high.max(at)]
        })
    });
    let middle = ends.map(|[low, high]| (low + high) / 2.0);
    let size = ends.map(|[low, high]| high - low + margin * 4.0);
    pick::look_at_area(world, middle, size[0].max(size[1]));
}

#[cfg(test)]
mod tests {
    use super::{Axis, axis_of, moved};

    #[test]
    fn a_line_has_the_direction_of_its_ends() {
        assert_eq!(axis_of(&[[-2.0, 1.0], [3.0, 1.0]]), Axis::X);
        assert_eq!(axis_of(&[[1.0, 4.0], [1.0, -1.0]]), Axis::Y);
        assert_eq!(axis_of(&[[0.0, 0.0], [1.0, 1.5]]), Axis::Oblique);
    }

    #[test]
    fn a_step_starts_at_the_seed() {
        assert_eq!(moved([1.0, 2.0], &[[0.5, -1.0]]), [[1.5, 1.0]]);
    }
}
