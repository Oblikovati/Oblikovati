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
mod client_graphics;
mod datum_plane;
mod lighting;
#[path = "renderer/navigation.rs"]
mod navigation;
mod sketch_display;
mod sketch_grid;
mod sketch_hover;
mod sketch_image;
mod sketch_marker;
mod sketch_palette;
mod sketch_preview;
mod sketch_structure;
mod sketch_vertices;
mod solid_look;
mod spatial_preview;
#[path = "renderer/status_text.rs"]
mod status_text;
mod stretch;
pub(crate) use solid_look::SharedEdgeLayers;
pub(crate) struct SavedViewCamera {
    pub state: ViewportCamera,
    members: Graphic3dCamera,
}
/// How the solids are drawn to examine them, in place of their usual look.
#[derive(Default)]
pub(crate) struct Diagnosis {
    pub mesh: crate::scene::MeshDebug,
    pub shader: Option<crate::ViewportDiagnosticShader>,
}
pub(crate) struct RenderView {
    pub background: Option<crate::ViewportBackground>,
    sketch_palette: oblikovati_command_core::SketchOverlayPalette,
    pub viewer: Handle<V3dViewer>,
    pub view: Handle<dyn V3dViewSource>,
    pub renderer: Handle<Graphic3dRenderView>,
    structures: Vec<Handle<Graphic3dStructure>>,
    solid: solid_look::SolidLook,
    pub(super) diagnosis: Diagnosis,
    datums: datum_plane::DatumOverlay,
    client_graphics: client_graphics::ClientGraphicsOverlay,
    status: status_text::StatusTextOverlay,
    preview: sketch_preview::SketchPreviewOverlay,
    sketches: sketch_display::SketchDisplayOverlay,
    spatial_preview: Option<spatial_preview::SpatialPreviewOverlay>,
    sketch_hover: sketch_hover::SketchHoverOverlay,
    stretch: stretch::ViewStretch,
}
type ViewHandles = (
    Handle<V3dViewer>,
    Handle<dyn V3dViewSource>,
    Handle<Graphic3dRenderView>,
);

fn create_kernel_view(driver: &Handle<Graphic3dRenderDriver>) -> Result<ViewHandles, String> {
    let viewer = V3dViewer::new(&driver.cast()).map_err(|error| error.to_string())?;
    let view = viewer.create_view().map_err(|error| error.to_string())?;
    view.set_immediate_update(false);
    let renderer = view
        .get()
        .ok_or("viewport creation: expected a non-null kernel view")?
        .view()
        .cast();
    Ok((viewer, view, renderer))
}

impl RenderView {
    /// Create a new 3D render view bound to `window` and initialized to `extent`.
    pub fn new(
        driver: &Handle<Graphic3dRenderDriver>,
        window: &Handle<dyn AspectWindow>,
        extent: [u32; 2],
        edge_layers: SharedEdgeLayers,
    ) -> Result<Self, String> {
        let handles = create_kernel_view(driver)?;
        let mut result = Self::empty(handles, edge_layers);
        result.configure(window)?;
        result
            .solid
            .lights
            .replace(&result.viewer, &result.solid.look.lights)?;
        result.camera(ViewportCamera::default(), extent)?;
        Ok(result)
    }
    fn empty(handles: ViewHandles, edge_layers: SharedEdgeLayers) -> Self {
        Self {
            viewer: handles.0,
            view: handles.1,
            renderer: handles.2,
            background: None,
            sketch_palette: oblikovati_command_core::SketchOverlayPalette::dark_default(),
            structures: Vec::new(),
            solid: solid_look::SolidLook::with_layers(edge_layers),
            diagnosis: Default::default(),
            datums: Default::default(),
            client_graphics: Default::default(),
            status: Default::default(),
            preview: Default::default(),
            sketches: Default::default(),
            spatial_preview: None,
            sketch_hover: Default::default(),
            stretch: Default::default(),
        }
    }
    fn configure(&self, window: &Handle<dyn AspectWindow>) -> Result<(), String> {
        self.view
            .set_window(window, 0)
            .map_err(|error| error.to_string())?;
        self.view
            .set_auto_z_fit_mode(false, 1.)
            .map_err(|error| error.to_string())
    }
    /// Validate and apply a new camera configuration for the given viewport extent.
    pub fn camera(&mut self, input: ViewportCamera, extent: [u32; 2]) -> Result<(), String> {
        input.validate()?;
        let camera = Handle::new(Graphic3dCamera::default());
        camera.set_tile(&self.view.camera().tile());
        configure_orientation(&camera, input)?;
        configure_projection(&camera, input, extent, &self.stretch)?;
        self.view
            .set_camera(&camera)
            .map_err(|error| error.to_string())
    }
    /// Validate a scene, apply its background, and display its solid geometry.
    pub fn submit(&mut self, scene: &ViewportScene) -> Result<(), String> {
        scene.validate()?;
        background::apply_scene_background(&self.view, self.background, scene.background)?;
        self.show_solid(scene)
    }
    pub(super) fn set_mesh_debug(
        &mut self,
        scene: Option<&ViewportScene>,
        debug: crate::scene::MeshDebug,
    ) -> Result<(), String> {
        self.diagnosis.mesh = debug;
        scene.map_or(Ok(()), |scene| self.show_solid(scene))
    }
    pub(super) fn set_diagnostic_shader(
        &mut self,
        scene: Option<&ViewportScene>,
        shader: Option<crate::ViewportDiagnosticShader>,
    ) -> Result<(), String> {
        self.diagnosis.shader = shader;
        scene.map_or(Ok(()), |scene| self.show_solid(scene))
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
    /// Apply and remember an explicit viewport background override.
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
        self.stretch.apply(&camera, saved.state, extent);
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
    /// Update the camera aspect ratio and mark the underlying view for resize.
    pub fn resized(&self, extent: [u32; 2]) {
        let input = self.camera_state();
        self.stretch.apply(&self.view.camera(), input, extent);
        self.view.must_be_resized();
    }
}
impl Drop for RenderView {
    fn drop(&mut self) {
        for structure in self.structures.drain(..) {
            structure.remove();
        }
        self.clear_solid_edges();
        self.status.clear();
        self.preview.clear();
        self.sketches.clear();
        self.datums.clear();
        self.client_graphics.clear();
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
    configure_projection(&camera, input, extent, &Default::default())?;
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
    stretch: &stretch::ViewStretch,
) -> Result<(), String> {
    if input.perspective {
        camera.set_projection_type(Graphic3dCameraProjection::Perspective);
        camera.set_fov_y(input.perspective_field_of_view());
    } else {
        camera.set_projection_type(Graphic3dCameraProjection::Orthographic);
    }
    stretch.apply(camera, input, extent);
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
    fn sketch_deflection(&self) -> Result<f64, String> {
        // Both sketch paths request the same half-pixel presentation error after zoom or resize.
        self.view
            .convert_pixel_to_view(1)
            .map(|length| length * 0.5)
            .map_err(|cause| cause.to_string())
    }
}
