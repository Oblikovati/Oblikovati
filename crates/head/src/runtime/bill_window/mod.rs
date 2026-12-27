// SPDX-License-Identifier: GPL-2.0-only
//! The Bill of Materials window: the shown view, the changes, and the files (#4433).

pub(super) mod export;
pub(super) mod workbook;

use super::DesktopRuntime;
use oblikovati_command_core::{BillChange, BillTable, BillView};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiBillAction, GuiBillExport, GuiBillNotice, GuiBillWindow, GuiCommandState};
use oblikovati_workspace::{DocumentFiles, NativeDocumentFiles};
use std::{cell::RefCell, path::Path, sync::Arc};

/// The revisions of the assembly and its components, and the table that they gave.
type Shown = (Vec<(u64, u64)>, Arc<BillTable>);

/// The open window belongs to one assembly.
#[derive(Debug)]
pub(super) struct BillWindow {
    assembly: DocumentId,
    view: BillView,
    notice: Option<GuiBillNotice>,
    /// A large assembly has many rows, thus a frame without a change does not collect them again.
    shown: RefCell<Option<Shown>>,
}

impl BillWindow {
    fn new(assembly: DocumentId) -> Self {
        Self {
            assembly,
            view: BillView::default(),
            notice: None,
            shown: RefCell::default(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_bill_command(&mut self, command: &str) -> Result<bool, String> {
        if command != "Assembly.BOM" {
            return Ok(false);
        }
        let front = self.workspace.active_document();
        let front = front.filter(|it| it.as_assembly().is_some());
        let assembly = front.map(|it| it.id());
        let assembly =
            assembly.ok_or_else(|| format!("{command}: expected an open assembly in front"))?;
        if self.frame.bill.as_ref().map(|it| it.assembly) != Some(assembly) {
            self.frame.bill = Some(BillWindow::new(assembly));
        }
        self.status_message = "Bill of Materials".into();
        Ok(true)
    }

    pub(super) fn bill_action(&mut self, action: &GuiBillAction) {
        let Some(window) = &mut self.frame.bill else {
            return;
        };
        window.notice = None;
        let assembly = window.assembly;
        let done = match action {
            GuiBillAction::DismissNotice => return,
            GuiBillAction::Close => return self.close_bill(),
            GuiBillAction::Show(view) => {
                window.view = *view;
                return;
            }
            GuiBillAction::Change(change) => self.change_bill(assembly, change),
            GuiBillAction::Export(export) => self.export_bill(assembly, export),
            GuiBillAction::SaveCustomization(path) => self.save_bill_settings(assembly, path),
            GuiBillAction::LoadCustomization(path) => self.load_bill_settings(assembly, path),
        };
        match done {
            Ok(message) => self.status_message = message,
            Err(text) => self.tell_bill_notice(action, text),
        }
    }

    fn close_bill(&mut self) {
        self.frame.bill = None;
        self.status_message = "Ready".into();
    }

    fn tell_bill_notice(&mut self, action: &GuiBillAction, text: String) {
        let title = notice_title(action).to_owned();
        if let Some(window) = &mut self.frame.bill {
            window.notice = Some(GuiBillNotice { title, text });
        }
    }

    fn change_bill(&mut self, id: DocumentId, change: &BillChange) -> Result<String, String> {
        let label = match change {
            BillChange::Settings(..) => "Bill of Materials View",
            BillChange::Renumber { .. } => "Item Renumber",
            BillChange::Columns { .. } => "Bill of Materials Columns",
        };
        let changes = std::slice::from_ref(change);
        let changed = self.workspace.change_bill(id, label, changes);
        changed.map_err(|cause| cause.to_string())?;
        Ok(label.to_owned())
    }

    fn bill_table(&self, id: DocumentId, view: BillView) -> Result<BillTable, String> {
        let table = self.workspace.bill_table(id, view);
        table.map_err(|cause| cause.to_string())
    }

    fn export_bill(&self, id: DocumentId, export: &GuiBillExport) -> Result<String, String> {
        let table = self.bill_table(id, export.view)?;
        let contents = export::contents(&table, export)?;
        write_file(&export.path, &contents)
    }

    fn save_bill_settings(&self, id: DocumentId, path: &str) -> Result<String, String> {
        let text = self.bill_table(id, BillView::ModelData)?.customization()?;
        write_file(path, text.as_bytes())
    }

    fn load_bill_settings(&mut self, id: DocumentId, path: &str) -> Result<String, String> {
        let text = std::fs::read_to_string(path);
        let text = text.map_err(|cause| format!("BOM customization {path:?}: {cause}"))?;
        let changes = BillChange::from_customization(&text)?;
        let label = "Import BOM Customization";
        let changed = self.workspace.change_bill(id, label, &changes);
        changed.map_err(|cause| cause.to_string())?;
        Ok(format!("Imported {path}"))
    }

    pub(super) fn apply_bill_window(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let window = self.frame.bill.as_ref();
        let Some(window) = window.filter(|it| Some(it.assembly) == front) else {
            return;
        };
        let Some(table) = self.shown_bill(window) else {
            return;
        };
        let path = self.workspace.active_document().and_then(|it| it.path());
        let folder = path
            .and_then(Path::parent)
            .map(|it| it.display().to_string());
        commands.bill_window = Some(GuiBillWindow {
            table,
            notice: window.notice.clone(),
            folder: folder.unwrap_or_default(),
        });
    }

    fn shown_bill(&self, window: &BillWindow) -> Option<Arc<BillTable>> {
        let revision = self.workspace.bill_revision(window.assembly);
        let mut shown = window.shown.borrow_mut();
        if let Some((known, table)) = &*shown
            && *known == revision
            && table.view == window.view
        {
            return Some(table.clone());
        }
        let table = self.workspace.bill_table(window.assembly, window.view);
        let table = Arc::new(table.ok()?);
        *shown = Some((revision, table.clone()));
        Some(table)
    }
}

fn notice_title(action: &GuiBillAction) -> &'static str {
    match action {
        GuiBillAction::Change(BillChange::Renumber { .. }) => "Item Renumber Warning",
        GuiBillAction::Export(_) => "BOM Export Warning",
        GuiBillAction::SaveCustomization(_) | GuiBillAction::LoadCustomization(_) => {
            "BOM Customization Warning"
        }
        _ => "Bill of Materials Warning",
    }
}

pub(super) fn write_file(path: &str, contents: &[u8]) -> Result<String, String> {
    let written = NativeDocumentFiles::write_atomic_creating_parents(Path::new(path), contents);
    written.map_err(|cause| format!("write {path:?}: {cause}"))?;
    Ok(format!("Exported {path}"))
}
