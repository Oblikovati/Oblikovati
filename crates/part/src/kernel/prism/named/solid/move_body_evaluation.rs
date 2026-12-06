// SPDX-License-Identifier: GPL-2.0-only
//! Replay a named rigid body replacement (#4097).
use super::eval_helpers::kernel_refusal;
use super::*;
use crate::feature::move_body::ResolvedBodyMotion;
impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_move_body(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        motions: &[ResolvedBodyMotion],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let operations: Vec<_> = motions.iter().map(to_rigid_motion).collect();
        let candidate = body
            .rigid_candidate(self.history, self.document, &operations)
            .map_err(|message| kernel_refusal(Phase::MoveBody, feature, message))?;
        self.finalize_candidate_with_ref_error(feature, body, candidate)
    }
}

pub(super) fn to_rigid_motion(motion: &ResolvedBodyMotion) -> crate::kernel::RigidMotion {
    match motion {
        ResolvedBodyMotion::Translation(vector) => crate::kernel::RigidMotion::Translation(*vector),
        ResolvedBodyMotion::Reflection { origin, normal } => {
            crate::kernel::RigidMotion::Reflection {
                origin: *origin,
                normal: *normal,
            }
        }
        ResolvedBodyMotion::Rotation {
            origin,
            direction,
            radians,
        } => crate::kernel::RigidMotion::Rotation {
            origin: *origin,
            direction: *direction,
            radians: *radians,
        },
    }
}
