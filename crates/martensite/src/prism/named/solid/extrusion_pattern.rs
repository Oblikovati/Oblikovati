// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::prism::named::blend::extrusion_boolean::{BooleanFailure, BooleanTool};
use oblikovati_model::{
    feature::{
        extrusion_pattern::{ExtrusionPatternOccurrence, PatternPrismSource},
        move_body::ResolvedBodyMotion,
        sketch_prism::PrismBoolean,
    },
    history::ResolvedDocumentSketch,
    identity::SemanticReferenceName,
};

impl CertifiedNamedSolidEvaluator<'_> {
    pub(super) fn evaluate_named_extrusion_pattern(
        &mut self,
        feature: FeatureId,
        body: &NamedSolid,
        sources: &[PatternPrismSource<'_>],
        occurrences: &[ExtrusionPatternOccurrence],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if occurrences.is_empty() {
            return Ok(body.clone());
        }
        let body_parent = body
            .body_reference_key(self.history, self.document)
            .map_err(PartFeatureFailure::BodyReference)?
            .to_vec();
        let failure = |cause| pattern_failure(feature, cause);
        let prism = self
            .prism
            .as_mut()
            .ok_or_else(|| failure("expected certified prism replay".into()))?;
        let seeds = sources
            .iter()
            .map(|source| {
                let seed = &source.prism;
                prism
                    .evaluate_prism(
                        source.source,
                        ResolvedSketchPrism {
                            sketch: ResolvedDocumentSketch { ..seed.sketch },
                            sweep_start: seed.sweep_start,
                            selection: seed.selection,
                            additional_outputs: seed.additional_outputs,
                            displacement: seed.displacement,
                            taper_radians: seed.taper_radians,
                            symmetric: seed.symmetric,
                            flip_side_to_cut: false,
                        },
                    )
                    .map_err(|cause| PartFeatureFailure::Kernel(cause.for_feature(feature)))
            })
            .collect::<Result<Vec<_>, _>>()?;

        let allow_unchanged_cut = occurrences
            .iter()
            .all(|occurrence| matches!(occurrence.motion, ResolvedBodyMotion::Reflection { .. }));
        let mut current = body.clone();
        let mut tools = Vec::new();
        let mut operation = sources
            .first()
            .ok_or_else(|| failure("expected a source extrusion".into()))?
            .operation;
        for occurrence in occurrences {
            for (source, seed) in sources.iter().zip(&seeds) {
                if source.operation != operation {
                    current = self.apply_pattern_tools_with_mode(
                        feature,
                        &current,
                        std::mem::take(&mut tools),
                        operation,
                        &body_parent,
                        allow_unchanged_cut,
                    )?;
                    operation = source.operation;
                }
                let marker = occurrence_name(self.document, feature, source.source, *occurrence)
                    .map_err(failure)?;
                let tool = seed
                    .transformed_boolean_tool(
                        self.history,
                        self.document,
                        super::move_body_evaluation::to_rigid_motion(&occurrence.motion),
                        &marker,
                    )
                    .map_err(|cause| {
                        failure(format!(
                            "source {:?}, cell {:?}: {cause}",
                            source.source, occurrence.offset
                        ))
                    })?;
                tools.push(tool);
            }
        }
        current = self.apply_pattern_tools_with_mode(
            feature,
            &current,
            tools,
            operation,
            &body_parent,
            allow_unchanged_cut,
        )?;
        self.verify_result_lineage(body, &current)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(current)
    }

    pub(super) fn apply_pattern_tools(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        self.apply_pattern_tools_with_mode(feature, body, tools, operation, body_parent, false)
    }

    fn apply_pattern_tools_with_mode(
        &self,
        feature: FeatureId,
        body: &NamedSolid,
        tools: Vec<BooleanTool>,
        operation: PrismBoolean,
        body_parent: &[u8],
        allow_unchanged_cut: bool,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        if tools.is_empty() {
            return Ok(body.clone());
        }
        let size = tools.len();
        let failure =
            |cause| pattern_failure(feature, format!("{size} {operation} tools: {cause}"));
        if operation == PrismBoolean::Cut && allow_unchanged_cut {
            let label = format!("extrude {operation}");
            let mut current = body.clone();
            for tool in tools {
                match current.boolean_tools(
                    self.history,
                    self.document,
                    vec![tool],
                    operation,
                    &label,
                ) {
                    Ok(candidate) => {
                        let named = candidate
                            .with_body_parent(body_parent)
                            .name_topology(self.history, self.document, feature)
                            .map_err(failure)?;
                        let next = NamedSolid::Derived(Box::new(named));
                        self.verify_result_lineage(&current, &next)
                            .map_err(PartFeatureFailure::BodyReference)?;
                        current = next;
                    }
                    Err(BooleanFailure::UnchangedCut { .. }) => {}
                    Err(BooleanFailure::Refused(cause)) => return Err(failure(cause)),
                }
            }
            return Ok(current);
        }
        let result = body
            .extrusion_boolean_tools(self.history, self.document, tools, operation)
            .map_err(failure)?
            .with_body_parent(body_parent)
            .name_topology(self.history, self.document, feature)
            .map_err(failure)?;
        let result = NamedSolid::Derived(Box::new(result));
        self.verify_result_lineage(body, &result)
            .map_err(PartFeatureFailure::BodyReference)?;
        Ok(result)
    }
}

pub(super) fn pattern_failure(
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(
                Kind::InvalidResult,
                Entity::Body,
                format!("extrusion pattern: {cause}"),
            )
            .for_feature(feature),
    )
}

pub(super) fn occurrence_name(
    document: DocumentGuid,
    feature: FeatureId,
    source: FeatureId,
    occurrence: ExtrusionPatternOccurrence,
) -> Result<Vec<u8>, String> {
    let [column, row] = occurrence
        .offset
        .map(|offset| (offset + i64::from(u32::MAX) + 1) as u64);
    SemanticReferenceName::new(
        document,
        feature.0,
        4,
        match occurrence.motion {
            ResolvedBodyMotion::Translation(_) => "rectangular-pattern",
            ResolvedBodyMotion::Rotation { .. } => "circular-pattern",
            ResolvedBodyMotion::Reflection { .. } => "mirror",
        },
        "occurrence",
        &[source.0, column, row],
    )?
    .encode()
}
