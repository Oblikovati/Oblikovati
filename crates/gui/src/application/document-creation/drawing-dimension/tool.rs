// SPDX-License-Identifier: GPL-2.0-only
//! Interactive General Dimension tool state machine, Change Arrowhead palette, and Move Dimension notice.
use super::baseline_tool::BaselineDimensionTool;
use super::edit_dialog::{EditDimensionDialog, EditDimensionOutcome, EditDimensionTab};
use super::format_text_dialog::DimensionFormatTextDialog;
use super::ordinate_tool::OrdinateDimensionTool;
pub(crate) use super::palettes::{ArrowheadEnd, ChangeArrowheadPalette, MoveDimensionNoticeDialog};
use super::pick::{
    DimensionTypeChoice, PickedDrawingEdge, PickedEdgeGeometry, StraightEdgeOrientation,
    build_dimension_from_edges,
};
use super::style_editor::DimensionStyleEditorDialog;
use crate::declarative::view_models::drawing::GuiDrawingDimensionDefinition as DrawingDimensionDefinition;
use crate::dockable_lifecycle::DockRegistry;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const ACTIVE_CONTEXT_MENU: &str = "##drawing-general-dim-context-menu";
pub(crate) const PLACED_CONTEXT_MENU: &str = "##drawing-placed-dim-context-menu";

const PROMPT_SELECT_GEOMETRY: &str = "Select model or sketch geometry";
const PROMPT_ADDITIONAL_OR_LOCATION: &str = "Select additional geometry or a dimension location";
const PROMPT_LINEAR_SUM_SPACING: &str = "Select a spacing dimension";
const PROMPT_ROTATED_LINEAR_GEOMETRY: &str = "Select linear geometry";
const PROMPT_MOVE_TARGET: &str = "Select a view, draft view or drawing-sheet sketch";

/// Interactive stage of the Annotate > General Dimension workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum GeneralDimensionStage {
    #[default]
    Idle,
    SelectGeometry,
    GeometrySelected,
    LinearSumSelectSpacing,
    RotatedSelectReference,
    RotatedReferenceSelected {
        reference: PickedDrawingEdge,
    },
    MoveSelectTarget {
        dimension_name: String,
        source_view: String,
    },
}

/// Owns the complete General Dimension interactive state, dialogs, and context menus.
pub(crate) struct GeneralDimensionTool {
    pub(crate) stage: GeneralDimensionStage,
    pub(crate) document: Option<u64>,
    pub(crate) selected_edges: Vec<PickedDrawingEdge>,
    pub(crate) selected_dimension: Option<String>,
    pub(crate) hovered_dimension: Option<String>,
    pub(crate) forced_type: Option<DimensionTypeChoice>,
    pub(crate) arrowheads_inside: bool,
    pub(crate) edit_when_created: bool,
    pub(crate) hover_sheet_mm: Option<[f64; 2]>,
    pub(crate) edit_dialog: EditDimensionDialog,
    pub(crate) format_text: DimensionFormatTextDialog,
    pub(crate) style_editor: DimensionStyleEditorDialog,
    pub(crate) arrowhead_palette: ChangeArrowheadPalette,
    pub(crate) move_notice: MoveDimensionNoticeDialog,
    pub(crate) baseline: BaselineDimensionTool,
    pub(crate) ordinate: OrdinateDimensionTool,
    pub(crate) leader_text: super::leader_text::LeaderTextTool,
    pub(crate) general_table: super::general_table::GeneralTableTool,
    pub(crate) text_note: super::text_note::TextNoteTool,
    pending_active_menu: bool,
    pending_placed_menu: Option<String>,
    redraw_frames: u8,
}

impl Default for GeneralDimensionTool {
    fn default() -> Self {
        Self {
            stage: GeneralDimensionStage::Idle,
            document: None,
            selected_edges: Vec::new(),
            selected_dimension: None,
            hovered_dimension: None,
            forced_type: None,
            arrowheads_inside: true,
            edit_when_created: true,
            hover_sheet_mm: None,
            edit_dialog: EditDimensionDialog::default(),
            format_text: DimensionFormatTextDialog::default(),
            style_editor: DimensionStyleEditorDialog::default(),
            arrowhead_palette: ChangeArrowheadPalette::default(),
            move_notice: MoveDimensionNoticeDialog::default(),
            baseline: BaselineDimensionTool::default(),
            ordinate: OrdinateDimensionTool::default(),
            leader_text: super::leader_text::LeaderTextTool::default(),
            general_table: super::general_table::GeneralTableTool::default(),
            text_note: super::text_note::TextNoteTool::default(),
            pending_active_menu: false,
            pending_placed_menu: None,
            redraw_frames: 0,
        }
    }
}

impl GeneralDimensionTool {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        self.edit_dialog.register_dockable(registry)?;
        self.format_text.register_dockable(registry)?;
        self.style_editor.register_dockable(registry)?;
        self.arrowhead_palette.register_dockable(registry)?;
        self.move_notice.register_dockable(registry)?;
        self.leader_text.register_dockable(registry)?;
        self.general_table.register_dockable(registry)?;
        self.text_note.register_dockable(registry)
    }

    pub(crate) fn is_active(&self) -> bool {
        !matches!(self.stage, GeneralDimensionStage::Idle)
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.is_active()
            || self.baseline.needs_frame()
            || self.ordinate.needs_frame()
            || self.leader_text.needs_frame()
            || self.general_table.needs_frame()
            || self.text_note.needs_frame()
            || self.edit_dialog.is_open()
            || self.format_text.is_open()
            || self.style_editor.is_open()
            || self.arrowhead_palette.open
            || self.move_notice.open
            || self.redraw_frames > 0
    }

    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        if let Some(prompt) = self
            .general_table
            .status_prompt()
            .or_else(|| self.text_note.status_prompt())
            .or_else(|| self.leader_text.status_prompt())
            .or_else(|| self.baseline.status_prompt())
            .or_else(|| self.ordinate.status_prompt())
        {
            return Some(prompt);
        }
        match &self.stage {
            GeneralDimensionStage::Idle => None,
            GeneralDimensionStage::SelectGeometry => Some(PROMPT_SELECT_GEOMETRY),
            GeneralDimensionStage::GeometrySelected
            | GeneralDimensionStage::RotatedReferenceSelected { .. } => {
                Some(PROMPT_ADDITIONAL_OR_LOCATION)
            }
            GeneralDimensionStage::LinearSumSelectSpacing => Some(PROMPT_LINEAR_SUM_SPACING),
            GeneralDimensionStage::RotatedSelectReference => Some(PROMPT_ROTATED_LINEAR_GEOMETRY),
            GeneralDimensionStage::MoveSelectTarget { .. } => Some(PROMPT_MOVE_TARGET),
        }
    }

    pub(crate) fn start(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.baseline.cancel();
        self.ordinate.cancel();
        self.document = Some(doc_id);
        self.stage = GeneralDimensionStage::SelectGeometry;
        self.selected_edges.clear();
        self.selected_dimension = None;
        self.forced_type = None;
        self.arrowheads_inside = true;
        self.redraw_frames = 3;
    }

    pub(crate) fn start_baseline(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.baseline.start(state);
    }

    pub(crate) fn start_baseline_set(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.baseline.start_set(state);
    }

    pub(crate) fn start_ordinate(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.ordinate.start(state);
    }

    pub(crate) fn start_ordinate_set(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.ordinate.start_set(state);
    }

    pub(crate) fn start_leader_text(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.leader_text.start(state);
    }

    pub(crate) fn start_general_table(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.general_table.start(state);
    }

    pub(crate) fn start_text_note(&mut self, state: &GuiCommandState) {
        self.cancel();
        self.selected_dimension = None;
        self.text_note.start(state);
    }

    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = GeneralDimensionStage::Idle;
        self.selected_edges.clear();
        self.forced_type = None;
        self.pending_active_menu = false;
        self.pending_placed_menu = None;
        self.baseline.cancel();
        self.ordinate.cancel();
        self.leader_text.cancel();
        self.general_table.cancel_placement();
        self.text_note.cancel();
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        self.redraw_frames = self.redraw_frames.saturating_sub(1);
        if self.document.is_some() && self.document != state.document {
            self.cancel();
            self.selected_dimension = None;
        }
        self.baseline.sync_before_docking(state);
        self.ordinate.sync_before_docking(state);
        self.leader_text.sync_before_docking(state);
        self.general_table.sync_before_docking(state);
        self.text_note.sync_before_docking(state);
        self.edit_dialog.sync_before_docking(state);
        self.format_text.sync_before_docking(state);
        self.style_editor.sync_before_docking(state);
        self.arrowhead_palette.sync_before_docking(state);
        self.move_notice.sync_before_docking();
    }

    pub(crate) fn preview_dimension(&self) -> Option<&DrawingDimensionDefinition> {
        self.edit_dialog
            .preview_dimension()
            .or_else(|| self.arrowhead_palette.preview_dimension())
    }

    pub(crate) fn request_active_menu(&mut self) {
        self.pending_active_menu = true;
        self.redraw_frames = 2;
    }

    pub(crate) fn request_placed_menu(&mut self, dim_name: String) {
        self.selected_dimension = Some(dim_name.clone());
        self.pending_placed_menu = Some(dim_name);
        self.redraw_frames = 2;
    }

    pub(crate) fn open_edit_dimension(
        &mut self,
        state: &GuiCommandState,
        dim_name: &str,
        override_tab: Option<EditDimensionTab>,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(dim) = find_dimension(state, dim_name) else {
            return;
        };
        self.selected_dimension = Some(dim_name.to_owned());
        self.edit_dialog.open_for(doc_id, dim, false, override_tab);
        self.redraw_frames = 2;
    }

    pub(crate) fn handle_edge_pick(&mut self, edge: PickedDrawingEdge) {
        match &self.stage {
            GeneralDimensionStage::SelectGeometry => {
                self.selected_edges = vec![edge];
                self.forced_type = None;
                self.stage = GeneralDimensionStage::GeometrySelected;
            }
            GeneralDimensionStage::GeometrySelected => {
                if self.selected_edges.len() == 1
                    && self.selected_edges[0].view_name == edge.view_name
                    && self.selected_edges[0].line_index != edge.line_index
                {
                    self.selected_edges.push(edge);
                }
            }
            GeneralDimensionStage::RotatedSelectReference => {
                if matches!(edge.geometry, PickedEdgeGeometry::Straight { .. }) {
                    self.selected_edges = vec![edge.clone()];
                    self.stage =
                        GeneralDimensionStage::RotatedReferenceSelected { reference: edge };
                }
            }
            GeneralDimensionStage::RotatedReferenceSelected { reference }
                if reference.view_name == edge.view_name
                    && reference.line_index != edge.line_index =>
            {
                let forced = match reference.geometry {
                    PickedEdgeGeometry::Straight {
                        orientation: StraightEdgeOrientation::Horizontal,
                        ..
                    } => Some(DimensionTypeChoice::Horizontal),
                    PickedEdgeGeometry::Straight {
                        orientation: StraightEdgeOrientation::Vertical,
                        ..
                    } => Some(DimensionTypeChoice::Vertical),
                    _ => Some(DimensionTypeChoice::Aligned),
                };
                self.selected_edges = vec![reference.clone(), edge];
                self.forced_type = forced;
                self.stage = GeneralDimensionStage::GeometrySelected;
            }
            _ => {}
        }
        self.redraw_frames = 2;
    }

    pub(crate) fn place_dimension_at(
        &mut self,
        state: &GuiCommandState,
        click_mm: [f64; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let active = drawing.active_sheet();
        let Some(first) = self.selected_edges.first() else {
            return;
        };
        let view_scale = drawing.sheets()[active]
            .views
            .iter()
            .find(|v| v.name == first.view_name)
            .map_or(1.0, |v| v.scale);
        let name = drawing.next_dimension_name(active);
        let Some(dim) = build_dimension_from_edges(
            name,
            &self.selected_edges,
            self.forced_type,
            click_mm,
            view_scale,
            self.arrowheads_inside,
        ) else {
            return;
        };
        if self.edit_when_created {
            self.edit_dialog.open_for(doc_id, dim, true, None);
        } else {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::Create {
                    drawing: doc_id,
                    dimension: Box::new(dim),
                },
            ));
            self.selected_edges.clear();
            self.forced_type = None;
            self.stage = GeneralDimensionStage::SelectGeometry;
        }
        self.redraw_frames = 3;
    }

    pub(crate) fn handle_move_target_view(
        &mut self,
        state: &GuiCommandState,
        target_view_name: &str,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let GeneralDimensionStage::MoveSelectTarget {
            dimension_name,
            source_view,
        } = self.stage.clone()
        else {
            return;
        };
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(drawing) = state.drawing_documents.get(&doc_id) else {
            return;
        };
        let views = &drawing.sheets()[drawing.active_sheet()].views;
        let src_model = views
            .iter()
            .find(|v| v.name == source_view)
            .and_then(|v| v.source_model.as_deref())
            .unwrap_or("");
        let dst_model = views
            .iter()
            .find(|v| v.name == target_view_name)
            .and_then(|v| v.source_model.as_deref())
            .unwrap_or("");
        self.stage = GeneralDimensionStage::Idle;
        if source_view != target_view_name && src_model != dst_model {
            self.move_notice.open = true;
            self.redraw_frames = 2;
            return;
        }
        if let Some(mut dim) = find_dimension(state, &dimension_name) {
            dim.view_name = target_view_name.to_owned();
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::Update {
                    drawing: doc_id,
                    dimension: Box::new(dim),
                },
            ));
        }
    }

    pub(crate) fn draw_dialogs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(outcome) =
            self.edit_dialog
                .draw(ui, state, &mut self.edit_when_created, actions)
        {
            match outcome {
                EditDimensionOutcome::Accepted | EditDimensionOutcome::Cancelled => {
                    if self.is_active() {
                        self.selected_edges.clear();
                        self.forced_type = None;
                        self.stage = GeneralDimensionStage::SelectGeometry;
                    }
                }
            }
            self.redraw_frames = 3;
        }
        if self.format_text.draw(ui, actions) {
            self.redraw_frames = 3;
        }
        self.style_editor.draw(ui, state, actions);
        self.arrowhead_palette.draw(ui, actions);
        self.move_notice.draw(ui);
        self.baseline.draw_context_menu(ui);
        self.ordinate
            .draw_context_menus(ui, state, &mut self.style_editor, actions);
        self.leader_text.draw_dialogs(ui, state, actions);
        self.general_table.draw_dialogs(ui, state, actions);
        self.text_note.draw_dialogs(ui, state, actions);
        super::menus::draw_context_menus(self, ui, state, actions);
    }

    pub(super) fn take_pending_active_menu(&mut self) -> bool {
        std::mem::take(&mut self.pending_active_menu)
    }

    pub(super) fn take_pending_placed_menu(&mut self) -> Option<String> {
        self.pending_placed_menu.take()
    }

    pub(super) fn mark_redraw(&mut self) {
        self.redraw_frames = 2;
    }
}

pub(crate) fn find_dimension(
    state: &GuiCommandState,
    name: &str,
) -> Option<DrawingDimensionDefinition> {
    let doc_id = state.document?;
    let drawing = state.drawing_documents.get(&doc_id)?;
    drawing
        .dimensions_on_sheet(drawing.active_sheet())
        .into_iter()
        .find(|d| d.name == name)
        .cloned()
}
