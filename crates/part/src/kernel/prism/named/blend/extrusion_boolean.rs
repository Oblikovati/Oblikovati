// SPDX-License-Identifier: GPL-2.0-only
pub(crate) use super::solid_boolean::{BooleanFailure, BooleanTool};
use super::*;
use crate::feature::sketch_prism::PrismBoolean;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPITransform;

impl NamedSolid {
    pub(in crate::kernel::prism::named) fn extrusion_boolean_candidate_with_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tool: &NamedPrismSnapshot,
        kind: PrismBoolean,
    ) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), String> {
        let tools = vec![tool.boolean_tool(history, document)?];
        let operation = format!("extrude {kind}");
        match self {
            Self::Prism(body) => {
                body.boolean_tools_with_properties(history, document, tools, kind, &operation)
            }
            Self::Derived(body) => {
                body.boolean_tools_with_properties(history, document, tools, kind, &operation)
            }
        }
        .map_err(|failure| failure.to_string())
    }

    pub(in crate::kernel::prism::named) fn extrusion_boolean_tools(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
    ) -> Result<BlendCandidate, String> {
        self.boolean_tools(history, document, tools, kind, &format!("extrude {kind}"))
            .map_err(|failure| failure.to_string())
    }

    pub(crate) fn boolean_tools(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &str,
    ) -> Result<BlendCandidate, BooleanFailure> {
        match self {
            Self::Prism(body) => body.boolean_tools(history, document, tools, kind, operation),
            Self::Derived(body) => body.boolean_tools(history, document, tools, kind, operation),
        }
    }
}

impl NamedPrismSnapshot {
    fn boolean_tools(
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

    fn boolean_tools_with_properties(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
        operation: &str,
    ) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
        let body = self.body_reference_key(history, document)?.to_vec();
        super::solid_boolean::build_boolean_candidate_with_properties(
            super::solid_boolean::BooleanCandidateSpec {
                input: BlendInputTopology {
                    body: &self.snapshot.shape,
                    source: self.blend_sources(history, document)?,
                    source_bodies: vec![body.clone()],
                    body_parent: body.clone(),
                    primary_body: body,
                    inherited_deleted: Vec::new(),
                    inherited_splits: Default::default(),
                    resolution: self.certification.as_ref().map(|value| value.resolution),
                },
                history,
                document,
                tools,
                kind,
                operation,
                cached_before: None,
                cached_face_volumes: None,
            },
        )
    }
    pub(in crate::kernel::prism::named) fn boolean_tool(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BooleanTool, String> {
        let resolution = self
            .certification
            .as_ref()
            .ok_or("extrude Boolean: expected a certified tool prism")?
            .resolution;
        Ok(BooleanTool {
            shape: self.snapshot.shape.clone(),
            sources: self.blend_sources(history, document)?,
            resolution: Some(resolution),
        })
    }

    pub(in crate::kernel::prism::named) fn transformed_boolean_tool(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        motion: crate::kernel::RigidMotion,
        marker: &[u8],
    ) -> Result<BooleanTool, String> {
        let mut tool = self.boolean_tool(history, document)?;
        distinguish_pattern_tool(&mut tool.sources, document, marker)?;
        let mut moved = BRepBuilderAPITransform::with_shape(
            &tool.shape,
            super::rigid_motion::compose(&[motion])?,
            false,
            false,
        )
        .map_err(|error| error.to_string())?;
        tool.shape = moved.shape().map_err(|error| error.to_string())?.clone();
        for (_, shape) in &mut tool.sources {
            *shape = moved
                .modified_shape(shape)
                .map_err(|error| error.to_string())?;
        }
        Ok(tool)
    }
}

fn distinguish_pattern_tool(
    sources: &mut [(Vec<u8>, Shape)],
    document: DocumentGuid,
    marker: &[u8],
) -> Result<(), String> {
    use crate::identity::{DerivedReferenceName, ReferenceEnvelope};
    for (name, _) in sources {
        let envelope = ReferenceEnvelope::decode(name).map_err(|error| error.to_string())?;
        *name = DerivedReferenceName::new(
            document,
            envelope.context,
            envelope.kind,
            "pattern-tool",
            &[name.clone(), marker.to_vec()],
        )?
        .encode()?;
    }
    Ok(())
}
