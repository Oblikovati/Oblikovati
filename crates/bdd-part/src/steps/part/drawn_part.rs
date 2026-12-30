// SPDX-License-Identifier: GPL-2.0-only
//! Parts that a step draws over the API, for the scenarios that no file of the library has (#4432).
//! The sizes are in mm, and a sketch has its own X and Y.

use super::{
    patterns_work_group::{
        ops::face_keys,
        pattern_extended::{add_rect, create_sketch},
    },
    shared::add_feature_wire,
};
use crate::{mm_point, world::BddWorld};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, BodyFaceGeometryArgs,
    CreateSketchArgs, CreateWorkPlaneArgs, DeleteConstraintArgs, ProfileInfo,
    SetWorkFeatureVisibleArgs, SketchArgs, SketchEntityInfo, SketchInfo,
};
use serde_json::{Value, json};

pub(super) const X: [f64; 3] = [1.0, 0.0, 0.0];
pub(super) const Y: [f64; 3] = [0.0, 1.0, 0.0];
pub(super) const Z: [f64; 3] = [0.0, 0.0, 1.0];
/// The share of an area that the sum of the curves of a profile can differ.
const AREA_SHARE: f64 = 1.0e-6; // tol:area

/// A sketch on the XY plane.
pub(super) fn base_sketch(world: &BddWorld) -> i64 {
    left(world, create_sketch(world, "xy"))
}

/// Leave the sketch that the API made: while it is open, its tools get the clicks in the view.
fn left(world: &BddWorld, sketch: i64) -> i64 {
    let args = SketchArgs {
        sketch_index: sketch,
    };
    let client = world.client().expect("wire client");
    client.sketch().exit_edit(&args).expect("sketch.exitEdit");
    sketch
}

/// A sketch on a plane that is parallel to XY.
///
/// # Example
/// `let top = drawn_part::level_sketch(world, 20.0);`
pub(super) fn level_sketch(world: &BddWorld, height: f64) -> i64 {
    sketch_on(world, [0.0, 0.0, height], X, Y)
}

/// A sketch with this origin and these directions of its X and Y.
///
/// # Example
/// `let side = drawn_part::sketch_on(world, [40.0, 0.0, 10.0], Y, Z);`
pub(super) fn sketch_on(world: &BddWorld, origin: [f64; 3], x: [f64; 3], y: [f64; 3]) -> i64 {
    let plane = CreateWorkPlaneArgs {
        kind: "fixed-frame".into(),
        origin: Some(origin.map(|value| value / 10.0).to_vec()),
        x_axis: Some(x.to_vec()),
        y_axis: Some(y.to_vec()),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let plane = client.work_planes().create(&plane);
    let plane = plane.expect("workPlanes.create");
    let args = CreateSketchArgs {
        work_plane_index: Some(Box::new(plane.index)),
        ..Default::default()
    };
    let made = client.sketch().create(&args);
    let made = made.expect("sketch.create on a work plane");
    // A visible plane is in front of the faces behind it, and it would get the clicks for them.
    let hidden = SetWorkFeatureVisibleArgs {
        ref_: plane.ref_,
        visible: false,
    };
    let reply = client.work_features().set_visible(&hidden);
    reply.expect("workFeatures.setVisible");
    left(world, made.sketch_index)
}

/// A rectangle from its low corner to its high corner.
pub(super) fn rectangle(world: &BddWorld, sketch: i64, [left, low, right, high]: [f64; 4]) {
    add_rect(world, sketch, left, low, right, high);
}

pub(super) fn circle(world: &BddWorld, sketch: i64, center: [f64; 2], radius: f64) {
    let shape = AddSketchEntityArgs {
        kind: "circle".into(),
        points: Some(vec![mm_point(center)]),
        radius: format!("{radius} mm"),
        ..Default::default()
    };
    draw(world, sketch, shape);
}

/// A closed outline of straight lines.
pub(super) fn polygon(world: &BddWorld, sketch: i64, corners: &[[f64; 2]]) {
    for (at, start) in corners.iter().enumerate() {
        line(world, sketch, [*start, corners[(at + 1) % corners.len()]]);
    }
}

/// A straight line; the result has the numbers of its points.
pub(super) fn line(world: &BddWorld, sketch: i64, ends: [[f64; 2]; 2]) -> Vec<u64> {
    let shape = AddSketchEntityArgs {
        kind: "line".into(),
        points: Some(ends.map(mm_point).to_vec()),
        ..Default::default()
    };
    draw(world, sketch, shape)
}

/// An arc from its start to its end, counterclockwise about its center.
pub(super) fn arc(
    world: &BddWorld,
    sketch: i64,
    center: [f64; 2],
    [start, end]: [[f64; 2]; 2],
) -> Vec<u64> {
    let shape = AddSketchEntityArgs {
        kind: "arc".into(),
        variant: "centerStartEnd".into(),
        points: Some([center, start, end].map(mm_point).to_vec()),
        ccw: true,
        ..Default::default()
    };
    draw(world, sketch, shape)
}

/// Add an entity; the result has the numbers of its points.
pub(super) fn draw(world: &BddWorld, sketch: i64, mut shape: AddSketchEntityArgs) -> Vec<u64> {
    shape.sketch_index = sketch;
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&shape);
    let added = added.unwrap_or_else(|cause| panic!("sketch.addEntity({shape:?}): {cause}"));
    added.point_i_ds.unwrap_or_default()
}

/// Hold a sketch point at its place.
pub(super) fn ground(world: &BddWorld, sketch: i64, point: u64) {
    constrain(world, sketch, "ground", &[point]);
}

/// Add a geometric constraint between points or curves.
pub(super) fn constrain(world: &BddWorld, sketch: i64, kind: &str, items: &[u64]) {
    let args = AddConstraintArgs {
        sketch_index: sketch,
        kind: kind.into(),
        entities: Some(items.to_vec()),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let added = client.constrain().add(&args);
    added.unwrap_or_else(|cause| panic!("sketch.addConstraint({args:?}): {cause}"));
}

/// Remove the constraints of this kind that the application added by itself.
pub(super) fn remove_constraints(world: &BddWorld, sketch: i64, kind: &str) {
    let client = world.client().expect("wire client");
    let sketch_index = sketch;
    let all = client.sketch().constraints(&SketchArgs { sketch_index });
    let all = all.expect("sketch.constraints").constraints;
    // From the last one, because a removal changes the numbers after it.
    for found in all.iter().flatten().rev().filter(|it| it.kind == kind) {
        let constraint_index = found.index;
        let removed = client.constrain().delete(&DeleteConstraintArgs {
            sketch_index,
            constraint_index,
        });
        removed.expect("sketch.deleteConstraint");
    }
}

/// Keep two sketch points this far from each other (mm).
pub(super) fn keep_apart(world: &BddWorld, sketch: i64, points: [u64; 2], length: f64) {
    let args = AddDimensionArgs {
        sketch_index: sketch,
        kind: "distance".into(),
        entities: Some(points.to_vec()),
        expression: format!("{length:.12} mm"),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let added = client.dimension().add(&args);
    added.unwrap_or_else(|cause| panic!("sketch.addDimension({args:?}): {cause}"));
}

/// The closed regions of a sketch.
pub(super) fn profiles(world: &BddWorld, sketch: i64) -> Vec<ProfileInfo> {
    let args = SketchArgs {
        sketch_index: sketch,
    };
    let client = world.client().expect("wire client");
    let listed = client.sketch().profiles(&args).expect("sketch.profiles");
    listed.profiles.unwrap_or_default()
}

/// The number of the region that has this area (cm2).
///
/// # Example
/// `let ring = drawn_part::region(world, sketch, PI * (1.05_f64.powi(2) - 0.95_f64.powi(2)));`
pub(super) fn region(world: &BddWorld, sketch: i64, area_cm2: f64) -> i64 {
    let profiles = profiles(world, sketch);
    let fits = |profile: &&ProfileInfo| {
        profile.closed && (profile.area - area_cm2).abs() < AREA_SHARE * area_cm2
    };
    let found = profiles.iter().find(fits);
    found
        .unwrap_or_else(|| panic!("regions: expected one of {area_cm2} cm2, got {profiles:?}"))
        .index
}

/// Extrude a sketch over the API, with more arguments than the sketch.
///
/// # Example
/// `drawn_part::extrude(world, sketch, json!({ "distance": "10 mm" }));`
pub(super) fn extrude(world: &mut BddWorld, sketch: i64, more: Value) -> i64 {
    let mut args = more;
    args["sketchIndex"] = json!(sketch);
    add_feature_wire(world, "extrude", args)
}

/// The middle (cm) of the first straight line of a sketch.
///
/// # Example
/// `let [x, y] = drawn_part::middle_of_first_line(world, 0);`
pub(super) fn middle_of_first_line(world: &BddWorld, sketch: i64) -> [f64; 2] {
    let middles = middles_of_lines(world, sketch);
    *middles.first().expect("a line in the sketch")
}

/// The middle (cm) of each straight line of a sketch, the oldest line first.
///
/// # Example
/// `let sides = drawn_part::middles_of_lines(world, 0);`
pub(super) fn middles_of_lines(world: &BddWorld, sketch: i64) -> Vec<[f64; 2]> {
    let args = SketchArgs {
        sketch_index: sketch,
    };
    let client = world.client().expect("wire client");
    let listed = client.sketch().entities(&args).expect("sketch.entities");
    let entities = listed.entities.unwrap_or_default();
    let lines = entities.iter().filter(|entity| entity.kind == "line");
    lines.map(middle_of).collect()
}

fn middle_of(line: &SketchEntityInfo) -> [f64; 2] {
    let ends = line.points.iter().flatten().flatten();
    let ends: Vec<_> = ends.map(|end| [end[0], end[1]]).collect();
    let [[x0, y0], [x1, y1]] = ends[..] else {
        panic!("line {}: expected two ends, got {ends:?}", line.id);
    };
    [(x0 + x1) / 2.0, (y0 + y1) / 2.0]
}

/// What the API tells about one sketch.
pub(super) fn sketch_info(world: &BddWorld, sketch: i64) -> SketchInfo {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let mut sketches = listed.sketches.unwrap_or_default().into_iter();
    let found = sketches.find(|info| info.index == sketch);
    found.unwrap_or_else(|| panic!("sketch {sketch}: expected in the part"))
}

/// The keys of the faces of a body that have this kind of surface.
///
/// # Example
/// `let walls = drawn_part::faces_of_kind(world, 0, "cylinder");`
pub(super) fn faces_of_kind(world: &BddWorld, body: usize, kind: &str) -> Vec<String> {
    let client = world.client().expect("wire client");
    let has_kind = |key: &String| {
        let args = BodyFaceGeometryArgs {
            body_index: i64::try_from(body).expect("body index"),
            face_key: key.clone(),
            ..Default::default()
        };
        let geometry = client.body().face_geometry(&args);
        geometry.expect("body.faceGeometry").surface.kind == kind
    };
    let mut faces = face_keys(world, body);
    faces.retain(has_kind);
    faces
}
