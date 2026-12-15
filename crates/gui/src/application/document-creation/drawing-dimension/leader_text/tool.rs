// SPDX-License-Identifier: GPL-2.0-only
//! Interactive Drawing Leader Text state machine, dialogs, and lifecycle integration.
use super::arrowhead_palette::LeaderChangeArrowheadPalette;
use super::format_text_dialog::{LeaderFormatOutcome, LeaderFormatTextDialog};
use super::unit_attributes_dialog::LeaderUnitAttributesDialog;
use crate::declarative::view_models::drawing::GuiDrawingLeaderTextDefinition as DrawingLeaderTextDefinition;
use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const PLACEMENT_LEADER_MENU: &str = "##drawing-leader-placement-menu";
pub(crate) const PLACED_LEADER_MENU: &str = "##drawing-leader-placed-menu";

const PROMPT_SELECT_LOCATION: &str = "Select a location";
const PROMPT_NEXT_POINT: &str = "Select next leader point or right-click Continue";
const PROMPT_ADD_VERTEX: &str = "Select a location for the new vertex or leader";

/// Interactive stage of the Annotate > Text > Leader Text workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum LeaderTextStage {
    #[default]
    Idle,
    SelectLocation,
    PickingPoints {
        view_name: Option<String>,
        edge_points_mm: Vec<[f64; 2]>,
        points_mm: Vec<[f64; 2]>,
    },
    EditingNew {
        view_name: Option<String>,
        points_mm: Vec<[f64; 2]>,
    },
    EditingExisting {
        original: DrawingLeaderTextDefinition,
    },
    AddVertex {
        leader_name: String,
    },
}

/// Owns all interactive state, dialogs, and menus for Drawing Leader Text.
#[derive(Default)]
pub(crate) struct LeaderTextTool {
    pub(crate) stage: LeaderTextStage,
    pub(crate) document: Option<u64>,
    pub(crate) selected_leader: Option<String>,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pub(crate) format_text: LeaderFormatTextDialog,
    pub(crate) arrowhead_palette: LeaderChangeArrowheadPalette,
    pub(crate) unit_attributes_dialog: LeaderUnitAttributesDialog,
    pub(super) pending_placement_menu: bool,
    pub(super) pending_placed_menu: Option<String>,
    pub(super) redraw_frames: u8,
}

impl LeaderTextTool {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.format_text.register_dockable(registry)?;
        self.arrowhead_palette.register_dockable(registry)?;
        self.unit_attributes_dialog.register_dockable(registry)
    }

    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, LeaderTextStage::Idle)
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active()
            || self.format_text.is_open()
            || self.arrowhead_palette.open
            || self.unit_attributes_dialog.is_open()
            || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        match self.stage {
            LeaderTextStage::Idle | LeaderTextStage::EditingExisting { .. } => None,
            LeaderTextStage::SelectLocation => Some(PROMPT_SELECT_LOCATION),
            LeaderTextStage::PickingPoints { .. } | LeaderTextStage::EditingNew { .. } => {
                Some(PROMPT_NEXT_POINT)
            }
            LeaderTextStage::AddVertex { .. } => Some(PROMPT_ADD_VERTEX),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.selected_leader = None;
        self.hover_sheet_mm = None;
        self.stage = LeaderTextStage::SelectLocation;
        self.redraw_frames = 3;
    }

    pub(crate) fn cancel(&mut self) {
        self.stage = LeaderTextStage::Idle;
        self.hover_sheet_mm = None;
        self.format_text.close();
        self.arrowhead_palette.close();
        self.unit_attributes_dialog.close();
        self.pending_placement_menu = false;
        self.pending_placed_menu = None;
        self.redraw_frames = 2;
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if (self.is_active() || self.selected_leader.is_some()) && self.document != state.document {
            self.cancel();
            self.selected_leader = None;
            self.document = None;
        }
        self.format_text.sync_before_docking(state);
        self.arrowhead_palette.sync_before_docking(state);
        self.unit_attributes_dialog.sync_before_docking(state);
    }

    pub(crate) fn begin_format_text_for_new(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        if let LeaderTextStage::PickingPoints {
            view_name,
            points_mm,
            ..
        } = self.stage.clone()
            && points_mm.len() >= 2
        {
            self.stage = LeaderTextStage::EditingNew {
                view_name,
                points_mm,
            };
            self.format_text.open_with(doc_id, "");
            self.redraw_frames = 3;
        }
    }

    pub(crate) fn open_edit_existing(&mut self, doc_id: u64, leader: DrawingLeaderTextDefinition) {
        self.document = Some(doc_id);
        self.selected_leader = Some(leader.name.clone());
        let initial = leader.text.clone();
        self.stage = LeaderTextStage::EditingExisting { original: leader };
        self.format_text.open_with(doc_id, &initial);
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
        if matches!(
            self.stage,
            LeaderTextStage::SelectLocation
                | LeaderTextStage::PickingPoints { .. }
                | LeaderTextStage::AddVertex { .. }
        ) && ui.is_key_pressed(imgui::Key::Escape)
        {
            self.cancel();
        }
        self.draw_menus(ui, state, actions);
        if let Some(outcome) = self.format_text.draw(ui) {
            self.handle_format_outcome(outcome, state, actions);
        }
        self.arrowhead_palette.draw(ui, actions);
        self.unit_attributes_dialog.draw(ui, actions);
    }

    fn handle_format_outcome(
        &mut self,
        outcome: LeaderFormatOutcome,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match self.stage.clone() {
            LeaderTextStage::EditingNew {
                view_name,
                points_mm,
            } => {
                if let LeaderFormatOutcome::Accepted(text) = outcome
                    && let Some(doc_id) = state.document
                    && !text.trim().is_empty()
                {
                    let name = state
                        .drawing_documents
                        .get(&doc_id)
                        .map(|d| d.next_leader_text_name(d.active_sheet()))
                        .unwrap_or_else(|| "LEADER:1".into());
                    let def = DrawingLeaderTextDefinition::new(name, view_name, points_mm, text);
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::CreateLeaderText {
                            drawing: doc_id,
                            leader_text: Box::new(def),
                        },
                    ));
                }
                // Remain active and ready to place another leader until Escape is pressed.
                self.stage = LeaderTextStage::SelectLocation;
                self.hover_sheet_mm = None;
                self.redraw_frames = 3;
            }
            LeaderTextStage::EditingExisting { mut original } => {
                if let LeaderFormatOutcome::Accepted(text) = outcome
                    && let Some(doc_id) = state.document
                    && !text.trim().is_empty()
                {
                    original.text = text;
                    actions.push(GuiShellAction::DrawingDimension(
                        GuiDrawingDimensionAction::UpdateLeaderText {
                            drawing: doc_id,
                            leader_text: Box::new(original),
                        },
                    ));
                }
                self.stage = LeaderTextStage::Idle;
                self.redraw_frames = 3;
            }
            _ => {}
        }
    }
}
