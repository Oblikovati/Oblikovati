// SPDX-License-Identifier: GPL-2.0-only
//! Keep changed model and datum geometry within the current camera depth range (#4044, #4348).
use oblikovati_viewport::{
    Viewport, ViewportCamera, ViewportDatumAxis, ViewportDatumPlane, ViewportNavigation,
    ViewportScene, ViewportTriangle,
};

trait DepthTarget {
    fn depth_camera(&self) -> Result<ViewportCamera, String>;
    fn fit_depth(&mut self) -> Result<(), String>;
}
impl DepthTarget for Viewport {
    fn depth_camera(&self) -> Result<ViewportCamera, String> {
        self.camera_state()
    }
    fn fit_depth(&mut self) -> Result<(), String> {
        self.navigate(ViewportNavigation::FitDepth).map(|_| ())
    }
}

impl super::NativeHeadWindow {
    pub(super) fn apply_diagnostic_shader(
        &mut self,
        shader: Option<oblikovati_viewport::ViewportDiagnosticShader>,
    ) -> Result<bool, String> {
        self.view
            .set_diagnostic_shader(self.current_scene.as_ref(), shader)
    }

    pub(super) fn submit_model_scene(
        &mut self,
        update: crate::HeadSceneUpdate,
    ) -> Result<(), String> {
        if self.current_scene.as_ref() == Some(&update.scene) {
            self.scene_status = Some(update.status);
            return self.refresh_title();
        }
        self.view.submit(&update.scene)?;
        self.refresh_presentation_bounds()?;
        self.scene_depth_bounds =
            SceneBounds::with_model(self.scene_depth_bounds.take(), &update.scene);
        self.current_scene = Some(update.scene);
        self.scene_status = Some(update.status);
        self.refresh_title()?;
        self.refresh_current_scene_depth()
    }

    pub(super) fn update_datum_depth_bounds(
        &mut self,
        planes: &[ViewportDatumPlane],
        axes: &[ViewportDatumAxis],
    ) -> Result<(), String> {
        self.scene_depth_bounds =
            SceneBounds::with_datums(self.scene_depth_bounds.take(), planes, axes);
        self.refresh_current_scene_depth()
    }

    pub(super) fn update_sketch_depth_bounds(
        &mut self,
        sketch_bounds: Option<[[f64; 3]; 2]>,
    ) -> Result<(), String> {
        self.scene_depth_bounds =
            SceneBounds::with_sketch_bounds(self.scene_depth_bounds.take(), sketch_bounds);
        self.refresh_current_scene_depth()
    }

    /// Cache display-only bounds when scene geometry changes, not on each GUI frame.
    pub(super) fn refresh_presentation_bounds(&mut self) -> Result<(), String> {
        self.presentation_bounds = self.view.visible_presentation_bounds()?;
        #[cfg(any(test, feature = "test-support"))]
        {
            self.presentation_bounds_refreshes += 1;
        }
        Ok(())
    }

    #[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
    #[allow(dead_code)]
    pub fn presentation_bounds_refresh_count(&self) -> usize {
        self.presentation_bounds_refreshes
    }

    pub(super) fn restore_previous_scene_view(&mut self) -> Result<bool, String> {
        let changed = self.view.previous_view()?;
        if changed {
            self.refresh_current_scene_depth()?;
        }
        Ok(changed)
    }

    pub(super) fn refresh_current_scene_depth(&mut self) -> Result<(), String> {
        let Some(bounds) = self.scene_depth_bounds.as_ref() else {
            return Ok(());
        };
        let triangles = self
            .current_scene
            .as_ref()
            .map_or(&[][..], |scene| &scene.triangles);
        refresh_with_bounds(&mut self.view, triangles, bounds)
    }
}

#[derive(Clone, Copy)]
struct BoxBounds {
    minimum: [f64; 3],
    maximum: [f64; 3],
}
impl BoxBounds {
    fn from_points(mut points: impl Iterator<Item = [f64; 3]>) -> Option<Self> {
        let first = points.next()?;
        let mut bounds = Self {
            minimum: first,
            maximum: first,
        };
        for point in points {
            for (axis, value) in point.into_iter().enumerate() {
                bounds.minimum[axis] = bounds.minimum[axis].min(value);
                bounds.maximum[axis] = bounds.maximum[axis].max(value);
            }
        }
        Some(bounds)
    }
    fn union(self, other: Self) -> Self {
        Self {
            minimum: std::array::from_fn(|i| self.minimum[i].min(other.minimum[i])),
            maximum: std::array::from_fn(|i| self.maximum[i].max(other.maximum[i])),
        }
    }
    fn corner(self, mask: usize) -> [f64; 3] {
        std::array::from_fn(|i| {
            if mask & (1 << i) == 0 {
                self.minimum[i]
            } else {
                self.maximum[i]
            }
        })
    }
    fn corners(self) -> [[f64; 3]; 8] {
        std::array::from_fn(|mask| self.corner(mask))
    }
    fn fits(self, camera: ViewportCamera) -> Result<bool, String> {
        let axis = view_axis(camera)?;
        validate_depth_range(camera)?;
        for mask in 0..8 {
            let depth = point_depth_f64(self.corner(mask), camera.eye, axis);
            if !depth.is_finite() || depth <= camera.near || depth >= camera.far {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

#[derive(Clone, Default)]
pub(super) struct SceneBounds {
    model: Option<BoxBounds>,
    datums: Option<BoxBounds>,
    sketch: Option<BoxBounds>,
    datum_points: Vec<[f64; 3]>,
    sketch_points: Vec<[f64; 3]>,
}
impl SceneBounds {
    #[cfg(test)]
    fn from_scene(scene: &ViewportScene) -> Option<Self> {
        Self::with_model(None, scene)
    }
    fn with_model(existing: Option<Self>, scene: &ViewportScene) -> Option<Self> {
        let mut bounds = existing.unwrap_or_default();
        bounds.model = BoxBounds::from_points(
            scene
                .triangles
                .iter()
                .flat_map(|triangle| triangle.positions)
                .map(|point| point.map(f64::from)),
        );
        bounds.non_empty()
    }
    fn with_datums(
        existing: Option<Self>,
        planes: &[ViewportDatumPlane],
        axes: &[ViewportDatumAxis],
    ) -> Option<Self> {
        let mut bounds = existing.unwrap_or_default();
        bounds.datum_points = datum_points(planes, axes);
        bounds.datums = BoxBounds::from_points(bounds.datum_points.iter().copied());
        bounds.non_empty()
    }
    fn with_sketch_bounds(
        existing: Option<Self>,
        sketch_bounds: Option<[[f64; 3]; 2]>,
    ) -> Option<Self> {
        let mut bounds = existing.unwrap_or_default();
        bounds.sketch = sketch_bounds.map(|[minimum, maximum]| BoxBounds { minimum, maximum });
        bounds.sketch_points = bounds
            .sketch
            .map_or_else(Vec::new, |box_bounds| box_bounds.corners().to_vec());
        bounds.non_empty()
    }
    fn non_empty(self) -> Option<Self> {
        (self.model.is_some() || self.datums.is_some() || self.sketch.is_some()).then_some(self)
    }
    fn combined(&self) -> Option<BoxBounds> {
        [self.model, self.datums, self.sketch]
            .into_iter()
            .flatten()
            .reduce(BoxBounds::union)
    }
    fn fits(&self, camera: ViewportCamera) -> Result<bool, String> {
        match self.combined() {
            Some(box_bounds) => box_bounds.fits(camera),
            None => Ok(true),
        }
    }
}

fn datum_points(planes: &[ViewportDatumPlane], axes: &[ViewportDatumAxis]) -> Vec<[f64; 3]> {
    let mut points = Vec::with_capacity(planes.len() * 4 + axes.len() * 2);
    for plane in planes {
        points.extend_from_slice(&plane.corners);
    }
    for axis in axes {
        points.extend_from_slice(&axis.endpoints);
    }
    points
}

fn refresh_with_bounds(
    target: &mut impl DepthTarget,
    triangles: &[ViewportTriangle],
    bounds: &SceneBounds,
) -> Result<(), String> {
    if bounds.fits(target.depth_camera()?)? {
        return Ok(());
    }
    refresh_geometry_if_clipped(
        target,
        triangles,
        &bounds.datum_points,
        &bounds.sketch_points,
    )
}

#[cfg(test)]
fn refresh_if_clipped(target: &mut impl DepthTarget, scene: &ViewportScene) -> Result<(), String> {
    refresh_geometry_if_clipped(target, &scene.triangles, &[], &[])
}

fn refresh_geometry_if_clipped(
    target: &mut impl DepthTarget,
    triangles: &[ViewportTriangle],
    datum_points: &[[f64; 3]],
    sketch_points: &[[f64; 3]],
) -> Result<(), String> {
    let empty = triangles.is_empty() && datum_points.is_empty() && sketch_points.is_empty();
    if empty
        || !geometry_needs_depth_fit(
            triangles,
            datum_points,
            sketch_points,
            target.depth_camera()?,
        )?
    {
        return Ok(());
    }
    target.fit_depth()?;
    let fitted = target.depth_camera()?;
    if geometry_needs_depth_fit(triangles, datum_points, sketch_points, fitted)? {
        return Err(format!(
            "scene remains outside camera depth {:?}..{:?}: expected visible model geometry",
            fitted.near, fitted.far
        ));
    }
    Ok(())
}

#[cfg(test)]
fn scene_needs_depth_fit(scene: &ViewportScene, camera: ViewportCamera) -> Result<bool, String> {
    geometry_needs_depth_fit(&scene.triangles, &[], &[], camera)
}

#[derive(Clone, Copy, Default)]
struct ClipFlags {
    near_clipped: bool,
    far_clipped: bool,
    behind_eye: bool,
}

impl ClipFlags {
    fn record(&mut self, depth: f64, camera: ViewportCamera) {
        // Perspective cannot fit points behind eye; orthographic pulls standoff back (#4348).
        if depth <= 0. {
            self.behind_eye = true;
        } else if depth <= camera.near {
            self.near_clipped = true;
        } else if depth >= camera.far {
            self.far_clipped = true;
        }
    }

    fn needs_depth_fit(self, perspective: bool) -> bool {
        if self.far_clipped {
            return true;
        }
        if !perspective {
            return self.near_clipped || self.behind_eye;
        }
        self.near_clipped && !self.behind_eye
    }
}

fn geometry_needs_depth_fit(
    triangles: &[ViewportTriangle],
    datum_points: &[[f64; 3]],
    sketch_points: &[[f64; 3]],
    camera: ViewportCamera,
) -> Result<bool, String> {
    let axis = view_axis(camera)?;
    validate_depth_range(camera)?;
    let model = scan_point_clip(triangle_points(triangles), camera, axis)?;
    let datums = scan_point_clip(datum_points.iter().copied(), camera, axis)?;
    let sketches = scan_point_clip(sketch_points.iter().copied(), camera, axis)?;
    let p = camera.perspective;
    Ok(model.needs_depth_fit(p) || datums.needs_depth_fit(p) || sketches.needs_depth_fit(p))
}

fn scan_point_clip(
    points: impl Iterator<Item = [f64; 3]>,
    camera: ViewportCamera,
    axis: [f64; 3],
) -> Result<ClipFlags, String> {
    let mut flags = ClipFlags::default();
    for point in points {
        accumulate_point_clip(&mut flags, point, camera, axis)?;
    }
    Ok(flags)
}

fn accumulate_point_clip(
    flags: &mut ClipFlags,
    point: [f64; 3],
    camera: ViewportCamera,
    axis: [f64; 3],
) -> Result<(), String> {
    let depth = point_depth_f64(point, camera.eye, axis);
    if !depth.is_finite() {
        return Err(format!(
            "scene point {point:?}: expected finite camera depth"
        ));
    }
    flags.record(depth, camera);
    Ok(())
}

fn triangle_points(triangles: &[ViewportTriangle]) -> impl Iterator<Item = [f64; 3]> + '_ {
    triangles
        .iter()
        .flat_map(|triangle| triangle.positions)
        .map(|point| point.map(f64::from))
}

fn validate_depth_range(camera: ViewportCamera) -> Result<(), String> {
    if camera.near.is_finite()
        && camera.far.is_finite()
        && camera.near > 0.
        && camera.far > camera.near
    {
        return Ok(());
    }
    Err(format!(
        "camera depth {:?}..{:?}: expected finite 0 < near < far",
        camera.near, camera.far
    ))
}

fn view_axis(camera: ViewportCamera) -> Result<[f64; 3], String> {
    let offset = std::array::from_fn::<_, 3, _>(|i| camera.target[i] - camera.eye[i]);
    let length = offset[0].hypot(offset[1]).hypot(offset[2]);
    if !length.is_finite() || length == 0. {
        return Err(format!(
            "camera eye {:?}, target {:?}: expected finite distinct points",
            camera.eye, camera.target
        ));
    }
    Ok(offset.map(|value| value / length))
}

fn point_depth_f64(point: [f64; 3], eye: [f64; 3], axis: [f64; 3]) -> f64 {
    (0..3).map(|i| (point[i] - eye[i]) * axis[i]).sum()
}

#[cfg(test)]
mod tests;
