// SPDX-License-Identifier: GPL-2.0-only
//! The images of the open sketch (#4430): select a file, give each image its place, and change the
//! placed images with their window and their rows in the browser.

use super::DesktopRuntime;
use oblikovati_command_core::{SketchOverlaySampler, SketchRenderPlane};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};
use oblikovati_gui::{
    GuiBrowserImage, GuiImageProperties, GuiImageTurn, GuiModelBrowser, GuiSheetNotice,
    GuiShellAction, GuiSketchImageAction as Ask, GuiSketchImageWindow,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};
use std::{path::Path, sync::Arc};

const COMMAND: &str = "Sketch.InsertImage";
const PLACE_PROMPT: &str = "Select Sketch Point";

/// The picture that each click places.
#[derive(Clone)]
struct WaitingPicture {
    path: String,
    /// The width and the height in centimeters.
    size: [f64; 2],
    /// The image follows its file.
    linked: bool,
}

/// The file window, the picture that waits, and the image whose properties are open.
#[derive(Default)]
pub(super) struct SketchImageSession {
    selects_file: bool,
    properties: Option<u64>,
    placing: Option<WaitingPicture>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the file window for a new image. False for each other command.
    pub(super) fn try_sketch_image_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if self.active_sketch().is_none() {
            return Err("Image: expected an open 2D sketch; edit a sketch first".into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.images = SketchImageSession {
            selects_file: true,
            ..Default::default()
        };
        self.status_message = "Image".into();
        Ok(true)
    }

    /// Use a control of the image windows or of an image row; `None` for each other action.
    pub(super) fn sketch_image_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::SketchImage(asked) = action else {
            return None;
        };
        Some(self.use_sketch_image(asked))
    }

    fn use_sketch_image(&mut self, asked: &Ask) -> Result<(), String> {
        match asked {
            Ask::PickFile { path, linked } => self.pick_image_file(path, *linked),
            Ask::CancelFile => self.cancel_image_file(),
            Ask::OpenProperties(image) => self.frame.images.properties = Some(*image),
            Ask::CloseProperties => self.frame.images.properties = None,
            Ask::ResolveLink(_) | Ask::SkipLink | Ask::SkipAllLinks => {
                self.resolve_image_link(asked)?;
            }
            change => {
                let changed = self.change_sketch_image(change);
                changed.map_err(|cause| cause.to_string())?;
                self.sync_display_from_workspace()?;
            }
        }
        Ok(())
    }

    fn change_sketch_image(&mut self, asked: &Ask) -> Result<(), WorkspaceError> {
        let workspace = &mut self.workspace;
        match *asked {
            Ask::Turn(image, GuiImageTurn::Left) => workspace.turn_sketch_image(image, true),
            Ask::Turn(image, GuiImageTurn::Right) => workspace.turn_sketch_image(image, false),
            Ask::Turn(image, GuiImageTurn::FlipVertical) => {
                workspace.flip_sketch_image(image, true)
            }
            Ask::Turn(image, GuiImageTurn::FlipHorizontal) => {
                workspace.flip_sketch_image(image, false)
            }
            Ask::UseMask(image, on) => workspace.mask_sketch_image(image, on),
            Ask::SetKey(image, key) => workspace.key_sketch_image(image, key),
            Ask::SetVisible(image, on) => workspace.show_sketch_image(image, on),
            Ask::Update(image) => workspace.update_linked_image(image),
            _ => Ok(()),
        }
    }

    fn cancel_image_file(&mut self) {
        self.frame.images.selects_file = false;
        self.status_message = self.resting_status();
    }

    fn pick_image_file(&mut self, path: &str, linked: bool) {
        self.frame.images.selects_file = false;
        match self.workspace.sketch_picture_size(Path::new(path)) {
            Ok(size) => {
                let path = path.to_owned();
                self.frame.images.placing = Some(WaitingPicture { path, size, linked });
                self.status_message = PLACE_PROMPT.into();
            }
            Err(cause) => self.refuse_image_file(path, &cause.to_string()),
        }
    }

    /// The header of a damaged file can tell any size, thus the first cause is the size.
    fn refuse_image_file(&mut self, path: &str, cause: &str) {
        let name = Path::new(path).file_name().unwrap_or_default();
        let name = name.to_string_lossy();
        self.status_message = self.resting_status();
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: "Insert Image",
            text: format!("{name} is too large to insert, or it is not a picture.\n{cause}"),
            answer: "OK",
        });
    }

    /// Put the waiting picture at the clicked pixel. The command stays for the next image. False
    /// when no picture waits.
    pub(super) fn place_sketch_image(&mut self, pixel: [i32; 2]) -> bool {
        let Some(picture) = self.frame.images.placing.clone() else {
            return false;
        };
        let placed = self.sketch_position(pixel).and_then(|(place, _)| {
            let file = Path::new(&picture.path);
            let inserted = self
                .workspace
                .insert_sketch_image(file, picture.linked, place);
            inserted.map_err(|cause| cause.to_string())?;
            self.sync_display_from_workspace()
        });
        self.status_message = match placed {
            Ok(_) => PLACE_PROMPT.into(),
            Err(cause) => cause,
        };
        true
    }

    /// Escape ends the placement, and the placed images stay. An open window reads the key itself.
    pub(super) fn escape_sketch_image(&mut self) -> bool {
        let session = &mut self.frame.images;
        if session.selects_file || session.properties.is_some() {
            return true;
        }
        let ended = session.placing.take().is_some();
        if ended {
            self.status_message = "Ready".into();
        }
        ended
    }

    pub(super) fn places_sketch_image(&self) -> bool {
        self.frame.images.placing.is_some()
    }

    /// The outline of the waiting picture at `place`.
    pub(super) fn image_outline(
        &self,
        place: Option<[f64; 2]>,
        plane: SketchRenderPlane,
    ) -> Option<Arc<dyn SketchOverlaySampler>> {
        let size = self.frame.images.placing.as_ref()?.size;
        Some(self.workspace.sketch_image_outline(size, place?, plane))
    }

    fn open_image_properties(&self) -> Option<GuiImageProperties> {
        let wanted = self.frame.images.properties?;
        let sketch = self.active_sketch()?;
        let mut images = self.workspace.sketch_images().into_iter();
        let (_, image) = images.find(|(of, image)| of.0 == sketch.0 && image.id.0 == wanted)?;
        Some(GuiImageProperties {
            id: wanted,
            name: image.display_name(),
            use_mask: image.use_mask,
            key: image.chroma_key.unwrap_or_default(),
        })
    }

    /// The window of the sketch images that is open now.
    pub(super) fn sketch_image_window(&self) -> Option<GuiSketchImageWindow> {
        if let Some(missing) = self.missing_image() {
            return Some(GuiSketchImageWindow::Missing(missing));
        }
        if self.frame.images.selects_file {
            return Some(GuiSketchImageWindow::File);
        }
        self.open_image_properties()
            .map(GuiSketchImageWindow::Properties)
    }

    /// The images of each sketch of the active part.
    pub(super) fn read_image_rows(&self, browser: &mut GuiModelBrowser) {
        let images = self.workspace.sketch_images().into_iter();
        let rows = images.map(|(sketch, image)| GuiBrowserImage {
            sketch: DocumentSketchId(sketch.0),
            id: SketchLocalEntityId(image.id.0),
            name: image.display_name(),
            linked: image.linked,
            visible: image.visible,
        });
        browser.images.extend(rows);
    }
}

#[cfg(test)]
#[path = "tests/sketch_image_tests.rs"]
pub(super) mod tests;
