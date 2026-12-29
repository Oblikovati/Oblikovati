// SPDX-License-Identifier: GPL-2.0-only
//! Live wire and UI action helpers for saved-document audit `When` steps (#4405).

use super::super::shared::{add_named_feature, list_model_features};
use crate::world::BddWorld;
use oblikovati_api::wire::FeatureRefArgs;
use serde_json::json;

/// Edit `AlignP2ToP1` in the live `Align Surface` Properties panel and switch Continuity to `G0`.
pub(super) fn edit_align_p2_to_g0(world: &mut BddWorld) {
    world
        .right_click_widget("AlignP2ToP1")
        .expect("right-click AlignP2ToP1 in Model Browser");
    world
        .click_widget("Edit Feature")
        .expect("click Edit Feature on AlignP2ToP1");
    world
        .click_widget("Continuity")
        .expect("open Continuity dropdown in Align Surface panel");
    world
        .click_widget("G0")
        .expect("select G0 continuity in Align Surface panel");
    world
        .click_widget("OK")
        .expect("accept Align Surface edit with OK");
}

/// Snap a free CV curve's end onto `FreeCrvRef` at `G0` continuity without creating any surface.
pub(super) fn snap_free_curve_to_ref_g0(world: &mut BddWorld) {
    let ref_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "FreeCrvRef")
        .expect("expected FreeCrvRef in model.tree")
        .id;
    add_named_feature(
        world,
        "cvCurve",
        json!({
            "points": [[0.0, 0.0, 0.0], [3.0, 1.0, 0.0], [6.0, 1.0, 0.0], [9.5, 0.2, 0.0]],
            "degree": 3,
            "endSnap": {
                "target": { "featureId": ref_id },
                "at": "start",
                "continuity": "g0"
            }
        }),
        "FreeCrvAligned",
    );
}

/// Add an untrimmed `editCurve` fillet between `LineA` and `LineB`.
pub(super) fn add_untrimmed_curve_fillet(world: &mut BddWorld) {
    let features = list_model_features(world);
    let id_a = features
        .iter()
        .find(|f| f.name == "LineA")
        .unwrap_or_else(|| panic!("expected LineA in model.tree before curve fillet"))
        .id;
    let id_b = features
        .iter()
        .find(|f| f.name == "LineB")
        .unwrap_or_else(|| panic!("expected LineB in model.tree before curve fillet"))
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id_a },
            "second": { "featureId": id_b },
            "operation": "fillet",
            "radius": "5 mm"
        }),
        "CurveFilletUntrimmed",
    );
}

/// Delete the latest `RoundFilletAuto` / `surfaceFillet` feature from `model.tree`.
pub(super) fn delete_round_feature(world: &mut BddWorld) {
    let features = list_model_features(world);
    let round = features
        .iter()
        .rev()
        .find(|f| f.name == "RoundFilletAuto" || f.kind.eq_ignore_ascii_case("surfaceFillet"))
        .unwrap_or_else(|| panic!("expected a round/fillet feature in model.tree to delete"));
    world
        .client()
        .expect("wire client")
        .features()
        .delete(&FeatureRefArgs { id: round.id })
        .expect("features.delete(round)");
}
