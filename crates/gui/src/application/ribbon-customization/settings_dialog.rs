// SPDX-License-Identifier: GPL-2.0-only
//! Exchange applied ribbon settings and stage imports through the shared file browser.
use super::settings_xml::{self, SettingsDocument};
use super::{RibbonCustomization, interface_export::Sections};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::folder_browser::{
    DialogEnd, DialogEscape, FileFilter, FolderBrowser, center_dialog, dialog_buttons,
    file_name_field_focused, full_path,
};
use crate::application::file_system::{GuiFolders, NativeFolders};
use imgui::Ui;
use std::{
    io::{Read, Write},
    path::Path,
    rc::Rc,
};

const MAX_SETTINGS_BYTES: u64 = settings_xml::MAX_SETTINGS_BYTES as u64;
const MISSING_FILE: &str = "File Not Found";

impl RibbonCustomization {
    pub(super) fn settings_file_picker(&mut self, ui: &Ui, export: impl FnOnce() -> Sections) {
        let document = self.applied_document();
        match self.settings.panel(ui, &document, export) {
            Some(Ok(settings)) => {
                self.draft.import(settings.commands);
                self.builtins.import(
                    settings.expanded_builtins,
                    settings.ungrouped_builtins,
                    settings.large_builtins,
                );
                self.staged_appearance = settings.appearance;
                self.settings_error = None;
            }
            Some(Err(error)) => self.settings_error = Some(error),
            None => {}
        }
    }
}
#[derive(Clone, Copy)]
pub(super) enum Mode {
    Import,
    Export,
}
/// The buttons of the Customize dialog that open a settings file.
pub(super) const BUTTONS: [(&str, Mode); 2] = [("Import", Mode::Import), ("Export", Mode::Export)];
impl Mode {
    fn title(self) -> &'static str {
        match self {
            Self::Import => "Import Customization Settings",
            Self::Export => "Export Customization Settings",
        }
    }
    fn accept(self) -> &'static str {
        match self {
            Self::Import => "Open",
            Self::Export => "Save",
        }
    }
}
trait SettingsFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, SettingsError>;
    fn create(&self, path: &str, contents: &[u8]) -> Result<(), String>;
}
#[derive(Debug)]
enum SettingsError {
    Missing(String),
    InvalidImport(String),
    Other(String),
}
struct NativeSettingsFiles;
impl SettingsFiles for NativeSettingsFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, SettingsError> {
        let file = std::fs::File::open(path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                return SettingsError::Missing(path.to_owned());
            }
            SettingsError::Other(format!("file {path:?}: expected readable XML: {error}"))
        })?;
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| {
                SettingsError::Other(format!("file {path:?}: expected readable XML: {error}"))
            })?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Err(SettingsError::Other(format!(
                "file {path:?}: expected at most {MAX_SETTINGS_BYTES} bytes"
            )));
        }
        Ok(bytes)
    }
    fn create(&self, path: &str, contents: &[u8]) -> Result<(), String> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error| format!("file {path:?}: expected a new writable file: {error}"))?;
        if let Err(error) = file.write_all(contents) {
            drop(file);
            let _ = std::fs::remove_file(path);
            return Err(format!(
                "file {path:?}: expected complete XML output: {error}"
            ));
        }
        Ok(())
    }
}
struct DialogDraft {
    mode: Mode,
    name: String,
    opening: bool,
    error: Option<String>,
    missing: Option<String>,
    warning_opening: bool,
    focus_name: bool,
    escape: DialogEscape,
}
pub(super) struct SettingsDialog {
    browser: FolderBrowser,
    files: Rc<dyn SettingsFiles>,
    draft: Option<DialogDraft>,
}
impl Default for SettingsDialog {
    fn default() -> Self {
        Self::with_services(Rc::new(NativeFolders), Rc::new(NativeSettingsFiles))
    }
}
impl SettingsDialog {
    fn with_services(folders: Rc<dyn GuiFolders>, files: Rc<dyn SettingsFiles>) -> Self {
        Self {
            browser: FolderBrowser::new(folders),
            files,
            draft: None,
        }
    }
    /// Opens the XML settings dialog in the requested import or export mode.
    pub fn request(&mut self, mode: Mode) {
        self.browser.reset();
        self.draft = Some(DialogDraft {
            mode,
            name: String::new(),
            opening: true,
            error: None,
            missing: None,
            warning_opening: false,
            focus_name: false,
            escape: DialogEscape::default(),
        });
    }
    /// Renders the modal XML settings import/export dialog and returns any completed document result.
    pub fn panel(
        &mut self,
        ui: &Ui,
        snapshot: &SettingsDocument,
        export: impl FnOnce() -> Sections,
    ) -> Option<Result<SettingsDocument, String>> {
        let draft = self.draft.as_mut()?;
        if std::mem::take(&mut draft.opening) {
            ui.open_popup(draft.mode.title());
        }
        center_dialog(ui, [760., 480.]);
        let _dialog = ui.modal_dialog(draft.mode.title())?;
        self.finish_dialog_frame(ui, snapshot, export)
    }

    fn finish_dialog_frame(
        &mut self,
        ui: &Ui,
        snapshot: &SettingsDocument,
        export: impl FnOnce() -> Sections,
    ) -> Option<Result<SettingsDocument, String>> {
        match draw_dialog_fields(ui, &mut self.browser, self.draft.as_mut()?) {
            Some(DialogEnd::Cancelled) => self.close_dialog(ui, None),
            Some(DialogEnd::Accepted) => self.submit_dialog(ui, snapshot, export),
            None => {
                missing_warning(ui, self.draft.as_mut()?);
                None
            }
        }
    }

    fn close_dialog<T>(&mut self, ui: &Ui, result: Option<T>) -> Option<T> {
        self.draft = None;
        ui.close_current_popup();
        result
    }

    fn submit_dialog(
        &mut self,
        ui: &Ui,
        snapshot: &SettingsDocument,
        export: impl FnOnce() -> Sections,
    ) -> Option<Result<SettingsDocument, String>> {
        let draft = self.draft.as_mut()?;
        let path = settings_path(&self.browser.folder, &draft.name, draft.mode);
        let sections = matches!(draft.mode, Mode::Export).then(export);
        let res = perform(
            self.files.as_ref(),
            draft.mode,
            &path,
            snapshot,
            sections.as_ref(),
        );
        self.handle_submit_result(ui, res)
    }

    fn handle_submit_result(
        &mut self,
        ui: &Ui,
        res: Result<Option<SettingsDocument>, SettingsError>,
    ) -> Option<Result<SettingsDocument, String>> {
        match res {
            Ok(imported) => self.close_dialog(ui, imported.map(Ok)),
            Err(SettingsError::InvalidImport(err)) => self.close_dialog(ui, Some(Err(err))),
            Err(SettingsError::Missing(p)) => self.show_missing_path(ui, p),
            Err(SettingsError::Other(err)) => {
                self.draft.as_mut()?.error = Some(err);
                None
            }
        }
    }

    fn show_missing_path(
        &mut self,
        ui: &Ui,
        path: String,
    ) -> Option<Result<SettingsDocument, String>> {
        let draft = self.draft.as_mut()?;
        (draft.missing, draft.warning_opening) = (Some(path), true);
        missing_warning(ui, draft);
        None
    }
}

fn draw_dialog_fields(
    ui: &Ui,
    browser: &mut FolderBrowser,
    draft: &mut DialogDraft,
) -> Option<DialogEnd> {
    if let Some(name) = browser.controls(ui, "Look in", FileFilter::Extension("xml")) {
        draft.name = name;
    }
    ui.separator();
    let entered =
        file_name_field_focused(ui, &mut draft.name, std::mem::take(&mut draft.focus_name));
    ui.plain_text("Files of type");
    ui.same_line();
    ui.plain_text("XML Files (*.xml)");
    if let Some(error) = &draft.error {
        ui.plain_text_wrapped(error);
    }
    let ready = !draft.name.trim().is_empty();
    dialog_buttons(ui, draft.mode.accept(), ready, entered, &mut draft.escape)
}
fn missing_warning(ui: &Ui, draft: &mut DialogDraft) {
    let Some(path) = &draft.missing else {
        return;
    };
    if std::mem::take(&mut draft.warning_opening) {
        ui.open_popup(MISSING_FILE);
    }
    center_dialog(ui, [460., 140.]);
    let Some(_warning) = ui.modal_dialog(MISSING_FILE) else {
        return;
    };
    ui.plain_text_wrapped(format!("File {path:?} was not found."));
    ui.plain_text("Check the file name.");
    if ui.push_button("OK") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        draft.missing = None;
        draft.focus_name = true;
        ui.close_current_popup();
    }
}
fn settings_path(folder: &str, name: &str, mode: Mode) -> String {
    let path = full_path(folder, name.trim());
    if matches!(mode, Mode::Export) && Path::new(&path).extension().is_none() {
        return format!("{path}.xml");
    }
    path
}
fn perform(
    files: &dyn SettingsFiles,
    mode: Mode,
    path: &str,
    snapshot: &SettingsDocument,
    export: Option<&Sections>,
) -> Result<Option<SettingsDocument>, SettingsError> {
    match mode {
        Mode::Import => settings_xml::decode(&files.read(path)?)
            .map(Some)
            .map_err(|e| {
                SettingsError::InvalidImport(format!("Cannot import ribbon customization: {e}"))
            }),
        Mode::Export => perform_export(files, path, snapshot, export),
    }
}

fn perform_export(
    files: &dyn SettingsFiles,
    path: &str,
    snapshot: &SettingsDocument,
    export: Option<&Sections>,
) -> Result<Option<SettingsDocument>, SettingsError> {
    let contents = encode_settings(snapshot, export).map_err(SettingsError::Other)?;
    if contents.len() as u64 > MAX_SETTINGS_BYTES {
        return Err(SettingsError::Other(format!(
            "settings {} bytes: expected at most {MAX_SETTINGS_BYTES} bytes",
            contents.len()
        )));
    }
    files
        .create(path, &contents)
        .map_err(SettingsError::Other)?;
    Ok(None)
}

fn encode_settings(
    snapshot: &SettingsDocument,
    export: Option<&Sections>,
) -> Result<Vec<u8>, String> {
    match export {
        Some(sections) => settings_xml::encode_with_interface(snapshot, sections),
        None => settings_xml::encode(snapshot),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::BTreeMap};
    #[derive(Default)]
    struct MemorySettingsFiles(RefCell<BTreeMap<String, Vec<u8>>>);
    impl SettingsFiles for MemorySettingsFiles {
        fn read(&self, path: &str) -> Result<Vec<u8>, SettingsError> {
            self.0
                .borrow()
                .get(path)
                .cloned()
                .ok_or_else(|| SettingsError::Missing(path.to_owned()))
        }
        fn create(&self, path: &str, contents: &[u8]) -> Result<(), String> {
            let mut files = self.0.borrow_mut();
            if files.contains_key(path) {
                return Err(format!("file {path:?}: expected a new file"));
            }
            files.insert(path.into(), contents.into());
            Ok(())
        }
    }
    #[test]
    fn exported_settings_can_be_imported() {
        let files = MemorySettingsFiles::default();
        let mut settings = SettingsDocument::default();
        settings
            .expanded_builtins
            .insert("part.tools.clipboard.copy".into());
        assert_eq!(
            perform(&files, Mode::Export, "settings.xml", &settings, None).unwrap(),
            None
        );
        assert_eq!(
            perform(&files, Mode::Import, "settings.xml", &settings, None).unwrap(),
            Some(settings)
        );
        assert!(
            perform(
                &files,
                Mode::Export,
                "settings.xml",
                &SettingsDocument::default(),
                None,
            )
            .is_err()
        );
        assert!(
            perform(
                &files,
                Mode::Import,
                "missing.xml",
                &SettingsDocument::default(),
                None,
            )
            .is_err()
        );
    }
    #[test]
    fn export_adds_an_extension_only_when_missing() {
        assert!(settings_path("/tmp", "settings", Mode::Export).ends_with("settings.xml"));
        assert!(settings_path("/tmp", "settings.xml", Mode::Import).ends_with("settings.xml"));
    }
    #[test]
    fn export_refuses_settings_the_importer_cannot_read() {
        use crate::application::ribbon_customization::state::{Command, Entry};
        use crate::ribbon::RibbonTab;
        let files = MemorySettingsFiles::default();
        let entry = Entry {
            command: Command::Separator,
            large: false,
            text: false,
            expanded: false,
        };
        let settings = SettingsDocument {
            commands: [(RibbonTab::Tools, vec![entry; 30_000])].into(),
            ..Default::default()
        };
        assert!(perform(&files, Mode::Export, "large.xml", &settings, None).is_err());
        assert!(files.0.borrow().is_empty());
    }
    #[test]
    fn missing_import_is_distinct_from_invalid_xml() {
        let files = MemorySettingsFiles::default();
        let empty = SettingsDocument::default();
        assert!(
            matches!(perform(&files, Mode::Import, "missing.xml", &empty, None), Err(SettingsError::Missing(path)) if path == "missing.xml")
        );
        files.create("invalid.xml", b"<invalid").unwrap();
        assert!(matches!(
            perform(&files, Mode::Import, "invalid.xml", &empty, None),
            Err(SettingsError::InvalidImport(_))
        ));
    }
}
