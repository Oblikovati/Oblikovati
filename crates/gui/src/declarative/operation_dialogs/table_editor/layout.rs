// SPDX-License-Identifier: GPL-2.0-only
//! Table Layout: the title, the text styles, the headings, and how a long table wraps.

use super::Table;
use super::fields::{FIELD, choice, list, text};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{caption_at, check, radio};
use crate::declarative::view_models::drawing::{
    GuiTableAutoWrapMode as WrapMode, GuiTableDirection as Direction,
    GuiTableHeadingPlacement as Heading, GuiTableWrapDirection as WrapDirection,
};
use imgui::Ui;

/// The one text style of a drawing.
const TEXT_STYLE: &str = "Note Text (ISO)";
const SPACINGS: [(&str, f64); 4] = [
    ("Single", 1.),
    ("One and a Half", 1.5),
    ("Double", 2.),
    ("Triple", 3.),
];
const PICTURE: [f32; 2] = [18., 14.];

pub(super) struct Layout {
    /// Only the layout of this copy goes back to the editor.
    draft: Table,
    wrap_count: String,
}

impl Layout {
    pub(super) fn new(table: &Table) -> Self {
        Self {
            draft: table.clone(),
            wrap_count: table.auto_wrap_count.to_string(),
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) -> bool {
        let draft = &mut self.draft;
        check(ui, "Title", &mut draft.show_title, true);
        text(ui, "Title Text", &mut draft.title, draft.show_title);
        ui.separator();
        style(ui, "Title Style", &mut draft.title_text_style);
        style(ui, "Column Header Style", &mut draft.header_text_style);
        style(ui, "Data Style", &mut draft.data_text_style);
        ui.separator();
        let directions = (&Direction::ALL[..], Direction::label as fn(_) -> _);
        choice(ui, "Direction", &mut draft.direction, directions, true);
        heading(ui, &mut draft.heading_placement);
        spacing(ui, &mut draft.line_spacing);
        ui.separator();
        self.wrapping(ui)
    }

    /// The result is false when the number of the automatic wrap is not valid.
    fn wrapping(&mut self, ui: &Ui) -> bool {
        let (left, right) = (WrapDirection::Left, WrapDirection::Right);
        let sides = [("Wrap Left", left), ("Wrap Right", right)];
        radio_pair(ui, &mut self.draft.wrap_direction, sides, true);
        let wraps = &mut self.draft.auto_wrap_enabled;
        check(ui, "Enable Automatic Wrap", wraps, true);
        let is_on = self.draft.auto_wrap_enabled;
        let (rows, sections) = (WrapMode::MaximumRows, WrapMode::NumberOfSections);
        let modes = [("Maximum Rows", rows), ("Number of Sections", sections)];
        radio_pair(ui, &mut self.draft.auto_wrap_mode, modes, is_on);
        text(ui, "Rows or Sections", &mut self.wrap_count, is_on);
        let count = self.wrap_count.trim().parse().ok();
        let count = count.filter(|count| *count > 0);
        self.draft.auto_wrap_count = count.unwrap_or(self.draft.auto_wrap_count);
        count.is_some() || !is_on
    }

    pub(super) fn change(&mut self, table: &mut Table) {
        table.clone_from(&self.draft);
    }
}

/// A file can have a style that this version does not offer; the list keeps it.
fn style(ui: &Ui, label: &str, value: &mut String) {
    let mut names = vec![TEXT_STYLE.to_owned()];
    if *value != TEXT_STYLE {
        names.push(value.clone());
    }
    let mut chosen = names.len() - 1;
    list(ui, label, &mut chosen, &names, true);
    value.clone_from(&names[chosen]);
}

fn spacing(ui: &Ui, value: &mut f64) {
    let mut rows: Vec<_> = SPACINGS
        .map(|(name, factor)| (name.to_owned(), factor))
        .to_vec();
    let known = rows
        .iter()
        .position(|(_, factor)| factor.total_cmp(value).is_eq());
    let mut chosen = known.unwrap_or(rows.len());
    if known.is_none() {
        rows.push((value.to_string(), *value));
    }
    let names: Vec<_> = rows.iter().map(|(name, _)| name).collect();
    list(ui, "Line Spacing", &mut chosen, &names, true);
    *value = rows[chosen].1;
}

/// Each row of the list has a picture of a table with its heading band.
fn heading(ui: &Ui, value: &mut Heading) {
    caption_at(ui, FIELD, "Heading");
    let list = ui.drop_list("##table-heading", value.label());
    let Some(_list) = list.name("Heading").open() else {
        let [right, bottom] = ui.item_rect_max();
        // The button of the list is as wide as it is high.
        let button = ui.frame_height();
        let top = bottom - (button + PICTURE[1]) / 2.;
        return picture(ui, [right - button - PICTURE[0] - 6., top], *value);
    };
    for placement in Heading::ALL {
        let row = ui.choice_row_config(placement.label());
        if row.selected(placement == *value).build() {
            *value = placement;
        }
        let [right, bottom] = ui.item_rect_max();
        let at = [right - PICTURE[0] - 6., bottom - PICTURE[1] - 1.];
        picture(ui, at, placement);
    }
}

fn picture(ui: &Ui, [left, top]: [f32; 2], placement: Heading) {
    let list = ui.get_window_draw_list();
    let end = [left + PICTURE[0], top + PICTURE[1]];
    let band = match placement {
        Heading::Top => Some([[left, top], [end[0], top + 5.]]),
        Heading::Bottom => Some([[left, end[1] - 5.], end]),
        Heading::None => None,
    };
    if let Some([from, to]) = band {
        let color = ui.style_color(imgui::StyleColor::CheckMark);
        list.add_rect(from, to, color).filled(true).build();
    }
    let color = ui.style_color(imgui::StyleColor::Text);
    list.add_rect([left, top], end, color).build();
}

/// Two choices in one line.
fn radio_pair<T: Copy + PartialEq>(
    ui: &Ui,
    chosen: &mut T,
    choices: [(&str, T); 2],
    enabled: bool,
) {
    let before = *chosen;
    for (index, (label, value)) in choices.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        if radio(ui, label, before == value, enabled) {
            *chosen = value;
        }
    }
}
