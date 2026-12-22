// SPDX-License-Identifier: GPL-2.0-only
use crate::{ViewportCamera, ViewportScene};
use martensite_render_core::{Graphic3dRenderDriver, Graphic3dRenderView};
use martensite_tkernel::standard::Handle;
use martensite_tkmath::gp::{Direction3, Point3};
use martensite_tkservice::{
    aspect::AspectWindow,
    graphic3d::{
        Graphic3dCamera, Graphic3dCameraProjection, Graphic3dStructure, Graphic3dStructureNetwork,
        Graphic3dStructureSource,
    },
};
use martensite_tkv3d::v3d::{V3dViewSource, V3dViewer};
mod background;
mod datum_plane;
mod lighting;
#[path = "renderer/navigation.rs"]
mod navigation;
mod sketch_display;
mod sketch_hover;
mod sketch_marker;
mod sketch_palette;
mod sketch_preview;
mod sketch_structure;
mod sketch_vertices;
mod spatial_preview;
#[path = "renderer/status_text.rs"]
mod status_text;
pub(crate) struct SavedViewCamera {
    pub state: ViewportCamera,
    members: Graphic3dCamera,
}
pub(crate) struct RenderView {
    pub background: Option<crate::ViewportBackground>,
    sketch_palette: crate::ViewportSketchPalette,
    sketch_selection: crate::ViewportSketchSelection,
    pub viewer: Handle<V3dViewer>,
    pub view: Handle<dyn V3dViewSource>,
    pub renderer: Handle<Graphic3dRenderView>,
    structures: Vec<Handle<Graphic3dStructure>>,
    pub(super) mesh_debug: crate::scene::MeshDebug,
    pub(super) diagnostic_shader: Option<crate::ViewportDiagnosticShader>,
    datums: datum_plane::DatumOverlay,
    status: status_text::StatusTextOverlay,
    preview: sketch_preview::SketchPreviewOverlay,
    sketches: sketch_display::SketchDisplayOverlay,
    spatial_preview: Option<spatial_preview::SpatialPreviewOverlay>,
    sketch_hover: sketch_hover::SketchHoverOverlay,
}
impl RenderView {
    pub fn new(
        driver: &Handle<Graphic3dRenderDriver>,
        window: &Handle<dyn AspectWindow>,
        extent: [u32; 2],
    ) -> Result<Self, String> {
        let viewer = V3dViewer::new(&driver.cast()).map_err(|error| error.to_string())?;
        let view = viewer.create_view().map_err(|error| error.to_string())?;
        view.set_immediate_update(false);
        let renderer = view
            .get()
            .ok_or("viewport creation: expected a non-null kernel view")?
            .view()
            .cast();
        let mut result = Self {
            viewer,
            view,
            renderer,
            background: None,
            sketch_selection: Default::default(),
            sketch_palette: crate::ViewportSketchPalette::from_theme(
                &oblikovati_model::theme::ThemeDefinition::dark()?,
            ),
            structures: Vec::new(),
            mesh_debug: Default::default(),
            diagnostic_shader: None,
            datums: Default::default(),
            status: Default::default(),
            preview: Default::default(),
            sketches: Default::default(),
            spatial_preview: None,
            sketch_hover: Default::default(),
        };
        result.configure(window)?;
        lighting::configure(&result.viewer)?;
        result.camera(ViewportCamera::default(), extent)?;
        Ok(result)
    }
    fn configure(&self, window: &Handle<dyn AspectWindow>) -> Result<(), String> {
        self.view
            .set_window(window, 0)
            .map_err(|error| error.to_string())?;
        self.view
            .set_auto_z_fit_mode(false, 1.)
            .map_err(|error| error.to_string())
    }
    pub fn camera(&mut self, input: ViewportCamera, extent: [u32; 2]) -> Result<(), String> {
        input.validate()?;
        let camera = Handle::new(Graphic3dCamera::default());
        camera.set_tile(&self.view.camera().tile());
        configure_orientation(&camera, input)?;
        configure_projection(&camera, input, extent)?;
        self.view
            .set_camera(&camera)
            .map_err(|error| error.to_string())
    }
    pub fn submit(&mut self, scene: &ViewportScene) -> Result<(), String> {
        scene.validate()?;
        let camera = self.camera_state();
        let structures = crate::scene::build_scene(
            &self.viewer,
            &scene.triangles,
            self.mesh_debug,
            self.diagnostic_shader.as_ref(),
            camera,
        )?;
        background::apply_scene_background(&self.view, self.background, scene.background)?;
        self.replace_structures(structures);
        Ok(())
    }
    pub(super) fn set_mesh_debug(
        &mut self,
        scene: Option<&ViewportScene>,
        debug: crate::scene::MeshDebug,
    ) -> Result<(), String> {
        if let Some(scene) = scene {
            let camera = self.camera_state();
            let structures = crate::scene::build_scene(
                &self.viewer,
                &scene.triangles,
                debug,
                self.diagnostic_shader.as_ref(),
                camera,
            )?;
            self.replace_structures(structures);
        }
        self.mesh_debug = debug;
        Ok(())
    }
    pub(super) fn set_diagnostic_shader(
        &mut self,
        scene: Option<&ViewportScene>,
        shader: Option<crate::ViewportDiagnosticShader>,
    ) -> Result<(), String> {
        if let Some(scene) = scene {
            let camera = self.camera_state();
            let structures = crate::scene::build_scene(
                &self.viewer,
                &scene.triangles,
                self.mesh_debug,
                shader.as_ref(),
                camera,
            )?;
            self.replace_structures(structures);
        }
        self.diagnostic_shader = shader;
        Ok(())
    }
    fn replace_structures(&mut self, structures: Vec<Handle<Graphic3dStructure>>) {
        for old in self.structures.drain(..) {
            old.remove();
        }
        for structure in &structures {
            structure.display();
        }
        self.structures = structures;
    }
    pub fn set_background(&mut self, background: crate::ViewportBackground) -> Result<(), String> {
        background::apply_background(&self.view, background)?;
        self.background = Some(background);
        Ok(())
    }
    pub(crate) fn saved_camera(&self) -> SavedViewCamera {
        SavedViewCamera {
            state: self.camera_state(),
            members: self.view.camera().copy_members(),
        }
    }
    pub(crate) fn camera_matches(&self, saved: &SavedViewCamera) -> bool {
        self.camera_state() == saved.state && self.view.camera().tile() == saved.members.tile()
    }
    pub(crate) fn restore_camera(
        &self,
        saved: &SavedViewCamera,
        extent: [u32; 2],
        layout: Option<crate::fit_region::FitFraming>,
    ) -> Result<(), String> {
        saved.state.validate()?;
        let camera = Handle::new(saved.members.copy_members());
        camera.set_aspect(f64::from(extent[0]) / f64::from(extent[1]));
        if let Some(layout) = layout {
            camera.set_tile(&layout.tile());
        }
        self.view
            .set_camera(&camera)
            .map_err(|cause| cause.to_string())
    }
    pub(crate) fn set_layout_projection(&self, framing: crate::fit_region::FitFraming) -> bool {
        let camera = self.view.camera();
        let tile = framing.tile();
        if camera.tile() == tile {
            return false;
        }
        camera.set_tile(&tile);
        true
    }
    pub(crate) fn clear_layout_projection(&self) -> bool {
        let camera = self.view.camera();
        let default = martensite_tkservice::graphic3d::Graphic3dCameraTile::default();
        if camera.tile() == default {
            return false;
        }
        camera.set_tile(&default);
        true
    }
    pub fn resized(&self, extent: [u32; 2]) {
        self.view
            .camera()
            .set_aspect(f64::from(extent[0]) / f64::from(extent[1]));
        self.view.must_be_resized();
    }
}
impl Drop for RenderView {
    fn drop(&mut self) {
        for structure in self.structures.drain(..) {
            structure.remove();
        }
        self.status.clear();
        self.preview.clear();
        self.sketches.clear();
        self.datums.clear();
        self.view.remove();
    }
}

/// Build the camera of a new view, to compare with other projection code.
#[cfg(test)]
pub(crate) fn native_camera(
    input: ViewportCamera,
    extent: [u32; 2],
) -> Result<Handle<Graphic3dCamera>, String> {
    let camera = Handle::new(Graphic3dCamera::default());
    configure_orientation(&camera, input)?;
    configure_projection(&camera, input, extent)?;
    Ok(camera)
}

fn configure_orientation(
    camera: &Handle<Graphic3dCamera>,
    input: ViewportCamera,
) -> Result<(), String> {
    let (direction, up) = camera_directions(input)?;
    let [x, y, z] = input.eye;
    let eye = Point3::new(x, y, z);
    let [x, y, z] = input.target;
    let target = Point3::new(x, y, z);
    // v0.1.2 set_center ignores equal-distance target changes; update both points together.
    camera
        .set_eye_and_center(&eye, &target)
        .map_err(|error| error.to_string())?;
    camera.set_direction_from_eye(&direction);
    camera.set_up(&up);
    Ok(())
}
fn camera_directions(input: ViewportCamera) -> Result<(Direction3, Direction3), String> {
    let [x, y, z]: [f64; 3] = std::array::from_fn(|axis| input.target[axis] - input.eye[axis]);
    let direction = Direction3::new(x, y, z).map_err(|error| {
        format!("viewport camera {input:?}: expected usable view direction: {error}")
    })?;
    let [x, y, z] = input.up;
    let up = Direction3::new(x, y, z).map_err(|error| {
        format!("viewport camera {input:?}: expected usable up direction: {error}")
    })?;
    direction.crossed(up).map_err(|error| {
        format!("viewport camera {input:?}: expected independent viewing/up directions: {error}")
    })?;
    Ok((direction, up))
}
fn configure_projection(
    camera: &Handle<Graphic3dCamera>,
    input: ViewportCamera,
    extent: [u32; 2],
) -> Result<(), String> {
    if input.perspective {
        camera.set_projection_type(Graphic3dCameraProjection::Perspective);
        camera.set_fov_y(input.perspective_field_of_view());
    } else {
        camera.set_projection_type(Graphic3dCameraProjection::Orthographic);
        camera.set_scale(input.scale);
    }
    camera.set_aspect(f64::from(extent[0]) / f64::from(extent[1]));
    camera
        .set_z_range(input.near, input.far)
        .map_err(|error| error.to_string())
}

impl RenderView {
    pub(crate) fn status_text(&mut self, text: &str) -> Result<bool, String> {
        self.status.submit(&self.viewer, text)
    }
}

impl RenderView {
    pub(crate) fn sketch_preview(
        &mut self,
        preview: Option<&crate::ViewportSketchPreview>,
    ) -> Result<bool, String> {
        let deflection = self.sketch_deflection()?;
        let changed = self.preview.submit(
            &self.viewer,
            preview,
            deflection,
            &self.sketch_palette.preview,
        )?;
        let replacement = match preview {
            Some(crate::ViewportSketchPreview::Text { replaces, .. }) => *replaces,
            _ => None,
        };
        Ok(self.sketches.replace_text(replacement) || changed)
    }
}

impl RenderView {
    pub(crate) fn preview_source(&self) -> Option<crate::ViewportSketchPreview> {
        self.preview
            .source
            .as_ref()
            .map(|(source, _)| source.clone())
    }
}

impl RenderView {
    fn sketch_deflection(&self) -> Result<f64, String> {
        // Both sketch paths request the same half-pixel presentation error after zoom or resize.
        self.view
            .convert_pixel_to_view(1)
            .map(|length| length * 0.5)
            .map_err(|cause| cause.to_string())
    }
}
