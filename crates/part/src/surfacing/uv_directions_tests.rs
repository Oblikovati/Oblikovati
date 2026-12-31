// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    feature::non_parametric_base::BsplinePoint2,
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
    },
};

const CHANGES: [UvChange; 3] = [UvChange::ReverseU, UvChange::ReverseV, UvChange::SwapUv];

/// Three rows of four rational CVs, thus U and V have different degrees.
fn patch() -> NurbsSurfacePatch {
    let row = |u: usize| (0..4).map(move |v| [u as f64, v as f64 * 1.5, (u * v) as f64 * 0.25]);
    let cvs = (0..3).map(|u| row(u).collect()).collect();
    let weights = (0..3).map(|u| (0..4).map(|v| 1.0 + 0.125 * (u + 2 * v) as f64).collect());
    let along = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let across = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(2, 3, along, across, cvs, Some(weights.collect())).unwrap()
}

/// A trimmed face with an earlier trim stage and a curve on the surface.
fn trimmed() -> BrepBodyModel {
    let corners = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.5], [0.25, 0.625]];
    let keep = TrimKeepRegion::KeepOutside;
    let mut body = trim_surface_with_uv_loop(&patch(), &corners, keep).unwrap();
    let face = &mut body.faces[0];
    face.trim_stages = face.stages_after_trim();
    face.curves_on_surface = vec![BsplineCurve2dModel {
        degree: 1,
        poles: vec![
            BsplinePoint2 { x: 0.125, y: 0.5 },
            BsplinePoint2 { x: 0.5, y: 0.875 },
        ],
        knots: vec![0.0, 0.0, 1.0, 1.0],
        ..Default::default()
    }];
    body
}

fn loops_of(face: &BrepFaceModel) -> impl Iterator<Item = &BrepLoopModel> {
    let earlier = face.trim_stages.iter().flat_map(|stage| &stage.loops);
    face.loops.iter().chain(earlier)
}

/// The places in space of the ends of all curves in U and V, in the sequence of the loops.
fn places(body: &BrepBodyModel, turned: bool) -> Vec<[f64; 3]> {
    let face = &body.faces[0];
    let surface = face.surface.bspline.as_ref().unwrap();
    let surface = NurbsSurfacePatch::from_bspline_surface_model(surface).unwrap();
    let mut curves = Vec::new();
    for trim in loops_of(face) {
        let uses: Vec<_> = trim
            .uses
            .iter()
            .filter_map(|it| it.pcurve.as_ref())
            .collect();
        match turned {
            true => curves.extend(uses.into_iter().rev()),
            false => curves.extend(uses),
        }
    }
    let poles = curves.into_iter().chain(&face.curves_on_surface);
    let poles = poles.flat_map(|curve| &curve.poles);
    poles.map(|pole| surface.eval(pole.x, pole.y)).collect()
}

#[test]
fn each_change_keeps_the_trims_the_stages_and_the_curves_in_their_place() {
    let source = trimmed();
    let before = places(&source, false);
    assert!(before.len() > 16, "{before:?}");
    for change in CHANGES {
        let mut body = source.clone();
        change_uv_directions(&mut body, change).unwrap();
        let after = places(&body, true);
        assert_eq!(after.len(), before.len(), "{change:?}");
        let gaps = before
            .iter()
            .zip(&after)
            .map(|(a, b)| crate::vec3::dist(*a, *b));
        let worst = gaps.fold(0.0, f64::max);
        assert!(worst < 1e-12, "{change:?}: {worst} cm"); // tol:display
        assert_ne!(body, source);
    }
}

#[test]
fn two_equal_changes_give_the_source() {
    let source = trimmed();
    for change in CHANGES {
        let mut body = source.clone();
        change_uv_directions(&mut body, change).unwrap();
        change_uv_directions(&mut body, change).unwrap();
        assert_eq!(body, source, "{change:?}");
    }
}

/// 1 - (1 - 0.1) is not 0.1. The first pair of changes rounds such a parameter one time, and the
/// next pairs give the same value.
#[test]
fn a_parameter_that_is_not_binary_does_not_drift() {
    let mut body = trimmed();
    body.faces[0].curves_on_surface[0].poles[0].x = 0.1;
    let twice = |body: &BrepBodyModel| {
        let mut body = body.clone();
        change_uv_directions(&mut body, UvChange::ReverseU).unwrap();
        change_uv_directions(&mut body, UvChange::ReverseU).unwrap();
        body
    };
    let first = twice(&body);
    let gap = first.faces[0].curves_on_surface[0].poles[0].x - 0.1;
    assert!(gap.abs() <= f64::EPSILON / 4.0, "{gap}");
    assert_eq!(first.faces[0].surface, body.faces[0].surface);
    assert_eq!(twice(&first), first);
}

#[test]
fn a_change_of_an_analytic_or_incomplete_surface_is_refused() {
    let mut body = trimmed();
    body.faces[0].surface.bspline.as_mut().unwrap().poles.pop();
    let cause = change_uv_directions(&mut body, UvChange::SwapUv).unwrap_err();
    assert!(cause.contains("11 poles"), "{cause}");
    body.faces[0].surface.bspline = None;
    let cause = change_uv_directions(&mut body, UvChange::SwapUv).unwrap_err();
    assert!(cause.contains("expected \"bspline\""), "{cause}");
}
