// SPDX-License-Identifier: GPL-2.0-only
//! The dimension that the selected geometry and the location give, as in the reference application.

use super::{
    commands::Picked,
    pick::{Shape, SheetPick, at_fraction, distance, foot_fraction},
};
use crate::runtime::shell_actions::requests::WireRequest;
use oblikovati_api::wire::{
    AddAngularDimensionArgs, AddLinearDimensionArgs, AddRadialDimensionArgs,
    METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
    METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
};

/// tol:metric — two sheet positions in millimetres that no printer can show apart.
const SAME_MM: f64 = 1e-6;
/// tol:angular — the sine of an angle that no dimension can show.
const PARALLEL_SINE: f64 = 1e-6;

type Line = [[f64; 2]; 2];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Dimension {
    Linear {
        kind: &'static str,
        ends: Line,
    },
    Radial {
        kind: &'static str,
        at: [f64; 2],
        center: [f64; 2],
    },
    Angular {
        ends: Line,
    },
}

pub(super) fn plan(picks: &[SheetPick], location: [f64; 2]) -> Result<Dimension, String> {
    match picks {
        [only] => plan_one(only, location),
        [first, second] if first.view == second.view => plan_two(first, second, location),
        [_, _] => Err("Dimension: expected geometry of one view, got two views".into()),
        other => Err(format!(
            "Dimension: expected 1 or 2 selections, got {}",
            other.len()
        )),
    }
}

fn plan_one(pick: &SheetPick, location: [f64; 2]) -> Result<Dimension, String> {
    match pick.shape {
        Shape::Line([a, b]) => linear(a, b, location),
        Shape::Round { center, closed } => {
            let kind = if closed { "diameter" } else { "radius" };
            Ok(Dimension::Radial {
                kind,
                at: pick.at,
                center,
            })
        }
        _ => Err("Dimension: expected a second point or an edge, got one point".into()),
    }
}

fn plan_two(
    first: &SheetPick,
    second: &SheetPick,
    location: [f64; 2],
) -> Result<Dimension, String> {
    match (first.shape, second.shape) {
        (Shape::Line(a), Shape::Line(b)) if !are_parallel(a, b) => {
            let ends = [first.at, second.at];
            Ok(Dimension::Angular { ends })
        }
        (Shape::Line(a), Shape::Line(b)) => between_parallels(a, b, location),
        (Shape::Line(line), _) => from_line(line, second.point(), location),
        (_, Shape::Line(line)) => from_line(line, first.point(), location),
        _ => linear(first.point(), second.point(), location),
    }
}

/// The location selects the direction: above or below gives the horizontal distance, beside gives
/// the vertical distance, and a location across the line gives the length.
fn linear(a: [f64; 2], b: [f64; 2], location: [f64; 2]) -> Result<Dimension, String> {
    let [is_level, is_upright] = [is_same(a[1], b[1]), is_same(a[0], b[0])];
    let is_between = |k: usize| (a[k].min(b[k])..=a[k].max(b[k])).contains(&location[k]);
    let kind = match (is_level, is_upright) {
        (true, true) => {
            return Err(format!(
                "Dimension: expected two different points, got {a:?}"
            ));
        }
        (true, false) => "horizontal",
        (false, true) => "vertical",
        _ if is_between(0) && !is_between(1) => "horizontal",
        _ if is_between(1) && !is_between(0) => "vertical",
        _ => "aligned",
    };
    let ends = [a, b];
    Ok(Dimension::Linear { kind, ends })
}

/// The distance of two parallel edges, between ends of the edges when their direction permits it.
fn between_parallels(a: Line, b: Line, location: [f64; 2]) -> Result<Dimension, String> {
    if let Some(kind) = kind_across(a) {
        let ends = [a, b].map(|line| nearest_end(line, location));
        return across(kind, ends);
    }
    let feet = a.map(|end| [end, foot(b, end)]);
    let back = b.map(|end| [foot(a, end), end]);
    let is_on_both = |ends: &Line| is_on(a, ends[0]) && is_on(b, ends[1]);
    let opposite = feet.into_iter().chain(back).find(is_on_both);
    let expected = "Dimension: expected parallel edges that are opposite to each other";
    across("aligned", opposite.ok_or(expected)?)
}

fn from_line(line: Line, point: [f64; 2], location: [f64; 2]) -> Result<Dimension, String> {
    if let Some(kind) = kind_across(line) {
        return across(kind, [nearest_end(line, location), point]);
    }
    let on_line = foot(line, point);
    if !is_on(line, on_line) {
        return Err(format!(
            "Dimension: expected a point opposite to the edge, got {point:?}"
        ));
    }
    across("aligned", [on_line, point])
}

fn across(kind: &'static str, ends: Line) -> Result<Dimension, String> {
    let [dx, dy] = [0, 1].map(|k| ends[1][k] - ends[0][k]);
    let length = match kind {
        "horizontal" => dx.abs(),
        "vertical" => dy.abs(),
        _ => dx.hypot(dy),
    };
    if length > SAME_MM {
        return Ok(Dimension::Linear { kind, ends });
    }
    Err("Dimension: expected geometry with a distance, got geometry on one line".into())
}

/// The direction of the distance from an edge that is parallel to a border of the sheet.
fn kind_across([a, b]: Line) -> Option<&'static str> {
    match (is_same(a[1], b[1]), is_same(a[0], b[0])) {
        (true, false) => Some("vertical"),
        (false, true) => Some("horizontal"),
        _ => None,
    }
}

fn is_same(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_MM
}

fn nearest_end([a, b]: Line, location: [f64; 2]) -> [f64; 2] {
    if distance(a, location) <= distance(b, location) {
        a
    } else {
        b
    }
}

fn foot(line: Line, point: [f64; 2]) -> [f64; 2] {
    at_fraction(line, foot_fraction(line, point))
}

fn is_on(line: Line, point: [f64; 2]) -> bool {
    let reach = SAME_MM / distance(line[0], line[1]);
    (-reach..=1.0 + reach).contains(&foot_fraction(line, point))
}

fn are_parallel(a: Line, b: Line) -> bool {
    let [u, v] = [a, b].map(|[from, to]| [to[0] - from[0], to[1] - from[1]]);
    let sine = u[0] * v[1] - u[1] * v[0];
    sine.abs() <= PARALLEL_SINE * u[0].hypot(u[1]) * v[0].hypot(v[1])
}

/// How far the dimension line is from the first end, positive at the left of its direction.
fn offset_mm(kind: &str, [a, b]: Line, location: [f64; 2]) -> f64 {
    let along = match kind {
        "horizontal" => [1.0, 0.0],
        "vertical" => [0.0, 1.0],
        _ => [0, 1].map(|k| (b[k] - a[k]) / distance(a, b)),
    };
    (location[1] - a[1]) * along[0] - (location[0] - a[0]) * along[1]
}

pub(super) fn request(picked: &Picked<'_>) -> Result<WireRequest, String> {
    let (location, geometry) = picked.location()?;
    let view_name = picked.view_name(0)?;
    match plan(geometry, location)? {
        Dimension::Linear { kind, ends } => {
            let offset_mm = offset_mm(kind, ends, location);
            linear_request(view_name, kind, ends, offset_mm)
        }
        Dimension::Radial { kind, at, .. } => {
            let args = AddRadialDimensionArgs {
                name: String::new(),
                view_name,
                type_: kind.to_owned(),
                pick_xmm: at[0],
                pick_ymm: at[1],
            };
            WireRequest::new(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, &args)
        }
        Dimension::Angular { ends } => angular_request(view_name, ends),
    }
}

fn linear_request(
    view_name: String,
    kind: &str,
    [[x1, y1], [x2, y2]]: Line,
    offset_mm: f64,
) -> Result<WireRequest, String> {
    let args = AddLinearDimensionArgs {
        name: String::new(),
        view_name,
        type_: kind.to_owned(),
        x1,
        y1,
        x2,
        y2,
        offset_mm,
    };
    WireRequest::new(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, &args)
}

fn angular_request(view_name: String, [[x1, y1], [x2, y2]]: Line) -> Result<WireRequest, String> {
    let args = AddAngularDimensionArgs {
        name: String::new(),
        view_name,
        x1,
        y1,
        x2,
        y2,
    };
    WireRequest::new(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, &args)
}

/// The lines that show the dimension while the user moves the location.
pub(super) fn ghost(dimension: Dimension, location: [f64; 2]) -> Vec<[f64; 2]> {
    match dimension {
        Dimension::Radial { center, .. } => vec![center, location],
        Dimension::Angular { ends: [a, b] } => vec![a, location, b],
        Dimension::Linear { kind, ends: [a, b] } => {
            let [from, to] = match kind {
                "horizontal" => [a, b].map(|end| [end[0], location[1]]),
                "vertical" => [a, b].map(|end| [location[0], end[1]]),
                _ => {
                    let shift = offset_mm(kind, [a, b], location) / distance(a, b);
                    let across = [(a[1] - b[1]) * shift, (b[0] - a[0]) * shift];
                    [a, b].map(|end| [end[0] + across[0], end[1] + across[1]])
                }
            };
            vec![a, from, to, b]
        }
    }
}
