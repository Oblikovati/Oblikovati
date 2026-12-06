// SPDX-License-Identifier: GPL-2.0-only
//! Persistent Part `NonParametricBaseFeature` definition and `.opd` recipe (ADR-0044, #4246).

mod brep_model;

use crate::feature::FeatureReadFootprint;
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
        };
        Self::from_recipe(&recipe)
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

    /// Non-parametric base features have no upstream sketch or feature reads.
    pub fn reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::default()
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
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;

    fn sample_patch() -> BrepBodyModel {
        BrepBodyModel {
            solid: false,
            faces: vec![BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(BsplineSurfaceModel {
                        degree_u: 1,
                        degree_v: 1,
                        poles_u: 2,
                        poles_v: 2,
                        poles: vec![
                            BsplinePoint3 {
                                x: 0.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            BsplinePoint3 {
                                x: 0.0,
                                y: 1.0,
                                z: 0.0,
                            },
                            BsplinePoint3 {
                                x: 1.0,
                                y: 0.0,
                                z: 0.0,
                            },
                            BsplinePoint3 {
                                x: 1.0,
                                y: 1.0,
                                z: 0.0,
                            },
                        ],
                        weights: None,
                        knots_u: vec![0.0, 0.0, 1.0, 1.0],
                        knots_v: vec![0.0, 0.0, 1.0, 1.0],
                        periodic_u: false,
                        periodic_v: false,
                    }),
                    ..Default::default()
                },
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn recipe_round_trips_with_expected_versions() {
        let def =
            NonParametricBaseDefinition::new(sample_patch(), NonParametricBaseOutputType::Surface)
                .expect("valid definition");
        let wrapped = PartFeatureDefinition::NonParametricBase(Box::new(def.clone()));
        let recipe = wrapped.recipe();
        assert_eq!(recipe.version, 87);
        let restored = PartFeatureDefinition::from_recipe(recipe).expect("restore");
        assert_eq!(restored, wrapped);
    }

    #[test]
    fn empty_definition_is_rejected() {
        let err = NonParametricBaseDefinition::new(
            BrepBodyModel::default(),
            NonParametricBaseOutputType::Surface,
        )
        .unwrap_err();
        assert!(err.contains("at least one lump, face, or edge"));
    }
}
