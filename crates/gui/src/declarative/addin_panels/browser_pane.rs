// SPDX-License-Identifier: GPL-2.0-only
//! The trees of the add-ins beside the Model browser (#4423).

use super::{pen::PanelPen, readouts, text_drafts::TextDrafts};
use crate::{
    DeclarativeGuiEvent, GuiAccessibleRole as Role,
    accessible_controls::AccessibleControls,
    widget_abi::{DockSide, dock_window_at, dock_window_beside},
};
use imgui::{MouseButton, TreeNodeFlags, Ui};
use oblikovati_api::{
    types::{BrowserNodeStatus, CALLOUT_ERROR, CALLOUT_INFO, CALLOUT_SUCCESS, CALLOUT_WARNING},
    wire::{BrowserNodeSpec, BrowserPaneSpec, PanelControlSpec},
};
use oblikovati_command_core::AddInPanelEvent;

const MODEL: &str = "Model";
const FIRST_WIDTH: f32 = 280.;
const MOST_TRIES: u8 = 4;
/// The number of cells of an icon on each side.
const ICON_EDGE: u32 = 16;

/// The number of frames that a pane waits for the dock of the Model browser.
#[derive(Default)]
pub(super) struct PanePlace {
    tries: u8,
    placed: bool,
}

impl PanePlace {
    pub(super) fn follow(&mut self, spec: &BrowserPaneSpec) {
        if self.placed {
            return;
        }
        let title = window_title(spec);
        self.placed = dock_window_beside(&title, MODEL);
        self.tries += 1;
        if !self.placed && self.tries > MOST_TRIES {
            self.placed = dock_window_at(&title, DockSide::Left, FIRST_WIDTH);
        }
    }
}

pub(super) fn draft_name(pane: &str) -> String {
    format!("pane/{pane}")
}

pub(super) fn window_title(spec: &BrowserPaneSpec) -> String {
    format!("{}###addin-pane-{}", spec.title, spec.id)
}

pub(super) fn draw(
    ui: &Ui,
    spec: &BrowserPaneSpec,
    focused: bool,
    area: [f32; 4],
    drafts: &mut TextDrafts,
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    let avail = area[3] - area[1];
    let height = if avail > 0. { avail } else { 240. };
    let cond = imgui::Condition::FirstUseEver;
    let window = ui
        .window(window_title(spec))
        .position([area[0], area[1]], cond)
        .size([FIRST_WIDTH, height], cond)
        .collapsible(false);
    window
        .focused(focused)
        .build(|| draw_pane_contents(ui, spec, drafts, out));
}

fn draw_pane_contents(
    ui: &Ui,
    spec: &BrowserPaneSpec,
    drafts: &mut TextDrafts,
    out: &mut Vec<DeclarativeGuiEvent>,
) {
    crate::accessibility::record_current_window(ui, Role::Dialog, &spec.title);
    let panel = draft_name(&spec.id);
    let width = ui.content_region_avail()[0];
    let mut pen = PanelPen {
        ui,
        panel: &panel,
        width,
        drafts,
        out,
    };
    for node in spec.nodes.iter().flatten() {
        draw_node(&mut pen, spec, node);
    }
}

fn draw_node(pen: &mut PanelPen, pane: &BrowserPaneSpec, node: &BrowserNodeSpec) {
    if node.visible.as_deref() == Some(&false) {
        return;
    }
    let ui = pen.ui;
    draw_icon(pen, node);
    let open = push_row(ui, node);
    let toggled = ui.is_item_toggled_open();
    if let Some(gesture) = gesture(ui, toggled, open.is_some()) {
        send(pen, (pane, node), gesture, "");
    }
    draw_menu(pen, pane, node);
    draw_tooltip(ui, node);
    if open.is_some() {
        for child in node.children.iter().flat_map(|children| children.iter()) {
            draw_node(pen, pane, child);
        }
    }
}

fn push_row<'ui>(ui: &'ui Ui, node: &BrowserNodeSpec) -> Option<imgui::TreeNodeToken<'ui>> {
    let color = status_color(ui, &node.status);
    let _color = color.map(|color| ui.push_style_color(imgui::StyleColor::Text, color));
    let row = ui.tree_node_config(format!("{}###{}", row_text(node), node.id));
    let row = row
        .flags(TreeNodeFlags::SPAN_AVAIL_WIDTH | TreeNodeFlags::OPEN_ON_ARROW)
        // The person opens and closes a node; the value of the add-in is only its first state.
        .opened(node.expanded, imgui::Condition::FirstUseEver)
        .selected(node.selected)
        .leaf(node.children.as_deref().is_none_or(|it| it.is_empty()));
    let open = row.push();
    crate::accessibility::record_tree_item(ui, &row_text(node), true);
    open
}

fn row_text(node: &BrowserNodeSpec) -> String {
    match node.badge_text.is_empty() {
        true => node.label.clone(),
        false => format!("{} [{}]", node.label, node.badge_text),
    }
}

fn gesture(ui: &Ui, toggled: bool, open: bool) -> Option<&'static str> {
    if toggled {
        return Some(if open { "expand" } else { "collapse" });
    }
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
        return Some("double");
    }
    ui.is_item_clicked().then_some("select")
}

fn status_color(ui: &Ui, status: &BrowserNodeStatus) -> Option<[f32; 4]> {
    let severity = match &*status.0 {
        "active" => CALLOUT_INFO,
        "valid" => CALLOUT_SUCCESS,
        "stale" | "warning" => CALLOUT_WARNING,
        "error" => CALLOUT_ERROR,
        "suppressed" => return Some(crate::theme::text_muted(ui)),
        _ => return None,
    };
    Some(readouts::severity_color(ui, severity))
}

/// A color is not sufficient for each person, thus the tooltip also gives the status.
fn draw_tooltip(ui: &Ui, node: &BrowserNodeSpec) {
    let status = &node.status.0;
    if !ui.is_item_hovered() || (node.tooltip.is_empty() && status.is_empty()) {
        return;
    }
    ui.tooltip(|| {
        for line in [node.tooltip.as_str(), status]
            .into_iter()
            .filter(|line| !line.is_empty())
        {
            ui.plain_text(line);
        }
    });
}

fn draw_menu(pen: &mut PanelPen, pane: &BrowserPaneSpec, node: &BrowserNodeSpec) {
    let ui = pen.ui;
    let items = node.menu.as_deref().unwrap_or_default();
    let popup = format!("##menu-{}", node.id);
    if !items.is_empty() && ui.is_item_clicked_with_button(MouseButton::Right) {
        ui.open_popup(&popup);
    }
    let Some(_menu) = ui.popup_menu(&popup) else {
        return;
    };
    for item in items {
        let row = ui.menu_row_config(format!("{}##{}", item.label, item.id));
        if row.enabled(!item.disabled).build() {
            send(pen, (pane, node), "menu", &item.id);
        }
    }
}

fn send(
    pen: &mut PanelPen,
    (pane, node): (&BrowserPaneSpec, &BrowserNodeSpec),
    gesture: &'static str,
    menu_item: &str,
) {
    pen.send(AddInPanelEvent::BrowserNodeUsed {
        pane: pane.id.clone(),
        node: node.id.clone(),
        gesture,
        menu_item: menu_item.to_owned(),
    });
}

/// Draw the picture of the node at the start of its row.
fn draw_icon(pen: &mut PanelPen, node: &BrowserNodeSpec) {
    if node.icon_svg.is_empty() {
        return;
    }
    let ui = pen.ui;
    let at = pen.at(&PanelControlSpec {
        id: node.id.clone(),
        ..Default::default()
    });
    let draw = |svg: &str| crate::icons::raster::picture_of_svg(svg, ICON_EDGE);
    match pen.drafts.picture(&at, &node.icon_svg, draw) {
        Ok(picture) => {
            let cells = super::canvas::Cells::of(picture);
            let edge = ui.text_line_height();
            super::canvas::draw_cells(ui, &cells, [edge; 2]);
            ui.same_line_with_spacing(0., 2.);
        }
        Err(cause) => ui.colored_text(crate::theme::error_accent(ui), cause),
    }
}
