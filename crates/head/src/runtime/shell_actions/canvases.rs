// SPDX-License-Identifier: GPL-2.0-only
//! Canvases: pictures on a construction plane to trace over (#4405).
//!
//! A canvas is a sketch that has images and no drawing. Thus the document, the API, and Undo know it
//! already. Import Canvas makes one, and Delete Canvases removes those of a plane.

use super::{WireRequest, requests::sketch_property};
use crate::runtime::{DesktopRuntime, object_looks};
use oblikovati_api::wire::{
    CreateSketchArgs, CreateSketchResult, METHOD_SKETCH_CREATE, METHOD_SKETCH_DELETE, SketchArgs,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{DocumentSketchId, FeatureReadKey};
use oblikovati_gui::{DELETE_CANVASES_TITLE, notice_command};
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

mod lister;

const IMPORT: &str = "File.ImportCanvas";
const IMPORT_TITLE: &str = "Import Canvas";
const DELETE: &str = "Edit.DeleteCanvases";
/// The labels of the fields, which are also their names.
const FILE: &str = "File";
const LINK: &str = "Link to File";
const NO_PART: &str = "Canvas: expected an open part";
const NO_PLANE: &str = "Delete Canvases: select a construction plane first";
const XY_PLANE: &str = "origin/plane/xy";

/// The place of a canvas in the list of the sketches, and its name.
#[derive(Clone, Debug, PartialEq)]
struct Canvas {
    index: i64,
    sketch: DocumentSketchId,
    name: String,
    visible: bool,
    plane: String,
}

/// The reference of the work plane that is the first input of a sketch; empty for an origin plane.
fn plane_of_inputs(inputs: &[FeatureReadKey]) -> String {
    match inputs.first() {
        Some(FeatureReadKey::Feature(plane)) => format!("plane/{}", plane.0),
        _ => String::new(),
    }
}

/// The sketch has no curve, and no point but the origin of the part, which the application adds
/// by itself to a sketch on an origin plane.
fn has_no_drawing(entities: usize, points: impl ExactSizeIterator<Item = [f64; 2]>) -> bool {
    let mut points = points;
    points.len() == entities && points.all(|at| at == [0.0; 2])
}

fn import_panel() -> PropertyPanelSpec {
    let file = PanelControlSpec::TextInput {
        id: FILE.into(),
        label: FILE.into(),
        value: String::new(),
        required: true,
    };
    let link = PanelControlSpec::Toggle {
        id: LINK.into(),
        label: LINK.into(),
        checked: true,
    };
    object_looks::options_panel([IMPORT, IMPORT_TITLE], vec![file, link])
}

/// The name of the picture file without its extension.
fn name_of_file(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_canvas_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            IMPORT => self.open_canvas_panel(import_panel())?,
            DELETE => self.ask_delete_canvases()?,
            lister::COMMAND => self.open_canvas_lister()?,
            _ if Some(command) == notice_command(DELETE_CANVASES_TITLE) => {
                self.delete_canvases()?
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn open_canvas_panel(&mut self, panel: PropertyPanelSpec) -> Result<(), String> {
        if !self.is_active_part() {
            return Err(NO_PART.into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(panel);
        Ok(())
    }

    pub(in crate::runtime) fn canvas_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|it| [IMPORT, lister::COMMAND].contains(&it.command_id.as_str()))
    }

    /// Accept the panel; `false` when another panel is open. A refused file keeps it open.
    pub(in crate::runtime) fn commit_canvas_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.canvas_panel_is_open()) else {
            return false;
        };
        let done = match panel.command_id.as_str() {
            IMPORT => self.import_canvas(&panel),
            _ => self.show_listed_canvases(&panel),
        };
        match done {
            Ok(()) => self.shell.close_property_panel(),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    /// The canvas goes on the picked plane, on the construction plane, or on the XY plane.
    fn import_canvas(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let file = object_looks::text_of(panel, FILE)?.to_owned();
        let path = Path::new(&file);
        let size = self.workspace.sketch_picture_size(path);
        let [width, height] = size.map_err(|cause| cause.to_string())?;
        let is_linked = object_looks::is_checked(panel, LINK);
        let plane = self.canvas_plane().unwrap_or_else(|| XY_PLANE.into());
        let corner = [-width / 2.0, height / 2.0];
        self.in_one_step(IMPORT_TITLE, |rt| {
            let index = rt.start_canvas_sketch(&plane)?;
            let placed = rt.workspace.insert_sketch_image(path, is_linked, corner);
            placed.map_err(|cause| cause.to_string())?;
            rt.leave_edited_sketch()?;
            let name = sketch_property(index, "name", name_of_file(path))?;
            rt.request_reply(&name).map(drop)
        })?;
        self.status_message = format!("{IMPORT_TITLE}: {}", name_of_file(path));
        Ok(())
    }

    /// Make a sketch on `plane` and open it, because only an open sketch takes an image.
    fn start_canvas_sketch(&mut self, plane: &str) -> Result<i64, String> {
        let args = CreateSketchArgs {
            plane: plane.into(),
            ..Default::default()
        };
        let reply = self.request_reply(&WireRequest::new(METHOD_SKETCH_CREATE, &args)?)?;
        let made: CreateSketchResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_SKETCH_CREATE} reply: {cause}"))?;
        Ok(made.sketch_index)
    }

    /// The picked plane, or else the active construction plane.
    fn canvas_plane(&mut self) -> Option<String> {
        let items = self.selected_model_items().to_vec();
        let picked = items.iter().find_map(|item| self.plane_of(item));
        picked.or_else(|| self.working_plane_reference())
    }

    fn canvases(&self) -> Vec<Canvas> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let Some(part) = part else {
            return Vec::new();
        };
        let sketches = part.document().sketches().sketches().iter().enumerate();
        let canvases = sketches.filter(|(_, sketch)| {
            let drawn = sketch.geometry();
            let points = drawn.points().iter().map(|point| point.position);
            !sketch.images().is_empty() && has_no_drawing(drawn.entity_ids().len(), points)
        });
        let canvas = canvases.map(|(index, sketch)| Canvas {
            index: index as i64,
            sketch: DocumentSketchId(sketch.id().0),
            name: sketch.name().into(),
            visible: sketch.visible(),
            plane: plane_of_inputs(&sketch.placement_read_keys()),
        });
        canvas.collect()
    }

    /// The canvases of the picked planes, or of the construction plane without a picked one.
    fn doomed_canvases(&mut self) -> Result<Vec<Canvas>, String> {
        let items = self.selected_model_items().to_vec();
        let mut planes: Vec<String> = items.iter().filter_map(|it| self.plane_of(it)).collect();
        if planes.is_empty() {
            planes.extend(self.working_plane_reference());
        }
        if planes.is_empty() {
            return Err(NO_PLANE.into());
        }
        let mut canvases = self.canvases();
        canvases.retain(|canvas| planes.contains(&canvas.plane));
        Ok(canvases)
    }

    fn ask_delete_canvases(&mut self) -> Result<(), String> {
        let count = self.doomed_canvases()?.len();
        if count == 0 {
            self.status_message = super::scene_delete::NOTHING.into();
            return Ok(());
        }
        self.ask_deletion(DELETE_CANVASES_TITLE, &format!("Delete {count} canvases?"));
        Ok(())
    }

    /// The last sketch goes first, thus the numbers of the other ones stay correct.
    fn delete_canvases(&mut self) -> Result<(), String> {
        let canvases = self.doomed_canvases()?;
        let deletes = canvases.iter().rev().map(|canvas| {
            let sketch_index = canvas.index;
            WireRequest::new(METHOD_SKETCH_DELETE, &SketchArgs { sketch_index })
        });
        let deletes = deletes.collect::<Result<Vec<_>, _>>()?;
        self.run_as_one_step(DELETE_CANVASES_TITLE, &deletes)?;
        self.status_message = format!("{} canvases deleted", canvases.len());
        Ok(())
    }
}

#[cfg(test)]
#[path = "canvases_tests.rs"]
mod tests;
