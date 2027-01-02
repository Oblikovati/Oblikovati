// SPDX-License-Identifier: GPL-2.0-only
//! Pick Chain: the curves or the surfaces that follow each other from the picked one (#4405).

use super::{
    BodyKind,
    bodies::body_item,
    cv_net::{CvNet, Place, distance},
    options::ChainLimits,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::BodyInfo;
use oblikovati_workspace::DocumentFiles;

/// Where an object can meet the next one: an end of a curve, or a side of a surface.
#[derive(Clone, Debug, PartialEq)]
struct Joint {
    /// One place for a curve; the two ends and the middle for a side.
    places: Vec<Place>,
    /// The tangent of a curve at its end, or the normal of a surface at each end of its side.
    directions: Vec<Place>,
}

impl Joint {
    fn meets(&self, other: &Self, limits: ChainLimits) -> bool {
        if self.places.len() != other.places.len() {
            return false;
        }
        let turned = other.turned();
        [other, &turned].into_iter().any(|other| {
            let mut pairs = self.places.iter().zip(&other.places);
            let is_near = pairs.all(|(a, b)| distance(*a, *b) <= limits.gap);
            is_near
                && limits
                    .angle
                    .is_none_or(|angle| self.is_tangent(other, angle))
        })
    }

    /// The same side from its other end.
    fn turned(&self) -> Self {
        let mut turned = self.clone();
        if turned.places.len() > 1 {
            turned.places.swap(0, 1);
            turned.directions.reverse();
        }
        turned
    }

    /// A direction that is not known is not tangent.
    fn is_tangent(&self, other: &Self, angle: f64) -> bool {
        let same = self.directions.len() == other.directions.len() && !self.directions.is_empty();
        let mut pairs = self.directions.iter().zip(&other.directions);
        same && pairs.all(|(a, b)| angle_between(*a, *b).is_some_and(|read| read <= angle))
    }
}

fn cross(a: Place, b: Place) -> Place {
    std::array::from_fn(|i| {
        let [j, k] = [(i + 1) % 3, (i + 2) % 3];
        a[j] * b[k] - a[k] * b[j]
    })
}

/// The angle between two lines; their directions have no sign.
fn angle_between(a: Place, b: Place) -> Option<f64> {
    let dot: f64 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let across = distance(cross(a, b), [0.0; 3]);
    (dot != 0.0 || across != 0.0).then(|| across.atan2(dot.abs()))
}

fn step(from: Place, to: Place) -> Place {
    std::array::from_fn(|axis| to[axis] - from[axis])
}

/// The two ends of a curve. Its first and its last CV are on the curve.
fn curve_joints(net: &CvNet) -> Vec<Joint> {
    let last = net.size()[0] - 1;
    if last == 0 {
        return Vec::new();
    }
    let end = |at: usize, next: usize| Joint {
        places: vec![net.place([at, 0])],
        directions: vec![step(net.place([at, 0]), net.place([next, 0]))],
    };
    vec![end(0, 1), end(last, last - 1)]
}

/// The normal of the surface at the corner of its net that is at `place`.
fn corner_normal(net: &CvNet, place: Place, gap: f64) -> Option<Place> {
    let [rows, columns] = net.size().map(|count| count - 1);
    let corners = [[0, 0], [0, columns], [rows, 0], [rows, columns]];
    let [row, column] = corners
        .into_iter()
        .find(|corner| distance(net.place(*corner), place) <= gap)?;
    let inner = |at: usize| if at == 0 { 1 } else { at - 1 };
    let at = net.place([row, column]);
    let along = step(at, net.place([inner(row), column]));
    Some(cross(along, step(at, net.place([row, inner(column)]))))
}

/// A side of a surface from its lines. The middle divides two sides with the same ends.
fn side_joint(nets: &[&CvNet], lines: &[[Place; 2]], gap: f64) -> Option<Joint> {
    let ends = [lines.first()?[0], lines.last()?[1]];
    let middle = lines[lines.len() / 2];
    let middle = if lines.len() % 2 == 0 {
        middle[0]
    } else {
        std::array::from_fn(|axis| (middle[0][axis] + middle[1][axis]) / 2.0)
    };
    let normal = |place: Place| nets.iter().find_map(|net| corner_normal(net, place, gap));
    Some(Joint {
        places: vec![ends[0], ends[1], middle],
        directions: ends.into_iter().filter_map(normal).collect(),
    })
}

/// The places in `objects` of the chain from `start`, in the order in which the chain finds them.
fn chain_from(objects: &[Vec<Joint>], start: usize, limits: ChainLimits) -> Vec<usize> {
    let meets = |a: usize, b: usize| {
        let mut joints = objects[a].iter();
        joints.any(|joint| objects[b].iter().any(|other| joint.meets(other, limits)))
    };
    let mut found = vec![start];
    let mut read = 0;
    while let Some(from) = found.get(read).copied() {
        let next = (0..objects.len()).filter(|it| !found.contains(it) && meets(from, *it));
        found.extend(next.collect::<Vec<_>>());
        read += 1;
    }
    found
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The chain from the clicked object. The object stays the start when an option changes.
    pub(super) fn chain_at(&mut self, at: [i32; 2]) -> Result<Vec<String>, String> {
        let hit = self.body_at(BodyKind::Chain, at)?;
        let Some(start) = hit.into_iter().next() else {
            return Ok(Vec::new());
        };
        self.frame.pick_tools.chain_start = Some(start.clone());
        self.chain_of(&start)
    }

    /// Find the chain again with the changed options of the panel.
    pub(super) fn refresh_chain(&mut self) -> Result<(), String> {
        let Some(start) = self.frame.pick_tools.chain_start.clone() else {
            return Ok(());
        };
        let items = self.chain_of(&start)?;
        self.show_picked(items);
        Ok(())
    }

    fn chain_of(&mut self, start: &str) -> Result<Vec<String>, String> {
        let limits = self.frame.pick_tools.options.chain_limits();
        let bodies = self.bodies_of(BodyKind::Chain)?;
        let Some(first) = bodies.iter().position(|body| body_item(body) == start) else {
            return Ok(Vec::new());
        };
        let mut objects = Vec::new();
        for body in &bodies {
            objects.push(self.joints_of(body, limits.gap)?);
        }
        let chain = chain_from(&objects, first, limits).into_iter();
        Ok(chain.map(|index| body_item(&bodies[index])).collect())
    }

    fn joints_of(&mut self, body: &BodyInfo, gap: f64) -> Result<Vec<Joint>, String> {
        let nets = self.cv_nets()?;
        let own = nets
            .iter()
            .filter(|net| net.body() == body.key && !net.is_edit_points());
        let own: Vec<&CvNet> = own.collect();
        if body.face_keys.is_none() {
            return Ok(own.into_iter().flat_map(curve_joints).collect());
        }
        let mut joints = Vec::new();
        for key in body.edge_keys.iter().flatten() {
            let lines = self.outline_of(&format!("edge:{key}"))?;
            joints.extend(side_joint(&own, &lines, gap));
        }
        Ok(joints)
    }
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
