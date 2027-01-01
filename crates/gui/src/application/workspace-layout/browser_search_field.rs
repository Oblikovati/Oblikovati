// SPDX-License-Identifier: GPL-2.0-only
//! The search field of the model browser, with the steps to the next and the previous match.
use super::BrowserView;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

const SEARCH_HINT: &str = "Type Keyword";
const BUTTON_WIDTH: f32 = 24.;

/// From the selected match to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MatchStep {
    Next,
    Previous,
}

/// The buttons of the steps: the accessible name, and the sign with its identifier.
const STEPS: [(MatchStep, &str, &str); 2] = [
    (
        MatchStep::Previous,
        "Previous",
        "<##browser-search-previous",
    ),
    (MatchStep::Next, "Next", ">##browser-search-next"),
];

impl BrowserView {
    /// Enter in the field goes to the next match, and Shift+Enter to the previous one.
    pub(super) fn search_field(&mut self, ui: &Ui) {
        self.search_focused_this_frame = false;
        self.match_step = None;
        let Some(query) = &mut self.query else { return };
        let [left, top] = ui.cursor_screen_pos();
        let (w, h) = (ui.content_region_avail()[0], ui.frame_height());
        let bounds = [[left, top], [left + w, top + h]];
        let draw = ui.get_window_draw_list();
        let bg = ui.style_color(imgui::StyleColor::FrameBg);
        draw_search_rect(&draw, bounds, bg, true);
        let width = w - if query.is_empty() { 1. } else { 3. } * BUTTON_WIDTH;
        let input = draw_search_input(ui, query, &mut self.focus_search, width);
        let pressed = (!query.is_empty()).then(|| draw_step_buttons(ui, h));
        let clear = draw_search_clear_button(ui, query.is_empty(), h);
        draw_search_outline(ui, &draw, bounds, input.is_active);
        self.follow_search_input(&input, pressed.flatten());
        if clear {
            self.close_or_clear();
        }
    }

    /// Enter ends the edit of the field, and the user can press it again for the next match.
    fn follow_search_input(&mut self, input: &SearchInput, pressed: Option<MatchStep>) {
        self.focus_search = input.step.is_some();
        self.search_focused_this_frame = input.was_asked || input.is_active || self.focus_search;
        self.match_step = input.step.or(pressed);
    }
}

fn draw_search_rect(
    draw: &imgui::DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    color: [f32; 4],
    filled: bool,
) {
    let rect = draw.add_rect(bounds[0], bounds[1], color).rounding(4.);
    if filled {
        rect.filled(true).build()
    } else {
        rect.build()
    }
}
fn draw_search_outline(
    ui: &Ui,
    draw: &imgui::DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    active: bool,
) {
    let color = if active {
        imgui::StyleColor::NavHighlight
    } else {
        imgui::StyleColor::Border
    };
    draw_search_rect(draw, bounds, ui.style_color(color), false);
}
/// What the user did in the field in this frame.
struct SearchInput {
    was_asked: bool,
    is_active: bool,
    step: Option<MatchStep>,
}

fn draw_search_input(ui: &Ui, query: &mut String, focus: &mut bool, width: f32) -> SearchInput {
    use imgui::{StyleColor, StyleVar};
    let _border = ui.push_style_var(StyleVar::FrameBorderSize(0.));
    ui.set_next_item_width(width.max(1.));
    let _field = ui.push_style_color(StyleColor::FrameBg, [0.; 4]);
    let _hint = ui.push_style_color(StyleColor::TextDisabled, ui.style_color(StyleColor::Text));
    let requested = std::mem::take(focus);
    if requested {
        ui.set_keyboard_focus_here();
    }
    let field = ui.input_text("##browser-search", query).hint(SEARCH_HINT);
    let accepted = field.enter_returns_true(true).build();
    let is_active = ui.is_item_active();
    ui.tell_field("Search", query);
    SearchInput {
        was_asked: requested,
        is_active,
        step: accepted.then(|| entered_step(ui)),
    }
}

fn entered_step(ui: &Ui) -> MatchStep {
    match ui.io().key_shift {
        true => MatchStep::Previous,
        false => MatchStep::Next,
    }
}
fn draw_step_buttons(ui: &Ui, height: f32) -> Option<MatchStep> {
    let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let mut asked = None;
    for (step, name, sign) in STEPS {
        ui.same_line_with_spacing(0., 0.);
        if crate::widget_abi::button(ui, sign, [BUTTON_WIDTH, height]) {
            asked = Some(step);
        }
        crate::accessibility::record_button(ui, name, true);
        if ui.is_item_hovered() {
            ui.tip_text(format!("{name} match"));
        }
    }
    asked
}
fn draw_search_clear_button(ui: &Ui, empty: bool, height: f32) -> bool {
    ui.same_line_with_spacing(0., 0.);
    let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let clear = crate::widget_abi::button(ui, "×##browser-search-close", [BUTTON_WIDTH, height]);
    if ui.is_item_hovered() {
        ui.tip_text(if empty {
            "Close search"
        } else {
            "Clear search"
        });
    }
    clear
}
