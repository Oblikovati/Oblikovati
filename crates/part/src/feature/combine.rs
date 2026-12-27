// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Combine feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    sketch_prism::{NamedSolidBodyRef, PrismBoolean, resolve_named_solid_ref_index},
};
use serde_json::Value;
use std::{collections::BTreeSet, fmt};

/// Boolean operation selected for a Part Modify Combine feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CombineOperation {
    #[default]
    Join,
    Cut,
    Intersect,
}

impl CombineOperation {
    /// Map to the shared Martensite solid Boolean kind; example: `CombineOperation::Cut.prism_boolean()`.
    pub fn prism_boolean(self) -> PrismBoolean {
        match self {
            Self::Join => PrismBoolean::Join,
            Self::Cut => PrismBoolean::Cut,
            Self::Intersect => PrismBoolean::Intersect,
        }
    }

    /// Parse a Combine operation keyword (`""`/`"join"`, `"cut"`, `"intersect"`).
    /// Example: `CombineOperation::parse("cut")?`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "join" => Ok(Self::Join),
            "cut" => Ok(Self::Cut),
            "intersect" => Ok(Self::Intersect),
            other => Err(format!(
                "combine operation {other:?}: expected \"join\", \"cut\", or \"intersect\""
            )),
        }
    }
}

impl fmt::Display for CombineOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Join => f.write_str("Join"),
            Self::Cut => f.write_str("Cut"),
            Self::Intersect => f.write_str("Intersect"),
        }
    }
}

/// Persisted Part Modify Combine recipe (Part program version 59, source version 49).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombineRecipe {
    pub version: u32,
    pub base_body: Vec<u8>,
    pub tool_bodies: Vec<Vec<u8>>,
    #[serde(default)]
    pub operation: CombineOperation,
    #[serde(default)]
    pub keep_toolbodies: bool,
}

impl CombineRecipe {
    /// Resolve canonical Combine wire JSON against evaluated solid body references (#4362).
    /// Example: `CombineRecipe::from_wire_json(&raw, &bodies)?`.
    pub fn from_wire_json(raw: &Value, bodies: &[NamedSolidBodyRef]) -> Result<Self, String> {
        let base_body = resolve_wire_base_body(raw, bodies)?;
        let tool_bodies = resolve_wire_tool_bodies(raw, bodies)?;
        let op_raw = raw.get("operation").and_then(Value::as_str).unwrap_or("");
        let keep_toolbodies = raw
            .get("keepToolBodies")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Ok(Self {
            version: 1,
            base_body,
            tool_bodies,
            operation: CombineOperation::parse(op_raw)?,
            keep_toolbodies,
        })
    }
}

fn resolve_wire_base_body(raw: &Value, bodies: &[NamedSolidBodyRef]) -> Result<Vec<u8>, String> {
    let named = raw
        .get("baseBody")
        .or_else(|| raw.get("targetBody"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(selector) = named {
        return resolve_wire_named_body(selector, bodies, "combine baseBody");
    }
    let idx = raw.get("targetIndex").and_then(Value::as_i64).unwrap_or(0);
    resolve_wire_body_index(idx, bodies, "targetIndex")
}

fn non_empty_array<'a>(raw: &'a Value, key: &str) -> Option<&'a [Value]> {
    raw.get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .filter(|list| !list.is_empty())
}

fn resolve_wire_tool_bodies(
    raw: &Value,
    bodies: &[NamedSolidBodyRef],
) -> Result<Vec<Vec<u8>>, String> {
    if let Some(entries) = non_empty_array(raw, "toolBodies") {
        return entries
            .iter()
            .map(|e| resolve_wire_tool_entry(e, bodies))
            .collect();
    }
    if let Some(indices) = non_empty_array(raw, "toolIndices") {
        return indices
            .iter()
            .map(|e| resolve_wire_tool_index(e, bodies))
            .collect();
    }
    let idx = raw.get("toolIndex").and_then(Value::as_i64);
    let idx = idx.ok_or("combine toolIndex: expected toolIndex, toolIndices, or toolBodies")?;
    Ok(vec![resolve_wire_body_index(idx, bodies, "toolIndex")?])
}

fn resolve_wire_tool_entry(entry: &Value, bodies: &[NamedSolidBodyRef]) -> Result<Vec<u8>, String> {
    if let Some(idx) = entry.as_i64() {
        return resolve_wire_body_index(idx, bodies, "toolBodies");
    }
    if let Some(selector) = entry.as_str() {
        return resolve_wire_named_body(selector.trim(), bodies, "combine toolBodies");
    }
    Err(format!(
        "combine toolBodies entry {entry}: expected a body index, name, or reference key"
    ))
}

fn resolve_wire_tool_index(entry: &Value, bodies: &[NamedSolidBodyRef]) -> Result<Vec<u8>, String> {
    let idx = entry.as_i64().ok_or_else(|| {
        format!("combine toolIndices entry {entry}: expected a solid body index integer")
    })?;
    resolve_wire_body_index(idx, bodies, "toolIndices")
}

fn resolve_wire_body_index(
    index: i64,
    bodies: &[NamedSolidBodyRef],
    field: &str,
) -> Result<Vec<u8>, String> {
    usize::try_from(index)
        .ok()
        .and_then(|idx| bodies.get(idx))
        .map(|body| body.raw_key.clone())
        .ok_or_else(|| {
            format!(
                "combine {field} {index}: expected a current solid body index in 0..{}",
                bodies.len()
            )
        })
}

fn resolve_wire_named_body(
    selector: &str,
    bodies: &[NamedSolidBodyRef],
    context: &str,
) -> Result<Vec<u8>, String> {
    let idx = resolve_named_solid_ref_index(selector, bodies, context)?;
    Ok(bodies[idx].raw_key.clone())
}

/// Validated authored Combine definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CombineDefinition {
    recipe: CombineRecipe,
    base_source: FeatureId,
    tool_sources: Vec<FeatureId>,
}

/// Resolved Combine inputs ready for Martensite solid Boolean evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedCombine {
    pub base_body: Vec<u8>,
    pub tool_bodies: Vec<Vec<u8>>,
    pub operation: CombineOperation,
    pub keep_toolbodies: bool,
}

fn validate_combine_tool<'a>(
    tool: &'a [u8],
    document: oblikovati_foundation::DocumentGuid,
    seen: &mut BTreeSet<&'a [u8]>,
) -> Result<FeatureId, String> {
    let (tool_doc, tool_source) = reference_identity(tool, 4, "combine tool")?;
    if tool_doc != document {
        return Err(format!(
            "combine tool document {tool_doc:?}: expected base document {document:?}"
        ));
    }
    if !seen.insert(tool) {
        return Err(format!(
            "combine tool {tool:?}: expected distinct tool bodies separate from base"
        ));
    }
    Ok(tool_source)
}

fn validate_combine_tools(
    base_body: &[u8],
    document: oblikovati_foundation::DocumentGuid,
    tools: &[Vec<u8>],
) -> Result<Vec<FeatureId>, String> {
    let mut seen = BTreeSet::from([base_body]);
    tools
        .iter()
        .map(|t| validate_combine_tool(t, document, &mut seen))
        .collect()
}

impl CombineDefinition {
    /// Validate and construct a Combine definition from its serialized recipe.
    /// Example: `CombineDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: CombineRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "combine recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, base_source) = reference_identity(&recipe.base_body, 4, "combine base")?;
        if recipe.tool_bodies.is_empty() {
            return Err("combine tool bodies []: expected at least one solid tool body".into());
        }
        let tool_sources =
            validate_combine_tools(&recipe.base_body, document, &recipe.tool_bodies)?;
        Ok(Self {
            recipe,
            base_source,
            tool_sources,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> CombineRecipe {
        self.recipe.clone()
    }

    /// Borrow the authored base body key; example: `definition.base_body()`.
    pub fn base_body(&self) -> &[u8] {
        &self.recipe.base_body
    }

    /// Borrow the authored tool body keys; example: `definition.tool_bodies()`.
    pub fn tool_bodies(&self) -> &[Vec<u8>] {
        &self.recipe.tool_bodies
    }

    /// Producer feature of the base body; example: `definition.base_source()`.
    pub fn base_source(&self) -> FeatureId {
        self.base_source
    }

    /// Producer features of each tool body in authored order; example: `definition.tool_sources()`.
    pub fn tool_sources(&self) -> &[FeatureId] {
        &self.tool_sources
    }

    /// Selected Boolean operation; example: `definition.operation()`.
    pub fn operation(&self) -> CombineOperation {
        self.recipe.operation
    }

    /// Whether tool bodies remain in the part after combination; example: `definition.keep_toolbodies()`.
    pub fn keep_toolbodies(&self) -> bool {
        self.recipe.keep_toolbodies
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.base_source));
        for source in &self.tool_sources {
            keys.insert(FeatureReadKey::Feature(*source));
        }
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve authored Combine fields for kernel evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedCombine {
        ResolvedCombine {
            base_body: self.recipe.base_body.clone(),
            tool_bodies: self.recipe.tool_bodies.clone(),
            operation: self.recipe.operation,
            keep_toolbodies: self.recipe.keep_toolbodies,
        }
    }
}

#[cfg(test)]
#[path = "combine_tests.rs"]
mod tests;
