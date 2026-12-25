// SPDX-License-Identifier: GPL-2.0-only
//! The File Names stage: one row for the assembly and one for each new component file, and the
//! rules that make the names.

use super::{GuiCopyDraft, GuiCopyFile, GuiCopyWindow, GuiNameToken};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{button, input};
use imgui::{TableFlags, Ui};

const HEADS: [&str; 5] = [
    "Source Name",
    "Output Name",
    "Display Name",
    "Location",
    "Status",
];
const TOKENS: &str = "##copy-name-tokens";
const WARNING: [f32; 4] = [1., 0.7, 0.1, 1.];
const TABLE_HEIGHT: f32 = 150.;

pub(super) fn draw(ui: &Ui, window: &GuiCopyWindow, draft: &mut GuiCopyDraft) {
    ui.plain_text("File Names");
    table(ui, &window.files);
    ui.check_row("Create New Assembly", &mut draft.new_assembly);
    let _ = input(ui, "File Name", &mut draft.file_rule, true);
    if button(ui, "Tokens", true) {
        ui.open_popup(TOKENS);
    }
    warning(ui, &draft.file_rule);
    tokens(ui, window, draft);
    let _ = input(ui, "Display Name", &mut draft.display_rule, true);
    let can_increment = window.can_increment || draft.increment;
    let disabled = ui.begin_disabled(!can_increment);
    ui.check_row("Increment", &mut draft.increment);
    drop(disabled);
    warning(ui, &draft.display_rule);
}

fn warning(ui: &Ui, rule: &str) {
    if rule.trim().is_empty() {
        ui.same_line();
        let _color = ui.push_style_color(imgui::StyleColor::Text, WARNING);
        ui.plain_text("!");
    }
}

fn table(ui: &Ui, files: &[GuiCopyFile]) {
    let flags = TableFlags::BORDERS
        | TableFlags::ROW_BG
        | TableFlags::RESIZABLE
        | TableFlags::NO_SAVED_SETTINGS
        | TableFlags::SCROLL_Y;
    let size = [0., TABLE_HEIGHT];
    let table = crate::widget_abi::begin_table_with_sizing(
        ui,
        "##copy-files",
        HEADS.len(),
        flags,
        size,
        0.,
    );
    let Some(_table) = table else {
        return;
    };
    ui.table_next_row_with_flags(imgui::TableRowFlags::HEADERS);
    for head in HEADS {
        ui.table_next_column();
        ui.plain_text(head);
    }
    for file in files {
        ui.table_next_row();
        for text in [
            &file.source,
            &file.output,
            &file.display,
            &file.location,
            &file.status,
        ] {
            ui.table_next_column();
            ui.plain_text(text);
        }
    }
}

fn tokens(ui: &Ui, window: &GuiCopyWindow, draft: &mut GuiCopyDraft) {
    let Some(_menu) = ui.popup_menu(TOKENS) else {
        return;
    };
    for token in GuiNameToken::FILE {
        if ui.menu_row(token.label()) {
            draft.file_rule.push_str(&format!("<{}>", token.label()));
        }
    }
    ui.separator();
    if ui.menu_row("Reset") {
        draft.file_rule = window.kind.file_rule().into();
    }
}
