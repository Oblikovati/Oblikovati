// SPDX-License-Identifier: GPL-2.0-only
//! What a view shows on its sheet: the model curves with all the edits of the view (#4427).
//!
//! The order is: cuts of the model, hatching, crop, detail fence, breaks. Each reader of a view (the
//! sheet, the saved file, the DXF file, the wire API) gets its curves from here.

mod breaks;
mod edge_traces;
mod hatch;
mod model_curves;
mod model_edges;
mod shading;
#[cfg(test)]
mod shading_tests;
#[cfg(test)]
mod tests;
mod window;

pub(crate) use breaks::{break_line, break_lines};
pub(crate) use edge_traces::EdgeTraces;
pub(crate) use model_edges::{ModelEdges, SheetArc};
pub(crate) use window::{boundary_ring, boundary_window, circle_line};

use crate::{
    model::{DrawingBaseViewDefinition, DrawingDetailSpec, DrawingOverlaySpec},
    models::PlacedPart,
    projection::{ProjectedDrawingView, SheetCurve, display_line, proj_err},
};
use oblikovati_api::types::DrawingViewStyle;
use oblikovati_foundation::{Defect, DomainError, PlanarCurve, PlanarWindow};
use oblikovati_part::EvaluatedPart;

/// The curves of one view while the edits are applied, in sheet millimetres.
pub(crate) struct ViewCurves {
    pub curves: Vec<SheetCurve>,
    /// The curves that are not an image of the model: hatching, outlines, and break symbols.
    pub symbols: Vec<PlanarCurve>,
    /// The surfaces of a shaded view, the farthest first.
    pub fills: Vec<shading::Fill>,
    pub defects: Vec<Defect>,
    /// The visible and the hidden curves that the model has, also when the style hides them.
    pub counts: [usize; 2],
}

impl ViewCurves {
    /// The finished view: all its curves also as lines for a display.
    fn with_overlays(self, overlays: Vec<Vec<SheetCurve>>) -> ProjectedDrawingView {
        let [visible_count, hidden_count] = self.counts;
        let symbols = self.symbols.iter().map(|curve| SheetCurve {
            curve: curve.clone(),
            hidden: false,
        });
        let symbols = symbols.map(|placed| display_line(&placed));
        let lines = self.curves.iter().map(display_line).chain(symbols);
        ProjectedDrawingView {
            visible_count,
            hidden_count,
            lines: lines.collect(),
            curves: self.curves,
            symbols: self.symbols,
            fills: self.fills,
            overlays,
            defects: self.defects,
        }
    }
}

/// What a view needs from the curves of its parent.
#[derive(Clone, Copy)]
struct Look {
    /// The enlargement that a detail view applies to the result.
    magnification: f64,
    /// The style, after `FROM_BASE` got the style of the parent.
    style: DrawingViewStyle,
}

/// The views of one sheet and the placed parts that they show.
pub(crate) struct SheetPresenter<'a> {
    views: &'a [DrawingBaseViewDefinition],
    instances: Vec<(&'a EvaluatedPart, [f64; 16])>,
}

impl<'a> SheetPresenter<'a> {
    pub(crate) fn new(views: &'a [DrawingBaseViewDefinition], parts: Vec<PlacedPart<'a>>) -> Self {
        let instances = parts.into_iter().map(|one| (one.part, one.place)).collect();
        Self { views, instances }
    }

    pub(crate) fn present(
        &self,
        view: &DrawingBaseViewDefinition,
    ) -> Result<ProjectedDrawingView, DomainError> {
        let look = Look {
            magnification: 1.0,
            style: self.style_of(view),
        };
        let mut shown = self.curves_of(view, look, self.views.len())?;
        let mut overlays = Vec::new();
        for spec in &view.overlays {
            overlays.push(self.overlay_curves(view, spec)?);
            shown.defects.extend(not_foreshortened(view, spec));
        }
        Ok(shown.with_overlays(overlays))
    }

    /// An overlay shows the model of its view with a different style, at the same place.
    fn overlay_curves(
        &self,
        view: &DrawingBaseViewDefinition,
        spec: &DrawingOverlaySpec,
    ) -> Result<Vec<SheetCurve>, DomainError> {
        let look = Look {
            magnification: 1.0,
            style: spec.style,
        };
        let mut own = view.clone();
        own.display_tangent_edges = spec.tangent_edges;
        Ok(self.curves_of(&own, look, self.views.len())?.curves)
    }

    /// `depth` limits a chain of details of details.
    fn curves_of(
        &self,
        view: &DrawingBaseViewDefinition,
        look: Look,
        depth: usize,
    ) -> Result<ViewCurves, DomainError> {
        let mut shown = match (&view.detail, view.draft_size_mm) {
            (Some(spec), _) => self.detail_curves(view, spec, look, depth)?,
            (None, Some(size)) => draft_curves(view, size),
            (None, None) => self.model_curves(view, look)?,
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
        look: Look,
        depth: usize,
    ) -> Result<ViewCurves, DomainError> {
        let parent = self.parent_of(view)?;
        ensure_detail_depth(view, depth)?;
        let ratio = view.scale / parent.scale;
        let nearer = Look {
            magnification: look.magnification * ratio,
            ..look
        };
        let mut shown = self.curves_of(parent, nearer, depth - 1)?;
        clip_detail_curves(&mut shown, view, parent, spec, ratio);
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
}

fn ensure_detail_depth(view: &DrawingBaseViewDefinition, depth: usize) -> Result<(), DomainError> {
    if depth == 0 {
        return Err(proj_err(
            "detail",
            format!("a parent chain without a loop, got view {:?}", view.name),
        ));
    }
    Ok(())
}

impl SheetPresenter<'_> {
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
            fills: Vec::new(),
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
        for corner in self.fills.iter_mut().flat_map(|(_, points)| points) {
            *corner = place(*corner);
        }
    }

    fn clip(&mut self, window: PlanarWindow, with_outline: bool) {
        let borders = window.borders();
        self.replace_each(|curve| curve.clip(&borders, crate::tolerances::GEOM_EPS));
        let fills = self.fills.iter();
        self.fills = fills
            .filter_map(|fill| shading::clip_to_window(fill, window))
            .collect();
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

/// The projection does not tell which curves are tangent edges, thus they keep their full length.
fn not_foreshortened(
    view: &DrawingBaseViewDefinition,
    spec: &DrawingOverlaySpec,
) -> Option<Defect> {
    let entity = format!("{}/{}", view.name, spec.name);
    let expected = "tangent edges with their full length";
    let code = "drawing.overlay.foreshortened";
    let is_asked = spec.tangent_edges && spec.foreshortened;
    is_asked.then(|| Defect::new(code, entity, "Foreshortened", expected))
}

fn center(view: &DrawingBaseViewDefinition) -> [f64; 2] {
    [view.center_x_mm, view.center_y_mm]
}

fn clip_detail_curves(
    shown: &mut ViewCurves,
    view: &DrawingBaseViewDefinition,
    parent: &DrawingBaseViewDefinition,
    spec: &DrawingDetailSpec,
    ratio: f64,
) {
    let (to, from, fence) = (center(view), center(parent), spec.fence_center_mm);
    shown.map(|p| [0, 1].map(|k| to[k] + (p[k] - from[k] - fence[k]) * ratio));
    shown.clip(
        window::fence_window(spec).scaled(ratio, to),
        spec.full_boundary,
    );
    let hidden = shown.curves.iter().filter(|placed| placed.hidden).count();
    shown.counts = [shown.curves.len() - hidden, hidden];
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
