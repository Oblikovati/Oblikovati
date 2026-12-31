// SPDX-License-Identifier: GPL-2.0-only
//! The top face of the loft through the five sections, in the picture of the window (#4430).

use crate::{
    steps::{
        camera_view::Space, drawing::frame_probe::colors_at,
        sketch3d::equation_curve::body::pixel_of,
    },
    world::BddWorld,
};

const KEY: &str = "colors of the shown loft";
/// Places on the top face, between the sections and away from the curves of the sketches.
const TOP_FACE: [Space; 3] = [[-1.35, -0.7, 2.6], [0.45, -0.7, 2.6], [1.35, -0.7, 2.6]];
/// The light on a face moves a channel less than this; another face or the background, more.
const CHANGE: i32 = 12;

/// Keep the colors of the loft while the part shows it.
pub(super) fn remember(world: &mut BddWorld) {
    let colors = colors(world);
    let text = serde_json::to_string(&colors).expect("colors");
    world.sketch.kv.insert(KEY.into(), text);
}

/// The view shows the loft as it was, or something else at each place of its top face.
pub(super) fn is_shown(world: &mut BddWorld, shown: bool) {
    let kept = world.sketch.kv.get(KEY);
    let kept = kept.expect("colors of the loft: expected a look at the shown loft before");
    let kept: Vec<[u8; 3]> = serde_json::from_str(kept).expect("colors");
    let now = colors(world);
    let as_expected = kept.iter().zip(&now).all(|(a, b)| is_same(*a, *b) == shown);
    assert!(
        as_expected,
        "top face of the loft: expected shown={shown}, had the colors {kept:?}, got {now:?}"
    );
}

fn colors(world: &mut BddWorld) -> Vec<[u8; 3]> {
    let pixels = TOP_FACE.map(|at| pixel_of(world, at));
    let color = |[x, y]: [i16; 2]| colors_at(world, [x, y, 0, 0]).first().copied();
    let colors: Option<Vec<_>> = pixels.into_iter().map(color).collect();
    colors.unwrap_or_else(|| panic!("top face of the loft {pixels:?}: expected it in the window"))
}

fn is_same(left: [u8; 3], right: [u8; 3]) -> bool {
    let near = |(a, b): (u8, u8)| (i32::from(a) - i32::from(b)).abs() <= CHANGE;
    left.into_iter().zip(right).all(near)
}

#[cfg(test)]
mod tests {
    use super::is_same;

    #[test]
    fn a_little_light_keeps_the_color_and_another_face_changes_it() {
        assert!(is_same([190, 192, 200], [185, 190, 204]));
        assert!(!is_same([190, 192, 200], [100, 102, 104]));
    }
}
