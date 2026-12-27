// SPDX-License-Identifier: GPL-2.0-only
//! Render applied commands through the same actions as the built-in ribbon.
use super::{Command, RibbonCustomization, state::Entry};
use crate::accessible_controls::AccessibleControls;
use crate::application::viewport_orientation::ZoomAction;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

impl RibbonCustomization {
    #[cfg(test)]
    pub(crate) fn seed_all_commands_for_test(&mut self, tab: crate::ribbon::RibbonTab) {
        let entries = [
            Command::Separator,
            Command::Drawing2D,
            Command::Pdf3D,
            Command::ExportPdf3D,
            Command::ZParallel,
            Command::Sketches,
            Command::Annotations,
            Command::Tool(crate::GuiSketchTool::Line),
            Command::Constraint(crate::GuiSketchConstraint::Coincident),
            Command::Dimension,
            Command::Measure,
            Command::CancelSketch,
            Command::FinishSketch,
            Command::Zoom(ZoomAction::Zoom),
            Command::Zoom(ZoomAction::All),
            Command::Zoom(ZoomAction::Window),
            Command::Zoom(ZoomAction::Selected),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, command)| Entry {
            command,
            large: i % 2 == 0,
            text: i % 3 != 0,
            expanded: i >= 12,
        })
        .collect();
        self.draft.applied_mut(tab, entries);
    }

    /// Report whether the ribbon still shows the applied panel, such as on Tools during Apply.
    pub(crate) fn has_panel(&self, tab: crate::ribbon::RibbonTab) -> bool {
        self.open.is_open() && self.draft.retained_panels.contains(&tab)
            || self
                .draft
                .applied(tab)
                .iter()
                .any(|entry| entry.command != Command::Separator)
    }

    /// Measure active commands using the same cells that the normal ribbon draws.
    pub(crate) fn main_panel_width(
        &self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        icons: &GuiRibbonIcons,
    ) -> f32 {
        let spacing = ui.clone_style().item_spacing[0];
        self.draft
            .applied(tab)
            .iter()
            .filter(|entry| !entry.expanded)
            .enumerate()
            .map(|(index, entry)| {
                let gap = if index == 0 { 0. } else { spacing };
                let width = if entry.command == Command::Separator {
                    8.
                } else {
                    icons.normal_button_width(ui, command_label(entry, true), normal_size(entry))
                };
                gap + width
            })
            .sum()
    }

    pub(crate) fn draw_panel(
        &mut self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        expanded: Option<bool>,
        state: &GuiCommandState,
        icons: &crate::icons::GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let entries = self.draft.applied(tab).to_vec();
        let mut right_clicked = false;
        let origin = ui.cursor_pos();
        let normal = icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal;
        for (count, (index, entry)) in entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| expanded.is_none_or(|shown| entry.expanded == shown))
            .enumerate()
        {
            if normal && count > 0 {
                ui.same_line();
            } else if !normal {
                icons.cursor(ui, origin, icons.appearance.cell(count).0);
            }
            let _id = ui.push_id(format!("custom-command-{index}"));
            let label = command_label(entry, normal);
            let _name =
                crate::declarative::accessible_values::name_hidden_caption(entry.command.label());
            let size = if normal {
                normal_size(entry)
            } else {
                icons.appearance.cell(count).1
            };
            match entry.command {
                Command::Sketches => sketch_visibility(ui, label, size, state, icons, actions),
                Command::Tool(tool) => icons.command_button(
                    ui,
                    label,
                    GuiShellAction::PlaceSketchTool(tool),
                    state,
                    size,
                    actions,
                ),
                Command::Constraint(constraint) => icons.command_button(
                    ui,
                    label,
                    GuiShellAction::ConstrainSketch(constraint),
                    state,
                    size,
                    actions,
                ),
                Command::Dimension => icons.command_button(
                    ui,
                    label,
                    GuiShellAction::Dimension(crate::GuiDimensionAction::Start),
                    state,
                    size,
                    actions,
                ),
                Command::Measure => icons.command_button(
                    ui,
                    label,
                    GuiShellAction::Command("Inspect.Measure"),
                    state,
                    size,
                    actions,
                ),
                Command::FinishSketch => {
                    icons.command_button(
                        ui,
                        label,
                        GuiShellAction::FinishSketch,
                        state,
                        size,
                        actions,
                    );
                }
                Command::CancelSketch => {
                    let _disabled = ui.begin_disabled(true);
                    let caption = if label == "##icon-only" { "×" } else { label };
                    crate::widget_abi::button(ui, caption, size);
                    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                        ui.tip_text("Cancel Sketch is unavailable in this build.");
                    }
                }
                Command::Zoom(zoom) => {
                    if zoom_button(ui, label, size, state, icons, zoom) {
                        self.pending_zoom = Some(zoom);
                    }
                }
                Command::Annotations => {
                    let _disabled = ui.begin_disabled(true);
                    icons.button(ui, label, IconGlyph::Annotation, size);
                }
                Command::Drawing2D | Command::Pdf3D | Command::ExportPdf3D | Command::ZParallel => {
                    let _disabled = ui.begin_disabled(true);
                    let glyph = if entry.command == Command::ZParallel {
                        IconGlyph::Parallel
                    } else {
                        IconGlyph::NewDrawing
                    };
                    icons.button(ui, label, glyph, size);
                    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                        super::locations::show_unavailable(ui, entry.command);
                    }
                }
                Command::Separator => separator(ui, if normal { [8., 58.] } else { size }),
            }
            if entry.command != Command::Separator {
                right_clicked |= self.command_menu(ui, tab, entry.command, entry.expanded);
            }
        }
        right_clicked
    }
    fn command_menu(
        &mut self,
        ui: &Ui,
        tab: crate::ribbon::RibbonTab,
        command: Command,
        expanded: bool,
    ) -> bool {
        let right = ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
            && ui.is_mouse_clicked(imgui::MouseButton::Right);
        if right {
            ui.open_popup("##custom-command-context");
        }
        if let Some(_popup) = ui.popup_menu("##custom-command-context") {
            let label = if expanded {
                "Move to Main Panel"
            } else {
                "Move to Expanded Panel"
            };
            if ui.menu_row(label)
                && let Err(error) = self.relocate_command(tab, command, !expanded)
            {
                self.command_error = Some(error);
                self.command_error_opening = true;
            }
        }
        right
    }
}

fn command_label(entry: &Entry, normal: bool) -> &str {
    if entry.text || !normal {
        entry.command.label()
    } else {
        "##icon-only"
    }
}

fn normal_size(entry: &Entry) -> [f32; 2] {
    match (entry.large, entry.text) {
        (true, _) => [90., 58.],
        (false, true) => [90., 26.],
        (false, false) => [26., 26.],
    }
}
fn zoom_button(
    ui: &Ui,
    label: &str,
    size: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    zoom: ZoomAction,
) -> bool {
    let supported = state.view_axes.is_some()
        && matches!(
            state.authoring,
            crate::GuiAuthoringContext::Part | crate::GuiAuthoringContext::Sketch
        );
    let _disabled = ui.begin_disabled(!supported);
    let glyph = match zoom {
        ZoomAction::All => IconGlyph::ZoomAll,
        ZoomAction::Window => IconGlyph::ZoomWindow,
        ZoomAction::Zoom | ZoomAction::Selected => IconGlyph::Find,
    };
    let pressed = icons.button(ui, label, glyph, size);
    if label == "##icon-only" && ui.is_item_hovered() {
        ui.tip_text(zoom.label());
    }
    pressed
}
fn separator(ui: &Ui, size: [f32; 2]) {
    let [x, y] = ui.cursor_screen_pos();
    ui.get_window_draw_list()
        .add_line(
            [x + 3., y + 2.],
            [x + 3., y + size[1] - 2.],
            ui.style_color(imgui::StyleColor::Separator),
        )
        .build();
    ui.dummy([8., size[1]]);
}
fn sketch_visibility(
    ui: &Ui,
    label: &str,
    size: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let sketches = state
        .browser
        .as_ref()
        .map_or(&[][..], |browser| &browser.sketches);
    let disabled = ui.begin_disabled(sketches.is_empty() || state.transaction_open);
    let pressed = icons.button(ui, label, crate::icons::IconGlyph::CreateSketch, size);
    drop(disabled);
    let Some(document) = state.document.filter(|_| pressed) else {
        return;
    };
    let visible = !sketches.iter().any(|row| row.visible);
    actions.extend(
        sketches
            .iter()
            .map(|row| GuiShellAction::SetSketchVisibility {
                document,
                sketch: row.id,
                visible,
            }),
    );
}
