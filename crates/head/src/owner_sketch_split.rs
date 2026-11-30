// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch Split tool backed by Martensite planar curve intersections.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiSketchSplitAction;
use oblikovati_martensite::planar_curve::sketch::{
    SketchSplitPlan, default_split_options, plan_sketch_split,
};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchPlane};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportSketchPreview};

const SPLIT_PROMPT: &str = "Split: Select curve to split";

pub(crate) struct SketchSplitState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub preview: Option<ViewportSketchPreview>,
    pub committed_pixel: Option<[i32; 2]>,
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
    pub(in crate::owner) fn sketch_split_command(
        &mut self,
        action: GuiSketchSplitAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchSplitAction::Start => self.start_sketch_split(),
            GuiSketchSplitAction::Cancel => self.cancel_sketch_split(),
        }
    }

    pub(in crate::owner) fn gui_sketch_split_active(&self) -> bool {
        let Some(SketchToolState::Split(tool)) = &self.sketch_tool else {
            return false;
        };
        self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
    }

    fn start_sketch_split(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_split_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Split(Box::new(SketchSplitState {
            edit,
            generation,
            preview: None,
            committed_pixel: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Split);
        self.placement_notice(SPLIT_PROMPT.into());
        Ok(true)
    }

    fn cancel_sketch_split(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Split(_))) {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn require_split_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch split in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn process_sketch_split(
        &mut self,
        mut tool: Box<SketchSplitState>,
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
        let outcome = if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event
            && !window.navigation_active()
        {
            self.update_sketch_split_preview(&mut tool, position, window)
        } else {
            self.pick_sketch_split_curve(&mut tool, event, window)
        };
        self.sketch_tool = Some(SketchToolState::Split(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn update_sketch_split_preview(
        &mut self,
        tool: &mut SketchSplitState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if tool.committed_pixel == Some(pixel) {
            return Ok(false);
        }
        tool.committed_pixel = None;
        let next = self.plan_split_preview_at(tool.edit, pixel, window)?;
        let changed = tool.preview != next;
        tool.preview = next;
        Ok(changed)
    }

    fn pick_sketch_split_curve(
        &mut self,
        tool: &mut SketchSplitState,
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
        let Some(plan) = self.plan_split_at_hit(tool.edit, hit.entity, hit.position)? else {
            tool.preview = None;
            self.placement_notice(SPLIT_PROMPT.into());
            return Ok(false);
        };
        self.files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .split_sketch_curve(tool.edit.sketch, &plan.edit)
            .map_err(|cause| cause.to_string())?;
        tool.generation = self.capture_sketch_tool_context()?.1;
        tool.committed_pixel = Some(pixel);
        tool.preview = build_split_markers_preview(tool.edit.plane, &plan.markers);
        self.placement_notice(SPLIT_PROMPT.into());
        Ok(true)
    }

    fn plan_split_at_hit(
        &self,
        edit: HeadSketchEdit,
        entity: SketchEntityId,
        position: [f64; 2],
    ) -> Result<Option<SketchSplitPlan>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let sketch = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?;
        plan_sketch_split(sketch.geometry(), entity, position, default_split_options())
            .map_err(|cause| cause.to_string())
    }

    fn plan_split_preview_at(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ViewportSketchPreview>, String> {
        let Some(hit) = self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(None);
        };
        let Some(plan) = self.plan_split_at_hit(edit, hit.entity, hit.position)? else {
            return Ok(None);
        };
        Ok(build_split_markers_preview(edit.plane, &plan.markers))
    }
}

fn build_split_markers_preview(
    plane: SketchPlane,
    markers: &[[f64; 2]],
) -> Option<ViewportSketchPreview> {
    if markers.is_empty() {
        return None;
    }
    let mut preview = Sketch2D::default();
    let mut members = Vec::with_capacity(markers.len());
    for (index, &position) in markers.iter().enumerate() {
        let id = SketchEntityId((index + 1) as u64);
        preview.add_point(id, position).ok()?;
        members.push(id);
    }
    Some(ViewportSketchPreview::Resolved {
        plane,
        geometry: Box::new(preview),
        members,
    })
}
