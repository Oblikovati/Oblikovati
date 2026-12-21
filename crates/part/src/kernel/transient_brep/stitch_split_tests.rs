// SPDX-License-Identifier: GPL-2.0-only
//! Stitch and face-split tests for transient bodies (Oblikovati.API v0.171.0).
use super::{FaceSplitSpec, TransientBrepRegistry, UvSplitCurve};
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkbrep::{brep_tools::uv_bounds, topods};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
use oblikovati_api::wire::{BrepSplitFacesResult, CreatePrimitiveArgs};

const TOL: f64 = 1e-6;

fn block(registry: &mut TransientBrepRegistry, min: [f64; 3], max: [f64; 3]) -> i64 {
    let args = CreatePrimitiveArgs {
        kind: "block".into(),
        min: Some(min.to_vec()),
        max: Some(max.to_vec()),
        ..Default::default()
    };
    registry.create_primitive(&args).unwrap().handle
}

/// Two open sheets that together bound a 2 cm cube.
fn open_box_halves(registry: &mut TransientBrepRegistry) -> [i64; 2] {
    let half: Vec<String> = (0..3).map(|i| format!("face:{i}")).collect();
    [true, false].map(|keep| {
        let handle = block(registry, [0.0; 3], [2.0; 3]);
        registry.delete_faces(handle, &half, keep).unwrap();
        handle
    })
}

fn stitch_halves(maintain_as_surface: bool) -> oblikovati_api::wire::BrepHandleResult {
    let mut registry = TransientBrepRegistry::new();
    let operands =
        open_box_halves(&mut registry).map(|handle| registry.operand_from_handle(handle).unwrap());
    registry
        .stitch(&operands, 0.01, maintain_as_surface)
        .unwrap()
}

/// The lower (u, v) corner of `face:0` on the 2 cm test cube; its range is 2 cm in u and in v.
fn face_origin() -> [f64; 2] {
    let mut registry = TransientBrepRegistry::new();
    let cube = block(&mut registry, [0.0; 3], [2.0; 3]);
    let shape = registry.shape(cube).unwrap();
    let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let (u0, _, v0, _) = uv_bounds(&topods::face(&faces[0]).unwrap()).unwrap();
    [u0, v0]
}

/// A curve with `points` measured from the lower (u, v) corner of `face:0`.
fn uv_curve(points: &[[f64; 2]], id: &str) -> UvSplitCurve {
    let [u0, v0] = face_origin();
    UvSplitCurve {
        points: points.iter().map(|[u, v]| [u0 + u, v0 + v]).collect(),
        associative_id: id.into(),
    }
}

fn split_spec(face_keys: &[&str], uv_curves: Vec<UvSplitCurve>) -> FaceSplitSpec {
    FaceSplitSpec {
        face_keys: face_keys.iter().map(|key| (*key).to_owned()).collect(),
        uv_curves,
        tools: Vec::new(),
        keep_parent_keys: true,
    }
}

fn split_cube(
    registry: &mut TransientBrepRegistry,
    spec: &FaceSplitSpec,
) -> Result<BrepSplitFacesResult, String> {
    let cube = block(registry, [0.0; 3], [2.0; 3]);
    let target = registry.operand_from_handle(cube).unwrap();
    registry.split_faces(&target, spec)
}

fn face_area(registry: &TransientBrepRegistry, handle: i64, key: &str) -> f64 {
    let entry = registry.entry(handle).unwrap();
    let index = entry.face_keys.iter().position(|k| k == key).unwrap();
    let faces = collect_unique_shapes(&entry.shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let mut props = GProps::new();
    BRepGProp::surface_properties(&faces[index], &mut props, true, false).unwrap();
    props.mass().abs()
}

#[test]
fn stitch_closes_two_open_sheets_into_one_solid() {
    let stitched = stitch_halves(false);
    assert!(stitched.stats.solid);
    assert_eq!((stitched.stats.faces, stitched.stats.edges), (6, 12));
    assert!((stitched.stats.volume - 8.0).abs() < TOL, "{stitched:?}");
}

#[test]
fn stitch_keeps_a_closed_quilt_as_a_surface_on_request() {
    let quilt = stitch_halves(true);
    assert!(!quilt.stats.solid);
    assert_eq!((quilt.stats.shells, quilt.stats.faces), (1, 6));
}

#[test]
fn stitch_refuses_one_source_and_a_negative_tolerance() {
    let mut registry = TransientBrepRegistry::new();
    let halves =
        open_box_halves(&mut registry).map(|handle| registry.operand_from_handle(handle).unwrap());
    let single = registry.stitch(&halves[..1], 0.01, false).unwrap_err();
    assert!(single.contains("sources count 1"), "{single}");
    let negative = registry.stitch(&halves, -0.5, false).unwrap_err();
    assert!(negative.contains("-0.5"), "{negative}");
}

#[test]
fn stitched_body_without_a_definition_has_a_base_feature_model() {
    let mut registry = TransientBrepRegistry::new();
    let operands =
        open_box_halves(&mut registry).map(|handle| registry.operand_from_handle(handle).unwrap());
    let handle = registry.stitch(&operands, 0.01, false).unwrap().handle;
    let model = registry.model_for_handle(handle).unwrap();
    assert!(model.solid);
    let rebuilt = registry.create_from_model_definition(&model).unwrap();
    assert!(
        (rebuilt.stats.volume - 8.0).abs() < TOL,
        "expected the 8 cm3 cube from the extracted model"
    );
}

#[test]
fn uv_line_splits_one_face_and_names_the_side_on_its_left() {
    let mut registry = TransientBrepRegistry::new();
    // The line goes in +v at u = 0.5, so u < 0.5 is on its left.
    let spec = split_spec(
        &["face:0"],
        vec![uv_curve(&[[0.5, -1.0], [0.5, 3.0]], "flap")],
    );
    let split = split_cube(&mut registry, &spec).unwrap();
    assert!(split.stats.solid);
    assert_eq!(split.stats.faces, 7);
    assert!((split.stats.volume - 8.0).abs() < TOL);
    assert!((face_area(&registry, split.handle, "flap") - 1.0).abs() < TOL);
    assert!((face_area(&registry, split.handle, "face:0") - 3.0).abs() < TOL);
}

#[test]
fn closed_uv_loop_names_its_inside_for_both_drawing_directions() {
    let mut points = vec![[0.5, 0.5], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.5, 0.5]];
    for _ in 0..2 {
        let mut registry = TransientBrepRegistry::new();
        let spec = split_spec(&["face:0"], vec![uv_curve(&points, "hatch")]);
        let split = split_cube(&mut registry, &spec).unwrap();
        assert!((face_area(&registry, split.handle, "hatch") - 0.25).abs() < TOL);
        assert!((face_area(&registry, split.handle, "face:0") - 3.75).abs() < TOL);
        points.reverse();
    }
}

#[test]
fn split_without_parent_keys_numbers_the_unnamed_sub_faces() {
    let mut registry = TransientBrepRegistry::new();
    let mut spec = split_spec(&["face:0"], vec![uv_curve(&[[1.0, -1.0], [1.0, 3.0]], "")]);
    spec.keep_parent_keys = false;
    let split = split_cube(&mut registry, &spec).unwrap();
    let mut keys = split.split_face_keys.unwrap();
    keys.sort();
    assert_eq!(keys, ["face:0/split:1", "face:0/split:2"]);
}

#[test]
fn tool_body_splits_faces_and_keeps_one_solid() {
    let mut registry = TransientBrepRegistry::new();
    let tool = block(&mut registry, [-1.0, -1.0, 1.0], [3.0, 3.0, 4.0]);
    let mut spec = split_spec(&[], Vec::new());
    spec.tools = vec![registry.operand_from_handle(tool).unwrap()];
    let split = split_cube(&mut registry, &spec).unwrap();
    assert!(split.stats.solid);
    assert_eq!(split.stats.faces, 10, "four side faces split in two");
    assert!((split.stats.volume - 8.0).abs() < TOL);
    assert_eq!(split.split_face_keys.unwrap().len(), 8);
}

#[test]
fn split_refusals_name_the_offending_input() {
    let line = |id: &str| uv_curve(&[[1.0, -1.0], [1.0, 3.0]], id);
    let inside = uv_curve(&[[0.5, 0.5], [1.0, 0.5]], "stub");
    let cases = [
        (split_spec(&["face:9"], vec![line("")]), "face:9"),
        (split_spec(&[], vec![line("")]), "6 selected faces"),
        (
            split_spec(&["face:0"], Vec::new()),
            "at least one split tool",
        ),
        (
            split_spec(&["face:0"], vec![uv_curve(&[[0.0, 0.0]], "")]),
            "points count 1",
        ),
        (
            split_spec(&["face:0"], vec![uv_curve(&[[1.0, 1.0], [1.0, 1.0]], "")]),
            "two distinct finite points",
        ),
        (
            split_spec(&["face:0"], vec![inside]),
            "divide no selected face",
        ),
    ];
    for (spec, expected) in cases {
        let error = split_cube(&mut TransientBrepRegistry::new(), &spec).unwrap_err();
        assert!(error.contains(expected), "expected {expected:?} in {error}");
    }
}

#[test]
fn two_curves_that_name_one_sub_face_are_refused() {
    let mut registry = TransientBrepRegistry::new();
    let up = uv_curve(&[[1.5, -1.0], [1.5, 3.0]], "a");
    let down = uv_curve(&[[0.5, 3.0], [0.5, -1.0]], "b");
    let error = split_cube(&mut registry, &split_spec(&["face:0"], vec![up, down])).unwrap_err();
    assert!(
        error.contains("\"a\"") && error.contains("\"b\""),
        "{error}"
    );
}
