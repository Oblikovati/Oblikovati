// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-viewport`: normalized raw input events (forwarding directly into `KeyboardRouter`),
//! viewport camera & history, scene assembly from `EvaluatedPart`, section clipping,
//! diagnostic shading, and deterministic RGBA framebuffer capture (T10 #4273).

mod camera;
mod capture;
mod input;
mod scene;

pub use camera::{ViewHistory, ViewportCamera, ViewportNavigation};
pub use capture::{ViewportCapture, render_scene_rgba};
pub use input::{
    ViewportButton, ViewportEvent, ViewportPointerEvent, ViewportPointerKind, ViewportWheelEvent,
};
pub use scene::{
    Rgba, SectionClipMode, SectionClipPlane, ViewportBackground, ViewportDatumAxis,
    ViewportDatumPlane, ViewportDiagnosticMode, ViewportScene, ViewportTriangle,
    apply_diagnostic_shading, build_scene_from_part, clip_scene_with_section,
};
