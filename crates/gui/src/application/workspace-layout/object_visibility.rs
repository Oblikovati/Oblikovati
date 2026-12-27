// SPDX-License-Identifier: GPL-2.0-only
//! Session display categories in the View ribbon.
use crate::accessible_controls::AccessibleControls;
use crate::icons::{GuiRibbonIcons, IconGlyph};
use imgui::Ui;
use oblikovati_api::wire::ObjectVisibilityView;

const MENU: &str = "##object-visibility";
/// Rows that the host stores, thus the API can change them too.
const RENDERER_SWITCHES: [(usize, GuiOverlayCategory); 4] = [
    (3, GuiOverlayCategory::UserWorkPlanes),
    (4, GuiOverlayCategory::UserWorkAxes),
    (5, GuiOverlayCategory::UserWorkPoints),
    (7, GuiOverlayCategory::Sketches2D),
];
const SKETCH_DIMENSIONS: usize = 9;
/// Rows for objects that this version does not draw apart.
const NOT_DRAWN: [usize; 7] = [6, 8, 10, 11, 12, 13, 14];
const NOT_DRAWN_REASON: &str = "This version cannot hide this category.";
const UCS_START: usize = 11;
// The second column identifies the categories controlled by All Workfeatures.
const CATEGORIES: [(&str, bool); 15] = [
    ("Origin Planes", true),
    ("Origin Axes", true),
    ("Origin Points", true),
    ("User Work Planes", true),
    ("User Work Axes", true),
    ("User Work Points", true),
    ("Construction Surfaces", false),
    ("2D Sketches", false),
    ("3D Sketches", false),
    ("Sketch Dimensions", false),
    ("3D Annotations", false),
    ("UCS Triad", true),
    ("UCS Planes", true),
    ("UCS Axes", true),
    ("UCS Points", true),
];

#[derive(Debug)]
pub(crate) struct ObjectVisibility {
    workfeatures: bool,
    categories: [bool; CATEGORIES.len()],
}

/// A visibility switch handled by the desktop scene owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiOverlayCategory {
    Sketches2D,
    UserWorkPlanes,
    UserWorkAxes,
    UserWorkPoints,
}

impl Default for ObjectVisibility {
    fn default() -> Self {
        Self {
            workfeatures: true,
            categories: [true; CATEGORIES.len()],
        }
    }
}

impl ObjectVisibility {
    pub(crate) fn ribbon(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        (stored, size): (Option<&ObjectVisibilityView>, [f32; 2]),
        actions: &mut Vec<crate::GuiShellAction>,
    ) -> bool {
        if let Some(stored) = stored {
            self.adopt(stored);
        }
        if icons.button(ui, "Object Visibility", IconGlyph::SketchVisibility, size) {
            ui.open_popup(MENU);
            let pos = [ui.item_rect_min()[0], ui.item_rect_max()[1]];
            crate::widget_abi::next_window_position(ui, pos);
        }
        self.draw_visibility_popup(ui, actions)
    }

    fn draw_visibility_popup(&mut self, ui: &Ui, actions: &mut Vec<crate::GuiShellAction>) -> bool {
        let Some(_popup) = ui.popup_menu(MENU) else {
            return false;
        };
        let before = self.categories;
        let changed = self.checklist(ui);
        for (index, category) in RENDERER_SWITCHES {
            if before[index] != self.categories[index] {
                let vis = self.categories[index];
                actions.push(crate::GuiShellAction::SetOverlayVisibility(category, vis));
            }
        }
        changed
    }

    fn adopt(&mut self, stored: &ObjectVisibilityView) {
        for (index, category) in RENDERER_SWITCHES {
            self.categories[index] = match category {
                GuiOverlayCategory::Sketches2D => stored.sketches,
                GuiOverlayCategory::UserWorkPlanes => stored.work_planes,
                GuiOverlayCategory::UserWorkAxes => stored.work_axes,
                GuiOverlayCategory::UserWorkPoints => stored.work_points,
            };
        }
    }

    fn checklist(&mut self, ui: &Ui) -> bool {
        let mut changed = ui.check_row("All Workfeatures", &mut self.workfeatures);
        if changed {
            for ((_, follows), shown) in CATEGORIES.iter().zip(&mut self.categories) {
                if *follows {
                    *shown = self.workfeatures;
                }
            }
        }
        for (i, ((name, _), shown)) in CATEGORIES.iter().zip(&mut self.categories).enumerate() {
            if i == UCS_START {
                ui.separator();
            }
            changed |= draw_category_checkbox(ui, name, shown, NOT_DRAWN.contains(&i));
        }
        changed
    }

    pub(super) fn shows_origin_row(&self, row: usize) -> bool {
        match row {
            0..=2 => self.categories[0],
            3..=5 => self.categories[1],
            6 => self.categories[2],
            _ => false,
        }
    }

    pub(crate) fn dimension_positions(
        &self,
        ui: &Ui,
        request: &crate::GuiFrameRequest,
        area: super::WorkspaceArea,
    ) -> Vec<Option<crate::dimension_labels::LabelPosition>> {
        // The active sketch's dimensions remain available to its editing tools.
        if self.categories[SKETCH_DIMENSIONS]
            || request.commands.authoring == crate::GuiAuthoringContext::Sketch
        {
            crate::dimension_labels::dimension_label_layout(ui, request, area)
        } else {
            Vec::new()
        }
    }
}

fn draw_category_checkbox(ui: &Ui, name: &str, shown: &mut bool, not_drawn: bool) -> bool {
    let muted = ui.begin_disabled(not_drawn);
    let changed = ui.check_row(name, shown);
    drop(muted);
    let hovered = ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED);
    if not_drawn && hovered {
        ui.tip_text(NOT_DRAWN_REASON);
    }
    changed
}
