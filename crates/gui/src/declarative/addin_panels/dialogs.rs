// SPDX-License-Identifier: GPL-2.0-only
//! The task panels and the modal dialogs of the add-ins (#4411).

use super::{
    pen::PanelPen,
    text_drafts::TextDrafts,
    windows::{draw_answer, draw_header, draw_help},
};
use crate::{DeclarativeGuiEvent, GuiAccessibleRole as Role, dockable_window::Window};
use imgui::{Condition, Key, Ui};
use oblikovati_api::{
    types::{MODAL_NAV_SIDEBAR, MODAL_NAV_TABS, MODAL_NAV_WIZARD},
    wire::{ModalDialogSpec, ModalPageSpec, TaskPanelSpec},
};
use oblikovati_command_core::CommandCatalog;
use oblikovati_command_core::{AddInModalAction, AddInPanelEvent};

/// The width that the contract gives for a task panel without a width.
const TASK_WIDTH: f32 = 280.;
const MODAL_SIZE: [f32; 2] = [560., 420.];
const SIDEBAR_WIDTH: f32 = 150.;

struct TaskPanelWindow;

/// A task panel floats over the model: the person selects objects while it is open.
pub(super) fn draw_task_panel(
    ui: &Ui,
    spec: &TaskPanelSpec,
    (commands, drafts): (Option<&CommandCatalog>, &mut TextDrafts),
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    let width = if spec.width_px > 0 {
        spec.width_px as f32
    } else {
        TASK_WIDTH
    };
    let [display_width, display_height] = ui.io().display_size;
    let place = [(display_width - width - 80.).max(0.), 140.];
    crate::widget_abi::window_position(ui, place, Condition::Appearing);
    crate::widget_abi::window_size(ui, [width, display_height * 0.5], Condition::Appearing);
    let title = format!("{}###addin-task-{}", spec.title, spec.id);
    let mut open = true;
    TaskPanelWindow::window(ui, title, &mut open).build(|| {
        crate::accessibility::record_current_window(ui, Role::Dialog, &spec.title);
        let mut pen = PanelPen {
            ui,
            panel: &spec.id,
            width: ui.content_region_avail()[0],
            drafts,
            out,
        };
        draw_header(&mut pen, spec.header_command_i_ds.as_deref(), commands);
        pen.draw_all(spec.controls.as_deref().unwrap_or_default());
        draw_task_answers(&mut pen, spec);
    });
    if !open {
        out.push(DeclarativeGuiEvent::AddInPanel(closed_task(spec, false)));
    }
}

fn closed_task(spec: &TaskPanelSpec, accepted: bool) -> AddInPanelEvent {
    AddInPanelEvent::TaskPanelClosed {
        panel: spec.id.clone(),
        accepted,
    }
}

fn draw_task_answers(pen: &mut PanelPen, spec: &TaskPanelSpec) {
    pen.ui.separator();
    if draw_answer(pen, named(&spec.ok_label, "OK"), !spec.ok_disabled) {
        pen.send(closed_task(spec, true));
    }
    if draw_answer(pen, named(&spec.cancel_label, "Cancel"), true) {
        pen.send(closed_task(spec, false));
    }
    let again = &spec.apply_new_label;
    if !again.is_empty() && draw_answer(pen, again, !spec.ok_disabled) {
        let panel = spec.id.clone();
        pen.send(AddInPanelEvent::TaskPanelApplied { panel });
    }
    draw_help(pen, &spec.help_context_id);
}

fn named<'a>(label: &'a str, other: &'a str) -> &'a str {
    match label.is_empty() {
        true => other,
        false => label,
    }
}

/// Draw the modal dialog `spec`, and close the dialog that the add-in or the person closed.
pub(super) fn draw_modal(
    ui: &Ui,
    spec: Option<&ModalDialogSpec>,
    (shown, drafts): (&mut Option<String>, &mut TextDrafts),
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    let title = spec.map(|spec| format!("{}###addin-modal-{}", spec.title, spec.id));
    if *shown != title {
        if let Some(_old) = shown.as_ref().and_then(|old| ui.begin_modal_popup(old)) {
            ui.close_current_popup();
        }
        shown.clone_from(&title);
        if let Some(new) = &title {
            ui.open_popup(new);
        }
    }
    let (Some(spec), Some(title)) = (spec, title) else {
        return;
    };
    let size = modal_size(ui, spec);
    let middle = ui.io().display_size.map(|side| side / 2.);
    let always = Condition::Always;
    crate::widget_abi::window_position_with_pivot(ui, middle, [0.5; 2], always);
    crate::widget_abi::window_size(ui, size, always);
    let config = ui.modal_popup_config(&title);
    let Some(_popup) = config.resizable(false).movable(false).begin_popup() else {
        return;
    };
    crate::accessibility::record_current_window(ui, Role::Dialog, &spec.title);
    let mut pen = PanelPen {
        ui,
        panel: &spec.id,
        width: ui.content_region_avail()[0],
        drafts,
        out,
    };
    draw_modal_body(&mut pen, spec);
}

fn modal_size(ui: &Ui, spec: &ModalDialogSpec) -> [f32; 2] {
    let wanted = [spec.width_px, spec.height_px];
    let display = ui.io().display_size;
    std::array::from_fn(|axis| {
        let size = if wanted[axis] > 0 {
            wanted[axis] as f32
        } else {
            MODAL_SIZE[axis]
        };
        size.min(display[axis] - 20.).max(1.)
    })
}

fn draw_modal_body(pen: &mut PanelPen, spec: &ModalDialogSpec) {
    let ui = pen.ui;
    let footer = 2. * ui.frame_height_with_spacing();
    let height = (ui.content_region_avail()[1] - footer).max(40.);
    if spec.navigation == MODAL_NAV_TABS {
        draw_page_row(pen, spec);
    }
    if spec.navigation == MODAL_NAV_SIDEBAR {
        draw_sidebar(pen, spec, height);
        ui.same_line();
        pen.width = (pen.width - SIDEBAR_WIDTH - 8.).max(40.);
    }
    let region = crate::widget_abi::scroll_region(ui, "##modal-body", [pen.width, height]);
    if region.visible {
        pen.width = ui.content_region_avail()[0];
        draw_page(pen, spec);
    }
    drop(region);
    draw_modal_answers(pen, spec);
}

fn active_page(spec: &ModalDialogSpec) -> Option<(usize, &ModalPageSpec)> {
    let mut pages = spec.pages.iter().flatten().enumerate();
    pages.find(|(_, page)| page.id == spec.active_page_id)
}

fn draw_page(pen: &mut PanelPen, spec: &ModalDialogSpec) {
    pen.draw_all(spec.controls.as_deref().unwrap_or_default());
    let Some((index, page)) = active_page(spec) else {
        return;
    };
    if spec.navigation == MODAL_NAV_WIZARD {
        let count = spec.pages.as_ref().map_or(0, Vec::len);
        pen.text(&format!("Step {} of {count}: {}", index + 1, page.title));
    }
    // Two pages can have controls at the same index; their IDs must differ.
    let _id = pen.ui.push_id(&page.id);
    pen.draw_all(page.controls.as_deref().unwrap_or_default());
}

fn draw_page_row(pen: &mut PanelPen, spec: &ModalDialogSpec) {
    for (index, page) in spec.pages.iter().flatten().enumerate() {
        if index > 0 {
            pen.ui.same_line();
        }
        draw_page_choice(pen, spec, page, 0.);
    }
    pen.ui.separator();
}

fn draw_sidebar(pen: &mut PanelPen, spec: &ModalDialogSpec, height: f32) {
    let size = [SIDEBAR_WIDTH, height];
    let region = crate::widget_abi::scroll_region(pen.ui, "##modal-pages", size);
    for page in spec.pages.iter().flatten().filter(|_| region.visible) {
        draw_page_choice(pen, spec, page, SIDEBAR_WIDTH - 16.);
    }
}

fn draw_page_choice(pen: &mut PanelPen, spec: &ModalDialogSpec, page: &ModalPageSpec, width: f32) {
    let active = page.id == spec.active_page_id;
    let label = format!("{}##page-{}", page.title, page.id);
    let clicked = crate::widget_abi::toggle_button(pen.ui, &label, [width, 0.], active);
    let state = Some(active);
    crate::accessibility::record_last_item_checked(pen.ui, Role::Tab, &page.title, true, state);
    if clicked && !active {
        go_to_page(pen, spec, page);
    }
}

fn go_to_page(pen: &mut PanelPen, spec: &ModalDialogSpec, page: &ModalPageSpec) {
    send_action(pen, spec, AddInModalAction::PageChanged, &page.id);
}

fn send_action(pen: &mut PanelPen, spec: &ModalDialogSpec, action: AddInModalAction, page: &str) {
    pen.send(AddInPanelEvent::ModalAction {
        dialog: spec.id.clone(),
        action,
        page: page.to_owned(),
    });
}

fn draw_modal_answers(pen: &mut PanelPen, spec: &ModalDialogSpec) {
    pen.ui.separator();
    let last_page = draw_wizard_steps(pen, spec);
    let mut accepted = None;
    if last_page && draw_answer(pen, named(&spec.ok_label, "OK"), !spec.ok_disabled) {
        accepted = Some(true);
    }
    for (label, action) in [
        (&spec.apply_label, AddInModalAction::Apply),
        (&spec.reset_label, AddInModalAction::Reset),
    ] {
        if !label.is_empty() && draw_answer(pen, label, true) {
            send_action(pen, spec, action, &spec.active_page_id);
        }
    }
    let escape = pen.ui.is_key_pressed_no_repeat(Key::Escape);
    if draw_answer(pen, named(&spec.cancel_label, "Cancel"), true) || escape {
        accepted = Some(false);
    }
    draw_help(pen, &spec.help_context_id);
    if let Some(accepted) = accepted {
        let dialog = spec.id.clone();
        pen.send(AddInPanelEvent::ModalClosed { dialog, accepted });
    }
}

/// Draw "Back" and "Next" of a wizard. The result is true when the dialog can end on this page.
fn draw_wizard_steps(pen: &mut PanelPen, spec: &ModalDialogSpec) -> bool {
    let pages = spec.pages.as_deref().unwrap_or_default();
    let Some((index, page)) = active_page(spec).filter(|_| spec.navigation == MODAL_NAV_WIZARD)
    else {
        return true;
    };
    if draw_answer(pen, "Back", index > 0) {
        go_to_page(pen, spec, &pages[index - 1]);
    }
    let Some(next) = pages.get(index + 1) else {
        return true;
    };
    if draw_answer(pen, "Next", page.next_enabled.as_deref() != Some(&false)) {
        go_to_page(pen, spec, next);
    }
    false
}
