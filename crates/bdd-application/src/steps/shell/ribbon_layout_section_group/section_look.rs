// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows of a section: the cut surface, the plane, and the turn ring (#4429).

use super::common::{click_control, ensure_live_part};
use crate::steps::drawing::frame_probe::{capture_place, pictures_at, rgb_at};
use crate::steps::expect;
use crate::steps::shell::live_controls::{await_absent, await_control, click_until, eventually};
pub(crate) use crate::steps::shell::view_pictures::{expect_as_kept, keep};
use crate::steps::shell::view_pictures::{view_area, view_picture};
use crate::world::BddWorld;

pub(crate) const ACCEPTED: &str = "accepted section";
pub(crate) const BEFORE: &str = "section before the change";
/// The color of the border of the plane, and the color of the turn ring.
const PLANE: [u8; 3] = [242, 184, 51];
const RING: [u8; 3] = [56, 184, 255];

/// The front face and the right face of the block of the fixture, from the middle of the view.
const FACES: [[i16; 2]; 2] = [[-70, -10], [-15, 13]];

/// The cut surface is magenta, and the model is gray.
fn is_cut_color([red, green, blue]: [f64; 3]) -> bool {
    red > green + 60. && blue > green + 30.
}

fn is_near(color: [u8; 3], found: [u8; 3]) -> bool {
    let apart = (0..3).map(|at| color[at].abs_diff(found[at]));
    apart.max() < Some(12)
}

/// The number of pixels with `color` in the view.
fn pixels_of(world: &mut BddWorld, color: [u8; 3]) -> usize {
    let place = view_area(world);
    let (image, [x, y, width, height]) = capture_place(world, place);
    let points = (y..y + height).flat_map(|row| (x..x + width).map(move |column| [column, row]));
    let colors = points.filter_map(|[column, row]| rgb_at(&image, column, row));
    colors.filter(|found| is_near(color, *found)).count()
}

/// Wait until the view shows a cut surface, or none.
pub(crate) fn expect_cut(world: &mut BddWorld, shown: bool) {
    eventually("cut surface in the view", || {
        let share = view_picture(world).share(is_cut_color);
        let message = || format!("expected shown = {shown}, got a share of {share:.4}");
        ((share > 0.01) == shown).then_some(()).ok_or_else(message)
    });
}

/// The part before the plane is on the screen; its cut surface is on the side away from the user.
pub(crate) fn expect_front_part(world: &mut BddWorld) {
    expect_cut(world, false);
    let model = view_picture(world).share(|color| color.iter().all(|cell| *cell > 70.));
    assert!(
        model > 0.02,
        "part before the plane: expected it, got a share of {model:.4}"
    );
}

/// Each of the two picked faces has the color of the cut.
pub(crate) fn expect_cut_faces(world: &mut BddWorld) {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let places = FACES.map(|[right, down]| [x + right - 3, y + down - 3, 6, 6]);
    let pictures = pictures_at(world, &places, 3);
    for (place, colors) in places.iter().zip(pictures) {
        // A line of a visible sketch can cross the face.
        let cut = colors.iter().filter(|it| is_cut_color(it.map(f64::from)));
        let is_cut = 2 * cut.count() > colors.len();
        assert!(
            is_cut,
            "face at {place:?}: expected the color of the cut, got {colors:?}"
        );
    }
}

/// Wait until the view shows the edited plane with its border, or no plane.
pub(crate) fn expect_plane(world: &mut BddWorld, shown: bool) {
    expect_line(world, "section plane", PLANE, shown);
}

pub(crate) fn expect_turn_ring(world: &mut BddWorld) {
    expect_line(world, "ring of Rotate", RING, true);
}

fn expect_line(world: &mut BddWorld, what: &str, color: [u8; 3], shown: bool) {
    eventually(what, || {
        let count = pixels_of(world, color);
        let message = || format!("expected shown = {shown}, got {count} pixels of {color:?}");
        ((count > 20) == shown).then_some(()).ok_or_else(message)
    });
}

pub(crate) fn expect_toolbar(world: &BddWorld, open: bool) {
    for name in ["Flip", "Move", "Rotate"] {
        match open {
            true => drop(await_control(world, "button", name)),
            false => await_absent(world, "button", name),
        }
    }
}

/// The accepted section is on the screen, and no edit is open.
pub(crate) fn expect_accepted(world: &mut BddWorld) {
    ensure_live_part(world);
    expect_toolbar(world, false);
    expect_cut(world, true);
}

/// The commands of the section start again, thus the picture is without the plane.
pub(crate) fn accept(world: &mut BddWorld) {
    click_control(world, "OK");
    expect_accepted(world);
    keep(world, ACCEPTED);
}

/// Click the first or the second face of the block; the toolbar tells that the section has it.
pub(crate) fn pick_face(world: &mut BddWorld, index: usize) {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    let [right, down] = FACES[index];
    let (role, name) = [("button", "Flip"), ("button", "Section Plane 2")][index];
    click_until(
        world,
        "face for the section",
        &[[x + right, y + down]],
        |world| crate::steps::shell::live_controls::control(world, role, name).map(drop),
    );
}

/// The top face stays free, because the section planes use the other two faces.
pub(crate) fn click_top_face(world: &mut BddWorld) {
    let [x, y] = crate::steps::part::part_viewport_center(world);
    world
        .click_at([x - 100, y - 172])
        .expect("click the top face");
}

pub(crate) fn expect_value(world: &BddWorld, value: &str) {
    expect::field_value(world, "Section value", value);
}
