// SPDX-License-Identifier: GPL-2.0-only
//! Exact curves of a drawing section from the B-rep of placed parts (#4427).

use super::evaluated::{EvaluatedPart, collect_transformed_shapes, eval_err};
use crate::kernel::{
    DrawingProjectionFrame,
    edge_projection::project_edge,
    prism::named::assembly_projection::hlr_curves,
    section_cut::{SectionCut, cut_in_front_of},
};
use oblikovati_foundation::{DomainError, PlanarCurve};

impl EvaluatedPart {
    /// Remove all material in front of the plane through `plane_origin` and project the remainder:
    /// the visible curves, the hidden curves, and the borders of the cut faces, in model units.
    /// `depth` limits the material behind the plane. The normal of `frame` is the plane normal.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// let nothing = EvaluatedPart::section_curves(&[], frame, [0.0; 3], None, 0.01);
    /// assert!(nothing.is_err());
    /// ```
    pub fn section_curves(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        plane_origin: [f64; 3],
        depth: Option<f64>,
        deflection: f64,
    ) -> Result<[Vec<PlanarCurve>; 3], DomainError> {
        let shapes = collect_transformed_shapes(instances)?;
        let plane = DrawingProjectionFrame {
            origin: plane_origin,
            ..frame
        };
        cut_in_front_of(&shapes, plane, depth)
            .and_then(|cut| project_cut(&cut, frame, deflection))
            .map_err(|cause| eval_err("section_curves", cause))
    }
}

fn project_cut(
    cut: &SectionCut,
    frame: DrawingProjectionFrame,
    deflection: f64,
) -> Result<[Vec<PlanarCurve>; 3], String> {
    let [visible, hidden] = hlr_curves(&cut.remaining, frame, deflection)?;
    let map = |point| Ok(on_view_plane(point, frame));
    let borders = cut
        .cut_edges
        .iter()
        .map(|edge| project_edge(edge, &map, deflection))
        .collect::<Result<Vec<_>, _>>()?;
    Ok([visible, hidden, borders])
}

/// The axes of `frame` are unit vectors at right angles: `hlr_curves` checked them.
fn on_view_plane(point: [f64; 3], frame: DrawingProjectionFrame) -> [f64; 2] {
    let (n, x) = (frame.normal, frame.x_direction);
    let y = [
        n[1] * x[2] - n[2] * x[1],
        n[2] * x[0] - n[0] * x[2],
        n[0] * x[1] - n[1] * x[0],
    ];
    [x, y].map(|axis| (0..3).map(|k| axis[k] * (point[k] - frame.origin[k])).sum())
}
