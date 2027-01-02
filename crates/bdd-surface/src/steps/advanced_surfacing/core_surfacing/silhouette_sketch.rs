// SPDX-License-Identifier: GPL-2.0-only
//! The silhouette of a surface goes into a sketch and follows the surface, and a curve of a sketch
//! goes onto the surface (#4405).

use super::section_sketches::{finish_sketch, plane_at, sketch_on};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, edge_samples, edit_arguments, face_key, feature_id, nearest_on_surface,
            },
            ops::fillet::add_fillet_on,
            shared::add_named_feature,
            tool_picks::{accept, begin, made, pick_at, pick_face_near, pick_from_corner},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::wire::{
    AddSketchEntityArgs, FeatureRefArgs, ProjectSilhouetteArgs, SketchArgs, SketchEntityInfo,
};
use serde_json::json;

const SURFACE: &str = "ClassASrf1";
/// Side in cm of the flat surface, which has a corner at the origin.
const SIDE: f64 = 10.0;
/// The ends of the sketch line, which is above the surface, and its height, in cm.
const LINE: [[f64; 2]; 2] = [[4.0, -1.0], [4.0, 11.0]];
const ABOVE: f64 = 3.0;
const MODEL_CM: f64 = 1e-5; // tol:display

#[when("I project its silhouette into a 2D sketch")]
fn when_project_silhouette(world: &mut BddWorld) {
    let sketch_index = sketch_on(world, "xy");
    let args = ProjectSilhouetteArgs {
        sketch_index,
        face_ref: face_key(world, SURFACE),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.sketch().project_silhouette(&args);
    let made = made.unwrap_or_else(|cause| panic!("sketch.projectSilhouette({args:?}): {cause}"));
    assert!(made.healthy, "{made:?}");
    finish_sketch(world, sketch_index);
}

#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
fn when_project_sketch_curve_onto_surface(world: &mut BddWorld) {
    let plane = plane_at(world, "origin/plane/xy", &format!("{ABOVE} cm"));
    let sketch_index = sketch_on(world, &plane);
    let line = AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(LINE.map(|at| Some(at.to_vec())).to_vec()),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&line);
    added.unwrap_or_else(|cause| panic!("sketch.addEntity({line:?}): {cause}"));
    finish_sketch(world, sketch_index);
    begin(world, "Surface.ProjectCos");
    set_open_choice(world, "Vector Options", "Z");
    pick_from_corner(world, "Curve", [LINE[0][0], 5.0, ABOVE]);
    expect::field_value(world, "Curve", "1/1");
    pick_face_near(world, "Surface", [8.0, 5.0, 0.0]);
    accept(world);
}

fn silhouette(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let client = world.client().expect("wire client");
    let read = client.sketch().entities(&SketchArgs { sketch_index: 0 });
    let all = read.expect("sketch.entities").entities.unwrap_or_default();
    let is_projected = |it: &SketchEntityInfo| it.reference && it.kind != "point";
    all.into_iter().filter(is_projected).collect()
}

/// The silhouette is the rectangle from the origin to `corner` in cm.
fn assert_rectangle(world: &BddWorld, corner: [f64; 2]) {
    let curves = silhouette(world);
    assert_eq!(curves.len(), 4, "the sides of the surface: {curves:?}");
    let points = curves.iter().filter_map(|it| it.points.clone());
    let points: Vec<Vec<f64>> = points.flatten().flatten().collect();
    for axis in 0..2 {
        let places = points.iter().map(|at| at[axis]);
        let (low, high) = places.fold((f64::MAX, f64::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        });
        let is_there = low.abs() <= MODEL_CM && (high - corner[axis]).abs() <= MODEL_CM;
        assert!(
            is_there,
            "expected 0 to {} cm, got {low} to {high}",
            corner[axis]
        );
    }
}

/// The curves are on the border of the surface, and they follow a change of it.
#[then("the 2D sketch holds the associative silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut BddWorld) {
    assert_rectangle(world, [SIDE, SIDE]);
    for width in [12.0, SIDE] {
        let row = |y: f64| [0.0, 0.5, 1.0].map(|part| [width * part, y, 0.0]);
        let rows = [row(0.0), row(SIDE / 2.0), row(SIDE)];
        edit_arguments(world, SURFACE, &json!({ "uCurves": rows }));
        assert_rectangle(world, [width, SIDE]);
    }
}

fn is_trim_boundary(world: &BddWorld, name: &str) -> bool {
    let args = FeatureRefArgs {
        id: feature_id(world, name),
    };
    let client = world.client().expect("wire client");
    let read = client.features().get(&args);
    let read = read.unwrap_or_else(|cause| panic!("features.get({name:?}): {cause}"));
    let report = read.feature.outputs.and_then(|made| made.surface_report);
    let state = report.and_then(|report| report.curve_on_surface);
    state.is_some_and(|state| state.used_by_trim)
}

#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
fn then_surface_holds_cos_accepted_by_trim_and_fillet(world: &mut BddWorld) {
    let curve = made(world);
    assert!(curve.starts_with("CurveOnSurface"), "{curve:?}");
    let places: Vec<Point3> = edge_samples(world, &curve, 0, 9);
    let (gap, _) = nearest_on_surface(world, SURFACE, &places);
    let off = places.iter().map(|at| (at[0] - LINE[0][0]).abs());
    let off = off.fold(gap, f64::max);
    assert!(
        off <= MODEL_CM,
        "{off} cm from the line on the surface: {places:?}"
    );
    begin(world, "Surface.Trim");
    pick_at(world, "Target Surface", [8.0, 5.0, 0.0]);
    // From above, the line of the sketch covers the curve.
    pick_from_corner(
        world,
        "Cutting Plane, Edge, or Curve",
        [LINE[0][0], 5.0, 0.0],
    );
    accept(world);
    let trimmed = made(world);
    assert!(is_trim_boundary(world, &curve), "{curve:?} in {trimmed:?}");
    accept_fillet(world, &trimmed);
}

/// A wall stands on the new border, which is the curve on the surface, and the fillet rounds the
/// corner between the two surfaces.
fn accept_fillet(world: &mut BddWorld, trimmed: &str) {
    let x = LINE[0][0];
    let row = |y: f64| [0.0, 2.0, 4.0].map(|height| [x, y, height]);
    let rows = [row(0.0), row(SIDE / 2.0), row(SIDE)];
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), "Wall1");
    let sides = (face_key(world, trimmed), face_key(world, "Wall1"));
    add_fillet_on(world, sides, json!({ "radius": "5 mm" }), "EdgeFillet1");
    expect::browser_rows(world, &["EdgeFillet1"], true);
}
