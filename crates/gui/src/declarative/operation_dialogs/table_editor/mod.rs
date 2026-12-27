// SPDX-License-Identifier: GPL-2.0-only
//! The Table Editor of a general table on a sheet (#4399). The editor changes a copy, and Apply or
//! OK gives the copy to the host.

mod columns;
mod dialogs;
mod exporting;
mod fields;
mod format;
mod grid;
mod layout;
mod sorting;
mod source;
mod types;

pub use types::{GuiTableAction, GuiTableEditor, GuiTableExport, GuiTableFormat};

use super::rows::button;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition as Table;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use dialogs::{Dialog, DialogHost};
use imgui::Ui;
use std::sync::Arc;

const TITLE: &str = "Table Editor";
const POSITION: [f32; 2] = [420., 300.];
const SIZE: [f32; 2] = [720., 480.];

/// The table of the sheet, and the copy that the user changes.
struct Draft {
    shown: Arc<Table>,
    table: Table,
}

impl Draft {
    fn new(shown: &Arc<Table>) -> Self {
        Self {
            shown: shown.clone(),
            table: Table::clone(shown),
        }
    }

    /// The table of the sheet can change below the editor, for example with Undo.
    fn follow(&mut self, shown: &Arc<Table>) {
        if self.shown != *shown {
            *self = Self::new(shown);
        }
    }

    fn is_changed(&self) -> bool {
        self.table != *self.shown
    }
}

/// What stays between two frames of the editor.
#[derive(Default)]
pub(crate) struct TableEditorUi {
    dock: DockableState,
    draft: Option<Draft>,
    grid: grid::GridUi,
    dialogs: DialogHost,
    source: source::SourceWindow,
}

impl DockableWindow for TableEditorUi {}

impl TableEditorUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.table_editor.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut asked = Vec::new();
        self.source.draw(ui, state, &mut asked);
        match &state.table_editor {
            Some(editor) => self.editor(ui, editor, &mut asked),
            None => {
                self.draft = None;
                self.dialogs.close(ui);
            }
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Table));
    }

    fn editor(&mut self, ui: &Ui, editor: &GuiTableEditor, asked: &mut Vec<GuiTableAction>) {
        let draft = self.draft.get_or_insert_with(|| Draft::new(&editor.table));
        draft.follow(&editor.table);
        Self::fit_dockable(ui, TITLE, POSITION, SIZE);
        let mut open = true;
        let (grid, dialogs) = (&mut self.grid, &mut self.dialogs);
        Self::dockable_window(ui, TITLE, &mut open)
            .without_scroll()
            .build(|| draw_editor_contents(ui, draft, &editor.folder, grid, dialogs, asked));
        dialogs.draw(ui, &mut draft.table, asked);
        if !open {
            asked.push(GuiTableAction::Close);
        }
    }
}

fn draw_editor_contents(
    ui: &Ui,
    draft: &mut Draft,
    folder: &str,
    grid: &mut grid::GridUi,
    dialogs: &mut DialogHost,
    asked: &mut Vec<GuiTableAction>,
) {
    crate::accessibility::record_dialog(ui, TITLE);
    dialogs.show(toolbar(ui, &draft.table, folder));
    let footer = ui.frame_height_with_spacing() + 6.;
    dialogs.show(grid.draw(ui, draft, footer));
    buttons(ui, draft, asked);
}

type ToolbarDialogEntry = (&'static str, fn(&Table) -> Dialog);

const TOOLBAR_DIALOGS: [ToolbarDialogEntry; 3] = [
    ("Table Layout", Dialog::layout),
    ("Column Chooser", Dialog::columns),
    ("Sort", Dialog::sort),
];

/// The commands of the editor, and the file that the rows come from.
fn toolbar(ui: &Ui, table: &Table, folder: &str) -> Option<Dialog> {
    let mut opened =
        TOOLBAR_DIALOGS
            .into_iter()
            .enumerate()
            .fold(None, |acc, (i, (label, make))| {
                if i > 0 {
                    ui.same_line();
                }
                if button(ui, label, true) {
                    Some(make(table))
                } else {
                    acc
                }
            });
    ui.same_line();
    if button(ui, "Export", true) {
        opened = Some(Dialog::export(table, folder));
    }
    if let Some(file) = table.source_filename() {
        ui.same_line();
        ui.align_text_to_frame_padding();
        ui.plain_text(file);
    }
    opened
}

fn buttons(ui: &Ui, draft: &Draft, asked: &mut Vec<GuiTableAction>) {
    let changed = || Box::new(draft.table.clone());
    if button(ui, "OK", true) {
        asked.push(match draft.is_changed() {
            true => GuiTableAction::Accept(changed()),
            false => GuiTableAction::Close,
        });
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiTableAction::Close);
    }
    ui.same_line();
    if button(ui, "Apply", draft.is_changed()) {
        asked.push(GuiTableAction::Apply(changed()));
    }
}
