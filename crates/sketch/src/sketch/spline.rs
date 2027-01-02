// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchEntityId, SketchError};
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};
mod dimension;
mod handle_place;
mod handle_relation;
mod insertion;
mod owner;
mod part;
mod polygon;
mod redefine;
mod storage;
mod variables;
pub use insertion::SketchSplineInsertion;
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
fn default_true() -> bool {
    true
}
fn is_true(value: &bool) -> bool {
    *value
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
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    polygon_visible: bool,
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
            polygon_visible: true,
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
    /// Inspect whether a control-vertex spline's control polygon is visible; example: `spline.polygon_visible()`.
    pub fn polygon_visible(&self) -> bool {
        self.polygon_visible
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

impl SketchSplineHandleMode {
    const ALL: [Self; 3] = [Self::Standard, Self::Curvature, Self::Flat];

    /// The name that the menu of a handle shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// let info = Sketch2D::default().fit_point_handle_info(SketchEntityId(1));
    /// assert_eq!(info.and_then(|(_, _, mode)| mode).map(|mode| mode.name()), None);
    /// ```
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Curvature => "Curvature",
            Self::Flat => "Flat",
        }
    }
}

/// Reads the name of a mode; example: `"Flat".parse::<SketchSplineHandleMode>()`.
impl std::str::FromStr for SketchSplineHandleMode {
    type Err = SketchError;

    fn from_str(name: &str) -> Result<Self, SketchError> {
        let mode = Self::ALL.into_iter().find(|mode| mode.name() == name);
        mode.ok_or_else(|| {
            SketchError::Definition(format!(
                "spline handle mode {name:?}: expected Standard, Curvature or Flat"
            ))
        })
    }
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
