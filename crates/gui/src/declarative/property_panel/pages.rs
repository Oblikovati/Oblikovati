// SPDX-License-Identifier: GPL-2.0-only
//! A panel with pages shows one section behind each tab (#4429).

use super::{
    CustomViewDrawer, PropertyPanelEvent, controls::draw_section_controls, inputs::FieldStates,
};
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
        let page = ui.tab_item(format!("{}##page-{}", section.title, section.id));
        let role = crate::GuiAccessibleRole::Tab;
        let is_front = Some(page.is_some());
        crate::accessibility::record_last_item_checked(ui, role, &section.title, true, is_front);
        if page.is_some() {
            draw_section_controls(ui, section, fields, active_selector, custom_drawer, events);
        }
    }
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
