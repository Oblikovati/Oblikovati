// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces of a shaded view get the same edits as its curves.
use super::tests::{bounds, front, show, spec};
use crate::{
    DrawingBaseViewDefinition as View, ProjectedDrawingView,
    model::{DrawingBreakSpec, DrawingCropSpec, DrawingDetailSpec, drawing_view_bounds},
};
use oblikovati_api::types::*;
use serde_json::json;

/// tol:test — the coordinates come from a few products of decimal numbers.
const TOL: f64 = 1e-6;

fn shaded_front() -> View {
    let mut view = front();
    view.style = SHADED_VIEW_STYLE;
    view
}

fn filled(shown: &ProjectedDrawingView) -> [[f64; 2]; 2] {
    let corners = shown.fills.iter().flat_map(|(_, points)| points.clone());
    drawing_view_bounds(corners).expect("a view with surfaces")
}

fn assert_near(found: [[f64; 2]; 2], expected: [[f64; 2]; 2], tolerance: f64) {
    let pairs = found.iter().flatten().zip(expected.iter().flatten());
    let near = pairs.clone().all(|(a, b)| (a - b).abs() <= tolerance);
    assert!(near, "{found:?} != {expected:?}");
}

/// Twice the area is the sum of the cross products of the sides.
fn area(shown: &ProjectedDrawingView) -> f64 {
    let of = |points: &[[f64; 2]]| {
        let pairs = (0..points.len()).map(|k| (points[k], points[(k + 1) % points.len()]));
        0.5 * pairs.map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>()
    };
    shown.fills.iter().map(|(_, points)| of(points).abs()).sum()
}

#[test]
fn the_surfaces_of_a_shaded_view_fill_its_curves() {
    let shown = show(&[shaded_front()], "Front");
    assert_near(filled(&shown), bounds(&shown), TOL);
    // The front faces: 40 mm x 20 mm of the plate, and 10 mm x 10 mm of the cube.
    assert!((area(&shown) - 900.).abs() < TOL, "{}", area(&shown));
    assert!(shown.defects.is_empty());
    assert!(show(&[front()], "Front").fills.is_empty());
}

#[test]
fn a_view_with_the_style_of_its_parent_is_shaded_as_the_parent() {
    let child = |style| {
        let top = View::new_projected("Top", "Front", BASE_VIEW_TOP, 1., [100., 200.]);
        let mut top = top.unwrap();
        top.style = style;
        top
    };
    let follows = child(FROM_BASE_VIEW_STYLE);
    let shown = show(&[shaded_front(), follows.clone()], "Top");
    assert!(!shown.fills.is_empty());
    assert!(shown.curves.iter().all(|placed| !placed.hidden));
    assert!(show(&[front(), follows], "Top").fills.is_empty());
    let own = child(HIDDEN_LINE_VIEW_STYLE);
    assert!(show(&[shaded_front(), own], "Top").fills.is_empty());
}

#[test]
fn a_crop_cuts_the_surfaces() {
    let mut view = shaded_front();
    let crop: DrawingCropSpec = spec(json!({
        "boundary": {"shape": "rectangular", "min_mm": [-20., -10.], "max_mm": [0., 0.]}
    }));
    view.crop = Some(crop);
    let shown = show(&[view], "Front");
    assert_near(filled(&shown), [[80., 90.], [100., 100.]], TOL);
    assert!((area(&shown) - 200.).abs() < TOL, "{}", area(&shown));
}

#[test]
fn a_round_detail_cuts_and_enlarges_the_surfaces() {
    let detail: DrawingDetailSpec = spec(json!({
        "identifier": "B", "fenceShape": "circular", "fenceCenterMm": [-15., -5.],
        "fenceExtentsMm": [4., 4.]
    }));
    let (style, at) = (FROM_BASE_VIEW_STYLE, [300., 200.]);
    let orientation = BASE_VIEW_FRONT;
    let view = View::new_detail("Detail", "Front", orientation, 2., style, at, detail, None);
    let shown = show(&[shaded_front(), view.unwrap()], "Detail");
    let disc = std::f64::consts::PI * 64.;
    // The outline of the display is a polygon in the disc, thus it is a little smaller.
    assert!(
        (0.95 * disc..=disc).contains(&area(&shown)),
        "{}",
        area(&shown)
    );
    assert_near(filled(&shown), [[292., 192.], [308., 208.]], 0.2);
}

#[test]
fn a_break_moves_the_surfaces_with_the_curves() {
    let gap: DrawingBreakSpec = spec(json!({
        "name": "Break1", "startOffsetMm": -20., "endOffsetMm": 5., "gapMm": 5.
    }));
    let mut view = shaded_front();
    view.breaks.push(gap);
    let shown = show(&[view], "Front");
    let whole = show(&[shaded_front()], "Front");
    assert!(area(&shown) < area(&whole));
    assert_near(filled(&shown), bounds(&shown), TOL);
}
