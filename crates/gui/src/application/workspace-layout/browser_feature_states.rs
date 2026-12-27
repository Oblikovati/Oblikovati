// SPDX-License-Identifier: GPL-2.0-only
//! Show feature suppression differences between model states (#4119).
use super::*;
use crate::accessible_controls::AccessibleControls;

pub(super) fn model_state_indicator(
    ui: &Ui,
    browser: &GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> bool {
    let Some(values) = collect_state_suppressions(browser, feature) else {
        return false;
    };
    let Ok(values) = values else {
        ui.same_line();
        ui.muted_text("Model state error");
        return false;
    };
    if values.iter().all(|(_, sup)| *sup == feature.suppressed) {
        return false;
    }
    draw_model_state_popup(ui, &values)
}

fn collect_state_suppressions<'a>(
    browser: &'a GuiModelBrowser,
    feature: &GuiBrowserFeature,
) -> Option<Result<Vec<(&'a str, bool)>, String>> {
    let states = browser.model_states.as_ref()?;
    let active = states.active()?;
    let override_val = states.suppression_override(active.id, feature.id.0).ok()?;
    let authored = override_val.map_or(feature.suppressed, |v| !v);
    Some(
        states
            .list()
            .iter()
            .map(|m| {
                states
                    .suppressed_for(m.id, feature.id.0, authored)
                    .map(|s| (m.name.as_str(), s))
            })
            .collect(),
    )
}

fn draw_model_state_popup(ui: &Ui, values: &[(&str, bool)]) -> bool {
    ui.same_line();
    if ui.small_push_button("States") {
        ui.open_popup("##feature-model-states");
    }
    let hovered = ui.is_item_hovered();
    if let Some(_popup) = ui.popup_menu("##feature-model-states") {
        for &(name, suppressed) in values {
            let state = if suppressed { "Suppressed" } else { "Computed" };
            ui.plain_text(format!("{name}: {state}"));
        }
    }
    hovered
}
