// SPDX-License-Identifier: GPL-2.0-only
//! The Style and Standard Editor for the dimension styles of a drawing (#4434). The host owns the
//! values, and the pages are the sections of a property panel.

use super::rows::{button, input};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::property_panel::{PropertyPanelEvent, PropertyPanelRenderer};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_command_core::{PanelSection, PanelValue};

const WINDOW: &str = "Style and Standard Editor";
const NEW_STYLE: &str = "New Local Style";
const POSITION: [f32; 2] = [360., 160.];
const SIZE: [f32; 2] = [760., 480.];
const TREE_WIDTH: f32 = 220.;
const FOOTER_HEIGHT: f32 = 64.;
/// The styles that the tree shows.
const SCOPES: [&str; 2] = ["Local Styles", "Active Standard"];

/// The styles of the drawing in front and the one that the editor shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiStyleEditor {
    /// Each style of the drawing, and if the active standard offers it.
    pub styles: Vec<(String, bool)>,
    pub selected: String,
    /// One page for each group of values.
    pub pages: Vec<PanelSection>,
    /// The user changed a value and did not save it.
    pub changed: bool,
    pub can_go_back: bool,
    /// The suggested name while the user makes a new style.
    pub new_style: Option<String>,
}

/// What the user does in the Style and Standard Editor.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiStyleEditorAction {
    Select(String),
    Back,
    AskName,
    /// Copy the selected style with this name; the flag adds the copy to the active standard.
    Create(String, bool),
    CancelName,
    Set(String, PanelValue),
    Save,
    Reset,
    SaveAndClose,
    Close,
    /// Give a style to the selected dimension; `None` is the style of the standard.
    Assign(Option<String>),
}

/// Presentation-owned state of the window.
#[derive(Default)]
pub(crate) struct StyleEditorUi {
    dock: DockableState,
    scope: usize,
    /// The name and the check box of the New Local Style window while it is open.
    draft: Option<(String, bool)>,
}

impl DockableWindow for StyleEditorUi {}

impl StyleEditorUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.style_editor.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(shown) = &state.style_editor else {
            self.draft = None;
            return;
        };
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut asked) = (true, Vec::new());
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, WINDOW);
            self.contents(ui, shown, &mut asked);
        });
        if !open {
            asked.push(GuiStyleEditorAction::Close);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::StyleEditor));
    }

    fn contents(&mut self, ui: &Ui, shown: &GuiStyleEditor, asked: &mut Vec<GuiStyleEditorAction>) {
        toolbar(ui, shown, asked);
        ui.separator();
        let height = -FOOTER_HEIGHT;
        let tree = ui.child_window("##style-tree").size([TREE_WIDTH, height]);
        tree.build(|| self.draw_tree(ui, shown, asked));
        ui.same_line();
        let pages = ui.child_window("##style-pages").size([0., height]);
        pages.build(|| draw_pages(ui, shown, asked));
        footer(ui, asked);
        self.draw_new_style(ui, shown, asked);
    }

    fn draw_tree(
        &mut self,
        ui: &Ui,
        shown: &GuiStyleEditor,
        asked: &mut Vec<GuiStyleEditorAction>,
    ) {
        ui.set_next_item_width(-1.);
        let list = ui.drop_list("##style-scope", SCOPES[self.scope]);
        list.name("Style Scope").choose(&mut self.scope, &SCOPES);
        ui.plain_text("Dimension");
        let only_offered = self.scope == 1;
        for (name, _) in shown.styles.iter().filter(|(_, on)| *on || !only_offered) {
            let row = ui.choice_row_config(name);
            if row.selected(*name == shown.selected).build() {
                asked.push(GuiStyleEditorAction::Select(name.clone()));
            }
        }
    }

    fn draw_new_style(
        &mut self,
        ui: &Ui,
        shown: &GuiStyleEditor,
        asked: &mut Vec<GuiStyleEditorAction>,
    ) {
        let Some(suggested) = &shown.new_style else {
            self.draft = None;
            return;
        };
        let (name, in_standard) = self.draft.get_or_insert_with(|| {
            ui.open_popup(NEW_STYLE);
            (suggested.clone(), true)
        });
        if let Some(_modal) = ui.modal_dialog(NEW_STYLE) {
            draw_new_style_body(ui, name, in_standard, asked);
        }
    }
}

fn draw_new_style_body(
    ui: &Ui,
    name: &mut String,
    in_standard: &mut bool,
    asked: &mut Vec<GuiStyleEditorAction>,
) {
    input(ui, "Name", name, true);
    crate::accessibility::checkbox(ui, "Add to standard", in_standard, true);
    let accepted = button(ui, "OK", !name.trim().is_empty());
    ui.same_line();
    if button(ui, "Cancel", true) || ui.is_key_pressed_no_repeat(Key::Escape) {
        asked.push(GuiStyleEditorAction::CancelName);
    } else if accepted {
        asked.push(GuiStyleEditorAction::Create(name.clone(), *in_standard));
    }
}

fn toolbar(ui: &Ui, shown: &GuiStyleEditor, asked: &mut Vec<GuiStyleEditorAction>) {
    let buttons = [
        ("Back", shown.can_go_back, GuiStyleEditorAction::Back),
        ("New", true, GuiStyleEditorAction::AskName),
        ("Save", shown.changed, GuiStyleEditorAction::Save),
        ("Reset", shown.changed, GuiStyleEditorAction::Reset),
    ];
    for (label, enabled, action) in buttons {
        if button(ui, label, enabled) {
            asked.push(action);
        }
        ui.same_line();
    }
    ui.plain_text(&shown.selected);
}

fn draw_pages(ui: &Ui, shown: &GuiStyleEditor, asked: &mut Vec<GuiStyleEditorAction>) {
    let Some(_tabs) = ui.tab_bar("##dimension-style") else {
        return;
    };
    let mut events = Vec::new();
    for page in &shown.pages {
        if let Some(_tab) = ui.page_tab(&page.title) {
            PropertyPanelRenderer::draw_page(ui, &mut page.clone(), &mut events);
        }
    }
    asked.extend(events.into_iter().filter_map(|event| match event {
        PropertyPanelEvent::FieldChanged { field_id, value } => {
            Some(GuiStyleEditorAction::Set(field_id, value))
        }
        _ => None,
    }));
}

/// A drawing keeps its own styles, and there is no library to import from.
fn footer(ui: &Ui, asked: &mut Vec<GuiStyleEditorAction>) {
    ui.separator();
    ui.plain_text("The styles are in the drawing. There is no style library to write to.");
    if button(ui, "Save and Close", true) {
        asked.push(GuiStyleEditorAction::SaveAndClose);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiStyleEditorAction::Close);
    }
}
