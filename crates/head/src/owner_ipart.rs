// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner handlers for Create iPart, Edit Table, and member activation (#3918).
use oblikovati_api::types::{MODEL_PARAM, VariantValue};
use oblikovati_gui::{GuiIpartAction, GuiIpartParameterCandidate, GuiModelBrowser};
use oblikovati_model::{
    feature::FeatureReadKey,
    history::DocumentSnapshot,
    ipart_factory::{IpartColumnKind, IpartFactory},
    parameter::ParameterValue,
    quantity::Dimension,
};

pub(in crate::owner) fn populate_ipart_browser(
    browser: &mut GuiModelBrowser,
    snapshot: &DocumentSnapshot,
) {
    browser.model_states = snapshot
        .model_states
        .as_ref()
        .map(crate::runtime::gui_dto_bridge::model_states_to_gui);
    browser.part_design_views = snapshot
        .part_design_views
        .as_ref()
        .map(crate::runtime::gui_dto_bridge::part_design_views_to_gui);
    browser.ipart_factory = snapshot
        .ipart_factory
        .as_ref()
        .map(crate::runtime::gui_dto_bridge::ipart_factory_to_gui);
    browser.ipart_parameters = collect_ipart_parameters(snapshot);
}

fn collect_ipart_parameters(snapshot: &DocumentSnapshot) -> Vec<GuiIpartParameterCandidate> {
    let mut out = Vec::new();
    for &id in snapshot.parameters.ids() {
        let Some(state) = snapshot.parameters.get(id) else {
            continue;
        };
        let feature_name = (state.kind == MODEL_PARAM)
            .then(|| {
                snapshot
                    .work_geometry
                    .features()
                    .iter()
                    .find(|feat| feat.reads().keys().contains(&FeatureReadKey::Parameter(id)))
                    .map(|feat| feat.name().to_owned())
            })
            .flatten();
        let display_value = format_parameter_display(state.last_good_value.as_ref(), &state.source);
        out.push(GuiIpartParameterCandidate {
            parameter_id: id,
            name: state.name.clone(),
            feature_name,
            display_value,
        });
    }
    out
}

fn format_parameter_display(value: Option<&ParameterValue>, fallback_source: &str) -> String {
    match value {
        Some(ParameterValue::Numeric(quantity)) => match quantity.dimension {
            Dimension::Length => format!("{} mm", format_number(quantity.value * 10.0)),
            Dimension::Angle => format!("{} deg", format_number(quantity.value.to_degrees())),
            _ => format_number(quantity.value),
        },
        Some(ParameterValue::Text(text)) => text.clone(),
        Some(ParameterValue::Boolean(flag)) => {
            if *flag {
                "True".into()
            } else {
                "False".into()
            }
        }
        None => fallback_source.to_owned(),
    }
}

fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-6 {
        format!("{}", value.round() as i64)
    } else {
        let formatted = format!("{value:.4}");
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn apply_active_member_to_snapshot(
    snapshot: &mut DocumentSnapshot,
    factory: &IpartFactory,
) -> Result<(), String> {
    let Some(active) = factory.active() else {
        return Err(format!(
            "active iPart member {}: expected an existing member",
            factory.active_member
        ));
    };
    for column in &factory.columns {
        let Some(cell_value) = active.values.get(&column.id) else {
            continue;
        };
        match &column.kind {
            IpartColumnKind::Parameter { parameter_id } => {
                if let Some(state) = snapshot.parameters.get(*parameter_id) {
                    if matches!(state.last_good_value, Some(ParameterValue::Text(_))) {
                        snapshot
                            .parameters
                            .set_text(*parameter_id, cell_value)
                            .map_err(|cause| cause.to_string())?;
                    } else {
                        let dimension = match state.last_good_value {
                            Some(ParameterValue::Numeric(quantity)) => quantity.dimension,
                            _ => Dimension::Unitless,
                        };
                        snapshot
                            .parameters
                            .set_authored_expression(*parameter_id, cell_value, dimension)
                            .map_err(|cause| cause.to_string())?;
                    }
                }
            }
            IpartColumnKind::Property { set, name } => {
                let _ = snapshot.properties.ensure_set(set);
                let _ =
                    snapshot
                        .properties
                        .put(set, name, VariantValue::String(cell_value.clone()));
            }
            IpartColumnKind::Suppression { .. } | IpartColumnKind::Other { .. } => {}
        }
    }
    Ok(())
}

impl_desktop_owner! {
    pub(in crate::owner) fn ipart_command(
        &mut self,
        action: GuiIpartAction,
    ) -> Result<bool, String> {
        match action {
            GuiIpartAction::Open => Ok(false),
            GuiIpartAction::Commit { document, factory } => {
                let factory = crate::runtime::gui_dto_bridge::ipart_factory_from_gui(*factory);
                factory.validate()?;
                let label = {
                    let session = self.workspace_session(document)?;
                    if session.snapshot().ipart_factory.is_some() {
                        "Edit iPart Table"
                    } else {
                        "Create iPart"
                    }
                };
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run(label, |snapshot, _| {
                        apply_active_member_to_snapshot(snapshot, &factory)?;
                        snapshot.ipart_factory = Some(factory.clone());
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
            GuiIpartAction::SetScope { document, scope } => {
                let scope = crate::runtime::gui_dto_bridge::ipart_edit_scope_from_gui(scope);
                self.files
                    .commands(document)
                    .map_err(|cause| cause.to_string())?
                    .run(scope.label(), |snapshot, _| {
                        let mut factory = snapshot.ipart_factory.clone().ok_or_else(|| {
                            "iPart factory None: expected an authored iPart table".to_string()
                        })?;
                        factory.set_edit_scope(scope);
                        snapshot.ipart_factory = Some(factory);
                        Ok::<(), String>(())
                    })
                    .map_err(|cause| cause.to_string())?;
                Ok(true)
            }
        }
    }

    pub(in crate::owner) fn activate_ipart_member(
        &mut self,
        document: u64,
        member_id: u64,
    ) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Activate iPart Member", |snapshot, _| {
                let mut factory = snapshot.ipart_factory.clone().ok_or_else(|| {
                    "iPart factory None: expected an authored iPart table".to_string()
                })?;
                factory.activate(member_id)?;
                apply_active_member_to_snapshot(snapshot, &factory)?;
                snapshot.ipart_factory = Some(factory);
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
