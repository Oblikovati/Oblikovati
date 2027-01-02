// SPDX-License-Identifier: GPL-2.0-only
//! Edit the ordered overflow commands in a marking-menu draft.
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_api::wire::MarkingMenuView;

pub(super) fn editor(ui: &Ui, menu: &mut MarkingMenuView, available: &[(&str, &str)]) {
    ui.plain_text("Overflow commands");
    add_overflow_combo(ui, menu, available);
    let Some(commands) = &mut menu.overflow else {
        return;
    };
    if draw_overflow_list(ui, commands, available) {
        menu.overflow = None;
    }
}

fn add_overflow_combo(ui: &Ui, menu: &mut MarkingMenuView, available: &[(&str, &str)]) {
    ui.set_next_item_width(190.);
    let Some(_combo) = ui
        .drop_list("##add-marking-overflow", "Add command")
        .name("Add command")
        .open()
    else {
        return;
    };
    for &(id, name) in available {
        if ui.choice_row(name) {
            menu.overflow.get_or_insert_default().push(id.into());
        }
    }
}

fn draw_overflow_list(ui: &Ui, commands: &mut Vec<String>, available: &[(&str, &str)]) -> bool {
    let rows_height = commands.len() as f32 * ui.frame_height_with_spacing();
    let padding = 2. * ui.clone_style().window_padding[1];
    let mut removed_last = false;
    ui.child_window("##marking-overflow-list")
        .size([255., (rows_height + padding).min(100.)])
        .border(true)
        .build(|| {
            if let Some(index) =
                (0..commands.len()).find(|&i| overflow_row(ui, i, &mut commands[i], available))
            {
                commands.remove(index);
                removed_last = commands.is_empty();
            }
        });
    removed_last
}
fn overflow_row(ui: &Ui, index: usize, command: &mut String, available: &[(&str, &str)]) -> bool {
    let preview = super::marking_menu::command_label(command, available);
    ui.set_next_item_width(160.);
    if let Some(_combo) = ui
        .drop_list(format!("##marking-overflow-{index}"), preview)
        .open()
    {
        for &(id, name) in available {
            if ui.choice_row(name) {
                *command = id.into();
            }
        }
    }
    ui.same_line();
    ui.push_button(format!("Remove##marking-overflow-{index}"))
}
