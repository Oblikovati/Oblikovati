// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Bend Part feature recipe, validation, and resolution (#3918).
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    work_plane::{WorkPlaneDefinition, WorkPlaneError},
};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use std::{f64::consts::PI, fmt};

/// Parameter pair controlling bend geometry in Part Modify Bend Part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BendMethod {
    /// Specify bend radius and bend angle; arc length is `radius * angle`.
    #[default]
    RadiusAndAngle,
    /// Specify bend radius and arc length; angle is `arc_length / radius`.
    RadiusAndArcLength,
    /// Specify arc length and bend angle; radius is `arc_length / angle`.
    ArcLengthAndAngle,
}

impl BendMethod {
    /// Ordered methods shown in the Bend Part Properties panel.
    pub const ALL: [Self; 3] = [
        Self::RadiusAndAngle,
        Self::RadiusAndArcLength,
        Self::ArcLengthAndAngle,
    ];

    /// Display label in the Method selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::RadiusAndAngle => "Radius and Angle",
            Self::RadiusAndArcLength => "Radius and Arc Length",
            Self::ArcLengthAndAngle => "Arc Length and Angle",
        }
    }
}

impl fmt::Display for BendMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Which side(s) of the bend line deform while bending the part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BendSide {
    /// Bend the positive-perpendicular side of the bend line while holding the other side fixed.
    #[default]
    First,
    /// Bend the negative-perpendicular side of the bend line while holding the first side fixed.
    Second,
    /// Bend both sides symmetrically by half the bend angle.
    Both,
}

impl BendSide {
    /// Ordered Side options shown in the Bend Part Properties panel.
    pub const ALL: [Self; 3] = [Self::First, Self::Second, Self::Both];

    /// Display label for the Side selector button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::First => "Side 1",
            Self::Second => "Side 2",
            Self::Both => "Both Sides",
        }
    }
}

impl fmt::Display for BendSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Bend direction relative to the bend-line sketch plane normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BendDirection {
    /// Bend toward the positive sketch plane normal.
    #[default]
    Up,
    /// Bend toward the negative sketch plane normal.
    Down,
}

impl BendDirection {
    /// Ordered Direction options shown in the Bend Part Properties panel.
    pub const ALL: [Self; 2] = [Self::Up, Self::Down];

    /// Display label for the Direction selector button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Up => "Direction 1",
            Self::Down => "Direction 2",
        }
    }
}

impl fmt::Display for BendDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

const fn default_bend_minimum() -> bool {
    true
}

/// Persisted Part Modify Bend Part recipe (Part program version 85, source version 75).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BendPartRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub sketch: DocumentSketchId,
    pub line_entity: SketchEntityId,
    #[serde(default)]
    pub method: BendMethod,
    /// Bend radius in internal model units (cm).
    pub radius_cm: f64,
    /// Bend angle in radians.
    pub angle_rad: f64,
    /// Bend arc length in internal model units (cm).
    pub arc_length_cm: f64,
    #[serde(default)]
    pub side: BendSide,
    #[serde(default)]
    pub direction: BendDirection,
    #[serde(default = "default_bend_minimum")]
    pub bend_minimum: bool,
}

/// Validated authored Bend Part definition.
#[derive(Clone, Debug, PartialEq)]
pub struct BendPartDefinition {
    recipe: BendPartRecipe,
    body_source: FeatureId,
    radius_cm: f64,
    angle_rad: f64,
    arc_length_cm: f64,
}

/// Resolved Bend Part inputs in model coordinates ready for Martensite B-rep evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedBendPart {
    pub line_start: [f64; 3],
    pub line_end: [f64; 3],
    pub plane_normal: [f64; 3],
    pub radius_cm: f64,
    pub angle_rad: f64,
    pub side: BendSide,
    pub direction: BendDirection,
    pub bend_minimum: bool,
}

const MAX_BEND_ANGLE_RAD: f64 = 2.0 * PI - 1e-4;

impl BendPartDefinition {
    /// Validate and construct a Bend Part definition from its serialized recipe.
    /// Example: `BendPartDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: BendPartRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "bend part recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (_, body_source) = reference_identity(&recipe.body, 4, "bend part body")?;
        if recipe.sketch.0 == 0 || recipe.line_entity.0 == 0 {
            return Err(format!(
                "bend part sketch {:?}, line {:?}: expected nonzero sketch and line entity ids",
                recipe.sketch, recipe.line_entity
            ));
        }
        let (radius_cm, angle_rad, arc_length_cm) = resolve_parameters(
            recipe.method,
            recipe.radius_cm,
            recipe.angle_rad,
            recipe.arc_length_cm,
        )?;
        Ok(Self {
            recipe,
            body_source,
            radius_cm,
            angle_rad,
            arc_length_cm,
        })
    }

    /// Copy the serializable recipe; example: `definition.recipe()`.
    pub fn recipe(&self) -> BendPartRecipe {
        self.recipe.clone()
    }

    /// Borrow the target body reference key; example: `definition.body()`.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Producer feature of the target body; example: `definition.body_source()`.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Bend line sketch identifier; example: `definition.sketch()`.
    pub fn sketch(&self) -> DocumentSketchId {
        self.recipe.sketch
    }

    /// Bend line entity identifier inside `sketch()`; example: `definition.line_entity()`.
    pub fn line_entity(&self) -> SketchEntityId {
        self.recipe.line_entity
    }

    /// Active parameter method; example: `definition.method()`.
    pub fn method(&self) -> BendMethod {
        self.recipe.method
    }

    /// Effective bend radius in cm; example: `definition.radius_cm()`.
    pub fn radius_cm(&self) -> f64 {
        self.radius_cm
    }

    /// Effective bend angle in radians; example: `definition.angle_rad()`.
    pub fn angle_rad(&self) -> f64 {
        self.angle_rad
    }

    /// Effective bend arc length in cm; example: `definition.arc_length_cm()`.
    pub fn arc_length_cm(&self) -> f64 {
        self.arc_length_cm
    }

    /// Selected bend side; example: `definition.side()`.
    pub fn side(&self) -> BendSide {
        self.recipe.side
    }

    /// Selected bend direction; example: `definition.direction()`.
    pub fn direction(&self) -> BendDirection {
        self.recipe.direction
    }

    /// Whether Bend Minimum is enabled; example: `definition.bend_minimum()`.
    pub fn bend_minimum(&self) -> bool {
        self.recipe.bend_minimum
    }

    /// Attribute all read dependencies; example: `definition.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        FeatureReadFootprint::new(
            [
                FeatureReadKey::Feature(self.body_source),
                FeatureReadKey::Sketch(self.recipe.sketch.0),
            ],
            false,
        )
    }
}

fn require_positive(value: f64, label: &str) -> Result<f64, String> {
    if !value.is_finite() || value <= 1e-6 {
        return Err(format!(
            "bend part {label} {value}: expected a finite value > 1e-6"
        ));
    }
    Ok(value)
}

fn require_angle(value: f64) -> Result<f64, String> {
    if !value.is_finite() || value <= 1e-6 || value >= MAX_BEND_ANGLE_RAD {
        return Err(format!(
            "bend part angle {value} rad: expected a finite angle in (0, 2*pi)"
        ));
    }
    Ok(value)
}

fn resolve_parameters(
    method: BendMethod,
    radius_cm: f64,
    angle_rad: f64,
    arc_length_cm: f64,
) -> Result<(f64, f64, f64), String> {
    match method {
        BendMethod::RadiusAndAngle => {
            let r = require_positive(radius_cm, "radius_cm")?;
            let a = require_angle(angle_rad)?;
            Ok((r, a, r * a))
        }
        BendMethod::RadiusAndArcLength => {
            let r = require_positive(radius_cm, "radius_cm")?;
            let s = require_positive(arc_length_cm, "arc_length_cm")?;
            let a = require_angle(s / r)?;
            Ok((r, a, s))
        }
        BendMethod::ArcLengthAndAngle => {
            let s = require_positive(arc_length_cm, "arc_length_cm")?;
            let a = require_angle(angle_rad)?;
            let r = require_positive(s / a, "derived radius_cm")?;
            Ok((r, a, s))
        }
    }
}

/// Restore a serialized Bend Part recipe into the shared Part feature enum.
pub(crate) fn restore_definition(
    recipe: BendPartRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    BendPartDefinition::from_recipe(recipe)
        .map(|definition| WorkPlaneDefinition::BendPart(Box::new(definition)))
        .map_err(WorkPlaneError::BodyReference)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::part::PartFeatureDefinition;
    use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
    use crate::identity::{DocumentGuid, SemanticReferenceName};
    use std::f64::consts::FRAC_PI_2;

    fn body_key(doc: DocumentGuid) -> Vec<u8> {
        SemanticReferenceName::new(doc, 1, 4, "extrude", "body", &[1])
            .unwrap()
            .encode()
            .unwrap()
    }

    #[test]
    fn bend_part_validates_all_methods_and_roundtrips_v75_v85() {
        let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
        let base = BendPartRecipe {
            version: 1,
            body: body_key(doc),
            sketch: DocumentSketchId(2),
            line_entity: SketchEntityId(3),
            method: BendMethod::RadiusAndAngle,
            radius_cm: 1.0,
            angle_rad: FRAC_PI_2,
            arc_length_cm: FRAC_PI_2,
            side: BendSide::First,
            direction: BendDirection::Up,
            bend_minimum: true,
        };
        let def = BendPartDefinition::from_recipe(base.clone()).unwrap();
        assert!((def.radius_cm() - 1.0).abs() < 1e-12);
        assert!((def.angle_rad() - FRAC_PI_2).abs() < 1e-12);
        assert!((def.arc_length_cm() - FRAC_PI_2).abs() < 1e-12);
        assert!(
            def.reads()
                .keys()
                .contains(&FeatureReadKey::Feature(FeatureId(1)))
        );
        assert!(def.reads().keys().contains(&FeatureReadKey::Sketch(2)));

        let from_arc = BendPartDefinition::from_recipe(BendPartRecipe {
            method: BendMethod::RadiusAndArcLength,
            angle_rad: 0.0,
            ..base.clone()
        })
        .unwrap();
        assert!((from_arc.angle_rad() - FRAC_PI_2).abs() < 1e-12);

        let from_arc_angle = BendPartDefinition::from_recipe(BendPartRecipe {
            method: BendMethod::ArcLengthAndAngle,
            radius_cm: 0.0,
            ..base.clone()
        })
        .unwrap();
        assert!((from_arc_angle.radius_cm() - 1.0).abs() < 1e-12);

        for bad in [
            BendPartRecipe {
                version: 2,
                ..base.clone()
            },
            BendPartRecipe {
                sketch: DocumentSketchId(0),
                ..base.clone()
            },
            BendPartRecipe {
                line_entity: SketchEntityId(0),
                ..base.clone()
            },
            BendPartRecipe {
                radius_cm: 0.0,
                ..base.clone()
            },
            BendPartRecipe {
                angle_rad: 0.0,
                ..base.clone()
            },
            BendPartRecipe {
                angle_rad: 2.0 * PI,
                ..base.clone()
            },
        ] {
            assert!(BendPartDefinition::from_recipe(bad).is_err());
        }

        let wrapped = PartFeatureDefinition::BendPart(Box::new(def));
        assert_eq!(wrapped.kind(), "bend-part");
        let recipe: WorkPlaneRecipe = wrapped.recipe();
        assert_eq!(recipe.version, 75);
        let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
        assert_eq!(restored, wrapped);
    }
}
