// SPDX-License-Identifier: GPL-2.0-only
//! Tree list, sort selector, export status buttons, and footer for Export Objects (#3918).
use super::ExportObjectsDialog;
use super::types::{
    GuiExportObjectCategory, GuiExportObjectItem, GuiExportObjectsAction, GuiExportObjectsSort,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const EXPORT_BADGE_GREEN: [f32; 4] = [0.13, 0.77, 0.37, 1.0];
const ICON_FILL: [f32; 4] = [0.62, 0.65, 0.72, 1.0];
const ICON_STROKE: [f32; 4] = [0.16, 0.18, 0.22, 1.0];

impl ExportObjectsDialog {
    pub(super) fn draw_sort_selector(&mut self, ui: &Ui) {
        ui.text("Sort");
        ui.same_line();
        ui.set_next_item_width(-1.0);
        if let Some(_combo) = ui.begin_combo("##export-objects-sort", self.sort.label()) {
            for option in GuiExportObjectsSort::ALL {
                let selected = self.sort == option;
                if ui
                    .selectable_config(option.label())
                    .selected(selected)
                    .build()
                {
                    self.sort = option;
                }
            }
        }
    }

    pub(super) fn draw_object_tree(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let items: &[GuiExportObjectItem] = state
            .export_objects
            .as_ref()
            .map_or(&[], |snapshot| snapshot.items.as_slice());
        ui.child_window("##export-objects-tree")
            .size([0.0, 210.0])
            .border(true)
            .build(|| {
                for category in GuiExportObjectCategory::ALL {
                    self.draw_category(ui, category, items, actions);
                }
            });
    }

    fn draw_category(
        &mut self,
        ui: &Ui,
        category: GuiExportObjectCategory,
        items: &[GuiExportObjectItem],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let expanded = self.expanded_categories.contains(&category);
        let arrow = if expanded { "v" } else { ">" };
        ui.text(arrow);
        ui.same_line();
        if ui.selectable_config(category.label()).build() {
            if expanded {
                self.expanded_categories.remove(&category);
            } else {
                self.expanded_categories.insert(category);
            }
        }
        if !expanded {
            return;
        }
        let mut children: Vec<&GuiExportObjectItem> = items
            .iter()
            .filter(|item| item.category == category)
            .collect();
        sort_items(&mut children, self.sort);
        ui.indent_by(18.0);
        for item in children {
            self.draw_item_row(ui, item, actions);
        }
        ui.unindent_by(18.0);
    }

    fn draw_item_row(
        &mut self,
        ui: &Ui,
        item: &GuiExportObjectItem,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let is_selected = self.selected_key.as_deref() == Some(item.key.as_str());
        draw_object_icon(ui, item.exported);
        ui.same_line();
        let label = format!("{}##export-item-{}", item.name, item.key);
        if ui.selectable_config(&label).selected(is_selected).build() {
            self.selected_key = Some(item.key.clone());
            actions.push(GuiShellAction::ExportObjects(
                GuiExportObjectsAction::Select(Some(item.key.clone())),
            ));
        }
    }

    pub(super) fn draw_status_buttons(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        let selected = self.selected_key.clone();
        let disabled = ui.begin_disabled(selected.is_none());
        if ui.button_with_size("Export", [100.0, 26.0])
            && let Some(key) = selected.clone()
        {
            actions.push(GuiShellAction::ExportObjects(
                GuiExportObjectsAction::SetStatus {
                    key,
                    exported: true,
                },
            ));
        }
        ui.same_line();
        if ui.button_with_size("UnExport", [100.0, 26.0])
            && let Some(key) = selected
        {
            actions.push(GuiShellAction::ExportObjects(
                GuiExportObjectsAction::SetStatus {
                    key,
                    exported: false,
                },
            ));
        }
        drop(disabled);
    }

    pub(super) fn draw_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let commit = self.document.zip(state.document_generation).map(|(d, g)| {
            GuiShellAction::ExportObjects(GuiExportObjectsAction::Commit {
                document: d,
                generation: g,
            })
        });
        let can_ok = commit
            .as_ref()
            .is_some_and(|action| action.dispatchable(state));
        let disabled = ui.begin_disabled(!can_ok);
        if ui.button_with_size("OK", [90.0, 26.0])
            && let Some(action) = commit
        {
            actions.push(action);
            self.document = None;
            self.selected_key = None;
            self.dock.set_open(false);
        }
        drop(disabled);
        ui.same_line();
        if ui.button_with_size("Cancel", [90.0, 26.0]) {
            self.close(actions);
        }
    }
}

fn sort_items(items: &mut [&GuiExportObjectItem], sort: GuiExportObjectsSort) {
    match sort {
        GuiExportObjectsSort::Default => {}
        GuiExportObjectsSort::AlphabeticalAscending => {
            items.sort_by_key(|a| a.name.to_lowercase());
        }
        GuiExportObjectsSort::AlphabeticalDescending => {
            items.sort_by_key(|a| std::cmp::Reverse(a.name.to_lowercase()));
        }
    }
}

fn draw_object_icon(ui: &Ui, exported: bool) {
    let origin = ui.cursor_screen_pos();
    ui.dummy([16.0, 16.0]);
    let draw = ui.get_window_draw_list();
    let box_min = [origin[0] + 1.0, origin[1] + 2.0];
    let box_max = [origin[0] + 12.0, origin[1] + 13.0];
    draw.add_rect(box_min, box_max, ICON_FILL)
        .filled(true)
        .build();
    draw.add_rect(box_min, box_max, ICON_STROKE).build();
    if exported {
        let center = [origin[0] + 12.0, origin[1] + 11.5];
        draw.add_circle(center, 4.0, EXPORT_BADGE_GREEN)
            .filled(true)
            .build();
        draw.add_line(
            [center[0] - 2.0, center[1]],
            [center[0] + 2.0, center[1]],
            [1.0, 1.0, 1.0, 1.0],
        )
        .thickness(1.2)
        .build();
    }
}
