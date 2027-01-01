// SPDX-License-Identifier: GPL-2.0-only
//! The layers of a part and their folders in the Model Browser (#4260, #4429, #4405).

use crate::accessibility::record_last_item_checked;
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiBrowserChoice, GuiBrowserLayer, GuiCommandState, GuiLayerChoice,
    GuiShellAction,
};
use imgui::{Condition, Direction, StyleColor, Ui};
use std::collections::BTreeSet;

pub(crate) const BRANCH: &str = "Collections / Layers";
/// A longer list has an arrow at each end, and the branches below it stay in the view.
const MOST_ROWS: usize = 20;
/// Distance in pixels from a folder to the rows in it.
const INDENT: f32 = 18.;
const ROW: GuiAccessibleRole = GuiAccessibleRole::TreeItem;
/// Width in pixels of the color at the end of a row.
const SWATCH: f32 = 10.;

/// What the user sees of a long list: its first row, and the folders that the user closed.
#[derive(Debug, Default)]
pub(crate) struct LayerListView {
    first: usize,
    closed: BTreeSet<String>,
}

impl LayerListView {
    /// The rows that are not in a closed folder.
    fn open_rows<'a>(&self, layers: &'a [GuiBrowserLayer]) -> Vec<&'a GuiBrowserLayer> {
        let mut closed_at = None;
        let is_open = |layer: &&GuiBrowserLayer| {
            if closed_at.is_some_and(|depth| layer.depth > depth) {
                return false;
            }
            let is_closed = layer.is_folder && self.closed.contains(&layer.id);
            closed_at = is_closed.then_some(layer.depth);
            true
        };
        layers.iter().filter(is_open).collect()
    }

    /// Keep the list full when rows went away.
    fn clamp(&mut self, rows: usize) {
        self.first = self.first.min(rows.saturating_sub(MOST_ROWS));
    }

    fn toggle(&mut self, folder: &str) {
        if !self.closed.remove(folder) {
            self.closed.insert(folder.into());
        }
    }
}

/// Example: `LayerRows { ui, state }.draw(&browser.layers, view, actions)` below the open branch.
pub(crate) struct LayerRows<'a> {
    pub ui: &'a Ui,
    pub state: &'a GuiCommandState,
}

impl LayerRows<'_> {
    pub(crate) fn draw(
        &self,
        layers: &[GuiBrowserLayer],
        view: &mut LayerListView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let rows = view.open_rows(layers);
        view.clamp(rows.len());
        let last = rows.len().saturating_sub(MOST_ROWS);
        if last > 0 && self.arrow("Scroll Up", Direction::Up, view.first > 0) {
            view.first = view.first.saturating_sub(MOST_ROWS / 2);
        }
        let first = view.first;
        for layer in rows.into_iter().skip(first).take(MOST_ROWS) {
            self.indented_row(layer, view, actions);
        }
        if last > 0 && self.arrow("Scroll Down", Direction::Down, view.first < last) {
            view.first += MOST_ROWS / 2;
        }
    }

    fn arrow(&self, label: &str, direction: Direction, enabled: bool) -> bool {
        let _off = self.ui.begin_disabled(!enabled);
        let clicked = self.ui.arrow_button(format!("##{label}"), direction);
        crate::accessibility::record_button(self.ui, label, enabled);
        clicked && enabled
    }

    fn indented_row(
        &self,
        layer: &GuiBrowserLayer,
        view: &mut LayerListView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _id = self.ui.push_id(format!("layer-{}", layer.id));
        // An indent of zero would be the usual indent of the style.
        let indent = INDENT * layer.depth as f32;
        if indent > 0. {
            self.ui.indent_by(indent);
        }
        self.row(layer, view, actions);
        if indent > 0. {
            self.ui.unindent_by(indent);
        }
    }

    fn row(
        &self,
        layer: &GuiBrowserLayer,
        view: &mut LayerListView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let clicked = self.name_is_clicked(layer, view);
        self.swatch(layer);
        if clicked {
            let (id, toggle) = (layer.id.clone(), self.ui.io().key_ctrl);
            actions.push(self.ask(GuiLayerChoice::Select { id, toggle }.into()));
        }
        if self.ui.is_item_hovered() {
            self.ui.tip_text(layer_facts(layer));
        }
        self.menu(layer, actions);
    }

    /// A layer that is not visible has a faded name.
    fn name_is_clicked(&self, layer: &GuiBrowserLayer, view: &mut LayerListView) -> bool {
        let color = self.ui.style_color(StyleColor::TextDisabled);
        let _faded = (!layer.visible).then(|| self.ui.push_style_color(StyleColor::Text, color));
        if layer.is_folder {
            return self.folder(layer, view);
        }
        let row = self.ui.choice_row_config(&layer.name);
        let clicked = row.selected(layer.is_selected).build();
        record_last_item_checked(self.ui, ROW, &layer.name, true, Some(layer.is_selected));
        clicked
    }

    /// A click on the arrow only opens or closes the folder. Returns a click on the name.
    fn folder(&self, folder: &GuiBrowserLayer, view: &mut LayerListView) -> bool {
        let is_open = !view.closed.contains(&folder.id);
        let node = self.ui.tree_node_config(&folder.name);
        let node = node.opened(is_open, Condition::Always).open_on_arrow(true);
        drop(node.selected(folder.is_selected).push());
        record_last_item_checked(self.ui, ROW, &folder.name, true, Some(folder.is_selected));
        let on_arrow = self.ui.is_item_toggled_open();
        if on_arrow {
            view.toggle(&folder.id);
        }
        self.ui.is_item_clicked() && !on_arrow
    }

    fn swatch(&self, layer: &GuiBrowserLayer) {
        let Some(color) = layer.color else {
            return;
        };
        let ([_, top], [right, bottom]) = (self.ui.item_rect_min(), self.ui.item_rect_max());
        let middle = (top + bottom) / 2.;
        let low = [right - 2. * SWATCH, middle - SWATCH / 2.];
        let high = [right - SWATCH, middle + SWATCH / 2.];
        let fill = color.map(|part| f32::from(part) / 255.);
        let list = self.ui.get_window_draw_list();
        list.add_rect(low, high, fill).filled(true).build();
    }

    fn ask(&self, choice: GuiBrowserChoice) -> GuiShellAction {
        GuiShellAction::BrowserChoice {
            document: self.state.document.unwrap_or(0),
            choice,
        }
    }

    fn menu(&self, layer: &GuiBrowserLayer, actions: &mut Vec<GuiShellAction>) {
        let Some(_menu) = self.ui.item_menu(None) else {
            return;
        };
        for (label, checked, choice) in choices(layer) {
            let row = self.ui.menu_row_config(label).selected(checked);
            if row.enabled(!self.state.transaction_open).build() {
                actions.push(self.ask(choice));
            }
        }
    }
}

impl From<GuiLayerChoice> for GuiBrowserChoice {
    fn from(choice: GuiLayerChoice) -> Self {
        Self::Layers(choice)
    }
}

/// Example: `2 bodies, reference`.
fn layer_facts(layer: &GuiBrowserLayer) -> String {
    let noun = match (layer.is_folder, layer.member_count) {
        (false, 1) => "body",
        (false, _) => "bodies",
        (true, 1) => "layer",
        (true, _) => "layers",
    };
    let lock = if layer.is_locked { ", reference" } else { "" };
    format!("{} {noun}{lock}", layer.member_count)
}

type MenuChoice = (&'static str, bool, GuiBrowserChoice);

fn choices(layer: &GuiBrowserLayer) -> Vec<MenuChoice> {
    let mut choices: Vec<MenuChoice> = match layer.is_folder {
        true => folder_choices(&layer.id).into(),
        false => layer_choices(layer).into(),
    };
    if layer.depth > 0 {
        let take_out = GuiLayerChoice::TakeOut(layer.id.clone());
        choices.push(("Move out of Folder", false, take_out.into()));
    }
    choices
}

fn folder_choices(id: &str) -> [MenuChoice; 2] {
    let take = GuiLayerChoice::TakeSelected(id.into());
    let delete = GuiLayerChoice::DeleteFolder(id.into());
    [
        ("Move Selected Layers Here", false, take.into()),
        ("Delete Folder", false, delete.into()),
    ]
}

fn layer_choices(layer: &GuiBrowserLayer) -> [MenuChoice; 3] {
    let id = || layer.id.clone();
    let (visible, locked) = (!layer.visible, !layer.is_locked);
    [
        (
            "Visibility",
            layer.visible,
            GuiBrowserChoice::LayerVisible { id: id(), visible },
        ),
        (
            "Reference",
            layer.is_locked,
            GuiBrowserChoice::LayerLocked { id: id(), locked },
        ),
        ("Delete", false, GuiBrowserChoice::DeleteLayer(id())),
    ]
}
