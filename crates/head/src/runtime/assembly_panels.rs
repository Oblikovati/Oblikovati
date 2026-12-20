// SPDX-License-Identifier: GPL-2.0-only
//! Declarative Assembly panel lifecycle, viewport pick routing, and commit/cancel hooks on
//! [`DesktopRuntime`] (#4302).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_gui::{AssemblyPanelKind, AssemblyViewportAction};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Assembly panel in the canonical `GuiFrameEngine` and arm viewport picks.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::AssemblyPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.open_assembly_panel(AssemblyPanelKind::Constraint, ToolLaunchMode::Create);
    /// ```
    pub fn open_assembly_panel(&mut self, kind: AssemblyPanelKind, mode: ToolLaunchMode) {
        self.dismiss_all_domain_panels(true);
        let spec = self.resolve_assembly_panel_spec(kind, mode);
        self.shell.open_assembly_panel(kind, spec);
        self.assembly_viewport.activate(kind);
        self.status_message = kind.viewport_prompt().to_owned();
    }

    fn resolve_assembly_panel_spec(
        &mut self,
        kind: AssemblyPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode)
            && !spec.sections.is_empty()
        {
            return spec;
        }
        kind.default_panel_spec(mode)
    }

    /// Route a viewport occurrence/geometry pick through [`oblikovati_gui::AssemblyViewportInteraction`].
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.handle_assembly_occurrence_pick(1, "face:0");
    /// ```
    pub fn handle_assembly_occurrence_pick(
        &mut self,
        occurrence_id: u64,
        entity: &str,
    ) -> AssemblyViewportAction {
        let action = self
            .assembly_viewport
            .handle_occurrence_pick(occurrence_id, entity);
        if let AssemblyViewportAction::PickGeometry { kind, .. } = &action {
            self.mirror_assembly_pick_to_panel(occurrence_id, entity);
            self.status_message = format!("{}: picked {entity}", kind.title());
        }
        action
    }

    fn mirror_assembly_pick_to_panel(&mut self, occurrence_id: u64, entity: &str) {
        let Some(sel_id) = self
            .shell
            .property_panel()
            .active_selector()
            .map(str::to_owned)
        else {
            return;
        };
        let token = format!("occ:{occurrence_id}:{entity}");
        let value = oblikovati_command_core::PanelValue::Selection(vec![token]);
        let _ = self.shell.property_panel_mut().edit_field(&sel_id, value);
        let id_val =
            oblikovati_command_core::PanelValue::Selection(vec![occurrence_id.to_string()]);
        let _ = self.workspace.edit_active_tool_field(&sel_id, id_val);
    }

    /// Commit the active declarative assembly panel, optionally keeping it open for `Apply`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _action = rt.commit_assembly_panel(false);
    /// ```
    pub fn commit_assembly_panel(&mut self, keep_open: bool) -> Option<AssemblyViewportAction> {
        let kind = self.assembly_viewport.active_panel()?;
        let committed_msg = self.commit_active_assembly_tool(kind, keep_open)?;
        let action = self.assembly_viewport.commit(keep_open)?;
        if keep_open {
            if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
                self.shell.update_property_panel(spec);
            }
        } else {
            self.shell.close_property_panel();
        }
        self.status_message = committed_msg;
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
        Some(action)
    }

    fn commit_active_assembly_tool(
        &mut self,
        kind: AssemblyPanelKind,
        keep_open: bool,
    ) -> Option<String> {
        let result = if self.workspace.repl().active_tool().is_some() {
            self.workspace
                .commit_active_tool(keep_open)
                .map_err(|e| e.to_string())
        } else {
            self.commit_assembly_panel_via_wire(kind)
        };
        match result {
            Ok(msg) => Some(msg),
            Err(err) => {
                self.on_panel_commit_err(err);
                None
            }
        }
    }

    /// Cancel any active declarative assembly panel and close the property panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.cancel_assembly_panel();
    /// ```
    pub fn cancel_assembly_panel(&mut self) -> AssemblyViewportAction {
        let action = self.assembly_viewport.cancel();
        let _ = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        self.status_message = "Ready".into();
        action
    }

    /// Return the currently open declarative assembly panel kind, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_assembly_panel(), None);
    /// ```
    pub fn active_assembly_panel(&self) -> Option<AssemblyPanelKind> {
        self.assembly_viewport.active_panel()
    }

    /// Return the active assembly panel viewport prompt, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_assembly_prompt(), None);
    /// ```
    pub fn active_assembly_prompt(&self) -> Option<&'static str> {
        self.assembly_viewport.active_prompt()
    }

    pub(super) fn apply_sliceless_assembly_field_change(
        &mut self,
        field_id: &str,
        value: &PanelValue,
    ) -> bool {
        let Some(kind) = self.assembly_viewport.active_panel() else {
            return false;
        };
        if self.workspace.repl().active_tool().is_some() {
            return false;
        }
        let panel = self.shell.property_panel_mut();
        if panel.edit_field(field_id, value.clone()).is_none() {
            self.report_sliceless_assembly_field_error(field_id, value);
            return true;
        }
        self.refresh_sliceless_assembly_spec(kind, field_id, value);
        true
    }

    fn report_sliceless_assembly_field_error(&mut self, field_id: &str, value: &PanelValue) {
        let msg = self.format_sliceless_assembly_field_error(field_id, value);
        self.status_message = msg.clone();
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        spec.diagnostics.retain(|d| d.code != "panel.field");
        spec.diagnostics
            .push(Diagnostic::new(Severity::Error, "panel.field", msg));
        self.shell.update_property_panel(spec);
    }

    fn format_sliceless_assembly_field_error(&self, field_id: &str, value: &PanelValue) -> String {
        let spec = self.shell.property_panel().active_spec();
        if let Some(kind) = spec
            .and_then(|s| find_panel_control(s, field_id))
            .map(expected_value_kind)
        {
            return format!(
                "invalid value {value:?} for assembly panel field {field_id:?}: expected {kind}"
            );
        }
        let expected = spec.map(panel_field_ids).unwrap_or_default();
        format!(
            "unknown assembly panel field {field_id:?}: expected one of [{}]",
            expected.join(", ")
        )
    }

    fn refresh_sliceless_assembly_spec(
        &mut self,
        kind: AssemblyPanelKind,
        field_id: &str,
        value: &PanelValue,
    ) {
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        spec.diagnostics.clear();
        if kind == AssemblyPanelKind::Constraint && field_id == "type" {
            sync_constraint_offset_unit(&mut spec, value);
        }
        self.shell.update_property_panel(spec);
    }
}

fn panel_field_ids(spec: &PropertyPanelSpec) -> Vec<&str> {
    spec.sections
        .iter()
        .flat_map(|s| s.controls.iter())
        .map(control_id)
        .collect()
}

fn control_id(control: &PanelControlSpec) -> &str {
    match control {
        PanelControlSpec::Selector { id, .. }
        | PanelControlSpec::QuantityInput { id, .. }
        | PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::Toggle { id, .. }
        | PanelControlSpec::TextInput { id, .. }
        | PanelControlSpec::CustomView { id, .. } => id,
    }
}

fn find_panel_control<'a>(
    spec: &'a PropertyPanelSpec,
    field_id: &str,
) -> Option<&'a PanelControlSpec> {
    spec.sections
        .iter()
        .flat_map(|s| s.controls.iter())
        .find(|c| control_id(c) == field_id)
}

fn expected_value_kind(control: &PanelControlSpec) -> &'static str {
    match control {
        PanelControlSpec::Selector { .. } => "PanelValue::Selection",
        PanelControlSpec::QuantityInput { .. } => "PanelValue::Expression",
        PanelControlSpec::EnumChoice { .. } => "PanelValue::Choice",
        PanelControlSpec::Toggle { .. } => "PanelValue::Toggle",
        PanelControlSpec::TextInput { .. } => "PanelValue::Text",
        PanelControlSpec::CustomView { .. } => {
            "no PanelValue (custom view is not directly editable)"
        }
    }
}

fn sync_constraint_offset_unit(spec: &mut PropertyPanelSpec, value: &PanelValue) {
    let PanelValue::Choice(choice) = value else {
        return;
    };
    for control in spec.sections.iter_mut().flat_map(|s| s.controls.iter_mut()) {
        update_constraint_offset_control(control, choice);
    }
}

fn update_constraint_offset_control(control: &mut PanelControlSpec, constraint_type: &str) {
    if control_id(control) != "offset" {
        return;
    }
    if let PanelControlSpec::QuantityInput {
        label,
        dimension,
        expression,
        ..
    } = control
    {
        let (name, target, default_expr) =
            AssemblyPanelKind::constraint_offset_defaults(constraint_type);
        *label = name.into();
        if *dimension != target {
            *dimension = target;
            *expression = default_expr.into();
        }
    }
}
