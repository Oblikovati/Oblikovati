// SPDX-License-Identifier: GPL-2.0-only
//! How a region of an asset browser shows its rows, and the menu that changes it (#4429).

use super::super::text_fit;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const THUMBNAILS: [u16; 5] = [16, 24, 32, 64, 256];

/// Which assets of the document the browser shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Usage {
    #[default]
    All,
    Used,
    Unused,
}

impl Usage {
    pub(super) fn shows(self, is_used: bool) -> bool {
        match self {
            Self::All => true,
            Self::Used => is_used,
            Self::Unused => !is_used,
        }
    }
}

/// The size of the picture that is before the name of a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum RowView {
    #[default]
    Thumbnail,
    List,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum RowOrder {
    #[default]
    Name,
    Kind,
    Color,
    Category,
}

/// How one region shows its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RowDisplay {
    pub(super) usage: Usage,
    pub(super) view: RowView,
    pub(super) order: RowOrder,
    /// The side of a thumbnail in points.
    pub(super) thumbnail: u16,
}

impl Default for RowDisplay {
    fn default() -> Self {
        Self {
            usage: Usage::default(),
            view: RowView::default(),
            order: RowOrder::default(),
            thumbnail: 24,
        }
    }
}

impl RowDisplay {
    /// The side of the picture of a row; zero shows the text only.
    pub(super) fn picture_side(&self, ui: &Ui) -> f32 {
        match self.view {
            RowView::Text => 0.,
            RowView::List => ui.text_line_height(),
            RowView::Thumbnail => f32::from(self.thumbnail),
        }
    }
}

/// The rows of the menu that not each region has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct MenuParts {
    pub(super) has_usage: bool,
    pub(super) has_kind: bool,
}

/// The button of a region with its menu. Example: "Document Display".
pub(super) fn display_menu(ui: &Ui, name: &str, display: &mut RowDisplay, parts: MenuParts) {
    text_fit::same_line_if_fits(ui, text_fit::button_width(ui, "Display"));
    if ui.sign_button(format!("Display##{name}"), name, [0.; 2]) {
        ui.open_popup(name);
    }
    let Some(_menu) = ui.popup_menu(name) else {
        return;
    };
    if parts.has_usage {
        usage_rows(ui, &mut display.usage);
        ui.separator();
    }
    view_rows(ui, &mut display.view);
    ui.separator();
    order_rows(ui, &mut display.order, parts.has_kind);
    ui.separator();
    size_rows(ui, &mut display.thumbnail);
}

fn usage_rows(ui: &Ui, usage: &mut Usage) {
    let usages = [
        ("Show All", Usage::All),
        ("Show Used", Usage::Used),
        ("Show Unused", Usage::Unused),
    ];
    choose(ui, &usages, usage);
}

fn view_rows(ui: &Ui, view: &mut RowView) {
    let views = [
        ("Thumbnail View", RowView::Thumbnail),
        ("List View", RowView::List),
        ("Text View", RowView::Text),
    ];
    choose(ui, &views, view);
}

fn order_rows(ui: &Ui, order: &mut RowOrder, has_kind: bool) {
    choose(ui, &[("Name", RowOrder::Name)], order);
    if has_kind {
        choose(ui, &[("Type", RowOrder::Kind)], order);
    }
    let others = [
        ("Material Color", RowOrder::Color),
        ("Category", RowOrder::Category),
    ];
    choose(ui, &others, order);
}

fn size_rows(ui: &Ui, thumbnail: &mut u16) {
    for side in THUMBNAILS {
        choose(ui, &[(&format!("{side} x {side}"), side)], thumbnail);
    }
}

fn choose<T: Copy + PartialEq>(ui: &Ui, options: &[(&str, T)], current: &mut T) {
    for (label, option) in options {
        let row = ui.menu_row_config(label);
        if row.selected(*current == *option).build() {
            *current = *option;
        }
    }
}

/// The categories of a library. A search opens them; without a search the user does it.
pub(super) fn category_tree(
    ui: &Ui,
    (name, is_search): (&str, bool),
    chosen: &mut String,
    categories: &[(String, usize)],
) {
    let when = match is_search {
        true => imgui::Condition::Always,
        false => imgui::Condition::Once,
    };
    let node = ui.tree_node_config(name).opened(is_search, when).push();
    crate::accessibility::record_tree_item(ui, name, true);
    if node.is_some() {
        category_rows(ui, chosen, categories);
    }
}

fn category_rows(ui: &Ui, chosen: &mut String, categories: &[(String, usize)]) {
    let all = ui.choice_row_config("All categories");
    if all.selected(chosen.is_empty()).build() {
        chosen.clear();
    }
    for (name, count) in categories {
        let row = ui.choice_row_config(format!("{name} ({count})##category"));
        if row.selected(chosen == name).build() {
            chosen.clone_from(name);
        }
    }
}

/// The names of the categories, each with the number of its rows.
pub(super) fn counted<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut found = std::collections::BTreeMap::<&str, usize>::new();
    for name in names.filter(|name| !name.is_empty()) {
        *found.entry(name).or_default() += 1;
    }
    let found = found.into_iter();
    found
        .map(|(name, count)| (name.to_owned(), count))
        .collect()
}
