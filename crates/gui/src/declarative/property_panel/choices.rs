// SPDX-License-Identifier: GPL-2.0-only
//! The choice fields of a property panel: a list, a row of radio buttons, or a row of icons that
//! the user can change into a list with "Selector Style" (#4424, #4425).

use super::{
    PropertyPanelEvent,
    icons::{draw_icon, icon},
};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use std::collections::BTreeSet;

/// Draw a choice field; false when `control` is a different control.
pub(super) fn draw_choice(
    ui: &Ui,
    control: &mut PanelControlSpec,
    lists: &BTreeSet<String>,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let Some((id, selected, picked)) = draw_choice_control(ui, control, lists, events) else {
        return false;
    };
    if let Some(option) = picked {
        selected.clone_from(&option);
        events.push(PropertyPanelEvent::changed(id, PanelValue::Choice(option)));
    }
    true
}

fn draw_choice_control<'a>(
    ui: &Ui,
    control: &'a mut PanelControlSpec,
    lists: &BTreeSet<String>,
    events: &mut Vec<PropertyPanelEvent>,
) -> Option<(&'a str, &'a mut String, Option<String>)> {
    let PanelControlSpec::EnumChoice {
        id,
        label,
        options,
        selected,
        radio,
    } = control
    else {
        return None;
    };
    let picked = draw_enum_choice(ui, (id, label, options, selected, *radio), lists, events);
    Some((id, selected, picked))
}

fn draw_enum_choice(
    ui: &Ui,
    (id, label, options, selected, radio): (&str, &str, &[String], &str, bool),
    lists: &BTreeSet<String>,
    events: &mut Vec<PropertyPanelEvent>,
) -> Option<String> {
    let is_list = (radio && options.iter().all(|o| icon(o).is_some())).then(|| lists.contains(id));
    let field = ChoiceField {
        id,
        label,
        options,
        selected,
        is_list,
    };
    field.draw(ui, radio && is_list != Some(true), events)
}

/// What a choice field shows.
struct ChoiceField<'a> {
    id: &'a str,
    label: &'a str,
    options: &'a [String],
    selected: &'a str,
    /// The "Selector Style": true for a list. `None` is a field without icons.
    is_list: Option<bool>,
}

impl ChoiceField<'_> {
    fn draw(
        &self,
        ui: &Ui,
        shows_row: bool,
        events: &mut Vec<PropertyPanelEvent>,
    ) -> Option<String> {
        if shows_row {
            self.draw_row(ui, events)
        } else {
            self.draw_list(ui, events)
        }
    }

    fn draw_row(&self, ui: &Ui, events: &mut Vec<PropertyPanelEvent>) -> Option<String> {
        ui.plain_text(self.label);
        let role = crate::GuiAccessibleRole::StaticText;
        crate::declarative::accessible_values::record_last_value(
            ui,
            role,
            self.label,
            self.selected,
            true,
        );
        self.draw_style_menu(ui, events);
        self.draw_row_options(ui)
    }

    fn draw_row_options(&self, ui: &Ui) -> Option<String> {
        let mut picked = None;
        for (at, option) in self.options.iter().enumerate() {
            if at > 0 {
                continue_line(ui, option);
            }
            if draw_option(ui, &format!("{}-{at}", self.id), option, self.selected) {
                picked = Some(option.clone());
            }
        }
        picked
    }

    fn draw_list(&self, ui: &Ui, events: &mut Vec<PropertyPanelEvent>) -> Option<String> {
        let Self {
            id,
            label,
            options,
            selected,
            ..
        } = *self;
        ui.set_next_item_width(160.);
        let mut current = options.iter().position(|o| o == selected).unwrap_or(0);
        let shown = options.get(current).map_or("", String::as_str);
        let list = ui.drop_list(format!("{label}##cmb-{id}"), shown);
        // Each option is an accessible row, thus the list must show all of them.
        let list = list.flags(imgui::ComboBoxFlags::HEIGHT_LARGEST);
        let changed = list.choose(&mut current, options);
        self.draw_style_menu(ui, events);
        options.get(current).filter(|_| changed).cloned()
    }

    /// The menu that changes a row of icons into a list, or back.
    fn draw_style_menu(&self, ui: &Ui, events: &mut Vec<PropertyPanelEvent>) {
        let Some(is_list) = self.is_list else {
            return;
        };
        ui.same_line();
        let popup = format!("##style-popup-{}", self.id);
        if ui.small_sign_button(
            format!("...##style-{}", self.id),
            &format!("{} menu", self.label),
        ) {
            ui.open_popup(&popup);
        }
        if let Some(_popup) = ui.popup_menu(&popup) {
            draw_style_menu_items(ui, self.id, is_list, events);
        }
    }
}

fn draw_style_menu_items(ui: &Ui, id: &str, is_list: bool, events: &mut Vec<PropertyPanelEvent>) {
    ui.muted_text("Selector Style");
    for (name, wants_list) in [("Icons", false), ("Dropdown", true)] {
        if ui
            .menu_row_config(name)
            .selected(is_list == wants_list)
            .build()
        {
            events.push(PropertyPanelEvent::SelectorStyle {
                field_id: id.to_owned(),
                is_list: wants_list,
            });
        }
    }
}

/// Stay on this line while the next option fits in the panel.
fn continue_line(ui: &Ui, option: &str) {
    ui.same_line();
    let gap = ui.clone_style().item_inner_spacing[0];
    let marks = 1 + usize::from(icon(option).is_some());
    let marks = marks as f32 * (ui.frame_height() + gap);
    if ui.content_region_avail()[0] < marks + ui.calc_text_size(option)[0] {
        ui.new_line();
    }
}

fn draw_option(ui: &Ui, id: &str, option: &str, selected: &str) -> bool {
    if let Some(boxes) = icon(option) {
        draw_icon(ui, boxes);
    }
    let is_selected = selected == option;
    let clicked = ui.radio_row(format!("{option}##rad-{id}"), is_selected);
    let checked = Some(is_selected || clicked);
    let role = crate::GuiAccessibleRole::RadioButton;
    crate::accessibility::record_last_item_checked(ui, role, option, true, checked);
    clicked
}

/// Take the style changes out of `events`: the panel owns them, and the host has no use for them.
pub(super) fn take_styles(events: &mut Vec<PropertyPanelEvent>, lists: &mut BTreeSet<String>) {
    events.retain(|event| {
        let PropertyPanelEvent::SelectorStyle { field_id, is_list } = event else {
            return true;
        };
        match is_list {
            true => lists.insert(field_id.clone()),
            false => lists.remove(field_id),
        };
        false
    });
}
