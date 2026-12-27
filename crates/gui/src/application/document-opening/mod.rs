// SPDX-License-Identifier: GPL-2.0-only
//! The Open dialog: choose a file, look at it, and say how it should open.
use crate::accessible_controls::AccessibleControls;
#[cfg(test)]
use crate::application::document_saving::folder_browser::full_path;
use crate::application::document_saving::folder_browser::{
    DialogEscape, FileTypeList, FolderBrowser, center_dialog,
};
use crate::application::file_system::{GuiFolders, NativeFolders};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use std::rc::Rc;

#[path = "file_choices.rs"]
mod file_choices;
#[path = "file_properties.rs"]
mod file_properties;
#[path = "open_contents.rs"]
mod open_contents;
use file_choices::FileChoices;
#[cfg(test)]
use file_choices::quoted_names;
pub(crate) use file_properties::FileInspections;
use file_properties::FileProperties;
pub use file_properties::GuiInspectedFile;
use open_contents::{DialogOutcome, contents, maximize_button};
#[cfg(test)]
use open_contents::{in_opening_order, open_action};

const TITLE: &str = "Open";
const NO_PREVIEW: &str = "No preview image";
/// The list's first row: Open starts by showing every document in the folder.
const ALL_DOCUMENT_TYPES: usize = 0;
const DIALOG_SIZE: [f32; 2] = [1000., 520.];
const PREVIEW_HEIGHT: f32 = 110.;
const DEFER_TITLE: &str = "Deferred Updates";
const DEFER_MESSAGE: &str = "Drawing updates are deferred. Change the defer status to update \
views and to associate added annotations.";

/// What is read of a selected file, to tell the owner once when the selection changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OpenPane {
    #[default]
    Options,
    Details,
}
struct OpenDraft {
    name: String,
    types: FileTypeList,
    file_type: usize,
    escape: DialogEscape,
    opening: bool,
    pane: OpenPane,
    choices: FileChoices,
    inspected: Option<String>,
    inspections: FileInspections,
    /// Where a maximized dialog goes back to.
    restored: Option<([f32; 2], [f32; 2])>,
    geometry: Option<([f32; 2], [f32; 2])>,
}
impl OpenDraft {
    fn new(name: String) -> Self {
        Self {
            name,
            types: FileTypeList::opening(),
            file_type: ALL_DOCUMENT_TYPES,
            escape: DialogEscape::default(),
            opening: true,
            pane: OpenPane::default(),
            choices: FileChoices::default(),
            inspected: None,
            inspections: FileInspections::default(),
            restored: None,
            geometry: None,
        }
    }
}
pub(crate) struct OpenDialog {
    browser: FolderBrowser,
    draft: Option<OpenDraft>,
    properties: FileProperties,
    /// Where the last file opened from, so a reopened dialog starts there.
    last_opened: Option<(String, String)>,
    /// A deferred open, waiting for its message to be acknowledged.
    deferred: Option<GuiShellAction>,
    defer_message_off: bool,
    defer_opening: bool,
    /// The host asked for the file of a model, and this dialog gives the answer.
    chooses_model: bool,
}
impl Default for OpenDialog {
    fn default() -> Self {
        Self::with_folders(Rc::new(NativeFolders))
    }
}
impl OpenDialog {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.properties.register_dockable(registry)
    }
    pub(crate) fn with_folders(folders: Rc<dyn GuiFolders>) -> Self {
        let mut browser = FolderBrowser::new(folders.clone());
        browser.folders_select_first = true;
        Self {
            browser,
            draft: None,
            properties: FileProperties::new(folders),
            last_opened: None,
            deferred: None,
            defer_message_off: false,
            defer_opening: false,
            chooses_model: false,
        }
    }
    /// The host asks one time; it takes the request back after the answer.
    fn follow_model_request(&mut self, state: &GuiCommandState) {
        let is_new = state.chooses_model_file && !self.chooses_model;
        self.chooses_model = state.chooses_model_file;
        if is_new {
            self.request();
            // The last name is a document that the user opened, not the model of this view.
            if let Some(draft) = &mut self.draft {
                draft.name.clear();
            }
        }
    }
    /// Open where the last file opened from, or at the last folder; example: Control+O.
    pub(crate) fn request(&mut self) {
        if self.properties.is_open() {
            return;
        }
        let name = match &self.last_opened {
            Some((folder, name)) => {
                self.browser.folder.clone_from(folder);
                name.clone()
            }
            None => String::new(),
        };
        self.browser.begin_showing();
        self.browser.refresh();
        if !name.is_empty() {
            self.browser.select_file(&name);
        }
        self.draft = Some(OpenDraft::new(name));
    }
    /// A frame must follow so the popup opens without waiting for an event.
    pub(crate) fn is_opening(&self) -> bool {
        !self.properties.is_open()
            && (self.draft.as_ref().is_some_and(|draft| draft.opening)
                || self.draft.is_some() && self.browser.selection_redraw)
            || self.properties.is_opening()
            || self.defer_opening
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        let name = self.draft.as_ref().map_or("", |draft| draft.name.as_str());
        if name.contains('\0') || self.browser.folder.contains('\0') {
            return Err(format!(
                "open dialog name {name:?}, folder {:?}: expected text without NUL",
                self.browser.folder
            ));
        }
        Ok(())
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow_model_request(state);
        self.check_ctrl_o(ui);
        self.defer_message(ui, actions);
        if self.properties.is_open() {
            return self.show_properties(ui, state, actions);
        }
        if self.prepare_open_modal(ui)
            && let Some(_dialog) = ui.modal_dialog(TITLE)
        {
            self.dialog_contents(ui, state, actions);
        }
    }
    fn check_ctrl_o(&mut self, ui: &Ui) {
        if self.draft.is_none()
            && ui.io().key_ctrl
            && ui.is_key_pressed_no_repeat(imgui::Key::O)
            && !crate::widget_abi::any_popup_open(ui)
        {
            self.request();
        }
    }
    fn prepare_open_modal(&mut self, ui: &Ui) -> bool {
        let Some(draft) = &mut self.draft else {
            return false;
        };
        if std::mem::take(&mut draft.opening) {
            ui.open_popup(TITLE);
        }
        center_dialog(ui, DIALOG_SIZE);
        if let Some((pos, size)) = draft.geometry.take() {
            crate::widget_abi::window_geometry(ui, pos, size, imgui::Condition::Always);
        }
        true
    }
    fn dialog_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(draft) = &mut self.draft else { return };
        maximize_button(ui, draft);
        let opened = contents(
            ui,
            state,
            &mut self.browser,
            draft,
            &mut self.properties,
            actions,
        );
        let Some(end) = opened else {
            if self.properties.is_open() {
                // Dock targets are outside the Open modal. Keep its draft and restore it on return.
                draft.geometry = Some((ui.window_pos(), ui.window_size()));
                ui.close_current_popup();
            }
            return;
        };
        self.finish_dialog_outcome(ui, end, actions);
    }
    fn finish_dialog_outcome(
        &mut self,
        ui: &Ui,
        end: DialogOutcome,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.properties.close();
        match end {
            DialogOutcome::Cancelled if self.chooses_model => {
                actions.push(GuiShellAction::CancelModelFile);
            }
            DialogOutcome::Cancelled => {}
            DialogOutcome::Opened { name, defer } => {
                self.last_opened = Some((self.browser.folder.clone(), name));
                self.defer_or_send(defer.map(|a| *a), actions);
            }
        }
        self.draft = None;
        ui.close_current_popup();
    }
    fn defer_or_send(&mut self, defer: Option<GuiShellAction>, actions: &mut Vec<GuiShellAction>) {
        let Some(action) = defer else { return };
        if self.defer_message_off {
            actions.push(action);
        } else {
            self.deferred = Some(action);
            self.defer_opening = true;
        }
    }
    /// The message a deferred open shows first; acknowledging it opens the file.
    fn defer_message(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.defer_opening) {
            ui.open_popup(DEFER_TITLE);
        }
        let Some(_message) = ui.modal_dialog(DEFER_TITLE) else {
            return;
        };
        ui.plain_text_wrapped(DEFER_MESSAGE);
        ui.check_row(
            "Do not show this message again",
            &mut self.defer_message_off,
        );
        if crate::widget_abi::button(ui, "OK", [80., 0.]) {
            actions.extend(self.deferred.take());
            ui.close_current_popup();
        }
    }
}
#[cfg(test)]
mod tests;
