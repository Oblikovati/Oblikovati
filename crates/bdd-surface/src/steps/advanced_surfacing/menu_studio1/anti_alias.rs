// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Shaded Anti-Alias and Wireframe Anti-Alias (#4405).

use super::display_a::add_diamond;
use crate::steps::{
    advanced_surfacing::{
        audit::{
            drawn_panels::{click_place, look_down_at, pixel_of},
            notes::{recall, remember},
        },
        domain_checks::create_keypoint_line,
        drawn_marks::line_width,
        edit_panel::set_open_choice,
        eval::blackbox::ensure_part_doc,
        geometry_probe::Point3,
        shared::click_ui_widget,
        tool_windows::{fill_tool, open_tool, set_checked},
    },
    drawing::frame_probe::pictures_at,
    expect,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const SHADED: &str = "Shaded Anti-Alias";
const WIREFRAME: &str = "Wireframe Anti-Alias";
const SAMPLES: &str = "Hardware Anti-Alias";
const DOUBLE_WIDTH: &str = "Double Line Width";
/// The middle in cm of a side of the diamond.
const ON_SIDE: Point3 = [2.5, 2.5, 0.0];
/// Side in pixels of the picture around a slanted edge or line.
const PICTURE_PX: i16 = 24;
/// Smallest difference in one colour channel that a user can see.
const VISIBLE: f64 = 12.0;
/// A slanted edge through the picture has a step in each row.
const FEWEST_BLENDS: usize = 12;

/// Colours around `at`, as the camera looks now.
fn colours_around(world: &mut BddWorld, at: Point3) -> Vec<f64> {
    world.settle_input();
    let [left, top] = pixel_of(world, at).map(|value| value - PICTURE_PX / 2);
    let area = [left, top, PICTURE_PX, PICTURE_PX];
    let colours = pictures_at(world, &[area], PICTURE_PX as usize).concat();
    colours.concat().into_iter().map(f64::from).collect()
}

/// Pixels of `after` with a colour that no pixel of `before` has, and that is a mix of its colours.
fn blended_pixels(before: &[f64], after: &[f64]) -> usize {
    let is_near = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < VISIBLE);
    let limits = [0, 1, 2].map(|channel| {
        let values = before.iter().skip(channel).step_by(3).copied();
        values.fold([255.0_f64, 0.0], |[low, high], it| {
            [low.min(it), high.max(it)]
        })
    });
    let is_mix = |colour: &[f64]| {
        let mut channels = colour.iter().zip(limits);
        channels.all(|(value, [low, high])| (low..=high).contains(value))
    };
    let is_new = |colour: &&[f64]| !before.chunks(3).any(|old| is_near(old, colour));
    after
        .chunks(3)
        .filter(is_new)
        .filter(|it| is_mix(it))
        .count()
}

fn keep_picture(world: &mut BddWorld, at: Point3) {
    look_down_at(world, at);
    let picture = colours_around(world, at);
    remember(world, "anti-alias-before", &picture);
    remember(world, "anti-alias-place", &at);
}

fn assert_smoothed(world: &mut BddWorld) {
    let at = recall(world, "anti-alias-place");
    let after = colours_around(world, [at[0], at[1], at[2]]);
    let blended = blended_pixels(&recall(world, "anti-alias-before"), &after);
    assert!(
        blended >= FEWEST_BLENDS,
        "the edge at {at:?} cm has {blended} blended pixels, expected {FEWEST_BLENDS} or more"
    );
}

fn turn_on(world: &mut BddWorld, tool: &str) {
    open_tool(world, tool);
    set_checked(world, "Anti-Alias", true);
    click_ui_widget(world, "OK");
}

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut BddWorld) {
    add_diamond(world);
    keep_picture(world, ON_SIDE);
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut BddWorld) {
    turn_on(world, SHADED);
}

#[then("shaded edges are smoothed")]
#[then("lines are drawn smoothed")]
fn then_edges_or_lines_smoothed(world: &mut BddWorld) {
    assert_smoothed(world);
}

/// The window tells the limit of the graphics card that draws the picture.
#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut BddWorld, max_samples: u32) {
    given_shaded_model_jagged(world);
    open_tool(world, SHADED);
    expect::text_shown(world, &[&format!("at most {max_samples} samples")]);
    click_ui_widget(world, "Cancel");
}

fn choose_samples(world: &mut BddWorld, samples: u32) {
    open_tool(world, SHADED);
    set_checked(world, "Anti-Alias", true);
    set_open_choice(world, SAMPLES, &format!("{samples}x"));
    click_ui_widget(world, "OK");
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut BddWorld, requested: u32) {
    choose_samples(world, requested);
    remember(world, "samples-wanted", &[f64::from(requested)]);
}

/// The second request for too many samples gives no warning.
#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut BddWorld, expected: u32) {
    let wanted = recall(world, "samples-wanted")[0] as u32;
    let warning = format!("the view uses {expected} and not {wanted}");
    expect::status(world, &[&warning]);
    assert_smoothed(world);
    choose_samples(world, wanted);
    expect::status(world, &[&format!("{SHADED}: {expected} samples")]);
    open_tool(world, SHADED);
    expect::field_value(world, SAMPLES, &format!("{expected}x"));
}

/// The line goes across the rows and the columns of pixels.
#[given("aliased wireframe lines")]
fn given_aliased_wireframe_lines(world: &mut BddWorld) {
    create_keypoint_line(world, "SlantedLine", [-5.0, -4.0, 0.0], [5.0, 4.0, 0.0]);
    keep_picture(world, [0.0; 3]);
}

#[when("I toggle wireframe anti-alias on")]
fn when_toggle_wireframe_aa_on(world: &mut BddWorld) {
    turn_on(world, WIREFRAME);
}

fn set_double_width(world: &mut BddWorld, width: u32) {
    fill_tool(world, WIREFRAME, &[(DOUBLE_WIDTH, &width.to_string())]);
}

#[given(regex = r"^Double Line Width (\d+)$")]
fn given_double_line_width(world: &mut BddWorld, width: u32) {
    ensure_part_doc(world);
    set_double_width(world, width);
}

#[when("I pick a curve")]
fn when_pick_a_curve(world: &mut BddWorld) {
    create_keypoint_line(world, "PickedLine", [-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let usual = line_width(world, [0.0; 3]);
    remember(world, "width-not-picked", &[usual as f64]);
    click_place(world, [0.0; 3]);
}

/// The usual width of a picked curve is also 3 pixels, thus another width shows that the curve
/// takes the value of the option.
#[then(regex = r"^the curve is drawn (\d+) px wide$")]
fn then_curve_drawn_width_px(world: &mut BddWorld, expected: u32) {
    assert_ne!(
        recall(world, "width-not-picked"),
        [f64::from(expected)],
        "width of the line before the pick"
    );
    for width in [expected, expected + 4] {
        set_double_width(world, width);
        let drawn = line_width(world, [0.0; 3]);
        assert_eq!(drawn, width as usize, "width of the picked line in pixels");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_mix_of_the_earlier_colours_is_a_blend() {
        let before = [20.0, 20.0, 20.0, 200.0, 200.0, 200.0];
        assert_eq!(blended_pixels(&before, &before), 0);
        assert_eq!(blended_pixels(&before, &[110.0; 3]), 1);
        assert_eq!(blended_pixels(&before, &[240.0; 3]), 0, "a new color");
        assert_eq!(blended_pixels(&before, &[25.0; 3]), 0, "no visible change");
    }
}
