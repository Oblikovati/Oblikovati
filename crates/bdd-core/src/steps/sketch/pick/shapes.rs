// SPDX-License-Identifier: GPL-2.0-only
//! The sketch curves at their screen positions, and the places that the steps name (#4401).

use crate::steps::camera_view::Pixel;
use crate::steps::sketch::pick::bends::places_along;
use crate::steps::sketch::pick::sector::in_sector;
use crate::steps::sketch::pick::view::SketchView;
use oblikovati_api::wire::SketchEntityInfo;

pub type Segment = [Pixel; 2];

/// Two ends nearer than this are one corner of the sketch, in pixels.
pub const SAME_PLACE: f64 = 1.5;

/// Part of a line from its first end to the pick: as far from the end as from the middle, because
/// each of them takes a click of its own, also on a short line.
pub const PICK_PART: f64 = 0.25;

/// Space between the lowest curve and a pick below it, in pixels.
pub const BELOW: f64 = 60.0;

/// Space between a leader and the bounds of its text, in pixels.
pub const BESIDE_LEADER: f64 = 5.0;

/// Direction from the center of a circle to the pick: away from the axes of the sketch.
pub const PERIMETER_ANGLE: f64 = 0.7;

/// One side of a rectangle, as the user sees it.
#[derive(Clone, Copy, Debug)]
pub enum Side {
    Top,
    Left,
    Right,
    Bottom,
}

/// Lines, round curves, and points of the active sketch, in screen pixels.
#[derive(Default)]
pub struct ScreenSketch {
    pub lines: Vec<Segment>,
    /// The center and one place of the perimeter.
    pub circles: Vec<Segment>,
    /// The center and the middle of the arc.
    pub arcs: Vec<Segment>,
    /// The center and a place near the start of the arc.
    pub arc_starts: Vec<Segment>,
    /// The same as `arc_starts`, for an arc of more than half a turn.
    pub major_starts: Vec<Segment>,
    pub points: Vec<Pixel>,
    /// Rows of places along each spline and each equation curve.
    pub bends: Vec<Vec<Pixel>>,
}

impl ScreenSketch {
    /// # Example
    /// `ScreenSketch::new(&entities, &view).edge(Side::Top)?`
    pub fn new(entities: &[SketchEntityInfo], view: &SketchView) -> Self {
        let mut shapes = Self::default();
        for entity in entities {
            shapes.add(entity, view);
        }
        shapes
    }

    pub fn add(&mut self, entity: &SketchEntityInfo, view: &SketchView) {
        let places = sketch_points(entity);
        let pair = |a, b| Some([view.pixel(a)?, view.pixel(b)?]);
        match (entity.kind.as_str(), places.as_slice()) {
            ("line", [from, to]) => self.lines.extend(pair(*from, *to)),
            ("circle", [center]) => {
                let edge = along(*center, PERIMETER_ANGLE, entity.radius);
                self.circles.extend(pair(*center, edge));
            }
            ("arc", [center, start, end]) => {
                let middle = middle_of_arc(*center, *start, *end, entity.radius);
                self.arcs.extend(pair(*center, middle));
                let opposite = [0, 1].map(|axis| 2.0 * center[axis] - middle[axis]);
                let [near, major] = [middle, opposite]
                    .map(|middle| near_start(*center, *start, middle, entity.radius));
                self.arc_starts.extend(pair(*center, near));
                self.major_starts.extend(pair(*center, major));
            }
            ("point", [at]) => self.points.extend(view.pixel(*at)),
            (kind, places) => {
                let along = places_along(kind, places).into_iter();
                self.bends
                    .push(along.filter_map(|at| view.pixel(at)).collect());
            }
        }
    }

    /// A place on the side `side` of the rectangle of the sketch.
    pub fn edge(&self, side: Side) -> Result<Pixel, String> {
        self.edge_line(side).map(|line| part_of(line, PICK_PART))
    }

    pub fn edge_line(&self, side: Side) -> Result<Segment, String> {
        let rank = |line: &Segment| {
            let [x, y] = part_of(*line, 0.5);
            match side {
                Side::Top => y,
                Side::Left => x,
                Side::Right => -x,
                Side::Bottom => -y,
            }
        };
        let edges = self
            .lines
            .iter()
            .filter(|line| self.is_rectangle_edge(line));
        let found = edges.min_by(|a, b| rank(a).total_cmp(&rank(b)));
        found.copied().ok_or_else(|| self.missing("a rectangle"))
    }

    pub fn is_rectangle_edge(&self, line: &Segment) -> bool {
        line.iter().all(|end| {
            let others = self.lines.iter().filter(|other| *other != line);
            others.flatten().any(|at| distance(*at, *end) <= SAME_PLACE)
        })
    }

    pub fn upper_left_corner(&self) -> Result<Pixel, String> {
        let [a, b] = self.edge_line(Side::Top)?;
        Ok(if a[0] <= b[0] { a } else { b })
    }

    pub fn loose_line(&self) -> Result<Segment, String> {
        let mut lines = self.lines.iter();
        let found = lines.find(|line| !self.is_rectangle_edge(line));
        let missing = || self.missing("a line that is not a rectangle side");
        found.copied().ok_or_else(missing)
    }

    /// A place on the separate line, away from its ends.
    pub fn line(&self) -> Result<Pixel, String> {
        self.loose_line().map(|line| part_of(line, PICK_PART))
    }

    pub fn line_end(&self) -> Result<Pixel, String> {
        self.loose_line().map(|[_, end]| end)
    }

    /// The place where the separate line crosses the left side of the rectangle.
    pub fn crossing(&self) -> Result<Pixel, String> {
        let [line, edge] = [self.loose_line()?, self.edge_line(Side::Left)?];
        crossing_of(line, edge).ok_or_else(|| {
            format!("sketch crossing: expected {line:?} to cross the left side {edge:?}")
        })
    }

    /// The end of a branch line that is on a side of the rectangle.
    pub fn junction(&self) -> Result<Pixel, String> {
        let sides: Vec<&Segment> = self.rectangle_sides().collect();
        let branches = self
            .lines
            .iter()
            .filter(|line| !self.is_rectangle_edge(line));
        let on_side = |end: &&Pixel| sides.iter().any(|side| gap(**end, **side) <= SAME_PLACE);
        let found = branches.flatten().find(on_side);
        let missing = || self.missing("a branch line that starts on a rectangle side");
        found.copied().ok_or_else(missing)
    }

    pub fn rectangle_sides(&self) -> impl Iterator<Item = &Segment> {
        self.lines
            .iter()
            .filter(|line| self.is_rectangle_edge(line))
    }

    pub fn circle_center(&self) -> Result<Pixel, String> {
        let first = self.circles.first().map(|[center, _]| *center);
        first.ok_or_else(|| self.missing("a circle"))
    }

    pub fn circle_perimeter(&self) -> Result<Pixel, String> {
        let first = self.circles.first().map(|[_, edge]| *edge);
        first.ok_or_else(|| self.missing("a circle"))
    }

    /// The radius in pixels of the first curve of the wire kind `kind`.
    pub fn radius_of(&self, kind: &str) -> Option<f64> {
        let curves = if kind == "circle" {
            &self.circles
        } else {
            &self.arcs
        };
        let [center, outline] = *curves.first()?;
        Some(distance(center, outline))
    }

    /// The middle of an arc is a pick of its own in Measure; see [`Self::arc_near_start`].
    pub fn arc(&self) -> Result<Pixel, String> {
        let first = self.arcs.first().map(|[_, middle]| *middle);
        first.ok_or_else(|| self.missing("an arc"))
    }

    pub fn arc_near_start(&self) -> Result<Pixel, String> {
        let first = self.arc_starts.first().map(|[_, start]| *start);
        first.ok_or_else(|| self.missing("an arc"))
    }

    pub fn major_arc_near_start(&self) -> Result<Pixel, String> {
        let first = self.major_starts.first().map(|[_, start]| *start);
        first.ok_or_else(|| self.missing("an arc"))
    }

    /// The place of the leader below its text: the window puts the text beside a steep leader and
    /// above a flat one, so that the leader does not cross it.
    pub fn leader_start(&self, text: Pixel, size: [f64; 2]) -> Result<Pixel, String> {
        let first = self.arcs.first().ok_or_else(|| self.missing("an arc"))?;
        let gap = |side: f64| side * 0.5 + BESIDE_LEADER;
        let below = [text[0], text[1] + gap(size[1])];
        // The application compares the distances from the start of the leader, not from the text.
        let [across, down] = [0, 1].map(|axis| (below[axis] - first[0][axis]).abs());
        // At 45 degrees the rounded bounds of the text cannot tell the larger one, and the
        // application puts the text above its leader (#4430).
        Ok(if down > across + SAME_PLACE {
            [text[0] - gap(size[0]), text[1]]
        } else {
            below
        })
    }

    /// The end of the radius leader on the arc, for a value at `text`.
    pub fn leader_end(&self, text: Pixel) -> Result<Pixel, String> {
        let first = self.arcs.first().ok_or_else(|| self.missing("an arc"))?;
        let [center, middle] = *first;
        let part = distance(center, middle) / distance(center, text);
        if part.is_finite() {
            return Ok(part_of([center, text], part));
        }
        Err(format!(
            "radius leader: expected a value away from {center:?}"
        ))
    }

    /// The place of a coarse net over the free part of `window` that is farthest from each
    /// curve and from `taken`. The panels of the tools cover the left half.
    pub fn empty_place(&self, window: [f64; 4], taken: &[Pixel]) -> Pixel {
        let [left, top, width, height] = window;
        let best = self.freest(window, taken, |_| true);
        best.unwrap_or([left + width * 0.5, top + height * 0.5])
    }

    /// The freest place of the net in a sector of `degrees` between two of the lines.
    pub fn place_in_sector(
        &self,
        window: [f64; 4],
        taken: &[Pixel],
        degrees: f64,
    ) -> Result<Pixel, String> {
        let pairs = self.lines.iter().enumerate();
        let pairs = pairs.flat_map(|(at, first)| {
            let later = self.lines[at + 1..].iter();
            later.map(move |second| [*first, *second])
        });
        let pairs: Vec<_> = pairs.collect();
        let fits = |at: &Pixel| pairs.iter().any(|pair| in_sector(*pair, degrees, *at));
        let place = self.freest(window, taken, fits);
        place.ok_or_else(|| self.missing(&format!("a free sector of {degrees} degrees")))
    }

    pub fn freest(
        &self,
        window: [f64; 4],
        taken: &[Pixel],
        fits: impl Fn(&Pixel) -> bool,
    ) -> Option<Pixel> {
        let room = |at: &Pixel| self.clearance(*at, taken);
        let fitting = Self::net(window).filter(fits);
        fitting.max_by(|a, b| room(a).total_cmp(&room(b)))
    }

    /// The places of a coarse net over the free part of the window.
    pub fn net([left, top, width, height]: [f64; 4]) -> impl Iterator<Item = Pixel> {
        let net = (0..9).flat_map(|row| (0..9).map(move |column| [column, row]));
        net.map(move |[column, row]| {
            [
                left + width * (0.52 + 0.04 * f64::from(column)),
                top + height * (0.35 + 0.05 * f64::from(row)),
            ]
        })
    }

    /// The place in `bounds` that is farthest from each curve.
    pub fn clear_place(&self, [x, y, width, height]: [f64; 4]) -> Pixel {
        let parts = [0.5, 0.15, 0.3, 0.7, 0.85];
        let places = parts.map(|part| [x + width * part, y + height * 0.5]);
        let room = |at: &Pixel| self.clearance(*at, &[]);
        let better = |best: Pixel, at: Pixel| if room(&at) > room(&best) { at } else { best };
        places.into_iter().fold(places[0], better)
    }

    /// Straight below the middle of the first line, away from all curves.
    pub fn beside_line(&self) -> Result<Pixel, String> {
        let line = self.lines.first().ok_or_else(|| self.missing("a line"))?;
        let rightmost = self.lines.iter().flatten().map(|at| at[0]);
        let rightmost = rightmost.fold(f64::NEG_INFINITY, f64::max);
        Ok([rightmost + BELOW, part_of(*line, 0.5)[1]])
    }

    pub fn clearance(&self, at: Pixel, taken: &[Pixel]) -> f64 {
        let lines = self.lines.iter().map(|line| gap(at, *line));
        let bends = self.bends.iter().flat_map(|row| row.windows(2));
        let lines = lines.chain(bends.map(|leg| gap(at, [leg[0], leg[1]])));
        let round = self.circles.iter().chain(&self.arcs);
        let round = round.map(|[center, edge]| distance(at, *center) - distance(*center, *edge));
        let places = self.points.iter().chain(taken);
        let places = places.map(|place| distance(at, *place));
        let all = lines.chain(round.map(f64::abs)).chain(places);
        all.fold(f64::INFINITY, f64::min)
    }

    pub fn missing(&self, wanted: &str) -> String {
        format!(
            "active sketch: expected {wanted}, got {} line(s), {} circle(s), {} arc(s)",
            self.lines.len(),
            self.circles.len(),
            self.arcs.len()
        )
    }
}

pub fn sketch_points(entity: &SketchEntityInfo) -> Vec<Pixel> {
    let points = entity.points.iter().flatten().flatten();
    points
        .filter_map(|point| <Pixel>::try_from(point.as_slice()).ok())
        .collect()
}

pub fn along(center: Pixel, angle: f64, radius: f64) -> Pixel {
    [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ]
}

/// The contract does not give the direction of an arc, thus this is the middle of the
/// shorter arc between the two ends.
pub fn middle_of_arc(center: Pixel, start: Pixel, end: Pixel, radius: f64) -> Pixel {
    let [dx, dy] = [0, 1].map(|i| start[i] + end[i] - 2.0 * center[i]);
    along(center, dy.atan2(dx), radius)
}

/// A place on the arc between its start and its middle, nearer to the start.
pub fn near_start(center: Pixel, start: Pixel, middle: Pixel, radius: f64) -> Pixel {
    let [from, to] = [start, middle].map(|at| (at[1] - center[1]).atan2(at[0] - center[0]));
    let turn = (to - from).sin().atan2((to - from).cos());
    along(center, from + turn * PICK_PART, radius)
}

pub fn part_of([from, to]: Segment, part: f64) -> Pixel {
    [0, 1].map(|i| from[i] + (to[i] - from[i]) * part)
}

pub fn distance(a: Pixel, b: Pixel) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Distance from `at` to the nearest place of `line`.
pub fn gap(at: Pixel, line: Segment) -> f64 {
    let [from, to] = line;
    let [x, y] = [0, 1].map(|i| to[i] - from[i]);
    let length = x * x + y * y;
    if length == 0.0 {
        return distance(at, from);
    }
    let part = ((at[0] - from[0]) * x + (at[1] - from[1]) * y) / length;
    distance(at, part_of(line, part.clamp(0.0, 1.0)))
}

/// The common place of two lines, if it is on each of them.
pub fn crossing_of([a, b]: Segment, [c, d]: Segment) -> Option<Pixel> {
    let [r, s, q] = [[a, b], [c, d], [a, c]].map(|[from, to]| [to[0] - from[0], to[1] - from[1]]);
    let turn = |u: Pixel, v: Pixel| u[0] * v[1] - u[1] * v[0];
    let across = turn(r, s);
    let parts = [turn(q, s) / across, turn(q, r) / across];
    let inside = parts.iter().all(|part| (0.0..=1.0).contains(part));
    inside.then(|| part_of([a, b], parts[0]))
}
