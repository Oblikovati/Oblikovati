// SPDX-License-Identifier: GPL-2.0-only
//! The command ACAD in the live window (#4430): the file window, Import Destination Options, and the
//! measured result.

use super::{acad_import_shapes as acad, ops};
use crate::{
    steps::{
        drawing::panel_fields,
        expect,
        shell::live_controls::click,
        sketch::{
            curve_format::{PATTERN_TIME, drawn_share},
            measure_tool,
            pick::{self, Target},
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};

const CHOOSER: &str = "Open Drawing";
pub(super) const OPTIONS: &str = "Import Destination Options";
pub(super) const SPECIFY: &str = "Specify Units";
pub(super) const UNITS: &str = "Units";
pub(super) const JOIN: &str = "Constrain End Points";
pub(super) const RELATE: &str = "Apply geometric constraints";
pub(super) const PARAMETRIC: &str = "Import parametric constraints";
/// The center of the circle, as the Measure panel shows it.
pub(super) const CENTER: &str = "(0.000, 30.000, 5.000) mm";
/// The middle of the drawing and the width of the view around it, in centimeters.
const DRAWING_CENTER: [f64; 2] = [1.5, 0.5];
const DRAWING_WIDTH: f64 = 5.0;
/// A click there is away from the middle point and the end point of a side.
const SIDE_PART: f64 = 0.3;
/// Samples on each imported curve.
const SAMPLES: usize = 100;

/// Press ACAD in the ribbon and wait for the file window.
///
/// # Example
/// `drawing_tool::open_chooser(world)`
pub(super) fn open_chooser(world: &mut BddWorld) {
    ops::open_folded_tool(world, "Insert", "ACAD");
    expect::panel_open(world, &[CHOOSER], true);
}

/// Open the drawing of the scenario; the options show.
///
/// # Example
/// `drawing_tool::select_drawing(world)`
pub(super) fn select_drawing(world: &mut BddWorld) {
    open_chooser(world);
    let copied = world.copy_pinned_fixture(acad::ACAD_DXF);
    let path = copied.unwrap_or_else(|cause| panic!("copy {:?}: {cause}", acad::ACAD_DXF));
    panel_fields::enter_text(world, "File name", &path.to_string_lossy());
    click(world, "button", "Open");
    expect::panel_open(world, &[OPTIONS], true);
    expect::panel_open(world, &[CHOOSER], false);
}

/// Choose millimeters for the numbers of the drawing.
///
/// # Example
/// `drawing_tool::specify_millimeters(world)`
pub(super) fn specify_millimeters(world: &mut BddWorld) {
    ops::click_ui(world, SPECIFY);
    expect::radio_chosen(world, SPECIFY);
    expect::field_value(world, UNITS, "mm");
}

/// The three boxes for constraints are clear.
///
/// # Example
/// `drawing_tool::conversion_is_off(world)`
pub(super) fn conversion_is_off(world: &BddWorld) {
    expect::widget_checked(world, &[JOIN, RELATE, PARAMETRIC], false);
}

/// Mark the boxes that join the ends and that relate the curves.
///
/// # Example
/// `drawing_tool::constrain(world)`
pub(super) fn constrain(world: &mut BddWorld) {
    for name in [JOIN, RELATE] {
        ops::click_ui(world, name);
        expect::widget_checked(world, &[name], true);
    }
}

/// Press Finish; the window closes and the rectangle and the circle are in the sketch.
///
/// # Example
/// `drawing_tool::finish(world)`
pub(super) fn finish(world: &mut BddWorld) {
    click(world, "button", "Finish");
    is_ready(world);
    trace::has_new(world, "line", 4);
    trace::has_new(world, "circle", 1);
    acad::assert_shapes_present(world);
}

/// Press Cancel in the open window; the sketch is ready.
///
/// # Example
/// `drawing_tool::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    click(world, "button", "Cancel");
    is_ready(world);
}

/// No window of the command is open, and the sketch is ready.
///
/// # Example
/// `drawing_tool::is_ready(world)`
pub(super) fn is_ready(world: &BddWorld) {
    expect::panel_open(world, &[CHOOSER, OPTIONS], false);
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

/// Import the drawing in millimeters without constraints.
///
/// # Example
/// `drawing_tool::import_plain(world)`
pub(super) fn import_plain(world: &mut BddWorld) {
    select_drawing(world);
    specify_millimeters(world);
    conversion_is_off(world);
    finish(world);
}

/// Show the marks of all constraints with the key F8.
///
/// # Example
/// `drawing_tool::show_marks(world)`
pub(super) fn show_marks(world: &mut BddWorld) {
    ops::tap_key(world, "F8");
    let shown = wait_for(PATTERN_TIME, || marks_are_shown(world).then_some(()));
    assert!(shown.is_some(), "F8: expected the marks of the constraints");
}

fn marks_are_shown(world: &BddWorld) -> bool {
    let sketch_index = ops::active_sketch_index(world);
    let args = oblikovati_api::wire::ConstraintGlyphsVisibilityArgs { sketch_index };
    let client = world.client().expect("wire client");
    let marks = client.constrain().glyph_visibility(&args);
    marks.expect("constrain.glyphVisibility").shown
}

/// Measure the two sides at a corner of the rectangle.
///
/// # Example
/// `drawing_tool::measure_sides(world)`
pub(super) fn measure_sides(world: &mut BddWorld) {
    // The panel of the command covers the right part of the view.
    pick::look_at_area(world, DRAWING_CENTER, DRAWING_WIDTH);
    let sides = acad::sides(world);
    let part = |[from, to]: [[f64; 2]; 2]| {
        Target::At([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * SIDE_PART))
    };
    measure_tool::select(world, &sides.map(part));
}

/// The panel has the lengths of both sides.
///
/// # Example
/// `drawing_tool::sides_are_measured(world)`
pub(super) fn sides_are_measured(world: &BddWorld) {
    measure_tool::reports(world, &["Length 20.000 mm", "Length 10.000 mm"]);
}

/// Measure the circle: its radius and its diameter.
///
/// # Example
/// `drawing_tool::circle_is_measured(world)`
pub(super) fn circle_is_measured(world: &mut BddWorld) {
    let (center, radius) = acad::circle(world);
    measure_tool::select(world, &[Target::At([center[0] - radius, center[1]])]);
    measure_tool::reports(world, &["Radius 3.000 mm", "Diameter 6.000 mm"]);
}

/// The two sides and the circle are drawn without gaps.
///
/// # Example
/// `drawing_tool::curves_are_continuous(world)`
pub(super) fn curves_are_continuous(world: &mut BddWorld) {
    let (center, radius) = acad::circle(world);
    let mut places: Vec<[f64; 2]> = Vec::new();
    for number in 0..SAMPLES {
        let part = number as f64 / SAMPLES as f64;
        for [from, to] in acad::sides(world) {
            places.push([0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part));
        }
        let (sin, cos) = (part * std::f64::consts::TAU).sin_cos();
        places.push([center[0] + radius * cos, center[1] + radius * sin]);
    }
    let pixels = pick::pixels_at(world, &places);
    let mut share = 0.0;
    let drawn = wait_for(PATTERN_TIME, || {
        share = drawn_share(world, &pixels);
        (share > 0.95).then_some(())
    });
    assert!(
        drawn.is_some(),
        "imported curves: expected no gaps, got the drawn part {share}"
    );
}
