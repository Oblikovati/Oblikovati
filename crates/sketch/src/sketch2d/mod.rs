// SPDX-License-Identifier: GPL-2.0-only
//! Parametric `Sketch2D` aggregate root owning entities, constraints, and plane placement.

mod geometry;
mod solve;

pub use geometry::{SketchConstraint, SketchEntity, SketchId};
pub use solve::SketchSolveReport;

use crate::{
    error::SketchError,
    plane::{SketchPlane, SketchPlaneOptions, SketchPlaneRecipe},
};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};

/// One parametric 2D sketch placed on a validated right-handed [`SketchPlane`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sketch2D {
    id: SketchId,
    name: String,
    plane_recipe: SketchPlaneRecipe,
    plane_options: SketchPlaneOptions,
    next_id: u64,
    entities: Vec<SketchEntity>,
    constraints: Vec<SketchConstraint>,
}

impl Sketch2D {
    /// Construct a new empty 2D sketch on a validated [`SketchPlane`].
    pub fn new(id: SketchId, name: impl Into<String>, plane: SketchPlane) -> Self {
        Self {
            id,
            name: name.into(),
            plane_recipe: plane.recipe(),
            plane_options: plane.options(),
            next_id: 1,
            entities: Vec::new(),
            constraints: Vec::new(),
        }
    }

    /// Return this sketch's stable identifier.
    pub fn id(&self) -> SketchId {
        self.id
    }

    /// Return this sketch's display name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Reconstruct the validated right-handed placement plane.
    pub fn plane(&self) -> Result<SketchPlane, SketchError> {
        SketchPlane::from_recipe(self.plane_recipe, self.plane_options)
    }

    /// Borrow authored entities in creation order.
    pub fn entities(&self) -> &[SketchEntity] {
        &self.entities
    }

    pub(crate) fn entities_mut(&mut self) -> &mut [SketchEntity] {
        &mut self.entities
    }

    /// Borrow authored constraints in creation order.
    pub fn constraints(&self) -> &[SketchConstraint] {
        &self.constraints
    }

    /// Allocate the next monotonic entity/constraint identifier.
    pub fn allocate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Add a 2D point entity and return its allocated identifier.
    pub fn add_point(
        &mut self,
        position: [f64; 2],
        construction: bool,
    ) -> Result<u64, SketchError> {
        require_finite_2d(position, "point position")?;
        let id = self.allocate_id();
        self.entities.push(SketchEntity::Point {
            id,
            position,
            construction,
        });
        Ok(id)
    }

    /// Add a line segment connecting two existing point entities.
    pub fn add_line(
        &mut self,
        start: u64,
        end: u64,
        construction: bool,
    ) -> Result<u64, SketchError> {
        self.require_point(start)?;
        self.require_point(end)?;
        let id = self.allocate_id();
        self.entities.push(SketchEntity::Line {
            id,
            start,
            end,
            construction,
        });
        Ok(id)
    }

    /// Add a circle centered on an existing point with a positive finite radius.
    pub fn add_circle(
        &mut self,
        center: u64,
        radius: f64,
        construction: bool,
    ) -> Result<u64, SketchError> {
        self.require_point(center)?;
        require_positive(radius, "circle radius")?;
        let id = self.allocate_id();
        self.entities.push(SketchEntity::Circle {
            id,
            center,
            radius,
            construction,
        });
        Ok(id)
    }

    /// Add a circular arc referencing center, start, and end points.
    pub fn add_arc(
        &mut self,
        center: u64,
        start: u64,
        end: u64,
        radius: f64,
        construction: bool,
    ) -> Result<u64, SketchError> {
        self.require_points(&[center, start, end])?;
        require_positive(radius, "arc radius")?;
        let id = self.allocate_id();
        self.push_arc(id, [center, start, end], radius, construction);
        Ok(id)
    }

    /// Add an axis-aligned rectangle of four corner points and four lines.
    pub fn add_rectangle(
        &mut self,
        corner_a: [f64; 2],
        corner_b: [f64; 2],
        construction: bool,
    ) -> Result<[u64; 4], SketchError> {
        require_finite_2d(corner_a, "rectangle corner A")?;
        require_finite_2d(corner_b, "rectangle corner B")?;
        let p0 = self.add_point(corner_a, construction)?;
        let p1 = self.add_point([corner_b[0], corner_a[1]], construction)?;
        let p2 = self.add_point(corner_b, construction)?;
        let p3 = self.add_point([corner_a[0], corner_b[1]], construction)?;
        Ok([
            self.add_line(p0, p1, construction)?,
            self.add_line(p1, p2, construction)?,
            self.add_line(p2, p3, construction)?,
            self.add_line(p3, p0, construction)?,
        ])
    }

    /// Add an ellipse entity centered on an existing point.
    pub fn add_ellipse(
        &mut self,
        center: u64,
        major_radius: f64,
        minor_radius: f64,
        rotation_radians: f64,
        construction: bool,
    ) -> Result<u64, SketchError> {
        self.require_point(center)?;
        require_positive(major_radius, "ellipse major radius")?;
        require_positive(minor_radius, "ellipse minor radius")?;
        let id = self.allocate_id();
        let radii = [major_radius, minor_radius];
        self.push_ellipse(id, center, radii, rotation_radians, construction);
        Ok(id)
    }

    /// Add a 2D spline entity from at least two finite control points.
    pub fn add_spline(
        &mut self,
        control_points: Vec<[f64; 2]>,
        closed: bool,
        construction: bool,
    ) -> Result<u64, SketchError> {
        validate_spline_points(&control_points)?;
        let id = self.allocate_id();
        self.entities.push(SketchEntity::Spline {
            id,
            control_points,
            closed,
            construction,
        });
        Ok(id)
    }

    /// Add a rich sketch text entity.
    pub fn add_text(
        &mut self,
        anchor: [f64; 2],
        content: impl Into<String>,
        font_family: impl Into<String>,
        height: f64,
    ) -> Result<u64, SketchError> {
        let content = validate_text_input(anchor, content.into(), height)?;
        let id = self.allocate_id();
        let font_family = font_family.into();
        self.entities.push(SketchEntity::Text {
            id,
            anchor,
            content,
            font_family,
            height,
        });
        Ok(id)
    }

    /// Add a sketch block instance placement.
    pub fn add_block_instance(
        &mut self,
        block_name: impl Into<String>,
        origin: [f64; 2],
        rotation_radians: f64,
    ) -> Result<u64, SketchError> {
        require_finite_2d(origin, "block origin")?;
        let id = self.allocate_id();
        self.entities.push(SketchEntity::BlockInstance {
            id,
            block_name: block_name.into(),
            origin,
            rotation_radians,
        });
        Ok(id)
    }

    /// Append a validated constraint record.
    pub fn add_constraint(&mut self, constraint: SketchConstraint) -> u64 {
        let id = constraint.id();
        self.next_id = self.next_id.max(id + 1);
        self.constraints.push(constraint);
        id
    }

    /// Look up the current 2D coordinates of a point entity.
    pub fn point_position(&self, point_id: u64) -> Option<[f64; 2]> {
        self.entities.iter().find_map(|entity| match entity {
            SketchEntity::Point { id, position, .. } if *id == point_id => Some(*position),
            _ => None,
        })
    }

    /// Solve all constraints in place using `oblikovati-solve` and optional [`ParameterSheet`].
    pub fn solve(
        &mut self,
        parameters: Option<&ParameterSheet>,
    ) -> Result<SketchSolveReport, SketchError> {
        solve::solve_sketch(self, parameters)
    }

    fn require_point(&self, point_id: u64) -> Result<(), SketchError> {
        self.point_position(point_id).map(|_| ()).ok_or_else(|| {
            SketchError::InvalidReference(format!("unknown sketch point {point_id}"))
        })
    }

    fn require_points(&self, ids: &[u64]) -> Result<(), SketchError> {
        for &id in ids {
            self.require_point(id)?;
        }
        Ok(())
    }

    fn push_arc(&mut self, id: u64, pts: [u64; 3], radius: f64, construction: bool) {
        let [center, start, end] = pts;
        self.entities.push(SketchEntity::Arc {
            id,
            center,
            start,
            end,
            radius,
            construction,
        });
    }

    fn push_ellipse(&mut self, id: u64, center: u64, r: [f64; 2], rot: f64, construction: bool) {
        let [major_radius, minor_radius] = r;
        let entity = SketchEntity::Ellipse {
            id,
            center,
            major_radius,
            minor_radius,
            rotation_radians: rot,
            construction,
        };
        self.entities.push(entity);
    }
}

fn require_finite_2d(point: [f64; 2], label: &str) -> Result<(), SketchError> {
    if !point[0].is_finite() || !point[1].is_finite() {
        return Err(SketchError::Definition(format!(
            "{label} {point:?}: expected finite 2D coordinates"
        )));
    }
    Ok(())
}

fn require_positive(value: f64, label: &str) -> Result<(), SketchError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(SketchError::Definition(format!(
            "{label} {value:?}: expected a finite positive value"
        )));
    }
    Ok(())
}

fn validate_spline_points(points: &[[f64; 2]]) -> Result<(), SketchError> {
    if points.len() < 2 {
        return Err(SketchError::Definition(
            "spline requires >= 2 points".into(),
        ));
    }
    for point in points {
        require_finite_2d(*point, "spline control point")?;
    }
    Ok(())
}

fn validate_text_input(
    anchor: [f64; 2],
    content: String,
    height: f64,
) -> Result<String, SketchError> {
    require_finite_2d(anchor, "text anchor")?;
    require_positive(height, "text height")?;
    if content.trim().is_empty() {
        return Err(SketchError::Definition(
            "sketch text cannot be empty".into(),
        ));
    }
    Ok(content)
}
