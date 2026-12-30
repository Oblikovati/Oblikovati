// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiBrowserFeature, GuiModelBrowser};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::DatumFeatureId;

fn with_rows() -> GuiCommandState {
    let row = |id, kind| GuiBrowserFeature {
        id: DatumFeatureId(id),
        name: format!("Row{id}"),
        suppressed: false,
        extended: None,
        kind,
        perf_summary: None,
    };
    let browser = GuiModelBrowser {
        features: vec![row(4, "Work Plane: Offset from Plane"), row(5, "Extrude")],
        ..GuiModelBrowser::default()
    };
    GuiCommandState {
        browser: Some(browser),
        ..GuiCommandState::default()
    }
}

fn row(feature: u64) -> GuiShellAction {
    let feature = DatumFeatureId(feature);
    GuiShellAction::SelectBrowserFeature {
        document: 1,
        feature,
    }
}

fn item(item: OriginItem) -> GuiShellAction {
    let feature = DatumFeatureId(7);
    GuiShellAction::BrowserChoice {
        document: 1,
        choice: GuiBrowserChoice::UcsItem { feature, item },
    }
}

#[test]
fn the_rows_of_planes_start_a_sketch() {
    let state = with_rows();
    let planes = [
        (row(4), "plane/4"),
        (item(OriginItem::XzPlane), "ucs/7/plane/xz"),
    ];
    for (press, plane) in planes {
        let mut actions = [press];
        assert!(take(&state, &mut actions));
        let start = GuiShellAction::StartSketchOnDatum(plane.into());
        assert_eq!(actions, [start]);
    }
}

#[test]
fn other_rows_stay_as_they_are() {
    let state = with_rows();
    let mut actions = [row(5), item(OriginItem::XAxis)];
    let before = actions.clone();
    assert!(!take(&state, &mut actions));
    assert_eq!(actions, before);
}
