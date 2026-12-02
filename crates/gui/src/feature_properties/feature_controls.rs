// SPDX-License-Identifier: GPL-2.0-only
//! Shared controls, footers, and transient modals for Part feature Properties dialogs.

use crate::widget_abi;
use imgui::Ui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FooterAction {
    None,
    Commit,
    Apply,
    Cancel,
}

/// Draw a two-button toggle row sharing available width.
pub(crate) fn draw_two_way_toggle<T: Copy + PartialEq>(
    ui: &Ui,
    value: &mut T,
    first: (&str, T),
    second: (&str, T),
) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 4.0) * 0.5).floor().max(56.0);
    if toggle_button(ui, first.0, *value == first.1, false, [btn_w, 22.0]) {
        *value = first.1;
    }
    ui.same_line_with_spacing(0.0, 4.0);
    if toggle_button(ui, second.0, *value == second.1, false, [btn_w, 22.0]) {
        *value = second.1;
    }
}

/// Draw a labeled distance input with red error border and `!` badge when invalid.
pub(crate) fn draw_validated_distance_input(ui: &Ui, id: &str, text: &mut String, valid: bool) {
    crate::theme::property_label(ui, "Distance");
    let field_w = (ui.content_region_avail()[0] - if valid { 0.0 } else { 20.0 }).max(80.0);
    let border_color = (!valid).then(|| {
        widget_abi::push_style_color(
            ui,
            imgui::StyleColor::Border,
            crate::theme::error_accent(ui),
        )
    });
    let border_w = (!valid).then(|| ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.5)));
    ui.set_next_item_width(field_w);
    ui.input_text(id, text).build();
    drop(border_w);
    drop(border_color);
    if !valid {
        crate::feature_properties::draw_error_badge(ui, "Invalid distance");
    }
}

/// Draw the Properties footer with separate OK and `+` (Apply) enablement and custom `+` label.
pub(crate) fn draw_ok_cancel_apply_footer(
    ui: &Ui,
    can_ok: bool,
    can_apply: bool,
    enter_commit: bool,
    escape_blocked: bool,
    plus_label: &str,
) -> FooterAction {
    let ok_clicked = crate::theme::property_accept(ui, can_ok);
    if ok_clicked || (enter_commit && can_ok) {
        return FooterAction::Commit;
    }
    ui.same_line_with_spacing(0.0, 6.0);
    if crate::theme::property_cancel(ui)
        || (!escape_blocked
            && ui.is_window_focused()
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
    {
        return FooterAction::Cancel;
    }
    let plus_w = 28.0;
    let right = ui.window_content_region_max()[0] - plus_w;
    if right > ui.cursor_pos()[0] + 6.0 {
        ui.same_line_with_spacing(0.0, 0.0);
        ui.set_cursor_pos([right, ui.cursor_pos()[1]]);
    } else {
        ui.same_line_with_spacing(0.0, 6.0);
    }
    let _disabled = ui.begin_disabled(!can_apply);
    if widget_abi::button(ui, plus_label, [plus_w, 0.0]) && can_apply {
        return FooterAction::Apply;
    }
    FooterAction::None
}

/// Draw OK / Cancel / `+` footer and dispatch commit or record edit failure.
/// Returns `true` when Cancel/Escape was triggered (caller should call `self.close(actions)`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_commit_footer<R: Clone>(
    ui: &Ui,
    ready_request: Option<R>,
    failed_edit_cause: Option<String>,
    submitted: &mut Option<R>,
    reopen_after_commit: &mut bool,
    mut on_failed_edit: impl FnMut(String),
    (enter_commit, escape_blocked, plus_label): (bool, bool, &str),
    actions: &mut Vec<crate::GuiShellAction>,
    make_commit: impl FnOnce(R) -> crate::GuiShellAction,
) -> bool {
    let can_ok = ready_request.is_some() || failed_edit_cause.is_some();
    match draw_ok_cancel_apply_footer(
        ui,
        can_ok,
        ready_request.is_some(),
        enter_commit,
        escape_blocked,
        plus_label,
    ) {
        FooterAction::Commit => {
            if let Some(cause) = failed_edit_cause.filter(|_| ready_request.is_none()) {
                on_failed_edit(cause);
            } else if let Some(req) = ready_request {
                *submitted = Some(req.clone());
                *reopen_after_commit = false;
                actions.push(make_commit(req));
            }
            false
        }
        FooterAction::Apply => {
            if let Some(req) = ready_request {
                *submitted = Some(req.clone());
                *reopen_after_commit = true;
                actions.push(make_commit(req));
            }
            false
        }
        FooterAction::Cancel => true,
        FooterAction::None => false,
    }
}

/// Draw `[OK] [Apply] [Cancel]` footer (used by Boundary Patch, Ruled Surface, Fit Mesh Face, etc.).
pub(crate) fn draw_ok_apply_cancel_footer(
    ui: &Ui,
    can_commit: bool,
    apply_label: &str,
    apply_width: f32,
    escape_pressed: bool,
) -> FooterAction {
    if crate::theme::property_accept(ui, can_commit) && can_commit {
        return FooterAction::Commit;
    }
    ui.same_line_with_spacing(0.0, 6.0);
    let apply = {
        let _disabled = ui.begin_disabled(!can_commit);
        widget_abi::button(ui, apply_label, [apply_width, 0.0])
    };
    if apply && can_commit {
        return FooterAction::Apply;
    }
    ui.same_line_with_spacing(0.0, 6.0);
    if crate::theme::property_cancel(ui) || escape_pressed {
        return FooterAction::Cancel;
    }
    FooterAction::None
}

pub(crate) fn toggle_button(
    ui: &Ui,
    label: &str,
    selected: bool,
    invalid: bool,
    size: [f32; 2],
) -> bool {
    let color = if invalid {
        Some(widget_abi::push_style_color(
            ui,
            imgui::StyleColor::Button,
            [0.72, 0.20, 0.20, 1.0],
        ))
    } else if selected {
        Some(widget_abi::push_style_color(
            ui,
            imgui::StyleColor::Button,
            [0.26, 0.36, 0.68, 1.0],
        ))
    } else {
        None
    };
    let clicked = widget_abi::button(ui, label, size);
    drop(color);
    clicked
}

/// Draw OK / Apply / Cancel footer and execute standard commit / apply / cancel actions.
/// Returns `true` when Cancel was triggered (caller should call `self.close(actions)`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_ok_apply_cancel_footer<Req: Clone>(
    ui: &Ui,
    ready_request: Option<Req>,
    apply_label: &str,
    apply_width: f32,
    escape: bool,
    submitted: &mut Option<Req>,
    reopen_after_commit: &mut bool,
    actions: &mut Vec<crate::GuiShellAction>,
    mut before_commit: impl FnMut(),
    make_commit: impl FnOnce(Req) -> crate::GuiShellAction,
) -> bool {
    match draw_ok_apply_cancel_footer(
        ui,
        ready_request.is_some(),
        apply_label,
        apply_width,
        escape,
    ) {
        FooterAction::Commit => {
            if let Some(req) = ready_request {
                before_commit();
                *submitted = Some(req.clone());
                *reopen_after_commit = false;
                actions.push(make_commit(req));
            }
            false
        }
        FooterAction::Apply => {
            if let Some(req) = ready_request {
                before_commit();
                *submitted = Some(req.clone());
                *reopen_after_commit = true;
                actions.push(make_commit(req));
            }
            false
        }
        FooterAction::Cancel => true,
        FooterAction::None => false,
    }
}

pub(crate) fn draw_combo_row(
    ui: &Ui,
    label: &str,
    id: &str,
    current: &mut String,
    items: &[&str],
) -> bool {
    crate::theme::property_label(ui, label);
    let mut changed = false;
    if let Some(_combo) = ui.begin_combo(id, current.as_str()) {
        for &item in items {
            if widget_abi::selectable(ui, item, current == item, false) {
                *current = item.to_owned();
                changed = true;
            }
        }
    }
    changed
}

pub(crate) fn numeric_row(ui: &Ui, label: &str, value: &mut String, invalid: bool) -> bool {
    crate::theme::property_label(ui, label);
    let _id = ui.push_id(label);
    let _numeric = crate::ui_scale::numeric_font(ui);
    let _outline = ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.0));
    let _border = invalid.then(|| {
        widget_abi::push_style_color(ui, imgui::StyleColor::Border, [0.88, 0.25, 0.25, 1.0])
    });
    ui.input_text("##value", value)
        .enter_returns_true(true)
        .build()
}

/// Shared transient prerequisite-notice and failed-edit modals (used by Mark, Thread, etc.).
#[derive(Default)]
pub(crate) struct FeatureEditModals {
    notice: Option<&'static str>,
    notice_open: bool,
    edit_failed: Option<String>,
    edit_failed_open: bool,
}

impl FeatureEditModals {
    pub(crate) fn reset(&mut self) {
        self.notice = None;
        self.notice_open = false;
        self.edit_failed = None;
        self.edit_failed_open = false;
    }

    pub(crate) fn show_notice(&mut self, message: &'static str) {
        self.notice = Some(message);
    }

    pub(crate) fn show_edit_failed(&mut self, message: String) {
        self.edit_failed = Some(message);
    }

    pub(crate) fn any_active(&self) -> bool {
        self.notice.is_some() || self.edit_failed.is_some()
    }

    /// Draw active modals; returns `true` when the user cancels out of a failed edit.
    pub(crate) fn draw(&mut self, ui: &Ui, notice_title: &str, edit_failed_title: &str) -> bool {
        self.draw_notice(ui, notice_title);
        self.draw_edit_failed(ui, edit_failed_title)
    }

    fn draw_notice(&mut self, ui: &Ui, title: &str) {
        if self.notice.is_some() && !self.notice_open {
            ui.open_popup(title);
        }
        self.notice_open = self.notice.is_some();
        let Some(_popup) = ui
            .modal_popup_config(title)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        let Some(message) = self.notice else {
            ui.close_current_popup();
            return;
        };
        ui.text_wrapped(message);
        ui.spacing();
        if widget_abi::button(ui, "OK", [64., 28.])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            self.notice = None;
            self.notice_open = false;
            ui.close_current_popup();
        }
    }

    fn draw_edit_failed(&mut self, ui: &Ui, title: &str) -> bool {
        if self.edit_failed.is_some() && !self.edit_failed_open {
            ui.open_popup(title);
        }
        self.edit_failed_open = self.edit_failed.is_some();
        let Some(_popup) = ui
            .modal_popup_config(title)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return false;
        };
        let Some(message) = self.edit_failed.clone() else {
            ui.close_current_popup();
            return false;
        };
        ui.text(title);
        if !message.is_empty() {
            ui.text_wrapped(&message);
        }
        ui.spacing();
        let edit = widget_abi::button(ui, "Edit", [64., 28.]);
        ui.same_line_with_spacing(0., 8.);
        let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if edit || cancel {
            self.edit_failed = None;
            self.edit_failed_open = false;
            ui.close_current_popup();
        }
        cancel
    }

    pub(crate) fn draw_range_warning_modal(
        ui: &Ui,
        title: &str,
        warning: &mut Option<String>,
        open: &mut bool,
    ) {
        if warning.is_some() && !*open {
            ui.open_popup(title);
        }
        *open = warning.is_some();
        let Some(_popup) = ui
            .modal_popup_config(title)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        let Some(message) = warning.clone() else {
            ui.close_current_popup();
            return;
        };
        ui.text("The expression is out of the expected range.");
        if !message.is_empty() && !message.contains("out of the expected range") {
            ui.text_wrapped(&message);
        }
        ui.spacing();
        if widget_abi::button(ui, "OK", [64., 28.])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        {
            *warning = None;
            *open = false;
            ui.close_current_popup();
        }
    }
}
