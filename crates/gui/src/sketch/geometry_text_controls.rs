// SPDX-License-Identifier: GPL-2.0-only
//! Layout, font, size, offset, stretch, and start-angle controls for Geometry Text.
use super::{
    GuiSketchGeometryTextAction, GuiSketchGeometryTextDraft,
    geometry_text_content::GeometryTextContentEditor,
    text_number::{TextNumberInput, TextNumberSpec},
};
use crate::declarative::view_models::sketch::{
    GuiGeometryTextDirection as GeometryTextDirection,
    GuiGeometryTextPosition as GeometryTextPosition,
};
use imgui::Ui;
use oblikovati_api::types::{TEXT_ALIGN_CENTER, TEXT_ALIGN_LEFT, TEXT_ALIGN_RIGHT};

const SIZE_PRESETS_MM: [&str; 6] = ["1.50", "2.50", "3.05", "4.00", "5.00", "6.10"];

pub(super) const SIZE_SPEC: TextNumberSpec = TextNumberSpec {
    label: "Size",
    title: "Geometry Text Size",
    message: "Enter a size greater than .01 mm.",
    accepts: |mm| mm.is_finite() && mm > 0.01,
};

pub(super) const STRETCH_SPEC: TextNumberSpec = TextNumberSpec {
    label: "Stretch",
    title: "Geometry Text Stretch",
    message: "The expression evaluates out of the expected range.",
    accepts: |pct| crate::declarative::view_models::sketch::sketch_text_width_factor(pct).is_some(),
};

pub(super) struct GeometryTextControlResult {
    pub(super) changed: bool,
    pub(super) immediate: Option<GuiSketchGeometryTextAction>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    ui: &Ui,
    draft: &mut GuiSketchGeometryTextDraft,
    families: &[String],
    font_filter: &mut String,
    size_input: &mut TextNumberInput,
    stretch_input: &mut TextNumberInput,
    content_editor: &mut GeometryTextContentEditor,
) -> GeometryTextControlResult {
    let mut changed = false;
    let mut immediate = None;

    if crate::widget_abi::toggle_button(ui, "Geometry", [0.0; 2], draft.path_pick_active) {
        immediate = Some(GuiSketchGeometryTextAction::SelectGeometry);
    }
    ui.same_line();
    if crate::widget_abi::toggle_button(
        ui,
        "Position 1",
        [0.0; 2],
        draft.position == GeometryTextPosition::First,
    ) {
        draft.position = GeometryTextPosition::First;
        changed = true;
    }
    ui.same_line();
    if crate::widget_abi::toggle_button(
        ui,
        "Position 2",
        [0.0; 2],
        draft.position == GeometryTextPosition::Second,
    ) {
        draft.position = GeometryTextPosition::Second;
        changed = true;
    }

    if crate::widget_abi::toggle_button(
        ui,
        "Direction 1",
        [0.0; 2],
        draft.direction == GeometryTextDirection::Forward,
    ) {
        draft.direction = GeometryTextDirection::Forward;
        changed = true;
    }
    ui.same_line();
    if crate::widget_abi::toggle_button(
        ui,
        "Direction 2",
        [0.0; 2],
        draft.direction == GeometryTextDirection::Reverse,
    ) {
        draft.direction = GeometryTextDirection::Reverse;
        changed = true;
    }

    {
        let _disabled = ui.begin_disabled(draft.fit_to_path);
        for (i, (align, label)) in [
            (TEXT_ALIGN_LEFT, "Left"),
            (TEXT_ALIGN_CENTER, "Center"),
            (TEXT_ALIGN_RIGHT, "Right"),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                ui.same_line();
            }
            if crate::widget_abi::toggle_button(ui, label, [0.0; 2], draft.h_align == align) {
                draft.h_align = align;
                changed = true;
            }
        }
    }
    ui.same_line();
    if ui.checkbox("Fit Text", &mut draft.fit_to_path) {
        changed = true;
    }

    {
        let _disabled = ui.begin_disabled(!draft.path_is_arc);
        ui.set_next_item_width(110.0);
        if ui
            .input_text("Start Angle", &mut draft.start_angle_degrees)
            .auto_select_all(true)
            .build()
        {
            changed = true;
        }
    }
    ui.same_line();
    ui.set_next_item_width(110.0);
    if ui
        .input_text("Offset", &mut draft.offset_mm)
        .auto_select_all(true)
        .build()
    {
        changed = true;
    }

    {
        let _disabled = ui.begin_disabled(draft.fit_to_path);
        if stretch_input.draw(ui, &mut draft.stretch_percent, &STRETCH_SPEC) {
            changed = true;
        }
    }
    ui.same_line();
    if ui.button("Edit Format") {
        immediate = Some(GuiSketchGeometryTextAction::OpenNestedFormat);
    }

    changed |= draw_font_row(ui, draft, families, font_filter, content_editor);
    changed |= draw_size_row(ui, draft, size_input, content_editor);

    GeometryTextControlResult { changed, immediate }
}

fn draw_font_row(
    ui: &Ui,
    draft: &mut GuiSketchGeometryTextDraft,
    families: &[String],
    filter: &mut String,
    content_editor: &mut GeometryTextContentEditor,
) -> bool {
    let displayed = content_editor.displayed_family(draft);
    ui.set_next_item_width(160.0);
    let Some(_combo) = ui.begin_combo("Font", &displayed) else {
        filter.clear();
        return false;
    };
    ui.input_text("Filter fonts", filter).build();
    let search = filter.to_lowercase();
    for name in families
        .iter()
        .filter(|name| name.to_lowercase().contains(&search))
    {
        if ui
            .selectable_config(name)
            .selected(name == &displayed)
            .build()
        {
            content_editor.apply_family(draft, name.clone());
            return true;
        }
    }
    false
}

fn draw_size_row(
    ui: &Ui,
    draft: &mut GuiSketchGeometryTextDraft,
    size_input: &mut TextNumberInput,
    content_editor: &mut GeometryTextContentEditor,
) -> bool {
    let mut shown = content_editor.displayed_height_mm(draft);
    let mut changed = false;
    if size_input.draw(ui, &mut shown, &SIZE_SPEC) {
        content_editor.apply_height_mm(draft, shown.clone());
        changed = true;
    }
    ui.same_line();
    ui.set_next_item_width(120.0);
    let Some(_combo) = ui.begin_combo("##geometry-text-size-list", "Choose size") else {
        return changed;
    };
    for preset in SIZE_PRESETS_MM {
        let selected = shown.trim().parse::<f64>().ok() == preset.parse::<f64>().ok();
        if ui
            .selectable_config(format!("{preset} mm"))
            .selected(selected)
            .build()
        {
            size_input.choose_preset(&mut shown, preset);
            content_editor.apply_height_mm(draft, shown);
            return true;
        }
    }
    changed
}
