// SPDX-License-Identifier: GPL-2.0-only
//! Find the client graphic under a view line.

use super::shapes::{DrawnGraphic, DrawnShape, GraphicsCorner};

/// The point of a client graphic that a view line hits.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphicsPick {
    pub client: String,
    pub node: String,
    pub point: [f64; 3],
    /// The front side of a triangle; zero for a line, a point, or a label.
    pub normal: [f64; 3],
    /// Position on the view line, in lengths of its direction.
    pub distance: f64,
    /// The model does not cover this graphic.
    pub on_top: bool,
}

type Hit = (f64, [f64; 3], [f64; 3]);

struct Sight<'a> {
    origin: [f64; 3],
    direction: [f64; 3],
    spans: &'a [([f64; 2], bool)],
    aperture: [f64; 2],
}

/// The nearest selectable graphic. One that is on top wins over one that the model can cover.
pub(super) fn nearest(
    graphics: &[DrawnGraphic],
    [origin, direction]: [[f64; 3]; 2],
    spans: &[([f64; 2], bool)],
    aperture: [f64; 2],
) -> Option<GraphicsPick> {
    let sight = Sight {
        origin,
        direction,
        spans,
        aperture,
    };
    // Interaction graphics have no client that could use the pick.
    graphics
        .iter()
        .filter(|graphic| graphic.selectable && !graphic.client.is_empty())
        .filter_map(|graphic| sight.pick(graphic))
        .min_by(cmp_graphics_pick)
}

fn cmp_graphics_pick(a: &GraphicsPick, b: &GraphicsPick) -> std::cmp::Ordering {
    b.on_top
        .cmp(&a.on_top)
        .then(a.distance.total_cmp(&b.distance))
}

impl Sight<'_> {
    fn pick(&self, graphic: &DrawnGraphic) -> Option<GraphicsPick> {
        let (distance, point, normal) = self.nearest_on(&graphic.shape)?;
        Some(GraphicsPick {
            client: graphic.client.clone(),
            node: graphic.node.clone(),
            point,
            normal,
            distance,
            on_top: graphic.on_top,
        })
    }

    fn first_seen(&self, hits: impl Iterator<Item = Hit>) -> Option<Hit> {
        hits.filter(|hit| self.is_seen(hit.0))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    fn nearest_on(&self, shape: &DrawnShape) -> Option<Hit> {
        match shape {
            DrawnShape::Triangles(all) => {
                self.first_seen(all.iter().filter_map(|it| self.on_triangle(it)))
            }
            DrawnShape::Lines { segments, .. } => self.first_seen(
                segments
                    .iter()
                    .filter_map(|[a, b]| self.near_segment(a.at, b.at)),
            ),
            DrawnShape::Points { points, .. } => self.first_seen(
                points
                    .iter()
                    .filter_map(|it| self.near_segment(it.at, it.at)),
            ),
            DrawnShape::Label { at, .. } => {
                self.first_seen(self.near_segment(at.at, at.at).into_iter())
            }
        }
    }

    fn is_seen(&self, distance: f64) -> bool {
        let mut spans = self.spans.iter();
        spans.any(|([enter, leave], _)| (*enter..=*leave).contains(&distance))
    }

    /// The signs of the three volumes tell if the line goes through the triangle; a line in the
    /// plane of the triangle does not hit it.
    fn on_triangle(&self, corners: &[GraphicsCorner; 3]) -> Option<Hit> {
        let [a, b, c] = corners.map(|corner| sub(corner.at, self.origin));
        let volume = |p, q| dot(self.direction, cross(p, q));
        let weights = [volume(b, c), volume(c, a), volume(a, b)];
        let total: f64 = weights.iter().sum();
        let inside = weights.iter().all(|w| *w >= 0.0) || weights.iter().all(|w| *w <= 0.0);
        if !inside || total == 0.0 {
            return None;
        }
        let at = std::array::from_fn(|i| {
            (weights[0] * a[i] + weights[1] * b[i] + weights[2] * c[i]) / total
        });
        let distance = dot(at, self.direction) / dot(self.direction, self.direction);
        let normal = unit(cross(sub(b, a), sub(c, a)))?;
        Some((distance, add(self.origin, at), normal))
    }

    /// The point of a segment that is nearest to the line, when it is in the aperture.
    fn near_segment(&self, start: [f64; 3], end: [f64; 3]) -> Option<Hit> {
        let along = sub(end, start);
        let from = sub(start, self.origin);
        let d = self.direction;
        let (dd, da, aa) = (dot(d, d), dot(d, along), dot(along, along));
        let (df, af) = (dot(d, from), dot(along, from));
        let spread = dd * aa - da * da;
        // A point and a segment along the view line have no single nearest place; take the start.
        let part = if spread > 0.0 {
            ((da * df - dd * af) / spread).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let point = add(start, along.map(|cell| cell * part));
        let distance = dot(sub(point, self.origin), d) / dd;
        let on_line = add(self.origin, d.map(|cell| cell * distance));
        let gap = sub(point, on_line);
        let radius = self.aperture[0] + self.aperture[1] * distance;
        (dot(gap, gap).sqrt() <= radius).then_some((distance, point, [0.0; 3]))
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let length = dot(a, a).sqrt();
    length.is_normal().then(|| a.map(|cell| cell / length))
}
