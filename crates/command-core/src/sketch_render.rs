// SPDX-License-Identifier: GPL-2.0-only
//! Sampled sketch strokes that go from the sketch crate to a viewport.
//!
//! The host does not link the sketch crate, and the sketch crate does not link the viewport. These
//! plain types are the contract between them (#4308).
use oblikovati_api::types::Rgba;
use std::fmt::Debug;
use std::sync::Arc;

/// Dash pattern of a sampled sketch stroke.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchLineStyle {
    #[default]
    Solid,
    Dash,
    Dot,
    DotDash,
}

/// Marker of a sampled sketch point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchPointStyle {
    #[default]
    Dot,
    Cross,
}

/// Colours by meaning. The sampler selects one for each entity from its role and state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchOverlayPalette {
    pub geometry: Rgba,
    pub fully_constrained: Rgba,
    pub over_constrained: Rgba,
    pub construction: Rgba,
    pub projected: Rgba,
    pub preview: Rgba,
    pub selected: Rgba,
    pub candidate: Rgba,
    pub curvature: Rgba,
}

/// The model frame of planar strokes; both axes are unit vectors and perpendicular.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SketchRenderPlane {
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
}

impl SketchRenderPlane {
    /// The XY plane at the model origin.
    pub const XY: Self = Self {
        origin: [0.0; 3],
        x_axis: [1.0, 0.0, 0.0],
        y_axis: [0.0, 1.0, 0.0],
    };

    /// Map a sketch position to model space.
    ///
    /// ```
    /// use oblikovati_command_core::SketchRenderPlane;
    /// let plane = SketchRenderPlane { origin: [0., 0., 5.], ..SketchRenderPlane::XY };
    /// assert_eq!(plane.to_model([2., 3.]), [2., 3., 5.]);
    /// ```
    pub fn to_model(&self, [x, y]: [f64; 2]) -> [f64; 3] {
        std::array::from_fn(|axis| {
            self.origin[axis] + self.x_axis[axis] * x + self.y_axis[axis] * y
        })
    }
}

/// Pure analytic cylindrical support frame mapping developed `(s, z)` coordinates to 3D (#4187).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrappedCylinderFrame {
    pub origin: [f64; 3],
    pub axis: [f64; 3],
    pub radial: [f64; 3],
    pub radius: f64,
    pub seam_angle: f64,
    pub v_bounds: [f64; 2],
    pub outward_normal_forward: bool,
}

impl WrappedCylinderFrame {
    /// Evaluate a developed `(s, z)` point onto `(world_point, outward_normal)`.
    ///
    /// ```
    /// use oblikovati_command_core::WrappedCylinderFrame;
    /// let frame = WrappedCylinderFrame {
    ///     origin: [0.; 3], axis: [0., 0., 1.], radial: [1., 0., 0.], radius: 2.,
    ///     seam_angle: 0., v_bounds: [0., 1.], outward_normal_forward: true,
    /// };
    /// assert_eq!(frame.evaluate_developed(0., 1.), ([2., 0., 1.], [1., 0., 0.]));
    /// ```
    pub fn evaluate_developed(&self, s: f64, z: f64) -> ([f64; 3], [f64; 3]) {
        let tangent = cross(self.axis, self.radial);
        let (sin_a, cos_a) = (self.seam_angle + s / self.radius).sin_cos();
        let radial_dir = std::array::from_fn(|i| self.radial[i] * cos_a + tangent[i] * sin_a);
        let point = std::array::from_fn(|i| {
            self.origin[i] + radial_dir[i] * self.radius + self.axis[i] * z
        });
        let normal = if self.outward_normal_forward {
            radial_dir
        } else {
            radial_dir.map(|c| -c)
        };
        (point, normal)
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// One stroke or marker, in sketch coordinates on a plane or in model space.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchRenderPrimitive {
    Point2D {
        plane: SketchRenderPlane,
        position: [f64; 2],
        style: SketchPointStyle,
        color: Rgba,
        transient: bool,
    },
    Point3D {
        position: [f64; 3],
        style: SketchPointStyle,
        color: Rgba,
        transient: bool,
    },
    Paths2D {
        plane: SketchRenderPlane,
        paths: Vec<Vec<[f64; 2]>>,
        color: Rgba,
        line_style: SketchLineStyle,
        width: f64,
        transient: bool,
    },
    Paths3D {
        paths: Vec<Vec<[f64; 3]>>,
        color: Rgba,
        line_style: SketchLineStyle,
        width: f64,
        transient: bool,
    },
    /// An image on the plane of a sketch, below the curves.
    Image2D {
        plane: SketchRenderPlane,
        /// The lower left, lower right, upper right, and upper left corner.
        corners: [[f64; 2]; 4],
        /// The width and the height in pixels.
        extent: [u32; 2],
        /// Red, green, blue, and alpha of each pixel in sRGB, from the upper left one, row by row.
        /// A turn, a mask, and the transparency are already in them. They are shared, thus a new
        /// frame copies no pixels, and a renderer knows the ones that it has.
        rgba: Arc<[u8]>,
    },
}

impl SketchRenderPrimitive {
    /// All positions of the primitive in model space, for bounds.
    pub fn model_points(&self) -> Vec<[f64; 3]> {
        match self {
            Self::Point2D {
                plane, position, ..
            } => vec![plane.to_model(*position)],
            Self::Point3D { position, .. } => vec![*position],
            Self::Paths2D { plane, paths, .. } => {
                let points = paths.iter().flatten();
                points.map(|point| plane.to_model(*point)).collect()
            }
            Self::Image2D { plane, corners, .. } => {
                corners.iter().map(|at| plane.to_model(*at)).collect()
            }
            Self::Paths3D { paths, .. } => paths.iter().flatten().copied().collect(),
        }
    }
}

/// One primitive with the `(sketch, entity)` pair that made it.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchRenderItem {
    pub entity_key: Option<(u64, u64)>,
    pub is_text: bool,
    pub primitive: SketchRenderPrimitive,
}

/// Something that cannot be drawn. `entity` is zero when the cause applies to the whole sketch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchRenderDecline {
    pub sketch: u64,
    pub entity: u64,
    pub cause: String,
}

/// All sampled items, and each item that was left out with its cause.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SketchRenderBatch {
    pub items: Vec<SketchRenderItem>,
    pub declines: Vec<SketchRenderDecline>,
}

/// The sketches of one document state. The viewport samples them again when the zoom changes.
pub trait SketchOverlaySampler: Debug + Send + Sync {
    /// Sample all strokes with a maximum chord distance of `deflection` in model units.
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String>;

    /// The same strokes, but not the tangent handles of the splines. A sampler that has no handles
    /// gives all its strokes.
    fn sample_without_handles(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        self.sample(deflection, palette)
    }
}
