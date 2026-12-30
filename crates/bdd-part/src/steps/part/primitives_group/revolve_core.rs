// SPDX-License-Identifier: GPL-2.0-only
//! The Revolve panel, used with the mouse and the keyboard (#4425).

use crate::{
    steps::{
        camera_view::Space,
        drawing::frame_probe::red_pixels_of_widget,
        expect,
        part::{panel, preview_view, solid_pick},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::{f64::consts::PI, time::Duration};

pub(super) const COMMAND: &str = "Create.Revolve";
pub(super) const TITLE: &str = "Revolve";
pub(super) const SOLID: &str = "Revolution1";
pub(super) const SURFACE: &str = "RevolutionSrf1";
pub(super) const ANGLE: &str = "Angle A";
pub(super) const DIRECTION: &str = "Direction";
/// The rectangle has 12 x 5 mm, and its long edge at Y=0 is the axis (cm³).
pub(super) const CYLINDER_CM3: f64 = PI * 0.5 * 0.5 * 1.2;
/// A place on the long edge at Y=0, away from the origin of the model.
const AXIS_PLACE: Space = [0.3, 0.0, 0.0];

/// Open Revolve and click the row of the profile sketch in the browser.
pub(super) fn open_with_profile(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    select_profile(world);
}

pub(super) fn select_profile(world: &mut BddWorld) {
    panel::make_empty(world, "Profile");
    panel::pick_row(world, "Profile", "Sketch1");
    expect::field_value(world, "Profile", "1/1");
}

/// Click the long edge of the rectangle in the view.
pub(super) fn select_axis(world: &mut BddWorld) {
    select_axis_at(world, AXIS_PLACE);
}

pub(super) fn select_axis_at(world: &mut BddWorld, place: Space) {
    panel::press(world, "Axis", "button");
    solid_pick::click_space(world, place);
    expect::field_value(world, "Axis", "1/1");
}

/// Open Revolve with the profile, the axis, and the first angle.
pub(super) fn open_with_angle(world: &mut BddWorld, angle: &str) {
    open_with_profile(world);
    select_axis(world);
    panel::enter(world, ANGLE, angle);
}

pub(super) fn accept(world: &mut BddWorld, feature: &str) {
    panel::accept(world, TITLE);
    panel::healthy(world, feature);
}

pub(super) fn reopen(world: &mut BddWorld, feature: &str) {
    panel::reopen(world, feature, TITLE);
}

/// Keep the preview that the view shows now, to compare it in a later step.
pub(super) fn keep_preview(world: &mut BddWorld) {
    world.part.last_preview = Some(preview_view::shown(world).numbers());
}

/// The view shows a preview that is not the kept one; then keep the new one.
pub(super) fn preview_changed(world: &mut BddWorld) {
    let before = world.part.last_preview.expect("the preview before");
    let now = preview_view::wait_until(world, "a preview at another place", |now| {
        now.pixels >= preview_view::FACE_PIXELS && now.numbers() != before
    });
    world.part.last_preview = Some(now.numbers());
}

/// The panel names the angle that it cannot use, and does not accept it.
pub(super) fn angle_refused(world: &mut BddWorld) {
    expect::text_shown(world, &["Out of Range"]);
    panel::reveal(world, ANGLE);
    let red = wait_for(Duration::from_secs(5), || {
        (red_pixels_of_widget(world, ANGLE) > 0).then_some(())
    });
    assert!(
        red.is_some(),
        "field {ANGLE:?}: expected red text, got no red pixel"
    );
    expect::widget_enabled(world, &["OK"], false);
}

/// One solid body with this part of the full cylinder.
pub(super) fn cylinder_share(world: &BddWorld, share: f64) {
    expect::solid_count(world, 1);
    panel::volume_near(world, CYLINDER_CM3 * share);
}
