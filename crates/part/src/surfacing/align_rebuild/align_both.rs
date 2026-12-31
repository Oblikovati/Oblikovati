// SPDX-License-Identifier: GPL-2.0-only
//! An alignment that changes the two surfaces (#4405).
//!
//! The fixed surface first goes a part of the way to the moved one. The moved surface then aligns
//! to that new shape with the usual equations, thus the joint is as exact as with one moved surface.
use super::{
    surface_align::{AlignSurfaceOptions, align_surface_edge_with_options, refined_slave},
    surface_align_helpers::continuity_rank,
};
use crate::{
    surfacing::{
        primary_surfaces::NurbsSurfacePatch, symmetry::SurfaceBoundaryEdge,
        tool_contract::ContinuityOrder,
    },
    vec3,
};
use serde::{Deserialize, Serialize};

/// A surface and its side at the joint.
pub type AlignSide<'a> = (&'a NurbsSurfacePatch, SurfaceBoundaryEdge);

/// What occurs with the edge of the fixed surface when the two surfaces change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AlignIntersection {
    /// The edge stays, and only the CV rows behind it move.
    Fixed,
    /// The edge goes to the middle between the two surfaces.
    Free,
}

/// The two surfaces meet in the middle.
const HALF: f64 = 0.5;

impl AlignSurfaceOptions {
    /// How the fixed surface aligns to the moved one, or `None` when it stays.
    ///
    /// # Example
    /// `assert!(AlignSurfaceOptions::default().for_fixed_surface().is_none());`
    pub fn for_fixed_surface(&self) -> Option<Self> {
        let influence = self.position_influence.filter(|part| *part > 0.0);
        let influence = influence.map(|part| HALF * part);
        Some(Self {
            modify: self.modify,
            lock_position: self.both == Some(AlignIntersection::Fixed),
            part: Some(self.both.map(|_| HALF).or(influence)?),
            ..Self::default()
        })
    }
}

/// The new shape of the moved surface. When the fixed surface moves too, the result fits its new
/// shape, which is `align_sides(moved, fixed, order, options.for_fixed_surface())`.
///
/// # Example
/// `let aligned = align_sides((&fixed, UMax), (&moved, UMin), order, options)?;`
pub fn align_sides(
    fixed: AlignSide<'_>,
    moved: AlignSide<'_>,
    order: ContinuityOrder,
    options: AlignSurfaceOptions,
) -> Result<NurbsSurfacePatch, String> {
    if let Some(part) = options.part {
        return part_of_the_way(fixed, moved, order, (options, part));
    }
    let align = |target: &NurbsSurfacePatch| {
        align_surface_edge_with_options(target, fixed.1, moved.0, moved.1, order, options)
    };
    match options.for_fixed_surface() {
        Some(first) => align(&align_sides(moved, fixed, order, first)?),
        None => align(fixed.0),
    }
}

fn part_of_the_way(
    fixed: AlignSide<'_>,
    moved: AlignSide<'_>,
    order: ContinuityOrder,
    (options, part): (AlignSurfaceOptions, f64),
) -> Result<NurbsSurfacePatch, String> {
    let Some(rank) = continuity_rank(order) else {
        return Ok(moved.0.clone());
    };
    let end = align_surface_edge_with_options(fixed.0, fixed.1, moved.0, moved.1, order, options)?;
    let (mut start, _) = refined_slave(fixed, moved, rank)?;
    require_equal_weights(&start, &end)?;
    let ends = end.cv_grid.iter().flatten();
    for (from, to) in start.cv_grid.iter_mut().flatten().zip(ends) {
        *from = vec3::add(*from, vec3::scale(vec3::sub(*to, *from), part));
    }
    Ok(start)
}

/// With equal weights, a place of the surface is linear in the CVs.
fn require_equal_weights(start: &NurbsSurfacePatch, end: &NurbsSurfacePatch) -> Result<(), String> {
    if start.weights == end.weights {
        return Ok(());
    }
    Err(
        "the fixed surface has weights at its edge: expected 1 in each CV, because the two \
         surfaces change"
            .into(),
    )
}

#[cfg(test)]
#[path = "align_both_tests.rs"]
mod tests;
