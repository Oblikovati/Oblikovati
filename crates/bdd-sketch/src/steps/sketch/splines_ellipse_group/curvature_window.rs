// SPDX-License-Identifier: GPL-2.0-only
//! The curvature comb of an ellipse or a connector on the screen, and the sliders of Curvature Settings (#4430).

use super::super::{
    dimensions_group::annotation,
    format_text_group::bridge_tool,
    pick::{self, Target},
    shared_asserts::distance,
};
use super::{ellipse_draw, ellipse_pick};
use crate::{
    a11y::A11yNode,
    steps::{drawing::frame_probe::green_points, expect},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const TITLE: &str = "Curvature Settings";
const SHOW: &str = "Display Curvature";
const SETUP: &str = "Setup Curvature Display";
const COMB_BEFORE: &str = "ellipse.comb";
/// The comb is more than this number of green points; the marks of the view have fewer.
const VISIBLE_COMB: usize = 60;
/// Two combs with a smaller relative difference look the same.
const SAME_COMB: f64 = 0.05;
/// The picture shows the area around the ellipse up to this part of its major radius.
const COMB_AREA: f64 = 2.6;
/// A green point this near to the vertical axis of the sketch can be a part of the axis.
const AXIS_PIXELS: f64 = 3.0;
/// The view of a connector is this number of times as large as its largest part.
const CONNECTOR_VIEW: f64 = 4.0;
/// The user moves a thumb to this part of its track.
const ADVANCED: f64 = 0.7;
const CHANGE_TIME: Duration = Duration::from_secs(4);

/// The two sliders of the window, from top to bottom.
#[derive(Clone, Copy, Debug)]
pub(in crate::steps::sketch) enum Slider {
    Upper,
    Lower,
}

impl Slider {
    fn name(self) -> &'static str {
        match self {
            Self::Upper => "Density",
            Self::Lower => "Height",
        }
    }

    fn key(self) -> String {
        format!("ellipse.slider.{}", self.name())
    }
}

/// The middle of the curve with the comb, and its largest distance to the curve, in centimeters.
fn curve_area(world: &BddWorld) -> ([f64; 2], f64) {
    if !bridge_tool::has_noted_connector(world) {
        return (
            ellipse_draw::center(world),
            ellipse_pick::oval(world).radii[0],
        );
    }
    let places = bridge_tool::connector_places(world);
    let middle = places[places.len() / 2];
    let sizes = places.iter().map(|at| distance(*at, middle));
    (middle, sizes.fold(0.0, f64::max))
}

/// The number of green points and their largest distance from the center, in pixels.
type Comb = (usize, f64);

fn comb(world: &mut BddWorld) -> Comb {
    let (center, size) = curve_area(world);
    let [x, y] = pick::pixel_at(world, center);
    let [end_x, end_y] = pick::pixel_at(world, [center[0] + size, center[1]]);
    let radius = f64::from(end_x - x).hypot(f64::from(end_y - y));
    let reach = (radius * COMB_AREA) as i16;
    let mut points = green_points(world, [x - reach, y - reach, 2 * reach, 2 * reach]);
    // The vertical axis of the sketch is a green line.
    let axis = f64::from(pick::pixel_at(world, [0.0; 2])[0] - x + reach);
    points.retain(|[dx, _]| (dx - axis).abs() > AXIS_PIXELS);
    let far = points.iter().map(|[dx, dy]| {
        let from_center = [dx - f64::from(reach), dy - f64::from(reach)];
        from_center[0].hypot(from_center[1])
    });
    (points.len(), far.fold(0.0, f64::max))
}

/// Wait until the comb on the screen is as `wanted` says.
fn comb_becomes(world: &mut BddWorld, text: &str, wanted: impl Fn(Comb) -> bool) {
    let mut last = (0, 0.0);
    let settled = wait_for(CHANGE_TIME, || {
        last = comb(world);
        wanted(last).then_some(())
    });
    assert!(settled.is_some(), "comb: expected {text}, got {last:?}");
}

pub(in crate::steps::sketch) fn is_visible(world: &mut BddWorld, visible: bool) {
    let text = if visible { "a green comb" } else { "no comb" };
    if !visible {
        // A curve below the pointer is green, as the comb is.
        pick::hover(world, Target::Empty);
    }
    comb_becomes(world, text, |(points, _)| {
        (points > VISIBLE_COMB) == visible
    });
}

/// Right-click the curve; its menu opens.
pub(in crate::steps::sketch) fn open_menu(world: &mut BddWorld) {
    if bridge_tool::has_noted_connector(world) {
        let (middle, _) = curve_area(world);
        pick::right_click(world, Target::At(middle));
    } else {
        ellipse_pick::right_click_curve(world);
    }
    expect::text_shown(world, &[SHOW]);
}

pub(in crate::steps::sketch) fn click_show(world: &mut BddWorld) {
    annotation::choose_row(world, SHOW);
}

/// Show the comb with the menu of the curve, and remember it.
pub(in crate::steps::sketch) fn show(world: &mut BddWorld) {
    if bridge_tool::has_noted_connector(world) {
        // The buttons around the view have green parts, thus the comb must have space in the view.
        let (middle, size) = curve_area(world);
        pick::look_at_area(world, middle, size * CONNECTOR_VIEW);
    } else {
        ellipse_pick::ready(world);
    }
    is_visible(world, false);
    open_menu(world);
    click_show(world);
    is_visible(world, true);
    note_comb(world);
}

pub(in crate::steps::sketch) fn note_comb(world: &mut BddWorld) {
    let now = serde_json::to_string(&comb(world)).expect("comb as JSON");
    world.sketch.kv.insert(COMB_BEFORE.into(), now);
}

fn noted_comb(world: &BddWorld) -> Comb {
    let noted = world.sketch.kv.get(COMB_BEFORE).expect("a noted comb");
    serde_json::from_str(noted).expect("comb as JSON")
}

pub(in crate::steps::sketch) fn is_denser(world: &mut BddWorld) {
    let (before, _) = noted_comb(world);
    let text = format!("more green points than {before}");
    let least = before as f64 * (1.0 + SAME_COMB);
    comb_becomes(world, &text, |(points, _)| points as f64 > least);
}

pub(in crate::steps::sketch) fn is_higher(world: &mut BddWorld) {
    let (_, before) = noted_comb(world);
    let text = format!("green points farther than {before} pixels");
    comb_becomes(world, &text, |(_, far)| far > before * (1.0 + SAME_COMB));
}

pub(in crate::steps::sketch) fn is_as_noted(world: &mut BddWorld) {
    let (points, far) = noted_comb(world);
    let near = |now: f64, before: f64| (now - before).abs() <= before * SAME_COMB;
    let text = format!("the earlier comb {:?}", (points, far));
    comb_becomes(world, &text, |now| {
        near(now.0 as f64, points as f64) && near(now.1, far)
    });
}

pub(in crate::steps::sketch) fn open(world: &mut BddWorld) {
    open_menu(world);
    annotation::choose_row(world, SETUP);
    expect::panel_open(world, &[TITLE], true);
}

pub(in crate::steps::sketch) fn click(world: &mut BddWorld, button: &str) {
    let clicked = world.click_widget(button);
    clicked.unwrap_or_else(|cause| panic!("{TITLE}, button {button:?}: {cause}"));
}

pub(in crate::steps::sketch) fn is_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[TITLE], open);
}

pub(in crate::steps::sketch) fn can_apply(world: &BddWorld, enabled: bool) {
    expect::widget_enabled(world, &["OK", "Apply"], enabled);
}

fn track(world: &BddWorld, slider: Slider) -> A11yNode {
    let name = slider.name();
    let nodes = world.query_widgets().expect("query widgets");
    // The caption above the track has the same name, but no value.
    let mut fields = nodes.into_iter().filter(|node| !node.value.is_empty());
    let track = fields.find(|node| node.name == name);
    track.unwrap_or_else(|| panic!("slider {name:?}: expected in {TITLE}"))
}

pub(in crate::steps::sketch) fn position(world: &BddWorld, slider: Slider) -> f64 {
    let shown = track(world, slider).value;
    let number = shown.parse();
    number.unwrap_or_else(|_| panic!("slider {slider:?}: expected a position, got {shown:?}"))
}

/// Remember the positions of both thumbs. The window must be open.
pub(in crate::steps::sketch) fn note_sliders(world: &mut BddWorld) {
    for slider in [Slider::Upper, Slider::Lower] {
        let at = position(world, slider).to_string();
        world.sketch.kv.insert(slider.key(), at);
    }
}

pub(in crate::steps::sketch) fn noted(world: &BddWorld, slider: Slider) -> f64 {
    let noted = world.sketch.kv.get(&slider.key());
    let noted = noted.and_then(|at| at.parse().ok());
    noted.unwrap_or_else(|| panic!("slider {slider:?}: expected a noted position"))
}

pub(in crate::steps::sketch) fn is_as_noted_at(world: &BddWorld, slider: Slider) {
    let (now, before) = (position(world, slider), noted(world, slider));
    assert_eq!(now, before, "slider {slider:?}");
}

/// Click the track at `part` of its length, thus the thumb goes there.
fn click_track(world: &mut BddWorld, slider: Slider, part: f64) {
    let bounds = track(world, slider).bounds;
    let [left, top, width, height] = bounds.expect("the place of the track");
    let at = [left + (f64::from(width) * part) as i16, top + height / 2];
    world.click_at(at).expect("click the track");
}

pub(in crate::steps::sketch) fn advance(world: &mut BddWorld, slider: Slider) {
    let before = position(world, slider);
    click_track(world, slider, ADVANCED);
    let moved = wait_for(CHANGE_TIME, || {
        (position(world, slider) > before).then_some(())
    });
    assert!(
        moved.is_some(),
        "slider {slider:?}: expected above {before}"
    );
    world.sketch.kv.insert(
        format!("{}.advanced", slider.key()),
        position(world, slider).to_string(),
    );
}

/// The thumb is where [`advance`] put it.
pub(in crate::steps::sketch) fn stays_advanced(world: &BddWorld, slider: Slider) {
    let key = format!("{}.advanced", slider.key());
    let wanted = world.sketch.kv.get(&key).expect("an advanced slider");
    assert_eq!(&position(world, slider).to_string(), wanted, "{slider:?}");
}

/// Move the thumb to its noted position. A click can end one step beside it, thus the hand
/// corrects the place, as a user does.
pub(in crate::steps::sketch) fn move_back(world: &mut BddWorld, slider: Slider) {
    let wanted = noted(world, slider);
    let mut part = wanted / 100.0;
    for _ in 0..8 {
        click_track(world, slider, part);
        std::thread::sleep(Duration::from_millis(200));
        let now = position(world, slider);
        if now == wanted {
            return;
        }
        part += (wanted - now) / 100.0;
    }
    let now = position(world, slider);
    panic!("slider {slider:?}: expected {wanted}, got {now}");
}
