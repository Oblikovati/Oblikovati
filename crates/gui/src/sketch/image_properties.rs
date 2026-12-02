// SPDX-License-Identifier: GPL-2.0-only
//! Image Properties and Set Chroma Key Color dialogs for placed 2D sketch images.
use super::image_state::{
    GuiSketchImageAction, GuiSketchImageChromaDialog, GuiSketchImageOrientationAction,
    GuiSketchImagePropertiesState,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Key, Ui};

const BASIC_COLORS: &[(&str, [u8; 3])] = &[
    ("Basic Red", [255, 0, 0]),
    ("Basic Green", [0, 255, 0]),
    ("Basic Blue", [0, 0, 255]),
    ("Basic Yellow", [255, 255, 0]),
    ("Basic Cyan", [0, 255, 255]),
    ("Basic White", [255, 255, 255]),
    ("Basic Black", [0, 0, 0]),
];

pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(props) = state.sketch_image.properties.as_ref() else {
        return;
    };
    draw_properties(ui, props, actions);
    if let Some(chroma) = props.chroma_dialog.as_ref() {
        draw_chroma_dialog(ui, chroma, actions);
    }
}

fn draw_properties(
    ui: &Ui,
    props: &GuiSketchImagePropertiesState,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut open = true;
    ui.window("Image Properties")
        .opened(&mut open)
        .size([320.0, 280.0], Condition::FirstUseEver)
        .collapsible(false)
        .build(|| {
            if props.chroma_dialog.is_none() && ui.is_key_pressed(Key::Escape) {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ClosePropertiesEscape,
                ));
            }
            ui.text("Orientation");
            if ui.button("Rotate CCW##orient-ul") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ApplyOrientation(
                        GuiSketchImageOrientationAction::UpperLeft,
                    ),
                ));
            }
            ui.same_line();
            if ui.button("Rotate CW##orient-ur") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ApplyOrientation(
                        GuiSketchImageOrientationAction::UpperRight,
                    ),
                ));
            }
            if ui.button("Flip Vertical##orient-ll") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ApplyOrientation(
                        GuiSketchImageOrientationAction::LowerLeft,
                    ),
                ));
            }
            ui.same_line();
            if ui.button("Flip Horizontal##orient-lr") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ApplyOrientation(
                        GuiSketchImageOrientationAction::LowerRight,
                    ),
                ));
            }
            ui.separator();
            ui.text("Transparency");
            if ui.radio_button_bool("Not transparent", !props.use_mask) && props.use_mask {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::SetUseMask(false),
                ));
            }
            if ui.radio_button_bool("Use Mask", props.use_mask) && !props.use_mask {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::SetUseMask(true),
                ));
            }
            let _disabled = ui.begin_disabled(!props.use_mask);
            if ui.button("Set Chroma Key") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::OpenChromaKey,
                ));
            }
            drop(_disabled);
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ClosePropertiesOk,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ClosePropertiesEscape,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchImage(
            GuiSketchImageAction::ClosePropertiesEscape,
        ));
    }
}

fn draw_chroma_dialog(
    ui: &Ui,
    chroma: &GuiSketchImageChromaDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut open = true;
    ui.window("Color")
        .opened(&mut open)
        .size([340.0, 260.0], Condition::FirstUseEver)
        .collapsible(false)
        .build(|| {
            if ui.is_key_pressed(Key::Escape) {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::CancelChromaKey,
                ));
            }
            ui.text("Basic colors:");
            for (index, &(label, rgb)) in BASIC_COLORS.iter().enumerate() {
                if index > 0 {
                    ui.same_line();
                }
                let selected = chroma.selected_rgb == rgb;
                let text = if selected {
                    format!("[{label}]")
                } else {
                    label.to_string()
                };
                if ui.button(&text) {
                    actions.push(GuiShellAction::SketchImage(
                        GuiSketchImageAction::SelectChromaKey(rgb),
                    ));
                }
            }
            if !chroma.custom_expanded && ui.button("Define Custom Colors >>") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::ExpandCustomColors,
                ));
            }
            if chroma.custom_expanded {
                ui.separator();
                let [r, g, b] = chroma.selected_rgb;
                let [h, s, l] = chroma.hsl;
                ui.text(format!("Red: {r}  Green: {g}  Blue: {b}"));
                ui.text(format!("Hue: {h}  Sat: {s}  Lum: {l}"));
            }
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::AcceptChromaKey,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchImage(
                    GuiSketchImageAction::CancelChromaKey,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchImage(
            GuiSketchImageAction::CancelChromaKey,
        ));
    }
}
