// SPDX-License-Identifier: GPL-2.0-only
//! Trims that a place in each region controls (#4405).

use super::{
    TrimExtendError,
    cos::{CurveProjection, project_curve_onto_surface},
    cos_intersect::surface_plane_intersection_cos,
    face_polygons::face_outer_and_holes,
    open_cut::{NO_REGION, closed_end, is_in_region, without_ends_along_edge},
    trim_chain::{LoopPair, face_patch, make_bspline_face, trim_each_face},
    uv_arrangement::{RegionSet, UvArrangement, UvCut},
    uv_poly::{is_closed_uv_curve, natural_uv_polygon, sample_cos_uv},
};
use crate::{
    feature::non_parametric_base::{BrepBodyModel, BrepFaceModel},
    surfacing::{curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
    tolerances::CONFUSION_TOL,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The places of a curve where the length of its projection is measured.
const REACH_SAMPLES: usize = 96;

/// What a trim does with a region of the surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RegionAction {
    Keep,
    Discard,
    /// The region becomes a surface of its own.
    Divide,
}

/// A place in a region, in the parameters of the surface, and what the trim does there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegionPin {
    pub uv: [f64; 2],
    pub action: RegionAction,
}

/// One object that divides the surface.
pub(crate) enum TrimLine<'a> {
    Curve {
        curve: &'a NurbsCurve3D,
        direction: Option<[f64; 3]>,
    },
    Plane {
        origin: [f64; 3],
        normal: [f64; 3],
    },
    Loop(&'a [[f64; 2]]),
}

struct DividedFace {
    patch: NurbsSurfacePatch,
    regions: UvArrangement,
    actions: Vec<(usize, RegionAction)>,
}

/// Divide `body` along `lines`, and do in each region what its pin tells.
///
/// A region without a pin stays when no pin has the action [`RegionAction::Keep`]. The regions that
/// stay are one surface where they have a common edge.
/// Example: `trim_body_at_pins(&body, &[TrimLine::Plane { origin, normal }], &pins)?;`
pub(crate) fn trim_body_at_pins(
    body: &BrepBodyModel,
    lines: &[TrimLine<'_>],
    pins: &[RegionPin],
) -> Result<BrepBodyModel, TrimExtendError> {
    let faces = body.faces.iter().map(|face| divide_face(face, lines));
    let mut faces = faces.collect::<Result<Vec<_>, _>>()?;
    require_all_lines(&faces, lines.len())?;
    for pin in pins {
        place_pin(&mut faces, *pin)?;
    }
    let keeps_pinned = pins.iter().any(|pin| pin.action == RegionAction::Keep);
    let mut faces = faces.iter();
    trim_each_face(body, |face, parts| {
        if let Some(divided) = faces.next() {
            parts.extend(divided.parts(face, keeps_pinned));
        }
        Ok(())
    })
}

fn divide_face(
    face: &BrepFaceModel,
    lines: &[TrimLine<'_>],
) -> Result<DividedFace, TrimExtendError> {
    let patch = face_patch(face)?;
    let (outer, holes) = face_outer_and_holes(face, &patch);
    let cuts = lines
        .iter()
        .map(|line| cut_along(&patch, line, (&outer, &holes)));
    let cuts = cuts.collect::<Result<Vec<_>, _>>()?;
    let boundary: Vec<_> = std::iter::once(outer).chain(holes).collect();
    Ok(DividedFace {
        regions: UvArrangement::new(&boundary, &cuts),
        patch,
        actions: Vec::new(),
    })
}

fn cut_along(
    patch: &NurbsSurfacePatch,
    line: &TrimLine<'_>,
    surface: LoopPair<'_>,
) -> Result<UvCut, TrimExtendError> {
    let cos = match line {
        TrimLine::Loop(places) => {
            let (places, is_closed) = (places.to_vec(), true);
            return Ok(UvCut { places, is_closed });
        }
        TrimLine::Curve { curve, direction } => {
            project_curve_onto_surface(curve, patch, *direction)?
        }
        TrimLine::Plane { origin, normal } => {
            surface_plane_intersection_cos(patch, *origin, *normal)?
        }
    };
    let places = sample_cos_uv(&cos, patch, (cos.control_points.len() * 2).clamp(32, 96));
    Ok(cut_of_places(patch, places, surface))
}

/// An end at the edge of the surface continues to that edge. Each other end stays where it is, and
/// another line can close the boundary there.
fn cut_of_places(
    patch: &NurbsSurfacePatch,
    mut places: Vec<[f64; 2]>,
    surface: LoopPair<'_>,
) -> UvCut {
    let is_closed = is_closed_uv_curve(&places, patch);
    if is_closed {
        places.pop();
    } else if places.len() > 1 {
        places = without_ends_along_edge(&places, &natural_uv_polygon(patch)).to_vec();
        let ends = [places[0], places[places.len() - 1]];
        let [start, end] = ends.map(|end| closed_end(patch, end, surface).ok());
        places.splice(0..0, start.map(|(place, _)| place));
        places.extend(end.map(|(place, _)| place));
    }
    UvCut { places, is_closed }
}

fn require_all_lines(faces: &[DividedFace], count: usize) -> Result<(), TrimExtendError> {
    let used = faces.iter().flat_map(|face| face.regions.dividing_cuts());
    let used: BTreeSet<usize> = used.collect();
    match (0..count).find(|line| !used.contains(line)) {
        None => Ok(()),
        Some(line) => Err(TrimExtendError::InvalidInput(format!(
            "{NO_REGION}: cutting tool {} does not divide the surface, expected a line from edge \
             to edge or a closed line",
            line + 1
        ))),
    }
}

fn place_pin(faces: &mut [DividedFace], pin: RegionPin) -> Result<(), TrimExtendError> {
    let refuse = |expected: &str| {
        let [u, v] = pin.uv;
        let refusal = format!("region pin at u = {u}, v = {v}: expected {expected}");
        Err(TrimExtendError::InvalidInput(refusal))
    };
    let found = faces
        .iter_mut()
        .find_map(|face| face.regions.region_at(pin.uv).map(|region| (face, region)));
    let Some((face, region)) = found else {
        return refuse("a place on the surface that the trim changes");
    };
    let mut others = face.actions.iter().filter(|(at, _)| *at == region);
    if others.any(|(_, action)| *action != pin.action) {
        return refuse("one action for each region");
    }
    face.actions.push((region, pin.action));
    Ok(())
}

impl DividedFace {
    fn pinned(&self, wanted: RegionAction) -> RegionSet {
        let pinned = self.actions.iter().filter(|(_, action)| *action == wanted);
        pinned.map(|(region, _)| *region).collect()
    }

    fn parts(&self, face: &BrepFaceModel, keeps_pinned: bool) -> Vec<BrepFaceModel> {
        let divided = self.pinned(RegionAction::Divide);
        let removed = &self.pinned(RegionAction::Discard) | &divided;
        let kept = match keeps_pinned {
            true => self.pinned(RegionAction::Keep),
            false => self.regions.regions() - &removed,
        };
        if kept == *self.regions.regions() {
            return vec![face.clone()];
        }
        let divided = divided.into_iter().map(|region| RegionSet::from([region]));
        let outlines = std::iter::once(kept).chain(divided);
        let outlines = outlines.flat_map(|group| self.regions.outlines(&group));
        outlines
            .map(|outline| make_bspline_face(&self.patch, &outline.outer, &outline.holes))
            .collect()
    }
}

/// Refuse a curve that is farther than `limit` cm from a part of `body` that it divides.
///
/// Example: `require_short_projection(&body, (&curve, None), 0.5)?;`
pub(crate) fn require_short_projection(
    body: &BrepBodyModel,
    (curve, direction): (&NurbsCurve3D, Option<[f64; 3]>),
    limit: f64,
) -> Result<(), TrimExtendError> {
    for face in &body.faces {
        let patch = face_patch(face)?;
        let (outer, holes) = face_outer_and_holes(face, &patch);
        let projection = CurveProjection::new(curve, &patch, direction)?;
        let reach = longest_reach(&projection, (&outer, &holes));
        if reach > limit + CONFUSION_TOL {
            return Err(too_far(reach, limit));
        }
    }
    Ok(())
}

fn too_far(reach: f64, limit: f64) -> TrimExtendError {
    TrimExtendError::InvalidInput(format!(
        "{NO_REGION}: the trim curve is {:.3} mm from the surface, expected not more than the \
         projection limit of {} mm",
        10.0 * reach,
        10.0 * limit
    ))
}

/// A part of the curve that has no foot inside the surface cuts nothing, thus it has no limit.
fn longest_reach(projection: &CurveProjection<'_>, surface: LoopPair<'_>) -> f64 {
    let (mut seed, mut longest) = (None, 0.0_f64);
    for sample in 0..=REACH_SAMPLES {
        let alpha = sample as f64 / REACH_SAMPLES as f64;
        if let Ok((foot, reach)) = projection.reach(alpha, seed) {
            seed = Some(foot);
            if is_in_region(foot, surface) {
                longest = longest.max(reach);
            }
        }
    }
    longest
}

#[cfg(test)]
#[path = "trim_regions_tests.rs"]
mod tests;
