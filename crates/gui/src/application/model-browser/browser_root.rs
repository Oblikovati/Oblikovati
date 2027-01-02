// SPDX-License-Identifier: GPL-2.0-only
//! The document's own browser row: choosing it, and the commands on the whole document.
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::{BrowserView, muted_menu_item};
use crate::{GuiCommandState, GuiModelBrowser, GuiShellAction, GuiViewCommand};
use imgui::{MouseButton, Ui};

const ROOT_MENU: &str = "##root-menu";

/// Frame the view on what is chosen; its direction stays as it is.
pub(crate) fn find_in_window(view: &BrowserView, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let [width, height] = ui.io().display_size;
    let [across, down] = view.layout_scale;
    actions.push(GuiShellAction::ViewCommand(GuiViewCommand::ZoomSelected {
        extent: [(width * across) as u32, (height * down) as u32],
    }));
}
/// A document with an origin is a thing to choose; any other only names itself.
pub(crate) fn root_row(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let glyph = root_glyph(browser.kind);
    if !browser.has_origin {
        return draw_non_origin_root(ui, state, browser, glyph, view, actions);
    }
    let caption = root_caption(state, browser, view.representations.edit_scope_all);
    let chosen = draw_selectable_root(ui, browser, glyph, &caption, view);
    select_root_on_click(ui, state, view, chosen, actions);
    root_menu(ui, state, browser, view, actions);
}

fn select_root_on_click(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    chosen: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let asks_menu = ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right);
    if asks_menu {
        ui.open_popup(ROOT_MENU);
    }
    if chosen || asks_menu {
        view.selected_origin_row = None;
        let document = state.document.unwrap_or(0);
        let choice = crate::GuiBrowserChoice::Root;
        actions.push(GuiShellAction::BrowserChoice { document, choice });
    }
}

fn root_glyph(kind: crate::GuiBrowserKind) -> crate::icons::IconGlyph {
    use crate::{GuiBrowserKind, GuiTemplateKind};
    let template = match kind {
        GuiBrowserKind::Part => GuiTemplateKind::Part,
        GuiBrowserKind::SheetMetal => GuiTemplateKind::SheetMetal,
        GuiBrowserKind::Assembly => GuiTemplateKind::Assembly,
        GuiBrowserKind::Drawing => GuiTemplateKind::Drawing,
        GuiBrowserKind::Presentation => GuiTemplateKind::Presentation,
    };
    crate::icons::document_glyph(template)
}

fn draw_non_origin_root(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    glyph: crate::icons::IconGlyph,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if browser.kind == crate::GuiBrowserKind::Drawing {
        use crate::browser::browser_drawing_sheet::drawing_root_row;
        return drawing_root_row(ui, state, &browser.name, glyph, view, actions);
    }
    crate::browser::browser_art::prefix(ui, view, glyph, ui.cursor_screen_pos());
    ui.dummy([16., ui.text_line_height()]);
    ui.same_line_with_spacing(0., 4.);
    ui.plain_text(&browser.name);
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item(ui, role, &browser.name, true);
}

fn root_caption(state: &GuiCommandState, browser: &GuiModelBrowser, scope_all: bool) -> String {
    use crate::declarative::view_models::part_views::GuiModelStateEditScope::AllMembers;
    let ms = state
        .document
        .and_then(|id| state.document_model_states.get(&id));
    let mut caption =
        crate::application::document_tabs::windows::document_caption(&browser.name, ms);
    let all = scope_all
        || browser
            .model_states
            .as_ref()
            .is_some_and(|m| m.edit_scope() == AllMembers);
    if all {
        caption.push_str(" (All)");
    }
    caption
}

fn draw_selectable_root(
    ui: &Ui,
    browser: &GuiModelBrowser,
    glyph: crate::icons::IconGlyph,
    caption: &str,
    view: &mut BrowserView,
) -> bool {
    let pos = ui.cursor_screen_pos();
    let chosen =
        crate::widget_abi::selectable(ui, "##browser-root-row", browser.root_selected, false);
    let role = crate::GuiAccessibleRole::TreeItem;
    let sel = Some(browser.root_selected);
    crate::accessibility::record_last_item_checked(ui, role, caption, true, sel);
    crate::browser::browser_art::prefix(ui, view, glyph, pos);
    let color = ui.style_color(imgui::StyleColor::Text);
    crate::widget_abi::literal_text(ui, [pos[0] + 20., pos[1]], color, caption);
    chosen
}

fn root_menu(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_menu) = ui.popup_menu(ROOT_MENU) else {
        return;
    };
    if browser.kind == crate::GuiBrowserKind::Assembly {
        super::assembly_root_menu::draw(ui, state, browser, view, actions);
    } else {
        draw_part_root_menu(ui, state, browser, view, actions);
    }
    crate::declarative::addin_menu::draw_addin_rows(ui, state, "document", actions);
}

fn draw_part_root_menu(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &GuiModelBrowser,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    file_location_item(ui, state, actions);
    copy_path_item(ui, browser.path.as_deref());
    ui.separator();
    muted_menu_item(ui, "Create Drawing View");
    muted_menu_item(ui, "Open Drawing");
    ui.separator();
    draw_root_expansion_rows(ui, view, actions);
}

fn copy_path_item(ui: &Ui, path: Option<&str>) {
    if ui
        .menu_row_config("Copy File Path")
        .enabled(path.is_some())
        .build()
    {
        ui.set_clipboard_text(path.unwrap_or_default());
    }
}

fn draw_root_expansion_rows(ui: &Ui, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
    if ui.menu_row("Expand All Children") {
        view.set_expansion(true);
    }
    if ui.menu_row("Collapse All Children") {
        view.set_expansion(false);
    }
    if ui.menu_row("Find in Window") {
        find_in_window(view, ui, actions);
    }
}

pub(super) fn file_location_item(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let request = state.document.map(GuiShellAction::OpenDocumentFolder);
    let enabled = request.as_ref().is_some_and(|action| action.enabled(state));
    if ui
        .menu_row_config("Open File Location")
        .enabled(enabled)
        .build()
        && let Some(action) = request
    {
        actions.push(action);
    }
}
