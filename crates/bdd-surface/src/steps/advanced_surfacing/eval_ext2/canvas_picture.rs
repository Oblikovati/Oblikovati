// SPDX-License-Identifier: GPL-2.0-only
//! The pixels of a sketch canvas, read from the file that the Export Canvas tool writes. The view
//! shows a canvas scaled and lit, thus only the file tells the width and the alpha of a stroke.

use crate::{
    steps::advanced_surfacing::tool_windows::{enter, open_tool},
    steps::advanced_surfacing::{eval::blackbox::ensure_part_doc, shared::click_ui_widget},
    world::BddWorld,
};
use std::{ops::Range, path::Path};

/// Width and height in pixels of the canvas of these scenarios.
const SIDE: usize = 256;
const OPAQUE: u8 = 255;

/// One canvas with its RGBA pixels in rows from the top.
pub(crate) struct CanvasPicture {
    width: usize,
    pixels: Vec<[u8; 4]>,
}

impl CanvasPicture {
    fn columns(&self, columns: Range<usize>) -> impl Iterator<Item = &[u8; 4]> {
        let inside = move |at: usize| columns.contains(&(at % self.width));
        let pixels = self.pixels.iter().enumerate();
        pixels
            .filter(move |(at, _)| inside(*at))
            .map(|(_, pixel)| pixel)
    }

    /// Places (column, row) of the pixels that have paint.
    fn painted(&self) -> Vec<[usize; 2]> {
        let pixels = self.pixels.iter().enumerate();
        let painted = pixels.filter(|(_, pixel)| pixel[3] > 0);
        painted
            .map(|(at, _)| [at % self.width, at / self.width])
            .collect()
    }

    /// First column, first row, last column, and last row with paint.
    ///
    /// # Example
    /// `let [left, top, right, bottom] = picture.bounds();`
    pub(crate) fn bounds(&self) -> [usize; 4] {
        let painted = self.painted();
        assert!(
            !painted.is_empty(),
            "expected paint on the canvas, got none"
        );
        let side = |axis: usize| painted.iter().map(move |place| place[axis]);
        let low = [0, 1].map(|axis| side(axis).min().unwrap_or_default());
        let high = [0, 1].map(|axis| side(axis).max().unwrap_or_default());
        [low[0], low[1], high[0], high[1]]
    }

    /// Highest alpha of the paint in `columns`.
    ///
    /// # Example
    /// `assert_eq!(picture.strongest(100..110), 0);`
    pub(crate) fn strongest(&self, columns: Range<usize>) -> u8 {
        let alpha = self.columns(columns).map(|pixel| pixel[3]);
        alpha.max().unwrap_or_default()
    }

    /// Number of opaque pixels, and number of other pixels with paint, in the column `column`.
    ///
    /// # Example
    /// `let [solid, soft] = picture.across(128);`
    pub(crate) fn across(&self, column: usize) -> [usize; 2] {
        let alpha: Vec<u8> = self.columns(column..column + 1).map(|p| p[3]).collect();
        let solid = alpha.iter().filter(|alpha| **alpha == OPAQUE).count();
        let painted = alpha.iter().filter(|alpha| **alpha > 0).count();
        [solid, painted - solid]
    }

    /// Mean colour of the opaque paint.
    ///
    /// # Example
    /// `let [red, green, blue] = picture.ink();`
    pub(crate) fn ink(&self) -> [f64; 3] {
        let solid: Vec<&[u8; 4]> = self.pixels.iter().filter(|p| p[3] == OPAQUE).collect();
        assert!(!solid.is_empty(), "expected opaque paint, got none");
        let mean = |channel: usize| solid.iter().map(|p| f64::from(p[channel])).sum::<f64>();
        [0, 1, 2].map(|channel| mean(channel) / solid.len() as f64)
    }

    /// Centre of the paint in pixels, and the angle in degrees of its long direction, from -90
    /// to 90 and against the clock.
    ///
    /// # Example
    /// `let [x, y, angle] = picture.pose();`
    pub(crate) fn pose(&self) -> [f64; 3] {
        let places: Vec<[f64; 2]> = self.painted().iter().map(|p| p.map(|v| v as f64)).collect();
        let count = places.len() as f64;
        assert!(count > 0.0, "expected paint on the canvas, got none");
        let centre = [0, 1].map(|axis| places.iter().map(|p| p[axis]).sum::<f64>() / count);
        let moment = |a: usize, b: usize| -> f64 {
            let parts = places
                .iter()
                .map(|p| (p[a] - centre[a]) * (p[b] - centre[b]));
            parts.sum()
        };
        // The rows go down, thus the sign of the mixed part changes.
        let angle = 0.5 * (-2.0 * moment(0, 1)).atan2(moment(0, 0) - moment(1, 1));
        [centre[0], centre[1], angle.to_degrees()]
    }
}

/// Import a transparent picture as the active canvas in the plane of the view from the top.
///
/// # Example
/// `make_canvas(world);`
pub(crate) fn make_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join("paint-canvas.png");
    write_png(&path, SIDE, &vec![[0; 4]; SIDE * SIDE]);
    open_tool(world, "Import Canvas");
    enter(world, "File", &path.to_string_lossy());
    click_ui_widget(world, "OK");
}

/// Export the active canvas with its transparency, and read the file.
///
/// # Example
/// `let picture = read_canvas(world);`
pub(crate) fn read_canvas(world: &mut BddWorld) -> CanvasPicture {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join("canvas-export.png");
    // A picture of an earlier step must not count as the result of this one.
    let _ = std::fs::remove_file(&path);
    open_tool(world, "Export Canvas");
    enter(world, "File", &path.to_string_lossy());
    click_ui_widget(world, "OK");
    read_png(&path)
}

/// Write rows of `width` pixels with red, green, blue, and alpha.
///
/// # Example
/// `write_png(&path, 2, &[[255; 4], [0; 4]]);`
pub(crate) fn write_png(path: &Path, width: usize, pixels: &[[u8; 4]]) {
    let file = std::fs::File::create(path).unwrap_or_else(|e| panic!("create {path:?}: {e}"));
    let height = pixels.len() / width;
    let mut picture = png::Encoder::new(file, width as u32, height as u32);
    picture.set_color(png::ColorType::Rgba);
    let mut lines = picture.write_header().expect("header of the picture");
    let written = lines.write_image_data(pixels.as_flattened());
    written.unwrap_or_else(|e| panic!("write {path:?}: {e}"));
}

fn read_png(path: &Path) -> CanvasPicture {
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("open {path:?}: {e}"));
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("header of the picture");
    let mut bytes = vec![0; reader.output_buffer_size().expect("size of the picture")];
    let info = reader
        .next_frame(&mut bytes)
        .expect("pixels of the picture");
    assert_eq!(
        info.color_type,
        png::ColorType::Rgba,
        "{path:?}: expected a picture with an alpha channel"
    );
    let pixels = bytes[..info.buffer_size()].as_chunks::<4>().0.to_vec();
    CanvasPicture {
        width: info.width as usize,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A canvas with the opaque blue rectangle [left, top, right, bottom].
    fn with_bar([left, top, right, bottom]: [usize; 4]) -> CanvasPicture {
        let mut pixels = vec![[0; 4]; 64 * 64];
        for row in top..=bottom {
            for column in left..=right {
                pixels[row * 64 + column] = [0, 0, 255, OPAQUE];
            }
        }
        CanvasPicture { width: 64, pixels }
    }

    #[test]
    fn a_stroke_has_a_width_and_a_colour() {
        let mut picture = with_bar([10, 20, 50, 23]);
        picture.pixels[24 * 64 + 30][3] = 100;
        assert_eq!(picture.bounds(), [10, 20, 50, 24]);
        assert_eq!(picture.across(30), [4, 1]);
        assert_eq!(picture.across(5), [0, 0]);
        assert_eq!(picture.strongest(0..10), 0);
        assert_eq!(picture.ink(), [0.0, 0.0, 255.0]);
    }

    #[test]
    fn the_pose_follows_the_long_direction() {
        let flat = with_bar([10, 30, 50, 32]).pose();
        assert_eq!(flat[..2], [30.0, 31.0]);
        assert!(flat[2].abs() < 1e-9);
        let upright = with_bar([30, 10, 32, 50]).pose();
        assert!((upright[2].abs() - 90.0).abs() < 1e-9);
    }

    #[test]
    fn a_line_to_the_upper_right_has_a_positive_angle() {
        let mut picture = with_bar([0, 63, 0, 63]);
        for step in 0..60 {
            picture.pixels[(63 - step) * 64 + step][3] = OPAQUE;
        }
        assert!((picture.pose()[2] - 45.0).abs() < 1e-6);
    }

    #[test]
    fn a_picture_file_keeps_its_alpha() {
        let folder = tempfile::tempdir().expect("temporary folder");
        let path = folder.path().join("canvas.png");
        write_png(&path, 2, &[[1, 2, 3, 4], [0; 4], [9; 4], [0; 4]]);
        let picture = read_png(&path);
        assert_eq!(picture.width, 2);
        assert_eq!(picture.pixels[0], [1, 2, 3, 4]);
        assert_eq!(picture.strongest(0..2), 9);
    }

    #[test]
    #[should_panic(expected = "expected paint")]
    fn an_empty_canvas_has_no_stroke() {
        with_bar([1, 1, 0, 0]).bounds();
    }
}
