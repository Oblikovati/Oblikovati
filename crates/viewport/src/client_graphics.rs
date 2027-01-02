// SPDX-License-Identifier: GPL-2.0-only
//! Client graphics: colored triangles, lines, points, and labels over the model. They are
//! presentation only and are never solid topology (#4389).

use crate::section_clip::SectionClipPlane;

/// One corner of a client graphic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportCorner {
    pub at: [f64; 3],
    /// `None` gives the corner the normal of its triangle.
    pub normal: Option<[f64; 3]>,
    /// sRGB channels and alpha from 0 to 1.
    pub color: [f32; 4],
}

/// The pattern of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportLinePattern {
    Continuous,
    Dashed,
    Dotted,
}

/// The mark that shows a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportPointMark {
    Circle,
    Cross,
    Dot,
    Plus,
    Square,
}

/// The geometry of one client graphic. All sizes are in pixels.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewportGraphicShape {
    Triangles(Vec<[ViewportCorner; 3]>),
    Lines {
        segments: Vec<[ViewportCorner; 2]>,
        pattern: ViewportLinePattern,
        width: f64,
    },
    Points {
        points: Vec<ViewportCorner>,
        mark: ViewportPointMark,
        size: f64,
    },
    Label {
        at: ViewportCorner,
        text: String,
        size: f64,
        /// Draw a filled box behind the text.
        boxed: bool,
    },
}

/// One client graphic and its layer.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportGraphic {
    pub shape: ViewportGraphicShape,
    /// Draw over the model without a depth test.
    pub on_top: bool,
    /// A larger number comes in front of a coplanar surface with a smaller one.
    pub priority: i64,
}

impl ViewportGraphic {
    /// Remove the parts on the normal side of each plane. A cut triangle or line keeps the colors
    /// that it had at the cut. Example: `graphic.clipped(&[plane])` gives `None` when nothing stays.
    pub fn clipped(self, planes: &[SectionClipPlane]) -> Option<Self> {
        let shape = planes
            .iter()
            .try_fold(self.shape, |shape, plane| clip_shape(shape, *plane))?;
        Some(Self { shape, ..self })
    }
}

fn clip_shape(
    shape: ViewportGraphicShape,
    plane: SectionClipPlane,
) -> Option<ViewportGraphicShape> {
    use ViewportGraphicShape as Shape;
    let is_kept = |c: &ViewportCorner| plane.signed_dist(c.at) <= 0.0;
    match shape {
        Shape::Triangles(all) => clip_triangles(&all, plane),
        Shape::Lines {
            segments,
            pattern,
            width,
        } => clip_lines(&segments, pattern, width, plane),
        Shape::Points { points, mark, size } => some_left(points.into_iter().filter(is_kept))
            .map(|points| Shape::Points { points, mark, size }),
        Shape::Label { ref at, .. } => is_kept(at).then_some(shape),
    }
}

fn clip_triangles(
    all: &[[ViewportCorner; 3]],
    plane: SectionClipPlane,
) -> Option<ViewportGraphicShape> {
    some_left(all.iter().flat_map(|it| clip_triangle(it, plane)))
        .map(ViewportGraphicShape::Triangles)
}

fn clip_lines(
    segments: &[[ViewportCorner; 2]],
    pattern: crate::ViewportLinePattern,
    width: f64,
    plane: SectionClipPlane,
) -> Option<ViewportGraphicShape> {
    let kept = segments.iter().filter_map(|it| clip_segment(*it, plane));
    some_left(kept).map(|segments| ViewportGraphicShape::Lines {
        segments,
        pattern,
        width,
    })
}

/// A shape without elements is not drawn.
fn some_left<T>(elements: impl Iterator<Item = T>) -> Option<Vec<T>> {
    let elements: Vec<T> = elements.collect();
    (!elements.is_empty()).then_some(elements)
}

/// Keep the part of the triangle inside the plane, as a fan of zero, one, or two triangles.
fn clip_triangle(
    corners: &[ViewportCorner; 3],
    plane: SectionClipPlane,
) -> Vec<[ViewportCorner; 3]> {
    let mut kept = Vec::with_capacity(4);
    for (index, start) in corners.iter().enumerate() {
        let end = &corners[(index + 1) % 3];
        let (from, to) = (plane.signed_dist(start.at), plane.signed_dist(end.at));
        if from <= 0.0 {
            kept.push(*start);
        }
        if (from < 0.0 && to > 0.0) || (from > 0.0 && to < 0.0) {
            kept.push(between(start, end, from / (from - to)));
        }
    }
    let pairs = kept.windows(2).skip(1);
    pairs.map(|pair| [kept[0], pair[0], pair[1]]).collect()
}

fn clip_segment(
    [start, end]: [ViewportCorner; 2],
    plane: SectionClipPlane,
) -> Option<[ViewportCorner; 2]> {
    let (from, to) = (plane.signed_dist(start.at), plane.signed_dist(end.at));
    let cut = || between(&start, &end, from / (from - to));
    match (from <= 0.0, to <= 0.0) {
        (true, true) => Some([start, end]),
        (true, false) => (from < 0.0).then(|| [start, cut()]),
        (false, true) => (to < 0.0).then(|| [cut(), end]),
        (false, false) => None,
    }
}

fn between(start: &ViewportCorner, end: &ViewportCorner, part: f64) -> ViewportCorner {
    let mix = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part);
    let normals = start.normal.zip(end.normal);
    let shade = part as f32;
    ViewportCorner {
        at: mix(start.at, end.at),
        normal: normals.map(|(a, b)| mix(a, b)),
        color: std::array::from_fn(|i| start.color[i] + (end.color[i] - start.color[i]) * shade),
    }
}

#[cfg(test)]
mod tests;
