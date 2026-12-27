// SPDX-License-Identifier: GPL-2.0-only
use crate::GuiCommandState;
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::{FileFacts, GuiFolders, NativeFolders, timestamp_text};
use crate::dockable_window::DockableWindow;
use imgui::Ui;
use oblikovati_api::wire::DocumentInfo;
use std::{path::Path, rc::Rc, time::SystemTime};

const POPUP: &str = "###document-properties";
const NOT_AVAILABLE: &str = "Not available";
const NOT_SAVED: &str = "Not saved";

struct PropertiesTarget {
    id: u64,
    /// A file that is not open, from the Home list; an open document names its file itself.
    file: Option<String>,
    /// Read once when the dialog opens: a frame loop must not touch the disk.
    facts: Result<FileFacts, String>,
}
pub(crate) struct DocumentProperties {
    folders: Rc<dyn GuiFolders>,
    target: Option<PropertiesTarget>,
    opening: bool,
    dock_state: crate::dockable_lifecycle::DockableState,
}
impl DockableWindow for DocumentProperties {}
impl Default for DocumentProperties {
    fn default() -> Self {
        Self::with_folders(Rc::new(NativeFolders))
    }
}
impl DocumentProperties {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(POPUP, &self.dock_state)
    }
    pub(crate) fn with_folders(folders: Rc<dyn GuiFolders>) -> Self {
        Self {
            folders,
            target: None,
            opening: false,
            dock_state: Default::default(),
        }
    }
    /// Inspect a document without activating it; example: `properties.request(&state, 7)`.
    pub(crate) fn request(&mut self, state: &GuiCommandState, id: u64) {
        let path = state
            .document_storage
            .get(&id)
            .and_then(|row| row.path.as_deref());
        let facts = path.map_or(Ok(FileFacts::default()), |path| {
            self.folders.file_facts(path)
        });
        self.target = Some(PropertiesTarget {
            id,
            file: None,
            facts,
        });
        self.opening = true;
        self.dock_state.set_open(true);
    }
    /// Inspect a file that need not be open; example: `properties.request_file("/work/a.opd")`.
    pub(crate) fn request_file(&mut self, path: &str) {
        self.target = Some(PropertiesTarget {
            id: 0,
            file: Some(path.to_owned()),
            facts: self.folders.file_facts(path),
        });
        self.opening = true;
        self.dock_state.set_open(true);
    }
    /// A frame must follow so the dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let stale = self.target.as_ref().is_some_and(|target| {
            target.file.is_none() && !state.documents.iter().any(|row| row.id == target.id)
        });
        if stale {
            self.target = None;
            self.dock_state.set_open(false);
        }
    }
    /// Draw the read-only dialog; example: `properties.panel(ui, &state)`.
    pub(crate) fn panel(&mut self, ui: &Ui, state: &GuiCommandState) -> Result<(), String> {
        self.sync_before_docking(state);
        let Some(target) = &self.target else {
            return Ok(());
        };
        let row = state.documents.iter().find(|row| row.id == target.id);
        self.opening = false;
        let title = format!("{} Properties{POPUP}", target_display_name(target, row));
        self.dock_state.set_title(&title)?;
        let (mut open, mut closed) = (true, false);
        Self::dockable_window(ui, &title, &mut open).build(|| {
            closed = draw_property_pages(ui, state, target, row);
        });
        if closed || !open {
            self.target = None;
            self.dock_state.set_open(false);
        }
        Ok(())
    }
}

fn target_display_name(target: &PropertiesTarget, row: Option<&DocumentInfo>) -> String {
    target
        .file
        .as_deref()
        .and_then(|file| Path::new(file).file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .or_else(|| row.map(|row| row.name.clone()))
        .unwrap_or_else(|| "Document".into())
}

fn draw_property_pages(
    ui: &Ui,
    state: &GuiCommandState,
    target: &PropertiesTarget,
    row: Option<&DocumentInfo>,
) -> bool {
    if let Some(_pages) = ui.tab_bar("##property-pages") {
        if let Some(_general) = ui.page_tab("General") {
            general_page(ui, state, target, row);
        }
        if let Some(_custom) = ui.page_tab("Custom") {
            custom_page(ui, state);
        }
    }
    crate::widget_abi::button(ui, "Close", [80., 0.])
        || ui.is_window_focused() && ui.is_key_pressed(imgui::Key::Escape)
}
fn custom_page(ui: &Ui, state: &GuiCommandState) {
    let rows: Vec<_> = state
        .document_properties
        .iter()
        .filter(|prop| prop.set == oblikovati_foundation::USER_DEFINED)
        .collect();
    if rows.is_empty() {
        ui.plain_text("(none)");
        return;
    }
    for prop in rows {
        use oblikovati_api::types::VariantValue;
        let (kind, text) = match &prop.value.value {
            VariantValue::String(s) => ("Text", s.clone()),
            VariantValue::Boolean(b) => ("Yes or No", b.to_string()),
            other => ("Number", format!("{other:?}")),
        };
        ui.plain_text(format!("{} | {} | {}", prop.name, kind, text));
    }
}

fn general_page(
    ui: &Ui,
    state: &GuiCommandState,
    target: &PropertiesTarget,
    row: Option<&DocumentInfo>,
) {
    let stored = state
        .document_storage
        .get(&target.id)
        .and_then(|row| row.path.as_deref());
    let path = target.file.as_deref().or(stored);
    let fields = general_fields(row, path, &target.facts);
    for (label, value) in &fields {
        ui.plain_text(format!("{label}: {value}"));
    }
}
/// The General page's rows; an unsaved document names what it does not have yet.
fn general_fields(
    row: Option<&DocumentInfo>,
    path: Option<&str>,
    facts: &Result<FileFacts, String>,
) -> Vec<(&'static str, String)> {
    let path = path.map(Path::new);
    let (name, file_name, kind, location) = path_identity_fields(row, path);
    vec![
        ("Name", name),
        ("File name", file_name),
        ("Type", kind),
        ("Location", location),
        ("Size", size_text(path.is_some(), facts)),
        ("Size on disk", disk_size_text(facts)),
        ("Attributes", attributes_text(path.is_some(), facts)),
        ("Created", timestamp_field(facts, |f| f.created)),
        ("Modified", timestamp_field(facts, |f| f.modified)),
        ("Accessed", timestamp_field(facts, |f| f.accessed)),
    ]
}

fn path_identity_fields(
    row: Option<&DocumentInfo>,
    path: Option<&Path>,
) -> (String, String, String, String) {
    let name = row.map_or_else(
        || os_part(path, Path::file_stem).unwrap_or_default(),
        |r| r.name.clone(),
    );
    // A file that is not open has its kind only in its extension.
    let kind = row.map_or_else(
        || os_part(path, Path::extension).unwrap_or_default(),
        |r| r.type_.clone(),
    );
    let file_name = os_part(path, Path::file_name).unwrap_or_else(|| NOT_SAVED.to_string());
    let location = path.and_then(Path::parent).map_or_else(
        || NOT_SAVED.to_string(),
        |folder| folder.display().to_string(),
    );
    (name, file_name, kind, location)
}

fn os_part(path: Option<&Path>, read: fn(&Path) -> Option<&std::ffi::OsStr>) -> Option<String> {
    path.and_then(read)
        .map(|s| s.to_string_lossy().into_owned())
}
fn size_text(saved: bool, facts: &Result<FileFacts, String>) -> String {
    match facts {
        Ok(facts) if saved => format!("{} bytes", facts.size),
        Ok(_) => NOT_AVAILABLE.to_string(),
        Err(cause) => cause.clone(),
    }
}
fn disk_size_text(facts: &Result<FileFacts, String>) -> String {
    facts
        .as_ref()
        .ok()
        .and_then(|facts| facts.size_on_disk)
        .map_or_else(|| NOT_AVAILABLE.to_string(), |size| format!("{size} bytes"))
}
fn attributes_text(saved: bool, facts: &Result<FileFacts, String>) -> String {
    match facts {
        Ok(facts) if saved && facts.read_only => "Read-only".into(),
        Ok(_) if saved => "Normal".into(),
        _ => NOT_AVAILABLE.to_string(),
    }
}
fn timestamp_field(
    facts: &Result<FileFacts, String>,
    read: impl Fn(&FileFacts) -> Option<SystemTime>,
) -> String {
    let stamp = facts.as_ref().ok().and_then(read);
    stamp.map_or_else(|| NOT_AVAILABLE.to_string(), timestamp_text)
}
#[cfg(test)]
#[path = "properties/tests.rs"]
mod tests;
