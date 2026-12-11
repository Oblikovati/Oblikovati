// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Drawing Text Note state machine, Format Text lifecycle, and context menu triggers.
use super::format_text_dialog::{
    TextNoteFormatDraft, TextNoteFormatOutcome, TextNoteFormatTextDialog,
};
use crate::declarative::view_models::drawing::GuiDrawingTextNoteDefinition as DrawingTextNoteDefinition;
use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const PLACED_TEXT_NOTE_MENU: &str = "##drawing-text-note-placed-menu";
const PROMPT_LOCATION_OR_CORNERS: &str = "Specify a location or two corners";

/// Interactive stage of the Annotate > Text workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum TextNoteStage {
    #[default]
    Idle,
    SelectLocation,
    EditingNew {
        position_mm: [f64; 2],
    },
    EditingExisting {
        original: Box<DrawingTextNoteDefinition>,
    },
}

/// Owns interactive state, Format Text editor, and context menu triggers for Drawing Text Notes.
#[derive(Default)]
pub(crate) struct TextNoteTool {
    pub(crate) stage: TextNoteStage,
    pub(crate) document: Option<u64>,
    pub(crate) selected_note: Option<String>,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pub(crate) format_text: TextNoteFormatTextDialog,
    pub(super) pending_placed_menu: Option<String>,
    pub(super) redraw_frames: u8,
}

impl TextNoteTool {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.format_text.register_dockable(registry)
    }

    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, TextNoteStage::Idle)
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active() || self.format_text.is_open() || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            TextNoteStage::Idle | TextNoteStage::EditingExisting { .. } => None,
            TextNoteStage::SelectLocation | TextNoteStage::EditingNew { .. } => {
                Some(PROMPT_LOCATION_OR_CORNERS)
            }
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.selected_note = None;
        self.hover_sheet_mm = None;
        self.stage = TextNoteStage::SelectLocation;
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel(&mut self) {
        self.stage = TextNoteStage::Idle;
        self.hover_sheet_mm = None;
        self.format_text.close();
        self.pending_placed_menu = None;
        self.redraw_frames = 2;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if (self.is_active() || self.selected_note.is_some()) && self.document != state.document {
            self.cancel();
            self.selected_note = None;
            self.document = None;
        }
        self.format_text.sync_before_docking(state);
    }

    pub(crate) fn open_new_at(&mut self, doc_id: u64, position_mm: [f64; 2]) {
        self.document = Some(doc_id);
        self.stage = TextNoteStage::EditingNew { position_mm };
        self.format_text.open_new(doc_id);
        self.redraw_frames = 3;
    }

    pub(crate) fn open_edit_existing(&mut self, doc_id: u64, note: DrawingTextNoteDefinition) {
        self.document = Some(doc_id);
        self.selected_note = Some(note.name.clone());
        self.format_text.open_existing(doc_id, &note);
        self.stage = TextNoteStage::EditingExisting {
            original: Box::new(note),
        };
        self.redraw_frames = 3;
    }

    pub(crate) fn draw_dialogs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.redraw_frames > 0 {
            self.redraw_frames -= 1;
        }
        if matches!(self.stage, TextNoteStage::SelectLocation)
            && ui.is_key_pressed(imgui::Key::Escape)
        {
            self.cancel();
        }
        self.draw_menus(ui, state, actions);
        let projection = state
            .document
            .and_then(|id| state.drawing_projections.get(&id));
        if let Some(outcome) = self.format_text.draw(ui, state, projection) {
            self.handle_format_outcome(outcome, state, actions);
        }
    }

    fn handle_format_outcome(
        &mut self,
        outcome: TextNoteFormatOutcome,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage.clone() {
            TextNoteStage::EditingNew { position_mm } => {
                if let TextNoteFormatOutcome::Accepted(draft) = outcome
                    && let Some(doc_id) = state.document
                    && !draft.text.trim().is_empty()
                {
                    let name = state
                        .drawing_documents
                        .get(&doc_id)
                        .map(|d| d.next_text_note_name(d.active_sheet()))
                        .unwrap_or_else(|| "TEXT:1".into());
                    let mut def =
                        DrawingTextNoteDefinition::new(name, position_mm, draft.text.clone());
                    apply_draft(&mut def, draft);
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::CreateTextNote {
                            drawing: doc_id,
                            text_note: Box::new(def),
                        },
                    ));
                }
                // Text remains active for another placement until Escape is pressed.
                self.stage = TextNoteStage::SelectLocation;
                self.hover_sheet_mm = None;
                self.redraw_frames = 3;
            }
            TextNoteStage::EditingExisting { mut original } => {
                if let TextNoteFormatOutcome::Accepted(draft) = outcome
                    && let Some(doc_id) = state.document
                    && !draft.text.trim().is_empty()
                {
                    original.text = draft.text.clone();
                    apply_draft(&mut original, draft);
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::UpdateTextNote {
                            drawing: doc_id,
                            text_note: original,
                        },
                    ));
                }
                self.stage = TextNoteStage::Idle;
                self.redraw_frames = 3;
            }
            _ => {}
        }
    }
}

fn apply_draft(note: &mut DrawingTextNoteDefinition, draft: TextNoteFormatDraft) {
    note.runs = draft.runs;
    note.font_name = draft.font_name;
    note.text_height_label = draft.text_height_label;
    note.style_name = draft.style_name;
    note.alignment = draft.alignment;
}
