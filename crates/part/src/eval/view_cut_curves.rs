// SPDX-License-Identifier: GPL-2.0-only
//! Exact curves of a drawing view that cuts the B-rep of placed parts (#4427).

use super::evaluated::{EvaluatedPart, collect_transformed_shapes, eval_err};
use crate::kernel::{
    DrawingProjectionFrame,
    edge_projection::project_edge,
    prism::named::assembly_projection::hlr_curves,
    section_cut::{ViewCut, front_height, on_view_plane},
};
use martensite_tkbrep::topods::Shape;
use oblikovati_foundation::{DomainError, PlanarCurve, PlanarWindow};

impl EvaluatedPart {
    /// Cut placed parts for a view and project what stays: the visible curves, the hidden curves,
    /// and the borders of the cut faces, in model units.
    ///
    /// `section` is a point of the section plane and an optional depth behind it. Each pocket is
    /// an outline on the view plane and the height of its floor above `frame.origin`; a pocket
    /// without a floor goes through all the material. The last pair tells if the view shows the
    /// edges between tangent faces, and the deflection of a curve that is not exact.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// let section = Some(([0.0; 3], None));
    /// assert!(EvaluatedPart::cut_view_curves(&[], frame, section, &[], (true, 0.01)).is_err());
    /// ```
    pub fn cut_view_curves(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        section: Option<([f64; 3], Option<f64>)>,
        pockets: &[(PlanarWindow, Option<f64>)],
        (tangent_edges, deflection): (bool, f64),
    ) -> Result<[Vec<PlanarCurve>; 3], DomainError> {
        let mut cut = ViewCut::new(collect_transformed_shapes(instances)?, frame);
        apply_cuts(&mut cut, section, pockets)
            .and_then(|()| {
                let [visible, hidden] =
                    hlr_curves(&cut.remaining, frame, tangent_edges, deflection)?;
                Ok([visible, hidden, cut_borders(&cut, frame, deflection)?])
            })
            .map_err(|cause| eval_err("cut_view_curves", cause))
    }

    /// The borders of the faces that the plane of `slice` cuts, seen in `frame`. Nothing before
    /// or behind the plane is there. A plane beside the model gives no curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(EvaluatedPart::slice_curves(&[], frame, frame, 0.01).is_err());
    /// ```
    pub fn slice_curves(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        slice: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<Vec<PlanarCurve>, DomainError> {
        let mut cut = ViewCut::new(collect_transformed_shapes(instances)?, slice);
        cut.slice(slice.origin)
            .and_then(|()| cut_borders(&cut, frame, deflection))
            .map_err(|cause| eval_err("slice_curves", cause))
    }

    /// The height above `frame.origin` of the first material that a viewer sees at a point of the
    /// view plane; `None` beside the model.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{DrawingProjectionFrame, EvaluatedPart};
    /// let (normal, x_direction) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    /// let frame = DrawingProjectionFrame { origin: [0.0; 3], normal, x_direction };
    /// assert!(EvaluatedPart::front_height(&[], frame, [0.0; 2]).is_err());
    /// ```
    pub fn front_height(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        point: [f64; 2],
    ) -> Result<Option<f64>, DomainError> {
        front_height(&collect_transformed_shapes(instances)?, frame, point)
            .map_err(|cause| eval_err("front_height", cause))
    }
}

fn apply_cuts(
    cut: &mut ViewCut,
    section: Option<([f64; 3], Option<f64>)>,
    pockets: &[(PlanarWindow, Option<f64>)],
) -> Result<(), String> {
    if let Some((origin, depth)) = section {
        cut.section(origin, depth)?;
    }
    pockets.iter().try_for_each(|pocket| cut.pocket(*pocket))
}

fn cut_borders(
    cut: &ViewCut,
    frame: DrawingProjectionFrame,
    deflection: f64,
) -> Result<Vec<PlanarCurve>, String> {
    let map = |point| Ok(on_view_plane(point, frame));
    let project = |edge: &Shape| project_edge(edge, &map, deflection);
    cut.borders()?.iter().map(project).collect()
}
