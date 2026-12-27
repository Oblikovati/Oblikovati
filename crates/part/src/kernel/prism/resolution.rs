// SPDX-License-Identifier: GPL-2.0-only
//! Application-owned modelling and display bounds for a profile extrusion.
use martensite_tkbo::profile_extrusion::{DisplayTolerance, Resolution, ToleranceCap};

/// Explicit version-one limits; distances use the document's working length unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrismResolution {
    pub version: u32,
    pub weld: f64,
    pub sew: f64,
    pub angular: f64,
    pub display_chordal: f64,
    pub display_angular: f64,
    pub maximum_tolerance: f64,
}
impl PrismResolution {
    /// Validate explicit bounds; example: `resolution.validate()?` before evaluation.
    pub fn validate(self) -> Result<Self, String> {
        if self.version != 1 {
            return Err(format!(
                "prism resolution version {}: expected 1",
                self.version
            ));
        }
        self.kernel().admit().map_err(|(field, value)| {
            format!("prism resolution {field}={value}: expected a finite positive value")
        })?;
        Ok(self)
    }
    pub(crate) fn kernel(self) -> Resolution {
        Resolution::new(
            self.weld,
            self.sew,
            self.angular,
            DisplayTolerance {
                chordal: self.display_chordal,
                angular: self.display_angular,
            },
            ToleranceCap::Refuse(self.maximum_tolerance),
        )
    }
}

/// Choose explicit bounds or scale a reference set to the current profile extent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrismResolutionPolicy {
    Fixed(PrismResolution),
    ModelRelative {
        reference: PrismResolution,
        reference_size: f64,
        minimum_size: f64,
    },
}
impl PrismResolutionPolicy {
    /// Check a policy before configuration; example: `policy.validate()?`.
    pub fn validate(self) -> Result<Self, String> {
        match self {
            Self::Fixed(reference) => {
                reference.validate()?;
            }
            Self::ModelRelative {
                reference,
                reference_size,
                minimum_size,
            } => {
                reference.validate()?;
                if !is_pos_finite(reference_size) || !is_pos_finite(minimum_size) {
                    return Err(format!(
                        "relative prism sizes reference={reference_size}, minimum={minimum_size}: expected finite positive lengths"
                    ));
                }
            }
        }
        Ok(self)
    }
    pub(crate) fn for_sketch(
        self,
        sketch: &crate::history::ResolvedDocumentSketch<'_>,
    ) -> Result<PrismResolution, crate::kernel::EvaluationFailure> {
        let sketch_id = sketch.sketch.id();
        let policy = self
            .validate()
            .map_err(|c| resolution_input_err(sketch_id, c))?;
        match policy {
            Self::Fixed(resolution) => Ok(resolution),
            Self::ModelRelative { .. } => {
                let extent =
                    crate::kernel::sketch_prism::profile_extent::resolved_profile_extent(sketch)?;
                policy
                    .for_size(extent.diagonal)
                    .map_err(|c| resolution_input_err(sketch_id, c))
            }
        }
    }
    /// Resolve a policy for a measured positive profile diagonal.
    /// Example: `policy.for_size(2.0)?` for a two-unit profile.
    pub fn for_size(self, size: f64) -> Result<PrismResolution, String> {
        if !is_pos_finite(size) {
            return Err(format!(
                "profile diagonal {size}: expected a finite positive length"
            ));
        }
        match self.validate()? {
            Self::Fixed(reference) => Ok(reference),
            Self::ModelRelative {
                reference,
                reference_size,
                minimum_size,
            } => scale_resolution(reference, size.max(minimum_size) / reference_size),
        }
    }
}

fn scale_resolution(reference: PrismResolution, factor: f64) -> Result<PrismResolution, String> {
    PrismResolution {
        weld: reference.weld * factor,
        sew: reference.sew * factor,
        maximum_tolerance: reference.maximum_tolerance * factor,
        ..reference
    }
    .validate()
}

fn is_pos_finite(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

fn resolution_input_err(
    sketch_id: crate::document_sketch::DocumentSketchId,
    cause: String,
) -> crate::kernel::EvaluationFailure {
    crate::kernel::EvaluationPhase::Input
        .refused(
            crate::kernel::EvaluationFailureKind::InvalidInput,
            crate::kernel::EvaluationEntity::Body,
            cause,
        )
        .with_sketch_identity(sketch_id)
}

#[cfg(test)]
#[path = "resolution_tests.rs"]
mod tests;
