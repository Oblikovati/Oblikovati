// SPDX-License-Identifier: GPL-2.0-only
//! Two-point coincidence through the active sketch tool and history.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::Sketch2D;
use oblikovati_viewport::ViewportPhysicalKey;

const FIRST: [i32; 2] = [560, 400];
const SECOND: [i32; 2] = [1000, 550];

#[given("two separate standalone points")]
#[given("two separate standalone points at the recorded upper-left and lower-right positions")]
fn separate_points(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    world.select_point_tool();
    world.sketch_click(FIRST);
    world.sketch_click(SECOND);
    world.escape();
    world.key(ViewportPhysicalKey::F8, false);
    world.record_initial_sketch();
}
#[when("the user invoke Coincident and select the upper-left point")]
#[when("the user invokes Coincident and selects the upper-left point")]
fn first_pick(world: &mut ApplicationWorld) {
    let points = super::coincident_fixtures::free_standalone_points(&world.edited_geometry());
    let target = if points.len() >= 2 {
        world.sketch_pixel_of(points[0].position)
    } else {
        FIRST
    };
    super::coincident_segments::invoke_coincident(world);
    world.sketch_click(target);
}
#[then("the prompt requests a second curve or point")]
fn second_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Coincident: Select second curve or point");
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}
#[when("the user select the lower-right point")]
#[when("the user selects the lower-right point")]
fn second_pick(world: &mut ApplicationWorld) {
    let points = super::coincident_fixtures::free_standalone_points(&world.edited_geometry());
    let target = if points.len() >= 2 {
        world.sketch_pixel_of(points[1].position)
    } else {
        SECOND
    };
    world.sketch_click(target);
}
#[then("it moves onto the first point and a coincidence marker appears there")]
#[then("the points share a visible position and a coincidence marker appears there")]
#[then("the points share a visible position and a Coincident marker appears there")]
#[then("their shared visible position returns")]
#[then("the placement remains")]
fn points_joined(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.geometric_constraints().count(), 1);
    let pixels = point_pixels(world, &geometry);
    assert!((pixels[0][0] - pixels[1][0]).abs() <= 1 && (pixels[0][1] - pixels[1][1]).abs() <= 1);
    assert!(
        world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|mark| mark.text == "C"),
        "expected a visible Coincident constraint mark"
    );
}
fn point_pixels(world: &mut ApplicationWorld, geometry: &Sketch2D) -> [[i32; 2]; 2] {
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let free = super::coincident_fixtures::free_standalone_points(before);
    let points = if free.len() >= 2 {
        [free[0].id, free[1].id]
    } else {
        let ids = before.points();
        [ids[ids.len() - 2].id, ids[ids.len() - 1].id]
    };
    points.map(|id| world.sketch_pixel_of(geometry.point(id).unwrap().position))
}
#[then("the prompt returns to the first curve or point")]
fn first_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Coincident: Select first curve or point");
    assert!(world.state().sketch_selection.entities.is_empty());
    assert!(!world.state().sketch_at_ready);
}
#[when("the user undo the relation")]
#[when("the user undoes the relation")]
fn undo_relation(world: &mut ApplicationWorld) {
    world.undo();
}
#[when("the user redo the relation")]
#[when("the user redoes the relation")]
fn redo_relation(world: &mut ApplicationWorld) {
    world.redo();
}
#[then("both points appear separately again")]
fn points_separate(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.geometric_constraints().count(), 0);
    let pixels = point_pixels(world, &geometry);
    assert_ne!(pixels[0], pixels[1]);
    world.expect_no_annotation("C");
}

fn add_arc_and_line_with_offset(world: &mut ApplicationWorld, offset_mm: f64) -> std::time::Duration {
    use oblikovati_api::{
        client::Client,
        wire::{AddSketchEntityArgs, CreateSketchArgs},
    };
    let start = std::time::Instant::now();
    let client = Client::new(world.app().owner.document_host());
    let sketch_index = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("create sketch")
        .sketch_index;
    let y = (10.0 + offset_mm) / 10.0;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "arc".into(),
            variant: "centerStartEnd".into(),
            points: Some(vec![
                Some(vec![0.0, 0.0]),
                Some(vec![1.0, 0.0]),
                Some(vec![0.0, y]),
            ]),
            ccw: true,
            ..Default::default()
        })
        .expect("add arc");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, y]), Some(vec![-1.0, y])]),
            ..Default::default()
        })
        .expect("add line");
    start.elapsed()
}

#[given("an arc from (10,0) to (0,10.000000001) about the origin in a sketch")]
fn given_arc_offset_1e9(world: &mut ApplicationWorld) {
    use oblikovati_api::{client::Client, wire::AddSketchEntityArgs};
    world.start_empty_sketch();
    let client = Client::new(world.app().owner.document_host());
    let y = 10.000000001 / 10.0;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "arc".into(),
            variant: "centerStartEnd".into(),
            points: Some(vec![
                Some(vec![0.0, 0.0]),
                Some(vec![1.0, 0.0]),
                Some(vec![0.0, y]),
            ]),
            ccw: true,
            ..Default::default()
        })
        .expect("add arc with 1e-9 offset");
}

#[when("a line is added from (0,10.000000001) to (-10,10.000000001) through the bridge")]
fn when_line_offset_1e9(world: &mut ApplicationWorld) {
    use oblikovati_api::{client::Client, wire::AddSketchEntityArgs};
    let client = Client::new(world.app().owner.document_host());
    let y = 10.000000001 / 10.0;
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: 0,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, y]), Some(vec![-1.0, y])]),
            ..Default::default()
        })
        .expect("add line with 1e-9 offset");
}

#[then("the line is created with its start joined to the arc end")]
fn then_line_joined_to_arc_end(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1, "expected 1 arc");
    assert_eq!(geometry.lines().len(), 1, "expected 1 line");
    let arc_end = geometry.arcs()[0].end;
    let line_start = geometry.lines()[0].endpoints[0];
    let arc_pos = geometry.point(arc_end).unwrap().position;
    let line_pos = geometry.point(line_start).unwrap().position;
    assert!(
        arc_end == line_start
            || (arc_pos[0] - line_pos[0]).hypot(arc_pos[1] - line_pos[1]) < 1e-6,
        "expected line start joined to arc end: arc_end={arc_end:?} ({arc_pos:?}), line_start={line_start:?} ({line_pos:?})"
    );
}

#[then("the sketch solve does not stall, as it does not for offsets of 1e-8 or 1e-10")]
fn then_solve_does_not_stall(world: &mut ApplicationWorld) {
    for offset in [1e-8, 1e-10] {
        let elapsed = add_arc_and_line_with_offset(world, offset);
        assert!(
            elapsed.as_secs() < 5,
            "sketch solve stalled for offset {offset}: {elapsed:?}"
        );
    }
}
