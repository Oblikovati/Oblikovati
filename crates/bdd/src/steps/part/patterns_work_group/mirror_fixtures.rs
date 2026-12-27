// SPDX-License-Identifier: GPL-2.0-only
//! Parts that the priority Mirror scenarios need, built feature by feature over the wire (#4308).
//!
//! Every plate is symmetric about the mirror plane and every feature is on one side of it. Thus a
//! correct mirror gives a body that is symmetric again, which the `then` steps can measure.

use crate::mm_point;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            body_volume_cm3, create_angled_work_plane, feature_ids, planar_faces,
        },
        shared::{add_feature_wire, ensure_live_part},
    },
    world::BddWorld,
};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

/// Volume comparisons: the kernel integrates planar faces, thus only rounding remains.
pub(super) const VOLUME_TOL_CM3: f64 = 1.0e-6; // tol:metric
/// The side of the boss that the draft inclines, by its outward normal.
const BOSS_SIDE_NORMAL: [f64; 3] = [1.0, 0.0, 0.0];
/// The boss side is at x = 30 mm; plane offsets are in database units (cm).
const BOSS_SIDE_OFFSET_CM: f64 = 3.0;
const PLANE_MATCH_TOL: f64 = 1.0e-6; // tol:metric

/// A rectangle in sketch coordinates, in millimetres: `[x0, y0, x1, y1]`.
type RectMm = [f64; 4];

const PLATE: RectMm = [-40.0, -40.0, 40.0, 40.0];

/// Three separate through cuts on the positive X side of a plate.
pub(super) fn plate_with_three_cuts(world: &mut BddWorld) {
    start_plate(world, "20 mm");
    let cuts = [
        [5.0, -30.0, 10.0, -20.0],
        [12.0, -5.0, 18.0, 5.0],
        [20.0, 20.0, 30.0, 25.0],
    ];
    record_sources(world, |world| {
        cuts.map(|cut| cut_through(world, cut)).into()
    });
}

/// A pocket from a plane at 20 degrees to XY; the pocket is only in the upper half of the plate.
pub(super) fn plate_with_cut_on_angled_plane(world: &mut BddWorld) {
    start_plate(world, "20 mm");
    let refs = ["origin/axis/x", "origin/plane/xy"];
    let inclined = create_angled_work_plane(world, &refs, "20 deg");
    record_sources(world, |world| {
        let plane = CreateSketchArgs {
            work_plane_index: Some(Box::new(inclined)),
            ..Default::default()
        };
        // The first sketch axis of this work plane goes up the slope.
        let sketch = rect_sketch(world, &plane, [20.0, -5.0, 26.0, 5.0]);
        vec![add_cut(world, sketch)]
    });
    let removed = world.part.last_volume_cm3.expect("plate volume") - body_volume_cm3(world, 0);
    // 10 mm x 6 mm, from the inclined plane (mean height 23 mm * sin 20) to the face at 10 mm.
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    let expected = 0.06 * (10.0 - 23.0 * sin) / cos;
    assert!(
        (removed - expected).abs() < VOLUME_TOL_CM3,
        "the inclined pocket removed {removed} cm3, expected {expected} cm3 in the upper half"
    );
}

/// A boss, a draft of its outer side, and two through cuts, all on the positive X side.
pub(super) fn plate_with_boss_draft_and_cuts(world: &mut BddWorld) {
    start_plate(world, "20 mm");
    record_sources(world, |world| {
        let boss = rect_sketch(world, &on_xy(), [15.0, -10.0, 30.0, 10.0]);
        let args = json!({ "sketchIndex": boss, "distance": "25 mm", "operation": "join" });
        let boss = add_feature_wire(world, "extrude", args);
        let draft = draft_boss_side(world);
        let first = cut_through(world, [5.0, -30.0, 10.0, -20.0]);
        let second = cut_through(world, [5.0, 20.0, 10.0, 30.0]);
        vec![boss, draft, first, second]
    });
}

/// One through cut that is already symmetric about the YZ plane.
pub(super) fn plate_with_centered_cut(world: &mut BddWorld) {
    start_plate(world, "20 mm");
    record_sources(world, |world| {
        vec![cut_through(world, [-5.0, -10.0, 5.0, 10.0])]
    });
}

fn start_plate(world: &mut BddWorld, thickness: &str) {
    ensure_live_part(world);
    let existing = feature_ids(world);
    assert!(
        existing.is_empty(),
        "expected an empty part, got {existing:?}"
    );
    let sketch = rect_sketch(world, &on_xy(), PLATE);
    let args = json!({
        "sketchIndex": sketch, "distance": thickness, "direction": "symmetric",
    });
    add_feature_wire(world, "extrude", args);
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

/// Record the features that `build` adds, and the volume change that they make together.
fn record_sources(world: &mut BddWorld, build: impl FnOnce(&mut BddWorld) -> Vec<i64>) {
    let plate = world.part.last_volume_cm3.expect("plate volume");
    world.part.mirror_sources = build(world);
    let change = body_volume_cm3(world, 0) - plate;
    assert!(
        change.abs() > VOLUME_TOL_CM3,
        "the source features must change the plate volume, got {change} cm3"
    );
    world.part.mirror_source_change_cm3 = Some(change);
}

fn on_xy() -> CreateSketchArgs {
    CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    }
}

fn cut_through(world: &mut BddWorld, rect: RectMm) -> i64 {
    let sketch = rect_sketch(world, &on_xy(), rect);
    let args = json!({
        "sketchIndex": sketch, "distance": "20 mm", "operation": "cut", "direction": "symmetric",
    });
    add_feature_wire(world, "extrude", args)
}

fn add_cut(world: &mut BddWorld, sketch: i64) -> i64 {
    let args = json!({ "sketchIndex": sketch, "distance": "20 mm", "operation": "cut" });
    add_feature_wire(world, "extrude", args)
}

fn draft_boss_side(world: &mut BddWorld) -> i64 {
    let faces = planar_faces(world, 0);
    let side = faces
        .iter()
        .find(|face| face.matches(BOSS_SIDE_NORMAL, BOSS_SIDE_OFFSET_CM, PLANE_MATCH_TOL))
        .unwrap_or_else(|| panic!("no boss side at x = {BOSS_SIDE_OFFSET_CM} cm in {faces:?}"));
    let args = json!({
        "faceRefs": [side.key], "angle": "5 deg", "neutralPlane": "origin/plane/xy",
    });
    add_feature_wire(world, "draft", args)
}

fn rect_sketch(world: &BddWorld, plane: &CreateSketchArgs, [x0, y0, x1, y1]: RectMm) -> i64 {
    let client = world.client().expect("wire client");
    let sketch = client
        .sketch()
        .create(plane)
        .unwrap_or_else(|e| panic!("sketch.create({plane:?}) failed: {e}"))
        .sketch_index;
    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    for (at, start) in corners.iter().enumerate() {
        let end = corners[(at + 1) % corners.len()];
        let line = AddSketchEntityArgs {
            sketch_index: sketch,
            kind: "line".into(),
            points: Some(vec![mm_point(*start), mm_point(end)]),
            ..Default::default()
        };
        let added = client.sketch().add_entity(&line);
        added.unwrap_or_else(|e| panic!("sketch.addEntity({line:?}) failed: {e}"));
    }
    sketch
}
