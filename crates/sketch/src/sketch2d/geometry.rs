// SPDX-License-Identifier: GPL-2.0-only
//! Canonical 2D sketch identifiers, geometric entities, and constraint definitions.

use serde::{Deserialize, Serialize};

/// Stable opaque identifier for a 2D or 3D sketch inside a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SketchId(pub u64);

/// One 2D parametric entity stored inside a [`crate::Sketch2D`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SketchEntity {
    Point {
        id: u64,
        position: [f64; 2],
        construction: bool,
    },
    Line {
        id: u64,
        start: u64,
        end: u64,
        construction: bool,
    },
    Circle {
        id: u64,
        center: u64,
        radius: f64,
        construction: bool,
    },
    Arc {
        id: u64,
        center: u64,
        start: u64,
        end: u64,
        radius: f64,
        construction: bool,
    },
    Ellipse {
        id: u64,
        center: u64,
        major_radius: f64,
        minor_radius: f64,
        rotation_radians: f64,
        construction: bool,
    },
    Spline {
        id: u64,
        control_points: Vec<[f64; 2]>,
        closed: bool,
        construction: bool,
    },
    Text {
        id: u64,
        anchor: [f64; 2],
        content: String,
        font_family: String,
        height: f64,
    },
    BlockInstance {
        id: u64,
        block_name: String,
        origin: [f64; 2],
        rotation_radians: f64,
    },
}

impl SketchEntity {
    /// Return this entity's unique numeric identifier within its owning sketch.
    pub fn id(&self) -> u64 {
        match self {
            Self::Point { id, .. }
            | Self::Line { id, .. }
            | Self::Circle { id, .. }
            | Self::Arc { id, .. }
            | Self::Ellipse { id, .. }
            | Self::Spline { id, .. }
            | Self::Text { id, .. }
            | Self::BlockInstance { id, .. } => *id,
        }
    }

    /// Report whether this entity is marked as construction geometry.
    pub fn is_construction(&self) -> bool {
        match self {
            Self::Point { construction, .. }
            | Self::Line { construction, .. }
            | Self::Circle { construction, .. }
            | Self::Arc { construction, .. }
            | Self::Ellipse { construction, .. }
            | Self::Spline { construction, .. } => *construction,
            Self::Text { .. } | Self::BlockInstance { .. } => false,
        }
    }
}

/// One geometric or dimensional constraint stored inside a [`crate::Sketch2D`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SketchConstraint {
    Coincident {
        id: u64,
        first_point: u64,
        second_point: u64,
    },
    Collinear {
        id: u64,
        first_line: u64,
        second_line: u64,
    },
    Concentric {
        id: u64,
        first_curve: u64,
        second_curve: u64,
    },
    Equal {
        id: u64,
        first_entity: u64,
        second_entity: u64,
    },
    Fix {
        id: u64,
        point: u64,
        position: [f64; 2],
    },
    Horizontal {
        id: u64,
        first_point: u64,
        second_point: u64,
    },
    Vertical {
        id: u64,
        first_point: u64,
        second_point: u64,
    },
    Parallel {
        id: u64,
        first_line: u64,
        second_line: u64,
    },
    Perpendicular {
        id: u64,
        first_line: u64,
        second_line: u64,
    },
    Tangent {
        id: u64,
        line: u64,
        circle: u64,
    },
    DistanceDimension {
        id: u64,
        first_point: u64,
        second_point: u64,
        value: f64,
        parameter_id: Option<u64>,
        driven: bool,
    },
}

impl SketchConstraint {
    /// Return this constraint's unique numeric identifier within its owning sketch.
    pub fn id(&self) -> u64 {
        match self {
            Self::Coincident { id, .. }
            | Self::Collinear { id, .. }
            | Self::Concentric { id, .. }
            | Self::Equal { id, .. }
            | Self::Fix { id, .. }
            | Self::Horizontal { id, .. }
            | Self::Vertical { id, .. }
            | Self::Parallel { id, .. }
            | Self::Perpendicular { id, .. }
            | Self::Tangent { id, .. }
            | Self::DistanceDimension { id, .. } => *id,
        }
    }
}
