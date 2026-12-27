// SPDX-License-Identifier: GPL-2.0-only
//! The views of a sheet in the Model Browser. Each view has its changes and the views that come
//! from it below its own row, at all levels (#4434).

use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiDrawingSheetAction as Sheet, GuiShellAction,
    accessibility::{menu_item, menu_item_enabled, record_last_item_checked},
    application::workspace_layout::browser_view::BrowserView,
    browser::browser_art::{prefix, tree_label_anchor},
    declarative::accessible_values::menu_item_checked,
    declarative::view_models::drawing::{
        GuiDrawingBaseViewDefinition as ViewRow, GuiDrawingSheetRecipe,
    },
    icons::IconGlyph,
};
use imgui::{Condition, MouseButton, TreeNodeToken, Ui};
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL, DRAWING_VIEW_SECTION};
use oblikovati_foundation::{SheetItem, SheetItemKind};

/// The kinds of items that the user can change in a window.
const WITH_EDITOR: [SheetItemKind; 5] = [
    SheetItemKind::Break,
    SheetItemKind::BreakOut,
    SheetItemKind::Slice,
    SheetItemKind::Overlay,
    SheetItemKind::Sketch,
];

pub(crate) struct DrawingViewRows<'a> {
    pub ui: &'a Ui,
    pub sheet: &'a GuiDrawingSheetRecipe,
    pub drawing: Option<u64>,
    pub expansion: Option<bool>,
}

/// One row of the tree.
struct Node<'a> {
    id: String,
    label: &'a str,
    glyph: IconGlyph,
    selected: bool,
    is_leaf: bool,
}

type Actions = Vec<GuiShellAction>;

impl DrawingViewRows<'_> {
    /// The row of `view` with all that is below it. `label` is the text of the row.
    pub(crate) fn show(
        &self,
        (view, label): (&ViewRow, &str),
        browser: &mut BrowserView,
        actions: &mut Actions,
    ) {
        let sketch = view.section_sketch();
        let node = self.view_node(view, label, sketch.is_some(), browser);
        let token = self.node(&node, browser);
        if self.is_chosen() {
            browser.select_drawing_view(&view.name);
        }
        if self.is_double_clicked() {
            let view = view.name.clone();
            self.act(actions, |drawing| Sheet::EditView { drawing, view });
        }
        if token.is_some() {
            self.below_view(view, sketch.as_deref(), browser, actions);
        }
    }

    fn view_node<'a>(
        &self,
        view: &'a ViewRow,
        label: &'a str,
        has_sketch: bool,
        browser: &BrowserView,
    ) -> Node<'a> {
        let has_children = self.children(view).next().is_some();
        Node {
            id: format!("draw-view-{}", view.name),
            label,
            glyph: view_glyph(view),
            selected: browser.selected_drawing_view.as_deref() == Some(&view.name),
            is_leaf: !has_children && view.items.is_empty() && !has_sketch,
        }
    }

    /// The views that come from `view`.
    fn children<'b>(&'b self, view: &'b ViewRow) -> impl Iterator<Item = &'b ViewRow> {
        let views = self.sheet.views.iter();
        views.filter(|it| it.parent_view.as_deref() == Some(&view.name))
    }

    fn below_view(
        &self,
        view: &ViewRow,
        sketch: Option<&str>,
        browser: &mut BrowserView,
        actions: &mut Actions,
    ) {
        self.items(view, "", browser, actions);
        if let Some(sketch) = sketch {
            let id = format!("draw-line-{}", view.name);
            drop(self.node(&leaf(id, sketch, IconGlyph::CreateSketch), browser));
        }
        for child in self.children(view) {
            self.show((child, &child_label(child)), browser, actions);
        }
    }

    /// The items of a view that belong below `owner`: a sketch is below the item that uses it.
    fn items(&self, view: &ViewRow, owner: &str, browser: &mut BrowserView, actions: &mut Actions) {
        for item in &view.items {
            let user = view.items.iter().find(|it| it.sketch == item.name);
            if user.map_or("", |user| user.name.as_str()) == owner {
                self.item((view, item), browser, actions);
            }
        }
    }

    fn item(
        &self,
        (view, item): (&ViewRow, &SheetItem),
        browser: &mut BrowserView,
        actions: &mut Actions,
    ) {
        let node = item_node(item, browser);
        let token = self.node(&node, browser);
        let menu = format!("##item-menu-{}", node.id);
        self.follow_item_clicks(item, &menu, browser, actions);
        if let Some(_menu) = self.ui.popup_menu(&menu) {
            self.item_menu(item, actions);
        }
        if token.is_some() && !node.is_leaf {
            self.items(view, &item.name, browser, actions);
        }
    }

    /// Read the pointer over the row of `item`, which was drawn last.
    fn follow_item_clicks(
        &self,
        item: &SheetItem,
        menu: &str,
        browser: &mut BrowserView,
        actions: &mut Actions,
    ) {
        let right = self.ui.is_item_hovered() && self.ui.is_mouse_released(MouseButton::Right);
        if self.is_chosen() || right {
            browser.select_drawing_item(&item.view, &item.name);
            self.select_item(item, actions);
        }
        if right {
            self.ui.open_popup(menu);
        }
        if self.is_double_clicked() && WITH_EDITOR.contains(&item.kind) {
            self.edit_item(item, actions);
        }
    }

    fn select_item(&self, item: &SheetItem, actions: &mut Actions) {
        self.act_on(item, actions, |drawing, view, item| Sheet::SelectItem {
            drawing,
            view,
            item,
        });
    }

    fn act_on(
        &self,
        item: &SheetItem,
        actions: &mut Actions,
        action: impl FnOnce(u64, String, String) -> Sheet,
    ) {
        let (view, name) = (item.view.clone(), item.name.clone());
        self.act(actions, |drawing| action(drawing, view, name));
    }

    fn edit_item(&self, item: &SheetItem, actions: &mut Actions) {
        self.act_on(item, actions, |drawing, view, item| Sheet::EditItem {
            drawing,
            view,
            item,
        });
    }

    fn item_menu(&self, item: &SheetItem, actions: &mut Actions) {
        let kind = item.kind.label();
        if let Some(cmd) = command_of(item.kind)
            && menu_item(self.ui, &format!("Repeat {kind}"))
        {
            actions.push(GuiShellAction::RunCommand(cmd.into()));
        }
        if WITH_EDITOR.contains(&item.kind) && menu_item(self.ui, &format!("Edit {kind}")) {
            self.edit_item(item, actions);
        }
        if item.kind == SheetItemKind::Crop {
            self.crop_rows(item, actions);
        }
        if menu_item(self.ui, "Delete") {
            self.delete_item(item, actions);
        }
    }

    fn delete_item(&self, item: &SheetItem, actions: &mut Actions) {
        self.act_on(item, actions, |drawing, view, item| Sheet::DeleteItem {
            drawing,
            view,
            item,
        });
    }

    fn crop_rows(&self, item: &SheetItem, actions: &mut Actions) {
        let is_shown = item.shows_lines;
        if menu_item_checked(self.ui, "Display Crop Cut Lines", is_shown) {
            let (view, show) = (item.view.clone(), !is_shown);
            self.act(actions, |drawing| Sheet::ShowCropLines {
                drawing,
                view,
                show,
            });
        }
        // The styles of a drawing have no window yet.
        menu_item_enabled(self.ui, "Edit View Annotation Style", false);
    }

    fn act(&self, actions: &mut Actions, action: impl FnOnce(u64) -> Sheet) {
        actions.extend(self.drawing.map(action).map(GuiShellAction::DrawingSheet));
    }

    fn node(&self, node: &Node<'_>, browser: &BrowserView) -> Option<TreeNodeToken<'_>> {
        let row = self
            .ui
            .tree_node_config(format!("    {}###{}", node.label, node.id));
        let row = row.open_on_arrow(true).default_open(true);
        let row = row.selected(node.selected).leaf(node.is_leaf);
        let token = match self.expansion.filter(|_| !node.is_leaf) {
            Some(open) => row.opened(open, Condition::Always).push(),
            None => row.push(),
        };
        let name = node.label.split(" (").next().unwrap_or(node.label);
        let role = GuiAccessibleRole::TreeItem;
        record_last_item_checked(self.ui, role, name, true, Some(node.selected));
        prefix(self.ui, browser, node.glyph, tree_label_anchor(self.ui));
        token
    }

    fn is_chosen(&self) -> bool {
        self.ui.is_item_clicked() && !self.ui.is_item_toggled_open()
    }

    fn is_double_clicked(&self) -> bool {
        self.ui.is_item_hovered() && self.ui.is_mouse_double_clicked(MouseButton::Left)
    }
}

fn item_node<'a>(item: &'a SheetItem, browser: &BrowserView) -> Node<'a> {
    let id = format!("draw-item-{}-{}", item.view, item.name);
    let selected =
        browser.selected_drawing_item.as_ref() == Some(&(item.view.clone(), item.name.clone()));
    Node {
        selected,
        is_leaf: item.sketch.is_empty(),
        ..leaf(id, &item.name, glyph_of(item.kind))
    }
}

fn leaf(id: String, label: &str, glyph: IconGlyph) -> Node<'_> {
    Node {
        id,
        label,
        glyph,
        selected: false,
        is_leaf: true,
    }
}

fn child_label(view: &ViewRow) -> String {
    let id = view.display_identifier();
    match view.kind {
        DRAWING_VIEW_SECTION => format!("SECTION {id}-{id}"),
        _ => id.to_owned(),
    }
}

fn view_glyph(view: &ViewRow) -> IconGlyph {
    match view.kind {
        DRAWING_VIEW_BASE => IconGlyph::DrawingBase,
        DRAWING_VIEW_DETAIL => IconGlyph::DrawingDetail,
        DRAWING_VIEW_SECTION => IconGlyph::DrawingSection,
        _ => IconGlyph::DrawingProjected,
    }
}

fn glyph_of(kind: SheetItemKind) -> IconGlyph {
    match kind {
        SheetItemKind::Break => IconGlyph::DrawingBreak,
        SheetItemKind::BreakOut => IconGlyph::DrawingBreakOut,
        SheetItemKind::Crop => IconGlyph::DrawingCrop,
        SheetItemKind::Slice => IconGlyph::DrawingSection,
        SheetItemKind::Overlay => IconGlyph::DrawingOverlay,
        SheetItemKind::Sketch => IconGlyph::CreateSketch,
    }
}

/// The command that makes one more item of a kind.
fn command_of(kind: SheetItemKind) -> Option<&'static str> {
    match kind {
        SheetItemKind::Break => Some("Drawing.BreakView"),
        SheetItemKind::BreakOut => Some("Drawing.BreakOut"),
        SheetItemKind::Crop => Some("Drawing.CropView"),
        SheetItemKind::Slice => Some("Drawing.SliceView"),
        SheetItemKind::Overlay => Some("Drawing.OverlayView"),
        SheetItemKind::Sketch => None,
    }
}
