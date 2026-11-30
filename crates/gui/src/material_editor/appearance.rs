// SPDX-License-Identifier: GPL-2.0-only
//! Appearance tab for the Material Editor, reusing the Appearance Editor controls.
use crate::GuiAssetChoice;
use crate::appearance_editor::{
    AppearanceDraft, PreviewOptions, draw_generic_sections, preview_asset,
};
use crate::application::model_browser::color_dialog::ColorDialog;
use imgui::Ui;

pub(super) fn draw(
    ui: &Ui,
    body_height: f32,
    appearance_asset: Option<&GuiAssetChoice>,
    appearance_draft: &mut Option<AppearanceDraft>,
    preview_options: &mut PreviewOptions,
    color_dialog: &mut ColorDialog,
    texture_open: &mut bool,
) {
    let (Some(asset), Some(draft)) = (appearance_asset, appearance_draft.as_mut()) else {
        ui.text("No appearance asset is linked to this material.");
        return;
    };
    preview_options.draw(ui, &preview_asset(asset, draft));
    let remaining = (body_height - 122.).max(64.);
    ui.child_window("##material-appearance-properties")
        .size([0., remaining])
        .build(|| {
            draw_generic_sections(ui, draft, color_dialog, texture_open);
        });
}
