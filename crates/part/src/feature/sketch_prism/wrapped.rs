// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical normal extrusion inputs resolved from authored part state (#4187, #4189).
use super::{
    PrismBoolean, SketchPrismCause, SketchPrismDefinition, SketchPrismDirection, SketchPrismError,
    SketchPrismOutput, SketchPrismSelection,
};
use crate::{
    document_sketch::{PlacedSketch, SketchSolveDiagnostics, WrappedCylinderPlacement},
    history::DocumentSnapshot,
};

/// Material operation requested for a wrapped cylindrical normal extrusion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrappedCylinderExtrudeKind {
    /// Join an outward normal boss onto the cylindrical support body (#4187).
    Boss,
    /// Cut an inward normal pocket into the cylindrical support body (#4189).
    Pocket,
}

/// Current converged inputs for a wrapped cylindrical normal boss or pocket.
#[derive(Debug)]
pub struct ResolvedWrappedCylinderPrism<'a> {
    pub sketch: &'a PlacedSketch,
    pub verification: &'a SketchSolveDiagnostics,
    pub support: &'a WrappedCylinderPlacement,
    pub selection: &'a SketchPrismSelection,
    pub additional_outputs: &'a [SketchPrismOutput],
    pub depth: f64,
    pub kind: WrappedCylinderExtrudeKind,
}

impl SketchPrismDefinition {
    /// Resolve a wrapped cylindrical sketch extrusion without assuming a planar frame.
    /// Example: `let input = definition.resolve_wrapped_cylinder(&snapshot)?;`.
    pub fn resolve_wrapped_cylinder<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
    ) -> Result<ResolvedWrappedCylinderPrism<'a>, SketchPrismError> {
        let (sketch, verification) = snapshot
            .require_converged_wrapped_sketch(self.sketch)
            .map_err(|cause| self.decline(SketchPrismCause::Placement(cause)))?;
        let support = self.require_wrapped_support(&sketch)?;
        self.reject_unsupported_wrapped_options()?;
        Ok(ResolvedWrappedCylinderPrism {
            sketch,
            verification,
            support,
            selection: &self.selection,
            additional_outputs: &self.additional_outputs,
            depth: self.resolve_wrapped_depth(snapshot)?,
            kind: self.wrapped_cylinder_kind()?,
        })
    }

    fn require_wrapped_support<'a>(
        &self,
        sketch: &'a PlacedSketch,
    ) -> Result<&'a WrappedCylinderPlacement, SketchPrismError> {
        sketch.wrapped_cylinder().ok_or_else(|| {
            self.decline(SketchPrismCause::Definition(format!(
                "sketch {:?}: expected wrapped cylindrical placement",
                self.sketch
            )))
        })
    }

    fn reject_unsupported_wrapped_options(&self) -> Result<(), SketchPrismError> {
        let checks = [
            (
                self.taper.is_some() || self.second_taper.is_some(),
                "wrapped cylinder extrusion taper: taper is not supported on cylindrical normal extrusions",
            ),
            (
                self.extent.is_some(),
                "wrapped cylinder extrusion extent: only Distance extent is supported on wrapped cylindrical sketches",
            ),
            (
                self.flip_side_to_cut,
                "wrapped cylinder extrusion flip_side_to_cut: not supported on wrapped cylindrical sketches",
            ),
            (
                self.second_depth.is_some(),
                "wrapped cylinder extrusion second_depth: asymmetric depth is not supported on wrapped cylindrical sketches",
            ),
        ];
        for (unsupported, msg) in checks {
            if unsupported {
                return Err(self.decline(SketchPrismCause::Definition(msg.into())));
            }
        }
        Ok(())
    }

    fn wrapped_cylinder_kind(&self) -> Result<WrappedCylinderExtrudeKind, SketchPrismError> {
        let operation = self
            .boolean_target
            .as_ref()
            .map(|target| target.operation());
        match (self.direction, operation) {
            (SketchPrismDirection::Positive, None | Some(PrismBoolean::Join)) => {
                Ok(WrappedCylinderExtrudeKind::Boss)
            }
            (SketchPrismDirection::Negative, None | Some(PrismBoolean::Cut)) => {
                Ok(WrappedCylinderExtrudeKind::Pocket)
            }
            (direction, operation) => Err(self.decline(SketchPrismCause::Definition(format!(
                "wrapped cylinder extrusion direction {direction:?} operation {operation:?}: expected Positive/Join for outward boss or Negative (Flipped)/Cut for inward pocket"
            )))),
        }
    }

    fn resolve_wrapped_depth(&self, snapshot: &DocumentSnapshot) -> Result<f64, SketchPrismError> {
        let displacement = self.resolve_displacement(snapshot)?;
        if displacement[0] != 0.0 || displacement[1] != 0.0 {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "wrapped cylinder extrusion displacement {displacement:?}: expected purely normal depth"
            ))));
        }
        let depth = displacement[2];
        if !depth.is_finite() || depth <= 0.0 {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "wrapped cylinder extrusion depth {depth}: expected a finite positive distance"
            ))));
        }
        Ok(depth)
    }
}
