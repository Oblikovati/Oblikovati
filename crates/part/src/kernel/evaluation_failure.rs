// SPDX-License-Identifier: GPL-2.0-only
//! Structured evaluation failures stay intact until a text-only caller renders them.
use super::prism_types::PrismFaceRole;
use martensite_tkernel::standard::Failure;
use oblikovati_foundation::{DatumFeatureId as FeatureId, Defect};
use oblikovati_sketch::{DocumentSketchId, SketchError};
use std::{error::Error, fmt};

/// The operation stage that refused or failed an evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationPhase {
    Input,
    Placement,
    Profile,
    Prism,
    Sweep,
    Loft,
    Fillet,
    Chamfer,
    Hole,
    Shell,
    MoveBody,
    Validation,
    History,
    Copy,
    Measurement,
    Naming,
}
/// A failure class independent of its displayed text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationFailureKind {
    InvalidInput,
    Kernel,
    InvalidGeometry,
    IncompleteHistory,
    InvalidResult,
    InvalidReference,
    Unsupported,
    Incomplete,
    ToleranceExceeded,
    UnchangedCut,
}
/// Authored identity or semantic result role; indices are diagnostic, never persistent names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvaluationEntity {
    Body,
    Loop(usize),
    Edges(Vec<u64>),
    Edge(u64),
    Face(PrismFaceRole),
    FaceIndex(usize),
    SketchEntity(u64),
}
#[derive(Clone, Debug, PartialEq)]
enum EvaluationCause {
    Kernel(Failure),
    Sketch(SketchError),
    Operation(martensite_tkbo::profile_extrusion::OperationDecline),
}
#[derive(Clone, PartialEq)]
struct FailureDetails {
    phase: EvaluationPhase,
    kind: EvaluationFailureKind,
    entity: EvaluationEntity,
    feature: Option<FeatureId>,
    sketch: Option<DocumentSketchId>,
    prefix: Option<String>,
    message: String,
    cause: Option<EvaluationCause>,
    defects: Vec<Defect>,
}
/// One owned typed cause with stage and source context, retained by feature health and scene state.
#[derive(Clone, PartialEq)]
pub struct EvaluationFailure(Box<FailureDetails>);
mod construct;
impl EvaluationFailure {
    /// Inspect the failed stage; example: `failure.phase() == EvaluationPhase::Validation`.
    pub fn phase(&self) -> EvaluationPhase {
        self.0.phase
    }
    /// Inspect the failure class without parsing text; example: `failure.kind() == EvaluationFailureKind::Kernel`.
    pub fn kind(&self) -> EvaluationFailureKind {
        self.0.kind
    }
    /// Inspect the affected source or result role; example: `matches!(failure.entity(), EvaluationEntity::Edge(7))`.
    pub fn entity(&self) -> &EvaluationEntity {
        &self.0.entity
    }
    /// Read the replay feature, when attached; example: `failure.feature() == Some(FeatureId(3))`.
    pub fn feature(&self) -> Option<FeatureId> {
        self.0.feature
    }
    /// Read the source sketch, when attached; example: `failure.sketch() == Some(DocumentSketchId(2))`.
    pub fn sketch(&self) -> Option<DocumentSketchId> {
        self.0.sketch
    }
    /// The entities that stopped the operation, such as the edges of a blend. The view marks them.
    /// Example: `failure.defects().is_empty()` when the operation names none.
    pub fn defects(&self) -> &[Defect] {
        &self.0.defects
    }
    /// Attach the entities that stopped the operation; example: `failure.with_defects(defects)`.
    pub fn with_defects(mut self, defects: Vec<Defect>) -> Self {
        self.0.defects = defects;
        self
    }
    /// Attach the replay feature identifier that produced this failure.
    pub fn for_feature(mut self, feature: FeatureId) -> Self {
        self.0.feature = Some(feature);
        self
    }
    /// Attach the source sketch identifier associated with this failure.
    pub fn with_sketch_identity(mut self, sketch: DocumentSketchId) -> Self {
        self.0.sketch = Some(sketch);
        self
    }
    /// Attach the source sketch identifier and display prefix for this failure.
    pub fn for_sketch(mut self, sketch: DocumentSketchId, prefix: String) -> Self {
        self.0.sketch = Some(sketch);
        self.0.prefix = Some(prefix);
        self
    }
}
impl fmt::Display for EvaluationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(prefix) = &self.0.prefix {
            write!(f, "{prefix}: ")?;
        }
        f.write_str(&self.0.message)?;
        if let Some(cause) = self.source() {
            if !self.0.message.is_empty() {
                f.write_str(": ")?;
            }
            write!(f, "{cause}")?;
        }
        Ok(())
    }
}
impl fmt::Debug for EvaluationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Stored-body declines already expose String debug output. Keep those messages stable;
        // consumers inspect structured fields and Error::source instead of parsing Debug.
        fmt::Debug::fmt(&self.to_string(), f)
    }
}
impl Error for EvaluationFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.0.cause {
            Some(EvaluationCause::Kernel(cause)) => Some(cause),
            Some(EvaluationCause::Sketch(cause)) => Some(cause),
            Some(EvaluationCause::Operation(cause)) => Some(cause),
            None => None,
        }
    }
}
#[cfg(test)]
#[path = "evaluation_failure_tests.rs"]
mod tests;
