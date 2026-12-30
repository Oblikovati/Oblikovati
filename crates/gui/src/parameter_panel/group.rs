// SPDX-License-Identifier: GPL-2.0-only
use super::request_state::ParameterEditRequest;
use super::*;
use crate::accessible_controls::AccessibleControls;
use oblikovati_api::types::ParameterGroupKey;
#[derive(Clone, Debug, PartialEq)]
pub struct GuiParameterGroupEdit {
    pub target: GuiParameterTextTarget,
    pub request: u64,
    pub key: ParameterGroupKey,
}
impl GuiParameterGroupEdit {
    /// Check one owned membership change; example: `edit.validate()?` before entering the document command.
    pub fn validate(&self) -> Result<(), String> {
        if self.target.document == 0
            || self.target.field != GuiParameterTextField::Name
            || self.request == 0
            || self.key.0.is_empty()
        {
            return Err(format!(
                "GUI parameter group edit {self:?}: expected an active name target, positive request, and nonempty group key"
            ));
        }
        crate::parameter_drafts::require_draft_text(&self.key.0, 1024 * 1024)
    }
}
#[derive(Default)]
pub(super) struct ParameterGroupEditor {
    target: Option<GuiParameterTextTarget>,
    dock_state: crate::dockable_lifecycle::DockableState,
    name: String,
    request: ParameterEditRequest<GuiParameterGroupEdit>,
}
impl crate::dockable_window::DockableWindow for ParameterGroupEditor {}
super::request_state::impl_parameter_modal_methods! {
    ParameterGroupEditor,
    title: "Add to Group",
    size: [360., 180.],
    edit: GuiParameterGroupEdit,
    action_variant: Group,
    clear_extra: |this| this.name.clear(),
    draw_fields: |this, ui| {
        ui.plain_text("Group name:");
        ui.input_text("##group-name", &mut this.name).build();
        ui.tell_field("Group name", &this.name);
    }
}

impl ParameterGroupEditor {
    pub(super) fn open(&mut self, document: u64, row: &GuiParameterRow) -> Result<(), String> {
        self.target = Some(GuiParameterTextTarget {
            document,
            parameter: row.parameter,
            field: GuiParameterTextField::Name,
        });
        self.dock_state.set_open(true);
        self.name.clear();
        self.request.retire();
        Ok(())
    }
    fn submit(&mut self) -> Result<Option<GuiParameterGroupEdit>, String> {
        if self.request.pending.is_some() {
            return Ok(None);
        }
        let target = self.target.ok_or_else(|| {
            "GUI group editor without target: expected an active parameter".to_owned()
        })?;
        let request = self.request.prepare()?;
        let edit = GuiParameterGroupEdit {
            target,
            request,
            key: ParameterGroupKey(self.name.trim().to_owned().into()),
        };
        edit.validate()?;
        self.request.publish(request, edit.clone())?;
        Ok(Some(edit))
    }
}
#[cfg(test)]
#[path = "group/tests.rs"]
mod tests;
