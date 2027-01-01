// SPDX-License-Identifier: GPL-2.0-only
//! The number that the user types on the command line for a field of a part tool.

use super::PartInteractiveTool;
use crate::features::{direct_edit, spec::FieldBlueprint, surfacing_slices::typed_number};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolStepOutcome};

impl PartInteractiveTool {
    /// The field that a number on the command line changes.
    fn primary_quantity_id(&self) -> Option<&'static str> {
        if self.spec.meta.command_id != "Modify.DirectEdit" {
            let primary = self.spec.primary_quantity_id?;
            let mut shown = self.all_fields().filter(|field| self.shows(field.id()));
            return match self.shows(primary) {
                true => Some(primary),
                false => shown
                    .find_map(FieldBlueprint::quantity_id)
                    .or(Some(primary)),
            };
        }
        let mode = match self.values.get("mode") {
            Some(PanelValue::Choice(mode)) => Some(mode.as_str()),
            _ => None,
        };
        direct_edit::primary_quantity(mode)
    }

    pub(super) fn set_primary_value(&mut self, value: f64) -> ToolStepOutcome {
        let own = typed_number(self.spec.meta.command_id, &mut self.values);
        let Some(id) = own.or_else(|| self.primary_quantity_id()) else {
            return self.refuse_number(value);
        };
        if let Some(reason) = validate_primary_number(value, self.requires_positive(id)) {
            return ToolStepOutcome::Rejected { reason };
        }
        let formatted = format!("{value}");
        match self.find_field(id) {
            Some(FieldBlueprint::Choice { .. }) => {
                self.on_panel_edit(id, PanelValue::Choice(formatted))
            }
            _ => self.keep_typed_number(id, formatted),
        }
    }

    fn keep_typed_number(&mut self, id: &str, formatted: String) -> ToolStepOutcome {
        self.values
            .insert(id.into(), PanelValue::Expression(formatted.clone()));
        self.dim_focused = self.spec.meta.supports_dim_input;
        self.step_prompt = format!("{} ({id}={formatted})", self.spec.meta.prompt);
        self.continue_with(&format!("Updated {id} to {formatted}"))
    }

    fn refuse_number(&self, value: f64) -> ToolStepOutcome {
        let command = self.spec.meta.command_id;
        ToolStepOutcome::Rejected {
            reason: format!("{command} number {value}: expected a selection or an option"),
        }
    }
}

fn validate_primary_number(value: f64, positive: bool) -> Option<String> {
    if !value.is_finite() || (positive && value <= 0.0) {
        let msg = if positive {
            "numeric magnitude must be finite and strictly positive"
        } else {
            "numeric parameter must be finite"
        };
        return Some(msg.into());
    }
    None
}
