// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Modify Bend Part B-rep evaluation (#3918).
#[path = "bend_part_geom.rs"]
mod geom;

use crate::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationEntity, EvaluationFailure,
    EvaluationFailureKind, EvaluationPhase, NamedSolid,
};
use oblikovati_model::feature::{FeatureId, bend_part::ResolvedBendPart, part::PartFeatureFailure};

impl CertifiedNamedSolidEvaluator<'_> {
    /// Evaluate a Bend Part feature by splitting the solid at the bend plane, constructing
    /// an exact revolved cylindrical bend elbow, rotating the moving flange, and fusing.
    pub(crate) fn evaluate_named_bend_part(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedBendPart,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind: EvaluationFailureKind, message: String| {
            PartFeatureFailure::Kernel(
                EvaluationPhase::Prism
                    .refused(kind, EvaluationEntity::Body, message)
                    .for_feature(feature),
            )
        };
        let primary_body = body
            .body_reference_key(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?
            .to_vec();
        let deleted = collect_prior_non_body_keys(body, self.history, self.document, &primary_body)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let source_shape = body
            .native_shape(self.history, self.document)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let bent_shape = geom::build_bent_solid(source_shape, &input)
            .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology = BlendNamedTopology::from_tagged_preserving_body(
            self.history,
            self.document,
            feature,
            "bend-part",
            primary_body,
            deleted,
            bent_shape,
            None,
        )
        .map_err(|msg| failure(EvaluationFailureKind::InvalidReference, msg))?;
        let result = NamedSolid::Derived(Box::new(topology));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}

fn collect_prior_non_body_keys(
    body: &NamedSolid,
    history: &oblikovati_model::history::DocumentEditHistory,
    document: oblikovati_model::identity::DocumentGuid,
    primary_body: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let mut keys = body.reference_keys(history, document)?;
    keys.extend(body.subentity_reference_keys(history, document)?);
    if let NamedSolid::Derived(derived) = body {
        keys.extend(derived.live_keys().iter().cloned());
        keys.extend(derived.deleted_keys().iter().cloned());
    }
    keys.retain(|k| k.as_slice() != primary_body);
    keys.sort();
    keys.dedup();
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::geom::build_bent_solid;
    use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
    use oblikovati_model::feature::bend_part::{BendDirection, BendSide, ResolvedBendPart};
    use std::f64::consts::FRAC_PI_2;

    fn block_40x30x20_cm() -> martensite_tkbrep::topods::Shape {
        BRepPrimAPIMakeBox::from_sizes(4.0, 3.0, 2.0)
            .unwrap()
            .solid()
            .unwrap()
            .into()
    }

    fn base_bend(side: BendSide, direction: BendDirection) -> ResolvedBendPart {
        ResolvedBendPart {
            line_start: [2.0, -0.5, 2.0],
            line_end: [2.0, 3.5, 2.0],
            plane_normal: [0.0, 0.0, 1.0],
            radius_cm: 1.0,
            angle_rad: FRAC_PI_2,
            side,
            direction,
            bend_minimum: true,
        }
    }

    #[test]
    fn bend_part_builds_distinct_certified_solids_for_side_and_direction() {
        let block = block_40x30x20_cm();
        let before = crate::checked_shape::analytic_properties(&block, "block").unwrap();
        let mut centroids = Vec::new();
        for (side, direction) in [
            (BendSide::First, BendDirection::Up),
            (BendSide::Second, BendDirection::Up),
            (BendSide::Second, BendDirection::Down),
            (BendSide::Both, BendDirection::Up),
        ] {
            let bent = build_bent_solid(&block, &base_bend(side, direction)).unwrap();
            let props = crate::checked_shape::analytic_properties(&bent, "bent").unwrap();
            assert!(props.volume > before.volume, "elbow adds positive volume");
            assert!(
                (props.centroid[0] - before.centroid[0]).abs() > 1e-2
                    || (props.centroid[2] - before.centroid[2]).abs() > 1e-2,
                "bend must change geometry for ({side:?}, {direction:?})"
            );
            centroids.push(props.centroid);
        }
        // Verify Side 1 Up, Side 2 Up, and Side 2 Down all yield distinct centroids.
        for i in 0..centroids.len() {
            for j in (i + 1)..centroids.len() {
                let d2 = (0..3)
                    .map(|k| (centroids[i][k] - centroids[j][k]).powi(2))
                    .sum::<f64>();
                assert!(
                    d2 > 1e-2,
                    "distinct bend options must produce distinct geometry: {:?} vs {:?}",
                    centroids[i],
                    centroids[j]
                );
            }
        }
    }
}
