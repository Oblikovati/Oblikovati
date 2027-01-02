// SPDX-License-Identifier: GPL-2.0-only
use super::*;
impl EvaluationPhase {
    /// Build a failure from a profile-extrusion operation decline without an extra message.
    pub fn operation(
        self,
        entity: EvaluationEntity,
        cause: martensite_tkbo::profile_extrusion::OperationDecline,
    ) -> EvaluationFailure {
        self.operation_with_message(entity, String::new(), cause)
    }
    /// Build a failure from a profile-extrusion operation decline with a contextual message.
    pub fn operation_with_message(
        self,
        entity: EvaluationEntity,
        message: String,
        cause: martensite_tkbo::profile_extrusion::OperationDecline,
    ) -> EvaluationFailure {
        use martensite_tkbo::profile_extrusion::DeclineClass;
        let kind = match cause.class() {
            DeclineClass::InvalidInput => EvaluationFailureKind::InvalidInput,
            DeclineClass::Unsupported => EvaluationFailureKind::Unsupported,
            DeclineClass::InvalidGeometry => EvaluationFailureKind::InvalidGeometry,
            DeclineClass::Incomplete => EvaluationFailureKind::Incomplete,
            DeclineClass::OverBudget => EvaluationFailureKind::ToleranceExceeded,
            DeclineClass::Native => EvaluationFailureKind::Kernel,
        };
        let mut failure = self.refused(kind, entity, message);
        failure.0.cause = Some(EvaluationCause::Operation(cause));
        failure
    }
    /// Build a refused evaluation failure with an explicit kind, entity, and diagnostic message.
    pub fn refused(
        self,
        kind: EvaluationFailureKind,
        entity: EvaluationEntity,
        message: String,
    ) -> EvaluationFailure {
        EvaluationFailure(Box::new(FailureDetails {
            phase: self,
            kind,
            entity,
            feature: None,
            sketch: None,
            prefix: None,
            message,
            cause: None,
            defects: Vec::new(),
        }))
    }
    /// Build a kernel-level failure wrapping a native Martensite `Failure`.
    pub fn native(
        self,
        entity: EvaluationEntity,
        message: String,
        cause: Failure,
    ) -> EvaluationFailure {
        let mut failure = self.refused(EvaluationFailureKind::Kernel, entity, message);
        failure.0.cause = Some(EvaluationCause::Kernel(cause));
        failure
    }
    /// Build an invalid-input failure wrapping a `SketchError`.
    pub fn sketch(self, entity: EvaluationEntity, cause: SketchError) -> EvaluationFailure {
        let mut failure = self.refused(EvaluationFailureKind::InvalidInput, entity, String::new());
        failure.0.cause = Some(EvaluationCause::Sketch(cause));
        failure
    }
}
