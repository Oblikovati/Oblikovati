// SPDX-License-Identifier: GPL-2.0-only
//! The regions that lines make in the parameters of a trimmed surface (#4405).
//!
//! All lines go into one graph. Its cycles are the regions, and the boundary of the surface tells
//! which of them are on the surface. Each later answer reads the graph, thus two neighbours always
//! have the same edge between them.

use super::{
    trim::{UvRegion, signed_area_2d},
    uv_notch::{
        intern_vertex, point_on_segment_param, segment_intersection_params, turn_angle_ccw,
    },
    uv_poly::point_in_polygon,
};
use std::collections::{BTreeMap, BTreeSet};

type Place = [f64; 2];
/// A set of regions of one surface.
pub(super) type RegionSet = BTreeSet<usize>;

/// A line on the surface that divides it.
pub(super) struct UvCut {
    pub(super) places: Vec<Place>,
    pub(super) is_closed: bool,
}

/// Where an edge comes from.
#[derive(Default)]
struct EdgeSource {
    /// The surface is on the left of the edge, in the direction from the first vertex and back.
    boundary: [bool; 2],
    cuts: BTreeSet<usize>,
}

impl EdgeSource {
    /// Whether the surface is on exactly one side of the edge.
    fn is_boundary(&self) -> bool {
        self.boundary[0] != self.boundary[1]
    }
}

struct Segment {
    ends: [Place; 2],
    /// The number of the cut; nothing for the boundary of the surface.
    cut: Option<usize>,
}

/// The half-edges `2 k` and `2 k + 1` are the two directions of the edge `k`. The region of a
/// half-edge is on its left.
pub(super) struct UvArrangement {
    places: Vec<Place>,
    halves: Vec<[usize; 2]>,
    sources: Vec<EdgeSource>,
    leaving: Vec<Vec<usize>>,
    region_of: Vec<Option<usize>>,
    on_surface: RegionSet,
}

impl UvArrangement {
    /// The surface has its interior on the left of each loop of `boundary`.
    ///
    /// Example: `let regions = UvArrangement::new(&[outer, hole], &[cut]);`
    pub(super) fn new(boundary: &[Vec<Place>], cuts: &[UvCut]) -> Self {
        let segments = segments_of(boundary, cuts);
        let mut places = Vec::new();
        let mut edges = split_edges(&segments, &mut places);
        remove_open_ends(&mut edges);
        let mut made = Self::with_edges(places, edges);
        made.find_regions();
        made.on_surface = made.regions_on_surface();
        made
    }

    fn with_edges(places: Vec<Place>, edges: BTreeMap<[usize; 2], EdgeSource>) -> Self {
        let mut leaving = vec![Vec::new(); places.len()];
        let (mut halves, mut sources) = (Vec::new(), Vec::new());
        for ([from, to], source) in edges {
            for half in [[from, to], [to, from]] {
                leaving[half[0]].push(halves.len());
                halves.push(half);
            }
            sources.push(source);
        }
        Self {
            places,
            region_of: vec![None; halves.len()],
            halves,
            sources,
            leaving,
            on_surface: RegionSet::new(),
        }
    }

    /// The regions that are on the surface.
    pub(super) fn regions(&self) -> &RegionSet {
        &self.on_surface
    }

    /// The region of the surface that has `place` inside it.
    pub(super) fn region_at(&self, place: Place) -> Option<usize> {
        let mut regions = self.on_surface.iter().copied();
        regions.find(|region| {
            let outlines = self.outlines(&RegionSet::from([*region]));
            outlines.iter().any(|outline| outline.contains(place))
        })
    }

    /// The cuts that have a region of the surface on each side.
    pub(super) fn dividing_cuts(&self) -> BTreeSet<usize> {
        let is_on = |half: usize| self.region_of[half].filter(|at| self.on_surface.contains(at));
        let divides = |edge: &usize| {
            let sides = [is_on(2 * edge), is_on(2 * edge + 1)];
            sides[0] != sides[1] && sides.iter().all(Option::is_some)
        };
        let edges = (0..self.sources.len()).filter(divides);
        edges
            .flat_map(|edge| self.sources[edge].cuts.iter().copied())
            .collect()
    }

    /// The boundaries of the area that the regions of `group` have together.
    pub(super) fn outlines(&self, group: &RegionSet) -> Vec<UvRegion> {
        let is_in = |half: usize| self.region_of[half].is_some_and(|at| group.contains(&at));
        let loops = self.cycles(&|half| is_in(half) && !is_in(half ^ 1));
        let polygons = loops.iter().map(|cycle| self.polygon(cycle));
        let (outer, holes): (Vec<_>, Vec<_>) =
            polygons.partition(|polygon| signed_area_2d(polygon) > 0.0);
        let mut outlines: Vec<UvRegion> = outer.into_iter().map(UvRegion::without_holes).collect();
        for hole in holes {
            let middle = [0, 1].map(|axis| 0.5 * (hole[0][axis] + hole[1][axis]));
            let around = outlines.iter_mut();
            let around = around.filter(|outline| point_in_polygon(middle, &outline.outer));
            if let Some(outline) = around.min_by(|a, b| a.size().total_cmp(&b.size())) {
                outline.holes.push(hole);
            }
        }
        outlines
    }

    fn polygon(&self, cycle: &[usize]) -> Vec<Place> {
        let start = |half: &usize| self.places[self.halves[*half][0]];
        cycle.iter().map(start).collect()
    }

    /// The closed lines of the half-edges that `is_used` gives, with the region on the left.
    fn cycles(&self, is_used: &dyn Fn(usize) -> bool) -> Vec<Vec<usize>> {
        let mut is_free: Vec<bool> = (0..self.halves.len()).map(is_used).collect();
        let mut cycles = Vec::new();
        for first in 0..self.halves.len() {
            let (mut cycle, mut next) = (Vec::new(), Some(first));
            while let Some(half) = next.filter(|half| is_free[*half]) {
                is_free[half] = false;
                cycle.push(half);
                next = self.turn_left(half, is_used);
            }
            if !cycle.is_empty() {
                cycles.push(cycle);
            }
        }
        cycles
    }

    /// The half-edge that continues `half` with the largest turn to the left.
    fn turn_left(&self, half: usize, is_used: &dyn Fn(usize) -> bool) -> Option<usize> {
        let [from, at] = self.halves[half];
        let direction = [0, 1].map(|axis| self.places[at][axis] - self.places[from][axis]);
        let turn = |next: &usize| {
            let to = self.places[self.halves[*next][1]];
            turn_angle_ccw(direction, self.places[at], to)
        };
        let next = self.leaving[at].iter().copied();
        let next = next.filter(|next| *next != half ^ 1 && is_used(*next));
        next.max_by(|a, b| turn(a).total_cmp(&turn(b)))
    }

    /// Give each half-edge its region. A cycle with a positive area goes around a region; each other
    /// one is a hole in the smallest region around it.
    fn find_regions(&mut self) {
        let cycles = self.cycles(&|_| true).into_iter();
        let (around, holes): (Vec<_>, Vec<_>) =
            cycles.partition(|cycle| signed_area_2d(&self.polygon(cycle)) > 0.0);
        let parents = self.regions_around(&around, &holes);
        let regions = around.iter().zip((0..).map(Some));
        for (cycle, region) in regions.chain(holes.iter().zip(parents)) {
            cycle.iter().for_each(|half| self.region_of[*half] = region);
        }
    }

    /// The smallest region around each hole, from another part of the graph.
    fn regions_around(&self, around: &[Vec<usize>], holes: &[Vec<usize>]) -> Vec<Option<usize>> {
        let parts = self.connected_parts();
        let part = |cycle: &[usize]| parts[self.halves[cycle[0]][0]];
        let outer: Vec<_> = around.iter().map(|cycle| self.polygon(cycle)).collect();
        let parent = |hole: &[usize]| {
            let place = self.places[self.halves[hole[0]][0]];
            let found = (0..outer.len()).filter(|at| {
                part(&around[*at]) != part(hole) && point_in_polygon(place, &outer[*at])
            });
            let size = |at: &usize| signed_area_2d(&outer[*at]);
            found.min_by(|a, b| size(a).total_cmp(&size(b)))
        };
        holes.iter().map(|hole| parent(hole)).collect()
    }

    /// The number of the connected part of the graph that each vertex is in.
    fn connected_parts(&self) -> Vec<usize> {
        let mut parts = vec![usize::MAX; self.places.len()];
        for first in 0..parts.len() {
            let mut open = vec![first];
            while let Some(at) = open.pop() {
                if parts[at] == usize::MAX {
                    parts[at] = first;
                    open.extend(self.leaving[at].iter().map(|half| self.halves[*half][1]));
                }
            }
        }
        parts
    }

    /// Start at the boundary of the surface, and go over each edge that is not a boundary.
    fn regions_on_surface(&self) -> RegionSet {
        let is_seed = |half: &usize| {
            let source = &self.sources[half / 2];
            source.is_boundary() && source.boundary[half % 2]
        };
        let seeds = (0..self.halves.len()).filter(is_seed);
        let mut open: Vec<usize> = seeds.filter_map(|half| self.region_of[half]).collect();
        let mut found = RegionSet::new();
        while let Some(region) = open.pop() {
            if found.insert(region) {
                let own = (0..self.halves.len()).filter(|half| {
                    self.region_of[*half] == Some(region) && !self.sources[half / 2].is_boundary()
                });
                open.extend(own.filter_map(|half| self.region_of[half ^ 1]));
            }
        }
        found
    }
}

fn segments_of(boundary: &[Vec<Place>], cuts: &[UvCut]) -> Vec<Segment> {
    let pairs = |places: &[Place], is_closed: bool, cut: Option<usize>| -> Vec<Segment> {
        let count = places.len() - usize::from(!is_closed && !places.is_empty());
        let ends = (0..count).map(|at| [places[at], places[(at + 1) % places.len()]]);
        ends.map(|ends| Segment { ends, cut }).collect()
    };
    let boundary = boundary.iter().flat_map(|places| pairs(places, true, None));
    let cuts = cuts.iter().enumerate();
    let cuts = cuts.flat_map(|(number, cut)| pairs(&cut.places, cut.is_closed, Some(number)));
    boundary.chain(cuts).collect()
}

/// Divide each segment where another one touches it, and join the parts that are at the same place.
fn split_edges(segments: &[Segment], places: &mut Vec<Place>) -> BTreeMap<[usize; 2], EdgeSource> {
    let mut edges: BTreeMap<_, EdgeSource> = BTreeMap::new();
    for segment in segments {
        let [from, to] = segment.ends;
        let at = |t: f64| [0, 1].map(|axis| from[axis] + t * (to[axis] - from[axis]));
        let stops = split_places(segment, segments).into_iter();
        let stops: Vec<usize> = stops.map(|t| intern_vertex(places, at(t))).collect();
        for pair in stops.windows(2).filter(|pair| pair[0] != pair[1]) {
            let is_back = pair[0] > pair[1];
            let key = [pair[0].min(pair[1]), pair[0].max(pair[1])];
            let source = edges.entry(key).or_default();
            match segment.cut {
                Some(cut) => drop(source.cuts.insert(cut)),
                None => source.boundary[usize::from(is_back)] = true,
            }
        }
    }
    edges
}

/// The fractions of `segment` where the parts of it start and end.
fn split_places(segment: &Segment, all: &[Segment]) -> Vec<f64> {
    let [from, to] = segment.ends;
    let mut found = vec![0.0, 1.0];
    for other in all {
        let [start, end] = other.ends;
        let touches = [start, end].map(|end| point_on_segment_param(end, from, to));
        found.extend(touches.into_iter().flatten());
        let crossing = segment_intersection_params(from, to, start, end);
        found.extend(crossing.map(|(along, _)| along));
    }
    found.sort_by(f64::total_cmp);
    found
}

/// A line that stops inside a region divides nothing.
fn remove_open_ends(edges: &mut BTreeMap<[usize; 2], EdgeSource>) {
    loop {
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
        for end in edges.keys().flatten() {
            *counts.entry(*end).or_default() += 1;
        }
        let before = edges.len();
        edges.retain(|ends, _| ends.iter().all(|end| counts[end] > 1));
        if edges.len() == before {
            return;
        }
    }
}

impl UvRegion {
    fn without_holes(outer: Vec<Place>) -> Self {
        Self {
            outer,
            holes: Vec::new(),
        }
    }

    fn size(&self) -> f64 {
        signed_area_2d(&self.outer)
    }

    fn contains(&self, place: Place) -> bool {
        let is_in = |polygon: &Vec<Place>| point_in_polygon(place, polygon);
        is_in(&self.outer) && !self.holes.iter().any(is_in)
    }
}

#[cfg(test)]
#[path = "uv_arrangement_tests.rs"]
mod tests;
