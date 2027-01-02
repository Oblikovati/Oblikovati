// SPDX-License-Identifier: GPL-2.0-only
//! The construction plane: the plane whose axes the typed coordinates and the grid use (#4405).
//! The document keeps the plane, and the session keeps the change to the world axes.

mod editor;

pub(super) use editor::PROTECTED;

use super::{DesktopRuntime, body_flags::BodyAttribute};
use oblikovati_api::types::{SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT, VariantValue};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{Dimension, DocumentId, Quantity};
use oblikovati_viewport::ViewportPlaneFrame;
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

const SET: &str = "Surface.SetConstructionPlane";
const TOGGLE: &str = "Surface.ToggleConstructionPlane";
const ATTRIBUTE: BodyAttribute = ["oblikovati.view", "constructionPlane"];
/// The attribute belongs to the document and not to a body.
const DOCUMENT: &str = "";
const PROMPT: &str = "Set Construction Plane: select a plane.";
const NO_PLANE: &str = "No construction plane is defined.";
const WORLD: &str = "CPlane: World";

/// A reference such as `plane/4`, and the axes that it has now.
type ActivePlane = (String, ViewportPlaneFrame);

#[derive(Debug, Default)]
pub(super) struct ConstructionPlane {
    /// The state of the document that `plane` belongs to.
    read_from: Option<(DocumentId, u64)>,
    plane: Option<ActivePlane>,
    /// The documents in which the user went back to the world axes.
    in_world: BTreeSet<DocumentId>,
    awaits_pick: bool,
    editor: Option<editor::PlaneEditor>,
}

impl ConstructionPlane {
    pub(super) fn stop(&mut self) {
        self.awaits_pick = false;
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_construction_plane_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            SET => self.set_construction_plane()?,
            TOGGLE => self.toggle_construction_plane()?,
            editor::EDITOR => self.open_plane_editor()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The plane of the typed coordinates and of the grid; `None` for the world axes.
    pub(super) fn working_plane(&self) -> Option<ViewportPlaneFrame> {
        let document = self.workspace.active_document_id()?;
        let state = &self.frame.construction_plane;
        let is_read = state.read_from.is_some_and(|(read, _)| read == document);
        let is_active = is_read && !state.in_world.contains(&document);
        let (_, plane) = state.plane.as_ref().filter(|_| is_active)?;
        Some(*plane)
    }

    /// The reference of the active plane, such as `plane/4`.
    pub(super) fn working_plane_reference(&self) -> Option<String> {
        self.working_plane()?;
        let plane = self.frame.construction_plane.plane.as_ref();
        plane.map(|(reference, _)| reference.clone())
    }

    /// Read the plane again after a change of the document.
    pub(super) fn refresh_construction_plane(&mut self) {
        let document = self.workspace.active_document();
        let key = document.map(|document| (document.id(), document.generation()));
        let state = &self.frame.construction_plane;
        let before = state.read_from;
        if before != key {
            let had_plane = state.plane.is_some();
            let plane = self.saved_construction_plane();
            let is_same = before.map(|it| it.0) == key.map(|it| it.0);
            if is_same && had_plane && plane.is_none() {
                self.status_message = WORLD.into();
            }
            self.frame.construction_plane.plane = plane;
            self.frame.construction_plane.read_from = key;
            self.refresh_shown_names();
        }
        self.share_working_plane();
    }

    /// A sketch has its own axes, thus only the part environment uses the plane.
    fn share_working_plane(&mut self) {
        let environment = self.workspace.active_environment();
        let in_sketch = [SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT].contains(&environment);
        let plane = self.working_plane().filter(|_| !in_sketch);
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let frame = plane.zip(part).map(|(plane, part)| {
            // The user types in the unit of the document.
            let units = part.document().parameters().units();
            let origin = plane.origin.map(|cm| Quantity::new(cm, Dimension::Length));
            let origin = origin.map(|cm| units.to_preferred(cm));
            (origin, [plane.x_axis, plane.y_axis, plane.normal])
        });
        self.workspace.repl_mut().set_working_frame(frame);
    }

    /// A deleted plane has no axes, thus the document then uses the world axes.
    fn saved_construction_plane(&mut self) -> Option<ActivePlane> {
        if !self.is_active_part() {
            return None;
        }
        let saved = self.body_attributes(ATTRIBUTE).ok()?.remove(DOCUMENT)?;
        let VariantValue::String(reference) = saved else {
            return None;
        };
        let plane = self.plane_axes(&reference).ok()?;
        Some((reference, plane))
    }

    pub(super) fn plane_axes(&mut self, reference: &str) -> Result<ViewportPlaneFrame, String> {
        let axes = self.workspace.item_axes(reference);
        let [origin, x_axis, y_axis] = axes.map_err(|cause| cause.to_string())?;
        ViewportPlaneFrame::new(origin, x_axis, y_axis)
    }

    /// A selected plane becomes active at once, else the next pick gives the plane.
    fn set_construction_plane(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err("Set Construction Plane: expected an open part".into());
        }
        let items = self.selected_model_items().to_vec();
        match items.iter().find_map(|item| self.plane_of(item)) {
            Some(plane) => self.activate_plane(&plane),
            None => {
                self.frame.construction_plane.awaits_pick = true;
                self.status_message = PROMPT.into();
                Ok(())
            }
        }
    }

    /// The reference of a plane; `None` when the item or the row is no plane.
    pub(super) fn plane_of(&mut self, item: &str) -> Option<String> {
        let reference = match item.starts_with("origin/plane/") {
            true => item.to_owned(),
            false => self.resolve_work_plane_ref(item)?,
        };
        self.plane_axes(&reference).is_ok().then_some(reference)
    }

    fn activate_plane(&mut self, reference: &str) -> Result<(), String> {
        let text = VariantValue::String(reference.into());
        self.in_one_step("Set Construction Plane", |rt| {
            rt.write_body_attribute(ATTRIBUTE, DOCUMENT, Some(text))
        })?;
        self.frame.construction_plane.awaits_pick = false;
        self.use_world_axes(false);
        Ok(())
    }

    /// Without an active plane, the newest plane of the part becomes active.
    fn toggle_construction_plane(&mut self) -> Result<(), String> {
        self.refresh_construction_plane();
        if self.frame.construction_plane.plane.is_some() {
            self.use_world_axes(self.working_plane().is_some());
            return Ok(());
        }
        let Some(newest) = self.newest_plane() else {
            self.status_message = NO_PLANE.into();
            return Ok(());
        };
        self.activate_plane(&newest)
    }

    pub(super) fn newest_plane(&self) -> Option<String> {
        let part = self.workspace.active_document()?.as_part()?;
        let mut features = part.document().features().features().iter().rev();
        let plane = features.find(|it| it.definition().kind() == "work-plane")?;
        Some(format!("plane/{}", plane.id().0))
    }

    /// The change to the world axes is no change of the document, thus Undo does not see it.
    fn use_world_axes(&mut self, is_world: bool) {
        let Some(document) = self.workspace.active_document_id() else {
            return;
        };
        let in_world = &mut self.frame.construction_plane.in_world;
        if is_world {
            in_world.insert(document);
        } else {
            in_world.remove(&document);
        }
        self.refresh_construction_plane();
        self.status_message = match is_world {
            true => WORLD.into(),
            false => format!("CPlane: {}", self.active_plane_name()),
        };
    }

    fn active_plane_name(&self) -> String {
        let plane = self.frame.construction_plane.plane.as_ref();
        let reference = plane.map_or("", |(reference, _)| reference.as_str());
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let id = reference
            .strip_prefix("plane/")
            .and_then(|id| id.parse().ok());
        let name = part.zip(id).and_then(|(part, id): (_, u64)| {
            let mut features = part.document().features().features().iter();
            let plane = features.find(|feature| feature.id().0 == id);
            plane.map(|plane| plane.name().to_owned())
        });
        name.unwrap_or_else(|| reference.to_owned())
    }

    /// Give a click to the command that waits for a plane.
    pub(super) fn try_route_plane_click(&mut self, position: [i32; 2]) -> bool {
        if !self.frame.construction_plane.awaits_pick || self.view_is_covered(position) {
            return false;
        }
        let taken = match self.item_at(SelectorKind::WorkPlane, position) {
            Ok(Some(plane)) => self.activate_plane(&plane),
            Ok(None) => Err(PROMPT.into()),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = taken {
            self.status_message = cause;
        }
        true
    }

    /// Give a row to the command that waits for a plane.
    pub(super) fn offer_construction_plane(&mut self, row: &str) -> Option<Result<(), String>> {
        if !self.frame.construction_plane.awaits_pick {
            return None;
        }
        let plane = self.plane_of(row)?;
        Some(self.activate_plane(&plane))
    }
}

#[cfg(test)]
#[path = "construction_plane_tests.rs"]
mod tests;
