// SPDX-License-Identifier: GPL-2.0-only
//! The Origin branch's rows: their menus, what a chosen row shows in the view, and clearing them.
use super::browser_view::{BrowserBranch, BrowserView, muted_menu_item};
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::relationships::RelatedRow;
use crate::application::quick_access_toolbar::plane_selection;
use crate::browser::ORIGIN_ROWS;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{MouseButton, Ui};

const ORIGIN_MENU: &str = "##origin-menu";
const ROW_MENU: &str = "##origin-row-menu";
const ACCENT: [f32; 4] = [0.25, 0.6, 1., 1.];
/// A row made visible and not chosen shows as a quiet part of the view.
const MUTED_LINE: Color = [0.75, 0.6, 0.3, 0.9];
type Color = [f32; 4];
const AXIS_THICKNESS: f32 = 2.;
const SELECTED_THICKNESS: f32 = 3.;

/// One origin axis in pixels, with the row that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiOriginAxis {
    pub label: &'static str,
    pub ends: [[i32; 2]; 2],
    /// Scene-sized endpoints for an automatically resized browser datum.
    pub automatic_ends: [[i32; 2]; 2],
}
/// A right-click on the Origin row; its direct rows stay when its children collapse.
pub(crate) fn origin_branch_menu(ui: &Ui, view: &mut BrowserView) {
    if ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right) {
        ui.open_popup(ORIGIN_MENU);
    }
    let Some(_menu) = ui.popup_menu(ORIGIN_MENU) else {
        return;
    };
    if ui.menu_row("Expand All Children") {
        view.open_branch(BrowserBranch::Origin);
    }
    // Origin's rows have nothing below them, so there is nothing for this to fold yet.
    ui.menu_row("Collapse All Children");
}
/// One origin row; a press on it, with either button, chooses it.
pub(crate) fn origin_row(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    row: usize,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let _row = ui.push_id(label);
    let selected = draw_origin_row_button(ui, state, view, row);
    handle_origin_row_input(ui, state, view, row, selected, actions);
    if let Some(_menu) = ui.popup_menu(ROW_MENU) {
        origin_row_commands(ui, state, view, row, label, actions);
        let kind = crate::declarative::addin_menu::origin_node_kind(label);
        crate::declarative::addin_menu::draw_addin_rows(ui, state, kind, actions);
    }
}
fn draw_origin_row_button(
    ui: &Ui,
    state: &GuiCommandState,
    view: &BrowserView,
    row: usize,
) -> bool {
    let glyph = origin_row_glyph(row);
    crate::browser::browser_art::prefix(ui, view, glyph, ui.cursor_screen_pos());
    ui.dummy([16., ui.text_line_height()]);
    ui.same_line_with_spacing(0., 4.);
    view.selected_origin_row == Some(row)
        || state
            .browser
            .as_ref()
            .is_some_and(|b| b.selected_origin_rows.contains(&row))
}
fn origin_row_glyph(row: usize) -> crate::icons::IconGlyph {
    match row {
        0..=2 => crate::icons::IconGlyph::WorkPlane,
        3..=5 => crate::icons::IconGlyph::WorkAxis,
        _ => crate::icons::IconGlyph::WorkPoint,
    }
}
fn handle_origin_row_input(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    row: usize,
    selected: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let label = ORIGIN_ROWS[row];
    let clicked = ui.choice_row_config(label).selected(selected).build();
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(selected));
    if clicked {
        choose_origin_row(state, view, row, actions);
        view.picked_plane_reference =
            origin_plane_at_row(row).map(|p| p.work_reference().to_owned());
        view.picked_axis_reference = origin_axis_at_row(row);
    }
    finish_origin_row_hover(ui, state, view, (row, selected), actions);
}
fn finish_origin_row_hover(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    (row, selected): (usize, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.is_item_hovered() {
        view.hovered_origin_row = Some(row);
        if ui.is_mouse_clicked(MouseButton::Right) {
            choose_origin_row(state, view, row, actions);
            ui.open_popup(ROW_MENU);
        }
    }
    if !selected && view.focused_origin_row == Some(row) {
        draw_focus_rect(ui);
    }
}
fn draw_focus_rect(ui: &Ui) {
    let color = ui.style_color(imgui::StyleColor::NavHighlight);
    ui.get_window_draw_list()
        .add_rect(ui.item_rect_min(), ui.item_rect_max(), color)
        .build();
}
pub(super) fn origin_plane_at_row(row: usize) -> Option<crate::GuiOriginPlaneKind> {
    use crate::GuiOriginPlaneKind::{Xy, Xz, Yz};
    let label = *crate::browser::ORIGIN_ROWS.get(row)?;
    [Xy, Xz, Yz]
        .into_iter()
        .find(|plane| plane.label() == label)
}
pub(super) fn origin_axis_at_row(row: usize) -> Option<oblikovati_foundation::WorkAxisReference> {
    use oblikovati_foundation::WorkAxisReference::{OriginX, OriginY, OriginZ};
    match *crate::browser::ORIGIN_ROWS.get(row)? {
        "X Axis" => Some(OriginX),
        "Y Axis" => Some(OriginY),
        "Z Axis" => Some(OriginZ),
        _ => None,
    }
}
/// Only one kind of row reads as chosen at a time, so whatever else was chosen lets go.
fn choose_origin_row(
    state: &GuiCommandState,
    view: &mut BrowserView,
    row: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    view.selected_origin_row = Some(row);
    view.focused_origin_row = Some(row);
    view.origin_folder_chosen = false;
    actions.push(origin_choice(state, Some(row)));
}
/// The arrow keys then start at the folder. The row that was chosen under it lets go.
pub(crate) fn choose_origin_folder(
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    view.origin_folder_chosen = true;
    view.focused_origin_row = None;
    if view.selected_origin_row.take().is_some() {
        actions.push(origin_choice(state, None));
    }
}
fn origin_choice(state: &GuiCommandState, row: Option<usize>) -> GuiShellAction {
    let item = row.and_then(|row| oblikovati_command_core::OriginItem::ALL.get(row));
    let origin = item.copied().map(crate::GuiBrowserChoice::Origin);
    GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: origin.unwrap_or(crate::GuiBrowserChoice::Nothing),
    }
}
fn origin_row_commands(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    row: usize,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    origin_primary_menu_items(ui, row, label, actions);
    visibility_row(ui, state, row, actions);
    if origin_plane_at_row(row).is_some() || label.ends_with("Axis") {
        auto_resize_row(ui, state, view, row);
    }
    if ui.menu_row("Relationships") {
        view.relationships.request(RelatedRow::Origin(row));
    }
}
fn origin_primary_menu_items(ui: &Ui, row: usize, label: &str, actions: &mut Vec<GuiShellAction>) {
    if let Some(plane) = origin_plane_at_row(row) {
        if ui.menu_row("New Sketch") {
            actions.push(GuiShellAction::StartSketchOn(plane));
        }
        return muted_menu_item(ui, "Measure");
    }
    let muted: &[&str] = if label.ends_with("Axis") {
        &["Copy", "Measure"]
    } else {
        &["Copy", "Measure", "Create Note"]
    };
    muted.iter().for_each(|item| muted_menu_item(ui, item));
}
/// The browser requests the same document command used by typed clients.
fn visibility_row(ui: &Ui, state: &GuiCommandState, row: usize, actions: &mut Vec<GuiShellAction>) {
    let Some(item) = oblikovati_command_core::OriginItem::ALL.get(row).copied() else {
        return;
    };
    let visible = state.origin_visibility.is_visible(item);
    if ui.menu_row_config("Visibility").selected(visible).build() {
        actions.push(GuiShellAction::BrowserChoice {
            document: state.document.unwrap_or(0),
            choice: crate::GuiBrowserChoice::OriginVisible {
                item,
                visible: !visible,
            },
        });
    }
}
/// The arrow keys, while Origin or a row under it is chosen.
pub(crate) fn follow_keys(
    ui: &Ui,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
    state: &GuiCommandState,
) {
    use crate::application::model_browser::browser_keys::{has_keyboard, pressed_arrow};
    if view.selected_origin_row.is_none() && !view.origin_folder_chosen {
        return;
    }
    view.origin_keyboard_focus = has_keyboard(ui);
    let Some(key) = pressed_arrow(ui) else { return };
    view.arrow_consumed = true;
    apply_origin_step(view, key, state, actions);
}

fn apply_origin_step(
    view: &mut BrowserView,
    key: imgui::Key,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::application::model_browser::browser_keys::{OriginCursor, moved};
    let cursor = OriginCursor {
        row: view.selected_origin_row,
        folder: view.origin_folder_chosen,
        open: view.origin_open,
    };
    let step = moved(cursor, key);
    (view.selected_origin_row, view.focused_origin_row) = (step.cursor.row, step.cursor.row);
    (view.hovered_origin_row, view.origin_folder_chosen) = (None, step.cursor.folder);
    view.set_origin_open(step.set_open);
    if step.cursor.row != cursor.row {
        actions.push(origin_choice(state, step.cursor.row));
    }
}
/// Auto-sized datums follow the visible scene; fixed datums keep the standard display extent.
fn auto_resize_row(ui: &Ui, state: &GuiCommandState, view: &mut BrowserView, row: usize) {
    let Some(document) = state.document else {
        return;
    };
    let selected = view.origin_auto_resize(document, row);
    if ui.menu_row_config("Auto-Resize").selected(selected).build() {
        view.toggle_origin_auto_resize(document, row);
    }
}
/// A click on the part's view, once no menu is left to close: no origin row stays chosen, and
/// the owner looks for a face under the pointer.
pub(crate) fn follow_view_click(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    part_context_open: bool,
    selector_context_gesture: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let flags = (part_context_open, selector_context_gesture);
    if let Some(context_click) = view_click_kind(ui, state, view, flags) {
        view.selected_origin_row = None;
        view.origin_folder_chosen = false;
        let mode = (context_click, selector_context_gesture);
        push_view_click_action(ui, state, view.layout_scale, mode, actions);
    }
}
fn view_click_kind(
    ui: &Ui,
    state: &GuiCommandState,
    view: &BrowserView,
    (part_ctx, sel_ctx): (bool, bool),
) -> Option<bool> {
    let no_popup = !crate::widget_abi::any_popup_open(ui);
    let left = ui.is_mouse_clicked(MouseButton::Left) && (part_ctx || no_popup);
    let right = ui.is_mouse_clicked(MouseButton::Right) && (sel_ctx || no_popup);
    // An active text field can commit when clicked away. The panel underneath the click
    // still owns it even when ImGui would otherwise report its window as blocked.
    let panel = crate::widget_abi::over_any_panel()
        | imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM;
    let on_view = (left || right) && !ui.is_window_hovered_with_flags(panel);
    let on_doc = pointer_in_document(ui.io().mouse_pos, view.document_area);
    (on_view && on_doc && !view.view_clicks_taken && allows_model_click(state)).then_some(right)
}
fn pointer_in_document([x, y]: [f32; 2], area: Option<super::WorkspaceArea>) -> bool {
    // A tab may change the document in this same frame; the click was never on its model.
    area.is_some_and(|a| (a.left..a.right).contains(&x) && (a.top..a.bottom).contains(&y))
}
fn allows_model_click(state: &GuiCommandState) -> bool {
    let assembly = state.authoring == crate::GuiAuthoringContext::OtherDocument
        && state
            .browser
            .as_ref()
            .is_some_and(|b| b.kind == crate::GuiBrowserKind::Assembly);
    matches!(
        state.authoring,
        crate::GuiAuthoringContext::Part | crate::GuiAuthoringContext::Freeform
    ) || assembly
}
fn push_view_click_action(
    ui: &Ui,
    state: &GuiCommandState,
    scale: [f32; 2],
    (context_click, selector_gesture): (bool, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let [x, y] = ui.io().mouse_pos;
    let document = state.document.unwrap_or(0);
    let pixel = [(x * scale[0]) as i32, (y * scale[1]) as i32];
    // The right-click that closes the panel list only chooses the face, without its menu (#3856).
    let toggle = ui.io().key_ctrl || ui.io().key_shift;
    actions.push(build_model_click_action(
        document,
        pixel,
        (context_click, selector_gesture, toggle),
    ));
}
fn build_model_click_action(
    document: u64,
    pixel: [i32; 2],
    (context_click, selector_gesture, toggle): (bool, bool, bool),
) -> GuiShellAction {
    if context_click && !selector_gesture {
        GuiShellAction::ContextClickModel { document, pixel }
    } else {
        GuiShellAction::ClickModel {
            document,
            pixel,
            toggle,
            extrude_profile: None,
        }
    }
}
/// Show the origin item below the pointer in its own color, and those made visible, muted.
/// The view itself shows the selected item in the selection color. A second surface from here hid
/// that color, and the YZ plane looked red (#4404).
pub(crate) fn draw_origin_items(
    ui: &Ui,
    request: &GuiFrameRequest,
    visible: impl Iterator<Item = usize>,
    view: &BrowserView,
) {
    for row in visible {
        draw_origin_row(ui, request, row, OriginLook::Visible, view);
    }
    if let Some(row) = selected_line(view) {
        draw_origin_row(ui, request, row, OriginLook::Selected, view);
    }
    if let Some(row) = highlighted_row(view) {
        draw_origin_row(ui, request, row, OriginLook::Hovered, view);
    }
}
/// The model hides a chosen axis and the center, which are inside it, thus they are drawn over it.
fn selected_line(view: &BrowserView) -> Option<usize> {
    let is_plane = |row: &usize| origin_plane_at_row(*row).is_some();
    view.selected_origin_row.filter(|row| !is_plane(row))
}
fn highlighted_row(view: &BrowserView) -> Option<usize> {
    view.hovered_origin_row
        .filter(|row| view.selected_origin_row != Some(*row))
}
/// Why an origin item is in the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OriginLook {
    Visible,
    Hovered,
    Selected,
}

/// The list below the panels, and the change from pixels to its units.
struct OriginPen<'ui> {
    list: imgui::DrawListMut<'ui>,
    scale: [f32; 2],
    look: OriginLook,
    auto: bool,
}

fn draw_origin_row(
    ui: &Ui,
    request: &GuiFrameRequest,
    row: usize,
    look: OriginLook,
    view: &BrowserView,
) {
    let Some(&label) = ORIGIN_ROWS.get(row) else {
        return;
    };
    let cmds = &request.commands;
    let auto = view.origin_auto_resize(cmds.document.unwrap_or(0), row);
    let pen = OriginPen {
        list: ui.get_background_draw_list(),
        scale: request.layout_scale(),
        look,
        auto,
    };
    pen.draw_labeled(cmds, label);
}

impl OriginPen<'_> {
    fn draw_labeled(&self, cmds: &GuiCommandState, label: &str) {
        if let Some(point) = cmds.origin_center.filter(|_| label == "Center Point") {
            self.center(point);
        }
        if let Some(plane) = cmds.origin_planes.iter().find(|p| p.kind.label() == label) {
            self.plane(plane);
        }
        if let Some(axis) = cmds.origin_axes.iter().find(|a| a.label == label) {
            self.axis(axis);
        }
    }
    fn logical(&self, pixel: [i32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| pixel[axis] as f32 / self.scale[axis])
    }

    fn is_highlighted(&self) -> bool {
        self.look != OriginLook::Visible
    }

    fn center(&self, point: [i32; 2]) {
        let color = if self.is_highlighted() {
            ACCENT
        } else {
            MUTED_LINE
        };
        let circle = self.list.add_circle(self.logical(point), 4., color);
        circle.filled(true).build();
    }

    fn plane(&self, plane: &crate::GuiOriginPlane) {
        let corners = if self.auto {
            plane.automatic_corners
        } else {
            plane.corners
        };
        let (fill, border, thickness) =
            plane_selection::origin_plane_browser_style(plane.kind, self.is_highlighted());
        let [a, b, c, d] = corners.map(|corner| self.logical(corner));
        self.list.add_triangle(a, b, c, fill).filled(true).build();
        self.list.add_triangle(a, c, d, fill).filled(true).build();
        let edge = self.list.add_polyline(vec![a, b, c, d, a], border);
        edge.thickness(thickness).build();
    }

    fn axis(&self, axis: &GuiOriginAxis) {
        let ends = if self.auto {
            axis.automatic_ends
        } else {
            axis.ends
        };
        let (color, thickness) = self.axis_style(axis.label);
        let [start, end] = ends.map(|end| self.logical(end));
        let line = self.list.add_line(start, end, color);
        line.thickness(thickness).build();
    }

    fn axis_style(&self, label: &str) -> (Color, f32) {
        if self.look == OriginLook::Selected {
            return (ACCENT, SELECTED_THICKNESS);
        }
        let own = plane_selection::origin_axis_browser_style(label, self.is_highlighted());
        own.unwrap_or((MUTED_LINE, AXIS_THICKNESS))
    }
}

#[cfg(test)]
#[path = "browser_origin_tests.rs"]
mod browser_origin_tests;
#[cfg(test)]
#[path = "browser_origin/focus_tests.rs"]
mod focus_tests;
