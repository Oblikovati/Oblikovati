// SPDX-License-Identifier: GPL-2.0-only
//! What the user sees in the preview of the appearance.

use super::{
    form, lists,
    pictures::{self, PREVIEW, Picture},
    windows::{self, EDITOR},
};
use crate::{steps::shell::live_controls::eventually, world::BddWorld};
use cucumber::{gherkin::Step, then};

/// The preview has this body, and the body has shades.
pub(super) fn has_scene(world: &mut BddWorld, scene: &str) {
    eventually("body in the preview", || {
        let shown = windows::control(world, EDITOR, "label", PREVIEW).value;
        let is_it = shown.split(',').next() == Some(scene);
        let message = || format!("expected {scene:?}, got {shown:?}");
        is_it.then_some(()).ok_or_else(message)
    });
    pictures::await_look(world, PREVIEW, |picture| {
        let shades = picture.contrast();
        (shades < 1.).then(|| format!("expected a body with shades, got {shades:.1}"))
    });
}

#[then("the preview shows a glass curtain wall")]
#[then("the preview shows walls")]
fn new_scene(world: &mut BddWorld, step: &Step) {
    let is_glass = step.value.contains("glass");
    has_scene(
        world,
        if is_glass {
            "Glass Curtain Wall"
        } else {
            "Walls"
        },
    );
}

#[then(r#"the editor opens "Default Plastic" with a cylinder preview"#)]
#[then(r#"the editor opens a new appearance named "Default Stone" with a textured cube preview"#)]
#[then(r#"the editor opens a new appearance named "Default Wall Paint" with a wall preview"#)]
#[then(r#"the editor opens a new appearance named "Default Wood" with a textured cube preview"#)]
fn opens_with_scene(world: &mut BddWorld, step: &Step) {
    let name = step.value.split('"').nth(1).expect("a name in quotes");
    windows::await_window(world, &format!("{EDITOR}: {name}"));
    let scenes = [
        ("cylinder", "Cylinder"),
        ("cube", "Cube"),
        ("wall", "Walls"),
    ];
    let scene = scenes.iter().find(|(word, _)| step.value.contains(word));
    has_scene(world, scene.expect("a body in the step").1);
    if step.value.contains("textured") {
        pictures::await_pattern(world, PREVIEW);
    }
}

fn await_color(world: &mut BddWorld, name: &str, test: impl Fn([f64; 3]) -> bool) {
    pictures::await_look(world, PREVIEW, |picture| {
        let color = picture.color();
        (!test(color)).then(|| format!("expected {name}, got {color:.0?}"))
    });
}

#[then("the editor preview sphere appears blue")]
fn sphere_is_blue(world: &mut BddWorld) {
    await_color(world, "blue", pictures::is_blue);
}

/// Clear glass shows its background, thus only the change to blue counts.
#[then("the curtain-wall preview becomes blue")]
#[then("the transparent preview is tinted blue")]
fn glass_becomes_blue(world: &mut BddWorld) {
    let blue = |[r, _, b]: [f64; 3]| b - r;
    let old = blue(pictures::before(world, PREVIEW).color());
    await_color(world, "more blue", |color| blue(color) > old + 10.);
}

#[then("the preview becomes gold colored")]
fn is_gold(world: &mut BddWorld) {
    await_color(world, "gold", |[r, g, b]| r > g && g > b + 15.);
}

#[then("the appearance preview becomes orange")]
fn is_orange(world: &mut BddWorld) {
    await_color(world, "orange", |[r, g, b]| r > g + 15. && g > b + 15.);
}

#[then("the appearance preview becomes lighter")]
fn is_lighter(world: &mut BddWorld) {
    let old = pictures::before(world, PREVIEW).light();
    pictures::await_look(world, PREVIEW, |picture| {
        let light = picture.light();
        (light < old + 5.).then(|| format!("expected more than {old:.0}, got {light:.0}"))
    });
}

/// An opaque cylinder has one color from its top to its foot. The squares of the background
/// show through a clear one.
#[then("the cylinder preview becomes transparent")]
fn is_clear(world: &mut BddWorld) {
    let along = |picture: &Picture| {
        let levels = (16..32).map(|row| pictures::level(picture.at(20, row)));
        let (low, high) = levels.fold((255_f64, 0_f64), |(a, b), it| (a.min(it), b.max(it)));
        high - low
    };
    let old = along(&pictures::before(world, PREVIEW));
    pictures::await_look(world, PREVIEW, |picture| {
        let now = along(picture);
        (now < old + 5.)
            .then(|| format!("expected squares in the body, got {old:.1} then {now:.1}"))
    });
}

#[then("the appearance preview shows a noise pattern")]
#[then("the appearance preview shows the marble pattern")]
#[then("the checker and the openings remain visible in the Appearance Editor")]
fn has_pattern(world: &mut BddWorld) {
    pictures::await_pattern(world, PREVIEW);
}

fn contrast_becomes(world: &mut BddWorld, what: &str, test: impl Fn(f64, f64) -> bool) {
    let old = pictures::before(world, PREVIEW).contrast();
    pictures::await_look(world, PREVIEW, |picture: &Picture| {
        let now = picture.contrast();
        (!test(now, old)).then(|| format!("expected {what}, got contrast {old:.1} then {now:.1}"))
    });
}

#[then("the appearance preview shows openings in the checker pattern")]
fn has_openings(world: &mut BddWorld) {
    contrast_becomes(world, "openings", |now, old| now > old + 5.);
}

#[then("the preview appears solid again")]
fn is_solid(world: &mut BddWorld) {
    contrast_becomes(world, "a solid body", |now, old| now + 5. < old);
}

#[then("the appearance preview shows the uniform base-color surface")]
fn is_uniform(world: &mut BddWorld) {
    contrast_becomes(world, "one color", |now, old| now < 0.5 * old);
}

#[then("the appearance preview shows an intermediate textured surface")]
fn is_between(world: &mut BddWorld) {
    contrast_becomes(world, "a pale pattern", |now, old| now > old + 5.);
}

#[then("the appearance preview shows the blue and gold pattern")]
fn has_picture(world: &mut BddWorld) {
    super::texture_looks::await_blue_and_gold(world, PREVIEW);
}

#[then("the original wood image and preview remain visible")]
fn oak_stays(world: &mut BddWorld) {
    world.shell.appearance.section = Some("Wood".into());
    lists::check(world, "Image", "Oak.png");
    form::show(world, "Wood Image");
    pictures::await_pattern(world, "Wood Image");
    has_pattern(world);
}
