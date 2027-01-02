// SPDX-License-Identifier: GPL-2.0-only
//! The panel where the curve of a rolled edge ends (#4405).
//!
//! A section is at a right angle to the curve. The side of a panel is often not, thus the ball of the
//! last section can touch the panel a little past this side. The same surface, which goes on there,
//! gives the contact. The trim of the panel stops at the side.

use super::roll_rail::{RollRail, uv_direction};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge::{self, UMax, UMin, VMax, VMin},
        trim_extend::{ExtendMode, extend_surface_edge, side_ahead},
    },
    tolerances::{CURVE_PARAM_KNOT_TOL, DEFAULT_MAX_TOL_CM},
    vec3,
};

/// The panel, which goes on for `length` cm past each side where the curve ends. The parameters of
/// the panel do not change.
///
/// Example: `let panel = panel_past_ends(&rail, 0.3)?;`
pub(super) fn panel_past_ends(
    rail: &RollRail<'_>,
    length: f64,
) -> Result<NurbsSurfacePatch, String> {
    let mut panel = rail.side.panel.clone();
    if rail.is_closed() {
        return Ok(panel);
    }
    let [start, middle, end] = [0.0, 0.5, 1.0].map(|at| rail.place_at(at));
    let (start, middle, end) = (start?, middle?, end?);
    for side in [UMin, UMax, VMin, VMax] {
        let [starts, along, ends] =
            [&start, &middle, &end].map(|at| is_on_side(&rail.side.panel, at.uv, side));
        if (starts || ends) && !along {
            let longer = extend_surface_edge(&panel, side, length, ExtendMode::Extrapolate);
            panel = longer.map_err(|cause| cause.to_string())?;
        }
    }
    Ok(panel)
}

fn is_on_side(panel: &NurbsSurfacePatch, [u, v]: [f64; 2], side: SurfaceBoundaryEdge) -> bool {
    let (across, along) = (panel.u_domain(), panel.v_domain());
    let [on_u, on_v] = match side {
        UMin => [across.0, v],
        UMax => [across.1, v],
        VMin => [u, along.0],
        VMax => [u, along.1],
    };
    vec3::dist(panel.eval(on_u, on_v), panel.eval(u, v)) <= DEFAULT_MAX_TOL_CM
}

/// The line with its end on the side of the panel. A line that goes past the side loses that part,
/// and a line that is too short goes on in the given direction.
///
/// Example: `let line = end_on_side(panel, line, place.along);`
pub(super) fn end_on_side(
    panel: &NurbsSurfacePatch,
    mut line: Vec<[f64; 2]>,
    direction: [f64; 3],
) -> Vec<[f64; 2]> {
    let Some(inside) = line.iter().rposition(|uv| is_in_panel(panel, *uv)) else {
        return line;
    };
    let last = line[inside];
    let end = match line.get(inside + 1) {
        Some(outside) => crossing(panel, last, *outside),
        None => ahead_on_side(panel, last, direction),
    };
    line.truncate(inside + 1);
    let moves = |axis: usize| (end[axis] - last[axis]).abs() > CURVE_PARAM_KNOT_TOL;
    if moves(0) || moves(1) {
        line.push(end);
    }
    line
}

fn ahead_on_side(panel: &NurbsSurfacePatch, from: [f64; 2], direction: [f64; 3]) -> [f64; 2] {
    let towards = uv_direction(panel, from, direction);
    towards.map_or(from, |towards| side_ahead(panel, from, towards))
}

fn domain(panel: &NurbsSurfacePatch) -> [(f64, f64); 2] {
    [panel.u_domain(), panel.v_domain()]
}

fn is_in_panel(panel: &NurbsSurfacePatch, uv: [f64; 2]) -> bool {
    let inside = |(at, (low, high)): (f64, (f64, f64))| (low..=high).contains(&at);
    uv.into_iter().zip(domain(panel)).all(inside)
}

/// Where the straight line from a place in the panel to a place outside goes across the side.
fn crossing(panel: &NurbsSurfacePatch, inside: [f64; 2], outside: [f64; 2]) -> [f64; 2] {
    let domain = domain(panel);
    let part = |axis: usize| {
        let (low, high) = domain[axis];
        let wanted = outside[axis].clamp(low, high);
        match outside[axis] == wanted {
            true => 1.0,
            false => (wanted - inside[axis]) / (outside[axis] - inside[axis]),
        }
    };
    let part = part(0).min(part(1));
    [0, 1].map(|axis| {
        let (low, high) = domain[axis];
        (inside[axis] + part * (outside[axis] - inside[axis])).clamp(low, high)
    })
}

#[cfg(test)]
#[path = "panel_ends_tests.rs"]
mod tests;
