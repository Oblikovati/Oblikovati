// SPDX-License-Identifier: GPL-2.0-only
pub(crate) use super::solid_boolean::{BooleanFailure, BooleanTool};
use super::*;
use crate::feature::sketch_prism::PrismBoolean;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPITransform;

struct BooleanRunContext<'a> {
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    tools: Vec<BooleanTool>,
    kind: PrismBoolean,
    operation: &'a str,
    allow_split: bool,
}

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
        let run = BooleanRunContext {
            history,
            document,
            tools,
            kind,
            operation: &operation,
            allow_split: matches!(kind, PrismBoolean::Cut | PrismBoolean::Intersect),
        };
        self.boolean_tools_with_properties(run)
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

    pub(in crate::kernel::prism::named) fn pattern_boolean_tools(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: Vec<BooleanTool>,
        kind: PrismBoolean,
    ) -> Result<BlendCandidate, String> {
        let operation = format!("extrude {kind}");
        let run = BooleanRunContext {
            history,
            document,
            tools,
            kind,
            operation: &operation,
            allow_split: true,
        };
        self.boolean_tools_with_properties(run)
            .map(|(candidate, _)| candidate)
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
        let run = BooleanRunContext {
            history,
            document,
            tools,
            kind,
            operation,
            allow_split: matches!(kind, PrismBoolean::Cut | PrismBoolean::Intersect),
        };
        self.boolean_tools_with_properties(run)
            .map(|(candidate, _)| candidate)
    }

    fn boolean_tools_with_properties(
        &self,
        run: BooleanRunContext<'_>,
    ) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
        match self {
            Self::Prism(body) => {
                let input = body.boolean_input_topology(run.history, run.document)?;
                run_boolean_tools_with_properties(input, (None, None), run)
            }
            Self::Derived(body) => {
                let mut source = body.source_topology(run.history, run.document)?;
                let input = body.boolean_input_topology(&mut source);
                let cached = (body.cached_properties(), body.cached_face_volumes());
                run_boolean_tools_with_properties(input, cached, run)
            }
        }
    }
}

type BooleanCaches<'a> = (
    Option<&'a crate::kernel::ReleaseProbeProperties>,
    Option<&'a incremental_check::FaceVolumeCache>,
);

fn run_boolean_tools_with_properties(
    input: BlendInputTopology<'_>,
    (cached_before, cached_face_volumes): BooleanCaches<'_>,
    run: BooleanRunContext<'_>,
) -> Result<(BlendCandidate, crate::kernel::ReleaseProbeProperties), BooleanFailure> {
    use super::solid_boolean::{BooleanCandidateSpec, build_boolean_candidate_with_properties};
    build_boolean_candidate_with_properties(BooleanCandidateSpec {
        input,
        history: run.history,
        document: run.document,
        tools: run.tools,
        kind: run.kind,
        operation: run.operation,
        cached_before,
        cached_face_volumes,
        allow_split: run.allow_split,
    })
}

impl NamedPrismSnapshot {
    fn boolean_input_topology(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BlendInputTopology<'_>, BooleanFailure> {
        let body = self.body_reference_key(history, document)?.to_vec();
        Ok(BlendInputTopology {
            body: &self.snapshot.shape,
            source: self.blend_sources(history, document)?,
            source_bodies: vec![body.clone()],
            body_parent: body.clone(),
            primary_body: body,
            inherited_deleted: Vec::new(),
            inherited_splits: Default::default(),
            resolution: self.certification.as_ref().map(|value| value.resolution),
        })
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
        let trsf = super::rigid_motion::compose(&[motion])?;
        let mut moved = BRepBuilderAPITransform::with_shape(&tool.shape, trsf, false, false)
            .map_err(|e| e.to_string())?;
        tool.shape = moved.shape().map_err(|e| e.to_string())?.clone();
        for (_, shape) in &mut tool.sources {
            *shape = moved.modified_shape(shape).map_err(|e| e.to_string())?;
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
