// SPDX-License-Identifier: GPL-2.0-only
//! The Document Settings panel shows the units of the active document and changes only them.

use super::{
    DesktopRuntime,
    shell_panel_apply::{spec_choice, spec_toggle},
};
use oblikovati_api::wire::METHOD_DOCUMENTS_SET_UNITS;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

const LENGTH: &str = "length_unit";
const ANGLE: &str = "angle_unit";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Without this, the panel shows millimetres for each document, and OK writes them.
    pub(super) fn fill_document_settings_panel(&mut self) {
        let Some(mut spec) = self.shell.property_panel().spec().cloned() else {
            return;
        };
        let units = self.build_frame_commands().document_units;
        let recompute = self
            .workspace
            .preferences()
            .options
            .auto_recompute_downstream;
        for control in spec.sections.iter_mut().flat_map(|it| &mut it.controls) {
            if let PanelControlSpec::Toggle { checked, .. } = control {
                *checked = recompute;
            } else if let Some(units) = &units {
                show_unit(control, LENGTH, &units.length_unit);
                show_unit(control, ANGLE, &units.angle_unit);
            }
        }
        self.shell.update_property_panel(spec);
    }

    pub(super) fn apply_document_settings(
        &mut self,
        spec: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        if self.workspace.active_document_id().is_none() {
            return Err("Document Settings: expected an open document, got none".into());
        }
        let unit = |id| spec_choice(spec, id).ok_or_else(|| format!("{id}: expected a unit"));
        let [length, angle] = [unit(LENGTH)?, unit(ANGLE)?];
        let args = serde_json::json!({ "lengthUnit": length, "angleUnit": angle });
        self.call_workspace_json(METHOD_DOCUMENTS_SET_UNITS, &args)?;
        if let Some(auto) = spec_toggle(spec, "auto_recompute") {
            let options = &mut self.workspace.preferences_mut().options;
            options.auto_recompute_downstream = auto;
        }
        Ok(format!("Applied Document Settings ({length}/{angle})"))
    }
}

/// A document can have a unit that the list of the panel does not have, such as feet.
fn show_unit(control: &mut PanelControlSpec, wanted: &str, unit: &str) {
    let PanelControlSpec::EnumChoice {
        id,
        options,
        selected,
        ..
    } = control
    else {
        return;
    };
    if id != wanted {
        return;
    }
    if !options.iter().any(|it| it == unit) {
        options.push(unit.to_owned());
    }
    unit.clone_into(selected);
}
