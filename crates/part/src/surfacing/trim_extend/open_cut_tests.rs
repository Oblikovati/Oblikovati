// SPDX-License-Identifier: GPL-2.0-only
//! Cuts by an open curve on a plate from 0 to 10 cm along X and Y (#4405).

use super::{
    TrimExtendError, TrimKeepRegion, trim::signed_area_2d, trim_body_by_3d_curve,
    trim_body_with_uv_loop,
};
use crate::{
    feature::non_parametric_base::{BrepBodyModel, BrepLoopModel},
    surfacing::{curves::NurbsCurve3D, primary_surfaces::primitive_plane},
};

const DOWN: Option<[f64; 3]> = None;

fn plate() -> BrepBodyModel {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0);
    plane.expect("plate").to_brep_body_model()
}

fn cut(
    body: &BrepBodyModel,
    points: &[[f64; 2]],
    keep: TrimKeepRegion,
) -> Result<BrepBodyModel, TrimExtendError> {
    let points = points.iter().map(|p| [p[0], p[1], 0.0]).collect();
    let curve = NurbsCurve3D::from_cvs(1, points, None).expect("polyline");
    trim_body_by_3d_curve(body, &curve, DOWN, keep)
}

fn loop_area(lp: &BrepLoopModel) -> f64 {
    let starts = lp.uses.iter().map(|side| {
        let pole = &side.pcurve.as_ref().expect("pcurve").poles[0];
        [10.0 * pole.x, 10.0 * pole.y]
    });
    signed_area_2d(&starts.collect::<Vec<_>>())
}

/// Area in cm2 of each face. A hole goes clockwise, thus its area is negative.
fn areas(body: &BrepBodyModel) -> Vec<f64> {
    let faces = body.faces.iter();
    faces
        .map(|face| face.loops.iter().map(loop_area).sum())
        .collect()
}

fn assert_areas(body: &BrepBodyModel, wanted: &[f64]) {
    let read = areas(body);
    let close = |(a, b): (&f64, &f64)| (a - b).abs() < 0.05;
    let all_close = read.len() == wanted.len() && read.iter().zip(wanted).all(close);
    assert!(all_close, "expected {wanted:?} cm2, got {read:?} cm2");
}

fn assert_no_region(result: Result<BrepBodyModel, TrimExtendError>) {
    let refusal = result.expect_err("an open boundary").to_string();
    assert!(
        refusal.contains("Boundary does not enclose a region"),
        "{refusal}"
    );
}

#[test]
fn a_curve_that_ends_inside_the_surface_is_refused() {
    let short = [[4.0, -1.0], [4.0, 6.0]];
    for keep in [TrimKeepRegion::KeepInside, TrimKeepRegion::Divide] {
        assert_no_region(cut(&plate(), &short, keep));
    }
    let refusal = cut(&plate(), &short, TrimKeepRegion::KeepOutside).unwrap_err();
    assert!(
        refusal.to_string().contains("4.0000 cm from the edge"),
        "{refusal}"
    );
}

#[test]
fn a_curve_past_the_edge_cuts_only_along_its_part_on_the_surface() {
    let slanted = [[4.0, -2.0], [6.0, 12.0]];
    let sides = cut(&plate(), &slanted, TrimKeepRegion::Divide).expect("divide");
    assert_areas(&sides, &[50.0, 50.0]);
}

#[test]
fn a_second_cut_needs_only_to_reach_the_edge_of_the_first() {
    let first = cut(
        &plate(),
        &[[8.0, 0.0], [8.0, 10.0]],
        TrimKeepRegion::KeepInside,
    );
    let first = first.expect("first cut");
    assert_areas(&first, &[80.0]);
    let second = [[-1.0, 4.0], [8.0, 4.0]];
    let sides = cut(&first, &second, TrimKeepRegion::Divide).expect("second cut");
    assert_areas(&sides, &[48.0, 32.0]);
    assert_no_region(cut(
        &first,
        &[[-1.0, 4.0], [7.0, 4.0]],
        TrimKeepRegion::Divide,
    ));
}

#[test]
fn a_second_cut_can_be_bent() {
    let first = cut(
        &plate(),
        &[[8.0, 0.0], [8.0, 10.0]],
        TrimKeepRegion::KeepInside,
    );
    let bent = [[0.0, 2.0], [4.0, 6.0], [8.0, 2.0]];
    let sides = cut(&first.expect("first cut"), &bent, TrimKeepRegion::Divide);
    assert_areas(&sides.expect("bent cut"), &[48.0, 32.0]);
}

#[test]
fn a_cut_that_ends_in_a_hole_is_refused() {
    let hole = [[0.4, 0.4], [0.6, 0.4], [0.6, 0.6], [0.4, 0.6]];
    let holed = trim_body_with_uv_loop(&plate(), &hole, TrimKeepRegion::KeepOutside);
    let holed = holed.expect("hole");
    assert_areas(&holed, &[96.0]);
    assert_no_region(cut(
        &holed,
        &[[0.0, 5.0], [5.0, 5.0]],
        TrimKeepRegion::Divide,
    ));
}
