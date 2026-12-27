// SPDX-License-Identifier: GPL-2.0-only
use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingError, annotation::unique_name};

/// The distance centre lines extend past each view edge in sheet millimetres.
pub const CENTERLINE_OVERSHOOT_MM: f64 = 4.;
const PERIOD_MM: f64 = 18.;
const STROKES_MM: [[f64; 2]; 2] = [[0., 12.], [14., 16.]];

/// Derive lower and upper sheet bounds from sampled projection points.
/// Example: `drawing_view_bounds([[0., 0.], [40., 20.]])`.
pub fn drawing_view_bounds(points: impl IntoIterator<Item = [f64; 2]>) -> Option<[[f64; 2]; 2]> {
    let mut points = points
        .into_iter()
        .filter(|point| point.iter().all(|v| v.is_finite()));
    let first = points.next()?;
    Some(points.fold([first, first], |[lower, upper], point| {
        [
            std::array::from_fn(|axis| lower[axis].min(point[axis])),
            std::array::from_fn(|axis| upper[axis].max(point[axis])),
        ]
    }))
}

impl DrawingDocument {
    /// Record the view association, e.g. `drawing.add_centerlines("Axes", "Top")?`.
    pub fn add_centerlines(
        &mut self,
        requested_name: &str,
        view_name: &str,
    ) -> Result<DrawingAnnotationDefinition, DrawingError> {
        let sheet = self.active_sheet();
        let target = &self.sheets()[sheet];
        require_view_on_sheet(target, view_name)?;
        let annotation = DrawingAnnotationDefinition::Centerlines {
            name: unique_name(requested_name, &target.annotations),
            view_name: view_name.into(),
            characteristic: None,
            material_removal: None,
        };
        self.add_annotation_definition(sheet, annotation.clone())?;
        Ok(annotation)
    }
}

fn require_view_on_sheet(
    sheet: &super::DrawingSheetRecipe,
    view_name: &str,
) -> Result<(), DrawingError> {
    if !sheet.views.iter().any(|view| view.name == view_name) {
        return Err(DrawingError(format!(
            "centerline view {view_name:?}: expected a view on the active sheet"
        )));
    }
    Ok(())
}

/// Orthogonal dash-dot strokes derived from the current view bounds.
pub struct DrawingCenterlines {
    length: [f64; 2],
}

impl DrawingCenterlines {
    /// Derive the stroke axes, e.g. `DrawingCenterlines::from_view_bounds([[0., 0.], [40., 20.]])`.
    pub fn from_view_bounds([lower, upper]: [[f64; 2]; 2]) -> Self {
        Self {
            length: std::array::from_fn(|axis| {
                upper[axis] - lower[axis] + 2. * CENTERLINE_OVERSHOOT_MM
            }),
        }
    }

    /// The dashes and the dots of the two axes on the sheet.
    /// Example: `DrawingCenterlines::strokes_mm([[0., 0.], [40., 20.]])`.
    pub fn strokes_mm([lower, upper]: [[f64; 2]; 2]) -> Vec<[[f64; 2]; 2]> {
        let lengths = Self::from_view_bounds([lower, upper]).length;
        let mut strokes = Vec::new();
        for axis in 0..2 {
            let start = lower[axis] - CENTERLINE_OVERSHOOT_MM;
            let across = 0.5 * (lower[1 - axis] + upper[1 - axis]);
            let place = |along: f64| {
                let mut point = [across; 2];
                point[axis] = start + along.min(lengths[axis]);
                point
            };
            let periods = (lengths[axis] / PERIOD_MM).ceil() as usize;
            let all = (0..periods)
                .flat_map(|k| STROKES_MM.map(|on| on.map(|s| s + k as f64 * PERIOD_MM)));
            let inside = all.filter(|on| on[0] < lengths[axis]);
            strokes.extend(inside.map(|on| on.map(place)));
        }
        strokes
    }

    /// Count nominal dashes and dots, e.g. `centerlines.curve_count()`.
    pub fn curve_count(&self) -> usize {
        self.length
            .into_iter()
            .map(|length| {
                let cycles = (length / PERIOD_MM).floor();
                let tail = length % PERIOD_MM;
                (cycles as usize)
                    .saturating_mul(2)
                    .saturating_add(usize::from(tail > STROKES_MM[0][0]))
                    .saturating_add(usize::from(tail > STROKES_MM[1][0]))
            })
            .fold(0, usize::saturating_add)
    }
}

#[cfg(test)]
#[path = "centerlines_tests.rs"]
mod tests;
