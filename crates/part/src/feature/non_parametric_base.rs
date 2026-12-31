// SPDX-License-Identifier: GPL-2.0-only
//! Persistent Part `NonParametricBaseFeature` definition and `.opd` recipe (ADR-0044, #4246).

mod brep_model;

use crate::feature::{FeatureReadFootprint, FeatureReadKey};
pub use brep_model::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel, BrepWireModel,
    BsplineCurve2dModel, BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
};
use serde::{Deserialize, Serialize};

/// Output body classification mirroring Inventor `BaseFeatureOutputTypeEnum`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NonParametricBaseOutputType {
    Surface,
    Solid,
    Composite,
}

impl NonParametricBaseOutputType {
    /// Parse a wire `outputType` string; example: `NonParametricBaseOutputType::parse("composite")?`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "surface" => Ok(Self::Surface),
            "solid" => Ok(Self::Solid),
            "composite" => Ok(Self::Composite),
            other => Err(format!(
                "nonParametricBaseFeature outputType {other:?}: expected \"surface\", \"solid\", or \"composite\""
            )),
        }
    }

    /// Return the canonical wire spelling; example: `output.as_str() == "surface"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Solid => "solid",
            Self::Composite => "composite",
        }
    }

    /// Return the scalar code that `features.edit` uses; example: `Solid.scalar_code() == 1.0`.
    pub const fn scalar_code(self) -> f64 {
        match self {
            Self::Surface => 0.0,
            Self::Solid => 1.0,
            Self::Composite => 2.0,
        }
    }

    /// Default output type when omitted on wire, derived from `BrepBodyModel::solid`.
    pub fn default_for_solid(solid: bool) -> Self {
        if solid { Self::Solid } else { Self::Surface }
    }
}

/// Versioned `.opd` persistence recipe for a `NonParametricBaseFeature`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonParametricBaseRecipe {
    pub version: u32,
    pub definition: BrepBodyModel,
    pub output_type: NonParametricBaseOutputType,
    /// Absent in recipes written before Oblikovati.API v0.171.0.
    #[serde(default, skip_serializing_if = "BaseFeatureLineage::is_empty")]
    pub lineage: BaseFeatureLineage,
    /// The feature had inputs, and the user deleted one of them (#4405). Absent in older recipes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub history_broken: bool,
}

/// The add-in component that a base feature came from, and the parameters that drive it.
///
/// Example: `BaseFeatureLineage::default().is_empty()`
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BaseFeatureLineage {
    /// The add-in that owns the feature, for example `org.oblikovati.openvsp`.
    pub client_id: String,
    /// The add-in's own identifier of the component; it does not change after creation.
    pub client_feature_id: String,
    /// Parameter IDs, not names, so that a renamed parameter still drives the feature.
    pub driving_parameters: Vec<u64>,
}

impl BaseFeatureLineage {
    /// Report whether no add-in and no parameter claims the feature.
    /// Example: `assert!(BaseFeatureLineage::default().is_empty())`.
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// Validated owned definition of a `NonParametricBaseFeature` in part history.
#[derive(Clone, Debug, PartialEq)]
pub struct NonParametricBaseDefinition {
    recipe: NonParametricBaseRecipe,
}

/// Resolved input passed to the kernel evaluator during deterministic part replay.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedNonParametricBase {
    pub definition: BrepBodyModel,
    pub output_type: NonParametricBaseOutputType,
}

impl NonParametricBaseDefinition {
    /// Construct a validated base-feature definition; example: `NonParametricBaseDefinition::new(def, output)?`.
    pub fn new(
        definition: BrepBodyModel,
        output_type: NonParametricBaseOutputType,
    ) -> Result<Self, String> {
        let recipe = NonParametricBaseRecipe {
            version: 1,
            definition,
            output_type,
            lineage: BaseFeatureLineage::default(),
            history_broken: false,
        };
        Self::from_recipe(&recipe)
    }

    /// Attach the add-in lineage; example: `definition.with_lineage(lineage)`.
    pub fn with_lineage(mut self, lineage: BaseFeatureLineage) -> Self {
        self.recipe.lineage = lineage;
        self
    }

    /// Mark a feature that lost its inputs; example: `definition.with_broken_history(true)`.
    pub fn with_broken_history(mut self, is_broken: bool) -> Self {
        self.recipe.history_broken = is_broken;
        self
    }

    /// Tell if the feature lost its inputs; example: `definition.is_history_broken()`.
    pub fn is_history_broken(&self) -> bool {
        self.recipe.history_broken
    }

    /// Return the add-in lineage; example: `definition.lineage().client_id`.
    pub fn lineage(&self) -> &BaseFeatureLineage {
        &self.recipe.lineage
    }

    /// Restore from a persisted `.opd` recipe; example: `NonParametricBaseDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &NonParametricBaseRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "nonParametricBaseFeature recipe version {}: expected 1",
                recipe.version
            ));
        }
        if recipe.definition.lumps.is_empty()
            && recipe.definition.faces.is_empty()
            && recipe.definition.edges.is_empty()
        {
            return Err(
                "nonParametricBaseFeature definition: expected at least one lump, face, or edge"
                    .into(),
            );
        }
        Ok(Self {
            recipe: recipe.clone(),
        })
    }

    /// Return the serializable `.opd` recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> NonParametricBaseRecipe {
        self.recipe.clone()
    }

    /// Return the authored B-Rep body definition; example: `definition.body_definition()`.
    pub fn body_definition(&self) -> &BrepBodyModel {
        &self.recipe.definition
    }

    /// Return the output body type; example: `definition.output_type()`.
    pub fn output_type(&self) -> NonParametricBaseOutputType {
        self.recipe.output_type
    }

    /// The driving parameters are the only upstream reads; example: `definition.reads().keys()`.
    /// A parameter change thus invalidates the feature, and a driving parameter cannot be deleted.
    pub fn reads(&self) -> FeatureReadFootprint {
        let parameters = self.recipe.lineage.driving_parameters.iter();
        FeatureReadFootprint::new(parameters.copied().map(FeatureReadKey::Parameter), false)
    }

    /// Resolve the definition for kernel evaluation; example: `definition.resolve()`.
    pub fn resolve(&self) -> ResolvedNonParametricBase {
        ResolvedNonParametricBase {
            definition: self.recipe.definition.clone(),
            output_type: self.recipe.output_type,
        }
    }
}

#[cfg(test)]
#[path = "non_parametric_base_tests.rs"]
mod tests;
