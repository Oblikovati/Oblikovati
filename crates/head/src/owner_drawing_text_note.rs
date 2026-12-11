// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner transactions for drawing general text notes and referenced model parameter collection.
use crate::runtime::gui_dto_bridge::FromGui;
use oblikovati_gui::{GuiDrawingDimensionAction, GuiDrawingModelParameter, GuiDrawingModelSource};
use oblikovati_model::{
    parameter::{ParameterValue, kind_name},
    quantity::Dimension,
};

impl_desktop_owner! {
    pub(crate) fn drawing_text_note_action(
        &mut self,
        action: &GuiDrawingDimensionAction,
    ) -> Result<bool, String> {
        match action {
            GuiDrawingDimensionAction::CreateTextNote { drawing, text_note } => {
                let def = (**text_note).clone().from_gui();
                self.run_active_drawing_command(*drawing, "Text", |doc, active| {
                    doc.add_text_note(active, def.clone())
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::UpdateTextNote { drawing, text_note } => {
                let def = (**text_note).clone().from_gui();
                self.run_active_drawing_command(*drawing, "Edit Text", |doc, active| {
                    doc.update_text_note(active, def.clone())
                        .map_err(|cause| cause.to_string())
                })
            }
            GuiDrawingDimensionAction::DeleteTextNote { drawing, name } => {
                let target = name.clone();
                self.run_active_drawing_command(*drawing, "Delete Text", |doc, active| {
                    doc.delete_text_note(active, &target)
                        .map(|_| ())
                        .map_err(|cause| cause.to_string())
                })
            }
            _ => Ok(false),
        }
    }

    pub(crate) fn collect_drawing_model_sources(
        &self,
        view_sources: &[u64],
    ) -> Vec<GuiDrawingModelSource> {
        let workspace = self.files.workspace();
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for &source in view_sources {
            if seen.contains(&source) {
                continue;
            }
            seen.push(source);
            let Ok(session) = workspace.session(source) else {
                continue;
            };
            let name = workspace
                .display_name(source)
                .map(str::to_owned)
                .unwrap_or_else(|_| format!("Model {source}"));
            let params = &session.snapshot().parameters;
            let units = params.units();
            let length_unit = units.preferred_name(Dimension::Length).to_owned();
            let mut entries = Vec::new();
            for &id in params.ids() {
                let Some(record) = params.get(id) else {
                    continue;
                };
                let kind = kind_name(record.kind).unwrap_or("Model").to_owned();
                let (numeric_value, unit, formatted) = match &record.last_good_value {
                    Some(ParameterValue::Numeric(quantity)) => {
                        let val = units
                            .format_value(*quantity)
                            .ok()
                            .and_then(|s| s.parse::<f64>().ok());
                        let suffix = units.preferred_name(quantity.dimension).to_owned();
                        let text = units.format_precise(*quantity).unwrap_or_default();
                        (val, suffix, text)
                    }
                    Some(ParameterValue::Text(text)) => (None, String::new(), text.clone()),
                    Some(ParameterValue::Boolean(b)) => (None, String::new(), b.to_string()),
                    None => (Some(0.0), String::new(), "0".into()),
                };
                entries.push(GuiDrawingModelParameter {
                    name: record.name.clone(),
                    kind,
                    numeric_value,
                    unit,
                    formatted,
                });
            }
            out.push(GuiDrawingModelSource {
                name,
                length_unit,
                parameters: entries,
            });
        }
        out
    }
}
