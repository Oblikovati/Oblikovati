// SPDX-License-Identifier: GPL-2.0-only
//! The lines that a primitive adds to its sketch, with the relations that keep its shape (#4432).

use super::DesktopRuntime;
use oblikovati_api::{
    types::*,
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, AddSketchEntityResult,
        METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_ENTITY,
    },
};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_workspace::DocumentFiles;

/// A line of the sketch and its first point.
pub(super) struct DrawnLine {
    id: u64,
    start: u64,
    pub(super) ends: [[f64; 2]; 2],
}

/// A circle of the sketch and its center.
pub(super) struct DrawnCircle {
    id: u64,
    center: u64,
    at: [f64; 2],
    radius: f64,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The oldest line of the sketch, such as the one from the center of a torus to its section.
    pub(super) fn drawn_line(&self, sketch: DocumentSketchId) -> Option<DrawnLine> {
        let part = self.workspace.active_document()?.as_part()?;
        let geometry = part.document().sketches().get(sketch).ok()?.geometry();
        let line = geometry.lines().first()?;
        let [start, end] = line.endpoints;
        let at = |id| geometry.point(id).ok().map(|point| point.position);
        Some(DrawnLine {
            id: line.id.0,
            start: start.0,
            ends: [at(start)?, at(end)?],
        })
    }

    pub(super) fn drawn_circle(&self, sketch: DocumentSketchId) -> Option<DrawnCircle> {
        let part = self.workspace.active_document()?.as_part()?;
        let geometry = part.document().sketches().get(sketch).ok()?.geometry();
        let circle = geometry.circles().first()?;
        Some(DrawnCircle {
            id: circle.id.0,
            center: circle.center.0,
            at: geometry.point(circle.center).ok()?.position,
            radius: circle.radius,
        })
    }
}

/// Draw the diameter that divides the circle into two half discs, and give its number.
pub(super) fn add_diameter<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sketch: i64,
    circle: DrawnCircle,
) -> Result<u64, String> {
    let ([x, y], radius) = (circle.at, circle.radius);
    let ends = [[x - radius, y], [x + radius, y]];
    let (line, points) = add_line(rt, sketch, ends, false)?;
    let on_circle = points.map(|point| (GEO_CONSTRAINT_POINT_ON_CIRCLE, [point, circle.id]));
    let through_center = (GEO_CONSTRAINT_POINT_ON_LINE, [circle.center, line]);
    for (kind, items) in on_circle.into_iter().chain([through_center]) {
        relate(rt, sketch, kind, items)?;
    }
    relate_one(rt, sketch, GEO_CONSTRAINT_HORIZONTAL, vec![line])?;
    Ok(line)
}

/// Draw the centerline through the center of the torus, and give its number.
pub(super) fn add_torus_axis<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sketch: i64,
    line: DrawnLine,
) -> Result<u64, String> {
    let [[x, y], [far_x, far_y]] = line.ends;
    let ends = [[x, y], [x + y - far_y, y + far_x - x]];
    let (axis, points) = add_line(rt, sketch, ends, true)?;
    if points[0] != line.start {
        relate(
            rt,
            sketch,
            GEO_CONSTRAINT_COINCIDENT,
            [points[0], line.start],
        )?;
    }
    relate(rt, sketch, GEO_CONSTRAINT_PERPENDICULAR, [axis, line.id])?;
    Ok(axis)
}

/// The number of a new line, and the numbers of its two points.
fn add_line<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sketch_index: i64,
    ends: [[f64; 2]; 2],
    centerline: bool,
) -> Result<(u64, [u64; 2]), String> {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(ends.map(|end| Some(end.to_vec())).to_vec()),
        centerline,
        ..Default::default()
    };
    let added: AddSketchEntityResult = rt.assembly_reply(METHOD_SKETCH_ADD_ENTITY, &args)?;
    let points = added.point_i_ds.unwrap_or_default();
    let points = <[u64; 2]>::try_from(points);
    let points = points.map_err(|got| format!("new line: expected two points, got {got:?}"))?;
    Ok((added.entity_id, points))
}

fn relate<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sketch: i64,
    kind: GeometricConstraintKind,
    items: [u64; 2],
) -> Result<(), String> {
    relate_one(rt, sketch, kind, items.to_vec())
}

fn relate_one<F: DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    sketch_index: i64,
    kind: GeometricConstraintKind,
    items: Vec<u64>,
) -> Result<(), String> {
    let args = AddConstraintArgs {
        sketch_index,
        kind: kind.0.into_owned(),
        entities: Some(items),
        ..Default::default()
    };
    rt.run_wire_change(METHOD_SKETCH_ADD_CONSTRAINT, &args)
}
