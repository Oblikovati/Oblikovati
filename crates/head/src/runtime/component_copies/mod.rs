// SPDX-License-Identifier: GPL-2.0-only
//! Copy Components and Mirror Components (#4433): the user selects components and a status for each
//! one, then the names of the new files. A copy is then placed with a click.

mod names;
mod outputs;
mod placing;
mod preview;

use super::{
    DesktopRuntime, assembly_panels_helpers::component_number,
    shell_actions::place_component::preview_lines,
};
use oblikovati_api::wire::OccurrenceInfo;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiCommandState, GuiCopyAction, GuiCopyComponent, GuiCopyDraft, GuiCopyKind, GuiCopyStatus,
    GuiCopyWindow,
};
use oblikovati_workspace::DocumentFiles;
use outputs::Outputs;

type Segments = Vec<[[f64; 3]; 2]>;

/// One selected component.
#[derive(Clone, Debug)]
struct CopyRow {
    id: u64,
    name: String,
    status: GuiCopyStatus,
    document: DocumentId,
    placement: OccurrenceInfo,
    outline: Segments,
    is_standard: bool,
}

/// The open command.
#[derive(Clone, Debug)]
pub(super) struct CopyWindow {
    assembly: DocumentId,
    kind: GuiCopyKind,
    draft: GuiCopyDraft,
    rows: Vec<CopyRow>,
    plane: Option<(String, [[f64; 3]; 2])>,
    outputs: Outputs,
    /// The names are accepted, and the copies follow the cursor.
    is_placing: bool,
}

impl CopyWindow {
    fn included(&self) -> impl Iterator<Item = &CopyRow> {
        let rows = self.rows.iter();
        rows.filter(|row| row.status != GuiCopyStatus::Exclude)
    }

    fn can_continue(&self) -> bool {
        let has_plane = self.kind == GuiCopyKind::Copy || self.plane.is_some();
        let new = self.outputs.rows.iter().filter(|row| row.is_new);
        let is_named = |name: &str| !name.trim().is_empty();
        let mut names = new.map(|row| is_named(&row.name) && is_named(&row.display));
        let has_names = !self.draft.names_files || names.all(|named| named);
        let is_ready = self.outputs.refusal.is_empty() && has_plane && has_names;
        is_ready && self.included().next().is_some()
    }

    fn shown(&self, assembly: String) -> GuiCopyWindow {
        GuiCopyWindow {
            kind: self.kind,
            draft: self.draft.clone(),
            assembly,
            components: self.rows.iter().map(CopyRow::shown).collect(),
            plane: self.shown_plane(),
            files: self.shown_files(),
            can_increment: self.outputs.can_increment,
            can_continue: self.can_continue(),
            refusal: self.outputs.refusal.clone(),
        }
    }

    fn shown_plane(&self) -> String {
        self.plane
            .as_ref()
            .map_or_else(String::new, |(n, _)| n.clone())
    }

    fn shown_files(&self) -> Vec<oblikovati_gui::GuiCopyFile> {
        self.outputs
            .rows
            .iter()
            .map(outputs::Output::shown)
            .collect()
    }
}

impl CopyRow {
    fn shown(&self) -> GuiCopyComponent {
        GuiCopyComponent {
            id: self.id,
            name: self.name.clone(),
            status: self.status,
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_copy_command(&mut self, command: &str) -> Result<bool, String> {
        let kind = match command {
            "Assembly.Copy" => GuiCopyKind::Copy,
            "Assembly.Mirror" => GuiCopyKind::Mirror,
            _ => return Ok(false),
        };
        let front = self.workspace.active_document();
        let front = front.filter(|it| it.as_assembly().is_some());
        let assembly = front.map(|it| it.id());
        let assembly =
            assembly.ok_or_else(|| format!("{command}: expected an open assembly in front"))?;
        let selected = self.selected_model_items().to_vec();
        self.open_copy_window(assembly, kind);
        for item in selected.iter().filter(|it| component_number(it).is_ok()) {
            self.offer_copy_item(item)?;
        }
        self.solve_copies();
        Ok(true)
    }

    fn open_copy_window(&mut self, assembly: DocumentId, kind: GuiCopyKind) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_model_items();
        self.frame.copies = Some(CopyWindow {
            assembly,
            kind,
            draft: GuiCopyDraft::new(kind, self.frame.grounds_copies),
            rows: Vec::new(),
            plane: None,
            outputs: Outputs::default(),
            is_placing: false,
        });
        self.status_message = "Select components".into();
    }

    pub(super) fn copy_action(&mut self, action: &GuiCopyAction) {
        let done = match action {
            GuiCopyAction::Change(draft) => return self.change_copy_draft(draft),
            GuiCopyAction::SetStatus(id, status) => return self.set_copy_status(*id, *status),
            GuiCopyAction::Close => {
                let _ = self.close_copy_window();
                return;
            }
            GuiCopyAction::Plane(name) => origin_plane(name).and_then(|it| self.offer_plane(it)),
            GuiCopyAction::Accept => self.accept_copies(),
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    fn change_copy_draft(&mut self, draft: &GuiCopyDraft) {
        let Some(window) = &mut self.frame.copies else {
            return;
        };
        let changes_standard = window.draft.reuses_standard != draft.reuses_standard;
        window.draft = draft.clone();
        let standard = window.rows.iter_mut().filter(|row| row.is_standard);
        for row in standard.filter(|_| changes_standard) {
            row.status = first_status(true, draft.reuses_standard);
        }
        self.solve_copies();
    }

    fn set_copy_status(&mut self, id: u64, status: GuiCopyStatus) {
        let rows = self.frame.copies.iter_mut().flat_map(|it| &mut it.rows);
        for row in rows.filter(|row| row.id == id) {
            row.status = status;
        }
        self.solve_copies();
    }

    /// Escape and Cancel change nothing; false when no command is open.
    pub(super) fn close_copy_window(&mut self) -> bool {
        let was_open = self.frame.copies.take().is_some();
        if was_open {
            self.clear_model_items();
            self.status_message = "Ready".into();
        }
        was_open
    }

    fn copy_window_in_front(&self) -> Option<&CopyWindow> {
        let front = self.workspace.active_document_id();
        let window = self.frame.copies.as_ref();
        window.filter(|window| Some(window.assembly) == front)
    }

    /// True while a click in the view or in the browser selects something for the window.
    pub(super) fn takes_copy_items(&self) -> bool {
        let window = self.copy_window_in_front();
        window.is_some_and(|it| !it.is_placing && !it.draft.names_files)
    }

    pub(super) fn pick_copy_item(&mut self, position: [i32; 2]) {
        let window = self.copy_window_in_front();
        let kind = match window.is_some_and(|window| window.draft.picks_plane) {
            true => SelectorKind::Face,
            false => SelectorKind::Body,
        };
        let picked = match self.item_at(kind, position) {
            Ok(Some(item)) => self.offer_copy_item(&item),
            Ok(None) => return,
            Err(reason) => Err(reason),
        };
        if let Err(reason) = picked {
            self.status_message = reason;
        }
    }

    /// A component goes into the list, or out of it when it is there already. Another item is the
    /// mirror plane.
    pub(super) fn offer_copy_item(&mut self, item: &str) -> Result<(), String> {
        let window = self.frame.copies.as_ref();
        let window = window.ok_or("Copy Components: expected an open window")?;
        let is_component = component_number(item).is_ok() && !window.draft.picks_plane;
        if !is_component && window.kind == GuiCopyKind::Mirror {
            return self.offer_plane(item);
        }
        let id = component_number(item)?;
        if !window.rows.iter().any(|row| row.id == id) {
            let row = self.copy_row(id, item)?;
            let rows = self.frame.copies.iter_mut().map(|it| &mut it.rows);
            rows.for_each(|rows| rows.push(row.clone()));
        } else if let Some(window) = &mut self.frame.copies {
            window.rows.retain(|row| row.id != id);
            window.draft.row = window.draft.row.filter(|row| *row != id);
        }
        self.solve_copies();
        Ok(())
    }

    fn copy_row(&mut self, id: u64, item: &str) -> Result<CopyRow, String> {
        let reuses = self.copy_reuses_standard()?;
        let placement = self.placed_component(id)?;
        let name = placement.name.clone();
        let document = self.loaded_component_document(id, &name)?;
        let raw_outline = self
            .workspace
            .item_outline(item)
            .map_err(|c| c.to_string())?;
        let is_standard = self.is_in_library(document);
        Ok(CopyRow {
            id,
            name,
            status: first_status(is_standard, reuses),
            document,
            placement,
            outline: preview_lines(raw_outline),
            is_standard,
        })
    }

    fn copy_reuses_standard(&self) -> Result<bool, String> {
        let window = self
            .frame
            .copies
            .as_ref()
            .ok_or("Copy Components: expected an open window")?;
        Ok(window.draft.reuses_standard)
    }

    fn loaded_component_document(&self, id: u64, name: &str) -> Result<DocumentId, String> {
        self.workspace
            .document_of_component(id)
            .map_err(|cause| cause.to_string())?
            .ok_or_else(|| {
                format!("{name}: expected a component with a loaded file; its file is missing")
            })
    }

    fn is_in_library(&self, document: DocumentId) -> bool {
        let document = self.workspace.document(document);
        let path = document.and_then(|document| document.path());
        let mut libraries = self.workspace.project().library_paths().iter();
        path.is_some_and(|path| libraries.any(|library| path.starts_with(library)))
    }

    fn offer_plane(&mut self, item: &str) -> Result<(), String> {
        let side = self.relationship_side(item)?;
        let plane = self.workspace.item_plane(&side.item);
        let plane = plane.map_err(|cause| cause.to_string())?;
        if let Some(window) = &mut self.frame.copies {
            window.plane = Some((side.label, plane));
            window.draft.picks_plane = false;
        }
        self.show_selected_item(side.item);
        Ok(())
    }

    fn accept_copies(&mut self) -> Result<(), String> {
        // A file with the name can come while the window is open.
        self.solve_copies();
        let window = self.frame.copies.as_mut();
        let window = window.ok_or("Copy Components: expected an open window")?;
        if !window.can_continue() {
            return Err(format!(
                "{}: {}",
                window.kind.title(),
                window.outputs.refusal
            ));
        }
        self.frame.grounds_copies = window.draft.grounded;
        if window.kind == GuiCopyKind::Copy {
            window.is_placing = true;
            self.status_message = "Place components".into();
            return Ok(());
        }
        self.finish_copies([0.0; 3])
    }

    pub(super) fn apply_copy_window(&self, commands: &mut GuiCommandState) {
        let Some(window) = self.copy_window_in_front() else {
            return;
        };
        if window.is_placing {
            return self.draw_waiting_copies(window, commands);
        }
        let assembly = self.workspace.document(window.assembly);
        let assembly = assembly.map_or("", |it| it.display_name());
        commands.copy_window = Some(window.shown(assembly.to_owned()));
        self.draw_copy_status(window, commands);
    }
}

const fn first_status(is_standard: bool, reuses_standard: bool) -> GuiCopyStatus {
    match is_standard && reuses_standard {
        true => GuiCopyStatus::Reuse,
        false => GuiCopyStatus::NewFile,
    }
}

fn origin_plane(name: &str) -> Result<&'static str, String> {
    match name {
        "YZ Plane" => Ok("origin/plane/yz"),
        "XZ Plane" => Ok("origin/plane/xz"),
        "XY Plane" => Ok("origin/plane/xy"),
        _ => Err(format!(
            "Mirror Plane {name:?}: expected YZ Plane, XZ Plane, or XY Plane"
        )),
    }
}
