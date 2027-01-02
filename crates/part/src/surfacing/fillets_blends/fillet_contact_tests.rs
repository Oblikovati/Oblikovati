// SPDX-License-Identifier: GPL-2.0-only
//! A fillet from a contact line on flat and on curved surfaces (#4405).
use super::*;
use crate::surfacing::{
    ContinuityOrder,
    fillets_blends::{
        FilletCurvatureSide, FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec, contact_result,
        edge_eval::{SurfaceEdgeSide, extract_edge_curve},
        measured_sides,
    },
};
use crate::{
    feature::non_parametric_base::BrepBodyModel, surfacing::trim_extend::CurveOnSurface2D,
};

/// A cubic patch through `place` of the parts 0, 1/3, 2/3, and 1 as poles.
fn patch(place: impl Fn(f64, f64) -> [f64; 3]) -> NurbsSurfacePatch {
    let part = |i: i32| f64::from(i) / 3.0;
    let row = |i| (0..4).map(|j| place(part(i), part(j))).collect();
    let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0].to_vec();
    let grid = (0..4).map(row).collect();
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).unwrap()
}

/// The square z = 0 from 0 to 10 cm, and the plane x = 8 cm with y 0 to 10 and z -3 to 3.
fn flat() -> [NurbsSurfacePatch; 2] {
    [
        patch(|u, v| [10.0 * u, 10.0 * v, 0.0]),
        patch(|u, v| [8.0, 10.0 * u, 6.0 * v - 3.0]),
    ]
}

/// The same places, but both surfaces have a curvature.
fn curved() -> [NurbsSurfacePatch; 2] {
    let bump = |t: f64| 4.0 * t * (1.0 - t);
    [
        patch(|u, v| [10.0 * u, 10.0 * v, 0.6 * bump(u) + 0.3 * bump(v)]),
        patch(|u, v| [8.0 + 0.5 * bump(v), 10.0 * u, 6.0 * v - 3.0]),
    ]
}

/// The curve on `surface` above the line from `start` to `end` in its parameters.
fn line_on(surface: &NurbsSurfacePatch, start: [f64; 2], end: [f64; 2]) -> NurbsCurve3D {
    let at = |i: u32| {
        let part = f64::from(i) / 40.0;
        let [u, v] = [0, 1].map(|k| start[k] + part * (end[k] - start[k]));
        surface.eval(u, v)
    };
    let points: Vec<_> = (0..=40).map(at).collect();
    NurbsCurve3D::interpolate_edit_points(3, &points).unwrap()
}

fn spec(surfaces: [NurbsSurfacePatch; 2], ends: [[f64; 2]; 2]) -> SurfaceFilletSpec {
    let line = line_on(&surfaces[0], ends[0], ends[1]);
    SurfaceFilletSpec::from_contact(surfaces, FilletContact::along(vec![line]))
}

/// The line at x = 6 cm is 2 cm from the plane, thus the radius is 2 cm.
#[test]
fn a_line_parallel_to_a_plane_gives_one_radius() {
    let fillet = spec(flat(), [[0.6, 0.0], [0.6, 1.0]]).build().unwrap();
    for (u, v) in [(0.0, 0.0), (0.3, 0.5), (0.5, 1.0), (1.0, 0.2)] {
        let [x, _, z] = fillet.eval(u, v);
        let radius = (x - 6.0).hypot(z - 2.0);
        assert!((radius - 2.0).abs() < 1e-6, "{radius} at {u}, {v}");
    }
}

/// At y = 0 the line is 6 cm from the plane, which is only 3 cm high.
#[test]
fn a_line_that_goes_too_far_is_clipped_to_the_part_with_a_ball() {
    let spec = spec(flat(), [[0.2, 0.0], [0.7, 1.0]]);
    let used = contact_result(&spec).unwrap().unwrap();
    assert!((used.part[0] - 0.6).abs() < 1e-4, "{used:?}");
    assert!((used.part[1] - 1.0).abs() < 1e-9, "{used:?}");
    let start = spec.build().unwrap().eval(0.0, 0.0);
    assert!((start[0] - 5.0).abs() < 1e-3, "{start:?}");
}

#[test]
fn both_edges_of_a_curved_fillet_are_on_their_surfaces() {
    for follows_line in [false, true] {
        let mut spec = spec(curved(), [[0.55, 0.1], [0.65, 0.9]]);
        let contact = spec.contact.as_mut().unwrap();
        contact.follows_line = follows_line;
        let line = contact.curves[0].clone();
        let fillet = spec.build().unwrap();
        for step in 0..=50 {
            let u = f64::from(step) / 50.0;
            let on_line = crate::surfacing::align_rebuild::curve_math::closest_point_distance(
                &line,
                fillet.eval(u, 0.0),
                u,
            );
            assert!(on_line < 1e-4, "{on_line} at {u}");
            let (_, _, gap) = spec.surface_b.closest_point_uv(fillet.eval(u, 1.0));
            assert!(gap < 1e-4, "{gap} at {u}");
        }
    }
}

#[test]
fn each_side_has_the_continuity_of_its_request() {
    use ContinuityOrder::{G1Tangent, G2Curvature};
    let sides = [
        (FilletCurvatureSide::Both, [G2Curvature, G2Curvature]),
        (FilletCurvatureSide::First, [G2Curvature, G1Tangent]),
        (FilletCurvatureSide::Second, [G1Tangent, G2Curvature]),
    ];
    for surfaces in [flat(), curved()] {
        for (side, expected) in sides {
            let mut spec = spec(surfaces.clone(), [[0.55, 0.1], [0.65, 0.9]]);
            (spec.mode, spec.curvature_side) = (SurfaceFilletMode::G2Curvature, side);
            let found = measured_sides(&spec).unwrap();
            assert_eq!(found.map(|it| it.requested), expected);
            assert_eq!(found.map(|it| it.achieved), expected, "{side:?}: {found:?}");
        }
    }
}

#[test]
fn a_flip_puts_the_fillet_on_the_other_side() {
    let mut spec = spec(flat(), [[0.6, 0.0], [0.6, 1.0]]);
    let height = |spec: &SurfaceFilletSpec| spec.build().unwrap().eval(0.5, 1.0)[2];
    let front = height(&spec);
    spec.contact.as_mut().unwrap().flip = true;
    let back = height(&spec);
    assert!(
        (front - 2.0).abs() < 1e-6 && (back + 2.0).abs() < 1e-6,
        "{front} {back}"
    );
}

#[test]
fn a_range_uses_a_part_of_the_length() {
    let mut spec = spec(flat(), [[0.6, 0.0], [0.6, 1.0]]);
    spec.contact.as_mut().unwrap().range = [0.2, 0.8];
    let fillet = spec.build().unwrap();
    let mut ends = [0.0, 1.0].map(|u| fillet.eval(u, 0.0)[1]);
    ends.sort_by(f64::total_cmp);
    assert!(
        (ends[0] - 2.0).abs() < 1e-3 && (ends[1] - 8.0).abs() < 1e-3,
        "{ends:?}"
    );
    spec.contact.as_mut().unwrap().range = [0.8, 0.2];
    assert!(spec.build().unwrap_err().contains("rangeStart"));
}

/// The second curve runs against the first one.
#[test]
fn a_chain_of_two_curves_is_one_contact_line() {
    let surfaces = flat();
    let parts = [
        line_on(&surfaces[0], [0.6, 0.0], [0.6, 0.4]),
        line_on(&surfaces[0], [0.6, 1.0], [0.6, 0.4]),
    ];
    let contact = FilletContact::along(parts.to_vec());
    let spec = SurfaceFilletSpec::from_contact(surfaces.clone(), contact);
    let fillet = spec.build().unwrap();
    let length = (fillet.eval(0.0, 0.0)[1] - fillet.eval(1.0, 0.0)[1]).abs();
    assert!((length - 10.0).abs() < 1e-6, "{length}");
    let apart = FilletContact::along(vec![
        line_on(&surfaces[0], [0.6, 0.0], [0.6, 0.3]),
        line_on(&surfaces[0], [0.6, 0.6], [0.6, 1.0]),
    ]);
    let apart = SurfaceFilletSpec::from_contact(surfaces, apart).build();
    assert!(apart.unwrap_err().contains("continue each other"));
}

/// Only a fillet from edge to edge can divide both surfaces.
#[test]
fn a_trim_needs_a_fillet_from_edge_to_edge() {
    let faces = |ends| {
        let mut spec = spec(flat(), ends);
        spec.trim_type = FilletTrimType::Automatic;
        let is_trimmed = contact_result(&spec).unwrap().unwrap().is_trimmed;
        let made = spec.build_with_trim().unwrap();
        (made.stitched_shell.faces.len(), is_trimmed)
    };
    assert_eq!(faces([[0.6, 0.0], [0.6, 1.0]]), (3, true));
    assert_eq!(faces([[0.6, 0.2], [0.6, 0.8]]), (1, false));
}

#[test]
fn a_line_beside_the_surface_is_refused() {
    let surfaces = flat();
    let beside = NurbsCurve3D::line([6.0, 1.0, 1.0], [6.0, 9.0, 1.0]);
    let contact = FilletContact::along(vec![beside]);
    let made = SurfaceFilletSpec::from_contact(surfaces, contact).build();
    assert!(made.unwrap_err().contains("expected a line on it"));
}

/// A fillet from a contact line with three waves, which needs more sections than the usual line.
fn wavy(surfaces: [NurbsSurfacePatch; 2]) -> SurfaceFilletSpec {
    let at = |i: u32| {
        let part = f64::from(i) / 160.0;
        surfaces[0].eval(0.6 + 0.04 * (6.0 * std::f64::consts::PI * part).sin(), part)
    };
    let points: Vec<_> = (0..=160).map(at).collect();
    let line = NurbsCurve3D::interpolate_edit_points(3, &points).unwrap();
    SurfaceFilletSpec::from_contact(surfaces, FilletContact::along(vec![line]))
}

/// The largest distance in cm of the two edges of the fillet from the line and the second surface.
fn edge_gaps(spec: &SurfaceFilletSpec, fillet: &NurbsSurfacePatch) -> [f64; 2] {
    let line = &spec.contact.as_ref().unwrap().curves[0];
    let mut largest = [0.0_f64; 2];
    for step in 0..=300 {
        let u = f64::from(step) / 300.0;
        let from_line = nearest_on(line, fillet.eval(u, 0.0));
        let (_, _, from_surface) = spec.surface_b.closest_point_uv(fillet.eval(u, 1.0));
        largest = [largest[0].max(from_line), largest[1].max(from_surface)];
    }
    largest
}

/// The start for the exact search is the nearest of many places.
fn nearest_on(line: &NurbsCurve3D, point: [f64; 3]) -> f64 {
    let (first, last) = line.domain();
    let at = |step: i32| first + (last - first) * f64::from(step) / 400.0;
    let distance = |t: &f64| vec3::dist(line.eval(*t), point);
    let near = (0..=400).map(at);
    let near = near.min_by(|a, b| distance(a).total_cmp(&distance(b)));
    crate::surfacing::align_rebuild::curve_math::closest_point_distance(line, point, near.unwrap())
}

/// Trim and Stitch join the fillet to the surface at the contact line. With the limit of a fillet
/// from a radius, the edge is more than 5e-5 cm from the line.
#[test]
fn a_strongly_curved_contact_line_is_the_edge_of_the_fillet() {
    let spec = wavy(curved());
    let gaps = edge_gaps(&spec, &spec.build().unwrap());
    let limit = tolerances::CONTACT_FIT_TOL_CM;
    assert!(gaps.iter().all(|gap| *gap < limit), "{gaps:?} cm");
}

/// The places of the sections are not at equal distances after a refinement of some spans.
#[test]
fn the_contact_curves_of_a_trim_have_the_parameter_of_the_fillet() {
    let mut spec = wavy(curved());
    spec.trim_type = FilletTrimType::Manual;
    let made = spec.build_with_trim().unwrap();
    let curves = [made.contact_cos_a, made.contact_cos_b].map(Option::unwrap);
    let gaps = curves.map(|curve| curve.max_3d_residual);
    let limit = 2.0 * tolerances::CONTACT_FIT_TOL_CM;
    assert!(gaps.iter().all(|gap| *gap < limit), "{gaps:?} cm");
}

/// The largest distance in cm from the first side of the trimmed face to its fillet. The side is
/// measured between the sections too, where a polygon through the sections leaves the fillet.
fn trim_gap(surface: &NurbsSurfacePatch, trimmed: &BrepBodyModel, contact: &NurbsCurve3D) -> f64 {
    let side = trimmed.faces[0].loops[0].uses[0].pcurve.as_ref().unwrap();
    let boundary = CurveOnSurface2D {
        degree: side.degree as usize,
        control_points: side.poles.iter().map(|pole| [pole.x, pole.y]).collect(),
        knots: side.knots.clone(),
        max_3d_residual: 0.0,
    };
    let place = |step: i32| {
        let [u, v] = boundary.eval(f64::from(step) / 1000.0);
        surface.eval(u, v)
    };
    let gaps = (0..=1000).map(|step| nearest_on(contact, place(step)));
    gaps.fold(0.0, f64::max)
}

/// The line starts and ends at right angles to the ends of the two surfaces, thus the fillet goes
/// from edge to edge.
fn waves_from_edge_to_edge() -> SurfaceFilletSpec {
    let ([floor, _], [_, wall]) = (flat(), curved());
    let across = [6.0, 6.0, 6.6, 5.4, 6.6, 5.4, 6.0, 6.0];
    let along = [0.0, 0.8, 2.4, 4.0, 6.0, 7.6, 9.2, 10.0];
    let points = across.iter().zip(along).map(|(x, y)| [*x, y, 0.0]);
    let knots = [0.0, 0.0, 0.0, 0.0, 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0, 1.0];
    let line = NurbsCurve3D::from_explicit(3, points.collect(), None, knots.to_vec()).unwrap();
    SurfaceFilletSpec::from_contact([floor, wall], FilletContact::along(vec![line]))
}

#[test]
fn a_trimmed_surface_ends_at_the_contact_line_between_the_sections() {
    let mut spec = waves_from_edge_to_edge();
    spec.trim_type = FilletTrimType::Automatic;
    let made = spec.build_with_trim().unwrap();
    let edge = |side| extract_edge_curve(&made.fillet_patch, side).unwrap();
    let line = &spec.contact.as_ref().unwrap().curves[0];
    let trims = [made.trimmed_surface_a, made.trimmed_surface_b].map(Option::unwrap);
    for trim in &trims {
        assert_eq!(trim.faces[0].loops[0].uses.len(), 4, "sides of the trim");
    }
    let gaps = [
        trim_gap(&spec.surface_a, &trims[0], line),
        trim_gap(&spec.surface_a, &trims[0], &edge(SurfaceEdgeSide::VMin)),
        trim_gap(&spec.surface_b, &trims[1], &edge(SurfaceEdgeSide::VMax)),
    ];
    let limit = tolerances::CONTACT_FIT_TOL_CM;
    assert!(gaps.iter().all(|gap| *gap < limit), "{gaps:?} cm");
}
