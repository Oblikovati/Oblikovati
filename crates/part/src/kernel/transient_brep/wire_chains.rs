// SPDX-License-Identifier: GPL-2.0-only
//! Connects loose edges into wires: one wire for each loop or open run, in walking order (#4416).
use crate::kernel::body_queries::{collect_unique_shapes, sample_edge_polyline};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp,
    topods::{self, Compound, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeWire;
use oblikovati_api::wire::WirePolyline;

const CHORD_TOLERANCE: f64 = 1.0e-2; // tol:display — distance of a reply polyline to its curve, in cm

/// One edge and the numbers of its first and last vertex, in the direction of the edge.
struct Link {
    edge: Shape,
    ends: [usize; 2],
}

/// Edge numbers in walking order; `true` walks the edge from its last vertex.
struct Chain {
    steps: Vec<(usize, bool)>,
    closed: bool,
}

/// The edges of one shape with the edge ends at each vertex.
struct EdgeGraph {
    links: Vec<Link>,
    /// The edge number of each edge end, by vertex number; a closed edge is there two times.
    at_vertex: Vec<Vec<usize>>,
}

/// Make one wire and one polyline for each chain of connected edges.
/// Example: `let (body, polylines) = assemble_wire_body(&section)?;`.
pub(super) fn assemble_wire_body(shape: &Shape) -> Result<(Shape, Vec<WirePolyline>), String> {
    let graph = EdgeGraph::new(collect_unique_shapes(
        shape,
        ShapeEnum::Edge,
        ShapeEnum::Shape,
    )?)?;
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    let mut polylines = Vec::new();
    for chain in graph.chains() {
        builder
            .add(&mut compound, &graph.wire(&chain)?)
            .map_err(|cause| cause.to_string())?;
        polylines.extend(graph.polyline(&chain)?);
    }
    Ok((Shape::from(compound), polylines))
}

impl EdgeGraph {
    fn new(edges: Vec<Shape>) -> Result<Self, String> {
        let mut vertices = IndexedMapOfShape::default();
        let mut links = Vec::with_capacity(edges.len());
        for edge in edges {
            let typed = topods::edge(&edge).map_err(|cause| cause.to_string())?;
            let (first, last) = topexp::vertices(&typed, true);
            let ends = [Shape::from(first), Shape::from(last)].map(|end| vertices.add(end));
            links.push(Link { edge, ends });
        }
        let mut at_vertex = vec![Vec::new(); vertices.extent() + 1];
        for (number, link) in links.iter().enumerate() {
            link.ends
                .iter()
                .for_each(|end| at_vertex[*end].push(number));
        }
        Ok(Self { links, at_vertex })
    }

    /// Runs that start at a free end or at a junction come first; only loops are left after them.
    fn chains(&self) -> Vec<Chain> {
        let mut used = vec![false; self.links.len()];
        let mut chains = Vec::new();
        for runs in [true, false] {
            for (number, link) in self.links.iter().enumerate() {
                let start = link.ends.iter().find(|end| !runs || !self.passes(**end));
                if let Some(start) = start.filter(|_| !used[number]) {
                    chains.push(self.walk(number, *start, &mut used));
                }
            }
        }
        chains
    }

    /// With exactly two edge ends at a vertex there is only one way to go on.
    fn passes(&self, vertex: usize) -> bool {
        self.at_vertex[vertex].len() == 2
    }

    fn walk(&self, first: usize, start: usize, used: &mut [bool]) -> Chain {
        let mut steps = Vec::new();
        let (mut at, mut next) = (start, Some(first));
        while let Some(number) = next {
            used[number] = true;
            let [from, to] = self.links[number].ends;
            steps.push((number, from != at));
            at = if from == at { to } else { from };
            let onward = self.at_vertex[at].iter().find(|other| !used[**other]);
            next = onward.copied().filter(|_| at != start && self.passes(at));
        }
        Chain {
            steps,
            closed: at == start,
        }
    }

    fn wire(&self, chain: &Chain) -> Result<Shape, String> {
        let mut maker = BRepBuilderAPIMakeWire::new();
        for (number, _) in &chain.steps {
            let edge =
                topods::edge(&self.links[*number].edge).map_err(|cause| cause.to_string())?;
            maker.add_edge(&edge).map_err(|cause| cause.to_string())?;
        }
        let wire = maker.wire();
        let expected = |cause| format!("wire of {} edges: {cause}", chain.steps.len());
        wire.map(Shape::from).map_err(expected)
    }

    /// The end point of a closed polyline is its start point again.
    fn polyline(&self, chain: &Chain) -> Result<Option<WirePolyline>, String> {
        let mut points: Vec<[f64; 3]> = Vec::new();
        for (number, backward) in &chain.steps {
            let mut part = sample_edge_polyline(&self.links[*number].edge, CHORD_TOLERANCE)?;
            if *backward {
                part.reverse();
            }
            points.extend(part.into_iter().skip(usize::from(!points.is_empty())));
        }
        Ok((points.len() >= 2).then(|| WirePolyline {
            points: Some(points.into_flattened()),
            closed: chain.closed,
        }))
    }
}
