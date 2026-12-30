// SPDX-License-Identifier: GPL-2.0-only
//! Join two curves at their ends, or two surfaces along their edges, into one (#4405).
//!
//! Both sources become strips: rows of poles from the far side of the source to the joint. A curve
//! has one pole in each row, and a surface has the poles along the joined edge.

use super::{
    attach_strip::{PoleStrip, attached_strip},
    curve_edit::{elevate_curve_degree, insert_curve_knot},
    curve_math::from_homogeneous,
    surface_align_refine::{elevate_surface_degree, extract_u_boundary, insert_surface_knot},
};
use crate::{
    surfacing::{
        curve_tools::reverse_curve,
        curves::NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, make_curves_compatible},
        trim_extend::{reverse_u_preserving_domain, transpose_patch},
    },
    tolerances::CONFUSION_TOL,
    vec3,
};
use serde::{Deserialize, Serialize};

/// The permitted range of the largest gap, in cm: 0.0001 mm to 10 mm.
const POSITION_CM: std::ops::RangeInclusive<f64> = 1e-5..=1.0;
const MM_PER_CM: f64 = 10.0;
/// Places along an edge at which the distance to the other edge is measured.
const EDGE_STATIONS: usize = 11;

/// How two objects become one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttachRecipe {
    /// The largest gap that is closed, in cm.
    pub position: f64,
    /// The joint becomes a blend, which is nearer to the first object (-1) or to the second (1).
    /// No value keeps the corner at the joint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend_bias: Option<f64>,
    /// A new span on each side of the joint keeps the blend near the joint.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub insert_spans: bool,
}

impl AttachRecipe {
    fn check(self) -> Result<(), String> {
        if !POSITION_CM.contains(&self.position) {
            let given = self.position * MM_PER_CM;
            return Err(format!("Position {given} mm: expected 0.0001 mm to 10 mm"));
        }
        match self.blend_bias {
            Some(bias) if !(-1.0..=1.0).contains(&bias) => {
                Err(format!("Blend Bias {bias}: expected -1 to 1"))
            }
            _ => Ok(()),
        }
    }

    fn check_gap(self, gap: f64) -> Result<(), String> {
        // The gap comes from another computation than the limit, thus equal values can differ.
        if gap <= self.position + CONFUSION_TOL {
            return Ok(());
        }
        let [gap, position] = [gap, self.position].map(|length| length * MM_PER_CM);
        Err(format!(
            "gap exceeds Position: the ends are {gap:.4} mm apart, expected {position} mm or less"
        ))
    }
}

/// Join `first` and `second` at their nearest ends.
/// Example: `let one = attach_curves(&a, &b, AttachRecipe { position: 0.01, blend_bias: None, insert_spans: false })?;`.
pub fn attach_curves(
    first: &NurbsCurve3D,
    second: &NurbsCurve3D,
    recipe: AttachRecipe,
) -> Result<NurbsCurve3D, String> {
    recipe.check()?;
    let (a, b, gap) = nearest_ends([first, second])?;
    recipe.check_gap(gap)?;
    let lengths = [&a, &b].map(|curve| curve.arc_length(ARC_STEPS));
    let [a, b] = curves_to_join([a, b], recipe.insert_spans)?;
    let is_rational = a.weights.is_some() || b.weights.is_some();
    let joined = attached_strip([&a, &b].map(curve_strip), lengths, recipe.blend_bias)?;
    let poles: Vec<_> = joined.rows.iter().map(|row| row[0]).collect();
    from_homogeneous(joined.degree, joined.knots, &poles, is_rational)
}

/// Both curves from 0 to 1 with the higher degree, and with the spans of the recipe.
fn curves_to_join(
    [a, b]: [NurbsCurve3D; 2],
    insert_spans: bool,
) -> Result<[NurbsCurve3D; 2], String> {
    let degree = a.degree.max(b.degree);
    let a = elevate_curve_degree(&a.normalized_domain(), degree)?;
    let b = elevate_curve_degree(&b.normalized_domain(), degree)?;
    if !insert_spans {
        return Ok([a, b]);
    }
    let a = insert_curve_knot(&a, last_span_middle(&a.knots, degree), 1)?;
    let b = insert_curve_knot(&b, first_span_middle(&b.knots, degree), 1)?;
    Ok([a, b])
}

fn curve_strip(curve: &NurbsCurve3D) -> PoleStrip {
    let poles = curve.to_homogeneous().into_iter();
    PoleStrip {
        degree: curve.degree,
        knots: curve.knots.clone(),
        rows: poles.map(|pole| vec![pole]).collect(),
    }
}

const ARC_STEPS: usize = 32;

/// The curves in the direction in which the end of the first is nearest to the start of the
/// second, and the distance between them.
fn nearest_ends(sources: [&NurbsCurve3D; 2]) -> Result<(NurbsCurve3D, NurbsCurve3D, f64), String> {
    let [first, second] = [open_ends(sources[0])?, open_ends(sources[1])?];
    let gap = |(a, b): (usize, usize)| vec3::dist(first[a], second[b]);
    let pairs = [(1, 0), (1, 1), (0, 0), (0, 1)].into_iter();
    let nearest = pairs.min_by(|a, b| gap(*a).total_cmp(&gap(*b)));
    let pair = nearest.unwrap_or((1, 0));
    let turned = |curve: &NurbsCurve3D, turn: bool| match turn {
        true => reverse_curve(curve),
        false => curve.clone(),
    };
    let a = turned(sources[0], pair.0 == 0);
    Ok((a, turned(sources[1], pair.1 == 1), gap(pair)))
}

fn open_ends(curve: &NurbsCurve3D) -> Result<[[f64; 3]; 2], String> {
    let (start, end) = curve.domain();
    let ends = [curve.eval(start), curve.eval(end)];
    match vec3::dist(ends[0], ends[1]) > CONFUSION_TOL {
        true => Ok(ends),
        false => Err(format!(
            "the closed curve at {:?}: expected a curve with two ends",
            ends[0]
        )),
    }
}

fn last_span_middle(knots: &[f64], degree: usize) -> f64 {
    let end = knots.len() - degree - 1;
    0.5 * (knots[end - 1] + knots[end])
}

fn first_span_middle(knots: &[f64], degree: usize) -> f64 {
    0.5 * (knots[degree] + knots[degree + 1])
}

/// Join `first` and `second` along their nearest edges. The normal of the first stays.
/// Example: `let one = attach_patches(&a, &b, AttachRecipe { position: 0.01, blend_bias: Some(0.0), insert_spans: false })?;`.
pub fn attach_patches(
    first: &NurbsSurfacePatch,
    second: &NurbsSurfacePatch,
    recipe: AttachRecipe,
) -> Result<NurbsSurfacePatch, String> {
    recipe.check()?;
    let (a, b, gap) = nearest_edges(first, second)?;
    recipe.check_gap(gap)?;
    let lengths = [side_length(&a)?, side_length(&b)?];
    let [a, b] = patches_to_join([a, b], recipe.insert_spans)?;
    let along = compatible_rows([&a, &b])?;
    let (rows_a, rows_b) = along.split_at(a.poles_u());
    let strips = [(&a, rows_a), (&b, rows_b)].map(|(patch, rows)| PoleStrip {
        degree: patch.u_degree,
        knots: patch.u_knots.clone(),
        rows: rows.iter().map(NurbsCurve3D::to_homogeneous).collect(),
    });
    let joined = attached_strip(strips, lengths, recipe.blend_bias)?;
    patch_of(joined, &along[0])
}

/// As [`curves_to_join`], for the direction across the joint.
fn patches_to_join(
    [a, b]: [NurbsSurfacePatch; 2],
    insert_spans: bool,
) -> Result<[NurbsSurfacePatch; 2], String> {
    let degree = a.u_degree.max(b.u_degree);
    let a = elevate_surface_degree(&a.normalized_domain()?, true, degree)?;
    let b = elevate_surface_degree(&b.normalized_domain()?, true, degree)?;
    if !insert_spans {
        return Ok([a, b]);
    }
    let a = insert_surface_knot(&a, true, last_span_middle(&a.u_knots, degree), 1)?;
    let b = insert_surface_knot(&b, true, first_span_middle(&b.u_knots, degree), 1)?;
    Ok([a, b])
}

/// All rows of both patches with one degree and one knot vector along the joint.
fn compatible_rows(patches: [&NurbsSurfacePatch; 2]) -> Result<Vec<NurbsCurve3D>, String> {
    let rows = patches
        .iter()
        .flat_map(|patch| (0..patch.poles_u()).map(|iu| extract_u_boundary(patch, iu)));
    let rows = rows.collect::<Result<Vec<_>, _>>()?;
    make_curves_compatible(&rows).map_err(|cause| cause.to_string())
}

/// The surface of `strip`; `along` has the degree and the knots in the direction of the joint.
fn patch_of(strip: PoleStrip, along: &NurbsCurve3D) -> Result<NurbsSurfacePatch, String> {
    let (degree, knots, rational) = (along.degree, &along.knots, along.weights.is_some());
    let rows = strip.rows.iter();
    let rows = rows.map(|row| from_homogeneous(degree, knots.clone(), row, rational));
    let rows = rows.collect::<Result<Vec<_>, _>>()?;
    let grid = rows.iter().map(|row| row.control_points.clone()).collect();
    let weights = rows.iter().map(|row| row.weights.clone()).collect();
    let (across, u_knots) = (strip.degree, strip.knots);
    NurbsSurfacePatch::new(across, degree, u_knots, knots.clone(), grid, weights)
        .map_err(|cause| cause.to_string())
}

/// The mean length of the two sides that go away from the joint.
fn side_length(patch: &NurbsSurfacePatch) -> Result<f64, String> {
    let turned = transpose_patch(patch).map_err(|cause| cause.to_string())?;
    let side = |iv: usize| Ok::<_, String>(extract_u_boundary(&turned, iv)?.arc_length(ARC_STEPS));
    Ok(0.5 * (side(0)? + side(patch.poles_v() - 1)?))
}

/// The patches with the joint at the end of U of the first and at the start of U of the second,
/// and the largest distance between the two edges.
fn nearest_edges(
    first: &NurbsSurfacePatch,
    second: &NurbsSurfacePatch,
) -> Result<(NurbsSurfacePatch, NurbsSurfacePatch, f64), String> {
    let (firsts, seconds) = (turns(first)?, turns_and_mirrors(second)?);
    let pairs = firsts
        .iter()
        .flat_map(|a| seconds.iter().map(move |b| (a, b)));
    let gaps = pairs.map(|(a, b)| (a, b, edge_gap(a, b)));
    // The same distance from two computations must not change the choice.
    let nearest = gaps.reduce(|best, next| match next.2 < best.2 - CONFUSION_TOL {
        true => next,
        false => best,
    });
    let (a, b, gap) = nearest.ok_or("attach: expected two surfaces with edges")?;
    Ok((a.clone(), b.clone(), gap))
}

/// Edges in opposite directions would twist the result, thus the joint also needs the other direction.
fn turns_and_mirrors(patch: &NurbsSurfacePatch) -> Result<Vec<NurbsSurfacePatch>, String> {
    let turns = turns(patch)?;
    let mirrors = turns.iter().map(reversed_v);
    let mirrors = mirrors.collect::<Result<Vec<_>, _>>()?;
    Ok(turns.into_iter().chain(mirrors).collect())
}

fn edge_gap(a: &NurbsSurfacePatch, b: &NurbsSurfacePatch) -> f64 {
    let place = |(start, end): (f64, f64), step: usize| {
        start + (end - start) * step as f64 / (EDGE_STATIONS - 1) as f64
    };
    let gap = |step| {
        let on_a = a.eval(a.u_domain().1, place(a.v_domain(), step));
        vec3::dist(on_a, b.eval(b.u_domain().0, place(b.v_domain(), step)))
    };
    (0..EDGE_STATIONS).map(gap).fold(0.0, f64::max)
}

/// The patch in its four turns with the same normal: each edge is one time at the end of U and one
/// time at the start of U.
fn turns(patch: &NurbsSurfacePatch) -> Result<[NurbsSurfacePatch; 4], String> {
    let crossed = transpose_patch(patch).map_err(|cause| cause.to_string())?;
    let half = reversed_u(&reversed_v(patch)?)?;
    let quarters = [reversed_v(&crossed)?, reversed_u(&crossed)?];
    let [left, right] = quarters;
    Ok([patch.clone(), half, left, right])
}

fn reversed_u(patch: &NurbsSurfacePatch) -> Result<NurbsSurfacePatch, String> {
    let (start, end) = patch.u_domain();
    reverse_u_preserving_domain(patch, start + end).map_err(|cause| cause.to_string())
}

fn reversed_v(patch: &NurbsSurfacePatch) -> Result<NurbsSurfacePatch, String> {
    let crossed = transpose_patch(patch).map_err(|cause| cause.to_string())?;
    let turned = reversed_u(&crossed)?;
    transpose_patch(&turned).map_err(|cause| cause.to_string())
}

#[cfg(test)]
#[path = "attach_tests.rs"]
mod tests;
