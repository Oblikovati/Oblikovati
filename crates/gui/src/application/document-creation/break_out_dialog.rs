// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Break Out dialog for creating and editing drawing view Break Out operations.
use super::drawing_break_out_overlay::{find_view, format_depth, is_single_part_view, parse_depth};
use crate::declarative::view_models::drawing::{
    DEFAULT_BREAK_OUT_DEPTH_MM, GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingBreakOutDepthMode as DrawingBreakOutDepthMode,
    GuiDrawingCropBoundary as DrawingCropBoundary,
    GuiDrawingViewSketchEntity as DrawingViewSketchEntity,
    GuiDrawingViewSketchSpec as DrawingViewSketchSpec, next_view_sketch_name,
};
use crate::dockable_lifecycle::DockableState;
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingBreakOutAction, GuiDrawingBreakOutCreateRequest,
    GuiDrawingBreakOutEditRequest, GuiShellAction,
};
use imgui::Ui;

const WINDOW_TITLE: &str = "Break Out";
const WINDOW_WIDTH: f32 = 310.0;
const WINDOW_HEIGHT: f32 = 310.0;

/// Interactive stage of the Place Views > Break Out workflow.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum BreakOutStage {
    #[default]
    Idle,
    SelectTarget,
    AwaitViewSketch {
        view_name: String,
    },
    Create {
        view_name: String,
        source_sketch: String,
        boundary: DrawingCropBoundary,
    },
    Edit {
        view_name: String,
        break_out_name: String,
        boundary: DrawingCropBoundary,
    },
}

/// Overlay data while the Break Out form is open.
pub(super) struct BreakOutPreviewOverlay<'a> {
    pub view_center_mm: [f64; 2],
    pub boundary: &'a DrawingCropBoundary,
    pub highlighted_part_view: Option<&'a str>,
}

/// Owns the dockable Break Out dialog and interactive workflow state.
pub(crate) struct BreakOutDialog {
    dock_state: DockableState,
    pub(super) stage: BreakOutStage,
    depth_mode: DrawingBreakOutDepthMode,
    depth_text: String,
    depth_point_mm: Option<[f64; 2]>,
    target_part: Option<String>,
    section_all_parts: bool,
    components_within_section_cut: bool,
    document: Option<u64>,
    redraw_frames: u8,
}

impl Default for BreakOutDialog {
    fn default() -> Self {
        Self {
            dock_state: DockableState::default(),
            stage: BreakOutStage::Idle,
            depth_mode: DrawingBreakOutDepthMode::FromPoint,
            depth_text: format_depth(DEFAULT_BREAK_OUT_DEPTH_MM),
            depth_point_mm: None,
            target_part: None,
            section_all_parts: false,
            components_within_section_cut: false,
            document: None,
            redraw_frames: 0,
        }
    }
}

impl crate::dockable_window::DockableWindow for BreakOutDialog {}
super::base_view_tabs::impl_drawing_stage_dialog!(BreakOutDialog, BreakOutStage, WINDOW_TITLE);

impl BreakOutDialog {
    pub(crate) fn cancel(&mut self) {
        if self.is_active() {
            self.redraw_frames = 2;
        }
        self.stage = BreakOutStage::Idle;
        self.depth_mode = DrawingBreakOutDepthMode::FromPoint;
        self.depth_text = format_depth(DEFAULT_BREAK_OUT_DEPTH_MM);
        self.depth_point_mm = None;
        self.target_part = None;
        self.section_all_parts = false;
        self.components_within_section_cut = false;
        self.document = None;
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match &self.stage {
            BreakOutStage::Idle | BreakOutStage::AwaitViewSketch { .. } => None,
            BreakOutStage::SelectTarget => Some("Select a view or view sketch"),
            BreakOutStage::Create { .. } | BreakOutStage::Edit { .. } => match self.depth_mode {
                DrawingBreakOutDepthMode::FromPoint if self.depth_point_mm.is_none() => {
                    Some("Select depth point")
                }
                DrawingBreakOutDepthMode::ThroughPart if self.target_part.is_none() => {
                    Some("Select a part to break through")
                }
                DrawingBreakOutDepthMode::ToSketch if self.depth_point_mm.is_none() => {
                    Some("Select a sketch for break out depth")
                }
                DrawingBreakOutDepthMode::ToHole if self.depth_point_mm.is_none() => {
                    Some("Select a hole for break out depth")
                }
                _ => None,
            },
        }
    }

    /// Start Break Out from Place Views. If a closed view-owned sketch is preselected,
    /// open the form immediately; otherwise prompt for a view or view sketch.
    pub(super) fn start(&mut self, state: &GuiCommandState, selected_sketch: Option<(&str, &str)>) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.reset_form_fields(doc_id);
        if let Some((view_name, sketch_name)) = selected_sketch
            && let Some(boundary) = find_view(state, view_name)
                .and_then(|v| v.sketches.iter().find(|s| s.name == sketch_name))
                .and_then(|s| s.closed_crop_boundary())
        {
            self.stage = BreakOutStage::Create {
                view_name: view_name.to_owned(),
                source_sketch: sketch_name.to_owned(),
                boundary,
            };
            return;
        }
        self.stage = BreakOutStage::SelectTarget;
    }

    /// Restart Break Out in view/sketch selection mode (used by Repeat Break Out).
    pub(crate) fn repeat(&mut self, state: &GuiCommandState) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.reset_form_fields(doc_id);
        self.stage = BreakOutStage::SelectTarget;
    }

    /// Reopen the Break Out form to edit an existing Break Out entry in place.
    pub(crate) fn open_edit(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        break_out_name: &str,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(spec) = find_view(state, view_name)
            .and_then(|v| v.break_outs.iter().find(|b| b.name == break_out_name))
        else {
            return;
        };
        self.document = Some(doc_id);
        self.depth_mode = spec.depth_mode;
        self.depth_text = format_depth(spec.depth_mm);
        self.depth_point_mm = spec.depth_point_mm;
        self.target_part = spec.target_part.clone();
        self.section_all_parts = spec.section_all_parts;
        self.components_within_section_cut = spec.components_within_section_cut;
        self.stage = BreakOutStage::Edit {
            view_name: view_name.to_owned(),
            break_out_name: spec.name.clone(),
            boundary: spec.boundary.clone(),
        };
    }

    /// Transition from view selection into awaiting a newly started view-owned sketch.
    pub(super) fn begin_view_sketch(&mut self, view_name: &str) {
        if matches!(self.stage, BreakOutStage::SelectTarget) {
            self.stage = BreakOutStage::AwaitViewSketch {
                view_name: view_name.to_owned(),
            };
        }
    }

    /// Receive a finished view-owned sketch while in `AwaitViewSketch` and open the form.
    pub(super) fn on_view_sketch_finished(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        sketch_name: Option<String>,
        entities: &[DrawingViewSketchEntity],
    ) {
        let BreakOutStage::AwaitViewSketch {
            view_name: awaiting,
        } = &self.stage
        else {
            return;
        };
        if awaiting != view_name {
            return;
        }
        let resolved_name = sketch_name.unwrap_or_else(|| {
            state
                .document
                .and_then(|id| state.drawing_documents.get(&id))
                .map(|doc| next_view_sketch_name(&doc.sheets()[doc.active_sheet()]))
                .unwrap_or_else(|| "Sketch1".into())
        });
        let probe = DrawingViewSketchSpec {
            name: resolved_name.clone(),
            entities: entities.to_vec(),
        };
        if let Some(boundary) = probe.closed_crop_boundary() {
            if let Some(doc_id) = state.document {
                self.reset_form_fields(doc_id);
            }
            self.stage = BreakOutStage::Create {
                view_name: view_name.to_owned(),
                source_sketch: resolved_name,
                boundary,
            };
        } else {
            self.cancel();
        }
    }

    /// Cancel `AwaitViewSketch` if the user closed the view-sketch environment without finishing.
    pub(super) fn on_view_sketch_cancelled(&mut self) {
        if matches!(self.stage, BreakOutStage::AwaitViewSketch { .. }) {
            self.cancel();
        }
    }

    /// Handle a sheet click while the Break Out form is open (selecting a part or depth point).
    pub(super) fn handle_sheet_pick(
        &mut self,
        hit_view: Option<&str>,
        sheet_mm: [f64; 2],
        state: &GuiCommandState,
    ) {
        if !self.is_form_open() {
            return;
        }
        match self.depth_mode {
            DrawingBreakOutDepthMode::ThroughPart => {
                if let Some(view_name) = hit_view {
                    self.target_part = Some(view_name.to_owned());
                }
            }
            DrawingBreakOutDepthMode::FromPoint
            | DrawingBreakOutDepthMode::ToSketch
            | DrawingBreakOutDepthMode::ToHole => {
                if let Some(view_name) = hit_view
                    && let Some(view) = find_view(state, view_name)
                {
                    self.depth_point_mm = Some([
                        sheet_mm[0] - view.center_x_mm,
                        sheet_mm[1] - view.center_y_mm,
                    ]);
                }
            }
        }
    }

    pub(super) fn preview_overlay<'a>(
        &'a self,
        views: &[DrawingBaseViewDefinition],
    ) -> Option<BreakOutPreviewOverlay<'a>> {
        let (view_name, boundary) = match &self.stage {
            BreakOutStage::Create {
                view_name,
                boundary,
                ..
            }
            | BreakOutStage::Edit {
                view_name,
                boundary,
                ..
            } => (view_name.as_str(), boundary),
            _ => return None,
        };
        let view = views.iter().find(|v| v.name == view_name)?;
        Some(BreakOutPreviewOverlay {
            view_center_mm: [view.center_x_mm, view.center_y_mm],
            boundary,
            highlighted_part_view: (self.depth_mode == DrawingBreakOutDepthMode::ThroughPart)
                .then_some(self.target_part.as_deref())
                .flatten(),
        })
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if matches!(self.stage, BreakOutStage::SelectTarget)
            && ui.is_key_pressed(imgui::Key::Escape)
        {
            self.cancel();
            return;
        }
        let Some(view_name) = self.active_form_view().map(str::to_owned) else {
            return;
        };
        let single_part = is_single_part_view(state, &view_name);
        let mut confirm_requested = false;
        let mut cancel_requested = false;
        let mut opened = true;
        crate::widget_abi::window_position(ui, [320.0, 180.0], imgui::Condition::FirstUseEver);
        crate::widget_abi::window_size(
            ui,
            [WINDOW_WIDTH, WINDOW_HEIGHT],
            imgui::Condition::FirstUseEver,
        );
        Self::dockable_window(ui, WINDOW_TITLE, &mut opened).build(|| {
            crate::accessibility::record_dialog(ui, WINDOW_TITLE);
            ui.text_disabled("Boundary");
            ui.text("Profile: 1 Profile");
            ui.separator();
            ui.text_disabled("Depth");
            ui.set_next_item_width(160.0);
            if let Some(_combo) = ui.begin_combo("##break-out-depth-mode", self.depth_mode.label())
            {
                for mode in DrawingBreakOutDepthMode::ALL {
                    let picked = ui
                        .selectable_config(mode.label())
                        .selected(self.depth_mode == mode)
                        .build();
                    crate::accessibility::record_list_item(ui, mode.label(), true);
                    if picked {
                        self.depth_mode = mode;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Depth Mode", true);
            let allows_depth = self.depth_mode.allows_depth_value();
            let depth_disabled = ui.begin_disabled(!allows_depth);
            ui.set_next_item_width(120.0);
            ui.input_text("Depth", &mut self.depth_text).build();
            crate::accessibility::record_input(ui, "Depth", allows_depth);
            drop(depth_disabled);
            ui.separator();
            ui.text_disabled("Display");
            let section_all_disabled = ui.begin_disabled(single_part);
            crate::accessibility::checkbox(
                ui,
                "Section All Parts",
                &mut self.section_all_parts,
                !single_part,
            );
            drop(section_all_disabled);
            crate::accessibility::checkbox(
                ui,
                "Components within the section cut",
                &mut self.components_within_section_cut,
                true,
            );
            ui.separator();
            let can_confirm = self.can_confirm();
            let ok_disabled = ui.begin_disabled(!can_confirm);
            if crate::accessibility::button(ui, "OK", [88.0, 0.0], can_confirm) {
                confirm_requested = true;
            }
            drop(ok_disabled);
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [88.0, 0.0], true) {
                cancel_requested = true;
            }
        });
        if !opened || cancel_requested {
            self.cancel();
            return;
        }
        if confirm_requested {
            self.emit_confirm(state, actions);
            self.cancel();
        }
    }

    fn reset_form_fields(&mut self, doc_id: u64) {
        self.document = Some(doc_id);
        self.depth_mode = DrawingBreakOutDepthMode::FromPoint;
        self.depth_text = format_depth(DEFAULT_BREAK_OUT_DEPTH_MM);
        self.depth_point_mm = None;
        self.target_part = None;
        self.section_all_parts = false;
        self.components_within_section_cut = false;
    }

    fn active_form_view(&self) -> Option<&str> {
        match &self.stage {
            BreakOutStage::Create { view_name, .. } | BreakOutStage::Edit { view_name, .. } => {
                Some(view_name.as_str())
            }
            _ => None,
        }
    }

    fn can_confirm(&self) -> bool {
        match self.depth_mode {
            DrawingBreakOutDepthMode::FromPoint => {
                self.depth_point_mm.is_some() && parse_depth(&self.depth_text).is_some()
            }
            DrawingBreakOutDepthMode::ThroughPart => self.target_part.is_some(),
            DrawingBreakOutDepthMode::ToSketch | DrawingBreakOutDepthMode::ToHole => {
                self.depth_point_mm.is_some()
            }
        }
    }

    fn emit_confirm(&self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(drawing) = state.document else {
            return;
        };
        let depth_mm = parse_depth(&self.depth_text).unwrap_or(DEFAULT_BREAK_OUT_DEPTH_MM);
        match &self.stage {
            BreakOutStage::Create {
                view_name,
                source_sketch,
                boundary,
            } => {
                actions.push(GuiShellAction::DrawingBreakOut(
                    GuiDrawingBreakOutAction::Create(GuiDrawingBreakOutCreateRequest {
                        drawing,
                        view_name: view_name.clone(),
                        boundary: boundary.clone(),
                        source_sketch: source_sketch.clone(),
                        depth_mode: self.depth_mode,
                        depth_mm,
                        depth_point_mm: self.depth_point_mm,
                        target_part: self.target_part.clone(),
                        section_all_parts: self.section_all_parts,
                        components_within_section_cut: self.components_within_section_cut,
                    }),
                ));
            }
            BreakOutStage::Edit {
                view_name,
                break_out_name,
                ..
            } => {
                actions.push(GuiShellAction::DrawingBreakOut(
                    GuiDrawingBreakOutAction::Edit(GuiDrawingBreakOutEditRequest {
                        drawing,
                        view_name: view_name.clone(),
                        break_out_name: break_out_name.clone(),
                        depth_mode: self.depth_mode,
                        depth_mm,
                        depth_point_mm: self.depth_point_mm,
                        target_part: self.target_part.clone(),
                        section_all_parts: self.section_all_parts,
                        components_within_section_cut: self.components_within_section_cut,
                    }),
                ));
            }
            _ => {}
        }
    }
}
