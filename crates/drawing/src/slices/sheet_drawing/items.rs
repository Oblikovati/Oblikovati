// SPDX-License-Identifier: GPL-2.0-only
//! Where the changes of the views are on the sheet, thus the browser can show them to the user.

use super::ViewBounds;
use crate::{
    model::{DrawingBaseViewDefinition, items_of},
    presentation::{boundary_ring, break_lines},
    slices::wire_view_geom::sketch_lines,
};
use oblikovati_foundation::{SheetItem, SheetItemKind};

pub(super) fn items(views: &[DrawingBaseViewDefinition], bounds: &ViewBounds) -> Vec<SheetItem> {
    let of_view = |view: &DrawingBaseViewDefinition| {
        let place = bounds.get(&view.name).copied();
        let marked = |item: SheetItem| SheetItem {
            marks: marks(views, view, &item, place),
            ..item
        };
        items_of(view).into_iter().map(marked).collect::<Vec<_>>()
    };
    views.iter().flat_map(of_view).collect()
}

type Lines = Vec<Vec<[f64; 2]>>;

fn marks(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    item: &SheetItem,
    place: Option<[[f64; 2]; 2]>,
) -> Lines {
    let name = item.name.as_str();
    match item.kind {
        SheetItemKind::Break => break_marks(view, name, place).unwrap_or_default(),
        SheetItemKind::BreakOut => break_out_ring(view, name).into_iter().collect(),
        SheetItemKind::Crop => {
            let crop = view.crop.iter();
            crop.map(|it| boundary_ring(view, &it.boundary)).collect()
        }
        SheetItemKind::Slice => slice_line(views, view, name).into_iter().collect(),
        SheetItemKind::Overlay => Lines::new(),
        SheetItemKind::Sketch => sketch_lines(view, name),
    }
}

fn break_out_ring(view: &DrawingBaseViewDefinition, name: &str) -> Option<Vec<[f64; 2]>> {
    let found = view.break_outs.iter().find(|it| it.name == name)?;
    Some(boundary_ring(view, &found.boundary))
}

fn break_marks(
    view: &DrawingBaseViewDefinition,
    name: &str,
    place: Option<[[f64; 2]; 2]>,
) -> Option<Lines> {
    let spec = view.breaks.iter().find(|it| it.name == name)?;
    Some(break_lines(view, spec, place?).into())
}

/// The line of a slice is on the view that it cuts, not on the view that shows the slice.
fn slice_line(
    views: &[DrawingBaseViewDefinition],
    view: &DrawingBaseViewDefinition,
    name: &str,
) -> Option<Vec<[f64; 2]>> {
    let slice = view.slices.iter().find(|it| it.name == name)?;
    let source = views.iter().find(|it| it.name == slice.source_view)?;
    let [x, y] = [source.center_x_mm, source.center_y_mm];
    Some(
        slice
            .slice_line_mm
            .map(|at| [at[0] + x, at[1] + y])
            .to_vec(),
    )
}
