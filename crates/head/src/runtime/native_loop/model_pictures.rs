// SPDX-License-Identifier: GPL-2.0-only
//! Pictures of the model for the Save As window, without the controls of the application (#4422).

mod window_images;

use crate::runtime::{DesktopRuntime, shell_actions::pictures::ModelPicture};
use oblikovati_gui::GuiPreviewImage;
use oblikovati_viewport::{ViewportNavigation, ViewportRuntime};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// The size of the picture in a saved file.
const EXTENT: [u32; 2] = [256, 144];
const FIT_MARGIN: f64 = 0.1;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Draw each picture that the Save As window asked for, and give it to that window. Then write
    /// the pictures of Export Current Window.
    pub(in crate::runtime) fn draw_requested_pictures(&mut self, renderer: &ViewportRuntime) {
        for request in std::mem::take(&mut self.frame.picture_requests) {
            let picture = self.draw_picture(renderer, request);
            self.deliver_picture(request, picture);
        }
        self.write_window_images(renderer);
    }

    fn deliver_picture(&mut self, request: ModelPicture, picture: Result<GuiPreviewImage, String>) {
        match (request, picture) {
            (ModelPicture::Current, Ok(image)) => self.shell.receive_window_preview(image),
            (ModelPicture::Current, Err(cause)) => self.status_message = cause,
            (ModelPicture::Isometric { document }, Ok(image)) => {
                self.shell.receive_isometric_preview(document, image);
            }
            (ModelPicture::Isometric { document }, Err(cause)) => {
                self.shell.reject_isometric_preview(document, cause);
            }
        }
    }

    pub(in crate::runtime) fn draw_picture(
        &mut self,
        renderer: &ViewportRuntime,
        request: ModelPicture,
    ) -> Result<GuiPreviewImage, String> {
        self.require_shown(request)?;
        let mut view = renderer.open_offscreen(EXTENT)?;
        if let Some(background) = self.viewport_background() {
            view.set_background(background)?;
        }
        view.submit(self.current_scene())?;
        view.set_camera(self.current_camera())?;
        if request != ModelPicture::Current {
            view.navigate(ViewportNavigation::Home { margin: FIT_MARGIN })?;
        }
        let capture = view.redraw()?;
        view.close();
        Ok(preview_image_from_capture(capture))
    }

    /// The scene has only the active document.
    fn require_shown(&self, request: ModelPicture) -> Result<(), String> {
        let active = self.active_document_number();
        match request {
            ModelPicture::Isometric { document } if active != Some(document) => Err(format!(
                "picture of document {document}: expected the active document {active:?}"
            )),
            _ => Ok(()),
        }
    }
}

fn preview_image_from_capture(capture: oblikovati_viewport::ViewportCapture) -> GuiPreviewImage {
    let pixels = capture.rgba.as_chunks::<4>().0.iter();
    GuiPreviewImage {
        extent: capture.extent,
        rgb: Arc::new(pixels.map(|[r, g, b, _]| [*r, *g, *b]).collect()),
    }
}
