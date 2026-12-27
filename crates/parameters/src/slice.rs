// SPDX-License-Identifier: GPL-2.0-only
//! Vertical slice for `Manage.Parameters` (`CommandSlice` implementation).

use crate::{Expression, ParameterWireService};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, LARGE_ICON_BUTTON, PART_RIBBON},
    wire::*,
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandAvailability, CommandBarGrammar, CommandDescriptor,
    CommandSlice, CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue,
    PropertyPanelSpec, ShortcutChord, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
    TriggerMode, WireEndpoint,
};
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};
use serde::{Serialize, de::DeserializeOwned};

/// Exhaustive vertical slice for the `Manage.Parameters` command and parameters wire surface.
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
        desc.tooltip_title = "Parameters".into();
        desc.keywords = vec![
            "parameters".into(),
            "fx".into(),
            "equations".into(),
            "units".into(),
        ];
        Surface::Provided(desc)
    }

    fn bindable_operations(&self) -> Surface<Vec<BindableOperation>> {
        Surface::Provided(vec![BindableOperation {
            operation_id: "Manage.Parameters".into(),
            command_id: "Manage.Parameters".into(),
            display_name: "Parameters".into(),
            scope: BindingScope::Environment(BASE_ENVIRONMENT),
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Ctrl+Shift+P").expect("valid chord")),
        }])
    }

    fn command_bar_grammar(&self) -> Surface<CommandBarGrammar> {
        Surface::Provided(CommandBarGrammar {
            primary_word: "PARAMETERS".into(),
            aliases: vec!["FX".into(), "PARAMS".into()],
            syntax: "PARAMETERS [Add | Units | Done]".into(),
            prompt_options: vec!["Add".into(), "Units".into(), "Done".into()],
        })
    }

    fn ui_panel_spec(&self) -> Surface<PropertyPanelSpec> {
        Surface::Provided(parameters_panel_spec_for("", "10 mm"))
    }

    fn start_tool(&self, mode: ToolLaunchMode) -> Surface<Box<dyn InteractiveTool>> {
        Surface::Provided(Box::new(ParametersTool::new(mode)))
    }

    fn wire_handler(&self) -> Surface<Vec<WireEndpoint>> {
        Surface::Provided(parameter_endpoints())
    }
}

/// A request that needs no document.
type StatelessCall = fn(&str) -> Result<String, DomainError>;

const STATELESS_ENDPOINTS: &[(&str, &str, StatelessCall)] = &[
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

const HOST_QUERY_ENDPOINTS: &[(&str, &str)] = &[
    (METHOD_PARAMETERS_LIST, "List document parameters"),
    (METHOD_PARAMETERS_GET, "Get one document parameter"),
    (METHOD_PARAMETERS_GET_DETAIL, "Get parameter detail"),
    (
        METHOD_PARAMETERS_GET_SETTINGS,
        "Read parameter display settings",
    ),
    (METHOD_PARAMETERS_GROUPS_LIST, "List parameter groups"),
    (
        METHOD_PARAMETERS_DERIVED_TABLES_LIST,
        "List derived parameter tables",
    ),
    (METHOD_PARAMETERS_EXPORT, "Export parameters as XML"),
    (METHOD_PARAMETERS_DRIVEN_BY, "List driving parameters"),
    (METHOD_PARAMETERS_DEPENDENTS, "List dependent parameters"),
    (METHOD_DOCUMENTS_GET_UNITS, "Read document units"),
    (METHOD_UNITS_GET_STRING_FROM_TYPE, "Read preferred unit"),
    (METHOD_UNITS_GET_STRING_FROM_VALUE, "Format numeric value"),
    (
        METHOD_UNITS_GET_PRECISE_STRING_FROM_VALUE,
        "Format precise numeric value",
    ),
    (
        METHOD_UNITS_GET_VALUE_FROM_EXPRESSION,
        "Evaluate expression in requested units",
    ),
    (
        METHOD_UNITS_GET_DATABASE_UNITS_FROM_EXPRESSION,
        "Evaluate expression in database units",
    ),
    (METHOD_UNITS_IS_EXPRESSION_VALID, "Validate expression"),
    (
        METHOD_UNITS_COMPATIBLE_UNITS,
        "Check expression unit compatibility",
    ),
];

const HOST_COMMAND_ENDPOINTS: &[(&str, &str)] = &[
    (METHOD_PARAMETERS_ADD, "Add a user parameter"),
    (METHOD_PARAMETERS_SET, "Set parameter expression"),
    (METHOD_PARAMETERS_RENAME, "Rename a parameter"),
    (METHOD_PARAMETERS_CONVERT, "Convert parameter kind"),
    (METHOD_PARAMETERS_DELETE, "Delete a parameter"),
    (METHOD_PARAMETERS_UPDATE, "Update parameter metadata"),
    (METHOD_PARAMETERS_SET_TOLERANCE, "Set parameter tolerance"),
    (
        METHOD_PARAMETERS_SET_EXPRESSION_LIST,
        "Replace parameter choices",
    ),
    (
        METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE,
        "Sweep parameter model-value selection",
    ),
    (METHOD_PARAMETERS_IMPORT, "Import parameters from XML"),
    (
        METHOD_PARAMETERS_SET_SETTINGS,
        "Update parameter display settings",
    ),
    (METHOD_DOCUMENTS_SET_UNITS, "Update document units"),
    (METHOD_PARAMETERS_GROUPS_ADD, "Create parameter group"),
    (METHOD_PARAMETERS_GROUPS_DELETE, "Delete parameter group"),
    (
        METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME,
        "Rename parameter group",
    ),
    (
        METHOD_PARAMETERS_GROUPS_ADD_MEMBER,
        "Add parameter to group",
    ),
    (
        METHOD_PARAMETERS_GROUPS_REMOVE_MEMBER,
        "Remove parameter from group",
    ),
    (
        METHOD_PARAMETERS_DERIVED_TABLES_ADD,
        "Add derived parameter table",
    ),
    (
        METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
        "Delete derived parameter table",
    ),
    (
        METHOD_PARAMETERS_DERIVED_TABLES_SET_LINKED,
        "Update linked derived parameters",
    ),
];

fn parameter_endpoints() -> Vec<WireEndpoint> {
    let stateless = STATELESS_ENDPOINTS
        .iter()
        .map(|&(m, d, h)| WireEndpoint::stateless(m, d, h));
    let queries = HOST_QUERY_ENDPOINTS
        .iter()
        .map(|&(m, d)| WireEndpoint::host_query(m, d));
    let commands = HOST_COMMAND_ENDPOINTS
        .iter()
        .map(|&(m, d)| WireEndpoint::host_command(m, d));
    stateless.chain(queries).chain(commands).collect()
}

fn invoke_stateless<Req: DeserializeOwned, Res: Serialize>(
    method: &str,
    request: &str,
    handler: impl FnOnce(Req) -> Result<Res, oblikovati_api::Error>,
) -> Result<String, DomainError> {
    let payload = if request.trim().is_empty() {
        "{}"
    } else {
        request
    };
    let args: Req = serde_json::from_str(payload).map_err(|e| validation(method, e))?;
    let res = handler(args).map_err(|e| validation(method, e))?;
    serde_json::to_string(&res).map_err(|e| validation(method, e))
}

fn validation(method: &str, err: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: method.into(),
        expected: err.to_string(),
    }
}

fn wire_convert(req: &str) -> Result<String, DomainError> {
    invoke_stateless(
        METHOD_UNITS_CONVERT,
        req,
        ParameterWireService::convert_units,
    )
}

fn wire_category(req: &str) -> Result<String, DomainError> {
    invoke_stateless(
        METHOD_UNITS_GET_TYPE_FROM_STRING,
        req,
        ParameterWireService::unit_category,
    )
}

fn wire_refs(req: &str) -> Result<String, DomainError> {
    invoke_stateless(
        METHOD_UNITS_GET_DRIVING_PARAMETERS,
        req,
        ParameterWireService::expression_references,
    )
}

fn wire_canon(req: &str) -> Result<String, DomainError> {
    invoke_stateless(
        METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION,
        req,
        ParameterWireService::expression_canonical,
    )
}

fn parameters_panel_spec_for(name: &str, equation: &str) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Manage.Parameters", "Parameters");
    spec.sections.push(PanelSection {
        id: "filter".into(),
        title: "Filter & New Parameter".into(),
        collapsed: false,
        controls: parameter_panel_controls(name, equation),
    });
    spec
}

fn parameter_panel_controls(name: &str, equation: &str) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::TextInput {
            id: "name".into(),
            label: "Parameter Name".into(),
            value: name.into(),
            required: true,
        },
        PanelControlSpec::QuantityInput {
            id: "equation".into(),
            label: "Equation".into(),
            dimension: Dimension::Length,
            expression: equation.into(),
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
        parameters_panel_spec_for(&self.name, &self.equation)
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
        if !self.panel_spec().is_valid() {
            return ToolStepOutcome::Rejected {
                reason: "Parameter name is required before committing".into(),
            };
        }
        if let Err(err) = Expression::parse(&self.equation, &UnitsOfMeasure::default()) {
            return ToolStepOutcome::Rejected {
                reason: format!("Invalid parameter equation {:?}: {err}", self.equation),
            };
        }
        ToolStepOutcome::Committed {
            message: format!("Saved parameter {} = {}", self.name, self.equation),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled Parameters manager".into(),
        }
    }
}
