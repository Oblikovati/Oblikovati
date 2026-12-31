// SPDX-License-Identifier: GPL-2.0-only
//! The window Application Options, with the pages General and Sketch.
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::ui_scale::ui_semibold_font;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::UiScaleOptions;

#[derive(Default)]
pub(crate) struct GuiScalePreferences {
    open: crate::dockable_lifecycle::DockableState,
    part_draft: crate::part_options_ui::PartOptionsDraft,
    prompts_draft: crate::prompts_options_ui::PromptsOptionsDraft,
    sketch_draft: crate::sketch_options_ui::SketchOptionsDraft,
    /// The user applied edits; Cancel can then take nothing back, and its name is Close.
    applied: bool,
    /// The key of Apply was pressed. The next frame uses it as a click.
    apply_key: bool,
    #[cfg(test)]
    pub(crate) scale_200_bounds: Option<[[f32; 2]; 2]>,
}
impl DockableWindow for GuiScalePreferences {}
impl GuiScalePreferences {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Application Options", &self.open)
    }
    /// Open the scale panel; example: the File menu's Options entry.
    pub(crate) fn request(&mut self) {
        self.open.set_open(true);
    }
    pub(crate) fn validate_constraint_settings(
        &self,
        _action: &GuiShellAction,
    ) -> Result<(), String> {
        Ok(())
    }
    pub(crate) fn acknowledge_constraint_settings(
        &mut self,
        _action: &GuiShellAction,
        _active_document: Option<u64>,
        _result: Result<(), String>,
    ) {
    }
    pub(crate) fn sync_before_docking(&mut self, _state: &GuiCommandState, _home_active: bool) {}
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        _home: bool,
        _icons: &crate::icons::GuiRibbonIcons,
    ) {
        let Some(options) = state.ui_scale.filter(|_| self.open.is_open()) else {
            return self.clear_drafts();
        };
        preference_geometry(ui);
        let mut open = self.open.is_open();
        let close = Self::dockable_window(ui, "Application Options", &mut open)
            .without_scroll()
            .build(|| self.draw_options_contents(ui, state, options, actions));
        if close.unwrap_or(false) || !open {
            self.close_options();
        }
    }

    /// Close the open window, or first the settings window above it; false when it is not open.
    pub(crate) fn dismiss(&mut self) -> bool {
        if self.sketch_draft.takes_escape() {
            return true;
        }
        let was_open = self.open.is_open();
        self.close_options();
        was_open
    }

    /// Press Apply with its key; false when the window is not open.
    pub(crate) fn press_apply(&mut self) -> bool {
        self.apply_key = self.open.is_open();
        self.apply_key
    }

    fn close_options(&mut self) {
        self.open.set_open(false);
        self.clear_drafts();
    }

    fn clear_drafts(&mut self) {
        self.part_draft.clear();
        self.prompts_draft.clear();
        self.sketch_draft.clear();
        self.applied = false;
        self.apply_key = false;
    }

    fn draw_options_contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        self.draw_options_body(ui, state, options, actions);
        ui.separator();
        ui.dummy([0., 2.]);
        let closed = self.draw_options_footer(ui, state, actions);
        let esc = ui
            .is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS)
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        closed || esc && !self.sketch_draft.escape_is_used()
    }

    fn draw_options_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let flags = imgui::WindowFlags::empty();
        let body = crate::widget_abi::child_region(
            ui,
            "##application-options-body",
            [0., -48.],
            0.,
            flags,
        );
        if body.visible {
            self.draw_options_pages(ui, state, options, actions);
        }
    }

    fn draw_options_pages(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_pages) = ui.tab_bar("##application-options-pages") else {
            return;
        };
        if let Some(_page) = ui.page_tab("General##options-general") {
            self.draw_options_body_items(ui, state, options, actions);
        }
        if let Some(_page) = ui.page_tab("Sketch##options-sketch") {
            self.sketch_draft.draw(ui, state, actions);
        }
    }

    fn draw_options_body_items(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        options: UiScaleOptions,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_options_heading(ui, "UI");
        ui.colored_text(crate::theme::text_secondary(ui), "Text size");
        scale_choices(
            ui,
            options,
            actions,
            #[cfg(test)]
            &mut self.scale_200_bounds,
        );
        self.part_draft.draw(ui, state.part_options);
        self.prompts_draft.draw(ui, state.prompts);
    }

    fn draw_options_footer(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let dirty = self.part_draft.has_changes(state.part_options)
            || self.prompts_draft.has_changes(state.prompts)
            || self.sketch_draft.has_changes(state);
        let conflict = self.part_draft.has_conflict(state.part_options)
            || self.sketch_draft.has_conflict(state);
        let mut close = false;
        if crate::theme::property_accept(ui, !conflict) {
            self.apply_drafts(state, actions);
            close = true;
        }
        self.draw_apply_button(ui, state, actions, !dirty || conflict);
        close || self.draw_cancel_button(ui, dirty)
    }

    fn apply_drafts(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.part_draft.apply(state.part_options, actions);
        self.prompts_draft.apply(state.prompts, actions);
        self.sketch_draft.apply(state, actions);
    }

    fn draw_apply_button(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        disabled: bool,
    ) {
        ui.same_line_with_spacing(0., 6.);
        let _disabled = ui.begin_disabled(disabled);
        // A disabled button also ignores its key.
        let by_key = std::mem::take(&mut self.apply_key) && !disabled;
        if crate::theme::secondary_button(ui, "Apply", [68., 28.]) || by_key {
            self.apply_drafts(state, actions);
            self.applied = true;
        }
    }

    fn draw_cancel_button(&mut self, ui: &Ui, dirty: bool) -> bool {
        ui.same_line_with_spacing(0., 6.);
        let cancel = match self.applied && !dirty {
            true => crate::theme::secondary_button(ui, "Close", [68., 28.]),
            false => crate::theme::property_cancel(ui),
        };
        if cancel {
            self.clear_drafts();
        }
        cancel
    }
}
fn preference_geometry(ui: &Ui) {
    let [width, height] = ui.io().display_size;
    let size = [
        (width - 32.).clamp(1., 420.),
        (height - 32.).clamp(1., 660.),
    ];
    GuiScalePreferences::fit_dockable(
        ui,
        "Application Options",
        [(width - size[0]) * 0.5, (height - size[1]) * 0.5],
        size,
    );
}
fn draw_options_heading(ui: &Ui, title: &str) {
    {
        let _semi = ui_semibold_font(ui);
        ui.plain_text(title);
    }
    ui.separator();
}
fn scale_choices(
    ui: &Ui,
    options: UiScaleOptions,
    actions: &mut Vec<GuiShellAction>,
    #[cfg(test)] scale_200_bounds: &mut Option<[[f32; 2]; 2]>,
) {
    if ui.radio_row("Automatic", options.saved_font().is_none()) {
        actions.push(GuiShellAction::SetUiScale(options.with_automatic_font()));
    }
    for percent in [75_u16, 100, 125, 150, 175, 200] {
        scale_percent_row(
            ui,
            options,
            percent,
            actions,
            #[cfg(test)]
            scale_200_bounds,
        );
    }
}

fn scale_percent_row(
    ui: &Ui,
    options: UiScaleOptions,
    percent: u16,
    actions: &mut Vec<GuiShellAction>,
    #[cfg(test)] scale_200_bounds: &mut Option<[[f32; 2]; 2]>,
) {
    let scale = f32::from(percent) / 100.;
    let chosen = ui.radio_row(format!("{percent}%"), options.saved_font() == Some(scale));
    #[cfg(test)]
    if percent == 200 {
        *scale_200_bounds = Some([ui.item_rect_min(), ui.item_rect_max()]);
    }
    if chosen && let Ok(updated) = UiScaleOptions::new(scale, options.icon()) {
        actions.push(GuiShellAction::SetUiScale(updated));
    }
}
