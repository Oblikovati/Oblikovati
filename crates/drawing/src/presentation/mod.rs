// SPDX-License-Identifier: GPL-2.0-only
//! What a view shows on its sheet: the model curves with all the edits of the view (#4427).
//!
//! The order is: cuts of the model, hatching, crop, detail fence, breaks. Each reader of a view (the
//! sheet, the saved file, the DXF file, the wire API) gets its curves from here.

mod breaks;
mod hatch;
mod model_curves;
mod model_edges;
#[cfg(test)]
mod tests;
mod window;

pub(crate) use model_edges::ModelEdges;
pub(crate) use window::boundary_window;

use crate::{
    model::{DrawingBaseViewDefinition, DrawingDetailSpec},
    projection::{ProjectedDrawingView, SheetCurve, display_line, proj_err, style_includes_hidden},
};
use oblikovati_api::types::FROM_BASE_VIEW_STYLE;
use oblikovati_foundation::{Defect, DomainError, PlanarCurve, PlanarWindow};
use oblikovati_part::EvaluatedPart;

/// The curves of one view while the edits are applied, in sheet millimetres.
pub(crate) struct ViewCurves {
    pub curves: Vec<SheetCurve>,
    /// The curves that are not an image of the model: hatching, outlines, and break symbols.
    pub symbols: Vec<PlanarCurve>,
    pub defects: Vec<Defect>,
    /// The visible and the hidden curves that the model has, also when the style hides them.
    pub counts: [usize; 2],
}

/// The views of one sheet and the placed parts that they show.
pub(crate) struct SheetPresenter<'a> {
    pub views: &'a [DrawingBaseViewDefinition],
    pub instances: Vec<(&'a EvaluatedPart, [f64; 16])>,
}

impl SheetPresenter<'_> {
    pub(crate) fn present(
        &self,
        view: &DrawingBaseViewDefinition,
    ) -> Result<ProjectedDrawingView, DomainError> {
        let shown = self.curves_of(view, 1.0, self.views.len())?;
        let [visible_count, hidden_count] = shown.counts;
        let symbols = shown.symbols.iter().map(|curve| SheetCurve {
            curve: curve.clone(),
            hidden: false,
        });
        let symbol_lines: Vec<_> = symbols.map(|placed| display_line(&placed)).collect();
        let lines = shown.curves.iter().map(display_line);
        Ok(ProjectedDrawingView {
            visible_count,
            hidden_count,
            lines: lines.chain(symbol_lines).collect(),
            curves: shown.curves,
            symbols: shown.symbols,
            defects: shown.defects,
        })
    }

    /// `magnification` is the enlargement that a detail view applies to this result, and
    /// `depth` limits a chain of details of details.
    fn curves_of(
        &self,
        view: &DrawingBaseViewDefinition,
        magnification: f64,
        depth: usize,
    ) -> Result<ViewCurves, DomainError> {
        let mut shown = match (&view.detail, view.draft_size_mm) {
            (Some(spec), _) => self.detail_curves(view, spec, magnification, depth)?,
            (None, Some(size)) => draft_curves(view, size),
            (None, None) => self.model_curves(view, magnification)?,
        };
        if let Some(crop) = &view.crop {
            let window = boundary_window(&crop.boundary).scaled(1.0, center(view));
            shown.clip(window, crop.display_cut_lines);
        }
        breaks::shorten(&mut shown, view);
        Ok(shown)
    }

    /// A detail shows the curves of its parent, thus also the cuts and the breaks of the parent.
    fn detail_curves(
        &self,
        view: &DrawingBaseViewDefinition,
        spec: &DrawingDetailSpec,
        magnification: f64,
        depth: usize,
    ) -> Result<ViewCurves, DomainError> {
        let parent = self.parent_of(view)?;
        if depth == 0 {
            let cause = format!("a parent chain without a loop, got view {:?}", view.name);
            return Err(proj_err("detail", cause));
        }
        let ratio = view.scale / parent.scale;
        let mut shown = self.curves_of(parent, magnification * ratio, depth - 1)?;
        let (to, from, fence) = (center(view), center(parent), spec.fence_center_mm);
        shown.map(|p| [0, 1].map(|k| to[k] + (p[k] - from[k] - fence[k]) * ratio));
        if view.style != FROM_BASE_VIEW_STYLE && !style_includes_hidden(view.style)? {
            shown.curves.retain(|placed| !placed.hidden);
        }
        let fence = window::fence_window(spec).scaled(ratio, to);
        shown.clip(fence, spec.full_boundary);
        let hidden = shown.curves.iter().filter(|placed| placed.hidden).count();
        shown.counts = [shown.curves.len() - hidden, hidden];
        Ok(shown)
    }

    fn parent_of(
        &self,
        view: &DrawingBaseViewDefinition,
    ) -> Result<&DrawingBaseViewDefinition, DomainError> {
        let name = view.parent_view.as_deref().unwrap_or_default();
        self.view_named(name).ok_or_else(|| {
            let expected = format!("a parent of view {:?} on the sheet", view.name);
            proj_err("parentView", format!("{expected}, got {name:?}"))
        })
    }

    fn view_named(&self, name: &str) -> Option<&DrawingBaseViewDefinition> {
        self.views.iter().find(|view| view.name == name)
    }
}

impl ViewCurves {
    fn new(curves: Vec<SheetCurve>, counts: [usize; 2]) -> Self {
        Self {
            counts,
            curves,
            symbols: Vec::new(),
            defects: Vec::new(),
        }
    }

    fn map(&mut self, place: impl Fn([f64; 2]) -> [f64; 2]) {
        for placed in &mut self.curves {
            placed.curve = placed.curve.map_similar(&place);
        }
        for symbol in &mut self.symbols {
            *symbol = symbol.map_similar(&place);
        }
    }

    fn clip(&mut self, window: PlanarWindow, with_outline: bool) {
        let borders = window.borders();
        self.replace_each(|curve| curve.clip(&borders, crate::tolerances::GEOM_EPS));
        if with_outline {
            self.symbols.extend(window.outline());
        }
    }

    fn replace_each(&mut self, edit: impl Fn(&PlanarCurve) -> Vec<PlanarCurve>) {
        let edited = |placed: &SheetCurve| {
            let hidden = placed.hidden;
            edit(&placed.curve)
                .into_iter()
                .map(move |curve| SheetCurve { curve, hidden })
        };
        self.curves = self.curves.iter().flat_map(edited).collect();
        self.symbols = self.symbols.iter().flat_map(&edit).collect();
    }
}

fn center(view: &DrawingBaseViewDefinition) -> [f64; 2] {
    [view.center_x_mm, view.center_y_mm]
}

/// A draft view has no model; it shows its frame.
fn draft_curves(view: &DrawingBaseViewDefinition, [width, height]: [f64; 2]) -> ViewCurves {
    let half = [0.5 * width, 0.5 * height];
    let frame = PlanarWindow::Rectangle {
        min: half.map(|value| -value),
        max: half,
    };
    let sides = frame.scaled(1.0, center(view)).outline().into_iter();
    let visible = |curve| SheetCurve {
        curve,
        hidden: false,
    };
    ViewCurves::new(sides.map(visible).collect(), [4, 0])
}
