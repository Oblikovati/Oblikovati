// SPDX-License-Identifier: GPL-2.0-only
//! Typed geometry references and selector acceptance rules for assembly constraints.
use serde::{Deserialize, Serialize};

/// Typed geometry reference accepted by assembly constraints.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssemblyConstraintRef {
    AssemblyOriginPlane(String),
    AssemblyOriginAxis(String),
    AssemblyOriginCenterPoint,
    AssemblyWorkPlane {
        name: String,
        offset_mm: f64,
    },
    AssemblyUcs {
        name: String,
        origin: [f64; 3],
        x_dir: [f64; 3],
        y_dir: [f64; 3],
        z_dir: [f64; 3],
    },
    OccurrenceOriginPlane {
        occurrence: String,
        plane: String,
    },
    OccurrenceOriginAxis {
        occurrence: String,
        axis: String,
    },
    OccurrenceOriginCenterPoint {
        occurrence: String,
    },
    OccurrenceUcs {
        occurrence: String,
        name: String,
        origin: [f64; 3],
        x_dir: [f64; 3],
        y_dir: [f64; 3],
        z_dir: [f64; 3],
    },
    OccurrencePlanarFace {
        occurrence: String,
        face_id: String,
        normal: [f64; 3],
        origin: [f64; 3],
    },
    OccurrenceCurvedFace {
        occurrence: String,
        face_id: String,
        axis: [f64; 3],
        center: [f64; 3],
        radius: f64,
    },
    OccurrenceCircularEdge {
        occurrence: String,
        edge_id: String,
        center: [f64; 3],
        axis: [f64; 3],
        radius: f64,
    },
    OccurrenceStraightEdge {
        occurrence: String,
        edge_id: String,
        start: [f64; 3],
        end: [f64; 3],
    },
}

impl AssemblyConstraintRef {
    /// Name of the referenced occurrence, or `None` for assembly-root geometry.
    /// Example: `reference.occurrence_name()`.
    pub fn occurrence_name(&self) -> Option<&str> {
        match self {
            Self::AssemblyOriginPlane(_)
            | Self::AssemblyOriginAxis(_)
            | Self::AssemblyOriginCenterPoint
            | Self::AssemblyWorkPlane { .. }
            | Self::AssemblyUcs { .. } => None,
            Self::OccurrenceOriginPlane { occurrence, .. }
            | Self::OccurrenceOriginAxis { occurrence, .. }
            | Self::OccurrenceOriginCenterPoint { occurrence }
            | Self::OccurrenceUcs { occurrence, .. }
            | Self::OccurrencePlanarFace { occurrence, .. }
            | Self::OccurrenceCurvedFace { occurrence, .. }
            | Self::OccurrenceCircularEdge { occurrence, .. }
            | Self::OccurrenceStraightEdge { occurrence, .. } => Some(occurrence.as_str()),
        }
    }

    /// Whether this reference is a plane (origin, work, or planar face).
    pub fn is_planar(&self) -> bool {
        matches!(
            self,
            Self::AssemblyOriginPlane(_)
                | Self::AssemblyWorkPlane { .. }
                | Self::OccurrenceOriginPlane { .. }
                | Self::OccurrencePlanarFace { .. }
        )
    }
}
