// SPDX-License-Identifier: GPL-2.0-only
//! Show Image: a picture file in a window of its own, over a checkerboard (#4405).

use super::{DesktopRuntime, FILE_NAME, text_field};
use crate::runtime::object_looks;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::{GuiAtlas, GuiImageView};
use oblikovati_workspace::DocumentFiles;
use std::{path::Path, sync::Arc};

pub(super) const COMMAND: &str = "File.ShowImage";
pub(super) const CLOSE: &str = "File.ShowImage.Close";
const TITLE: &str = "Show Image";
/// The window is smaller than this, and a texture has a limit.
const LARGEST_SIDE: u32 = 2048;
/// A smaller picture gets larger pixels. Else the window would blend the pixels when it fills
/// its room with them.
const CLEAR_SIDE: u32 = 512;
/// The number of fields of the checkerboard along the long side of the picture.
const FIELDS: u32 = 24;
const LIGHT: u32 = 204;
const DARK: u32 = 128;

/// The rows of a picture from the top, with red, green, blue, and alpha.
#[derive(Clone, Debug, PartialEq)]
struct PicturePixels {
    /// The width and the height of `rgba`.
    extent: [u32; 2],
    /// The width and the height of the picture in the file.
    file_extent: [u32; 2],
    rgba: Vec<[u8; 4]>,
}

pub(super) fn panel() -> PropertyPanelSpec {
    let controls = vec![text_field(FILE_NAME, String::new(), true)];
    object_looks::options_panel([COMMAND, TITLE], controls)
}

fn with_large_pixels(picture: &PicturePixels) -> PicturePixels {
    let [width, height] = picture.extent;
    let times = (CLEAR_SIDE / width.max(height).max(1)).max(1);
    let extent = [width * times, height * times];
    let places = (0..extent[1]).flat_map(|y| (0..extent[0]).map(move |x| (x, y)));
    let index = |(x, y): (u32, u32)| (y / times * width + x / times) as usize;
    PicturePixels {
        extent,
        file_extent: picture.file_extent,
        rgba: places.map(|place| picture.rgba[index(place)]).collect(),
    }
}

/// The renderer of the window blends with the color behind it, thus the checkerboard is a part
/// of the picture.
fn over_checkerboard(picture: &PicturePixels) -> GuiAtlas {
    let [width, height] = picture.extent;
    let field = (width.max(height) / FIELDS).max(1);
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let pixels = places.zip(&picture.rgba).map(|((x, y), pixel)| {
        let is_light = (x / field + y / field) % 2 == 0;
        over(*pixel, if is_light { LIGHT } else { DARK })
    });
    GuiAtlas {
        extent: picture.extent,
        rgba: Arc::new(pixels.collect()),
    }
}

fn over([red, green, blue, alpha]: [u8; 4], below: u32) -> [u8; 4] {
    let alpha = u32::from(alpha);
    let mix = |part: u8| ((u32::from(part) * alpha + below * (255 - alpha) + 127) / 255) as u8;
    [mix(red), mix(green), mix(blue), 255]
}

fn caption_of(name: &str, picture: &PicturePixels) -> String {
    let [width, height] = picture.file_extent;
    let note = match picture.extent == picture.file_extent {
        true => "",
        false => " (shown smaller)",
    };
    format!("{name}: {width} x {height}{note}")
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A refusal opens no window, and an open window keeps its picture.
    pub(super) fn show_image(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        let name = object_looks::text_of(panel, FILE_NAME)?;
        if name.is_empty() {
            return Err(format!("{FILE_NAME}: expected a name, got {name:?}"));
        }
        let read = self.workspace.picture_pixels(Path::new(name), LARGEST_SIDE);
        let (rgba, [extent, file_extent]) = read.map_err(|cause| format!("{TITLE}: {cause}"))?;
        let picture = PicturePixels {
            extent,
            file_extent,
            rgba,
        };
        self.frame.image_view = Some(GuiImageView {
            caption: caption_of(name, &picture),
            picture: over_checkerboard(&with_large_pixels(&picture)),
        });
        Ok(format!("Showing {name}"))
    }
}

#[cfg(test)]
#[path = "show_image_tests.rs"]
mod tests;
