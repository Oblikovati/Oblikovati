// SPDX-License-Identifier: GPL-2.0-only
//! What the Appearance Browser, the Appearance Editor and the Texture Editor show and ask (#4429).

use oblikovati_command_core::{
    AppearanceRow, PreviewLight, PreviewScene, SurfaceInformation, SurfacePicture, SurfaceSection,
    SurfaceValue,
};
use std::sync::Arc;

/// The open windows for appearances; the host owns each value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAppearanceWindows {
    /// The kinds that a user can create.
    pub kinds: Vec<String>,
    pub browser: Option<GuiAppearanceBrowser>,
    pub editor: Option<GuiAppearanceEditor>,
    /// The appearance whose open changes wait for the answer of the user; empty without one.
    pub question: String,
    /// Why the last change was refused; empty without a refusal.
    pub refusal: String,
}

/// The rows of the Appearance Browser.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAppearanceBrowser {
    pub document: Arc<Vec<AppearanceRow>>,
    pub library: Arc<Vec<AppearanceRow>>,
    /// The identity of the selected appearance of the document.
    pub selected: String,
    /// The number of faces that have each appearance as their own.
    pub face_uses: std::collections::BTreeMap<String, usize>,
}

/// The open edit of one appearance.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiAppearanceEditor {
    pub kind: String,
    pub source: String,
    pub information: SurfaceInformation,
    pub sections: Vec<SurfaceSection>,
    pub preview: SurfacePicture,
    pub scene: PreviewScene,
    pub light: PreviewLight,
    /// The edit has changes that the document does not have.
    pub is_changed: bool,
    pub texture: Option<GuiTextureEditor>,
    /// An image slot waits for a picture file.
    pub wants_picture: bool,
}

/// The texture of one image slot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiTextureEditor {
    pub slot: String,
    pub name: String,
    pub sections: Vec<SurfaceSection>,
    pub sample: SurfacePicture,
    pub size_mm: [f64; 2],
}

/// The answer to "Save Edits".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSaveAnswer {
    Yes,
    No,
    Cancel,
}

/// One request of the windows for appearances.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAppearanceAction {
    OpenBrowser,
    CloseBrowser,
    /// Add an appearance of this kind and edit it.
    Create(String),
    /// Copy an appearance of the document and edit the copy; without an identity, the open one.
    Duplicate {
        id: Option<String>,
        as_generic: bool,
    },
    Select(String),
    Edit(String),
    /// Give an appearance of the document another name.
    Rename {
        id: String,
        name: String,
    },
    /// Remove an appearance from the document; the host refuses one that is in use.
    Delete(String),
    /// Copy an appearance of a library into the document.
    AddToDocument(String),
    /// Copy an appearance of the document into the library of the project.
    AddToProject(String),
    /// Give the appearance to the selected bodies or to the document.
    Assign(String),
    /// Change a field of the appearance, or of the texture in `slot`.
    Change {
        slot: Option<String>,
        field: String,
        value: SurfaceValue,
    },
    SetInformation(SurfaceInformation),
    SetScene(PreviewScene),
    SetLight(PreviewLight),
    OpenTexture(String),
    CloseTexture,
    /// Ask for a picture file for this image slot.
    ChoosePicture(String),
    PickPicture(String, SurfacePicture),
    CancelPicture,
    Accept,
    Apply,
    /// Drop the changes and close.
    Cancel,
    /// Close; open changes cause a question.
    Close,
    AnswerSave(GuiSaveAnswer),
}

impl GuiAppearanceAction {
    /// The command of the ribbon, of the quick access toolbar and of the window list.
    pub const OPEN: crate::GuiShellAction = crate::GuiShellAction::Appearance(Self::OpenBrowser);

    /// The request when a check row changes the state of the browser window.
    pub(crate) fn toggled(was_open: bool, is_open: bool) -> Option<crate::GuiShellAction> {
        let ask = if is_open {
            Self::OpenBrowser
        } else {
            Self::CloseBrowser
        };
        (was_open != is_open).then_some(crate::GuiShellAction::Appearance(ask))
    }
}
