// SPDX-License-Identifier: GPL-2.0-only
//! Write the pictures of the view that Export Current Window asked for (#4405).

use crate::capture_png::encode_png;
use crate::runtime::{
    DesktopRuntime, shell_actions::file_tools::window_image::WindowImage,
    window_tiles::PictureState,
};
use oblikovati_gui::{GuiAtlas, GuiWindowTile};
use oblikovati_viewport::{ViewportBackground, ViewportRuntime};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

const BLACK: ViewportBackground = ViewportBackground::Solid([0; 3]);
const WHITE: ViewportBackground = ViewportBackground::Solid([255; 3]);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Example: `desktop.write_window_images(&renderer)` after the frame of the GUI.
    pub(in crate::runtime) fn write_window_images(&mut self, renderer: &ViewportRuntime) {
        for image in std::mem::take(&mut self.frame.window_images) {
            self.status_message = match self.write_window_image(renderer, &image) {
                Ok(()) => format!("Exported {}", image.path),
                Err(cause) => format!("Export Current Window: {cause}"),
            };
        }
    }

    fn write_window_image(
        &mut self,
        renderer: &ViewportRuntime,
        image: &WindowImage,
    ) -> Result<(), String> {
        let (window, state) = self.front_picture_state()?;
        let picture = if image.transparent {
            let on_black = self.draw_on(renderer, (window, &state), BLACK)?;
            let on_white = self.draw_on(renderer, (window, &state), WHITE)?;
            without_background(&on_black, &on_white)
        } else {
            self.render_window(renderer, window, &state)?
        };
        let written = self.workspace.write_export_file(
            &image.path,
            &encode_png(picture.extent, picture.rgba.as_flattened())?,
        );
        written.map_err(|cause| cause.to_string())
    }

    fn front_picture_state(&mut self) -> Result<(u64, PictureState), String> {
        let front = self.front_window_id().zip(self.active_document_number());
        let (window, document) = front.ok_or("expected an open document")?;
        let [width, height] = self.view_extent();
        let whole = [0, 0, width, height];
        let state = self.picture_state(&GuiWindowTile {
            window,
            document,
            region: self.frame.navigation.document_area.unwrap_or(whole),
            needs_picture: true,
        })?;
        Ok((window, state))
    }

    fn draw_on(
        &mut self,
        renderer: &ViewportRuntime,
        (window, state): (u64, &PictureState),
        background: ViewportBackground,
    ) -> Result<GuiAtlas, String> {
        let state = state.clone().with_background(background);
        self.render_window(renderer, window, &state)
    }
}

/// The renderer has no alpha channel. A pixel that is the same on black and on white is opaque,
/// and a pixel that takes the color of both backgrounds is clear.
fn without_background(on_black: &GuiAtlas, on_white: &GuiAtlas) -> GuiAtlas {
    let pixels = on_black.rgba.iter().zip(on_white.rgba.iter());
    let clear = pixels.map(|(dark, light)| uncovered(*dark, *light));
    GuiAtlas {
        extent: on_black.extent,
        rgba: Arc::new(clear.collect()),
    }
}

fn uncovered(dark: [u8; 4], light: [u8; 4]) -> [u8; 4] {
    let passed = (0..3).map(|it| light[it].saturating_sub(dark[it])).min();
    let alpha = 255 - passed.unwrap_or_default();
    if alpha == 0 {
        return [0; 4];
    }
    let full = |it: usize| (u32::from(dark[it]) * 255 / u32::from(alpha)).min(255) as u8;
    [full(0), full(1), full(2), alpha]
}

#[cfg(test)]
#[path = "window_images_tests.rs"]
mod tests;
