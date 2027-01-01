// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the Deviation Table and the Deviation Panel (#4405).

use crate::steps::{
    advanced_surfacing::{
        audit::{
            deviation_places::look_down_from,
            drawn_panels::{click_place, pixel_of},
            notes::{recall, remember},
        },
        domain_checks::create_keypoint_line,
        eval::blackbox::ensure_part_doc,
        geometry_probe::Point3,
        label_drag::locator_colors_in,
        shared::{click_ui_widget, start_named_tool},
        tool_windows::{fill_field, fill_tool, open_tool},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::{eventually, nodes},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const PANEL: &str = "Deviation Panel";
const MOST: &str = "Max Display Threshold";
/// The name that the table shows for the type of the locators.
const TOOL: &str = "Curve Deviation";
/// The largest deviations in mm of the three locators.
const LARGEST_MM: [f64; 3] = [1.0, 2.0, 3.0];
/// Largest difference in mm of a value in the table.
const SAME_MM: f64 = 0.01;
/// The needles of a deviation of 0.2 mm are 10 mm long with this scale.
const NEEDLE_SCALE: &str = "50";
const GREY_NOTE: &str = "grey-needles";

/// Add two lines that start at X = 0 and that are `gap` cm from each other at X = 10 cm. Then
/// measure the distance from the first one to the second one.
fn measure_gap(world: &mut BddWorld, y: f64, gap: f64) {
    for (side, end) in [("Base", y), ("Target", y + gap)] {
        create_keypoint_line(
            world,
            &format!("{side}{y}"),
            [0.0, y, 0.0],
            [10.0, end, 0.0],
        );
    }
    start_named_tool(world, "Curve to Curve");
    // The lines are 20 gaps of the view from each other, thus each click takes one of them.
    look_down_from(world, 60.0 * gap, [9.0, y, 0.0]);
    for place in [[9.0, y, 0.0], [9.0, y + 0.9 * gap, 0.0]] {
        click_place(world, place);
    }
    click_ui_widget(world, "OK");
}

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut BddWorld) {
    ensure_part_doc(world);
    for (row, largest) in LARGEST_MM.into_iter().enumerate() {
        measure_gap(world, 2.0 * row as f64, largest / 10.0);
    }
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut BddWorld) {
    open_tool(world, "Deviation Table");
}

/// The cells of the table after the name of the locator `name`. The browser has the name too, but
/// without the type after it.
fn table_cells(world: &BddWorld, name: &str) -> Result<[String; 6], String> {
    let names: Vec<_> = nodes(world).into_iter().map(|node| node.name).collect();
    let mut rows = names
        .windows(7)
        .filter(|row| row[0] == name && row[1] == TOOL);
    let row = rows.next();
    let row =
        row.ok_or_else(|| format!("expected a row of {name:?} in the table, got {names:?}"))?;
    Ok(std::array::from_fn(|cell| row[cell + 1].clone()))
}

fn has_values(cells: &[String; 6], largest: f64) -> bool {
    let [_, least, most, mean, unit, status] = cells;
    let is = |text: &str, value: f64| {
        let shown = text.parse::<f64>();
        shown.is_ok_and(|shown| (shown - value).abs() <= SAME_MM)
    };
    let is_measured = is(least, 0.0) && is(most, largest) && is(mean, largest / 2.0);
    // Each pair ends farther from each other than the tolerance of 0.01 mm of the position.
    is_measured && unit == "mm" && status == "G0 fail"
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(world: &mut BddWorld) {
    for (index, largest) in LARGEST_MM.into_iter().enumerate() {
        let name = format!("CurveDeviation{}", index + 1);
        eventually("the row of the table", || {
            let cells = table_cells(world, &name)?;
            let message = || format!("{name}: expected 0 to {largest} mm, got {cells:?}");
            has_values(&cells, largest)
                .then_some(())
                .ok_or_else(message)
        });
    }
    assert_title_sorts(world);
    assert_file_has_rows(world);
}

/// The names of the rows from the top, as the pictures of the texts tell.
fn names_from_top(world: &BddWorld) -> Vec<String> {
    let names: Vec<_> = nodes(world).into_iter().map(|node| node.name).collect();
    let rows = names.windows(2).filter(|row| row[1] == TOOL);
    let is_locator = |name: &&String| name.starts_with("CurveDeviation");
    rows.map(|row| &row[0])
        .filter(is_locator)
        .cloned()
        .collect()
}

/// A click on the title "Max" sorts the rows, and the next one turns the sequence.
fn assert_title_sorts(world: &mut BddWorld) {
    let up: Vec<_> = (1..=LARGEST_MM.len())
        .map(|at| format!("CurveDeviation{at}"))
        .collect();
    let down: Vec<_> = up.iter().rev().cloned().collect();
    for (title, wanted) in [("Max", up), ("Max +", down)] {
        click_ui_widget(world, title);
        eventually("the sequence of the rows", || {
            let found = names_from_top(world);
            let message = || format!("after {title:?}: expected {wanted:?}, got {found:?}");
            (found == wanted).then_some(()).ok_or_else(message)
        });
    }
}

/// Save the table, and read its lines again.
fn assert_file_has_rows(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("a folder");
    let path = folder.join("deviations.csv");
    fill_field(world, "CSV File", &path.to_string_lossy());
    click_ui_widget(world, "Save");
    eventually("the lines of the file", || {
        let text = std::fs::read_to_string(&path).map_err(|cause| cause.to_string())?;
        let rows = text.lines().filter(|line| line.contains(TOOL)).count();
        let is_complete = text.starts_with("Name,Type,Min,Max,Mean,Units,Status");
        let message = || format!("expected a title and 3 rows, got {text:?}");
        (is_complete && rows == LARGEST_MM.len())
            .then_some(())
            .ok_or_else(message)
    });
}

/// The area in pixels between the two lines and the ends of their needles, from `low` to `high`.
fn needle_area(world: &BddWorld, [low, high]: [Point3; 2]) -> [i16; 4] {
    let [[left, bottom], [right, top]] = [low, high].map(|at| pixel_of(world, at));
    [left, top, right - left, bottom - top]
}

/// Number of the places with the color of a locator and number of the grey places, among the
/// needles below 0.1 mm and then among the ones above it.
fn needle_colors(world: &mut BddWorld) -> [[usize; 2]; 2] {
    let small = [[2.0, 0.04, 0.0], [4.5, 0.09, 0.0]];
    let large = [[6.0, 0.1, 0.0], [9.0, 0.5, 0.0]];
    [small, large].map(|ends| {
        let area = needle_area(world, ends);
        let colors = pictures_at(world, &[area], 300).remove(0);
        let grey = colors.iter().filter(|color| is_grey(color)).count();
        [locator_colors_in(world, area), grey]
    })
}

/// The grey of the needles, and not the one of the background.
fn is_grey([red, green, blue]: &[u8; 3]) -> bool {
    let is_near = |a: &u8, b: &u8| a.abs_diff(*b) < 8;
    is_near(red, green) && is_near(green, blue) && (120..=160).contains(red)
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut BddWorld) {
    ensure_part_doc(world);
    measure_gap(world, 0.0, 0.02);
    fill_tool(world, PANEL, &[("Scale", NEEDLE_SCALE)]);
    look_down_from(world, 12.0, [5.0, 0.0, 0.0]);
    let grey = eventually("the needles of the comb", || {
        let [[small, _], [large, grey]] = needle_colors(world);
        let message = || format!("expected needles in both parts, got {small} and {large} places");
        (small > 0 && large > 0).then_some(grey).ok_or_else(message)
    });
    remember(world, GREY_NOTE, &[grey as f64]);
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut BddWorld, threshold: f64) {
    open_tool(world, PANEL);
    fill_field(world, MOST, &threshold.to_string());
    click_ui_widget(world, "Apply");
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(world: &mut BddWorld, threshold: f64) {
    expect::field_value(world, MOST, &format!("{threshold} mm"));
    // The open panel is in front of the needles. It has no change that is not applied.
    click_ui_widget(world, "OK");
    expect::panel_open(world, &[PANEL], false);
    let before = recall(world, GREY_NOTE)[0] as usize;
    eventually("the colors of the needles", || {
        let [[small, _], [large, grey]] = needle_colors(world);
        let is_correct = small > 0 && large == 0 && grey > before;
        let found = format!(
            "{small} yellow places below {threshold} mm; above it {large} yellow and {grey} grey places, and {before} grey ones before"
        );
        is_correct.then_some(()).ok_or(found)
    });
}
