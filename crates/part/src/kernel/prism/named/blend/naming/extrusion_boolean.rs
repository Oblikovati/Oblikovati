// SPDX-License-Identifier: GPL-2.0-only
use super::super::solid_boolean::{BooleanFailure, BooleanTool};
use super::*;
use crate::feature::sketch_prism::PrismBoolean;

impl BlendNamedTopology {
    pub(crate) fn thread_overlay_triangles(&self) -> &[crate::kernel::DisplayTriangle] {
        &self.thread_overlays
    }
    pub(crate) fn set_thread_overlays(&mut self, overlays: Vec<crate::kernel::DisplayTriangle>) {
        std::sync::Arc::make_mut(&mut self.data).thread_overlays = overlays;
    }
    pub(crate) fn mark_overlay_triangles(&self) -> &[crate::kernel::DisplayTriangle] {
        &self.mark_overlays
    }
    pub(crate) fn set_mark_overlays(&mut self, overlays: Vec<crate::kernel::DisplayTriangle>) {
        std::sync::Arc::make_mut(&mut self.data).mark_overlays = overlays;
    }
    pub(crate) fn finish_face_colors(&self) -> &BTreeMap<Vec<u8>, [f32; 4]> {
        &self.finish_face_colors
    }
    pub(crate) fn set_finish_face_colors(&mut self, colors: BTreeMap<Vec<u8>, [f32; 4]>) {
        std::sync::Arc::make_mut(&mut self.data).finish_face_colors = colors;
    }
    pub(in crate::kernel::prism::named) fn cached_properties(
        &self,
    ) -> Option<&crate::kernel::ReleaseProbeProperties> {
        self.cached_properties.as_ref()
    }
    pub(in crate::kernel::prism::named) fn set_cached_properties(
        &mut self,
        properties: crate::kernel::ReleaseProbeProperties,
    ) {
        std::sync::Arc::make_mut(&mut self.data).cached_properties = Some(properties);
    }
    pub(in crate::kernel::prism::named::blend) fn boolean_tools(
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

    pub(in crate::kernel::prism::named::blend) fn boolean_tools_with_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &str,
    ) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
        let input = self.source_topology(history, document)?;
        super::super::solid_boolean::build_boolean_candidate_with_properties(
            super::super::solid_boolean::BooleanCandidateSpec {
                input: BlendInputTopology {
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
                cached_before: self.cached_properties(),
                cached_face_volumes: self.cached_face_volumes.as_deref(),
            },
        )
    }
}
