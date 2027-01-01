// SPDX-License-Identifier: GPL-2.0-only
//! The handle of a captured tool that the user can move in the view (#4405).

use super::audit::drawn_panels::pixel_of;
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// The sentence of the capture about the handle.
pub(super) const ORIGIN_HANDLE: &str = "A view-point manipulator appears at the origin";
/// Half of the size in pixels of the area around the origin.
const REACH: i16 = 20;
/// The cross and the square of the handle have more pixels than this.
const LEAST_PIXELS: usize = 40;

/// The handle is orange, and no axis of the origin has this color.
fn is_handle([red, green, blue]: [u8; 3]) -> bool {
    red > 200 && (100..215).contains(&green) && blue < 120
}

/// What is wrong when the view has no handle at the origin.
///
/// # Example
/// `missing_origin_handle(world).is_none()`
pub(super) fn missing_origin_handle(world: &mut BddWorld) -> Option<String> {
    let [x, y] = pixel_of(world, [0.0; 3]);
    let area = [x - REACH, y - REACH, 2 * REACH, 2 * REACH];
    let mut count = 0;
    let found = wait_for(Duration::from_secs(3), || {
        let picture = pictures_at(world, &[area], 2 * REACH as usize).remove(0);
        count = picture.iter().filter(|color| is_handle(**color)).count();
        (count > LEAST_PIXELS).then_some(())
    });
    let message = || format!("expected a handle at the origin, got {count} pixels of it");
    found.is_none().then(message)
}

#[cfg(test)]
mod tests {
    use super::is_handle;

    #[test]
    fn an_axis_is_not_the_handle() {
        assert!(is_handle([255, 140, 26]));
        for axis in [[230, 50, 50], [50, 200, 50], [60, 90, 240], [230, 230, 230]] {
            assert!(!is_handle(axis), "{axis:?}");
        }
    }
}
