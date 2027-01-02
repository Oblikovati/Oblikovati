// SPDX-License-Identifier: GPL-2.0-only
//! Card grid rendering for recent documents on Home.
use super::super::{GuiRecentAction, GuiRecentDocument, HomeWorkspace};
use super::{
    accent_row, checkbox, fit_recent_cell, fit_recent_timestamp, metadata_cell, open_action,
};
use crate::GuiShellAction;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const CARD_SIZE: [f32; 2] = [180., 90.];
const MAX_CARDS_PER_ROW: usize = 4;

impl HomeWorkspace {
    /// Cards show a document kind's mark: only an open document has a live picture to offer.
    pub(crate) fn cards(
        &mut self,
        ui: &Ui,
        rows: &[&GuiRecentDocument],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let gap = ui.clone_style().item_spacing[0];
        let (card_w, cols) = recent_card_grid(ui.content_region_avail()[0], gap);
        let hovered = self.draw_card_grid(ui, rows, (card_w, cols), actions);
        self.hover_changed = hovered != self.hovered_card;
        self.hovered_card = hovered;
    }

    fn draw_card_grid(
        &mut self,
        ui: &Ui,
        rows: &[&GuiRecentDocument],
        (card_w, cols): (f32, usize),
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<String> {
        let mut hovered = None;
        for (index, row) in rows.iter().enumerate() {
            if index % cols != 0 {
                ui.same_line();
            }
            ui.group(|| self.card(ui, row, card_w, actions));
            if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::RECT_ONLY) {
                hovered = Some(row.path.clone());
            }
        }
        hovered
    }

    fn card(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        width: f32,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let checked = self.checks.contains(&row.path);
        if checked {
            accent_row(ui, CARD_SIZE[1], width);
        }
        self.card_header(ui, row, checked, actions);
        draw_card_body(ui, row, width, actions);
    }

    fn card_header(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        mut box_state: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _name = crate::declarative::accessible_values::name_hidden_caption(
            &card_checkbox_caption(&row.name),
        );
        let id = format!("##card-check-{}", row.path);
        if checkbox(ui, &id, &mut box_state, false) {
            self.checks.set(&row.path, box_state);
        }
        ui.same_line();
        self.card_header_actions(ui, row, actions);
    }

    fn card_header_actions(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let hovered = self.hovered_card.as_deref() == Some(&row.path);
        if hovered || row.pinned {
            pin_control(ui, row, actions);
            ui.same_line();
        }
        if hovered {
            self.row_menu(ui, row, actions);
        } else {
            ui.dummy([0., ui.frame_height()]);
        }
    }
}

fn draw_card_body(ui: &Ui, row: &GuiRecentDocument, width: f32, actions: &mut Vec<GuiShellAction>) {
    let label = format!("{:?}###recent-card-{}", row.kind, row.path);
    if crate::widget_abi::button(ui, &label, [width, CARD_SIZE[1] - 56.]) {
        actions.push(open_action(&row.path));
    }
    let name = fit_recent_cell(&row.name, width, |t| ui.calc_text_size(t)[0]);
    metadata_cell(ui, &row.name, &name);
    let muted = ui.style_color(imgui::StyleColor::TextDisabled);
    let _dim = ui.push_style_color(imgui::StyleColor::Text, muted);
    let modified = fit_recent_timestamp(&row.modified_text, width, |t| ui.calc_text_size(t)[0]);
    metadata_cell(ui, &row.modified_text, &modified);
}

fn recent_card_grid(available: f32, gap: f32) -> (f32, usize) {
    let width = available.clamp(1., CARD_SIZE[0]);
    // The last card reaches the edge without a trailing gap.
    let columns = ((available + gap) / (width + gap)).floor() as usize;
    (width, columns.clamp(1, MAX_CARDS_PER_ROW))
}

fn card_checkbox_caption(name: &str) -> String {
    format!("Select {name}")
}

fn pin_control(ui: &Ui, row: &GuiRecentDocument, actions: &mut Vec<GuiShellAction>) {
    let label = if row.pinned { "Unpin" } else { "Pin" };
    if ui.push_button(format!("{label}###pin-{}", row.path)) {
        actions.push(GuiShellAction::Recent(GuiRecentAction::SetPinned {
            path: row.path.clone(),
            pinned: !row.pinned,
        }));
    }
}

#[cfg(test)]
#[test]
fn recent_cards_wrap_at_the_available_width() {
    assert_eq!(recent_card_grid(1000., 8.), (180., 4));
    assert_eq!(recent_card_grid(600., 8.), (180., 3));
    assert_eq!(recent_card_grid(367., 8.), (180., 1));
    assert_eq!(recent_card_grid(368., 8.), (180., 2));
    assert_eq!(recent_card_grid(140., 8.), (140., 1));
}

#[cfg(test)]
#[test]
fn card_checkbox_caption_matches_list_row_convention() {
    assert_eq!(card_checkbox_caption("Part26.opd"), "Select Part26.opd");
}
