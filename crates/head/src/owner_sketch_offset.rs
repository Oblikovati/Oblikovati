// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D sketch Offset tool state, options, HUD, and command actions.
use super::super::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiSketchHud, GuiSketchHudField, GuiSketchOffsetAction, GuiSketchOffsetStage,
    GuiSketchOffsetStatus,
};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::sketch_offset_math::{plan_sketch_offset, pointer_offset_distance};
use oblikovati_viewport::ViewportSketchPreview;

pub(super) const SELECT_CURVE_PROMPT: &str = "Offset: Select curve to offset";
pub(super) const SELECT_MORE_PROMPT: &str =
    "Offset: Select connected curve or right-click and choose Continue";
pub(super) const SELECT_POSITION_PROMPT: &str = "Offset: Select offset position";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OffsetStage {
    Selecting,
    Positioning,
}

pub(crate) struct SketchOffsetState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub stage: OffsetStage,
    pub selected_curves: Vec<SketchEntityId>,
    pub pointer_pixel: Option<[i32; 2]>,
    pub side_point: Option<[f64; 2]>,
    pub pointer_distance_cm: Option<f64>,
    pub typed_distance: Option<String>,
    pub typed_invalid: bool,
    pub typed_submitted: bool,
    pub hud_focused: bool,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchOffsetState {
    pub(crate) fn new(edit: HeadSketchEdit, generation: u64) -> Self {
        Self {
            edit,
            generation,
            stage: OffsetStage::Selecting,
            selected_curves: Vec::new(),
            pointer_pixel: None,
            side_point: None,
            pointer_distance_cm: None,
            typed_distance: None,
            typed_invalid: false,
            typed_submitted: false,
            hud_focused: true,
            preview: None,
        }
    }

    pub(crate) fn takes_command_alias(&self) -> bool {
        self.stage == OffsetStage::Positioning && !self.hud_focused
    }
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
    pub(in crate::owner) fn sketch_offset_command(
        &mut self,
        action: GuiSketchOffsetAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchOffsetAction::Start => self.start_sketch_offset(),
            GuiSketchOffsetAction::Cancel => self.cancel_sketch_offset(),
            GuiSketchOffsetAction::Continue => self.continue_sketch_offset(),
            GuiSketchOffsetAction::ToggleLoopSelect => self.toggle_offset_loop_select(),
            GuiSketchOffsetAction::ToggleConstrainOffset => self.toggle_offset_constrain(),
            GuiSketchOffsetAction::MenuDismissed => self.offset_menu_dismissed(),
        }
    }

    pub(in crate::owner) fn gui_sketch_offset_status(&self) -> Option<GuiSketchOffsetStatus> {
        let Some(SketchToolState::Offset(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            OffsetStage::Selecting if !tool.selected_curves.is_empty() => {
                GuiSketchOffsetStage::SelectMoreOrContinue
            }
            OffsetStage::Selecting => GuiSketchOffsetStage::SelectCurve,
            OffsetStage::Positioning => GuiSketchOffsetStage::SelectPosition,
        };
        Some(GuiSketchOffsetStatus {
            stage,
            loop_select: self.sketch_memory.offset_loop_select,
            constrain_offset: self.sketch_memory.offset_constrain_offset,
            can_continue: tool.stage == OffsetStage::Selecting && !tool.selected_curves.is_empty(),
        })
    }

    pub(in crate::owner) fn gui_sketch_offset_hud(&self) -> Option<GuiSketchHud> {
        let Some(SketchToolState::Offset(tool)) = &self.sketch_tool else {
            return None;
        };
        if tool.stage != OffsetStage::Positioning || !tool.hud_focused {
            return None;
        }
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let pixel = tool.pointer_pixel.unwrap_or([640, 360]);
        let text = if let Some(typed) = &tool.typed_distance {
            typed.clone()
        } else {
            let mm = tool.pointer_distance_cm.unwrap_or(0.0) * 10.0;
            format!("{mm:.3} mm")
        };
        Some(GuiSketchHud {
            pixel,
            fields: vec![GuiSketchHudField {
                text,
                locked: tool.typed_distance.is_some() && !tool.typed_invalid,
                active: true,
                invalid: tool.typed_invalid,
                selected: tool.typed_distance.is_none(),
            }],
        })
    }

    fn start_sketch_offset(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_offset_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_alias.clear();
        self.sketch_tool = Some(SketchToolState::Offset(Box::new(SketchOffsetState::new(
            edit, generation,
        ))));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Offset);
        self.placement_notice(SELECT_CURVE_PROMPT.into());
        Ok(true)
    }

    fn cancel_sketch_offset(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Offset(_))) {
            return Ok(false);
        }
        self.sketch_alias.clear();
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn continue_sketch_offset(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Offset(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        if tool.stage == OffsetStage::Selecting && !tool.selected_curves.is_empty() {
            tool.stage = OffsetStage::Positioning;
            tool.hud_focused = true;
            tool.typed_distance = None;
            tool.typed_invalid = false;
            tool.typed_submitted = false;
            self.refresh_offset_preview(&mut tool)?;
            self.placement_notice(SELECT_POSITION_PROMPT.into());
        }
        self.sketch_tool = Some(SketchToolState::Offset(tool));
        Ok(true)
    }

    fn toggle_offset_loop_select(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Offset(_))) {
            return Ok(false);
        }
        self.sketch_memory.offset_loop_select = !self.sketch_memory.offset_loop_select;
        Ok(true)
    }

    fn toggle_offset_constrain(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Offset(_))) {
            return Ok(false);
        }
        self.sketch_memory.offset_constrain_offset = !self.sketch_memory.offset_constrain_offset;
        Ok(true)
    }

    fn offset_menu_dismissed(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Offset(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        if tool.stage == OffsetStage::Positioning {
            tool.hud_focused = false;
        }
        self.sketch_tool = Some(SketchToolState::Offset(tool));
        Ok(true)
    }

    fn require_offset_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch offset in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn refresh_offset_preview(
        &self,
        tool: &mut SketchOffsetState,
    ) -> Result<(), String> {
        if tool.stage != OffsetStage::Positioning || tool.selected_curves.is_empty() {
            tool.preview = None;
            return Ok(());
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
        let side_point = tool
            .side_point
            .unwrap_or_else(|| default_side_point(geometry, &tool.selected_curves));
        tool.side_point = Some(side_point);
        if let Some(dist) = pointer_offset_distance(geometry, &tool.selected_curves, side_point) {
            tool.pointer_distance_cm = Some(dist);
        }
        let distance_cm = if let Some(typed) = &tool.typed_distance {
            let Some(parsed) = super::sketch_offset_input::parse_offset_distance_cm(typed) else {
                tool.typed_invalid = true;
                tool.preview = None;
                return Ok(());
            };
            tool.typed_invalid = false;
            parsed
        } else {
            tool.typed_invalid = false;
            tool.pointer_distance_cm.unwrap_or(0.0)
        };
        if plan_sketch_offset(geometry, &tool.selected_curves, distance_cm, side_point).is_none() {
            tool.preview = None;
            return Ok(());
        }
        tool.preview = session
            .preview_sketch_offset(
                tool.edit.sketch,
                &tool.selected_curves,
                distance_cm,
                side_point,
            )
            .map_err(|cause| cause.to_string())?
            .map(|preview| ViewportSketchPreview::Resolved {
                plane: tool.edit.plane,
                geometry: Box::new(preview.geometry),
                members: preview.members,
            });
        Ok(())
    }
}

fn default_side_point(
    geometry: &oblikovati_model::sketch::Sketch2D,
    curves: &[SketchEntityId],
) -> [f64; 2] {
    let Some(&first) = curves.first() else {
        return [0.0, 0.0];
    };
    if let Ok(circle) = geometry.circle(first)
        && let Ok(center) = geometry.point(circle.center)
    {
        return [center.position[0] + circle.radius * 0.5, center.position[1]];
    }
    if let Ok(ellipse) = geometry.ellipse(first)
        && let Ok(center) = geometry.point(ellipse.center())
    {
        let axis = ellipse.major_axis();
        let r = ellipse.radii()[0] + 0.1;
        return [
            center.position[0] + axis[0] * r,
            center.position[1] + axis[1] * r,
        ];
    }
    if let Ok(line) = geometry.line(first)
        && let (Ok(a), Ok(b)) = (
            geometry.point(line.endpoints[0]),
            geometry.point(line.endpoints[1]),
        )
    {
        let mid = [
            0.5 * (a.position[0] + b.position[0]),
            0.5 * (a.position[1] + b.position[1]),
        ];
        let dx = b.position[0] - a.position[0];
        let dy = b.position[1] - a.position[1];
        let len = dx.hypot(dy).max(1e-6);
        return [mid[0] - dy / len * 0.1, mid[1] + dx / len * 0.1];
    }
    [0.0, 0.0]
}
