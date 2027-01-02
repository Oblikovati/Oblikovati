// SPDX-License-Identifier: GPL-2.0-only
//! Array of an object along two axes or around one, with the Pattern panels (#4304, #4405).
//!
//! The application has no Path Array and no Surface Array. A grid with the same number of items is
//! not one, thus those steps fail.

use crate::{
    mm_point,
    steps::{
        advanced_surfacing::{
            audit::notes::start_not_made,
            geometry_probe::{Point3, body_edges, distance},
            shared::{add_named_feature, click_ui_widget, ensure_part_doc},
            surfaces_ext::faces::only_body,
            tool_picks::{accept, begin, made},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
        shell::browser_tree::tree,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;
use std::collections::BTreeSet;

const RADIAL: &str = "Pattern.Circular";
const LINEAR: &str = "Pattern.Rectangular";
const SOURCES: &str = "Features / Solid";
const BEAD: &str = "Bead1";
/// Distance in cm from the Z axis to the middle of the bead, which is on the X axis.
const BEAD_AT: f64 = 1.5;
/// Height in cm of the upper side of the bead.
const BEAD_TOP: f64 = 0.5;
/// Distance in cm between two items of the grid.
const SPACING: f64 = 2.0;
const PLACE_CM: f64 = 1e-3;

/// Add a disc on the XY plane. Its middle is `x` cm from the origin.
fn add_disc(world: &mut BddWorld, name: &str, [x, radius, height]: [f64; 3], operation: &str) {
    let client = world.client().expect("wire client");
    let sketches = client.sketch();
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = sketches.create(&plane).expect("sketch.create").sketch_index;
    let circle = AddSketchEntityArgs {
        sketch_index: sketch,
        kind: "circle".into(),
        points: Some(vec![mm_point([x * 10.0, 0.0])]),
        radius: format!("{radius} cm"),
        ..Default::default()
    };
    sketches.add_entity(&circle).expect("sketch.addEntity");
    let args = json!({
        "sketchIndex": sketch, "distance": format!("{height} cm"), "operation": operation
    });
    add_named_feature(world, "extrude", args, name);
}

/// A bead on a plate, which is large enough for each copy.
fn add_bead(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_disc(world, "Plate", [0.0, 25.0, 0.2], "newBody");
    add_disc(world, BEAD, [BEAD_AT, 0.3, BEAD_TOP], "join");
}

fn click_row(world: &mut BddWorld, name: &str) {
    let row = tree::row(world, name);
    let at = row
        .center()
        .unwrap_or_else(|| panic!("{name:?} has no place"));
    world.click_at(at).expect("click the browser row");
}

/// The middles of the upper sides of the bead and its copies.
fn bead_places(world: &BddWorld) -> Vec<Point3> {
    let edges = body_edges(world, only_body(world), 9);
    let is_top = |edge: &&Vec<Point3>| {
        let is_level = edge.iter().all(|at| (at[2] - BEAD_TOP).abs() < PLACE_CM);
        is_level && distance(edge[0], edge[8]) < PLACE_CM
    };
    let middle = |edge: &Vec<Point3>| {
        std::array::from_fn(|axis| edge[..8].iter().map(|at| at[axis]).sum::<f64>() / 8.0)
    };
    edges.iter().filter(is_top).map(middle).collect()
}

#[given("a small bead surface is picked")]
fn given_bead_is_picked(world: &mut BddWorld) {
    add_bead(world);
    click_row(world, BEAD);
}

/// Open the panel of the circular pattern around the Z axis.
fn begin_radial(world: &mut BddWorld, count: usize, degrees: f64) {
    begin(world, RADIAL);
    fill_field(world, "Placement Count", &count.to_string());
    fill_field(world, "Placement Angle", &format!("{degrees} deg"));
    click_ui_widget(world, "Rotation Axis");
    click_row(world, "Z Axis");
}

#[when(regex = r#"^I create a radial array of (\d+) copies around Z$"#)]
fn when_create_radial_array_z(world: &mut BddWorld, count: usize) {
    begin_radial(world, count, 360.0);
    accept(world);
}

#[given(regex = r#"^Radial with Number (\d+) over (\d+(?:\.\d+)?) degrees$"#)]
fn given_radial_config(world: &mut BddWorld, count: usize, degrees: f64) {
    add_bead(world);
    begin_radial(world, count, degrees);
}

#[when("I array an object")]
fn when_array_an_object(world: &mut BddWorld) {
    click_ui_widget(world, SOURCES);
    click_row(world, BEAD);
    accept(world);
}

/// The first item is the bead itself, at 0 degrees.
#[then(regex = r#"^(\d+) copies are spaced (\d+(?:\.\d+)?) degrees apart around Z$"#)]
#[then(regex = r#"^there are (\d+) items (\d+(?:\.\d+)?) degrees apart including the original$"#)]
fn then_items_around_z(world: &mut BddWorld, count: usize, degrees: f64) {
    made(world);
    let places = bead_places(world);
    assert_eq!(places.len(), count, "items at {places:?}");
    for index in 0..count {
        let (y, x) = (index as f64 * degrees).to_radians().sin_cos();
        let wanted = [BEAD_AT * x, BEAD_AT * y, BEAD_TOP];
        let is_there = places.iter().any(|at| distance(*at, wanted) < PLACE_CM);
        assert!(is_there, "no item at {wanted:?} cm: {places:?}");
    }
}

#[when(
    regex = r#"^I create a linear array with Number (\d+) on Axis 1 and Number (\d+) on Axis 2$"#
)]
fn when_create_linear_array(world: &mut BddWorld, first: usize, second: usize) {
    begin(world, LINEAR);
    for (axis, count) in [(1, first), (2, second)] {
        let values = [
            ("Spacing", format!("{SPACING} cm")),
            ("Count", count.to_string()),
        ];
        for (value_of, value) in values {
            let field = format!("Direction {axis} {value_of}");
            reveal(world, &field);
            fill_field(world, &field, &value);
        }
    }
    accept(world);
}

#[then(regex = r#"^(\d+) copies of the bead are created$"#)]
fn then_copies_of_bead(world: &mut BddWorld, count: usize) {
    expect::browser_rows(world, &[&made(world)], true);
    let places = bead_places(world);
    assert_eq!(
        places.len(),
        count + 1,
        "the bead and its copies: {places:?}"
    );
}

#[then(regex = r#"^the bead and its copies form a grid of (\d+) items$"#)]
fn then_grid_of_items(world: &mut BddWorld, count: usize) {
    let places = bead_places(world);
    let step = |at: &Point3| {
        let steps = [(at[0] - BEAD_AT) / SPACING, at[1] / SPACING];
        assert!(
            steps.iter().all(|it| (it - it.round()).abs() < PLACE_CM),
            "{at:?} cm is not in the grid"
        );
        steps.map(|it| it.round() as i64)
    };
    let cells: BTreeSet<[i64; 2]> = places.iter().map(step).collect();
    let side = count.isqrt() as i64;
    let wanted = (0..side).flat_map(|x| (0..side).map(move |y| [x, y]));
    assert_eq!(cells, wanted.collect(), "cells of the grid");
}

#[given("a bead object and a curved panel")]
#[given("a trimmed surface with a hole")]
fn given_surface_array_source(_: &mut BddWorld, step: &Step) {
    start_not_made(&step.value);
}

#[when(regex = r#"^I surface-array the bead in a \d+ x \d+ grid$"#)]
#[when(regex = r#"^I array \d+ items over it$"#)]
#[then(regex = r#"^\d+ copies lie on the panel, aligned to its normals$"#)]
#[then("no item lies inside the hole")]
fn surface_array_is_absent(_: &mut BddWorld, step: &Step) {
    start_not_made(&step.value);
}

#[given(regex = r#"^a bead object and a path curve \d+(?:\.\d+)? mm long$"#)]
#[given(
    regex = r#"^a path of length \d+(?:\.\d+)? and Number \d+ from \d+(?:\.\d+)? to \d+(?:\.\d+)?$"#
)]
#[when(regex = r#"^I path-array the bead every \d+(?:\.\d+)? mm along the curve$"#)]
#[then(
    regex = r#"^copies are placed at \d+(?:\.\d+)? mm intervals along the curve, oriented to it$"#
)]
#[then(regex = r#"^items are \d+(?:\.\d+)? mm apart along the path$"#)]
fn path_array_is_absent(_: &mut BddWorld, step: &Step) {
    start_not_made(&step.value);
}
