// SPDX-License-Identifier: GPL-2.0-only
//! The curve of a rolled edge on its panel, with the directions that a roll needs (#4405).

use super::{super::contact_line::ContactLine, RollSide};
use crate::{
    surfacing::{
        ClassAContinuityTolerances,
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{distance_to_edge, foot_on_patch},
    },
    tolerances::{DEFAULT_MAX_TOL_CM, SINGULARITY_TOL, SPATIAL_CLOSURE_TOL_CM},
    vec3,
};

type Vec3 = [f64; 3];

/// The first division of the curve for the fit of a surface.
const FIRST_PARTS: usize = 8;

const NO_FRAME: &str = "the panel has no normal, or the curve no direction";

/// One place of the curve. The three directions are unit vectors at right angles.
#[derive(Clone, Copy, Debug)]
pub(super) struct RailPlace {
    /// The fraction of the length of the curve.
    pub(super) position: f64,
    pub(super) uv: [f64; 2],
    pub(super) point: Vec3,
    pub(super) along: Vec3,
    pub(super) normal: Vec3,
    /// Away from the material of the panel.
    pub(super) outward: Vec3,
}

pub(super) struct RollRail<'a> {
    pub(super) side: &'a RollSide,
    line: ContactLine<'a>,
    /// 1 when the outside is to the left of the curve, seen against the normal of the panel.
    left: f64,
    /// The curve is an edge of the panel, and not a curve inside it.
    pub(super) is_edge: bool,
}

impl<'a> RollRail<'a> {
    /// The outside is the side where the panel ends first. `is_second` is for the other side of a
    /// curve that divides the panel.
    pub(super) fn new(side: &'a RollSide, is_second: bool) -> Result<Self, String> {
        let line = ContactLine::new(&side.curves)?;
        refuse_corner(&line)?;
        let mut rail = Self {
            side,
            line,
            left: 1.0,
            is_edge: false,
        };
        let middle = rail.place_at(0.5)?;
        let [left, right] = [1.0, -1.0].map(|sign| rail.room(&middle, sign));
        rail.is_edge = left.min(right) < DEFAULT_MAX_TOL_CM;
        let is_left = left <= right;
        rail.left = if is_left != is_second { 1.0 } else { -1.0 };
        Ok(rail)
    }

    /// The length of the panel from a place of the curve to its nearest edge on one side.
    fn room(&self, place: &RailPlace, sign: f64) -> f64 {
        self.length_to_edge(place.uv, vec3::scale(place.outward, sign))
    }

    /// The length of the panel from `uv` in the direction of a tangent vector.
    pub(super) fn length_to_edge(&self, uv: [f64; 2], direction: Vec3) -> f64 {
        let panel = &self.side.panel;
        let towards = uv_direction(panel, uv, direction);
        let body = self.side.panel_body.as_deref();
        towards.map_or(0.0, |towards| distance_to_edge(panel, body, uv, towards))
    }

    pub(super) fn place_at(&self, position: f64) -> Result<RailPlace, String> {
        let at = self.line.place_at(position);
        let point = self.line.eval(at);
        let uv = self
            .foot(point)
            .map_err(|cause| at_position(position, cause))?;
        let frame = self.left_and_normal(at, uv);
        let missing = || at_position(position, NO_FRAME);
        let [outward, normal] = frame.ok_or_else(missing)?;
        Ok(RailPlace {
            position,
            uv,
            point,
            along: vec3::cross(outward, normal),
            normal,
            outward: vec3::scale(outward, self.left),
        })
    }

    /// The place of a point of the curve in the parameters of the panel.
    fn foot(&self, point: Vec3) -> Result<[f64; 2], String> {
        let (uv, gap) = foot_on_patch(&self.side.panel, point);
        match gap > SPATIAL_CLOSURE_TOL_CM {
            true => Err(format!(
                "the curve is {gap:.3e} cm from the panel, expected a curve on it"
            )),
            false => Ok(uv),
        }
    }

    /// The direction to the left of the curve, and the normal of the panel there.
    fn left_and_normal(&self, at: f64, [u, v]: [f64; 2]) -> Option<[Vec3; 2]> {
        let normal = self.side.panel.normal(u, v)?;
        let along = self.line.direction(at)?;
        Some([unit(vec3::cross(normal, along))?, normal])
    }

    /// The place of the panel edge that is nearest to `point`.
    pub(super) fn nearest(&self, point: Vec3) -> Result<RailPlace, String> {
        self.place_at(self.line.nearest_length(point))
    }

    /// The fraction of the length for a part (0 to 1) of the range that has a roll.
    pub(super) fn position(&self, part: f64) -> f64 {
        let [start, end] = self.side.range;
        start + part * (end - start)
    }

    /// The parts of the range where the fit of a surface starts. A joint of two curves can have a
    /// jump of the curvature, thus it is one of them.
    pub(super) fn first_parts(&self) -> Vec<f64> {
        let [start, end] = self.side.range;
        let joints = self.line.joints().into_iter();
        let joints = joints.map(|at| (at - start) / (end - start));
        let equal = (0..=FIRST_PARTS).map(|i| i as f64 / FIRST_PARTS as f64);
        let mut parts: Vec<f64> = equal
            .chain(joints.filter(|at| (0.0..=1.0).contains(at)))
            .collect();
        parts.sort_by(f64::total_cmp);
        parts.dedup_by(|next, kept| *next - *kept < 1e-3); // tol:approx
        parts
    }

    /// The roll goes around a closed curve.
    pub(super) fn is_closed(&self) -> bool {
        let [start, end] = [0.0, self.line.place_at(1.0)].map(|at| self.line.eval(at));
        self.side.range == [0.0, 1.0] && vec3::dist(start, end) <= SPATIAL_CLOSURE_TOL_CM
    }
}

/// A corner needs a surface of its own, and this engine makes one surface along the curve.
fn refuse_corner(line: &ContactLine<'_>) -> Result<(), String> {
    match line.sharpest_joint() {
        Some((index, turn)) if !ClassAContinuityTolerances::default().passes_g1(turn) => {
            Err(format!(
                "contact curve {index} turns {turn:.2} degrees from the curve before it: expected \
                 tangent curves, because a sharp corner has no function yet"
            ))
        }
        _ => Ok(()),
    }
}

/// The text of a problem at one place of the curve.
pub(super) fn at_position(position: f64, cause: impl std::fmt::Display) -> String {
    format!("at {:.0} % of the curve: {cause}", position * 100.0)
}

/// The change of the parameters for a tangent vector of the surface.
pub(super) fn uv_direction(
    surface: &NurbsSurfacePatch,
    [u, v]: [f64; 2],
    tangent: Vec3,
) -> Option<[f64; 2]> {
    let (_, su, sv) = surface.eval_with_partials(u, v);
    let (uu, uv, vv) = (vec3::dot(su, su), vec3::dot(su, sv), vec3::dot(sv, sv));
    let area = uu * vv - uv * uv;
    let (a, b) = (vec3::dot(tangent, su), vec3::dot(tangent, sv));
    let is_regular = area > SINGULARITY_TOL * uu * vv;
    is_regular.then_some([(vv * a - uv * b) / area, (uu * b - uv * a) / area])
}

pub(super) fn unit(vector: Vec3) -> Option<Vec3> {
    vec3::normalize(vector, SINGULARITY_TOL)
}
