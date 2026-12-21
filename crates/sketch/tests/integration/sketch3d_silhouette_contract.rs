// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for 3D Sketch catalog/REPL registration, multi-body silhouette refs,
//! and custom work-axis/plane silhouette direction resolution (#4303).

use oblikovati_api::{
    Error,
    wire::{
        AddSketch3DSurfaceCurveArgs, CreateSketch3DArgs, METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        METHOD_SKETCH3_D_CREATE, SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{CatalogState, CommandCatalog, CommandRepl};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch3D, SketchToolSlice};

type RawFace = (Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>);
type RawSeg = (Vec<String>, [[f64; 3]; 2]);

fn face_quad(prefix: &str, tag: &str, normal: [f64; 3], pts: [[f64; 3]; 4]) -> RawFace {
    let key = format!("{prefix}_{tag}").into_bytes();
    let [a, b, c, d] = pts;
    let segs = vec![[a, b], [b, c], [c, d], [d, a]];
    (key, normal, segs)
}

fn quad_layer(x0: f64, z: f64) -> [[f64; 3]; 4] {
    let x1 = x0 + 1.0;
    let a = [x0, 0.0, z];
    let b = [x1, 0.0, z];
    let c = [x1, 1.0, z];
    let d = [x0, 1.0, z];
    [a, b, c, d]
}

fn box_faces(prefix: &str, x0: f64) -> Vec<RawFace> {
    let (p, q) = (quad_layer(x0, 0.0), quad_layer(x0, 1.0));
    vec![
        face_quad(prefix, "top", [0.0, 0.0, 1.0], q),
        face_quad(prefix, "bot", [0.0, 0.0, -1.0], p),
        face_quad(prefix, "s0", [0.0, -1.0, 0.0], [p[0], p[1], q[1], q[0]]),
        face_quad(prefix, "s1", [1.0, 0.0, 0.0], [p[1], p[2], q[2], q[1]]),
        face_quad(prefix, "s2", [0.0, 1.0, 0.0], [p[2], p[3], q[3], q[2]]),
        face_quad(prefix, "s3", [-1.0, 0.0, 0.0], [p[3], p[0], q[0], q[3]]),
    ]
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
        (&[], &[], &[], &[]),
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
    bodies: &[(String, Vec<RawFace>)],
    segs: &[RawSeg],
    args: AddSketch3DSurfaceCurveArgs,
) -> Result<Vec<u8>, Error> {
    let req = serde_json::to_vec(&args).expect("encode");
    Sketch3D::dispatch_wire_command_with_host(
        sketches,
        params,
        ids,
        (bodies, &[], &[], segs),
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
    let bodies = vec![
        ("Solid1".into(), box_faces("b1", 0.0)),
        ("Solid2".into(), box_faces("b2", 5.0)),
    ];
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
    let bodies = vec![("Solid1".into(), box_faces("b1", 0.0))];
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
    let bodies = vec![("Solid1".into(), box_faces("b1", 0.0))];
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
