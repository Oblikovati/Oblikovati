// SPDX-License-Identifier: GPL-2.0-only
//! Typed geometry references and selector acceptance rules for assembly constraints.
use serde::{Deserialize, Serialize};

/// Orthonormal coordinate frame carried by a User Coordinate System reference.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UcsFrame {
    pub origin: [f64; 3],
    pub x_dir: [f64; 3],
    pub y_dir: [f64; 3],
    pub z_dir: [f64; 3],
}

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

    /// Short display label for browser and inspector summaries.
    /// Example: `reference.summary_label()`.
    pub fn summary_label(&self) -> String {
        match self {
            Self::AssemblyOriginPlane(plane) => format!("Assembly {plane}"),
            Self::AssemblyOriginAxis(axis) => format!("Assembly {axis}"),
            Self::AssemblyOriginCenterPoint => "Assembly Center Point".into(),
            Self::AssemblyWorkPlane { name, .. } => name.clone(),
            Self::AssemblyUcs { name, .. } => format!("Assembly {name}"),
            Self::OccurrenceOriginPlane { occurrence, plane } => format!("{occurrence} {plane}"),
            Self::OccurrenceOriginAxis { occurrence, axis } => format!("{occurrence} {axis}"),
            Self::OccurrenceOriginCenterPoint { occurrence } => {
                format!("{occurrence} Center Point")
            }
            Self::OccurrenceUcs {
                occurrence, name, ..
            } => format!("{occurrence} {name}"),
            Self::OccurrencePlanarFace {
                occurrence,
                face_id,
                ..
            }
            | Self::OccurrenceCurvedFace {
                occurrence,
                face_id,
                ..
            } => format!("{occurrence} {face_id}"),
            Self::OccurrenceCircularEdge {
                occurrence,
                edge_id,
                ..
            }
            | Self::OccurrenceStraightEdge {
                occurrence,
                edge_id,
                ..
            } => format!("{occurrence} {edge_id}"),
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

    /// Whether this reference is an axis or straight edge vector.
    pub fn is_linear_vector(&self) -> bool {
        matches!(
            self,
            Self::AssemblyOriginAxis(_)
                | Self::OccurrenceOriginAxis { .. }
                | Self::OccurrenceStraightEdge { .. }
        )
    }

    /// Whether this reference is an assembly or occurrence User Coordinate System.
    pub fn is_ucs(&self) -> bool {
        matches!(self, Self::AssemblyUcs { .. } | Self::OccurrenceUcs { .. })
    }

    /// Extract the UCS name and local orthonormal frame when this reference is a UCS.
    pub fn ucs_info(&self) -> Option<(&str, UcsFrame)> {
        match self {
            Self::AssemblyUcs {
                name,
                origin,
                x_dir,
                y_dir,
                z_dir,
            }
            | Self::OccurrenceUcs {
                name,
                origin,
                x_dir,
                y_dir,
                z_dir,
                ..
            } => Some((
                name.as_str(),
                UcsFrame {
                    origin: *origin,
                    x_dir: *x_dir,
                    y_dir: *y_dir,
                    z_dir: *z_dir,
                },
            )),
            _ => None,
        }
    }
}
