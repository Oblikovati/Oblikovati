// SPDX-License-Identifier: GPL-2.0-only
//! High-level inherent shape constructors on [`Sketch2D`] for polygons, all five slot variants,
//! parametric/explicit equation curves, G2 bridge curves, rectangles, and polylines (#3908).

use super::{
    Sketch2D, SketchEntityId, SketchEquationCoordinateSystem, SketchEquationCurve2D,
    SketchEquationCurveInput, SketchEquationRepresentation, SketchError, SketchPathMember,
    SketchPolygonSeed, SketchRectangleSeed, SketchSlotLayout, SketchSlotPlacement, SketchSpline2D,
    SketchSplineKind,
    chain_layout::{line_chain_indices, require_chain_vertices},
    evaluate_sketch_equation_curve, pick_bridge_curve_end, plan_bridge_curve,
};
use crate::kernel::planar_curve::{CircumcircleOptions, construct_planar_circumcircle};
use crate::parameter::ParameterCollection;

/// Created `(point_ids, curve_entity_ids)` pair returned by composite `Sketch2D` shape builders.
pub type CreatedShapeIds = (Vec<SketchEntityId>, Vec<SketchEntityId>);

impl Sketch2D {
    /// Insert a regular polygon from `center`, `through`, `sides >= 3`, and `inscribed`.
    ///
    /// Example: `sketch.insert_polygon([0.0, 0.0], [1.0, 0.0], 6, true, false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_polygon(/* ... */);
    /// ```
    pub fn insert_polygon(
        &mut self,
        center: [f64; 2],
        through: [f64; 2],
        sides: usize,
        inscribed: bool,
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        let seed = SketchPolygonSeed {
            center,
            through,
            sides,
            inscribed,
        };
        let (vertices, radius) = seed.boundary()?;
        let center_id = self.push_point(center, &mut alloc)?;
        let vertex_ids = self.push_points(&vertices, &mut alloc)?;
        let circle_id = alloc()?;
        self.add_circle(circle_id, center_id, radius)?;
        self.set_curve_construction(&[circle_id], true)?;
        let edges = self.push_closed_edges(&vertex_ids, construction, &mut alloc)?;
        let mut pts = Vec::with_capacity(1 + vertex_ids.len());
        pts.push(center_id);
        pts.extend(vertex_ids);
        let mut entities = edges;
        entities.push(circle_id);
        Ok((pts, entities))
    }

    /// Insert any of the five straight or curved slot variants (`centerToCenter`, `overall`,
    /// `slotCenter`, `arc`/`arcThreePoint`, `arcCenterPoint`).
    ///
    /// Example: `sketch.insert_slot("overall", &[[0.0, 0.0], [4.0, 0.0]], 1.0, true, 0.0, false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_slot(/* ... */);
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn insert_slot(
        &mut self,
        variant: &str,
        points: &[[f64; 2]],
        width_cm: f64,
        ccw: bool,
        sweep_rad: f64,
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        let placement = resolve_slot_placement(variant, points, ccw, sweep_rad)?;
        let layout = placement.layout(width_cm)?;
        self.materialize_slot_wire(&layout, construction, &mut alloc)
    }

    /// Insert a validated 2D equation curve (`parametric`, `explicit`, `polar`, `explicitPolar`).
    ///
    /// Example: `sketch.insert_equation_curve("parametric", "cos(t)*10 mm", "sin(t)*10 mm", 0.0, 6.283185, params, false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_equation_curve(/* ... */);
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn insert_equation_curve(
        &mut self,
        variant: &str,
        x_expr: &str,
        y_expr: &str,
        t0: f64,
        t1: f64,
        parameters: &ParameterCollection<u64>,
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(SketchEntityId, Vec<SketchEntityId>), SketchError> {
        let input = build_equation_input(variant, x_expr, y_expr, t0, t1)?;
        let eval = evaluate_sketch_equation_curve(&input, parameters);
        if !eval.can_accept || eval.samples.len() < 2 {
            let reason = eval
                .unit_warning()
                .unwrap_or("valid finite equation expressions and t0 < t1 bounds");
            return Err(SketchError::Definition(format!(
                "equation curve ({x_expr:?}, {y_expr:?}) [{t0}, {t1}]: expected {reason}"
            )));
        }
        let (endpoints, pt_ids) =
            self.equation_endpoints(&eval.samples, eval.closed, &mut alloc)?;
        let id = alloc()?;
        let curve = SketchEquationCurve2D {
            id,
            ordinal: self.next_equation_curve_ordinal(),
            representation: input.representation,
            coordinate_system: input.coordinate_system,
            expr_a: input.expr_a,
            expr_b: input.expr_b,
            min_expr: input.min_expr,
            max_expr: input.max_expr,
            offset: [0.0, 0.0],
            rotation_deg: 0.0,
            endpoints,
            samples: eval.samples,
        };
        self.add_equation_curve(curve)?;
        if construction {
            self.set_curve_construction(&[id], true)?;
        }
        Ok((id, pt_ids))
    }

    /// Insert a G2 cubic bridge spline connecting the picked ends of `curve_a` and `curve_b`.
    ///
    /// Example: `sketch.insert_bridge_curve(l1, l2, [1.0, 0.0], [2.0, 1.0], false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_bridge_curve(/* ... */);
    /// ```
    pub fn insert_bridge_curve(
        &mut self,
        curve_a: SketchEntityId,
        curve_b: SketchEntityId,
        pick_a: [f64; 2],
        pick_b: [f64; 2],
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(SketchEntityId, Vec<SketchEntityId>), SketchError> {
        let e0 = pick_bridge_curve_end(self, curve_a, pick_a)?;
        let e1 = pick_bridge_curve_end(self, curve_b, pick_b)?;
        let plan = plan_bridge_curve(self, e0, e1)?;
        let c1 = self.push_point(plan.control_points[1], &mut alloc)?;
        let c2 = self.push_point(plan.control_points[2], &mut alloc)?;
        let sid = alloc()?;
        let pts = vec![e0.endpoint, c1, c2, e1.endpoint];
        let spline = SketchSpline2D::new(sid, pts.clone(), false, SketchSplineKind::Control)?;
        self.add_spline(spline)?;
        if construction {
            self.set_curve_construction(&[sid], true)?;
        }
        Ok((sid, pts))
    }

    /// Insert a rectangle (`corners`, `center`, or `threePoint`) as four shared-vertex lines.
    ///
    /// Example: `sketch.insert_rectangle("", &[[0.0, 0.0], [1.0, 1.0]], false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_rectangle(/* ... */);
    /// ```
    pub fn insert_rectangle(
        &mut self,
        variant: &str,
        points: &[[f64; 2]],
        construction: bool,
        alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        let seed = rectangle_seed(variant, points)?;
        let vertices = seed.vertices()?;
        self.insert_polyline(&vertices, true, construction, alloc)
    }

    /// Insert an open or closed polyline with shared corner vertices.
    ///
    /// Example: `sketch.insert_polyline(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]], true, false, &mut alloc)?`.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.insert_polyline(/* ... */);
    /// ```
    pub fn insert_polyline(
        &mut self,
        points: &[[f64; 2]],
        closed: bool,
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        require_chain_vertices(points, closed)?;
        let pt_ids = self.push_points(points, &mut alloc)?;
        let mut edges = Vec::new();
        for [a, b] in line_chain_indices(pt_ids.len(), closed) {
            edges.push(self.push_line(pt_ids[a], pt_ids[b], construction, &mut alloc)?);
        }
        Ok((pt_ids, edges))
    }

    /// Collect owned point IDs belonging to splines and equation curves (for standalone filtering).
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.extended_owned_point_ids(/* ... */);
    /// ```
    pub fn extended_owned_point_ids(&self) -> Vec<SketchEntityId> {
        let mut out = Vec::new();
        for spline in self.splines() {
            out.extend(spline.points().iter().copied());
        }
        for curve in self.equation_curves() {
            if let Some(ends) = curve.endpoints {
                out.extend(ends);
            }
        }
        out
    }

    /// Summarize spline entities as `(id, control_point_positions)` for wire enumeration.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.spline_wire_summaries(/* ... */);
    /// ```
    pub fn spline_wire_summaries(&self) -> Vec<(SketchEntityId, Vec<[f64; 2]>)> {
        self.splines()
            .iter()
            .map(|s| {
                let pts = s
                    .points()
                    .iter()
                    .filter_map(|pid| self.point(*pid).ok().map(|p| p.position))
                    .collect();
                (s.id(), pts)
            })
            .collect()
    }

    /// Summarize equation curve entities as `(id, sample_positions)` for wire enumeration.
    ///
    /// # Example
    /// ```no_run
    /// // let _ = value.equation_curve_wire_summaries(/* ... */);
    /// ```
    pub fn equation_curve_wire_summaries(&self) -> Vec<(SketchEntityId, Vec<[f64; 2]>)> {
        self.equation_curves()
            .iter()
            .map(|c| (c.id, c.samples.clone()))
            .collect()
    }

    fn equation_endpoints(
        &mut self,
        samples: &[[f64; 2]],
        closed: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(Option<[SketchEntityId; 2]>, Vec<SketchEntityId>), SketchError> {
        if closed {
            return Ok((None, Vec::new()));
        }
        let start = self.push_point(samples[0], alloc)?;
        let end = self.push_point(*samples.last().unwrap_or(&samples[0]), alloc)?;
        Ok((Some([start, end]), vec![start, end]))
    }

    fn materialize_slot_wire(
        &mut self,
        layout: &SketchSlotLayout,
        construction: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        let pt_ids = self.push_points(&layout.points, alloc)?;
        let mut entities = Vec::with_capacity(layout.members.len());
        for member in layout.members {
            let id = match member {
                SketchPathMember::Line([a, b]) => {
                    self.push_line(pt_ids[a], pt_ids[b], construction, alloc)?
                }
                SketchPathMember::Arc {
                    center,
                    endpoints: [a, b],
                    counter_clockwise,
                } => self.push_arc(
                    pt_ids[center],
                    [pt_ids[a], pt_ids[b]],
                    counter_clockwise,
                    construction,
                    alloc,
                )?,
            };
            entities.push(id);
        }
        Ok((pt_ids, entities))
    }

    fn push_point(
        &mut self,
        pos: [f64; 2],
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<SketchEntityId, SketchError> {
        let id = alloc()?;
        self.add_point(id, pos)?;
        Ok(id)
    }

    fn push_points(
        &mut self,
        pts: &[[f64; 2]],
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        pts.iter().map(|&p| self.push_point(p, alloc)).collect()
    }

    fn push_closed_edges(
        &mut self,
        verts: &[SketchEntityId],
        construction: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let n = verts.len();
        (0..n)
            .map(|i| self.push_line(verts[i], verts[(i + 1) % n], construction, alloc))
            .collect()
    }

    fn push_line(
        &mut self,
        a: SketchEntityId,
        b: SketchEntityId,
        construction: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<SketchEntityId, SketchError> {
        let id = alloc()?;
        self.add_line(id, [a, b])?;
        if construction {
            self.set_curve_construction(&[id], true)?;
        }
        Ok(id)
    }

    fn push_arc(
        &mut self,
        center: SketchEntityId,
        endpoints: [SketchEntityId; 2],
        ccw: bool,
        construction: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<SketchEntityId, SketchError> {
        let id = alloc()?;
        self.add_arc(id, center, endpoints, ccw)?;
        if construction {
            self.set_curve_construction(&[id], true)?;
        }
        Ok(id)
    }
}

fn resolve_slot_placement(
    variant: &str,
    points: &[[f64; 2]],
    ccw: bool,
    sweep_rad: f64,
) -> Result<SketchSlotPlacement, SketchError> {
    match variant {
        "" | "centerToCenter" | "centers" => Ok(SketchSlotPlacement::Centers(exact_pts(points)?)),
        "overall" => Ok(SketchSlotPlacement::Overall(exact_pts(points)?)),
        "slotCenter" | "centerPoint" => Ok(SketchSlotPlacement::SlotCenter(exact_pts(points)?)),
        "arc" => {
            let [center, start, end] = exact_pts(points)?;
            Ok(SketchSlotPlacement::Arc {
                center,
                endpoints: [start, end],
                counter_clockwise: ccw,
            })
        }
        "arcThreePoint" | "threePointArc" => {
            let [start, end, mid] = exact_pts(points)?;
            let opts = CircumcircleOptions {
                maximum_point_residual: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
            };
            let circ = construct_planar_circumcircle([start, mid, end], opts)
                .map_err(|e| SketchError::Definition(format!("arcThreePoint slot: {e}")))?;
            Ok(SketchSlotPlacement::Arc {
                center: circ.center,
                endpoints: [start, end],
                counter_clockwise: arc_ccw_through(circ.center, start, mid, end),
            })
        }
        "arcCenterPoint" | "centerPointArc" => {
            let [center, start] = exact_pts(points)?;
            Ok(SketchSlotPlacement::ArcCenterPoint {
                center,
                start,
                sweep: sweep_rad,
            })
        }
        other => Err(SketchError::Definition(format!(
            "slot variant {other:?}: expected centerToCenter, overall, slotCenter, arc, arcThreePoint, or arcCenterPoint"
        ))),
    }
}

fn arc_ccw_through(c: [f64; 2], s: [f64; 2], m: [f64; 2], e: [f64; 2]) -> bool {
    let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let norm = |a: f64| a.rem_euclid(tau);
    norm(ang(m) - ang(s)) < norm(ang(e) - ang(s))
}

fn exact_pts<const N: usize>(points: &[[f64; 2]]) -> Result<[[f64; 2]; N], SketchError> {
    points.try_into().map_err(|_| {
        SketchError::Definition(format!(
            "slot points len {}: expected exactly {N} defining points",
            points.len()
        ))
    })
}

fn rectangle_seed(variant: &str, points: &[[f64; 2]]) -> Result<SketchRectangleSeed, SketchError> {
    match (variant, points) {
        ("threePoint", [a, b, c]) => Ok(SketchRectangleSeed::ThreePoints([*a, *b, *c])),
        ("center", [center, corner]) => Ok(SketchRectangleSeed::Center([*center, *corner])),
        (name, [a, b]) if name != "threePoint" => Ok(SketchRectangleSeed::Corners([*a, *b])),
        _ => Err(SketchError::Definition(format!(
            "rectangle variant {variant:?} with {} points: expected 2 points (or 3 for threePoint)",
            points.len()
        ))),
    }
}

fn build_equation_input(
    variant: &str,
    x_expr: &str,
    y_expr: &str,
    t0: f64,
    t1: f64,
) -> Result<SketchEquationCurveInput, SketchError> {
    if !t0.is_finite() || !t1.is_finite() || t0 >= t1 {
        return Err(SketchError::Definition(format!(
            "equation curve bounds [{t0}, {t1}]: expected finite t0 < t1"
        )));
    }
    let (representation, coordinate_system) = match variant {
        "" | "parametric" | "parametricCartesian" => (
            SketchEquationRepresentation::Parametric,
            SketchEquationCoordinateSystem::Cartesian,
        ),
        "polar" | "parametricPolar" => (
            SketchEquationRepresentation::Parametric,
            SketchEquationCoordinateSystem::Polar,
        ),
        "explicit" | "explicitCartesian" => (
            SketchEquationRepresentation::Explicit,
            SketchEquationCoordinateSystem::Cartesian,
        ),
        "explicitPolar" => (
            SketchEquationRepresentation::Explicit,
            SketchEquationCoordinateSystem::Polar,
        ),
        other => {
            return Err(SketchError::Definition(format!(
                "equationCurve variant {other:?}: expected parametric, polar, explicit, or explicitPolar"
            )));
        }
    };
    let expr_b = if representation == SketchEquationRepresentation::Parametric {
        Some(y_expr.to_owned())
    } else {
        None
    };
    Ok(SketchEquationCurveInput {
        representation,
        coordinate_system,
        expr_a: x_expr.to_owned(),
        expr_b,
        min_expr: format!("{t0}"),
        max_expr: format!("{t1}"),
        offset: [0.0, 0.0],
        rotation_deg: 0.0,
    })
}
