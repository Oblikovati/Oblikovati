// SPDX-License-Identifier: GPL-2.0-only
//! The clicks of Project Geometry: each edge, vertex, or curve of a different sketch goes onto the
//! open sketch, and the command stays for the next one (#4430).

use super::{DesktopRuntime, marking_menu::OpenMenu, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{METHOD_SKETCH_PROJECT, ProjectGeometryArgs};
use oblikovati_workspace::DocumentFiles;

pub(super) const PROJECT_GEOMETRY: &str = "Sketch.ProjectGeometry";
const PROMPT: &str = "Select an edge, a vertex, or a curve of a different sketch";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Project the item at the pixel. False when a different command has the clicks.
    pub(super) fn project_item_at(&mut self, pixel: [i32; 2]) -> bool {
        if !self.takes_projection_sources() {
            return false;
        }
        let projected = match self.projection_source_at(pixel) {
            Ok(Some(source)) => self.project_source(&source),
            Ok(None) => Err(PROMPT.to_owned()),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = projected {
            self.status_message = cause;
        }
        true
    }

    /// Give a browser row to Replace Reference, Project Geometry, or Edit Coordinate System.
    pub(super) fn offer_row_to_projection(&mut self, row: &str) -> Option<Result<(), String>> {
        let replaced = self.try_complete_replace_projection_row(row);
        let projected = replaced.or_else(|| self.project_browser_row(row));
        projected.or_else(|| self.offer_row_to_sketch_frame(row))
    }

    /// Project an origin axis or the center point from its browser row.
    pub(super) fn project_browser_row(&mut self, row: &str) -> Option<Result<(), String>> {
        let is_source = row.starts_with("origin/axis/") || row == "origin/center";
        (is_source && self.takes_projection_sources()).then(|| self.project_source(row))
    }

    /// Replace Reference uses the same command, but its click changes a source.
    pub(super) fn takes_projection_sources(&self) -> bool {
        self.frame.replace_projection_target.is_none()
            && self.active_sketch_tool().as_deref() == Some(PROJECT_GEOMETRY)
    }

    pub(super) fn open_projection_menu(&mut self, position: [i32; 2]) -> bool {
        let opens = self.takes_projection_sources() && !self.pixel_is_over_ui(position);
        if opens {
            self.frame.viewport_menu.show(OpenMenu::Projection, None);
        }
        opens
    }

    fn projection_source_at(&mut self, pixel: [i32; 2]) -> Result<Option<String>, String> {
        let ((ray, spans), aperture) = self.pick_sight(pixel)?;
        let line = [ray.origin, ray.direction];
        let found = self
            .workspace
            .pick_projection_source(line, &spans, aperture);
        found.map_err(|cause| cause.to_string())
    }

    fn project_source(&mut self, source: &str) -> Result<(), String> {
        if self.workspace.open_sketch_projects(source) {
            return Err("This item is already in the sketch as a projection".into());
        }
        let sketch_index = self.active_sketch_index();
        let args = ProjectGeometryArgs {
            sketch_index: sketch_index.ok_or("Project Geometry: expected an open sketch")?,
            refs: Some(vec![source.to_owned()]),
            ..ProjectGeometryArgs::default()
        };
        self.run_request(&WireRequest::new(METHOD_SKETCH_PROJECT, &args)?)?;
        self.frame.scene_dirty = true;
        self.status_message = PROMPT.into();
        Ok(())
    }
}
