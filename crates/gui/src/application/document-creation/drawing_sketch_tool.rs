// SPDX-License-Identifier: GPL-2.0-only
//! Dockable drawing view-sketch authoring environment for sketch-driven Crop and view profiles.
use crate::declarative::view_models::drawing::{
    GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition,
    GuiDrawingViewSketchEntity as DrawingViewSketchEntity,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiCommandState, GuiDrawingCropAction, GuiDrawingViewSketchSaveRequest, GuiShellAction,
};
use imgui::Ui;

const WINDOW_TITLE: &str = "Drawing Sketch";
const WINDOW_WIDTH: f32 = 240.0;
const WINDOW_HEIGHT: f32 = 175.0;

/// Active 2D drawing tool inside a drawing view sketch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum DrawingSketchDrawMode {
    #[default]
    Select,
    Line,
    Circle,
}

/// Interactive stage of the drawing view-sketch environment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum DrawingSketchStage {
    #[default]
    Idle,
    SelectView,
    Editing {
        view_name: String,
        sketch_name: Option<String>,
        entities: Vec<DrawingViewSketchEntity>,
        mode: DrawingSketchDrawMode,
        anchor_mm: Option<[f64; 2]>,
    },
}

/// Outcome reported when a drawing view-sketch session ends.
pub(super) enum DrawingSketchOutcome {
    Finished {
        view_name: String,
        sketch_name: Option<String>,
        entities: Vec<DrawingViewSketchEntity>,
    },
    Cancelled,
}

/// Sheet-space preview data for rendering the active view sketch on the drawing sheet.
pub(super) struct DrawingSketchOverlay<'a> {
    pub view_center_mm: [f64; 2],
    pub entities: &'a [DrawingViewSketchEntity],
    pub mode: DrawingSketchDrawMode,
    pub anchor_mm: Option<[f64; 2]>,
    pub hover_mm: Option<[f64; 2]>,
}

/// Owns the dockable drawing view-sketch tool state.
#[derive(Default)]
pub(crate) struct DrawingSketchTool {
    dock_state: DockableState,
    pub(super) stage: DrawingSketchStage,
    hover_mm: Option<[f64; 2]>,
    document: Option<u64>,
}

impl DockableWindow for DrawingSketchTool {}

impl DrawingSketchTool {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock_state)
    }

    pub(super) fn is_active(&self) -> bool {
        !matches!(self.stage, DrawingSketchStage::Idle)
    }

    pub(super) fn needs_frame(&self) -> bool {
        self.is_active()
    }

    pub(crate) fn cancel(&mut self) {
        self.stage = DrawingSketchStage::Idle;
        self.hover_mm = None;
        self.document = None;
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.is_active() && self.document != state.document {
            self.cancel();
        }
        self.dock_state
            .set_open(matches!(self.stage, DrawingSketchStage::Editing { .. }));
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        match &self.stage {
            DrawingSketchStage::Idle => None,
            DrawingSketchStage::SelectView => Some("Select a view to start a sketch"),
            DrawingSketchStage::Editing {
                mode, anchor_mm, ..
            } => Some(match (mode, anchor_mm) {
                (DrawingSketchDrawMode::Line, None) => "Click line start point in view sketch",
                (DrawingSketchDrawMode::Line, Some(_)) => "Click line end point in view sketch",
                (DrawingSketchDrawMode::Circle, None) => "Click circle center in view sketch",
                (DrawingSketchDrawMode::Circle, Some(_)) => "Click circle edge in view sketch",
                (DrawingSketchDrawMode::Select, _) => {
                    "Sketch active: draw geometry or Finish Sketch"
                }
            }),
        }
    }

    /// Start a new view-owned sketch. Uses `selected_view` if provided, otherwise asks to pick one.
    pub(super) fn start(&mut self, state: &GuiCommandState, selected_view: Option<&str>) {
        let Some(doc_id) = state.document else {
            return;
        };
        self.document = Some(doc_id);
        self.hover_mm = None;
        if let Some(view_name) = selected_view
            && find_view(state, view_name).is_some()
        {
            self.stage = DrawingSketchStage::Editing {
                view_name: view_name.to_owned(),
                sketch_name: None,
                entities: Vec::new(),
                mode: DrawingSketchDrawMode::Select,
                anchor_mm: None,
            };
        } else {
            self.stage = DrawingSketchStage::SelectView;
        }
    }

    /// Reopen an existing view-owned sketch for editing.
    pub(crate) fn open_edit(
        &mut self,
        state: &GuiCommandState,
        view_name: &str,
        sketch_name: &str,
    ) {
        let Some(doc_id) = state.document else {
            return;
        };
        let Some(sketch) = find_view(state, view_name)
            .and_then(|v| v.sketches.iter().find(|s| s.name == sketch_name))
        else {
            return;
        };
        self.document = Some(doc_id);
        self.hover_mm = None;
        self.stage = DrawingSketchStage::Editing {
            view_name: view_name.to_owned(),
            sketch_name: Some(sketch.name.clone()),
            entities: sketch.entities.clone(),
            mode: DrawingSketchDrawMode::Select,
            anchor_mm: None,
        };
    }

    pub(super) fn select_view(&mut self, view_name: &str) {
        if matches!(self.stage, DrawingSketchStage::SelectView) {
            self.stage = DrawingSketchStage::Editing {
                view_name: view_name.to_owned(),
                sketch_name: None,
                entities: Vec::new(),
                mode: DrawingSketchDrawMode::Select,
                anchor_mm: None,
            };
        }
    }

    pub(super) fn update_hover(&mut self, sheet_mm: [f64; 2]) {
        if matches!(self.stage, DrawingSketchStage::Editing { .. }) {
            self.hover_mm = Some(sheet_mm);
        }
    }

    pub(super) fn handle_sheet_click(&mut self, sheet_mm: [f64; 2], state: &GuiCommandState) {
        let DrawingSketchStage::Editing {
            view_name,
            entities,
            mode,
            anchor_mm,
            ..
        } = &mut self.stage
        else {
            return;
        };
        let Some(view) = find_view(state, view_name) else {
            return;
        };
        let rel = [
            sheet_mm[0] - view.center_x_mm,
            sheet_mm[1] - view.center_y_mm,
        ];
        match *mode {
            DrawingSketchDrawMode::Select => {}
            DrawingSketchDrawMode::Line => {
                if let Some(start_mm) = anchor_mm.take() {
                    if (rel[0] - start_mm[0]).hypot(rel[1] - start_mm[1]) >= 0.5 {
                        entities.push(DrawingViewSketchEntity::Line {
                            start_mm,
                            end_mm: rel,
                        });
                    }
                } else {
                    *anchor_mm = Some(rel);
                }
            }
            DrawingSketchDrawMode::Circle => {
                if let Some(center_mm) = anchor_mm.take() {
                    let radius_mm = (rel[0] - center_mm[0]).hypot(rel[1] - center_mm[1]);
                    if radius_mm >= 0.5 {
                        entities.push(DrawingViewSketchEntity::Circle {
                            center_mm,
                            radius_mm,
                        });
                    }
                } else {
                    *anchor_mm = Some(rel);
                }
            }
        }
    }

    pub(super) fn overlay<'a>(
        &'a self,
        views: &[DrawingBaseViewDefinition],
    ) -> Option<DrawingSketchOverlay<'a>> {
        let DrawingSketchStage::Editing {
            view_name,
            entities,
            mode,
            anchor_mm,
            ..
        } = &self.stage
        else {
            return None;
        };
        let view = views.iter().find(|v| v.name == *view_name)?;
        let hover_rel = self
            .hover_mm
            .map(|p| [p[0] - view.center_x_mm, p[1] - view.center_y_mm]);
        Some(DrawingSketchOverlay {
            view_center_mm: [view.center_x_mm, view.center_y_mm],
            entities,
            mode: *mode,
            anchor_mm: *anchor_mm,
            hover_mm: hover_rel,
        })
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<DrawingSketchOutcome> {
        let DrawingSketchStage::Editing {
            view_name,
            sketch_name,
            entities,
            mode,
            anchor_mm,
        } = &mut self.stage
        else {
            return None;
        };
        let mut finish_requested = false;
        let mut cancel_requested = false;
        let mut opened = true;
        crate::widget_abi::window_size(
            ui,
            [WINDOW_WIDTH, WINDOW_HEIGHT],
            imgui::Condition::FirstUseEver,
        );
        Self::dockable_window(ui, WINDOW_TITLE, &mut opened).build(|| {
            crate::accessibility::record_dialog(ui, WINDOW_TITLE);
            let label = sketch_name.as_deref().unwrap_or("New Sketch");
            ui.text(format!("{label} ({view_name})"));
            ui.separator();
            if crate::accessibility::button(ui, "Line", [96., 0.], true) {
                *mode = DrawingSketchDrawMode::Line;
                *anchor_mm = None;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Circle", [96., 0.], true) {
                *mode = DrawingSketchDrawMode::Circle;
                *anchor_mm = None;
            }
            ui.spacing();
            let circles = entities
                .iter()
                .filter(|e| matches!(e, DrawingViewSketchEntity::Circle { .. }))
                .count();
            let lines = entities
                .iter()
                .filter(|e| matches!(e, DrawingViewSketchEntity::Line { .. }))
                .count();
            if circles > 0 {
                ui.text_disabled(format!("Circular boundary ({circles} circle)"));
            } else if lines > 0 {
                ui.text_disabled(format!("Open geometry ({lines} line)"));
            } else {
                ui.text_disabled("Empty view sketch");
            }
            ui.separator();
            if crate::accessibility::button(ui, "Finish Sketch", [112., 0.], true) {
                finish_requested = true;
            }
            ui.same_line();
            if crate::accessibility::button(ui, "Cancel", [80., 0.], true) {
                cancel_requested = true;
            }
        });
        if !opened || cancel_requested {
            self.cancel();
            return Some(DrawingSketchOutcome::Cancelled);
        }
        if finish_requested {
            let outcome = DrawingSketchOutcome::Finished {
                view_name: view_name.clone(),
                sketch_name: sketch_name.clone(),
                entities: entities.clone(),
            };
            if let Some(doc_id) = state.document {
                actions.push(GuiShellAction::DrawingCrop(
                    GuiDrawingCropAction::SaveSketch(GuiDrawingViewSketchSaveRequest {
                        drawing: doc_id,
                        view_name: view_name.clone(),
                        sketch_name: sketch_name.clone(),
                        entities: entities.clone(),
                    }),
                ));
            }
            self.cancel();
            return Some(outcome);
        }
        None
    }
}

fn find_view<'a>(
    state: &'a GuiCommandState,
    view_name: &str,
) -> Option<&'a DrawingBaseViewDefinition> {
    let doc_id = state.document?;
    let drawing = state.drawing_documents.get(&doc_id)?;
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
}
