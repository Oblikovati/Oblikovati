// SPDX-License-Identifier: GPL-2.0-only
//! Find where the picture of the real window changes.
use super::{Window, capture_window};
use serde_json::json;
use std::path::Path;

/// Left, top, right, and bottom in window pixels; right and bottom are the last changed pixels.
pub(super) type Area = [usize; 4];

/// The next pictures of one window, in the folder of the test.
pub(super) struct Pictures<'a> {
    folder: &'a Path,
    pub(super) width: usize,
}

impl<'a> Pictures<'a> {
    pub(super) fn new(window: &mut Window, folder: &'a Path) -> Self {
        let ask = json!({"path": folder.join("size.png")});
        let size = window.call("viewport.captureWindow", ask).unwrap();
        let width = size["width"].as_u64().unwrap() as usize;
        Self { folder, width }
    }

    /// The picture after the window is settled: a layout can need more than one frame.
    pub(super) fn take(&self, window: &mut Window, name: &str) -> Vec<u8> {
        let mut last = capture_window(window, &self.folder.join(name));
        for _ in 0..10 {
            let next = capture_window(window, &self.folder.join(name));
            if next == last {
                return next;
            }
            last = next;
        }
        panic!("the picture {name} changes without a cause");
    }

    /// The smallest rectangle around all pixels that are different.
    pub(super) fn changed(&self, before: &[u8], after: &[u8]) -> Area {
        assert_eq!(before.len(), after.len(), "the window changed its size");
        let pixels = before.chunks(4).zip(after.chunks(4)).enumerate();
        let changed = pixels.filter(|(_, (a, b))| a != b).map(|(at, _)| at);
        let places = changed.map(|at| [at % self.width, at / self.width]);
        let around = places.fold(None, |area: Option<Area>, [x, y]| {
            let [left, top, right, bottom] = area.unwrap_or([x, y, x, y]);
            Some([left.min(x), top.min(y), right.max(x), bottom.max(y)])
        });
        around.expect("a change in the picture")
    }
}
