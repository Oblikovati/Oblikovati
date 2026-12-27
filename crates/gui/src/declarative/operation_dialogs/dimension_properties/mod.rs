// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension Properties window: the tolerance and the decimals of one sketch dimension, and
//! the dimension settings of its document (#4430). The host owns the values.

mod dimension_page;
mod document_draft;
mod document_page;
mod draft;
#[cfg(test)]
mod tests;
mod types;

use super::rows::button;
use crate::accessibility::record_last_item_checked;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAccessibleRole, GuiCommandState, GuiDimensionAction, GuiShellAction};
use document_draft::DocumentDraft;
use draft::DimensionDraft;
use imgui::{Key, TabItem, TabItemFlags, TabItemToken, Ui};
use oblikovati_foundation::ToleranceFormat;
pub use types::{GuiDimensionChange, GuiDimensionProperties, GuiDimensionPropertiesChange};

const WINDOW: &str = "Dimension Properties";
const POSITION: [f32; 2] = [420., 180.];
const SIZE: [f32; 2] = [460., 520.];
const FOOTER_HEIGHT: f32 = 40.;
/// The name of the undo step, which is also the title of a refusal.
const CHANGE: &str = "Set Dimension and Tolerance Settings";
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.];
const PRECISIONS: [i64; 7] = [0, 1, 2, 3, 4, 5, 6];

/// Presentation-owned state of the window: what the user typed and did not apply.
#[derive(Default)]
pub(crate) struct DimensionPropertiesUi {
    dock: DockableState,
    /// The values that the drafts came from.
    shown: Option<GuiDimensionProperties>,
    dimension: DimensionDraft,
    document: DocumentDraft,
    focus_name: bool,
    /// The window opens with the page of the dimension, and not with the last page.
    show_dimension: bool,
    /// The window of a refusal is open.
    refused: bool,
}

impl DockableWindow for DimensionPropertiesUi {}

impl DimensionPropertiesUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.dimension_properties.is_some());
    }

    /// Take the values of the host. The same values keep what the user typed.
    fn follow(&mut self, state: &GuiCommandState) {
        let Some(new) = &state.dimension_properties else {
            self.shown = None;
            return;
        };
        if self.shown.as_ref() == Some(new) {
            return;
        }
        self.apply_host_update(new);
        self.shown = Some(new.clone());
    }

    fn apply_host_update(&mut self, new: &GuiDimensionProperties) {
        let key = |s: &GuiDimensionProperties| (s.document, s.parameter);
        match &self.shown {
            Some(old) if new.differs_in_refusal(old) => {
                self.dimension.dirty |= new.refusal.is_some();
                self.focus_name = true;
            }
            Some(old) if key(old) == key(new) => {
                self.dimension.applied(new);
                self.document = DocumentDraft::of(&new.settings);
            }
            _ => {
                self.dimension = DimensionDraft::of(new);
                self.document = DocumentDraft::of(&new.settings);
                (self.focus_name, self.show_dimension) = (true, true);
            }
        }
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.follow(state);
        let Some(shown) = self.shown.clone() else {
            return;
        };
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut asked) = (true, None);
        Self::dockable_window(ui, WINDOW, &mut open)
            .build(|| asked = self.draw_window_body(ui, &shown));
        let closed = (!open).then_some(GuiDimensionAction::CloseProperties);
        actions.extend(asked.or(closed).map(GuiShellAction::Dimension));
    }

    fn draw_window_body(
        &mut self,
        ui: &Ui,
        shown: &GuiDimensionProperties,
    ) -> Option<GuiDimensionAction> {
        crate::accessibility::record_dialog(ui, WINDOW);
        ui.child_window("##dimension-pages")
            .size([0., -FOOTER_HEIGHT])
            .build(|| self.draw_pages(ui, shown));
        ui.separator();
        let mut asked = self.draw_footer(ui, shown);
        if self.draw_refusal(ui, shown) {
            asked = Some(GuiDimensionAction::DismissRefusal);
        }
        asked
    }

    fn draw_pages(&mut self, ui: &Ui, shown: &GuiDimensionProperties) {
        let Some(_tabs) = ui.tab_bar("##dimension-properties") else {
            return;
        };
        let is_forced = std::mem::take(&mut self.show_dimension);
        if let Some(_tab) = first_tab(ui, "Dimension Settings", is_forced) {
            let focus = std::mem::take(&mut self.focus_name);
            dimension_page::draw(ui, shown, &mut self.dimension, focus);
        }
        if let Some(_tab) = ui.page_tab("Document Settings") {
            document_page::draw(ui, &mut self.document);
        }
    }

    fn draw_footer(
        &mut self,
        ui: &Ui,
        shown: &GuiDimensionProperties,
    ) -> Option<GuiDimensionAction> {
        let mut asked = None;
        if button(ui, "OK", true) {
            let close = GuiDimensionAction::CloseProperties;
            asked = Some(self.change(shown, true).unwrap_or(close));
        }
        ui.same_line();
        if button(ui, "Apply", self.dimension.dirty || self.document.dirty) {
            asked = self.change(shown, false);
        }
        ui.same_line();
        if self.cancel_requested(ui) {
            asked = Some(GuiDimensionAction::CloseProperties);
        }
        asked
    }

    fn cancel_requested(&self, ui: &Ui) -> bool {
        let escape =
            !self.refused && ui.is_window_focused() && ui.is_key_pressed_no_repeat(Key::Escape);
        button(ui, "Cancel", true) || escape
    }

    /// The changes of both pages; `None` when the user changed nothing that can be applied.
    fn change(
        &mut self,
        shown: &GuiDimensionProperties,
        close: bool,
    ) -> Option<GuiDimensionAction> {
        let settings = self.document.dirty.then(|| self.document.change());
        let dimension = self
            .dimension
            .dirty
            .then(|| self.dimension.change(shown))
            .flatten();
        if settings.is_none() && dimension.is_none() {
            return None;
        }
        self.dimension.dirty &= dimension.is_none();
        self.document.dirty = false;
        Some(Self::apply_properties_action(
            shown, settings, dimension, close,
        ))
    }

    fn apply_properties_action(
        shown: &GuiDimensionProperties,
        settings: Option<oblikovati_api::wire::ParameterSettingsInfo>,
        dimension: Option<GuiDimensionChange>,
        close: bool,
    ) -> GuiDimensionAction {
        let change = GuiDimensionPropertiesChange {
            document: shown.document,
            parameter: shown.parameter,
            settings,
            dimension,
            close,
        };
        GuiDimensionAction::ApplyProperties(Box::new(change))
    }

    /// The window with the cause of a refusal; true when the user closed it.
    fn draw_refusal(&mut self, ui: &Ui, shown: &GuiDimensionProperties) -> bool {
        let is_new = shown.refusal.is_some() && !self.refused;
        self.refused = shown.refusal.is_some();
        if is_new {
            ui.open_popup(CHANGE);
        }
        let Some(cause) = &shown.refusal else {
            return false;
        };
        let Some(_modal) = ui.modal_dialog(CHANGE) else {
            return false;
        };
        draw_refusal_body(ui, cause)
    }
}

fn draw_refusal_body(ui: &Ui, cause: &str) -> bool {
    ui.plain_text("Problems were found while this command ran.");
    let details = ui.tree_node("Details");
    crate::accessibility::record_tree_item(ui, "Details", true);
    if details.is_some() {
        ui.plain_text(cause);
    }
    let closed = ui.push_button("Cancel") || ui.is_key_pressed_no_repeat(Key::Escape);
    if closed {
        ui.close_current_popup();
    }
    closed
}

/// A list with the numbers of decimals; true when the user chose a different number.
fn choose_precision(ui: &Ui, label: &str, decimals: &mut i64) -> bool {
    let labels = PRECISIONS.map(ToleranceFormat::precision_label);
    let row = PRECISIONS.iter().position(|number| number == decimals);
    let mut chosen = row.unwrap_or(PRECISIONS.len());
    let list = ui.drop_list(label, ToleranceFormat::precision_label(*decimals));
    let changed = list
        .name(label.trim_start_matches('#'))
        .choose(&mut chosen, &labels);
    if changed {
        *decimals = PRECISIONS[chosen];
    }
    changed
}

fn first_tab<'ui>(ui: &'ui Ui, label: &str, is_forced: bool) -> Option<TabItemToken<'ui>> {
    let flags = if is_forced {
        TabItemFlags::SET_SELECTED
    } else {
        TabItemFlags::empty()
    };
    let page = TabItem::new(label).flags(flags).begin(ui);
    let is_shown = Some(page.is_some());
    record_last_item_checked(ui, GuiAccessibleRole::Tab, label, true, is_shown);
    page
}
