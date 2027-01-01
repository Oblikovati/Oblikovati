// SPDX-License-Identifier: GPL-2.0-only
//! A work plane from the Surface tab is at once the plane of a 2D sketch (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            geometry_probe::{Point3, dot, minus},
            shared::ensure_part_doc,
            tool_picks::{accept, begin, pick_at},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_POINT_POSITION,
    wire::{CreateSketchArgs, CreateWorkPointArgs, SketchCoordinateFrameArgs, WorkPlaneInfo},
};

const PLANE: &str = "Work Plane1";
/// No origin plane is parallel to the plane through these places.
const PLACES: [Point3; 3] = [[0.0, 0.0, 1.0], [4.0, 0.0, 0.0], [0.0, 4.0, 3.0]];
const SAME_CM: f64 = 1e-6; // tol:display

#[given("three reference points in a part document")]
fn given_three_points(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    for place in PLACES {
        let point = CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(place.to_vec()),
            ..Default::default()
        };
        let made = client.work_points().create(&point);
        made.unwrap_or_else(|cause| panic!("workPoints.create({point:?}): {cause}"));
    }
}

#[when("I create a 3-Point Work Plane from the Surface > Work & Symmetry panel")]
fn when_pick_three_points(world: &mut BddWorld) {
    begin(world, "3-Point Plane");
    for place in PLACES {
        pick_at(world, "Three Points", place);
    }
    accept(world);
}

fn made_plane(world: &BddWorld) -> WorkPlaneInfo {
    let client = world.client().expect("wire client");
    let planes = client.work_planes().list().expect("workPlanes.list");
    let mut planes = planes.planes.unwrap_or_default();
    planes.retain(|plane| plane.name == PLANE);
    assert_eq!(
        planes.len(),
        1,
        "planes with the name {PLANE:?}: {planes:?}"
    );
    planes.remove(0)
}

fn assert_in_plane(normal: &[f64], what: &str) {
    let normal: Point3 = normal.try_into().expect("a direction with three parts");
    for place in PLACES {
        let height = dot(minus(place, PLACES[0]), normal);
        assert!(
            height.abs() <= SAME_CM,
            "{what}: {place:?} is {height} cm away"
        );
    }
}

#[then(r#"a first-class "Work Plane1" datum appears in the Model Browser"#)]
fn then_plane_is_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[PLANE], true);
    let plane = made_plane(world);
    assert_in_plane(&plane.normal.unwrap_or_default(), PLANE);
}

#[then(r#"I can immediately start a 2D Sketch on "Work Plane1" with no Promote Plane step"#)]
fn then_sketch_starts_on_plane(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: made_plane(world).ref_,
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane);
    let sketch = sketch.unwrap_or_else(|cause| panic!("sketch.create({plane:?}): {cause}"));
    let frame = SketchCoordinateFrameArgs {
        sketch_index: sketch.sketch_index,
    };
    let frame = client.sketch().coordinate_frame(&frame);
    let frame = frame.expect("sketch.getCoordinateFrame");
    assert_in_plane(&frame.normal.unwrap_or_default(), "the sketch");
}
