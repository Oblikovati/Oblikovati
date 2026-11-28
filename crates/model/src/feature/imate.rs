// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Author iMate feature recipe, validation, and resolution (#3918).
use super::{FeatureId, FeatureReadFootprint, FeatureReadKey, fillet::reference_identity};
use std::collections::BTreeSet;

/// Top-level constraint category exposed by Create/Edit iMate (#3918).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IMateCategory {
    #[default]
    Assembly,
    Motion,
}

impl IMateCategory {
    /// Return the display tab label; example: `IMateCategory::Assembly.label() == "Assembly"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Assembly => "Assembly",
            Self::Motion => "Motion",
        }
    }
}

/// The four Assembly constraint types in Create/Edit iMate (#3918).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IMateAssemblyType {
    #[default]
    Mate,
    Angle,
    Tangent,
    Insert,
}

impl IMateAssemblyType {
    /// All four Assembly types in UI button order (1st..4th); example: `IMateAssemblyType::ALL`.
    pub const ALL: [Self; 4] = [Self::Mate, Self::Angle, Self::Tangent, Self::Insert];

    /// Return the display label for this Assembly type; example: `IMateAssemblyType::Angle.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Angle => "Angle",
            Self::Tangent => "Tangent",
            Self::Insert => "Insert",
        }
    }

    /// True when switching from a planar face to this type requires a new geometry selection.
    pub const fn requires_reselection(self) -> bool {
        matches!(self, Self::Tangent | Self::Insert)
    }
}

/// The two Motion constraint types in Create/Edit iMate (#3918).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IMateMotionType {
    #[default]
    Rotation,
    RotationTranslation,
}

impl IMateMotionType {
    /// Both Motion types in UI button order; example: `IMateMotionType::ALL`.
    pub const ALL: [Self; 2] = [Self::Rotation, Self::RotationTranslation];

    /// Return the display label for this Motion type; example: `IMateMotionType::Rotation.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rotation => "Rotation",
            Self::RotationTranslation => "Rotation-Translation",
        }
    }
}

/// Solution orientation choices for Assembly and Motion iMate types (#3918).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IMateSolution {
    #[default]
    Mate,
    Flush,
    DirectedAngle,
    UndirectedAngle,
    ExplicitReferenceVector,
    Inside,
    Outside,
    Opposed,
    Aligned,
    Forward,
    Reverse,
}

impl IMateSolution {
    /// Available solution choices for an Assembly type; example: `IMateSolution::for_assembly(IMateAssemblyType::Mate)`.
    pub const fn for_assembly(kind: IMateAssemblyType) -> &'static [Self] {
        match kind {
            IMateAssemblyType::Mate => &[Self::Mate, Self::Flush],
            IMateAssemblyType::Angle => &[
                Self::DirectedAngle,
                Self::UndirectedAngle,
                Self::ExplicitReferenceVector,
            ],
            IMateAssemblyType::Tangent => &[Self::Inside, Self::Outside],
            IMateAssemblyType::Insert => &[Self::Opposed, Self::Aligned],
        }
    }

    /// Available solution choices for Motion; example: `IMateSolution::for_motion()`.
    pub const fn for_motion() -> &'static [Self] {
        &[Self::Forward, Self::Reverse]
    }

    /// Default solution for an Assembly type; example: `IMateSolution::default_for_assembly(IMateAssemblyType::Angle)`.
    pub const fn default_for_assembly(kind: IMateAssemblyType) -> Self {
        match kind {
            IMateAssemblyType::Mate => Self::Mate,
            IMateAssemblyType::Angle => Self::DirectedAngle,
            IMateAssemblyType::Tangent => Self::Inside,
            IMateAssemblyType::Insert => Self::Opposed,
        }
    }

    /// Default solution for Motion; example: `IMateSolution::default_for_motion()`.
    pub const fn default_for_motion() -> Self {
        Self::Forward
    }

    /// User-facing label for this Solution icon; example: `IMateSolution::Flush.label()`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mate => "Mate",
            Self::Flush => "Flush",
            Self::DirectedAngle => "Directed Angle",
            Self::UndirectedAngle => "Undirected Angle",
            Self::ExplicitReferenceVector => "Explicit Reference Vector",
            Self::Inside => "Inside",
            Self::Outside => "Outside",
            Self::Opposed => "Opposed",
            Self::Aligned => "Aligned",
            Self::Forward => "Forward",
            Self::Reverse => "Reverse",
        }
    }
}

/// Persisted Part Author iMate recipe (Part program version 88, source version 78).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IMateRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub entity: Vec<u8>,
    #[serde(default)]
    pub category: IMateCategory,
    #[serde(default)]
    pub assembly_type: IMateAssemblyType,
    #[serde(default)]
    pub motion_type: IMateMotionType,
    #[serde(default)]
    pub solution: IMateSolution,
    #[serde(default)]
    pub offset: String,
    #[serde(default)]
    pub angle: String,
    #[serde(default)]
    pub ratio: String,
    #[serde(default)]
    pub max_limit_enabled: bool,
    #[serde(default)]
    pub max_limit: String,
    #[serde(default)]
    pub min_limit_enabled: bool,
    #[serde(default)]
    pub min_limit: String,
    #[serde(default)]
    pub matching_list: Vec<String>,
}

/// Validated authored iMate definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IMateDefinition {
    recipe: IMateRecipe,
    body_source: FeatureId,
    entity_source: FeatureId,
}

/// Resolved iMate inputs ready for Martensite B-rep verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedIMate {
    pub entity: Vec<u8>,
    pub category: IMateCategory,
    pub assembly_type: IMateAssemblyType,
    pub motion_type: IMateMotionType,
    pub solution: IMateSolution,
    pub offset: String,
    pub angle: String,
    pub ratio: String,
    pub max_limit_enabled: bool,
    pub max_limit: String,
    pub min_limit_enabled: bool,
    pub min_limit: String,
    pub matching_list: Vec<String>,
}

impl IMateDefinition {
    /// Validate and construct an iMate definition from its serialized recipe.
    /// Example: `IMateDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: IMateRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "iMate recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (document, body_source) = reference_identity(&recipe.body, 4, "iMate body")?;
        if recipe.entity.is_empty() {
            return Err("iMate entity: expected a selected geometry reference".into());
        }
        let (entity_doc, entity_source) = reference_identity(&recipe.entity, 1, "iMate face")?;
        if entity_doc != document {
            return Err(format!(
                "iMate entity document {entity_doc:?}: expected body document {document:?}"
            ));
        }
        validate_text_fields(&recipe)?;
        Ok(Self {
            recipe,
            body_source,
            entity_source,
        })
    }

    /// Return a copy of the serialized iMate recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> IMateRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference key; example: `definition.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Return the producer feature id for the target body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Return the encoded selected entity key; example: `definition.entity()`.
    pub fn entity(&self) -> &[u8] {
        &self.recipe.entity
    }

    /// Report every upstream feature read by this iMate definition; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::new();
        keys.insert(FeatureReadKey::Feature(self.body_source));
        keys.insert(FeatureReadKey::Feature(self.entity_source));
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve validated iMate inputs for kernel verification; example: `definition.resolve()?`.
    pub fn resolve(&self) -> Result<ResolvedIMate, String> {
        if self.recipe.entity.is_empty() {
            return Err("iMate entity: expected a selected geometry reference".into());
        }
        Ok(ResolvedIMate {
            entity: self.recipe.entity.clone(),
            category: self.recipe.category,
            assembly_type: self.recipe.assembly_type,
            motion_type: self.recipe.motion_type,
            solution: self.recipe.solution,
            offset: self.recipe.offset.clone(),
            angle: self.recipe.angle.clone(),
            ratio: self.recipe.ratio.clone(),
            max_limit_enabled: self.recipe.max_limit_enabled,
            max_limit: self.recipe.max_limit.clone(),
            min_limit_enabled: self.recipe.min_limit_enabled,
            min_limit: self.recipe.min_limit.clone(),
            matching_list: self.recipe.matching_list.clone(),
        })
    }
}

fn validate_text_fields(recipe: &IMateRecipe) -> Result<(), String> {
    let fields = [
        ("offset", recipe.offset.as_str()),
        ("angle", recipe.angle.as_str()),
        ("ratio", recipe.ratio.as_str()),
        ("max_limit", recipe.max_limit.as_str()),
        ("min_limit", recipe.min_limit.as_str()),
    ];
    for (field, value) in fields {
        if value.contains('\0') {
            return Err(format!(
                "iMate {field} {value:?}: expected text without NUL"
            ));
        }
    }
    for name in &recipe.matching_list {
        if name.trim().is_empty() || name.contains('\0') {
            return Err(format!(
                "iMate matching list entry {name:?}: expected non-empty text without NUL"
            ));
        }
    }
    Ok(())
}

/// Restore a serialized iMate recipe into a `WorkPlaneDefinition`.
pub(crate) fn restore_definition(
    recipe: IMateRecipe,
) -> Result<
    crate::feature::work_plane::WorkPlaneDefinition,
    crate::feature::work_plane::WorkPlaneError,
> {
    IMateDefinition::from_recipe(recipe)
        .map(|definition| {
            crate::feature::work_plane::WorkPlaneDefinition::IMate(Box::new(definition))
        })
        .map_err(crate::feature::work_plane::WorkPlaneError::BodyReference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DocumentGuid, SemanticReferenceName};

    fn sample_ref(doc: DocumentGuid, id: u64, kind: u32, tag: &str) -> Vec<u8> {
        SemanticReferenceName::new(doc, id, kind, "prism", tag, &[1])
            .unwrap()
            .encode()
            .unwrap()
    }

    #[test]
    fn imate_recipe_validates_entity_version_and_matching_list() {
        let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let other: DocumentGuid = "22222222-3333-4444-5555-666666666666".parse().unwrap();
        let body = sample_ref(doc, 1, 4, "body");
        let face = sample_ref(doc, 1, 1, "side");

        let valid = IMateRecipe {
            version: 1,
            body: body.clone(),
            entity: face.clone(),
            category: IMateCategory::Assembly,
            assembly_type: IMateAssemblyType::Mate,
            motion_type: IMateMotionType::Rotation,
            solution: IMateSolution::Mate,
            offset: "2 mm".into(),
            angle: "0.00 deg".into(),
            ratio: "1.000".into(),
            max_limit_enabled: true,
            max_limit: "2.000 mm".into(),
            min_limit_enabled: true,
            min_limit: "2.000 mm".into(),
            matching_list: vec!["CaptureMate".into()],
        };
        let def = IMateDefinition::from_recipe(valid.clone()).unwrap();
        let resolved = def.resolve().unwrap();
        assert_eq!(resolved.offset, "2 mm");
        assert_eq!(resolved.matching_list, vec!["CaptureMate"]);
        assert!(
            def.reads()
                .keys()
                .contains(&FeatureReadKey::Feature(FeatureId(1)))
        );

        let wrong_version = IMateRecipe {
            version: 2,
            ..valid.clone()
        };
        assert!(IMateDefinition::from_recipe(wrong_version).is_err());

        let empty_entity = IMateRecipe {
            entity: Vec::new(),
            ..valid.clone()
        };
        assert!(IMateDefinition::from_recipe(empty_entity).is_err());

        let wrong_doc = IMateRecipe {
            entity: sample_ref(other, 1, 1, "side"),
            ..valid.clone()
        };
        assert!(IMateDefinition::from_recipe(wrong_doc).is_err());

        let empty_match = IMateRecipe {
            matching_list: vec!["  ".into()],
            ..valid
        };
        assert!(IMateDefinition::from_recipe(empty_match).is_err());
    }
}
