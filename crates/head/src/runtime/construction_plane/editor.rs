// SPDX-License-Identifier: GPL-2.0-only
//! The Construction Plane Editor: the window that lists the planes of the part. It makes a plane
//! active, and changes its name, its values and its visibility, or deletes it (#4405).

use super::NO_PLANE;
use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{
    ListWorkPlanesResult, METHOD_FEATURES_DELETE, METHOD_FEATURES_RENAME,
    METHOD_WORK_FEATURES_SET_VISIBLE, METHOD_WORK_PLANES_LIST, METHOD_WORK_PLANES_REDEFINE,
    WorkPlaneInfo, WorkPlaneScalar,
};
use oblikovati_command_core::{
    PanelControlSpec as Control, PanelSection, PanelValue, PropertyPanelSpec,
};
use oblikovati_foundation::{Diagnostic, Dimension, DocumentId, Severity};
use oblikovati_workspace::DocumentFiles;
use serde_json::json;
use std::collections::BTreeMap;

pub(super) const EDITOR: &str = "Surface.ConstructionPlaneEditor";
const TITLE: &str = "Construction Plane Editor";
const PROMPT: &str = "Select a plane, then press Activate, or change its values.";
/// The row for the axes of the document.
pub(super) const WORLD_ROW: &str = "World";
pub(in crate::runtime) const PROTECTED: &str =
    "The default planes are protected. You cannot delete or rename them.";
const PLANE: &str = "Plane";
const NAME: &str = "Name";
const VISIBLE: &str = "Visible";
const ACTIVATE: &str = "Activate";
const DELETE: &str = "Delete";

#[derive(Debug)]
pub(in crate::runtime) struct PlaneEditor {
    document: DocumentId,
    /// The reference of the plane in the window; `None` for the world axes.
    current: Option<String>,
    /// The changed fields that the plane does not have yet.
    changed: BTreeMap<String, PanelValue>,
}

/// A row of the list: the text, and the reference of the plane.
type Row = (String, Option<String>);

/// The planes after the world axes. Two planes with one name also show their references.
fn rows(planes: &[WorkPlaneInfo]) -> Vec<Row> {
    let is_unique = |name: &str| {
        let same = planes.iter().filter(|plane| plane.name == name).count();
        same == 1 && name != WORLD_ROW
    };
    let planes = planes.iter().map(|plane| {
        let text = match is_unique(&plane.name) {
            true => plane.name.clone(),
            false => format!("{} ({})", plane.name, plane.ref_),
        };
        (text, Some(plane.ref_.clone()))
    });
    [(WORLD_ROW.into(), None)]
        .into_iter()
        .chain(planes)
        .collect()
}

fn scalars(plane: &WorkPlaneInfo) -> impl Iterator<Item = &WorkPlaneScalar> {
    plane.scalars.iter().flatten()
}

fn button(label: &str, enabled: bool) -> Control {
    Control::Button {
        id: label.into(),
        label: label.into(),
        enabled,
    }
}

fn section(title: &str, controls: Vec<Control>) -> PanelSection {
    PanelSection {
        id: title.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

impl PlaneEditor {
    fn text(&self, field: &str, own: &str) -> String {
        match self.changed.get(field) {
            Some(PanelValue::Text(text) | PanelValue::Expression(text)) => text.clone(),
            _ => own.to_owned(),
        }
    }

    fn is_visible(&self, plane: &WorkPlaneInfo) -> bool {
        match self.changed.get(VISIBLE) {
            Some(PanelValue::Toggle(on)) => *on,
            _ => plane.visible,
        }
    }

    fn scalar_control(&self, scalar: &WorkPlaneScalar) -> Control {
        let dimension = match scalar.unit.as_str() {
            "deg" => Dimension::Angle,
            _ => Dimension::Length,
        };
        let own = format!("{} {}", scalar.value, scalar.unit);
        Control::QuantityInput {
            id: scalar.label.clone(),
            label: scalar.label.clone(),
            dimension,
            expression: self.text(&scalar.label, &own),
            parameter_menu: false,
        }
    }

    fn plane_controls(&self, plane: &WorkPlaneInfo) -> Vec<Control> {
        let mut controls = vec![Control::TextInput {
            id: NAME.into(),
            label: NAME.into(),
            value: self.text(NAME, &plane.name),
            required: true,
        }];
        controls.extend(scalars(plane).map(|scalar| self.scalar_control(scalar)));
        controls.push(Control::Toggle {
            id: VISIBLE.into(),
            label: VISIBLE.into(),
            checked: self.is_visible(plane),
        });
        controls.push(button(DELETE, true));
        controls
    }

    fn panel(&self, planes: &[WorkPlaneInfo], active: &str) -> PropertyPanelSpec {
        let rows = rows(planes);
        let selected = rows.iter().find(|(_, plane)| *plane == self.current);
        let list = Control::EnumChoice {
            id: PLANE.into(),
            label: PLANE.into(),
            selected: selected.map(|(text, _)| text.clone()).unwrap_or_default(),
            options: rows.iter().map(|(text, _)| text.clone()).collect(),
            radio: true,
        };
        let note = Control::Note {
            id: "Active".into(),
            text: format!("Active: {active}"),
        };
        let list = section("Planes", vec![note, list, button(ACTIVATE, true)]);
        self.with_values(planes, list)
    }

    /// The world axes have no values.
    fn with_values(&self, planes: &[WorkPlaneInfo], list: PanelSection) -> PropertyPanelSpec {
        let mut panel = PropertyPanelSpec::new(EDITOR, TITLE);
        panel.sections = vec![list];
        let plane = planes
            .iter()
            .find(|it| Some(&it.ref_) == self.current.as_ref());
        if let Some(plane) = plane {
            panel
                .sections
                .push(section("Values", self.plane_controls(plane)));
            panel.set_enabled(NAME, !plane.is_origin);
        }
        panel
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_plane_editor(&mut self) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.filter(|_| self.is_active_part());
        let document = document.ok_or_else(|| format!("{TITLE}: expected an open part"))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.refresh_construction_plane();
        let active = self.active_reference();
        self.frame.construction_plane.editor = Some(PlaneEditor {
            document,
            current: active,
            changed: BTreeMap::new(),
        });
        self.status_message = PROMPT.into();
        self.show_plane_editor()
    }

    fn active_reference(&self) -> Option<String> {
        self.working_plane()?;
        let plane = self.frame.construction_plane.plane.as_ref();
        plane.map(|(reference, _)| reference.clone())
    }

    fn listed_planes(&mut self) -> Result<Vec<WorkPlaneInfo>, String> {
        let list = WireRequest::new(METHOD_WORK_PLANES_LIST, &json!({}))?;
        let reply = self.request_reply(&list)?;
        let reply: ListWorkPlanesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_WORK_PLANES_LIST} reply: {cause}"))?;
        Ok(reply.planes.unwrap_or_default())
    }

    fn show_plane_editor(&mut self) -> Result<(), String> {
        let planes = self.listed_planes()?;
        let active = self.active_reference();
        let active = rows(&planes).into_iter().find(|(_, it)| *it == active);
        let active = active.map_or_else(|| WORLD_ROW.into(), |(text, _)| text);
        let Some(editor) = &self.frame.construction_plane.editor else {
            return Ok(());
        };
        let panel = editor.panel(&planes, &active);
        match self.plane_editor_is_open() {
            true => self.shell.update_property_panel(panel),
            false => self.shell.open_property_panel(panel),
        }
        Ok(())
    }

    pub(in crate::runtime) fn plane_editor_is_open(&self) -> bool {
        let front = self.workspace.active_document_id();
        let editor = self.frame.construction_plane.editor.as_ref();
        let spec = self.shell.property_panel().active_spec();
        editor.is_some_and(|it| Some(it.document) == front)
            && spec.is_some_and(|spec| spec.command_id == EDITOR)
    }

    /// The sections, a window that edits a list of the document, or the settings are open.
    pub(in crate::runtime) fn list_editor_is_open(&self) -> bool {
        self.section_panel_is_open()
            || self.plane_editor_is_open()
            || self.section_editor_is_open()
            || self.settings_window_is_open()
    }

    /// Give an edit to the window; `false` when another panel is open.
    pub(in crate::runtime) fn edit_plane_editor(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        if !self.plane_editor_is_open() {
            return false;
        }
        let done = self.change_plane_editor(field, value);
        let done = done.and_then(|()| self.show_plane_editor());
        self.report_plane_editor(done);
        true
    }

    fn change_plane_editor(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        match (field, value) {
            (PLANE, PanelValue::Choice(row)) => return self.choose_plane(row),
            (ACTIVATE, _) => return self.activate_listed_plane(),
            (DELETE, _) => return self.delete_listed_plane(),
            _ => {}
        }
        if let Some(editor) = &mut self.frame.construction_plane.editor {
            editor.changed.insert(field.to_owned(), value.clone());
        }
        Ok(())
    }

    fn choose_plane(&mut self, row: &str) -> Result<(), String> {
        let planes = self.listed_planes()?;
        let chosen = rows(&planes).into_iter().find(|(text, _)| text == row);
        let (_, plane) = chosen.ok_or_else(|| format!("{PLANE}: {row:?} is not in the list"))?;
        self.show_listed(plane);
        Ok(())
    }

    fn show_listed(&mut self, plane: Option<String>) {
        if let Some(editor) = &mut self.frame.construction_plane.editor {
            editor.current = plane;
            editor.changed.clear();
        }
    }

    fn listed_plane(&mut self) -> Result<Option<WorkPlaneInfo>, String> {
        let editor = self.frame.construction_plane.editor.as_ref();
        let current = editor.and_then(|it| it.current.clone());
        let mut planes = self.listed_planes()?.into_iter();
        Ok(planes.find(|it| Some(&it.ref_) == current.as_ref()))
    }

    fn activate_listed_plane(&mut self) -> Result<(), String> {
        match self.listed_plane()? {
            Some(plane) => self.activate_plane(&plane.ref_),
            None => {
                self.use_world_axes(true);
                Ok(())
            }
        }
    }

    fn delete_listed_plane(&mut self) -> Result<(), String> {
        let plane = self.listed_plane()?.ok_or(NO_PLANE)?;
        if plane.is_origin {
            return Err(PROTECTED.into());
        }
        let id = feature_of(&plane)?;
        self.in_one_step("Delete Construction Plane", |rt| {
            let request = WireRequest::new(METHOD_FEATURES_DELETE, &json!({ "id": id }))?;
            rt.request_reply(&request).map(|_| ())
        })?;
        self.show_listed(None);
        self.refresh_construction_plane();
        self.status_message = format!("{} is deleted", plane.name);
        Ok(())
    }

    /// The changed fields of the plane become one undo step.
    fn store_plane_values(&mut self) -> Result<(), String> {
        let editor = self.frame.construction_plane.editor.as_ref();
        let changed = editor.map(|it| it.changed.clone()).unwrap_or_default();
        let Some(plane) = self.listed_plane()?.filter(|_| !changed.is_empty()) else {
            return Ok(());
        };
        let requests = plane_requests(&plane, &changed)?;
        self.in_one_step("Edit Construction Plane", |rt| {
            let mut requests = requests.iter();
            requests.try_for_each(|request| rt.request_reply(request).map(|_| ()))
        })?;
        self.show_listed(Some(plane.ref_));
        self.refresh_construction_plane();
        Ok(())
    }

    /// Apply or OK; `false` when another panel is open. A refused value keeps the window open.
    pub(in crate::runtime) fn commit_plane_editor(&mut self, keep_open: bool) -> bool {
        if !self.plane_editor_is_open() {
            return false;
        }
        let done = self.store_plane_values();
        if done.is_ok() && !keep_open {
            self.end_plane_editor();
            self.shell.close_property_panel();
            return true;
        }
        let done = done.and_then(|()| self.show_plane_editor());
        self.report_plane_editor(done);
        true
    }

    fn report_plane_editor(&mut self, done: Result<(), String>) {
        if let Err(cause) = done {
            let diagnostic = Diagnostic::new(Severity::Error, EDITOR, &cause);
            self.shell.property_panel_mut().push_diagnostic(diagnostic);
            self.status_message = cause;
        }
    }

    pub(in crate::runtime) fn end_plane_editor(&mut self) {
        self.frame.construction_plane.editor = None;
    }
}

fn feature_of(plane: &WorkPlaneInfo) -> Result<u64, String> {
    let id = plane.ref_.strip_prefix("plane/");
    let id = id.and_then(|id| id.parse().ok());
    id.ok_or_else(|| {
        format!(
            "{:?}: expected a plane of the part, such as plane/4",
            plane.ref_
        )
    })
}

fn plane_requests(
    plane: &WorkPlaneInfo,
    changed: &BTreeMap<String, PanelValue>,
) -> Result<Vec<WireRequest>, String> {
    let changed = changed.iter();
    changed
        .map(|(field, value)| plane_request(plane, field, value))
        .collect()
}

fn plane_request(
    plane: &WorkPlaneInfo,
    field: &str,
    value: &PanelValue,
) -> Result<WireRequest, String> {
    match value {
        PanelValue::Toggle(visible) => {
            let args = json!({ "ref": plane.ref_, "visible": visible });
            WireRequest::new(METHOD_WORK_FEATURES_SET_VISIBLE, &args)
        }
        PanelValue::Text(name) => {
            let args = json!({ "id": feature_of(plane)?, "name": name });
            WireRequest::new(METHOD_FEATURES_RENAME, &args)
        }
        PanelValue::Expression(text) => scalar_request(plane, field, text),
        other => Err(format!(
            "{field}: expected a value of a plane, got {other:?}"
        )),
    }
}

fn scalar_request(plane: &WorkPlaneInfo, label: &str, text: &str) -> Result<WireRequest, String> {
    let scalar = scalars(plane).find(|it| it.label == label);
    let scalar = scalar.ok_or_else(|| format!("{label}: {} has no such value", plane.name))?;
    let edit = json!({ "index": scalar.index, "value": text });
    let args = json!({ "index": plane.index, "scalars": [edit] });
    WireRequest::new(METHOD_WORK_PLANES_REDEFINE, &args)
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
