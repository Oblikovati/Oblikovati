// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchEntityId, SketchError};
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};
mod dimension;
mod owner;
mod storage;
mod variables;
/// Defining points either control the curve or are interpolated by the chosen fit method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SketchSplineKind {
    Control,
    Fit { method: SplineFitMethod },
}
fn is_zero_u8(value: &u8) -> bool {
    *value == 0
}
/// Authored parent identity and shared defining points; no sampled geometry is stored.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchSpline2D {
    id: SketchEntityId,
    points: Vec<SketchEntityId>,
    closed: bool,
    kind: SketchSplineKind,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    tension: u8,
}
impl SketchSpline2D {
    /// Prepare a parent before ownership resolution; example: `SketchSpline2D::new(id, points, false, SketchSplineKind::Control)?`.
    pub fn new(
        id: SketchEntityId,
        points: Vec<SketchEntityId>,
        closed: bool,
        kind: SketchSplineKind,
    ) -> Result<Self, SketchError> {
        require_spline_definition(id, &points, kind)?;
        Ok(Self {
            id,
            points,
            closed,
            kind,
            tension: 0,
        })
    }
    /// Inspect the curve identity; example: `spline.id()`.
    pub fn id(&self) -> SketchEntityId {
        self.id
    }
    /// Inspect defining point references in authored order; example: `spline.points()`.
    pub fn points(&self) -> &[SketchEntityId] {
        &self.points
    }
    /// Inspect the closure rule; example: `spline.closed()`.
    pub fn closed(&self) -> bool {
        self.closed
    }
    /// Inspect control or fit intent; example: `spline.kind()`.
    pub fn kind(&self) -> SketchSplineKind {
        self.kind
    }
    /// Inspect spline tension in 0..=100; example: `spline.tension()`.
    pub fn tension(&self) -> u8 {
        self.tension
    }
    /// Update the closure flag; example: `spline.set_closed(true)`.
    pub fn set_closed(&mut self, closed: bool) {
        self.closed = closed;
    }
    /// Update the spline kind or fit method; example: `spline.set_kind(kind)?`.
    pub fn set_kind(&mut self, kind: SketchSplineKind) -> Result<(), SketchError> {
        require_spline_intent(self.points.len(), kind)?;
        self.kind = kind;
        Ok(())
    }
    /// Update the spline tension in 0..=100; example: `spline.set_tension(50)?`.
    pub fn set_tension(&mut self, tension: u8) -> Result<(), SketchError> {
        if tension > 100 {
            return Err(SketchError::Definition(format!(
                "spline tension {tension}: expected a value in 0..=100"
            )));
        }
        self.tension = tension;
        Ok(())
    }
    pub(super) fn insert_point(
        &mut self,
        index: usize,
        point: SketchEntityId,
    ) -> Result<(), SketchError> {
        if point.0 == 0 || point == self.id || index > self.points.len() {
            return Err(SketchError::Definition(format!(
                "spline {:?} insert point {point:?} at {index}: expected a valid point and index",
                self.id
            )));
        }
        self.points.insert(index, point);
        Ok(())
    }
}
fn require_spline_definition(
    id: SketchEntityId,
    points: &[SketchEntityId],
    kind: SketchSplineKind,
) -> Result<(), SketchError> {
    if id.0 == 0 || points.iter().any(|point| point.0 == 0 || *point == id) {
        return Err(SketchError::Definition(format!(
            "spline {id:?} points {points:?}: expected a nonzero curve ID and nonzero point references distinct from the curve"
        )));
    }
    require_spline_intent(points.len(), kind)?;
    Ok(())
}
pub(crate) fn require_spline_intent(
    point_count: usize,
    kind: SketchSplineKind,
) -> Result<(), SketchError> {
    if point_count < 2 {
        return Err(SketchError::Definition(format!(
            "spline point count {point_count}: expected at least two defining points"
        )));
    }
    if let SketchSplineKind::Fit { method } = kind
        && ![SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET].contains(&method)
    {
        return Err(SketchError::Definition(format!(
            "spline fit method {method:?}: expected chord, smooth, or sweet"
        )));
    }
    Ok(())
}
/// Derived offset identity, owned parent reference, and signed working distance (#1874).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchOffsetSpline2D {
    id: SketchEntityId,
    parent: SketchEntityId,
    distance: f64,
}

/// Curvature behavior of an activated interpolation-spline handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SketchSplineHandleMode {
    #[default]
    Standard,
    Curvature,
    Flat,
}
fn is_standard_handle_mode(mode: &SketchSplineHandleMode) -> bool {
    *mode == SketchSplineHandleMode::Standard
}

/// One active fit-spline handle with a stable end-point identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchSplineHandle2D {
    parent: SketchEntityId,
    fit_index: usize,
    end: SketchEntityId,
    #[serde(default, skip_serializing_if = "is_standard_handle_mode")]
    mode: SketchSplineHandleMode,
}

impl SketchSplineHandle2D {
    /// Prepare a handle before its parent and end point are resolved; example: `SketchSplineHandle2D::new(parent, 1, end)?`.
    pub fn new(
        parent: SketchEntityId,
        fit_index: usize,
        end: SketchEntityId,
    ) -> Result<Self, SketchError> {
        if parent.0 == 0 || end.0 == 0 || parent == end {
            return Err(SketchError::Definition(format!(
                "spline handle parent {parent:?} end {end:?}: expected distinct nonzero identities"
            )));
        }
        Ok(Self {
            parent,
            fit_index,
            end,
            mode: SketchSplineHandleMode::Standard,
        })
    }
    /// Inspect the exact parent spline identity; example: `handle.parent()`.
    pub fn parent(self) -> SketchEntityId {
        self.parent
    }
    /// Inspect the parent fit-point index; example: `handle.fit_index()`.
    pub fn fit_index(self) -> usize {
        self.fit_index
    }
    /// Inspect the owned handle-end identity; example: `handle.end()`.
    pub fn end(self) -> SketchEntityId {
        self.end
    }
    /// Inspect the handle's curvature mode; example: `handle.mode()`.
    pub fn mode(self) -> SketchSplineHandleMode {
        self.mode
    }
    /// Update the handle's curvature mode; example: `handle.set_mode(SketchSplineHandleMode::Flat)`.
    pub fn set_mode(&mut self, mode: SketchSplineHandleMode) {
        self.mode = mode;
    }
    pub(super) fn shift_fit_index(&mut self) {
        self.fit_index += 1;
    }
}
impl SketchOffsetSpline2D {
    /// Prepare an offset without adopting it; example: `SketchOffsetSpline2D::new(id, parent, -2.0)?`.
    pub fn new(
        id: SketchEntityId,
        parent: SketchEntityId,
        distance: f64,
    ) -> Result<Self, SketchError> {
        if id.0 == 0 || parent.0 == 0 || id == parent {
            return Err(SketchError::Definition(format!(
                "offset spline {id:?} parent {parent:?}: expected distinct nonzero IDs"
            )));
        }
        require_offset_distance(distance)?;
        Ok(Self {
            id,
            parent,
            distance,
        })
    }
    /// Inspect the derived curve identity; example: `offset.id()`.
    pub fn id(self) -> SketchEntityId {
        self.id
    }
    /// Inspect the exact named parent; example: `offset.parent()`.
    pub fn parent(self) -> SketchEntityId {
        self.parent
    }
    /// Inspect the signed working distance; example: `offset.distance()`.
    pub fn distance(self) -> f64 {
        self.distance
    }
}
pub(crate) fn require_offset_distance(distance: f64) -> Result<(), SketchError> {
    if !distance.is_finite() {
        return Err(SketchError::Definition(format!(
            "offset spline distance {distance}: expected a finite signed working length"
        )));
    }
    Ok(())
}

pub(super) fn require_spline_schema(recipe: &super::SketchRecipe) -> Result<(), SketchError> {
    dimension::require_offset_dimension_schema(recipe)?;
    storage::spline_records(recipe).map(|_| ())
}
