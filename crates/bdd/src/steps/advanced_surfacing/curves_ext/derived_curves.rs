// SPDX-License-Identifier: GPL-2.0-only
//! Steps for curves that the application derives from other geometry: a script offset, the
//! combination of a plan and an elevation, and the silhouette of a surface (#4405).

use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::rebuild_live_document,
        geometry_probe::{
            Point3, dot, edge_key, edge_samples, face_key, minus, nearest_on_edge,
            nearest_on_surface,
        },
        shared::{
            add_named_feature, create_cv_curve, ensure_part_doc, list_model_features,
            rename_feature,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{SKETCH3_D_ENTITY_INTERSECTION, SKETCH3_D_ENTITY_SILHOUETTE},
    wire::{
        AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, ScriptRunArgs, SelectArgs, Sketch3DArgs,
    },
};
use serde_json::json;

const SCRIPT_FILE: &str = "offset-picked-curve.lua";
const SCRIPT_SOURCE_CURVE: &str = "ScriptSourceCurve";
const SCRIPT_OFFSET_CURVE: &str = "ScriptOffsetCurve";
const PLAN_CURVE: &str = "PlanCurve";
const ELEVATION_CURVE: &str = "ElevationCurve";
const HORIZON_SPHERE: &str = "HorizonSphere";

/// Largest distance, in cm, between a derived curve and its definition (0.01 mm).
const FIT_CM: f64 = 1e-3;

const OFFSET_SCRIPT: &str = r#"
local picked = oblikovati.call("model.selection", {}).refs[1]
local made = oblikovati.call("features.add", {kind = "editCurve", args = {
  curve = {referenceKey = picked}, operation = "offset", plane = "xy", distance = "5 mm"}})
print(string.format("%d", made.id))
"#;

#[given("a saved script that offsets a picked curve")]
fn given_saved_offset_script(world: &mut BddWorld) {
    let file = world
        .ensure_scratch_dir()
        .expect("scratch directory")
        .join(SCRIPT_FILE);
    std::fs::write(&file, OFFSET_SCRIPT).expect("save the offset script");
    let cvs = [[0.0; 3], [3.0, 1.0, 0.0], [7.0, 1.0, 0.0], [10.0, 0.0, 0.0]];
    create_cv_curve(world, SCRIPT_SOURCE_CURVE, &cvs);
}

#[when("I run it in the player with a curve selected")]
fn when_run_script_with_curve_selected(world: &mut BddWorld) {
    let file = world
        .ensure_scratch_dir()
        .expect("scratch directory")
        .join(SCRIPT_FILE);
    let source = std::fs::read_to_string(&file).expect("read the saved script");
    let curve = edge_key(world, SCRIPT_SOURCE_CURVE, 0);
    let client = world.client().expect("wire client");
    client
        .model()
        .select(&SelectArgs {
            refs: Some(vec![curve]),
            mode: "replace".into(),
        })
        .expect("model.select(curve)");
    let reply = client
        .scripts()
        .run(&ScriptRunArgs { source, wall_ms: 0 })
        .expect("scripts.run");
    assert_eq!(reply.error, "", "expected a script without an error");
    let made = reply.output.trim().parse();
    let id = made.unwrap_or_else(|e| panic!("script output {:?}: {e}", reply.output));
    rename_feature(world, id, SCRIPT_OFFSET_CURVE);
}

#[then("the offset curve is created in the scene")]
fn then_offset_curve_created(world: &mut BddWorld) {
    let offset = edge_samples(world, SCRIPT_OFFSET_CURVE, 0, 21);
    let distances = nearest_on_edge(world, SCRIPT_SOURCE_CURVE, 0, &offset).distances;
    assert!(
        distances.iter().all(|d| (d - 0.5).abs() <= FIT_CM),
        "expected each point 0.5 cm from the picked curve, got {distances:?}"
    );
}

/// Make a planar plan curve (z = 0) and an elevation curve (y = 0) over two ranges of X.
fn create_plan_and_elevation(world: &mut BddWorld, plan: [f64; 2], elevation: [f64; 2]) {
    let at = |range: [f64; 2], part: f64| range[0] + (range[1] - range[0]) * part;
    let plan_cvs = [(0.0, 0.0), (0.3, 4.0), (0.7, -1.0), (1.0, 3.0)];
    let elevation_cvs = [(0.0, 0.0), (0.4, 3.0), (0.6, 1.0), (1.0, 4.0)];
    let plan_cvs = plan_cvs.map(|(part, y)| [at(plan, part), y, 0.0]);
    let elevation_cvs = elevation_cvs.map(|(part, z)| [at(elevation, part), 0.0, z]);
    create_cv_curve(world, PLAN_CURVE, &plan_cvs);
    create_cv_curve(world, ELEVATION_CURVE, &elevation_cvs);
}

#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
fn given_plan_and_elevation_curves(world: &mut BddWorld) {
    create_plan_and_elevation(world, [0.0, 10.0], [0.0, 10.0]);
}

#[given(
    regex = r"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"
)]
fn given_plan_and_elevation_ranges(world: &mut BddWorld, x0: f64, x1: f64, x2: f64, x3: f64) {
    create_plan_and_elevation(world, [x0, x1], [x2, x3]);
}

/// Sweep the curve `name` along `direction`, and give the reference key of the new face.
fn projection_sheet(world: &mut BddWorld, name: &str, direction: Point3) -> String {
    let sheet = format!("{name}Sheet");
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "edgeRefs": [edge_key(world, name, 0)],
        "type": "sweep", "direction": direction, "distance": "100 mm"
    });
    add_named_feature(world, "ruledSurface", args, &sheet);
    face_key(world, &sheet)
}

/// Add a curve that the application derives from `faces` to a new 3D sketch.
fn derive_sketch_curve(world: &BddWorld, args: AddSketch3DSurfaceCurveArgs) {
    let client = world.client().expect("wire client");
    let sketch = client
        .sketch3_d()
        .create(&CreateSketch3DArgs::default())
        .expect("sketch3d.create");
    assert_eq!(sketch.sketch_index, 0, "expected the first 3D sketch");
    // Some scenarios expect a refusal, thus the Then step decides if this is a failure.
    match client.sketch3_d().add_surface_curve(&args) {
        Ok(made) => assert!(made.healthy, "expected resolved face references: {made:?}"),
        Err(refusal) => eprintln!("sketch3d.addSurfaceCurve({}): {refusal}", args.kind),
    }
}

/// No 3D sketch has a curve that the application derived from faces.
///
/// # Example
/// `assert_no_derived_curve(world);`
pub(crate) fn assert_no_derived_curve(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let sketches = client.sketch3_d().list().expect("sketch3d.list").sketches;
    for index in 0..sketches.unwrap_or_default().len() {
        let sketch_index = i64::try_from(index).expect("sketch index");
        let found = client
            .sketch3_d()
            .entities(&Sketch3DArgs { sketch_index })
            .expect("sketch3d.entities")
            .entities;
        let found = found.unwrap_or_default();
        assert!(found.is_empty(), "expected no derived curve, got {found:?}");
    }
}

/// Points of the only curve of `kind` in the first 3D sketch.
fn derived_curve_points(world: &BddWorld, kind: &str) -> Vec<Point3> {
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: 0 })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    let curves: Vec<_> = entities.into_iter().filter(|e| e.kind == kind).collect();
    assert_eq!(curves.len(), 1, "expected one {kind} curve, got {curves:?}");
    let points = curves[0].points.clone().unwrap_or_default();
    let points = points.into_iter().flatten();
    points
        .map(|p| {
            p.try_into()
                .unwrap_or_else(|p| panic!("{p:?}: expected [x, y, z]"))
        })
        .collect()
}

#[when("I combine them")]
fn when_combine_curves(world: &mut BddWorld) {
    if !list_model_features(world)
        .iter()
        .any(|f| f.name == PLAN_CURVE)
    {
        // Combine Surfaces uses the same words, and the application has no such operation.
        rebuild_live_document(world);
        return;
    }
    let plan = projection_sheet(world, PLAN_CURVE, [0.0, 0.0, 1.0]);
    let elevation = projection_sheet(world, ELEVATION_CURVE, [0.0, 1.0, 0.0]);
    derive_sketch_curve(
        world,
        AddSketch3DSurfaceCurveArgs {
            kind: SKETCH3_D_ENTITY_INTERSECTION.0.into_owned(),
            face_refs: Some(vec![plan, elevation]),
            ..Default::default()
        },
    );
}

/// The view of `curve` along `axis` lies on the planar curve `name` and covers its full length.
fn assert_view_matches(world: &BddWorld, curve: &[Point3], axis: usize, name: &str) {
    let mut view = curve.to_vec();
    view.iter_mut().for_each(|p| p[axis] = 0.0);
    let hit = nearest_on_edge(world, name, 0, &view);
    let worst = hit.distances.iter().copied().fold(0.0, f64::max);
    assert!(
        worst <= FIT_CM,
        "view along axis {axis}: {worst} cm from {name}"
    );
    let mut params = hit.params;
    params.sort_by(f64::total_cmp);
    let (first, last) = (params[0], params[params.len() - 1]);
    assert!(
        first <= 1e-3 && last >= 1.0 - 1e-3,
        "view along axis {axis}: expected all of {name}, got {first}..{last}"
    );
}

#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
fn then_combined_curve_matches_views(world: &mut BddWorld) {
    let curve = derived_curve_points(world, &SKETCH3_D_ENTITY_INTERSECTION.0);
    assert_view_matches(world, &curve, 2, PLAN_CURVE);
    assert_view_matches(world, &curve, 1, ELEVATION_CURVE);
}

fn create_horizon_sphere(world: &mut BddWorld, radius: &str) {
    ensure_part_doc(world);
    let args = json!({"shape": "sphere", "radius": radius});
    add_named_feature(world, "surfacePrimitive", args, HORIZON_SPHERE);
}

#[given("a convex curved surface")]
fn given_convex_curved_surface(world: &mut BddWorld) {
    create_horizon_sphere(world, "40 mm");
}

#[given("a sphere of radius 10 at the origin")]
fn given_sphere_r10_origin(world: &mut BddWorld) {
    create_horizon_sphere(world, "10 mm");
}

/// Direction from the camera to its target.
fn view_direction(world: &BddWorld) -> Point3 {
    let camera = world.client().expect("wire client").view().camera();
    let camera = camera.expect("view.camera");
    minus(
        [camera.target.x, camera.target.y, camera.target.z],
        [camera.eye.x, camera.eye.y, camera.eye.z],
    )
}

fn create_horizon(world: &BddWorld, direction: Point3) {
    derive_sketch_curve(
        world,
        AddSketch3DSurfaceCurveArgs {
            kind: SKETCH3_D_ENTITY_SILHOUETTE.0.into_owned(),
            face_refs: Some(vec![face_key(world, HORIZON_SPHERE)]),
            view_dir: Some(direction.to_vec()),
            ..Default::default()
        },
    );
}

#[when("I create horizon lines as seen along the view direction")]
fn when_create_horizon_lines(world: &mut BddWorld) {
    let direction = view_direction(world);
    create_horizon(world, direction);
}

#[when(
    regex = r#"^I set Horizon Type Orthogonal with View Direction (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_horizon_orthogonal(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    create_horizon(world, [x, y, z]);
}

/// The horizon lies on the surface, where the surface normal is square to `direction`.
fn assert_horizon_for(world: &BddWorld, direction: Point3) -> Vec<Point3> {
    let curve = derived_curve_points(world, &SKETCH3_D_ENTITY_SILHOUETTE.0);
    let (gap, normals) = nearest_on_surface(world, HORIZON_SPHERE, &curve);
    assert!(
        gap <= FIT_CM,
        "expected a curve on the surface, got {gap} cm"
    );
    let length = dot(direction, direction).sqrt();
    let slant = normals.iter().map(|n| (dot(*n, direction) / length).abs());
    let slant = slant.fold(0.0, f64::max);
    assert!(
        slant <= 1e-2,
        "expected normals square to the view, got {slant}"
    );
    curve
}

/// The points go around the circle of `radius` about the origin without a large step.
fn assert_full_circle(curve: &[Point3], radius: f64) {
    let far = |a: &Point3, b: &Point3| dot(minus(*a, *b), minus(*a, *b)).sqrt();
    let opposite = |p: &Point3| {
        let other = p.map(|v| -v);
        curve
            .iter()
            .map(|q| far(q, &other))
            .fold(f64::MAX, f64::min)
    };
    let worst = curve.iter().map(opposite).fold(0.0, f64::max);
    assert!(
        worst <= 0.1 * radius,
        "expected a full circle of {radius} cm, got an open part of {worst} cm"
    );
}

#[then("a curve-on-surface traces the silhouette of the surface for that direction")]
fn then_cos_traces_silhouette(world: &mut BddWorld) {
    let curve = assert_horizon_for(world, view_direction(world));
    assert_full_circle(&curve, 4.0);
}

#[then("one curve-on-surface is created along the equator")]
fn then_one_cos_along_equator(world: &mut BddWorld) {
    let curve = assert_horizon_for(world, [0.0, 0.0, 1.0]);
    assert_full_circle(&curve, 1.0);
    let off = |p: &Point3| (p[0].hypot(p[1]) - 1.0).abs().max(p[2].abs());
    let worst = curve.iter().map(off).fold(0.0, f64::max);
    assert!(
        worst <= FIT_CM,
        "expected the equator, got {worst} cm from it"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arc(degrees: u32) -> Vec<Point3> {
        let angles = (0..=degrees).map(|a| f64::from(a).to_radians());
        angles.map(|a| [a.cos(), a.sin(), 0.0]).collect()
    }

    #[test]
    fn a_full_circle_has_an_opposite_point_for_each_point() {
        assert_full_circle(&arc(360), 1.0);
    }

    #[test]
    #[should_panic(expected = "open part")]
    fn a_half_circle_with_a_gap_is_refused() {
        assert_full_circle(&arc(150), 1.0);
    }
}
