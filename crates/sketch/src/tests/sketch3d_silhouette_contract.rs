// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for 3D Sketch catalog/REPL registration, multi-body silhouette refs,
//! and custom work-axis/plane silhouette direction resolution (#4303).

use crate::{DocumentSketches, Sketch3D, SketchToolSlice, SpatialHostGeometry};
use oblikovati_api::{
    Error,
    wire::{
        AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        METHOD_SKETCH3_D_CREATE, METHOD_SKETCH3_D_ENTITIES, SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{CatalogState, CommandCatalog, CommandRepl};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

type RawSeg = (Vec<String>, [[f64; 3]; 2]);
type OutlinePart = (Option<[[f64; 3]; 2]>, Vec<[f64; 3]>);

struct FakeBody {
    name: String,
    faces: Vec<Vec<u8>>,
}

/// A body with six named faces. Its outline is a line, and a half circle for a view along Z.
fn fake_body(name: &str, prefix: &str) -> FakeBody {
    let faces = ["top", "bot", "s0", "s1", "s2", "s3"];
    let faces = faces.map(|tag| format!("{prefix}_{tag}").into_bytes());
    FakeBody {
        name: name.into(),
        faces: faces.to_vec(),
    }
}

fn fake_outline(direction: [f64; 3]) -> Result<Vec<OutlinePart>, String> {
    let line = (None, vec![[1.0, 0.0, 0.0], [1.0, 0.0, 2.0]]);
    let circle = Some([[0.0; 3], [0.0, 0.0, 1.0]]);
    let half = (
        circle,
        vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]],
    );
    match direction {
        [0.0, 0.0, 1.0] => Ok(vec![line, half]),
        [0.0, 1.0, 0.0] => Ok(vec![half]),
        [1.0, 0.0, 0.0] => Ok(Vec::new()),
        _ => Err("a face without a normal".into()),
    }
}

fn seed_sketch() -> (DocumentSketches, ParameterSheet, RecipeIdAllocator) {
    let mut sketches = DocumentSketches::default();
    let params = ParameterSheet::new(UnitsOfMeasure::default());
    let mut ids = RecipeIdAllocator::default();
    let req = serde_json::to_vec(&CreateSketch3DArgs { name: "S1".into() }).expect("encode");
    Sketch3D::dispatch_wire_command_with_host(
        &mut sketches,
        &params,
        &mut ids,
        &SpatialHostGeometry::default(),
        METHOD_SKETCH3_D_CREATE,
        &req,
    )
    .expect("create 3D sketch");
    (sketches, params, ids)
}

fn run_silhouette(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    bodies: &[FakeBody],
    segs: &[RawSeg],
    args: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let req = serde_json::to_vec(&args).expect("encode");
    let mut host = SpatialHostGeometry::default();
    for body in bodies {
        host.add_body(body.name.clone(), body.faces.clone(), fake_outline);
    }
    for (names, ends) in segs {
        host.add_segment(names.clone(), *ends);
    }
    Sketch3D::dispatch_wire_command_with_host(
        sketches,
        params,
        ids,
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &req,
    )
}

#[test]
fn sketch3d_catalog_registers_line3d_and_commits_inline_coords() {
    let mut catalog = CommandCatalog::new();
    catalog.set_catalog_state(CatalogState {
        has_active_document: true,
        ..CatalogState::default()
    });
    SketchToolSlice::register_slices(&mut catalog).expect("register slices");
    let mut repl = CommandRepl::new(catalog);
    SketchToolSlice::register_tool_factories(&mut repl);
    let res = repl.submit(&SubmitCommandLineArgs {
        line: "LINE3D 0,0,0 10,0,5".into(),
    });
    assert!(res.error.is_empty(), "unexpected error: {}", res.error);
    assert!(repl.take_pending_commit().is_some());
    assert_eq!(repl.scrollback().last_command(), Some("Sketch3D.Line"));
}

#[test]
fn multi_body_silhouette_maps_face_refs_to_owning_bodies_and_keeps_all() {
    let (mut sketches, params, mut ids) = seed_sketch();
    let bodies = vec![fake_body("Solid1", "b1"), fake_body("Solid2", "b2")];
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: 0,
        kind: "silhouette".into(),
        face_refs: Some(vec!["face:0".into(), "face:6".into()]),
        view_dir: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    };
    run_silhouette(&mut sketches, &params, &mut ids, &bodies, &[], args).expect("multi-body");
    let curves = sketches.spatial_sketches()[0].silhouette_curves();
    let names: Vec<&str> = curves.iter().map(|c| c.body_name.as_str()).collect();
    assert_eq!(names, vec!["Solid1", "Solid2"]);
}

#[test]
fn silhouette_resolves_custom_work_axis_direction_from_host() {
    let (mut sketches, params, mut ids) = seed_sketch();
    let bodies = vec![fake_body("Solid1", "b1")];
    let segs: Vec<RawSeg> = vec![(
        vec!["Work Axis1".into(), "axis/1".into()],
        [[0.0; 3], [0.0, 0.0, 1.0]],
    )];
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: 0,
        kind: "silhouette".into(),
        face_refs: Some(vec!["Solid1".into()]),
        work_refs: Some(vec!["Work Axis1".into()]),
        ..Default::default()
    };
    run_silhouette(&mut sketches, &params, &mut ids, &bodies, &segs, args).expect("work axis");
    let curves = sketches.spatial_sketches()[0].silhouette_curves();
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].direction, [0.0, 0.0, 1.0]);
}

#[test]
fn silhouette_rejects_out_of_range_face_ref_instead_of_body0_fallback() {
    let (mut sketches, params, mut ids) = seed_sketch();
    let bodies = vec![fake_body("Solid1", "b1")];
    let args = AddSketch3DSurfaceCurveArgs {
        sketch_index: 0,
        kind: "silhouette".into(),
        face_refs: Some(vec!["face:99".into()]),
        view_dir: Some(vec![0.0, 0.0, 1.0]),
        ..Default::default()
    };
    let err = run_silhouette(&mut sketches, &params, &mut ids, &bodies, &[], args)
        .expect_err("out-of-range face ref must fail");
    assert!(err.0.contains("face:99"));
}

fn silhouette_along(view_dir: Vec<f64>) -> AddSketch3DSurfaceCurveArgs {
    AddSketch3DSurfaceCurveArgs {
        kind: "silhouette".into(),
        view_dir: Some(view_dir),
        ..Default::default()
    }
}

#[test]
fn the_silhouette_keeps_the_lines_and_the_circles_of_the_host() {
    let (mut sketches, params, mut ids) = seed_sketch();
    let bodies = [fake_body("Solid1", "b1")];
    for direction in [vec![0.0, 0.0, 1.0], vec![0.0, 1.0, 0.0]] {
        let args = silhouette_along(direction);
        run_silhouette(&mut sketches, &params, &mut ids, &bodies, &[], args).expect("outline");
    }
    let curves = sketches.spatial_sketches()[0].silhouette_curves();
    assert_eq!((curves[0].segments.len(), curves[0].arcs.len()), (1, 1));
    assert_eq!((curves[1].segments.len(), curves[1].arcs.len()), (0, 1));
    assert!(curves[1].arcs[0].round.is_some());
    let request = serde_json::json!({"sketchIndex": 0}).to_string();
    let listed = Sketch3D::dispatch_wire_query(
        &sketches,
        "document",
        METHOD_SKETCH3_D_ENTITIES,
        request.as_bytes(),
    );
    let listed: serde_json::Value = serde_json::from_slice(&listed.unwrap()).unwrap();
    let points = |at: usize| listed["entities"][at]["points"].as_array().unwrap().len();
    // One pair of points for the line, and one for each of the two chords of the half circle.
    assert_eq!((points(0), points(1)), (6, 4), "{listed}");
    assert_eq!(listed["entities"][1]["radius"], 1.0, "{listed}");
}

#[test]
fn an_outline_that_is_empty_or_fails_is_refused_with_the_body_and_the_direction() {
    let (mut sketches, params, mut ids) = seed_sketch();
    let bodies = [fake_body("Solid1", "b1")];
    let cases = [
        (vec![1.0, 0.0, 0.0], "no silhouette edges"),
        (vec![0.0, -1.0, 0.0], "a face without a normal"),
    ];
    for (direction, cause) in cases {
        let args = silhouette_along(direction.clone());
        let refused = run_silhouette(&mut sketches, &params, &mut ids, &bodies, &[], args);
        let refused = refused.expect_err("no outline").0;
        let direction = format!("{direction:?}");
        for part in ["Solid1", cause, direction.as_str()] {
            assert!(refused.contains(part), "{refused}: expected {part}");
        }
    }
}
