// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Image Open file chooser, malformed-file warning, and Resolve Link dialogs.
use super::image_state::{
    GuiSketchImageAction, GuiSketchImageChooserState, GuiSketchImageFilter,
    GuiSketchImageResolveLink,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Key, Ui};

pub(crate) fn ribbon_insert_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    icons.command_button(
        ui,
        "Image",
        GuiShellAction::SketchImage(GuiSketchImageAction::Start),
        state,
        size,
        actions,
    );
    let (position, size) = icons.appearance.cell(1);
    icons.cursor(ui, origin, position);
    let _disabled = ui.begin_disabled(true);
    ui.button_with_size("Points", size);
}

pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if let Some(chooser) = state.sketch_image.chooser.as_ref() {
        draw_chooser(ui, chooser, actions);
    }
    if let Some(message) = state.sketch_image.warning_modal.as_ref() {
        draw_warning(ui, message, actions);
    }
    if let Some(resolve) = state.sketch_image.resolve_link.as_ref() {
        draw_resolve_link(ui, resolve, actions);
    }
}

fn draw_chooser(ui: &Ui, chooser: &GuiSketchImageChooserState, actions: &mut Vec<GuiShellAction>) {
    let mut open = true;
    ui.window("Open")
        .opened(&mut open)
        .size([520.0, 380.0], Condition::FirstUseEver)
        .collapsible(false)
        .build(|| {
            if ui.is_key_pressed(Key::Escape) {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::EscapeChooser,
                ));
            }
            ui.text(format!("Look in: {}", chooser.directory));
            ui.separator();
            ui.child_window("image-chooser-list")
                .size([0.0, 190.0])
                .border(true)
                .build(|| {
                    for entry in &chooser.entries {
                        if !entry.is_dir && !chooser.filter.matches_extension(&entry.name) {
                            continue;
                        }
                        let selected = chooser.filename == entry.name;
                        if ui.selectable_config(&entry.name).selected(selected).build() {
                            if entry.is_dir {
                                actions.push(GuiShellAction::SketchImage(
                                    GuiSketchImageAction::NavigateDirectory(entry.path.clone()),
                                ));
                            } else {
                                actions.push(GuiShellAction::SketchImage(
                                    GuiSketchImageAction::SelectFile(entry.name.clone()),
                                ));
                            }
                        }
                    }
                });
            if let Some([w, h]) = chooser.preview_dimensions {
                ui.text(format!("Preview: {w} x {h} px"));
            }
            let mut filename = chooser.filename.clone();
            if ui.input_text("File name:", &mut filename).build() {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::SelectFile(filename),
                ));
            }
            if ui.button(chooser.filter.label()) {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::SetFilterListOpen(!chooser.filter_list_open),
                ));
            }
            if chooser.filter_list_open {
                ui.child_window("image-filter-list")
                    .size([0.0, 110.0])
                    .border(true)
                    .build(|| {
                        for &filter in GuiSketchImageFilter::ALL {
                            if ui
                                .selectable_config(filter.label())
                                .selected(chooser.filter == filter)
                                .build()
                            {
                                actions.push(GuiShellAction::SketchImage(
                                    GuiSketchImageAction::SetFilter(filter),
                                ));
                            }
                        }
                    });
            }
            let mut link = chooser.link;
            if ui.checkbox("Link", &mut link) {
                actions.push(GuiShellAction::SketchImage(GuiSketchImageAction::SetLink(
                    link,
                )));
            }
            ui.separator();
            let can_open = !chooser.filename.trim().is_empty();
            let _disabled = ui.begin_disabled(!can_open);
            if ui.button("Open") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ConfirmChooser,
                ));
            }
            drop(_disabled);
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::CancelChooser,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchImage(
            GuiSketchImageAction::CancelChooser,
        ));
    }
}

fn draw_warning(ui: &Ui, message: &str, actions: &mut Vec<GuiShellAction>) {
    ui.window("Insert Image")
        .size([380.0, 140.0], Condition::FirstUseEver)
        .collapsible(false)
        .build(|| {
            ui.text_wrapped(message);
            ui.separator();
            if ui.button("OK") || ui.is_key_pressed(Key::Enter) || ui.is_key_pressed(Key::Escape) {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::AcknowledgeWarning,
                ));
            }
        });
}

fn draw_resolve_link(
    ui: &Ui,
    resolve: &GuiSketchImageResolveLink,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.window("Resolve Link")
        .size([480.0, 190.0], Condition::FirstUseEver)
        .collapsible(false)
        .build(|| {
            ui.text_wrapped(format!("Missing linked file: {}", resolve.missing_file));
            ui.text_wrapped(format!("Referenced by: {}", resolve.document_path));
            ui.separator();
            if ui.button("Skip") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ResolveLinkSkip,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ResolveLinkCancel,
                ));
            }
        });
}
