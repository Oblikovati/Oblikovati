// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the window that shows a picture file (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            eval::blackbox::ensure_part_doc,
            eval_ext2::canvas_picture::write_png,
            shared::click_ui_widget,
            tool_windows::{fill_field, open_tool},
        },
        drawing::frame_probe::pictures_at,
        expect,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{given, then};

/// The note of the scenario with the path of its picture.
const NOTE: &str = "image-to-show";
/// The picture is a square: the left half is red, and the right half is the other color.
const SIDE: usize = 64;
const RED: [u8; 4] = [220, 30, 30, 255];
const BLUE: [u8; 4] = [30, 30, 220, 255];
const CLEAR: [u8; 4] = [30, 30, 220, 0];
/// The name of the picture in the viewer.
const PICTURE: &str = "Shown Image";
/// Samples along each side of one half.
const SAMPLES: usize = 24;

fn write_image(world: &mut BddWorld, right: [u8; 4]) {
    ensure_part_doc(world);
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join("shown-image.png");
    let row = [[RED; SIDE / 2], [right; SIDE / 2]].concat();
    write_png(&path, SIDE, &row.repeat(SIDE));
    let path = path.to_string_lossy().into_owned();
    world.sketch.kv.insert(NOTE.into(), path);
}

#[given("an image file")]
fn given_image_file(world: &mut BddWorld) {
    write_image(world, BLUE);
}

#[given("a PNG with transparency")]
fn given_png_with_alpha(world: &mut BddWorld) {
    write_image(world, CLEAR);
}

/// The path of the picture that an earlier step made for Show Image.
///
/// # Example
/// `let file = waiting_image(world);`
pub(crate) fn waiting_image(world: &BddWorld) -> Option<String> {
    world.sketch.kv.get(NOTE).cloned()
}

/// Open the picture file with the Show Image tool.
///
/// # Example
/// `show_image(world, "/tmp/picture.png");`
pub(crate) fn show_image(world: &mut BddWorld, file: &str) {
    open_tool(world, "Show Image");
    fill_field(world, "File Name", file);
    click_ui_widget(world, "OK");
}

/// The colors on the screen of the left and the right half of the picture.
fn shown_halves(world: &mut BddWorld) -> Result<[Vec<[u8; 3]>; 2], String> {
    let found = nodes(world).into_iter().find(|it| it.name == PICTURE);
    let bounds = found.and_then(|it| it.bounds);
    let [x, y, width, height] = bounds.ok_or("expected a picture in the viewer")?;
    let half = width / 2;
    // Two pixels at the border can have a mixed color.
    let area = |left: i16| [left + 2, y + 2, half - 4, height - 4];
    let pictures = pictures_at(world, &[area(x), area(x + half)], SAMPLES);
    let halves: Result<[_; 2], _> = pictures.try_into();
    halves.map_err(|it: Vec<_>| format!("expected two halves, got {}", it.len()))
}

fn is_near(shown: [u8; 3], wanted: [u8; 3]) -> bool {
    shown.iter().zip(wanted).all(|(a, b)| a.abs_diff(b) < 12)
}

/// The part of the samples with the color `wanted`, from 0 to 1.
fn share_of(samples: &[[u8; 3]], wanted: [u8; 4]) -> f64 {
    let [red, green, blue, _] = wanted;
    let same = samples
        .iter()
        .filter(|it| is_near(**it, [red, green, blue]));
    same.count() as f64 / samples.len() as f64
}

#[then("an image viewer window displays it")]
fn then_image_viewer_displays(world: &mut BddWorld) {
    expect::panel_open(world, &["Image Viewer"], true);
    halves_are(world, [RED, BLUE]);
    click_ui_widget(world, "Blue");
    halves_are(world, [[30, 30, 30, 255], [220, 220, 220, 255]]);
    click_ui_widget(world, "All Channels");
    halves_are(world, [RED, BLUE]);
    zoom_changes_the_size(world);
}

/// The left and the right half of the picture have the colors `wanted`.
fn halves_are(world: &mut BddWorld, wanted: [[u8; 4]; 2]) {
    eventually("the picture in the viewer", || {
        let halves = shown_halves(world)?;
        let shares = [0, 1].map(|half| share_of(&halves[half], wanted[half]));
        let is_shown = shares.iter().all(|share| *share > 0.95);
        let message = || format!("expected the halves {wanted:?}, got the parts {shares:?}");
        is_shown.then_some(()).ok_or_else(message)
    });
}

fn shown_width(world: &BddWorld) -> i16 {
    let found = nodes(world).into_iter().find(|it| it.name == PICTURE);
    found.and_then(|it| it.bounds).map_or(0, |it| it[2])
}

fn zoom_changes_the_size(world: &mut BddWorld) {
    let first = shown_width(world);
    click_ui_widget(world, "Zoom Out");
    eventually("the smaller picture", || {
        let now = shown_width(world);
        let message = || format!("expected less than {first} pixels, got {now}");
        (0 < now && now < first).then_some(()).ok_or_else(message)
    });
}

/// Gray samples, apart from each other in brightness.
fn grays(samples: &[[u8; 3]]) -> Vec<u8> {
    let is_gray = |it: &&[u8; 3]| is_near(**it, [it[0]; 3]);
    samples.iter().filter(is_gray).map(|it| it[0]).collect()
}

#[then("transparent areas display a checkerboard")]
fn then_checkerboard_displayed(world: &mut BddWorld) {
    expect::panel_open(world, &["Image Viewer"], true);
    eventually("the checkerboard in the viewer", || {
        let [left, right] = shown_halves(world)?;
        let solid = share_of(&left, RED);
        let fields = grays(&right);
        let middle = mean(&fields);
        let light = fields.iter().filter(|it| f64::from(**it) > middle + 20.0);
        let dark = fields.iter().filter(|it| f64::from(**it) < middle - 20.0);
        let parts = [light.count(), dark.count()].map(|it| it as f64 / right.len() as f64);
        let is_checker = solid > 0.95 && parts.iter().all(|part| *part > 0.3);
        let message = || format!("expected light and dark fields, got {parts:?}, red {solid}");
        is_checker.then_some(()).ok_or_else(message)
    });
}

fn mean(values: &[u8]) -> f64 {
    let sum: f64 = values.iter().copied().map(f64::from).sum();
    sum / values.len().max(1) as f64
}
