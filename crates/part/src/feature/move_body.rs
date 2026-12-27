// SPDX-License-Identifier: GPL-2.0-only
//! Parameter-driven ordered rigid body motion inputs (#4097).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_geometry::{DatumAngle, DatumLength},
};
use crate::parameter::ParameterCollection;
mod operation;
mod serde_operations;
use operation::{parameters, resolve, validate};

/// Optional authoring metadata for one Move Bodies operation (v2, #3918).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveBodyOperationMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis_label: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub reversed: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl MoveBodyOperationMeta {
    /// True when no v2 authoring metadata needs to be persisted.
    pub fn is_default(&self) -> bool {
        self.axis_label.is_none() && !self.reversed
    }
}

/// A body motion retains its named source and ordered drivers.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveBodyDefinition {
    body: Vec<u8>,
    body_source: FeatureId,
    operations: Vec<MoveBodyOperation>,
    metadata: Vec<MoveBodyOperationMeta>,
}
/// Versioned motion inputs stored without evaluated geometry.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveBodyRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    #[serde(with = "serde_operations")]
    pub operations: Vec<MoveBodyOperation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Vec<MoveBodyOperationMeta>>,
}
/// One authored motion in document order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveBodyOperation {
    Translation([DatumLength; 3]),
    AlongRay {
        direction: [f64; 3],
        distance: DatumLength,
    },
    Rotation {
        origin: [DatumLength; 3],
        direction: [f64; 3],
        angle: DatumAngle,
    },
}
/// A finite rigid operation resolved for a kernel adapter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResolvedBodyMotion {
    Translation([f64; 3]),
    Rotation {
        origin: [f64; 3],
        direction: [f64; 3],
        radians: f64,
    },
    Reflection {
        origin: [f64; 3],
        normal: [f64; 3],
    },
}
fn normalize_move_metadata(
    metadata: Vec<MoveBodyOperationMeta>,
    op_count: usize,
) -> Result<Vec<MoveBodyOperationMeta>, String> {
    if !metadata.is_empty() && metadata.len() != op_count {
        return Err(format!(
            "move body metadata length {}: expected 0 or {op_count}",
            metadata.len()
        ));
    }
    Ok(if metadata.iter().any(|e| !e.is_default()) {
        metadata
    } else {
        Vec::new()
    })
}

impl MoveBodyDefinition {
    /// Validate an ordered motion; example: `MoveBodyDefinition::new(body_key, operations)?`.
    pub fn new(body: Vec<u8>, operations: Vec<MoveBodyOperation>) -> Result<Self, String> {
        Self::new_with_metadata(body, operations, Vec::new())
    }
    /// Validate an ordered motion with optional v2 UI metadata; example: `MoveBodyDefinition::new_with_metadata(body_key, ops, meta)?`.
    pub fn new_with_metadata(
        body: Vec<u8>,
        operations: Vec<MoveBodyOperation>,
        metadata: Vec<MoveBodyOperationMeta>,
    ) -> Result<Self, String> {
        let (_, body_source) = reference_identity(&body, 4, "move body")?;
        if operations.is_empty() {
            return Err("move body operations []: expected at least one rigid operation".into());
        }
        operations.iter().try_for_each(|op| validate(*op))?;
        let metadata = normalize_move_metadata(metadata, operations.len())?;
        Ok(Self {
            body,
            body_source,
            operations,
            metadata,
        })
    }
    /// Restore a validated recipe; example: `MoveBodyDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: MoveBodyRecipe) -> Result<Self, String> {
        match recipe.version {
            1 => {
                if recipe.metadata.is_some() {
                    return Err("move body recipe version 1: unexpected v2 metadata".into());
                }
                Self::new(recipe.body, recipe.operations)
            }
            2 => Self::new_with_metadata(
                recipe.body,
                recipe.operations,
                recipe.metadata.unwrap_or_default(),
            ),
            other => Err(format!(
                "move body recipe version {other}: expected version 1 or 2"
            )),
        }
    }
    /// Capture authored inputs; example: `motion.recipe()` before save.
    pub fn recipe(&self) -> MoveBodyRecipe {
        let has_meta = self.metadata.iter().any(|entry| !entry.is_default());
        MoveBodyRecipe {
            version: if has_meta { 2 } else { 1 },
            body: self.body.clone(),
            operations: self.operations.clone(),
            metadata: has_meta.then(|| self.metadata.clone()),
        }
    }
    /// Inspect the exact input name; example: `motion.body()` before replay.
    pub fn body(&self) -> &[u8] {
        &self.body
    }
    /// Inspect its source feature; example: `motion.body_source()` for the dependency graph.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }
    /// Borrow operations in their authored order; example: `motion.operations()` for editing.
    pub fn operations(&self) -> &[MoveBodyOperation] {
        &self.operations
    }
    /// Borrow optional v2 operation metadata in authored order; example: `motion.metadata()`.
    pub fn metadata(&self) -> &[MoveBodyOperationMeta] {
        &self.metadata
    }
    /// Collect source and parameter reads; example: `motion.reads()` for invalidation.
    pub fn reads(&self) -> FeatureReadFootprint {
        let body = std::iter::once(FeatureReadKey::Feature(self.body_source));
        let parameters = self
            .operations
            .iter()
            .flat_map(|operation| parameters(*operation))
            .map(FeatureReadKey::Parameter);
        FeatureReadFootprint::new(body.chain(parameters), false)
    }
    /// Resolve current operation values; example: `motion.resolve(&parameters)?` before replay.
    pub fn resolve(
        &self,
        parameters: &ParameterCollection<u64>,
    ) -> Result<Vec<ResolvedBodyMotion>, String> {
        self.operations
            .iter()
            .map(|operation| resolve(*operation, parameters))
            .collect()
    }
    /// Compare authored values exactly; example: `before.same_recipe(&after)` during history updates.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.body == other.body
            && self.operations.len() == other.operations.len()
            && self.metadata == other.metadata
            && self
                .operations
                .iter()
                .zip(&other.operations)
                .all(|(a, b)| operation::same(*a, *b))
    }
}
