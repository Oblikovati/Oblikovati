// SPDX-License-Identifier: GPL-2.0-only
//! Authored User Coordinate System (UCS) datum feature (#3918).
use crate::{
    feature::{
        FeatureReadFootprint,
        work_axis::WorkAxisLine,
        work_geometry::WorkGeometryError,
        work_plane::{
            PlainPlaneResolver, WorkPlaneExtendedResolver, WorkPlaneResolver,
            WorkPlaneVertexReference,
        },
    },
    sketch::{SketchPlane, SketchPlaneOptions},
    vec3,
};

const BASIS_EPSILON: f64 = 1e-12;

fn default_visible() -> bool {
    true
}

/// Serialized recipe for a User Coordinate System datum feature.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UcsRecipe {
    pub origin: [f64; 3],
    pub x_dir: [f64; 3],
    pub y_dir: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertex_ref: Option<Vec<u8>>,
    #[serde(default = "default_visible")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<UcsPoints>,
}

/// A point that sets the place or a direction of a coordinate system.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum UcsPoint {
    /// A place that does not change.
    At([f64; 3]),
    /// A work point or a vertex, which the coordinate system follows.
    On(
        // A tagged value in a tagged value has no form in YAML, thus the part had no save.
        #[serde(with = "serde_yaml_ng::with::singleton_map")] WorkPlaneVertexReference,
    ),
}

/// The points that define a coordinate system. An absent point gives the origin or the direction
/// of the part.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UcsPoints {
    pub origin: Option<UcsPoint>,
    pub on_x: Option<UcsPoint>,
    pub on_y_side: Option<UcsPoint>,
}

impl UcsPoint {
    fn resolve(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<[f64; 3], WorkGeometryError> {
        match self {
            Self::At(place) => Ok(*place),
            Self::On(reference) => reference.resolve(resolver),
        }
    }

    fn reference(&self) -> Option<&WorkPlaneVertexReference> {
        match self {
            Self::At(_) => None,
            Self::On(reference) => Some(reference),
        }
    }
}

impl UcsPoints {
    fn references(&self) -> impl Iterator<Item = &WorkPlaneVertexReference> {
        let points = [&self.origin, &self.on_x, &self.on_y_side];
        points.into_iter().flatten().filter_map(UcsPoint::reference)
    }

    /// The current frame; example: `points.frame(&resolver)?`.
    pub fn frame(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<ResolvedUcs, WorkGeometryError> {
        let place = |point: &Option<UcsPoint>| {
            let place = point.as_ref().map(|point| point.resolve(resolver));
            place.transpose()
        };
        let origin = place(&self.origin)?.unwrap_or_default();
        let toward =
            |end: Option<[f64; 3]>, default| end.map_or(default, |end| vec3::sub(end, origin));
        let x = toward(place(&self.on_x)?, [1.0, 0.0, 0.0]);
        let y = toward(place(&self.on_y_side)?, [0.0, 1.0, 0.0]);
        ResolvedUcs::new(origin, x, y).map_err(WorkGeometryError::BodyReference)
    }
}

/// Evaluated orthonormal coordinate frame for a User Coordinate System.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedUcs {
    pub origin: [f64; 3],
    pub x_dir: [f64; 3],
    pub y_dir: [f64; 3],
    pub z_dir: [f64; 3],
}

impl ResolvedUcs {
    fn new(origin: [f64; 3], x: [f64; 3], y: [f64; 3]) -> Result<Self, String> {
        let (x_dir, y_dir, z_dir) = orthonormalize_axes(x, y)?;
        Ok(Self {
            origin,
            x_dir,
            y_dir,
            z_dir,
        })
    }

    /// Local YZ plane (normal along +X); example: `ucs.yz_plane()?`.
    pub fn yz_plane(&self) -> Result<SketchPlane, String> {
        SketchPlane::from_axis_directions(
            self.origin,
            self.y_dir,
            self.z_dir,
            SketchPlaneOptions::default(),
        )
        .map_err(|cause| cause.to_string())
    }

    /// Local XZ plane (normal along +Y via Z x X); example: `ucs.xz_plane()?`.
    pub fn xz_plane(&self) -> Result<SketchPlane, String> {
        SketchPlane::from_axis_directions(
            self.origin,
            self.z_dir,
            self.x_dir,
            SketchPlaneOptions::default(),
        )
        .map_err(|cause| cause.to_string())
    }

    /// Local XY plane (normal along +Z); example: `ucs.xy_plane()?`.
    pub fn xy_plane(&self) -> Result<SketchPlane, String> {
        SketchPlane::from_axis_directions(
            self.origin,
            self.x_dir,
            self.y_dir,
            SketchPlaneOptions::default(),
        )
        .map_err(|cause| cause.to_string())
    }

    /// Local X work axis through origin; example: `ucs.x_axis()?`.
    pub fn x_axis(&self) -> Result<WorkAxisLine, String> {
        WorkAxisLine::new(self.origin, self.x_dir).map_err(|cause| cause.to_string())
    }

    /// Local Y work axis through origin; example: `ucs.y_axis()?`.
    pub fn y_axis(&self) -> Result<WorkAxisLine, String> {
        WorkAxisLine::new(self.origin, self.y_dir).map_err(|cause| cause.to_string())
    }

    /// Local Z work axis through origin; example: `ucs.z_axis()?`.
    pub fn z_axis(&self) -> Result<WorkAxisLine, String> {
        WorkAxisLine::new(self.origin, self.z_dir).map_err(|cause| cause.to_string())
    }

    /// Local center point at the UCS origin; example: `ucs.center_point()`.
    pub fn center_point(&self) -> [f64; 3] {
        self.origin
    }
}

/// Validated authored User Coordinate System definition with orthonormal right-handed basis.
#[derive(Clone, Debug)]
pub struct UcsDefinition {
    origin: [f64; 3],
    x_dir: [f64; 3],
    y_dir: [f64; 3],
    z_dir: [f64; 3],
    vertex_ref: Option<Vec<u8>>,
    visible: bool,
    points: Option<UcsPoints>,
}

/// The numbers of a system that follows points are only the frame at the last edit.
impl PartialEq for UcsDefinition {
    fn eq(&self, other: &Self) -> bool {
        let numbers = |ucs: &Self| (ucs.origin, ucs.x_dir, ucs.y_dir, ucs.vertex_ref.clone());
        let same_frame = self.points.is_some() || numbers(self) == numbers(other);
        same_frame && self.points == other.points && self.visible == other.visible
    }
}

type OrthoAxes = ([f64; 3], [f64; 3], [f64; 3]);

fn orthonormalize_axes(x_dir: [f64; 3], y_dir: [f64; 3]) -> Result<OrthoAxes, String> {
    require_finite("x_dir", x_dir)?;
    require_finite("y_dir", y_dir)?;
    let x = normalize("x_dir", x_dir)?;
    let proj = dot(y_dir, x);
    let y_ortho = [0, 1, 2].map(|i| y_dir[i] - proj * x[i]);
    let y = normalize("y_dir (orthogonal to x_dir)", y_ortho)?;
    let z = normalize("z_dir", cross(x, y))?;
    Ok((x, y, z))
}

impl UcsDefinition {
    /// Validate and orthonormalize a right-handed UCS definition.
    /// Example: `UcsDefinition::new([0.; 3], [1., 0., 0.], [0., 1., 0.], None, true)?`.
    pub fn new(
        origin: [f64; 3],
        x_dir: [f64; 3],
        y_dir: [f64; 3],
        vertex_ref: Option<Vec<u8>>,
        visible: bool,
    ) -> Result<Self, String> {
        require_finite("origin", origin)?;
        let (x_dir, y_dir, z_dir) = orthonormalize_axes(x_dir, y_dir)?;
        Ok(Self {
            origin,
            x_dir,
            y_dir,
            z_dir,
            vertex_ref,
            visible,
            points: None,
        })
    }

    /// Make a system that follows `points`; example: `UcsDefinition::following(points, frame)`.
    /// `frame` is the frame that the points give now.
    pub fn following(points: UcsPoints, frame: ResolvedUcs) -> Self {
        Self {
            origin: frame.origin,
            x_dir: frame.x_dir,
            y_dir: frame.y_dir,
            z_dir: frame.z_dir,
            vertex_ref: None,
            visible: true,
            points: Some(points),
        }
    }

    /// The points that the system follows; example: `def.points()`.
    pub fn points(&self) -> Option<&UcsPoints> {
        self.points.as_ref()
    }

    /// True when the system needs a vertex of a body; example: `def.requires_topology()`.
    pub fn requires_topology(&self) -> bool {
        let mut references = self.points.iter().flat_map(UcsPoints::references);
        references.any(WorkPlaneVertexReference::requires_topology)
    }

    /// The current frame; example: `def.evaluate(&resolver)?`.
    pub fn evaluate(
        &self,
        resolver: &impl WorkPlaneExtendedResolver,
    ) -> Result<ResolvedUcs, WorkGeometryError> {
        match &self.points {
            Some(points) => points.frame(resolver),
            None => Ok(self.resolved()),
        }
    }

    /// The current frame of a system that needs no body; example: `def.evaluate_plain(&datums)?`.
    pub fn evaluate_plain(
        &self,
        resolver: &impl WorkPlaneResolver,
    ) -> Result<ResolvedUcs, WorkGeometryError> {
        self.evaluate(&PlainPlaneResolver(resolver))
    }

    /// Restore a validated UCS definition from its serialized recipe.
    /// Example: `UcsDefinition::from_recipe(recipe)?`.
    pub fn from_recipe(recipe: UcsRecipe) -> Result<Self, String> {
        let UcsRecipe {
            origin,
            x_dir,
            y_dir,
            vertex_ref,
            visible,
            points,
        } = recipe;
        let definition = Self::new(origin, x_dir, y_dir, vertex_ref, visible)?;
        Ok(Self {
            points,
            ..definition
        })
    }

    /// Capture the serialized recipe without evaluated caches; example: `def.recipe()`.
    pub fn recipe(&self) -> UcsRecipe {
        UcsRecipe {
            origin: self.origin,
            x_dir: self.x_dir,
            y_dir: self.y_dir,
            vertex_ref: self.vertex_ref.clone(),
            visible: self.visible,
            points: self.points.clone(),
        }
    }

    /// Compare authored fields using exact IEEE bit equality; example: `a.same_recipe(&b)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        same_vec3(self.origin, other.origin)
            && same_vec3(self.x_dir, other.x_dir)
            && same_vec3(self.y_dir, other.y_dir)
            && same_vec3(self.z_dir, other.z_dir)
            && self.vertex_ref == other.vertex_ref
            && self.visible == other.visible
            && self.points == other.points
    }

    /// Attribute read footprint for program ordering; example: `def.reads()`.
    pub fn reads(&self) -> FeatureReadFootprint {
        let references = self.points.iter().flat_map(UcsPoints::references);
        let keys = references.filter_map(WorkPlaneVertexReference::read_key);
        FeatureReadFootprint::new(keys.collect::<Vec<_>>(), false)
    }

    /// The frame at the last edit; a system that follows points needs [`Self::evaluate`].
    pub fn resolved(&self) -> ResolvedUcs {
        ResolvedUcs {
            origin: self.origin,
            x_dir: self.x_dir,
            y_dir: self.y_dir,
            z_dir: self.z_dir,
        }
    }

    /// Origin point in model coordinates; example: `def.origin()`.
    pub fn origin(&self) -> [f64; 3] {
        self.origin
    }

    /// Unit X axis direction; example: `def.x_dir()`.
    pub fn x_dir(&self) -> [f64; 3] {
        self.x_dir
    }

    /// Unit Y axis direction; example: `def.y_dir()`.
    pub fn y_dir(&self) -> [f64; 3] {
        self.y_dir
    }

    /// Unit Z axis direction (right-handed cross of X and Y); example: `def.z_dir()`.
    pub fn z_dir(&self) -> [f64; 3] {
        self.z_dir
    }

    /// Optional topology vertex key selected for origin placement; example: `def.vertex_ref()`.
    pub fn vertex_ref(&self) -> Option<&[u8]> {
        self.vertex_ref.as_deref()
    }

    /// Current authored visibility flag; example: `def.is_visible()`.
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Return a copy with updated visibility; example: `def.with_visible(false)`.
    pub fn with_visible(&self, visible: bool) -> Self {
        let mut copy = self.clone();
        copy.visible = visible;
        copy
    }
}

fn require_finite(label: &str, v: [f64; 3]) -> Result<(), String> {
    if v.iter().all(|c| c.is_finite()) {
        return Ok(());
    }
    Err(format!("UCS {label} {v:?}: expected finite coordinates"))
}

use crate::vec3::dot;

use crate::vec3::cross;

fn normalize(label: &str, v: [f64; 3]) -> Result<[f64; 3], String> {
    let len = dot(v, v).sqrt();
    if !len.is_finite() || len <= BASIS_EPSILON {
        return Err(format!(
            "UCS {label} {v:?}: expected a nonzero non-collinear direction vector"
        ));
    }
    Ok([v[0] / len, v[1] / len, v[2] / len])
}

fn same_vec3(a: [f64; 3], b: [f64; 3]) -> bool {
    a.into_iter()
        .zip(b)
        .all(|(x, y)| x.to_bits() == y.to_bits())
}

#[cfg(test)]
#[path = "ucs_tests.rs"]
mod tests;
