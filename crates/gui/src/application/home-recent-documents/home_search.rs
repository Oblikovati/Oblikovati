// SPDX-License-Identifier: GPL-2.0-only
//! Search bar, side panel window, and sort popup controls for Home.
use super::recent_view::SortField;
use super::{HomeWorkspace, SIDE_PANEL_WIDTH, SORT_POPUP, SidePanel};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use imgui::{StyleColor, StyleVar, Ui, WindowFlags};

const SIDE_PANEL_FLAGS: WindowFlags = WindowFlags::from_bits_truncate(
    WindowFlags::NO_DECORATION.bits()
        | WindowFlags::ALWAYS_AUTO_RESIZE.bits()
        | WindowFlags::NO_SAVED_SETTINGS.bits(),
);

impl HomeWorkspace {
    pub(super) fn search_controls(&mut self, ui: &Ui, icons: &crate::icons::GuiRibbonIcons) {
        let width = ui.content_region_avail()[0].min(320.);
        let height = ui.frame_height();
        let clear_w = 24.;
        let search_w = ui.calc_text_size("Search")[0] + 30.;
        let [left, top] = ui.cursor_screen_pos();
        let end = [left + width, top + height];
        draw_search_frame(ui, [left, top], end, StyleColor::FrameBg, true);
        let _border = ui.push_style_var(StyleVar::FrameBorderSize(0.));
        let focused = self.draw_search_input(ui, (width - clear_w - search_w).max(1.));
        self.draw_search_buttons(ui, icons, (clear_w, search_w, height));
        let outline = if focused {
            StyleColor::NavHighlight
        } else {
            StyleColor::Border
        };
        draw_search_frame(ui, [left, top], end, outline, false);
    }

    fn draw_search_input(&mut self, ui: &Ui, field_w: f32) -> bool {
        let field = ui.push_style_color(StyleColor::FrameBg, [0.; 4]);
        ui.set_next_item_width(field_w);
        ui.input_text("##search-recent", &mut self.query)
            .hint("Search recent")
            .build();
        ui.tell_field("Search recent", &self.query);
        drop(field);
        let focused = ui.is_item_active();
        if ui.is_item_activated() && self.query.is_empty() {
            self.show_history = true;
        }
        if !self.query.is_empty() && focused {
            self.show_history = false;
        }
        focused
    }

    fn draw_search_buttons(
        &mut self,
        ui: &Ui,
        icons: &crate::icons::GuiRibbonIcons,
        (clear_w, search_w, height): (f32, f32, f32),
    ) {
        let _bg = ui.push_style_color(StyleColor::Button, [0.; 4]);
        ui.same_line_with_spacing(0., 0.);
        if ui.sign_button("×##clear-search", "Clear search", [clear_w, height]) {
            self.query.clear();
            self.show_history = true;
        }
        if ui.is_item_hovered() {
            ui.tip_text("Clear search");
        }
        ui.same_line_with_spacing(0., 0.);
        if draw_search_submit(ui, icons, [search_w, height]) {
            self.apply_search();
        }
    }

    /// Activating Search is what changes the list; clearing the field alone leaves it filtered.
    pub(super) fn apply_search(&mut self) {
        self.applied = self.query.trim().to_owned();
        self.show_history = false;
        if !self.applied.is_empty() && !self.history.contains(&self.applied) {
            self.history.insert(0, self.applied.clone());
        }
    }

    pub(super) fn search_history(&mut self, ui: &Ui) {
        if !self.show_history || self.history.is_empty() {
            return;
        }
        ui.muted_text("Search History");
        for term in self.history.clone() {
            // The clock mark says this is a past search, not a result.
            if ui.choice_row(format!("(h) {term}###history-{term}")) {
                self.query = term;
                self.apply_search();
            }
        }
        ui.separator();
    }

    /// A panel over the list's right side, not a popup: a choice in it, or the clear control
    /// beside Filter, leaves it up.
    pub(super) fn side_panel_window(&mut self, ui: &Ui, area: WorkspaceArea) {
        let Some(panel) = self.side_panel else { return };
        if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            self.side_panel = None;
            return;
        }
        let pos = [area.right - SIDE_PANEL_WIDTH - 8., area.top + 8.];
        let size = [SIDE_PANEL_WIDTH, 0.];
        crate::widget_abi::window_geometry(ui, pos, size, imgui::Condition::Always);
        ui.window("##home-side-panel")
            .flags(SIDE_PANEL_FLAGS)
            .build(|| self.side_panel_contents(ui, panel));
    }

    fn side_panel_contents(&mut self, ui: &Ui, panel: SidePanel) {
        match panel {
            SidePanel::Filter => self.filter_rows(ui),
            SidePanel::Columns => self.column_rows(ui),
        }
    }

    pub(super) fn sort_controls(&mut self, ui: &Ui) {
        let label = format!("Sort by {}###home-sort-control", self.sort.field.label());
        if ui.push_button(label) {
            ui.open_popup(SORT_POPUP);
        }
        ui.same_line();
        if ui.push_button(format!("{}##sort-direction", self.sort.mark())) {
            self.sort.descending = !self.sort.descending;
        }
        self.sort_popup(ui);
    }

    fn sort_popup(&mut self, ui: &Ui) {
        let Some(_popup) = ui.popup_menu(SORT_POPUP) else {
            return;
        };
        for field in SortField::MENU {
            let selected = self.sort.field == field;
            if ui.menu_row_config(field.label()).selected(selected).build() {
                self.sort.choose(field);
            }
        }
    }
}

fn draw_search_frame(ui: &Ui, start: [f32; 2], end: [f32; 2], color: StyleColor, filled: bool) {
    let draw = ui.get_window_draw_list();
    let rect = draw
        .add_rect(start, end, ui.style_color(color))
        .rounding(4.);
    if filled {
        rect.filled(true).build()
    } else {
        rect.build()
    }
}

fn draw_search_submit(ui: &Ui, icons: &crate::icons::GuiRibbonIcons, size: [f32; 2]) -> bool {
    use crate::icons::{IconGlyph, IconSize};
    let presentation = crate::widget_abi::IconButtonPresentation {
        texture: icons.key(IconGlyph::Find, IconSize::Small),
        size,
        icon: [14.; 2],
        large: false,
        show_caption: true,
    };
    crate::widget_abi::icon_button(ui, "Search", presentation)
}
