// SPDX-License-Identifier: GPL-2.0-only
//! Migrated native viewport sketch & prism integration tests exercising the pure
//! `oblikovati-viewport` overlay traits via `HeadSketchOverlayController` (#4308).

use oblikovati_head::runtime::sketch_overlay::HeadSketchOverlayController;
use oblikovati_model::sketch_presentation::{
    ViewportSketchDecline, ViewportSketchDisplay, ViewportSketchFeedback, ViewportSketchHover,
    ViewportSketchPreview, ViewportSketchSelection,
};
#[allow(dead_code)]
use oblikovati_model::test_sketch_prism as sketch_fixture;
use oblikovati_viewport::{
    Viewport as RawViewport, ViewportCamera, ViewportCapture, ViewportOptions,
    ViewportPresentation, ViewportRuntime as RawViewportRuntime, ViewportScene, ViewportTriangle,
    ViewportWake,
};
use std::ops::{Deref, DerefMut};
use std::time::{Duration, Instant};

mod point_preview;
mod prism;
mod sketch_display;
mod sketch_hover;
mod sketch_palette;
mod sketch_preview;

pub(super) struct ViewportRuntime(RawViewportRuntime);

impl ViewportRuntime {
    pub(super) fn new(options: ViewportOptions) -> Result<Self, String> {
        RawViewportRuntime::new(options).map(Self)
    }

    pub(super) fn open_window(&self, title: &str, extent: [u32; 2]) -> Result<Viewport, String> {
        self.0.open_window(title, extent).map(Viewport::new)
    }

    pub(super) fn open_document_window(
        &self,
        title: &str,
        extent: [u32; 2],
    ) -> Result<Viewport, String> {
        self.0
            .open_document_window(title, extent)
            .map(Viewport::new)
    }

    pub(super) fn open_offscreen(&self, extent: [u32; 2]) -> Result<Viewport, String> {
        self.0.open_offscreen(extent).map(Viewport::new)
    }
}

impl Deref for ViewportRuntime {
    type Target = RawViewportRuntime;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub(super) struct Viewport {
    view: RawViewport,
    overlay: HeadSketchOverlayController,
}

impl Viewport {
    fn new(view: RawViewport) -> Self {
        Self {
            view,
            overlay: HeadSketchOverlayController::default(),
        }
    }

    pub(super) fn set_sketch_display(
        &mut self,
        sketches: &[ViewportSketchDisplay],
    ) -> Result<bool, String> {
        self.overlay.set_display(&mut self.view, sketches)
    }

    pub(super) fn set_sketch_selection(
        &mut self,
        selected: &ViewportSketchSelection,
    ) -> Result<bool, String> {
        self.overlay.set_selection(&mut self.view, selected)
    }

    pub(super) fn set_sketch_hover(
        &mut self,
        hover: Option<&ViewportSketchHover>,
    ) -> Result<bool, String> {
        self.overlay.set_hover(&mut self.view, hover)
    }

    pub(super) fn set_sketch_feedback(
        &mut self,
        feedback: Option<&ViewportSketchFeedback>,
    ) -> Result<bool, String> {
        self.overlay.set_feedback(&mut self.view, feedback)
    }

    pub(super) fn set_sketch_preview(
        &mut self,
        preview: Option<&ViewportSketchPreview>,
    ) -> Result<bool, String> {
        self.overlay.set_preview(&mut self.view, preview)
    }

    pub(super) fn sketch_display_declines(&self) -> Result<Vec<ViewportSketchDecline>, String> {
        self.overlay.declines(&self.view)
    }
}

impl Deref for Viewport {
    type Target = RawViewport;
    fn deref(&self) -> &Self::Target {
        &self.view
    }
}

impl DerefMut for Viewport {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.view
    }
}

fn scene() -> ViewportScene {
    ViewportScene {
        background: [0., 0., 1.],
        triangles: vec![ViewportTriangle {
            face_index: None,
            positions: [[-8., -8., 0.], [8., -8., 0.], [0., 8., 0.]],
            normals: None,
            color: [1., 0., 0., 1.],
        }],
    }
}

fn complete_surface_frame(view: &mut Viewport) -> ViewportCapture {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match view.present().unwrap() {
            ViewportPresentation::Completed(capture) => return capture,
            ViewportPresentation::SurfaceChanged(_) => {
                assert!(view.capture().is_err());
                assert!(
                    Instant::now() < deadline,
                    "expected a stable native surface within three seconds"
                );
                view.poll_events(64).unwrap();
            }
        }
    }
}

fn await_presented_pixels(view: &Viewport, capture: &ViewportCapture) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let pixels = view.native_pixels();
        if pixels.as_ref().is_ok_and(|pixels| pixels == &capture.rgba) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "native viewport {} at {:?}: expected current GPU pixels, {}",
            view.id(),
            capture.extent,
            pixels.err().as_deref().unwrap_or("pixels differed"),
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn resize_native(view: &mut Viewport, extent: [u32; 2]) {
    view.resize(extent).unwrap();
    let wake = ViewportWake::new().unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let actual = view.drawable_extent().unwrap();
        if actual == extent {
            return;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        assert!(
            !remaining.is_zero(),
            "native extent {actual:?}: expected {extent:?}"
        );
        view.wait_events(&wake, Some(remaining)).unwrap();
        view.poll_events(64).unwrap();
    }
}

#[test]
fn meshed_prism_presentation_renders_with_correct_depth_and_placement() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    prism::verify_meshed_prism(&runtime);
    assert!(runtime.validation_errors().unwrap().is_empty());
}
