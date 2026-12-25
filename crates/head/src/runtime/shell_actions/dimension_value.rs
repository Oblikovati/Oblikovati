// SPDX-License-Identifier: GPL-2.0-only
//! The value that the user types in the editor of a sketch dimension (#4430).

use super::requests::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_PARAMETERS_SET, ParameterInfo, ParameterSetArgs};
use oblikovati_command_core::SketchAnnotation;
use oblikovati_gui::GuiDimensionValue;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give a new value to the parameter of a dimension label.
    pub(in crate::runtime) fn edit_dimension_value(
        &mut self,
        value: &GuiDimensionValue,
    ) -> Result<(), String> {
        let mut rows = self.frame.annotations.iter();
        let label = rows.find_map(|row| match row {
            SketchAnnotation::Dimension(label)
                if (label.sketch, label.constraint) == (value.sketch, value.constraint) =>
            {
                Some(label)
            }
            _ => None,
        });
        let (sketch, constraint) = (value.sketch, value.constraint);
        let label = label.ok_or_else(|| {
            format!("dimension {constraint}: expected a dimension of sketch {sketch}")
        })?;
        if label.driven {
            let name = &label.parameter;
            return Err(format!("dimension {name}: expected a driving dimension"));
        }
        let change = ParameterSetArgs {
            name: label.parameter.clone(),
            expression: value.expression.clone(),
            ..Default::default()
        };
        self.in_one_step("Edit Dimension", |rt| rt.set_evaluated_size(&change))?;
        self.status_message = format!("{} = {}", change.name, change.expression);
        Ok(())
    }

    /// The API keeps an expression with an unknown name, because the parameter can come later. The
    /// value of a dimension must have a size now, thus the editor refuses such an expression.
    fn set_evaluated_size(&mut self, change: &ParameterSetArgs) -> Result<(), String> {
        let reply = self.request_reply(&WireRequest::new(METHOD_PARAMETERS_SET, change)?)?;
        let set = serde_json::from_slice::<ParameterInfo>(&reply)
            .map_err(|cause| format!("{METHOD_PARAMETERS_SET}: expected a parameter: {cause}"))?;
        if set.health.is_empty() {
            return Ok(());
        }
        let ParameterSetArgs {
            name, expression, ..
        } = change;
        Err(format!("{name} = {expression}: {}", set.health))
    }

    /// The warning window tells the reason of a refused size. The Dimension tool still waits for
    /// geometry, thus the status bar keeps its prompt.
    pub(in crate::runtime) fn prompt_after_refused_size(
        &mut self,
        edited: Result<(), String>,
    ) -> Result<(), String> {
        if edited.is_ok() || !self.dimension_tool_is_active() {
            return edited;
        }
        self.show_sketch_tool_panel();
        Ok(())
    }
}
