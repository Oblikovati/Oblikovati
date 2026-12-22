// SPDX-License-Identifier: GPL-2.0-only
//! Interactive projected-view placement and alignment state machine on the drawing sheet.
use crate::{
    GuiCommandState, GuiDrawingViewAlignmentMode, GuiDrawingViewAlignmentRequest,
    GuiProjectedViewRequest, GuiProjectedViewsCreateRequest, GuiShellAction,
};
use imgui::{Key, Ui};
use oblikovati_api::types::DOCUMENT_DRAWING;

const PLACEMENT_MENU_POPUP: &str = "##projected-view-placement-menu";

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum ProjectedStage {
    #[default]
    Idle,
    SelectParent {
        drawing: u64,
    },
    PickLocation {
        drawing: u64,
        parent_view: String,
        parent_center: [f64; 2],
        staged: Vec<GuiProjectedViewRequest>,
    },
    AlignSelectBase {
        drawing: u64,
        view_name: String,
        mode: GuiDrawingViewAlignmentMode,
    },
}

#[derive(Default)]
pub(super) struct ProjectedViewTool {
    pub(super) stage: ProjectedStage,
    previewed: bool,
    open_placement_menu: bool,
}

impl ProjectedViewTool {
    pub(super) fn is_active(&self) -> bool {
        !matches!(self.stage, ProjectedStage::Idle)
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.open_placement_menu
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match &self.stage {
            ProjectedStage::Idle => None,
            ProjectedStage::SelectParent { .. } => Some("Select a base view"),
            ProjectedStage::PickLocation { staged, .. } => {
                if staged.is_empty() {
                    Some("Select view location")
                } else {
                    Some("Select another view location or right-click and choose Create")
                }
            }
            ProjectedStage::AlignSelectBase { .. } => Some("Select base view"),
        }
    }

    pub(super) fn sync_before_docking(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let active_drawing = match &self.stage {
            ProjectedStage::Idle => return,
            ProjectedStage::SelectParent { drawing }
            | ProjectedStage::PickLocation { drawing, .. }
            | ProjectedStage::AlignSelectBase { drawing, .. } => *drawing,
        };
        if state.document != Some(active_drawing) || state.document_type != Some(DOCUMENT_DRAWING) {
            self.cancel(actions);
        }
    }

    pub(super) fn start_from_ribbon(
        &mut self,
        state: &GuiCommandState,
        selected_view: Option<&str>,
    ) {
        let Some(drawing) = state.document else {
            return;
        };
        if let Some(name) = selected_view
            && let Some(center) = find_view_center(state, drawing, name)
        {
            self.stage = ProjectedStage::PickLocation {
                drawing,
                parent_view: name.to_owned(),
                parent_center: center,
                staged: Vec::new(),
            };
            return;
        }
        self.stage = ProjectedStage::SelectParent { drawing };
    }

    pub(super) fn start_with_parent(&mut self, state: &GuiCommandState, parent_view: &str) {
        let Some(drawing) = state.document else {
            return;
        };
        let Some(center) = find_view_center(state, drawing, parent_view) else {
            return;
        };
        self.stage = ProjectedStage::PickLocation {
            drawing,
            parent_view: parent_view.to_owned(),
            parent_center: center,
            staged: Vec::new(),
        };
    }

    pub(super) fn start_alignment(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        mode: GuiDrawingViewAlignmentMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(drawing) = state.document else {
            return;
        };
        if mode == GuiDrawingViewAlignmentMode::Break {
            self.cancel(actions);
            let action = GuiShellAction::SetDrawingViewAlignment(GuiDrawingViewAlignmentRequest {
                drawing,
                view_name: view_name.to_owned(),
                mode,
                base_view: None,
            });
            if action.dispatchable(state) {
                actions.push(action);
            }
            return;
        }
        self.cancel(actions);
        self.stage = ProjectedStage::AlignSelectBase {
            drawing,
            view_name: view_name.to_owned(),
            mode,
        };
    }

    pub(super) fn stage_location(
        &mut self,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ProjectedStage::PickLocation {
            drawing,
            parent_view,
            parent_center,
            staged,
        } = &mut self.stage
        else {
            return;
        };
        let (direction, center) = aligned_projection_target(*parent_center, sheet_mm);
        staged.push(GuiProjectedViewRequest {
            direction: direction.into(),
            center,
        });
        let req = GuiProjectedViewsCreateRequest {
            drawing: *drawing,
            parent_view: parent_view.clone(),
            staged: staged.clone(),
        };
        let action = GuiShellAction::PreviewDrawingProjectedViews(Some(Box::new(req)));
        if action.dispatchable(state) {
            actions.push(action);
            self.previewed = true;
        }
    }

    pub(super) fn complete_align_base(
        &mut self,
        base_view: &str,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ProjectedStage::AlignSelectBase {
            drawing,
            view_name,
            mode,
        } = std::mem::take(&mut self.stage)
        else {
            return;
        };
        let action = GuiShellAction::SetDrawingViewAlignment(GuiDrawingViewAlignmentRequest {
            drawing,
            view_name,
            mode,
            base_view: Some(base_view.to_owned()),
        });
        if action.dispatchable(state) {
            actions.push(action);
        }
    }

    pub(super) fn request_placement_menu(&mut self) {
        if matches!(&self.stage, ProjectedStage::PickLocation { staged, .. } if !staged.is_empty())
        {
            self.open_placement_menu = true;
        }
    }

    pub(super) fn confirm_create(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ProjectedStage::PickLocation {
            drawing,
            parent_view,
            staged,
            ..
        } = std::mem::take(&mut self.stage)
        else {
            return;
        };
        self.previewed = false;
        if staged.is_empty() {
            return;
        }
        let action =
            GuiShellAction::CreateDrawingProjectedViews(Box::new(GuiProjectedViewsCreateRequest {
                drawing,
                parent_view,
                staged,
            }));
        if action.dispatchable(state) {
            actions.push(action);
        }
    }

    pub(super) fn cancel(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.stage = ProjectedStage::Idle;
        self.open_placement_menu = false;
        if self.previewed {
            actions.push(GuiShellAction::PreviewDrawingProjectedViews(None));
            self.previewed = false;
        }
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.is_active() && ui.is_key_pressed_no_repeat(Key::Escape) {
            self.cancel(actions);
            return;
        }
        if std::mem::take(&mut self.open_placement_menu) {
            ui.open_popup(PLACEMENT_MENU_POPUP);
        }
        let Some(_popup) = ui.begin_popup(PLACEMENT_MENU_POPUP) else {
            return;
        };
        ui.text_disabled("Projected View");
        if crate::accessibility::button(ui, "Create", [100., 0.], true) {
            self.confirm_create(state, actions);
            ui.close_current_popup();
        }
        if crate::accessibility::button(ui, "Cancel", [100., 0.], true) {
            self.cancel(actions);
            ui.close_current_popup();
        }
    }
}

fn find_view_center(state: &GuiCommandState, drawing_id: u64, name: &str) -> Option<[f64; 2]> {
    let drawing = state.drawing_documents.get(&drawing_id)?;
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet.views.iter().find(|v| v.name == name)?;
    Some([view.center_x_mm, view.center_y_mm])
}

fn aligned_projection_target(parent: [f64; 2], click: [f64; 2]) -> (&'static str, [f64; 2]) {
    let dx = click[0] - parent[0];
    let dy = click[1] - parent[1];
    let ax = dx.abs();
    let ay = dy.abs();
    if ax.min(ay) > 0.45 * ax.max(ay) && ax.max(ay) > 1. {
        return ("iso", click);
    }
    if ay >= ax {
        let dir = if dy < 0. { "below" } else { "above" };
        (dir, [parent[0], click[1]])
    } else {
        let dir = if dx < 0. { "left" } else { "right" };
        (dir, [click[0], parent[1]])
    }
}
