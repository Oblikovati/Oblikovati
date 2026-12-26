// SPDX-License-Identifier: GPL-2.0-only
//! The letters of a sketch text as closed profiles (#4426).
use super::PlacedSketch;
use crate::{
    kernel::planar_curve::sketch::{TextLoop, text_areas},
    sketch::{Sketch2D, SketchEntityId, SketchError, SketchSpline2D, SketchSplineKind},
};

/// The borders of the letters as curves in a sketch of their own.
#[derive(Clone, Debug)]
pub struct SketchTextProfile {
    /// The sketch of the text with only the borders of its letters. The curves have the numbers
    /// 1, 2, 3 and so on in the order of the letters, thus a change of the last letter keeps the
    /// numbers of the letters before it.
    pub sketch: PlacedSketch,
    /// The curves of each filled area: the outer border first, then the holes.
    pub areas: Vec<Vec<Vec<SketchEntityId>>>,
}

impl PlacedSketch {
    /// Make closed profiles from the letters of a text, for an emboss or an engraving.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane};
    /// let mut sketches = DocumentSketches::default();
    /// let id = DocumentSketchId(1);
    /// sketches.add(id, "Label", SketchPlane::xy(), Sketch2D::default()).unwrap();
    /// let missing = sketches.get(id).unwrap().text_profile(SketchEntityId(7));
    /// assert!(missing.unwrap_err().contains("expected an existing text"));
    /// ```
    pub fn text_profile(&self, text: SketchEntityId) -> Result<SketchTextProfile, String> {
        let refused = |cause: String| format!("sketch text {}: {cause}", text.0);
        let subject = self
            .geometry
            .text(text)
            .map_err(|cause| cause.to_string())?;
        let anchor = self.geometry.point(subject.anchor);
        let anchor = anchor.map_err(|cause| cause.to_string())?.position;
        let mut borders = Borders::default();
        let areas = text_areas(subject, anchor).map_err(refused)?;
        let areas = areas.iter().map(|area| borders.add_area(area));
        let areas = areas.collect::<Added<Vec<_>>>();
        let areas = areas.map_err(|cause| refused(cause.to_string()))?;
        let sketch = Self {
            geometry: borders.sketch,
            ..self.clone()
        };
        Ok(SketchTextProfile { sketch, areas })
    }
}

type Added<T> = Result<T, SketchError>;

#[derive(Default)]
struct Borders {
    sketch: Sketch2D,
    last: u64,
}

impl Borders {
    fn next(&mut self) -> SketchEntityId {
        self.last += 1;
        SketchEntityId(self.last)
    }

    fn add_area(&mut self, area: &[TextLoop]) -> Added<Vec<Vec<SketchEntityId>>> {
        area.iter().map(|border| self.add_loop(border)).collect()
    }

    /// Edges that touch share one point, thus the profile is closed without a tolerance.
    fn add_loop(&mut self, border: &TextLoop) -> Added<Vec<SketchEntityId>> {
        let starts = border.iter().map(|edge| self.add_point(edge[0]));
        let starts = starts.collect::<Added<Vec<_>>>()?;
        let mut curves = Vec::with_capacity(border.len());
        for (index, edge) in border.iter().enumerate() {
            let end = starts[(index + 1) % starts.len()];
            curves.push(self.add_edge(starts[index], end, &edge[1..edge.len() - 1])?);
        }
        Ok(curves)
    }

    fn add_edge(
        &mut self,
        start: SketchEntityId,
        end: SketchEntityId,
        inner: &[[f64; 2]],
    ) -> Added<SketchEntityId> {
        let inner = inner.iter().map(|at| self.add_point(*at));
        let mut points = vec![start];
        points.extend(inner.collect::<Added<Vec<_>>>()?);
        points.push(end);
        let curve = self.next();
        if points.len() == 2 {
            self.sketch.add_line(curve, [start, end])?;
        } else {
            let spline = SketchSpline2D::new(curve, points, false, SketchSplineKind::Control)?;
            self.sketch.add_spline(spline)?;
        }
        Ok(curve)
    }

    fn add_point(&mut self, at: [f64; 2]) -> Added<SketchEntityId> {
        let point = self.next();
        self.sketch.add_point(point, at)?;
        Ok(point)
    }
}
