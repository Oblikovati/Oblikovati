// SPDX-License-Identifier: GPL-2.0-only
//! A drawing section comes from the B-rep, not from facets (#4427).
use crate::kernel::{
    DrawingProjectionFrame, TransientBrepRegistry,
    checked_shape::analytic_properties,
    edge_projection::project_edge,
    section_cut::{ViewCut, front_height},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::wire::CreatePrimitiveArgs;
use oblikovati_foundation::{PlanarCurve, PlanarWindow};
use std::f64::consts::PI;

const TOL: f64 = crate::tolerances::PLANARITY_SEW_TOL;

/// A cylinder with a radius of 2 cm from z = 0 to z = 4 cm.
fn cylinder() -> Shape {
    let mut registry = TransientBrepRegistry::new();
    let args = CreatePrimitiveArgs {
        kind: "cylinderCone".into(),
        bottom: Some(vec![0.0; 3]),
        top: Some(vec![0.0, 0.0, 4.0]),
        bottom_radius: 2.0,
        top_radius: 2.0,
        ..Default::default()
    };
    let handle = registry.create_primitive(&args).unwrap().handle;
    registry.shape(handle).unwrap().clone()
}

/// The view from above, with its origin on the lower end of the cylinder.
const FROM_ABOVE: DrawingProjectionFrame = DrawingProjectionFrame {
    origin: [0.0; 3],
    normal: [0.0, 0.0, 1.0],
    x_direction: [1.0, 0.0, 0.0],
};

fn sectioned(height: f64, depth: Option<f64>) -> Result<ViewCut, String> {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let whole = ([[0.0, height], [1.0, height]], [true; 2]);
    cut.section(&(ALONG_X, vec![whole], depth))?;
    Ok(cut)
}

const ALONG_X: [f64; 3] = [1.0, 0.0, 0.0];
/// The first and the last leg of a line go on outside it.
const FIRST: [bool; 2] = [true, false];
const LAST: [bool; 2] = [false, true];

#[test]
fn a_stepped_line_cuts_each_side_at_its_own_height() {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let legs = vec![
        ([[-1.0, 3.0], [0.0, 3.0]], FIRST),
        ([[0.0, 1.0], [1.0, 1.0]], LAST),
    ];
    cut.section(&(ALONG_X, legs, None)).unwrap();
    assert!((volume(&cut) - (6.0 + 2.0) * PI).abs() < TOL);
    // Each cut face is a half disc, and the seam of the cylinder divides one of the arcs.
    assert_eq!(cut.borders().unwrap().len(), 5);
}

#[test]
fn a_line_that_ends_in_the_body_keeps_the_other_half() {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let legs = vec![([[-1.0, 1.0], [0.0, 1.0]], FIRST)];
    cut.section(&(ALONG_X, legs, Some(0.5))).unwrap();
    assert!((volume(&cut) - (1.0 + 8.0) * PI).abs() < TOL);
    assert_eq!(cut.borders().unwrap().len(), 2);
}

/// The plane through (0, 2) with a slope of one goes from the height 0 at x = -2 to 4 at x = 2.
#[test]
fn an_oblique_leg_cuts_a_cylinder_into_two_equal_halves() {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let slope = ([[-1.0, 1.0], [1.0, 3.0]], [true; 2]);
    cut.section(&(ALONG_X, vec![slope], None)).unwrap();
    assert!((volume(&cut) - 8.0 * PI).abs() < TOL, "{}", volume(&cut));
    assert!(!cut.borders().unwrap().is_empty());
}

#[test]
fn an_oblique_leg_after_a_flat_one_cuts_only_its_own_side() {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let legs = vec![
        ([[-1.0, 2.0], [0.0, 2.0]], FIRST),
        ([[0.0, 2.0], [1.0, 1.0]], LAST),
    ];
    cut.section(&(ALONG_X, legs, None)).unwrap();
    // The mean height of the half disc is 2 less its centroid, 4 r / (3 pi).
    let right = 2.0 * PI * (2.0 - 8.0 / (3.0 * PI));
    assert!((volume(&cut) - (4.0 * PI + right)).abs() < TOL);
}

/// The radii of the circles of the cut faces.
fn border_radii(cut: &ViewCut) -> Vec<f64> {
    let map = |[x, y, _]: [f64; 3]| Ok([x, y]);
    let radius = |edge: &Shape| match project_edge(edge, &map, 0.01).unwrap() {
        PlanarCurve::Arc(arc) if arc.is_circular() => arc.radii[0],
        other => panic!("expected a circle, got {other:?}"),
    };
    cut.borders().unwrap().iter().map(radius).collect()
}

fn volume(cut: &ViewCut) -> f64 {
    let measure = |shape| analytic_properties(shape, "section test").unwrap().volume;
    cut.remaining.iter().map(measure).sum()
}

#[test]
fn a_cut_across_the_axis_has_one_exact_circle() {
    let cut = sectioned(3.0, None).unwrap();
    assert!((volume(&cut) - 12.0 * PI).abs() < TOL);
    let radii = border_radii(&cut);
    assert!(
        radii.len() == 1 && (radii[0] - 2.0).abs() < TOL,
        "{radii:?}"
    );
}

#[test]
fn a_depth_keeps_only_the_material_near_the_plane() {
    let cut = sectioned(3.0, Some(1.0)).unwrap();
    assert!((volume(&cut) - 4.0 * PI).abs() < TOL);
}

#[test]
fn a_plane_without_material_behind_it_is_refused() {
    let refused = sectioned(-1.0, None).err().unwrap();
    assert!(refused.contains("leaves material behind it"), "{refused}");
}

#[test]
fn a_slice_beside_the_body_is_empty() {
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    cut.slice([0.0, 0.0, -1.0]).unwrap();
    assert!(cut.borders().unwrap().is_empty());
}

#[test]
fn a_plane_in_front_of_the_body_cuts_nothing() {
    let cut = sectioned(9.0, None).unwrap();
    assert!(cut.borders().unwrap().is_empty());
    assert!((volume(&cut) - 16.0 * PI).abs() < TOL);
}

#[test]
fn a_pocket_removes_the_material_above_its_floor() {
    let window = PlanarWindow::Disc {
        center: [0.5, 0.0],
        radius: 1.0,
    };
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    cut.pocket((window, Some(3.0))).unwrap();
    assert!((volume(&cut) - 15.0 * PI).abs() < TOL);
    let radii = border_radii(&cut);
    assert!(
        radii.len() == 1 && (radii[0] - 1.0).abs() < TOL,
        "{radii:?}"
    );
}

#[test]
fn a_pocket_without_a_floor_goes_through() {
    let window = PlanarWindow::Rectangle {
        min: [0.0, -9.0],
        max: [9.0, 9.0],
    };
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    cut.pocket((window, None)).unwrap();
    assert!((volume(&cut) - 8.0 * PI).abs() < TOL);
    assert!(cut.borders().unwrap().is_empty(), "it has no floor");
}

#[test]
fn a_floor_in_front_of_the_model_is_refused() {
    let window = PlanarWindow::Disc {
        center: [0.0; 2],
        radius: 1.0,
    };
    let mut cut = ViewCut::new(vec![cylinder()], FROM_ABOVE);
    let refused = cut.pocket((window, Some(90.0))).unwrap_err();
    assert!(refused.contains("below the front"), "{refused}");
}

#[test]
fn the_front_height_is_the_first_material_that_the_viewer_sees() {
    let shapes = [cylinder()];
    let height = front_height(&shapes, FROM_ABOVE, [1.0, 1.0]).unwrap();
    assert!((height.unwrap() - 4.0).abs() < TOL);
    assert_eq!(front_height(&shapes, FROM_ABOVE, [5.0, 0.0]).unwrap(), None);
}
