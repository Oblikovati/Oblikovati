// SPDX-License-Identifier: GPL-2.0-only
//! The Material Editor window: Identity, Appearance, and Physical tabs (#4429).

use super::material_types::{GuiMaterial, GuiMaterialAction as Ask, GuiMaterialEditor};
use super::{material_editor_tabs, question::SaveQuestion, types::GuiSaveAnswer};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{DockableWindow, retitled};
use crate::widget_abi::button;
use imgui::Ui;

pub(super) const WINDOW: &str = "Material Editor";
const POSITION: [f32; 2] = [410., 130.];
const SIZE: [f32; 2] = [460., 680.];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MaterialTab {
    #[default]
    Identity,
    Appearance,
    Physical,
}

impl MaterialTab {
    pub(super) const ALL: [Self; 3] = [Self::Identity, Self::Appearance, Self::Physical];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Identity => "Identity",
            Self::Appearance => "Appearance",
            Self::Physical => "Physical",
        }
    }
}

/// The widget state of the window. The host owns the material; the draft has the open changes.
#[derive(Default)]
pub(super) struct MaterialEditorUi {
    dock: DockableState,
    pub(super) tab: MaterialTab,
    /// The material that the draft started from.
    base: GuiMaterial,
    draft: GuiMaterial,
    comments_expanded: bool,
    asks_to_save: bool,
    save_question: SaveQuestion,
}

impl DockableWindow for MaterialEditorUi {}

impl MaterialEditorUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(WINDOW, WINDOW), &self.dock)
    }

    pub(super) fn has_save_prompt(&self) -> bool {
        self.asks_to_save
    }

    pub(super) fn set_open(&self, is_open: bool) {
        self.dock.set_open(is_open);
    }

    fn is_dirty(&self) -> bool {
        self.draft != self.base
    }

    /// Start again from the values of the host when they are different from the last ones.
    fn follow(&mut self, material: &GuiMaterial) {
        if self.base == *material {
            return;
        }
        if self.base.id != material.id {
            self.tab = MaterialTab::Identity;
            self.comments_expanded = false;
        }
        self.asks_to_save = false;
        self.base = material.clone();
        self.draft = material.clone();
    }

    /// Draw the window; the answer is a request for the host.
    pub(super) fn draw(&mut self, ui: &Ui, editor: Option<&GuiMaterialEditor>) -> Option<Ask> {
        let Some(editor) = editor else {
            self.follow(&GuiMaterial::default());
            return None;
        };
        self.follow(&editor.material);
        let title = retitled(&format!("{WINDOW}: {}", self.draft.name), WINDOW);
        Self::fit_dockable(ui, &title, POSITION, SIZE);
        let (mut stays, mut asked) = (true, None);
        Self::dockable_window(ui, &title, &mut stays)
            .without_scroll()
            .build(|| asked = self.draw_body(ui, &editor.refusal));
        if !stays {
            asked = self.cancel();
        }
        asked.or_else(|| self.draw_save_prompt(ui))
    }

    fn draw_body(&mut self, ui: &Ui, refusal: &str) -> Option<Ask> {
        self.draw_tabs(ui);
        ui.separator();
        let lines = if refusal.is_empty() { 1. } else { 2. };
        let footer = lines * ui.frame_height_with_spacing() + 12.;
        self.draw_active_tab(ui, footer);
        if !refusal.is_empty() {
            ui.plain_text(refusal);
        }
        self.draw_footer(ui)
    }

    fn draw_active_tab(&mut self, ui: &Ui, footer: f32) {
        let draft = &mut self.draft;
        match self.tab {
            MaterialTab::Identity => {
                material_editor_tabs::draw_identity(ui, draft, &mut self.comments_expanded, footer);
            }
            MaterialTab::Appearance => {
                material_editor_tabs::draw_appearance(ui, &draft.appearance, footer);
            }
            MaterialTab::Physical => material_editor_tabs::draw_physical(ui, draft, footer),
        }
    }

    fn draw_tabs(&mut self, ui: &Ui) {
        for (idx, tab) in MaterialTab::ALL.into_iter().enumerate() {
            if idx > 0 {
                ui.same_line();
            }
            if draw_tab_button(ui, tab.label(), self.tab == tab) {
                self.tab = tab;
            }
        }
    }

    fn draw_footer(&mut self, ui: &Ui) -> Option<Ask> {
        ui.separator();
        let is_dirty = self.is_dirty();
        let is_accepted = disabled_button(ui, "OK", is_dirty);
        ui.same_line();
        let is_cancelled = button(ui, "Cancel", [70., 0.]);
        ui.same_line();
        let is_applied = disabled_button(ui, "Apply", is_dirty);
        if is_accepted {
            return Some(Ask::Accept(self.changed()));
        }
        if is_applied {
            return Some(Ask::Apply(self.changed()));
        }
        is_cancelled.then(|| self.cancel()).flatten()
    }

    fn changed(&self) -> Box<GuiMaterial> {
        Box::new(self.draft.clone())
    }

    /// Close; open changes cause a question.
    fn cancel(&mut self) -> Option<Ask> {
        self.asks_to_save = self.is_dirty();
        (!self.asks_to_save).then_some(Ask::Close)
    }

    fn draw_save_prompt(&mut self, ui: &Ui) -> Option<Ask> {
        let name = if self.asks_to_save {
            self.draft.name.as_str()
        } else {
            ""
        };
        let answer = self.save_question.draw_prompt(ui, name)?;
        self.asks_to_save = false;
        match answer {
            GuiSaveAnswer::Yes => Some(Ask::Accept(self.changed())),
            GuiSaveAnswer::No => Some(Ask::Close),
            GuiSaveAnswer::Cancel => None,
        }
    }
}

fn draw_tab_button(ui: &Ui, label: &str, active: bool) -> bool {
    let _highlight = active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let clicked = button(ui, label, [0.; 2]);
    crate::accessibility::record_last_item_checked(ui, Role::Button, label, true, Some(active));
    clicked
}

pub(super) fn edit_row_button(ui: &Ui) -> bool {
    let clicked = button(ui, "Edit Material##edit-mat", [0.; 2]);
    crate::accessibility::record_button(ui, "Edit Material", true);
    clicked
}

pub(super) fn disabled_button(ui: &Ui, label: &str, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    let clicked = button(ui, label, [70., 0.]);
    crate::accessibility::record_button(ui, label, enabled);
    clicked && enabled
}
