// SPDX-License-Identifier: GPL-2.0-only
//! Owned desktop viewports over the published Martensite device and presentation path.
mod background;
pub use background::ViewportBackground;
mod clipboard;
#[cfg(any(target_os = "linux", target_os = "windows", test))]
mod display_identity;
mod window_frame;
pub use window_frame::{LEAST_WINDOW_SIZE, ViewportWindowAction};
mod input;
pub mod win32_frame_math;
pub use clipboard::ViewportClipboard;
#[cfg(target_os = "linux")]
pub use clipboard::{NativeClipboardEndpoint, NativeClipboardHandoff, NativeClipboardOptions};
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32",
    test
))]
mod fit_region;
mod keyboard;
pub use input::{
    ViewportButton, ViewportInput, ViewportKey, ViewportModifiers, ViewportNavigation,
};
pub use keyboard::ViewportPhysicalKey;
pub use oblikovati_command_core::viewport_keyboard_keys;
mod live_clipping;
mod plane_frame;
pub use plane_frame::{VIEWPORT_PROJECTION_MIN_NORMAL_COSINE, ViewportPlaneFrame};
mod presentation;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod press_clock;
mod scene_placement;
pub use live_clipping::clip_scene_with_planes;
mod view_ray;
pub use view_ray::{ViewClip, ViewRay, ViewSpan};
mod section_clip;
pub use section_clip::{
    ClippedScene, SECTION_CAP_COLOR, SectionClipMode, SectionClipPlane, clip_scene_with_section,
};
mod client_graphics;
pub use client_graphics::{
    ViewportCorner, ViewportGraphic, ViewportGraphicShape, ViewportLinePattern, ViewportPointMark,
};
mod point_cloud;
pub use point_cloud::ViewportCloudPoint;
mod view_look;
pub use view_look::{
    ViewportEdges, ViewportFaces, ViewportLight, ViewportLightKind, ViewportLightRig, ViewportLook,
};
mod datum_axis;
mod datum_plane;
mod diagnostic_shader;
mod extrude_arrow;
#[path = "scene/normal.rs"]
mod render_normal;
pub use datum_axis::ViewportDatumAxis;
pub use datum_plane::ViewportDatumPlane;
pub use diagnostic_shader::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig,
    ViewportDiagnosticShader, ZebraColorScheme, ZebraDirection, ZebraShaderConfig, zebra_band_rgba,
};
pub use extrude_arrow::{EXTRUDE_ARROW_COLOR, extrude_direction_arrow_triangles};
mod sketch_grid;
pub use sketch_grid::ViewportGridLines;
mod types;
pub use types::{
    ViewportCamera, ViewportCapture, ViewportEvent, ViewportGuiSubmission, ViewportOptions,
    ViewportPresentation, ViewportPreviewPixels, ViewportScene, ViewportTriangle,
};
mod web_input;
pub use web_input::{
    WebKeyEvent, WebModifiers, WebPointerEvent, WebPointerKind, WebResizeEvent, WebWheelEvent,
    translate_dom_code, translate_web_key, translate_web_pointer, translate_web_resize,
    translate_web_wheel,
};
mod web_clipboard;
pub use web_clipboard::WebClipboard;
mod macos_input;
pub use macos_input::{
    MACOS_FLAG_COMMAND, MACOS_FLAG_CONTROL, MACOS_FLAG_OPTION, MACOS_FLAG_SHIFT, ScrollAccumulator,
    appkit_point_to_physical, is_supported_open_document, macos_event_milliseconds,
    macos_keycode_to_physical, macos_modifier_flags, macos_text_chars, physical_to_logical_size,
};
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod macos;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
mod renderer;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
mod runtime;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
mod scene;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
mod target;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
pub use wayland::clipboard::WaylandClipboard;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
pub mod web;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
mod win32;
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
mod x11;
#[cfg(target_os = "linux")]
use linux as native;
#[cfg(target_os = "macos")]
use macos as native;
#[cfg(target_os = "macos")]
pub use macos::{
    MacosClipboard, drain_macos_menu_commands, drain_macos_open_documents,
    take_macos_terminate_requested,
};
#[cfg(target_arch = "wasm32")]
use web as native;
#[cfg(target_os = "windows")]
use win32 as native;
#[cfg(target_os = "windows")]
pub use win32::WindowsClipboard;
#[cfg(target_os = "macos")]
#[path = "macos/wake.rs"]
#[allow(unsafe_code)]
mod wake;
#[cfg(target_os = "windows")]
#[path = "win32/wake.rs"]
#[allow(unsafe_code)]
mod wake;
#[cfg(target_arch = "wasm32")]
#[path = "web/wake.rs"]
mod wake;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
pub use runtime::{Viewport, ViewportRuntime};

#[cfg(target_os = "linux")]
mod wake;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
pub use wake::{ViewportReady, ViewportWake};

#[path = "gui/packet.rs"]
mod gui_packet;
#[path = "gui/resources.rs"]
mod gui_resources;
pub use gui_packet::{GuiAtlas, GuiBatch, GuiFrame, GuiVertex};
pub use gui_resources::{GuiTextureKey, GuiTextureResources, GuiTextureSource};
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
#[path = "gui/render.rs"]
mod gui_render;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
pub use gui_render::{GuiFrameCompiler, compile_gui_frame};

mod sketch_overlay;
pub use sketch_overlay::{ViewportSketchOverlaySource, ViewportSketchPreviewSource};
mod spatial_preview;
pub use spatial_preview::ViewportSpatialPreview;

#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
mod camera_transition;
mod sketch_camera;
#[cfg(test)]
mod sketch_camera_tests;
#[cfg(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_arch = "wasm32"
))]
pub use camera_transition::ViewportCameraTransition;

pub mod assembly_presentation;
