// SPDX-License-Identifier: GPL-2.0-only
//! Repeated block placement uses the same typed API as external clients.
use super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_api::{client::Client, wire::AddSketchBlockArgs};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportSketchPreview,
};

pub(crate) struct SketchBlockPlacement {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub name: String,
    pub preview: Option<ViewportSketchPreview>,
}

/// Active standalone block-definition edit backed by a hidden scratch sketch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockDefinitionEdit {
    pub document: u64,
    pub definition: String,
    pub scratch_sketch: oblikovati_model::document_sketch::DocumentSketchId,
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
    pub(super) fn start_block_placement(&mut self, name: &str) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        if !session
            .snapshot()
            .sketches
            .block_definitions()
            .iter()
            .any(|item| item.name() == name)
        {
            return Err(format!(
                "block definition {name:?}: expected an existing definition"
            ));
        }
        self.retire_sketch_tool()?;
        self.store_sketch_click(
            edit,
            None,
            oblikovati_session::selection::SelectionClickMode::Replace,
        )?;
        self.placement_notice(format!("Click the insertion point for block {name:?}."));
        self.sketch_tool = Some(SketchToolState::Block(Box::new(SketchBlockPlacement {
            edit,
            generation,
            name: name.into(),
            preview: None,
        })));
        Ok(true)
    }
    pub(super) fn process_block_placement(
        &mut self,
        mut tool: Box<SketchBlockPlacement>,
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
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        let result = self.block_placement_event(&mut tool, event, window);
        let changed = !matches!(result, Ok(false));
        if let Err(cause) = result {
            self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::Block(tool));
        changed
    }
    fn block_placement_event(
        &mut self,
        tool: &mut SketchBlockPlacement,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let (pixel, place) = match event {
            ViewportEvent::Input(ViewportInput::Motion { position, .. }) => (position, false),
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                modifiers,
            }) if !modifiers.alt && !modifiers.super_key => (position, true),
            _ => return Ok(false),
        };
        let Some(point) = self.snap_block_placement_point(tool.edit, pixel, window)? else {
            tool.preview = None;
            return Ok(true);
        };
        tool.preview = self.block_placement_preview(tool, point)?;
        if place {
            self.commit_block_placement(tool, point)?;
        }
        Ok(true)
    }
    fn snap_block_placement_point(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<[f64; 2]>, String> {
        let Some(raw) = window.sketch_point(pixel, edit.plane)? else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut candidates = Vec::with_capacity(geometry.points().len() + 1);
        candidates.push([0.0, 0.0]);
        for pt in geometry.points() {
            candidates.push(pt.position);
        }
        let mut best_px: Option<(f64, [f64; 2])> = None;
        let mut best_world: Option<(f64, [f64; 2])> = None;
        for candidate in candidates {
            if let Ok(projected) = window.sketch_pixel(edit.plane, candidate) {
                let d_px =
                    ((projected[0] - pixel[0]) as f64).hypot((projected[1] - pixel[1]) as f64);
                if d_px <= 12.0 && best_px.is_none_or(|(best, _)| d_px < best) {
                    best_px = Some((d_px, candidate));
                }
            } else {
                let d_w = (candidate[0] - raw[0]).hypot(candidate[1] - raw[1]);
                if d_w <= 0.25 && best_world.is_none_or(|(best, _)| d_w < best) {
                    best_world = Some((d_w, candidate));
                }
            }
        }
        Ok(Some(best_px.or(best_world).map_or(raw, |(_, pos)| pos)))
    }
    pub(super) fn gui_sketch_block_placement_status(
        &self,
    ) -> Option<oblikovati_gui::GuiSketchBlockPlacementStatus> {
        matches!(self.sketch_tool, Some(SketchToolState::Block(_))).then_some(
            oblikovati_gui::GuiSketchBlockPlacementStatus {
                autoproject: self.sketch_memory.block_autoproject,
            },
        )
    }
    pub(super) fn sketch_block_command(
        &mut self,
        action: &oblikovati_gui::GuiSketchBlockAction,
    ) -> Result<bool, String> {
        match action {
            oblikovati_gui::GuiSketchBlockAction::EditDefinition(name) => {
                self.begin_block_definition_edit(name)
            }
            oblikovati_gui::GuiSketchBlockAction::ToggleAutoproject => {
                self.sketch_memory.block_autoproject = !self.sketch_memory.block_autoproject;
                Ok(true)
            }
            oblikovati_gui::GuiSketchBlockAction::CancelPlacement => {
                if matches!(self.sketch_tool, Some(SketchToolState::Block(_))) {
                    self.sketch_tool = None;
                    self.command_notice = Some(DesktopCommandNotice::Ready);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            other => self.handle_sketch_block_action(other),
        }
    }
    fn begin_block_definition_edit(&mut self, name: &str) -> Result<bool, String> {
        if self.sketch_memory.block_definition_edit.is_some() {
            return Err("block definition edit: already editing a block definition".into());
        }
        let (document, plane) = if let Some(edit) = self.active_sketch_edit() {
            (edit.document, edit.plane)
        } else {
            let document = self
                .files
                .workspace()
                .active_document()
                .ok_or("edit block: expected an active document")?;
            (document, oblikovati_model::sketch::SketchPlane::xy())
        };
        let geometry = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .sketches
                .block_definitions()
                .iter()
                .find(|item| item.name() == name)
                .ok_or_else(|| {
                    format!("block definition {name:?}: expected an existing definition")
                })?
                .geometry()
                .clone()
        };
        self.retire_sketch_tool()?;
        self.sketch_edit = None;
        let scratch_name = format!("__block_edit_{name}");
        let scratch_sketch = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Edit Block", |snapshot, ids| {
                let id = ids.allocate_sketch().map_err(|e| e.to_string())?;
                let mut scratch_geometry = oblikovati_model::sketch::Sketch2D::default();
                if !geometry.entity_ids().is_empty() {
                    scratch_geometry
                        .copy_transformed_selection(
                            &geometry,
                            geometry.entity_ids(),
                            oblikovati_model::sketch::SketchSelectionTransform::Similarity {
                                position: [0.0, 0.0],
                                radians: 0.0,
                                scale: 1.0,
                            },
                            &mut || ids.allocate_sketch_entity(),
                        )
                        .map_err(|e| e.to_string())?;
                }
                snapshot
                    .sketches
                    .add(id, &scratch_name, plane, scratch_geometry)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(id)
            })
            .map_err(|cause| cause.to_string())?;
        self.watch_sketch_edit(document, scratch_sketch)?;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_sketch_isolated(true)?;
        self.sketch_memory.block_definition_edit = Some(BlockDefinitionEdit {
            document,
            definition: name.into(),
            scratch_sketch,
        });
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }
    pub(super) fn finish_block_definition_edit(
        &mut self,
        edit: BlockDefinitionEdit,
    ) -> Result<(), String> {
        let edited_geometry = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let raw = session
                .snapshot()
                .sketches
                .get(edit.scratch_sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let owned = raw.owned_entity_ids();
            if owned.is_empty() {
                oblikovati_model::sketch::Sketch2D::default()
            } else {
                raw.capture_selection(&owned)
                    .map_err(|cause| cause.to_string())?
            }
        };
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Finish Edit Block", |snapshot, _| {
                snapshot
                    .sketches
                    .replace_block_definition_geometry(&edit.definition, edited_geometry.clone())
                    .map_err(|e| e.to_string())?;
                snapshot
                    .sketches
                    .remove(edit.scratch_sketch)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.retire_sketch_tool()?;
        self.clear_sketch_isolation(edit.document)?;
        self.sketch_memory.curvature.discard_draft();
        self.sketch_edit = None;
        self.command_notice = Some(DesktopCommandNotice::PlacementPrompt {
            message: "Block definition updated.".into(),
        });
        Ok(())
    }
    fn block_placement_preview(
        &self,
        tool: &SketchBlockPlacement,
        point: [f64; 2],
    ) -> Result<Option<ViewportSketchPreview>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let definition = session
            .snapshot()
            .sketches
            .block_definitions()
            .iter()
            .find(|item| item.name() == tool.name)
            .ok_or_else(|| {
                format!(
                    "block definition {:?}: expected an existing definition",
                    tool.name
                )
            })?;
        let mut geometry = definition.geometry().clone();
        let members = geometry.entity_ids().to_vec();
        if members.is_empty() {
            return Ok(None);
        }
        geometry
            .translate_entities(&members, point)
            .map_err(|cause| cause.to_string())?;
        Ok(Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(geometry),
            members,
        }))
    }
    fn commit_block_placement(
        &mut self,
        tool: &mut SketchBlockPlacement,
        point: [f64; 2],
    ) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let sketch_index = crate::sketch_geometric::wire_sketch_index(
            &session.snapshot().sketches,
            tool.edit.sketch,
        )?;
        let scale = session.snapshot().parameters.units().working_scale();
        let request = AddSketchBlockArgs {
            sketch_index,
            definition: tool.name.clone(),
            position: Some(point.map(|value| value * scale).to_vec()),
            ..Default::default()
        };
        Client::new(self.document_host())
            .sketch()
            .add_block_instance(&request)
            .map_err(|cause| cause.to_string())?;
        tool.generation = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?
            .generation();
        Ok(())
    }
}
