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
    match item.kind {
        SheetItemKind::Break => {
            let spec = view.breaks.iter().find(|it| it.name == item.name);
            let lines = spec
                .zip(place)
                .map(|(spec, place)| break_lines(view, spec, place));
            lines.map(Lines::from).unwrap_or_default()
        }
        SheetItemKind::BreakOut => {
            let found = view.break_outs.iter().find(|it| it.name == item.name);
            found.map_or_else(Lines::new, |it| vec![boundary_ring(view, &it.boundary)])
        }
        SheetItemKind::Crop => {
            let crop = view.crop.iter();
            crop.map(|it| boundary_ring(view, &it.boundary)).collect()
        }
        SheetItemKind::Slice => {
            let slice = view.slices.iter().find(|it| it.name == item.name);
            let source = |name: &str| views.iter().find(|it| it.name == name);
            let line = slice.and_then(|it| {
                let source = source(&it.source_view)?;
                let [x, y] = [source.center_x_mm, source.center_y_mm];
                Some(it.slice_line_mm.map(|at| [at[0] + x, at[1] + y]).to_vec())
            });
            line.into_iter().collect()
        }
        SheetItemKind::Overlay => Lines::new(),
        SheetItemKind::Sketch => sketch_lines(view, &item.name),
    }
}
