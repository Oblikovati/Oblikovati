// SPDX-License-Identifier: GPL-2.0-only
//! Extended Create Block options, Edit Block mode, insertion-point picking, and definition Properties.
use super::*;
use crate::{HeadSketchEdit, HeadWindow};
use oblikovati_gui::{
    GuiBlockDefinitionProperties, GuiSketchBlockAction, GuiSketchBlockState, GuiSketchTool,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    history::SketchBlockCreationOptions,
    sketch::{SketchEntityId, SketchPathMember, SketchPlacementGeometry, SketchPlacementRecipe},
};
use oblikovati_session::selection::{SelectionClickMode, SketchPickTarget};

/// Active in-place Edit Block context while a parent sketch remains open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::owner) struct EditingBlockState {
    pub(in crate::owner) document: u64,
    pub(in crate::owner) parent_sketch: DocumentSketchId,
    pub(in crate::owner) definition: String,
    pub(in crate::owner) instance: Option<SketchEntityId>,
}

/// Owner-side state for Create Block, Edit Block, and Circle tool memory.
#[derive(Clone, Debug, Default)]
pub(in crate::owner) struct BlockDialogState {
    pub(in crate::owner) created: Option<String>,
    pub(in crate::owner) insertion_point_pick_active: bool,
    pub(in crate::owner) insertion_point: Option<[f64; 2]>,
    pub(in crate::owner) create_failure: Option<String>,
    pub(in crate::owner) editing_block: Option<EditingBlockState>,
    pub(in crate::owner) last_circle_tool: Option<GuiSketchTool>,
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
    pub(in crate::owner) fn handle_sketch_block_action(
        &mut self,
        action: &GuiSketchBlockAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchBlockAction::SetPickMode { insertion_point } => {
                self.block_dialog.insertion_point_pick_active = *insertion_point;
                Ok(true)
            }
            GuiSketchBlockAction::Create {
                name,
                description,
                insertion_point_visible,
            } => self.create_selected_sketch_block_with_options(
                name,
                description,
                *insertion_point_visible,
            ),
            GuiSketchBlockAction::ResetCreateFailure => {
                self.block_dialog.create_failure = None;
                self.block_dialog.insertion_point = None;
                self.block_dialog.insertion_point_pick_active = false;
                if let Some(edit) = self.active_sketch_edit() {
                    self.store_sketch_click(edit, None, SelectionClickMode::Replace)?;
                }
                Ok(true)
            }
            GuiSketchBlockAction::EditBlock {
                definition,
                instance,
            } => self.enter_edit_block(definition, *instance),
            GuiSketchBlockAction::SetDefinitionColor { name, color } => {
                self.set_block_definition_color_from_gui(name, *color)
            }
            GuiSketchBlockAction::EditDefinition(_)
            | GuiSketchBlockAction::ToggleAutoproject
            | GuiSketchBlockAction::CancelPlacement => Ok(false),
        }
    }

    pub(super) fn create_selected_sketch_block_with_options(
        &mut self,
        name: &str,
        description: &str,
        insertion_point_visible: bool,
    ) -> Result<bool, String> {
        let edit = self
            .active_sketch_edit()
            .filter(|edit| Some(*edit) == self.block_selection)
            .ok_or("create block: expected the active block selection")?;
        let (entities, duplicate) = {
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let duplicate = session
                .snapshot()
                .sketches
                .block_definitions()
                .iter()
                .any(|def| def.name() == name);
            let entities: Vec<_> = session
                .selected_sketch_picks(edit.sketch)
                .iter()
                .filter_map(|pick| match pick.target() {
                    SketchPickTarget::Entity(id) => Some(id),
                    _ => None,
                })
                .collect();
            (entities, duplicate)
        };
        if duplicate {
            self.block_dialog.create_failure = Some("The new name is already used".into());
            self.block_dialog.created = None;
            return Ok(true);
        }
        if entities.is_empty() {
            return Err("create block selection []: expected one or more sketch entities".into());
        }
        let options = SketchBlockCreationOptions {
            insertion_point: self.block_dialog.insertion_point,
            description: description.into(),
            insertion_point_visible,
            allow_empty_name: true,
        };
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Create sketch block", |snapshot, reservations| {
                let instance_id = reservations
                    .allocate_sketch_entity()
                    .map_err(|cause| cause.to_string())?;
                snapshot
                    .create_sketch_block_with_options(
                        edit.sketch,
                        name,
                        &entities,
                        instance_id,
                        &options,
                    )
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.store_sketch_click(edit, None, SelectionClickMode::Replace)?;
        self.block_dialog.insertion_point = None;
        self.block_dialog.insertion_point_pick_active = false;
        self.block_dialog.create_failure = None;
        self.block_dialog.created = Some(name.into());
        Ok(true)
    }

    pub(in crate::owner) fn try_pick_block_insertion_point(
        &mut self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if self.block_selection != Some(edit) || !self.block_dialog.insertion_point_pick_active {
            return Ok(false);
        }
        let Some(cursor) = window.sketch_point(pixel, edit.plane)? else {
            return Ok(true);
        };
        let snapped = self.nearest_sketch_point_or_cursor(edit, pixel, cursor, window)?;
        self.block_dialog.insertion_point = Some(snapped);
        self.block_dialog.insertion_point_pick_active = false;
        Ok(true)
    }

    fn nearest_sketch_point_or_cursor(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        cursor: [f64; 2],
        window: &dyn HeadWindow,
    ) -> Result<[f64; 2], String> {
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
        let positions: Vec<[f64; 2]> = geometry.points().iter().map(|pt| pt.position).collect();
        let pixels = window.sketch_pixels(edit.plane, &positions)?;
        let mut best: Option<(f64, [f64; 2])> = None;
        for (pos, projected) in positions.into_iter().zip(pixels) {
            let dist = super::sketch_picking::screen_distance(projected, pixel);
            if dist <= super::sketch_picking::SKETCH_PICK_REACH
                && best.is_none_or(|(current, _)| dist < current)
            {
                best = Some((dist, pos));
            }
        }
        Ok(best.map_or(cursor, |(_, pos)| pos))
    }

    fn enter_edit_block(
        &mut self,
        definition: &str,
        instance: Option<SketchEntityId>,
    ) -> Result<bool, String> {
        let edit = self
            .active_sketch_edit()
            .ok_or("Edit Block: expected an active sketch")?;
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
            .any(|def| def.name() == definition)
        {
            return Err(format!(
                "Edit Block {definition:?}: expected an existing block definition"
            ));
        }
        let resolved_instance = instance.or_else(|| {
            session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .ok()
                .and_then(|placed| {
                    placed
                        .block_instances()
                        .iter()
                        .find(|item| item.definition() == definition)
                        .map(|item| item.id())
                })
        });
        self.retire_sketch_tool()?;
        self.store_sketch_click(edit, None, SelectionClickMode::Replace)?;
        self.block_dialog.editing_block = Some(EditingBlockState {
            document: edit.document,
            parent_sketch: edit.sketch,
            definition: definition.into(),
            instance: resolved_instance,
        });
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    pub(in crate::owner) fn remember_circle_tool(&mut self, tool: GuiSketchTool) {
        if matches!(
            tool,
            GuiSketchTool::Circle | GuiSketchTool::ThreePointCircle | GuiSketchTool::TangentCircle
        ) {
            self.block_dialog.last_circle_tool = Some(tool);
        }
    }

    pub(in crate::owner) fn finish_editing_block_or_sketch(&mut self) -> Result<bool, String> {
        if !self.finish_editing_block()? {
            self.finish_sketch_edit()?;
        }
        Ok(true)
    }

    pub(in crate::owner) fn finish_editing_block(&mut self) -> Result<bool, String> {
        if self.block_dialog.editing_block.take().is_none() {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    pub(in crate::owner) fn is_editing_block(
        &self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> bool {
        self.block_dialog
            .editing_block
            .as_ref()
            .is_some_and(|eb| eb.document == document && eb.parent_sketch == sketch)
    }

    pub(in crate::owner) fn commit_recipe_to_editing_block(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        recipe: &SketchPlacementRecipe,
    ) -> Result<(), String> {
        let eb = self
            .block_dialog
            .editing_block
            .clone()
            .filter(|eb| eb.document == document && eb.parent_sketch == sketch)
            .ok_or("edit block commit: expected an active Edit Block session")?;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Edit block geometry", |snapshot, ids| {
                let instance = eb.instance.and_then(|id| {
                    snapshot
                        .sketches
                        .get(sketch)
                        .ok()
                        .and_then(|placed| placed.block_instances().iter().find(|b| b.id() == id))
                        .cloned()
                });
                let map_point = |pt: [f64; 2]| -> Result<[f64; 2], String> {
                    match &instance {
                        Some(inst) => inst.to_definition(pt).map_err(|cause| cause.to_string()),
                        None => Ok(pt),
                    }
                };
                let scale_factor = instance.as_ref().map_or(1.0, |inst| inst.scale().abs());
                let geometry = snapshot
                    .sketches
                    .block_definition_geometry_mut(&eb.definition)
                    .map_err(|cause| cause.to_string())?;
                let mut point_ids = Vec::with_capacity(recipe.points.len());
                for &pt in &recipe.points {
                    let id = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    let local = map_point(pt)?;
                    geometry
                        .add_point(id, local)
                        .map_err(|cause| cause.to_string())?;
                    point_ids.push(id);
                }
                for member in &recipe.members {
                    match member.geometry {
                        SketchPlacementGeometry::Point(_) => {}
                        SketchPlacementGeometry::Circle { center, radius } => {
                            let center_id = *point_ids.get(center).ok_or_else(|| {
                                format!("edit block circle center {center}: out of range")
                            })?;
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            geometry
                                .add_circle(id, center_id, radius / scale_factor)
                                .map_err(|cause| cause.to_string())?;
                        }
                        SketchPlacementGeometry::Path(SketchPathMember::Line([a, b])) => {
                            let p0 = *point_ids.get(a).ok_or_else(|| {
                                format!("edit block line start {a}: out of range")
                            })?;
                            let p1 = *point_ids
                                .get(b)
                                .ok_or_else(|| format!("edit block line end {b}: out of range"))?;
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            geometry
                                .add_line(id, [p0, p1])
                                .map_err(|cause| cause.to_string())?;
                        }
                        SketchPlacementGeometry::Path(SketchPathMember::Arc {
                            center,
                            endpoints: [start, end],
                            counter_clockwise,
                        }) => {
                            let c = *point_ids.get(center).ok_or("edit block arc center")?;
                            let s = *point_ids.get(start).ok_or("edit block arc start")?;
                            let e = *point_ids.get(end).ok_or("edit block arc end")?;
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            geometry
                                .add_arc(id, c, [s, e], counter_clockwise)
                                .map_err(|cause| cause.to_string())?;
                        }
                        SketchPlacementGeometry::Ellipse {
                            center,
                            major_axis,
                            radii,
                        } => {
                            let c = *point_ids.get(center).ok_or("edit block ellipse center")?;
                            let id = ids
                                .allocate_sketch_entity()
                                .map_err(|cause| cause.to_string())?;
                            let ellipse = oblikovati_model::sketch::SketchEllipse2D::new(
                                id,
                                c,
                                major_axis,
                                [radii[0] / scale_factor, radii[1] / scale_factor],
                            )
                            .map_err(|cause| cause.to_string())?;
                            geometry
                                .add_ellipse(ellipse)
                                .map_err(|cause| cause.to_string())?;
                        }
                    }
                }
                Ok::<_, String>(())
            })
            .map_err(|cause| cause.to_string())
    }

    fn set_block_definition_color_from_gui(
        &mut self,
        name: &str,
        color: Option<[u8; 3]>,
    ) -> Result<bool, String> {
        let document = self
            .files
            .workspace()
            .active_document()
            .ok_or("block definition properties: expected an active document")?;
        let api_color = color.map(|[r, g, b]| oblikovati_api::types::Color {
            r,
            g,
            b,
            opacity: 1.0,
            source: oblikovati_api::types::OVERRIDE_COLOR_SOURCE,
        });
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Set block definition properties", |snapshot, _| {
                snapshot
                    .sketches
                    .set_block_definition_color(name, api_color.clone())
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(in crate::owner) fn gui_sketch_block_state(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
    ) -> GuiSketchBlockState {
        let snapshot = session.snapshot();
        let definition_properties = snapshot
            .sketches
            .block_definitions()
            .iter()
            .map(|def| {
                let def_color = def.color().map(|c| [c.r, c.g, c.b]);
                let instance_colors: Vec<Option<[u8; 3]>> = snapshot
                    .sketches
                    .sketches()
                    .iter()
                    .flat_map(|sk| sk.block_instances())
                    .filter(|inst| inst.definition() == def.name())
                    .map(|inst| inst.color().map(|c| [c.r, c.g, c.b]))
                    .collect();
                let mixed_color = def_color.is_none()
                    && instance_colors
                        .first()
                        .is_some_and(|first| instance_colors.iter().any(|c| c != first));
                let scale = if def_color.is_some() { Some(1.0) } else { None };
                GuiBlockDefinitionProperties {
                    name: def.name().into(),
                    color: def_color,
                    mixed_color,
                    scale,
                }
            })
            .collect();
        GuiSketchBlockState {
            insertion_point_pick_active: self.block_dialog.insertion_point_pick_active,
            insertion_point: self.block_dialog.insertion_point,
            create_failure: self.block_dialog.create_failure.clone(),
            editing_block: self
                .block_dialog
                .editing_block
                .as_ref()
                .map(|eb| eb.definition.clone()),
            last_circle_tool: self.block_dialog.last_circle_tool,
            definition_properties,
        }
    }
}
