// SPDX-License-Identifier: GPL-2.0-only
//! The arrows that show in which direction a component pattern goes (#4433).

use oblikovati_api::types::Matrix;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::PatternLayout;

type Point = [f64; 3];

/// A copy can turn about the origin of its component, thus the arrow starts at the point that
/// moves most.
const PROBES: [Point; 4] = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
/// The length and the half width of the head, as a part of the arrow.
const HEAD: [f64; 2] = [0.2, 0.08];

/// An arrow from the component to its first copy in each direction.
pub(super) fn direction_arrows(
    seed: &Matrix,
    layout: &PatternLayout,
    places: &[Matrix],
) -> Vec<[Point; 2]> {
    let firsts = match layout {
        PatternLayout::Rectangular { counts, .. } => {
            let [columns, rows] = counts.map(|count| usize::try_from(count).unwrap_or(1));
            [
                (columns > 1).then_some(0),
                (rows > 1).then(|| columns.saturating_sub(1)),
            ]
        }
        PatternLayout::Circular { .. } | PatternLayout::Associative { .. } => [Some(0), None],
    };
    let copies = firsts.into_iter().flatten();
    let copies = copies.filter_map(|index| places.get(index));
    copies.flat_map(|copy| arrow(seed, copy)).collect()
}

fn arrow(seed: &Matrix, copy: &Matrix) -> Vec<[Point; 2]> {
    let ends = PROBES.map(|probe| [placed(seed, probe), placed(copy, probe)]);
    let length = |ends: &[Point; 2]| Vec3::norm(Vec3::sub(ends[1], ends[0]));
    let longest = ends
        .into_iter()
        .max_by(|a, b| length(a).total_cmp(&length(b)));
    let Some([from, to]) = longest.filter(|ends| length(ends) > 0.0) else {
        return Vec::new();
    };
    let along = Vec3::sub(to, from);
    let back = Vec3::sub(to, Vec3::scale(along, HEAD[0]));
    let half = Vec3::scale(beside(along), HEAD[1]);
    let sides = [Vec3::add(back, half), Vec3::sub(back, half)];
    vec![[from, to], [to, sides[0]], [to, sides[1]]]
}

/// A vector square to `along` and in the XY plane when there is one, with a similar length.
fn beside(along: Point) -> Point {
    let [x, y, z] = along;
    if x == 0.0 && y == 0.0 {
        return [z, 0.0, 0.0];
    }
    [-y, x, 0.0]
}

fn placed(place: &Matrix, at: Point) -> Point {
    std::array::from_fn(|row| {
        let own = &place.cells[4 * row..4 * row + 4];
        own[0] * at[0] + own[1] * at[1] + own[2] * at[2] + own[3]
    })
}
