// SPDX-License-Identifier: GPL-2.0-only
//! A drawing view shows the model as a viewer sees it: not mirrored, and cut where the line is.
use crate::{
    DrawingBaseViewDefinition as View, DrawingProjectionService as Proj,
    model::auxiliary_frame_from_parent_edge, projection_tests::add_box, view_frame::ViewFrame,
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
fn an_auxiliary_view_is_as_upright_as_its_parent() {
    let front = ViewFrame::standard(BASE_VIEW_FRONT).unwrap();
    for edge in [[0., 1.], [1., 0.], [0.6, 0.8]] {
        let frame = auxiliary_frame_from_parent_edge(front, edge, 1.).unwrap();
        let [on_view, on_parent] = [ViewFrame::from_saved(frame), front].map(|f| f.direction(edge));
        // tol:unit_normal
        assert!(
            (0..3).all(|k| (on_view[k] - on_parent[k]).abs() < 1e-12),
            "{edge:?}"
        );
    }
}

#[test]
fn an_auxiliary_view_looks_from_the_left_of_its_edge() {
    let frame = auxiliary_frame_from_parent_edge(
        ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
        [0., 1.],
        1.,
    )
    .unwrap();
    assert_eq!(frame.normal, [-1., 0., 0.]);
    let frame = auxiliary_frame_from_parent_edge(
        ViewFrame::standard(BASE_VIEW_FRONT).unwrap(),
        [1., 0.],
        1.,
    )
    .unwrap();
    assert_eq!(frame.normal, [0., 0., 1.]);
}
