// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_sketch_geometric_checks.rs"]
mod checks;
#[path = "owner_sketch_geometric_symmetric.rs"]
mod symmetric;
use super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::*;
use crate::{
    HeadSketchEdit, HeadWindow, sketch_geometric::SketchGeometricState,
    sketch_tool::SketchToolState,
};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn start_geometric_tool(
        &mut self,
        choice: GuiSketchConstraint,
    ) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        self.retire_sketch_tool()?;
        self.sketch_memory.constraint_dialog = None;
        let mut tool = self.geometric_state(choice)?;
        let _ = self.try_preselected_spline_handle(&mut tool)?;
        self.clear_geometric_picks(tool.edit)?;
        self.geometric_prompt(&tool)?;
        self.sketch_tool = Some(SketchToolState::Geometric(Box::new(tool)));
        Ok(true)
    }
    fn geometric_state(&self, choice: GuiSketchConstraint) -> Result<SketchGeometricState, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        Ok(SketchGeometricState {
            edit,
            generation,
            choice,
            midpoint_lines: Default::default(),
            shift_held: false,
            hovered_ellipse: None,
        })
    }
    pub(super) fn process_geometric_event(
        &mut self,
        mut tool: Box<SketchGeometricState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key:
                oblikovati_viewport::ViewportPhysicalKey::LeftShift
                | oblikovati_viewport::ViewportPhysicalKey::RightShift,
            pressed,
            ..
        }) = event
        {
            tool.shift_held = pressed;
            self.sketch_tool = Some(SketchToolState::Geometric(tool));
            return true;
        }
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true
            })
        ) {
            return self.cancel_geometric_tool(&tool);
        }
        if self.sketch_memory.constraint_dialog.is_some() {
            self.sketch_tool = Some(SketchToolState::Geometric(tool));
            return false;
        }
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event {
            let next_ellipse = self.hovered_ellipse_at(&tool, position, window);
            let changed = tool.hovered_ellipse != next_ellipse;
            tool.hovered_ellipse = next_ellipse;
            self.sketch_tool = Some(SketchToolState::Geometric(tool));
            return changed;
        }
        let outcome = self.geometric_pick(&mut tool, event, window);
        let changed = !matches!(&outcome, Ok(None));
        match outcome {
            Ok(Some(true)) => return true,
            Err(cause) => {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause })
            }
            _ => {}
        }
        self.sketch_tool = Some(SketchToolState::Geometric(tool));
        changed
    }
    fn hovered_ellipse_at(
        &self,
        tool: &SketchGeometricState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Option<oblikovati_model::sketch::SketchEntityId> {
        if window.navigation_active()
            || !matches!(
                tool.choice,
                GuiSketchConstraint::Horizontal
                    | GuiSketchConstraint::Vertical
                    | GuiSketchConstraint::Parallel
                    | GuiSketchConstraint::Perpendicular
                    | GuiSketchConstraint::Collinear
            )
        {
            return None;
        }
        let hit = self
            .resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)
            .ok()??;
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .ok()?
            .geometry();
        geometry.ellipse(hit.entity).ok().map(|_| hit.entity)
    }
    fn geometric_pick(
        &mut self,
        tool: &mut SketchGeometricState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<Option<bool>, String> {
        if window.navigation_active() {
            return Ok(None);
        }
        let Some((pixel, _)) = ordinary_click(event) else {
            return Ok(None);
        };
        let entity = if let Some(ellipse) = self.hovered_ellipse_at(tool, pixel, window) {
            ellipse
        } else {
            let Some(hit) = self.resolve_sketch_hit(
                tool.edit,
                pixel,
                window,
                SketchPickFilter::Geometric(tool.choice),
            )?
            else {
                return Ok(None);
            };
            hit.entity
        };
        if !self.append_geometric_pick(tool, entity, pixel, window)? {
            return Ok(None);
        }
        self.finish_geometric_pick(tool).map(Some)
    }
    fn finish_geometric_pick(&mut self, tool: &mut SketchGeometricState) -> Result<bool, String> {
        if tool.choice == GuiSketchConstraint::Symmetric
            && self.check_early_symmetric_duplicate(tool)?
        {
            return Ok(false);
        }
        let requests = self.geometric_request(tool)?;
        if requests.is_empty() {
            self.geometric_prompt(tool)?;
            return Ok(false);
        };
        let applied = self.apply_geometric_with_feedback(tool, &requests)?;
        if applied {
            tool.generation = self.capture_sketch_tool_context()?.1;
        }
        if applied || self.sketch_memory.constraint_dialog.is_none() {
            self.clear_geometric_picks(tool.edit)?;
            tool.midpoint_lines.clear();
            self.geometric_prompt(tool)?;
        }
        Ok(false)
    }
    fn geometric_midpoint_hit(
        &self,
        tool: &SketchGeometricState,
        entity: oblikovati_model::sketch::SketchEntityId,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if !matches!(
            tool.choice,
            GuiSketchConstraint::Coincident
                | GuiSketchConstraint::Horizontal
                | GuiSketchConstraint::Vertical
        ) {
            return Ok(false);
        }
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let Some(midpoint) = crate::sketch_geometric::line_midpoint(geometry, entity)? else {
            return Ok(false);
        };
        let projected = window.sketch_pixel(tool.edit.plane, midpoint)?;
        // Go Coincident records a line midpoint snap only on the first accepted pick.
        Ok(super::sketch_picking::screen_distance(pixel, projected) <= 12.)
    }
    fn append_geometric_pick(
        &mut self,
        tool: &mut SketchGeometricState,
        entity: oblikovati_model::sketch::SketchEntityId,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let current = self.current_geometric_picks(tool)?;
        let target = SketchPickTarget::Entity(entity);
        if current.iter().any(|pick| pick.target() == target) {
            return Ok(false);
        }
        let midpoint = self.geometric_midpoint_hit(tool, entity, pixel, window)?;
        let mode = if current.is_empty() {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(entity), mode)?;
        if midpoint {
            tool.midpoint_lines.insert(entity);
        }
        Ok(true)
    }
    fn geometric_request(
        &self,
        tool: &SketchGeometricState,
    ) -> Result<Vec<oblikovati_api::wire::AddConstraintArgs>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let placed = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?;
        let index = crate::sketch_geometric::wire_sketch_index(
            &session.snapshot().sketches,
            tool.edit.sketch,
        )?;
        tool.request(
            placed.geometry(),
            &self.current_geometric_picks(tool)?,
            index,
        )
    }
    fn current_geometric_picks(
        &self,
        tool: &SketchGeometricState,
    ) -> Result<Vec<oblikovati_session::selection::SketchPick>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        Ok(session.selected_sketch_picks(tool.edit.sketch))
    }
    fn geometric_prompt(&mut self, tool: &SketchGeometricState) -> Result<(), String> {
        let pick_count = self.current_geometric_picks(tool)?.len();
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: format!("{}: {}", tool.choice.label(), tool.prompt(pick_count)),
        });
        Ok(())
    }
    fn cancel_geometric_tool(&mut self, tool: &SketchGeometricState) -> bool {
        self.sketch_memory.constraint_dialog = None;
        self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
            Ok(()) => DesktopCommandNotice::Ready,
            Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
        });
        true
    }
    pub(super) fn clear_geometric_picks(&mut self, edit: HeadSketchEdit) -> Result<(), String> {
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .clear_transient_selection();
        Ok(())
    }
}
