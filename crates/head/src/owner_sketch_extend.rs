// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch Extend tool backed by Martensite planar curve intersections.
use super::super::sketch_picking::{SketchPickFilter, ordinary_click};
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::GuiSketchExtendAction;
use oblikovati_martensite::planar_curve::sketch::{default_extend_options, plan_sketch_extend};
use oblikovati_model::sketch::{
    Sketch2D, SketchEntityId, SketchExtendEdit, SketchLineEnd, SketchPlane,
};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey, ViewportSketchPreview};

const EXTEND_PROMPT: &str = "Extend: Select curve to extend (hold Ctrl to select boundary)";

pub(crate) struct SketchExtendState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub preview: Option<ViewportSketchPreview>,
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
    pub(in crate::owner) fn sketch_extend_command(
        &mut self,
        action: GuiSketchExtendAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchExtendAction::Start => self.start_sketch_extend(),
            GuiSketchExtendAction::Cancel => self.cancel_sketch_extend(),
        }
    }

    pub(in crate::owner) fn gui_sketch_extend_active(&self) -> bool {
        let Some(SketchToolState::Extend(tool)) = &self.sketch_tool else {
            return false;
        };
        self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
    }

    fn start_sketch_extend(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_extend_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::Extend(Box::new(SketchExtendState {
            edit,
            generation,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Extend);
        self.placement_notice(EXTEND_PROMPT.into());
        Ok(true)
    }

    fn cancel_sketch_extend(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Extend(_))) {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn require_extend_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch extend in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn process_sketch_extend(
        &mut self,
        mut tool: Box<SketchExtendState>,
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
            self.update_sketch_extend_preview(&mut tool, position, window)
        } else {
            self.pick_sketch_extend_curve(&mut tool, event, window)
        };
        self.sketch_tool = Some(SketchToolState::Extend(tool));
        outcome.unwrap_or_else(|cause| {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            true
        })
    }

    fn update_sketch_extend_preview(
        &mut self,
        tool: &mut SketchExtendState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let next = self.plan_extend_preview_at(tool.edit, pixel, window)?;
        let changed = tool.preview != next;
        tool.preview = next;
        Ok(changed)
    }

    fn pick_sketch_extend_curve(
        &mut self,
        tool: &mut SketchExtendState,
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
        let plan = self.plan_extend_at_hit(tool.edit, hit.entity, hit.position)?;
        let Some(edit_plan) = plan else {
            tool.preview = None;
            self.placement_notice(EXTEND_PROMPT.into());
            return Ok(false);
        };
        self.files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .extend_sketch_curve(tool.edit.sketch, &edit_plan)
            .map_err(|cause| cause.to_string())?;
        tool.generation = self.capture_sketch_tool_context()?.1;
        tool.preview = self.plan_extend_preview_at(tool.edit, pixel, window)?;
        self.placement_notice(EXTEND_PROMPT.into());
        Ok(true)
    }

    fn plan_extend_at_hit(
        &self,
        edit: HeadSketchEdit,
        entity: SketchEntityId,
        position: [f64; 2],
    ) -> Result<Option<SketchExtendEdit>, String> {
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
        plan_sketch_extend(
            sketch.geometry(),
            entity,
            position,
            default_extend_options(),
        )
        .map_err(|cause| cause.to_string())
    }

    fn plan_extend_preview_at(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<ViewportSketchPreview>, String> {
        let Some(hit) = self.resolve_sketch_hit(edit, pixel, window, SketchPickFilter::Curves)?
        else {
            return Ok(None);
        };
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
        let geometry = sketch.geometry();
        let Some(plan) =
            plan_sketch_extend(geometry, hit.entity, hit.position, default_extend_options())
                .map_err(|cause| cause.to_string())?
        else {
            return Ok(None);
        };
        Ok(build_extend_preview(edit.plane, geometry, &plan))
    }
}

fn build_extend_preview(
    plane: SketchPlane,
    geometry: &Sketch2D,
    edit: &SketchExtendEdit,
) -> Option<ViewportSketchPreview> {
    let mut preview = Sketch2D::default();
    let member = match *edit {
        SketchExtendEdit::ExtendLine {
            line,
            end,
            position,
        } => {
            let existing = geometry.line(line).ok()?;
            let old_id = match end {
                SketchLineEnd::First => existing.endpoints[0],
                SketchLineEnd::Last => existing.endpoints[1],
            };
            let old_pos = geometry.point(old_id).ok()?.position;
            let p0 = SketchEntityId(1);
            let p1 = SketchEntityId(2);
            let seg = SketchEntityId(3);
            preview.add_defining_point(p0, old_pos).ok()?;
            preview.add_defining_point(p1, position).ok()?;
            preview.add_line(seg, [p0, p1]).ok()?;
            seg
        }
        SketchExtendEdit::ExtendArc {
            arc,
            replace_start,
            position,
        } => {
            let existing = geometry.arc(arc).ok()?;
            let center_pos = geometry.point(existing.center).ok()?.position;
            let old_pos = geometry
                .point(if replace_start {
                    existing.start
                } else {
                    existing.end
                })
                .ok()?
                .position;
            let center = SketchEntityId(1);
            let p_old = SketchEntityId(2);
            let p_new = SketchEntityId(3);
            let seg = SketchEntityId(4);
            preview.add_defining_point(center, center_pos).ok()?;
            preview.add_defining_point(p_old, old_pos).ok()?;
            preview.add_defining_point(p_new, position).ok()?;
            let endpoints = if replace_start {
                [p_new, p_old]
            } else {
                [p_old, p_new]
            };
            preview
                .add_arc(seg, center, endpoints, existing.counter_clockwise)
                .ok()?;
            seg
        }
    };
    Some(ViewportSketchPreview::Resolved {
        plane,
        geometry: Box::new(preview),
        members: vec![member],
    })
}
