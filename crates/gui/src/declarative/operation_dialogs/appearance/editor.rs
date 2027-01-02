// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Editor: the name, the preview, the form of the appearance, and the answers.

use super::{
    creation_menu,
    form::FormUi,
    picture,
    types::{GuiAppearanceAction as Ask, GuiAppearanceEditor, GuiAppearanceWindows},
};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::record_last_value;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{DockableWindow, retitled};
use imgui::Ui;
use oblikovati_command_core::{PreviewLight, PreviewScene};

const WINDOW: &str = "Appearance Editor";
const POSITION: [f32; 2] = [400., 130.];
const SIZE: [f32; 2] = [430., 700.];
const PREVIEW_SIDE: f32 = 170.;
const PREVIEW_MENU: &str = "##preview-options";

#[derive(Default)]
pub(super) struct AppearanceEditorUi {
    dock: DockableState,
    form: FormUi,
}

impl DockableWindow for AppearanceEditorUi {}

impl AppearanceEditorUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(WINDOW, WINDOW), &self.dock)
    }

    pub(super) fn set_open(&self, is_open: bool) {
        self.dock.set_open(is_open);
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        editor: &GuiAppearanceEditor,
        asked: &mut Vec<Ask>,
    ) {
        let title = retitled(&format!("{WINDOW}: {}", editor.information.name), WINDOW);
        Self::fit_dockable(ui, &title, POSITION, SIZE);
        let mut is_open = true;
        let form = &mut self.form;
        Self::dockable_window(ui, &title, &mut is_open)
            .without_scroll()
            .build(|| draw_editor_body(ui, form, windows, editor, asked));
        if !is_open {
            asked.push(Ask::Close);
        }
    }
}

fn draw_editor_body(
    ui: &Ui,
    form: &mut FormUi,
    windows: &GuiAppearanceWindows,
    editor: &GuiAppearanceEditor,
    asked: &mut Vec<Ask>,
) {
    name_row(ui, windows, editor, asked);
    preview(ui, editor, asked);
    refusals(ui, [&windows.refusal, &form.refusal]);
    information(ui, form, editor, asked);
    let footer = ui.frame_height_with_spacing();
    let requests = form.draw(ui, &editor.sections, footer);
    asked.extend(requests.into_iter().map(|request| request.of(None)));
    answers(ui, editor.is_changed, asked);
}

fn refusals(ui: &Ui, causes: [&String; 2]) {
    for cause in causes.into_iter().filter(|cause| !cause.is_empty()) {
        ui.plain_text_wrapped(cause);
    }
}

fn name_row(
    ui: &Ui,
    windows: &GuiAppearanceWindows,
    editor: &GuiAppearanceEditor,
    asked: &mut Vec<Ask>,
) {
    let mut information = editor.information.clone();
    ui.set_next_item_width(200.);
    let is_changed = ui
        .input_text("##appearance-name", &mut information.name)
        .build();
    ui.tell_field("Appearance Name", &information.name);
    if is_changed {
        asked.push(Ask::SetInformation(information));
    }
    ui.same_line();
    let button = "Create or Duplicate Appearance";
    creation_menu::draw(ui, button, &windows.kinds, true, asked);
}

fn preview(ui: &Ui, editor: &GuiAppearanceEditor, asked: &mut Vec<Ask>) {
    picture::draw(ui, &editor.preview, [PREVIEW_SIDE; 2]);
    let shown = format!("{}, {}", editor.scene.label(), editor.light.label());
    record_last_value(ui, Role::StaticText, "Appearance Preview", &shown, true);
    ui.same_line();
    if ui.push_button("Preview Options") {
        ui.open_popup(PREVIEW_MENU);
    }
    if let Some(_menu) = ui.popup_menu(PREVIEW_MENU) {
        preview_menu_items(ui, editor, asked);
    }
}

fn preview_menu_items(ui: &Ui, editor: &GuiAppearanceEditor, asked: &mut Vec<Ask>) {
    if let Some(_scenes) = ui.sub_menu("Scene") {
        let chosen = marked(ui, &PreviewScene::ALL, editor.scene, PreviewScene::label);
        asked.extend(chosen.map(Ask::SetScene));
    }
    if let Some(_lights) = ui.sub_menu("Environment") {
        let chosen = marked(ui, &PreviewLight::ALL, editor.light, PreviewLight::label);
        asked.extend(chosen.map(Ask::SetLight));
    }
    if let Some(_settings) = ui.sub_menu("Render Settings") {
        // The preview has one quality, thus the row tells it and cannot change it.
        ui.menu_row_config("Quick").selected(true).build();
    }
}

/// Rows with a mark at the present one; the answer is the row that the user chose.
fn marked<T: Copy + PartialEq>(
    ui: &Ui,
    all: &[T],
    present: T,
    label: impl Fn(T) -> &'static str,
) -> Option<T> {
    let mut chosen = None;
    for &item in all {
        let row = ui.menu_row_config(label(item));
        if row.selected(item == present).build() {
            chosen = Some(item);
        }
    }
    chosen
}

fn information(ui: &Ui, form: &mut FormUi, editor: &GuiAppearanceEditor, asked: &mut Vec<Ask>) {
    let _scope = ui.push_id("information");
    if !form.header(ui, "information", "Information", false) {
        return;
    }
    let mut now = editor.information.clone();
    for (caption, text) in [
        ("Name", &mut now.name),
        ("Description", &mut now.description),
        ("Keywords", &mut now.keywords),
    ] {
        ui.input_text(caption, text).build();
        ui.tell_field(caption, text);
    }
    ui.plain_text(format!("Type: {}", editor.kind));
    ui.plain_text(format!("Source: {}", editor.source));
    if now != editor.information {
        asked.push(Ask::SetInformation(now));
    }
}

fn answers(ui: &Ui, is_changed: bool, asked: &mut Vec<Ask>) {
    for (label, is_enabled, ask) in [
        ("OK", is_changed, Ask::Accept),
        ("Cancel", true, Ask::Cancel),
        ("Apply", is_changed, Ask::Apply),
    ] {
        let _disabled = ui.begin_disabled(!is_enabled);
        if crate::widget_abi::button(ui, label, [80., 0.]) {
            asked.push(ask);
        }
        ui.same_line();
    }
    ui.new_line();
}
