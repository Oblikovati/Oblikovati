// SPDX-License-Identifier: GPL-2.0-only
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use crate::{HeadOptions, HeadSummary};
use crate::{HeadPresentation, HeadWindow};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[allow(unsafe_code)]
#[path = "native/addin_launch.rs"]
mod addin_launch;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[path = "native_preferences.rs"]
pub(crate) mod preferences;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use oblikovati_viewport::ViewportPresentation;
use oblikovati_viewport::{Viewport, ViewportEvent, ViewportRuntime, ViewportScene, ViewportWake};
mod saved_view;
use saved_view::{SavedWindowView, SketchCameraState};
pub struct NativeHeadWindow {
    capture_files: Box<dyn crate::WindowCaptureFiles>,
    capture_requests: Vec<crate::WindowCaptureJob>,
    exit_requested: bool,
    #[doc(hidden)]
    pub runtime: ViewportRuntime,
    validate_vulkan: bool,
    #[doc(hidden)]
    pub view: Viewport,
    orientation_transition: Option<orientation_transition::OrientationTransition>,
    #[doc(hidden)]
    pub drawing_windows: gui_loop::DrawingWindows,
    #[doc(hidden)]
    pub view_projection: oblikovati_gui::GuiViewProjection,
    marked_view: Option<oblikovati_viewport::ViewportCamera>,
    #[doc(hidden)]
    pub wake: ViewportWake,
    #[doc(hidden)]
    pub scene_status: Option<crate::HeadSceneStatus>,
    current_scene: Option<ViewportScene>,
    scene_depth_bounds: Option<scene_depth::SceneBounds>,
    presentation_bounds: Option<[[f64; 3]; 2]>,
    #[cfg(any(test, feature = "test-support"))]
    presentation_bounds_refreshes: usize,
    preview_background: Option<oblikovati_viewport::ViewportBackground>,
    #[doc(hidden)]
    pub sketch_scene: Option<crate::HeadSketchSceneUpdate>,
    #[doc(hidden)]
    pub sketch_overlay: crate::runtime::sketch_overlay::HeadSketchOverlayController,
    #[doc(hidden)]
    pub glyph_hover: Option<oblikovati_model::sketch_presentation::ViewportSketchFeedback>,
    glyph_target: Option<(
        oblikovati_model::document_sketch::DocumentSketchId,
        oblikovati_model::sketch::SketchConstraintId,
    )>,
    glyph_candidates: Option<(
        oblikovati_model::document_sketch::DocumentSketchId,
        Vec<oblikovati_gui::GuiConstraintCandidate>,
    )>,
    #[doc(hidden)]
    pub tool_hover: Option<oblikovati_model::sketch_presentation::ViewportSketchFeedback>,
    presented_spatial_source: Option<((u64, u64), [u64; 3])>,
    datum_declines: Vec<(oblikovati_model::feature::FeatureId, String)>,
    navigation: crate::navigation::DesktopNavigation,
    sketch_view: Option<SketchCameraState>,
    /// The window of a document in front; each keeps its own view while another is shown.
    /// What the title bar names: the active document, with its window number when it has one.
    #[doc(hidden)]
    pub document_title: Option<String>,
    status_pointer: Option<[i32; 2]>,
    status_projection: status_telemetry::StatusProjection,
    view_slot: u64,
    saved_views: std::collections::BTreeMap<u64, SavedWindowView>,
    wire_camera_stamp: Option<saved_view::WireCameraStamp>,
    #[doc(hidden)]
    pub command_notice: Option<crate::DesktopCommandNotice>,
    #[doc(hidden)]
    pub gui: Option<Box<gui_loop::NativeGui>>,
    #[cfg(target_os = "linux")]
    accessibility: crate::accessibility::unix::UnixFrameAccessibility,
    #[cfg(target_os = "windows")]
    accessibility: Option<crate::accessibility::windows::WindowsFrameAccessibility>,
    #[cfg(target_os = "macos")]
    accessibility: Option<crate::runtime::macos_accessibility::MacosFrameAccessibility>,
    #[cfg(target_os = "linux")]
    accessibility_bounds: [i32; 4],
    accessibility_title: String,
    injected_events: std::collections::VecDeque<ViewportEvent>,
    pending_declarative_events: Vec<oblikovati_gui::DeclarativeGuiEvent>,
    pending_update_snapshot: Option<oblikovati_gui::SoftwareUpdateSnapshot>,
    #[doc(hidden)]
    pub ribbon_settings_directory: Option<std::path::PathBuf>,
    gui_epoch: crate::clock::Instant,
    input_batch_now: Option<std::time::Duration>,
    #[doc(hidden)]
    pub clipboard: std::rc::Rc<clipboard::NativeClipboardChannel>,
    // Last so the GUI context drops before another test acquires the lease.
    #[cfg(any(test, feature = "test-support"))]
    _context_lease: crate::test_context::TestContextLease,
}
mod open;
mod orientation_transition;
mod scene_depth;
mod scene_status;
#[macro_use]
#[path = "native/view_inputs.rs"]
mod view_inputs;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use view_inputs::validate_window_extent;
mod head_window;
mod status_telemetry;
mod wire_camera;

mod capture;
#[cfg(target_os = "linux")]
mod clipboard;
#[cfg(any(target_os = "windows", target_os = "macos"))]
#[path = "native/clipboard_windows.rs"]
mod clipboard;
#[cfg(target_arch = "wasm32")]
#[path = "native/clipboard_web.rs"]
mod clipboard;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub(crate) mod owner;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use owner::{NativeDesktopOwner, NativeOwnerWake, native_owner_at, native_script_engine};
#[cfg(all(test, any(target_os = "linux", target_os = "windows")))]
use owner::{NativeScriptDesktop, native_owner, native_script_owner};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod run;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use run::{run_native, run_native_documents, run_native_documents_with_automation};
// AppKit forbids NSWindow creation off the process main thread, whereas cargo test/nextest
// runs #[test] functions on worker threads; macOS native window coverage runs out-of-process
// via `oblikovati-bdd`.
#[cfg(all(test, not(target_os = "macos")))]
mod navigation_tests;
#[cfg(all(test, not(target_os = "macos")))]
mod owner_tests;
#[cfg(all(any(test, feature = "test-support"), not(target_os = "macos")))]
pub(crate) mod scene_tests;
#[cfg(all(test, not(target_os = "macos")))]
mod startup_tests;
#[cfg(all(test, not(target_os = "macos")))]
mod tests;

#[cfg(all(test, target_os = "linux"))]
#[allow(unsafe_code)]
mod addin_services_tests;
#[cfg(all(test, target_os = "linux"))]
mod automation_tests;
#[cfg(all(test, not(target_os = "macos")))]
mod history_tests;
mod projection;
pub(crate) use projection::{sketch_plane_from_viewport, viewport_plane};
#[cfg(all(test, not(target_os = "macos")))]
mod save_tests;
mod sketch_display;
mod sketch_edit;
mod title;

mod gui_composition;
#[cfg(all(test, not(target_os = "macos")))]
mod sketch_display_tests;
#[cfg(all(test, target_os = "linux"))]
mod spatial_sketch_drag_tests;

mod accessibility;
#[cfg(all(test, not(target_os = "macos")))]
mod gui_composition_tests;
mod gui_loop;
