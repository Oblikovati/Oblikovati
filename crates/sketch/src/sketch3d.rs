// SPDX-License-Identifier: GPL-2.0-only
//! Parametric `Sketch3D` aggregate for 3D space curves, splines, and projected geometry.

use crate::{error::SketchError, sketch2d::SketchId};
use serde::{Deserialize, Serialize};

/// One 3D curve or control point owned by a [`Sketch3D`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum Sketch3DEntity {
    Point {
        id: u64,
        position: [f64; 3],
    },
    Line {
        id: u64,
        start: [f64; 3],
        end: [f64; 3],
    },
    Spline {
        id: u64,
        points: Vec<[f64; 3]>,
        closed: bool,
    },
}

/// Parametric 3D sketch owning 3D space curves and control points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sketch3D {
    id: SketchId,
    name: String,
    next_id: u64,
    entities: Vec<Sketch3DEntity>,
}

impl Sketch3D {
    /// Create a new empty 3D sketch.
    pub fn new(id: SketchId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            next_id: 1,
            entities: Vec::new(),
        }
    }

    /// Return this 3D sketch's identifier.
    pub fn id(&self) -> SketchId {
        self.id
    }

    /// Return this 3D sketch's display name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the total number of authored 3D entities.
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Add a 3D point and return its allocated identifier.
    pub fn add_point(&mut self, position: [f64; 3]) -> Result<u64, SketchError> {
        require_finite_3d(position, "3D point")?;
        let id = self.allocate_id();
        self.entities.push(Sketch3DEntity::Point { id, position });
        Ok(id)
    }

    /// Add a non-degenerate 3D line segment and return its allocated identifier.
    pub fn add_line(&mut self, start: [f64; 3], end: [f64; 3]) -> Result<u64, SketchError> {
        require_finite_3d(start, "3D line start")?;
        require_finite_3d(end, "3D line end")?;
        if start == end {
            return Err(SketchError::Definition(
                "3D line requires distinct endpoints".into(),
            ));
        }
        let id = self.allocate_id();
        self.entities.push(Sketch3DEntity::Line { id, start, end });
        Ok(id)
    }

    /// Add a 3D space spline from at least two finite 3D points.
    pub fn add_spline(&mut self, points: Vec<[f64; 3]>, closed: bool) -> Result<u64, SketchError> {
        if points.len() < 2 {
            return Err(SketchError::Definition(
                "3D spline requires at least two points".into(),
            ));
        }
        for point in &points {
            require_finite_3d(*point, "3D spline point")?;
        }
        let id = self.allocate_id();
        self.entities
            .push(Sketch3DEntity::Spline { id, points, closed });
        Ok(id)
    }

    /// Compute total polyline length across all 3D lines and splines.
    pub fn total_curve_length(&self) -> f64 {
        self.entities.iter().map(entity_length).sum()
    }

    fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

fn entity_length(entity: &Sketch3DEntity) -> f64 {
    match entity {
        Sketch3DEntity::Point { .. } => 0.0,
        Sketch3DEntity::Line { start, end, .. } => dist3(*start, *end),
        Sketch3DEntity::Spline { points, closed, .. } => polyline_length(points, *closed),
    }
}

fn polyline_length(points: &[[f64; 3]], closed: bool) -> f64 {
    let open: f64 = points.windows(2).map(|w| dist3(w[0], w[1])).sum();
    if closed && points.len() > 2 {
        open + dist3(points[points.len() - 1], points[0])
    } else {
        open
    }
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1]).hypot(b[2] - a[2])
}

fn require_finite_3d(point: [f64; 3], label: &str) -> Result<(), SketchError> {
    if !point.iter().all(|v| v.is_finite()) {
        return Err(SketchError::Definition(format!(
            "{label} {point:?}: expected finite 3D coordinates"
        )));
    }
    Ok(())
}
