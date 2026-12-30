// SPDX-License-Identifier: GPL-2.0-only
//! The place of a click on an entity of a 3D sketch (#4303).

use super::constraint_ops::{current_sketch3d, entities3d};
use crate::world::BddWorld;
use oblikovati_api::wire::Sketch3DEntityInfo;

/// The place of a click on the `nth` entity of `kind`, in centimeters.
///
/// # Example
/// `nth_entity_click_target(world, "line", 0)`
pub(super) fn nth_entity_click_target(world: &BddWorld, kind: &str, nth: usize) -> [f64; 3] {
    let sid = current_sketch3d(world);
    let matches: Vec<_> = entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == kind)
        .collect();
    let ent = matches.get(nth).unwrap_or_else(|| {
        panic!(
            "expected a {kind:?} entity at index {nth} in 3D sketch {sid}, found {} of that kind",
            matches.len()
        )
    });
    entity_click_target(ent)
        .unwrap_or_else(|| panic!("3D sketch entity {ent:?}: expected at least one point"))
}

/// Pick point for an entity: a line's midpoint, else its second (mid/through) point, else
/// its only point.
fn entity_click_target(ent: &Sketch3DEntityInfo) -> Option<[f64; 3]> {
    let pts = ent.points.as_deref().unwrap_or(&[]);
    let first = pts.first().and_then(Option::as_deref);
    let second = pts.get(1).and_then(Option::as_deref);
    let third = pts.get(2).and_then(Option::as_deref);
    let fourth = pts.get(3).and_then(Option::as_deref);
    match (first, second) {
        (Some(center), Some(start)) if ent.kind == "arc" => middle_of_arc(center, start, third?),
        (Some(a0), Some(a1)) if ent.kind == "helical" => {
            let s = third?;
            Some(std::array::from_fn(|i| {
                0.5 * (a0[i] + a1[i]) - (s[i] - a0[i])
            }))
        }
        (Some(a), Some(b))
            if ent.kind == "line" || (ent.kind == "includedCurve" && third.is_none()) =>
        {
            Some(std::array::from_fn(|i| (a[i] + b[i]) * 0.5))
        }
        (Some(p0), Some(p1)) if ent.kind == "controlPointSpline" => match (third, fourth) {
            (Some(p2), Some(p3)) => Some(std::array::from_fn(|i| {
                (p0[i] + 3.0 * p1[i] + 3.0 * p2[i] + p3[i]) * 0.125
            })),
            _ => Some([p1[0], p1[1], p1[2]]),
        },
        (_, Some(mid)) => Some([mid[0], mid[1], mid[2]]),
        (Some(p), None) => Some([p[0], p[1], p[2]]),
        _ => None,
    }
}

/// The place on the arc that is as far from its start as from its end.
fn middle_of_arc(center: &[f64], start: &[f64], end: &[f64]) -> Option<[f64; 3]> {
    let side = |axis: usize| (start[axis] + end[axis]) * 0.5 - center[axis];
    let radius = (0..3)
        .map(|axis| (start[axis] - center[axis]).powi(2))
        .sum::<f64>()
        .sqrt();
    let side_len = side(0).hypot(side(1)).hypot(side(2));
    if side_len > 1e-9 {
        let ratio = radius / side_len;
        let place = std::array::from_fn(|axis| center[axis] + ratio * side(axis));
        return ratio.is_finite().then_some(place);
    }
    // 180-degree semicircle in the XY plane: rotate (start - center) by +90 deg CCW around +Z.
    let dx = start[0] - center[0];
    let dy = start[1] - center[1];
    (dx.hypot(dy) > 1e-9).then_some([center[0] - dy, center[1] + dx, center[2]])
}

#[cfg(test)]
mod tests {
    use super::{Sketch3DEntityInfo, entity_click_target};

    fn entity(kind: &str, pts: Vec<Vec<f64>>) -> Sketch3DEntityInfo {
        Sketch3DEntityInfo {
            kind: kind.into(),
            points: Some(pts.into_iter().map(Some).collect()),
            ..Default::default()
        }
    }

    #[test]
    fn entity_click_target_uses_line_midpoint_arc_midpoint_or_single_point() {
        let line = entity("line", vec![vec![0.0, 0.0, 0.0], vec![2.0, 4.0, 6.0]]);
        assert_eq!(entity_click_target(&line), Some([1.0, 2.0, 3.0]));
        let arc = entity(
            "arc",
            // The interface gives the center, the start and the end.
            vec![vec![0.0; 3], vec![5.0, 0.0, 0.0], vec![3.0, 4.0, 0.0]],
        );
        let [x, y, _] = entity_click_target(&arc).expect("arc place");
        assert!((x - 2.0 * 5_f64.sqrt()).abs() < 1e-9 && (y - 5_f64.sqrt()).abs() < 1e-9);
        let semicircle = entity(
            "arc",
            vec![
                vec![2.0, 0.0, 0.0],
                vec![1.0, 0.0, 0.0],
                vec![3.0, 0.0, 0.0],
            ],
        );
        let [sx, sy, sz] = entity_click_target(&semicircle).expect("semicircle place");
        assert!((sx - 2.0).abs() < 1e-9 && (sy + 1.0).abs() < 1e-9 && sz.abs() < 1e-9);
        let point = entity("point", vec![vec![5.0, 6.0, 7.0]]);
        assert_eq!(entity_click_target(&point), Some([5.0, 6.0, 7.0]));
        assert_eq!(entity_click_target(&entity("point", vec![])), None);
    }
}
