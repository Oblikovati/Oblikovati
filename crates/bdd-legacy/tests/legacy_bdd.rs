// SPDX-License-Identifier: GPL-2.0-only
//! Compiled legacy white-box Cucumber BDD runner across `application`, `sketch`, `solid-model`,
//! `assembly`, and `sketch3d` pending migration into `crates/bdd` (#4298).

#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub use oblikovati_head::{
    DesktopCommandNotice, DesktopDispatchOptions, DesktopObservations, DesktopOwner,
    DesktopScripts, DesktopWindowCaptures, HeadConstraintMark, HeadDatumPlaneUpdate,
    HeadDimensionAnnotation, HeadDimensionAnnotations, HeadGuiUpdate, HeadOptions,
    HeadOrientationFitFrame, HeadPresentation, HeadSceneUpdate, HeadSketchEdit,
    HeadSketchSceneUpdate, HeadSketchWork, HeadSummary, HeadWindow, HeadWork, HeadWorkStatus,
    NativeAddInDesktop, NativeHeadWindow, ScriptDocumentOwner, run_window, run_window_with_owner,
};

#[cfg(target_os = "linux")]
#[allow(unused_imports)]
// `drawing_fixture_replay` remains re-exported for `application/document-opening/drawing_fixture.rs`.
pub use oblikovati_head::legacy_bdd_bridge::{
    NativeWindowCaptureFiles, WindowCaptureFiles, capture_png, drawing_fixture_replay, frames,
    owner, part_scene, part_view_display, scene_fixture, sketch_geometric, sketch_image_decode,
    startup, test_context, view_orientation, work, work_sketch,
};

#[cfg(target_os = "linux")]
#[path = "."]
pub mod native {
    #[allow(unused_imports)]
    pub use oblikovati_head::legacy_bdd_bridge::native::*;

    #[allow(dead_code)]
    #[path = "native_gui_loop.rs"]
    pub mod gui_loop_tests;
}
