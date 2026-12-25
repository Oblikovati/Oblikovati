// SPDX-License-Identifier: GPL-2.0-only
//! The choice fields of a property panel: a list, a row of radio buttons, or a row of icons that
//! the user can change into a list with "Selector Style" (#4424, #4425).

use super::PropertyPanelEvent;
use crate::accessible_controls::AccessibleControls;
use imgui::{StyleColor, Ui};
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use std::collections::BTreeSet;

/// A box of an icon in shares of its side: left, top, right, bottom, and if it is filled.
type IconBox = ([f32; 4], bool);

/// The sketch plane is the line in the middle of a direction icon; material is filled.
const PLANE: IconBox = ([0.05, 0.47, 0.95, 0.53], true);

/// The icon of an option. An option without one makes the complete row a row of texts.
fn icon(option: &str) -> Option<[IconBox; 2]> {
    let body = |place: [f32; 4]| (place, true);
    let outline = |place: [f32; 4]| (place, false);
    let (first, second) = ([0.05, 0.05, 0.65, 0.65], [0.35, 0.35, 0.95, 0.95]);
    Some(match option {
        "Join" => [body(first), body(second)],
        "Cut" => [body(first), outline(second)],
        "Intersect" => [outline(first), body([0.35, 0.35, 0.65, 0.65])],
        "New Solid" => [
            body([0.05, 0.05, 0.45, 0.45]),
            body([0.55, 0.55, 0.95, 0.95]),
        ],
        "Default" => [PLANE, body([0.3, 0.05, 0.7, 0.5])],
        "Flipped" => [PLANE, body([0.3, 0.5, 0.7, 0.95])],
        "Symmetric" => [PLANE, body([0.3, 0.2, 0.7, 0.8])],
        "Asymmetric" => [PLANE, body([0.3, 0.05, 0.7, 0.7])],
        _ => return None,
    })
}

/// Draw a choice field; false when `control` is a different control.
pub(super) fn draw_choice(
    ui: &Ui,
    control: &mut PanelControlSpec,
    lists: &BTreeSet<String>,
    events: &mut Vec<PropertyPanelEvent>,
) -> bool {
    let PanelControlSpec::EnumChoice {
        id,
        label,
        options,
        selected,
        radio,
    } = control
    else {
        return false;
    };
    let has_icons = *radio && options.iter().all(|option| icon(option).is_some());
    let style = has_icons.then(|| lists.contains(id));
    let picked = match *radio && style != Some(true) {
        true => draw_row(ui, (id, label), options, selected, (style, events)),
        false => {
            let picked = draw_list(ui, (id, label), options, selected);
            draw_style_menu(ui, (id, label), style, events);
            picked
        }
    };
    if let Some(option) = picked {
        selected.clone_from(&option);
        events.push(PropertyPanelEvent::FieldChanged {
            field_id: id.clone(),
            value: PanelValue::Choice(option),
        });
    }
    true
}

fn draw_row(
    ui: &Ui,
    (id, label): (&str, &str),
    options: &[String],
    selected: &str,
    (style, events): (Option<bool>, &mut Vec<PropertyPanelEvent>),
) -> Option<String> {
    ui.plain_text(label);
    // The value of the row is on its label: a list has it, too.
    let role = crate::GuiAccessibleRole::StaticText;
    crate::accessibility::record_last_value(ui, role, label, selected, true);
    draw_style_menu(ui, (id, label), style, events);
    let mut picked = None;
    for (at, option) in options.iter().enumerate() {
        if at > 0 {
            continue_line(ui, option);
        }
        if draw_option(ui, &format!("{id}-{at}"), option, selected) {
            picked = Some(option.clone());
        }
    }
    picked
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

fn draw_icon(ui: &Ui, boxes: [IconBox; 2]) {
    let side = ui.frame_height();
    let [x, y] = ui.cursor_screen_pos();
    ui.dummy([side; 2]);
    ui.same_line_with_spacing(0., ui.clone_style().item_inner_spacing[0]);
    let ink = ui.style_color(StyleColor::Text);
    let list = ui.get_window_draw_list();
    for ([left, top, right, bottom], is_filled) in boxes {
        let corner = |across: f32, down: f32| [x + side * across, y + side * down];
        let shape = list.add_rect(corner(left, top), corner(right, bottom), ink);
        shape.filled(is_filled).build();
    }
}

fn draw_list(
    ui: &Ui,
    (id, label): (&str, &str),
    options: &[String],
    selected: &str,
) -> Option<String> {
    ui.set_next_item_width(160.);
    let mut current = options.iter().position(|o| o == selected).unwrap_or(0);
    let shown = options.get(current).map_or("", String::as_str);
    let list = ui.drop_list(format!("{label}##cmb-{id}"), shown);
    // Each option is an accessible row, thus the list must show all of them.
    let list = list.flags(imgui::ComboBoxFlags::HEIGHT_LARGEST);
    let changed = list.choose(&mut current, options);
    options.get(current).filter(|_| changed).cloned()
}

/// The menu that changes a row of icons into a list, or back. `style` is `None` for a field
/// without icons, and `true` for a list.
fn draw_style_menu(
    ui: &Ui,
    (id, label): (&str, &str),
    style: Option<bool>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let Some(is_list) = style else {
        return;
    };
    ui.same_line();
    let popup = format!("##style-popup-{id}");
    if ui.small_sign_button(format!("...##style-{id}"), &format!("{label} menu")) {
        ui.open_popup(&popup);
    }
    let Some(_popup) = ui.popup_menu(&popup) else {
        return;
    };
    ui.muted_text("Selector Style");
    for (name, wants_list) in [("Icons", false), ("Dropdown", true)] {
        let row = ui.menu_row_config(name).selected(is_list == wants_list);
        if row.build() {
            events.push(PropertyPanelEvent::SelectorStyle {
                field_id: id.to_owned(),
                is_list: wants_list,
            });
        }
    }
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
