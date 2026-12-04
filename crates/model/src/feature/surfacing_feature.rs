// SPDX-License-Identifier: GPL-2.0-only
//! First-class Part `SurfacingFeature` definition, strict `.opd` recipe, and evaluation inputs
//! (Milestone M49 Step 2, #4251, #4261).

use crate::feature::FeatureReadFootprint;
use crate::surfacing::NurbsCurve3D;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_cone, primitive_cylinder, primitive_plane,
    primitive_sphere, primitive_torus, rail_surface, revolve_nurbs_surface, skin_surface,
    square_coons_patch,
};
use serde::{Deserialize, Serialize};

/// Primary Class-A surfacing operation stored in a first-class `SurfacingFeatureDefinition`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "op",
    content = "params",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum SurfacingOperation {
    Skin {
        sections: Vec<NurbsCurve3D>,
    },
    Rail {
        profile: NurbsCurve3D,
        rail_1: NurbsCurve3D,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rail_2: Option<NurbsCurve3D>,
    },
    Square {
        c0: NurbsCurve3D,
        c1: NurbsCurve3D,
        d0: NurbsCurve3D,
        d1: NurbsCurve3D,
    },
    Revolve {
        profile: NurbsCurve3D,
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        angle_rad: f64,
    },
    PrimitivePlane {
        origin: [f64; 3],
        u_axis: [f64; 3],
        v_axis: [f64; 3],
        width: f64,
        height: f64,
    },
    PrimitiveCylinder {
        origin: [f64; 3],
        axis: [f64; 3],
        radius: f64,
        height: f64,
    },
    PrimitiveSphere {
        center: [f64; 3],
        radius: f64,
    },
    PrimitiveCone {
        origin: [f64; 3],
        axis: [f64; 3],
        bottom_radius: f64,
        top_radius: f64,
        height: f64,
    },
    PrimitiveTorus {
        center: [f64; 3],
        axis: [f64; 3],
        major_radius: f64,
        minor_radius: f64,
    },
}

impl SurfacingOperation {
    /// Default Model Browser feature name prefix (`Skin1`, `Rail1`, `Square1`, `Revolve1`, `SurfacePrimitive1`).
    pub fn default_feature_prefix(&self) -> &'static str {
        match self {
            Self::Skin { .. } => "Skin",
            Self::Rail { .. } => "Rail",
            Self::Square { .. } => "Square",
            Self::Revolve { .. } => "Revolve",
            Self::PrimitivePlane { .. }
            | Self::PrimitiveCylinder { .. }
            | Self::PrimitiveSphere { .. }
            | Self::PrimitiveCone { .. }
            | Self::PrimitiveTorus { .. } => "SurfacePrimitive",
        }
    }

    /// Model Browser display kind label for this surfacing operation.
    pub fn browser_kind_name(&self) -> &'static str {
        match self {
            Self::Skin { .. } => "Skin",
            Self::Rail { .. } => "Rail",
            Self::Square { .. } => "Square",
            Self::Revolve { .. } => "Surface Revolve",
            Self::PrimitivePlane { .. }
            | Self::PrimitiveCylinder { .. }
            | Self::PrimitiveSphere { .. }
            | Self::PrimitiveCone { .. }
            | Self::PrimitiveTorus { .. } => "Surface Primitive",
        }
    }

    /// Evaluate this operation into its exact NURBS surface patch.
    pub fn build_patch(&self) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
        match self {
            Self::Skin { sections } => skin_surface(sections),
            Self::Rail {
                profile,
                rail_1,
                rail_2,
            } => rail_surface(profile, rail_1, rail_2.as_ref()),
            Self::Square { c0, c1, d0, d1 } => square_coons_patch(c0, c1, d0, d1),
            Self::Revolve {
                profile,
                axis_origin,
                axis_dir,
                angle_rad,
            } => revolve_nurbs_surface(profile, *axis_origin, *axis_dir, *angle_rad),
            Self::PrimitivePlane {
                origin,
                u_axis,
                v_axis,
                width,
                height,
            } => primitive_plane(*origin, *u_axis, *v_axis, *width, *height),
            Self::PrimitiveCylinder {
                origin,
                axis,
                radius,
                height,
            } => primitive_cylinder(*origin, *axis, *radius, *height),
            Self::PrimitiveSphere { center, radius } => primitive_sphere(*center, *radius),
            Self::PrimitiveCone {
                origin,
                axis,
                bottom_radius,
                top_radius,
                height,
            } => primitive_cone(*origin, *axis, *bottom_radius, *top_radius, *height),
            Self::PrimitiveTorus {
                center,
                axis,
                major_radius,
                minor_radius,
            } => primitive_torus(*center, *axis, *major_radius, *minor_radius),
        }
    }
}

/// Strict versioned `.opd` persistence recipe for a first-class `Surfacing` part feature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfacingFeatureRecipe {
    pub version: u32,
    pub operation: SurfacingOperation,
}

/// Validated owned definition of a first-class `Surfacing` feature in part history.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacingFeatureDefinition {
    recipe: SurfacingFeatureRecipe,
}

/// Resolved surfacing inputs passed to the Martensite evaluator during deterministic part replay.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSurfacingFeature {
    pub operation: SurfacingOperation,
}

impl SurfacingFeatureDefinition {
    /// Construct a validated surfacing feature definition (`version: 1`).
    /// Example: `SurfacingFeatureDefinition::new(SurfacingOperation::PrimitiveSphere { center: [0.; 3], radius: 2.0 })?`.
    pub fn new(operation: SurfacingOperation) -> Result<Self, String> {
        let recipe = SurfacingFeatureRecipe {
            version: 1,
            operation,
        };
        Self::from_recipe(&recipe)
    }

    /// Validate and restore a surfacing feature from a persisted `.opd` recipe.
    /// Example: `SurfacingFeatureDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SurfacingFeatureRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "surfacing feature recipe version {}: expected 1",
                recipe.version
            ));
        }
        recipe
            .operation
            .build_patch()
            .map_err(|cause| format!("surfacing feature validation: {cause}"))?;
        Ok(Self {
            recipe: recipe.clone(),
        })
    }

    /// Return the serializable `.opd` recipe.
    pub fn recipe(&self) -> SurfacingFeatureRecipe {
        self.recipe.clone()
    }

    /// Return the validated surfacing operation.
    pub fn operation(&self) -> &SurfacingOperation {
        &self.recipe.operation
    }

    /// Upstream dependency footprint read by this surfacing feature.
    pub fn reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::default()
    }

    /// Resolve this definition for deterministic kernel evaluation.
    pub fn resolve(&self) -> ResolvedSurfacingFeature {
        ResolvedSurfacingFeature {
            operation: self.recipe.operation.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;

    fn line_x(y: f64) -> NurbsCurve3D {
        NurbsCurve3D::line([0.0, y, 0.0], [4.0, y, 0.0])
    }

    #[test]
    fn recipe_round_trips_for_all_primary_operations() {
        let ops = vec![
            SurfacingOperation::Skin {
                sections: vec![line_x(0.0), line_x(3.0)],
            },
            SurfacingOperation::Rail {
                profile: NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
                rail_1: NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                rail_2: None,
            },
            SurfacingOperation::Square {
                c0: NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
                c1: NurbsCurve3D::line([0.0, 2.0, 0.0], [2.0, 2.0, 0.0]),
                d0: NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
                d1: NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 2.0, 0.0]),
            },
            SurfacingOperation::Revolve {
                profile: NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 0.0, 3.0]),
                axis_origin: [0.0, 0.0, 0.0],
                axis_dir: [0.0, 0.0, 1.0],
                angle_rad: std::f64::consts::PI,
            },
            SurfacingOperation::PrimitivePlane {
                origin: [0.0, 0.0, 0.0],
                u_axis: [1.0, 0.0, 0.0],
                v_axis: [0.0, 1.0, 0.0],
                width: 4.0,
                height: 3.0,
            },
            SurfacingOperation::PrimitiveCylinder {
                origin: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                radius: 2.0,
                height: 5.0,
            },
            SurfacingOperation::PrimitiveSphere {
                center: [0.0, 0.0, 0.0],
                radius: 2.5,
            },
            SurfacingOperation::PrimitiveCone {
                origin: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                bottom_radius: 3.0,
                top_radius: 1.0,
                height: 4.0,
            },
            SurfacingOperation::PrimitiveTorus {
                center: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                major_radius: 5.0,
                minor_radius: 1.0,
            },
        ];

        for op in ops {
            let def = SurfacingFeatureDefinition::new(op).expect("valid surfacing operation");
            let json = serde_json::to_string(&def.recipe()).expect("serialize recipe");
            let decoded: SurfacingFeatureRecipe =
                serde_json::from_str(&json).expect("deserialize recipe");
            assert_eq!(decoded, def.recipe());
            let wrapped = PartFeatureDefinition::Surfacing(Box::new(def.clone()));
            let part_recipe = wrapped.recipe();
            assert_eq!(part_recipe.version, 88);
            let restored = PartFeatureDefinition::from_recipe(part_recipe).expect("restore");
            assert_eq!(restored, wrapped);
        }
    }

    #[test]
    fn recipe_rejects_unknown_fields_and_invalid_version() {
        let bad_json = r#"{"version":1,"operation":{"op":"primitiveSphere","params":{"center":[0,0,0],"radius":2.0}},"extra":true}"#;
        assert!(serde_json::from_str::<SurfacingFeatureRecipe>(bad_json).is_err());

        let bad_op_json = r#"{"version":1,"operation":{"op":"primitiveSphere","params":{"center":[0,0,0],"radius":2.0,"bogus":1}}}"#;
        assert!(serde_json::from_str::<SurfacingFeatureRecipe>(bad_op_json).is_err());

        let bad_version = SurfacingFeatureRecipe {
            version: 2,
            operation: SurfacingOperation::PrimitiveSphere {
                center: [0.0; 3],
                radius: 1.0,
            },
        };
        assert!(
            SurfacingFeatureDefinition::from_recipe(&bad_version)
                .unwrap_err()
                .contains("expected 1")
        );
    }

    #[test]
    fn invalid_geometry_is_rejected_at_construction() {
        let err = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitiveSphere {
            center: [0.0; 3],
            radius: -1.0,
        })
        .unwrap_err();
        assert!(err.contains("surfacing feature validation"));
    }
}
