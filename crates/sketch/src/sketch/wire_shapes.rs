// SPDX-License-Identifier: GPL-2.0-only
//! High-level inherent shape constructors on [`Sketch2D`] for polygons, all five slot variants,
//! parametric/explicit equation curves, G2 bridge curves, rectangles, and polylines (#3908).

use super::{
    Sketch2D, SketchEntityId, SketchError, SketchPathMember, SketchPolygonSeed, SketchSlotLayout,
    SketchSpline2D, SketchSplineKind,
    chain_layout::{line_chain_indices, require_chain_vertices},
    evaluate_sketch_equation_curve, pick_bridge_curve_end, plan_bridge_curve,
    wire_shapes_helpers::{
        build_equation_curve, build_equation_input, prepend_id, rectangle_seed,
        resolve_slot_placement, validate_equation_eval,
    },
};
use crate::parameter::ParameterCollection;

/// Created `(point_ids, curve_entity_ids)` pair returned by composite `Sketch2D` shape builders.
pub type CreatedShapeIds = (Vec<SketchEntityId>, Vec<SketchEntityId>);

/// Internal input descriptor for building a 2D equation curve in helper functions.
#[derive(Clone, Copy, Debug)]
pub(super) struct EquationCurveInsertSpec<'a> {
    pub variant: &'a str,
    pub x_expr: &'a str,
    pub y_expr: &'a str,
    pub t0: f64,
    pub t1: f64,
    pub construction: bool,
}

impl Sketch2D {
    /// Insert a regular polygon from `center`, `through`, `sides >= 3`, and `inscribed`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 1u64;
    /// let _ = sketch.insert_polygon([0.0, 0.0], [1.0, 0.0], 6, true, false, || {
    ///     let id = SketchEntityId(next);
    ///     next += 1;
    ///     Ok(id)
    /// });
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
        let circle_id = self.push_construction_circle(center_id, radius, &mut alloc)?;
        let mut entities = self.push_closed_edges(&vertex_ids, construction, &mut alloc)?;
        entities.push(circle_id);
        Ok((prepend_id(center_id, vertex_ids), entities))
    }

    /// Insert any of the five straight or curved slot variants (`centerToCenter`, `overall`,
    /// `slotCenter`, `arc`/`arcThreePoint`, `arcCenterPoint`).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 1u64;
    /// let _ = sketch.insert_slot(
    ///     "overall", &[[0.0, 0.0], [4.0, 0.0]], 1.0, (true, 0.0), false,
    ///     || { let id = SketchEntityId(next); next += 1; Ok(id) },
    /// );
    /// ```
    pub fn insert_slot(
        &mut self,
        variant: &str,
        points: &[[f64; 2]],
        width_cm: f64,
        arc_sweep: (bool, f64),
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<CreatedShapeIds, SketchError> {
        let (ccw, sweep_rad) = arc_sweep;
        let placement = resolve_slot_placement(variant, points, ccw, sweep_rad)?;
        let layout = placement.layout(width_cm)?;
        self.materialize_slot_wire(&layout, construction, &mut alloc)
    }

    /// Insert a validated 2D equation curve (`parametric`, `explicit`, `polar`, `explicitPolar`).
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// fn add(sketch: &mut Sketch2D, params: &oblikovati_parameters::ParameterCollection<u64>) {
    ///     let mut next = 1u64;
    ///     let _ = sketch.insert_equation_curve(
    ///         "parametric", ("cos(t)*10 mm", "sin(t)*10 mm"), [0.0, 6.283185], false, params,
    ///         || { let id = SketchEntityId(next); next += 1; Ok(id) },
    ///     );
    /// }
    /// ```
    pub fn insert_equation_curve(
        &mut self,
        variant: &str,
        exprs: (&str, &str),
        range: [f64; 2],
        construction: bool,
        parameters: &ParameterCollection<u64>,
        alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(SketchEntityId, Vec<SketchEntityId>), SketchError> {
        let spec = EquationCurveInsertSpec {
            variant,
            x_expr: exprs.0,
            y_expr: exprs.1,
            t0: range[0],
            t1: range[1],
            construction,
        };
        let input = build_equation_input(spec)?;
        let eval = evaluate_sketch_equation_curve(&input, parameters);
        validate_equation_eval(spec, &eval)?;
        self.register_equation_curve(input, eval, spec.construction, alloc)
    }

    fn register_equation_curve(
        &mut self,
        input: super::equation_curve::SketchEquationCurveInput,
        eval: super::equation_curve::SketchEquationCurveEvaluation,
        construction: bool,
        mut alloc: impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<(SketchEntityId, Vec<SketchEntityId>), SketchError> {
        let (endpoints, pt_ids) =
            self.equation_endpoints(&eval.samples, eval.closed, &mut alloc)?;
        let id = alloc()?;
        let ordinal = self.next_equation_curve_ordinal();
        let curve = build_equation_curve(id, ordinal, input, endpoints, eval.samples);
        self.add_equation_curve(curve)?;
        if construction {
            self.set_curve_construction(&[id], true)?;
        }
        Ok((id, pt_ids))
    }

    /// Insert a G2 cubic bridge spline connecting the picked ends of `curve_a` and `curve_b`.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 10u64;
    /// let _ = sketch.insert_bridge_curve(
    ///     SketchEntityId(1), SketchEntityId(2), [1.0, 0.0], [2.0, 1.0], false,
    ///     || { let id = SketchEntityId(next); next += 1; Ok(id) },
    /// );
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
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 1u64;
    /// let _ = sketch.insert_rectangle("", &[[0.0, 0.0], [1.0, 1.0]], false, || {
    ///     let id = SketchEntityId(next); next += 1; Ok(id)
    /// });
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
    /// # Example
    /// ```no_run
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let mut sketch = Sketch2D::default();
    /// let mut next = 1u64;
    /// let _ = sketch.insert_polyline(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]], true, false, || {
    ///     let id = SketchEntityId(next); next += 1; Ok(id)
    /// });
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
    /// use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// assert!(sketch.extended_owned_point_ids().is_empty());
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
    /// use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// assert!(sketch.spline_wire_summaries().is_empty());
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
    /// use oblikovati_sketch::Sketch2D;
    /// let sketch = Sketch2D::default();
    /// assert!(sketch.equation_curve_wire_summaries().is_empty());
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
        let entities = layout
            .members
            .iter()
            .map(|&member| self.push_slot_member(member, &pt_ids, construction, alloc))
            .collect::<Result<Vec<_>, _>>()?;
        Ok((pt_ids, entities))
    }

    fn push_slot_member(
        &mut self,
        member: SketchPathMember,
        pt_ids: &[SketchEntityId],
        construction: bool,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<SketchEntityId, SketchError> {
        match member {
            SketchPathMember::Line([a, b]) => {
                self.push_line(pt_ids[a], pt_ids[b], construction, alloc)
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
            ),
        }
    }

    fn push_construction_circle(
        &mut self,
        center_id: SketchEntityId,
        radius: f64,
        alloc: &mut impl FnMut() -> Result<SketchEntityId, SketchError>,
    ) -> Result<SketchEntityId, SketchError> {
        let circle_id = alloc()?;
        self.add_circle(circle_id, center_id, radius)?;
        self.set_curve_construction(&[circle_id], true)?;
        Ok(circle_id)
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
