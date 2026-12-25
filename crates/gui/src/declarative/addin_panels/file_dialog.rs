// SPDX-License-Identifier: GPL-2.0-only
//! The file dialog that an add-in opens (#4423), and that the bill of materials uses for its
//! files (#4433).

use super::pen::PanelPen;
use crate::accessible_controls::AccessibleControls;
use crate::application::{
    document_saving::{
        file_list::FileRequest,
        folder_browser::{
            DialogEnd, DialogEscape, FileTypeList, FolderBrowser, dialog_buttons, file_name_field,
            file_type_field, full_path,
        },
    },
    file_system::{GuiFolders, NativeFolders},
};
use imgui::Ui;
use oblikovati_api::wire::ShowFileDialogArgs;
use oblikovati_command_core::AddInPanelEvent;
use std::rc::Rc;

/// The folder, the name, and the type that the person chose until now.
pub(in crate::declarative) struct FileChoice {
    folders: Rc<dyn GuiFolders>,
    browser: FolderBrowser,
    types: FileTypeList,
    file_type: usize,
    name: String,
    escape: DialogEscape,
    /// The existing file that the person must permit to replace.
    replacing: Option<String>,
    problem: Option<String>,
}

pub(super) fn title(spec: &ShowFileDialogArgs) -> &str {
    match (spec.title.is_empty(), spec.save) {
        (false, _) => &spec.title,
        (true, true) => "Save As",
        (true, false) => "Open",
    }
}

impl FileChoice {
    pub(in crate::declarative) fn new(spec: &ShowFileDialogArgs) -> Self {
        let folders: Rc<dyn GuiFolders> = Rc::new(NativeFolders);
        let mut browser = FolderBrowser::new(folders.clone());
        browser.show_file_properties = false;
        if !spec.initial_dir.is_empty() {
            browser.folder.clone_from(&spec.initial_dir);
        }
        browser.refresh();
        Self {
            folders,
            browser,
            types: FileTypeList::declared(&spec.filter),
            file_type: usize::try_from(spec.filter_index).unwrap_or_default(),
            name: String::new(),
            escape: DialogEscape::default(),
            replacing: None,
            problem: None,
        }
    }

    pub(super) fn draw(&mut self, pen: &mut PanelPen, spec: &ShowFileDialogArgs) {
        let entered = self.fields(pen.ui, spec);
        if let Some(paths) = self.buttons(pen.ui, spec, entered) {
            let dialog = spec.id.clone();
            pen.send(AddInPanelEvent::FilesChosen { dialog, paths });
        }
    }

    /// The folder, the name, and the type; true when the person accepted a file with them.
    pub(in crate::declarative) fn fields(&mut self, ui: &Ui, spec: &ShowFileDialogArgs) -> bool {
        let label = if spec.save { "Save in" } else { "Look in" };
        let filter = self.types.filter(self.file_type);
        if let Some(name) = self.browser.controls(ui, label, filter) {
            self.name = name;
        }
        let entered = file_name_field(ui, &mut self.name);
        file_type_field(ui, &self.types, &mut self.file_type);
        let FileRequest::Open(name) = self.browser.take_request() else {
            return entered;
        };
        self.name = name;
        true
    }

    /// The row of the chosen type in the filter; example: `choice.file_type() == 0`.
    pub(in crate::declarative) fn file_type(&self) -> usize {
        self.file_type
    }

    /// The answer of the person: the paths, or no path when the person cancelled the dialog.
    pub(in crate::declarative) fn buttons(
        &mut self,
        ui: &Ui,
        spec: &ShowFileDialogArgs,
        entered: bool,
    ) -> Option<Vec<String>> {
        if let Some(problem) = &self.problem {
            let _wrap = ui.push_text_wrap_pos();
            ui.colored_text(crate::theme::error_accent(ui), problem);
        }
        let ready = self.browser.highlighted_folder().is_some() || self.paths(spec).is_some();
        let button = self.button(spec);
        match dialog_buttons(ui, button, ready, entered, &mut self.escape)? {
            DialogEnd::Accepted => self.accept(spec),
            DialogEnd::Cancelled => Some(Vec::new()),
        }
    }

    fn button(&self, spec: &ShowFileDialogArgs) -> &'static str {
        match (spec.save, &self.replacing) {
            (true, Some(path)) if self.paths(spec).is_some_and(|all| all == [&**path]) => "Replace",
            (true, _) => "Save",
            (false, _) => "Open",
        }
    }

    /// The chosen files, or `None` when the dialog has no answer yet.
    fn paths(&self, spec: &ShowFileDialogArgs) -> Option<Vec<String>> {
        let folder = &self.browser.folder;
        let several = self.browser.several_selected();
        if !several.is_empty() {
            let all = several.iter().map(|name| full_path(folder, name));
            return (spec.multi_select && !spec.save).then(|| all.collect());
        }
        let mut name = self.name.trim().to_owned();
        if name.is_empty() {
            return None;
        }
        if spec.save && !name.contains('.') {
            name.push_str(self.types.first_ending(self.file_type));
        }
        Some(vec![full_path(folder, &name)])
    }

    fn accept(&mut self, spec: &ShowFileDialogArgs) -> Option<Vec<String>> {
        if self.browser.enter_highlighted_folder() {
            return None;
        }
        let paths = self.paths(spec)?;
        self.problem = self.refusal(spec, &paths);
        self.problem.is_none().then_some(paths)
    }

    /// A file to open must exist, and a file to replace needs a second click.
    fn refusal(&mut self, spec: &ShowFileDialogArgs, paths: &[String]) -> Option<String> {
        let exists = |path: &&String| self.folders.file_facts(path).is_ok();
        if !spec.save {
            let absent = paths.iter().find(|path| !exists(path))?;
            return Some(format!("{absent} does not exist."));
        }
        let path = paths.iter().find(exists)?;
        if self.replacing.as_ref() == Some(path) {
            return None;
        }
        self.replacing = Some(path.clone());
        Some(format!("{path} already exists. Do you want to replace it?"))
    }
}
