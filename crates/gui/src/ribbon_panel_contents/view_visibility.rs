// SPDX-License-Identifier: GPL-2.0-only
//! View > Visibility panel and Inspect > Analysis panel controls.
use crate::application::view_visibility::{GuiCogPromptMode, GuiViewVisibilityAction};
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_command_layout::RibbonAppearance;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;

const SECTION_MENU: &str = "##section-view-menu";
const SECTION_CHOICES: [&str; 4] = [
    "End Section View",
    "Half Section View",
    "Quarter Section View",
    "Three Quarter Section View",
];

/// Draw the View > Visibility panel with all grouped visibility controls.
pub(super) fn draw_visibility_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let has_doc = state.document.is_some();
    let (pos0, size0) = visibility_cell(icons, 0);
    icons.cursor(ui, origin, pos0);
    let disabled = ui.begin_disabled(!has_doc);
    owners.workspace.pending_layout |= owners
        .workspace
        .object_visibility
        .ribbon(ui, icons, size0, actions);
    drop(disabled);

    let (pos1, size1) = visibility_cell(icons, 1);
    icons.cursor(ui, origin, pos1);
    draw_cog_button(ui, state, owners, size1, actions);

    let (pos2, size2) = visibility_cell(icons, 2);
    icons.cursor(ui, origin, pos2);
    draw_analysis_button(ui, state, icons, size2, actions);

    let (pos3, size3) = visibility_cell(icons, 3);
    icons.cursor(ui, origin, pos3);
    draw_mate_glyphs_button(ui, state, icons, size3, actions);

    let (pos4, size4) = visibility_cell(icons, 4);
    icons.cursor(ui, origin, pos4);
    draw_slice_graphics_button(ui, state, icons, size4, actions);

    let (pos5, size5) = visibility_cell(icons, 5);
    icons.cursor(ui, origin, pos5);
    draw_section_view_button(ui, state, icons, size5);

    let (pos6, size6) = visibility_cell(icons, 6);
    icons.cursor(ui, origin, pos6);
    draw_sketch_visibility(ui, state, icons, size6, actions);
}

/// Draw the Inspect > Analysis panel (Zebra Analysis command).
pub(super) fn draw_inspect_analysis_panel(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
) {
    let icons = owners.icons;
    let disabled = ui.begin_disabled(state.document.is_none() || state.transaction_open);
    if icons.button(
        ui,
        "Zebra",
        IconGlyph::Zebra,
        icons.appearance.single_cell(),
    ) {
        owners.workspace.view_visibility.open_zebra_dialog();
    }
    drop(disabled);
}

fn visibility_cell(icons: &GuiRibbonIcons, index: usize) -> ([f32; 2], [f32; 2]) {
    if icons.appearance != RibbonAppearance::Normal {
        return icons.appearance.cell(index);
    }
    let col = index / 2;
    let row = index % 2;
    let width = if col == 0 { 136. } else { 116. };
    let x = match col {
        0 => 0.,
        1 => 144.,
        2 => 268.,
        _ => 392.,
    };
    ([x, row as f32 * 34.], [width, 30.])
}

fn draw_cog_button(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let view = &state.view_visibility;
    let lit = view.cog_visible.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(state.document.is_none());
    let clicked = owners
        .icons
        .button(ui, "Center of Gravity", IconGlyph::CenterOfGravity, size);
    drop(disabled);
    drop(lit);
    if !clicked {
        return;
    }
    if !view.cog_visible
        && !view.cog_up_to_date
        && view.cog_prompt_mode == GuiCogPromptMode::AlwaysPrompt
    {
        owners
            .workspace
            .view_visibility
            .open_cog_prompt(view.cog_prompt_mode);
    } else {
        actions.push(GuiShellAction::ViewVisibility(
            GuiViewVisibilityAction::ToggleCenterOfGravity,
        ));
    }
}

fn draw_analysis_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let view = &state.view_visibility;
    let lit = view.analysis_visible.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(state.document.is_none() || !view.analysis_available);
    let clicked = icons.button(ui, "Analysis", IconGlyph::SurfaceAnalysis, size);
    drop(disabled);
    drop(lit);
    if clicked {
        actions.push(GuiShellAction::ViewVisibility(
            GuiViewVisibilityAction::ToggleAnalysis,
        ));
    }
}

fn draw_mate_glyphs_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let view = &state.view_visibility;
    let lit = view.mate_glyphs_visible.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(state.document.is_none());
    let clicked = icons.button(ui, "Mate Glyphs", IconGlyph::MateGlyph, size);
    drop(disabled);
    drop(lit);
    if clicked {
        actions.push(GuiShellAction::ViewVisibility(
            GuiViewVisibilityAction::ToggleMateGlyphs,
        ));
    }
}

fn draw_slice_graphics_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let in_sketch = state.authoring == GuiAuthoringContext::Sketch;
    let lit = (in_sketch && state.view_visibility.slice_graphics_active).then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(!in_sketch);
    let clicked = icons.button(ui, "Slice Graphics", IconGlyph::SliceGraphics, size);
    drop(disabled);
    drop(lit);
    if clicked {
        actions.push(GuiShellAction::ViewVisibility(
            GuiViewVisibilityAction::ToggleSliceGraphics,
        ));
    }
}

fn draw_section_view_button(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
) {
    let disabled = ui.begin_disabled(state.document.is_none());
    if icons.button(ui, "Section View", IconGlyph::SectionView, size) {
        ui.open_popup(SECTION_MENU);
        crate::widget_abi::next_window_position(ui, [ui.item_rect_min()[0], ui.item_rect_max()[1]]);
    }
    drop(disabled);
    let Some(_popup) = ui.begin_popup(SECTION_MENU) else {
        return;
    };
    for choice in SECTION_CHOICES {
        let _ = ui.menu_item(choice);
    }
}

fn draw_sketch_visibility(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let sketches = state
        .browser
        .as_ref()
        .map_or(&[][..], |browser| &browser.sketches);
    let hide = sketches.iter().any(|row| row.visible);
    let disabled = ui.begin_disabled(sketches.is_empty() || state.transaction_open);
    let label = if hide {
        "Hide Sketches"
    } else {
        "Show Sketches"
    };
    let pressed = icons.button(ui, label, IconGlyph::SketchVisibility, size);
    drop(disabled);
    let Some(document) = state.document.filter(|_| pressed) else {
        return;
    };
    actions.extend(
        sketches
            .iter()
            .map(|row| GuiShellAction::SetSketchVisibility {
                document,
                sketch: row.id,
                visible: !hide,
            }),
    );
}
