// SPDX-License-Identifier: GPL-2.0-only
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub struct ViewportOptions {
    pub validation: bool,
    pub physical_device: Option<usize>,
}
impl Default for ViewportOptions {
    fn default() -> Self {
        Self {
            validation: true,
            physical_device: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportTriangle {
    pub positions: [[f32; 3]; 3],
    /// Optional analytical per-vertex unit normals for smooth Phong shading.
    pub normals: Option<[[f32; 3]; 3]>,
    pub color: [f32; 4],
    /// Scene-local B-rep face ordinal for mesh diagnostics, when available.
    pub face_index: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportScene {
    pub background: [f64; 3],
    /// Faces of the last valid shape of a feature that does not build now. Their edges are dotted.
    pub dotted_faces: BTreeSet<usize>,
    /// The linear RGB color of the edges of a face that do not have the color of the look.
    pub edge_colors: BTreeMap<usize, [f32; 3]>,
    pub triangles: Vec<ViewportTriangle>,
}
impl ViewportScene {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self
            .background
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(format!(
                "viewport background {:?}: expected three finite linear RGB channels in 0..=1",
                self.background
            ));
        }
        for (index, triangle) in self.triangles.iter().enumerate() {
            triangle.validate(index)?;
        }
        Ok(())
    }
}
impl ViewportTriangle {
    fn validate(&self, index: usize) -> Result<(), String> {
        if self
            .positions
            .iter()
            .flatten()
            .any(|value| !value.is_finite())
        {
            return Err(format!(
                "viewport triangle {index} positions {:?}: expected finite presentation coordinates",
                self.positions
            ));
        }
        self.validate_normals(index)?;
        self.validate_color(index)
    }
    fn validate_normals(&self, index: usize) -> Result<(), String> {
        let Some(normals) = self.normals else {
            return Ok(());
        };
        if normals.iter().flatten().any(|value| !value.is_finite()) {
            return Err(format!(
                "viewport triangle {index} normals {normals:?}: expected finite vertex normals"
            ));
        }
        Ok(())
    }
    fn validate_color(&self, index: usize) -> Result<(), String> {
        if self
            .color
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
        {
            return Err(format!(
                "viewport triangle {index} color {:?}: expected finite linear RGBA channels in 0..=1",
                self.color
            ));
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportCamera {
    pub eye: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub scale: f64,
    pub near: f64,
    pub far: f64,
    /// Draw with depth foreshortening; `scale` stays the view's height at the target.
    pub perspective: bool,
    /// How many times larger the vertical direction of the window is than the horizontal one.
    pub stretch: f64,
}
impl Default for ViewportCamera {
    fn default() -> Self {
        Self {
            eye: [0., 0., 20.],
            target: [0.; 3],
            up: [0., 1., 0.],
            scale: 20.,
            near: 1.,
            far: 100.,
            perspective: false,
            stretch: 1.,
        }
    }
}
impl ViewportCamera {
    /// The angle that shows `scale` of height at the target, in degrees: switching projection
    /// keeps what lies at the target the same size on screen.
    #[cfg(any(
        target_os = "linux",
        target_os = "windows",
        target_os = "macos",
        target_arch = "wasm32",
        test
    ))]
    pub(crate) fn perspective_field_of_view(&self) -> f64 {
        let delta: [f64; 3] = std::array::from_fn(|axis| self.eye[axis] - self.target[axis]);
        let distance = delta.iter().map(|value| value * value).sum::<f64>().sqrt();
        2. * (self.scale / 2. / distance).atan().to_degrees()
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !self.stretch.is_normal() || self.stretch < 0. {
            return Err(format!(
                "viewport camera {self:?}: expected a positive finite stretch"
            ));
        }
        validate_part_camera(&self.part_view_camera())
            .map_err(|cause| format!("viewport camera {self:?}: {cause}"))
    }
    /// Copy the complete viewport into a part view; example: `camera.part_view_camera()`.
    pub fn part_view_camera(&self) -> oblikovati_api::types::PartDesignViewCamera {
        use oblikovati_api::types as api;
        let point = |[x, y, z]: [f64; 3]| api::Point { x, y, z };
        let [x, y, z] = self.up;
        let projection = if self.perspective {
            api::PERSPECTIVE_PROJECTION
        } else {
            api::ORTHOGRAPHIC_PROJECTION
        };
        api::PartDesignViewCamera {
            eye: point(self.eye),
            target: point(self.target),
            up: api::Vector { x, y, z },
            scale: self.scale,
            near: self.near,
            far: self.far,
            projection,
        }
    }
    /// Restore an authored part view; example: `ViewportCamera::from_part_view_camera(&saved)?`.
    pub fn from_part_view_camera(
        camera: &oblikovati_api::types::PartDesignViewCamera,
    ) -> Result<Self, String> {
        validate_part_camera(camera)?;
        Ok(Self {
            eye: [camera.eye.x, camera.eye.y, camera.eye.z],
            target: [camera.target.x, camera.target.y, camera.target.z],
            up: [camera.up.x, camera.up.y, camera.up.z],
            scale: camera.scale,
            near: camera.near,
            far: camera.far,
            perspective: camera.projection == oblikovati_api::types::PERSPECTIVE_PROJECTION,
            ..Self::default()
        })
    }
}

fn validate_part_camera(
    camera: &oblikovati_api::types::PartDesignViewCamera,
) -> Result<(), String> {
    if !valid_camera_scalars(camera) || !valid_camera_vectors(camera) {
        return Err(format!(
            "part view camera {camera:?}: expected a finite usable viewport frame and supported projection"
        ));
    }
    Ok(())
}

fn valid_camera_scalars(camera: &oblikovati_api::types::PartDesignViewCamera) -> bool {
    use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
    [camera.scale, camera.near, camera.far]
        .iter()
        .all(|v| v.is_finite())
        && camera.scale > 0.
        && camera.near > 0.
        && camera.far > camera.near
        && (camera.projection == ORTHOGRAPHIC_PROJECTION
            || camera.projection == PERSPECTIVE_PROJECTION)
}

fn valid_camera_vectors(camera: &oblikovati_api::types::PartDesignViewCamera) -> bool {
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let target = [camera.target.x, camera.target.y, camera.target.z];
    let up = [camera.up.x, camera.up.y, camera.up.z];
    if eye.iter().chain(&target).chain(&up).any(|v| !v.is_finite()) {
        return false;
    }
    let dir = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let (Some(d), Some(u)) = (normalize_nonzero(dir), normalize_nonzero(up)) else {
        return false;
    };
    let cross = [
        d[1] * u[2] - d[2] * u[1],
        d[2] * u[0] - d[0] * u[2],
        d[0] * u[1] - d[1] * u[0],
    ];
    let mag: f64 = cross.iter().map(|v| v * v).sum();
    mag.is_finite() && mag != 0.
}

fn normalize_nonzero(vec: [f64; 3]) -> Option<[f64; 3]> {
    let sq: f64 = vec.iter().map(|v| v * v).sum();
    (sq.is_finite() && sq != 0.).then(|| vec.map(|v| v / sq.sqrt()))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportCapture {
    pub view_id: u64,
    pub scene_generation: u64,
    pub camera_generation: u64,
    pub surface_generation: u64,
    pub overlay_generation: u64,
    pub extent: [u32; 2],
    pub rgba: Vec<u8>,
}
/// GUI publication result; `ViewportGuiSubmission::SurfaceChanged(extent)` requests a new packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportGuiSubmission {
    Accepted,
    SurfaceChanged([u32; 2]),
}
/// A frame completes only for its observed surface; a resize requires a new presentation input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewportPresentation {
    Completed(ViewportCapture),
    SurfaceChanged([u32; 2]),
}
/// Borrowed color pixels from an accepted viewport frame, in top-left row order.
#[derive(Clone, Copy)]
pub enum ViewportPreviewPixels<'a> {
    Rgb(&'a [[u8; 3]]),
    Rgba(&'a [[u8; 4]]),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportEvent {
    Input(crate::ViewportInput),
    Expose,
    Resized([u32; 2]),
    Focus(bool),
    Mapped(bool),
    CloseRequested,
}
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32",
    test
))]
pub(crate) fn valid_extent(extent: [u32; 2]) -> Result<[i32; 2], String> {
    if extent
        .iter()
        .any(|value| *value == 0 || *value > i32::MAX as u32)
    {
        return Err(format!(
            "viewport extent {extent:?}: expected two positive 31-bit dimensions"
        ));
    }
    Ok(extent.map(|value| value as i32))
}

#[cfg(test)]
mod tests;
