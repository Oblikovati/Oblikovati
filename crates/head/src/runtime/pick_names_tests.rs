// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::call_wire;
use oblikovati_api::wire::{
    METHOD_BREP_CREATE_PRIMITIVE, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn body(name: &str, index: i64, edges: &[&str]) -> BodyInfo {
    BodyInfo {
        index,
        feature_name: name.to_owned(),
        key: format!("b{index}"),
        face_keys: Some(vec![format!("f{index}")]),
        edge_keys: Some(edges.iter().map(|&key| key.to_owned()).collect()),
        ..Default::default()
    }
}

fn place_in(bodies: &[BodyInfo], kind: GeometryKind, key: &str) -> Option<(usize, usize, usize)> {
    bodies.iter().enumerate().find_map(|(index, body)| {
        let keys = match kind {
            GeometryKind::Face => body.face_keys.as_deref()?,
            GeometryKind::Edge => body.edge_keys.as_deref()?,
            _ => return None,
        };
        let at = keys.iter().position(|it| it == key)?;
        Some((index, at, keys.len()))
    })
}

#[test]
fn a_pick_has_the_name_of_its_feature_and_a_number_when_it_is_not_alone() {
    let bodies = [body("Loop", 0, &["a"]), body("Patch", 1, &["b", "c"])];
    let known = KnownNames {
        bodies: &bodies,
        place_of: &|kind, key| place_in(&bodies, kind, key),
        browser: None,
        components: &[],
    };
    let wanted = [
        ("edge:a", "Loop"),
        ("edge:c", "Patch: Edge 2"),
        ("c", "Patch: Edge 2"),
        ("face:f1", "Patch"),
        ("body:b1", "Patch"),
        ("body/1", "Patch"),
        ("b1", "Patch"),
        ("4f4b524b02010000000000000000040000002e00", "Geometry"),
        ("beef", "beef"),
        ("edge:lost", "Edge"),
        ("iso:v:0.3:f0", "Loop: Isoparametric V 0.3"),
        ("origin/plane/xy", "XY Plane"),
        ("sketch:3/profile/0", "Sketch 3: Profile 1"),
        ("sketch:3/entity/5", "Sketch 3: Curve 5"),
        ("freeform/4/vertex/0", "Feature 4: Vertex 1"),
        ("freeform/4/edge/2@0.25", "Feature 4: Edge 3"),
        ("freeform/4/knot/2", "freeform/4/knot/2"),
        ("view:VIEW:2", "VIEW:2"),
    ];
    for (item, name) in wanted {
        assert_eq!(known.of(item), name, "{item}");
    }
}

/// The panel of a new boundary patch tells its picks in the picked order, and no pick has no name.
#[test]
fn the_open_panel_names_the_curves_in_the_picked_order() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    let part = json!({"type": "part", "name": "Loops"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    for x in [0, 5] {
        let points = json!([[x, 0, 0], [x + 1, 0, 0], [x, 1, 0], [x, 0, 0]]);
        let args = json!({"kind": "cvCurve", "args": {"points": points, "degree": 1}});
        call_wire(&mut rt, METHOD_FEATURES_ADD, args);
    }
    let bodies = rt.listed_bodies().unwrap();
    let edge = |at: usize| format!("edge:{}", bodies[at].edge_keys.as_ref().unwrap()[0]);
    let picks = PanelValue::Selection(vec![edge(1), edge(0)]);
    rt.start_command("Surface.BoundaryPatch").unwrap();
    let field = rt
        .shell
        .property_panel()
        .active_selector()
        .unwrap()
        .to_owned();
    let edited = rt.workspace.edit_active_tool_field(&field, picks);
    assert_eq!(edited.error, "");
    rt.show_tool_panel();
    rt.name_panel_picks();
    let values = rt.workspace.repl().active_tool().unwrap().commit_values();
    let free = PanelValue::Text([edge(1), edge(0)].join("\n"));
    assert_eq!(values["freeBoundaries"], free, "both are free curves");
    let names = rt.names_of_picks(&rt.panel_picks());
    let wanted = [1, 0].map(|at| bodies[at].feature_name.clone());
    assert_eq!(names[&field], wanted);
    // An edge of a body with more edges has a number, and a key that is not there has only its kind.
    let block = json!({"kind": "block", "min": [10, 0, 0], "max": [12, 1, 1]});
    let made: serde_json::Value = call_wire(&mut rt, METHOD_BREP_CREATE_PRIMITIVE, block);
    let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": made["handle"]}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, args);
    let solid = rt.listed_bodies().unwrap().pop().unwrap();
    let (edges, faces) = (solid.edge_keys.unwrap(), solid.face_keys.unwrap());
    let items = vec![
        format!("edge:{}", edges[7]),
        format!("face:{}", faces[2]),
        format!("edge:{}", faces[2]),
    ];
    let names = rt.names_of_picks(&BTreeMap::from([("picks".to_owned(), items)]));
    let name = &solid.feature_name;
    let wanted_solid = [
        format!("{name}: Edge 8"),
        format!("{name}: Face 3"),
        "Edge".to_owned(),
    ];
    assert_eq!(names["picks"], wanted_solid);
    let widgets = rt.step_frame([1280, 800], [1.0; 2], 0.016).unwrap();
    let shown = widgets.accessible_widgets.iter();
    let mut shown = shown.filter_map(|widget| widget.value.as_deref());
    assert!(shown.any(|value| value == wanted.join(", ")));
}
