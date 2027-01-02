// SPDX-License-Identifier: GPL-2.0-only
//! The circle of the state scenarios, made with the mouse, and the colors of its state (#4430).

use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::view_colors::{self, Color};
use crate::steps::{drawing::frame_probe::colors_at, sketch::relation_checks};
use crate::wait::wait_for;
use crate::world::BddWorld;
use oblikovati_api::wire::SketchEntityInfo;
use std::time::Duration;

type Place = [f64; 2];

/// The place of the center away from the origin, and the radius, in centimeters.
const CENTER: Place = [2.0, 1.5];
const RADIUS: f64 = 0.8;
/// The scenario state has the color of the circle while it was free.
const FREE_COLOR: &str = "state_circle.free_color";
/// The contract word for geometry that the relations keep in its place.
const FIXED: &str = "fixed";
const COLOR_TIME: Duration = Duration::from_secs(3);

/// Draw a circle away from the origin with the mouse, and leave the tool.
///
/// # Example
/// `state_circle::draw(world)`
pub(super) fn draw(world: &mut BddWorld) {
    pick::look_at_area(world, [1.0, 0.75], 5.0);
    common::invoke_tool(world, "Sketch.Circle");
    for at in [CENTER, [CENTER[0] + RADIUS, CENTER[1]]] {
        pick::click(world, Target::At(at));
    }
    round_tool::leave(world);
    expect::sketch_has(world, "circle", 1);
}

/// Join the center of the circle to the origin with the tool Coincident.
///
/// # Example
/// `state_circle::join_to_origin(world)`
pub(super) fn join_to_origin(world: &mut BddWorld) {
    let targets = [Target::CircleCenter, Target::At([0.0; 2])];
    relation_tool::select(world, "Coincident", &targets);
    let on_origin = || distance(relation_tool::center_of(world, "circle"), [0.0; 2]) < 1.0e-6;
    let joined = wait_for(COLOR_TIME, || on_origin().then_some(()));
    assert!(
        joined.is_some(),
        "circle: expected its center on the origin"
    );
    round_tool::leave(world);
}

/// Give the circle a diameter of 20 mm.
///
/// # Example
/// `state_circle::add_diameter(world)`
pub(super) fn add_diameter(world: &mut BddWorld) {
    round_tool::make(world, (Target::CirclePerimeter, "Diameter"), "20");
    round_tool::has_radius(world, "circle", 10.0);
}

/// The circle has a color of its own while it is free. Keep this color for later steps.
///
/// # Example
/// `state_circle::note_free_color(world)`
pub(super) fn note_free_color(world: &mut BddWorld) {
    let color = color_of_circle(world);
    let text = serde_json::to_string(&color).expect("color as JSON");
    world.sketch.kv.insert(FREE_COLOR.into(), text);
}

/// The circle has the color that it had while it was free, or it has a different one.
///
/// # Example
/// `state_circle::has_free_color(world, true)`
pub(super) fn has_free_color(world: &mut BddWorld, free: bool) {
    let noted = world.sketch.kv.get(FREE_COLOR);
    let noted = noted.expect("the free circle: expected an earlier step that notes its color");
    let noted: Color = serde_json::from_str(noted).expect("color as JSON");
    let mut seen = noted;
    let settled = wait_for(COLOR_TIME, || {
        seen = color_of_circle(world);
        (view_colors::is_near(seen, noted) == free).then_some(())
    });
    assert!(
        settled.is_some(),
        "circle: expected the free color {noted:?} = {free}, got {seen:?}"
    );
}

fn color_of_circle(world: &mut BddWorld) -> Color {
    pick::hover(world, Target::Empty);
    let [x, y] = relation_tool::center_of(world, "circle");
    let rows = active_sketch_entities(world);
    let radius = rows.iter().find(|row| row.kind == "circle");
    let part = radius.expect("a circle").radius / f64::sqrt(2.0);
    line_color(world, [x + part, y - part])
}

/// The brightest color at the place, thus not the color of the background.
fn line_color(world: &mut BddWorld, at: Place) -> Color {
    let [x, y] = pick::pixel_at(world, at);
    let light = |color: &Color| color.iter().map(|part| u32::from(*part)).sum::<u32>();
    let seen = colors_at(world, [x - 2, y - 2, 5, 5]);
    let line = seen.into_iter().max_by_key(light);
    line.expect("a color in the picture")
}

/// The colors of the lines that cannot move and of the lines that can. Construction lines and
/// projected lines have colors of their own, and they do not count.
///
/// # Example
/// `let [fixed, free] = state_circle::line_colors(world);`
pub(super) fn line_colors(world: &mut BddWorld) -> [Vec<Color>; 2] {
    pick::look_at_sketch(world);
    pick::hover(world, Target::Empty);
    let rows = active_sketch_entities(world);
    let own = |row: &&SketchEntityInfo| row.kind == "line" && !row.construction && !row.reference;
    let lines = rows.iter().filter(own);
    let (fixed, free): (Vec<_>, Vec<_>) = lines.partition(|row| row.moveable_status == FIXED);
    [fixed, free].map(|rows| {
        let places = rows.into_iter().map(place_on_line);
        places.map(|at| line_color(world, at)).collect()
    })
}

fn place_on_line(line: &SketchEntityInfo) -> Place {
    let points = entity_points_cm(line);
    [0, 1].map(|axis| points[0][axis] * 0.65 + points[1][axis] * 0.35)
}

/// The sketch has the circle with its diameter, and nothing in it is free or redundant.
///
/// # Example
/// `state_circle::is_fully_constrained(world)`
pub(super) fn is_fully_constrained(world: &BddWorld) {
    expect::text_shown(world, &["Fully Constrained"]);
    expect::dimensions_needed(world, 0);
    relation_checks::has_no_redundant_relation(world);
}
