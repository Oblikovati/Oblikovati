// SPDX-License-Identifier: GPL-2.0-only
//! A colored map in the view: its triangles, its legend, and the rows that it takes (#4405).

use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_rectangle},
    },
};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

/// Two flat surfaces with a distance of 0.1 mm.
fn runtime_with_levels() -> (DesktopRuntime<MemoryDocumentFiles>, Vec<DatumFeatureId>) {
    let mut rt = runtime_over_rectangle();
    for z in [0.0, 0.01] {
        let row = |y: f64| [0.0, 1.0, 2.0].map(|x| [x, y, z]);
        let args = json!({ "uCurves": [row(0.0), row(1.0), row(2.0)] });
        let add = json!({ "kind": "networkSurface", "args": args });
        call_wire(&mut rt, "features.add", add);
    }
    frame(&mut rt);
    let bodies = rt.listed_bodies().unwrap().into_iter();
    let features = bodies.map(|body| DatumFeatureId(body.feature_id));
    (rt, features.collect())
}

#[test]
fn the_rows_of_two_surfaces_give_a_map_with_a_legend() {
    let (mut rt, features) = runtime_with_levels();
    rt.start_command("Inspect.DeviationMap").unwrap();
    assert_eq!(rt.locator_graphics().count(), 0);
    let revision = rt.locator_revision();
    for feature in features {
        let row = GuiBrowserChoice::ToggleFeatureSelection(feature);
        rt.take_locator_row(&row)
            .expect("the tool takes it")
            .unwrap();
    }
    assert_eq!(rt.locator_graphics().count(), 2, "the map and its hatch");
    assert!(rt.locator_revision() > revision);
    let legend = rt.locator_legends().next().expect("a legend");
    assert!(
        legend.labels.iter().any(|(_, text)| text == "10 mm"),
        "{legend:?}"
    );
}

#[test]
fn a_hidden_map_has_no_colors() {
    let (mut rt, features) = runtime_with_levels();
    rt.start_command("Inspect.DeviationMap").unwrap();
    for feature in features {
        let row = GuiBrowserChoice::ToggleFeatureSelection(feature);
        rt.take_locator_row(&row).unwrap().unwrap();
    }
    assert!(rt.commit_locator_panel(false));
    assert!(rt.locator_graphics().count() > 0);
    let hide = GuiBrowserChoice::LocatorVisible {
        id: 1,
        visible: false,
    };
    rt.locator_choice(&hide)
        .expect("a choice of a row")
        .unwrap();
    assert_eq!(rt.locator_graphics().count(), 0);
    assert!(rt.locator_legends().next().is_none());
}
