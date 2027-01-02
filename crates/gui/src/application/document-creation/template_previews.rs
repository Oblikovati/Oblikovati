// SPDX-License-Identifier: GPL-2.0-only
//! Draw chooser sheet thumbnails from authored page settings and layout positions.
use super::TemplateChoice;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition as DrawingAnnotationDefinition,
    GuiDrawingSheetRecipe as DrawingSheetRecipe,
};
use imgui::{DrawListMut, SelectableFlags, StyleColor, Ui};
use oblikovati_api::types::{
    BOTTOM_LEFT_TITLE_BLOCK, TOP_LEFT_TITLE_BLOCK, TOP_RIGHT_TITLE_BLOCK, TitleBlockLocation,
};
use std::sync::LazyLock;

const PAPER: [f32; 4] = [248. / 255., 249. / 255., 251. / 255., 1.];
const INK: [f32; 4] = [0.1, 0.1, 0.12, 1.];
#[cfg(test)]
#[path = "template_previews_tests.rs"]
mod template_previews_tests;

/// Settings and authored positions needed for a drawing template thumbnail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiTemplateSheet {
    dimensions: [u32; 2],
    border: bool,
    title_block: Option<TitleBlockLocation>,
    views: Vec<[u16; 2]>,
    tables: Vec<[u16; 2]>,
}

impl GuiTemplateSheet {
    /// Keep what a thumbnail shows: positions are millimeters from the corner of the sheet.
    ///
    /// ```
    /// let border = true;
    /// let _sheet = oblikovati_gui::GuiTemplateSheet::new([420., 297.], border, None, &[[210., 148.]], &[]);
    /// ```
    pub fn new(
        size: [f64; 2],
        border: bool,
        title_block: Option<TitleBlockLocation>,
        views: &[[f64; 2]],
        tables: &[[f64; 2]],
    ) -> Self {
        let anchor = |at: &[f64; 2]| {
            [at[0] / size[0], at[1] / size[1]]
                .map(|part| (part.clamp(0., 1.) * 1000.).round() as u16)
        };
        Self {
            dimensions: size.map(|side| ((side * 1000.).round() as u32).max(1)),
            border,
            title_block,
            views: views.iter().map(anchor).collect(),
            tables: tables.iter().map(anchor).collect(),
        }
    }

    fn has_views(&self) -> bool {
        !self.views.is_empty()
    }

    /// Capture thumbnail data from a validated drawing sheet.
    /// Example: `GuiTemplateSheet::from_recipe(&drawing.sheets()[drawing.active_sheet()])`.
    pub fn from_recipe(sheet: &DrawingSheetRecipe) -> Option<Self> {
        let views = sheet.views.iter();
        let views: Vec<_> = views
            .map(|view| [view.center_x_mm, view.center_y_mm])
            .collect();
        let tables = sheet.annotations.iter();
        let tables: Vec<_> = tables
            .filter_map(|annotation| match annotation {
                DrawingAnnotationDefinition::GeneralTable(table) => Some(table.origin_mm),
                DrawingAnnotationDefinition::Other(_) => None,
            })
            .collect();
        let title_block = (!sheet.title_block.is_empty()).then_some(sheet.title_block_at);
        let size = sheet.dimensions_mm().ok()?;
        Some(Self::new(size, sheet.border, title_block, &views, &tables))
    }
}

static DEFAULT_SHEET: LazyLock<GuiTemplateSheet> = LazyLock::new(|| {
    GuiTemplateSheet::from_recipe(&DrawingSheetRecipe::a3_landscape("Sheet:1"))
        .expect("default template has valid sheet dimensions")
});

const NO_LAYOUT: &str = "This template has no views. Add the views after Create.";
const SHEET: &str = "Use Template";
const LAYOUT: &str = "Assembly Layout";

/// The preview of a drawing template that the user accepted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum SheetChoice {
    #[default]
    Waiting,
    Sheet,
    /// The views and lists of the template show a component that the user selects.
    Layout,
}

pub(super) fn show(ui: &Ui, template: &TemplateChoice, choice: &mut SheetChoice) {
    let sheet = match template {
        TemplateChoice::Project(template) => {
            template.sheet_preview.as_deref().unwrap_or(&DEFAULT_SHEET)
        }
        TemplateChoice::BuiltIn(_) => &DEFAULT_SHEET,
    };
    preview_card(ui, sheet, SheetChoice::Sheet, choice);
    let disabled = ui.begin_disabled(!sheet.has_views());
    preview_card(ui, sheet, SheetChoice::Layout, choice);
    drop(disabled);
    if !sheet.has_views()
        && ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED)
    {
        ui.tip_text(NO_LAYOUT);
    }
}

fn preview_card(ui: &Ui, sheet: &GuiTemplateSheet, offered: SheetChoice, choice: &mut SheetChoice) {
    let is_layout = offered == SheetChoice::Layout;
    let label = if is_layout { LAYOUT } else { SHEET };
    if card(ui, label, *choice == offered) {
        *choice = offered;
    }
    draw_thumbnail(ui, sheet, label, is_layout);
}

fn card(ui: &Ui, label: &str, selected: bool) -> bool {
    let _highlight = selected
        .then(|| ui.push_style_color(StyleColor::Header, ui.style_color(StyleColor::HeaderActive)));
    ui.choice_row_config(label)
        .flags(SelectableFlags::DONT_CLOSE_POPUPS)
        .size([0., ui.text_line_height() * 4.5])
        .selected(selected)
        .build()
}

fn draw_thumbnail(ui: &Ui, sheet: &GuiTemplateSheet, label: &str, populated: bool) {
    let Some((minimum, maximum)) = thumbnail_rect(ui, sheet, label) else {
        return;
    };
    let list = ui.get_window_draw_list();
    list.add_rect(minimum, maximum, PAPER).filled(true).build();
    let inset = ((maximum[0] - minimum[0]).min(maximum[1] - minimum[1]) * 0.14).min(4.);
    let inside = [minimum[0] + inset, minimum[1] + inset];
    let end = [maximum[0] - inset, maximum[1] - inset];
    if sheet.border {
        list.add_rect(inside, end, INK).build();
    }
    if let Some(location) = &sheet.title_block {
        title_block(&list, inside, end, location);
    }
    if populated {
        layout_marks(&list, sheet, inside, end);
    }
}

fn thumbnail_rect(ui: &Ui, sheet: &GuiTemplateSheet, label: &str) -> Option<([f32; 2], [f32; 2])> {
    let (low, high) = (ui.item_rect_min(), ui.item_rect_max());
    let text_width = ui.calc_text_size(label)[0];
    let height = (high[1] - low[1] - 10.).max(1.);
    let width = (high[0] - low[0] - text_width - 22.).min(height * 1.6);
    if width < 16. {
        return None;
    }
    let ratio = sheet.dimensions[0] as f32 / sheet.dimensions[1] as f32;
    let width = width.min(height * ratio);
    let height = width / ratio;
    let minimum = [high[0] - 8. - width, (low[1] + high[1] - height) * 0.5];
    Some((minimum, [minimum[0] + width, minimum[1] + height]))
}

fn title_block(
    list: &DrawListMut<'_>,
    low: [f32; 2],
    high: [f32; 2],
    location: &TitleBlockLocation,
) {
    let size = [(high[0] - low[0]) * 0.32, (high[1] - low[1]) * 0.16];
    let x = if matches!(*location, BOTTOM_LEFT_TITLE_BLOCK | TOP_LEFT_TITLE_BLOCK) {
        low[0]
    } else {
        high[0] - size[0]
    };
    let y = if matches!(*location, TOP_LEFT_TITLE_BLOCK | TOP_RIGHT_TITLE_BLOCK) {
        low[1]
    } else {
        high[1] - size[1]
    };
    list.add_rect([x, y], [x + size[0], y + size[1]], INK)
        .build();
}

fn layout_marks(list: &DrawListMut<'_>, sheet: &GuiTemplateSheet, low: [f32; 2], high: [f32; 2]) {
    let dx = ((high[0] - low[0]) * 0.19).min(6.);
    let dy = ((high[1] - low[1]) * 0.19).min(4.);
    let views = if sheet.views.is_empty() {
        &[[280, 420]][..]
    } else {
        &sheet.views
    };
    let tables = if sheet.tables.is_empty() {
        &[[680, 650]][..]
    } else {
        &sheet.tables
    };
    draw_mark_boxes(list, (low, high), (dx.min(5.), dy), views, false);
    draw_mark_boxes(list, (low, high), (dx, dy), tables, true);
}

fn draw_mark_boxes(
    list: &DrawListMut<'_>,
    (low, high): ([f32; 2], [f32; 2]),
    (rx, ry): (f32, f32),
    points: &[[u16; 2]],
    with_midline: bool,
) {
    for &point in points {
        let [x, y] = locate_mark(low, high, point);
        list.add_rect([x - rx, y - ry], [x + rx, y + ry], INK)
            .build();
        if with_midline {
            list.add_line([x - rx, y], [x + rx, y], INK).build();
        }
    }
}

fn locate_mark(low: [f32; 2], high: [f32; 2], point: [u16; 2]) -> [f32; 2] {
    let fraction = |value| (f32::from(value) / 1000.).clamp(0.19, 0.81);
    [
        low[0] + (high[0] - low[0]) * fraction(point[0]),
        high[1] - (high[1] - low[1]) * fraction(point[1]),
    ]
}
