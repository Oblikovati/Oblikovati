// SPDX-License-Identifier: GPL-2.0-only
//! Copy Components and Mirror Components (#4433): the user selects components and what happens to
//! each one, then the names of the new files. The host owns the inputs, because a click in the
//! view or in the browser changes them too.

mod names;
mod status;
mod types;

pub use types::{
    GuiCopyAction, GuiCopyComponent, GuiCopyDraft, GuiCopyFile, GuiCopyKind, GuiCopyStatus,
    GuiCopyWindow, GuiNameToken,
};

use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::button;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{ContentSize, DockableWindow, retitled};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// One window for both commands, thus one name in the dock.
const DOCK: &str = "Copy Components";
/// Beside the middle of the view, because the user selects components there.
const POSITION: [f32; 2] = [915., 190.];
const STATUS_SIZE: [f32; 2] = [500., 540.];
const NAMES_SIZE: [f32; 2] = [640., 540.];

/// Presentation-owned lifecycle of the window.
#[derive(Default)]
pub(crate) struct CopyWindowUi {
    dock: DockableState,
    size: ContentSize,
}

impl DockableWindow for CopyWindowUi {}

impl CopyWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(DOCK, DOCK), &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.copy_window.is_some());
    }

    pub(crate) fn draw(&self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(window) = &state.copy_window else {
            return;
        };
        let title = window.kind.title();
        let size = copy_window_size(window);
        let caption = retitled(title, DOCK);
        Self::fit_dockable(ui, &caption, POSITION, size);
        let (mut asked, mut open) = (Vec::new(), true);
        Self::dockable_window(ui, &caption, &mut open)
            .sized_for(&self.size, size)
            .build(|| {
                crate::accessibility::record_dialog(ui, title);
                asked = contents(ui, window);
            });
        asked.extend((!open).then_some(GuiCopyAction::Close));
        actions.extend(asked.into_iter().map(GuiShellAction::CopyComponents));
    }
}

fn copy_window_size(window: &GuiCopyWindow) -> [f32; 2] {
    if window.draft.names_files {
        NAMES_SIZE
    } else {
        STATUS_SIZE
    }
}

/// The page of the window; the host gets a changed draft before the answer that uses it.
fn contents(ui: &Ui, window: &GuiCopyWindow) -> Vec<GuiCopyAction> {
    let mut draft = window.draft.clone();
    let mut asked = Vec::new();
    match window.draft.names_files {
        false => status::draw(ui, window, &mut draft, &mut asked),
        true => names::draw(ui, window, &mut draft),
    }
    footer(ui, window, &mut draft, &mut asked);
    if draft != window.draft {
        asked.insert(0, GuiCopyAction::Change(Box::new(draft)));
    }
    asked
}

fn footer(
    ui: &Ui,
    window: &GuiCopyWindow,
    draft: &mut GuiCopyDraft,
    asked: &mut Vec<GuiCopyAction>,
) {
    ui.separator();
    if !window.refusal.is_empty() {
        ui.plain_text_wrapped(&window.refusal);
    }
    footer_step_buttons(ui, window, draft, asked);
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiCopyAction::Close);
    }
}

fn footer_step_buttons(
    ui: &Ui,
    window: &GuiCopyWindow,
    draft: &mut GuiCopyDraft,
    asked: &mut Vec<GuiCopyAction>,
) {
    if window.draft.names_files {
        if button(ui, "Return to Selection", true) {
            draft.names_files = false;
        }
        ui.same_line();
        if button(ui, "OK", window.can_continue) {
            asked.push(GuiCopyAction::Accept);
        }
    } else if button(ui, "Next", window.can_continue) {
        draft.names_files = true;
    }
}
