// SPDX-License-Identifier: GPL-2.0-only
//! Definition rows and their placement, edit, and properties commands in the model browser.
use super::{BrowserTree, BrowserView, GuiShellAction, StyleColor};

impl BrowserTree<'_> {
    pub(super) fn blocks(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        if self.browser.block_definitions.is_empty() {
            return;
        }
        if let Some(_blocks) = self.branch("Blocks", true) {
            for (index, name) in self.browser.block_definitions.iter().enumerate() {
                self.block_definition(index, name, view, actions);
            }
        }
    }
    fn block_definition(
        &self,
        index: usize,
        name: &str,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _id = self.ui.push_id(format!("block-def-{index}"));
        let position = self.ui.cursor_screen_pos();
        crate::widget_abi::selectable(self.ui, "##block-definition", false, true);
        if !name.is_empty() {
            crate::widget_abi::literal_text(
                self.ui,
                position,
                self.ui.style_color(StyleColor::Text),
                name,
            );
        }
        let Some(_menu) = self.ui.begin_popup_context_item() else {
            return;
        };
        let place = GuiShellAction::PlaceSketchBlock(name.into());
        if self
            .ui
            .menu_item_config("Place Block")
            .enabled(place.dispatchable(self.state))
            .build()
        {
            actions.push(place);
        }
        let edit =
            GuiShellAction::SketchBlock(crate::GuiSketchBlockAction::EditDefinition(name.into()));
        if self
            .ui
            .menu_item_config("Edit Block")
            .enabled(edit.dispatchable(self.state))
            .build()
        {
            actions.push(edit);
        }
        if self.ui.menu_item("Properties") {
            let props = self
                .state
                .sketch_block
                .definition_properties
                .iter()
                .find(|p| p.name == name)
                .cloned()
                .unwrap_or_else(|| crate::GuiBlockDefinitionProperties {
                    name: name.into(),
                    ..Default::default()
                });
            let style = self
                .browser
                .block_definition_styles
                .get(name)
                .cloned()
                .unwrap_or_default();
            view.geometry.request_block_definition(props, style);
        }
    }
}
