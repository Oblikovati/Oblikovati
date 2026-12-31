// SPDX-License-Identifier: GPL-2.0-only
//! The Region Properties command in the live window (#4430). The pointer gives the regions, and
//! each result is a text of the panel.

use super::ops;
use crate::{
    steps::{
        drawing::panel_fields,
        expect,
        part::panel_scroll,
        sketch::{
            dimensions_group::round_tool,
            pick::{self, Target},
            shared::{open_folded_tool, open_ribbon_tool},
            shared_asserts::{active_sketch_entities, distance, entity_points_cm},
            view_colors,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_bdd_core::steps::sketch::right_click_free_place;
use std::time::Duration;

pub(super) const TITLE: &str = "Region Properties";
/// The view, in centimeters, that shows the two ends of the gap as two points.
const GAP_VIEW: f64 = 0.1;
/// Ends that are farther apart than this are different corners.
const WIDEST_GAP_CM: f64 = 0.05;
/// Joined ends are nearer than the solver tolerance.
const JOINED_CM: f64 = 1.0e-6;
/// The panel moves in this time after a turn of the wheel.
const WHEEL_TIME: Duration = Duration::from_millis(150);
const SOLVE_TIME: Duration = Duration::from_secs(3);
/// The place in the middle of the last region that the user clicked, for the check of its shade.
const CLICKED: &str = "region_clicked";

/// A region of a fixture: a place in it, and a place of the background beside it, in centimeters.
#[derive(Clone, Copy)]
pub(in crate::steps::sketch) struct Region {
    inside: [f64; 2],
    beside: [f64; 2],
}

/// The rectangle of `single-rectangle.opd`, and the upper one of `two-rectangles.opd`.
pub(super) const RECTANGLE: Region = Region {
    inside: [2.0, 2.0],
    beside: [4.2, 2.0],
};
pub(super) const LOWER_RECTANGLE: Region = Region {
    inside: [2.0, -1.4],
    beside: [4.2, -1.4],
};
pub(in crate::steps::sketch) const GAP_RECTANGLE: Region = Region {
    inside: [-13.0, 26.0],
    beside: [-8.8, 26.0],
};
pub(super) const CIRCLE: Region = Region {
    inside: [-12.2, 4.0],
    beside: [-10.2, 4.0],
};

/// Start the command from its button in the ribbon.
///
/// # Example
/// `region_tool::open(world)`
pub(in crate::steps::sketch) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    open_folded_tool(world, "Format", TITLE);
    expect::panel_open(world, &[TITLE], true);
}

/// Start the command from the menu of a free place in the sketch.
///
/// # Example
/// `region_tool::open_from_menu(world)`
pub(super) fn open_from_menu(world: &mut BddWorld) {
    right_click_free_place(world);
    expect::menu_open(world, true);
    ops::click_ui(world, TITLE);
    expect::panel_open(world, &[TITLE], true);
}

/// Click in the middle of a region.
///
/// # Example
/// `region_tool::click(world, region_tool::CIRCLE)`
pub(in crate::steps::sketch) fn click(world: &mut BddWorld, region: Region) {
    let places = serde_json::to_string(&[region.inside, region.beside]).expect("places as text");
    world.sketch.kv.insert(CLICKED.into(), places);
    pick::click(world, Target::At(region.inside));
}

/// The region has a blue shade, or it has the color of the background.
///
/// # Example
/// `region_tool::is_shaded(world, region_tool::CIRCLE, true)`
pub(super) fn is_shaded(world: &mut BddWorld, region: Region, shaded: bool) {
    let Region { inside, beside } = region;
    match shaded {
        true => view_colors::is_filled(world, inside, beside),
        false => view_colors::is_not_filled(world, inside, beside),
    }
}

/// The region of the last click has a blue shade, or it has none.
///
/// # Example
/// `region_tool::clicked_is_shaded(world, true)`
pub(super) fn clicked_is_shaded(world: &mut BddWorld, shaded: bool) {
    let places = world.sketch.kv.get(CLICKED);
    let places = places.expect("region: expected an earlier click");
    let [inside, beside] = serde_json::from_str(places).expect("two places");
    is_shaded(world, Region { inside, beside }, shaded);
}

/// The list of the panel has `count` loops, and Calculate is enabled when it has one at minimum.
///
/// # Example
/// `region_tool::lists(world, 2)`
pub(in crate::steps::sketch) fn lists(world: &mut BddWorld, count: usize) {
    for number in 1..=count {
        expect::text_shown(world, &[&format!("Sketch Loop{number}")]);
    }
    expect::text_absent(world, &[&format!("Sketch Loop{}", count + 1)]);
    expect::widget_enabled(world, &["Calculate"], count > 0);
}

/// Join the two ends of lines that are near each other, with Coincident and the pointer.
///
/// # Example
/// `region_tool::close_gap(world)`
pub(in crate::steps::sketch) fn close_gap(world: &mut BddWorld) {
    let ends = gap_ends(world).expect("sketch: expected two ends of lines with a gap");
    open_ribbon_tool(world, "Constrain", "Coincident");
    pick::look_at_area(world, ends[0], GAP_VIEW);
    for end in ends {
        pick::click(world, Target::At(end));
    }
    let closed = wait_for(SOLVE_TIME, || gap_ends(world).is_none().then_some(()));
    assert!(
        closed.is_some(),
        "gap: expected none, got {:?} cm",
        gap_ends(world)
    );
    round_tool::leave(world);
}

fn gap_ends(world: &BddWorld) -> Option<[[f64; 2]; 2]> {
    let rows = active_sketch_entities(world);
    let lines = rows.iter().filter(|row| row.kind == "line");
    let ends: Vec<[f64; 2]> = lines.flat_map(entity_points_cm).collect();
    let is_gap = |a, b| (JOINED_CM..WIDEST_GAP_CM).contains(&distance(a, b));
    ends.iter().enumerate().find_map(|(index, a)| {
        let mut others = ends[index + 1..].iter();
        others.find(|b| is_gap(*a, **b)).map(|b| [*a, *b])
    })
}

/// Select the second unit of the report.
///
/// # Example
/// `region_tool::choose_unit(world, "Inch")`
pub(super) fn choose_unit(world: &mut BddWorld, unit: &str) {
    panel_scroll::reveal(world, "Dual Units");
    panel_fields::choose_option(world, "Dual Units", unit);
}

/// Press Calculate; the report comes below it.
///
/// # Example
/// `region_tool::calculate(world)`
pub(in crate::steps::sketch) fn calculate(world: &mut BddWorld) {
    panel_scroll::reveal(world, "Calculate");
    ops::click_ui(world, "Calculate");
}

/// Turn the wheel in the panel until the report shows `line`.
///
/// # Example
/// `region_tool::scroll_to(world, "area 0.565 in^2")`
pub(in crate::steps::sketch) fn scroll_to(world: &mut BddWorld, line: &str) {
    const LONGEST_REPORT: usize = 12;
    for _ in 0..LONGEST_REPORT {
        let content = panel_scroll::panel_content(world);
        let (area, controls) = content.expect("an open panel");
        if controls.iter().any(|(name, _)| name.contains(line)) {
            return;
        }
        let [left, top, width, height] = area;
        let turned = world.scroll_at(left + width / 2, top + height / 2, -1);
        turned.expect("turn the wheel");
        std::thread::sleep(WHEEL_TIME);
    }
    panic!("report: expected {line:?} after the scroll");
}

/// The panel is closed, and the status line shows that no command is active.
///
/// # Example
/// `region_tool::is_closed(world)`
pub(super) fn is_closed(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    expect::status(world, &["Ready"]);
    if world.sketch.kv.contains_key(CLICKED) {
        clicked_is_shaded(world, false);
    }
}
