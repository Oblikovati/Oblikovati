// SPDX-License-Identifier: GPL-2.0-only
//! Canvas selection, mirror-line validation, Self Symmetric option, and Apply commit for 2D Sketch Mirror.
use super::super::*;
use super::sketch_copy::{copy_pointer, is_cancel};
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{GuiSketchMirrorAction, GuiSketchMirrorStage, GuiSketchMirrorStatus};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::{is_self_symmetric_eligible, selection::SelectionClickMode};
use oblikovati_viewport::ViewportEvent;

const SELECT_GEOMETRY_PROMPT: &str = "Mirror: Select geometry";
const SELECT_MIRROR_LINE_PROMPT: &str = "Mirror: Select mirror line";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MirrorStage {
    Select,
    MirrorLine,
}

pub(crate) struct SketchMirrorState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: MirrorStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) mirror_line: Option<SketchEntityId>,
    pub(super) self_symmetric: bool,
}

impl SketchMirrorState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, MirrorStage::Select)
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
    pub(in crate::owner) fn sketch_mirror_command(
        &mut self,
        action: GuiSketchMirrorAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchMirrorAction::Start => self.start_sketch_mirror(),
            GuiSketchMirrorAction::Select => self.choose_mirror_select(),
            GuiSketchMirrorAction::ChooseMirrorLine => self.choose_mirror_line(),
            GuiSketchMirrorAction::SetSelfSymmetric(value) => self.set_mirror_self_symmetric(value),
            GuiSketchMirrorAction::Apply => self.apply_sketch_mirror(),
            GuiSketchMirrorAction::Done => self.finish_sketch_mirror(),
        }
    }

    fn start_sketch_mirror(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_alias.clear();
        self.sketch_tool = Some(SketchToolState::Mirror(Box::new(SketchMirrorState {
            edit,
            generation,
            stage: MirrorStage::Select,
            entities: Vec::new(),
            mirror_line: None,
            self_symmetric: false,
        })));
        self.placement_notice(SELECT_GEOMETRY_PROMPT.into());
        Ok(true)
    }

    fn choose_mirror_select(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Mirror(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        tool.stage = MirrorStage::Select;
        self.placement_notice(SELECT_GEOMETRY_PROMPT.into());
        Ok(true)
    }

    fn choose_mirror_line(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Mirror(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        tool.stage = MirrorStage::MirrorLine;
        self.placement_notice(SELECT_MIRROR_LINE_PROMPT.into());
        Ok(true)
    }

    fn set_mirror_self_symmetric(&mut self, value: bool) -> Result<bool, String> {
        let eligible = self.mirror_self_symmetric_available();
        let Some(SketchToolState::Mirror(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        if !eligible {
            tool.self_symmetric = false;
            return Ok(false);
        }
        tool.self_symmetric = value;
        Ok(true)
    }

    fn finish_sketch_mirror(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Mirror(_))) {
            return Ok(false);
        }
        self.sketch_alias.clear();
        self.retire_sketch_tool()?;
        self.placement_notice("Ready".into());
        Ok(true)
    }

    fn apply_sketch_mirror(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Mirror(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        let Some(mirror_line) = tool.mirror_line else {
            self.sketch_tool = Some(SketchToolState::Mirror(tool));
            return Ok(false);
        };
        if tool.entities.is_empty() {
            self.sketch_tool = Some(SketchToolState::Mirror(tool));
            return Ok(false);
        }
        let outcome = self
            .files
            .commands(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .mirror_sketch_entities(
                tool.edit.sketch,
                &tool.entities,
                mirror_line,
                tool.self_symmetric,
            );
        if let Err(cause) = outcome {
            self.sketch_tool = Some(SketchToolState::Mirror(tool));
            return Err(cause.to_string());
        }
        self.clear_geometric_picks(tool.edit)?;
        tool.entities.clear();
        tool.mirror_line = None;
        tool.self_symmetric = false;
        tool.stage = MirrorStage::Select;
        tool.generation = self.capture_sketch_tool_context()?.1;
        self.sketch_tool = Some(SketchToolState::Mirror(tool));
        self.placement_notice(SELECT_GEOMETRY_PROMPT.into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_mirror_status(&self) -> Option<GuiSketchMirrorStatus> {
        let Some(SketchToolState::Mirror(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let self_symmetric_available = self.mirror_self_symmetric_available();
        let has_mirror_line = tool.mirror_line.is_some();
        let apply_enabled = !tool.entities.is_empty() && has_mirror_line;
        Some(GuiSketchMirrorStatus {
            stage: match tool.stage {
                MirrorStage::Select => GuiSketchMirrorStage::Select,
                MirrorStage::MirrorLine => GuiSketchMirrorStage::MirrorLine,
            },
            selection_count: tool.entities.len(),
            has_mirror_line,
            apply_enabled,
            self_symmetric_available,
            self_symmetric: self_symmetric_available && tool.self_symmetric,
        })
    }

    fn mirror_self_symmetric_available(&self) -> bool {
        let Some(SketchToolState::Mirror(tool)) = &self.sketch_tool else {
            return false;
        };
        let Some(mirror_line) = tool.mirror_line else {
            return false;
        };
        if tool.entities.is_empty() {
            return false;
        }
        let Ok(session) = self.files.workspace().session(tool.edit.document) else {
            return false;
        };
        let Ok(sketch) = session.snapshot().sketches.get(tool.edit.sketch) else {
            return false;
        };
        is_self_symmetric_eligible(sketch.geometry(), &tool.entities, mirror_line)
    }

    pub(super) fn process_sketch_mirror(
        &mut self,
        mut tool: Box<SketchMirrorState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel(event) {
            self.sketch_alias.clear();
            self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        let outcome = self.mirror_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Mirror(tool));
        changed
    }

    fn mirror_event(
        &mut self,
        tool: &mut SketchMirrorState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = copy_pointer(event) else {
            return Ok(false);
        };
        if !click {
            return Ok(false);
        }
        match tool.stage {
            MirrorStage::Select => self.mirror_pick_source(tool, position, window),
            MirrorStage::MirrorLine => self.mirror_pick_line(tool, position, window),
        }
    }

    fn mirror_pick_source(
        &mut self,
        tool: &mut SketchMirrorState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let hit = match self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            super::super::sketch_picking::SketchPickFilter::Curves,
        )? {
            Some(hit) => hit,
            None => {
                let Some(hit) = self.resolve_sketch_hit(
                    tool.edit,
                    pixel,
                    window,
                    super::super::sketch_picking::SketchPickFilter::Any,
                )?
                else {
                    return Ok(false);
                };
                hit
            }
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), SelectionClickMode::Toggle)?;
        if let Some(pos) = tool.entities.iter().position(|id| *id == hit.entity) {
            tool.entities.remove(pos);
        } else {
            tool.entities.push(hit.entity);
        }
        self.sync_mirror_self_symmetric(tool);
        Ok(true)
    }

    fn mirror_pick_line(
        &mut self,
        tool: &mut SketchMirrorState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            super::super::sketch_picking::SketchPickFilter::Lines,
        )?
        else {
            return Ok(false);
        };
        tool.mirror_line = Some(hit.entity);
        self.sync_mirror_self_symmetric(tool);
        Ok(true)
    }

    fn sync_mirror_self_symmetric(&self, tool: &mut SketchMirrorState) {
        let Some(mirror_line) = tool.mirror_line else {
            tool.self_symmetric = false;
            return;
        };
        let eligible = self
            .files
            .workspace()
            .session(tool.edit.document)
            .ok()
            .and_then(|session| {
                let placed = session.snapshot().sketches.get(tool.edit.sketch).ok()?;
                Some(is_self_symmetric_eligible(
                    placed.geometry(),
                    &tool.entities,
                    mirror_line,
                ))
            })
            .unwrap_or(false);
        if !eligible {
            tool.self_symmetric = false;
        }
    }
}
