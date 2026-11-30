// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Fillet tool state, session memory, and dialog actions.
#[path = "owner_sketch_fillet_commit.rs"]
mod commit;
#[path = "owner_sketch_chamfer.rs"]
pub(crate) mod sketch_chamfer;

use super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use commit::evaluate_length_positive;
use oblikovati_gui::{GuiSketchFilletAction, GuiSketchFilletStatus};
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

/// Session-retained 2D Sketch Fillet settings and recent radius history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::owner) struct SketchFilletSession {
    pub radius: String,
    pub independent_radii: bool,
    pub recent_radii: Vec<String>,
}

impl Default for SketchFilletSession {
    fn default() -> Self {
        Self {
            radius: "2.000 mm".into(),
            independent_radii: false,
            recent_radii: Vec::new(),
        }
    }
}

impl SketchFilletSession {
    pub(super) fn record_radius(&mut self, entry: &str) {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            return;
        }
        self.recent_radii.retain(|existing| existing != trimmed);
        self.recent_radii.insert(0, trimmed.to_string());
        self.recent_radii.truncate(8);
    }
}

/// Active 2D Sketch Fillet invocation state.
pub(crate) struct SketchFilletState {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    pub(super) first: Option<(SketchEntityId, [f64; 2])>,
    pub(super) invocation_first_arc: Option<SketchEntityId>,
    pub(super) focus_radius_select_all: bool,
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
    /// Enter the 2D Sketch Fillet tool on the selected sketch.
    pub(super) fn start_sketch_fillet(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Fillet(Box::new(SketchFilletState {
            edit,
            generation,
            first: None,
            invocation_first_arc: None,
            focus_radius_select_all: true,
        })));
        self.sketch_fillet_prompt(false);
        Ok(())
    }

    /// Snapshot the active 2D Sketch Fillet dialog state for the GUI.
    pub(in crate::owner) fn gui_sketch_fillet_status(&self) -> Option<GuiSketchFilletStatus> {
        let SketchToolState::Fillet(tool) = self.sketch_tool.as_ref()? else {
            return None;
        };
        let cfg = &self.sketch_memory.fillet;
        let radius_invalid = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .map(|session| evaluate_length_positive(session.snapshot(), &cfg.radius).is_none())
            .unwrap_or(false);
        Some(GuiSketchFilletStatus {
            radius: cfg.radius.clone(),
            radius_invalid,
            independent_radii: cfg.independent_radii,
            recent_radii: cfg.recent_radii.clone(),
            focus_radius_select_all: tool.focus_radius_select_all,
        })
    }

    /// Handle a GUI action from the 2D Sketch Fillet dialog.
    pub(in crate::owner) fn sketch_fillet_command(
        &mut self,
        action: GuiSketchFilletAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchFilletAction::SetRadius(value) => {
                self.sketch_memory.fillet.radius = value;
                if let Some(SketchToolState::Fillet(tool)) = self.sketch_tool.as_mut() {
                    tool.focus_radius_select_all = false;
                }
                Ok(true)
            }
            GuiSketchFilletAction::SetIndependentRadii(value) => {
                self.sketch_memory.fillet.independent_radii = value;
                Ok(true)
            }
            GuiSketchFilletAction::SelectRecentRadius(value) => {
                self.sketch_memory.fillet.radius = value;
                Ok(true)
            }
            GuiSketchFilletAction::ClearFocusSelectAll => {
                if let Some(SketchToolState::Fillet(tool)) = self.sketch_tool.as_mut() {
                    tool.focus_radius_select_all = false;
                }
                Ok(false)
            }
            GuiSketchFilletAction::Cancel => {
                if let Some(SketchToolState::Fillet(tool)) = self.sketch_tool.take() {
                    self.cancel_sketch_fillet(tool.edit);
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }

    pub(super) fn process_sketch_fillet(
        &mut self,
        mut tool: Box<SketchFilletState>,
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
            return self.cancel_sketch_fillet(tool.edit);
        }
        let outcome = self.pick_sketch_fillet(&mut tool, event, window);
        self.sketch_tool = Some(SketchToolState::Fillet(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn cancel_sketch_fillet(&mut self, edit: HeadSketchEdit) -> bool {
        self.command_notice = Some(match self.clear_geometric_picks(edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }

    fn pick_sketch_fillet(
        &mut self,
        tool: &mut SketchFilletState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            return Ok(false);
        };
        if tool.first.is_none()
            && let Some(hit) =
                self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Any)?
            && let Some(corner_lines) = self.sketch_fillet_corner_at_point(tool.edit, hit.entity)?
        {
            return self.commit_sketch_fillet_lines(tool, corner_lines);
        }
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(false);
        };
        if !self.sketch_fillet_curve_supported(tool.edit, hit.entity)? {
            return Ok(false);
        }
        if tool.first.is_some_and(|(id, _)| id == hit.entity) {
            return Ok(false);
        }
        let Some((first_id, first_pt)) = tool.first.take() else {
            self.store_sketch_click(tool.edit, Some(hit.entity), SelectionClickMode::Replace)?;
            tool.first = Some((hit.entity, hit.position));
            self.sketch_fillet_prompt(true);
            return Ok(true);
        };
        self.clear_geometric_picks(tool.edit)?;
        self.commit_sketch_fillet_pair(tool, (first_id, first_pt), (hit.entity, hit.position))
    }

    pub(super) fn sketch_fillet_prompt(&mut self, has_first: bool) {
        let next = if has_first { "second" } else { "first" };
        let radius = self.sketch_memory.fillet.radius.clone();
        self.placement_notice(format!("Fillet {radius}: Select {next} curve or corner"));
    }
}
