// SPDX-License-Identifier: GPL-2.0-only
//! Combo and body-picker widgets for the Extrude reference extent panel.
use imgui::Ui;

pub(super) fn draw_body_picker(
    ui: &Ui,
    label: &str,
    id: &str,
    selected: &mut Option<String>,
    bodies: &[crate::GuiBrowserBody],
) -> bool {
    crate::theme::property_label(ui, label);
    let preview = selected
        .as_deref()
        .and_then(|key| {
            bodies
                .iter()
                .find(|b| b.key == key)
                .map(|b| b.name.as_str())
        })
        .unwrap_or("Select Body");
    let Some(_combo) = ui.begin_combo(id, preview) else {
        return false;
    };
    let mut changed = false;
    for body in bodies {
        let is_selected = selected.as_deref() == Some(body.key.as_str());
        if ui
            .selectable_config(&body.name)
            .selected(is_selected)
            .build()
            && !is_selected
        {
            *selected = Some(body.key.clone());
            changed = true;
        }
    }
    changed
}

// Selecting the already active row only dismisses the popup.
pub(super) fn extent_combo<const N: usize>(
    ui: &Ui,
    id: &str,
    selected: usize,
    labels: [&str; N],
    enabled: [bool; N],
) -> Option<usize> {
    let _combo = ui.begin_combo(id, labels[selected])?;
    labels.into_iter().enumerate().find_map(|(index, label)| {
        (ui.selectable_config(label)
            .selected(index == selected)
            .disabled(!enabled[index])
            .build()
            && index != selected)
            .then_some(index)
    })
}
