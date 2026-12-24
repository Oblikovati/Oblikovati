// SPDX-License-Identifier: GPL-2.0-only
//! Precise Input: exact coordinates for the next position of the active sketch tool (#4395).
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiCommandState, GuiShellAction,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::Ui;

const WINDOW: &str = "Precise Input";
const POSITION: [f32; 2] = [480., 200.];
const SIZE: [f32; 2] = [300., 230.];
const FIELD_WIDTH: f32 = 110.;

/// How the two values give a position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PointMode {
    #[default]
    Absolute,
    Relative,
    Polar,
    RelativePolar,
}

impl PointMode {
    const ALL: [(Self, &'static str); 4] = [
        (Self::Absolute, "X and Y from the origin"),
        (Self::Relative, "X and Y from the last point"),
        (Self::Polar, "Distance and angle from the origin"),
        (
            Self::RelativePolar,
            "Distance and angle from the last point",
        ),
    ];

    const fn labels(self) -> [&'static str; 2] {
        match self {
            Self::Absolute | Self::Relative => ["X", "Y"],
            Self::Polar | Self::RelativePolar => ["Distance", "Angle (deg)"],
        }
    }

    /// The text of the Command Window for this position; `None` when a value is not a number.
    pub(super) fn point_text(self, values: [&str; 2]) -> Option<String> {
        let [first, second] = values.map(number);
        let (first, second) = (first?, second?);
        Some(match self {
            Self::Absolute => format!("{first},{second}"),
            Self::Relative => format!("@{first},{second}"),
            Self::Polar => format!("{first}<{second}"),
            Self::RelativePolar => format!("@{first}<{second}"),
        })
    }
}

/// A finite number with a decimal point or a decimal comma.
fn number(text: &str) -> Option<f64> {
    let value: f64 = text.trim().replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}

/// Presentation-owned text; the sketch tool of the host keeps each entered position.
#[derive(Default)]
pub(crate) struct PreciseInputUi {
    dock: DockableState,
    mode: PointMode,
    values: [String; 2],
}

impl DockableWindow for PreciseInputUi {}

impl PreciseInputUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    /// The window closes with the sketch.
    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        if state.active_sketch.is_none() {
            self.dock.set_open(false);
        }
    }

    pub(crate) fn open(&self) {
        self.dock.set_open(true);
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.active_sketch.is_none() || !self.dock.is_open() {
            return;
        }
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut close) = (true, false);
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            for (mode, label) in PointMode::ALL {
                if ui.radio_row(label, self.mode == mode) {
                    self.mode = mode;
                }
            }
            let submitted = self.value_fields(ui);
            actions.extend(self.enter_button(ui, submitted));
            ui.same_line();
            close = ui.push_button("Close");
        });
        if !open || close {
            self.dock.set_open(false);
        }
    }

    /// True when the user presses Enter in a field.
    fn value_fields(&mut self, ui: &Ui) -> bool {
        let mut submitted = false;
        for (label, value) in self.mode.labels().into_iter().zip(&mut self.values) {
            ui.set_next_item_width(FIELD_WIDTH);
            let field = ui.input_text(label, &mut *value).enter_returns_true(true);
            submitted |= field.build();
            crate::accessibility::record_input(ui, label, value, true);
        }
        submitted
    }

    fn enter_button(&self, ui: &Ui, submitted: bool) -> Option<GuiShellAction> {
        let [first, second] = &self.values;
        let text = self.mode.point_text([first, second]);
        let disabled = ui.begin_disabled(text.is_none());
        let clicked = ui.push_button("Enter Point");
        drop(disabled);
        text.filter(|_| clicked || submitted)
            .map(GuiShellAction::EnterPrecisePoint)
    }

    #[cfg(test)]
    pub(super) fn set_values(&mut self, values: [&str; 2]) {
        self.values = values.map(str::to_owned);
    }
}
