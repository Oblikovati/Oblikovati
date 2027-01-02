// SPDX-License-Identifier: GPL-2.0-only
//! Solid-body Boolean combination with isolated tool copies and exact lineage (#3918).
use super::extrusion_boolean::{BooleanFailure, BooleanTool};
use super::*;
use crate::feature::combine::CombineOperation;
use crate::identity::DerivedReferenceName;

/// The role of an entity of the combined body that comes from a tool that stays in the part.
const KEPT_TOOL_ROLE: &str = "kept-tool";

impl NamedSolid {
    /// Combine this body with `tools`. `kept_by` is the combine feature when the tools stay in
    /// the part. Example: `base.combine_candidate(history, document, &[&tool], None, Join)?`.
    pub(in crate::kernel::prism::named) fn combine_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        tools: &[&NamedSolid],
        kept_by: Option<FeatureId>,
        operation: CombineOperation,
    ) -> Result<BlendCandidate, BooleanFailure> {
        let boolean_tools = collect_combine_tools(history, document, tools, kept_by)?;
        let label = format!("combine {operation}");
        self.boolean_tools(
            history,
            document,
            boolean_tools,
            operation.prism_boolean(),
            &label,
        )
    }
}

fn collect_combine_tools(
    history: &DocumentEditHistory,
    document: DocumentGuid,
    tools: &[&NamedSolid],
    kept_by: Option<FeatureId>,
) -> Result<Vec<BooleanTool>, BooleanFailure> {
    if tools.is_empty() {
        return Err(BooleanFailure::Refused(
            "combine tools []: expected at least one solid tool body".into(),
        ));
    }
    tools
        .iter()
        .map(|t| prepare_combine_tool(t, history, document, kept_by))
        .collect()
}

fn prepare_combine_tool(
    tool: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    kept_by: Option<FeatureId>,
) -> Result<BooleanTool, BooleanFailure> {
    let mut boolean_tool = tool.combine_boolean_tool(history, document)?;
    if let Some(feature) = kept_by {
        rename_kept_tool(&mut boolean_tool.sources, document, feature)?;
    }
    Ok(boolean_tool)
}

impl NamedSolid {
    pub(in crate::kernel::prism::named) fn combine_boolean_tool(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BooleanTool, String> {
        let raw = match self {
            Self::Prism(body) => body.combine_boolean_tool(history, document)?,
            Self::Derived(body) => body.sweep_boolean_tool(history, document)?,
        };
        clone_boolean_tool(&raw, "combine tool")
    }
}

/// A kept tool and the combined body are both in the part, so an entity that the combined body
/// takes from the tool needs its own name. The name derives from the tool entity and the combine
/// feature. A consumed tool hands its names on, and then the existing references resolve (#4414).
fn rename_kept_tool(
    sources: &mut [(Vec<u8>, Shape)],
    document: DocumentGuid,
    feature: FeatureId,
) -> Result<(), String> {
    for (key, _) in sources {
        let kind = ReferenceEnvelope::decode(key)
            .map_err(|cause| cause.to_string())?
            .kind;
        let parent = std::slice::from_ref(&*key);
        let name = DerivedReferenceName::new(document, feature.0, kind, KEPT_TOOL_ROLE, parent)?;
        *key = name.encode()?;
    }
    Ok(())
}

pub(in crate::kernel::prism::named) fn clone_boolean_tool(
    raw: &BooleanTool,
    label: &str,
) -> Result<BooleanTool, String> {
    let mut copier = crate::kernel::checked_shape::copy_shape(&raw.shape, label)
        .map_err(|cause| cause.to_string())?;
    let sources = copy_named_sources(&mut copier, raw.sources.clone())?;
    let shape = copier.shape().map_err(|cause| cause.to_string())?.clone();
    Ok(BooleanTool {
        shape,
        sources,
        resolution: raw.resolution,
    })
}

impl NamedPrismSnapshot {
    fn combine_boolean_tool(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BooleanTool, String> {
        let resolution = self
            .certification
            .as_ref()
            .ok_or("combine tool: expected a certified tool prism")?
            .resolution;
        Ok(BooleanTool {
            shape: self.snapshot.shape.clone(),
            sources: self.blend_sources(history, document)?,
            resolution: Some(resolution),
        })
    }
}
