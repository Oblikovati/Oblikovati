// SPDX-License-Identifier: GPL-2.0-only
//! The 3D sketch that the user edits, and the 3D sketches of the Model Browser (#4426).
//!
//! The API counts the 3D sketches from zero. The browser and the selection use the identity in
//! the document, which no 2D sketch has too.

use super::{WireRequest, requests};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentSketchId;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::DocumentFiles;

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
        let index = chosen.and_then(|id| self.spatial_index(id));
        let index =
            index.ok_or("Edit 3D Sketch: expected one 3D sketch, selected in the browser")?;
        self.leave_edited_sketch()?;
        self.run_request(&open_request(index)?)?;
        self.status_message = "Editing 3D sketch".into();
        Ok(())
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
        use oblikovati_command_core::{PanelControlSpec, ToolLaunchMode};
        use oblikovati_gui::Sketch3DPanelKind;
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
        sketches.find(|(_, open)| *open).map(|(id, _)| id)
    }

    /// Each 3D sketch of the active part, and if it is open.
    pub(in crate::runtime) fn spatial_sketches(&self) -> Vec<(DocumentSketchId, bool)> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let sketches = sketches.unwrap_or_default().iter();
        sketches.map(|it| (it.id(), it.editing())).collect()
    }

    fn spatial_index(&self, id: DocumentSketchId) -> Option<i64> {
        let sketches = self.spatial_sketches();
        let place = sketches.iter().position(|(known, _)| *known == id)?;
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
