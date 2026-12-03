// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    ViewportCamera, ViewportCapture, ViewportEvent, ViewportOptions, ViewportPresentation,
    ViewportScene, native::NativeWindow, renderer::RenderView, target::ViewTarget,
};
use martensite_render_core::Graphic3dRenderDriver;
use martensite_tkernel::standard::Handle;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
mod debug_colors;
mod fit;
#[cfg(target_os = "linux")]
mod preview_capture;
mod projection_cache;
#[path = "view_history.rs"]
mod view_history;
#[cfg(target_os = "linux")]
use crate::linux::NativeLinux;
struct RuntimeState {
    driver: Handle<Graphic3dRenderDriver>,
    #[cfg(target_os = "linux")]
    linux: Option<NativeLinux>,
    #[cfg(target_os = "windows")]
    native_windows: bool,
    next_view: Cell<u64>,
}
/// One owner's renderer runtime. Vulkan resources stay in Martensite; this type cannot be sent to a worker.
///
/// ```compile_fail
/// fn require_send<T: Send>() {}
/// require_send::<oblikovati_viewport::ViewportRuntime>();
/// ```
pub struct ViewportRuntime {
    state: Rc<RuntimeState>,
}
mod runtime_owner;

/// Kernel views retire before their native target; the shared runtime outlives both.
///
/// ```compile_fail
/// fn require_send<T: Send>() {}
/// require_send::<oblikovati_viewport::Viewport>();
/// ```
pub struct Viewport {
    render: Option<RenderView>,
    target: Option<ViewTarget>,
    _runtime: Rc<RuntimeState>,
    id: u64,
    scene: u64,
    camera: u64,
    surface: u64,
    extent: [u32; 2],
    completed: Option<[u64; 4]>,
    overlay: u64,
    gui_surface: Option<u64>,
    view_history: VecDeque<crate::renderer::SavedViewCamera>,
    layout_framing: Option<crate::fit_region::FitFraming>,
    projection_cache: RefCell<projection_cache::ProjectionCache>,
    #[cfg(target_os = "linux")]
    preview_rgb: martensite_tkservice::image::ImagePixMap,
}
impl Viewport {
    /// Report whether the drawable belongs to Wayland, for example when opening its clipboard.
    #[cfg(target_os = "linux")]
    pub fn uses_wayland(&self) -> bool {
        matches!(
            &self.target,
            Some(ViewTarget::Native(window)) if matches!(window.as_ref(), NativeWindow::Wayland(_))
        )
    }
    /// Bind a clipboard to a live Wayland window, for example with a 1 MiB text limit.
    #[cfg(target_os = "linux")]
    pub fn wayland_clipboard(&self, byte_limit: usize) -> Option<crate::WaylandClipboard> {
        let Some(ViewTarget::Native(window)) = &self.target else {
            return None;
        };
        match window.as_ref() {
            NativeWindow::Wayland(window) => Some(window.clipboard(byte_limit)),
            NativeWindow::X11(_) => None,
        }
    }
    /// Physical pixels per logical UI unit reported by the window system.
    /// Example: `let density = viewport.backing_scale();`.
    pub fn backing_scale(&self) -> f32 {
        #[cfg(any(target_os = "linux", target_os = "windows", target_arch = "wasm32"))]
        if let Some(ViewTarget::Native(native)) = self.target.as_ref() {
            return native.backing_scale();
        }
        1.0
    }
    /// Enqueue a translated browser DOM event for the next `poll_events` call.
    /// Example: `viewport.push_event(ViewportEvent::Expose);`.
    #[cfg(target_arch = "wasm32")]
    pub fn push_event(&self, event: ViewportEvent) {
        if let Some(ViewTarget::Native(native)) = self.target.as_ref() {
            native.push_event(event);
        }
    }
    /// Read this runtime's view identity; example: `viewport.id()` tags captures.
    pub fn id(&self) -> u64 {
        self.id
    }
    fn live(&self) -> Result<&RenderView, String> {
        self.render
            .as_ref()
            .ok_or_else(|| format!("viewport {}: expected a live view", self.id))
    }
    fn generations(&self) -> [u64; 4] {
        [self.scene, self.camera, self.surface, self.overlay]
    }
    /// Return the scene, camera, surface, and overlay generations last presented together.
    /// Example: `view.completed_generations()` can match a previously captured preview.
    pub fn completed_generations(&self) -> Option<[u64; 4]> {
        self.completed
    }
    /// Apply application colours independently of geometry; example: `viewport.set_background(ViewportBackground::Solid([0, 0, 0]))?`.
    pub fn set_background(
        &mut self,
        background: crate::ViewportBackground,
    ) -> Result<bool, String> {
        if self.live()?.background == Some(background) {
            return Ok(false);
        }
        let next = next_generation(self.scene)?;
        self.render
            .as_mut()
            .expect("live view")
            .set_background(background)?;
        self.scene = next;
        self.completed = None;
        Ok(true)
    }
    /// Replace validated presentation inputs; example: `viewport.submit(&scene)?`.
    pub fn submit(&mut self, scene: &ViewportScene) -> Result<(), String> {
        self.live()?;
        let next = next_generation(self.scene)?;
        self.render.as_mut().expect("live view").submit(scene)?;
        self.scene = next;
        self.completed = None;
        Ok(())
    }
    /// Replace a validated orthographic camera atomically; example: `viewport.set_camera(camera)?`.
    pub fn set_camera(&mut self, camera: ViewportCamera) -> Result<(), String> {
        self.live()?;
        self.refresh_extent()?;
        let next = next_generation(self.camera)?;
        let extent = self.extent;
        self.projection_cache.get_mut().clear();
        self.render
            .as_mut()
            .expect("live view")
            .camera(camera, extent)?;
        self.camera = next;
        self.completed = None;
        Ok(())
    }
    /// Read the current kernel camera without exposing a mutable handle; example: `viewport.camera_state()?`.
    pub fn camera_state(&self) -> Result<ViewportCamera, String> {
        self.live().map(RenderView::camera_state)
    }
    /// Apply camera input and invalidate only a changed frame; example: `viewport.navigate(ViewportNavigation::Pan([10, 0]))?`.
    pub fn navigate(&mut self, command: crate::ViewportNavigation) -> Result<bool, String> {
        self.live()?;
        self.refresh_extent()?;
        command.validate(self.extent)?;
        if command.is_stationary() {
            return Ok(false);
        }
        let next = next_generation(self.camera)?;
        let framing = match command {
            crate::ViewportNavigation::Fit { .. } | crate::ViewportNavigation::Home { .. } => {
                self.current_layout_framing()
            }
            _ => None,
        };
        if !self.apply_camera_navigation(command, framing)? {
            return Ok(false);
        }
        self.camera = next;
        self.completed = None;
        Ok(true)
    }
    /// Resize and report actual drawable size; example: `viewport.resize([800,600])?`.
    pub fn resize(&mut self, extent: [u32; 2]) -> Result<[u32; 2], String> {
        self.live()?;
        next_generation(self.camera)?;
        next_generation(self.surface)?;
        let actual = self.target.as_ref().expect("live target").resize(extent)?;
        self.completed = None;
        self.resized(actual)?;
        Ok(actual)
    }
    fn resized(&mut self, extent: [u32; 2]) -> Result<(), String> {
        let camera = next_generation(self.camera)?;
        let surface = next_generation(self.surface)?;
        self.projection_cache.get_mut().clear();
        self.live()?.resized(extent);
        self.camera = camera;
        self.surface = surface;
        self.extent = extent;
        self.completed = None;
        Ok(())
    }
    /// Access the owning Win32 window's Unicode clipboard.
    #[cfg(target_os = "windows")]
    pub fn native_clipboard(&self) -> Result<crate::WindowsClipboard, String> {
        self.live()?;
        match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => Ok(native.clipboard()),
            ViewTarget::Offscreen(_) => Err("clipboard: expected a native owner window".into()),
        }
    }

    /// Read a native text-input decline without stopping rendering or commands.
    /// Example: `viewport.text_input_issue()?` supplies the GUI health message.
    pub fn text_input_issue(&self) -> Result<Option<String>, String> {
        self.live()?;
        Ok(match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => native.text_input_issue(),
            ViewTarget::Offscreen(_) => None,
        })
    }
    /// Poll bounded native lifecycle events; offscreen targets have no native events.
    /// Example: `viewport.poll_events(32)?` lets the owner react to close requests.
    pub fn poll_events(&mut self, limit: usize) -> Result<Vec<ViewportEvent>, String> {
        self.live()?;
        let events = match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => native.poll(limit)?,
            ViewTarget::Offscreen(_) => Vec::new(),
        };
        self.observe_visibility(&events)?;
        self.refresh_extent()?;
        Ok(events)
    }
    fn observe_visibility(&mut self, events: &[ViewportEvent]) -> Result<(), String> {
        for event in events {
            if matches!(event, ViewportEvent::Mapped(_)) {
                self.record_mapping_surface(next_generation(self.surface)?);
            }
        }
        Ok(())
    }
    fn refresh_extent(&mut self) -> Result<(), String> {
        let actual = self.target.as_ref().expect("live target").extent();
        if actual == self.extent {
            return Ok(());
        }
        self.completed = None;
        self.resized(actual)
    }
    /// Synchronize the drawable and camera without consuming input events.
    /// Example: `view.synchronize_projection_extent()?` before projecting annotations.
    pub fn synchronize_projection_extent(&mut self) -> Result<bool, String> {
        self.live()?;
        let before = self.extent;
        self.refresh_extent()?;
        Ok(self.extent != before)
    }
    /// Map or hide a native target without a second renderer; example: `viewport.set_mapped(false)?`.
    pub fn set_mapped(&mut self, mapped: bool) -> Result<(), String> {
        self.live()?;
        let Some(ViewTarget::Native(native)) = &self.target else {
            return Err(format!("viewport {}: expected a native target", self.id));
        };
        let surface = next_generation(self.surface)?;
        self.completed = None;
        native.mapped(mapped)?;
        self.record_mapping_surface(surface);
        Ok(())
    }
    fn record_mapping_surface(&mut self, surface: u64) {
        self.completed = None;
        if self.gui_surface == Some(self.surface) {
            self.gui_surface = Some(surface);
        }
        self.surface = surface;
    }
    /// Present and return only a fresh completed frame; example: `let capture=viewport.redraw()?;`.
    pub fn redraw(&mut self) -> Result<ViewportCapture, String> {
        match self.present()? {
            ViewportPresentation::Completed(capture) => Ok(capture),
            ViewportPresentation::SurfaceChanged(extent) => Err(format!(
                "viewport {} changed extent to {extent:?} during redraw: expected a new frame",
                self.id
            )),
        }
    }
    /// Present once and distinguish an observed resize from a renderer fault.
    /// Example: schedule a new frame after `ViewportPresentation::SurfaceChanged(extent)`.
    pub fn present(&mut self) -> Result<ViewportPresentation, String> {
        if !self.draw_current_frame()? {
            return Ok(ViewportPresentation::SurfaceChanged(self.extent));
        }
        self.capture_completed_surface()
    }
    /// Present on X11 and defer reading pixels until requested.
    /// Example: `view.present_without_capture()?` returns false when the surface changed.
    #[cfg(target_os = "linux")]
    pub fn present_without_capture(&mut self) -> Result<bool, String> {
        self.present_frame()
    }
    fn draw_current_frame(&mut self) -> Result<bool, String> {
        Ok(self.draw_current_surface()? && self.observe_draw_extent()?.is_none())
    }
    fn capture_completed_surface(&mut self) -> Result<ViewportPresentation, String> {
        self.completed = None;
        // #4032 / Martensite #501: viewport captures only consume RGBA, so skip depth readback.
        let result = self.live()?.renderer.capture_color();
        let Some(frame) = self.checked_gui_result(result, "capture")? else {
            return Ok(ViewportPresentation::SurfaceChanged(self.extent));
        };
        if let Some(extent) = self.observe_draw_extent()? {
            return Ok(ViewportPresentation::SurfaceChanged(extent));
        }
        self.require_frame_extent([frame.width, frame.height])?;
        #[cfg(target_os = "windows")]
        if let Some(ViewTarget::Native(native)) = &self.target {
            native.present(self.extent, &frame.rgba)?;
        }
        self.completed = Some(self.generations());
        Ok(ViewportPresentation::Completed(self.capture_from(frame)))
    }
    fn draw_current_surface(&mut self) -> Result<bool, String> {
        self.completed = None;
        self.live()?;
        self.refresh_extent()?;
        self.target
            .as_ref()
            .expect("live target")
            .require_presentation()?;
        // #3630: a resized GUI must be reattached before the kernel consumes its packet.
        if self
            .gui_surface
            .is_some_and(|surface| surface != self.surface)
        {
            return Ok(false);
        }
        self.redraw_current_layers()
    }
    fn redraw_current_layers(&mut self) -> Result<bool, String> {
        let preview = self.live()?.preview_source();
        self.set_sketch_preview(preview.as_ref())?;
        self.refresh_sketch_display()?;
        let result = self.live()?.renderer.try_present();
        self.checked_gui_result(result, "redraw")
            .map(|draw| draw.is_some())
    }
    fn observe_draw_extent(&mut self) -> Result<Option<[u32; 2]>, String> {
        if self.target.as_ref().expect("live target").extent() == self.extent {
            return Ok(None);
        }
        self.refresh_extent()?;
        Ok(Some(self.extent))
    }
    /// Read only a current successful frame; example: `viewport.capture()?` refuses stale source/camera/size.
    pub fn capture(&self) -> Result<ViewportCapture, String> {
        self.require_current_frame()?;
        let frame = self
            .live()?
            .renderer
            .capture_color()
            .map_err(|error| format!("viewport {} capture: {error}", self.id))?;
        self.require_frame_extent([frame.width, frame.height])?;
        Ok(self.capture_from(frame))
    }
    fn capture_from(&self, frame: martensite_render_core::FrameCapture) -> ViewportCapture {
        ViewportCapture {
            view_id: self.id,
            scene_generation: self.scene,
            camera_generation: self.camera,
            surface_generation: self.surface,
            overlay_generation: self.overlay,
            extent: self.extent,
            rgba: frame.rgba,
        }
    }
    fn require_frame_extent(&self, extent: [u32; 2]) -> Result<(), String> {
        if extent == self.extent {
            return Ok(());
        }
        Err(format!(
            "viewport frame {extent:?}: expected extent {:?}",
            self.extent
        ))
    }
    fn require_current_frame(&self) -> Result<(), String> {
        self.live()?;
        let target = self.target.as_ref().expect("live target");
        target.require_presentation()?;
        if self.completed != Some(self.generations()) || target.extent() != self.extent {
            return Err(format!(
                "viewport {} frame {:?}: expected completed current generations {:?} and extent {:?}",
                self.id,
                self.completed,
                self.generations(),
                self.extent
            ));
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    /// Capture the actual X11 drawable independently of GPU readback; example: `viewport.native_pixels()?`.
    pub fn native_pixels(&self) -> Result<Vec<u8>, String> {
        self.live()?;
        match self.target.as_ref().expect("live target") {
            ViewTarget::Native(native) => native.pixels(),
            ViewTarget::Offscreen(_) => {
                Err(format!("viewport {}: expected a native drawable", self.id))
            }
        }
    }
    /// Retire kernel views before releasing the native window; example: `viewport.close()` is idempotent.
    pub fn close(&mut self) {
        self.projection_cache.get_mut().clear();
        self.completed = None;
        self.render.take();
        self.target.take();
    }
}
impl Drop for Viewport {
    fn drop(&mut self) {
        self.close();
    }
}
fn next_generation(current: u64) -> Result<u64, String> {
    current
        .checked_add(1)
        .ok_or_else(|| format!("viewport generation {current}: expected an incrementable u64"))
}

#[cfg(all(test, target_os = "linux"))]
#[path = "../tests/render_capture_timing.rs"]
mod render_capture_timing;
#[cfg(test)]
#[path = "../tests/recorded.rs"]
mod tests;

mod title;

impl Viewport {
    /// Show screen-space command feedback through the existing kernel view.
    /// Example: `viewport.set_status_text("Saved part.opd")?`; an empty string clears it.
    pub fn set_status_text(&mut self, text: &str) -> Result<bool, String> {
        self.update_overlay(|render| render.status_text(text))
    }
}

mod projection;
mod spatial_projection;

mod sketch_preview;

mod sketch_display;

impl Viewport {
    /// Replace reference planes without modifying solid geometry; example: `view.set_datum_planes(&planes)?`.
    pub fn set_datum_planes(
        &mut self,
        planes: &[crate::ViewportDatumPlane],
    ) -> Result<bool, String> {
        self.update_overlay(|render| render.datum_planes(planes))
    }

    /// Replace reference work axes without modifying solid geometry; example: `view.set_datum_axes(&axes)?`.
    pub fn set_datum_axes(&mut self, axes: &[crate::ViewportDatumAxis]) -> Result<bool, String> {
        self.update_overlay(|render| render.datum_axes(axes))
    }

    fn update_overlay(
        &mut self,
        replace: impl FnOnce(&mut RenderView) -> Result<bool, String>,
    ) -> Result<bool, String> {
        self.live()?;
        self.refresh_extent()?;
        let next = next_generation(self.overlay)?;
        if !replace(self.render.as_mut().expect("live view"))? {
            return Ok(false);
        }
        self.overlay = next;
        self.completed = None;
        Ok(true)
    }
}

pub(crate) mod event_sources;
mod gui_composition;

mod gui_outcomes;
mod webgpu_present;
