// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces of a rolled edge: each one is a section that moves along the curve (#4405).

use super::{
    super::{
        edge_eval::{SurfaceEdgeSide, extract_edge_curve},
        fillet_trim::append_free_wire,
        surface_fillet::FilletTrimType,
    },
    RollGap, RollPiece, RolledEdgeSpec,
    ball_place::BallSolver,
    panel_trim::{trimmed_by_gap, trimmed_by_side},
    roll_rail::RollRail,
    roll_section::SectionMaker,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel,
    surfacing::{
        ClassAContinuityTolerances,
        fit_axis::FitAxis,
        primary_surfaces::NurbsSurfacePatch,
        section_along_rail::{SectionPoles, plain_pole, section_along_rail},
    },
    tolerances::CONTACT_FIT_TOL_CM,
    vec3,
};

/// Places along and across a surface where a fold is looked for.
const ALONG: usize = 48;
const ACROSS: usize = 4;

/// Make the surface `spec.piece` of a rolled edge.
///
/// Example: `let tube = build_rolled_edge(&spec)?;`
pub fn build_rolled_edge(spec: &RolledEdgeSpec) -> Result<BrepBodyModel, String> {
    spec.validate()?;
    match spec.piece {
        RollPiece::FirstRoll => rolled(spec, 0),
        RollPiece::SecondRoll => rolled(spec, 1),
        RollPiece::FirstFlange => Ok(flange(&side(spec, 0)?)?.to_brep_body_model()),
        RollPiece::SecondFlange => Ok(flange(&side(spec, 1)?)?.to_brep_body_model()),
        RollPiece::Closeout => {
            require_tangent_panels(spec)?;
            Ok(closeout(&side(spec, 0)?, &side(spec, 1)?)?.to_brep_body_model())
        }
        RollPiece::Wall => temporary_wall(spec),
        RollPiece::FirstPanel if spec.gap.is_some() && !spec.has_two_panels() => {
            trimmed_by_gap(&side(spec, 0)?, &side(spec, 1)?)
        }
        RollPiece::FirstPanel => trimmed_by_side(&side(spec, 0)?),
        RollPiece::SecondPanel => trimmed_by_side(&side(spec, 1)?),
    }
}

fn temporary_wall(spec: &RolledEdgeSpec) -> Result<BrepBodyModel, String> {
    let wall = side(spec, 0)?.balls.wall;
    let wall = wall.ok_or("the wall of a tube: expected a roll with a wall")?;
    Ok(wall.patch.to_brep_body_model())
}

/// The sections of one side. The gap moves its wall back from the curve.
fn side(spec: &RolledEdgeSpec, number: usize) -> Result<SectionMaker<'_>, String> {
    let is_second = number == 1 && !spec.has_two_panels();
    let rail = RollRail::new(&spec.sides[number], is_second)?;
    let setback = move |position| {
        let gap = spec.gap.as_ref();
        gap.map_or(0.0, |gap| gap.setback(number, position))
    };
    SectionMaker::new(BallSolver::new(rail, Box::new(setback))?)
}

impl RollGap {
    /// The distance in cm from the curve to the wall of a side.
    fn setback(&self, number: usize, position: f64) -> f64 {
        let distance = self.distance.eval(position);
        let carries_gap = (number == 1) == self.flip;
        match (self.is_centered, carries_gap) {
            (true, _) => 0.5 * distance,
            (false, true) => distance,
            (false, false) => 0.0,
        }
    }
}

fn rolled(spec: &RolledEdgeSpec, number: usize) -> Result<BrepBodyModel, String> {
    require_tangent_panels(spec)?;
    let roll = roll(&side(spec, number)?)?;
    let mut body = roll.to_brep_body_model();
    if spec.trim == FilletTrimType::Manual {
        let contact = extract_edge_curve(&roll, SurfaceEdgeSide::VMin)?;
        append_free_wire(&mut body, contact.to_brep_body_model());
    }
    Ok(body)
}

fn roll(maker: &SectionMaker<'_>) -> Result<NurbsSurfacePatch, String> {
    let first = maker.section(0.0)?.curve;
    let axis = FitAxis::new(first.degree, &first.knots);
    along_curve(maker, &axis, &|part| {
        Ok(maker.section(part)?.curve.to_homogeneous())
    })
}

fn flange(maker: &SectionMaker<'_>) -> Result<NurbsSurfacePatch, String> {
    along_curve(maker, &FitAxis::uniform(1, 1), &|part| {
        let start = maker.section(part)?.end;
        Ok(vec![
            plain_pole(start),
            plain_pole(flange_end(maker, part)?),
        ])
    })
}

fn flange_end(maker: &SectionMaker<'_>, part: f64) -> Result<[f64; 3], String> {
    let section = maker.section(part)?;
    let across = vec3::scale(section.direction, maker.flange_length(part));
    Ok(vec3::add(section.end, across))
}

/// The ends of the two flanges at the same part of the curve are connected with a straight line.
fn closeout(
    first: &SectionMaker<'_>,
    second: &SectionMaker<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let is_reversed = runs_against(first, second)?;
    let ends = |part: f64| {
        let other = if is_reversed { 1.0 - part } else { part };
        let ends = [flange_end(first, part)?, flange_end(second, other)?];
        Ok(ends.map(plain_pole).to_vec())
    };
    along_curve(first, &FitAxis::uniform(1, 1), &ends)
}

/// The two selected edges of two panels can have opposite directions.
fn runs_against(first: &SectionMaker<'_>, second: &SectionMaker<'_>) -> Result<bool, String> {
    let [a, b] = [first, second].map(|maker| {
        let rail = &maker.balls.rail;
        rail.place_at(rail.position(0.5)).map(|place| place.along)
    });
    Ok(vec3::dot(a?, b?) < 0.0)
}

fn along_curve(
    maker: &SectionMaker<'_>,
    across: &FitAxis,
    poles_at: &dyn Fn(f64) -> Result<SectionPoles, String>,
) -> Result<NurbsSurfacePatch, String> {
    let parts = FitAxis::through(maker.balls.rail.first_parts());
    let made = section_along_rail(parts, across, CONTACT_FIT_TOL_CM, poles_at)?;
    refuse_fold(maker, &made.patch)?;
    Ok(made.patch)
}

/// A roll that is larger than a concave curve permits goes back along the curve (#4405).
fn refuse_fold(maker: &SectionMaker<'_>, made: &NurbsSurfacePatch) -> Result<(), String> {
    let rail = &maker.balls.rail;
    let mut folded = Vec::new();
    for step in 0..=ALONG {
        let part = step as f64 / ALONG as f64;
        if goes_back(made, part, rail.place_at(rail.position(part))?.along) {
            folded.push(rail.position(part) * 100.0);
        }
    }
    match folded[..] {
        [] => Ok(()),
        [start, ..] => Err(format!(
            "the surface folds from {start:.0} % to {:.0} % of the curve: expected a radius and a \
             length less than the radius of curvature of the curve",
            folded[folded.len() - 1]
        )),
    }
}

/// The surface goes against the direction of the curve at a part of it.
fn goes_back(made: &NurbsSurfacePatch, part: f64, along: [f64; 3]) -> bool {
    let (first, last) = made.v_domain();
    let v = |place: usize| first + (last - first) * place as f64 / ACROSS as f64;
    (0..=ACROSS).any(|place| vec3::dot(made.du(part, v(place)), along) <= 0.0)
}

/// The two panels of a gap must continue each other, as one panel does.
fn require_tangent_panels(spec: &RolledEdgeSpec) -> Result<(), String> {
    if !spec.has_two_panels() {
        return Ok(());
    }
    let [first, second] = [0, 1].map(|number| RollRail::new(&spec.sides[number], false));
    let (first, second) = (first?, second?);
    for step in 0..=ALONG {
        let position = step as f64 / ALONG as f64;
        require_tangent_at(&first, &second, position)?;
    }
    Ok(())
}

/// The angle in degrees between two tangent planes. The two normals can be opposite.
fn angle_of_planes(first: [f64; 3], second: [f64; 3]) -> f64 {
    let sine = vec3::norm(vec3::cross(first, second));
    sine.atan2(vec3::dot(first, second).abs()).to_degrees()
}

fn require_tangent_at(
    first: &RollRail<'_>,
    second: &RollRail<'_>,
    position: f64,
) -> Result<(), String> {
    let place = first.place_at(position)?;
    let other = second.nearest(place.point)?;
    let limits = ClassAContinuityTolerances::default();
    let gap = vec3::dist(place.point, other.point) * 10.0;
    let angle = angle_of_planes(place.normal, other.normal);
    match limits.passes_g0(gap) && limits.passes_g1(angle) {
        true => Ok(()),
        false => Err(format!(
            "Inputs not tangent continuous: at {:.0} % of the primary curve the gap is {gap:.3} mm \
             and the angle is {angle:.2} degrees, expected panels that meet with G1",
            position * 100.0
        )),
    }
}
