// SPDX-License-Identifier: GPL-2.0-only
//! Authored named-edge fillet inputs, independent of a kernel result (#4045).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet_options::{FilletOptions, ResolvedFillet},
    work_geometry::DatumLength,
};
use crate::{
    identity::{DocumentGuid, ReferenceEnvelope, topology_reference_document},
    parameter::ParameterCollection,
};
use std::collections::BTreeSet;

/// Authored named-edge blend input; geometry and bindings are resolved during replay.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendDefinition {
    body: Vec<u8>,
    body_source: FeatureId,
    edges: Vec<Vec<u8>>,
    radius: DatumLength,
    sources: Vec<FeatureId>,
    options: FilletOptions,
}

/// Compatibility name for authored fillet inputs.
pub type FilletDefinition = BlendDefinition;

/// Versioned fillet input without a cached kernel result.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilletRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub edges: Vec<Vec<u8>>,
    pub radius: DatumLength,
    #[serde(default, skip_serializing_if = "FilletOptions::is_default")]
    pub options: FilletOptions,
}

impl BlendDefinition {
    /// Validate names and sources; current body membership is checked during replay.
    /// Example: `FilletDefinition::new(body_key, edge_keys, radius)?`.
    pub fn new(body: Vec<u8>, edges: Vec<Vec<u8>>, radius: DatumLength) -> Result<Self, String> {
        Self::new_blend(body, edges, radius, "fillet")
    }
    /// Validate v2 Fillet inputs with variable radii, continuity, edge sets, or corner setbacks.
    pub fn new_with_options(
        body: Vec<u8>,
        edges: Vec<Vec<u8>>,
        radius: DatumLength,
        options: FilletOptions,
    ) -> Result<Self, String> {
        options.validate()?;
        let mut def = Self::new_blend(body, edges, radius, "fillet")?;
        def.options = options;
        Ok(def)
    }
    pub(super) fn new_blend(
        body: Vec<u8>,
        edges: Vec<Vec<u8>>,
        radius: DatumLength,
        operation: &str,
    ) -> Result<Self, String> {
        let (document, source) = reference_identity(&body, 4, operation)?;
        validate_radius_source(radius, operation)?;
        let (edges, sources) = validate_edges(document, source, edges, operation)?;
        Ok(Self {
            body,
            body_source: source,
            edges,
            radius,
            sources,
            options: FilletOptions::default(),
        })
    }
    /// Inspect extended v2 Fillet options.
    pub fn options(&self) -> &FilletOptions {
        &self.options
    }
    /// Inspect the body reference; example: `definition.body()` before current binding.
    pub fn body(&self) -> &[u8] {
        &self.body
    }
    /// Read the named body's producer; example: `definition.body_source()` for replay.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }
    /// Inspect canonical edge names; example: `definition.edges()` for replay.
    pub fn edges(&self) -> &[Vec<u8>] {
        &self.edges
    }
    /// Inspect the authored scalar; example: `definition.radius()` for a parameter editor.
    pub fn radius(&self) -> DatumLength {
        self.radius
    }
    /// Capture authored inputs; example: `serde_json::to_string(&definition.recipe())?`.
    pub fn recipe(&self) -> FilletRecipe {
        let version = if self.options.is_default() { 1 } else { 2 };
        FilletRecipe {
            version,
            body: self.body.clone(),
            edges: self.edges.clone(),
            radius: self.radius,
            options: self.options.clone(),
        }
    }
    /// Restore validated authored inputs; example: `FilletDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &FilletRecipe) -> Result<Self, String> {
        let expected = if recipe.options.is_default() { 1 } else { 2 };
        if recipe.version != expected {
            return Err(format!(
                "fillet recipe version {}: expected version {expected}",
                recipe.version
            ));
        }
        Self::new_with_options(
            recipe.body.clone(),
            recipe.edges.clone(),
            recipe.radius,
            recipe.options.clone(),
        )
    }
    /// Attribute all source features and parameter dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let features = self.sources.iter().copied().map(FeatureReadKey::Feature);
        let opt_params = self
            .options
            .lengths()
            .into_iter()
            .filter_map(DatumLength::parameter)
            .map(FeatureReadKey::Parameter);
        let parameter = self.radius.parameter().map(FeatureReadKey::Parameter);
        FeatureReadFootprint::new(features.chain(parameter).chain(opt_params), false)
    }
    /// Resolve a positive current radius; example: `definition.resolved_radius(&parameters)?`.
    pub fn resolved_radius(&self, parameters: &ParameterCollection<u64>) -> Result<f64, String> {
        self.resolved_blend_length(parameters, "fillet")
    }
    /// Resolve all v1/v2 Fillet inputs against document parameters.
    pub fn resolve(&self, parameters: &ParameterCollection<u64>) -> Result<ResolvedFillet, String> {
        let radius = self.resolved_radius(parameters)?;
        self.options.resolve(radius, parameters)
    }
    pub(super) fn resolved_blend_length(
        &self,
        parameters: &ParameterCollection<u64>,
        operation: &str,
    ) -> Result<f64, String> {
        let value = self
            .radius
            .resolve(parameters)
            .map_err(|cause| cause.to_string())?;
        if value <= 0. {
            return Err(format!(
                "{operation} length {value:?}: expected a finite positive length"
            ));
        }
        Ok(value)
    }
}

pub(crate) fn reference_identity(
    key: &[u8],
    expected: u32,
    operation: &str,
) -> Result<(DocumentGuid, FeatureId), String> {
    let document = topology_reference_document(key).map_err(|cause| {
        format!("{operation} key {key:?}: expected a semantic reference: {cause}")
    })?;
    let envelope = ReferenceEnvelope::decode(key).map_err(|cause| cause.to_string())?;
    if envelope.kind != expected {
        return Err(format!(
            "{operation} key {key:?} kind {}: expected kind {expected}",
            envelope.kind
        ));
    }
    Ok((document, FeatureId(envelope.context)))
}

fn validate_edges(
    document: DocumentGuid,
    body: FeatureId,
    edges: Vec<Vec<u8>>,
    operation: &str,
) -> Result<(Vec<Vec<u8>>, Vec<FeatureId>), String> {
    validate_topology_keys(document, body, edges, 2, "edge", operation)
}

fn check_topology_key(
    document: DocumentGuid,
    key: Vec<u8>,
    spec: (u32, &str, &str),
    unique: &mut BTreeSet<Vec<u8>>,
) -> Result<FeatureId, String> {
    let (kind, entity, operation) = spec;
    let (doc, source) = reference_identity(&key, kind, operation)?;
    if doc != document || !unique.insert(key.clone()) {
        return Err(format!(
            "{operation} {entity} {key:?}: expected one occurrence in document {document:?}"
        ));
    }
    Ok(source)
}

pub(super) fn validate_topology_keys(
    document: DocumentGuid,
    body: FeatureId,
    keys: Vec<Vec<u8>>,
    kind: u32,
    entity: &str,
    op: &str,
) -> Result<(Vec<Vec<u8>>, Vec<FeatureId>), String> {
    if keys.is_empty() {
        return Err(format!(
            "{op} {entity}s []: expected at least one named {entity}"
        ));
    }
    let (mut unique, mut sources) = (BTreeSet::new(), BTreeSet::from([body]));
    for key in keys {
        let src = check_topology_key(document, key, (kind, entity, op), &mut unique)?;
        sources.insert(src);
    }
    Ok((unique.into_iter().collect(), sources.into_iter().collect()))
}

pub(super) fn validate_radius_source(radius: DatumLength, operation: &str) -> Result<(), String> {
    radius
        .validate_source()
        .map_err(|cause| cause.to_string())?;
    if matches!(radius, DatumLength::Constant(value) if value <= 0.)
        || radius.parameter() == Some(0)
    {
        return Err(format!(
            "{operation} length source {radius:?}: expected a positive constant or nonzero parameter"
        ));
    }
    Ok(())
}
