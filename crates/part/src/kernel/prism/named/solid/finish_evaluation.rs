// SPDX-License-Identifier: GPL-2.0-only
//! Non-destructive Finish evaluation, exact analytic area queries, and face color overrides (#3918).
use super::blend::finish::{compute_finish_area_mm2, finish_appearance_rgba};
use super::display_marks::inherit_display;
use super::*;
use crate::feature::finish::ResolvedFinish;
use std::collections::BTreeMap;

impl NamedSolid {
    /// Borrow per-face linear RGBA finish appearance overrides attached to this solid.
    /// Example: `solid.finish_face_colors()`.
    pub fn finish_face_colors(&self) -> Option<&BTreeMap<Vec<u8>, [f32; 4]>> {
        match self {
            Self::Prism(_) => None,
            Self::Derived(body) => {
                let colors = body.finish_face_colors();
                (!colors.is_empty()).then_some(colors)
            }
        }
    }

    /// Compute exact analytic finish area in `mm²` for `included \ excluded` faces on this solid.
    /// Example: `solid.finish_area_mm2(&history, document, &included, &excluded)?`.
    pub fn finish_area_mm2(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        included: &[Vec<u8>],
        excluded: &[Vec<u8>],
    ) -> Result<f64, String> {
        compute_finish_area_mm2(self, history, document, included, excluded)
    }
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_finish(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        input: ResolvedFinish,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let effective = self.validate_finish_input(feature, body, &input)?;
        let candidate = body
            .rigid_candidate(
                self.history,
                self.document,
                &[RigidMotion::Translation([0.0, 0.0, 0.0])],
            )
            .map_err(|message| finish_failure(feature, message))?;
        let mut named = candidate
            .name_topology(self.history, self.document, feature)
            .map_err(|message| finish_failure(feature, message))?;
        apply_finish_colors(&mut named, body, &effective, &input.appearance);
        self.verify_and_return(body, NamedSolid::Derived(Box::new(named)))
    }

    fn validate_finish_input<'a>(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        input: &'a ResolvedFinish,
    ) -> Result<Vec<&'a [u8]>, PartFeatureFailure<EvaluationFailure>> {
        let effective = input.effective_faces();
        if effective.is_empty() {
            let msg = "finish faces: expected at least one included face remaining after exclusion";
            return Err(finish_failure(feature, msg.into()));
        }
        self.verify_finish_faces_and_area(feature, body, input)?;
        Ok(effective)
    }

    fn verify_finish_faces_and_area(
        &self,
        f: FeatureId,
        body: &NamedSolid,
        input: &ResolvedFinish,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let (h, d) = (self.history, self.document);
        for k in &input.included_faces {
            body.native_face(h, d, k)
                .map_err(|c| finish_failure(f, format!("missing finish face: {c}")))?;
        }
        let area =
            compute_finish_area_mm2(body, h, d, &input.included_faces, &input.excluded_faces)
                .map_err(|c| finish_failure(f, c))?;
        require_positive_finish_area(f, area)
    }
}

fn require_positive_finish_area(
    f: FeatureId,
    area: f64,
) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
    if !area.is_finite() || area <= 0.0 {
        return Err(finish_failure(
            f,
            format!("finish area {area}: expected finite positive area"),
        ));
    }
    Ok(())
}

fn apply_finish_colors(
    named: &mut BlendNamedTopology,
    body: &NamedSolid,
    effective: &[&[u8]],
    appearance: &str,
) {
    inherit_display(named, body);
    let mut colors = body.finish_face_colors().cloned().unwrap_or_default();
    let rgba = finish_appearance_rgba(appearance);
    for key in effective {
        colors.insert(key.to_vec(), rgba);
    }
    named.set_finish_face_colors(colors);
}

fn finish_failure(feature: FeatureId, message: String) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Hole
            .refused(Kind::InvalidResult, Entity::Body, message)
            .for_feature(feature),
    )
}
