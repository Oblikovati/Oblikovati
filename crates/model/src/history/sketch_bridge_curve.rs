// SPDX-License-Identifier: GPL-2.0-only
//! Atomic history edits for 2D Sketch Bridge Curve creation and coplanar curve projection.
use super::{DocumentSnapshot, RecipeReservations};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{
        PlanarConstraint, Sketch2D, SketchBridgeCurveEnd, SketchCurveFormat, SketchEntityId,
        SketchPoint2D, SketchSpline2D, SketchSplineKind, plan_bridge_curve,
    },
};

impl DocumentSnapshot {
    /// Create a smooth cubic Bézier bridge curve between two open sketch curve endpoints.
    /// Returns the newly created bridge spline's entity ID.
    /// Example: `snapshot.create_sketch_bridge_curve(sketch, first, second, false, ids)?`.
    pub fn create_sketch_bridge_curve(
        &mut self,
        sketch: DocumentSketchId,
        first: SketchBridgeCurveEnd,
        second: SketchBridgeCurveEnd,
        construction: bool,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<SketchEntityId, String> {
        let mut geometry = self
            .sketches
            .get(sketch)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .clone();
        let plan =
            plan_bridge_curve(&geometry, first, second).map_err(|cause| cause.to_string())?;
        for (point_id, adjusted) in plan.fit_adjustments {
            geometry
                .set_position(point_id, adjusted)
                .map_err(|cause| cause.to_string())?;
        }
        let mut point_ids = Vec::with_capacity(4);
        for pos in plan.control_points {
            let id = ids
                .allocate_sketch_entity()
                .map_err(|cause| cause.to_string())?;
            geometry
                .add_defining_point(id, pos)
                .map_err(|cause| cause.to_string())?;
            point_ids.push(id);
        }
        let spline_id = ids
            .allocate_sketch_entity()
            .map_err(|cause| cause.to_string())?;
        let spline = SketchSpline2D::new(
            spline_id,
            point_ids.clone(),
            false,
            SketchSplineKind::Control,
        )
        .map_err(|cause| cause.to_string())?;
        geometry
            .add_spline(spline)
            .map_err(|cause| cause.to_string())?;
        if construction {
            geometry
                .toggle_curve_format(&[spline_id], SketchCurveFormat::Construction)
                .map_err(|cause| cause.to_string())?;
        }
        add_bridge_constraints(
            &mut geometry,
            sketch,
            [point_ids[0], point_ids[1], point_ids[2], point_ids[3]],
            [first.endpoint, second.endpoint],
            [plan.control_points[1], plan.control_points[2]],
            ids,
        )?;
        self.sketches
            .replace_geometry(sketch, geometry)
            .map_err(|cause| cause.to_string())?;
        Ok(spline_id)
    }

    /// Project all open arcs, splines, and lines from a coplanar source sketch into `target`.
    /// Projected curves are grounded so they remain fixed and selectable when the source is hidden.
    /// Example: `snapshot.project_coplanar_sketch_curves(sketch1, sketch2, ids)?`.
    pub fn project_coplanar_sketch_curves(
        &mut self,
        source: DocumentSketchId,
        target: DocumentSketchId,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Vec<SketchEntityId>, String> {
        let src = self
            .sketches
            .get(source)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .clone();
        let mut dst = self
            .sketches
            .get(target)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .clone();
        let mut projected = Vec::new();
        for arc in src.arcs() {
            projected.push(project_arc(&src, &mut dst, target, *arc, ids)?);
        }
        for circle in src.circles() {
            projected.push(project_circle(&src, &mut dst, target, *circle, ids)?);
        }
        for spline in src.splines() {
            projected.push(project_spline(&src, &mut dst, target, spline, ids)?);
        }
        self.sketches
            .replace_geometry(target, dst)
            .map_err(|cause| cause.to_string())?;
        Ok(projected)
    }
}

fn add_bridge_constraints(
    geometry: &mut Sketch2D,
    sketch: DocumentSketchId,
    pts: [SketchEntityId; 4],
    ends: [SketchEntityId; 2],
    inner_pos: [[f64; 2]; 2],
    ids: &mut RecipeReservations<'_>,
) -> Result<(), String> {
    let c0 = ids
        .allocate_sketch_constraint(sketch)
        .map_err(|cause| cause.to_string())?;
    geometry
        .add_constraint(
            c0,
            PlanarConstraint::Coincident {
                points: [pts[0], ends[0]],
            },
        )
        .map_err(|cause| cause.to_string())?;
    let c1 = ids
        .allocate_sketch_constraint(sketch)
        .map_err(|cause| cause.to_string())?;
    geometry
        .add_constraint(
            c1,
            PlanarConstraint::Coincident {
                points: [pts[3], ends[1]],
            },
        )
        .map_err(|cause| cause.to_string())?;
    let cg = ids
        .allocate_sketch_constraint(sketch)
        .map_err(|cause| cause.to_string())?;
    geometry
        .add_constraint(
            cg,
            PlanarConstraint::Ground {
                points: vec![
                    SketchPoint2D {
                        id: pts[1],
                        position: inner_pos[0],
                    },
                    SketchPoint2D {
                        id: pts[2],
                        position: inner_pos[1],
                    },
                ],
            },
        )
        .map_err(|cause| cause.to_string())?;
    Ok(())
}

fn project_circle(
    src: &Sketch2D,
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    circle: crate::sketch::SketchCircle2D,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchEntityId, String> {
    let c_pos = src
        .point(circle.center)
        .map_err(|cause| cause.to_string())?
        .position;
    let [c, id] = allocate_ids(ids)?;
    dst.add_defining_point(c, c_pos)
        .map_err(|cause| cause.to_string())?;
    dst.add_circle(id, c, circle.radius)
        .map_err(|cause| cause.to_string())?;
    let fix = ids
        .allocate_sketch_constraint(target)
        .map_err(|cause| cause.to_string())?;
    dst.add_constraint(
        fix,
        PlanarConstraint::FixCircle {
            circle: id,
            center: c_pos,
            radius: circle.radius,
        },
    )
    .map_err(|cause| cause.to_string())?;
    Ok(id)
}

fn project_arc(
    src: &Sketch2D,
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    arc: crate::sketch::SketchArc2D,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchEntityId, String> {
    let c_pos = src
        .point(arc.center)
        .map_err(|cause| cause.to_string())?
        .position;
    let a_pos = src
        .point(arc.start)
        .map_err(|cause| cause.to_string())?
        .position;
    let b_pos = src
        .point(arc.end)
        .map_err(|cause| cause.to_string())?
        .position;
    let [c, a, b, id] = allocate_ids(ids)?;
    for (pid, pos) in [(c, c_pos), (a, a_pos), (b, b_pos)] {
        dst.add_defining_point(pid, pos)
            .map_err(|cause| cause.to_string())?;
    }
    dst.add_arc(id, c, [a, b], arc.counter_clockwise)
        .map_err(|cause| cause.to_string())?;
    ground_points(dst, target, &[(c, c_pos), (a, a_pos), (b, b_pos)], ids)?;
    Ok(id)
}

fn project_spline(
    src: &Sketch2D,
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    spline: &SketchSpline2D,
    ids: &mut RecipeReservations<'_>,
) -> Result<SketchEntityId, String> {
    let mut anchored = Vec::with_capacity(spline.points().len());
    let mut point_ids = Vec::with_capacity(spline.points().len());
    for &pid in spline.points() {
        let pos = src.point(pid).map_err(|cause| cause.to_string())?.position;
        let new_pid = ids
            .allocate_sketch_entity()
            .map_err(|cause| cause.to_string())?;
        dst.add_defining_point(new_pid, pos)
            .map_err(|cause| cause.to_string())?;
        point_ids.push(new_pid);
        anchored.push((new_pid, pos));
    }
    let id = ids
        .allocate_sketch_entity()
        .map_err(|cause| cause.to_string())?;
    let copy = SketchSpline2D::new(id, point_ids, spline.closed(), spline.kind())
        .map_err(|cause| cause.to_string())?;
    dst.add_spline(copy).map_err(|cause| cause.to_string())?;
    ground_points(dst, target, &anchored, ids)?;
    Ok(id)
}

fn allocate_ids<const N: usize>(
    ids: &mut RecipeReservations<'_>,
) -> Result<[SketchEntityId; N], String> {
    let mut out = [SketchEntityId(0); N];
    for slot in &mut out {
        *slot = ids
            .allocate_sketch_entity()
            .map_err(|cause| cause.to_string())?;
    }
    Ok(out)
}

fn ground_points(
    dst: &mut Sketch2D,
    target: DocumentSketchId,
    points: &[(SketchEntityId, [f64; 2])],
    ids: &mut RecipeReservations<'_>,
) -> Result<(), String> {
    let cid = ids
        .allocate_sketch_constraint(target)
        .map_err(|cause| cause.to_string())?;
    let anchors = points
        .iter()
        .map(|&(id, position)| SketchPoint2D { id, position })
        .collect();
    dst.add_constraint(cid, PlanarConstraint::Ground { points: anchors })
        .map_err(|cause| cause.to_string())?;
    Ok(())
}
