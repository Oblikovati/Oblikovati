// SPDX-License-Identifier: GPL-2.0-only
//! The title below the commands of a ribbon panel.
use crate::ribbon_panels::RibbonPanel;
use imgui::Ui;

/// The capitals of the title are only a style, and "Sketch" is also the name of a tab (#4404).
pub(crate) fn panel_name(panel: RibbonPanel) -> String {
    format!("{} panel", panel.label())
}

pub(crate) fn place_group_caption(
    ui: &Ui,
    panel: RibbonPanel,
    width: f32,
    expandable: bool,
    shown: bool,
) -> f32 {
    let _font = crate::ui_scale::group_caption_font(ui);
    let caption = panel.label().to_uppercase();
    let advance = ui.calc_text_size(&caption)[0] + if expandable { 16. } else { 0. };
    let width = width.max(advance + 16.);
    let [x, y] = ui.cursor_pos();
    crate::widget_abi::cursor_position(ui, [x + (width - advance) * 0.5, y]);
    if shown {
        // The raw text, because the accessible form would tell the capitals too.
        Ui::text_colored(ui, ui.style_color(imgui::StyleColor::TextDisabled), caption);
        let role = crate::GuiAccessibleRole::StaticText;
        crate::accessibility::record_last_item(ui, role, &panel_name(panel), true);
    }
    width
}
pub(crate) fn retain_caption_width(
    ui: &Ui,
    origin: [f32; 2],
    content_width: f32,
    caption_width: f32,
) {
    if caption_width > content_width {
        crate::widget_abi::cursor_position(ui, origin);
        crate::widget_abi::dummy(ui, [caption_width, 0.]);
    }
}
