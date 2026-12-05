// SPDX-License-Identifier: GPL-2.0-only
//! `Manage.Parameters` vertical `CommandSlice` and `parameters.*` / `units.*` wire dispatch.

use crate::sheet::{ParameterKind, ParameterSheet};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandDescriptor, CommandGrammar,
    CommandSlice, InteractiveTool, PanelMode, PropertyControlSpec, PropertyPanelSpec,
    ShortcutChord, Surface, ToolInput, ToolStepOutcome, TriggerMode, WireMethodSpec,
};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

struct ParametersTool {
    prompt: String,
}

impl InteractiveTool for ParametersTool {
    fn command_id(&self) -> &str {
        "Manage.Parameters"
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        parameters_panel_spec()
    }

    fn prompt(&self) -> &str {
        &self.prompt
    }

    fn is_dimension_input_focused(&self) -> bool {
        false
    }

    fn apply_input(&mut self, input: ToolInput) -> Result<ToolStepOutcome, DomainError> {
        match input {
            ToolInput::Confirm => Ok(ToolStepOutcome::Commit {
                summary: "Parameters updated".into(),
            }),
            ToolInput::Cancel => Ok(ToolStepOutcome::Cancelled),
            _ => Ok(ToolStepOutcome::Continue {
                prompt: self.prompt.clone(),
                dimension_box_focused: false,
            }),
        }
    }
}

fn parameters_panel_spec() -> PropertyPanelSpec {
    PropertyPanelSpec::new("Manage.Parameters", "Parameters", PanelMode::Create).with_section(
        "User Parameters",
        vec![PropertyControlSpec::Text {
            id: "filter".into(),
            label: "Filter".into(),
            value: String::new(),
        }],
    )
}

struct ManageParametersSlice;

impl CommandSlice for ManageParametersSlice {
    fn command_descriptor(&self) -> CommandDescriptor {
        let mut desc = CommandDescriptor::new("Manage.Parameters", "Parameters");
        desc.tab = "Manage".into();
        desc.panel = "Parameters".into();
        desc.alias = "FX".into();
        desc.environment = Environment(0);
        desc.keywords = vec!["equations".into(), "variables".into(), "units".into()];
        desc
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            id: "manage.parameters.open".into(),
            command_id: "Manage.Parameters".into(),
            label: "Open Parameters".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: ShortcutChord::parse("Ctrl+Shift+P").ok(),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandGrammar> {
        Surface::Provided(CommandGrammar::new(
            "PARAMETERS",
            &["FX", "PARAM"],
            "PARAMETERS [name=expression]",
            &["Edit parameters or press Enter to close"],
        ))
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(parameters_panel_spec())
    }

    fn start_tool(&self) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(ParametersTool {
            prompt: "Edit parameters or press Enter to close".into(),
        }))
    }

    fn wire_handler(&self) -> Surface<WireMethodSpec> {
        Surface::Provided(WireMethodSpec {
            method: "parameters.list".into(),
            summary: "List, add, edit, and delete document parameters and units".into(),
            args_schema_json: "{}".into(),
        })
    }
}

/// Register parameter commands into the unified `CommandCatalog`.
pub fn register_parameters_slices(catalog: &mut CommandCatalog) -> Result<(), DomainError> {
    catalog.register_slice(&ManageParametersSlice)
}

/// Dispatch `parameters.*` and `units.*` wire methods against a `ParameterSheet`.
pub fn handle_parameters_wire(
    sheet: &mut ParameterSheet,
    method: &str,
    params: &Value,
) -> Result<Value, DomainError> {
    match method {
        "parameters.list" => {
            let items: Vec<Value> = sheet
                .list()
                .map(|p| {
                    json!({
                        "id": p.id.raw(),
                        "name": p.name,
                        "expression": p.expression,
                        "value": p.quantity.value,
                        "unit": p.unit_name,
                    })
                })
                .collect();
            Ok(json!({ "parameters": items }))
        }
        "parameters.get" => {
            let name = required_str(params, "name")?;
            let p = sheet.get(name).ok_or_else(|| DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            })?;
            Ok(json!({
                "id": p.id.raw(),
                "name": p.name,
                "expression": p.expression,
                "value": p.quantity.value,
                "unit": p.unit_name,
            }))
        }
        "parameters.add" => {
            let name = required_str(params, "name")?;
            let expr = required_str(params, "expression")?;
            let unit = params.get("unit").and_then(Value::as_str).unwrap_or("mm");
            let p = sheet.add(name, ParameterKind::User, expr, unit)?;
            Ok(json!({ "id": p.id.raw(), "name": p.name, "value": p.quantity.value }))
        }
        "parameters.set" => {
            let name = required_str(params, "name")?;
            let expr = required_str(params, "expression")?;
            let changed = sheet.set_expression(name, expr)?;
            Ok(json!({ "changed": changed.iter().map(|id| id.raw()).collect::<Vec<_>>() }))
        }
        "parameters.delete" => {
            let name = required_str(params, "name")?;
            let removed = sheet.delete(name)?;
            Ok(json!({ "deleted": removed.name }))
        }
        "units.get" => Ok(json!({
            "length": sheet.units().preferred_unit(Dimension::Length),
            "angle": sheet.units().preferred_unit(Dimension::Angle),
            "mass": sheet.units().preferred_unit(Dimension::Mass),
        })),
        "units.set" => {
            if let Some(len) = params.get("length").and_then(Value::as_str) {
                sheet.units_mut().set_preferred(Dimension::Length, len)?;
            }
            if let Some(ang) = params.get("angle").and_then(Value::as_str) {
                sheet.units_mut().set_preferred(Dimension::Angle, ang)?;
            }
            Ok(json!({ "ok": true }))
        }
        _ => Err(DomainError::NotFound {
            kind: "ParametersWireMethod",
            key: method.to_owned(),
        }),
    }
}

fn required_str<'a>(params: &'a Value, field: &'static str) -> Result<&'a str, DomainError> {
    params
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| DomainError::invalid_id(field, params.to_string(), "a string JSON field"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_command_core::CommandToken;

    #[test]
    fn parameters_tool_handles_continue_confirm_and_cancel() {
        let slice = ManageParametersSlice;
        assert!(slice.ui_panel_spec().is_provided());
        let mut tool = slice.start_tool().provided().unwrap();
        assert_eq!(tool.command_id(), "Manage.Parameters");
        assert!(!tool.is_dimension_input_focused());
        assert_eq!(tool.panel_spec().command_id, "Manage.Parameters");
        assert!(matches!(
            tool.apply_input(ToolInput::CommandToken(CommandToken::Word("width".into())))
                .unwrap(),
            ToolStepOutcome::Continue { .. }
        ));
        assert!(matches!(
            tool.apply_input(ToolInput::Confirm).unwrap(),
            ToolStepOutcome::Commit { .. }
        ));
        assert!(matches!(
            tool.apply_input(ToolInput::Cancel).unwrap(),
            ToolStepOutcome::Cancelled
        ));
    }
}
