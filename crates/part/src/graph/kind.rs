// SPDX-License-Identifier: GPL-2.0-only
//! Exhaustive Part feature and datum kinds (`PartFeatureKind`) and scalar/boolean primitives.

use oblikovati_foundation::{DomainError, ParameterId};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};

/// Exhaustive classification of every Part solid, modify, pattern, datum, and extended feature.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum PartFeatureKind {
    // Sketched Solid / Surface Features
    Extrude,
    Revolve,
    Sweep,
    Loft,
    // Modify & Body Features
    Fillet,
    Chamfer,
    Hole,
    Shell,
    MoveBody,
    DeleteBody,
    Combine,
    Draft,
    Split,
    ThickenOffset,
    // Pattern & Symmetry Features
    Mirror,
    RectangularPattern,
    CircularPattern,
    // Work Features (Datums)
    WorkPlane,
    WorkAxis,
    WorkPoint,
    // Extended / Legacy-Preserved Part Features
    Extended(ExtendedFeatureKind),
}

/// Extended Part feature kinds preserved losslessly across `.opd` v2..v88 fixtures.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ExtendedFeatureKind {
    Coil,
    Emboss,
    Rib,
    Decal,
    DerivedPart,
    ImportedModel,
    Unwrap,
    Slot,
    CopyObject,
    DirectEdit,
    Thread,
    DeleteFace,
    ReplaceFace,
    Stitch,
    Sculpt,
    SurfaceTrim,
    Mark,
    Finish,
    IMate,
    ExtendSurface,
    BoundaryPatch,
    RuledSurface,
    FitMeshFace,
    BendPart,
    Freeform,
    NonParametricBase,
    Surfacing,
    RepairBodies,
    Simplify,
    SketchDrivenPattern,
    Ucs,
}

impl PartFeatureKind {
    /// Canonical stable vocabulary label for diagnostics and browser nodes.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Extrude => "extrude",
            Self::Revolve => "revolve",
            Self::Sweep => "sweep",
            Self::Loft => "loft",
            Self::Fillet => "fillet",
            Self::Chamfer => "chamfer",
            Self::Hole => "hole",
            Self::Shell => "shell",
            Self::MoveBody => "move-body",
            Self::DeleteBody => "delete-body",
            Self::Combine => "combine",
            Self::Draft => "draft",
            Self::Split => "split",
            Self::ThickenOffset => "thicken-offset",
            Self::Mirror => "mirror",
            Self::RectangularPattern => "rectangular-pattern",
            Self::CircularPattern => "circular-pattern",
            Self::WorkPlane => "work-plane",
            Self::WorkAxis => "work-axis",
            Self::WorkPoint => "work-point",
            Self::Extended(_) => "extended",
        }
    }

    /// True when this feature produces a datum frame, axis, or point rather than a solid body.
    pub const fn is_datum(self) -> bool {
        matches!(self, Self::WorkPlane | Self::WorkAxis | Self::WorkPoint)
    }
}

/// Solid Boolean operation applied when combining a new tool solid with an existing Part body.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum BooleanOp {
    #[default]
    NewBody,
    Join,
    Cut,
    Intersect,
}

/// Authored scalar value: either a literal working-unit constant or a bound `ParameterId`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum ScalarExpr {
    Constant(f64),
    Parameter(ParameterId),
}

impl ScalarExpr {
    /// Resolve this scalar to working units (`cm` for length, `rad` for angle).
    pub fn resolve(self, parameters: &ParameterSheet) -> Result<f64, DomainError> {
        match self {
            Self::Constant(v) if v.is_finite() => Ok(v),
            Self::Constant(v) => Err(DomainError::Validation {
                subject: "ScalarExpr".into(),
                expected: format!("finite scalar, got {v}"),
            }),
            Self::Parameter(id) => resolve_parameter(parameters, id),
        }
    }

    /// Optional referenced parameter ID for dependency tracking.
    pub const fn parameter_id(self) -> Option<ParameterId> {
        match self {
            Self::Constant(_) => None,
            Self::Parameter(id) => Some(id),
        }
    }
}

fn resolve_parameter(parameters: &ParameterSheet, id: ParameterId) -> Result<f64, DomainError> {
    let state = parameters
        .get(id.raw())
        .ok_or_else(|| DomainError::Validation {
            subject: format!("Parameter({id})"),
            expected: "existing numeric parameter".into(),
        })?;
    let value = match state.last_good_value {
        Some(oblikovati_parameters::ParameterValue::Numeric(q)) => q.value,
        _ => {
            return Err(DomainError::Validation {
                subject: format!("Parameter({id})"),
                expected: "resolved numeric parameter value".into(),
            });
        }
    };
    if !value.is_finite() {
        return Err(DomainError::Validation {
            subject: format!("Parameter({id})"),
            expected: format!("finite numeric value, got {value}"),
        });
    }
    Ok(value)
}
