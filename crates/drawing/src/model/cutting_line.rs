// SPDX-License-Identifier: GPL-2.0-only
//! The lines of a cutting line on the sheet, and the section whose line is near a point (#4434).

use super::{DrawingBaseViewDefinition, DrawingDocument, DrawingSectionSpec, leader_text};

/// The length of an arrow line.
pub(crate) const ARROW_MM: f64 = 10.0;
/// The part of each end of the line that stays when the line is not shown whole.
const END_MM: f64 = 8.0;

type Point = [f64; 2];

impl DrawingSectionSpec {
    /// The visible legs of the line; `center` is the center of the parent.
    pub(crate) fn shown_legs(&self, center: Point) -> Vec<[Point; 2]> {
        let line = self.points_on_sheet(center);
        if self.show_entire_line {
            return line.windows(2).map(|leg| [leg[0], leg[1]]).collect();
        }
        let last = line.len() - 1;
        let ends = [[line[0], line[1]], [line[last], line[last - 1]]];
        ends.map(|[end, next]| [end, part_way(end, next)]).to_vec()
    }

    /// The arrow line at each end, from the cutting line to the tip.
    pub(crate) fn arrow_lines(&self, center: Point) -> [[Point; 2]; 2] {
        let line = self.points_on_sheet(center);
        let look = self.arrow_direction();
        let tip = |end: Point| [0, 1].map(|k| end[k] + ARROW_MM * look[k]);
        [line[0], line[line.len() - 1]].map(|end| [end, tip(end)])
    }

    fn points_on_sheet(&self, center: Point) -> Vec<Point> {
        let points = self.line_points_mm.iter();
        points.map(|at| [0, 1].map(|k| center[k] + at[k])).collect()
    }
}

/// The end of the visible part of a leg. The parts of a short leg do not cover each other.
fn part_way(from: Point, to: Point) -> Point {
    let along = [0, 1].map(|k| to[k] - from[k]);
    let share = (END_MM / along[0].hypot(along[1])).min(0.5);
    [0, 1].map(|k| from[k] + share * along[k])
}

impl DrawingDocument {
    /// The section of the active sheet whose cutting line is nearest to a point.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert!(drawing.section_with_line_at([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn section_with_line_at(
        &self,
        at_mm: [f64; 2],
        reach_mm: f64,
    ) -> Option<&DrawingBaseViewDefinition> {
        self.nearest_callout(reach_mm, |view, center| {
            let section = view.section.as_ref()?;
            let lines = section.shown_legs(center).into_iter();
            let lines = lines.chain(section.arrow_lines(center));
            let gaps = lines.map(|[a, b]| leader_text::distance_to_line(at_mm, a, b));
            gaps.min_by(f64::total_cmp)
        })
    }

    /// The view whose mark on its parent has the smallest gap; `gap` gets the center of the parent.
    pub(super) fn nearest_callout(
        &self,
        reach_mm: f64,
        gap: impl Fn(&DrawingBaseViewDefinition, Point) -> Option<f64>,
    ) -> Option<&DrawingBaseViewDefinition> {
        let views = &self.sheets().get(self.active_sheet())?.views;
        let gap = |view: &DrawingBaseViewDefinition| {
            let parent = view.parent_view.as_deref()?;
            let parent = views.iter().find(|own| own.name == parent)?;
            gap(view, [parent.center_x_mm, parent.center_y_mm])
        };
        let gaps = views.iter().filter_map(|view| Some((gap(view)?, view)));
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0))?;
        (nearest.0 <= reach_mm).then_some(nearest.1)
    }
}
