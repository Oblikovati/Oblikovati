// SPDX-License-Identifier: GPL-2.0-only
//! A drawing view shows the model as a viewer sees it: not mirrored, and cut where the line is.
use crate::{
    DrawingBaseViewDefinition as View, DrawingProjectionService as Proj,
    model::{DrawingSectionSpec, auxiliary_frame_from_parent_edge},
    projection_tests::add_box,
};
use oblikovati_api::types::*;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartDocument, PartEvaluationService};

/// A plate 0..4 x 0..3 x 0..2 cm and a cube at 5..6 x 4..5 x 2..3 cm: no view of it is symmetric.
fn asymmetric_facets() -> Vec<[[f64; 3]; 3]> {
    let mut facets = box_facets([0., 0., 0.], [4., 3., 2.]);
    facets.extend(box_facets([5., 4., 2.], [6., 5., 3.]));
    facets
}

fn box_facets(low: [f64; 3], high: [f64; 3]) -> Vec<[[f64; 3]; 3]> {
    let corner = |bits: usize| -> [f64; 3] {
        std::array::from_fn(|axis| [low, high][(bits >> axis) & 1][axis])
    };
    let quads = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    quads
        .into_iter()
        .map(|quad: [usize; 4]| quad.map(corner))
        .flat_map(|[a, b, c, d]| [[a, b, c], [a, c, d]])
        .collect()
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn has_point(points: &[[f64; 2]], expected: [f64; 2]) -> bool {
    points
        .iter()
        .any(|p| (p[0] - expected[0]).hypot(p[1] - expected[1]) < 1e-6)
}

/// The sheet y axis points up from the lower edge, as in a DXF file.
#[test]
fn a_view_shows_the_model_not_its_mirror_image() {
    let expected = [
        (BASE_VIEW_FRONT, [1., 0., 0.], [0., 0., 1.]),
        (BASE_VIEW_BACK, [-1., 0., 0.], [0., 0., 1.]),
        (BASE_VIEW_TOP, [1., 0., 0.], [0., 1., 0.]),
        (BASE_VIEW_BOTTOM, [1., 0., 0.], [0., -1., 0.]),
        (BASE_VIEW_RIGHT, [0., 1., 0.], [0., 0., 1.]),
        (BASE_VIEW_LEFT, [0., -1., 0.], [0., 0., 1.]),
    ];
    // The outer corner of the cube, from the centre of the part, in millimetres.
    let corner = [30., 25., 15.];
    for (orientation, right, up) in expected {
        let view = View::new("V", orientation, 1., [0., 0.]).unwrap();
        let shown = Proj::sample_shaded_from_meshes(&view, &asymmetric_facets()).unwrap();
        let points: Vec<_> = shown.iter().flat_map(|facet| facet.points).collect();
        let at = [dot(corner, right), dot(corner, up)];
        assert!(has_point(&points, at), "{orientation:?}: expected {at:?}");
    }
}

#[test]
fn the_exact_curves_and_the_shaded_facets_agree() {
    let mut part = PartDocument::new(DocumentId::new(803).unwrap(), "Asymmetric");
    let mut service = PartEvaluationService::new();
    add_box(&mut part, &mut service, 10, [0., 0., 0., 4., 3., 2.]);
    add_box(&mut part, &mut service, 30, [2., 5., 4., 1., 1., 1.]);
    let part = service.evaluate(&mut part).unwrap();
    let view = View::new("V", BASE_VIEW_FRONT, 1., [100., 50.]).unwrap();
    let drawn = Proj::project_part(&view, &part).unwrap();
    let points: Vec<_> = drawn.lines.iter().flat_map(|l| l.points.clone()).collect();
    assert!(has_point(&points, [130., 65.]), "{points:?}");
}

/// The normal of an auxiliary view is on the left of the parent edge, as the sheet shows it.
#[test]
fn an_auxiliary_view_looks_from_the_left_of_its_edge() {
    let frame = auxiliary_frame_from_parent_edge(BASE_VIEW_FRONT, [0., 1.], 1.).unwrap();
    assert_eq!(frame.normal, [-1., 0., 0.]);
    let frame = auxiliary_frame_from_parent_edge(BASE_VIEW_FRONT, [1., 0.], 1.).unwrap();
    assert_eq!(frame.normal, [0., 0., 1.]);
}

fn vertical_section(at_x_mm: f64) -> DrawingSectionSpec {
    let line = [[at_x_mm, -40.], [at_x_mm, 40.]];
    serde_json::from_value(serde_json::json!({
        "identifier": "A", "sketchName": "Cut", "linePointsMm": line
    }))
    .unwrap()
}

/// The cube is at 20..30 mm from the centre. A line at 25 mm cuts it and leaves the plate whole.
#[test]
fn a_section_cuts_where_its_line_is() {
    let view = View::new("S", BASE_VIEW_FRONT, 1., [0., 0.]).unwrap();
    let cut = Proj::project_section_from_meshes(
        &view,
        1.,
        &vertical_section(25.),
        HIDDEN_LINE_VIEW_STYLE,
        &asymmetric_facets(),
    )
    .unwrap();
    // The arrow points to +X: only 5 mm of the cube is behind the plane.
    assert!((cut.max_depth_mm - 5.).abs() < 1e-6, "{}", cut.max_depth_mm);
}
