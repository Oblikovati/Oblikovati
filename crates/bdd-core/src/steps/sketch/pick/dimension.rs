// SPDX-License-Identifier: GPL-2.0-only
//! The places of the text and of the lines of a dimension of the active sketch (#4401, #4430).

use crate::a11y::A11yNode;
use crate::steps::camera_view::Pixel;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::pick::shapes::{BESIDE_LEADER, ScreenSketch, Segment, gap, part_of};
use crate::steps::sketch::pick::view::SketchView;
use crate::steps::sketch::shared::active_sketch_index;
use crate::world::BddWorld;
use oblikovati_api::wire::{DimensionInfo, SketchArgs};

/// Space between the text of a dimension and the pick on its line, in pixels.
pub const BESIDE_TEXT: f64 = 14.0;

/// More distances from the text along the line, for a line that a menu covers in part.
const FARTHER: [f64; 7] = [-BESIDE_TEXT, 36.0, -36.0, 58.0, -58.0, 240.0, -240.0];

/// The text of a linear dimension on the screen, with the direction of its line.
#[derive(Clone, Copy, Debug)]
pub struct LinearText {
    /// The left, the top, the width, and the height.
    pub bounds: [f64; 4],
    pub is_level: bool,
}

impl LinearText {
    /// The place on the line that is `beside` pixels from the end of the text; a negative number is
    /// before the text. The window puts the text above a level line, and at the right of an upright
    /// one.
    ///
    /// # Example
    /// `text.on_line(14.0)` is at the right of the text of a level dimension, on its line.
    pub fn on_line(&self, beside: f64) -> Pixel {
        let [x, y, width, height] = self.bounds;
        let along = |start: f64, size: f64| match beside < 0.0 {
            true => start + beside,
            false => start + size + beside,
        };
        match self.is_level {
            true => [along(x, width), y + height + BESIDE_LEADER],
            false => [x - BESIDE_LEADER, along(y, height)],
        }
    }

    /// The place `at` on the dimension line is between the ends of the measured line.
    fn is_between(&self, [from, to]: Segment, at: Pixel) -> bool {
        let along = usize::from(!self.is_level);
        let (low, high) = (from[along].min(to[along]), from[along].max(to[along]));
        (low..=high).contains(&at[along])
    }

    /// The middle of the left line between the measured line and the line of a level dimension, or
    /// of the upper one of an upright dimension.
    ///
    /// # Example
    /// `text.left_extension([[0.0, 90.0], [80.0, 90.0]])`
    pub fn left_extension(&self, [from, to]: Segment) -> Pixel {
        let [x, y] = self.on_line(BESIDE_TEXT);
        let along = usize::from(!self.is_level);
        let end = if from[along] <= to[along] { from } else { to };
        match self.is_level {
            true => [end[0], (end[1] + y) * 0.5],
            false => [(end[0] + x) * 0.5, end[1]],
        }
    }
}

/// The place of `target`, a part of the first dimension of the sketch.
///
/// # Example
/// `on_dimension(world, (&shapes, &view), Target::DimensionText)?`
pub fn on_dimension(
    world: &BddWorld,
    (shapes, view): (&ScreenSketch, &SketchView),
    target: Target,
) -> Result<Pixel, String> {
    let bounds = dimension_bounds(world)?;
    let [x, y, width, height] = bounds;
    match target {
        Target::DimensionLine => {
            linear_text(world, (shapes, view)).map(|text| text.on_line(BESIDE_TEXT))
        }
        Target::DimensionExtension => {
            let measured = measured_line(shapes, bounds)?;
            linear_text(world, (shapes, view)).map(|text| text.left_extension(measured))
        }
        Target::RadiusLeaderEnd => leader(shapes, bounds).map(|[_, end]| end),
        Target::RadiusLeader => leader(shapes, bounds).map(|line| part_of(line, 0.5)),
        _ => Ok([x + width * 0.5, y + height * 0.5]),
    }
}

/// More places on the line of the dimension or on its leader.
///
/// # Example
/// `more_places(world, (&shapes, &view), Target::RadiusLeader)`
pub fn more_places(
    world: &BddWorld,
    (shapes, view): (&ScreenSketch, &SketchView),
    target: Target,
) -> Vec<Pixel> {
    let found = match target {
        Target::DimensionLine => return farther_on_line(world, (shapes, view)).unwrap_or_default(),
        Target::RadiusLeader => dimension_bounds(world)
            .and_then(|bounds| leader(shapes, bounds))
            .map(|line| [0.3, 0.7, 0.2, 0.8, 0.9, 0.1, 0.95].map(|part| part_of(line, part))),
        _ => return Vec::new(),
    };
    found.map(Vec::from).unwrap_or_default()
}

/// The places of [`FARTHER`] that are between the two ends of the dimension line.
fn farther_on_line(
    world: &BddWorld,
    (shapes, view): (&ScreenSketch, &SketchView),
) -> Result<Vec<Pixel>, String> {
    let text = linear_text(world, (shapes, view))?;
    let measured = measured_line(shapes, text.bounds)?;
    let places = FARTHER.map(|beside| text.on_line(beside)).into_iter();
    Ok(places.filter(|at| text.is_between(measured, *at)).collect())
}

fn leader(shapes: &ScreenSketch, [x, y, width, height]: [f64; 4]) -> Result<Segment, String> {
    let text = [x + width * 0.5, y + height * 0.5];
    let start = shapes.leader_start(text, [width, height])?;
    Ok([start, shapes.leader_end(start)?])
}

fn linear_text(
    world: &BddWorld,
    (shapes, view): (&ScreenSketch, &SketchView),
) -> Result<LinearText, String> {
    let bounds = dimension_bounds(world)?;
    let axis = match first_dimension(world)?.orientation.as_str() {
        "horizontal" => Some([1.0, 0.0]),
        "vertical" => Some([0.0, 1.0]),
        _ => None,
    };
    let along = |axis| Some([view.pixel([0.0; 2])?, view.pixel(axis)?]);
    let direction = match axis {
        Some(axis) => along(axis).ok_or("sketch axis: expected it in the view")?,
        None => measured_line(shapes, bounds)?,
    };
    let [from, to] = direction;
    let is_level = (to[0] - from[0]).abs() >= (to[1] - from[1]).abs();
    Ok(LinearText { bounds, is_level })
}

/// The steps put the text beside the measured line, thus this is the nearest line.
fn measured_line(
    shapes: &ScreenSketch,
    [x, y, width, height]: [f64; 4],
) -> Result<Segment, String> {
    let text = [x + width * 0.5, y + height * 0.5];
    let lines = shapes.lines.iter().copied();
    let nearest = lines.min_by(|a, b| gap(text, *a).total_cmp(&gap(text, *b)));
    nearest.ok_or_else(|| shapes.missing("a line with a dimension"))
}

fn first_dimension(world: &BddWorld) -> Result<DimensionInfo, String> {
    let sketch_index = active_sketch_index(world);
    let client = world.client()?;
    let listed = client.sketch().dimensions(&SketchArgs { sketch_index });
    let listed = listed.map_err(|cause| format!("sketch.dimensions: {cause}"))?;
    let first = listed.dimensions.unwrap_or_default().into_iter().next();
    first.ok_or_else(|| "active sketch: expected a dimension, got none".into())
}

/// The screen bounds of the text of the first dimension of the active sketch.
pub fn dimension_bounds(world: &BddWorld) -> Result<[f64; 4], String> {
    let first = first_dimension(world)?;
    let millimetres = first.value * 10.0;
    let nodes = world.query_widgets()?;
    let bounds = dimension_node(&nodes, millimetres).and_then(|node| node.bounds);
    let missing = || {
        format!(
            "dimension {}: expected the text {millimetres} mm",
            first.name
        )
    };
    bounds.map(|b| b.map(f64::from)).ok_or_else(missing)
}

/// The label of the canvas that shows the length `millimetres`.
pub fn dimension_node(nodes: &[A11yNode], millimetres: f64) -> Option<&A11yNode> {
    nodes.iter().find(|node| {
        let number = node.name.trim_matches(|c: char| !c.is_ascii_digit());
        let shown = number.parse::<f64>().ok();
        let near = shown.is_some_and(|shown| (shown - millimetres).abs() < 0.01);
        near && node.role != "button" && node.center().is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::LinearText;

    const BOUNDS: [f64; 4] = [100.0, 50.0, 40.0, 14.0];

    #[test]
    fn a_level_line_is_below_its_text_and_an_upright_one_is_at_its_left() {
        let level = LinearText {
            bounds: BOUNDS,
            is_level: true,
        };
        assert_eq!(level.on_line(14.0), [154.0, 69.0]);
        assert_eq!(level.on_line(-14.0), [86.0, 69.0]);
        let upright = LinearText {
            is_level: false,
            ..level
        };
        assert_eq!(upright.on_line(14.0), [95.0, 78.0]);
    }

    #[test]
    fn the_left_extension_goes_from_the_measured_line_to_the_dimension_line() {
        let level = LinearText {
            bounds: BOUNDS,
            is_level: true,
        };
        let measured = [[200.0, 109.0], [20.0, 109.0]];
        assert_eq!(level.left_extension(measured), [20.0, 89.0]);
        assert!(level.is_between(measured, level.on_line(14.0)));
        assert!(!level.is_between(measured, level.on_line(240.0)));
        let upright = LinearText {
            is_level: false,
            ..level
        };
        let measured = [[195.0, 10.0], [195.0, 90.0]];
        assert_eq!(upright.left_extension(measured), [145.0, 10.0]);
    }
}
