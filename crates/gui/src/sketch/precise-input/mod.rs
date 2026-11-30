// SPDX-License-Identifier: GPL-2.0-only
//! The Precise Input toolbar: exact coordinates for the running command's next point.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui, WindowFlags, WindowHoveredFlags};

/// How the two typed values name a point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPreciseMode {
    #[default]
    XAndY,
    XAndAngle,
    YAndAngle,
    DistanceAndAngle,
}
impl GuiPreciseMode {
    const ALL: [Self; 4] = [
        Self::XAndY,
        Self::XAndAngle,
        Self::YAndAngle,
        Self::DistanceAndAngle,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::XAndY => "X and Y coordinate",
            Self::XAndAngle => "X coordinate and X axis angle",
            Self::YAndAngle => "Y coordinate and X axis angle",
            Self::DistanceAndAngle => "Distance and X axis angle",
        }
    }
    fn field_labels(self) -> [&'static str; 2] {
        match self {
            Self::XAndY => ["X", "Y"],
            Self::XAndAngle => ["X", "Angle"],
            Self::YAndAngle => ["Y", "Angle"],
            Self::DistanceAndAngle => ["Distance", "Angle"],
        }
    }
}
/// Typed values with what they mean; the owner evaluates and places them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPrecisePoint {
    pub first: String,
    pub second: String,
    pub mode: GuiPreciseMode,
    /// Measured from the triad rather than from the sketch origin.
    pub relative: bool,
}
/// What the toolbar asks of the triad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTriadCommand {
    Reposition,
    ResetToOrigin,
}
/// What a running command offers the toolbar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiPreciseTarget {
    /// The pointer's position in the display unit, shown until a value is typed.
    pub pointer: Option<[String; 2]>,
    /// Pointer offset from the reference triad, in display units.
    pub relative_pointer: Option<[String; 2]>,
    /// Document units for length and angle input.
    pub units: [String; 2],
    /// The triad's origin and its axis tips, in window pixels.
    pub triad: Option<[[i32; 2]; 3]>,
    /// The sketch origin and its axis tips, in window pixels.
    pub origin_triad: Option<[[i32; 2]; 3]>,
}
impl GuiPreciseTarget {
    fn displayed_triad(&self, relative: bool) -> Option<[[i32; 2]; 3]> {
        if relative {
            self.triad
        } else {
            self.origin_triad
        }
    }
}
const OPTIONS: &str = "##precise-input-options";
const REFERENCE: &str = "##precise-input-reference";
const MODES: &str = "##precise-input-modes";
const FIELD_WIDTH: f32 = 80.;
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.];

#[derive(Default)]
struct PreciseField {
    text: String,
    typed: bool,
    active: bool,
}
impl PreciseField {
    /// Follow the pointer until a person types; example: once per frame before drawing.
    fn follow(&mut self, pointer: Option<&String>) {
        if self.typed || self.active {
            return;
        }
        self.text.clear();
        if let Some(pointer) = pointer {
            self.text.push_str(pointer);
        }
    }
}
/// Whether the toolbar is up and what its fields hold.
#[derive(Default)]
pub(crate) struct PreciseInputBar {
    open: crate::dockable_lifecycle::DockableState,
    move_option: bool,
    move_active: bool,
    copy_option: bool,
    copy_active: bool,
    copy_base_generation: u64,
    rotate_option: bool,
    rotate_active: bool,
    first: PreciseField,
    second: PreciseField,
    mode: GuiPreciseMode,
    relative: bool,
    pinned: bool,
    auto_fade: bool,
    popup_open: bool,
    expanded_width: f32,
}
impl DockableWindow for PreciseInputBar {}
impl PreciseInputBar {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Precise Input", &self.open)
    }
    /// Toggle the toolbar from the Format panel.
    pub(crate) fn toggle(&mut self, ui: &Ui, size: [f32; 2]) {
        if crate::widget_abi::toggle_button(ui, "Precise Input", size, self.open.is_requested()) {
            self.toggle_visibility();
        }
    }
    pub(crate) fn toggle_icon(&mut self, ui: &Ui, icons: &crate::icons::GuiRibbonIcons) {
        self.toggle_with_icon(ui, || {
            icons.button(
                ui,
                "Precise Input",
                crate::icons::IconGlyph::PreciseInput,
                icons.appearance.cell(3).1,
            )
        });
    }
    pub(crate) fn toggle_flyout(&mut self, ui: &Ui, icons: &crate::icons::GuiRibbonIcons) {
        self.toggle_with_icon(ui, || {
            icons.flyout_button(ui, "Precise Input", crate::icons::IconGlyph::PreciseInput)
        });
    }
    fn toggle_with_icon(&mut self, ui: &Ui, button: impl FnOnce() -> bool) {
        let lit = ui.style_color(StyleColor::ButtonActive);
        let _highlight = self
            .open
            .is_requested()
            .then(|| ui.push_style_color(StyleColor::Button, lit));
        if button() {
            self.toggle_visibility();
        }
    }
    pub(crate) fn sync_move_context(&mut self, active: bool) {
        if active && !self.move_active {
            self.move_option = self.open.is_requested();
        }
        self.move_active = active;
    }
    pub(crate) fn move_option(&self) -> bool {
        self.move_option
    }
    pub(crate) fn set_move_option(&mut self, enabled: bool) {
        self.move_option = enabled;
        self.open.set_open(enabled);
    }
    pub(crate) fn sync_copy_context(&mut self, status: Option<crate::GuiSketchCopyStatus>) {
        let Some(status) = status else {
            self.copy_active = false;
            return;
        };
        if !self.copy_active {
            if self.open.is_requested() {
                self.copy_option = true;
            } else {
                self.open.set_open(self.copy_option);
            }
            self.copy_base_generation = status.base_generation;
            self.copy_active = true;
        } else if status.base_generation != self.copy_base_generation {
            self.copy_base_generation = status.base_generation;
            if status.stage == crate::GuiSketchCopyStage::Target {
                self.set_reference(true);
            }
        }
    }
    pub(crate) fn copy_option(&self) -> bool {
        self.copy_option
    }
    pub(crate) fn set_copy_option(&mut self, enabled: bool) {
        self.copy_option = enabled;
        self.open.set_open(enabled);
    }
    pub(crate) fn sync_rotate_context(&mut self, status: Option<&crate::GuiSketchRotateStatus>) {
        let Some(_status) = status else {
            self.rotate_active = false;
            return;
        };
        if !self.rotate_active {
            if self.open.is_requested() {
                self.rotate_option = true;
            } else {
                self.open.set_open(self.rotate_option);
            }
            self.rotate_active = true;
        }
    }
    pub(crate) fn rotate_option(&self) -> bool {
        self.rotate_option
    }
    pub(crate) fn set_rotate_option(&mut self, enabled: bool) {
        self.rotate_option = enabled;
        self.open.set_open(enabled);
    }
    fn toggle_visibility(&mut self) {
        self.open.set_open(!self.open.is_requested());
        if self.move_active {
            self.move_option = self.open.is_requested();
        }
        if self.copy_active {
            self.copy_option = self.open.is_requested();
        }
        if self.rotate_active {
            self.rotate_option = self.open.is_requested();
        }
    }
    /// Draw while open and a command takes points; a command that ends drops what was typed.
    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.open.set_suspended(state.precise_target.is_none());
    }
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(target) = state.precise_target.as_ref() else {
            self.first = PreciseField::default();
            self.second = PreciseField::default();
            self.popup_open = false;
            return;
        };
        if !self.open.is_open() {
            return;
        }
        draw_triad(ui, target, self.relative);
        let [width, _] = ui.io().display_size;
        let mut open = self.open.is_open();
        crate::widget_abi::window_position(ui, [width * 0.5, 200.], imgui::Condition::FirstUseEver);
        let window =
            Self::dockable_window(ui, "Precise Input", &mut open).flags(self.window_flags());
        let window = if self.auto_fade && self.expanded_width > 0. {
            window.size_constraints([self.expanded_width, 0.], [f32::MAX, f32::MAX])
        } else {
            window
        };
        window.build(|| {
            if !self.auto_fade {
                self.expanded_width = ui.window_size()[0];
            }
            let hovered = ui.is_window_hovered_with_flags(
                WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM,
            );
            let expanded = self.show_full_controls(hovered);
            self.popup_open = false;
            if expanded {
                self.reference_control(ui);
                ui.same_line();
                self.mode_control(ui);
                ui.same_line();
            }
            self.fields(ui, target, actions);
            if expanded {
                if !crate::widget_abi::window_is_docked(ui) || ui.content_region_avail()[0] >= 540.
                {
                    ui.same_line_with_spacing(0., 12.);
                }
                self.expanded_controls(ui, target, actions);
            }
        });
        if !open {
            self.open.set_open(false);
            if self.copy_active {
                self.copy_option = false;
            }
            if self.rotate_active {
                actions.push(GuiShellAction::SketchRotate(
                    crate::GuiSketchRotateAction::ConfirmPreciseCenter,
                ));
            }
        }
    }
    fn show_full_controls(&self, hovered: bool) -> bool {
        !self.auto_fade || hovered || self.popup_open || self.first.active || self.second.active
    }
    fn expanded_controls(
        &mut self,
        ui: &Ui,
        target: &GuiPreciseTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if triad_controls(ui, actions) {
            self.first = PreciseField::default();
            self.second = PreciseField::default();
        }
        ui.same_line();
        self.options(ui, actions);
        let second_unit = if self.mode == GuiPreciseMode::XAndY {
            &target.units[0]
        } else {
            &target.units[1]
        };
        ui.text_disabled(format!("{} / {}", target.units[0], second_unit));
    }
    fn window_flags(&self) -> WindowFlags {
        let mut flags = WindowFlags::ALWAYS_AUTO_RESIZE
            | WindowFlags::NO_COLLAPSE
            | WindowFlags::NO_FOCUS_ON_APPEARING;
        if self.pinned {
            flags |= WindowFlags::NO_MOVE;
        }
        flags
    }
    fn fields(
        &mut self,
        ui: &Ui,
        target: &crate::GuiPreciseTarget,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let pointer = if self.relative {
            &target.relative_pointer
        } else {
            &target.pointer
        }
        .as_ref()
        .filter(|_| self.mode == GuiPreciseMode::XAndY);
        self.first.follow(pointer.map(|values| &values[0]));
        self.second.follow(pointer.map(|values| &values[1]));
        let [first_label, second_label] = self.mode.field_labels();
        let first = coordinate_field(ui, first_label, &mut self.first);
        ui.same_line_with_spacing(0., 12.);
        let second = coordinate_field(ui, second_label, &mut self.second);
        if (first || second) && valid_number(&self.first.text) && valid_number(&self.second.text) {
            let (first_val, second_val) = if self.rotate_active {
                (self.first.text.clone(), self.second.text.clone())
            } else {
                self.first.typed = false;
                self.second.typed = false;
                (
                    std::mem::take(&mut self.first.text),
                    std::mem::take(&mut self.second.text),
                )
            };
            actions.push(GuiShellAction::PrecisePoint(GuiPrecisePoint {
                first: first_val,
                second: second_val,
                mode: self.mode,
                relative: self.relative,
            }));
        }
    }
    fn reference_control(&mut self, ui: &Ui) {
        if ui.button(if self.relative { "Rel" } else { "Abs" }) {
            ui.open_popup(REFERENCE);
        }
        let Some(_list) = ui.begin_popup(REFERENCE) else {
            return;
        };
        self.popup_open = true;
        if ui
            .menu_item_config("Relative")
            .selected(self.relative)
            .build()
        {
            self.set_reference(true);
        }
        if ui
            .menu_item_config("Absolute")
            .selected(!self.relative)
            .build()
        {
            self.set_reference(false);
        }
    }
    fn set_reference(&mut self, relative: bool) {
        if self.relative == relative {
            return;
        }
        self.relative = relative;
        self.first = PreciseField::default();
        self.second = PreciseField::default();
    }
    fn mode_control(&mut self, ui: &Ui) {
        if ui.button("Mode") {
            ui.open_popup(MODES);
        }
        let Some(_list) = ui.begin_popup(MODES) else {
            return;
        };
        self.popup_open = true;
        for mode in GuiPreciseMode::ALL {
            if ui
                .menu_item_config(mode.label())
                .selected(self.mode == mode)
                .build()
            {
                self.mode = mode;
                self.first = PreciseField::default();
                self.second = PreciseField::default();
            }
        }
    }
    fn options(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if ui.button("...##precise-input-options-button") {
            ui.open_popup(OPTIONS);
        }
        let Some(_menu) = ui.begin_popup(OPTIONS) else {
            return;
        };
        self.popup_open = true;
        if ui
            .menu_item_config("Pin Mini-Toolbar Position")
            .selected(self.pinned)
            .build()
        {
            self.pinned = !self.pinned;
        }
        if ui
            .menu_item_config("Auto Fade")
            .selected(self.auto_fade)
            .build()
        {
            self.auto_fade = !self.auto_fade;
        }
        if ui.menu_item("Close") {
            self.open.set_open(false);
            if self.copy_active {
                self.copy_option = false;
            }
            if self.rotate_active {
                actions.push(GuiShellAction::SketchRotate(
                    crate::GuiSketchRotateAction::ConfirmPreciseCenter,
                ));
            }
        }
    }
}
fn triad_controls(ui: &Ui, actions: &mut Vec<GuiShellAction>) -> bool {
    if ui.button("Reposition Triad") {
        actions.push(GuiShellAction::PreciseTriad(GuiTriadCommand::Reposition));
    }
    ui.same_line();
    if ui.button("Reset to Origin") {
        actions.push(GuiShellAction::PreciseTriad(GuiTriadCommand::ResetToOrigin));
        return true;
    }
    false
}
fn draw_triad(ui: &Ui, target: &GuiPreciseTarget, relative: bool) {
    let Some([origin, x_tip, y_tip]) = target.displayed_triad(relative) else {
        return;
    };
    let scale = ui.io().display_framebuffer_scale;
    let at = |pixel: [i32; 2]| [pixel[0] as f32 / scale[0], pixel[1] as f32 / scale[1]];
    let color = ui.style_color(StyleColor::Text);
    let list = ui.get_background_draw_list();
    for tip in [x_tip, y_tip] {
        list.add_line(at(origin), at(tip), color).build();
    }
}
fn coordinate_field(ui: &Ui, label: &str, field: &mut PreciseField) -> bool {
    let invalid = !field.text.is_empty() && !valid_number(&field.text);
    let _red = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    ui.set_next_item_width(FIELD_WIDTH);
    let accepted = ui
        .input_text(label, &mut field.text)
        .auto_select_all(true)
        .enter_returns_true(true)
        .build();
    field.active = ui.is_item_active();
    field.typed |= ui.is_item_edited();
    accepted
}
/// A coordinate is a plain number here; an empty field is not yet an answer.
pub(crate) fn valid_number(text: &str) -> bool {
    text.trim().parse::<f64>().is_ok_and(f64::is_finite)
}

#[cfg(test)]
#[path = "unit_tests.rs"]
mod tests;
