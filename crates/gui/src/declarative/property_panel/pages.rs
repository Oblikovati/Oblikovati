// SPDX-License-Identifier: GPL-2.0-only
//! A panel with pages shows one section behind each tab (#4429).

use super::{
    CustomViewDrawer, PropertyPanelEvent,
    controls::{draw_controls, draw_section},
    inputs::{FieldStates, PanelHints},
};
use crate::accessible_controls::AccessibleControls as _;
use imgui::Ui;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

pub(super) fn draw_sections(
    ui: &Ui,
    spec: &mut PropertyPanelSpec,
    selector: &mut Option<String>,
    (mut drawer, hints): (Option<CustomViewDrawer<'_>>, PanelHints<'_>),
    events: &mut Vec<PropertyPanelEvent>,
) {
    // Without its sections the panel has no missing input, thus the check comes first.
    let can_ok = spec.actions.can_ok && spec.is_valid();
    let mut sections = std::mem::take(&mut spec.sections);
    let fields = FieldStates::of(spec).with(hints, can_ok);
    if spec.has_pages {
        draw_pages(ui, &mut sections, &fields, selector, &mut drawer, events);
    } else {
        for section in &mut sections {
            draw_section(ui, section, &fields, selector, &mut drawer, events);
        }
    }
    spec.sections = sections;
}

pub(super) fn draw_pages(
    ui: &Ui,
    sections: &mut [PanelSection],
    fields: &FieldStates<'_>,
    active_selector: &mut Option<String>,
    custom_drawer: &mut Option<CustomViewDrawer<'_>>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let Some(_tabs) = ui.tab_bar("##panel-pages") else {
        return;
    };
    for section in sections {
        let page = ui.page_tab(format!("{}##page-{}", section.title, section.id));
        if page.is_some() {
            draw_controls(ui, section, fields, active_selector, custom_drawer, events);
        }
    }
}

type PanelChrome<'a> = (
    &'a mut Option<bool>,
    &'a mut super::preset_row::PresetControls,
    &'a mut [bool; 2],
    &'a mut bool,
);

pub(super) fn draw_panel_chrome(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    chrome: PanelChrome<'_>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let (preview, presets, toolbar_options, disable_single_enter) = chrome;
    if !spec.has_pages {
        draw_properties_tab_strip(ui, &spec.title);
    }
    if spec.command_id.ends_with(".EquationCurve") {
        draw_mini_toolbar_options(ui, toolbar_options);
    }
    if let Some(shown) = preview {
        super::controls::draw_preview_switch(ui, shown);
        presets.draw_advanced_menu(ui, disable_single_enter, events);
        presets.draw(ui, spec.title.trim_start_matches("Edit "), events);
    }
}

fn draw_mini_toolbar_options(ui: &Ui, options: &mut [bool; 2]) {
    ui.same_line();
    if ui.small_sign_button("Options##mini-toolbar-options-btn", "Options") {
        ui.open_popup("##mini-toolbar-options");
    }
    let Some(_popup) = ui.popup_menu("##mini-toolbar-options") else {
        return;
    };
    if ui
        .menu_row_config("Pin Mini-toolbar Position")
        .selected(options[0])
        .build()
    {
        options[0] = !options[0];
    }
    if ui.menu_row_config("Auto Fade").selected(options[1]).build() {
        options[1] = !options[1];
    }
}

fn draw_properties_tab_strip(ui: &Ui, title: &str) {
    if let Some(_tabs) = ui.tab_bar("##properties-tab-strip") {
        let _tab = ui.page_tab("Properties##properties-tab");
    }
    ui.plain_text(title);
}

/// A table needs more room, and the user can give its window a size of its own.
pub(super) fn window_for(spec: &PropertyPanelSpec) -> (&'static str, [f32; 2]) {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let has_table = controls.any(|control| matches!(control, PanelControlSpec::Table { .. }));
    match has_table && !spec.has_small_tables {
        true => ("table-property-panel", [720., 560.]),
        false => window_of_command(spec),
    }
}

fn window_of_command(spec: &PropertyPanelSpec) -> (&'static str, [f32; 2]) {
    match spec.command_id.as_str() {
        "Surface.SubdivCheckModel" => {
            use crate::declarative::subdiv_check_window as check;
            (check::WINDOW, check::SIZE)
        }
        "Sketch3D.HelicalCurve" => ("page-property-panel", [310., 420.]),
        _ if spec.has_pages => ("page-property-panel", [620., 420.]),
        // The equations, their warning, and the place of the curve must be visible together.
        "Sketch.EquationCurve" => ("equation-property-panel", [310., 640.]),
        // All options of the pattern tools must be visible without a scroll.
        "Sketch.CircularPattern" => ("pattern-property-panel", [310., 640.]),
        "Sketch.RectangularPattern" => ("grid-property-panel", [310., 690.]),
        _ => ("generic-property-panel", [310., 420.]),
    }
}

pub(super) fn first_selector_id(spec: &PropertyPanelSpec) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|ctrl| match ctrl {
            PanelControlSpec::Selector { id, .. } => Some(id.clone()),
            _ => None,
        })
}

pub(super) fn spec_has_selector(spec: &PropertyPanelSpec, target: &str) -> bool {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|ctrl| matches!(ctrl, PanelControlSpec::Selector { id, .. } if id == target))
}
