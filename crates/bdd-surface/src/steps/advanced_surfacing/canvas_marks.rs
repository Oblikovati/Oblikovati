// SPDX-License-Identifier: GPL-2.0-only
//! Canvases with one colour, which the steps then find again in the view (#4405).

use super::{
    audit::drawn_panels::{area_at, look_down_at},
    eval::blackbox::ensure_part_doc,
    geometry_probe::Point3,
    tool_windows::fill_tool,
};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// Largest difference in a colour channel between the file and the view.
const TOLERANCE: u8 = 30;

/// A picture file of one colour. A picture of 96 points is 1 inch wide.
pub(crate) struct CanvasFile {
    pub(crate) name: &'static str,
    pub(crate) side: usize,
    pub(crate) ink: [u8; 3],
}

/// Write the picture into the folder of the scenario, and return its path.
///
/// # Example
/// `let path = write_picture(world, &file);`
pub(crate) fn write_picture(world: &mut BddWorld, picture: &CanvasFile) -> String {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(format!("{}.png", picture.name));
    let file = std::fs::File::create(&path).unwrap_or_else(|e| panic!("create {path:?}: {e}"));
    let side = picture.side;
    let mut encoder = png::Encoder::new(file, side as u32, side as u32);
    encoder.set_color(png::ColorType::Rgb);
    let mut lines = encoder.write_header().expect("header of the picture");
    lines
        .write_image_data(&picture.ink.repeat(side * side))
        .unwrap_or_else(|e| panic!("write {path:?}: {e}"));
    drop(lines);
    path.to_string_lossy().into_owned()
}

/// Write the picture, and import it with the panel of Import Canvas.
///
/// # Example
/// `import_canvas(world, &file);`
pub(crate) fn import_canvas(world: &mut BddWorld, picture: &CanvasFile) {
    ensure_part_doc(world);
    let path = write_picture(world, picture);
    fill_tool(world, "Import Canvas", &[("File", &path)]);
}

fn is_ink(seen: [u8; 3], ink: [u8; 3]) -> bool {
    let mut channels = seen.iter().zip(ink);
    channels.all(|(a, b)| a.abs_diff(b) <= TOLERANCE)
}

/// The view from the top shows the colour of the picture at `at` when `shown`, and not when not.
///
/// # Example
/// `assert_canvas_at(world, &file, [1.0, 1.0, 0.0], true);`
pub(crate) fn assert_canvas_at(
    world: &mut BddWorld,
    picture: &CanvasFile,
    at: Point3,
    shown: bool,
) {
    look_down_at(world, at);
    let place = [area_at(world, at)];
    let mut seen = [0; 3];
    // The picture follows a change of the model with a delay.
    let agrees = wait_for(Duration::from_secs(5), || {
        seen = pictures_at(world, &place, 1)[0][0];
        (is_ink(seen, picture.ink) == shown).then_some(())
    });
    let CanvasFile { name, ink, .. } = picture;
    assert!(
        agrees.is_some(),
        "canvas {name:?} at {at:?} cm: expected shown = {shown} with {ink:?}, got {seen:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::is_ink;

    #[test]
    fn a_small_change_keeps_the_ink_and_another_colour_does_not() {
        assert!(is_ink([200, 40, 30], [220, 40, 30]));
        assert!(!is_ink([200, 40, 90], [220, 40, 30]));
    }
}
