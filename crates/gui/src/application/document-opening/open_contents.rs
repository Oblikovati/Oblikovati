// SPDX-License-Identifier: GPL-2.0-only
//! Body layout, file preview/options pane, and acceptance handling for the Open dialog.
use super::file_choices::{FileChoices, FileKind, quoted_names};
use super::file_properties::{self, FileInspections, FileProperties};
use super::{NO_PREVIEW, OpenDraft, OpenPane, PREVIEW_HEIGHT};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_saving::file_list::FileRequest;
use crate::application::document_saving::folder_browser::{
    BROWSER_COLUMN_WIDTH, DialogEnd, FolderBrowser, dialog_button_clicks, file_name_field,
    file_type_field, full_path,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::wire::OpenDocumentArgs;
use std::path::Path;

pub(super) enum DialogOutcome {
    Cancelled,
    /// The dialog is done; `defer` is an open that waits for its message.
    Opened {
        name: String,
        defer: Option<Box<GuiShellAction>>,
    },
}

pub(super) fn maximize_button(ui: &Ui, draft: &mut OpenDraft) {
    let label = if draft.restored.is_some() {
        "Restore"
    } else {
        "Maximize"
    };
    let width = ui.calc_text_size(label)[0] + 14.;
    let saved = ui.cursor_pos();
    let title_h = ui.frame_height();
    crate::widget_abi::with_titlebar_clip_rect(ui, || {
        ui.set_cursor_pos([(ui.window_content_region_max()[0] - width).max(0.), 2.]);
        draw_titlebar_maximize(ui, label, [width, (title_h - 4.).max(18.)], draft);
    });
    ui.set_cursor_pos(saved);
}

fn draw_titlebar_maximize(ui: &Ui, label: &str, size: [f32; 2], draft: &mut OpenDraft) {
    let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let _bw = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.));
    let _ink = ui.push_style_color(imgui::StyleColor::Text, crate::theme::text_secondary(ui));
    if crate::widget_abi::button(ui, label, size) {
        draft.geometry = Some(draft.restored.take().unwrap_or_else(|| {
            draft.restored = Some((ui.window_pos(), ui.window_size()));
            ([0., 0.], ui.io().display_size)
        }));
    }
}

pub(super) fn contents(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &mut FolderBrowser,
    draft: &mut OpenDraft,
    properties: &mut FileProperties,
    actions: &mut Vec<GuiShellAction>,
) -> Option<DialogOutcome> {
    draw_browser_column(ui, browser, draft);
    ui.next_column();
    draw_preview_column(ui, state, browser, draft, properties, actions);
    ui.columns(1, "open-layout-end", false);
    ui.separator();
    let entered = file_name_field(ui, &mut draft.name);
    file_type_field(ui, &draft.types, &mut draft.file_type);
    accept(ui, state, browser, draft, (properties, entered), actions)
}

fn draw_browser_column(ui: &Ui, browser: &mut FolderBrowser, draft: &mut OpenDraft) {
    ui.columns(2, "open-layout", true);
    ui.set_column_width(0, BROWSER_COLUMN_WIDTH);
    let filter = draft.types.filter(draft.file_type);
    if let Some(name) = browser.controls(ui, "Look in", filter) {
        if draft.name != name {
            draft.choices = FileChoices::default();
        }
        draft.name = name;
    }
    if !browser.several_selected().is_empty() {
        draft.name = quoted_names(browser.several_selected());
    }
}

fn draw_preview_column(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &mut FolderBrowser,
    draft: &mut OpenDraft,
    properties: &mut FileProperties,
    actions: &mut Vec<GuiShellAction>,
) {
    let path = full_path(&browser.folder, &draft.name);
    inspect_selection(&path, draft, browser, properties);
    refresh_inspections(state, browser, draft, actions);
    preview(ui, &draft.inspections, browser, &path);
    if browser.several_selected().is_empty() && browser.highlighted_folder().is_none() {
        file_pane(ui, draft, properties, &path);
    }
}

fn refresh_inspections(
    state: &GuiCommandState,
    browser: &mut FolderBrowser,
    draft: &mut OpenDraft,
    actions: &mut Vec<GuiShellAction>,
) {
    draft.inspections.follow(state, browser);
    let filter = draft.types.filter(draft.file_type);
    let wanted = draft
        .inspected
        .clone()
        .into_iter()
        .chain(browser.listed_for_pictures(filter));
    draft.inspections.ask_next(wanted, actions);
}

/// Read what the file holds once, on the frame a click selects it: a typed name is not a choice
/// yet, and a frame loop must not touch the disk.
fn inspect_selection(
    path: &str,
    draft: &mut OpenDraft,
    browser: &FolderBrowser,
    properties: &mut FileProperties,
) {
    let shown = browser.selected_file().map(|_| path);
    if shown != draft.inspected.as_deref() {
        draft.inspected = shown.map(str::to_owned);
        if let Some(path) = shown {
            properties.read_facts(path);
        }
    }
}

fn preview(ui: &Ui, inspections: &FileInspections, browser: &FolderBrowser, path: &str) {
    ui.child_window("##open-preview")
        .size([0., PREVIEW_HEIGHT])
        .border(true)
        .build(|| {
            // A folder row and several files have no one picture to show.
            let skip =
                browser.highlighted_folder().is_some() || !browser.several_selected().is_empty();
            match inspections.picture_of(path).filter(|_| !skip) {
                Some(image) => crate::declarative::preview_picture::draw_preview_image(ui, image),
                None => ui.muted_text(NO_PREVIEW),
            }
        });
}

const OPEN_PANES: [(&str, OpenPane); 2] = [
    ("Options##open-pane", OpenPane::Options),
    ("Details##open-pane", OpenPane::Details),
];

fn file_pane(ui: &Ui, draft: &mut OpenDraft, properties: &mut FileProperties, path: &str) {
    for (label, pane) in OPEN_PANES {
        if crate::widget_abi::dialog_selectable(ui, label, draft.pane == pane) {
            draft.pane = pane;
        }
    }
    let inspected = draft.inspections.of(path);
    match draft.pane {
        OpenPane::Options => {
            let views = inspected.map_or(&[][..], |f| f.design_views.as_slice());
            draft.choices.panel(ui, FileKind::of(path), views);
        }
        OpenPane::Details => file_properties::details_rows(ui, properties, path, inspected),
    }
    if crate::widget_abi::button(ui, "Properties", [0.; 2]) {
        properties.request(path);
    }
}

fn accept(
    ui: &Ui,
    state: &GuiCommandState,
    browser: &mut FolderBrowser,
    draft: &mut OpenDraft,
    (properties, entered): (&mut FileProperties, bool),
    actions: &mut Vec<GuiShellAction>,
) -> Option<DialogOutcome> {
    let several: Vec<String> = browser.several_selected().to_vec();
    if let Some(name) = take_browser_request(browser, properties) {
        return Some(open_one(browser, draft, name, actions));
    }
    let can_open = can_open_selection(browser, draft, &several, state);
    match open_dialog_end(ui, draft, can_open, entered)? {
        DialogEnd::Cancelled => Some(DialogOutcome::Cancelled),
        DialogEnd::Accepted => opened(browser, draft, &several, state, actions),
    }
}

fn open_dialog_end(
    ui: &Ui,
    draft: &mut OpenDraft,
    can_open: bool,
    entered: bool,
) -> Option<DialogEnd> {
    let clicked = dialog_button_clicks(ui, "Open", can_open, entered);
    let escaped = draft.escape.pressed(ui)
        && ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::CHILD_WINDOWS);
    clicked.or(escaped.then_some(DialogEnd::Cancelled))
}

fn take_browser_request(
    browser: &mut FolderBrowser,
    properties: &mut FileProperties,
) -> Option<String> {
    match browser.take_request() {
        FileRequest::None => None,
        FileRequest::Open(name) => Some(name),
        FileRequest::Properties(name) => {
            properties.request(&full_path(&browser.folder, &name));
            None
        }
    }
}

fn can_open_selection(
    browser: &FolderBrowser,
    draft: &OpenDraft,
    several: &[String],
    state: &GuiCommandState,
) -> bool {
    browser.highlighted_folder().is_some()
        || !several.is_empty()
        || (!draft.name.is_empty()
            && open_action(
                &full_path(&browser.folder, &draft.name),
                false,
                draft.choices.express_for(&draft.name),
            )
            .dispatchable(state))
}

/// Open on a folder row enters it; the dialog stays, with the name it had.
fn opened(
    browser: &mut FolderBrowser,
    draft: &OpenDraft,
    several: &[String],
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) -> Option<DialogOutcome> {
    if browser.enter_highlighted_folder() {
        return None;
    }
    if several.is_empty() {
        return Some(open_one(browser, draft, draft.name.clone(), actions));
    }
    for path in in_opening_order(browser, several, state) {
        actions.push(open_action(&path, false, draft.choices.express_for(&path)));
    }
    let name = several[0].clone();
    Some(DialogOutcome::Opened { name, defer: None })
}

fn open_one(
    browser: &FolderBrowser,
    draft: &OpenDraft,
    name: String,
    actions: &mut Vec<GuiShellAction>,
) -> DialogOutcome {
    let deferred = draft.choices.defers() && FileKind::of(&name) == FileKind::Drawing;
    let path = full_path(&browser.folder, &name);
    let action = open_action(&path, deferred, draft.choices.express_for(&name));
    if deferred {
        return DialogOutcome::Opened {
            name,
            defer: Some(Box::new(action)),
        };
    }
    actions.push(action);
    DialogOutcome::Opened { name, defer: None }
}

/// What is open already comes first, so a newly opened file ends up in front.
pub(super) fn in_opening_order(
    browser: &FolderBrowser,
    names: &[String],
    state: &GuiCommandState,
) -> Vec<String> {
    let mut paths: Vec<String> = names
        .iter()
        .map(|n| full_path(&browser.folder, n))
        .collect();
    let is_open = |path: &String| {
        state
            .document_storage
            .values()
            .any(|s| s.path.as_deref().map(Path::new) == Some(Path::new(path)))
    };
    paths.sort_by_key(|path| !is_open(path));
    paths
}

pub(super) fn open_action(path: &str, defer_content: bool, express: bool) -> GuiShellAction {
    if defer_content {
        return GuiShellAction::OpenDeferredDrawing(path.to_owned());
    }
    GuiShellAction::OpenDocument(OpenDocumentArgs {
        full_document_name: path.to_string(),
        visible: true,
        defer_content: false,
        express,
    })
}
