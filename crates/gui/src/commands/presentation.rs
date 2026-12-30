// SPDX-License-Identifier: GPL-2.0-only
/// A small picture of the window: enough cells for a preview area, drawn without a texture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPreviewImage {
    pub extent: [u32; 2],
    pub rgb: std::sync::Arc<Vec<[u8; 3]>>,
}
/// One loaded project, with the settings its dialog lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiProject {
    pub name: String,
    pub location: String,
    pub active: bool,
    /// Absolute reference library folders registered by this project.
    pub library_roots: Vec<std::path::PathBuf>,
    pub settings: GuiProjectSettings,
    /// What the tree folds away until it is asked for; example: `Folder Options` and its rows.
    pub groups: Vec<GuiProjectGroup>,
}
/// The recorded paths editable in a project's settings draft.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiProjectSettings {
    pub workspace: String,
    pub libraries: Vec<String>,
    pub templates: String,
    pub design_data: String,
}
/// Where the user clicked an item of a 3D sketch, and the sketch that has the item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchItemPlace {
    pub pixel: [i32; 2],
    pub sketch: oblikovati_foundation::DocumentSketchId,
}
/// The project that the user wants in a file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiProjectDraft {
    pub name: String,
    pub file: std::path::PathBuf,
    pub settings: GuiProjectSettings,
}
/// How the last request of the Projects dialog ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiProjectReply {
    /// Changes with each answer, thus the dialog knows the answer to its own request.
    pub revision: u64,
    /// Why the host refused the request; empty without a refusal.
    pub refusal: String,
}
/// One foldable branch of a project's settings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiProjectGroup {
    pub label: String,
    pub rows: Vec<String>,
}
/// What the owner knows about one open document's file beyond its wire row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiDocumentStorage {
    pub path: Option<String>,
    /// Closing without saving would lose work; a new, untouched part has none to lose.
    pub unsaved_edits: bool,
}
