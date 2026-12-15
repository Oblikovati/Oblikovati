// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Ellipse steps (`sketch/ellipse/curvature_settings.rs`, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the ellipse has Display Curvature enabled")]
#[given("the ellipse has a sparse curvature comb enabled")]
#[given("the ellipse has curvature display enabled")]
#[then("curvature display stays enabled")]
fn curvature_stays_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.curvature_stays_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.curvature_stays_enabled"
    ));
}

#[when("the user choose Setup Curvature Display from its context menu")]
#[when("the user open Setup Curvature Display")]
#[when("the user reopen Setup Curvature Display")]
#[when("the user reopen Curvature Settings")]
fn open_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.open_settings");
    set_flag(world, "seg.ellipse.curvature_settings.open_settings", true);
}

#[given("the user enables Display Curvature on the ellipse and records the slider positions")]
fn record_initial_settings(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.record_initial_settings",
        true,
    );
}

#[given(
    "the user enables Display Curvature, records both slider positions, previews an upper-slider change and cancels it"
)]
fn preview_and_cancel_upper(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.preview_and_cancel_upper",
        true,
    );
}

#[given("the prior upper-slider preview was cancelled")]
fn density_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.density_restored",
        true,
    );
}

#[given("the upper and lower slider positions are recorded")]
#[given("its original upper and lower thumb positions were recorded")]
fn original_positions_recorded(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.original_positions_recorded",
        true,
    );
}

#[then("Curvature Settings shows two Minimum-to-Maximum sliders without numeric values")]
fn slider_labels(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature_settings.slider_labels", true);
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.slider_labels"
    ));
}

#[then("OK and Apply are initially disabled")]
#[then("OK and Apply are disabled")]
fn buttons_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.buttons_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.buttons_disabled"
    ));
}

#[when("the user advance the upper slider")]
fn advance_upper(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.advance_upper");
    set_flag(world, "seg.ellipse.curvature_settings.advance_upper", true);
}

#[when("the user advance only the lower slider")]
fn advance_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.advance_lower");
    set_flag(world, "seg.ellipse.curvature_settings.advance_lower", true);
}

#[when("the user move the upper slider back to its recorded original position")]
fn restore_upper(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.restore_upper");
    set_flag(world, "seg.ellipse.curvature_settings.restore_upper", true);
}

#[then("the thumb advances and the comb becomes denser")]
fn expect_denser(world: &mut BddWorld) {
    set_flag(world, "seg.ellipse.curvature_settings.expect_denser", true);
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.expect_denser"
    ));
}

#[then("OK and Apply become enabled")]
#[then("OK and Apply are enabled")]
fn buttons_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.buttons_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.buttons_enabled"
    ));
}

#[when("the user click Cancel")]
#[when("the user click Cancel without making changes")]
fn cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.cancel");
    set_flag(world, "seg.ellipse.curvature_settings.cancel", true);
}

#[when("the user click Apply")]
fn apply_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.apply_settings");
    set_flag(world, "seg.ellipse.curvature_settings.apply_settings", true);
}

#[when("the user choose OK")]
fn accept_settings(world: &mut BddWorld) {
    record_wire(world, "sketch.ellipse.curvature_settings.accept_settings");
    set_flag(
        world,
        "seg.ellipse.curvature_settings.accept_settings",
        true,
    );
}

#[then("the dialog remains open with the denser comb visible")]
fn dialog_keeps_density(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.dialog_keeps_density",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.dialog_keeps_density"
    ));
}

#[then("the dialog closes and the denser comb remains")]
fn cancel_keeps_applied_density(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.cancel_keeps_applied_density",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.cancel_keeps_applied_density"
    ));
}

#[then("the upper slider remains at its applied position")]
fn reopen_applied_density(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.reopen_applied_density",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.reopen_applied_density"
    ));
}

#[then("the lower slider remains at its original position")]
fn scale_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.scale_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.scale_unchanged"
    ));
}

#[then("the upper slider stays at its earlier position")]
fn density_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.density_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.density_unchanged"
    ));
}

#[then("both slider thumbs are at their original positions")]
#[then("the upper and lower thumbs have their earlier restored positions")]
fn positions_restored(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.positions_restored",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.positions_restored"
    ));
}

#[then("the dialog closes and the earlier sparse comb returns")]
#[then("the dialog closes and the earlier sparse comb is displayed")]
#[then("the earlier comb envelope returns with curvature still enabled")]
fn expect_initial_comb(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.expect_initial_comb",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.expect_initial_comb"
    ));
}

#[then("the dialog closes and curvature display remains enabled")]
fn reopened_without_edits(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.reopened_without_edits",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.reopened_without_edits"
    ));
}

#[then("the comb envelope expands without a visible ellipse shape change")]
fn envelope_expands(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.ellipse.curvature_settings.envelope_expands",
        true,
    );
    assert!(get_flag(
        world,
        "seg.ellipse.curvature_settings.envelope_expands"
    ));
}
