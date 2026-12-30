// SPDX-License-Identifier: GPL-2.0-only
//! The texts that the sketch has, and their picture on the canvas (#4429).

use super::editor;
use crate::{
    steps::{
        camera_view::ScreenCamera, drawing::frame_probe::pictures_at, expect,
        shell::live_controls::eventually, sketch::active_sketch_index,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{SketchTextRun, SketchTextStyle},
    wire::{CameraView, GetTextArgs, SketchArgs, SketchCoordinateFrameArgs},
};

const TEXTS_BEFORE: &str = "sketch texts before the action";
const FREEDOM_BEFORE: &str = "dimensions needed before the action";
const PICTURE_BEFORE: &str = "picture of the sketch text before the action";
/// The area around the place of a text, and the number of probes along each side of it.
const PICTURE: [i16; 4] = [-60, -60, 160, 120];
const PROBES: usize = 60;

/// A text of the sketch, and its place on the sketch plane in centimeters.
struct PlacedText {
    style: SketchTextStyle,
    at: [f64; 2],
}

/// Each text of the open sketch, in the order of the sketch.
pub(super) fn texts(world: &BddWorld) -> Result<Vec<SketchTextStyle>, String> {
    let texts = placed_texts(world)?.into_iter();
    Ok(texts.map(|text| text.style).collect())
}

fn placed_texts(world: &BddWorld) -> Result<Vec<PlacedText>, String> {
    let client = world.client()?;
    let sketch_index = active_sketch_index(world);
    let listed = client.sketch().entities(&SketchArgs { sketch_index });
    let entities = listed.map_err(|cause| format!("sketch.entities: {cause}"))?;
    let entities = entities.entities.unwrap_or_default().into_iter();
    let texts = entities.filter(|entity| entity.kind == "text").map(|text| {
        let args = GetTextArgs {
            sketch_index,
            entity_id: text.id,
        };
        let reply = client.sketch().get_text(&args);
        let style = reply
            .map_err(|cause| format!("sketch.getText: {cause}"))?
            .style;
        let anchor = text.points.iter().flatten().flatten().next();
        let at = match anchor.map(Vec::as_slice) {
            Some([x, y, ..]) => [*x, *y],
            other => {
                return Err(format!(
                    "text {}: expected an anchor, got {other:?}",
                    text.id
                ));
            }
        };
        Ok(PlacedText { style, at })
    });
    texts.collect()
}

/// The camera when the view does not move. It moves for some time after the user opens a sketch.
pub(super) fn resting_camera(world: &BddWorld) -> CameraView {
    let mut last = None;
    eventually("camera of the view", || {
        let read = world.client()?.view().camera();
        let camera = read.map_err(|cause| format!("view.getCamera: {cause}"))?;
        let before = last.replace(camera.clone());
        let rests = before.as_ref() == Some(&camera);
        rests.then_some(camera).ok_or_else(|| "it moves".into())
    })
}

/// The pixel of the last text that fits, for a text that the file already has.
///
/// # Example
/// `canvas::pixel_of_text(world, "1. a", |text| text.content.starts_with("1. a"))`
pub(super) fn pixel_of_text(
    world: &BddWorld,
    wanted: &str,
    fits: impl Fn(&SketchTextStyle) -> bool,
) -> [i16; 2] {
    let texts = placed_texts(world).expect("texts of the sketch");
    let found = texts.iter().rev().find(|text| fits(&text.style));
    let [x, y] = found
        .unwrap_or_else(|| panic!("text {wanted}: expected in the sketch"))
        .at;
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let args = SketchCoordinateFrameArgs { sketch_index };
    let frame = client.sketch().coordinate_frame(&args);
    let frame = frame.expect("sketch.getCoordinateFrame");
    let [origin, right, up] =
        [&frame.origin, &frame.x_axis, &frame.y_axis].map(|part| part.clone().unwrap_or_default());
    let model = std::array::from_fn(|axis| origin[axis] + right[axis] * x + up[axis] * y);
    let camera = resting_camera(world);
    let window = world.window_bounds().expect("bounds of the main window");
    let camera = ScreenCamera::new(&camera, window).expect("camera of the view");
    let pixel = camera
        .pixel(model)
        .expect("the text in front of the camera");
    pixel.map(|part| part.round() as i16)
}

/// Wait until the texts of the sketch fit; the failure shows the texts that it has.
pub(super) fn expect_texts(
    world: &BddWorld,
    wanted: &str,
    fits: impl Fn(&[SketchTextStyle]) -> bool,
) {
    eventually("texts of the sketch", || {
        let texts = texts(world)?;
        let message = || format!("expected {wanted}, got {texts:?}");
        fits(&texts).then_some(()).ok_or_else(message)
    });
}

/// The sketch has these texts and no other one.
pub(super) fn expect_contents(world: &BddWorld, wanted: &[&str]) {
    expect_texts(world, &format!("the texts {wanted:?}"), |texts| {
        texts
            .iter()
            .map(|text| text.content.as_str())
            .eq(wanted.iter().copied())
    });
}

/// The sketch has the text `content`, and each of its letters has the style.
pub(super) fn expect_styled(
    world: &BddWorld,
    content: &str,
    style: &str,
    has_style: impl Fn(&SketchTextRun) -> bool,
) {
    expect_texts(world, &format!("{content:?} in {style} letters"), |texts| {
        let mut same = texts.iter().filter(|text| text.content == content);
        same.any(|text| all_letters(text, &has_style))
    });
}

fn all_letters(text: &SketchTextStyle, has_style: impl Fn(&SketchTextRun) -> bool) -> bool {
    let runs = text.formatting_runs.as_deref().unwrap_or_default();
    (0..text.content.chars().count() as u32).all(|letter| {
        let mut runs = runs.iter();
        runs.any(|run| (run.start..run.end).contains(&letter) && has_style(run))
    })
}

/// The color of a letter is more blue than red and green.
pub(super) fn is_blue(run: &SketchTextRun) -> bool {
    let color = run.color.as_deref();
    color.is_some_and(|it| it.b > it.r && it.b > it.g)
}

fn snapshot(world: &BddWorld) -> Result<String, String> {
    serde_json::to_string(&texts(world)?).map_err(|cause| cause.to_string())
}

fn freedom(world: &BddWorld) -> i64 {
    let sketch_index = active_sketch_index(world);
    let client = world.client().expect("wire client");
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index });
    status.expect("sketch.constraintStatus").dof
}

/// Keep the texts and the solver count, to compare them after an action.
pub(super) fn note(world: &mut BddWorld) {
    let texts = snapshot(world).expect("texts of the sketch");
    let freedom = freedom(world).to_string();
    let memory = &mut world.sketch.kv;
    memory.insert(TEXTS_BEFORE.into(), texts);
    memory.insert(FREEDOM_BEFORE.into(), freedom);
}

fn noted<'a>(world: &'a BddWorld, key: &str) -> &'a str {
    let kept = world.sketch.kv.get(key);
    kept.unwrap_or_else(|| panic!("{key}: expected a step that keeps it"))
}

/// The texts, their formats, and the solver count are the same as at the last [`note`].
pub(super) fn expect_as_noted(world: &BddWorld) {
    let wanted = noted(world, TEXTS_BEFORE);
    eventually("texts of the sketch", || {
        let now = snapshot(world)?;
        let message = || format!("expected {wanted}, got {now}");
        (now == wanted).then_some(()).ok_or_else(message)
    });
    expect_noted_freedom(world);
}

pub(super) fn expect_noted_freedom(world: &BddWorld) {
    let count = noted(world, FREEDOM_BEFORE).parse();
    expect::dimensions_needed(world, count.expect("a number"));
}

/// The colors of the canvas around the last text.
fn picture(world: &mut BddWorld) -> String {
    let [x, y] = editor::last_place(world);
    let [left, top, width, height] = PICTURE;
    let area = [x + left, y + top, width, height];
    let colors = pictures_at(world, &[area], PROBES).remove(0);
    serde_json::to_string(&colors).expect("colors as JSON")
}

pub(super) fn note_picture(world: &mut BddWorld) {
    let picture = picture(world);
    world.sketch.kv.insert(PICTURE_BEFORE.into(), picture);
}

/// The canvas around the text is different from the last [`note_picture`], or equal to it.
pub(super) fn expect_picture_change(world: &mut BddWorld, changes: bool) {
    let before = noted(world, PICTURE_BEFORE).to_owned();
    eventually("picture of the text on the canvas", || {
        let changed = picture(world) != before;
        let message = || format!("expected changed = {changes}, got {changed}");
        (changed == changes).then_some(()).ok_or_else(message)
    });
}
