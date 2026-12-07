// SPDX-License-Identifier: GPL-2.0-only
//! View > Visibility panel and Inspect > Analysis panel controls.
use crate::application::view_visibility::{GuiCogPromptMode, GuiViewVisibilityAction};
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_command_layout::RibbonAppearance;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;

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
    owners.workspace.pending_layout |= crate::application::section_view::SectionViewUi::ribbon_menu(
        ui, icons, state, size5, actions,
    );

    let (pos6, size6) = visibility_cell(icons, 6);
    icons.cursor(ui, origin, pos6);
    draw_sketch_visibility(ui, state, icons, size6, actions);
}

const DIAGNOSTIC_SHADER_POPUP: &str = "##inspect-diagnostic-shader-popup";

/// Draw the unified Inspect > Analysis Diagnostic Shading selector, presets, and parameters (G2/G3).
pub(super) fn draw_inspect_analysis_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let icons = owners.icons;
    let disabled_flag = state.document.is_none() || state.transaction_open;
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    let active_mode = state.advanced_surfacing.active_diagnostic_shader;
    let shader_label = active_mode.map_or("Shading", crate::GuiDiagnosticShaderMode::label);
    let button_label = format!("{shader_label}##inspect-diagnostic-shading");
    let glyph = if active_mode == Some(crate::GuiDiagnosticShaderMode::Zebra) {
        IconGlyph::Zebra
    } else {
        IconGlyph::SurfaceAnalysis
    };
    let lit = active_mode.is_some().then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let disabled = ui.begin_disabled(disabled_flag);
    let clicked = icons.button(ui, &button_label, glyph, size0);
    #[cfg(test)]
    test_probe::record_button_rect(ui.item_rect_min(), ui.item_rect_max());
    if clicked {
        ui.open_popup(DIAGNOSTIC_SHADER_POPUP);
        crate::widget_abi::next_window_position(ui, [ui.item_rect_min()[0], ui.item_rect_max()[1]]);
        owners.workspace.pending_layout = true;
    }
    drop(disabled);
    drop(lit);

    draw_inspect_diagnostic_toggles(ui, origin, state, icons, actions);
    owners.workspace.pending_layout |= draw_diagnostic_shader_popup(ui, state, owners, actions);
}

fn draw_inspect_diagnostic_toggles(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::{GuiAdvancedSurfacingAction as A, GuiDiagnosticShaderMode as M};
    let active_mode = state.advanced_surfacing.active_diagnostic_shader;
    let lit_color = ui.style_color(imgui::StyleColor::ButtonActive);
    let shader_toggle = |mode: M| {
        let is_on = active_mode == Some(mode);
        let next = if is_on { None } else { Some(mode) };
        (
            is_on,
            GuiShellAction::AdvancedSurfacing(A::SetDiagnosticShader(next)),
        )
    };
    let entries = [
        ("Zebra", shader_toggle(M::Zebra)),
        ("Isophotes", shader_toggle(M::Isophote)),
        ("Gaussian Curvature", shader_toggle(M::GaussianCurvature)),
        ("Mean Curvature", shader_toggle(M::MeanCurvature)),
        ("Draft Angle", shader_toggle(M::DraftAngle)),
        (
            "Curvature Comb",
            (
                state.advanced_surfacing.show_curvature_comb,
                GuiShellAction::AdvancedSurfacing(A::ToggleCurvatureComb),
            ),
        ),
    ];
    for (idx, (label, (is_on, action))) in entries.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(idx + 1);
        icons.cursor(ui, origin, position);
        let _lit = is_on.then(|| ui.push_style_color(imgui::StyleColor::Button, lit_color));
        icons.command_button(ui, label, action, state, size, actions);
    }
}

fn draw_diagnostic_shader_popup(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(_popup) = ui.begin_popup(DIAGNOSTIC_SHADER_POPUP) else {
        #[cfg(test)]
        test_probe::record_popup_open(false);
        return false;
    };
    #[cfg(test)]
    test_probe::record_popup_open(true);
    let active_mode = state.advanced_surfacing.active_diagnostic_shader;
    if ui
        .menu_item_config("Off (Clear Shader)")
        .selected(active_mode.is_none())
        .build()
    {
        actions.push(GuiShellAction::AdvancedSurfacing(
            crate::GuiAdvancedSurfacingAction::SetDiagnosticShader(None),
        ));
    }
    ui.separator();
    for mode in crate::GuiDiagnosticShaderMode::ALL {
        if ui
            .menu_item_config(mode.label())
            .selected(active_mode == Some(mode))
            .build()
        {
            actions.push(GuiShellAction::AdvancedSurfacing(
                crate::GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(mode)),
            ));
        }
    }
    ui.separator();
    if let Some(_presets) = ui.begin_menu("Presets") {
        for preset in crate::GuiDiagnosticShaderPreset::ALL {
            if ui.menu_item(preset.label()) {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    crate::GuiAdvancedSurfacingAction::ApplyDiagnosticShaderPreset(preset),
                ));
            }
        }
    }
    if let Some(_params_menu) = ui.begin_menu("Parameters") {
        draw_diagnostic_shader_params_controls(
            ui,
            state.advanced_surfacing.diagnostic_shader_params,
            actions,
        );
    }
    ui.separator();
    if ui.menu_item("Zebra Analysis...") {
        owners.workspace.view_visibility.open_zebra_dialog();
    }
    true
}

fn draw_diagnostic_shader_params_controls(
    ui: &Ui,
    current: crate::DiagnosticShaderParams,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut next = current;
    let mut changed = false;
    let mut repeats = next.zebra_repeats as f32;
    if ui.slider("Zebra Repeats", 0.25, 8.0, &mut repeats) {
        next.zebra_repeats = f64::from(repeats);
        changed = true;
    }
    if ui.checkbox("Horizontal Zebra", &mut next.zebra_horizontal) {
        changed = true;
    }
    let mut thickness = next.zebra_thickness as f32;
    if ui.slider("Zebra Thickness", 0.1, 0.9, &mut thickness) {
        next.zebra_thickness = f64::from(thickness);
        changed = true;
    }
    let mut isophotes = next.isophote_count as i32;
    if ui.slider("Isophote Count", 1, 32, &mut isophotes) {
        next.isophote_count = isophotes.max(1) as usize;
        changed = true;
    }
    let mut draft_pos = next.draft_pos_deg as f32;
    if ui.slider("Draft +Deg", 0.0, 30.0, &mut draft_pos) {
        next.draft_pos_deg = f64::from(draft_pos);
        changed = true;
    }
    let mut draft_neg = next.draft_neg_deg as f32;
    if ui.slider("Draft -Deg", -30.0, 0.0, &mut draft_neg) {
        next.draft_neg_deg = f64::from(draft_neg);
        changed = true;
    }
    let mut curv_scale = next.curvature_scale as f32;
    if ui.slider("Curvature Scale", 0.1, 10.0, &mut curv_scale) {
        next.curvature_scale = f64::from(curv_scale);
        changed = true;
    }
    if ui.checkbox("Quantize Curvature Bands", &mut next.use_bands) {
        changed = true;
    }
    if changed {
        actions.push(GuiShellAction::AdvancedSurfacing(
            crate::GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(next.sanitized()),
        ));
    }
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

pub(super) fn appearance_controls(
    ui: &Ui,
    state: &GuiCommandState,
    editor: &mut crate::theme_editor::GuiThemeEditor,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if let Some(theme) = &state.theme {
        theme.controls(ui, actions);
    }
    if let Some(palette) = &state.color_scheme {
        palette.controls(ui, actions);
    }
    state.theme.is_some() && crate::theme_editor::launcher(ui, editor, icons)
}

#[cfg(test)]
pub(crate) mod test_probe {
    use std::cell::Cell;
    thread_local! {
        static BUTTON_CENTER: Cell<Option<[f32; 2]>> = const { Cell::new(None) };
        static POPUP_OPEN: Cell<bool> = const { Cell::new(false) };
    }
    pub(super) fn record_button_rect(min: [f32; 2], max: [f32; 2]) {
        BUTTON_CENTER.set(Some([(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5]));
    }
    pub(super) fn record_popup_open(open: bool) {
        POPUP_OPEN.set(open);
    }
    pub(crate) fn reset() {
        BUTTON_CENTER.set(None);
        POPUP_OPEN.set(false);
    }
    pub(crate) fn button_center() -> Option<[f32; 2]> {
        BUTTON_CENTER.get()
    }
    pub(crate) fn popup_open() -> bool {
        POPUP_OPEN.get()
    }
}
