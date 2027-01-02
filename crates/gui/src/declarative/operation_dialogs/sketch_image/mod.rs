// SPDX-License-Identifier: GPL-2.0-only
//! The windows of a sketch image (#4430): the file of a new image, and the properties of a placed
//! one.

mod chooser;
mod missing;
mod properties;
#[cfg(test)]
mod tests;

use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// What the user does with the images of the open sketch. An image has its identity.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiImageTurn, GuiSketchImageAction, GuiShellAction};
/// let turn = GuiSketchImageAction::Turn(4, GuiImageTurn::Left);
/// assert_ne!(turn, GuiSketchImageAction::Turn(4, GuiImageTurn::Right));
/// let _ = GuiShellAction::SketchImage(turn);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchImageAction {
    /// The file of a new image, and whether the image follows its file.
    PickFile {
        path: String,
        linked: bool,
    },
    CancelFile,
    OpenProperties(u64),
    CloseProperties,
    Turn(u64, GuiImageTurn),
    /// Hide the parts of the image that have the color of the key.
    UseMask(u64, bool),
    SetKey(u64, [u8; 3]),
    SetVisible(u64, bool),
    /// Read the file of a linked image again.
    Update(u64),
    /// The file that takes the place of the missing one.
    ResolveLink(String),
    /// Continue without the missing file.
    SkipLink,
    /// Continue without this missing file and the ones after it.
    SkipAllLinks,
}

/// One of the four orientation buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiImageTurn {
    Left,
    Right,
    FlipVertical,
    FlipHorizontal,
}

/// The open window of the sketch images.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchImageWindow {
    /// The user selects the file of a new image.
    File,
    Properties(GuiImageProperties),
    /// The file of a linked image is not at its place.
    Missing(GuiMissingImage),
}

impl GuiSketchImageWindow {
    fn properties(&self) -> Option<&GuiImageProperties> {
        match self {
            Self::Properties(shown) => Some(shown),
            _ => None,
        }
    }

    fn missing(&self) -> Option<&GuiMissingImage> {
        match self {
            Self::Missing(missing) => Some(missing),
            _ => None,
        }
    }
}

/// The missing file of a linked image, and the document that has the image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiMissingImage {
    pub file: String,
    pub document: String,
}

/// The properties of a placed image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiImageProperties {
    pub id: u64,
    pub name: String,
    pub use_mask: bool,
    /// The color that the mask hides.
    pub key: [u8; 3],
}

#[derive(Default)]
pub(crate) struct SketchImageUi {
    chooser: chooser::ImageChooser,
    missing: missing::MissingImageUi,
    properties: properties::ImagePropertiesUi,
}

impl SketchImageUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let window = state.sketch_image_window.as_ref();
        let mut asked = Vec::new();
        let chooses = matches!(window, Some(GuiSketchImageWindow::File));
        self.chooser.draw(ui, chooses, &mut asked);
        let shown = window.and_then(GuiSketchImageWindow::properties);
        self.properties.draw(ui, shown, &mut asked);
        let missing = window.and_then(GuiSketchImageWindow::missing);
        self.missing.draw(ui, missing, &mut asked);
        actions.extend(asked.into_iter().map(GuiShellAction::SketchImage));
    }
}
