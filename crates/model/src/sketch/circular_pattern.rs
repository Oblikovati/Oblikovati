// SPDX-License-Identifier: GPL-2.0-only
//! Associative planar circular sketch patterns.
use super::{
    SKETCH_RECIPE_VERSION, Sketch2D, SketchCopyError, SketchEllipse2D, SketchEntityId, SketchError,
    SketchRecipe, geometry::require_position,
};
use crate::identity::RecipeIdError;
use std::collections::BTreeSet;

/// Authored settings for a planar circular sketch pattern.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPatternDefinition {
    pub seed: Vec<SketchEntityId>,
    pub center: [f64; 2],
    pub count: u32,
    pub sweep_radians: f64,
    pub suppressed: BTreeSet<u32>,
}

/// One occurrence of a circular sketch pattern and its copied entities.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPatternMember {
    pub index: u32,
    pub entities: Vec<SketchEntityId>,
}

/// A stable owner for a circular sketch pattern and its generated members.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchCircularPattern {
    pub id: SketchEntityId,
    pub definition: SketchCircularPatternDefinition,
    pub members: Vec<SketchCircularPatternMember>,
}

impl Sketch2D {
    /// Inspect recorded circular patterns in authored order; example: `sketch.circular_patterns()`.
    pub fn circular_patterns(&self) -> &[SketchCircularPattern] {
        &self.circular_patterns
    }

    /// Create a circular sketch pattern around `definition.center` and record its members.
    pub fn add_circular_pattern(
        &mut self,
        id: SketchEntityId,
        definition: SketchCircularPatternDefinition,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchCircularPattern, SketchCopyError> {
        self.require_new_entity(id)
            .map_err(SketchCopyError::Sketch)?;
        require_position(definition.center).map_err(SketchCopyError::Sketch)?;
        if definition.seed.is_empty() {
            return Err(SketchCopyError::Sketch(SketchError::Definition(
                "circular pattern seed []: expected at least one entity".into(),
            )));
        }
        if definition.count < 2 {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern count {}: expected at least 2 instances",
                definition.count
            ))));
        }
        if !definition.sweep_radians.is_finite() || definition.sweep_radians.abs() <= f64::EPSILON {
            return Err(SketchCopyError::Sketch(SketchError::Definition(format!(
                "circular pattern sweep {}: expected a finite nonzero angle",
                definition.sweep_radians
            ))));
        }
        let mut candidate = self.clone();
        let full_circle = (definition.sweep_radians.abs() - std::f64::consts::TAU).abs() < 1e-9;
        let divisor = if full_circle {
            f64::from(definition.count)
        } else {
            f64::from(definition.count - 1)
        };
        let mut members = Vec::new();
        for index in 1..definition.count {
            if definition.suppressed.contains(&index) {
                continue;
            }
            let theta = definition.sweep_radians * f64::from(index) / divisor;
            let mut entities = Vec::with_capacity(definition.seed.len());
            for &seed_id in &definition.seed {
                let copied =
                    candidate.copy_entity_rotated(seed_id, definition.center, theta, reserve_id)?;
                entities.push(copied);
            }
            members.push(SketchCircularPatternMember { index, entities });
        }
        let pattern = SketchCircularPattern {
            id,
            definition,
            members,
        };
        candidate.circular_patterns.push(pattern.clone());
        *self = candidate;
        Ok(pattern)
    }

    fn copy_entity_rotated(
        &mut self,
        seed: SketchEntityId,
        center: [f64; 2],
        theta: f64,
        reserve_id: &mut impl FnMut() -> Result<SketchEntityId, RecipeIdError>,
    ) -> Result<SketchEntityId, SketchCopyError> {
        if let Ok(line) = self.line(seed) {
            let p0 = rotate_point(
                self.point(line.endpoints[0])
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let p1 = rotate_point(
                self.point(line.endpoints[1])
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let id0 = reserve_id().map_err(SketchCopyError::Identity)?;
            let id1 = reserve_id().map_err(SketchCopyError::Identity)?;
            let line_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(id0, p0).map_err(SketchCopyError::Sketch)?;
            self.add_point(id1, p1).map_err(SketchCopyError::Sketch)?;
            self.add_line(line_id, [id0, id1])
                .map_err(SketchCopyError::Sketch)?;
            return Ok(line_id);
        }
        if let Ok(circle) = self.circle(seed) {
            let radius = circle.radius;
            let c = rotate_point(
                self.point(circle.center)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let circle_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_circle(circle_id, cid, radius)
                .map_err(SketchCopyError::Sketch)?;
            return Ok(circle_id);
        }
        if let Ok(arc) = self.arc(seed) {
            let ccw = arc.counter_clockwise;
            let c = rotate_point(
                self.point(arc.center)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let s = rotate_point(
                self.point(arc.start)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let e = rotate_point(
                self.point(arc.end)
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let sid = reserve_id().map_err(SketchCopyError::Identity)?;
            let eid = reserve_id().map_err(SketchCopyError::Identity)?;
            let arc_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_point(sid, s).map_err(SketchCopyError::Sketch)?;
            self.add_point(eid, e).map_err(SketchCopyError::Sketch)?;
            self.add_arc(arc_id, cid, [sid, eid], ccw)
                .map_err(SketchCopyError::Sketch)?;
            return Ok(arc_id);
        }
        if let Ok(ellipse) = self.ellipse(seed) {
            let radii = ellipse.radii();
            let axis = rotate_vector(ellipse.major_axis(), theta);
            let c = rotate_point(
                self.point(ellipse.center())
                    .map_err(SketchCopyError::Sketch)?
                    .position,
                center,
                theta,
            );
            let cid = reserve_id().map_err(SketchCopyError::Identity)?;
            let ellipse_id = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(cid, c).map_err(SketchCopyError::Sketch)?;
            self.add_ellipse(
                SketchEllipse2D::new(ellipse_id, cid, axis, radii)
                    .map_err(SketchCopyError::Sketch)?,
            )
            .map_err(SketchCopyError::Sketch)?;
            return Ok(ellipse_id);
        }
        if let Ok(point) = self.point(seed) {
            let p = rotate_point(point.position, center, theta);
            let pid = reserve_id().map_err(SketchCopyError::Identity)?;
            self.add_point(pid, p).map_err(SketchCopyError::Sketch)?;
            return Ok(pid);
        }
        Err(SketchCopyError::Sketch(SketchError::Definition(format!(
            "circular pattern seed {seed:?}: expected a point, line, circle, arc, or ellipse"
        ))))
    }

    pub(super) fn capture_circular_patterns(&self, recipe: &mut SketchRecipe) {
        if self.circular_patterns.is_empty() {
            return;
        }
        self.capture_point_ownership_metadata(recipe);
        recipe.version = SKETCH_RECIPE_VERSION;
        recipe.circular_patterns = Some(self.circular_patterns.clone());
    }

    pub(super) fn restore_circular_patterns(
        &mut self,
        recipe: &SketchRecipe,
    ) -> Result<(), SketchError> {
        match (recipe.version, &recipe.circular_patterns) {
            (_, None) => Ok(()),
            (version, Some(_)) if version < SKETCH_RECIPE_VERSION => {
                Err(SketchError::Definition(format!(
                    "circular pattern recipe version {version}: expected version {SKETCH_RECIPE_VERSION}"
                )))
            }
            (_, Some(patterns)) => {
                for pattern in patterns {
                    self.require_new_entity(pattern.id)?;
                    require_position(pattern.definition.center)?;
                    self.circular_patterns.push(pattern.clone());
                }
                Ok(())
            }
        }
    }
}

fn rotate_point(point: [f64; 2], center: [f64; 2], theta: f64) -> [f64; 2] {
    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let (sin, cos) = theta.sin_cos();
    [
        center[0] + dx * cos - dy * sin,
        center[1] + dx * sin + dy * cos,
    ]
}

fn rotate_vector(vector: [f64; 2], theta: f64) -> [f64; 2] {
    let (sin, cos) = theta.sin_cos();
    [
        vector[0] * cos - vector[1] * sin,
        vector[0] * sin + vector[1] * cos,
    ]
}
