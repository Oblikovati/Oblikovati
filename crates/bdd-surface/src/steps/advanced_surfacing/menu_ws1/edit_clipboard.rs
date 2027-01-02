// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_clipboard.rs` (#4304).

use super::edit_hierarchy::{copy_object, press_with_control};
use crate::steps::advanced_surfacing::assertions::assert_no_bodies;
use crate::steps::advanced_surfacing::audit::collections::{
    add_centred_patch, add_flat_patch, body_box, body_keys,
};
use crate::steps::advanced_surfacing::eval::blackbox::{click_ui, ensure_cv_curve};
use crate::steps::advanced_surfacing::{
    geometry_probe::surface_at,
    selection_sets::{assert_set_members, create_set, save_picks},
    shared::{add_named_feature, click_ui_widget, list_model_features, send_key, start_named_tool},
    tool_windows::{fill_tool, open_tool, set_checked},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{FeatureInfo, SelectArgs};
use serde_json::json;

/// The surfaces of the step "three picked surfaces".
pub(super) const THREE_SURFACES: [&str; 3] = ["PickedSrf1", "PickedSrf2", "PickedSrf3"];
/// The surface that the mirror steps copy.
const HALF: &str = "HalfHood";
const DUPLICATE_MIRROR: &str = "Duplicate Mirror";

#[when("I copy it")]
fn when_copy_it(world: &mut BddWorld) {
    press_with_control(world, b'c');
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut BddWorld) {
    assert_eq!(
        list_model_features(world).len(),
        1,
        "surfaces after the copy"
    );
    paste_expecting(world, 2);
}

/// Paste, and expect `count` features. The clipboard thus holds one object.
fn paste_expecting(world: &mut BddWorld, count: usize) {
    press_with_control(world, b'v');
    let features = list_model_features(world);
    assert_eq!(features.len(), count, "after the paste: {features:?}");
}

#[given("the clipboard holds a curve and nothing is picked")]
fn given_clipboard_holds_curve_nothing_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
    copy_object(world, "BaseCurve");
    send_key(world, "Escape");
    let client = world.client().expect("wire client");
    let picked = client.model().selection().expect("model.selection");
    assert_eq!(picked.count, 0, "picked items after Escape");
}

#[when("I open the Edit menu")]
fn when_open_edit_menu(world: &mut BddWorld) {
    // The ribbon has the clipboard command on this tab.
    click_ui(world, "Tools");
}

#[then("Copy is disabled and the clipboard still holds the curve")]
fn then_copy_disabled_clipboard_kept(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Copy"], false);
    paste_expecting(world, 2);
}

#[given("three picked surfaces")]
fn given_three_picked_surfaces(world: &mut BddWorld) {
    for (index, name) in THREE_SURFACES.into_iter().enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, name, [start, start + 10.0], [0.0, 10.0]);
    }
    let args = SelectArgs {
        refs: Some(body_keys(world, &THREE_SURFACES)),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args).expect("model.select");
    assert_eq!(picked.refs, args.refs, "three picked surfaces");
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut BddWorld, name: String) {
    save_picks(world, &name, "Multiple");
}

#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
fn then_selection_set_exists(world: &mut BddWorld, name: String) {
    start_named_tool(world, "Pick Nothing");
    assert_set_members(world, &name, &THREE_SURFACES);
}

/// Its surface stays picked for the next set.
#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
fn given_set_named_exists(world: &mut BddWorld, name: String) {
    add_flat_patch(world, THREE_SURFACES[0], [0.0, 10.0], [0.0, 10.0]);
    create_set(world, &name, "Multiple", &THREE_SURFACES[..1]);
}

/// The refusal names the set that exists, and the question for the name stays open.
#[then("the name is refused and the prompt asks again")]
fn then_name_refused_prompt_asks_again(world: &mut BddWorld) {
    expect::text_shown(world, &["already exists"]);
    expect::panel_open(world, &["Create Selection Set"], true);
    expect::field_value(world, "Set Name", "hood");
}

#[when("I cut it")]
fn when_cut_it(world: &mut BddWorld) {
    press_with_control(world, b'x');
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut BddWorld) {
    assert_no_bodies(world);
    paste_expecting(world, 1);
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
    click_ui_widget(world, "BasePatch");
    when_cut_it(world);
    assert_no_bodies(world);
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut BddWorld) {
    expect::browser_rows(world, &["BasePatch"], true);
    paste_expecting(world, 2);
}

#[given("a half-hood surface on the positive Y side")]
fn given_half_hood_pos_y(world: &mut BddWorld) {
    add_flat_patch(world, HALF, [-5.0, 5.0], [0.0, 8.0]);
}

#[when("I duplicate-mirror it across the XZ plane")]
fn when_duplicate_mirror_xz(world: &mut BddWorld) {
    click_ui_widget(world, HALF);
    open_tool(world, DUPLICATE_MIRROR);
    expect::field_value(world, "Mirror Across", "XZ");
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[then("a mirrored copy is created on the negative Y side")]
fn then_mirrored_copy_neg_y(world: &mut BddWorld) {
    let [low, high] = body_box(world, HALF);
    let copy = body_box(world, &last_feature(world));
    let mirrored = [[low[0], -high[1], low[2]], [high[0], -low[1], high[2]]];
    assert_eq!(copy, mirrored, "corners of the mirrored copy in cm");
}

fn last_feature(world: &BddWorld) -> String {
    let features = list_model_features(world);
    features
        .last()
        .expect("the feature of the copy")
        .name
        .clone()
}

#[given("a surface with normals facing +Y")]
fn given_surface_normals_pos_y(world: &mut BddWorld) {
    let line = |z: f64| [5.0, 0.0, -5.0].map(|x| [x, 3.0, z]);
    let args = json!({ "uCurves": [line(-4.0), line(0.0), line(4.0)] });
    add_named_feature(world, "networkSurface", args, HALF);
    let normal = surface_at(world, HALF, [0.5; 2]).1;
    assert!(
        normal[1] > 0.99,
        "expected a normal along +Y, got {normal:?}"
    );
}

#[when("I mirror-duplicate it across XZ with Keep Surface Normals on")]
fn when_mirror_keep_normals(world: &mut BddWorld) {
    click_ui_widget(world, HALF);
    open_tool(world, DUPLICATE_MIRROR);
    set_checked(world, "Keep Surface Normals", true);
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[then("the copy's normals face -Y relative to the world, outward like the original")]
fn then_copy_normals_face_neg_y(world: &mut BddWorld) {
    let normal = surface_at(world, &last_feature(world), [0.5; 2]).1;
    assert!(
        normal[1] < -0.99,
        "expected a normal along -Y, got {normal:?}"
    );
}

#[given(regex = r#"^(?:a picked bead surface|a surface at the origin)$"#)]
fn given_surface_for_duplicate(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
}

#[when(
    regex = r#"^I duplicate it (?:(\d+) times with a translation of ([\d.]+) ([\d.]+) ([\d.]+) per copy|with Number (\d+) and Translation X ([\d.]+))$"#
)]
fn when_duplicate_cumulative(
    world: &mut BddWorld,
    count_of_copies: String,
    x: String,
    y: String,
    z: String,
    number: String,
    translation_x: String,
) {
    let or = |first: String, second: &str| {
        if first.is_empty() {
            second.into()
        } else {
            first
        }
    };
    let entries = [
        ("Number", or(count_of_copies, &number)),
        ("Translation X", or(x, &translation_x)),
        ("Translation Y", or(y, "0")),
        ("Translation Z", or(z, "0")),
    ];
    let entries = entries
        .each_ref()
        .map(|(field, value)| (*field, value.as_str()));
    click_ui_widget(world, "BasePatch");
    fill_tool(world, "Duplicate Object", &entries);
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut BddWorld) {
    let features = list_model_features(world);
    let first = |feature: &FeatureInfo| body_box(world, &feature.name)[0][0];
    let mut starts: Vec<f64> = features.iter().map(first).collect();
    starts.sort_by(f64::total_cmp);
    assert_eq!(
        starts,
        [-6.0, -5.0, -4.0, -3.0],
        "start of each surface in cm"
    );
}
