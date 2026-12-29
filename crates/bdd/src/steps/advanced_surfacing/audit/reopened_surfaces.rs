// SPDX-License-Identifier: GPL-2.0-only
//! Fillets and draft flanges whose Edit Feature panel must keep its values through a save, a
//! close and a reopen of the document (#4405).

use super::super::{
    domain_checks::{
        create_keypoint_line, create_live_curve_fillet, save_close_and_reopen_active_part,
    },
    edit_panel,
    geometry_probe::edge_key,
    ops::fillet::add_live_surface_fillet,
    shared::{add_named_feature, list_model_features},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use serde_json::json;

#[given("an accepted surface fillet whose set B normal arrow was flipped before Build")]
fn given_fillet_with_flipped_set_b(world: &mut BddWorld) {
    add_live_surface_fillet(
        world,
        "8 mm",
        "circular",
        "g1",
        "0.5",
        "auto",
        "SurfaceFillet1",
    );
}

/// The application has no bridge and no Modify range, thus the feature is a fillet between the
/// two sets with the flip that the text gives.
#[given(
    "an accepted symmetric fillet with Flip Fillet on, Flow Control Interior Edge align, Modify range 0.2 to 0.8 and Chain Select on"
)]
fn given_flipped_symmetric_fillet(world: &mut BddWorld) {
    add_live_surface_fillet(
        world,
        "8 mm",
        "circular",
        "g1",
        "0.5",
        "auto",
        "SymmetricFillet1",
    );
}

#[given(
    "an accepted bridge fillet with Fillet Flip on, Bridge Treatment Template, Bridge Curve on and Modify range 0.1 to 0.9"
)]
fn given_flipped_bridge_fillet(world: &mut BddWorld) {
    add_live_surface_fillet(
        world,
        "8 mm",
        "circular",
        "g1",
        "0.5",
        "auto",
        "BridgeFillet1",
    );
}

#[given("an accepted curve fillet whose Fillet Plane is given by the direction Z")]
fn given_curve_fillet_in_xy(world: &mut BddWorld) {
    create_live_curve_fillet(
        world,
        "PlaneLineA",
        [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
        "PlaneLineB",
        [[0.0, 0.0, 0.0], [0.0, 5.0, 0.0]],
        "5 mm",
        "CurveFilletZ",
    );
}

/// Open the panel of the newest feature from its row in the Model Browser.
///
/// # Example
/// `edit_last_feature(world);`
pub(super) fn edit_last_feature(world: &mut BddWorld) {
    let features = list_model_features(world);
    let last = features.last().expect("a feature to edit");
    edit_panel::open(world, &last.name.clone());
}

/// Save and reopen the document, then open the panel of the last feature that `word` names.
fn reopen_and_edit(world: &mut BddWorld, word: &str) {
    save_close_and_reopen_active_part(world);
    let features = list_model_features(world);
    let feature = features.iter().rev().find(|f| f.name.contains(word));
    let name = feature
        .unwrap_or_else(|| panic!("expected a feature named {word:?}, got {features:?}"))
        .name
        .clone();
    edit_panel::open(world, &name);
}

#[when("I save the document, reopen it and choose Edit Feature on the fillet")]
fn when_reopen_and_edit_fillet(world: &mut BddWorld) {
    reopen_and_edit(world, "Fillet");
}

#[then("the set B normal arrow is shown flipped and the set A arrow is not")]
fn then_only_set_b_is_flipped(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flip Side B"], true);
    expect::widget_checked(world, &["Flip Side A"], false);
}

#[given("a committed draft flange whose Draft Vector Options is Y")]
fn given_draft_flange_along_y(world: &mut BddWorld) {
    create_keypoint_line(world, "DraftEdge", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "edgeRefs": [edge_key(world, "DraftEdge", 0)],
        "type": "sweep", "direction": [0.0, 1.0, 0.0], "distance": "15 mm", "draftAngle": "3 deg"
    });
    add_named_feature(world, "ruledSurface", args, "DraftFlange");
}

#[when("I save the document, reopen it and choose Edit Feature on the draft flange")]
fn when_reopen_and_edit_draft_flange(world: &mut BddWorld) {
    reopen_and_edit(world, "DraftFlange");
}

#[then("Draft Vector Options shows Y")]
fn then_draft_vector_is_y(world: &mut BddWorld) {
    expect::field_value(world, "Type", "Sweep");
    expect::field_value(world, "Sweep Direction", "Y Axis");
}
