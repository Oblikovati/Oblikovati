// SPDX-License-Identifier: GPL-2.0-only
//! The Properties window of one component of an assembly (#4433).

use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    GuiBodyPhysical, GuiBrowserChoice, GuiCommandState, GuiOccurrencePath, GuiShellAction,
};
use imgui::Ui;

const WINDOW: &str = "Occurrence Properties";
const POSITION: [f32; 2] = [420., 180.];
const SIZE: [f32; 2] = [460., 480.];
const VALUE_COLUMN: f32 = 170.;
const FOOTER_HEIGHT: f32 = 40.;
const OFFSETS: [&str; 6] = ["X", "Y", "Z", "Rx", "Ry", "Rz"];
const AXES: [&str; 3] = ["X", "Y", "Z"];

/// The tabs with the properties of the component document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPropertyTab {
    Summary,
    Project,
    Status,
    Custom,
}

impl GuiPropertyTab {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Summary, "Summary"),
        (Self::Project, "Project"),
        (Self::Status, "Status"),
        (Self::Custom, "Custom"),
    ];
}

/// The mass values of the component; a value without a meaning is `N/A`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiComponentMass {
    pub material: String,
    pub values: GuiBodyPhysical,
    /// The principal moments about the center of gravity.
    pub moments: [String; 3],
}

/// The values of one component; the host reads them again after each change of the assembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiComponentProperties {
    pub path: GuiOccurrencePath,
    pub name: String,
    /// For example `Default (Purchased)`.
    pub structure: String,
    pub is_virtual: bool,
    pub suppressed: bool,
    pub visible: bool,
    pub enabled: bool,
    pub grounded: bool,
    pub appearance: String,
    /// Distances X, Y, Z and angles about X, Y, Z from the origin of the assembly.
    pub offsets: [String; 6],
    /// Each property of the component document with its tab.
    pub rows: Vec<(GuiPropertyTab, String, String)>,
    /// The mass, or why it cannot be calculated.
    pub mass: Result<GuiComponentMass, String>,
}

/// Presentation-owned lifecycle of the window; the host owns the values.
#[derive(Default)]
pub(crate) struct ComponentPropertiesUi {
    dock: DockableState,
}

impl DockableWindow for ComponentPropertiesUi {}

impl ComponentPropertiesUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.component_properties.is_some());
    }

    pub(crate) fn draw(&self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(shown) = &state.component_properties else {
            return;
        };
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut close) = (true, false);
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, WINDOW);
            // A long page moves in its own area, thus Done stays in view.
            let body = [0., -FOOTER_HEIGHT];
            ui.child_window("##component-pages").size(body).build(|| {
                if let Some(_tabs) = ui.tab_bar("##component-properties") {
                    tabs(ui, state, shown, actions);
                }
            });
            ui.separator();
            close = ui.button_with_size("Done", [84., 0.]);
            crate::accessibility::record_button(ui, "Done", true);
        });
        if !open || close {
            actions.push(GuiShellAction::CloseComponentProperties);
        }
    }
}

fn tabs(
    ui: &Ui,
    state: &GuiCommandState,
    shown: &GuiComponentProperties,
    actions: &mut Vec<GuiShellAction>,
) {
    for (tab, label) in GuiPropertyTab::ALL {
        if let Some(_tab) = ui.page_tab(label) {
            document_rows(ui, shown, tab);
        }
    }
    if let Some(_tab) = ui.page_tab("Occurrence") {
        let changes = occurrence_page(ui, shown);
        let document = state.document.unwrap_or(0);
        let action = |choice| GuiShellAction::BrowserChoice { document, choice };
        actions.extend(changes.map(action));
    }
    if let Some(_tab) = ui.page_tab("Physical") {
        match &shown.mass {
            Ok(mass) => physical_page(ui, mass),
            Err(cause) => ui.plain_text_wrapped(cause),
        }
    }
}

fn value_row(ui: &Ui, label: &str, value: &str) {
    ui.plain_text(label);
    ui.same_line_with_pos(VALUE_COLUMN);
    ui.plain_text(value);
}

fn document_rows(ui: &Ui, shown: &GuiComponentProperties, tab: GuiPropertyTab) {
    let mut is_empty = true;
    for (_, name, value) in shown.rows.iter().filter(|(own, ..)| *own == tab) {
        value_row(ui, name, value);
        is_empty = false;
    }
    if is_empty {
        ui.plain_text("The component has no properties here.");
    }
}

/// The change that a click on a switch asks for.
fn occurrence_page(ui: &Ui, shown: &GuiComponentProperties) -> Option<GuiBrowserChoice> {
    value_row(ui, "Name", &shown.name);
    value_row(ui, "BOM Structure", &shown.structure);
    ui.separator();
    let mut change = None;
    let mut suppressed = shown.suppressed;
    if ui.check_row("Suppress", &mut suppressed) {
        let path = shown.path.clone();
        change = Some(GuiBrowserChoice::SetOccurrenceSuppressed { path, suppressed });
    }
    // A virtual component has no geometry, thus the other settings have no meaning.
    let _disabled = ui.begin_disabled(shown.is_virtual);
    change = display_switches(ui, shown).or(change);
    field(ui, "Appearance", &shown.appearance);
    ui.plain_text("Offset from Parent Assembly Origin");
    for (label, value) in OFFSETS.into_iter().zip(&shown.offsets) {
        field(ui, label, value);
    }
    change
}

fn display_switches(ui: &Ui, shown: &GuiComponentProperties) -> Option<GuiBrowserChoice> {
    let can_change = !shown.is_virtual;
    let path = || shown.path.clone();
    let mut change = None;
    let mut visible = shown.visible;
    if crate::accessibility::checkbox(ui, "Visible", &mut visible, can_change) {
        change = Some(GuiBrowserChoice::SetOccurrenceVisible {
            path: path(),
            visible,
        });
    }
    let mut enabled = shown.enabled;
    if crate::accessibility::checkbox(ui, "Enabled", &mut enabled, can_change) {
        change = Some(GuiBrowserChoice::SetOccurrenceEnabled {
            path: path(),
            enabled,
        });
    }
    let mut grounded = shown.grounded;
    if crate::accessibility::checkbox(ui, "Grounded", &mut grounded, can_change) {
        change = Some(GuiBrowserChoice::SetOccurrenceGrounded {
            path: path(),
            grounded,
        });
    }
    change
}

/// A value that this window shows but does not change.
fn field(ui: &Ui, label: &str, value: &str) {
    ui.plain_text(label);
    ui.same_line_with_pos(VALUE_COLUMN);
    let _disabled = ui.begin_disabled(true);
    ui.set_next_item_width(-1.);
    let mut text = value.to_owned();
    ui.input_text(format!("##component-{label}"), &mut text)
        .read_only(true)
        .build();
    crate::accessibility::record_input(ui, label, value, false);
}

fn physical_page(ui: &Ui, mass: &GuiComponentMass) {
    let GuiBodyPhysical {
        mass: weight,
        area,
        volume,
        center,
    } = &mass.values;
    ui.plain_text(format!("Material: {}", mass.material));
    for (label, value) in [("Mass", weight), ("Area", area), ("Volume", volume)] {
        ui.plain_text(format!("{label}: {value}"));
    }
    ui.separator();
    ui.plain_text("Center of Gravity");
    for (axis, value) in AXES.iter().zip(center) {
        ui.plain_text(format!("{axis}: {value}"));
    }
    ui.plain_text("Principal Moments");
    for (axis, value) in ["I1", "I2", "I3"].iter().zip(&mass.moments) {
        ui.plain_text(format!("{axis}: {value}"));
    }
}
