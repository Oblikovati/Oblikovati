// SPDX-License-Identifier: GPL-2.0-only
//! Draw the raster or the SVG diagram of an add-in panel (#4411).

use super::{pen::PanelPen, plot::tick_text};
use crate::{
    GuiAccessibleRole as Role,
    accessible_controls::AccessibleControls,
    addin_ui::sample_builtin_colormap,
    icons::raster::{SvgPicture, picture_of_svg},
};
use imgui::{ImColor32, Ui};
use oblikovati_api::{
    types::{CANVAS2_D_SCHEMATIC_SVG, COLORMAP_VIRIDIS},
    wire::{PanelCanvas2DSpec, PanelControlSpec},
};

const DEFAULT_HEIGHT: f32 = 180.;
/// ImGui counts the corners of one window with 16 bits, thus a picture has a limit of cells.
const MOST_CELLS: usize = 96;

/// The colors of a picture, row by row from the top.
pub(super) struct Cells {
    pub columns: usize,
    pub colors: Vec<[f32; 4]>,
}

pub(super) fn draw(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let Some(canvas) = control.canvas.as_deref() else {
        return;
    };
    if !canvas.title.is_empty() {
        pen.text(&canvas.title);
    }
    match canvas.kind == CANVAS2_D_SCHEMATIC_SVG {
        true => draw_schematic(pen, control, canvas),
        false => draw_raster(pen, control, canvas),
    }
}

fn height_of(canvas: &PanelCanvas2DSpec) -> f32 {
    match canvas.height_px > 0 {
        true => canvas.height_px as f32,
        false => DEFAULT_HEIGHT,
    }
}

fn draw_raster(pen: &mut PanelPen, control: &PanelControlSpec, canvas: &PanelCanvas2DSpec) {
    let (low, high) = scalar_range(canvas);
    let cells = scalar_cells(canvas, (low, high));
    let shape = [canvas.width as f32, canvas.height as f32];
    let size = match canvas.lock_aspect {
        true => fitted([pen.width, height_of(canvas)], shape),
        false => [pen.width, height_of(canvas)],
    };
    draw_cells(pen.ui, &cells, size);
    record(pen, control, canvas);
    let unit = &canvas.unit;
    pen.ui
        .plain_text(format!("{} to {} {unit}", tick_text(low), tick_text(high)));
}

fn record(pen: &PanelPen, control: &PanelControlSpec, canvas: &PanelCanvas2DSpec) {
    let names = [&canvas.title, &control.text, &control.id];
    let name = names.into_iter().find(|name| !name.is_empty());
    let name = format!("Picture {}", name.map_or("", String::as_str));
    crate::accessibility::record_last_item(pen.ui, Role::StaticText, &name, true);
}

fn scalar_range(canvas: &PanelCanvas2DSpec) -> (f64, f64) {
    let values = canvas
        .scalars
        .iter()
        .flatten()
        .map(|value| f64::from(*value));
    let (low, high) = values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    let given = |limit: &Option<Box<f64>>, other: f64| limit.as_deref().copied().unwrap_or(other);
    (given(&canvas.min, low), given(&canvas.max, high))
}

/// The color of each cell. A picture with more cells than the limit shows the nearest samples.
pub(super) fn scalar_cells(canvas: &PanelCanvas2DSpec, (low, high): (f64, f64)) -> Cells {
    let count = |value: i64| usize::try_from(value).unwrap_or(0).max(1);
    let (width, height) = (count(canvas.width), count(canvas.height));
    let (columns, rows) = (width.min(MOST_CELLS), height.min(MOST_CELLS));
    let scalars = canvas.scalars.as_deref().unwrap_or_default();
    let map = if canvas.mapper_name.is_empty() {
        COLORMAP_VIRIDIS
    } else {
        &canvas.mapper_name
    };
    let span = if high > low { high - low } else { 1. };
    let places = (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column)));
    let colors = places
        .map(|(r, c)| {
            let src = (r * height / rows) * width + c * width / columns;
            sample_scalar(scalars.get(src), map, low, span)
        })
        .collect();
    Cells { columns, colors }
}

fn sample_scalar(value: Option<&f32>, map: &str, low: f64, span: f64) -> [f32; 4] {
    value
        .and_then(|&v| sample_builtin_colormap(map, ((f64::from(v) - low) / span) as f32))
        .unwrap_or_default()
}

fn fitted(space: [f32; 2], shape: [f32; 2]) -> [f32; 2] {
    let scale = (space[0] / shape[0]).min(space[1] / shape[1]);
    shape.map(|side| side * scale)
}

impl Cells {
    /// The pixels of a drawn picture.
    pub(super) fn of(picture: &SvgPicture) -> Self {
        Self {
            columns: picture.extent[0] as usize,
            colors: picture.colors.clone(),
        }
    }
}

/// Fill the cells. Cells of one color in a row are one rectangle.
pub(super) fn draw_cells(ui: &Ui, cells: &Cells, [width, height]: [f32; 2]) {
    let [left, top] = ui.cursor_screen_pos();
    let rows = (cells.colors.len() / cells.columns).max(1);
    let cell = [width / cells.columns as f32, height / rows as f32];
    for (row, colors) in cells.colors.chunks(cells.columns).enumerate() {
        let y = top + row as f32 * cell[1];
        let mut column = 0;
        for run in colors.chunk_by(|a, b| a == b) {
            let ends = [column, column + run.len()].map(|at| left + at as f32 * cell[0]);
            column += run.len();
            if run[0][3] > 0. {
                let color = ImColor32::from(run[0]);
                crate::widget_abi::filled_rect(ui, [ends[0], y], [ends[1], y + cell[1]], color);
            }
        }
    }
    crate::widget_abi::dummy(ui, [width, height]);
}

fn draw_schematic(pen: &mut PanelPen, control: &PanelControlSpec, canvas: &PanelCanvas2DSpec) {
    let at = pen.at(control);
    let drawn = pen.drafts.picture(&at, &canvas.svg, |svg| {
        picture_of_svg(svg, MOST_CELLS as u32)
    });
    let picture = match drawn {
        Ok(picture) => picture,
        Err(cause) => {
            return pen
                .ui
                .colored_text(crate::theme::error_accent(pen.ui), cause);
        }
    };
    let origin = pen.ui.cursor_screen_pos();
    let size = fitted([pen.width, height_of(canvas)], picture.shape);
    draw_cells(pen.ui, &Cells::of(picture), size);
    draw_hotspot(pen, canvas, (origin, size));
    record(pen, control, canvas);
}

fn hotspot_bounds(pen: &PanelPen, canvas: &PanelCanvas2DSpec) -> Option<[f32; 4]> {
    let field = pen
        .drafts
        .focused
        .as_ref()
        .filter(|at| at.panel == pen.panel)?;
    let spot = canvas
        .hotspots
        .iter()
        .flatten()
        .find(|s| s.parameter_id == field.control)?;
    SvgPicture::part(&canvas.svg, &spot.element_id)
}

/// Mark the part of the diagram that belongs to the field that the person uses now.
fn draw_hotspot(pen: &PanelPen, canvas: &PanelCanvas2DSpec, (origin, size): ([f32; 2], [f32; 2])) {
    let Some([left, top, right, bottom]) = hotspot_bounds(pen, canvas) else {
        return;
    };
    let place = |x: f32, y: f32| [origin[0] + x * size[0], origin[1] + y * size[1]];
    let corners = [
        place(left, top),
        place(right, top),
        place(right, bottom),
        place(left, bottom),
        place(left, top),
    ];
    let color = crate::theme::brand_accent(pen.ui);
    for side in corners.windows(2) {
        crate::widget_abi::line(pen.ui, side[0], side[1], color);
    }
}
