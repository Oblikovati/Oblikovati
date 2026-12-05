// SPDX-License-Identifier: GPL-2.0-only
//! Vertical-slice contract for `Manage.Parameters` (`CommandSlice` + headless `ParametersTool`).

use crate::{ParameterSheet, ParameterWireService};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, LARGE_ICON_BUTTON, PART_RIBBON},
    wire::{
        METHOD_DOCUMENTS_GET_UNITS, METHOD_PARAMETERS_LIST, METHOD_UNITS_CONVERT,
        METHOD_UNITS_GET_DRIVING_PARAMETERS, METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION,
        METHOD_UNITS_GET_TYPE_FROM_STRING,
    },
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, ShortcutChord, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
    TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};

/// Canonical vertical-slice command for the Parameters manager (`Manage.Parameters`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ManageParametersSlice;

impl CommandSlice for ManageParametersSlice {
    fn command_descriptor(&self) -> Surface<CommandDescriptor> {
        let mut desc = CommandDescriptor::builtin("Manage.Parameters", "Parameters");
        desc.ribbon = PART_RIBBON;
        desc.tab = "Manage".into();
        desc.category = "Parameters".into();
        desc.alias = "FX".into();
        desc.button_style = LARGE_ICON_BUTTON;
        desc.availability = CommandAvailability::RequiresActiveDocument;
        desc.tooltip = "Open the document parameter table and expression manager".into();
        desc.tooltip_title = "Parameters".into();
        desc.keywords = vec!["parameters".into(), "fx".into(), "equation".into()];
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "Manage.Parameters".into(),
            command_id: "Manage.Parameters".into(),
            display_name: "Parameters".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Shift+F9").expect("valid chord")),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "PARAMETERS".into(),
            aliases: vec!["FX".into(), "PARAMS".into()],
            syntax: "PARAMETERS [filter]".into(),
            prompt_options: vec!["Add".into(), "Units".into(), "Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(parameters_panel_spec())
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(ParametersTool::new(mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(parameter_endpoints())
    }
}

type WireFn = fn(&str) -> Result<String, DomainError>;

const PARAMETER_ENDPOINTS: &[(&str, &str, WireFn)] = &[
    (
        METHOD_PARAMETERS_LIST,
        "List document parameters",
        wire_list,
    ),
    (
        METHOD_DOCUMENTS_GET_UNITS,
        "Read document units",
        wire_units,
    ),
    (METHOD_UNITS_CONVERT, "Convert unit value", wire_convert),
    (
        METHOD_UNITS_GET_TYPE_FROM_STRING,
        "Resolve unit category",
        wire_category,
    ),
    (
        METHOD_UNITS_GET_DRIVING_PARAMETERS,
        "Extract expression refs",
        wire_refs,
    ),
    (
        METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION,
        "Canonicalize expression",
        wire_canon,
    ),
];

fn parameter_endpoints() -> Vec<WireEndpoint> {
    PARAMETER_ENDPOINTS
        .iter()
        .map(|&(method, description, handler)| endpoint(method, description, handler))
        .collect()
}

fn endpoint(
    method: &'static str,
    description: &'static str,
    handler: fn(&str) -> Result<String, DomainError>,
) -> WireEndpoint {
    WireEndpoint {
        method,
        description,
        handler,
    }
}

fn dispatch_stateless(method: &str, request: &str) -> Result<String, DomainError> {
    let sheet = ParameterSheet::new(UnitsOfMeasure::default());
    let bytes = ParameterWireService::dispatch_query(&sheet, method, request.as_bytes()).map_err(
        |err| DomainError::Validation {
            subject: method.into(),
            expected: err.to_string(),
        },
    )?;
    String::from_utf8(bytes).map_err(|err| DomainError::Validation {
        subject: method.into(),
        expected: err.to_string(),
    })
}

fn wire_list(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_PARAMETERS_LIST, req)
}

fn wire_units(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_DOCUMENTS_GET_UNITS, req)
}

fn wire_convert(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_UNITS_CONVERT, req)
}

fn wire_category(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_UNITS_GET_TYPE_FROM_STRING, req)
}

fn wire_refs(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_UNITS_GET_DRIVING_PARAMETERS, req)
}

fn wire_canon(req: &str) -> Result<String, DomainError> {
    dispatch_stateless(METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION, req)
}

fn parameters_panel_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Manage.Parameters", "Parameters");
    spec.sections.push(PanelSection {
        id: "filter".into(),
        title: "Filter & New Parameter".into(),
        collapsed: false,
        controls: parameter_panel_controls(),
    });
    spec
}

fn parameter_panel_controls() -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::TextInput {
            id: "name".into(),
            label: "Parameter Name".into(),
            value: String::new(),
            required: true,
        },
        PanelControlSpec::QuantityInput {
            id: "equation".into(),
            label: "Equation".into(),
            dimension: Dimension::Length,
            expression: "10 mm".into(),
            parameter_menu: true,
        },
    ]
}

struct ParametersTool {
    name: String,
    equation: String,
    editing: bool,
}

impl ParametersTool {
    fn new(mode: ToolLaunchMode) -> Self {
        Self {
            name: String::new(),
            equation: "10 mm".into(),
            editing: matches!(mode, ToolLaunchMode::Edit { .. }),
        }
    }

    fn apply_panel_value(&mut self, field_id: &str, value: PanelValue) -> Option<String> {
        match (field_id, value) {
            ("name", PanelValue::Text(v)) => {
                self.name = v;
                Some(format!("Parameter name set to {:?}", self.name))
            }
            ("equation", PanelValue::Expression(v)) => {
                self.equation = v;
                Some(format!("Equation set to {:?}", self.equation))
            }
            _ => None,
        }
    }
}

impl InteractiveTool for ParametersTool {
    fn command_id(&self) -> &str {
        "Manage.Parameters"
    }

    fn prompt(&self) -> &str {
        if self.editing {
            "Edit parameter expression [Done]:"
        } else {
            "Parameters [Add/Units/Done]:"
        }
    }

    fn options(&self) -> &[&str] {
        &["Add", "Units", "Done"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        parameters_panel_spec()
    }

    fn on_viewport_pick(&mut self, _pick: ToolPick) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: "Parameters manager does not accept viewport picks".into(),
        }
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        let Some(message) = self.apply_panel_value(field_id, value) else {
            return ToolStepOutcome::Rejected {
                reason: format!("unsupported field {field_id:?}"),
            };
        };
        ToolStepOutcome::Continue {
            prompt: self.prompt().into(),
            message: Some(message),
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("Done") => self.on_enter(),
            CommandToken::Keyword(word) => ToolStepOutcome::Continue {
                prompt: self.prompt().into(),
                message: Some(format!("Parameters option: {word}")),
            },
            _ => ToolStepOutcome::Rejected {
                reason: "expected Add, Units, or Done".into(),
            },
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Closed Parameters manager".into(),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled Parameters manager".into(),
        }
    }
}
