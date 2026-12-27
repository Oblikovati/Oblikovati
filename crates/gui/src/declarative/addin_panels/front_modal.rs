// SPDX-License-Identifier: GPL-2.0-only
//! The one dialog of the add-ins that blocks the window: a question, a file dialog, or a modal
//! dialog (#4423).

use super::{dialogs, file_dialog::FileChoice, pen::PanelPen, prompts, text_drafts::TextDrafts};
use crate::accessible_controls::AccessibleControls;
use crate::{DeclarativeGuiEvent, GuiAccessibleRole as Role};
use imgui::{Condition, Ui};
use oblikovati_api::wire::{ModalDialogSpec, ShowFileDialogArgs, ShowPromptArgs};
use oblikovati_command_core::AddInPanelSpecs;

const FILE_DIALOG_SIZE: [f32; 2] = [900., 560.];

/// What stays between two frames of the dialog.
#[derive(Default)]
pub(super) struct FrontModal {
    /// The title of the dialog that ImGui shows now.
    shown: Option<String>,
    /// The state of "Remember my answer" of the question.
    remember: bool,
    files: Option<FileChoice>,
}

enum Front<'a> {
    Prompt(&'a ShowPromptArgs),
    Files(&'a ShowFileDialogArgs),
    Dialog(&'a ModalDialogSpec),
}

impl<'a> Front<'a> {
    /// A question can come from work that a dialog started, thus it is in front of the dialogs.
    fn of(specs: &'a AddInPanelSpecs) -> Option<Self> {
        let prompt = specs.prompts.first().map(Self::Prompt);
        let files = || specs.file_dialogs.first().map(Self::Files);
        let dialog = || specs.modals.last().map(Self::Dialog);
        prompt.or_else(files).or_else(dialog)
    }

    fn title(&self) -> &str {
        match self {
            Self::Prompt(_) => "Question",
            Self::Files(spec) => super::file_dialog::title(spec),
            Self::Dialog(spec) => &spec.title,
        }
    }

    /// The ID keeps two dialogs with the same title apart.
    fn window_name(&self) -> String {
        let (kind, id) = match self {
            Self::Prompt(spec) => ("prompt", &spec.id),
            Self::Files(spec) => ("files", &spec.id),
            Self::Dialog(spec) => ("modal", &spec.id),
        };
        format!("{}###addin-{kind}-{id}", self.title())
    }

    fn size(&self, ui: &Ui) -> [f32; 2] {
        let wanted = match self {
            Self::Prompt(spec) => prompts::size(ui, spec),
            Self::Files(_) => FILE_DIALOG_SIZE,
            Self::Dialog(spec) => dialogs::modal_size(spec),
        };
        let display = ui.io().display_size;
        std::array::from_fn(|axis| wanted[axis].min(display[axis] - 20.).max(1.))
    }
}

impl FrontModal {
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        specs: &AddInPanelSpecs,
        drafts: &mut TextDrafts,
        out: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let front = Front::of(specs);
        let name = front.as_ref().map(Front::window_name);
        self.follow(ui, &name);
        let (Some(front), Some(name)) = (front, name) else {
            return;
        };
        place_modal_window(ui, front.size(ui));
        let config = ui.modal_popup_config(&name).resizable(false).movable(false);
        if let Some(_popup) = config.begin_popup() {
            crate::accessibility::record_current_window(ui, Role::ModalDialog, front.title());
            self.draw_contents(ui, &front, (drafts, out));
        }
    }

    /// Close the dialog that the add-in or the person ended, and open the next one.
    fn follow(&mut self, ui: &Ui, name: &Option<String>) {
        if self.shown == *name {
            return;
        }
        if let Some(_old) = self.shown.as_ref().and_then(|old| ui.modal_dialog(old)) {
            ui.close_current_popup();
        }
        self.shown.clone_from(name);
        self.remember = false;
        self.files = None;
        if let Some(new) = name {
            ui.open_popup(new);
        }
    }

    fn draw_contents(
        &mut self,
        ui: &Ui,
        front: &Front,
        (drafts, out): (&mut TextDrafts, &mut Vec<DeclarativeGuiEvent>),
    ) {
        let panel = match front {
            Front::Dialog(spec) => spec.id.as_str(),
            _ => "",
        };
        let width = ui.content_region_avail()[0];
        let mut pen = PanelPen {
            ui,
            panel,
            width,
            drafts,
            out,
        };
        self.dispatch_front(&mut pen, front);
    }

    fn dispatch_front(&mut self, pen: &mut PanelPen, front: &Front) {
        match front {
            Front::Prompt(spec) => prompts::draw(pen, spec, &mut self.remember),
            Front::Dialog(spec) => dialogs::draw_modal_body(pen, spec),
            Front::Files(spec) => {
                self.files
                    .get_or_insert_with(|| FileChoice::new(spec))
                    .draw(pen, spec);
            }
        }
    }
}

fn place_modal_window(ui: &Ui, size: [f32; 2]) {
    let middle = ui.io().display_size.map(|side| side / 2.);
    crate::widget_abi::window_position_with_pivot(ui, middle, [0.5; 2], Condition::Always);
    crate::widget_abi::window_size(ui, size, Condition::Always);
}
