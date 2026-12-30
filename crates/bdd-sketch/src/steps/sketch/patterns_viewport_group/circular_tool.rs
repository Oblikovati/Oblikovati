// SPDX-License-Identifier: GPL-2.0-only
//! The Circular Pattern command in the live window (#4430). The pointer selects the geometry and
//! the axis, and the keys give the values, thus no pattern comes from the API.

use super::ops;
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{
            dimensions_group::line_tool,
            panel_checks,
            pick::{self, Target},
            shared_asserts::{active_sketch_entities, entity_points_cm},
            transforms_group::rotate_tool::set_option,
        },
    },
    world::BddWorld,
};

type Place = [f64; 2];

/// The title of the panel and the start of the browser rows.
pub(super) const TITLE: &str = "Circular Pattern";
/// From the center of the ellipse in the fixtures to one end of its long axis, in centimeters. The
/// contract does not give the direction of the axis.
const ELLIPSE_LONG_AXIS: Place = [0.64, 0.48];

/// The geometry that a scenario copies.
#[derive(Clone, Copy, Debug)]
pub(super) enum Seed {
    Circle,
    /// The horizontal line that is not a side of the rectangle.
    Line,
    Ellipse,
}

/// The two values of the panel, as the user types them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spread {
    pub count: &'static str,
    pub degrees: &'static str,
}

/// Four copies on a half turn.
pub(super) const FOUR_ON_HALF: Spread = Spread {
    count: "4",
    degrees: "180",
};
/// Five copies on a half turn.
pub(super) const FIVE_ON_HALF: Spread = Spread {
    count: "5",
    degrees: "180",
};
/// Six copies on a full turn.
pub(super) const SIX_ON_FULL: Spread = Spread {
    count: "6",
    degrees: "360",
};
/// Six copies on a third of a turn.
pub(super) const SIX_ON_THIRD: Spread = Spread {
    count: "6",
    degrees: "120",
};

/// Five copies on a third of a turn.
pub(super) const FIVE_ON_THIRD: Spread = Spread {
    count: "5",
    degrees: "120",
};
/// The rules for the copies at a boundary.
pub(super) const INCLUSIONS: [&str; 3] = [
    "Include Geometry",
    "Include Base Points",
    "Include Centroids",
];

/// The second pattern of the boundary scenarios.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bounded {
    pub spread: Spread,
    /// The name of the inclusion choice; `None` keeps the choice of the panel.
    pub inclusion: Option<&'static str>,
    pub symmetric: bool,
}

/// Start Circular Pattern and wait for its panel.
///
/// # Example
/// `circular_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_command(world, "Sketch.CircularPattern");
    expect::panel_open(world, &[TITLE], true);
}

/// Click the curve that the pattern copies.
///
/// # Example
/// `circular_tool::pick_seed(world, Seed::Circle)`
pub(super) fn pick_seed(world: &mut BddWorld, seed: Seed) {
    let target = match seed {
        Seed::Circle => Target::At(right_of(world, "circle", |radius| [radius, 0.0])),
        Seed::Ellipse => Target::At(right_of(world, "ellipse", |_| ELLIPSE_LONG_AXIS)),
        Seed::Line => separate_line(world),
    };
    pick::click(world, target);
}

/// A place on the first curve of the wire kind `kind`, from its center.
fn right_of(world: &BddWorld, kind: &str, from_center: impl Fn(f64) -> Place) -> Place {
    let rows = active_sketch_entities(world);
    let row = rows.iter().find(|row| row.kind == kind);
    let row = row.unwrap_or_else(|| panic!("sketch: expected a {kind:?}, got {rows:?}"));
    let center = entity_points_cm(row)[0];
    let away = from_center(row.radius);
    [center[0] + away[0], center[1] + away[1]]
}

/// A place on the separate line, away from its ends.
fn separate_line(world: &BddWorld) -> Target {
    line_tool::curve(world, separate_line_number(world))
}

/// The line that shares no end with another line.
fn separate_line_number(world: &BddWorld) -> usize {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let ends: Vec<[Place; 2]> = (0..count).map(|n| line_tool::ends(world, n)).collect();
    let is_separate = |number: &usize| {
        let mine = ends[*number];
        let others = ends.iter().enumerate().filter(|(n, _)| n != number);
        let mut others = others.flat_map(|(_, ends)| ends);
        !others.any(|end| mine.contains(end))
    };
    let number = (0..count).find(is_separate);
    number.unwrap_or_else(|| panic!("sketch: expected a separate line in {ends:?}"))
}

/// Click the sketch origin as the axis.
///
/// # Example
/// `circular_tool::pick_origin(world)`
pub(super) fn pick_origin(world: &mut BddWorld) {
    // An earlier check can have a closer look at the seed.
    pick::look_at_sketch(world);
    pick::click(world, Target::At([0.0; 2]));
}

/// Click the separate point inside the rectangle as the axis.
///
/// # Example
/// `circular_tool::pick_interior_point(world)`
pub(super) fn pick_interior_point(world: &mut BddWorld) {
    let points = line_tool::free_points(world);
    let point = points.first().copied();
    pick::click(
        world,
        point.expect("sketch: expected a point in the rectangle"),
    );
}

/// Start the command and select the seed and the sketch origin.
///
/// # Example
/// `circular_tool::open_about_origin(world, Seed::Circle)`
pub(super) fn open_about_origin(world: &mut BddWorld, seed: Seed) {
    open(world);
    pick_seed(world, seed);
    pick_origin(world);
}

/// Type the count in place of the old one.
///
/// # Example
/// `circular_tool::set_count(world, "5")`
pub(super) fn set_count(world: &mut BddWorld, count: &str) {
    ops::set_field(world, "Count", count);
}

/// Type the angle in place of the old one.
///
/// # Example
/// `circular_tool::set_angle(world, "180")`
pub(super) fn set_angle(world: &mut BddWorld, degrees: &str) {
    ops::set_field(world, "Angle", &format!("{degrees} deg"));
}

/// Type the count and the angle.
///
/// # Example
/// `circular_tool::set_spread(world, FOUR_ON_HALF)`
pub(super) fn set_spread(world: &mut BddWorld, spread: Spread) {
    set_count(world, spread.count);
    set_angle(world, spread.degrees);
}

/// Click OK, and see that the panel closes.
///
/// # Example
/// `circular_tool::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[TITLE], false);
}

/// Click Cancel, and see that the panel closes.
///
/// # Example
/// `circular_tool::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::panel_open(world, &[TITLE], false);
}

/// Make a pattern with the check boxes Associative and Fitted on, and accept it.
///
/// # Example
/// `circular_tool::create_fitted(world, Seed::Circle, FOUR_ON_HALF)`
pub(super) fn create_fitted(world: &mut BddWorld, seed: Seed, spread: Spread) {
    open_about_origin(world, seed);
    set_spread(world, spread);
    for option in ["Associative", "Fitted"] {
        set_option(world, option, true);
    }
    accept(world);
}

/// Choose Edit Pattern in the browser menu of the pattern `number`.
///
/// # Example
/// `circular_tool::edit(world, 1)`
pub(super) fn edit(world: &mut BddWorld, number: usize) {
    let row = format!("{TITLE}{number}");
    tree::choose_in_menu(world, &row, "Edit Pattern");
    expect::panel_open(world, &[TITLE], true);
}

/// Choose Edit Pattern for the newest pattern: the second one, when the browser shows it.
///
/// # Example
/// `circular_tool::edit_newest(world)`
pub(super) fn edit_newest(world: &mut BddWorld) {
    let second = format!("{TITLE}2");
    let nodes = world.query_widgets().expect("widgets of the window");
    let has_second = nodes.iter().any(|node| node.name == second);
    edit(world, 1 + usize::from(has_second));
}

/// Select the rectangle as the boundary of the open panel: a click beside its middle, where no
/// point and no curve is.
///
/// # Example
/// `circular_tool::pick_rectangle_boundary(world)`
pub(super) fn pick_rectangle_boundary(world: &mut BddWorld) {
    ops::click_ui(world, "Boundary");
    let at = pick::sides_on_screen(world);
    let inside = [(at[1] * 0.6 + at[2] * 0.4), (at[0] * 0.65 + at[3] * 0.35)];
    let clicked = world.click_at(inside.map(|part| part.round() as i16));
    clicked.expect("click the inside of the rectangle");
}

/// Choose the rule for the copies at the boundary.
///
/// # Example
/// `circular_tool::choose_inclusion(world, "Include Centroids")`
pub(super) fn choose_inclusion(world: &mut BddWorld, name: &str) {
    let clicked = world.click_widget_with_role(name, "radio button");
    clicked.unwrap_or_else(|cause| panic!("inclusion choice {name:?}: {cause}"));
    expect::radio_chosen(world, name);
}

/// Make the pattern of the separate line about the origin, and start the pattern of the crossing
/// circle about the interior point with the rectangle as its boundary. The panel stays open.
///
/// # Example
/// `circular_tool::start_bounded(world, bounded)`
pub(super) fn start_bounded(world: &mut BddWorld, second: Bounded) {
    create_fitted(world, Seed::Line, SIX_ON_FULL);
    open(world);
    pick_seed(world, Seed::Circle);
    pick_interior_point(world);
    pick_rectangle_boundary(world);
    if let Some(name) = second.inclusion {
        choose_inclusion(world, name);
    }
    set_spread(world, second.spread);
    set_option(world, "Symmetric", second.symmetric);
}

/// As [`start_bounded`], and then accept the second pattern.
///
/// # Example
/// `circular_tool::create_bounded(world, bounded)`
pub(super) fn create_bounded(world: &mut BddWorld, second: Bounded) {
    start_bounded(world, second);
    accept(world);
}

/// Select the ring around the sketch origin as the boundary: a click between its inner edge and
/// the seed circle, on the other side of the origin.
///
/// # Example
/// `circular_tool::pick_annular_boundary(world)`
pub(super) fn pick_annular_boundary(world: &mut BddWorld) {
    let [x, y] = seed_center(world);
    ops::click_ui(world, "Boundary");
    pick::click(world, Target::At([-x, -y]));
}

/// Select the area in the lower of the circles as the boundary.
///
/// # Example
/// `circular_tool::pick_circle_boundary(world)`
pub(super) fn pick_circle_boundary(world: &mut BddWorld) {
    let centers = circle_centers(world).into_iter();
    let lower = centers.min_by(|a, b| a[1].total_cmp(&b[1]));
    ops::click_ui(world, "Boundary");
    pick::click(world, Target::At(lower.expect("sketch: expected a circle")));
}

fn circle_centers(world: &BddWorld) -> Vec<Place> {
    let rows = active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    circles.map(|row| entity_points_cm(row)[0]).collect()
}

fn seed_center(world: &BddWorld) -> Place {
    let centers = circle_centers(world);
    *centers.first().expect("sketch: expected a circle")
}

/// Click the left end of the separate line.
///
/// # Example
/// `circular_tool::pick_left_end(world)`
pub(super) fn pick_left_end(world: &mut BddWorld) {
    let ends = line_tool::ends(world, separate_line_number(world));
    let left = ends.into_iter().min_by(|a, b| a[0].total_cmp(&b[0]));
    pick::click(world, Target::At(left.expect("an end of the line")));
}

/// Click the outline of the last copy of a half turn. It is opposite the seed about the origin.
///
/// # Example
/// `circular_tool::click_lower_end(world)`
pub(super) fn click_lower_end(world: &mut BddWorld) {
    let on_seed = right_of(world, "circle", |radius| [radius, 0.0]);
    pick::click(world, Target::At(on_seed.map(|part| -part)));
}

/// Start Suppress in the open panel, and click the last copy of a half turn.
///
/// # Example
/// `circular_tool::toggle_lower_end(world)`
pub(super) fn toggle_lower_end(world: &mut BddWorld) {
    ops::click_ui(world, "Suppress");
    click_lower_end(world);
}

/// Start Axis in the open panel, and click the lower left corner of the rectangle.
///
/// # Example
/// `circular_tool::move_axis_to_corner(world)`
pub(super) fn move_axis_to_corner(world: &mut BddWorld) {
    ops::click_ui(world, "Axis");
    let [_, left, _, bottom] = pick::sides_on_screen(world);
    let clicked = world.click_at([left, bottom].map(|part| part.round() as i16));
    clicked.expect("click the corner of the rectangle");
}

/// Make a rectangular pattern of the separate line with the values that the panel shows.
///
/// # Example
/// `circular_tool::create_rectangular_of_line(world)`
pub(super) fn create_rectangular_of_line(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_command(world, "Sketch.RectangularPattern");
    pick_seed(world, Seed::Line);
    ops::click_ui(world, "OK");
    panel_checks::browser_has(world, "Rectangular Pattern", true);
}
