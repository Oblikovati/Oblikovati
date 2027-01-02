// SPDX-License-Identifier: GPL-2.0-only
//! The panel without the part that a rolled edge replaces (#4405).

use super::{
    RollStart,
    roll_rail::{RollRail, uv_direction},
    roll_section::SectionMaker,
};
use crate::{
    feature::non_parametric_base::BrepBodyModel,
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{
            TrimKeepRegion, side_ahead, signed_area_2d, trim_body_by_uv_line,
            trim_body_with_uv_loop,
        },
    },
    tolerances::{DEFAULT_MAX_TOL_CM, SPATIAL_CLOSURE_TOL_CM},
    vec3,
};

/// The straight parts of a trim line; the number is doubled until the line follows the contact.
const FIRST_PARTS: usize = 16;
const MOST_PARTS: usize = 512;

type UvLine = Vec<[f64; 2]>;

/// The panel of one side. At an edge, the strip between the edge and the contact goes away. Inside
/// the panel, all that is behind the contact goes away.
pub(super) fn trimmed_by_side(maker: &SectionMaker<'_>) -> Result<BrepBodyModel, String> {
    let rail = &maker.balls.rail;
    let body = panel_body(rail);
    let contact = contact_line(maker)?;
    if rail.is_edge {
        if matches!(rail.side.start, RollStart::Contact) {
            return Ok(body);
        }
        let strip = [contact, reversed(curve_line(rail, rail.side.range)?)].concat();
        return without_loop(&body, &strip);
    }
    if rail.side.range != [0.0, 1.0] {
        return Err(format!(
            "trim of the panel with the range {:?}: expected the range 0 to 1, because a shorter \
             roll does not divide the panel",
            rail.side.range
        ));
    }
    cut_behind(maker, &body, &contact)
}

/// One panel without the part between the contacts of its two sides.
pub(super) fn trimmed_by_gap(
    first: &SectionMaker<'_>,
    second: &SectionMaker<'_>,
) -> Result<BrepBodyModel, String> {
    let body = panel_body(&first.balls.rail);
    if first.balls.rail.is_closed() && second.balls.rail.is_closed() {
        let mut inner = cut_behind(first, &body, &contact_line(first)?)?;
        let outer = cut_behind(second, &body, &contact_line(second)?)?;
        append_faces(&mut inner, outer);
        return Ok(inner);
    }
    let sides = [first, second].map(outline);
    let [first, second] = sides;
    without_loop(&body, &[first?, reversed(second?)].concat())
}

fn append_faces(body: &mut BrepBodyModel, other: BrepBodyModel) {
    let first = body.faces.len() as i32;
    body.faces.extend(other.faces);
    body.lumps.extend(other.lumps.into_iter().map(|mut lump| {
        let faces = lump.shells.iter_mut().flat_map(|shell| &mut shell.faces);
        faces.for_each(|face| *face += first);
        lump
    }));
}

fn panel_body(rail: &RollRail<'_>) -> BrepBodyModel {
    match &rail.side.panel_body {
        Some(body) => (**body).clone(),
        None => rail.side.panel.to_brep_body_model(),
    }
}

/// The boundary of the removed part on one side: the contact in the range, and the curve before and
/// after it.
fn outline(maker: &SectionMaker<'_>) -> Result<UvLine, String> {
    let rail = &maker.balls.rail;
    let [start, end] = rail.side.range;
    let mut line = Vec::new();
    if start > 0.0 {
        line.extend(curve_line(rail, [0.0, start])?);
    }
    line.extend(contact_line(maker)?);
    if end < 1.0 {
        line.extend(curve_line(rail, [end, 1.0])?);
    }
    Ok(line)
}

/// The contact with the panel. At an end of the curve on an edge of the panel, the line goes on to
/// the side of the surface: the sections are at a right angle to the curve, not to the edge.
fn contact_line(maker: &SectionMaker<'_>) -> Result<UvLine, String> {
    let rail = &maker.balls.rail;
    let panel = &rail.side.panel;
    let mut line = followed(panel, &|part| Ok(maker.section(part)?.ball.uv))?;
    let (first, last) = (rail.place_at(0.0)?, rail.place_at(1.0)?);
    let ends = |uv, direction| rail.length_to_edge(uv, direction) < DEFAULT_MAX_TOL_CM;
    let [start, end] = rail.side.range;
    let back = vec3::scale(first.along, -1.0);
    if start == 0.0 && !rail.is_closed() && ends(first.uv, back) {
        line.insert(0, to_side(panel, line[0], back));
    }
    if end == 1.0 && !rail.is_closed() && ends(last.uv, last.along) {
        line.push(to_side(panel, line[line.len() - 1], last.along));
    }
    Ok(line)
}

fn to_side(panel: &NurbsSurfacePatch, from: [f64; 2], direction: [f64; 3]) -> [f64; 2] {
    let towards = uv_direction(panel, from, direction);
    towards.map_or(from, |towards| side_ahead(panel, from, towards))
}

fn curve_line(rail: &RollRail<'_>, [start, end]: [f64; 2]) -> Result<UvLine, String> {
    followed(&rail.side.panel, &|part| {
        Ok(rail.place_at(start + part * (end - start))?.uv)
    })
}

/// Places so near each other that the straight lines between them follow the curve.
fn followed(
    panel: &NurbsSurfacePatch,
    uv_at: &dyn Fn(f64) -> Result<[f64; 2], String>,
) -> Result<UvLine, String> {
    let mut parts = FIRST_PARTS;
    let mut line = places(parts, uv_at)?;
    while parts < MOST_PARTS {
        parts *= 2;
        let finer = places(parts, uv_at)?;
        if finer.windows(3).step_by(2).all(|at| is_straight(panel, at)) {
            return Ok(line);
        }
        line = finer;
    }
    Ok(line)
}

/// The middle of three places is on the line between the other two.
fn is_straight(panel: &NurbsSurfacePatch, at: &[[f64; 2]]) -> bool {
    let middle = [0, 1].map(|axis| 0.5 * (at[0][axis] + at[2][axis]));
    let [there, wanted] = [middle, at[1]].map(|[u, v]| panel.eval(u, v));
    vec3::dist(there, wanted) <= SPATIAL_CLOSURE_TOL_CM
}

fn places(parts: usize, uv_at: &dyn Fn(f64) -> Result<[f64; 2], String>) -> Result<UvLine, String> {
    let at = |step| uv_at(step as f64 / parts as f64);
    (0..=parts).map(at).collect()
}

fn reversed(mut line: UvLine) -> UvLine {
    line.reverse();
    line
}

fn without_loop(body: &BrepBodyModel, boundary: &[[f64; 2]]) -> Result<BrepBodyModel, String> {
    let keep = TrimKeepRegion::KeepOutside;
    trim_body_with_uv_loop(body, boundary, keep).map_err(|cause| cause.to_string())
}

/// Remove the part of the panel that is ahead of the contact.
fn cut_behind(
    maker: &SectionMaker<'_>,
    body: &BrepBodyModel,
    contact: &UvLine,
) -> Result<BrepBodyModel, String> {
    let rail = &maker.balls.rail;
    let ball = maker.section(0.5)?.ball;
    let place = rail.place_at(rail.position(0.5))?;
    let left = vec3::cross(place.normal, place.along);
    let removes_left = vec3::dot(ball.ahead, left) > 0.0;
    let left_is_inside = !rail.is_closed() || signed_area_2d(contact) > 0.0;
    let keep = match removes_left == left_is_inside {
        true => TrimKeepRegion::KeepOutside,
        false => TrimKeepRegion::KeepInside,
    };
    trim_body_by_uv_line(body, contact, keep).map_err(|cause| cause.to_string())
}
