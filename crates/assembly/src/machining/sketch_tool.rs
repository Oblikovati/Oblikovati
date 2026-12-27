// SPDX-License-Identifier: GPL-2.0-only
//! The tool of an extrusion, a revolution, or a sweep of a sketch of the assembly (#4428). The
//! tool is a part with a copy of the sketch, thus the part features make the exact geometry.

use super::tool_part::{ToolBuild, evaluated};
use crate::{
    document::AssemblyDocument,
    document_ops::StoredAssemblyFeatureOp,
    positioning::vector::{dot, minus, plus},
    tolerances::{POSITION_ANGLE_TOL, POSITION_LENGTH_TOL},
};
use oblikovati_foundation::{
    Document, DocumentId, DocumentSketchId, DomainError, RecipeIdAllocator,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_part::PartDocument;
use oblikovati_sketch::{Sketch2D, Sketch3D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

type Failure = String;

/// The sketch of a feature, and the parameters that can drive it.
pub(super) struct SketchSource {
    plane: SketchPlane,
    geometry: Sketch2D,
    parameters: ParameterSheet,
}

impl SketchSource {
    /// `None` for a feature without a sketch.
    pub(super) fn of(
        doc: &AssemblyDocument,
        op: &StoredAssemblyFeatureOp,
    ) -> Result<Option<Self>, Failure> {
        let id = match op {
            StoredAssemblyFeatureOp::Extrude { sketch, .. }
            | StoredAssemblyFeatureOp::Revolve { sketch, .. }
            | StoredAssemblyFeatureOp::Sweep { sketch, .. } => *sketch,
            _ => return Ok(None),
        };
        let sketch = doc.sketches().get(id).map_err(text)?;
        let plane = sketch.plane(None);
        Ok(Some(Self {
            plane: plane.map_err(|cause| format!("sketch {:?}: {cause}", sketch.name()))?,
            geometry: sketch.geometry().clone(),
            parameters: doc.parameters().clone(),
        }))
    }

    pub(super) fn is_same(&self, other: &Self) -> bool {
        self.plane.same_recipe(other.plane)
            && self.geometry.same_recipe(&other.geometry)
            && self.parameters.same_evaluated_state(&other.parameters)
    }

    pub(super) fn tool(&self, op: &StoredAssemblyFeatureOp) -> ToolBuild {
        use StoredAssemblyFeatureOp as Op;
        match op {
            Op::Extrude {
                profile_index: p,
                distance: d,
                reversed: r,
                ..
            } => self.extruded(*p, *d, *r),
            Op::Sweep {
                profile_index: p,
                path,
                twist: t,
                ..
            } => self.swept(*p, path, *t),
            _ => self.revolve_tool(op),
        }
    }

    fn revolve_tool(&self, op: &StoredAssemblyFeatureOp) -> ToolBuild {
        match op {
            StoredAssemblyFeatureOp::Revolve {
                profile_index: p,
                origin: o,
                axis: a,
                angle,
                ..
            } => self.revolved(*p, (*o, *a), *angle),
            _ => Err("expected an extrusion, a revolution, or a sweep of a sketch".into()),
        }
    }

    fn extruded(&self, profile: i64, distance: f64, reversed: bool) -> ToolBuild {
        let direction = if reversed { "negative" } else { "positive" };
        let args = json!({
            "profileIndex": profile,
            "distance": cm(distance),
            "direction": direction,
        });
        let (part, sketch) = self.part(self.geometry.clone())?;
        let args = on_sketch(args, &part, sketch)?;
        evaluated(part, "extrude", args)
    }

    /// The axis of a part feature is a line of its sketch, thus the copy gets that line.
    fn revolved(&self, profile: i64, axis: ([f64; 3], [f64; 3]), angle: f64) -> ToolBuild {
        let ends = self.axis_ends(axis)?;
        let mut geometry = self.geometry.clone();
        let mut ids = free_ids(&geometry, &self.parameters);
        let line = add_axis(&mut geometry, &mut ids, ends)?;
        let (part, sketch) = self.part(geometry)?;
        let args = json!({
            "profileIndex": profile,
            "axisRef": format!("entity/{}", line.0),
            "angle": format!("{} deg", angle.to_degrees()),
        });
        let args = on_sketch(args, &part, sketch)?;
        evaluated(part, "revolve", args)
    }

    /// Two points of the axis in the frame of the sketch.
    fn axis_ends(&self, (origin, axis): ([f64; 3], [f64; 3])) -> Result<[[f64; 2]; 2], Failure> {
        let normal = self.plane.normal();
        let height = dot(minus(origin, self.plane.recipe().origin), normal);
        let slope = dot(axis, normal);
        if height.abs() > POSITION_LENGTH_TOL || slope.abs() > POSITION_ANGLE_TOL {
            return Err(format!(
                "axis from {origin:?} along {axis:?}: expected an axis in the plane of the sketch, \
                 got a distance of {height} cm and a slope of {slope}"
            ));
        }
        let start = self.plane.to_sketch(origin).map_err(text)?;
        let end = self.plane.to_sketch(plus(origin, axis)).map_err(text)?;
        Ok([start, end])
    }

    fn swept(&self, profile: i64, path: &[[f64; 3]], twist: f64) -> ToolBuild {
        let (mut part, sketch) = self.part(self.geometry.clone())?;
        let path = add_path(&mut part, path).map_err(text)?;
        let mut args = json!({
            "profileIndex": profile,
            "pathSketchIndex": part.sketches().path_index(path).map_err(text)?,
            "pathIndex": 0,
        });
        if twist != 0.0 {
            args["twist"] = json!(format!("{twist} deg"));
        }
        let args = on_sketch(args, &part, sketch)?;
        evaluated(part, "sweep", args)
    }

    fn part(&self, geometry: Sketch2D) -> Result<(PartDocument, DocumentSketchId), Failure> {
        let mut part = PartDocument::new(DocumentId::new(1).map_err(text)?, "Tool");
        let ids = free_ids(&geometry, &self.parameters);
        *part.base_mut().reservations_mut() = ids;
        let parameters = part.replace_parameters(self.parameters.clone());
        parameters.map_err(text)?;
        let sketch = part.add_sketch("Profile", self.plane, geometry);
        Ok((part, sketch.map_err(text)?))
    }
}

/// The path of a sweep as a spatial sketch with one line between each two points.
fn add_path(part: &mut PartDocument, path: &[[f64; 3]]) -> Result<DocumentSketchId, DomainError> {
    part.edit_spatial_sketches(|sketches, _, ids| {
        let id = DocumentSketchId(ids.allocate()?);
        let points = path
            .iter()
            .map(|at| Ok((SketchEntityId(ids.allocate()?), *at)));
        let points = points.collect::<Result<Vec<_>, DomainError>>()?;
        let mut lines = Vec::with_capacity(points.len());
        for pair in points.windows(2) {
            lines.push((SketchEntityId(ids.allocate()?), [pair[0].0, pair[1].0]));
        }
        let made = Sketch3D::from_point_line_coords(id, None, points, lines);
        let made = made.map_err(|cause| path_error(path, cause))?;
        let added = sketches.add_spatial(made);
        added.map_err(|cause| path_error(path, cause))?;
        Ok(id)
    })
}

fn path_error(path: &[[f64; 3]], cause: impl ToString) -> DomainError {
    DomainError::Validation {
        subject: format!("sweep path {path:?}"),
        expected: cause.to_string(),
    }
}

/// The request with the position of the sketch in the tool part, as the API needs it.
fn on_sketch(
    mut args: Value,
    part: &PartDocument,
    sketch: DocumentSketchId,
) -> Result<Value, Failure> {
    let index = part.sketches().wire_index(sketch).map_err(text)?;
    args["sketchIndex"] = json!(index);
    Ok(args)
}

fn cm(length: f64) -> String {
    format!("{length} cm")
}

/// The copy keeps the identities of the sketch and of the parameters; new ones come after them.
fn free_ids(geometry: &Sketch2D, parameters: &ParameterSheet) -> RecipeIdAllocator {
    let mut ids = RecipeIdAllocator::default();
    let used = geometry.entity_ids().iter().map(|id| id.0);
    for id in used.chain(parameters.ids().iter().copied()) {
        ids.reserve_through(id);
    }
    ids
}

/// A centerline is not a limit of a profile, thus the profiles keep their numbers.
fn add_axis(
    geometry: &mut Sketch2D,
    ids: &mut RecipeIdAllocator,
    ends: [[f64; 2]; 2],
) -> Result<SketchEntityId, Failure> {
    let mut points = [SketchEntityId(0); 2];
    for (point, at) in points.iter_mut().zip(ends) {
        *point = SketchEntityId(ids.allocate().map_err(text)?);
        geometry.add_point(*point, at).map_err(text)?;
    }
    let line = SketchEntityId(ids.allocate().map_err(text)?);
    geometry.add_line(line, points).map_err(text)?;
    let _ = geometry
        .set_curve_construction(&[line], true)
        .map_err(text)?;
    Ok(line)
}

fn text(cause: impl ToString) -> Failure {
    cause.to_string()
}
