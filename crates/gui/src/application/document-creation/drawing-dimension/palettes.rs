// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Change Arrowhead palette and Move Dimension warning dialog.
use crate::declarative::view_models::drawing::{
    GuiDrawingArrowheadStyle as DrawingArrowheadStyle,
    GuiDrawingDimensionDefinition as DrawingDimensionDefinition,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const CHANGE_ARROWHEAD_WINDOW: &str = "Change Arrowhead";
pub(crate) const MOVE_DIMENSION_ERROR_WINDOW: &str = "Move Dimension to New View";

/// Which end of a dimension is being edited in the Change Arrowhead palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArrowheadEnd {
    First,
    Second,
}

/// Dockable Change Arrowhead palette for live-previewing and confirming individual end styles.
#[derive(Default)]
pub(crate) struct ChangeArrowheadPalette {
    dock_state: DockableState,
    pub(super) open: bool,
    document: Option<u64>,
    end: Option<ArrowheadEnd>,
    working: Option<DrawingDimensionDefinition>,
}

impl DockableWindow for ChangeArrowheadPalette {}

impl ChangeArrowheadPalette {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(CHANGE_ARROWHEAD_WINDOW, &self.dock_state)
    }

    pub(super) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state
            .set_open(self.open && self.working.is_some());
    }

    pub(super) fn open_for(
        &mut self,
        document: u64,
        end: ArrowheadEnd,
        dim: DrawingDimensionDefinition,
    ) {
        self.document = Some(document);
        self.end = Some(end);
        self.working = Some(dim);
        self.open = true;
    }

    fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.end = None;
        self.working = None;
    }

    pub(crate) fn preview_dimension(&self) -> Option<&DrawingDimensionDefinition> {
        self.open.then_some(self.working.as_ref()).flatten()
    }

    pub(super) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !self.open {
            return;
        }
        let (Some(doc_id), Some(end)) = (self.document, self.end) else {
            return;
        };
        let mut keep_open = true;
        if let Some(_win) = Self::dockable_window(ui, CHANGE_ARROWHEAD_WINDOW, &mut keep_open)
            .size([240.0, 120.0], imgui::Condition::FirstUseEver)
            .begin()
            && let Some(dim) = self.working.as_mut()
        {
            crate::accessibility::record_dialog(ui, CHANGE_ARROWHEAD_WINDOW);
            let current = match end {
                ArrowheadEnd::First => &mut dim.first_arrowhead_style,
                ArrowheadEnd::Second => &mut dim.second_arrowhead_style,
            };
            ui.set_next_item_width(150.0);
            if let Some(_c) = ui.begin_combo_with_flags(
                "Style",
                current.label(),
                imgui::ComboBoxFlags::HEIGHT_LARGEST,
            ) {
                for style in DrawingArrowheadStyle::ALL {
                    let picked = ui
                        .selectable_config(style.label())
                        .selected(*current == style)
                        .build();
                    crate::accessibility::record_list_item(ui, style.label(), true);
                    if picked {
                        *current = style;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Style", true);
            ui.same_line();
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                let committed = dim.clone();
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::Update {
                        drawing: doc_id,
                        dimension: Box::new(committed),
                    },
                ));
                self.close();
            }
        }
        if !keep_open {
            self.close();
        }
    }
}

/// Dockable warning dialog when Move Dimension targets an incompatible drawing view.
#[derive(Default)]
pub(crate) struct MoveDimensionNoticeDialog {
    dock_state: DockableState,
    pub(super) open: bool,
}

impl DockableWindow for MoveDimensionNoticeDialog {}

impl MoveDimensionNoticeDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(MOVE_DIMENSION_ERROR_WINDOW, &self.dock_state)
    }

    pub(super) fn sync_before_docking(&mut self) {
        self.dock_state.set_open(self.open);
    }

    pub(super) fn draw(&mut self, ui: &Ui) {
        if !self.open {
            return;
        }
        let mut keep_open = true;
        if let Some(_win) = Self::dockable_window(ui, MOVE_DIMENSION_ERROR_WINDOW, &mut keep_open)
            .size([380.0, 130.0], imgui::Condition::FirstUseEver)
            .begin()
        {
            crate::accessibility::record_dialog(ui, MOVE_DIMENSION_ERROR_WINDOW);
            ui.text_wrapped(
                "Valid attachment points could not be found. The dimension cannot be moved to this view.",
            );
            ui.separator();
            if crate::accessibility::button(ui, "Cancel", [0., 0.], true) {
                self.open = false;
            }
        }
        self.open &= keep_open;
    }
}
