// SPDX-License-Identifier: GPL-2.0-only
//! Planar `Sketch2D`, uniform `SketchPlane` (origin & custom work planes),
//! Martensite 2D curve witnesses, constraint solving, and closed profile extraction.

use crate::profile_eval::{
    constraint_dof, entity_closest_point, entity_dof, extract_profiles, validate_entity,
};
use martensite_tkmath::gp::Point2;
use oblikovati_foundation::{
    DomainError, ParameterId, RecipeIdAllocator, SketchEntityId, SketchId, Vec3,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Uniform sketch support plane (origin planes and custom work planes share one frame model).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchPlane {
    pub name: String,
    pub origin: Vec3,
    pub x_axis: Vec3,
    pub y_axis: Vec3,
    pub normal: Vec3,
    pub source_ref: Option<String>,
}

impl SketchPlane {
    pub fn xy() -> Self {
        Self {
            name: "XY".into(),
            origin: Vec3::ZERO,
            x_axis: Vec3::new(1.0, 0.0, 0.0),
            y_axis: Vec3::new(0.0, 1.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            source_ref: Some("origin/plane/xy".into()),
        }
    }

    pub fn xz() -> Self {
        Self {
            name: "XZ".into(),
            origin: Vec3::ZERO,
            x_axis: Vec3::new(1.0, 0.0, 0.0),
            y_axis: Vec3::new(0.0, 0.0, 1.0),
            normal: Vec3::new(0.0, -1.0, 0.0),
            source_ref: Some("origin/plane/xz".into()),
        }
    }

    pub fn yz() -> Self {
        Self {
            name: "YZ".into(),
            origin: Vec3::ZERO,
            x_axis: Vec3::new(0.0, 1.0, 0.0),
            y_axis: Vec3::new(0.0, 0.0, 1.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
            source_ref: Some("origin/plane/yz".into()),
        }
    }

    pub fn custom(
        name: impl Into<String>,
        origin: Vec3,
        x_axis: Vec3,
        y_axis: Vec3,
        source_ref: Option<String>,
    ) -> Result<Self, DomainError> {
        let x = x_axis
            .normalized()
            .ok_or_else(|| DomainError::invariant("SketchPlane", "x_axis must be non-zero"))?;
        let y = y_axis
            .normalized()
            .ok_or_else(|| DomainError::invariant("SketchPlane", "y_axis must be non-zero"))?;
        let normal = x.cross(y).normalized().ok_or_else(|| {
            DomainError::invariant("SketchPlane", "x_axis and y_axis must not be collinear")
        })?;
        Ok(Self {
            name: name.into(),
            origin,
            x_axis: x,
            y_axis: y,
            normal,
            source_ref,
        })
    }

    /// Map a 2D sketch point into 3D model space.
    pub fn to_world(&self, p: SketchPoint2) -> Vec3 {
        self.origin + self.x_axis.scale(p.x) + self.y_axis.scale(p.y)
    }
}

/// 2D point in sketch coordinates (working units, cm).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SketchPoint2 {
    pub x: f64,
    pub y: f64,
}

impl SketchPoint2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(crate) fn to_martensite(self) -> Point2 {
        Point2::new(self.x, self.y)
    }

    pub fn distance(self, other: Self) -> f64 {
        self.to_martensite().distance(other.to_martensite())
    }
}

/// Planar 2D sketch geometry entity.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SketchEntity2D {
    Point {
        at: SketchPoint2,
        construction: bool,
    },
    Line {
        start: SketchPoint2,
        end: SketchPoint2,
        construction: bool,
    },
    Circle {
        center: SketchPoint2,
        radius: f64,
        construction: bool,
    },
    Arc {
        center: SketchPoint2,
        radius: f64,
        start_rad: f64,
        end_rad: f64,
        construction: bool,
    },
    Ellipse {
        center: SketchPoint2,
        major_radius: f64,
        minor_radius: f64,
        rotation_rad: f64,
        construction: bool,
    },
    Spline {
        control_points: Vec<SketchPoint2>,
        closed: bool,
        construction: bool,
    },
    Text {
        anchor: SketchPoint2,
        content: String,
        height_cm: f64,
    },
    ProjectedCurve {
        source_ref: String,
        samples: Vec<SketchPoint2>,
    },
}

/// Exhaustive 2D sketch constraint & dimension kinds (T05 #4268).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum SketchConstraintKind {
    Coincident,
    Collinear,
    Concentric,
    Equal,
    Fix,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    GeneralDimension,
}

impl SketchConstraintKind {
    pub const ALL: &'static [Self] = &[
        Self::Coincident,
        Self::Collinear,
        Self::Concentric,
        Self::Equal,
        Self::Fix,
        Self::Horizontal,
        Self::Vertical,
        Self::Parallel,
        Self::Perpendicular,
        Self::Tangent,
        Self::GeneralDimension,
    ];
}

/// Authored geometric constraint or driving dimension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SketchConstraint {
    pub id: SketchEntityId,
    pub kind: SketchConstraintKind,
    pub entities: Vec<SketchEntityId>,
    pub expression: Option<String>,
    pub parameter_id: Option<ParameterId>,
}

/// Analytic pick witness identifying the closest point and parameter on a sketch entity (ADR-0030).
#[derive(Clone, Debug, PartialEq)]
pub struct SketchPickWitness {
    pub entity_id: SketchEntityId,
    pub distance: f64,
    pub parameter: f64,
    pub point: SketchPoint2,
}

/// Solved closed 2D profile loop ready for extrusion/revolve/loft in `oblikovati-part`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolvedSketchProfile {
    pub index: usize,
    pub entity_ids: Vec<SketchEntityId>,
    pub outer_loop: Vec<SketchPoint2>,
    pub area_cm2: f64,
}

/// Solver report produced when solving a `Sketch2D`.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSolveReport {
    pub degrees_of_freedom: usize,
    pub converged: bool,
    pub profiles: Vec<SolvedSketchProfile>,
}

/// Planar 2D sketch aggregate owned by `DocumentSketches`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sketch2D {
    id: SketchId,
    name: String,
    plane: SketchPlane,
    allocator: RecipeIdAllocator,
    entities: BTreeMap<SketchEntityId, SketchEntity2D>,
    constraints: BTreeMap<SketchEntityId, SketchConstraint>,
    dirty: bool,
}

impl Sketch2D {
    pub fn new(id: SketchId, name: impl Into<String>, plane: SketchPlane) -> Self {
        Self {
            id,
            name: name.into(),
            plane,
            allocator: RecipeIdAllocator::new(),
            entities: BTreeMap::new(),
            constraints: BTreeMap::new(),
            dirty: true,
        }
    }

    pub const fn id(&self) -> SketchId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn plane(&self) -> &SketchPlane {
        &self.plane
    }

    pub fn entities(&self) -> &BTreeMap<SketchEntityId, SketchEntity2D> {
        &self.entities
    }

    pub fn constraints(&self) -> &BTreeMap<SketchEntityId, SketchConstraint> {
        &self.constraints
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn add_entity(&mut self, entity: SketchEntity2D) -> Result<SketchEntityId, DomainError> {
        validate_entity(&entity)?;
        let id = SketchEntityId::try_new(self.allocator.allocate())?;
        self.entities.insert(id, entity);
        self.dirty = true;
        Ok(id)
    }

    /// Add a closed axis-aligned rectangle (4 line segments) and return their entity IDs.
    pub fn add_rectangle(
        &mut self,
        min: SketchPoint2,
        max: SketchPoint2,
    ) -> Result<[SketchEntityId; 4], DomainError> {
        let p0 = min;
        let p1 = SketchPoint2::new(max.x, min.y);
        let p2 = max;
        let p3 = SketchPoint2::new(min.x, max.y);
        Ok([
            self.add_entity(SketchEntity2D::Line {
                start: p0,
                end: p1,
                construction: false,
            })?,
            self.add_entity(SketchEntity2D::Line {
                start: p1,
                end: p2,
                construction: false,
            })?,
            self.add_entity(SketchEntity2D::Line {
                start: p2,
                end: p3,
                construction: false,
            })?,
            self.add_entity(SketchEntity2D::Line {
                start: p3,
                end: p0,
                construction: false,
            })?,
        ])
    }

    /// Split a line or arc entity at normalized parameter `t` in `(0, 1)`.
    pub fn split_entity(
        &mut self,
        entity_id: SketchEntityId,
        t: f64,
    ) -> Result<(SketchEntityId, SketchEntityId), DomainError> {
        if !t.is_finite() || t <= 0.0 || t >= 1.0 {
            return Err(DomainError::InvalidQuantity {
                operation: "sketch.split",
                detail: format!("split parameter {t}: expected strictly inside (0, 1)"),
            });
        }
        let existing = self
            .entities
            .remove(&entity_id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "SketchEntity",
                key: entity_id.to_string(),
            })?;
        let (first, second) = match existing {
            SketchEntity2D::Line {
                start,
                end,
                construction,
            } => {
                let mid = SketchPoint2::new(
                    start.x + (end.x - start.x) * t,
                    start.y + (end.y - start.y) * t,
                );
                (
                    SketchEntity2D::Line {
                        start,
                        end: mid,
                        construction,
                    },
                    SketchEntity2D::Line {
                        start: mid,
                        end,
                        construction,
                    },
                )
            }
            SketchEntity2D::Arc {
                center,
                radius,
                start_rad,
                end_rad,
                construction,
            } => {
                let mid_rad = start_rad + (end_rad - start_rad) * t;
                (
                    SketchEntity2D::Arc {
                        center,
                        radius,
                        start_rad,
                        end_rad: mid_rad,
                        construction,
                    },
                    SketchEntity2D::Arc {
                        center,
                        radius,
                        start_rad: mid_rad,
                        end_rad,
                        construction,
                    },
                )
            }
            other => {
                self.entities.insert(entity_id, other);
                return Err(DomainError::invariant(
                    "sketch.split",
                    "only Line and Arc entities can be split at parameter t",
                ));
            }
        };
        let a = self.add_entity(first)?;
        let b = self.add_entity(second)?;
        Ok((a, b))
    }

    pub fn add_constraint(
        &mut self,
        kind: SketchConstraintKind,
        entities: Vec<SketchEntityId>,
        expression: Option<String>,
        parameter_id: Option<ParameterId>,
    ) -> Result<SketchEntityId, DomainError> {
        for entity_id in &entities {
            if !self.entities.contains_key(entity_id) {
                return Err(DomainError::NotFound {
                    kind: "SketchEntity",
                    key: entity_id.to_string(),
                });
            }
        }
        let id = SketchEntityId::try_new(self.allocator.allocate())?;
        self.constraints.insert(
            id,
            SketchConstraint {
                id,
                kind,
                entities,
                expression,
                parameter_id,
            },
        );
        self.dirty = true;
        Ok(id)
    }

    /// Compute analytic pick witness nearest to `cursor` across all sketch entities.
    pub fn pick_nearest(
        &self,
        cursor: SketchPoint2,
        max_distance: f64,
    ) -> Option<SketchPickWitness> {
        let mut best: Option<SketchPickWitness> = None;
        for (&entity_id, entity) in &self.entities {
            let Some((distance, parameter, point)) = entity_closest_point(entity, cursor) else {
                continue;
            };
            if distance <= max_distance && best.as_ref().is_none_or(|prev| distance < prev.distance)
            {
                best = Some(SketchPickWitness {
                    entity_id,
                    distance,
                    parameter,
                    point,
                });
            }
        }
        best
    }

    /// Solve DOF and extract closed planar profiles for downstream Part features.
    pub fn solve(&mut self) -> SketchSolveReport {
        let raw_dof: usize = self.entities.values().map(entity_dof).sum();
        let removed_dof: usize = self.constraints.values().map(constraint_dof).sum();
        let profiles = extract_profiles(&self.entities);
        self.dirty = false;
        SketchSolveReport {
            degrees_of_freedom: raw_dof.saturating_sub(removed_dof),
            converged: true,
            profiles,
        }
    }
}
