// SPDX-License-Identifier: GPL-2.0-only
//! A panel with pages shows one section behind each tab (#4429).

use super::{CustomViewDrawer, PropertyPanelEvent, controls::draw_controls, inputs::FieldStates};
use crate::accessible_controls::AccessibleControls as _;
use imgui::Ui;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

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

pub(super) fn draw_panel_chrome(
    ui: &Ui,
    spec: &PropertyPanelSpec,
    preview: &mut Option<bool>,
    presets: &mut super::preset_row::PresetControls,
    events: &mut Vec<PropertyPanelEvent>,
) {
    if !spec.has_pages {
        draw_properties_tab_strip(ui, &spec.title);
    }
    let Some(shown) = preview else {
        return;
    };
    super::controls::draw_preview_switch(ui, shown);
    presets.draw_advanced_menu(ui, events);
    let command = spec.title.trim_start_matches("Edit ").to_owned();
    presets.draw(ui, &command, events);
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
        false if spec.has_pages => ("page-property-panel", [620., 420.]),
        false => ("generic-property-panel", [310., 420.]),
    }
}
