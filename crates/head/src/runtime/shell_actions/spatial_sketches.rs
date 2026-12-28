// SPDX-License-Identifier: GPL-2.0-only
//! The 3D sketch that the user edits, and the 3D sketches of the Model Browser (#4426).
//!
//! The API counts the 3D sketches from zero. The browser and the selection use the identity in
//! the document, which no 2D sketch has too.

use super::{WireRequest, requests};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_command_core::{PanelControlSpec, PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DocumentSketchId, FeatureId};
use oblikovati_gui::{GuiShellAction, Sketch3DPanelKind};
use oblikovati_workspace::DocumentFiles;

const SILHOUETTE_CHILD_TAG: u64 = 1 << 60;
const PROJECT_CHILD_TAG: u64 = 1 << 61;

pub(in crate::runtime) type SpatialSketchRow = (DocumentSketchId, bool, Vec<(DocumentSketchId, String)>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpatialChildKind {
    Silhouette,
    ProjectToSurface,
}

#[derive(Clone, Debug)]
struct SpatialChildRow {
    name: String,
    kind: SpatialChildKind,
    sketch_id: DocumentSketchId,
    entity_id: u64,
}

fn spatial_child_row_id(tag: u64, sketch: DocumentSketchId, entity: u64) -> DocumentSketchId {
    DocumentSketchId(tag | ((sketch.0 & 0x000F_FFFF) << 24) | (entity & 0x00FF_FFFF))
}

type Request = Result<WireRequest, String>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start, open, or finish a 3D sketch; false for each other command.
    pub(in crate::runtime) fn try_spatial_sketch_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command == "Sketch3D.Point" {
            self.clear_model_items();
            return Ok(false);
        }
        if command == "Sketch3D.Dimension" && self.is_spatial_driven_dimension() {
            self.open_driven_spatial_dimension();
            return Ok(true);
        }
        self.run_spatial_sketch_toggle(command)
    }

    fn run_spatial_sketch_toggle(&mut self, command: &str) -> Result<bool, String> {
        match command {
            "Sketch3D.Start" | "Sketch.Create3D" => self.start_spatial_sketch()?,
            "Sketch3D.Edit" => self.edit_chosen_spatial_sketch()?,
            "Sketch3D.Finish" => self.finish_spatial_sketch()?,
            "Sketch3D.Construction" => self.toggle_spatial_construction()?,
            "Sketch3D.PolygonVisibility" => self.toggle_spatial_polygon_visibility()?,
            "Sketch3D.DrivenDimension" => self.toggle_spatial_driven_dimension()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The new sketch is open at once. This is one undo step.
    fn start_spatial_sketch(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err("3D sketch: expected an open part document".into());
        }
        self.leave_edited_sketch()?;
        let sketch_index = wire_count(self.spatial_sketches().len())?;
        let requests = [
            WireRequest::new(METHOD_SKETCH3_D_CREATE, &CreateSketch3DArgs::default())?,
            open_request(sketch_index)?,
        ];
        self.run_as_one_step("Create 3D Sketch", &requests)?;
        self.status_message = "Editing 3D sketch".into();
        Ok(())
    }

    fn edit_chosen_spatial_sketch(&mut self) -> Result<(), String> {
        let chosen = self.selected_browser_sketch().map(DocumentSketchId);
        if let Some(child) = chosen.and_then(|id| self.find_spatial_child(id)) {
            return self.open_spatial_child_edit(&child);
        }
        let index = chosen.and_then(|id| self.spatial_index(id));
        let index =
            index.ok_or("Edit 3D Sketch: expected one 3D sketch, selected in the browser")?;
        self.leave_edited_sketch()?;
        self.run_request(&open_request(index)?)?;
        self.status_message = "Editing 3D sketch".into();
        Ok(())
    }

    fn find_spatial_child(&self, id: DocumentSketchId) -> Option<SpatialChildRow> {
        let part = self.workspace.active_document()?.as_part()?;
        for sketch in part.document().sketches().spatial_sketches() {
            let sid = sketch.id();
            for c in sketch.silhouette_curves() {
                let row_id = spatial_child_row_id(SILHOUETTE_CHILD_TAG, sid, c.id.0);
                if row_id == id {
                    return Some(SpatialChildRow {
                        name: format!("Silhouette Curve{}", c.ordinal),
                        kind: SpatialChildKind::Silhouette,
                        sketch_id: sid,
                        entity_id: c.id.0,
                    });
                }
            }
            for c in sketch.projected_curves() {
                let row_id = spatial_child_row_id(PROJECT_CHILD_TAG, sid, c.id.0);
                if row_id == id {
                    return Some(SpatialChildRow {
                        name: format!("Project to Surface{}", c.ordinal),
                        kind: SpatialChildKind::ProjectToSurface,
                        sketch_id: sid,
                        entity_id: c.id.0,
                    });
                }
            }
        }
        None
    }

    fn open_spatial_child_edit(&mut self, child: &SpatialChildRow) -> Result<(), String> {
        match child.kind {
            SpatialChildKind::Silhouette => self.open_silhouette_child_edit(child),
            SpatialChildKind::ProjectToSurface => self.open_project_child_edit(child),
        }
    }

    fn open_silhouette_child_edit(&mut self, child: &SpatialChildRow) -> Result<(), String> {
        let curve = self
            .workspace
            .active_document()
            .and_then(|it| it.as_part())
            .and_then(|part| {
                part.document()
                    .sketches()
                    .spatial_sketches()
                    .iter()
                    .find(|s| s.id() == child.sketch_id)
                    .and_then(|s| s.silhouette_curves().iter().find(|c| c.id.0 == child.entity_id))
                    .cloned()
            })
            .ok_or_else(|| format!("Edit {}: silhouette curve not found", child.name))?;
        let mode = FeatureId::new(child.entity_id)
            .map(|target_id| ToolLaunchMode::Edit { target_id })
            .unwrap_or(ToolLaunchMode::Create);
        self.open_sketch3d_panel(Sketch3DPanelKind::SilhouetteCurve, mode);
        let [dx, dy, dz] = curve.direction;
        let dir = if dx.abs() >= dy.abs() && dx.abs() >= dz.abs() {
            "origin/axis/x"
        } else if dy.abs() >= dz.abs() {
            "origin/axis/y"
        } else {
            "origin/axis/z"
        };
        let body_ref = self
            .active_body_rows()
            .ok()
            .and_then(|rows| rows.into_iter().find(|b| b.name == curve.body_name))
            .map_or_else(|| "body/0".to_owned(), |b| format!("body/{}", b.index));
        let _ = self.apply_sketch3d_field_edit("faces", PanelValue::Selection(vec![body_ref]));
        let _ = self.apply_sketch3d_field_edit("direction", PanelValue::Selection(vec![dir.into()]));
        let _ = self.apply_sketch3d_field_edit(
            "excludeStraightFaces",
            PanelValue::Toggle(curve.exclude_straight_faces),
        );
        let _ = self.apply_sketch3d_field_edit(
            "excludeInternalFaces",
            PanelValue::Toggle(curve.exclude_internal_faces),
        );
        self.status_message = "Select faces to exclude".into();
        Ok(())
    }

    fn open_project_child_edit(&mut self, child: &SpatialChildRow) -> Result<(), String> {
        let curve = self
            .workspace
            .active_document()
            .and_then(|it| it.as_part())
            .and_then(|part| {
                part.document()
                    .sketches()
                    .spatial_sketches()
                    .iter()
                    .find(|s| s.id() == child.sketch_id)
                    .and_then(|s| s.projected_curves().iter().find(|c| c.id.0 == child.entity_id))
                    .cloned()
            })
            .ok_or_else(|| format!("Edit {}: projected curve not found", child.name))?;
        let mode = FeatureId::new(child.entity_id)
            .map(|target_id| ToolLaunchMode::Edit { target_id })
            .unwrap_or(ToolLaunchMode::Create);
        self.open_sketch3d_panel(Sketch3DPanelKind::ProjectToSurface, mode);
        let face_ref = curve
            .face
            .map_or_else(|| "face:0".into(), |f| format!("face:{}", f.face_index));
        let curve_ref = format!("entity:{}", curve.source_line.0);
        let output = match format!("{:?}", curve.output_mode).as_str() {
            "ClosestPoint" => "Project to Closest Point",
            "WrapToSurface" => "Wrap to Surface",
            _ => "Project Along Vector",
        };
        let _ = self.apply_sketch3d_field_edit("faces", PanelValue::Selection(vec![face_ref]));
        let _ = self.apply_sketch3d_field_edit("curves", PanelValue::Selection(vec![curve_ref]));
        let _ = self.apply_sketch3d_field_edit("output", PanelValue::Choice(output.into()));
        if let Some(dir) = curve.direction {
            let axis_ref = match dir.label() {
                "X Axis" => "origin/axis/x",
                "Y Axis" => "origin/axis/y",
                _ => "origin/axis/z",
            };
            let _ = self.apply_sketch3d_field_edit(
                "direction",
                PanelValue::Selection(vec![axis_ref.into()]),
            );
        }
        Ok(())
    }

    /// The most recently included curve in the active 3D sketch, if any.
    pub(in crate::runtime) fn last_included_curve_id(&self) -> Option<u64> {
        let part = self.workspace.active_document().and_then(|it| it.as_part())?;
        let sketch = part
            .document()
            .sketches()
            .spatial_sketches()
            .iter()
            .find(|s| s.editing())?;
        sketch.included_curves().last().map(|c| c.id.0)
    }

    fn finish_spatial_sketch(&mut self) -> Result<(), String> {
        let open = self.edited_spatial_sketch();
        let index = open.and_then(|id| self.spatial_index(id));
        let sketch_index = index.ok_or("Finish 3D Sketch: expected an open 3D sketch")?;
        self.dismiss_all_domain_panels(false);
        let args = Sketch3DArgs { sketch_index };
        self.run_request(&WireRequest::new(METHOD_SKETCH3_D_EXIT_EDIT, &args)?)?;
        self.status_message = "Ready".into();
        Ok(())
    }

    fn toggle_spatial_construction(&mut self) -> Result<(), String> {
        if self.open_spatial_sketch().is_none() {
            return Err("Construction: expected an open 3D sketch".into());
        }
        let ids: Vec<u64> = self
            .selected_model_items()
            .iter()
            .filter_map(|item| item.strip_prefix("entity:")?.parse().ok())
            .collect();
        if !ids.is_empty()
            && self
                .workspace
                .toggle_spatial_construction(&ids)
                .map_err(|e| e.to_string())?
        {
            self.sync_display_from_workspace()?;
        }
        self.status_message = "Ready".into();
        Ok(())
    }

    fn toggle_spatial_polygon_visibility(&mut self) -> Result<(), String> {
        if self.open_spatial_sketch().is_none() {
            return Err("Polygon Visibility: expected an open 3D sketch".into());
        }
        let id = self
            .selected_model_items()
            .iter()
            .find_map(|item| item.split_once(':')?.1.parse().ok());
        if let Some(id) = id
            && self
                .workspace
                .toggle_spatial_polygon_visibility(id)
                .map_err(|e| e.to_string())?
        {
            self.sync_display_from_workspace()?;
        }
        self.status_message = "Ready".into();
        Ok(())
    }

    fn toggle_spatial_driven_dimension(&mut self) -> Result<(), String> {
        let next = !self.is_spatial_driven_dimension();
        let args = SetCommandStateArgs {
            id: "Sketch3D.DrivenDimension".into(),
            active: next,
            ..Default::default()
        };
        self.run_request(&WireRequest::new(METHOD_COMMANDS_SET_STATE, &args)?)?;
        self.status_message = if next {
            "Driven Dimension enabled".into()
        } else {
            "Driven Dimension disabled".into()
        };
        Ok(())
    }

    fn is_spatial_driven_dimension(&self) -> bool {
        self.workspace
            .catalog()
            .get("Sketch3D.DrivenDimension")
            .is_some_and(|d| d.active)
    }

    fn open_driven_spatial_dimension(&mut self) {
        self.open_sketch3d_panel(Sketch3DPanelKind::Dimension, ToolLaunchMode::Create);
        if let Some(mut spec) = self.shell.property_panel().active_spec().cloned() {
            for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
                if let PanelControlSpec::Toggle { id, checked, .. } = control
                    && id == "driven"
                {
                    *checked = true;
                }
            }
            self.shell.property_panel_mut().update_spec(spec);
        }
    }

    /// The 3D sketch that is open in the active part.
    pub(in crate::runtime) fn edited_spatial_sketch(&self) -> Option<DocumentSketchId> {
        let mut sketches = self.spatial_sketches().into_iter();
        sketches.find(|(_, open, _)| *open).map(|(id, _, _)| id)
    }

    /// Each 3D sketch of the active part, whether it is open, and its projected child curve rows.
    pub(in crate::runtime) fn spatial_sketches(&self) -> Vec<SpatialSketchRow> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let sketches = sketches.unwrap_or_default().iter();
        sketches
            .map(|sketch| {
                let id = sketch.id();
                let mut children = Vec::new();
                for c in sketch.silhouette_curves() {
                    children.push((
                        spatial_child_row_id(SILHOUETTE_CHILD_TAG, id, c.id.0),
                        format!("Silhouette Curve{}", c.ordinal),
                    ));
                }
                for c in sketch.projected_curves() {
                    children.push((
                        spatial_child_row_id(PROJECT_CHILD_TAG, id, c.id.0),
                        format!("Project to Surface{}", c.ordinal),
                    ));
                }
                (id, sketch.editing(), children)
            })
            .collect()
    }

    fn spatial_index(&self, id: DocumentSketchId) -> Option<i64> {
        let sketches = self.spatial_sketches();
        let place = sketches.iter().position(|(known, _, _)| *known == id)?;
        wire_count(place).ok()
    }

    /// The call that shows or hides a 2D or 3D sketch; `None` for other actions.
    pub(super) fn sketch_visibility_request(&self, action: &GuiShellAction) -> Option<Request> {
        let GuiShellAction::SetSketchVisibility {
            sketch, visible, ..
        } = action
        else {
            return None;
        };
        let value = visible.to_string();
        let Some(sketch_index) = self.spatial_index(*sketch) else {
            let index = self.sketch_index(*sketch);
            return Some(index.and_then(|i| requests::sketch_property(i, "visible", value)));
        };
        let args = SetSketch3DPropertyArgs {
            sketch_index,
            property: "visible".into(),
            value,
        };
        Some(WireRequest::new(METHOD_SKETCH3_D_SET_PROPERTY, &args))
    }

    /// The calls that delete these 2D and 3D sketches. The API counts the sketches, thus the last
    /// one goes first and the numbers of the others stay correct.
    pub(super) fn sketch_deletions(&self, sketches: &[DocumentSketchId]) -> Vec<Request> {
        let last_first = |mut indexes: Vec<i64>| {
            indexes.sort_unstable_by(|a, b| b.cmp(a));
            indexes.into_iter()
        };
        let spatial = sketches.iter().filter_map(|id| self.spatial_index(*id));
        let planar = sketches.iter().filter_map(|id| self.sketch_index(*id).ok());
        let planar = last_first(planar.collect()).map(|sketch_index| {
            WireRequest::new(METHOD_SKETCH_DELETE, &SketchArgs { sketch_index })
        });
        let spatial = last_first(spatial.collect()).map(|sketch_index| {
            WireRequest::new(METHOD_SKETCH3_D_DELETE, &Sketch3DArgs { sketch_index })
        });
        // A 3D sketch can use a 2D sketch, thus it goes first.
        spatial.chain(planar).collect()
    }
}

fn open_request(sketch_index: i64) -> Request {
    WireRequest::new(METHOD_SKETCH3_D_EDIT, &Sketch3DArgs { sketch_index })
}

fn wire_count(count: usize) -> Result<i64, String> {
    i64::try_from(count).map_err(|_| format!("3D sketch {count}: expected a number of the API"))
}
