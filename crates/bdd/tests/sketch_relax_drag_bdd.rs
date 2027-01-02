// SPDX-License-Identifier: GPL-2.0-only
//! Relax Mode decides what a drag with the mouse can change in the live window (#4430). No scenario
//! has a drag with Relax Mode on, thus this test has it.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, AddSketchEntityResult, SketchArgs,
};
use oblikovati_bdd::{
    BddWorld, mm_point,
    steps::{
        expect,
        sketch::{
            pick::{self, Target},
            shared::ensure_active_sketch,
            shared_asserts::{active_sketch_entities, entity_points_cm},
        },
    },
    wait::wait_for,
};
use std::time::Duration;

const SETTLE_TIME: Duration = Duration::from_secs(3);
/// A click is on a complete pixel, thus the end of the drag has this error, in centimeters.
const ON_PIXEL_CM: f64 = 0.05; // tol:test
const START_CM: [f64; 2] = [1.0, 1.0];
const END_CM: [f64; 2] = [5.0, 1.0];

#[test]
fn live_drag_changes_only_what_relax_mode_permits() {
    let mut world = BddWorld::new();
    seed_fixed_line(&mut world);
    pick::look_at_area(&world, [4.0, 2.0], 12.0);

    drag_end(&mut world, END_CM, [7.0, 1.0]);
    end_is_at(&world, END_CM);
    assert_eq!(length_cm(&world), 4.0, "dimension without Relax Mode");

    enable_relax_mode(&mut world);
    drag_end(&mut world, END_CM, [7.0, 1.0]);
    end_is_at(&world, [7.0, 1.0]);
    assert!((length_cm(&world) - 6.0).abs() < ON_PIXEL_CM);
    assert_eq!(horizontal_count(&world), 1);

    let end = end_cm(&world);
    drag_end(&mut world, end, [7.0, 4.0]);
    end_is_at(&world, [7.0, 4.0]);
    assert_eq!(horizontal_count(&world), 0, "Horizontal stops this drag");
    world.shutdown_app();
}

/// A horizontal line of 40 mm with a fixed start and a dimension.
fn seed_fixed_line(world: &mut BddWorld) {
    let sketch_index = ensure_active_sketch(world);
    let added = add_line(world, sketch_index);
    let (line, points) = (added.entity_id, added.point_i_ds.expect("ends of the line"));
    let client = world.client().expect("wire client");
    for (kind, entities) in [("fix", vec![points[0]]), ("horizontal", vec![line])] {
        let relation = AddConstraintArgs {
            sketch_index,
            kind: kind.into(),
            entities: Some(entities),
            ..Default::default()
        };
        client.constrain().add(&relation).expect("constrain.add");
    }
    let size = AddDimensionArgs {
        sketch_index,
        kind: "distance".into(),
        entities: Some(points),
        expression: "40 mm".into(),
        ..Default::default()
    };
    client.dimension().add(&size).expect("dimension.add");
}

fn add_line(world: &BddWorld, sketch_index: i64) -> AddSketchEntityResult {
    let points = [START_CM, END_CM].map(|at| mm_point(at.map(|part| part * 10.0)));
    let line = AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(points.to_vec()),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client.sketch().add_entity(&line).expect("sketch.addEntity")
}

/// The user turns Relax Mode on in the Constraint Settings.
fn enable_relax_mode(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    pick::right_click(world, Target::Empty);
    for name in ["Constraint Settings...", "Relax Mode", "Enable Relax Mode"] {
        expect::text_shown(world, &[name]);
        let clicked = world.click_widget(name);
        clicked.unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
    }
    expect::widget_checked(world, &["Enable Relax Mode"], true);
    world.click_widget("OK").expect("click OK");
    expect::panel_open(world, &["Constraint Settings"], false);
}

fn drag_end(world: &mut BddWorld, from: [f64; 2], to: [f64; 2]) {
    let [from, to] = [from, to].map(|at| pick::pixel_at(world, at));
    world
        .drag_between(from, to, 10)
        .expect("drag the end point");
}

fn end_cm(world: &BddWorld) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let line = rows.iter().find(|row| row.kind == "line").expect("a line");
    entity_points_cm(line)[1]
}

fn end_is_at(world: &BddWorld, wanted: [f64; 2]) {
    let near = |at: [f64; 2]| (at[0] - wanted[0]).hypot(at[1] - wanted[1]) < ON_PIXEL_CM;
    let settled = wait_for(SETTLE_TIME, || near(end_cm(world)).then_some(()));
    let found = end_cm(world);
    let status = world.client().expect("wire client").status().text();
    let status = status.expect("status.text").text;
    assert!(
        settled.is_some(),
        "end of the line: expected {wanted:?} cm, got {found:?}, status {status:?}"
    );
}

fn length_cm(world: &BddWorld) -> f64 {
    let sketch_index = world.sketch.active_sketch_index.expect("an open sketch");
    let client = world.client().expect("wire client");
    let listed = client.sketch().dimensions(&SketchArgs { sketch_index });
    let rows = listed
        .expect("sketch.dimensions")
        .dimensions
        .unwrap_or_default();
    rows.first().expect("a dimension").value
}

fn horizontal_count(world: &BddWorld) -> usize {
    let sketch_index = world.sketch.active_sketch_index.expect("an open sketch");
    let client = world.client().expect("wire client");
    let listed = client.sketch().constraints(&SketchArgs { sketch_index });
    let rows = listed
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default();
    rows.iter().filter(|row| row.kind == "horizontal").count()
}
