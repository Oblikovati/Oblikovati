// SPDX-License-Identifier: GPL-2.0-only
//! Centered document title and active model-state caption in the application bar.

use crate::GuiCommandState;
use imgui::Ui;

pub(super) fn draw(ui: &Ui, state: &GuiCommandState, home: bool, height: f32) {
    let title = active_title(state, home);
    let left = ui.item_rect_max()[0] + 12.;
    let right = ui.window_pos()[0] + ui.window_size()[0] - 8.;
    let screen_center = ui.io().display_size[0] / 2.;
    let title = crate::application::home_recent_documents::recent_rows::fit_recent_cell(
        &title,
        right - left,
        |text| ui.calc_text_size(text)[0],
    );
    let [width, text_height] = ui.calc_text_size(&title);
    if right > left + width {
        let x = (screen_center - width / 2.).clamp(left, right - width);
        crate::widget_abi::literal_text(
            ui,
            [x, (height - text_height) / 2.],
            ui.style_color(imgui::StyleColor::Text),
            &title,
        );
    }
}

fn active_title(state: &GuiCommandState, home: bool) -> String {
    if home && state.document.is_some() {
        return "Home — Oblikovati".to_owned();
    }
    state
        .documents
        .iter()
        .find(|item| Some(item.id) == state.document)
        .map_or_else(
            || "Oblikovati".to_owned(),
            |document| document_title(state, document),
        )
}

fn document_title(
    state: &GuiCommandState,
    document: &oblikovati_api::wire::DocumentInfo,
) -> String {
    let changed = if document.dirty { "* " } else { "" };
    match state.document_model_states.get(&document.id) {
        Some(active) => format!("{changed}{} <{active}> — Oblikovati", document.name),
        None => format!("{changed}{} — Oblikovati", document.name),
    }
}
