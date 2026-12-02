// SPDX-License-Identifier: GPL-2.0-only
//! The Region Properties dialog: loops the owner has accepted, and what they calculate to.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiInspectAction, GuiShellAction};
use imgui::Ui;

/// Secondary display unit selection for Region Properties.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiRegionDualUnits {
    #[default]
    None,
    Inch,
}
impl GuiRegionDualUnits {
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Inch => "Inch",
        }
    }
}

/// Accepted loops, dual-unit choice, and calculated result rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRegionPanel {
    pub loops: Vec<String>,
    pub dual_units: GuiRegionDualUnits,
    pub click_to_add_active: bool,
    pub results: Vec<String>,
    pub dual_results: Vec<String>,
}

const SIZE: [f32; 2] = [300., 340.];

/// Draw the dialog; Calculate needs an accepted loop, as nothing else has a result.
pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if !dock.is_open() {
        return;
    }
    let Some(panel) = &state.region_properties else {
        return;
    };
    let [width, _] = ui.io().display_size;
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Region Properties",
        [width - SIZE[0] - 12., 180.],
        SIZE,
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(
        ui,
        "Region Properties",
        &mut open,
    )
    .build(|| {
        ui.text("Selections");
        for name in &panel.loops {
            ui.text(name);
        }
        if ui
            .selectable_config("Click to add")
            .selected(panel.click_to_add_active)
            .build()
        {
            actions.push(GuiShellAction::Inspect(
                GuiInspectAction::ActivateRegionClickToAdd,
            ));
        }
        ui.separator();
        ui.text("Dual Units");
        ui.same_line();
        ui.set_next_item_width(140.);
        if let Some(_combo) = ui.begin_combo("##region-dual-units", panel.dual_units.label()) {
            for option in [GuiRegionDualUnits::None, GuiRegionDualUnits::Inch] {
                if ui
                    .selectable_config(option.label())
                    .selected(panel.dual_units == option)
                    .build()
                {
                    actions.push(GuiShellAction::Inspect(
                        GuiInspectAction::SetRegionDualUnits(option),
                    ));
                }
            }
        }
        ui.separator();
        let disabled = ui.begin_disabled(panel.loops.is_empty());
        if ui.button("Calculate") {
            actions.push(GuiShellAction::Inspect(GuiInspectAction::CalculateRegions));
        }
        drop(disabled);
        let results_height = (ui.content_region_avail()[1] - 36.).max(80.);
        ui.child_window("##region-results")
            .size([0., results_height])
            .border(true)
            .build(|| {
                for row in &panel.results {
                    ui.text(row);
                }
                if !panel.dual_results.is_empty() {
                    ui.separator();
                    ui.text("Dual Units (Inch)");
                    for row in &panel.dual_results {
                        ui.text(row);
                    }
                }
            });
        ui.separator();
        if ui.button("Done") {
            actions.push(GuiShellAction::Inspect(
                GuiInspectAction::FinishRegionProperties,
            ));
        }
    });
    if !open {
        actions.push(GuiShellAction::Inspect(
            GuiInspectAction::FinishRegionProperties,
        ));
    }
}
