// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Change Arrowhead window for live-previewing and confirming a leader terminator style.
use crate::declarative::view_models::drawing::{
    GuiDrawingArrowheadStyle as DrawingArrowheadStyle,
    GuiDrawingLeaderTextDefinition as DrawingLeaderTextDefinition,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

pub(crate) const LEADER_CHANGE_ARROWHEAD_WINDOW: &str =
    "Change Arrowhead###drawing-leader-arrowhead";

/// Dockable Change Arrowhead window for a placed drawing leader text note.
#[derive(Default)]
pub(crate) struct LeaderChangeArrowheadPalette {
    dock_state: DockableState,
    pub(crate) open: bool,
    document: Option<u64>,
    working: Option<DrawingLeaderTextDefinition>,
}

impl DockableWindow for LeaderChangeArrowheadPalette {}

impl LeaderChangeArrowheadPalette {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(LEADER_CHANGE_ARROWHEAD_WINDOW, &self.dock_state)
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        if self.open && self.document != state.document {
            self.close();
        }
        self.dock_state
            .set_open(self.open && self.working.is_some());
    }

    pub(crate) fn open_for(&mut self, document: u64, leader: DrawingLeaderTextDefinition) {
        self.document = Some(document);
        self.working = Some(leader);
        self.open = true;
    }

    pub(crate) fn close(&mut self) {
        self.open = false;
        self.document = None;
        self.working = None;
    }

    pub(crate) fn preview_leader(&self) -> Option<&DrawingLeaderTextDefinition> {
        self.open.then_some(self.working.as_ref()).flatten()
    }

    pub(crate) fn draw(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if !self.open {
            return;
        }
        let Some(doc_id) = self.document else {
            return;
        };
        let mut keep_open = true;
        if let Some(_win) =
            Self::dockable_window(ui, LEADER_CHANGE_ARROWHEAD_WINDOW, &mut keep_open)
                .size([280.0, 110.0], imgui::Condition::FirstUseEver)
                .begin()
            && let Some(leader) = self.working.as_mut()
        {
            crate::accessibility::record_dialog(ui, LEADER_CHANGE_ARROWHEAD_WINDOW);
            ui.set_next_item_width(175.0);
            if let Some(_combo) = ui.begin_combo_with_flags(
                "Style",
                leader.arrowhead_style.label(),
                imgui::ComboBoxFlags::HEIGHT_LARGEST,
            ) {
                for style in DrawingArrowheadStyle::ALL {
                    let picked = ui
                        .selectable_config(style.label())
                        .selected(leader.arrowhead_style == style)
                        .build();
                    crate::accessibility::record_list_item(ui, style.label(), true);
                    if picked {
                        leader.arrowhead_style = style;
                    }
                }
            }
            crate::accessibility::record_list_item(ui, "Style", true);
            ui.same_line();
            let _green = ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.62, 0.28, 1.0]);
            if crate::accessibility::button(ui, "OK", [0., 0.], true) {
                let committed = leader.clone();
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateLeaderText {
                        drawing: doc_id,
                        leader_text: Box::new(committed),
                    },
                ));
                self.close();
            }
            drop(_green);
        }
        if !keep_open {
            self.close();
        }
    }
}
