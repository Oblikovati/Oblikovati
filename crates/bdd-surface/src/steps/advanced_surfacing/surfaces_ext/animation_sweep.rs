// SPDX-License-Identifier: GPL-2.0-only
//! Animation Sweep. The application has no animation of a curve, and no command for the sweep
//! (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            geometry_probe::nearest_on_surface,
            shared::{click_ui_widget, create_cv_curve, list_model_features, start_named_tool},
            surfaces_ext::faces::edges_of,
            tool_picks::{accept, assert_nothing_made, begin, edge_near, made, pick_edge_near},
            tool_windows::{fill_field, fill_tool},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SWEEP: &str = "Animation Sweep";
const ANIMATED: &str = "AnimCrv1";
const STATIC: &str = "StaticCrv1";
/// The curve moves this far in cm along Z from frame 1 to frame 30.
const TRAVEL_CM: f64 = 2.9;

/// The curve is an arch, thus its middle is not on the line between its ends.
#[given("a disposable scene contains a curve animated along a path over frames 1 to 30")]
#[given("the same animated curve")]
#[given("a curve animated from frame 1 to 30")]
fn given_animated_curve_1_30(world: &mut BddWorld) {
    let arch = [[0.0; 3], [3.0, 2.0, 0.0], [6.0, 2.0, 0.0], [10.0, 0.0, 0.0]];
    create_cv_curve(world, ANIMATED, &arch);
    click_ui_widget(world, ANIMATED);
    start_named_tool(world, "Set Keyframe");
    fill_field(world, "Current Frame", "30");
    fill_tool(world, "Move Object", &[("Translate Z", "29 mm")]);
    start_named_tool(world, "Set Keyframe");
}

#[given("a curve with no animation")]
fn given_static_curve(world: &mut BddWorld) {
    let line = [0.0, 3.0, 6.0, 10.0].map(|x| [x, 0.0, 0.0]);
    create_cv_curve(world, STATIC, &line);
}

/// Open the tool with the curve near its middle picked, and choose what it makes.
fn preview_sweep(world: &mut BddWorld, output: &str) {
    begin(world, SWEEP);
    pick_edge_near(world, "Curves", [5.0, 1.5, 0.0]);
    click_ui_widget(world, output);
}

fn sweep_frames(world: &mut BddWorld, output: &str, frames: [&str; 3]) {
    preview_sweep(world, output);
    for (field, frame) in ["Start Frame", "End Frame", "Step"].into_iter().zip(frames) {
        fill_field(world, field, frame);
    }
    accept(world);
}

#[when(
    regex = r"^I run Animation Sweep with Sweep on, start frame (\d+), end frame (\d+) and step (\d+)$"
)]
fn when_anim_sweep_surface(world: &mut BddWorld, start: String, end: String, every: String) {
    sweep_frames(
        world,
        "Sweep",
        [start.as_str(), end.as_str(), every.as_str()],
    );
}

/// Height in cm of the curve at a frame, because it moves with a constant speed.
fn height_at(frame: u32) -> f64 {
    f64::from(frame - 1) * TRAVEL_CM / 29.0
}

#[then("a surface is created through the curve positions sampled at every 5th frame")]
fn then_anim_surface_created(world: &mut BddWorld) {
    let surface = made(world);
    fill_field(world, "Current Frame", "1");
    let curve = edge_near(world, [5.0, 1.5, 0.0]);
    for frame in SAMPLED {
        let lifted: Vec<_> = curve
            .iter()
            .map(|p| [p[0], p[1], p[2] + height_at(frame)])
            .collect();
        let (gap, _) = nearest_on_surface(world, &surface, &lifted);
        assert!(
            gap < 1e-3,
            "the curve at frame {frame} is {gap} cm from the surface"
        );
    }
}

const SAMPLED: [u32; 7] = [1, 6, 11, 16, 21, 26, 30];

fn keep_feature_count(world: &mut BddWorld) {
    let count = list_model_features(world).len() as f64;
    remember(world, "features-before-snapshots", &[count]);
}

#[when("I run Animation Sweep with Snapshots on")]
fn when_anim_snapshots(world: &mut BddWorld) {
    keep_feature_count(world);
    preview_sweep(world, "Snapshots");
    accept(world);
}

/// Heights in cm of the curves that the tool added.
fn snapshot_heights(world: &BddWorld) -> Vec<f64> {
    let before = recall(world, "features-before-snapshots")[0] as usize;
    let added = list_model_features(world).split_off(before);
    let is_curve = |name: &String| edges_of(world, name).len() == 1;
    let curves = added
        .into_iter()
        .map(|feature| feature.name)
        .filter(is_curve);
    curves.map(|name| body_box(world, &name)[0][2]).collect()
}

#[then("separate curves are created at the sampled frames, optionally grouped")]
fn then_separate_curves_grouped(world: &mut BddWorld) {
    let mut heights = snapshot_heights(world);
    let count = heights.len();
    heights.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let is_series = count > 1 && heights.len() == count;
    assert!(
        is_series,
        "expected curves at different places, got {heights:?}"
    );
}

#[when(regex = r"^I sweep snapshots from (\d+) to (\d+) by (\d+)$")]
fn when_sweep_snapshots_range(world: &mut BddWorld, start: String, end: String, every: String) {
    keep_feature_count(world);
    sweep_frames(
        world,
        "Snapshots",
        [start.as_str(), end.as_str(), every.as_str()],
    );
}

#[then("7 snapshot curves are created at frames 1, 6, 11, 16, 21, 26 and 30")]
fn then_7_snapshots_exact(world: &mut BddWorld) {
    let heights = snapshot_heights(world);
    let near = |(read, frame): (&f64, u32)| (read - height_at(frame)).abs() < 1e-3;
    let fits = heights.len() == SAMPLED.len() && heights.iter().zip(SAMPLED).all(near);
    assert!(
        fits,
        "expected {:?} cm, got {heights:?}",
        SAMPLED.map(height_at)
    );
}

#[when("I run Animation Sweep with Skin Surface")]
fn when_anim_sweep_skin(world: &mut BddWorld) {
    begin(world, SWEEP);
    pick_edge_near(world, "Curves", [5.0, 0.0, 0.0]);
    click_ui_widget(world, "Skin Surface");
    click_ui_widget(world, "OK");
}

#[then(r#"no surface is created and the prompt reads "curve is not animated""#)]
fn then_static_curve_prompt(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["curve is not animated"]);
}
