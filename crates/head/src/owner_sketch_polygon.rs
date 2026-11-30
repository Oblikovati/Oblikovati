// SPDX-License-Identifier: GPL-2.0-only
//! Owner state and interaction for the 2D Sketch Polygon command.
use crate::owner::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{GuiSketchPolygonAction, GuiSketchPolygonMode, GuiSketchPolygonStatus};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchPlacementRecipe, SketchPolygonSeed},
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportSketchPreview,
};

const MIN_SIDES: i64 = 3;
const MAX_SIDES: i64 = 120;
const RIBBON_MAX_Y: i32 = 140;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PolygonSideError {
    TooFew,
    TooMany,
    Invalid,
}

/// Session-scoped Polygon settings remembered across invocations.
pub(in crate::owner) struct SketchPolygonSession {
    pub mode: GuiSketchPolygonMode,
    pub sides_text: String,
    pub recent_sides: Vec<String>,
    pub autoproject: bool,
}

impl Default for SketchPolygonSession {
    fn default() -> Self {
        Self {
            mode: GuiSketchPolygonMode::Inscribed,
            sides_text: "6".into(),
            recent_sides: Vec::new(),
            autoproject: true,
        }
    }
}

impl SketchPolygonSession {
    fn parse_sides(&self) -> Result<usize, PolygonSideError> {
        let trimmed = self.sides_text.trim();
        let Ok(value) = trimmed.parse::<i64>() else {
            return Err(PolygonSideError::Invalid);
        };
        if value < MIN_SIDES {
            return Err(PolygonSideError::TooFew);
        }
        if value > MAX_SIDES {
            return Err(PolygonSideError::TooMany);
        }
        Ok(value as usize)
    }

    fn sides_invalid(&self) -> bool {
        self.parse_sides().is_err()
    }

    fn record_recent(&mut self, value: &str) {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_sides.retain(|entry| entry != trimmed);
        self.recent_sides.insert(0, trimmed.to_string());
        self.recent_sides.truncate(8);
    }
}

/// Active 2D Sketch Polygon invocation state.
pub(crate) struct SketchPolygonState {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    pub(in crate::owner) center: Option<[f64; 2]>,
    pub(in crate::owner) cursor: Option<[f64; 2]>,
    pub(crate) preview: Option<ViewportSketchPreview>,
    pub(in crate::owner) dialog_visible: bool,
    pub(in crate::owner) focus_sides_select_all: bool,
    pub(in crate::owner) range_warning: Option<String>,
    pub(in crate::owner) pending_failure: Option<String>,
    pub(in crate::owner) creation_failure: Option<String>,
    pub(in crate::owner) size_context_token: u64,
    pub(in crate::owner) ribbon_tooltip_shown: bool,
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Enter the 2D Sketch Polygon tool on the selected sketch.
    pub(in crate::owner) fn start_sketch_polygon(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Polygon(Box::new(SketchPolygonState {
            edit,
            generation,
            center: None,
            cursor: None,
            preview: None,
            dialog_visible: true,
            focus_sides_select_all: true,
            range_warning: None,
            pending_failure: None,
            creation_failure: None,
            size_context_token: 0,
            ribbon_tooltip_shown: false,
        })));
        self.sketch_polygon_prompt(false);
        Ok(())
    }

    /// Snapshot the active 2D Sketch Polygon dialog state for the GUI.
    pub(in crate::owner) fn gui_sketch_polygon_status(&self) -> Option<GuiSketchPolygonStatus> {
        let SketchToolState::Polygon(tool) = self.sketch_tool.as_ref()? else {
            return None;
        };
        let cfg = &self.sketch_memory.polygon;
        Some(GuiSketchPolygonStatus {
            mode: cfg.mode,
            sides_text: cfg.sides_text.clone(),
            sides_invalid: cfg.sides_invalid(),
            recent_sides: cfg.recent_sides.clone(),
            focus_sides_select_all: tool.focus_sides_select_all,
            dialog_visible: tool.dialog_visible,
            range_warning: tool.range_warning.clone(),
            creation_failure: tool.creation_failure.clone(),
            has_center: tool.center.is_some(),
            size_context_token: tool.size_context_token,
            autoproject: cfg.autoproject,
        })
    }

    /// Handle a GUI action from the 2D Sketch Polygon dialog or its menus.
    pub(in crate::owner) fn sketch_polygon_command(
        &mut self,
        action: GuiSketchPolygonAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchPolygonAction::SetMode(mode) => {
                self.sketch_memory.polygon.mode = mode;
                self.clear_polygon_ribbon_tooltip();
                self.refresh_sketch_polygon_preview();
                Ok(true)
            }
            GuiSketchPolygonAction::SetSides(value) => {
                self.sketch_memory.polygon.sides_text = value;
                self.clear_polygon_ribbon_tooltip();
                self.refresh_sketch_polygon_preview();
                Ok(true)
            }
            GuiSketchPolygonAction::SelectRecentSides(value) => {
                self.sketch_memory.polygon.sides_text = value;
                self.clear_polygon_ribbon_tooltip();
                self.refresh_sketch_polygon_preview();
                Ok(true)
            }
            GuiSketchPolygonAction::ClearFocusSelectAll => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
                    tool.focus_sides_select_all = false;
                    tool.ribbon_tooltip_shown = false;
                }
                Ok(true)
            }
            GuiSketchPolygonAction::OpenMeasure => {
                self.start_part_measure()?;
                Ok(true)
            }
            GuiSketchPolygonAction::SelectFeatureDimension => Ok(true),
            GuiSketchPolygonAction::OpenParameters => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.take() {
                    self.cancel_sketch_polygon(tool.edit);
                }
                Ok(true)
            }
            GuiSketchPolygonAction::DismissRangeWarning => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
                    tool.range_warning = None;
                    tool.creation_failure = tool.pending_failure.take();
                }
                Ok(true)
            }
            GuiSketchPolygonAction::CancelCreationFailure => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
                    tool.creation_failure = None;
                    tool.center = None;
                    tool.preview = None;
                    tool.focus_sides_select_all = true;
                }
                self.sketch_polygon_prompt(false);
                Ok(true)
            }
            GuiSketchPolygonAction::Restart => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
                    tool.center = None;
                    tool.preview = None;
                    tool.size_context_token = 0;
                }
                self.sketch_polygon_prompt(false);
                Ok(true)
            }
            GuiSketchPolygonAction::ToggleAutoproject => {
                self.sketch_memory.polygon.autoproject = !self.sketch_memory.polygon.autoproject;
                Ok(true)
            }
            GuiSketchPolygonAction::NoteRibbonTooltip => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
                    tool.ribbon_tooltip_shown = true;
                }
                Ok(true)
            }
            GuiSketchPolygonAction::Done | GuiSketchPolygonAction::Cancel => {
                if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.take() {
                    self.cancel_sketch_polygon(tool.edit);
                }
                Ok(true)
            }
        }
    }

    pub(in crate::owner) fn process_sketch_polygon(
        &mut self,
        mut tool: Box<SketchPolygonState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event
            && position[1] >= RIBBON_MAX_Y
        {
            tool.ribbon_tooltip_shown = false;
        }
        if let ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }) = event
        {
            return self.handle_polygon_escape(tool);
        }
        if tool.range_warning.is_some() || tool.creation_failure.is_some() {
            self.sketch_tool = Some(SketchToolState::Polygon(tool));
            return false;
        }
        if window.navigation_active() {
            self.sketch_tool = Some(SketchToolState::Polygon(tool));
            return false;
        }
        match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => {
                if let Ok(Some(pt)) = window.sketch_point(position, tool.edit.plane) {
                    tool.cursor = Some(pt);
                    tool.preview = self.build_polygon_preview(&tool);
                }
                self.sketch_tool = Some(SketchToolState::Polygon(tool));
                false
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Right,
                pressed: true,
                ..
            }) => {
                if tool.center.is_some() {
                    self.sketch_memory.context_serial =
                        self.sketch_memory.context_serial.wrapping_add(1).max(1);
                    tool.size_context_token = self.sketch_memory.context_serial;
                    self.sketch_tool = Some(SketchToolState::Polygon(tool));
                    return true;
                }
                self.sketch_tool = Some(SketchToolState::Polygon(tool));
                false
            }
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                ..
            }) => {
                let outcome = self.pick_sketch_polygon(&mut tool, position, window);
                self.sketch_tool = Some(SketchToolState::Polygon(tool));
                match outcome {
                    Ok(changed) => changed,
                    Err(cause) => {
                        self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                        false
                    }
                }
            }
            _ => {
                self.sketch_tool = Some(SketchToolState::Polygon(tool));
                false
            }
        }
    }

    fn handle_polygon_escape(&mut self, mut tool: Box<SketchPolygonState>) -> bool {
        if tool.range_warning.is_some() {
            tool.range_warning = None;
            tool.creation_failure = tool.pending_failure.take();
            self.sketch_tool = Some(SketchToolState::Polygon(tool));
            return true;
        }
        if tool.creation_failure.is_some() {
            tool.creation_failure = None;
            tool.center = None;
            tool.preview = None;
            tool.focus_sides_select_all = true;
            self.sketch_tool = Some(SketchToolState::Polygon(tool));
            self.sketch_polygon_prompt(false);
            return true;
        }
        if tool.center.is_none() && tool.dialog_visible && tool.ribbon_tooltip_shown {
            tool.dialog_visible = false;
            tool.ribbon_tooltip_shown = false;
            self.sketch_tool = Some(SketchToolState::Polygon(tool));
            return true;
        }
        self.cancel_sketch_polygon(tool.edit)
    }

    fn pick_sketch_polygon(
        &mut self,
        tool: &mut SketchPolygonState,
        position: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(point) = window.sketch_point(position, tool.edit.plane)? else {
            return Ok(false);
        };
        self.place_sketch_polygon_point(tool, point)
    }

    pub(in crate::owner) fn place_sketch_polygon_point(
        &mut self,
        tool: &mut SketchPolygonState,
        point: [f64; 2],
    ) -> Result<bool, String> {
        let Some(center) = tool.center else {
            tool.center = Some(point);
            tool.cursor = Some(point);
            tool.preview = None;
            self.sketch_polygon_prompt(true);
            return Ok(true);
        };
        let dx = point[0] - center[0];
        let dy = point[1] - center[1];
        if (dx * dx + dy * dy).sqrt() <= 1.0e-9 {
            return Ok(false);
        }
        let sides = match self.sketch_memory.polygon.parse_sides() {
            Ok(sides) => sides,
            Err(err) => {
                tool.range_warning = Some("The expression is out of the expected range.".into());
                tool.pending_failure = Some(failure_message(err).into());
                return Ok(true);
            }
        };
        let inscribed = self.sketch_memory.polygon.mode == GuiSketchPolygonMode::Inscribed;
        let recipe = SketchPlacementRecipe::polygon(SketchPolygonSeed {
            center,
            through: point,
            sides,
            inscribed,
        })
        .map_err(|cause| cause.to_string())?;
        self.commit_sketch_placement(tool.edit.document, tool.edit.sketch, &recipe, &[])?;
        self.sketch_memory.polygon.record_recent(&sides.to_string());
        tool.generation = self.capture_sketch_tool_context()?.1;
        tool.center = None;
        tool.cursor = None;
        tool.preview = None;
        self.sketch_polygon_prompt(false);
        Ok(true)
    }

    fn cancel_sketch_polygon(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }

    fn sketch_polygon_prompt(&mut self, has_center: bool) {
        let message = if has_center {
            "Select point on polygon"
        } else {
            "Select center of polygon"
        };
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: message.into(),
        });
    }

    fn clear_polygon_ribbon_tooltip(&mut self) {
        if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
            tool.ribbon_tooltip_shown = false;
        }
    }

    fn refresh_sketch_polygon_preview(&mut self) {
        let next = match self.sketch_tool.as_ref() {
            Some(SketchToolState::Polygon(tool)) => self.build_polygon_preview(tool),
            _ => return,
        };
        if let Some(SketchToolState::Polygon(tool)) = self.sketch_tool.as_mut() {
            tool.preview = next;
        }
    }

    fn build_polygon_preview(&self, tool: &SketchPolygonState) -> Option<ViewportSketchPreview> {
        let center = tool.center?;
        let through = tool.cursor?;
        let sides = self.sketch_memory.polygon.parse_sides().ok()?;
        let inscribed = self.sketch_memory.polygon.mode == GuiSketchPolygonMode::Inscribed;
        let seed = SketchPolygonSeed {
            center,
            through,
            sides,
            inscribed,
        };
        let recipe = SketchPlacementRecipe::polygon(seed).ok()?;
        Some(ViewportSketchPreview::Recipe {
            solve_options: Default::default(),
            plane: tool.edit.plane,
            recipe,
        })
    }
}

fn failure_message(err: PolygonSideError) -> &'static str {
    match err {
        PolygonSideError::TooFew => "Create Polygon: too few edges were specified.",
        PolygonSideError::TooMany => "Create Polygon: too many edges were specified.",
        PolygonSideError::Invalid => "Create Polygon: invalid number of edges.",
    }
}
