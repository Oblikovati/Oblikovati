// SPDX-License-Identifier: GPL-2.0-only
//! Split shows where it divides the curve below the pointer, and where the last click divided one
//! (#4430).

use super::DesktopRuntime;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const SPLIT: &str = "Sketch.Split";
const LABEL: &str = "Intersection";
const COLOR: [f32; 4] = [0.96, 0.78, 0.16, 1.0];
/// Half of the width of the cross, in pixels.
const REACH: i32 = 5;

/// The marks of the last frame, in the coordinates of the sketch.
#[derive(Default)]
pub(super) struct SplitMarks {
    /// The pointer that the marks are for.
    pointer: Option<[f64; 2]>,
    places: Vec<[f64; 2]>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Find the places for the pointer at `place`, which is a position with its pick radius.
    pub(super) fn follow_split_marks(&mut self, place: Option<([f64; 2], f64)>) {
        let is_active = self.active_sketch_tool().as_deref() == Some(SPLIT);
        let marks = is_active.then(|| self.split_marks_at(place)).flatten();
        self.frame.split_marks = SplitMarks {
            pointer: place.map(|(at, _)| at),
            places: marks.unwrap_or_default(),
        };
    }

    fn split_marks_at(&self, place: Option<([f64; 2], f64)>) -> Option<Vec<[f64; 2]>> {
        let part = self.workspace.active_document()?.as_part()?.document();
        let sketch = part.sketches().get(self.active_sketch()?).ok()?.geometry();
        let last = &self.frame.split_marks;
        // The result of a click stays until the pointer points at the next curve.
        let is_result = !last.places.is_empty() && sketch.is_divided_at(&last.places);
        if is_result && last.pointer == place.map(|(at, _)| at) {
            return Some(last.places.clone());
        }
        let below = place.map(|(at, radius)| sketch.split_places(at, radius));
        let below = below.filter(|places| !places.is_empty());
        Some(below.unwrap_or_else(|| match is_result {
            true => last.places.clone(),
            false => Vec::new(),
        }))
    }

    pub(super) fn apply_split_marks(&self, commands: &mut GuiCommandState) {
        let Some(plane) = self.known_sketch_plane() else {
            return;
        };
        let model = |[x, y]: [f64; 2]| {
            std::array::from_fn(|i| plane.origin[i] + x * plane.x_axis[i] + y * plane.y_axis[i])
        };
        let places = self.frame.split_marks.places.iter();
        for pixel in places.filter_map(|at| self.view_pixel(model(*at))) {
            commands.gizmo_lines.extend(cross_at(pixel));
        }
    }
}

/// The two lines of a cross. Only the first one has the name.
fn cross_at([x, y]: [i32; 2]) -> [(Vec<[i32; 2]>, [f32; 4], String); 2] {
    let line = |down: i32| vec![[x + REACH, y + down], [x - REACH, y - down]];
    [
        (line(REACH), COLOR, LABEL.to_owned()),
        (line(-REACH), COLOR, String::new()),
    ]
}
