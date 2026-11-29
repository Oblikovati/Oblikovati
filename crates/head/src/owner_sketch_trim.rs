// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch Trim tool backed by Martensite planar curve intersections.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiSketchTrimAction;
use oblikovati_martensite::planar_curve::sketch::{default_trim_options, plan_sketch_trim};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

const TRIM_PROMPT: &str = "Trim: Select curve portion to trim (hold Ctrl to keep)";

pub(crate) struct SketchTrimState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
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
    pub(in crate::owner) fn sketch_trim_command(
        &mut self,
        action: GuiSketchTrimAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchTrimAction::Start => self.start_sketch_trim(),
            GuiSketchTrimAction::Cancel => self.cancel_sketch_trim(),
        }
    }

    pub(in crate::owner) fn gui_sketch_trim_active(&self) -> bool {
        let Some(SketchToolState::Trim(tool)) = &self.sketch_tool else {
            return false;
        };
        self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
    }

    fn start_sketch_trim(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_trim_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Trim(Box::new(SketchTrimState {
            edit,
            generation,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Trim);
        self.placement_notice(TRIM_PROMPT.into());
        Ok(true)
    }

    fn cancel_sketch_trim(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Trim(_))) {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn require_trim_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch trim in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn process_sketch_trim(
        &mut self,
        mut tool: Box<SketchTrimState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true,
            })
        ) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        let outcome = self.pick_sketch_trim_curve(&mut tool, event, window);
        self.sketch_tool = Some(SketchToolState::Trim(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn pick_sketch_trim_curve(
        &mut self,
        tool: &mut SketchTrimState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            return Ok(false);
        };
        let Some(hit) =
            self.resolve_sketch_hit(tool.edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(false);
        };
        let plan = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            let sketch = session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?;
            plan_sketch_trim(
                sketch.geometry(),
                hit.entity,
                hit.position,
                default_trim_options(),
            )
            .map_err(|cause| cause.to_string())?
        };
        let Some(edit_plan) = plan else {
            return Ok(false);
        };
        self.files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .trim_sketch_curve(tool.edit.sketch, &edit_plan)
            .map_err(|cause| cause.to_string())?;
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.placement_notice(TRIM_PROMPT.into());
        Ok(true)
    }
}
