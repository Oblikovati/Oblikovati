// SPDX-License-Identifier: GPL-2.0-only
//! The window HUD Settings of the page Sketch: how the user types a position and a size (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::modal_frame::ModalFrame;
use imgui::{Key, Ui};
use oblikovati_command_core::SketchApplicationOptions;

const TITLE: &str = "HUD Settings";
const SIZE: [f32; 2] = [360., 300.];
type Setting = fn(&mut SketchApplicationOptions) -> &mut bool;

/// One input: its name for the widgets, its check box, and the settings of the box and the mode.
struct InputRow {
    id: &'static str,
    label: &'static str,
    enabled: Setting,
    cartesian: Setting,
}

const INPUTS: [InputRow; 2] = [
    InputRow {
        id: "pointer",
        label: "Enable Pointer Input",
        enabled: |options| &mut options.pointer_input,
        cartesian: |options| &mut options.pointer_input_cartesian,
    },
    InputRow {
        id: "dimension",
        label: "Enable Dimension Input",
        enabled: |options| &mut options.dimension_input,
        cartesian: |options| &mut options.dimension_input_cartesian,
    },
];

/// The open window keeps its own copy until the user accepts it.
#[derive(Default)]
pub(crate) struct HudSettings {
    edited: Option<SketchApplicationOptions>,
    is_new: bool,
    /// The Escape that closed this window is still down, and must not close the options too.
    holds_escape: bool,
}

impl HudSettings {
    pub(crate) fn open(&mut self, options: &SketchApplicationOptions) {
        self.edited = Some(options.clone());
        self.is_new = true;
    }

    /// Escape is for this window; false when the options can use it.
    pub(crate) fn takes_escape(&mut self) -> bool {
        self.holds_escape |= self.edited.take().is_some();
        self.holds_escape
    }

    /// Draw the open window over the options, and give the accepted settings to `options`. True when
    /// Escape is not for the options in this frame.
    pub(crate) fn draw(&mut self, ui: &Ui, options: &mut SketchApplicationOptions) -> bool {
        self.holds_escape &= ui.is_key_down(Key::Escape);
        if self.edited.is_some() && ui.is_key_pressed_no_repeat(Key::Escape) {
            self.takes_escape();
        }
        let frame = ModalFrame {
            title: TITLE,
            size: SIZE,
            is_new: std::mem::take(&mut self.is_new),
        };
        let accepted = frame.draw(ui, || match &mut self.edited {
            Some(edited) => draw_contents(ui, edited),
            None => Some(false),
        });
        if let Some(accepted) = accepted {
            let edited = self.edited.take().filter(|_| accepted);
            *options = edited.unwrap_or_else(|| options.clone());
        }
        self.holds_escape || self.edited.is_some()
    }
}

/// True for OK and false for Cancel.
fn draw_contents(ui: &Ui, edited: &mut SketchApplicationOptions) -> Option<bool> {
    for row in &INPUTS {
        row.draw(ui, edited);
        ui.separator();
    }
    if crate::theme::property_accept(ui, true) {
        return Some(true);
    }
    ui.same_line_with_spacing(0., 6.);
    crate::theme::property_cancel(ui).then_some(false)
}

impl InputRow {
    /// The modes have no effect without their input, thus they are gray then.
    fn draw(&self, ui: &Ui, edited: &mut SketchApplicationOptions) {
        ui.check_row(self.label, (self.enabled)(edited));
        let _disabled = ui.begin_disabled(!*(self.enabled)(edited));
        let is_cartesian = (self.cartesian)(edited);
        for (label, cartesian) in [
            ("Cartesian Coordinates", true),
            ("Polar Coordinates", false),
        ] {
            let name = format!("{label}##hud-{}", self.id);
            if ui.radio_row(name, *is_cartesian == cartesian) {
                *is_cartesian = cartesian;
            }
        }
    }
}
