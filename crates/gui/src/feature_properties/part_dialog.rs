// SPDX-License-Identifier: GPL-2.0-only
//! Shared lifecycle, window chrome, and edit-failure modal helpers for Part feature Properties dialogs.

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState};
use imgui::Ui;
use oblikovati_foundation::DatumFeatureId as FeatureId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartDialogSync {
    Keep,
    Close,
    CommittedClose,
    CommittedReopen,
}

pub(crate) fn check_part_dialog_sync(
    document: Option<u64>,
    state: &GuiCommandState,
    submitted_generation: Option<u64>,
    reopen_after_commit: bool,
) -> PartDialogSync {
    if document.is_some()
        && (document != state.document || state.authoring != GuiAuthoringContext::Part)
    {
        return PartDialogSync::Close;
    }
    if let Some(gen_id) = submitted_generation
        && state.document_generation != Some(gen_id)
    {
        return if reopen_after_commit {
            PartDialogSync::CommittedReopen
        } else {
            PartDialogSync::CommittedClose
        };
    }
    PartDialogSync::Keep
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_part_properties_window<W: DockableWindow>(
    ui: &Ui,
    (area, icons): (WorkspaceArea, &GuiRibbonIcons),
    window_title: &str,
    header_title: &str,
    adv_popup_id: &str,
    (width, max_h, min_h): (f32, f32, f32),
    presets_shown: &mut bool,
    preview_hidden: &mut bool,
    body: impl FnOnce(&Ui),
) -> bool {
    let height = max_h.min((area.bottom - area.top) - 16.0).max(min_h);
    widget_abi::fit_viewport_properties(ui, window_title, area, [width, height]);
    let _border = crate::theme::property_window_border(ui);
    let mut open = true;
    W::dockable_window(ui, window_title, &mut open).build(|| {
        crate::theme::floating_property_shadow(ui);
        let header = draw_properties_header(
            ui,
            icons,
            header_title,
            adv_popup_id,
            presets_shown,
            Some((*preview_hidden, true)),
            |_| {},
        );
        if header.toggle_preview {
            *preview_hidden = !*preview_hidden;
        }
        ui.separator();
        body(ui);
    });
    open
}

pub(crate) struct PartPanelSpec<'a> {
    pub title: &'a str,
    pub window_title: &'a str,
    pub adv_popup_id: &'a str,
    pub body_id: &'a str,
    pub size: (f32, f32, f32),
    pub min_body_h: f32,
    pub preset_key: &'a str,
    pub default_label: &'a str,
    pub popup_title: &'a str,
}

pub(crate) trait PartPresetPanel: DockableWindow + Sized {
    type Preset: Clone + PartialEq;
    type BodyOut;

    fn presets(&mut self) -> &mut crate::feature_properties::SessionPresets<Self::Preset>;
    fn current_preset(&self) -> Self::Preset;
    fn apply_preset(&mut self, preset: Self::Preset, actions: &mut Vec<crate::GuiShellAction>);
    fn preview_hidden(&self) -> bool;
    fn set_preview_hidden(&mut self, hidden: bool);
    fn draw_panel_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<crate::GuiShellAction>,
    ) -> Self::BodyOut;
    fn finish_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        out: Self::BodyOut,
        popup_active: bool,
        actions: &mut Vec<crate::GuiShellAction>,
    );
}

/// Draw a full standard Part Properties panel with header, preview eye, session presets,
/// scrollable body, and footer callback. Returns `false` if the user closed the window.
pub(crate) fn run_part_preset_window<D: PartPresetPanel>(
    dialog: &mut D,
    ui: &Ui,
    state: &GuiCommandState,
    (area, icons): (WorkspaceArea, &GuiRibbonIcons),
    spec: &PartPanelSpec<'_>,
    actions: &mut Vec<crate::GuiShellAction>,
) -> bool {
    let mut presets_shown = dialog.presets().shown;
    let preview_hidden = dialog.preview_hidden();
    let height = spec
        .size
        .1
        .min((area.bottom - area.top) - 16.0)
        .max(spec.size.2);
    widget_abi::fit_viewport_properties(ui, spec.window_title, area, [spec.size.0, height]);
    let _border = crate::theme::property_window_border(ui);
    let mut open = true;
    D::dockable_window(ui, spec.window_title, &mut open).build(|| {
        crate::theme::floating_property_shadow(ui);
        let header = draw_properties_header(
            ui,
            icons,
            spec.title,
            spec.adv_popup_id,
            &mut presets_shown,
            Some((preview_hidden, true)),
            |_| {},
        );
        dialog.presets().shown = presets_shown;
        if header.toggle_preview {
            dialog.set_preview_hidden(!preview_hidden);
        }
        let had_popup = dialog.presets().popup_open;
        let current = dialog.current_preset();
        if let Some(chosen) = dialog.presets().draw(
            ui,
            icons,
            spec.preset_key,
            spec.default_label,
            Some(current),
            spec.popup_title,
        ) {
            dialog.apply_preset(chosen, actions);
        }
        ui.separator();
        let mut body_out = None;
        draw_scrollable_body(ui, spec.body_id, 44.0, spec.min_body_h, || {
            body_out = Some(dialog.draw_panel_body(ui, state, actions));
        });
        let popup_active = had_popup || dialog.presets().popup_open;
        if let Some(out) = body_out {
            dialog.finish_panel(ui, state, out, popup_active, actions);
        }
    });
    dialog.presets().shown = presets_shown;
    open
}

/// Convenience wrapper for `run_part_preset_window` using conventional IDs/labels derived from `(title, slug)`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_standard_part_preset_window<D: PartPresetPanel>(
    dialog: &mut D,
    ui: &Ui,
    state: &GuiCommandState,
    ctx: (WorkspaceArea, &GuiRibbonIcons),
    title: &str,
    slug: &str,
    size: (f32, f32, f32),
    min_body_h: f32,
    actions: &mut Vec<crate::GuiShellAction>,
) -> bool {
    let adv_popup_id = format!("##{slug}-adv");
    let body_id = format!("##{slug}-body");
    let default_label = format!("New {title} Default");
    let popup_title = format!("{title} Preset");
    let spec = PartPanelSpec {
        title,
        window_title: title,
        adv_popup_id: &adv_popup_id,
        body_id: &body_id,
        size,
        min_body_h,
        preset_key: slug,
        default_label: &default_label,
        popup_title: &popup_title,
    };
    run_part_preset_window(dialog, ui, state, ctx, &spec, actions)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SimplePanelOutcome {
    Keep,
    Commit,
    Cancel,
}

/// Draw a standard simple Part Properties panel (header + preview eye + scrollable body + OK/Cancel footer).
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_simple_part_properties_panel<W: DockableWindow>(
    ui: &Ui,
    state: &GuiCommandState,
    (area, icons): (WorkspaceArea, &GuiRibbonIcons),
    name: &str,
    slug: &str,
    size: [f32; 2],
    min_body_h: f32,
    feature: Option<oblikovati_foundation::DatumFeatureId>,
    presets_shown: &mut bool,
    preview_hidden: &mut bool,
    popup_was_open: &mut bool,
    ready: bool,
    preview_error: Option<&str>,
    draw_body: impl FnOnce(&Ui),
) -> SimplePanelOutcome {
    if !*popup_was_open && ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        return SimplePanelOutcome::Cancel;
    }
    let mut keep_open = true;
    let mut cancel = false;
    let mut commit = false;
    let title = match feature {
        Some(id) => state
            .browser
            .as_ref()
            .and_then(|browser| browser.features.iter().find(|row| row.id == id))
            .map(|row| format!("{name}: {}", row.name))
            .unwrap_or_else(|| name.into()),
        None => name.into(),
    };
    let adv_id = format!("##{slug}-advanced-settings");
    let body_id = format!("##{slug}-body");
    widget_abi::fit_viewport_properties(ui, name, area, size);
    let _border = crate::theme::property_window_border(ui);
    W::dockable_window(ui, name, &mut keep_open).build(|| {
        crate::theme::floating_property_shadow(ui);
        let header = draw_properties_header(
            ui,
            icons,
            &title,
            &adv_id,
            presets_shown,
            Some((*preview_hidden, ready || *preview_hidden)),
            |_| {},
        );
        if header.toggle_preview {
            *preview_hidden = !*preview_hidden;
        }
        draw_scrollable_body(ui, &body_id, 44.0, min_body_h, || {
            draw_body(ui);
            if let Some(error) = preview_error {
                ui.spacing();
                ui.text_wrapped(error);
            }
        });
        let footer = crate::feature_properties::draw_properties_footer(ui, ready);
        commit = footer.ok;
        cancel = footer.cancel;
    });
    *popup_was_open = widget_abi::any_popup_open(ui);
    if commit {
        SimplePanelOutcome::Commit
    } else if cancel || !keep_open {
        SimplePanelOutcome::Cancel
    } else {
        SimplePanelOutcome::Keep
    }
}

pub(crate) fn feature_selector_pill(
    ui: &Ui,
    label: &str,
    selected: bool,
    active: bool,
    size: [f32; 2],
) -> bool {
    let color = if active {
        [0.24, 0.44, 0.78, 1.0]
    } else if selected {
        [0.20, 0.34, 0.56, 1.0]
    } else {
        [0.28, 0.28, 0.31, 1.0]
    };
    let _bg = widget_abi::push_style_color(ui, imgui::StyleColor::Button, color);
    widget_abi::button(ui, label, size)
}

fn run_edit_error_popup(
    ui: &Ui,
    title: &str,
    edit_error: &mut Option<String>,
    edit_error_open: &mut bool,
    draw_content: impl FnOnce(&Ui, &str),
) -> bool {
    if edit_error.is_some() && !*edit_error_open {
        ui.open_popup(title);
    }
    *edit_error_open = edit_error.is_some();
    let Some(_popup) = ui
        .modal_popup_config(title)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return false;
    };
    let Some(cause) = edit_error.clone() else {
        ui.close_current_popup();
        return false;
    };
    draw_content(ui, &cause);
    ui.spacing();
    if widget_abi::button(ui, "Edit", [64.0, 28.0]) {
        *edit_error = None;
        *edit_error_open = false;
        ui.close_current_popup();
        return false;
    }
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [68.0, 28.0])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    if cancel {
        *edit_error = None;
        *edit_error_open = false;
        ui.close_current_popup();
        return true;
    }
    false
}

/// Draw a standard "Edit <Feature> failed" modal with collapsible "Details" and Edit / Cancel buttons.
/// Returns `true` if the user chose Cancel.
pub(crate) fn draw_edit_error_modal(
    ui: &Ui,
    title: &str,
    summary: &str,
    edit_error: &mut Option<String>,
    edit_error_open: &mut bool,
) -> bool {
    run_edit_error_popup(ui, title, edit_error, edit_error_open, |ui, cause| {
        ui.text(summary);
        if ui.collapsing_header("Details", imgui::TreeNodeFlags::empty()) {
            ui.text_wrapped(cause);
        }
    })
}

/// Draw the pattern-family Edit Failure modal with Part -> Feature tree node and Edit / Cancel buttons.
/// Returns `true` if the user chose Cancel.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_pattern_edit_failure_modal(
    ui: &Ui,
    state: &GuiCommandState,
    title: &str,
    heading: &str,
    editing: Option<FeatureId>,
    default_part_name: &str,
    default_feature_name: &str,
    edit_failure: &mut Option<String>,
    edit_failure_open: &mut bool,
) -> bool {
    run_edit_error_popup(ui, title, edit_failure, edit_failure_open, |ui, cause| {
        ui.text(heading);
        ui.dummy([380.0, 0.0]);
        ui.separator();
        let part_name = state
            .browser
            .as_ref()
            .map(|b| b.name.as_str())
            .filter(|name| !name.is_empty())
            .unwrap_or(default_part_name);
        let feature_name = editing
            .map(|id| feature_display_name(state, id))
            .unwrap_or_else(|| default_feature_name.to_string());
        if let Some(_part_node) = ui.tree_node_config(part_name).push()
            && let Some(_feat_node) = ui.tree_node_config(&feature_name).push()
        {
            let detail = if cause
                .to_ascii_lowercase()
                .contains("one or more feature occurrences failed to execute")
            {
                "One or more feature occurrences failed to execute."
            } else {
                cause
            };
            ui.text_wrapped(detail);
        }
    })
}

pub(crate) fn feature_display_name(state: &GuiCommandState, id: FeatureId) -> String {
    state
        .browser
        .as_ref()
        .and_then(|b| b.features.iter().find(|f| f.id == id))
        .map(|f| f.name.clone())
        .unwrap_or_else(|| format!("Feature{}", id.0))
}

pub(crate) fn draw_scrollable_body(
    ui: &Ui,
    child_id: &str,
    footer_h: f32,
    _min_h: f32,
    body: impl FnOnce(),
) {
    let body_h = (ui.content_region_avail()[1] - footer_h).max(24.0);
    ui.child_window(child_id).size([0.0, body_h]).build(body);
}

pub(crate) fn refresh_part_preview<R: Clone + PartialEq>(
    attempted: &mut Option<R>,
    candidate: Option<R>,
    state: &GuiCommandState,
    actions: &mut Vec<crate::GuiShellAction>,
    make_preview: impl Fn(R) -> crate::GuiShellAction,
    clear_action: impl FnOnce() -> crate::GuiShellAction,
) {
    let request = candidate.filter(|req| make_preview(req.clone()).dispatchable(state));
    if *attempted != request {
        *attempted = request.clone();
        match request {
            Some(req) => actions.push(make_preview(req)),
            None => actions.push(clear_action()),
        }
    }
}

pub(crate) fn parse_distance_cm(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, scale_to_cm) = if let Some(prefix) = lower.strip_suffix("mm") {
        (prefix.trim(), 0.1)
    } else if let Some(prefix) = lower.strip_suffix("cm") {
        (prefix.trim(), 1.0)
    } else if let Some(prefix) = lower.strip_suffix("in") {
        (prefix.trim(), 2.54)
    } else {
        (trimmed, 0.1)
    };
    let val = num_str.parse::<f64>().ok()?;
    val.is_finite().then_some(val * scale_to_cm)
}

pub(crate) fn format_mm_distance(cm: f64) -> String {
    let mm = cm * 10.0;
    if (mm - mm.round()).abs() < 1.0e-6 {
        format!("{} mm", mm.round() as i64)
    } else {
        let formatted = format!("{mm:.3}");
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed} mm")
    }
}
