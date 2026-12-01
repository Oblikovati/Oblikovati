// SPDX-License-Identifier: GPL-2.0-only
use super::super::solid_boolean::{BooleanFailure, BooleanTool};
use super::*;
use oblikovati_model::feature::sketch_prism::PrismBoolean;

impl BlendNamedTopology {
    pub(in crate::prism::named) fn cached_properties(
        &self,
    ) -> Option<&crate::ReleaseProbeProperties> {
        self.cached_properties.as_ref()
    }
    pub(in crate::prism::named) fn set_cached_properties(
        &mut self,
        properties: crate::ReleaseProbeProperties,
    ) {
        self.cached_properties = Some(properties);
    }
    pub(in crate::prism::named::blend) fn boolean_tools(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &str,
    ) -> Result<BlendCandidate, BooleanFailure> {
        self.boolean_tools_with_properties(history, document, tools, kind, operation)
            .map(|(candidate, _)| candidate)
    }

    pub(in crate::prism::named::blend) fn boolean_tools_with_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &str,
    ) -> Result<(BlendCandidate, crate::ReleaseProbeProperties), BooleanFailure> {
        let input = self.source_topology(history, document)?;
        super::super::solid_boolean::build_boolean_candidate_with_properties(
            BlendInputTopology {
                body: &input.body,
                source: input.entities,
                source_bodies: input.body_keys,
                body_parent: self.active_body.clone(),
                primary_body: self.primary_body.clone(),
                inherited_deleted: self.deleted.clone(),
                inherited_splits: self.splits.clone(),
                resolution: self.resolution,
            },
            history,
            document,
            tools,
            kind,
            operation,
            self.cached_properties(),
        )
    }
}
