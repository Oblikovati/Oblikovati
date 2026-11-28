// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Surface Repair Bodies feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use std::collections::BTreeSet;

/// Diagnostic health badge persisted on a Repair Bodies entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RepairBodyStatus {
    /// Body has not yet been analyzed by Find Errors or modified by orientation tools.
    #[default]
    Unchecked,
    /// Body passed Find Errors or Heal Errors with zero topological errors.
    Valid,
    /// Body currently has detected topological/orientation issues.
    Warning { orientation_issues: usize },
}

/// Ordered repair sub-operation recorded inside a `Repaired Geometry` feature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum RepairBodyOperation {
    /// Detach one or more faces from the body into an unstitched open surface shell.
    UnstitchFaces { face_indices: Vec<usize> },
    /// Stitch faces of the repair body back into a watertight solid within `tolerance_cm`.
    StitchBody {
        tolerance_cm: f64,
        result_name: String,
    },
    /// Reverse the topological orientation of a single face (by canonical 0-based face index).
    ReverseNormalFace { face_index: usize },
    /// Reverse the topological orientation of every face in the lump.
    ReverseNormalLump,
    /// Re-orient faces to resolve topological orientation issues within `allowable_change_cm`.
    HealErrors { allowable_change_cm: f64 },
}

/// Persisted Part Surface Repair Bodies recipe (Part program v77, source v67).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepairBodiesRecipe {
    pub version: u32,
    pub source_body: Vec<u8>,
    pub source_name: String,
    #[serde(default)]
    pub operations: Vec<RepairBodyOperation>,
    #[serde(default)]
    pub status: RepairBodyStatus,
}

/// Validated authored Repair Bodies definition.
#[derive(Clone, Debug, PartialEq)]
pub struct RepairBodiesDefinition {
    recipe: RepairBodiesRecipe,
    body_source: FeatureId,
}

/// Resolved Repair Bodies inputs ready for certified Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedRepairBodies {
    pub operations: Vec<RepairBodyOperation>,
}

impl RepairBodiesDefinition {
    /// Validate and construct a Repair Bodies definition from its serialized recipe.
    /// Example: `RepairBodiesDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: RepairBodiesRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "repair bodies recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (_, body_source) = reference_identity(&recipe.source_body, 4, "repair bodies source")?;
        if recipe.source_name.trim().is_empty() || recipe.source_name.contains('\0') {
            return Err("repair bodies source_name: expected a non-empty name without NUL".into());
        }
        for op in &recipe.operations {
            validate_operation(op)?;
        }
        Ok(Self {
            recipe,
            body_source,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> RepairBodiesRecipe {
        self.recipe.clone()
    }

    /// Borrow the authored source body reference key; example: `definition.source_body()`.
    pub fn source_body(&self) -> &[u8] {
        &self.recipe.source_body
    }

    /// Producer feature of the qualifying base solid body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Original base body name (e.g. `Solid1:1`); example: `definition.source_name()`.
    pub fn source_name(&self) -> &str {
        &self.recipe.source_name
    }

    /// Active browser display name of the repaired body (`Solid1:1` or `Base3` after Stitch).
    /// Example: `definition.effective_body_name()`.
    pub fn effective_body_name(&self) -> &str {
        for op in self.recipe.operations.iter().rev() {
            if let RepairBodyOperation::StitchBody { result_name, .. } = op {
                return result_name.as_str();
            }
        }
        self.recipe.source_name.as_str()
    }

    /// Ordered repair operations recorded in this repair node; example: `definition.operations()`.
    pub fn operations(&self) -> &[RepairBodyOperation] {
        &self.recipe.operations
    }

    /// Persisted diagnostic status badge (`Unchecked`, `Valid`, or `Warning`).
    pub fn status(&self) -> RepairBodyStatus {
        self.recipe.status
    }

    /// Return a validated copy with an appended repair operation and updated status.
    /// Example: `definition.with_operation(op, status)?`.
    pub fn with_operation(
        &self,
        op: RepairBodyOperation,
        status: RepairBodyStatus,
    ) -> Result<Self, String> {
        let mut recipe = self.recipe.clone();
        recipe.operations.push(op);
        recipe.status = status;
        Self::from_recipe(recipe)
    }

    /// Return a validated copy with an updated diagnostic status badge.
    /// Example: `definition.with_status(RepairBodyStatus::Valid)`.
    pub fn with_status(&self, status: RepairBodyStatus) -> Self {
        let mut recipe = self.recipe.clone();
        recipe.status = status;
        Self {
            recipe,
            body_source: self.body_source,
        }
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        FeatureReadFootprint::new(keys, false)
    }
}

fn validate_operation(op: &RepairBodyOperation) -> Result<(), String> {
    match op {
        RepairBodyOperation::UnstitchFaces { face_indices } => {
            if face_indices.is_empty() {
                return Err("repair bodies unstitch: expected at least one face index".into());
            }
            let unique: BTreeSet<_> = face_indices.iter().copied().collect();
            if unique.len() != face_indices.len() {
                return Err("repair bodies unstitch: expected distinct face indices".into());
            }
            Ok(())
        }
        RepairBodyOperation::StitchBody {
            tolerance_cm,
            result_name,
        } => {
            if !tolerance_cm.is_finite() || *tolerance_cm <= 0.0 {
                return Err(format!(
                    "repair bodies stitch tolerance {tolerance_cm}: expected a positive finite distance"
                ));
            }
            if result_name.trim().is_empty() || result_name.contains('\0') {
                return Err("repair bodies stitch result_name: expected non-empty text".into());
            }
            Ok(())
        }
        RepairBodyOperation::ReverseNormalFace { .. } | RepairBodyOperation::ReverseNormalLump => {
            Ok(())
        }
        RepairBodyOperation::HealErrors {
            allowable_change_cm,
        } => {
            if !allowable_change_cm.is_finite() || *allowable_change_cm <= 0.0 {
                return Err(format!(
                    "repair bodies heal allowable_change {allowable_change_cm}: expected a positive finite distance"
                ));
            }
            Ok(())
        }
    }
}

/// Restore a serialized Repair Bodies recipe into the shared Part feature enum.
pub(crate) fn restore_definition(
    recipe: RepairBodiesRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    RepairBodiesDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::RepairBodies(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;
    use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
    use crate::identity::{DocumentGuid, SemanticReferenceName};

    fn body_key(doc: DocumentGuid) -> Vec<u8> {
        SemanticReferenceName::new(doc, 3, 4, "derived-part", "body", &[1])
            .unwrap()
            .encode()
            .unwrap()
    }

    #[test]
    fn repair_bodies_validates_operations_and_v77_v67_recipe_round_trip() {
        let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let key = body_key(doc);
        let recipe = RepairBodiesRecipe {
            version: 1,
            source_body: key.clone(),
            source_name: "Solid1:1".into(),
            operations: vec![
                RepairBodyOperation::UnstitchFaces {
                    face_indices: vec![1],
                },
                RepairBodyOperation::StitchBody {
                    tolerance_cm: 0.01,
                    result_name: "Base3".into(),
                },
                RepairBodyOperation::ReverseNormalFace { face_index: 1 },
                RepairBodyOperation::HealErrors {
                    allowable_change_cm: 0.001,
                },
            ],
            status: RepairBodyStatus::Valid,
        };
        let def = RepairBodiesDefinition::from_recipe(recipe).unwrap();
        assert_eq!(def.body_source(), FeatureId(3));
        assert_eq!(def.source_name(), "Solid1:1");
        assert_eq!(def.effective_body_name(), "Base3");
        assert_eq!(def.status(), RepairBodyStatus::Valid);

        let wrapped = PartFeatureDefinition::RepairBodies(Box::new(def));
        assert_eq!(wrapped.kind(), "repair-bodies");
        let work_recipe: WorkPlaneRecipe = wrapped.recipe();
        assert_eq!(work_recipe.version, 67);
        let restored = WorkPlaneDefinition::from_recipe(work_recipe).unwrap();
        assert_eq!(restored, wrapped);

        assert!(
            RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
                version: 2,
                source_body: key.clone(),
                source_name: "Solid1:1".into(),
                operations: Vec::new(),
                status: RepairBodyStatus::Unchecked,
            })
            .is_err()
        );
        assert!(
            RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
                version: 1,
                source_body: key,
                source_name: "Solid1:1".into(),
                operations: vec![RepairBodyOperation::HealErrors {
                    allowable_change_cm: 0.0,
                }],
                status: RepairBodyStatus::Unchecked,
            })
            .is_err()
        );
    }
}
