// SPDX-License-Identifier: GPL-2.0-only
//! The closed loops of curve features that Automatic Edge Chain makes from one side of each (#4405).
use super::symmetric_fillet::{curve_edges, free_curves};
use crate::{
    eval::EvaluatedPart,
    surfacing::{NurbsCurve3D, advanced_ops::closed_loops},
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};

type KeyedCurve = (String, NurbsCurve3D);

/// The selected edges, each with the curves that complete its loop. The selection stays as it is
/// when it already makes loops, or when one side does not have only one way to go on. The edges of
/// a surface are not added, because their loop has a surface already.
///
/// # Example
/// ```ignore
/// let edges = with_complete_loops(part, input.edges("edges")?);
/// ```
pub(super) fn with_complete_loops(part: &EvaluatedPart, picked: Vec<String>) -> Vec<String> {
    let known = free_curves(part);
    let curve_of = |key: &String| known.iter().find(|(other, _)| other == key).cloned();
    let Some(sides) = picked.iter().map(curve_of).collect::<Option<Vec<_>>>() else {
        return picked;
    };
    let mut free = curve_edges(part);
    free.retain(|(key, _)| !picked.contains(key));
    completed(sides, free).unwrap_or(picked)
}

/// The keys of all loops, or `None` when a loop does not close.
fn completed(mut sides: Vec<KeyedCurve>, mut free: Vec<KeyedCurve>) -> Option<Vec<String>> {
    let mut keys = Vec::new();
    while !sides.is_empty() {
        let mut path = vec![sides.remove(0)];
        while closed_loops(&curves(&path)).is_none() {
            let end = open_end(&path)?;
            let next = take_only(&mut sides, end).or_else(|| take_only(&mut free, end))?;
            path.push(next);
        }
        keys.extend(path.into_iter().map(|(key, _)| key));
    }
    Some(keys)
}

fn curves(path: &[KeyedCurve]) -> Vec<NurbsCurve3D> {
    path.iter().map(|(_, curve)| curve.clone()).collect()
}

fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (from, to) = curve.domain();
    [curve.eval(from), curve.eval(to)]
}

fn is_near(a: [f64; 3], b: [f64; 3]) -> bool {
    vec3::dist(a, b) <= SPATIAL_CLOSURE_TOL_CM
}

/// The end of the last curve that no other curve of the path touches.
fn open_end(path: &[KeyedCurve]) -> Option<[f64; 3]> {
    let (last, before) = path.split_last()?;
    let [from, to] = ends(&last.1);
    let is_used = |end: [f64; 3]| {
        let mut others = before.iter().flat_map(|(_, curve)| ends(curve));
        others.any(|other| is_near(end, other))
    };
    [to, from].into_iter().find(|end| !is_used(*end))
}

fn take_only(from: &mut Vec<KeyedCurve>, end: [f64; 3]) -> Option<KeyedCurve> {
    let meets = |(_, curve): &KeyedCurve| ends(curve).iter().any(|at| is_near(*at, end));
    let mut found = (0..from.len()).filter(|index| meets(&from[*index]));
    let index = found.next()?;
    found.next().is_none().then(|| from.remove(index))
}

#[cfg(test)]
#[path = "edge_loops_tests.rs"]
mod tests;
