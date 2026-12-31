// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the second CV row of an aligned surface (#4405).
use super::{align_locks::require_unit_weights, align_options::AlignSurfaceOptions};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
        tool_contract::ContinuityOrder,
    },
    vec3,
};
use serde::{Deserialize, Serialize};

/// tol:direction - 1e-6 rad between two directions that are the same.
const SAME_DIRECTION: f64 = 1e-6;

/// What gives the direction from the edge to the second CV row of the moved surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type", content = "vector")]
pub enum AlignDirection {
    /// The derivative across the edge of the fixed surface.
    #[default]
    Default,
    /// The second CV row of the fixed surface, thus the CVs of the two surfaces are on one line.
    Colinear,
    /// A vector. The length of the row stays, and the continuity follows from the vector.
    Directional([f64; 3]),
}

/// Refuse a direction that the two surfaces cannot have with this continuity.
pub(super) fn require_direction(
    options: AlignSurfaceOptions,
    order: ContinuityOrder,
    sides: [(&NurbsSurfacePatch, SurfaceBoundaryEdge); 2],
) -> Result<(), String> {
    options.require_direction_order(order)?;
    require_colinear_rows(options.direction, sides)
}

impl AlignSurfaceOptions {
    /// Refuse a direction that has no row to turn, or more rows than it can turn.
    fn require_direction_order(&self, order: ContinuityOrder) -> Result<(), String> {
        let expected = match self.direction {
            AlignDirection::Default => return Ok(()),
            _ if self.lock_tangent => "a free tangent row",
            _ if self.both.is_some() => "one surface that changes",
            AlignDirection::Colinear if order == ContinuityOrder::G0Position => "G1, G2, or G3",
            // The curvature of the fixed surface belongs to its own tangent, not to the vector.
            AlignDirection::Directional(_) if order != ContinuityOrder::G1Tangent => "G1",
            _ => return Ok(()),
        };
        let direction = self.direction;
        Err(format!(
            "alignment type {direction:?} with {order:?}: expected {expected}"
        ))
    }
}

/// The CVs of the two surfaces can be on one line only when each CV has the weight 1.
fn require_colinear_rows(
    direction: AlignDirection,
    sides: [(&NurbsSurfacePatch, SurfaceBoundaryEdge); 2],
) -> Result<(), String> {
    if direction != AlignDirection::Colinear {
        return Ok(());
    }
    for (surface, edge) in sides {
        (0..2).try_for_each(|depth| require_unit_weights(surface, edge, depth))?;
    }
    Ok(())
}

/// Turn the derivative across the edge, which is `targets[place][1]`, to the vector. `away` is -1
/// when the parameter of the moved surface rises to the edge. `along` has the edge at each place.
pub(super) fn turn(
    targets: &mut [Vec<[f64; 3]>],
    direction: AlignDirection,
    away: f64,
    along: &[[f64; 3]],
) -> Result<(), String> {
    let AlignDirection::Directional(vector) = direction else {
        return Ok(());
    };
    let unit = unit_across(vector, along)?;
    let sense = sense(targets, unit, away);
    for derivatives in targets {
        let length = vec3::norm(derivatives[1]);
        derivatives[1] = vec3::scale(unit, sense * length);
    }
    Ok(())
}

/// The unit vector, when it leaves the edge at each place.
fn unit_across(vector: [f64; 3], along: &[[f64; 3]]) -> Result<[f64; 3], String> {
    let refused = |cause: &str| format!("alignment vector {vector:?}: expected {cause}");
    let unit = vec3::normalize(vector, f64::MIN_POSITIVE);
    let unit = unit.ok_or_else(|| refused("a length of more than 0"))?;
    let is_along = |edge: &[f64; 3]| {
        vec3::norm(vec3::cross(unit, *edge)) <= SAME_DIRECTION * vec3::norm(*edge)
    };
    if along.iter().any(is_along) {
        return Err(refused("a direction that is not parallel to the edge"));
    }
    Ok(unit)
}

/// A vector has two senses. The surface leaves the edge on the side where it was without the vector;
/// a vector normal to the fixed surface has no such side, and then it keeps its own sense.
fn sense(targets: &[Vec<[f64; 3]>], unit: [f64; 3], away: f64) -> f64 {
    let lengths: f64 = targets.iter().map(|row| vec3::norm(row[1])).sum();
    let along: f64 = targets.iter().map(|row| vec3::dot(row[1], unit)).sum();
    match along.abs() > SAME_DIRECTION * lengths {
        true => along.signum(),
        false => away,
    }
}

#[cfg(test)]
#[path = "align_direction_tests.rs"]
mod tests;
