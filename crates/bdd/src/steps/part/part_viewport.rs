// SPDX-License-Identifier: GPL-2.0-only
//! Live Part viewport coordinate input and checked-state AccessKit assertions (#4305).

use crate::world::BddWorld;

/// Screen point at the centre of the Part 3D viewport: the live window minus the left
/// browser/property dock, the ribbon, and the status bar.
fn part_viewport_center(world: &BddWorld) -> [i16; 2] {
    let [x, y, w, h] = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds required for a viewport click")
        .bounds;
    let left = x.saturating_add((w / 4).max(PART_LEFT_DOCK_PX));
    let top = y.saturating_add(PART_RIBBON_PX);
    let right = x.saturating_add(w);
    let bottom = y.saturating_add(h.saturating_sub(PART_STATUS_BAR_PX));
    [
        left.saturating_add(right.saturating_sub(left) / 2),
        top.saturating_add(bottom.saturating_sub(top) / 2),
    ]
}

/// Left dock (browser + 320 px property panel), ribbon, and status-bar extents in screen px.
const PART_LEFT_DOCK_PX: i16 = 360;
const PART_RIBBON_PX: i16 = 180;
const PART_STATUS_BAR_PX: i16 = 36;

/// Click the live Part viewport centre, where the Home view centres the solid.
pub(in crate::steps::part) fn click_part_viewport_center(world: &mut BddWorld) {
    let pt = part_viewport_center(world);
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click Part viewport at {pt:?} failed: {e}"));
}

/// Assert a radio/toggle widget exists and AccessKit reports it checked.
pub(in crate::steps::part) fn assert_widget_checked(world: &BddWorld, label: &str) {
    let node = world
        .find_widget(label)
        .unwrap_or_else(|e| panic!("expected checked widget {label:?}: {e}"));
    assert!(
        node.checked,
        "expected widget {label:?} to be checked, got {node:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::part_viewport_center;
    use crate::{input::OsWindowInfo, world::BddWorld};

    fn world_with_window(bounds: [i16; 4]) -> BddWorld {
        let mut world = BddWorld::new();
        world.shell.os_window = Some(OsWindowInfo {
            window_id: 1,
            title: "Oblikovati".into(),
            bounds,
        });
        world
    }

    #[test]
    fn viewport_center_skips_left_dock_ribbon_and_status_bar() {
        // 1600x1000 window at (100, 50): dock ends at x=500, ribbon at y=230, status bar at y=1014.
        let world = world_with_window([100, 50, 1600, 1000]);
        assert_eq!(part_viewport_center(&world), [1100, 622]);
    }

    #[test]
    fn narrow_window_keeps_the_minimum_dock_width() {
        let world = world_with_window([0, 0, 800, 600]);
        assert_eq!(part_viewport_center(&world), [580, 372]);
    }
}
