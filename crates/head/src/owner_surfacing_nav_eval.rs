// SPDX-License-Identifier: GPL-2.0-only
//! Live Class-A viewport navigation, pick engine, 2D sketch canvas, markup layers,
//! locator registry, and visual clip state owned by `DesktopOwner` (#4248, #4256, #4260, #4261).

use oblikovati_model::surfacing::{
    ConstructionAidRegistry,
    canvas::SketchCanvasLayer,
    deform::MarkupLayer,
    eval_tools::VisualClipState,
    locators::LocatorRegistry,
    studio::{StudioCameraController, StudioShellState, SurfacingPickEngine},
};

/// Live navigation, picking, canvas, markup, locator, and visual-clip state held on `DesktopOwner`.
#[derive(Clone, Debug, Default)]
pub(in crate::owner) struct DesktopSurfacingNavEvalState {
    pub camera: StudioCameraController,
    pub scene_pick: SurfacingPickEngine,
    pub sketch_canvas: Option<SketchCanvasLayer>,
    pub visual_clip: VisualClipState,
    pub locators: LocatorRegistry,
    pub markup_layers: Vec<MarkupLayer>,
}

impl_desktop_owner! {
    /// Inspect the live Class-A construction aids registry owned by this `DesktopOwner`.
    pub fn construction_aids(&self) -> &ConstructionAidRegistry {
        &self.construction_aids
    }

    /// Mutably access the live Class-A construction aids registry owned by this `DesktopOwner`.
    pub fn construction_aids_mut(&mut self) -> &mut ConstructionAidRegistry {
        &mut self.construction_aids
    }

    /// Mutably access the active Studio shell state (display layers, bookmarks, toggles).
    pub fn studio_shell_mut(&mut self) -> &mut StudioShellState {
        &mut self.surfacing_studio.studio_shell
    }

    /// Inspect the live Studio camera & viewport navigation controller.
    pub fn studio_camera(&self) -> &StudioCameraController {
        &self.surfacing_studio.nav_eval.camera
    }

    /// Mutably access the live Studio camera & viewport navigation controller.
    pub fn studio_camera_mut(&mut self) -> &mut StudioCameraController {
        &mut self.surfacing_studio.nav_eval.camera
    }

    /// Inspect the live Class-A surfacing scene & pick engine.
    pub fn surfacing_scene(&self) -> &SurfacingPickEngine {
        &self.surfacing_studio.nav_eval.scene_pick
    }

    /// Mutably access the live Class-A surfacing scene & pick engine.
    pub fn surfacing_scene_mut(&mut self) -> &mut SurfacingPickEngine {
        &mut self.surfacing_studio.nav_eval.scene_pick
    }

    /// Inspect the active 2D sketch canvas layer, if one exists.
    pub fn sketch_canvas(&self) -> Option<&SketchCanvasLayer> {
        self.surfacing_studio.nav_eval.sketch_canvas.as_ref()
    }

    /// Mutably access the active 2D sketch canvas layer slot.
    pub fn sketch_canvas_mut(&mut self) -> &mut Option<SketchCanvasLayer> {
        &mut self.surfacing_studio.nav_eval.sketch_canvas
    }

    /// Inspect the live visual clip plane state.
    pub fn visual_clip(&self) -> &VisualClipState {
        &self.surfacing_studio.nav_eval.visual_clip
    }

    /// Mutably access the live visual clip plane state.
    pub fn visual_clip_mut(&mut self) -> &mut VisualClipState {
        &mut self.surfacing_studio.nav_eval.visual_clip
    }

    /// Inspect the live precision locator registry.
    pub fn locator_registry(&self) -> &LocatorRegistry {
        &self.surfacing_studio.nav_eval.locators
    }

    /// Mutably access the live precision locator registry.
    pub fn locator_registry_mut(&mut self) -> &mut LocatorRegistry {
        &mut self.surfacing_studio.nav_eval.locators
    }

    /// Inspect the live 3D markup annotation layers.
    pub fn markup_layers(&self) -> &[MarkupLayer] {
        &self.surfacing_studio.nav_eval.markup_layers
    }

    /// Mutably access the live 3D markup annotation layers.
    pub fn markup_layers_mut(&mut self) -> &mut Vec<MarkupLayer> {
        &mut self.surfacing_studio.nav_eval.markup_layers
    }
}
