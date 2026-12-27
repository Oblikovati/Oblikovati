// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces of a shaded view. Its crop, its detail fence, and its breaks change them as they
//! change the curves (#4434).

use super::{SheetPresenter, ViewCurves};
use crate::{
    model::DrawingBaseViewDefinition,
    shaded::{collect_evaluated_part_triangles, place_facets},
    view_frame::{SheetPlacement, ViewFrame},
};
use oblikovati_api::types::{
    DrawingViewStyle, FROM_BASE_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE, SHADED_VIEW_STYLE,
};
use oblikovati_foundation::{Defect, DomainError, PlanarBorder, PlanarWindow};

/// A brightness, and the corners of a convex polygon on the sheet.
pub(crate) type Fill = (f32, Vec<[f64; 2]>);

pub(super) fn is_shaded(style: DrawingViewStyle) -> bool {
    [SHADED_VIEW_STYLE, SHADED_HIDDEN_LINE_VIEW_STYLE].contains(&style)
}

impl SheetPresenter<'_> {
    /// A view with the style of its parent shows a change of the parent.
    pub(super) fn style_of(&self, view: &DrawingBaseViewDefinition) -> DrawingViewStyle {
        let mut view = view;
        for _ in self.views {
            let parent = view.parent_view.as_deref();
            match parent.and_then(|name| self.view_named(name)) {
                Some(parent) if view.style == FROM_BASE_VIEW_STYLE => view = parent,
                _ => break,
            }
        }
        view.style
    }

    /// The surfaces that the viewer sees. The tessellation has only the whole model, thus a view
    /// that cuts the model shows its lines and tells that the shading is missing.
    pub(super) fn shade(
        &self,
        view: &DrawingBaseViewDefinition,
        origin: [f64; 3],
        frame: &ViewFrame,
        shown: &mut ViewCurves,
    ) -> Result<(), DomainError> {
        if cuts_the_model(view) {
            shown.defects.push(missing_shading_defect(&view.name));
            return Ok(());
        }
        let triangles = self.placed_triangles()?;
        let sheet = SheetPlacement::of_view(view);
        let facets = place_facets(&triangles, origin, frame, &sheet);
        shown.fills = facets
            .into_iter()
            .map(|f| (f.shade, f.points.to_vec()))
            .collect();
        Ok(())
    }

    fn placed_triangles(&self) -> Result<Vec<[[f64; 3]; 3]>, DomainError> {
        let mut triangles = Vec::new();
        for (part, place) in &self.instances {
            let local = collect_evaluated_part_triangles(part)?;
            triangles.extend(local.iter().map(|facet| facet.map(|at| moved(place, at))));
        }
        Ok(triangles)
    }
}

fn missing_shading_defect(view_name: &str) -> Defect {
    Defect::new(
        "drawing.view.shading",
        view_name,
        "a shaded style on a view that cuts the model",
        "a style of lines; the view shows its lines without the shading",
    )
}

fn cuts_the_model(view: &DrawingBaseViewDefinition) -> bool {
    view.section.is_some() || !view.break_outs.is_empty() || !view.slices.is_empty()
}

/// Apply the place of an occurrence, a matrix in row order.
fn moved(place: &[f64; 16], [x, y, z]: [f64; 3]) -> [f64; 3] {
    let row = |r: usize| place[r] * x + place[r + 1] * y + place[r + 2] * z + place[r + 3];
    [row(0), row(4), row(8)]
}

/// The part of a fill in a window. A disc is a polygon here, as its outline on the display is.
pub(super) fn clip_to_window(fill: &Fill, window: PlanarWindow) -> Option<Fill> {
    if window.borders().iter().all(|border| contains(border, fill)) {
        return Some(fill.clone());
    }
    sides_of(window)
        .into_iter()
        .try_fold(fill.clone(), |kept, side| clip(&kept, side))
}

fn contains(border: &PlanarBorder, (_, points): &Fill) -> bool {
    points.iter().all(|at| border.excess(*at) <= 0.0)
}

fn sides_of(window: PlanarWindow) -> Vec<PlanarBorder> {
    let PlanarWindow::Disc { center, .. } = window else {
        return window.borders();
    };
    let outline = window.outline().into_iter();
    let points = outline.flat_map(|arc| arc.display_points(crate::DISPLAY_MESH.chord_error));
    let points: Vec<_> = points.collect();
    let side = |pair: &[[f64; 2]]| {
        let normal = outward([pair[0], pair[1]], center)?;
        let offset = normal[0] * pair[0][0] + normal[1] * pair[0][1];
        Some(PlanarBorder::HalfPlane { normal, offset })
    };
    points.windows(2).filter_map(side).collect()
}

/// The unit normal of a side that points away from `center`; `None` for a side without a length.
fn outward([a, b]: [[f64; 2]; 2], center: [f64; 2]) -> Option<[f64; 2]> {
    let [x, y] = [b[1] - a[1], a[0] - b[0]];
    let length = x.hypot(y);
    let faces_out = x * (a[0] - center[0]) + y * (a[1] - center[1]) >= 0.0;
    let sign = if faces_out { 1.0 } else { -1.0 };
    (length > 0.0).then(|| [x, y].map(|value| sign * value / length))
}

/// The part of a convex polygon on the inner side of a straight border.
pub(super) fn clip((shade, points): &Fill, border: PlanarBorder) -> Option<Fill> {
    let mut kept = Vec::with_capacity(points.len() + 1);
    for (index, end) in points.iter().enumerate() {
        let start = points[(index + points.len() - 1) % points.len()];
        let [before, after] = [start, *end].map(|at| border.excess(at));
        if (before > 0.0) != (after > 0.0) {
            let part = before / (before - after);
            kept.push([0, 1].map(|k| start[k] + part * (end[k] - start[k])));
        }
        if after <= 0.0 {
            kept.push(*end);
        }
    }
    (kept.len() > 2).then_some((*shade, kept))
}
