// SPDX-License-Identifier: GPL-2.0-only
//! Canvas selection, repeated placement, and typed commit for the sketch Copy command.
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_api::{client::Client, wire::TransformSketchArgs};
use oblikovati_gui::{GuiSketchCopyAction, GuiSketchCopyStage, GuiSketchCopyStatus};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportPhysicalKey,
    ViewportSketchPreview,
};

#[path = "owner_sketch_copy_extras.rs"]
mod extras;
pub(in crate::owner) use extras::SketchClipboardPayload;

#[derive(Clone, Copy, Debug)]
pub(super) enum CopyStage {
    Geometry,
    Base,
    Target([f64; 2]),
}

pub(crate) struct SketchCopyState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub(super) stage: CopyStage,
    pub(super) entities: Vec<SketchEntityId>,
    pub(super) clipboard: bool,
    pub(super) base_generation: u64,
    pub(super) pointer: Option<[f64; 2]>,
    pub preview: Option<ViewportSketchPreview>,
}

impl SketchCopyState {
    pub(crate) fn accepts_geometry(&self) -> bool {
        matches!(self.stage, CopyStage::Geometry)
    }
}

pub(super) fn is_cancel(event: ViewportEvent) -> bool {
    matches!(
        event,
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true
        }) | ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: ViewportPhysicalKey::Escape,
            pressed: true,
            ..
        })
    )
}

pub(super) fn copy_pointer(event: ViewportEvent) -> Option<([i32; 2], bool)> {
    match event {
        ViewportEvent::Input(ViewportInput::Motion { position, .. }) => Some((position, false)),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }) if !modifiers.alt && !modifiers.super_key => Some((position, true)),
        _ => None,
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
    pub(in crate::owner) fn sketch_copy_command(
        &mut self,
        action: GuiSketchCopyAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchCopyAction::Start => self.start_sketch_copy(),
            GuiSketchCopyAction::Select => self.choose_copy_select(),
            GuiSketchCopyAction::SetOptimizeSingle(value) => self.set_copy_optimize_single(value),
            GuiSketchCopyAction::SetClipboard(value) => self.set_copy_clipboard(value),
            GuiSketchCopyAction::ChooseBase => self.choose_copy_base(),
            GuiSketchCopyAction::Done => {
                if !matches!(self.sketch_tool, Some(SketchToolState::Copy(_))) {
                    return Ok(false);
                }
                self.sketch_alias.clear();
                self.retire_sketch_tool()?;
                self.placement_notice("Ready".into());
                Ok(true)
            }
        }
    }

    fn start_sketch_copy(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_move_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_alias.clear();
        self.sketch_memory.triad_pick = None;
        self.sketch_tool = Some(SketchToolState::Copy(Box::new(SketchCopyState {
            edit,
            generation,
            stage: CopyStage::Geometry,
            entities: Vec::new(),
            clipboard: false,
            base_generation: 0,
            pointer: None,
            preview: None,
        })));
        self.sketch_memory.repeat_command = Some(oblikovati_gui::GuiSketchRepeat::Copy);
        self.placement_notice("Copy: Select geometry".into());
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_copy_stage(&self) -> Option<GuiSketchCopyStatus> {
        let Some(SketchToolState::Copy(tool)) = &self.sketch_tool else {
            return None;
        };
        if !self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation) {
            return None;
        }
        let stage = match tool.stage {
            CopyStage::Geometry => GuiSketchCopyStage::Geometry,
            CopyStage::Base => GuiSketchCopyStage::Base,
            CopyStage::Target(_) => GuiSketchCopyStage::Target,
        };
        Some(GuiSketchCopyStatus {
            stage,
            selection_count: tool.entities.len(),
            optimize_single: self.sketch_memory.copy_optimize_single,
            clipboard: tool.clipboard,
            base_generation: tool.base_generation,
        })
    }

    fn choose_copy_select(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::Copy(tool)) = self.sketch_tool.as_mut() else {
            return Err("copy select: expected an active Copy tool".into());
        };
        tool.stage = CopyStage::Geometry;
        tool.preview = None;
        self.placement_notice("Copy: Select geometry".into());
        Ok(true)
    }

    fn set_copy_optimize_single(&mut self, value: bool) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::Copy(_))) {
            return Err(format!(
                "copy optimization {value}: expected an active Copy tool"
            ));
        }
        self.sketch_memory.copy_optimize_single = value;
        Ok(true)
    }

    fn set_copy_clipboard(&mut self, value: bool) -> Result<bool, String> {
        let Some(SketchToolState::Copy(tool)) = self.sketch_tool.as_mut() else {
            return Err(format!(
                "copy clipboard {value}: expected an active Copy tool"
            ));
        };
        tool.clipboard = value;
        Ok(true)
    }

    fn choose_copy_base(&mut self) -> Result<bool, String> {
        let action = oblikovati_gui::GuiShellAction::SketchCopy(GuiSketchCopyAction::ChooseBase);
        if !action.enabled(&self.gui_command_state()?) {
            return Err(
                "copy base: expected selected geometry in an active sketch without a transaction"
                    .into(),
            );
        }
        let (edit, entities) = match &self.sketch_tool {
            Some(SketchToolState::Copy(tool)) => (tool.edit, tool.entities.clone()),
            _ => return Err("copy base: expected an active Copy tool".into()),
        };
        self.sketch_memory.triad = self.copy_selection_center(edit, &entities);
        let Some(SketchToolState::Copy(tool)) = self.sketch_tool.as_mut() else {
            return Err("copy base: expected an active Copy tool".into());
        };
        tool.stage = CopyStage::Base;
        tool.preview = None;
        self.placement_notice("Copy: Select base point".into());
        Ok(true)
    }

    pub(super) fn process_sketch_copy(
        &mut self,
        mut tool: Box<SketchCopyState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if self.sketch_memory.triad_pick.is_some() {
            let result = self.copy_triad_event(&tool, event, window);
            if let Err(cause) = result {
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            self.sketch_tool = Some(SketchToolState::Copy(tool));
            return true;
        }
        if is_cancel(event) {
            self.sketch_alias.clear();
            self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        let outcome = self.copy_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Copy(tool));
        changed
    }

    fn copy_event(
        &mut self,
        tool: &mut SketchCopyState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((position, click)) = copy_pointer(event) else {
            return Ok(false);
        };
        match tool.stage {
            CopyStage::Geometry if click => self.copy_select(tool, position, window),
            CopyStage::Base => self.copy_base(tool, position, click, window),
            CopyStage::Target(base) => self.copy_target(tool, base, position, click, window),
            _ => Ok(false),
        }
    }

    fn copy_select(
        &mut self,
        tool: &mut SketchCopyState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(hit) = self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            super::super::sketch_picking::SketchPickFilter::Any,
        )?
        else {
            return Ok(false);
        };
        let single = self.sketch_memory.copy_optimize_single;
        let mode = if single {
            SelectionClickMode::Replace
        } else {
            SelectionClickMode::Toggle
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), mode)?;
        if single {
            tool.entities.clear();
            tool.entities.push(hit.entity);
            self.sketch_memory.triad = self.copy_selection_center(tool.edit, &tool.entities);
            tool.stage = CopyStage::Base;
            self.placement_notice("Copy: Select base point".into());
        } else if let Some(index) = tool.entities.iter().position(|id| *id == hit.entity) {
            tool.entities.remove(index);
        } else {
            tool.entities.push(hit.entity);
        }
        Ok(true)
    }

    fn copy_base(
        &mut self,
        tool: &mut SketchCopyState,
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(base) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(false);
        };
        tool.pointer = Some(base);
        if !click {
            return Ok(true);
        }
        self.set_copy_base(tool, base);
        Ok(true)
    }

    pub(super) fn set_copy_base(&mut self, tool: &mut SketchCopyState, base: [f64; 2]) {
        self.sketch_memory.triad = Some(base);
        tool.base_generation = tool.base_generation.wrapping_add(1);
        tool.stage = CopyStage::Target(base);
        self.placement_notice("Copy: Select end point".into());
    }

    fn copy_target(
        &mut self,
        tool: &mut SketchCopyState,
        base: [f64; 2],
        pixel: [i32; 2],
        click: bool,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        tool.preview = None;
        let Some(point) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(true);
        };
        tool.pointer = Some(point);
        self.copy_to_point(tool, base, point, click)
    }

    pub(super) fn copy_to_point(
        &mut self,
        tool: &mut SketchCopyState,
        base: [f64; 2],
        point: [f64; 2],
        click: bool,
    ) -> Result<bool, String> {
        tool.preview = None;
        let vector = std::array::from_fn(|axis| point[axis] - base[axis]);
        if vector == [0., 0.] {
            return Ok(true);
        }
        self.require_move_transaction_clear(tool.edit.document)?;
        let preview = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|e| e.to_string())?;
            session
                .preview_sketch_copy(tool.edit.sketch, &tool.entities, vector)
                .map_err(|e| e.to_string())?
        };
        tool.preview = Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(preview.geometry),
            members: preview.members,
        });
        if click {
            self.commit_sketch_copy(tool, base, vector)?;
        }
        Ok(true)
    }

    fn commit_sketch_copy(
        &mut self,
        tool: &mut SketchCopyState,
        base: [f64; 2],
        vector: [f64; 2],
    ) -> Result<(), String> {
        let request = self.sketch_copy_request(tool.edit, &tool.entities, vector)?;
        Client::new(self.document_host())
            .sketch()
            .transform(&request)
            .map_err(|e| e.to_string())?;
        if tool.clipboard {
            self.sketch_memory.clipboard = Some(SketchClipboardPayload {
                document: tool.edit.document,
                sketch: tool.edit.sketch,
                entities: tool.entities.clone(),
                base,
            });
        }
        tool.generation = self.capture_sketch_tool_context()?.1;
        tool.preview = None;
        tool.pointer = None;
        self.placement_notice("Copy: Select end point".into());
        Ok(())
    }

    pub(super) fn sketch_copy_request(
        &self,
        edit: HeadSketchEdit,
        entities: &[SketchEntityId],
        vector: [f64; 2],
    ) -> Result<TransformSketchArgs, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?;
        let snapshot = session.snapshot();
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&snapshot.sketches, edit.sketch)?;
        let scale = snapshot.parameters.units().working_scale();
        Ok(TransformSketchArgs {
            sketch_index,
            op: "copy".into(),
            entities: Some(entities.iter().map(|id| id.0).collect()),
            vector: Some(vector.map(|v| v * scale).to_vec()),
            ..Default::default()
        })
    }
}
