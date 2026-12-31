// SPDX-License-Identifier: GPL-2.0-only
//! The caps and the sides of an arc slot (#4430).

use super::super::shared_asserts::entity_points_cm;
use oblikovati_api::wire::SketchEntityInfo;

/// The two sides turn around one center. A radius does not tell them from the caps: the inner side
/// of a slot whose width is twice its radius is smaller than its caps.
pub(super) fn caps_then_sides(arcs: &[SketchEntityInfo]) -> [SketchEntityInfo; 4] {
    let pairs = (0..arcs.len()).flat_map(|a| (a + 1..arcs.len()).map(move |b| [a, b]));
    let sides = pairs.min_by(|a, b| center_gap(arcs, *a).total_cmp(&center_gap(arcs, *b)));
    let sides = sides.expect("two arcs of a slot");
    let mut parts: Vec<_> = (0..arcs.len()).collect();
    parts.sort_by(|a, b| {
        let key = |at: &usize| (sides.contains(at), arcs[*at].radius);
        let (a, b) = (key(a), key(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let parts: Vec<_> = parts.into_iter().map(|at| arcs[at].clone()).collect();
    parts.try_into().expect("4 arcs of a slot")
}

fn center_gap(arcs: &[SketchEntityInfo], [a, b]: [usize; 2]) -> f64 {
    let [a, b] = [a, b].map(|at| entity_points_cm(&arcs[at])[0]);
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn arc(id: u64, center: [f64; 2], radius: f64) -> SketchEntityInfo {
        let [x, y] = center;
        let points = json!([center, [x + radius, y], [x, y + radius]]);
        let arc = json!({"id": id, "kind": "arc", "points": points, "radius": radius});
        serde_json::from_value(arc).expect("an arc of the sketch")
    }

    /// slot-center-point-arc-11: the inner side has the radius zero.
    #[test]
    fn the_sides_of_a_full_width_slot_have_one_center() {
        let arcs = [
            arc(1, [1.0, 1.0], 2.0),
            arc(2, [2.0, 1.0], 1.0),
            arc(3, [1.0, 1.0], 0.0),
            arc(4, [1.0, 2.0], 1.0),
        ];
        let ids = caps_then_sides(&arcs).map(|part| part.id);
        assert_eq!(ids, [2, 4, 3, 1]);
    }
}
