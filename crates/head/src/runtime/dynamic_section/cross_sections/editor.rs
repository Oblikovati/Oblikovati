// SPDX-License-Identifier: GPL-2.0-only
//! The open window of the Cross Section Editor: picks, buttons, Apply and OK (#4405).

use super::{
    COMMAND, TITLE,
    group::{Plane, SectionGroup, check_names, free_name},
    panel::{ALL_OBJECTS, CLEAR, DELETE, Edited, GROUP, LIVE, NEW, PLANES, PROMOTE, editor_panel},
};
use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{Diagnostic, DocumentId, Severity};
use oblikovati_workspace::DocumentFiles;
use serde_json::Value;

const PROMPT: &str = "Enter the planes of the cross sections, then press Apply.";
const NO_PLANE: &str = "Planes: no work plane at this point. Select a work plane.";
/// The largest distance in cm between a section and the curve that Promote makes.
const TOLERANCE_CM: f64 = 1.0e-3; // tol:approx

pub(super) struct SectionEditor {
    document: DocumentId,
    pub(super) groups: Vec<SectionGroup>,
    current: usize,
    pub(super) is_live: bool,
}

impl SectionEditor {
    fn add_group(&mut self, bodies: Vec<String>) {
        let name = free_name(&self.groups);
        self.groups.push(SectionGroup::named(name, bodies));
        self.current = self.groups.len() - 1;
    }

    fn delete_group(&mut self) {
        if self.current < self.groups.len() {
            self.groups.remove(self.current);
        }
        self.current = self.current.min(self.groups.len().saturating_sub(1));
    }

    fn choose(&mut self, name: &str) {
        let index = self.groups.iter().position(|group| group.name == name);
        self.current = index.unwrap_or(self.current);
    }

    /// An edited group shows its sections again after Clear.
    fn edit(&mut self, field: &str, value: &PanelValue) -> bool {
        let Some(group) = self.groups.get_mut(self.current) else {
            return false;
        };
        let is_known = group.edit(field, value);
        group.is_applied |= is_known;
        is_known
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window; `false` when `command` is another command.
    pub(in crate::runtime) fn try_cross_section_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let (document, _) = self
            .part_state()
            .ok_or_else(|| format!("{TITLE}: expected an open part"))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.cross_sections.editor = Some(self.new_section_editor(document)?);
        self.status_message = PROMPT.into();
        self.show_section_editor();
        Ok(true)
    }

    /// The window starts with the groups of the document, or with one new group.
    fn new_section_editor(&mut self, document: DocumentId) -> Result<SectionEditor, String> {
        let mut editor = SectionEditor {
            document,
            groups: self.saved_groups()?,
            current: 0,
            is_live: false,
        };
        if editor.groups.is_empty() {
            editor.add_group(self.picked_keys()?);
        }
        Ok(editor)
    }

    fn show_section_editor(&mut self) {
        let Some(editor) = &self.frame.cross_sections.editor else {
            return;
        };
        let panel = editor_panel(&Edited {
            groups: &editor.groups,
            current: editor.current,
            is_live: editor.is_live,
        });
        match self.section_editor_is_open() {
            true => self.shell.update_property_panel(panel),
            false => self.shell.open_property_panel(panel),
        }
    }

    pub(in crate::runtime) fn section_editor_is_open(&self) -> bool {
        let front = self.workspace.active_document_id();
        let editor = self.frame.cross_sections.editor.as_ref();
        let spec = self.shell.property_panel().active_spec();
        editor.is_some_and(|it| Some(it.document) == front)
            && spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// Give an edit to the window; `false` when another panel is open.
    pub(in crate::runtime) fn edit_section_editor(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        if !self.section_editor_is_open() {
            return false;
        }
        match self.change_section_editor(field, value) {
            Ok(()) => self.show_section_editor(),
            Err(cause) => self.refuse_sections(cause),
        }
        true
    }

    fn change_section_editor(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        let bodies = match field {
            NEW | ALL_OBJECTS => self.picked_keys()?,
            _ => Vec::new(),
        };
        let editor = self.frame.cross_sections.editor.as_mut();
        let editor = editor.ok_or("expected the open window")?;
        match (field, value) {
            (GROUP, PanelValue::Choice(name)) => editor.choose(name),
            (LIVE, PanelValue::Toggle(on)) => editor.is_live = *on,
            (ALL_OBJECTS, PanelValue::Toggle(on)) => return self.cut_all_objects(*on, bodies),
            (NEW, _) => editor.add_group(bodies),
            (DELETE, _) => editor.delete_group(),
            (CLEAR, _) => return self.clear_sections(),
            (PROMOTE, _) => return self.promote_sections(),
            _ if editor.edit(field, value) => {}
            _ => return Err(format!("{TITLE}: {field:?}: expected a field of a group")),
        }
        Ok(())
    }

    /// Without All Objects the group cuts the selected bodies.
    fn cut_all_objects(&mut self, all: bool, picked: Vec<String>) -> Result<(), String> {
        if !all && picked.is_empty() {
            return Err(format!("{ALL_OBJECTS}: select the objects first"));
        }
        let editor = self.frame.cross_sections.editor.as_mut();
        if let Some(group) = editor.and_then(|it| it.groups.get_mut(it.current)) {
            group.bodies = if all { Vec::new() } else { picked };
        }
        Ok(())
    }

    /// The groups stay, and the view shows none of their sections.
    fn clear_sections(&mut self) -> Result<(), String> {
        if let Some(editor) = &mut self.frame.cross_sections.editor {
            for group in &mut editor.groups {
                group.is_applied = false;
            }
        }
        self.store_edited_groups()
    }

    /// The edited groups become the groups of the document, as one undo step.
    fn store_edited_groups(&mut self) -> Result<(), String> {
        let editor = self.frame.cross_sections.editor.as_ref();
        let groups = editor.map(|it| it.groups.clone()).unwrap_or_default();
        check_names(&groups)?;
        for group in &groups {
            let refused = |cause| format!("{}: {cause}", group.name);
            group.comb().map_err(refused)?;
            self.cut_of(group).map_err(refused)?;
        }
        self.store_groups(&groups)
    }

    /// Make one free curve for each section of the current group. The curves have no history.
    fn promote_sections(&mut self) -> Result<(), String> {
        let editor = self.frame.cross_sections.editor.as_ref();
        let group = editor.and_then(|it| it.groups.get(it.current)).cloned();
        let group = group.ok_or("Promote: expected a group")?;
        self.store_edited_groups()?;
        let curves = self.section_curves(&group)?;
        if curves.is_empty() {
            return Err(format!("{PROMOTE}: {} cuts no object", group.name));
        }
        self.in_one_step("Promote Cross Sections", |rt| {
            for (curve, _) in &curves {
                rt.request_reply(&WireRequest::new(METHOD_FEATURES_ADD, curve)?)?;
            }
            Ok(())
        })?;
        self.status_message = promoted(&curves);
        Ok(())
    }

    fn section_curves(&mut self, group: &SectionGroup) -> Result<Vec<(Value, f64)>, String> {
        let cut = self.cut_of(group)?;
        let (document, _) = self.part_state().ok_or("expected an open part")?;
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let curves = evaluated.section_curve_args(part, &cut.bodies, &cut.planes, TOLERANCE_CM);
        curves.map_err(|cause| cause.to_string())
    }

    /// Apply or OK; `false` when another panel is open. A wrong value keeps the window open.
    pub(in crate::runtime) fn commit_section_editor(&mut self, keep_open: bool) -> bool {
        if !self.section_editor_is_open() {
            return false;
        }
        match self.store_edited_groups() {
            Err(cause) => self.refuse_sections(cause),
            Ok(()) if keep_open => self.show_section_editor(),
            Ok(()) => {
                self.end_section_editor();
                self.shell.close_property_panel();
                self.status_message = "Ready".into();
            }
        }
        true
    }

    fn refuse_sections(&mut self, cause: String) {
        let diagnostic = Diagnostic::new(Severity::Error, COMMAND, &cause);
        self.shell.property_panel_mut().push_diagnostic(diagnostic);
        self.status_message = cause;
    }

    pub(in crate::runtime) fn end_section_editor(&mut self) {
        self.frame.cross_sections.editor = None;
    }

    /// Give a click to the window when its field for planes is active.
    pub(in crate::runtime) fn try_route_section_plane_click(&mut self, position: [i32; 2]) -> bool {
        let is_active = self.shell.property_panel().active_selector() == Some(PLANES);
        if !is_active || !self.section_editor_is_open() || self.view_is_covered(position) {
            return false;
        }
        let taken = match self.item_at(SelectorKind::WorkPlane, position) {
            Ok(Some(plane)) => self.take_group_plane(&plane),
            Ok(None) => Err(NO_PLANE.into()),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = taken {
            self.status_message = cause;
        }
        true
    }

    /// Give a row of the browser to the window; `None` when the row is no plane.
    pub(in crate::runtime) fn offer_section_plane(
        &mut self,
        row: &str,
    ) -> Option<Result<(), String>> {
        if !self.section_editor_is_open() {
            return None;
        }
        let plane = self.plane_of(row)?;
        Some(self.take_group_plane(&plane))
    }

    /// The group keeps the place and the normal, thus it does not follow the work plane.
    fn take_group_plane(&mut self, reference: &str) -> Result<(), String> {
        let axes = self.plane_axes(reference)?;
        let plane: Plane = [axes.origin, axes.normal];
        let editor = self.frame.cross_sections.editor.as_mut();
        let group = editor.and_then(|it| it.groups.get_mut(it.current));
        let group = group.ok_or("Planes: expected a group")?;
        group.pick(plane);
        group.is_applied = true;
        self.status_message = format!("Planes: {}", group.picked.len());
        self.show_section_editor();
        Ok(())
    }
}

/// How many curves are new, and a warning when one of them is not near enough to its section.
fn promoted(curves: &[(Value, f64)]) -> String {
    let count = curves.len();
    let worst = curves.iter().map(|(_, gap)| *gap).fold(0.0, f64::max);
    match worst <= TOLERANCE_CM {
        true => format!("{PROMOTE}: {count} curves"),
        false => {
            let gap = worst * 10.0;
            format!("{PROMOTE}: {count} curves. Warning: one is {gap:.4} mm from its section")
        }
    }
}
