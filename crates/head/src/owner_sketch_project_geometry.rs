// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 2D Sketch Project Geometry, Break Link, and Replace Reference tool.
#[path = "owner_sketch_cut_edges.rs"]
pub(in crate::owner) mod cut_edges;
#[path = "owner_sketch_project_dwg.rs"]
mod dwg;
#[path = "owner_sketch_project_flat_pattern.rs"]
mod flat_pattern;
#[path = "owner_sketch_project_geometry_pick.rs"]
mod pick;
#[path = "owner_sketch_project_to_3d.rs"]
pub(in crate::owner) mod project_to_3d;

use super::super::sketch_picking::ordinary_click;
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_gui::{GuiSketchProjectGeometryAction, GuiSketchProjectGeometryMode};
use oblikovati_model::{feature::work_axis::WorkAxisReference, sketch::SketchEntityId};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};

pub(in crate::owner) const PROJECT_GEOMETRY_PROMPT: &str = "Select geometry to project";
pub(in crate::owner) const REPLACE_REFERENCE_PROMPT: &str =
    "Select an edge or curve to replace the reference with";

pub(crate) struct SketchProjectGeometryState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub mode: GuiSketchProjectGeometryMode,
    pub replace_target: Option<SketchEntityId>,
    pub project_to_3d: project_to_3d::SketchProjectTo3dState,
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
    pub(in crate::owner) fn sketch_project_geometry_command(
        &mut self,
        action: GuiSketchProjectGeometryAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchProjectGeometryAction::Start => self.start_sketch_project_geometry(),
            GuiSketchProjectGeometryAction::ProjectCutEdges => self.invoke_project_cut_edges(),
            GuiSketchProjectGeometryAction::ProjectFlatPattern => {
                self.start_sketch_project_flat_pattern()
            }
            GuiSketchProjectGeometryAction::ProjectDwgGeometry => {
                self.start_sketch_project_dwg_geometry()
            }
            GuiSketchProjectGeometryAction::ProjectTo3dSketch => self.start_sketch_project_to_3d(),
            GuiSketchProjectGeometryAction::ProjectTo3dSetFacesActive => {
                self.set_project_to_3d_faces_active()
            }
            GuiSketchProjectGeometryAction::ProjectTo3dPickOriginPlane(plane) => {
                self.pick_project_to_3d_origin_plane(plane)
            }
            GuiSketchProjectGeometryAction::ProjectTo3dConfirmOk => {
                self.confirm_sketch_project_to_3d()
            }
            GuiSketchProjectGeometryAction::ProjectTo3dCancel => {
                let res = self.cancel_sketch_project_geometry();
                self.part_scenes.invalidate_presentation();
                res
            }
            GuiSketchProjectGeometryAction::SelectProjected2dChild { sketch, feature } => {
                self.select_projected_2d_child(sketch, feature)
            }
            GuiSketchProjectGeometryAction::BreakProjected2dLink { sketch, feature } => {
                self.break_projected_2d_link(sketch, feature)
            }
            GuiSketchProjectGeometryAction::SetDwgSelectionMode(mode) => {
                self.set_sketch_project_dwg_mode(mode)
            }
            GuiSketchProjectGeometryAction::ToggleDwgOptionsMenu => {
                self.toggle_sketch_project_dwg_options()
            }
            GuiSketchProjectGeometryAction::ToggleDwgPin => self.toggle_sketch_project_dwg_pin(),
            GuiSketchProjectGeometryAction::ToggleDwgAutoFade => {
                self.toggle_sketch_project_dwg_auto_fade()
            }
            GuiSketchProjectGeometryAction::OpenProjectionFlyout => self.open_projection_flyout(),
            GuiSketchProjectGeometryAction::CloseProjectionFlyout => self.close_projection_flyout(),
            GuiSketchProjectGeometryAction::ToggleCutEdgesDiagnosticDetails => {
                self.toggle_cut_edges_diagnostic_details()
            }
            GuiSketchProjectGeometryAction::DismissCutEdgesDiagnostic => {
                self.dismiss_cut_edges_diagnostic()
            }
            GuiSketchProjectGeometryAction::ConfirmOk | GuiSketchProjectGeometryAction::Cancel => {
                self.cancel_sketch_project_geometry()
            }
            GuiSketchProjectGeometryAction::PickOriginAxis(axis) => {
                self.project_origin_axis_from_browser(axis)
            }
            GuiSketchProjectGeometryAction::PickOriginCenter => {
                self.project_origin_center_from_browser()
            }
            GuiSketchProjectGeometryAction::BreakLink { token, entity } => {
                self.break_sketch_projection_link_context(token, entity)
            }
            GuiSketchProjectGeometryAction::StartReplaceReference { token, entity } => {
                self.start_replace_reference_context(token, entity)
            }
        }
    }

    pub(in crate::owner) fn gui_sketch_project_geometry_mode(
        &self,
    ) -> Option<GuiSketchProjectGeometryMode> {
        let Some(SketchToolState::ProjectGeometry(tool)) = &self.sketch_tool else {
            return None;
        };
        self.sketch_context_valid(tool.edit.document, tool.edit.sketch, tool.generation)
            .then_some(tool.mode)
    }

    fn start_sketch_project_geometry(&mut self) -> Result<bool, String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.require_project_transaction_clear(edit.document)?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::ProjectGeometry(Box::new(
            SketchProjectGeometryState {
                edit,
                generation,
                mode: GuiSketchProjectGeometryMode::Project,
                replace_target: None,
                project_to_3d: Default::default(),
            },
        )));
        self.placement_notice(PROJECT_GEOMETRY_PROMPT.into());
        Ok(true)
    }

    fn cancel_sketch_project_geometry(&mut self) -> Result<bool, String> {
        if !matches!(self.sketch_tool, Some(SketchToolState::ProjectGeometry(_))) {
            return Ok(false);
        }
        self.retire_sketch_tool()?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(true)
    }

    fn project_origin_axis_from_browser(
        &mut self,
        axis: WorkAxisReference,
    ) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = &self.sketch_tool else {
            return Ok(false);
        };
        if tool.mode != GuiSketchProjectGeometryMode::Project {
            return Ok(false);
        }
        let edit = tool.edit;
        let created = self
            .files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .run("Project Geometry", |snapshot, ids| {
                snapshot.project_origin_axis_into_sketch(axis, edit.sketch, edit.plane, ids)
            })
            .map_err(|e| e.to_string())?;
        if created.is_some() {
            let generation = self.capture_sketch_tool_context()?.1;
            if let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() {
                tool.generation = generation;
            }
            self.placement_notice(PROJECT_GEOMETRY_PROMPT.into());
            return Ok(true);
        }
        Ok(false)
    }

    fn project_origin_center_from_browser(&mut self) -> Result<bool, String> {
        let Some(SketchToolState::ProjectGeometry(tool)) = &self.sketch_tool else {
            return Ok(false);
        };
        if tool.mode != GuiSketchProjectGeometryMode::Project {
            return Ok(false);
        }
        let edit = tool.edit;
        let created = self
            .files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .run("Project Geometry", |snapshot, ids| {
                snapshot.project_origin_center_point_into_sketch(edit.sketch, edit.plane, ids)
            })
            .map_err(|e| e.to_string())?;
        if created.is_some() {
            let generation = self.capture_sketch_tool_context()?.1;
            if let Some(SketchToolState::ProjectGeometry(tool)) = self.sketch_tool.as_mut() {
                tool.generation = generation;
            }
            self.placement_notice(PROJECT_GEOMETRY_PROMPT.into());
            return Ok(true);
        }
        Ok(false)
    }

    fn break_sketch_projection_link_context(
        &mut self,
        token: u64,
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        let edit = self.require_projection_context(token)?;
        self.sketch_memory.context = None;
        let changed = self
            .files
            .commands(edit.document)
            .map_err(|e| e.to_string())?
            .run("Break Link", |snapshot, _| {
                snapshot.break_sketch_projection_link(edit.sketch, entity)
            })
            .map_err(|e| e.to_string())?;
        self.command_notice = Some(DesktopCommandNotice::Ready);
        Ok(changed)
    }

    fn start_replace_reference_context(
        &mut self,
        token: u64,
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        let edit = self.require_projection_context(token)?;
        self.sketch_memory.context = None;
        let (_, generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        self.clear_geometric_picks(edit)?;
        self.sketch_tool = Some(SketchToolState::ProjectGeometry(Box::new(
            SketchProjectGeometryState {
                edit,
                generation,
                mode: GuiSketchProjectGeometryMode::ReplaceReference,
                replace_target: Some(entity),
                project_to_3d: Default::default(),
            },
        )));
        self.placement_notice(REPLACE_REFERENCE_PROMPT.into());
        Ok(true)
    }

    fn require_projection_context(&self, token: u64) -> Result<HeadSketchEdit, String> {
        let Some(target) = self.sketch_memory.context.as_ref() else {
            return Err("projection context: expected an active sketch context menu".into());
        };
        let Some(edit) = self.active_sketch_edit() else {
            return Err("projection context: expected an active sketch edit".into());
        };
        if target.token != token || target.document != edit.document || target.sketch != edit.sketch
        {
            return Err("projection context: stale context menu token".into());
        }
        Ok(edit)
    }

    fn require_project_transaction_clear(&self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        if !session.in_transaction() {
            return Ok(());
        }
        Err(format!(
            "sketch project geometry in document {document}: expected no open transaction"
        ))
    }

    pub(in crate::owner) fn process_sketch_project_geometry(
        &mut self,
        mut tool: Box<SketchProjectGeometryState>,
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
        let Some((pixel, _)) = ordinary_click(event).filter(|_| !window.navigation_active()) else {
            self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
            return false;
        };
        match tool.mode {
            GuiSketchProjectGeometryMode::Project => {
                let outcome = self.project_geometry_at_pixel(&mut tool, pixel, window);
                self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                outcome.unwrap_or_else(|cause| {
                    self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                    true
                })
            }
            GuiSketchProjectGeometryMode::ReplaceReference => {
                match self.replace_reference_at_pixel(&tool, pixel, window) {
                    Ok(true) => {
                        self.command_notice = Some(DesktopCommandNotice::Ready);
                        true
                    }
                    Ok(false) => {
                        self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                        false
                    }
                    Err(cause) => {
                        self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                        self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                        true
                    }
                }
            }
            GuiSketchProjectGeometryMode::ProjectDwg(status) => {
                let consumed = self.handle_sketch_project_dwg_click(status);
                self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                consumed
            }
            GuiSketchProjectGeometryMode::ProjectFlatPattern => {
                let outcome = self.project_flat_pattern_at_pixel(&mut tool, pixel, window);
                self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                outcome.unwrap_or_else(|cause| {
                    self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                    true
                })
            }
            GuiSketchProjectGeometryMode::ProjectTo3d(_) => {
                let outcome = self.handle_sketch_project_to_3d_click(&mut tool, pixel, window);
                self.sketch_tool = Some(SketchToolState::ProjectGeometry(tool));
                outcome.unwrap_or_else(|cause| {
                    self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                    true
                })
            }
        }
    }
}
