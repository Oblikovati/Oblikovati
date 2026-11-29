// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Chamfer tool state, session memory, and dialog actions.
#[path = "owner_sketch_chamfer_commit.rs"]
mod commit;

use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use commit::{evaluate_angle_valid, evaluate_length_positive};
use oblikovati_gui::{GuiSketchChamferAction, GuiSketchChamferMethod, GuiSketchChamferStatus};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportKey};

/// Session-retained 2D Sketch Chamfer settings and recent distance history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::owner) struct SketchChamferSession {
    pub method: GuiSketchChamferMethod,
    pub distance: String,
    pub distance1: String,
    pub distance2: String,
    pub angle: String,
    pub create_dimensions: bool,
    pub equal_distance_link: bool,
    pub recent_distances: Vec<String>,
}

impl Default for SketchChamferSession {
    fn default() -> Self {
        Self {
            method: GuiSketchChamferMethod::EqualDistance,
            distance: "2 mm".into(),
            distance1: "2 mm".into(),
            distance2: "2 mm".into(),
            angle: "45 deg".into(),
            create_dimensions: true,
            equal_distance_link: false,
            recent_distances: Vec::new(),
        }
    }
}

impl SketchChamferSession {
    pub(super) fn record_distance(&mut self, entry: &str) {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_distances.retain(|existing| existing != trimmed);
        self.recent_distances.insert(0, trimmed.to_string());
        self.recent_distances.truncate(8);
    }
}

/// Active 2D Sketch Chamfer invocation state.
pub(crate) struct SketchChamferState {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    pub(in crate::owner) first: Option<SketchEntityId>,
    pub(super) invocation_driver: Option<String>,
    pub(super) warning: Option<String>,
    pub(super) focus_distance_select_all: bool,
    pub(super) point_chooser_open: bool,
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
    /// Enter the 2D Sketch Chamfer tool on the selected sketch.
    pub(in crate::owner) fn start_sketch_chamfer(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Chamfer(Box::new(SketchChamferState {
            edit,
            generation,
            first: None,
            invocation_driver: None,
            warning: None,
            focus_distance_select_all: false,
            point_chooser_open: false,
        })));
        self.sketch_chamfer_prompt(false);
        Ok(())
    }

    /// Snapshot the active 2D Sketch Chamfer dialog state for the GUI.
    pub(in crate::owner) fn gui_sketch_chamfer_status(&self) -> Option<GuiSketchChamferStatus> {
        let SketchToolState::Chamfer(tool) = self.sketch_tool.as_ref()? else {
            return None;
        };
        let cfg = &self.sketch_memory.chamfer;
        let snapshot = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .map(|session| session.snapshot());
        let invalid_len = |expr: &str| {
            snapshot
                .map(|snap| evaluate_length_positive(snap, expr).is_none())
                .unwrap_or(false)
        };
        let invalid_ang = |expr: &str| {
            snapshot
                .map(|snap| evaluate_angle_valid(snap, expr).is_none())
                .unwrap_or(false)
        };
        Some(GuiSketchChamferStatus {
            method: cfg.method,
            distance: cfg.distance.clone(),
            distance_invalid: invalid_len(&cfg.distance),
            distance1: cfg.distance1.clone(),
            distance1_invalid: invalid_len(&cfg.distance1),
            distance2: cfg.distance2.clone(),
            distance2_invalid: invalid_len(&cfg.distance2),
            angle: cfg.angle.clone(),
            angle_invalid: invalid_ang(&cfg.angle),
            create_dimensions: cfg.create_dimensions,
            equal_distance_link: cfg.equal_distance_link,
            recent_distances: cfg.recent_distances.clone(),
            warning: tool.warning.clone(),
            focus_distance_select_all: tool.focus_distance_select_all,
            point_chooser_open: tool.point_chooser_open,
        })
    }

    /// Handle a GUI action from the 2D Sketch Chamfer dialog.
    pub(in crate::owner) fn sketch_chamfer_command(
        &mut self,
        action: GuiSketchChamferAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchChamferAction::SetMethod(method) => {
                self.sketch_memory.chamfer.method = method;
                if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.as_mut() {
                    tool.warning = None;
                }
                Ok(true)
            }
            GuiSketchChamferAction::SetDistance(value) => {
                self.sketch_memory.chamfer.distance = value;
                Ok(true)
            }
            GuiSketchChamferAction::SetDistance1(value) => {
                self.sketch_memory.chamfer.distance1 = value;
                Ok(true)
            }
            GuiSketchChamferAction::SetDistance2(value) => {
                self.sketch_memory.chamfer.distance2 = value;
                Ok(true)
            }
            GuiSketchChamferAction::SetAngle(value) => {
                self.sketch_memory.chamfer.angle = value;
                Ok(true)
            }
            GuiSketchChamferAction::SetCreateDimensions(value) => {
                self.sketch_memory.chamfer.create_dimensions = value;
                Ok(true)
            }
            GuiSketchChamferAction::SetEqualDistanceLink(value) => {
                self.sketch_memory.chamfer.equal_distance_link = value;
                Ok(true)
            }
            GuiSketchChamferAction::SelectRecentDistance(value) => {
                self.sketch_memory.chamfer.distance = value;
                Ok(true)
            }
            GuiSketchChamferAction::DismissWarning => {
                if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.as_mut() {
                    tool.warning = None;
                    tool.focus_distance_select_all = true;
                }
                Ok(true)
            }
            GuiSketchChamferAction::ClearFocusSelectAll => {
                if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.as_mut() {
                    tool.focus_distance_select_all = false;
                }
                Ok(false)
            }
            GuiSketchChamferAction::DismissPointChooser => {
                if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.as_mut() {
                    tool.point_chooser_open = false;
                }
                Ok(true)
            }
            GuiSketchChamferAction::Ok | GuiSketchChamferAction::Cancel => {
                if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.take() {
                    self.cancel_sketch_chamfer(tool.edit);
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn process_sketch_chamfer(
        &mut self,
        mut tool: Box<SketchChamferState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true
            })
        ) {
            if tool.warning.is_some() {
                tool.warning = None;
                tool.focus_distance_select_all = true;
                self.sketch_tool = Some(SketchToolState::Chamfer(tool));
                return true;
            }
            if tool.point_chooser_open {
                tool.point_chooser_open = false;
                self.sketch_tool = Some(SketchToolState::Chamfer(tool));
                return true;
            }
            return self.cancel_sketch_chamfer(tool.edit);
        }
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Right,
                pressed: true,
                ..
            })
        ) {
            tool.point_chooser_open = true;
            self.sketch_tool = Some(SketchToolState::Chamfer(tool));
            return true;
        }
        if tool.warning.is_some() {
            self.sketch_tool = Some(SketchToolState::Chamfer(tool));
            return false;
        }
        let outcome = self.pick_sketch_chamfer(&mut tool, event, window);
        self.sketch_tool = Some(SketchToolState::Chamfer(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn cancel_sketch_chamfer(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }

    fn pick_sketch_chamfer(
        &mut self,
        tool: &mut SketchChamferState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            return Ok(false);
        };
        if tool.first.is_none()
            && let Some(hit) =
                self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Any)?
            && let Some(corner_lines) =
                self.sketch_chamfer_corner_at_point(tool.edit, hit.entity)?
        {
            tool.point_chooser_open = false;
            return self.commit_sketch_chamfer(tool, corner_lines);
        }
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Lines)?
        else {
            return Ok(false);
        };
        if tool.first == Some(hit.entity) {
            return Ok(false);
        }
        tool.point_chooser_open = false;
        let Some(first) = tool.first.take() else {
            self.store_sketch_click(tool.edit, Some(hit.entity), SelectionClickMode::Replace)?;
            tool.first = Some(hit.entity);
            self.sketch_chamfer_prompt(true);
            return Ok(true);
        };
        self.clear_geometric_picks(tool.edit)?;
        self.commit_sketch_chamfer(tool, [first, hit.entity])
    }

    pub(super) fn sketch_chamfer_prompt(&mut self, has_first: bool) {
        let next = if has_first { "second" } else { "first" };
        self.placement_notice(format!("Chamfer: Select {next} line or corner"));
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn show_chamfer_point_chooser(&mut self) {
        if let Some(SketchToolState::Chamfer(tool)) = self.sketch_tool.as_mut() {
            tool.point_chooser_open = true;
        }
    }
}
