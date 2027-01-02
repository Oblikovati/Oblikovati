// SPDX-License-Identifier: GPL-2.0-only
//! A point on a curve or a surface, at fixed parameters of this geometry (#4430).

use super::refused;
use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch},
    feature::{
        FeatureReadKey,
        surfacing_feature::{sketch2d_curves, spatial_sketch_curves},
        work_geometry::{WorkGeometryError, WorkGeometryEvaluation},
        work_plane::{WorkPlaneSurfaceReference, WorkPlaneTopologyRef},
    },
    kernel::curve_projection::source_edge,
    sketch::{SketchEntityId, SketchPlane},
    surfacing::NurbsCurve3D,
};
use martensite_tkbrep::topods::Shape;

/// A curve of a 2D or 3D sketch.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCurveRef {
    pub sketch: DocumentSketchId,
    pub curve: SketchEntityId,
}

type NamedCurves = Vec<(SketchEntityId, NurbsCurve3D)>;

/// The curves of a sketch in the order of the API. Only a 2D sketch needs its `plane`.
fn curves_of(
    sketches: &DocumentSketches,
    sketch: DocumentSketchId,
    plane: impl Fn(&PlacedSketch) -> Result<SketchPlane, String>,
) -> Result<NamedCurves, String> {
    match sketches.get(sketch) {
        Ok(placed) => sketch2d_curves(placed.geometry(), plane(placed)?),
        Err(cause) => {
            let spatial = sketches.spatial(sketch);
            spatial_sketch_curves(spatial.ok_or_else(|| cause.to_string())?)
        }
    }
}

impl SketchCurveRef {
    /// The curve at the position `number` in the list of the curves of a sketch.
    ///
    /// Example: `let reference = SketchCurveRef::numbered(&sketches, sketch, 0)?;`
    pub(crate) fn numbered(
        sketches: &DocumentSketches,
        sketch: DocumentSketchId,
        number: u64,
    ) -> Result<Self, String> {
        let curves = curves_of(sketches, sketch, |_| Ok(SketchPlane::xy()))?;
        let found = usize::try_from(number)
            .ok()
            .and_then(|number| curves.get(number));
        let (curve, _) = found.ok_or_else(|| {
            format!(
                "curve {number} of sketch {sketch:?}: expected one of {}",
                curves.len()
            )
        })?;
        Ok(Self {
            sketch,
            curve: *curve,
        })
    }

    /// The position of the curve in the list of the curves of its sketch; None for a deleted curve.
    ///
    /// Example: `let number = reference.number(&sketches);`
    pub(crate) fn number(&self, sketches: &DocumentSketches) -> Option<usize> {
        let curves = curves_of(sketches, self.sketch, |_| Ok(SketchPlane::xy())).ok()?;
        curves.iter().position(|(id, _)| *id == self.curve)
    }

    /// The exact shape of the curve.
    ///
    /// Example: `let edge = reference.edge(&sketches, &datums)?;`
    pub(crate) fn edge(
        &self,
        sketches: &DocumentSketches,
        datums: &WorkGeometryEvaluation,
    ) -> Result<Shape, String> {
        let curves = curves_of(sketches, self.sketch, |placed| {
            let plane = placed.plane_with_axes(Some(datums), datums);
            plane.map_err(|cause| cause.to_string())
        })?;
        let found = curves.iter().find(|(id, _)| *id == self.curve);
        let (_, curve) = found.ok_or_else(|| {
            format!(
                "sketch {:?}: expected the curve {:?}",
                self.sketch, self.curve
            )
        })?;
        source_edge(curve)
    }
}

/// The geometry that an attached point follows, and the parameters of the point on it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PointAttachment {
    Edge {
        edge: WorkPlaneTopologyRef,
        param: f64,
    },
    SketchCurve {
        curve: SketchCurveRef,
        param: f64,
    },
    Surface {
        surface: WorkPlaneSurfaceReference,
        uv: [f64; 2],
    },
}

impl PointAttachment {
    /// Example: `attachment.validate()?` before the point goes in a part.
    pub(super) fn validate(&self) -> Result<(), WorkGeometryError> {
        let parameters = self.parameters();
        if parameters.iter().all(|value| value.is_finite()) {
            return Ok(());
        }
        Err(refused(format!(
            "parameters {parameters:?} of an attached point: expected finite numbers"
        )))
    }

    /// One parameter on a curve, and two on a surface.
    ///
    /// Example: `assert_eq!(attachment.parameters(), [0.5]);`
    pub(crate) fn parameters(&self) -> &[f64] {
        match self {
            Self::Edge { param, .. } | Self::SketchCurve { param, .. } => {
                std::slice::from_ref(param)
            }
            Self::Surface { uv, .. } => uv,
        }
    }

    pub(super) fn read_key(&self) -> FeatureReadKey {
        match self {
            Self::Edge { edge, .. } => FeatureReadKey::Feature(edge.source()),
            Self::SketchCurve { curve, .. } => FeatureReadKey::Sketch(curve.sketch.0),
            Self::Surface { surface, .. } => surface.read_key(),
        }
    }
}

#[cfg(test)]
#[path = "attachment_tests.rs"]
mod tests;
