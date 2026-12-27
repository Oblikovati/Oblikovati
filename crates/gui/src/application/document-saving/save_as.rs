// SPDX-License-Identifier: GPL-2.0-only
use super::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, DialogEscape, FileTypeList, FolderBrowser, center_dialog,
    dialog_buttons, file_name_field, file_type_field, full_path, native_file_type,
    proposed_file_name,
};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::{
    types::DocumentType,
    wire::{CloseDocumentArgs, SaveDocumentAsArgs},
};
use std::rc::Rc;

#[path = "save_as_preview.rs"]
mod preview;
#[cfg(test)]
pub(crate) use preview::PreviewSource;
#[cfg(test)]
use preview::{CAPTURED_ON_SAVE, NO_PICTURES, NO_PREVIEW, preview_text, shown_preview};
use preview::{kept_picture, preview_options};

const TITLE: &str = "Save As";
const CONFIRM_REPLACE: &str = "Confirm Save As";

pub(super) struct SaveAsDraft {
    pub(super) document: u64,
    close_after: bool,
    name: String,
    types: FileTypeList,
    file_type: usize,
    pub(super) save_preview: bool,
    /// The host can take pictures and keep them in the file.
    pub(super) pictures: bool,
    pub(super) source: preview::PreviewSource,
    pub(super) image: Option<String>,
    pub(super) image_name: String,
    pub(super) image_file_type: usize,
    pub(super) window_preview: Option<crate::GuiPreviewImage>,
    pub(super) isometric_preview: Option<crate::GuiPreviewImage>,
    pub(super) isometric_error: Option<String>,
    /// The path Save would replace, while its confirmation is open.
    replacing: Option<String>,
    pub(super) images: FolderBrowser,
    pub(super) image_escape: DialogEscape,
    escape: DialogEscape,
    opening: bool,
    pub(super) preview_redraw: bool,
}
impl SaveAsDraft {
    fn new(
        document: u64,
        name: String,
        types: FileTypeList,
        close_after: bool,
        folders: Rc<dyn GuiFolders>,
    ) -> Self {
        Self {
            document,
            close_after,
            name,
            types,
            save_preview: true,
            pictures: true,
            images: FolderBrowser::new(folders),
            opening: true,
            ..Self::empty(document)
        }
    }
    fn empty(document: u64) -> Self {
        Self {
            document,
            close_after: false,
            name: String::new(),
            types: FileTypeList::saving(native_file_type(None)),
            file_type: 0,
            save_preview: false,
            pictures: false,
            source: preview::PreviewSource::default(),
            image: None,
            image_name: String::new(),
            image_file_type: 0,
            window_preview: None,
            isometric_preview: None,
            isometric_error: None,
            replacing: None,
            images: FolderBrowser::new(Rc::new(NativeFolders)),
            image_escape: DialogEscape::default(),
            escape: DialogEscape::default(),
            opening: false,
            preview_redraw: false,
        }
    }
}
pub(crate) struct SaveAsDialog {
    folders: Rc<dyn GuiFolders>,
    browser: FolderBrowser,
    draft: Option<SaveAsDraft>,
}
impl Default for SaveAsDialog {
    fn default() -> Self {
        Self::with_folders(Rc::new(NativeFolders))
    }
}
impl SaveAsDialog {
    pub(crate) fn with_folders(folders: Rc<dyn GuiFolders>) -> Self {
        let mut browser = FolderBrowser::new(folders.clone());
        browser.folders_select_first = true;
        Self {
            browser,
            folders,
            draft: None,
        }
    }
    /// Open for a document, proposing its name; example: `dialog.request(7, "Part", None, false)`.
    pub(crate) fn request(
        &mut self,
        document: u64,
        name: &str,
        kind: Option<DocumentType>,
        close_after: bool,
    ) {
        let native = native_file_type(kind);
        self.browser.reset();
        let proposed = proposed_file_name(name, native.extension);
        let types = FileTypeList::saving(native);
        self.draft = Some(SaveAsDraft::new(
            document,
            proposed,
            types,
            close_after,
            self.folders.clone(),
        ));
    }
    /// Show the image the owner captured for the active window.
    pub(crate) fn receive_window_preview(&mut self, image: crate::GuiPreviewImage) {
        if let Some(draft) = &mut self.draft {
            draft.window_preview = Some(image);
        }
    }
    pub(crate) fn receive_isometric_preview(
        &mut self,
        document: u64,
        image: crate::GuiPreviewImage,
    ) {
        if let Some(draft) = &mut self.draft
            && draft.document == document
        {
            draft.isometric_preview = Some(image);
            draft.isometric_error = None;
        }
    }
    pub(crate) fn reject_isometric_preview(&mut self, document: u64, cause: String) {
        if let Some(draft) = &mut self.draft
            && draft.document == document
        {
            draft.isometric_preview = None;
            draft.isometric_error = Some(cause);
        }
    }
    /// A frame must follow so the popup opens without waiting for an event.
    pub(crate) fn is_opening(&self) -> bool {
        self.draft.as_ref().is_some_and(|draft| {
            draft.opening
                || draft.preview_redraw
                || self.browser.selection_redraw
                || draft.images.selection_redraw
        })
    }
    pub(crate) fn is_open(&self) -> bool {
        self.draft.is_some()
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        let Some(draft) = &self.draft else {
            return Ok(());
        };
        if draft.name.contains('\0') || self.browser.folder.contains('\0') {
            return Err(format!(
                "save dialog name {:?}, folder {:?}: expected text without NUL",
                draft.name, self.browser.folder
            ));
        }
        Ok(())
    }
    /// Close a dialog whose document is gone; example: `dialog.synchronize(&state)`.
    fn synchronize(&mut self, state: &GuiCommandState) {
        let gone = self
            .draft
            .as_ref()
            .is_some_and(|draft| !state.documents.iter().any(|row| row.id == draft.document));
        if gone {
            self.draft = None;
        }
    }
    /// Draw the dialog; a returned end means it closed this frame.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<DialogEnd> {
        self.synchronize(state);
        let draft = self.draft.as_mut()?;
        if std::mem::take(&mut draft.opening) {
            begin_save_as_open(ui, draft, state, actions);
        }
        center_dialog(ui, [1040., 480.]);
        let _dialog = ui.modal_dialog(TITLE)?;
        let end = self.contents(ui, state, actions);
        if end.is_some() {
            self.draft = None;
            ui.close_current_popup();
        }
        end
    }
    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<DialogEnd> {
        let draft = self.draft.as_mut()?;
        ui.columns(2, "save-as-layout", true);
        ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
        let filter = draft.types.filter(draft.file_type);
        if let Some(name) = self.browser.controls(ui, "Save in", filter) {
            draft.name = name;
        }
        ui.next_column();
        preview_options(ui, draft, actions);
        ui.columns(1, "save-as-layout-end", false);
        ui.separator();
        let folders = (self.browser.folder.as_str(), self.folders.as_ref());
        footer(ui, state, folders, draft, actions)
    }
}

fn begin_save_as_open(
    ui: &Ui,
    draft: &mut SaveAsDraft,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    draft.pictures = state.document_pictures_available;
    draft.save_preview &= draft.pictures;
    if draft.pictures && state.document == Some(draft.document) && has_visible_geometry(state) {
        actions.push(GuiShellAction::CaptureIsometricPreview {
            document: draft.document,
        });
    }
    ui.open_popup(TITLE);
}

fn has_visible_geometry(state: &GuiCommandState) -> bool {
    state.browser.as_ref().is_some_and(|b| {
        b.bodies.iter().any(|body| body.visible)
            || b.occurrences
                .iter()
                .any(|o| !o.suppressed && !o.hidden && !o.virtual_)
    })
}

fn footer(
    ui: &Ui,
    state: &GuiCommandState,
    (folder, folders): (&str, &dyn GuiFolders),
    draft: &mut SaveAsDraft,
    actions: &mut Vec<GuiShellAction>,
) -> Option<DialogEnd> {
    let entered = file_name_field(ui, &mut draft.name);
    file_type_field(ui, &draft.types, &mut draft.file_type);
    let path = full_path(folder, &draft.name);
    let action = save_as_action(draft.document, &path);
    let can_save = !draft.name.is_empty() && action.dispatchable(state);
    let pressed = dialog_buttons(ui, "Save", can_save, entered, &mut draft.escape);
    if resolve_save_confirm(ui, folders, draft, path, pressed) {
        commit_save_as(draft, action, actions);
        return Some(DialogEnd::Accepted);
    }
    pressed.filter(|end| *end == DialogEnd::Cancelled)
}

fn save_as_action(document: u64, path: &str) -> GuiShellAction {
    GuiShellAction::SaveDocumentAs(SaveDocumentAsArgs {
        document,
        new_full_document_name: path.to_owned(),
    })
}

fn resolve_save_confirm(
    ui: &Ui,
    folders: &dyn GuiFolders,
    draft: &mut SaveAsDraft,
    path: String,
    pressed: Option<DialogEnd>,
) -> bool {
    let mut confirmed = replace_confirmation(ui, draft);
    if pressed == Some(DialogEnd::Accepted) {
        if folders.file_facts(&path).is_ok() {
            draft.replacing = Some(path);
            ui.open_popup(CONFIRM_REPLACE);
        } else {
            confirmed = true;
        }
    }
    confirmed
}

fn commit_save_as(draft: &SaveAsDraft, action: GuiShellAction, actions: &mut Vec<GuiShellAction>) {
    actions.extend(kept_picture(draft));
    actions.push(action);
    actions.extend(
        draft
            .close_after
            .then_some(close_after_save(draft.document)),
    );
}

/// A save must not replace a file silently; No returns to the dialog as it was.
fn replace_confirmation(ui: &Ui, draft: &mut SaveAsDraft) -> bool {
    let Some(_confirm) = ui.modal_dialog(CONFIRM_REPLACE) else {
        return false;
    };
    let path = draft.replacing.as_deref().unwrap_or_default();
    ui.plain_text(format!("{path} already exists."));
    ui.plain_text("Do you want to replace it?");
    let replace = crate::widget_abi::button(ui, "Yes", [80., 0.]);
    ui.same_line();
    let keep = crate::widget_abi::button(ui, "No", [80., 0.]);
    if replace || keep {
        draft.replacing = None;
        ui.close_current_popup();
    }
    replace
}
/// Unforced on purpose: if the save fails, the document is still modified and the owner keeps it.
fn close_after_save(id: u64) -> GuiShellAction {
    GuiShellAction::CloseDocument(CloseDocumentArgs { id, force: false })
}
#[cfg(test)]
#[path = "save_as/tests.rs"]
mod tests;
